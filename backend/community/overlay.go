package community

import (
	"cmp"
	"crypto/subtle"
	_ "embed"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"net/url"
	"simultrans/core"
	"slices"
	"strings"
	"sync"
	"time"

	"github.com/gorilla/websocket"
)

//go:embed overlay.html
var overlayHTML []byte

const (
	overlayReplayCap      = 12
	maxOverlaySubscribers = 32
	maxOverlaySessions    = 8
	overlayCloseRevoked   = 4001
)

var errOverlayCapacity = errors.New("too many overlay subscribers")

// overlayEvent is the sanitized, read-only caption contract broadcast to
// OBS Browser Source and other passive caption displays. It intentionally
// excludes audio payloads, credentials, and internal provider errors.
type overlayEvent struct {
	Type            string   `json:"type"`
	SessionID       string   `json:"sessionId,omitempty"`
	SourceLanguage  string   `json:"sourceLanguage,omitempty"`
	TargetLanguage  string   `json:"targetLanguage,omitempty"`
	TargetLanguages []string `json:"targetLanguages,omitempty"`
	Text            string   `json:"text,omitempty"`
	SegmentID       string   `json:"segmentId,omitempty"`
	SegmentText     string   `json:"segmentText,omitempty"`
	// Earlier segments this one corrects; the overlay takes them off the screen.
	ReplaceSegmentIDs []string `json:"replaceSegmentIds,omitempty"`
	State             string   `json:"state,omitempty"`
	Timestamp         string   `json:"timestamp,omitempty"`
}

func overlayEventFromCore(sessionID string, e core.Event) (overlayEvent, bool) {
	switch e.Type {
	case "source_delta", "source_update", "source_done",
		"translation_delta", "translation_update", "translation_done":
	default:
		return overlayEvent{}, false
	}
	if e.Type == "translation_delta" || e.Type == "source_delta" {
		// A delta is a token appended as it arrives; a lone " " is the space
		// between two words, so only an empty token carries nothing.
		if e.Text == "" && e.SegmentText == "" {
			return overlayEvent{}, false
		}
	} else if strings.TrimSpace(e.Text) == "" && strings.TrimSpace(e.SegmentText) == "" {
		return overlayEvent{}, false
	}
	return overlayEvent{
		Type:              e.Type,
		SessionID:         sessionID,
		TargetLanguage:    e.TargetLanguage,
		Text:              e.Text,
		SegmentID:         e.SegmentID,
		SegmentText:       e.SegmentText,
		ReplaceSegmentIDs: slices.Clone(e.ReplaceSegmentIDs),
		Timestamp:         time.Now().UTC().Format(time.RFC3339Nano),
	}, true
}

type overlaySub struct {
	lang      string
	sessionID string
	pinned    bool
	ch        chan overlayEvent
	closed    chan struct{}
	closeOnce sync.Once
	revoked   bool
}

func (s *overlaySub) close(revoked bool) {
	s.closeOnce.Do(func() {
		s.revoked = revoked
		close(s.closed)
	})
}

func (s *overlaySub) acceptsLang(ev overlayEvent) bool {
	if s.lang == "" {
		return true
	}
	if strings.HasPrefix(ev.Type, "translation_") && !strings.EqualFold(ev.TargetLanguage, s.lang) {
		return false
	}
	return true
}

func isTerminalOverlayState(ev overlayEvent) bool {
	if ev.Type != "state" {
		return false
	}
	switch ev.State {
	case "finished", "error", "cancelled", "disconnected", "timeout":
		return true
	default:
		return false
	}
}

type overlayRecordedEvent struct {
	seq uint64
	ev  overlayEvent
}

// overlaySession holds per-session source selection and replay buffers so
// concurrent /ws/translate sessions and multilingual target streams do not
// overwrite or interleave each other's overlay state.
type overlaySession struct {
	id string
	// sourceLanguage is the target language whose worker speaks for this
	// session's source captions. Every target-language worker transcribes the
	// same audio, so the overlay keeps only one of their source_* streams.
	sourceLanguage    string
	active            bool
	createdSeq        uint64
	updatedSeq        uint64
	started           *overlayRecordedEvent
	sourceRecent      []overlayRecordedEvent
	translationRecent map[string][]overlayRecordedEvent
	terminal          *overlayRecordedEvent
}

func newOverlaySession(id string, seq uint64) *overlaySession {
	return &overlaySession{
		id:                id,
		createdSeq:        seq,
		updatedSeq:        seq,
		translationRecent: map[string][]overlayRecordedEvent{},
	}
}

func appendReplayBounded(buf []overlayRecordedEvent, rec overlayRecordedEvent, coalesceType string) []overlayRecordedEvent {
	if coalesceType != "" {
		if n := len(buf); n > 0 && buf[n-1].ev.Type == coalesceType {
			buf[n-1] = rec
			return buf
		}
	}
	buf = append(buf, rec)
	if len(buf) > overlayReplayCap {
		buf = append([]overlayRecordedEvent(nil), buf[len(buf)-overlayReplayCap:]...)
	}
	return buf
}

func (s *overlaySession) replayFor(lang string) []overlayEvent {
	if s == nil {
		return nil
	}
	var records []overlayRecordedEvent
	if s.started != nil {
		records = append(records, *s.started)
	}
	records = append(records, s.sourceRecent...)
	if lang != "" {
		key := strings.ToLower(strings.TrimSpace(lang))
		records = append(records, s.translationRecent[key]...)
	} else {
		for _, list := range s.translationRecent {
			records = append(records, list...)
		}
	}
	if s.terminal != nil {
		records = append(records, *s.terminal)
	}
	slices.SortFunc(records, func(a, b overlayRecordedEvent) int {
		return cmp.Compare(a.seq, b.seq)
	})
	replay := make([]overlayEvent, len(records))
	for i, r := range records {
		replay[i] = r.ev
	}
	return replay
}

type overlayHub struct {
	mu       sync.Mutex
	token    string
	subs     map[*overlaySub]struct{}
	sessions map[string]*overlaySession
	nextSeq  uint64
}

func newOverlayHub() *overlayHub {
	return &overlayHub{
		subs:     map[*overlaySub]struct{}{},
		sessions: map[string]*overlaySession{},
	}
}

func (h *overlayHub) status() (bool, string) {
	h.mu.Lock()
	defer h.mu.Unlock()
	return h.token != "", h.token
}

func (h *overlayHub) ensureToken(rotate bool) string {
	h.mu.Lock()
	defer h.mu.Unlock()
	if h.token == "" {
		h.token = "ov-" + randomID()
		return h.token
	}
	if !rotate {
		return h.token
	}
	h.token = "ov-" + randomID()
	h.closeAllLocked(true)
	return h.token
}

func (h *overlayHub) revoke() {
	h.mu.Lock()
	defer h.mu.Unlock()
	h.token = ""
	h.sessions = map[string]*overlaySession{}
	h.closeAllLocked(true)
}

func (h *overlayHub) closeAllLocked(revoked bool) {
	for sub := range h.subs {
		delete(h.subs, sub)
		sub.close(revoked)
	}
}

func (h *overlayHub) validToken(candidate string) bool {
	h.mu.Lock()
	token := h.token
	h.mu.Unlock()
	if token == "" || len(candidate) != len(token) {
		return false
	}
	return subtle.ConstantTimeCompare([]byte(candidate), []byte(token)) == 1
}

func (h *overlayHub) pickSessionForUnpinnedLocked() *overlaySession {
	var primaryActive *overlaySession
	var latestEnded *overlaySession
	for _, sess := range h.sessions {
		if sess.active {
			if primaryActive == nil || sess.createdSeq < primaryActive.createdSeq {
				primaryActive = sess
			}
			continue
		}
		if latestEnded == nil || sess.updatedSeq > latestEnded.updatedSeq {
			latestEnded = sess
		}
	}
	if primaryActive != nil {
		return primaryActive
	}
	return latestEnded
}

func (h *overlayHub) pruneSessionsLocked() {
	for len(h.sessions) > maxOverlaySessions {
		var oldest *overlaySession
		for _, sess := range h.sessions {
			if sess.active {
				continue
			}
			if oldest == nil || sess.updatedSeq < oldest.updatedSeq {
				oldest = sess
			}
		}
		if oldest == nil {
			return
		}
		delete(h.sessions, oldest.id)
	}
}

func (h *overlayHub) subscribe(lang string) (*overlaySub, []overlayEvent, error) {
	return h.subscribeSession(lang, "")
}

func (h *overlayHub) subscribeSession(lang, sessionID string) (*overlaySub, []overlayEvent, error) {
	h.mu.Lock()
	defer h.mu.Unlock()
	if len(h.subs) >= maxOverlaySubscribers {
		return nil, nil, errOverlayCapacity
	}
	cleanSession := strings.TrimSpace(sessionID)
	sub := &overlaySub{
		lang:      strings.TrimSpace(lang),
		sessionID: cleanSession,
		pinned:    cleanSession != "",
		ch:        make(chan overlayEvent, 64),
		closed:    make(chan struct{}),
	}
	h.subs[sub] = struct{}{}

	var target *overlaySession
	if sub.pinned {
		target = h.sessions[sub.sessionID]
	} else {
		target = h.pickSessionForUnpinnedLocked()
		if target != nil {
			sub.sessionID = target.id
		}
	}
	return sub, target.replayFor(sub.lang), nil
}

func (h *overlayHub) unsubscribe(sub *overlaySub) {
	h.mu.Lock()
	delete(h.subs, sub)
	h.mu.Unlock()
	sub.close(false)
}

func (h *overlayHub) shouldDeliverLocked(sub *overlaySub, ev overlayEvent) bool {
	if !sub.acceptsLang(ev) {
		return false
	}
	if sub.pinned {
		return ev.SessionID == sub.sessionID
	}
	if ev.SessionID == "" {
		return true
	}
	if sub.sessionID == ev.SessionID {
		return true
	}
	if sub.sessionID == "" {
		sub.sessionID = ev.SessionID
		return true
	}
	cur := h.sessions[sub.sessionID]
	if cur != nil && cur.active {
		return false
	}
	if ev.Type == "session_started" {
		sub.sessionID = ev.SessionID
		return true
	}
	return false
}

func (h *overlayHub) publish(ev overlayEvent) {
	if ev.Timestamp == "" {
		ev.Timestamp = time.Now().UTC().Format(time.RFC3339Nano)
	}
	h.mu.Lock()
	defer h.mu.Unlock()

	h.nextSeq++
	seq := h.nextSeq
	ev.SessionID = strings.TrimSpace(ev.SessionID)
	sessID := ev.SessionID
	sess := h.sessions[sessID]
	if sess == nil {
		sess = newOverlaySession(sessID, seq)
		h.sessions[sessID] = sess
	}

	if ev.Type == "session_started" {
		sess.sourceLanguage = ""
		if len(ev.TargetLanguages) > 0 {
			sess.sourceLanguage = ev.TargetLanguages[0]
		}
		sess.active = true
		sess.createdSeq = seq
		sess.updatedSeq = seq
		rec := overlayRecordedEvent{seq: seq, ev: ev}
		sess.started = &rec
		sess.sourceRecent = nil
		sess.translationRecent = map[string][]overlayRecordedEvent{}
		sess.terminal = nil
		h.pruneSessionsLocked()
	} else {
		if strings.HasPrefix(ev.Type, "source_") && sess.sourceLanguage != "" && ev.TargetLanguage != "" &&
			!strings.EqualFold(ev.TargetLanguage, sess.sourceLanguage) {
			return
		}
		sess.updatedSeq = seq
		rec := overlayRecordedEvent{seq: seq, ev: ev}
		switch ev.Type {
		case "source_update":
			sess.sourceRecent = appendReplayBounded(sess.sourceRecent, rec, "source_update")
		case "source_delta", "source_done":
			sess.sourceRecent = appendReplayBounded(sess.sourceRecent, rec, "")
		case "translation_update":
			key := strings.ToLower(strings.TrimSpace(ev.TargetLanguage))
			sess.translationRecent[key] = appendReplayBounded(sess.translationRecent[key], rec, "translation_update")
		case "translation_delta", "translation_done":
			key := strings.ToLower(strings.TrimSpace(ev.TargetLanguage))
			sess.translationRecent[key] = appendReplayBounded(sess.translationRecent[key], rec, "")
		default:
			if isTerminalOverlayState(ev) {
				sess.active = false
				sess.terminal = &rec
			}
		}
	}

	for sub := range h.subs {
		if !h.shouldDeliverLocked(sub, ev) {
			continue
		}
		select {
		case sub.ch <- ev:
		default:
			// Never stall live /ws/translate delivery for a slow overlay client.
		}
	}
}

func overlayTokenPayload(active bool, token string) map[string]any {
	if !active || token == "" {
		return map[string]any{"active": false}
	}
	q := url.Values{"token": {token}}.Encode()
	return map[string]any{
		"active":      true,
		"token":       token,
		"overlayPath": "/overlay?" + q,
		"apiPath":     "/api/overlay?" + q,
		"wsPath":      "/ws/overlay?" + q,
	}
}

func (a *App) overlayPage(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	w.Header().Set("Content-Security-Policy", "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self' ws: wss:")
	_, _ = w.Write(overlayHTML)
}

func (a *App) getOverlayToken(w http.ResponseWriter, r *http.Request) {
	active, token := a.overlay.status()
	respond(w, 200, overlayTokenPayload(active, token))
}

func (a *App) createOverlayToken(w http.ResponseWriter, r *http.Request) {
	var body struct {
		Rotate bool `json:"rotate"`
	}
	if r.Body != nil {
		r.Body = http.MaxBytesReader(w, r.Body, 4096)
		if err := json.NewDecoder(r.Body).Decode(&body); err != nil && !errors.Is(err, io.EOF) {
			problem(w, 400, "Invalid JSON")
			return
		}
	}
	token := a.overlay.ensureToken(body.Rotate)
	respond(w, 200, overlayTokenPayload(true, token))
}

func (a *App) deleteOverlayToken(w http.ResponseWriter, r *http.Request) {
	a.overlay.revoke()
	respond(w, 200, map[string]any{"active": false})
}

func (a *App) overlayStream(w http.ResponseWriter, r *http.Request) {
	token := strings.TrimSpace(r.URL.Query().Get("token"))
	if !a.overlay.validToken(token) {
		problem(w, 401, "Invalid or inactive overlay token")
		return
	}
	sub, replay, err := a.overlay.subscribeSession(r.URL.Query().Get("lang"), r.URL.Query().Get("sessionId"))
	if err != nil {
		problem(w, 429, "Too many overlay subscribers")
		return
	}
	defer a.overlay.unsubscribe(sub)

	ws, release := a.sockets.upgrade(w, r)
	if ws == nil {
		return
	}
	defer release()

	ws.SetReadLimit(4096)
	_ = ws.SetReadDeadline(time.Now().Add(70 * time.Second))
	ws.SetPongHandler(func(string) error {
		return ws.SetReadDeadline(time.Now().Add(70 * time.Second))
	})

	readerDone := make(chan struct{})
	go func() {
		defer close(readerDone)
		for {
			if _, _, readErr := ws.ReadMessage(); readErr != nil {
				return
			}
		}
	}()

	writeEvent := func(ev overlayEvent) bool {
		_ = ws.SetWriteDeadline(time.Now().Add(10 * time.Second))
		return ws.WriteJSON(ev) == nil
	}

	if !writeEvent(overlayEvent{
		Type:      "overlay_connected",
		Timestamp: time.Now().UTC().Format(time.RFC3339Nano),
	}) {
		return
	}
	for _, ev := range replay {
		if !writeEvent(ev) {
			return
		}
	}

	ping := time.NewTicker(25 * time.Second)
	defer ping.Stop()

	for {
		select {
		case <-r.Context().Done():
			return
		case <-readerDone:
			return
		case <-sub.closed:
			if sub.revoked {
				_ = ws.SetWriteDeadline(time.Now().Add(2 * time.Second))
				_ = ws.WriteMessage(websocket.CloseMessage, websocket.FormatCloseMessage(overlayCloseRevoked, "overlay token revoked"))
			}
			return
		case ev := <-sub.ch:
			if !writeEvent(ev) {
				return
			}
		case <-ping.C:
			_ = ws.SetWriteDeadline(time.Now().Add(5 * time.Second))
			if err := ws.WriteMessage(websocket.PingMessage, nil); err != nil {
				return
			}
		}
	}
}
