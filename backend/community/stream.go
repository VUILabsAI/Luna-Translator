package community

import (
	"bytes"
	"context"
	"encoding/base64"
	"encoding/binary"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log"
	"math"
	"net"
	"net/http"
	"os"
	"path/filepath"
	"regexp"
	"simultrans/core"
	"simultrans/providers/local"
	"simultrans/providers/lunapublic"
	"slices"
	"strings"
	"sync"
	"sync/atomic"
	"time"

	"github.com/gorilla/websocket"
)

var safeID = regexp.MustCompile(`^cs-[a-f0-9]{48}$`)
var safeKind = regexp.MustCompile(`^(input|output-[a-z]{2,3})$`)
var asrReconnect = regexp.MustCompile(`正在自动重连\s*[（(]\s*[0-9]+\s*/\s*[0-9]+\s*[)）]`)
var commonTargetLanguages = []string{"zh", "en", "ja", "ko", "de", "fr", "ru", "pt", "es", "it", "ar", "id", "vi", "th", "ms", "ur", "tr", "sw"}

func sourceLanguagesForProvider(provider string) []string {
	switch provider {
	case "aliyun":
		return []string{"zh", "en", "de", "es", "it", "sv", "fr", "nl", "da"}
	case "openai":
		return []string{"zh", "en", "ja", "ko", "de", "fr", "ru", "pt", "es", "it", "ar", "id", "vi", "th", "tr", "nl", "sv", "da"}
	case "gemini":
		return []string{"zh", "en", "ja", "ko", "de", "fr", "ru", "pt", "es", "it", "ar", "id", "vi", "th", "ms", "ur", "tr", "sw", "nl", "sv", "da"}
	case "luna":
		return []string{"zh", "en", "ja", "ko", "pt", "de", "fr", "ru", "es", "it", "ms", "yue", "id", "th"}
	case "local":
		return []string{"zh", "en", "ja", "ko", "yue"}
	case "demo":
		return []string{"zh", "en"}
	default:
		return nil
	}
}

func targetLanguagesForProvider(provider string) []string {
	switch provider {
	case "luna":
		return append(slices.Clone(commonTargetLanguages), "yue")
	case "aliyun", "openai", "gemini", "demo", "local":
		return commonTargetLanguages
	default:
		return nil
	}
}

func targetSupportsAudio(provider, language string) bool {
	return provider != "aliyun" || language != "sw"
}

type startFrame struct {
	Type, SessionID, Ticket, Provider, SourceLanguage, Voice string
	TargetLanguages                                          []string
	VoiceClone                                               bool
	Conversation                                             *conversationStartFrame `json:"conversation,omitempty"`
}
type packet struct {
	kind int
	data []byte
	err  error
}

type providerInput struct {
	audio chan []byte
	done  chan struct{}
}

func providerError(err error) core.Event {
	switch err {
	case local.ErrSTT, local.ErrLLM, local.ErrTTS:
		return core.Event{Type: "error", Code: "local_endpoint_error", Error: err.Error()}
	}
	var networkError *net.OpError
	if errors.As(err, &networkError) || errors.Is(err, io.EOF) || errors.Is(err, io.ErrUnexpectedEOF) ||
		websocket.IsCloseError(err, websocket.CloseAbnormalClosure, websocket.CloseGoingAway) {
		return core.Event{Type: "error", Code: "provider_network_error", Error: "The translation service connection was interrupted. Please try again."}
	}
	return core.Event{Type: "error", Code: "provider_error", Error: "The translation service returned an error. Please try again."}
}

const (
	maxPreAuthGlobal      = 32
	maxPreAuthPerIP       = 12
	preAuthReadLimitBytes = 8 << 10
	preAuthReadTimeout    = 5 * time.Second
)

func clientIP(r *http.Request) string {
	host, _, err := net.SplitHostPort(strings.TrimSpace(r.RemoteAddr))
	if err == nil && host != "" {
		return host
	}
	return strings.TrimSpace(r.RemoteAddr)
}

func (a *App) hasValidQueryTicket(key string) bool {
	if key == "" {
		return false
	}
	now := time.Now()
	a.mu.Lock()
	defer a.mu.Unlock()
	t, ok := a.tickets[key]
	return ok && !now.After(t.Expires)
}

func (a *App) acquirePreAuth(ip string) (func(), bool) {
	a.mu.Lock()
	defer a.mu.Unlock()
	if a.preAuthTotal >= maxPreAuthGlobal || a.preAuthByIP[ip] >= maxPreAuthPerIP {
		return nil, false
	}
	a.preAuthTotal++
	a.preAuthByIP[ip]++
	var once sync.Once
	return func() {
		once.Do(func() {
			a.mu.Lock()
			a.preAuthTotal--
			if a.preAuthByIP[ip] <= 1 {
				delete(a.preAuthByIP, ip)
			} else {
				a.preAuthByIP[ip]--
			}
			a.mu.Unlock()
		})
	}, true
}

func (a *App) translate(w http.ResponseWriter, r *http.Request) {
	qTicket := strings.TrimSpace(r.URL.Query().Get("ticket"))
	releasePreAuth := func() {}
	if qTicket != "" {
		if !a.hasValidQueryTicket(qTicket) {
			problem(w, 401, "Invalid or expired session ticket")
			return
		}
	} else {
		var ok bool
		releasePreAuth, ok = a.acquirePreAuth(clientIP(r))
		if !ok {
			problem(w, 429, "Too many pending connections")
			return
		}
	}
	defer releasePreAuth()

	ws, release := a.sockets.upgrade(w, r)
	if ws == nil {
		return
	}
	defer release()
	ws.SetReadLimit(preAuthReadLimitBytes)
	_ = ws.SetReadDeadline(time.Now().Add(preAuthReadTimeout))
	var frame startFrame
	if ws.ReadJSON(&frame) != nil || frame.Type != "start" {
		_ = ws.WriteJSON(core.Event{Type: "error", Error: "A start frame is required"})
		return
	}
	if qTicket != "" && frame.Ticket != qTicket {
		_ = ws.WriteJSON(core.Event{Type: "error", Error: "Invalid or expired session ticket"})
		return
	}
	a.mu.Lock()
	t, ok := a.tickets[frame.Ticket]
	delete(a.tickets, frame.Ticket)
	a.mu.Unlock()
	releasePreAuth()
	if !ok || time.Now().After(t.Expires) || t.Session != frame.SessionID || t.Provider != frame.Provider {
		_ = ws.WriteJSON(core.Event{Type: "error", Error: "Invalid or expired session ticket"})
		return
	}
	if frame.Provider == "local" && (len(frame.TargetLanguages) != 1 || frame.VoiceClone) {
		_ = ws.WriteJSON(core.Event{Type: "error", Error: "Local mode requires one target and no voice cloning."})
		return
	}
	var convCtrl *conversationTurnState
	if frame.Conversation != nil {
		if frame.Provider == "luna" {
			if !a.lunaBilingual.Ready() {
				_ = ws.WriteJSON(core.Event{Type: "error", Error: "Bilingual conversation API is not configured"})
				return
			}
		} else if !(frame.Provider == "demo" && a.cfg.Demo) {
			_ = ws.WriteJSON(core.Event{Type: "error", Error: "Auto-detect conversation is only supported with Luna or demo"})
			return
		}
		if !isValidBilingualPair(frame.Conversation.Top, frame.Conversation.Bottom) ||
			len(frame.TargetLanguages) != 2 ||
			!slices.Contains(frame.TargetLanguages, "zh") ||
			!slices.Contains(frame.TargetLanguages, "en") ||
			!slices.Contains([]string{"auto", "zh", "en"}, frame.SourceLanguage) {
			_ = ws.WriteJSON(core.Event{Type: "error", Error: "Invalid bilingual conversation language selection"})
			return
		}
		convCtrl = newConversationTurnState(frame.Conversation)
	} else {
		if !slices.Contains(sourceLanguagesForProvider(frame.Provider), frame.SourceLanguage) || len(frame.TargetLanguages) == 0 || len(frame.TargetLanguages) > 3 {
			_ = ws.WriteJSON(core.Event{Type: "error", Error: "Invalid language selection"})
			return
		}
		seen := map[string]bool{}
		supportedTargets := targetLanguagesForProvider(frame.Provider)
		for _, lang := range frame.TargetLanguages {
			if !slices.Contains(supportedTargets, lang) || seen[lang] {
				_ = ws.WriteJSON(core.Event{Type: "error", Error: "Invalid target language"})
				return
			}
			seen[lang] = true
		}
	}
	select {
	case a.slots <- struct{}{}:
		defer func() { <-a.slots }()
	default:
		_ = ws.WriteJSON(core.Event{Type: "error", Code: "session_capacity", Error: "This deployment is at session capacity"})
		_ = ws.WriteControl(websocket.CloseMessage, websocket.FormatCloseMessage(websocket.CloseTryAgainLater, "session capacity"), time.Now().Add(2*time.Second))
		return
	}
	a.mu.Lock()
	a.active[frame.SessionID] = true
	a.mu.Unlock()
	defer func() {
		a.mu.Lock()
		delete(a.active, frame.SessionID)
		a.mu.Unlock()
	}()
	ws.SetReadLimit(1 << 20)
	// The context below ends the session and closes the socket. A read deadline
	// of the same length would race with it and look like a lost connection.
	_ = ws.SetReadDeadline(time.Time{})
	// This deadline is only a last resort. At timeLimit the input ends, and
	// providers then have finishTimeout to complete, as after Stop.
	ctx, cancel := context.WithTimeout(r.Context(), sessionTimeout+finishTimeout+time.Second)
	defer cancel()
	startedAt := time.Now()
	timeLimit := time.After(sessionTimeout)
	go func() { <-ctx.Done(); _ = ws.Close() }()
	incoming := make(chan packet, 16)
	go func() {
		for {
			kind, data, e := ws.ReadMessage()
			select {
			case incoming <- packet{kind, data, e}:
			case <-ctx.Done():
				return
			}
			if e != nil {
				return
			}
		}
	}()
	type relayEvent struct {
		event  core.Event
		origin string
		raw    map[string]any
	}
	events := make(chan relayEvent, 128)
	done := make(chan struct{})
	var workers sync.WaitGroup
	var inputs []providerInput
	// The optional ASR only adds the source transcript, so it has its own
	// context: when it stalls it is given up and the translation goes on.
	var asrInput *providerInput
	asrCtx, cancelASR := context.WithCancel(ctx)
	defer cancelASR()
	giveUpASR := func() {
		log.Printf("community session %s: %s stalled and was stopped", frame.SessionID, a.asr.Name())
		cancelASR()
	}
	var inputBytes atomic.Int64
	provider := a.providers[frame.Provider]
	run := func(p core.Provider, language string, asr bool) {
		ctx, input := ctx, providerInput{audio: make(chan []byte, 64), done: make(chan struct{})}
		if asr {
			ctx, input.audio = asrCtx, make(chan []byte, asrInputChunks)
			asrInput = &input
		} else {
			inputs = append(inputs, input)
			workers.Add(1)
		}
		go func() {
			if !asr {
				defer workers.Done()
			}
			defer close(input.done)
			local := make(chan core.Event, 64)
			segCap := newSegmentCap(a.cfg.MaxSegmentSeconds)
			ended := make(chan error, 1)
			go func() {
				ended <- p.Run(ctx, core.SessionConfig{
					SessionID: frame.SessionID, SourceLanguage: frame.SourceLanguage, TargetLanguage: language,
					Voice: frame.Voice, VoiceClone: frame.VoiceClone,
					TextOnly: !asr && !targetSupportsAudio(frame.Provider, language),
				}, input.audio, local)
			}()
			forward := func(e core.Event, err error) {
				if asr && !strings.HasPrefix(e.Type, "source_") && e.Type != "error" && e.Type != "asr_error" {
					return
				}
				if err != nil {
					log.Printf("community provider %s failed (%T)", p.Name(), err)
				}
				if e.Type == "asr_error" || (asr && e.Type == "error") {
					e = core.Event{Type: "asr_error", Error: asrReconnect.FindString(e.Error)}
				} else if e.Type == "error" {
					e = providerError(err)
				}
				e.TargetLanguage = language
				out := []core.Event{e}
				if strings.HasPrefix(e.Type, "source_") {
					out = segCap.process(e, inputBytes.Load()/inputBytesPerMs)
				}
				origin := "primary"
				if asr {
					origin = "asr"
				}
				for _, o := range out {
					select {
					case events <- relayEvent{event: o, origin: origin}:
					case <-ctx.Done():
						return
					}
				}
			}
			for {
				select {
				case <-ctx.Done():
					return
				case e := <-local:
					forward(e, nil)
				case err := <-ended:
					for {
						select {
						case e := <-local:
							forward(e, nil)
						default:
							if err != nil && ctx.Err() == nil {
								forward(core.Event{Type: "error"}, err)
							}
							return
						}
					}
				}
			}
		}()
	}
	if convCtrl != nil {
		input := providerInput{audio: make(chan []byte, 64), done: make(chan struct{})}
		inputs = append(inputs, input)
		workers.Add(1)
		go func() {
			defer workers.Done()
			defer close(input.done)
			suppressed := map[string]bool{}
			emit := func(ev lunapublic.BilingualEvent) bool {
				if ev.Event.Type == "utterance_side" {
					detectedSide := convCtrl.sideForLanguage(ev.SourceLanguage)
					mode, locked, rev := convCtrl.current()
					if mode == "manual" && locked != "" && locked != detectedSide {
						suppressed[ev.Event.UtteranceID] = true
						return true
					}
					method := "audio"
					if mode == "manual" {
						method = "manual"
					}
					select {
					case events <- relayEvent{
						origin: "primary",
						raw: map[string]any{
							"type":           "utterance_side",
							"utteranceId":    ev.Event.UtteranceID,
							"side":           detectedSide,
							"sourceLanguage": ev.SourceLanguage,
							"method":         method,
							"confidence":     1,
							"revision":       rev,
							"final":          true,
						},
					}:
						return true
					case <-ctx.Done():
						return false
					}
				}
				if !ev.Broadcast && suppressed[ev.Event.UtteranceID] {
					return true
				}
				if ev.Broadcast {
					for _, lang := range frame.TargetLanguages {
						copyEvent := ev.Event
						copyEvent.TargetLanguage = lang
						select {
						case events <- relayEvent{event: copyEvent, origin: "primary"}:
						case <-ctx.Done():
							return false
						}
					}
					return true
				}
				select {
				case events <- relayEvent{event: ev.Event, origin: "primary"}:
					return true
				case <-ctx.Done():
					return false
				}
			}
			var err error
			if frame.Provider == "demo" {
				err = runDemoBilingual(ctx, input.audio, emit)
			} else {
				err = a.lunaBilingual.Run(ctx, true, input.audio, emit)
			}
			if err != nil && ctx.Err() == nil {
				log.Printf("community bilingual %s failed (%T)", frame.Provider, err)
				errEvent := providerError(err)
				for _, lang := range frame.TargetLanguages {
					copyEvent := errEvent
					copyEvent.TargetLanguage = lang
					select {
					case events <- relayEvent{event: copyEvent, origin: "primary"}:
					case <-ctx.Done():
						return
					}
				}
			}
		}()
	} else {
		for _, lang := range frame.TargetLanguages {
			run(provider, lang, false)
		}
		if frame.Provider == "luna" && a.asr.Ready() {
			run(a.asr, frame.TargetLanguages[0], true)
		}
	}
	asrStopped := core.Event{Type: "asr_error", TargetLanguage: frame.TargetLanguages[0]}
	stopping := make(chan struct{})
	go func() {
		defer close(done)
		workers.Wait()
		if asrInput == nil {
			return
		}
		select {
		case <-asrInput.done:
			return
		case <-ctx.Done():
			return
		case <-stopping:
		}
		timer := time.NewTimer(asrFinishTimeout)
		defer timer.Stop()
		select {
		case <-asrInput.done:
		case <-ctx.Done():
		case <-timer.C:
			giveUpASR()
			<-asrInput.done
			select {
			case events <- relayEvent{event: asrStopped, origin: "asr"}:
			case <-ctx.Done():
			}
		}
	}()
	sessionStarted := map[string]any{
		"type": "session_started", "sessionId": frame.SessionID, "eventSchemaVersion": 1,
		"timeLimitMs": sessionTimeout.Milliseconds(), "startedAtMs": startedAt.UnixMilli(),
	}
	if convCtrl != nil {
		sessionStarted["conversation"] = convCtrl.snapshot()
	}
	_ = ws.WriteJSON(sessionStarted)
	a.overlay.publish(overlayEvent{
		Type:            "session_started",
		SessionID:       frame.SessionID,
		SourceLanguage:  frame.SourceLanguage,
		TargetLanguages: slices.Clone(frame.TargetLanguages),
	})
	buffers := map[string]*bytes.Buffer{"input": {}}
	rates := map[string]int{"input": 16000}
	outputRates := map[string]int{}
	truncated := map[string]bool{}
	stopped := false
	var finishDeadline <-chan time.Time
	send := func(e any) bool {
		_ = ws.SetWriteDeadline(time.Now().Add(15 * time.Second))
		return ws.WriteJSON(e) == nil
	}
	// Session semantics for a fatal primary translation error (type "error";
	// optional ASR failures arrive as "asr_error" and stay non-fatal): that
	// language is never reported "finished". Other languages may still finish
	// normally and the overlay only sees "finished" if nothing failed. When every
	// target language has failed the session ends right after the error frame
	// (cancelling sibling ASR workers) instead of waiting for the client to close.
	// Every "error" reaching handle comes from a non-ASR worker whose language
	// is set by forward() and validated above as a unique supported target.
	failed := map[string]bool{}
	discard := false
	overlayTerminal := ""
	publishOverlayTerminal := func(state string) {
		if overlayTerminal != "" || state == "" {
			return
		}
		overlayTerminal = state
		a.overlay.publish(overlayEvent{Type: "state", SessionID: frame.SessionID, State: state})
	}
	var stabilizer *core.CaptionStabilizer
	if a.cfg.CaptionStabilizerEnabled {
		stabilizer = core.NewCaptionStabilizer(core.CaptionStabilizerConfig{})
	}
	var guardrail *core.TranslationGuardrail
	if a.cfg.TranslationGuardrailEnabled {
		guardrail = core.NewTranslationGuardrail()
	}
	telemetry := core.NewSessionTelemetry(frame.SessionID, frame.Provider, frame.SourceLanguage, frame.TargetLanguages)
	defer func() {
		// Every started session must publish one terminal overlay state so
		// OBS does not stay "live" after a failure, cancel, disconnect, or timeout.
		if overlayTerminal == "" {
			switch {
			case len(failed) > 0:
				publishOverlayTerminal("error")
			case discard:
				publishOverlayTerminal("cancelled")
			case errors.Is(ctx.Err(), context.DeadlineExceeded):
				publishOverlayTerminal("timeout")
			default:
				publishOverlayTerminal("disconnected")
			}
		}
		var capStats core.CaptionStabilizerStats
		if stabilizer != nil {
			capStats = stabilizer.Stats()
		}
		log.Print(telemetry.Finish(overlayTerminal, capStats).LogLine())
	}()
	handle := func(re relayEvent) bool {
		if re.raw != nil {
			return send(re.raw)
		}
		e := re.event
		// A translation provider can finish before ASR and audio drain. The Web
		// client closes on translation_complete; only the aggregate final state
		// below is authoritative for this composed community stream.
		if e.Type == "translation_complete" || (e.Type == "state" && e.State == "finished") {
			return true
		}
		if strings.HasPrefix(e.Type, "source_") {
			e.Text = core.StripASRReplacementRunes(e.Text)
			e.SegmentText = core.StripASRReplacementRunes(e.SegmentText)
			e.EpochText = core.StripASRReplacementRunes(e.EpochText)
		}
		if guardrail != nil {
			var emit bool
			e, emit = guardrail.Process(e)
			if !emit {
				return true
			}
		}
		if stabilizer != nil {
			var emit bool
			e, emit = stabilizer.ProcessForStream(re.origin, e)
			if !emit {
				return true
			}
		}
		telemetry.RecordEvent(e)
		if e.Type == "audio_config" {
			outputRates[e.TargetLanguage] = e.SampleRate
		}
		parts := []core.Event{e}
		if e.Type == "audio" {
			pcm, err := base64.StdEncoding.DecodeString(e.Audio)
			if err != nil {
				publishOverlayTerminal("error")
				return false
			}
			key := "output-" + e.TargetLanguage
			if buffers[key] == nil {
				buffers[key] = &bytes.Buffer{}
			}
			if !truncated[key] {
				// Keep translating live; only the replay copy stops growing.
				// A chunk that does not fit whole is dropped entirely, so the
				// archive is always a concatenation of whole chunks.
				if buffers[key].Len()+len(pcm) > maxArchiveBytes {
					truncated[key] = true
					log.Printf("community session %s: replay audio for %q reached the %d-byte archive cap and is truncated", frame.SessionID, e.TargetLanguage, maxArchiveBytes)
				} else {
					buffers[key].Write(pcm)
					rates[key] = outputRates[e.TargetLanguage]
				}
			}
			parts = splitAudio(e, pcm)
		}
		if ev, ok := overlayEventFromCore(frame.SessionID, e); ok {
			a.overlay.publish(ev)
		}
		if e.Type == "error" {
			failed[e.TargetLanguage] = true
		}
		for _, part := range parts {
			if !send(part) {
				return false
			}
		}
		return e.Type != "error" || len(failed) < len(frame.TargetLanguages)
	}

	var archiveOnce sync.Once
	var archiveError error
	persistAudio := func() error {
		archiveOnce.Do(func() {
			dir := filepath.Join(a.cfg.DataDir, "audio", frame.SessionID)
			for kind, buf := range buffers {
				if buf.Len() == 0 {
					continue
				}
				if err := os.MkdirAll(dir, 0700); err != nil {
					archiveError = err
					return
				}
				if err := os.WriteFile(filepath.Join(dir, kind+".wav"), wav(buf.Bytes(), rates[kind]), 0600); err != nil {
					archiveError = err
					return
				}
			}
		})
		return archiveError
	}
	defer func() {
		cancel()
		if !discard {
			_ = persistAudio()
		}
	}()

	finishInput := func() {
		stopped = true
		telemetry.RecordStop()
		for _, input := range inputs {
			close(input.audio)
		}
		if asrInput != nil {
			close(asrInput.audio)
		}
		close(stopping)
		finishDeadline = time.After(finishTimeout)
	}

	for {
		select {
		case <-ctx.Done():
			if errors.Is(ctx.Err(), context.DeadlineExceeded) {
				publishOverlayTerminal("timeout")
			} else {
				publishOverlayTerminal("disconnected")
			}
			return
		case <-timeLimit:
			if !stopped {
				send(map[string]string{"type": "session_ending", "reason": "session_time_limit"})
				finishInput()
				publishOverlayTerminal("timeout")
			}
		case <-finishDeadline:
			send(core.Event{Type: "error", Error: "Provider completion timed out"})
			publishOverlayTerminal("timeout")
			return
		case p := <-incoming:
			if p.err != nil {
				if len(failed) == 0 {
					// The timeout closes the socket, so this can arrive before ctx.Done.
					if errors.Is(ctx.Err(), context.DeadlineExceeded) {
						publishOverlayTerminal("timeout")
					} else {
						publishOverlayTerminal("disconnected")
					}
				}
				return
			}
			if p.kind == websocket.TextMessage {
				var action struct {
					Type      string `json:"type"`
					Mode      string `json:"mode"`
					Side      string `json:"side"`
					RequestID string `json:"requestId"`
					Revision  int    `json:"revision"`
				}
				if json.Unmarshal(p.data, &action) != nil {
					publishOverlayTerminal("error")
					return
				}
				if action.Type == "set_conversation_turn" && convCtrl != nil {
					code, snapshot := convCtrl.setTurn(action.Mode, action.Side, action.Revision)
					reply := map[string]any{
						"type":         "conversation_turn_state",
						"requestId":    action.RequestID,
						"conversation": snapshot,
					}
					if code != "" {
						reply["code"] = code
					}
					if !send(reply) {
						return
					}
					continue
				}
				if action.Type == "cancel" {
					discard = true
					publishOverlayTerminal("cancelled")
					return
				}
				if action.Type == "stop" && !stopped {
					finishInput()
				}
				continue
			}
			if stopped {
				continue
			}
			if len(p.data)%2 != 0 || len(p.data) > 32000 || buffers["input"].Len()+len(p.data) > maxInputArchiveBytes {
				send(core.Event{Type: "error", Error: "Invalid or excessive audio input"})
				publishOverlayTerminal("error")
				return
			}
			buffers["input"].Write(p.data)
			inputBytes.Add(int64(len(p.data)))
			telemetry.RecordAudioIn(len(p.data))
			if asrInput != nil && asrCtx.Err() == nil {
				select {
				case <-asrInput.done:
				case asrInput.audio <- p.data:
				default:
					giveUpASR()
					if !handle(relayEvent{event: asrStopped, origin: "asr"}) {
						return
					}
				}
			}
			for _, input := range inputs {
				select {
				case <-input.done:
					continue
				default:
				}
				select {
				case input.audio <- p.data:
				case <-input.done:
				case <-ctx.Done():
					if errors.Is(ctx.Err(), context.DeadlineExceeded) {
						publishOverlayTerminal("timeout")
					} else {
						publishOverlayTerminal("disconnected")
					}
					return
				case <-time.After(5 * time.Second):
					send(core.Event{Type: "error", Error: "Upstream cannot keep up"})
					publishOverlayTerminal("error")
					return
				}
			}
		case e := <-events:
			if !handle(e) {
				return
			}
		case <-done:
			for {
				select {
				case e := <-events:
					if !handle(e) {
						return
					}
				default:
					if persistAudio() != nil {
						send(core.Event{Type: "error", Error: "Could not persist replay audio"})
						publishOverlayTerminal("error")
						return
					}
					for _, lang := range frame.TargetLanguages {
						if !failed[lang] {
							send(core.Event{Type: "state", State: "finished", TargetLanguage: lang})
						}
					}
					if len(failed) > 0 {
						return
					}
					publishOverlayTerminal("finished")
					return
				}
			}
		}
	}
}

// maxInputArchiveBytes is a hard limit on archived microphone input. 16 kHz
// PCM16 is 32,000 B/s, so a real-time client needs ~35 minutes to reach it,
// beyond the 30-minute session timeout; exceeding it means abusive input.
const maxInputArchiveBytes = 64 << 20

// maxArchiveBytes caps each in-memory output replay buffer. Output is 24 kHz
// PCM16 (48,000 B/s) and can reach the cap inside a legitimate session, so past
// it replay audio is dropped while the live stream continues. A variable so
// tests can lower it.
var maxArchiveBytes = 64 << 20

// maxAudioEventBytes is the most PCM16 sent in one audio event: 10 s at 24 kHz.
// In base64 it stays below the 1 MiB per message that the macOS and iOS clients
// accept; a longer message ends their session.
const maxAudioEventBytes = 480_000

// splitAudio returns e, whose decoded audio is pcm, as events of at most
// maxAudioEventBytes, each with its share of the duration. Providers can send
// a whole sentence in one chunk.
func splitAudio(e core.Event, pcm []byte) []core.Event {
	if len(pcm) <= maxAudioEventBytes {
		return []core.Event{e}
	}
	total := e.AudioDurationMs
	var parts []core.Event
	for chunk := range slices.Chunk(pcm, maxAudioEventBytes) {
		if total != nil {
			duration := *total * float64(len(chunk)) / float64(len(pcm))
			e.AudioDurationMs = &duration
		}
		e.Audio = base64.StdEncoding.EncodeToString(chunk)
		parts = append(parts, e)
	}
	return parts
}

// sessionTimeout and finishTimeout govern /ws/translate lifetimes. Package
// variables so tests can exercise timeout paths deterministically.
var (
	sessionTimeout = 30 * time.Minute
	finishTimeout  = 195 * time.Second
	// asrFinishTimeout is how long the optional ASR may take to finish after
	// Stop once every translation is done.
	asrFinishTimeout = 10 * time.Second
)

// asrInputChunks is how many audio chunks may wait for the optional ASR, for
// example while it connects: about 10 s of the browser's 20 ms chunks.
const asrInputChunks = 512

func wav(pcm []byte, rate int) []byte { return core.PCM16WAV(pcm, rate) }

func (a *App) audio(w http.ResponseWriter, r *http.Request) {
	a.mu.Lock()
	rec := publicRecord(a.state.Records[r.PathValue("id")])
	a.mu.Unlock()
	a.serveAudio(w, r, rec)
}
func (a *App) sharedAudio(w http.ResponseWriter, r *http.Request) {
	a.mu.Lock()
	rec, ok := a.shareRecord(r.PathValue("token"))
	a.mu.Unlock()
	if !ok {
		problem(w, 410, "Share expired or revoked")
		return
	}
	a.serveAudio(w, r, rec)
}
func (a *App) serveAudio(w http.ResponseWriter, r *http.Request, rec map[string]any) {
	if rec == nil {
		problem(w, 404, "History not found")
		return
	}
	session := r.URL.Query().Get("sessionId")
	if session == "" {
		session, _ = rec["sessionId"].(string)
	}
	owner, _ := rec["sessionId"].(string)
	allowed := false
	for _, id := range strings.Split(owner, ":") {
		if id == session {
			allowed = true
		}
	}
	kind := r.PathValue("kind")
	if kind == "output" {
		kind = "output-" + fmt.Sprint(rec["targetLanguage"])
	}
	if !allowed || !safeID.MatchString(session) || !safeKind.MatchString(kind) {
		problem(w, 404, "Audio not found")
		return
	}
	file, err := os.Open(filepath.Join(a.cfg.DataDir, "audio", session, kind+".wav"))
	if err != nil {
		problem(w, 404, "Audio not available")
		return
	}
	defer file.Close()
	st, err := file.Stat()
	if err != nil {
		problem(w, 500, "Audio unavailable")
		return
	}
	w.Header().Set("Content-Type", "audio/wav")
	http.ServeContent(w, r, kind+".wav", st.ModTime(), file)
}

type demoProvider struct{}

func (demoProvider) Name() string { return "demo" }
func (demoProvider) Ready() bool  { return true }
func (demoProvider) Run(ctx context.Context, cfg core.SessionConfig, audio <-chan []byte, events chan<- core.Event) error {
	send := func(e core.Event) bool {
		select {
		case events <- e:
			return true
		case <-ctx.Done():
			return false
		}
	}
	send(core.Event{Type: "state", State: "ready", VoiceMode: "default"})
	n := 0
	emitted := false
	for {
		select {
		case <-ctx.Done():
			return ctx.Err()
		case b, ok := <-audio:
			if !ok {
				return nil
			}
			n += len(b)
			if n >= 32000 && !emitted {
				emitted = true
				send(core.Event{Type: "source_done", Text: "这是模拟会话，不识别实际语音。"})
				send(core.Event{Type: "translation_done", Text: "This is a simulated session, not a translation of your speech."})
				pcm := make([]byte, 4800)
				for i := 0; i < len(pcm)/2; i++ {
					binary.LittleEndian.PutUint16(pcm[i*2:], uint16(int16(math.Sin(float64(i)*440*2*math.Pi/24000)*1500)))
				}
				send(core.Event{Type: "audio_config", SampleRate: 24000})
				send(core.Event{Type: "audio", Audio: base64.StdEncoding.EncodeToString(pcm)})
				send(core.Event{Type: "audio_done"})
			}
		}
	}
}
