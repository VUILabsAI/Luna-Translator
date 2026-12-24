package aliyun

import (
	"context"
	"errors"
	"net/http"
	"net/http/httptest"
	"slices"
	"strings"
	"testing"
	"time"

	"github.com/gorilla/websocket"

	"simultrans/core"
)

func TestSessionUpdateEnablesVoiceCloneOnce(t *testing.T) {
	payload := sessionUpdate(core.SessionConfig{
		SourceLanguage: "zh",
		TargetLanguage: "en",
		VoiceClone:     true,
	})
	session := payload["session"].(map[string]any)

	if session["voice"] != "default" {
		t.Fatalf("voice = %v, want default", session["voice"])
	}
	if session["enable_voice_clone"] != true {
		t.Fatalf("enable_voice_clone = %v, want true", session["enable_voice_clone"])
	}
	options := session["voice_clone_options"].(map[string]string)
	if options["frequency"] != "once" {
		t.Fatalf("frequency = %v, want once", options["frequency"])
	}
}

func TestSessionUpdateUsesSelectedPresetWhenCloneDisabled(t *testing.T) {
	payload := sessionUpdate(core.SessionConfig{VoiceClone: false, Voice: "Raymond"})
	session := payload["session"].(map[string]any)

	if session["voice"] != "Raymond" {
		t.Fatalf("voice = %v, want Raymond", session["voice"])
	}
	if session["enable_voice_clone"] != false {
		t.Fatalf("enable_voice_clone = %v, want false", session["enable_voice_clone"])
	}
	if _, exists := session["voice_clone_options"]; exists {
		t.Fatal("voice_clone_options should be omitted when clone is disabled")
	}
}

func TestNormalizeTranslationAndAudio(t *testing.T) {
	text, ok := normalizeEvent("response.audio_transcript.done", map[string]any{
		"transcript": "Hello",
	})
	if !ok || text.Type != "translation_done" || text.Text != "Hello" {
		t.Fatalf("unexpected text event: %#v, %v", text, ok)
	}

	audio, ok := normalizeEvent("response.audio.delta", map[string]any{"delta": "AQI="})
	if !ok || audio.Type != "audio" || audio.Audio != "AQI=" {
		t.Fatalf("unexpected audio event: %#v, %v", audio, ok)
	}
}

func TestNormalizerReplacesTentativeTextAndPreservesCompletedUtterances(t *testing.T) {
	normalizer := streamNormalizer{}
	first, ok := normalizer.normalize("response.audio_transcript.text", map[string]any{
		"text": "", "stash": "Tox",
	})
	if !ok || first.Type != "translation_update" || first.Text != "Tox" {
		t.Fatalf("unexpected first preview: %#v, %v", first, ok)
	}
	updated, ok := normalizer.normalize("response.audio_transcript.text", map[string]any{
		"text": "Toxic,", "stash": "",
	})
	if !ok || updated.Text != "Toxic," {
		t.Fatalf("preview must replace, not append: %#v, %v", updated, ok)
	}
	done, ok := normalizer.normalize("response.audio_transcript.done", map[string]any{
		"transcript": "Toxic,",
	})
	if !ok || done.Type != "translation_done" || done.Text != "Toxic," {
		t.Fatalf("unexpected completed translation: %#v, %v", done, ok)
	}
	next, ok := normalizer.normalize("response.audio_transcript.text", map[string]any{
		"text": "Hello", "stash": " world.",
	})
	if !ok || next.Text != "Toxic, Hello world." {
		t.Fatalf("completed utterance was not preserved: %#v, %v", next, ok)
	}
}

func TestNormalizerUsesConfirmedAndTentativeSourceText(t *testing.T) {
	normalizer := streamNormalizer{}
	event, ok := normalizer.normalize("conversation.item.input_audio_transcription.text", map[string]any{
		"text": "今天天气", "stash": "真好",
	})
	if !ok || event.Type != "source_update" || event.Text != "今天天气真好" {
		t.Fatalf("unexpected source preview: %#v, %v", event, ok)
	}
}

func TestNormalizerAcceptsCumulativeCompletedTranscript(t *testing.T) {
	normalizer := streamNormalizer{translationCommitted: "Hello."}
	event, ok := normalizer.normalize("response.audio_transcript.done", map[string]any{
		"item_id":    "item-2",
		"transcript": "Hello. How are you?",
	})
	if !ok || event.Text != "Hello. How are you?" {
		t.Fatalf("cumulative transcript must replace committed text: %#v, %v", event, ok)
	}
	if event.SegmentID != "item-2" || event.SegmentText != "How are you?" {
		t.Fatalf("completed item identity or committed part was lost: %#v", event)
	}
	if event.StartMs != nil || event.EndMs != nil {
		t.Fatalf("Qwen events must not pretend to contain provider timestamps: %#v", event)
	}
}

func TestNormalizerPreservesCompletedSourceItemIdentity(t *testing.T) {
	normalizer := streamNormalizer{}
	event, ok := normalizer.normalize("conversation.item.input_audio_transcription.completed", map[string]any{
		"event_id":   "event-1",
		"item_id":    "source-item-1",
		"transcript": "今天天气很好。",
	})
	if !ok || event.Text != "今天天气很好。" {
		t.Fatalf("unexpected completed source event: %#v, %v", event, ok)
	}
	if event.SegmentID != "source-item-1" || event.SegmentText != "今天天气很好。" {
		t.Fatalf("source item identity or text was lost: %#v", event)
	}
}

func TestNormalizerPreservesAudioResponseIdentity(t *testing.T) {
	event, ok := normalizeEvent("response.audio.delta", map[string]any{
		"response_id": "response-7",
		"delta":       "AQI=",
	})
	if !ok || event.Type != "audio" || event.Audio != "AQI=" || event.SegmentID != "response-7" {
		t.Fatalf("audio response identity was lost: %#v, %v", event, ok)
	}
	if event.AudioDurationMs == nil || *event.AudioDurationMs != 1000.0/aliyunOutputSampleRate {
		t.Fatalf("audio duration was not derived from documented PCM16/24kHz: %#v", event)
	}

	done, ok := normalizeEvent("response.audio.done", map[string]any{"response_id": "response-7"})
	if !ok || done.Type != "audio_done" || done.SegmentID != event.SegmentID {
		t.Fatalf("end of the response audio: %#v, %v", done, ok)
	}
}

func TestNormalizerDoesNotTreatEventIDAsSegmentIdentity(t *testing.T) {
	event, ok := normalizeEvent("response.audio.delta", map[string]any{
		"event_id": "event-unique-to-this-message",
		"delta":    "AQI=",
	})
	if !ok || event.SegmentID != "" {
		t.Fatalf("event_id must not be exposed as a cross-event segment identity: %#v", event)
	}

	invalid, ok := normalizeEvent("response.audio.delta", map[string]any{"delta": "not-base64"})
	if !ok || invalid.AudioDurationMs != nil {
		t.Fatalf("invalid PCM payload must keep audio duration missing: %#v", invalid)
	}
}

func TestSessionUsesDocumentedOutputSampleRate(t *testing.T) {
	if aliyunOutputSampleRate != 24000 {
		t.Fatalf("output sample rate = %d, want 24000", aliyunOutputSampleRate)
	}
}

func TestEndpointUsesWorkspaceRegionAndModel(t *testing.T) {
	adapter := Adapter{WorkspaceID: "ws-123", Region: "ap-southeast-1", Model: "test-model"}
	got, err := adapter.endpointURL()
	if err != nil {
		t.Fatal(err)
	}
	want := "wss://ws-123.ap-southeast-1.maas.aliyuncs.com/api-ws/v1/realtime?model=test-model"
	if got != want {
		t.Fatalf("endpoint = %q, want %q", got, want)
	}
}

func TestSessionUpdatePreservesGermanSourceLanguage(t *testing.T) {
	payload := sessionUpdate(core.SessionConfig{SourceLanguage: "de", TargetLanguage: "en"})
	session := payload["session"].(map[string]any)
	source := session["input_audio_transcription"].(map[string]string)
	translation := session["translation"].(map[string]string)
	if source["language"] != "de" {
		t.Fatalf("source language = %q, want de", source["language"])
	}
	if translation["language"] != "en" {
		t.Fatalf("target language = %q, want en", translation["language"])
	}
}

func TestSessionUpdatePreservesAdditionalEuropeanSources(t *testing.T) {
	for _, language := range []string{"es", "it", "sv", "fr", "nl", "da"} {
		t.Run(language, func(t *testing.T) {
			payload := sessionUpdate(core.SessionConfig{SourceLanguage: language, TargetLanguage: "en"})
			session := payload["session"].(map[string]any)
			source := session["input_audio_transcription"].(map[string]string)
			if source["language"] != language {
				t.Fatalf("source language = %q, want %q", source["language"], language)
			}
		})
	}
}

func TestTextOnlyTranslation(t *testing.T) {
	payload := sessionUpdate(core.SessionConfig{SourceLanguage: "en", TargetLanguage: "sw", TextOnly: true})
	session := payload["session"].(map[string]any)
	if !slices.Equal(session["modalities"].([]string), []string{"text"}) || session["output_audio_format"] != nil {
		t.Fatalf("unexpected text-only config: %v", session)
	}
	normalizer := streamNormalizer{}
	preview, ok := normalizer.normalize("response.text.text", map[string]any{"text": "Habari", "stash": " yako"})
	if !ok || preview.Type != "translation_update" || preview.Text != "Habari yako" {
		t.Fatalf("unexpected text-only preview: %+v", preview)
	}
	done, ok := normalizer.normalize("response.text.done", map[string]any{"text": "Habari yako?"})
	if !ok || done.Type != "translation_done" || done.Text != "Habari yako?" {
		t.Fatalf("unexpected text-only result: %+v", done)
	}
}

func TestEmptyAudioDeltaIsNotEmitted(t *testing.T) {
	if event, ok := normalizeEvent("response.audio.delta", map[string]any{"delta": ""}); ok {
		t.Fatalf("empty audio delta emitted: %#v", event)
	}
	event, ok := normalizeEvent("response.audio.delta", map[string]any{"delta": "", "audio": "AQI="})
	if !ok || event.Audio != "AQI=" {
		t.Fatalf("fallback audio not used: %#v, %v", event, ok)
	}
}

func TestFirstStringSkipsEmptyKeys(t *testing.T) {
	got := firstString(map[string]any{"a": "", "b": "x"}, "a", "b")
	if got != "x" {
		t.Fatalf("firstString = %q, want x", got)
	}
}

// fakeServer runs handler for each upgraded connection and returns an Adapter pointed at it.
func fakeServer(t *testing.T, handler func(*websocket.Conn)) Adapter {
	t.Helper()
	upgrader := websocket.Upgrader{}
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		conn, err := upgrader.Upgrade(w, r, nil)
		if err != nil {
			return
		}
		defer conn.Close()
		handler(conn)
	}))
	t.Cleanup(server.Close)
	return Adapter{APIKey: "k", Endpoint: "ws" + strings.TrimPrefix(server.URL, "http")}
}

func runAdapter(ctx context.Context, a Adapter, audio <-chan []byte) (<-chan error, chan core.Event) {
	events := make(chan core.Event, 64)
	done := make(chan error, 1)
	go func() { done <- a.Run(ctx, core.SessionConfig{}, audio, events) }()
	return done, events
}

func waitErr(t *testing.T, done <-chan error) error {
	t.Helper()
	select {
	case err := <-done:
		return err
	case <-time.After(5 * time.Second):
		t.Fatal("Run did not return")
		return nil
	}
}

func TestUpstreamErrorStopsReadingWithSingleError(t *testing.T) {
	a := fakeServer(t, func(c *websocket.Conn) {
		_, _, _ = c.ReadMessage() // session.update
		_ = c.WriteJSON(map[string]any{"type": "error", "message": "boom"})
		_ = c.WriteJSON(map[string]any{"type": "response.audio_transcript.done", "transcript": "late"})
		// Block until the client tears the connection down.
		for {
			if _, _, err := c.ReadMessage(); err != nil {
				return
			}
		}
	})
	done, events := runAdapter(context.Background(), a, make(chan []byte))
	err := waitErr(t, done)
	if err == nil || !strings.Contains(err.Error(), "boom") {
		t.Fatalf("err = %v, want boom", err)
	}
	close(events)
	for e := range events {
		if e.Type == "error" || e.Type == "translation_done" {
			t.Fatalf("unexpected event after error: %#v", e)
		}
	}
}

func TestNormalizeIgnoresErrorType(t *testing.T) {
	if event, ok := normalizeEvent("error", map[string]any{"message": "x"}); ok {
		t.Fatalf("error must be handled by readEvents, got %#v", event)
	}
}

func TestContextCancelTearsDownStalledRun(t *testing.T) {
	sessionUpdated := make(chan struct{})
	a := fakeServer(t, func(c *websocket.Conn) {
		if _, _, err := c.ReadMessage(); err != nil { // session.update
			return
		}
		close(sessionUpdated)
		for {
			if _, _, err := c.ReadMessage(); err != nil {
				return
			}
		}
	})
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	audio := make(chan []byte) // stays open: Run is in its main loop, readEvents is blocked on a silent upstream
	done, _ := runAdapter(ctx, a, audio)
	select {
	case <-sessionUpdated:
	case <-time.After(5 * time.Second):
		t.Fatal("server never received session.update")
	}
	cancel()
	if err := waitErr(t, done); err == nil {
		t.Fatal("expected an error after cancel")
	}
}

func TestStalledUpstreamAfterFinishIsBounded(t *testing.T) {
	old := finishDrainTimeout
	finishDrainTimeout = 200 * time.Millisecond
	t.Cleanup(func() { finishDrainTimeout = old })
	release := make(chan struct{})
	finishReceived := make(chan struct{})
	a := fakeServer(t, func(c *websocket.Conn) {
		for {
			_, msg, err := c.ReadMessage()
			if err != nil {
				return
			}
			if strings.Contains(string(msg), "session.finish") {
				close(finishReceived)
				<-release // never answer with session.finished
				return
			}
		}
	})
	// Registered after fakeServer so (LIFO) release is closed before the server is closed.
	t.Cleanup(func() { close(release) })
	audio := make(chan []byte)
	done, _ := runAdapter(context.Background(), a, audio)
	close(audio)
	start := time.Now()
	err := waitErr(t, done)
	if !errors.Is(err, errFinishTimeout) || time.Since(start) > 3*time.Second {
		t.Fatalf("err = %v after %v, want errFinishTimeout", err, time.Since(start))
	}
	select {
	case <-finishReceived:
	default:
		t.Fatal("server never saw session.finish")
	}
}

// A speaker may say the same thing twice, or end a sentence with the word they
// say next. Each finished item is its own utterance; only a redelivered item is
// a duplicate.
func TestNormalizerKeepsRepeatedUtterances(t *testing.T) {
	type done struct{ item, raw, text, segment string }
	for name, turns := range map[string][]done{
		"same sentence twice": {
			{"i1", "Yes.", "Yes.", "Yes."},
			{"i2", "Yes.", "Yes. Yes.", "Yes."},
			{"i3", "Yes.", "Yes. Yes. Yes.", "Yes."},
		},
		"no spaces between sentences": {
			{"i1", "好", "好", "好"},
			{"i2", "好", "好好", "好"},
		},
		"previous sentence ends with it": {
			{"i1", "I know", "I know", "I know"},
			{"i2", "know", "I know know", "know"},
		},
		"redelivered item": {
			{"i1", "Yes.", "Yes.", "Yes."},
			{"i1", "Yes.", "Yes.", "Yes."},
			{"i2", "No.", "Yes. No.", "No."},
			{"i1", "Yes.", "Yes. No.", "Yes."},
		},
		"without an item id, compare the text": {
			{"", "Yes.", "Yes.", "Yes."},
			{"", "Yes.", "Yes.", ""},
		},
	} {
		for typeName, want := range map[string]string{
			"conversation.item.input_audio_transcription.completed": "source_done",
			"response.audio_transcript.done":                        "translation_done",
		} {
			t.Run(name+"/"+want, func(t *testing.T) {
				n := &streamNormalizer{}
				for i, turn := range turns {
					event, ok := n.normalize(typeName, map[string]any{"item_id": turn.item, "transcript": turn.raw})
					if !ok || event.Type != want || event.Text != turn.text ||
						event.SegmentText != turn.segment || event.SegmentID != turn.item {
						t.Fatalf("turn %d: got %+v, %v, want %+v", i+1, event, ok, turn)
					}
				}
			})
		}
	}
}
