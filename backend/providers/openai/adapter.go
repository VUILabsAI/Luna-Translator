// Package openai connects the community backend to the OpenAI Realtime WebSocket API
// using a deployer-supplied API key (BYOK). It resamples 16 kHz community PCM16 input
// to 24 kHz PCM16 and normalizes OpenAI Realtime events onto core.Event.
package openai

import (
	"context"
	"encoding/base64"
	"encoding/binary"
	"encoding/json"
	"errors"
	"fmt"
	"math"
	"net/http"
	"net/url"
	"strings"
	"sync"
	"time"

	"github.com/gorilla/websocket"

	"simultrans/core"
)

const (
	DefaultEndpoint        = "wss://api.openai.com/v1/realtime"
	DefaultModel           = "gpt-realtime"
	DefaultVoice           = "alloy"
	DefaultTranscribeModel = "gpt-4o-mini-transcribe"
	inputSampleRate        = 16000
	realtimeSampleRate     = 24000
	minCommitSamples       = realtimeSampleRate / 10 // 100ms minimum buffer required by OpenAI Realtime commit
	finishResponseTimeout  = 45 * time.Second
)

// lateTranscriptDrain is how long finishSession keeps reading after the last response
// completes, so late input_audio_transcription.completed events are still delivered.
// It is a variable so tests can shorten or extend it.
var lateTranscriptDrain = 750 * time.Millisecond

var allowedVoices = map[string]bool{
	"alloy":   true,
	"ash":     true,
	"ballad":  true,
	"coral":   true,
	"echo":    true,
	"sage":    true,
	"shimmer": true,
	"verse":   true,
	"marin":   true,
	"cedar":   true,
}

var languageDisplayNames = map[string]string{
	"zh":  "Chinese (Simplified)",
	"en":  "English",
	"ja":  "Japanese",
	"ko":  "Korean",
	"de":  "German",
	"fr":  "French",
	"ru":  "Russian",
	"pt":  "Portuguese",
	"es":  "Spanish",
	"it":  "Italian",
	"ar":  "Arabic",
	"id":  "Indonesian",
	"vi":  "Vietnamese",
	"th":  "Thai",
	"ms":  "Malay",
	"ur":  "Urdu",
	"tr":  "Turkish",
	"sw":  "Swahili",
	"nl":  "Dutch",
	"sv":  "Swedish",
	"da":  "Danish",
	"yue": "Cantonese",
}

// Adapter implements core.Provider for OpenAI Realtime WebSocket sessions.
type Adapter struct {
	APIKey          string
	Endpoint        string
	Model           string
	Voice           string
	TranscribeModel string
	Dialer          *websocket.Dialer
}

func (a Adapter) Name() string { return "openai" }

func (a Adapter) Ready() bool {
	return strings.TrimSpace(a.APIKey) != ""
}

func (a Adapter) effectiveModel() string {
	if model := strings.TrimSpace(a.Model); model != "" {
		return model
	}
	return DefaultModel
}

func (a Adapter) effectiveVoice(requested string) string {
	for _, candidate := range []string{strings.TrimSpace(requested), strings.TrimSpace(a.Voice)} {
		lower := strings.ToLower(candidate)
		if allowedVoices[lower] {
			return lower
		}
	}
	return DefaultVoice
}

func (a Adapter) effectiveTranscribeModel() string {
	if model := strings.TrimSpace(a.TranscribeModel); model != "" {
		return model
	}
	return DefaultTranscribeModel
}

func (a Adapter) endpointURL() (string, error) {
	raw := strings.TrimSpace(a.Endpoint)
	if raw == "" {
		raw = DefaultEndpoint
	}
	parsed, err := url.Parse(raw)
	if err != nil || parsed.Host == "" || (parsed.Scheme != "wss" && parsed.Scheme != "ws") {
		return "", errors.New("invalid OPENAI_REALTIME_URL")
	}
	query := parsed.Query()
	if query.Get("model") == "" {
		query.Set("model", a.effectiveModel())
		parsed.RawQuery = query.Encode()
	}
	return parsed.String(), nil
}

func (a Adapter) Run(ctx context.Context, config core.SessionConfig, audio <-chan []byte, events chan<- core.Event) error {
	if !a.Ready() {
		return errors.New("OPENAI_API_KEY is not configured")
	}
	endpoint, err := a.endpointURL()
	if err != nil {
		return err
	}
	dialer := a.Dialer
	if dialer == nil {
		dialer = &websocket.Dialer{Proxy: http.ProxyFromEnvironment, HandshakeTimeout: 20 * time.Second}
	}
	header := http.Header{"Authorization": []string{"Bearer " + strings.TrimSpace(a.APIKey)}}
	conn, resp, err := dialer.DialContext(ctx, endpoint, header)
	if err != nil {
		if resp != nil {
			return fmt.Errorf("OpenAI Realtime handshake rejected (HTTP %d): %w", resp.StatusCode, err)
		}
		return fmt.Errorf("OpenAI Realtime connection failed: %w", err)
	}
	defer conn.Close()
	conn.SetReadLimit(16 << 20)

	runCtx, cancel := context.WithCancel(ctx)
	defer cancel()
	go func() {
		<-runCtx.Done()
		_ = conn.Close()
	}()

	var writeMu sync.Mutex
	writeJSON := func(payload any) error {
		writeMu.Lock()
		defer writeMu.Unlock()
		_ = conn.SetWriteDeadline(time.Now().Add(20 * time.Second))
		return conn.WriteJSON(payload)
	}

	if err := writeJSON(a.sessionUpdatePayload(config)); err != nil {
		return fmt.Errorf("send OpenAI session.update: %w", err)
	}
	if err := emitEvent(runCtx, events, core.Event{Type: "state", State: "connected"}); err != nil {
		return err
	}
	if !config.TextOnly {
		if err := emitEvent(runCtx, events, core.Event{Type: "audio_config", SampleRate: realtimeSampleRate}); err != nil {
			return err
		}
	}

	state := newSessionTracker()
	readDone := make(chan error, 1)
	readerExited := make(chan struct{})
	go func() {
		defer close(readerExited)
		readDone <- a.readEvents(runCtx, conn, events, state)
	}()
	// The reader must be gone before Run returns: the caller may close `events` right after.
	defer func() {
		cancel()
		_ = conn.Close()
		<-readerExited
	}()

	resampler := newPCM16Resampler16To24()

	for {
		select {
		case <-runCtx.Done():
			return runCtx.Err()
		case err := <-readDone:
			return err
		case chunk, ok := <-audio:
			if len(chunk)%2 != 0 {
				return errors.New("invalid PCM16 frame: odd byte length")
			}
			var resampled []byte
			if ok {
				resampled = resampler.Process(chunk)
			} else {
				resampled = resampler.Flush()
			}
			if len(resampled) > 0 {
				if err := writeJSON(map[string]any{
					"type":  "input_audio_buffer.append",
					"audio": base64.StdEncoding.EncodeToString(resampled),
				}); err != nil {
					return fmt.Errorf("send OpenAI audio chunk: %w", err)
				}
				state.addSentSamples(len(resampled) / 2)
			}
			if !ok {
				return a.finishSession(runCtx, writeJSON, events, state, readDone)
			}
		}
	}
}

func (a Adapter) finishSession(
	ctx context.Context,
	writeJSON func(any) error,
	events chan<- core.Event,
	state *sessionTracker,
	readDone <-chan error,
) error {
	state.markFinishing()
	// Committing audio does not make the model respond, so the last sentence needs a request.
	// There can only be one response at a time: it has to wait for the active one.
	requestLast := false
	if state.uncommittedSamples() >= minCommitSamples {
		if err := writeJSON(map[string]any{"type": "input_audio_buffer.commit"}); err != nil {
			return fmt.Errorf("commit OpenAI audio buffer: %w", err)
		}
		requestLast = true
	}

	// Wait until no response is in flight, then allow a brief drain window for late
	// input_audio_transcription.completed events before closing cleanly. A response can
	// still start in that window, for a sentence the server committed itself.
	timeout := time.NewTimer(finishResponseTimeout)
	defer timeout.Stop()
	var drain <-chan time.Time
	for {
		if !state.isIdle() {
			drain = nil
		} else if requestLast {
			requestLast = false
			if !state.wasCommitRejected() {
				state.expectResponse()
				if err := writeJSON(map[string]any{"type": "response.create"}); err != nil {
					return fmt.Errorf("request final OpenAI response: %w", err)
				}
				timeout.Reset(finishResponseTimeout)
			}
			continue
		} else if drain == nil {
			drain = time.After(lateTranscriptDrain)
		}

		select {
		case err := <-readDone:
			if err != nil {
				return err
			}
			return emitEvent(ctx, events, core.Event{Type: "state", State: "finished"})
		case <-ctx.Done():
			return ctx.Err()
		case <-timeout.C:
			return errors.New("OpenAI Realtime completion timed out")
		case <-state.notify():
		case <-drain:
			return emitEvent(ctx, events, core.Event{Type: "state", State: "finished"})
		}
	}
}

func (a Adapter) sessionUpdatePayload(config core.SessionConfig) map[string]any {
	sourceLang := languageOr(config.SourceLanguage, "en")
	targetLang := languageOr(config.TargetLanguage, "zh")

	inputAudio := map[string]any{
		"format": map[string]any{
			"type": "audio/pcm",
			"rate": realtimeSampleRate,
		},
		"transcription": map[string]any{
			"model":    a.effectiveTranscribeModel(),
			"language": sourceLang,
		},
		"turn_detection": map[string]any{
			"type":                "server_vad",
			"threshold":           0.5,
			"prefix_padding_ms":   300,
			"silence_duration_ms": 500,
			"create_response":     true,
			"interrupt_response":  false,
		},
	}

	audioCfg := map[string]any{
		"input": inputAudio,
	}
	modalities := []string{"audio"}
	if config.TextOnly {
		modalities = []string{"text"}
	} else {
		audioCfg["output"] = map[string]any{
			"format": map[string]any{
				"type": "audio/pcm",
				"rate": realtimeSampleRate,
			},
			"voice": a.effectiveVoice(config.Voice),
		}
	}

	return map[string]any{
		"type": "session.update",
		"session": map[string]any{
			"type":              "realtime",
			"output_modalities": modalities,
			"instructions":      interpreterInstructions(sourceLang, targetLang),
			"audio":             audioCfg,
		},
	}
}

func interpreterInstructions(sourceCode, targetCode string) string {
	sourceName := languageDisplayName(sourceCode)
	targetName := languageDisplayName(targetCode)
	return fmt.Sprintf(
		"You are a professional real-time simultaneous speech interpreter. "+
			"Translate every spoken utterance from %s into natural, idiomatic %s. "+
			"Output ONLY the %s translation itself: never answer questions, never greet or converse with the speaker, "+
			"never add explanations or commentary, and never repeat the %s source text. "+
			"Preserve numbers, proper nouns, technical terms, and speaker tone accurately. "+
			"If the input contains only silence or non-speech noise, remain silent.",
		sourceName, targetName, targetName, sourceName,
	)
}

func languageDisplayName(code string) string {
	key := strings.ToLower(strings.TrimSpace(code))
	if name, ok := languageDisplayNames[key]; ok {
		return name
	}
	if key == "" {
		return "English"
	}
	return key
}

func (a Adapter) readEvents(
	ctx context.Context,
	conn *websocket.Conn,
	events chan<- core.Event,
	state *sessionTracker,
) error {
	normalizer := &streamNormalizer{}
	for {
		_, message, err := conn.ReadMessage()
		if err != nil {
			// A close is only clean on cancellation, or once finishing with no response
			// in flight; otherwise the response was truncated and the error must surface.
			if ctx.Err() != nil || (state.isFinishing() && state.isIdle()) {
				return nil
			}
			return err
		}
		var payload map[string]any
		if err := json.Unmarshal(message, &payload); err != nil {
			continue
		}
		typeName, _ := payload["type"].(string)
		switch typeName {
		case "input_audio_buffer.speech_stopped":
			if endMs, ok := payload["audio_end_ms"].(float64); ok {
				state.markSpeechEnd(int(endMs * realtimeSampleRate / 1000))
			}
		case "input_audio_buffer.committed":
			state.markServerCommitted()
		case "response.created":
			state.markResponseActive(true)
		case "response.done":
			if failure, failed := responseFailure(payload); failed {
				// Like an error frame: returned, so the consumer reports exactly one error.
				return errors.New(failure)
			}
			state.markResponseActive(false)
		case "error":
			if state.isFinishing() && isBenignShutdownError(payload) {
				if isActiveResponseError(payload) {
					state.markResponseActive(true)
				} else {
					state.markCommitRejected()
				}
				continue
			}
			// Returned (not emitted) so the consumer reports exactly one error.
			return errors.New(errorMessage(payload))
		}

		event, emit := normalizer.normalize(typeName, payload)
		if !emit {
			continue
		}
		if err := emitEvent(ctx, events, event); err != nil {
			return err
		}
	}
}

func emitEvent(ctx context.Context, events chan<- core.Event, event core.Event) error {
	select {
	case events <- event:
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}

type sessionTracker struct {
	mu                sync.Mutex
	finishing         bool
	responseActive    bool
	responseRequested bool
	commitRejected    bool
	sentSamples       int // audio sent so far
	speechEndSamples  int // where the server heard the last sentence end, 0 if unknown
	committedSamples  int // audio the server has committed so far
	ch                chan struct{}
}

func newSessionTracker() *sessionTracker {
	return &sessionTracker{ch: make(chan struct{}, 1)}
}

func (s *sessionTracker) signal() {
	select {
	case s.ch <- struct{}{}:
	default:
	}
}

func (s *sessionTracker) notify() <-chan struct{} { return s.ch }

func (s *sessionTracker) markFinishing() {
	s.mu.Lock()
	s.finishing = true
	s.mu.Unlock()
	s.signal()
}

func (s *sessionTracker) isFinishing() bool {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.finishing
}

func (s *sessionTracker) addSentSamples(n int) {
	s.mu.Lock()
	s.sentSamples += n
	s.mu.Unlock()
}

func (s *sessionTracker) markSpeechEnd(samples int) {
	s.mu.Lock()
	s.speechEndSamples = samples
	s.mu.Unlock()
}

// markServerCommitted records that the server committed the sentence that just ended.
// Audio sent after its end is still in the buffer. Without a known end, everything sent
// so far counts as committed.
func (s *sessionTracker) markServerCommitted() {
	s.mu.Lock()
	s.committedSamples = s.sentSamples
	if s.speechEndSamples > 0 {
		s.committedSamples = min(s.speechEndSamples, s.sentSamples)
		s.speechEndSamples = 0
	}
	s.mu.Unlock()
}

func (s *sessionTracker) uncommittedSamples() int {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.sentSamples - s.committedSamples
}

func (s *sessionTracker) expectResponse() {
	s.mu.Lock()
	s.responseRequested = true
	s.mu.Unlock()
}

func (s *sessionTracker) markCommitRejected() {
	s.mu.Lock()
	s.commitRejected = true
	s.responseRequested = false
	s.mu.Unlock()
	s.signal()
}

func (s *sessionTracker) wasCommitRejected() bool {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.commitRejected
}

func (s *sessionTracker) markResponseActive(active bool) {
	s.mu.Lock()
	s.responseActive = active
	s.responseRequested = false
	s.mu.Unlock()
	s.signal()
}

func (s *sessionTracker) isIdle() bool {
	s.mu.Lock()
	defer s.mu.Unlock()
	return !s.responseActive && !s.responseRequested
}

type streamNormalizer struct {
	sourceItems          core.FinishedItems
	translationItems     core.FinishedItems
	sourceCommitted      string
	sourceDraft          string
	translationCommitted string
	translationDraft     string
}

func (n *streamNormalizer) normalize(typeName string, payload map[string]any) (core.Event, bool) {
	switch typeName {
	case "session.updated":
		return core.Event{Type: "state", State: "ready", VoiceMode: "default"}, true

	case "conversation.item.input_audio_transcription.delta":
		delta := firstString(payload, "delta")
		if delta == "" {
			return core.Event{}, false
		}
		n.sourceDraft += delta
		return core.Event{
			Type: "source_update",
			Text: core.JoinTranscript(n.sourceCommitted, n.sourceDraft),
		}, true

	case "conversation.item.input_audio_transcription.completed":
		raw := firstString(payload, "transcript", "text")
		n.sourceDraft = ""
		segmentID := firstString(payload, "item_id")
		var part string
		n.sourceCommitted, part = n.sourceItems.Commit(n.sourceCommitted, segmentID, raw, false)
		return core.Event{
			Type:        "source_done",
			Text:        n.sourceCommitted,
			SegmentID:   segmentID,
			SegmentText: part,
		}, n.sourceCommitted != ""

	case "response.output_audio_transcript.delta", "response.audio_transcript.delta",
		"response.output_text.delta", "response.text.delta":
		delta := firstString(payload, "delta")
		if delta == "" {
			return core.Event{}, false
		}
		n.translationDraft += delta
		return core.Event{
			Type: "translation_update",
			Text: core.JoinTranscript(n.translationCommitted, n.translationDraft),
		}, true

	case "response.output_audio_transcript.done", "response.audio_transcript.done",
		"response.output_text.done", "response.text.done":
		raw := firstString(payload, "transcript", "text")
		if strings.TrimSpace(raw) == "" {
			raw = n.translationDraft
		}
		n.translationDraft = ""
		segmentID := firstString(payload, "item_id", "response_id")
		var part string
		n.translationCommitted, part = n.translationItems.Commit(n.translationCommitted, segmentID, raw, false)
		return core.Event{
			Type:        "translation_done",
			Text:        n.translationCommitted,
			SegmentID:   segmentID,
			SegmentText: part,
		}, n.translationCommitted != ""

	case "response.output_audio.delta", "response.audio.delta":
		audio := firstString(payload, "delta", "audio")
		if audio == "" {
			return core.Event{}, false
		}
		return core.Event{
			Type:            "audio",
			Audio:           audio,
			SegmentID:       firstString(payload, "item_id", "response_id"),
			AudioDurationMs: pcm16Base64DurationMs(audio, realtimeSampleRate),
		}, true

	case "response.output_audio.done", "response.audio.done":
		segmentID := firstString(payload, "item_id", "response_id")
		return core.Event{Type: "audio_done", SegmentID: segmentID}, segmentID != ""

	default:
		return core.Event{}, false
	}
}

// pcm16Resampler16To24 continuously upsamples 16 kHz mono signed 16-bit LE PCM
// to 24 kHz mono PCM16 (exact 3:2 ratio) without boundary clicks across chunks.
type pcm16Resampler16To24 struct {
	hasPrev bool
	prev    int16
	odd     bool // prev is the first sample of an input pair
}

func newPCM16Resampler16To24() *pcm16Resampler16To24 {
	return &pcm16Resampler16To24{}
}

func (r *pcm16Resampler16To24) Process(in []byte) []byte {
	if len(in) < 2 {
		return nil
	}
	if !r.hasPrev {
		r.prev = int16(binary.LittleEndian.Uint16(in))
		r.hasPrev = true
		r.odd = true
		in = in[2:]
	}

	// Each pair (a, b) produces a, (a + 2b)/3, (2b + c)/3. Wait for
	// the first sample c of the next pair, even if it is in another chunk.
	n := len(in) / 2
	out := make([]byte, 0, ((n*3+1)/2)*2)
	for i := range n {
		cur := int16(binary.LittleEndian.Uint16(in[i*2:]))
		var interpolated float64
		if r.odd {
			out = binary.LittleEndian.AppendUint16(out, uint16(r.prev))
			interpolated = (float64(r.prev) + 2*float64(cur)) / 3
		} else {
			interpolated = (2*float64(r.prev) + float64(cur)) / 3
		}
		out = binary.LittleEndian.AppendUint16(out, uint16(int16(math.Round(interpolated))))
		r.prev = cur
		r.odd = !r.odd
	}
	return out
}

// Flush emits the unpaired sample or holds the last pair's endpoint when
// there is no more lookahead, giving floor(3*N/2) samples over the stream.
func (r *pcm16Resampler16To24) Flush() []byte {
	if !r.hasPrev {
		return nil
	}
	r.hasPrev = false
	return binary.LittleEndian.AppendUint16(nil, uint16(r.prev))
}

func isActiveResponseError(payload map[string]any) bool {
	if nested, ok := payload["error"].(map[string]any); ok {
		return strings.ToLower(firstString(nested, "code")) == "conversation_already_has_active_response"
	}
	return false
}

func isBenignShutdownError(payload map[string]any) bool {
	if nested, ok := payload["error"].(map[string]any); ok {
		code := strings.ToLower(firstString(nested, "code"))
		if code == "input_audio_buffer_commit_empty" || code == "conversation_already_has_active_response" {
			return true
		}
	}
	msg := strings.ToLower(errorMessage(payload))
	return strings.Contains(msg, "buffer too small") || strings.Contains(msg, "commit_empty")
}

func pcm16Base64DurationMs(encoded string, sampleRate int) *float64 {
	decoded, err := base64.StdEncoding.DecodeString(encoded)
	if err != nil || sampleRate <= 0 || len(decoded)%2 != 0 {
		return nil
	}
	duration := float64(len(decoded)) * 1000 / float64(sampleRate*2)
	return &duration
}

func firstString(payload map[string]any, keys ...string) string {
	for _, key := range keys {
		if value, ok := payload[key].(string); ok && value != "" {
			return value
		}
	}
	return ""
}

func errorMessage(payload map[string]any) string {
	if message := firstString(payload, "message", "error"); message != "" {
		return message
	}
	if nested, ok := payload["error"].(map[string]any); ok {
		if message := firstString(nested, "message", "code"); message != "" {
			return message
		}
	}
	encoded, _ := json.Marshal(payload)
	return string(encoded)
}

// responseFailure returns the reason why the model failed to respond, as when the account
// has no quota left. A cancelled or incomplete response is not a failure of the session.
func responseFailure(payload map[string]any) (string, bool) {
	response, _ := payload["response"].(map[string]any)
	if firstString(response, "status") != "failed" {
		return "", false
	}
	details, _ := response["status_details"].(map[string]any)
	reason, _ := details["error"].(map[string]any)
	if message := firstString(reason, "message", "code", "type"); message != "" {
		return message, true
	}
	return "OpenAI Realtime response failed", true
}

func languageOr(value, fallback string) string {
	if strings.TrimSpace(value) == "" {
		return fallback
	}
	return strings.TrimSpace(value)
}
