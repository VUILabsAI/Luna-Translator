package community

import (
	"bytes"
	"context"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"simultrans/core"
	"strings"
	"testing"
	"time"

	"github.com/gorilla/websocket"
)

func TestOverlayTokenLifecycleAndAuth(t *testing.T) {
	app := testApp(t, t.TempDir())

	if status, _ := request(t, app, "GET", "/api/overlay/token", "", nil); status != http.StatusUnauthorized {
		t.Fatalf("GET /api/overlay/token without auth: got %d, want 401", status)
	}
	if status, _ := request(t, app, "POST", "/api/overlay/token", "", nil); status != http.StatusUnauthorized {
		t.Fatalf("POST /api/overlay/token without auth: got %d, want 401", status)
	}
	if status, _ := request(t, app, "DELETE", "/api/overlay/token", "", nil); status != http.StatusUnauthorized {
		t.Fatalf("DELETE /api/overlay/token without auth: got %d, want 401", status)
	}

	adminToken := app.issueToken()

	status, initial := request(t, app, "GET", "/api/overlay/token", adminToken, nil)
	if status != http.StatusOK || initial["active"] != false {
		t.Fatalf("initial overlay token status: %d %v", status, initial)
	}

	// Empty POST body must work cleanly for curl users.
	req := httptest.NewRequest("POST", "/api/overlay/token", nil)
	req.Header.Set("Authorization", "Bearer "+adminToken)
	rec := httptest.NewRecorder()
	app.ServeHTTP(rec, req)
	if rec.Code != http.StatusOK {
		t.Fatalf("POST /api/overlay/token with empty body: %d %s", rec.Code, rec.Body.String())
	}
	var created map[string]any
	if err := json.Unmarshal(rec.Body.Bytes(), &created); err != nil {
		t.Fatal(err)
	}
	firstToken, _ := created["token"].(string)
	if created["active"] != true || !strings.HasPrefix(firstToken, "ov-") {
		t.Fatalf("unexpected created token response: %v", created)
	}

	// Non-rotating POST returns the same active token.
	status, same := request(t, app, "POST", "/api/overlay/token", adminToken, map[string]any{"rotate": false})
	if status != http.StatusOK || same["token"] != firstToken {
		t.Fatalf("non-rotating POST changed token: %d %v", status, same)
	}

	// Rotating POST issues a new token.
	status, rotated := request(t, app, "POST", "/api/overlay/token", adminToken, map[string]any{"rotate": true})
	secondToken, _ := rotated["token"].(string)
	if status != http.StatusOK || secondToken == "" || secondToken == firstToken {
		t.Fatalf("rotating POST did not change token: %d %v", status, rotated)
	}

	// DELETE revokes token.
	status, revoked := request(t, app, "DELETE", "/api/overlay/token", adminToken, nil)
	if status != http.StatusOK || revoked["active"] != false {
		t.Fatalf("DELETE /api/overlay/token failed: %d %v", status, revoked)
	}
	status, after := request(t, app, "GET", "/api/overlay/token", adminToken, nil)
	if status != http.StatusOK || after["active"] != false {
		t.Fatalf("GET after revoke: %d %v", status, after)
	}
}

func TestOverlayRejectsMissingOrInvalidToken(t *testing.T) {
	app := testApp(t, t.TempDir())
	server := httptest.NewServer(app)
	defer server.Close()
	wsBase := "ws" + strings.TrimPrefix(server.URL, "http")

	for _, suffix := range []string{"/ws/overlay", "/ws/overlay?token=ov-invalid"} {
		_, resp, err := websocket.DefaultDialer.Dial(wsBase+suffix, nil)
		if err == nil {
			t.Fatalf("expected %s to fail", suffix)
		}
		if resp == nil || resp.StatusCode != http.StatusUnauthorized {
			t.Fatalf("expected 401 for %s, got resp=%v err=%v", suffix, resp, err)
		}
	}
}

func TestOverlayReceivesLiveCaptionsWithoutAudioLeak(t *testing.T) {
	app := testApp(t, t.TempDir())
	server := httptest.NewServer(app)
	defer server.Close()
	wsBase := "ws" + strings.TrimPrefix(server.URL, "http")

	adminToken := app.issueToken()
	status, created := request(t, app, "POST", "/api/overlay/token", adminToken, map[string]any{})
	if status != http.StatusOK {
		t.Fatalf("create overlay token: %d %v", status, created)
	}
	overlayToken := created["token"].(string)

	overlayWS, _, err := websocket.DefaultDialer.Dial(wsBase+"/ws/overlay?token="+overlayToken, nil)
	if err != nil {
		t.Fatalf("dial /ws/overlay: %v", err)
	}
	defer overlayWS.Close()
	_ = overlayWS.SetReadDeadline(time.Now().Add(4 * time.Second))

	var hello overlayEvent
	if err := overlayWS.ReadJSON(&hello); err != nil || hello.Type != "overlay_connected" {
		t.Fatalf("expected overlay_connected, got %+v err=%v", hello, err)
	}

	// Run a real demo /ws/translate session that produces source_done, translation_done, and audio.
	_, admitted := request(t, app, "POST", "/api/consumer/ws/session", adminToken, map[string]string{"provider": "demo"})
	txWS, _, err := websocket.DefaultDialer.Dial(wsBase+"/ws/translate", nil)
	if err != nil {
		t.Fatalf("dial /ws/translate: %v", err)
	}
	defer txWS.Close()
	_ = txWS.SetReadDeadline(time.Now().Add(4 * time.Second))

	if err := txWS.WriteJSON(map[string]any{
		"type":            "start",
		"provider":        "demo",
		"sessionId":       admitted["sessionId"],
		"ticket":          admitted["ticket"],
		"sourceLanguage":  "zh",
		"targetLanguages": []string{"en"},
	}); err != nil {
		t.Fatal(err)
	}
	var startAck core.Event
	if err := txWS.ReadJSON(&startAck); err != nil || startAck.Type != "session_started" {
		t.Fatalf("start ack: %+v %v", startAck, err)
	}

	for range 36 {
		if err := txWS.WriteMessage(websocket.BinaryMessage, make([]byte, 1000)); err != nil {
			t.Fatal(err)
		}
	}
	if err := txWS.WriteJSON(map[string]string{"type": "stop"}); err != nil {
		t.Fatal(err)
	}

	seen := map[string]int{}
	for {
		_, raw, err := overlayWS.ReadMessage()
		if err != nil {
			t.Fatalf("read overlay event: %v (seen=%v)", err, seen)
		}
		if bytes.Contains(raw, []byte(`"audio"`)) {
			t.Fatalf("overlay leaked audio field: %s", string(raw))
		}
		var ev overlayEvent
		if err := json.Unmarshal(raw, &ev); err != nil {
			t.Fatal(err)
		}
		if ev.Type == "audio" || ev.Type == "audio_config" {
			t.Fatalf("overlay received forbidden event type: %+v", ev)
		}
		seen[ev.Type]++
		if ev.Type == "state" && ev.State == "finished" {
			break
		}
	}

	for _, want := range []string{"session_started", "source_done", "translation_done", "state"} {
		if seen[want] == 0 {
			t.Fatalf("overlay missed %q event: seen=%v", want, seen)
		}
	}

	// Late-joining subscriber must receive replayed captions immediately.
	lateWS, _, err := websocket.DefaultDialer.Dial(wsBase+"/ws/overlay?token="+overlayToken, nil)
	if err != nil {
		t.Fatalf("dial late /ws/overlay: %v", err)
	}
	defer lateWS.Close()
	_ = lateWS.SetReadDeadline(time.Now().Add(3 * time.Second))

	replayedTranslation := false
	for range 10 {
		var ev overlayEvent
		if err := lateWS.ReadJSON(&ev); err != nil {
			t.Fatalf("read replayed event: %v", err)
		}
		if ev.Type == "translation_done" && ev.Text != "" {
			replayedTranslation = true
		}
		if ev.Type == "state" && ev.State == "finished" {
			break
		}
	}
	if !replayedTranslation {
		t.Fatal("late-joining overlay subscriber did not receive replayed translation")
	}
}

type multiLangOverlayProvider struct{}

func (multiLangOverlayProvider) Name() string { return "multi-lang-overlay" }
func (multiLangOverlayProvider) Ready() bool  { return true }
func (multiLangOverlayProvider) Run(_ context.Context, cfg core.SessionConfig, input <-chan []byte, out chan<- core.Event) error {
	for range input {
	}
	out <- core.Event{Type: "source_done", Text: "大家好", SegmentID: "s1", SegmentText: "大家好"}
	text := "Hello everyone"
	if cfg.TargetLanguage == "ja" {
		text = "みなさん、こんにちは"
	}
	out <- core.Event{Type: "translation_done", Text: text, SegmentID: "s1", SegmentText: text}
	return nil
}

func TestOverlayLanguageFilterAndRevokeDisconnect(t *testing.T) {
	app := testApp(t, t.TempDir())
	app.providers["demo"] = multiLangOverlayProvider{}
	server := httptest.NewServer(app)
	defer server.Close()
	wsBase := "ws" + strings.TrimPrefix(server.URL, "http")

	adminToken := app.issueToken()
	_, created := request(t, app, "POST", "/api/overlay/token", adminToken, map[string]any{})
	overlayToken := created["token"].(string)

	jaWS, _, err := websocket.DefaultDialer.Dial(wsBase+"/ws/overlay?token="+overlayToken+"&lang=ja", nil)
	if err != nil {
		t.Fatal(err)
	}
	defer jaWS.Close()
	_ = jaWS.SetReadDeadline(time.Now().Add(4 * time.Second))

	var hello overlayEvent
	if err := jaWS.ReadJSON(&hello); err != nil || hello.Type != "overlay_connected" {
		t.Fatalf("expected overlay_connected, got %+v %v", hello, err)
	}

	_, admitted := request(t, app, "POST", "/api/consumer/ws/session", adminToken, map[string]string{"provider": "demo"})
	txWS, _, err := websocket.DefaultDialer.Dial(wsBase+"/ws/translate", nil)
	if err != nil {
		t.Fatal(err)
	}
	defer txWS.Close()
	_ = txWS.SetReadDeadline(time.Now().Add(4 * time.Second))

	_ = txWS.WriteJSON(map[string]any{
		"type":            "start",
		"provider":        "demo",
		"sessionId":       admitted["sessionId"],
		"ticket":          admitted["ticket"],
		"sourceLanguage":  "zh",
		"targetLanguages": []string{"en", "ja"},
	})
	_ = txWS.WriteJSON(map[string]string{"type": "stop"})

	gotJa := false
	for {
		var ev overlayEvent
		if err := jaWS.ReadJSON(&ev); err != nil {
			t.Fatal(err)
		}
		if ev.Type == "translation_done" {
			if ev.TargetLanguage != "ja" {
				t.Fatalf("lang=ja subscriber received %q translation: %+v", ev.TargetLanguage, ev)
			}
			gotJa = true
		}
		if ev.Type == "state" && ev.State == "finished" {
			break
		}
	}
	if !gotJa {
		t.Fatal("lang=ja subscriber did not receive Japanese translation")
	}

	// Revoking the token must immediately close the connected overlay socket with code 4001.
	if status, _ := request(t, app, "DELETE", "/api/overlay/token", adminToken, nil); status != http.StatusOK {
		t.Fatalf("DELETE /api/overlay/token failed: %d", status)
	}
	_ = jaWS.SetReadDeadline(time.Now().Add(2 * time.Second))
	_, _, err = jaWS.ReadMessage()
	if !websocket.IsCloseError(err, overlayCloseRevoked) {
		t.Fatalf("expected close code %d after revoke, got %v", overlayCloseRevoked, err)
	}
}

func TestOverlayRoutesAndSolutionsHTMLParity(t *testing.T) {
	app := testApp(t, t.TempDir())
	for _, path := range []string{"/overlay", "/api/overlay"} {
		req := httptest.NewRequest("GET", path, nil)
		rec := httptest.NewRecorder()
		app.ServeHTTP(rec, req)
		if rec.Code != http.StatusOK {
			t.Fatalf("GET %s: got %d, want 200", path, rec.Code)
		}
		if ct := rec.Header().Get("Content-Type"); !strings.Contains(ct, "text/html") {
			t.Fatalf("GET %s content-type: %q", path, ct)
		}
		if !bytes.Equal(rec.Body.Bytes(), overlayHTML) {
			t.Fatalf("GET %s body did not match embedded overlay.html", path)
		}
	}

	solutionsPath := filepath.Join("..", "..", "solutions", "livestream", "obs-overlay", "index.html")
	solutionsHTML, err := os.ReadFile(solutionsPath)
	if err != nil {
		t.Fatalf("read %s: %v", solutionsPath, err)
	}
	if !bytes.Equal(solutionsHTML, overlayHTML) {
		t.Fatalf("%s diverged from backend/community/overlay.html; keep them identical", solutionsPath)
	}
}

func TestOverlayKeepsSpacesInStreamedTranslationTokens(t *testing.T) {
	// Luna streams English as tokens such as "Hello", " everyone,", " ", "welcome".
	tokens := []string{"Hello", " everyone,", " ", "welcome"}
	var got strings.Builder
	for _, token := range tokens {
		ev, ok := overlayEventFromCore("s1", core.Event{Type: "translation_delta", TargetLanguage: "en", Text: token})
		if !ok {
			t.Fatalf("translation_delta %q was dropped", token)
		}
		got.WriteString(ev.Text)
	}
	if got.String() != "Hello everyone, welcome" {
		t.Fatalf("overlay text = %q, want %q", got.String(), "Hello everyone, welcome")
	}

	if _, ok := overlayEventFromCore("s1", core.Event{Type: "translation_delta", TargetLanguage: "en"}); ok {
		t.Fatal("an empty translation_delta should still be dropped")
	}
	if _, ok := overlayEventFromCore("s1", core.Event{Type: "translation_done", TargetLanguage: "en", Text: " "}); ok {
		t.Fatal("a blank translation_done should still be dropped")
	}

}

func TestOverlayForwardsReplacedSegments(t *testing.T) {
	ev, ok := overlayEventFromCore("s1", core.Event{Type: "source_done", Text: "Alpha beta. Gamma.", SegmentID: "seg", ReplaceSegmentIDs: []string{"seg-cap1"}})
	if !ok {
		t.Fatal("corrected segment was dropped")
	}
	raw, err := json.Marshal(ev)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(raw), `"replaceSegmentIds":["seg-cap1"]`) {
		t.Fatalf("overlay cannot remove the corrected segment: %s", raw)
	}
}

func TestOverlayShowsEachSourceLineOnceForMultiTargetSessions(t *testing.T) {
	hub := newOverlayHub()
	all, _, err := hub.subscribe("")
	if err != nil {
		t.Fatal(err)
	}
	ja, _, err := hub.subscribe("ja")
	if err != nil {
		t.Fatal(err)
	}
	hub.publish(overlayEvent{Type: "session_started", SessionID: "s1", SourceLanguage: "zh", TargetLanguages: []string{"en", "ja"}})
	// Each target-language worker reports the same recognised source sentence.
	for _, lang := range []string{"en", "ja"} {
		hub.publish(overlayEvent{Type: "source_done", SessionID: "s1", TargetLanguage: lang, Text: "大家好"})
		hub.publish(overlayEvent{Type: "translation_done", SessionID: "s1", TargetLanguage: lang, Text: "hello " + lang})
	}

	count := func(sub *overlaySub) (sources, translations int) {
		for {
			select {
			case ev := <-sub.ch:
				switch ev.Type {
				case "source_done":
					sources++
				case "translation_done":
					translations++
				}
			default:
				return
			}
		}
	}
	if sources, translations := count(all); sources != 1 || translations != 2 {
		t.Fatalf("overlay without lang: %d source lines, %d translations; want 1 and 2", sources, translations)
	}
	if sources, translations := count(ja); sources != 1 || translations != 1 {
		t.Fatalf("overlay with lang=ja: %d source lines, %d translations; want 1 and 1", sources, translations)
	}

	_, replay, err := hub.subscribe("")
	if err != nil {
		t.Fatal(err)
	}
	replayed := 0
	for _, ev := range replay {
		if ev.Type == "source_done" {
			replayed++
		}
	}
	if replayed != 1 {
		t.Fatalf("replay holds %d source lines, want 1", replayed)
	}
}

func drainOverlaySub(sub *overlaySub) []overlayEvent {
	var out []overlayEvent
	for {
		select {
		case ev := <-sub.ch:
			out = append(out, ev)
		default:
			return out
		}
	}
}

func TestOverlayConcurrentSessionsAreIsolated(t *testing.T) {
	hub := newOverlayHub()
	unpinned, _, err := hub.subscribe("")
	if err != nil {
		t.Fatal(err)
	}
	pinnedS2, _, err := hub.subscribeSession("", "s2")
	if err != nil {
		t.Fatal(err)
	}
	pinnedS1Ja, _, err := hub.subscribeSession("ja", "s1")
	if err != nil {
		t.Fatal(err)
	}

	// Start two concurrent sessions with different target languages.
	hub.publish(overlayEvent{Type: "session_started", SessionID: "s1", SourceLanguage: "zh", TargetLanguages: []string{"en", "ja"}})
	hub.publish(overlayEvent{Type: "session_started", SessionID: "s2", SourceLanguage: "en", TargetLanguages: []string{"fr", "de"}})

	// Both sessions emit source_* from every worker; each must deduplicate using its own sourceLanguage.
	for _, lang := range []string{"en", "ja"} {
		hub.publish(overlayEvent{Type: "source_done", SessionID: "s1", TargetLanguage: lang, Text: "S1 原文"})
		hub.publish(overlayEvent{Type: "translation_done", SessionID: "s1", TargetLanguage: lang, Text: "s1-" + lang})
	}
	for _, lang := range []string{"fr", "de"} {
		hub.publish(overlayEvent{Type: "source_done", SessionID: "s2", TargetLanguage: lang, Text: "S2 source"})
		hub.publish(overlayEvent{Type: "translation_done", SessionID: "s2", TargetLanguage: lang, Text: "s2-" + lang})
	}

	// Unpinned subscriber attached to s1 must never receive s2 events.
	s1Events := drainOverlaySub(unpinned)
	s1Sources, s1Translations := 0, 0
	for _, ev := range s1Events {
		if ev.SessionID != "s1" {
			t.Fatalf("unpinned subscriber attached to s1 received %q event: %+v", ev.SessionID, ev)
		}
		if ev.Type == "source_done" {
			s1Sources++
		}
		if ev.Type == "translation_done" {
			s1Translations++
		}
	}
	if s1Sources != 1 || s1Translations != 2 {
		t.Fatalf("s1 unpinned got %d sources, %d translations; want 1 and 2", s1Sources, s1Translations)
	}

	// Pinned s2 subscriber receives only s2 events with deduplicated source.
	s2Events := drainOverlaySub(pinnedS2)
	s2Sources, s2Translations := 0, 0
	for _, ev := range s2Events {
		if ev.SessionID != "s2" {
			t.Fatalf("pinned s2 subscriber received %q event: %+v", ev.SessionID, ev)
		}
		if ev.Type == "source_done" {
			s2Sources++
		}
		if ev.Type == "translation_done" {
			s2Translations++
		}
	}
	if s2Sources != 1 || s2Translations != 2 {
		t.Fatalf("pinned s2 got %d sources, %d translations; want 1 and 2", s2Sources, s2Translations)
	}

	// Pinned s1 + lang=ja gets only s1's source and ja translation.
	s1JaEvents := drainOverlaySub(pinnedS1Ja)
	jaSources, jaTranslations := 0, 0
	for _, ev := range s1JaEvents {
		if ev.SessionID != "s1" {
			t.Fatalf("pinned s1+ja received %q event: %+v", ev.SessionID, ev)
		}
		if ev.Type == "source_done" {
			jaSources++
		}
		if ev.Type == "translation_done" {
			if ev.TargetLanguage != "ja" {
				t.Fatalf("pinned s1+ja received lang=%q: %+v", ev.TargetLanguage, ev)
			}
			jaTranslations++
		}
	}
	if jaSources != 1 || jaTranslations != 1 {
		t.Fatalf("pinned s1+ja got %d sources, %d translations; want 1 and 1", jaSources, jaTranslations)
	}

	// Flood s1's English stream with > overlayReplayCap deltas; ja replay must survive intact.
	for i := range overlayReplayCap + 4 {
		hub.publish(overlayEvent{Type: "translation_delta", SessionID: "s1", TargetLanguage: "en", Text: strings.Repeat("x", i+1)})
	}
	_ = drainOverlaySub(unpinned)
	_, jaReplay, err := hub.subscribeSession("ja", "s1")
	if err != nil {
		t.Fatal(err)
	}
	sawStarted, sawJa := false, false
	for _, ev := range jaReplay {
		if ev.SessionID != "s1" {
			t.Fatalf("s1 ja replay leaked session %q", ev.SessionID)
		}
		if ev.Type == "session_started" {
			sawStarted = true
		}
		if ev.Type == "translation_done" && ev.TargetLanguage == "ja" {
			sawJa = true
		}
	}
	if !sawStarted || !sawJa {
		t.Fatalf("s1 ja replay missing session_started=%v or ja=%v (replay=%+v)", sawStarted, sawJa, jaReplay)
	}

	// Replay for s2 must still exist and stay isolated from s1.
	_, s2Replay, err := hub.subscribeSession("", "s2")
	if err != nil {
		t.Fatal(err)
	}
	if len(s2Replay) == 0 {
		t.Fatal("expected non-empty replay for s2")
	}
	for _, ev := range s2Replay {
		if ev.SessionID != "s2" {
			t.Fatalf("s2 replay leaked session %q", ev.SessionID)
		}
	}

	// Finishing s1 keeps unpinned from absorbing mid-flight s2 deltas, then lets s3 attach.
	hub.publish(overlayEvent{Type: "state", SessionID: "s1", State: "finished"})
	hub.publish(overlayEvent{Type: "translation_delta", SessionID: "s2", TargetLanguage: "fr", Text: "mid-flight"})
	hub.publish(overlayEvent{Type: "session_started", SessionID: "s3", SourceLanguage: "zh", TargetLanguages: []string{"en"}})
	after := drainOverlaySub(unpinned)
	if len(after) != 2 || after[0].SessionID != "s1" || after[0].State != "finished" || after[1].SessionID != "s3" || after[1].Type != "session_started" {
		t.Fatalf("unexpected transition events for unpinned subscriber: %+v", after)
	}
}

type blockingOverlayProvider struct {
	ready chan struct{}
}

func (p blockingOverlayProvider) Name() string { return "blocking-overlay" }
func (p blockingOverlayProvider) Ready() bool  { return true }
func (p blockingOverlayProvider) Run(ctx context.Context, _ core.SessionConfig, _ <-chan []byte, out chan<- core.Event) error {
	if p.ready != nil {
		select {
		case p.ready <- struct{}{}:
		default:
		}
	}
	<-ctx.Done()
	return ctx.Err()
}

func startOverlayTestSession(t *testing.T, app *App, wsBase, adminToken string) (*websocket.Conn, string) {
	t.Helper()
	_, admitted := request(t, app, "POST", "/api/consumer/ws/session", adminToken, map[string]string{"provider": "demo"})
	txWS, _, err := websocket.DefaultDialer.Dial(wsBase+"/ws/translate", nil)
	if err != nil {
		t.Fatalf("dial /ws/translate: %v", err)
	}
	_ = txWS.SetReadDeadline(time.Now().Add(4 * time.Second))
	sessionID := admitted["sessionId"].(string)
	if err := txWS.WriteJSON(map[string]any{
		"type":            "start",
		"provider":        "demo",
		"sessionId":       sessionID,
		"ticket":          admitted["ticket"],
		"sourceLanguage":  "zh",
		"targetLanguages": []string{"en"},
	}); err != nil {
		t.Fatal(err)
	}
	var ack core.Event
	if err := txWS.ReadJSON(&ack); err != nil || ack.Type != "session_started" {
		t.Fatalf("start ack: %+v err=%v", ack, err)
	}
	return txWS, sessionID
}

func readOverlayTerminalState(t *testing.T, ws *websocket.Conn, wantSession, wantState string) {
	t.Helper()
	_ = ws.SetReadDeadline(time.Now().Add(4 * time.Second))
	for {
		var ev overlayEvent
		if err := ws.ReadJSON(&ev); err != nil {
			t.Fatalf("waiting for terminal state %q on %q: %v", wantState, wantSession, err)
		}
		if ev.Type == "state" {
			if ev.SessionID != wantSession || ev.State != wantState {
				t.Fatalf("got state event %+v, want session=%q state=%q", ev, wantSession, wantState)
			}
			return
		}
	}
}

func TestOverlayTerminalStatesOnCancelDisconnectAndTimeout(t *testing.T) {
	app := testApp(t, t.TempDir())
	app.providers["demo"] = blockingOverlayProvider{}
	server := httptest.NewServer(app)
	defer server.Close()
	wsBase := "ws" + strings.TrimPrefix(server.URL, "http")

	adminToken := app.issueToken()
	_, created := request(t, app, "POST", "/api/overlay/token", adminToken, map[string]any{})
	overlayToken := created["token"].(string)

	dialOverlay := func(extraQuery string) *websocket.Conn {
		ws, _, err := websocket.DefaultDialer.Dial(wsBase+"/ws/overlay?token="+overlayToken+extraQuery, nil)
		if err != nil {
			t.Fatalf("dial /ws/overlay: %v", err)
		}
		_ = ws.SetReadDeadline(time.Now().Add(4 * time.Second))
		var hello overlayEvent
		if err := ws.ReadJSON(&hello); err != nil || hello.Type != "overlay_connected" {
			t.Fatalf("expected overlay_connected, got %+v err=%v", hello, err)
		}
		return ws
	}

	t.Run("cancel", func(t *testing.T) {
		txWS, sid := startOverlayTestSession(t, app, wsBase, adminToken)
		defer txWS.Close()
		ovWS := dialOverlay("&sessionId=" + sid)
		defer ovWS.Close()
		if err := txWS.WriteJSON(map[string]string{"type": "cancel"}); err != nil {
			t.Fatal(err)
		}
		readOverlayTerminalState(t, ovWS, sid, "cancelled")
	})

	t.Run("disconnect", func(t *testing.T) {
		txWS, sid := startOverlayTestSession(t, app, wsBase, adminToken)
		ovWS := dialOverlay("&sessionId=" + sid)
		defer ovWS.Close()
		_ = txWS.Close()
		readOverlayTerminalState(t, ovWS, sid, "disconnected")
	})

	t.Run("finish-timeout", func(t *testing.T) {
		prev := finishTimeout
		finishTimeout = 50 * time.Millisecond
		t.Cleanup(func() { finishTimeout = prev })

		txWS, sid := startOverlayTestSession(t, app, wsBase, adminToken)
		defer txWS.Close()
		ovWS := dialOverlay("&sessionId=" + sid)
		defer ovWS.Close()
		if err := txWS.WriteJSON(map[string]string{"type": "stop"}); err != nil {
			t.Fatal(err)
		}
		readOverlayTerminalState(t, ovWS, sid, "timeout")
	})

	t.Run("session-timeout", func(t *testing.T) {
		prev := sessionTimeout
		sessionTimeout = 60 * time.Millisecond
		t.Cleanup(func() { sessionTimeout = prev })

		txWS, sid := startOverlayTestSession(t, app, wsBase, adminToken)
		defer txWS.Close()
		ovWS := dialOverlay("&sessionId=" + sid)
		defer ovWS.Close()
		readOverlayTerminalState(t, ovWS, sid, "timeout")
	})
}
