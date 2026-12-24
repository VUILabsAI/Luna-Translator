package openai

import (
	"bytes"
	"context"
	"encoding/base64"
	"encoding/binary"
	"math"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"

	"github.com/gorilla/websocket"

	"simultrans/core"
)

func TestAdapterReadyAndEndpoint(t *testing.T) {
	if (Adapter{}).Ready() {
		t.Fatal("empty adapter should not be ready")
	}
	a := Adapter{APIKey: "fixture-key"}
	if !a.Ready() {
		t.Fatal("adapter with key should be ready")
	}
	got, err := a.endpointURL()
	if err != nil {
		t.Fatalf("endpointURL: %v", err)
	}
	want := "wss://api.openai.com/v1/realtime?model=gpt-realtime"
	if got != want {
		t.Fatalf("endpointURL = %q, want %q", got, want)
	}

	custom := Adapter{APIKey: "fixture-key", Endpoint: "wss://gateway.example.com/realtime?api-version=2026", Model: "gpt-realtime-mini"}
	got, err = custom.endpointURL()
	if err != nil {
		t.Fatalf("custom endpointURL: %v", err)
	}
	if !strings.Contains(got, "api-version=2026") || !strings.Contains(got, "model=gpt-realtime-mini") {
		t.Fatalf("unexpected custom endpointURL: %q", got)
	}
}

func TestSessionUpdatePayload(t *testing.T) {
	a := Adapter{APIKey: "fixture-key", Voice: "marin", TranscribeModel: "gpt-4o-mini-transcribe"}
	payload := a.sessionUpdatePayload(core.SessionConfig{
		SourceLanguage: "en",
		TargetLanguage: "zh",
		Voice:          "Tina", // unsupported by OpenAI; should fall back to configured voice "marin"
	})
	if payload["type"] != "session.update" {
		t.Fatalf("unexpected type: %v", payload["type"])
	}
	session := payload["session"].(map[string]any)
	if session["type"] != "realtime" {
		t.Fatalf("session.type = %v, want realtime", session["type"])
	}
	modalities := session["output_modalities"].([]string)
	if len(modalities) != 1 || modalities[0] != "audio" {
		t.Fatalf("output_modalities = %v, want [audio]", modalities)
	}
	instructions := session["instructions"].(string)
	if !strings.Contains(instructions, "English") || !strings.Contains(instructions, "Chinese (Simplified)") {
		t.Fatalf("instructions missing languages: %q", instructions)
	}
	audio := session["audio"].(map[string]any)
	output := audio["output"].(map[string]any)
	if output["voice"] != "marin" {
		t.Fatalf("voice = %v, want marin", output["voice"])
	}

	textOnly := a.sessionUpdatePayload(core.SessionConfig{SourceLanguage: "zh", TargetLanguage: "en", TextOnly: true})
	textSession := textOnly["session"].(map[string]any)
	textMods := textSession["output_modalities"].([]string)
	if len(textMods) != 1 || textMods[0] != "text" {
		t.Fatalf("textOnly output_modalities = %v, want [text]", textMods)
	}
	if _, hasOutput := textSession["audio"].(map[string]any)["output"]; hasOutput {
		t.Fatal("textOnly session should not include audio.output")
	}
}

func TestPCM16Resampler16To24(t *testing.T) {
	// Generate 320 samples (20ms at 16 kHz) of a 440 Hz sine wave, split into odd-sized chunks.
	const totalIn = 320
	raw := make([]byte, totalIn*2)
	for i := 0; i < totalIn; i++ {
		sample := int16(math.Round(16000 * math.Sin(2*math.Pi*440*float64(i)/16000.0)))
		binary.LittleEndian.PutUint16(raw[i*2:], uint16(sample))
	}

	r := newPCM16Resampler16To24()
	var out []byte
	out = append(out, r.Process(raw[:102])...) // 51 samples (odd)
	out = append(out, r.Process(raw[102:300])...)
	out = append(out, r.Process(raw[300:])...)
	out = append(out, r.Flush()...)

	wantSamples := totalIn * 3 / 2
	if gotSamples := len(out) / 2; gotSamples != wantSamples {
		t.Fatalf("resampled length = %d samples, want %d", gotSamples, wantSamples)
	}
	// Verify zero-crossing count matches a 440 Hz sine over 20ms (~17-18 zero crossings).
	crossings := 0
	prev := int16(binary.LittleEndian.Uint16(out[0:]))
	for i := 1; i < len(out)/2; i++ {
		cur := int16(binary.LittleEndian.Uint16(out[i*2:]))
		if (prev < 0 && cur >= 0) || (prev > 0 && cur <= 0) {
			crossings++
		}
		prev = cur
	}
	if crossings < 16 || crossings > 19 {
		t.Fatalf("unexpected zero crossings for 440Hz sine: %d", crossings)
	}
}

func pcm16Bytes(samples ...int16) []byte {
	raw := make([]byte, 0, len(samples)*2)
	for _, sample := range samples {
		raw = binary.LittleEndian.AppendUint16(raw, uint16(sample))
	}
	return raw
}

func TestPCM16Resampler16To24Lookahead(t *testing.T) {
	r := newPCM16Resampler16To24()
	if got := r.Process(pcm16Bytes(0, 300)); !bytes.Equal(got, pcm16Bytes(0, 200)) {
		t.Fatalf("before lookahead: got %x, want [0 200]", got)
	}
	if got := r.Process(nil); len(got) != 0 {
		t.Fatalf("empty chunk emitted %x", got)
	}
	if got := r.Process(pcm16Bytes(600, 900)); !bytes.Equal(got, pcm16Bytes(400, 600, 800)) {
		t.Fatalf("after lookahead: got %x, want [400 600 800]", got)
	}
	if got := r.Flush(); !bytes.Equal(got, pcm16Bytes(900)) {
		t.Fatalf("final sample: got %x, want [900]", got)
	}
	if got := r.Flush(); len(got) != 0 {
		t.Fatalf("second flush emitted %x", got)
	}
}

func TestPCM16Resampler16To24Partitions(t *testing.T) {
	if got := newPCM16Resampler16To24().Flush(); len(got) != 0 {
		t.Fatalf("empty stream emitted %x", got)
	}
	for _, tc := range []struct {
		in, want []int16
	}{
		{[]int16{-7}, []int16{-7}},
		{[]int16{0, 300, 600, 900}, []int16{0, 200, 400, 600, 800, 900}},
		{[]int16{-32768, 32767, -32768, 0, -2}, []int16{-32768, 10922, 10922, -32768, -10923, -1, -2}},
	} {
		raw, want := pcm16Bytes(tc.in...), pcm16Bytes(tc.want...)
		// Each bit chooses whether to split at one of the sample boundaries.
		for mask := range 1 << (len(tc.in) - 1) {
			r := newPCM16Resampler16To24()
			var got []byte
			start := 0
			for i := 1; i < len(tc.in); i++ {
				if mask&(1<<(i-1)) != 0 {
					got = append(got, r.Process(raw[start:i*2])...)
					start = i * 2
				}
			}
			got = append(got, r.Process(raw[start:])...)
			got = append(got, r.Flush()...)
			if !bytes.Equal(got, want) {
				t.Fatalf("input %v, split mask %b: got %x, want %v", tc.in, mask, got, tc.want)
			}
		}
	}
}

func TestStreamNormalizerGAAndLegacyEvents(t *testing.T) {
	n := &streamNormalizer{}

	// Source delta + completed
	ev, ok := n.normalize("conversation.item.input_audio_transcription.delta", map[string]any{"delta": "Hello "})
	if !ok || ev.Type != "source_update" || ev.Text != "Hello" {
		t.Fatalf("source delta: %+v %v", ev, ok)
	}
	ev, ok = n.normalize("conversation.item.input_audio_transcription.completed", map[string]any{
		"item_id":    "item_1",
		"transcript": "Hello world.",
	})
	if !ok || ev.Type != "source_done" || ev.Text != "Hello world." || ev.SegmentID != "item_1" {
		t.Fatalf("source completed: %+v %v", ev, ok)
	}

	// GA translation delta + done
	ev, ok = n.normalize("response.output_audio_transcript.delta", map[string]any{"delta": "你好"})
	if !ok || ev.Type != "translation_update" || ev.Text != "你好" {
		t.Fatalf("GA translation delta: %+v %v", ev, ok)
	}
	ev, ok = n.normalize("response.output_audio_transcript.done", map[string]any{
		"item_id":    "resp_item_1",
		"transcript": "你好，世界。",
	})
	if !ok || ev.Type != "translation_done" || ev.Text != "你好，世界。" || ev.SegmentID != "resp_item_1" {
		t.Fatalf("GA translation done: %+v %v", ev, ok)
	}

	// Legacy audio delta
	audioBytes := make([]byte, 480) // 10ms at 24 kHz PCM16
	b64 := base64.StdEncoding.EncodeToString(audioBytes)
	ev, ok = n.normalize("response.audio.delta", map[string]any{"response_id": "resp_1", "delta": b64})
	if !ok || ev.Type != "audio" || ev.Audio != b64 || ev.AudioDurationMs == nil || math.Abs(*ev.AudioDurationMs-10.0) > 0.01 {
		t.Fatalf("audio delta: %+v %v", ev, ok)
	}

	// End of a sentence's audio, under the same ID as its deltas
	for _, typeName := range []string{"response.output_audio.done", "response.audio.done"} {
		ev, ok = n.normalize(typeName, map[string]any{"response_id": "resp_1", "item_id": "item_9"})
		if !ok || ev.Type != "audio_done" || ev.SegmentID != "item_9" {
			t.Fatalf("%s: %+v %v", typeName, ev, ok)
		}
	}
}

func TestAdapterRunEndToEndMock(t *testing.T) {
	var receivedAuth string
	var receivedAudio []byte
	var gotCommit, gotCreate bool
	upstreamDone := make(chan struct{})

	upstream := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		defer close(upstreamDone)
		receivedAuth = r.Header.Get("Authorization")
		ws, err := (&websocket.Upgrader{}).Upgrade(w, r, nil)
		if err != nil {
			t.Error(err)
			return
		}
		defer ws.Close()
		_ = ws.SetReadDeadline(time.Now().Add(5 * time.Second))
		_ = ws.SetWriteDeadline(time.Now().Add(5 * time.Second))

		var update map[string]any
		if err := ws.ReadJSON(&update); err != nil || update["type"] != "session.update" {
			t.Errorf("expected session.update, got %+v (%v)", update, err)
			return
		}
		_ = ws.WriteJSON(map[string]any{"type": "session.updated"})

		for {
			var msg map[string]any
			if err := ws.ReadJSON(&msg); err != nil {
				return
			}
			switch msg["type"] {
			case "input_audio_buffer.append":
				raw, err := base64.StdEncoding.DecodeString(msg["audio"].(string))
				if err != nil {
					t.Errorf("decode audio: %v", err)
					return
				}
				if gotCommit {
					t.Error("received audio after commit")
				}
				receivedAudio = append(receivedAudio, raw...)
			case "input_audio_buffer.commit":
				gotCommit = true
			case "response.create":
				gotCreate = true
				for _, payload := range []map[string]any{
					{"type": "response.created"},
					{"type": "conversation.item.input_audio_transcription.completed", "item_id": "in_1", "transcript": "Good morning."},
					{"type": "response.output_audio_transcript.delta", "delta": "早上好。"},
					{"type": "response.output_audio_transcript.done", "item_id": "out_1", "transcript": "早上好。"},
					{"type": "response.output_audio.delta", "item_id": "out_1", "delta": "AQACAA=="},
					{"type": "response.done"},
				} {
					if err := ws.WriteJSON(payload); err != nil {
						t.Error(err)
						return
					}
				}
				return
			}
		}
	}))
	defer upstream.Close()

	adapter := Adapter{
		APIKey:   "sk-test-fixture",
		Endpoint: "ws" + strings.TrimPrefix(upstream.URL, "http"),
	}
	audio := make(chan []byte, 4)
	events := make(chan core.Event, 32)
	// Exactly 100 ms: the final sample must be sent and counted to reach
	// the 2400-sample commit threshold. Split the ramp across two chunks.
	audio <- make([]byte, 1596*2)
	audio <- pcm16Bytes(0, 300)
	audio <- pcm16Bytes(600, 900)
	close(audio)

	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	if err := adapter.Run(ctx, core.SessionConfig{SourceLanguage: "en", TargetLanguage: "zh"}, audio, events); err != nil {
		t.Fatalf("Run failed: %v", err)
	}
	close(events)
	<-upstreamDone

	if receivedAuth != "Bearer sk-test-fixture" {
		t.Fatalf("auth = %q", receivedAuth)
	}
	if len(receivedAudio) != 4800 {
		t.Fatalf("received %d audio bytes, want 4800 (100 ms at 24 kHz)", len(receivedAudio))
	}
	wantTail := pcm16Bytes(0, 200, 400, 600, 800, 900)
	if tail := receivedAudio[len(receivedAudio)-len(wantTail):]; !bytes.Equal(tail, wantTail) {
		t.Fatalf("received audio tail %x, want %x", tail, wantTail)
	}
	if !gotCommit || !gotCreate {
		t.Fatalf("expected commit and response.create on stop (commit=%v create=%v)", gotCommit, gotCreate)
	}

	var sawReady, sawAudioCfg, sawSource, sawTrans, sawAudio, sawFinished bool
	for ev := range events {
		switch ev.Type {
		case "audio_config":
			if ev.SampleRate == 24000 {
				sawAudioCfg = true
			}
		case "state":
			if ev.State == "ready" {
				sawReady = true
			}
			if ev.State == "finished" {
				sawFinished = true
			}
		case "source_done":
			if ev.Text == "Good morning." {
				sawSource = true
			}
		case "translation_done":
			if ev.Text == "早上好。" {
				sawTrans = true
			}
		case "audio":
			if ev.Audio == "AQACAA==" {
				sawAudio = true
			}
		case "error":
			t.Fatalf("unexpected error event: %+v", ev)
		}
	}
	if !sawReady || !sawAudioCfg || !sawSource || !sawTrans || !sawAudio || !sawFinished {
		t.Fatalf("missing expected events: ready=%v audioCfg=%v source=%v trans=%v audio=%v finished=%v",
			sawReady, sawAudioCfg, sawSource, sawTrans, sawAudio, sawFinished)
	}
}

// runFakeUpstream runs Adapter.Run against a fake server. After the client's
// response.create (sent when input ends) the server calls script; it returns the
// Run error and every emitted event.
func runFakeUpstream(t *testing.T, script func(ws *websocket.Conn)) (error, []core.Event) {
	t.Helper()
	upstream := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		ws, err := (&websocket.Upgrader{}).Upgrade(w, r, nil)
		if err != nil {
			t.Error(err)
			return
		}
		defer ws.Close()
		_ = ws.SetReadDeadline(time.Now().Add(5 * time.Second))
		for {
			var msg map[string]any
			if err := ws.ReadJSON(&msg); err != nil {
				return
			}
			if msg["type"] == "response.create" {
				script(ws)
				return
			}
		}
	}))
	defer upstream.Close()

	adapter := Adapter{APIKey: "sk-test-fixture", Endpoint: "ws" + strings.TrimPrefix(upstream.URL, "http")}
	audio := make(chan []byte, 1)
	events := make(chan core.Event, 64)
	audio <- make([]byte, 5120)
	close(audio)
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	err := adapter.Run(ctx, core.SessionConfig{SourceLanguage: "en", TargetLanguage: "zh"}, audio, events)
	close(events)
	var got []core.Event
	for ev := range events {
		got = append(got, ev)
	}
	return err, got
}

func TestRunMidResponseDisconnectAfterFinishIsError(t *testing.T) {
	err, events := runFakeUpstream(t, func(ws *websocket.Conn) {
		_ = ws.WriteJSON(map[string]any{"type": "response.created"})
		_ = ws.WriteJSON(map[string]any{"type": "response.output_audio_transcript.delta", "delta": "早"})
		// Drop the connection without a close frame while the response is active.
		_ = ws.UnderlyingConn().Close()
	})
	if err == nil {
		t.Fatal("Run returned nil for a truncated response")
	}
	for _, ev := range events {
		if ev.Type == "state" && ev.State == "finished" {
			t.Fatalf("truncated response reported as finished: %+v", events)
		}
	}
}

func TestRunUpstreamErrorFrameReturnsErrorWithoutEmitting(t *testing.T) {
	err, events := runFakeUpstream(t, func(ws *websocket.Conn) {
		_ = ws.WriteJSON(map[string]any{"type": "error", "error": map[string]any{"message": "quota exceeded"}})
		time.Sleep(200 * time.Millisecond)
	})
	if err == nil || !strings.Contains(err.Error(), "quota exceeded") {
		t.Fatalf("Run error = %v, want quota exceeded", err)
	}
	// The community relay turns the returned error into the single client-facing
	// error event, so the adapter must not also emit one.
	for _, ev := range events {
		if ev.Type == "error" {
			t.Fatalf("adapter emitted an error event in addition to returning it: %+v", ev)
		}
	}
}

func TestFinishDrainsLateTranscriptionBeforeFinished(t *testing.T) {
	old := lateTranscriptDrain
	lateTranscriptDrain = 500 * time.Millisecond
	defer func() { lateTranscriptDrain = old }()

	err, events := runFakeUpstream(t, func(ws *websocket.Conn) {
		_ = ws.WriteJSON(map[string]any{"type": "response.created"})
		_ = ws.WriteJSON(map[string]any{"type": "response.done"})
		time.Sleep(100 * time.Millisecond)
		_ = ws.WriteJSON(map[string]any{"type": "conversation.item.input_audio_transcription.completed", "item_id": "in_1", "transcript": "Late words."})
		time.Sleep(700 * time.Millisecond) // hold the socket open past the drain window
	})
	if err != nil {
		t.Fatalf("Run: %v", err)
	}
	source, finished := -1, -1
	for i, ev := range events {
		if ev.Type == "source_done" && ev.Text == "Late words." {
			source = i
		}
		if ev.Type == "state" && ev.State == "finished" {
			finished = i
		}
	}
	if source < 0 || finished < 0 || source > finished {
		t.Fatalf("want late source_done before finished, got source=%d finished=%d events=%+v", source, finished, events)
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
		"next sentence starts with the previous one": {
			{"i1", "Yes", "Yes", "Yes"},
			{"i2", "Yes, sure.", "Yes Yes, sure.", "Yes, sure."},
		},
	} {
		for typeName, want := range map[string]string{
			"conversation.item.input_audio_transcription.completed": "source_done",
			"response.output_audio_transcript.done":                 "translation_done",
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

func TestFinishWaitsForActiveResponseAfterBenignShutdownErrors(t *testing.T) {
	old := lateTranscriptDrain
	lateTranscriptDrain = 80 * time.Millisecond
	defer func() { lateTranscriptDrain = old }()

	t.Run("conversation_already_has_active_response", func(t *testing.T) {
		err, events := runFakeUpstream(t, func(ws *websocket.Conn) {
			_ = ws.WriteJSON(map[string]any{"type": "response.created"})
			_ = ws.WriteJSON(map[string]any{
				"type": "error",
				"error": map[string]any{
					"code":    "conversation_already_has_active_response",
					"message": "Conversation already has an active response in progress",
				},
			})
			_ = ws.WriteJSON(map[string]any{"type": "response.output_audio_transcript.delta", "delta": "你好"})
			time.Sleep(250 * time.Millisecond)
			_ = ws.WriteJSON(map[string]any{
				"type":       "response.output_audio_transcript.done",
				"item_id":    "out_1",
				"transcript": "你好，世界。",
			})
			_ = ws.WriteJSON(map[string]any{
				"type":    "response.output_audio.delta",
				"item_id": "out_1",
				"delta":   "AQACAA==",
			})
			_ = ws.WriteJSON(map[string]any{"type": "response.done"})
		})
		if err != nil {
			t.Fatalf("Run: %v", err)
		}
		trans, audioIdx, finished := -1, -1, -1
		for i, ev := range events {
			if ev.Type == "translation_done" && ev.Text == "你好，世界。" {
				trans = i
			}
			if ev.Type == "audio" && ev.Audio == "AQACAA==" {
				audioIdx = i
			}
			if ev.Type == "state" && ev.State == "finished" {
				finished = i
			}
		}
		if trans < 0 || audioIdx < 0 || finished < 0 || trans > finished || audioIdx > finished {
			t.Fatalf("final response truncated before finished: trans=%d audio=%d finished=%d events=%+v",
				trans, audioIdx, finished, events)
		}
	})

	t.Run("input_audio_buffer_commit_empty_during_active_response", func(t *testing.T) {
		upstream := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			ws, err := (&websocket.Upgrader{}).Upgrade(w, r, nil)
			if err != nil {
				t.Error(err)
				return
			}
			defer ws.Close()
			_ = ws.SetReadDeadline(time.Now().Add(5 * time.Second))
			sentCreated := false
			for {
				var msg map[string]any
				if err := ws.ReadJSON(&msg); err != nil {
					return
				}
				if msg["type"] == "input_audio_buffer.append" && !sentCreated {
					sentCreated = true
					_ = ws.WriteJSON(map[string]any{"type": "response.created"})
				}
				if msg["type"] == "input_audio_buffer.commit" {
					_ = ws.WriteJSON(map[string]any{
						"type": "error",
						"error": map[string]any{
							"code":    "input_audio_buffer_commit_empty",
							"message": "Error committing input audio buffer: buffer too small.",
						},
					})
					time.Sleep(250 * time.Millisecond)
					_ = ws.WriteJSON(map[string]any{
						"type":       "response.output_audio_transcript.done",
						"item_id":    "out_2",
						"transcript": "再见。",
					})
					_ = ws.WriteJSON(map[string]any{"type": "response.done"})
					return
				}
			}
		}))
		defer upstream.Close()

		adapter := Adapter{APIKey: "sk-test-fixture", Endpoint: "ws" + strings.TrimPrefix(upstream.URL, "http")}
		audio := make(chan []byte, 2)
		events := make(chan core.Event, 64)
		audio <- make([]byte, 5120)
		time.Sleep(30 * time.Millisecond)
		close(audio)
		ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
		defer cancel()
		if err := adapter.Run(ctx, core.SessionConfig{SourceLanguage: "en", TargetLanguage: "zh"}, audio, events); err != nil {
			t.Fatalf("Run: %v", err)
		}
		close(events)
		var got []core.Event
		for ev := range events {
			got = append(got, ev)
		}
		trans, finished := -1, -1
		for i, ev := range got {
			if ev.Type == "translation_done" && ev.Text == "再见。" {
				trans = i
			}
			if ev.Type == "state" && ev.State == "finished" {
				finished = i
			}
		}
		if trans < 0 || finished < 0 || trans > finished {
			t.Fatalf("active response truncated on commit_empty: trans=%d finished=%d events=%+v",
				trans, finished, got)
		}
	})

	t.Run("input_audio_buffer_commit_empty_without_active_response_finishes", func(t *testing.T) {
		err, events := runFakeUpstream(t, func(ws *websocket.Conn) {
			_ = ws.WriteJSON(map[string]any{
				"type": "error",
				"error": map[string]any{
					"code":    "input_audio_buffer_commit_empty",
					"message": "Error committing input audio buffer: buffer too small.",
				},
			})
		})
		if err != nil {
			t.Fatalf("Run: %v", err)
		}
		var sawFinished bool
		for _, ev := range events {
			if ev.Type == "state" && ev.State == "finished" {
				sawFinished = true
			}
		}
		if !sawFinished {
			t.Fatalf("expected finished event after benign commit_empty with no active response: %+v", events)
		}
	})
}

// runStopSession speaks for 160 ms and then ends the input. Once the server has heard that,
// it sends the chunks of rest first. onMessage answers every message of the client; it
// returns false to stop reading.
func runStopSession(t *testing.T, onMessage func(ws *websocket.Conn, typeName string) bool, rest ...[]byte) (error, []core.Event) {
	t.Helper()
	upstream := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		ws, err := (&websocket.Upgrader{}).Upgrade(w, r, nil)
		if err != nil {
			t.Error(err)
			return
		}
		defer ws.Close()
		_ = ws.SetReadDeadline(time.Now().Add(5 * time.Second))
		for {
			var msg map[string]any
			if err := ws.ReadJSON(&msg); err != nil {
				return
			}
			typeName, _ := msg["type"].(string)
			if !onMessage(ws, typeName) {
				return
			}
		}
	}))
	defer upstream.Close()

	adapter := Adapter{APIKey: "sk-test-fixture", Endpoint: "ws" + strings.TrimPrefix(upstream.URL, "http")}
	audio := make(chan []byte, 1)
	events := make(chan core.Event)
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	done := make(chan error, 1)
	go func() {
		err := adapter.Run(ctx, core.SessionConfig{SourceLanguage: "en", TargetLanguage: "zh"}, audio, events)
		close(events)
		done <- err
	}()
	audio <- make([]byte, 5120)
	stopped := false
	var got []core.Event
	for ev := range events {
		got = append(got, ev)
		// The server has heard the audio, so the client may stop now.
		if ev.Type == "source_update" && !stopped {
			stopped = true
			for _, chunk := range rest {
				audio <- chunk
			}
			close(audio)
		}
	}
	return <-done, got
}

func eventIndex(events []core.Event, match func(core.Event) bool) int {
	for i, ev := range events {
		if match(ev) {
			return i
		}
	}
	return -1
}

func requireTranslatedThenFinished(t *testing.T, err error, events []core.Event, text string) {
	t.Helper()
	if err != nil {
		t.Fatalf("Run: %v", err)
	}
	translated := eventIndex(events, func(ev core.Event) bool { return ev.Type == "translation_done" && strings.HasSuffix(ev.Text, text) })
	finished := eventIndex(events, func(ev core.Event) bool { return ev.Type == "state" && ev.State == "finished" })
	if translated < 0 || finished < translated {
		t.Fatalf("want %q translated before finished, got translated=%d finished=%d events=%+v", text, translated, finished, events)
	}
}

// Committing audio does not make the model respond. With the previous sentence still being
// translated at Stop, the last one needs its own request once that translation is done.
func TestStopDuringResponseTranslatesLastSentence(t *testing.T) {
	err, events := runStopSession(t, func(ws *websocket.Conn, typeName string) bool {
		switch typeName {
		case "input_audio_buffer.append":
			_ = ws.WriteJSON(map[string]any{"type": "response.created"})
			_ = ws.WriteJSON(map[string]any{"type": "conversation.item.input_audio_transcription.delta", "delta": "First"})
		case "input_audio_buffer.commit":
			_ = ws.WriteJSON(map[string]any{"type": "input_audio_buffer.committed", "item_id": "in_2"})
			_ = ws.WriteJSON(map[string]any{"type": "response.output_audio_transcript.done", "item_id": "out_1", "transcript": "第一。"})
			_ = ws.WriteJSON(map[string]any{"type": "response.done"})
		case "response.create":
			_ = ws.WriteJSON(map[string]any{"type": "response.created"})
			_ = ws.WriteJSON(map[string]any{"type": "response.output_audio_transcript.done", "item_id": "out_2", "transcript": "最后。"})
			_ = ws.WriteJSON(map[string]any{"type": "response.done"})
		}
		return true
	})
	requireTranslatedThenFinished(t, err, events, "最后。")
}

// The server commits a finished sentence itself. When Stop follows right after, its response
// can start while the adapter is already waiting for late transcripts.
func TestStopWaitsForResponseThatStartsLate(t *testing.T) {
	old := lateTranscriptDrain
	lateTranscriptDrain = 300 * time.Millisecond
	defer func() { lateTranscriptDrain = old }()

	err, events := runStopSession(t, func(ws *websocket.Conn, typeName string) bool {
		if typeName != "input_audio_buffer.append" {
			return true
		}
		_ = ws.WriteJSON(map[string]any{"type": "input_audio_buffer.committed", "item_id": "in_1"})
		_ = ws.WriteJSON(map[string]any{"type": "conversation.item.input_audio_transcription.delta", "delta": "Last"})
		time.Sleep(100 * time.Millisecond)
		_ = ws.WriteJSON(map[string]any{"type": "response.created"})
		time.Sleep(400 * time.Millisecond)
		_ = ws.WriteJSON(map[string]any{"type": "response.output_audio_transcript.done", "item_id": "out_1", "transcript": "最后。"})
		_ = ws.WriteJSON(map[string]any{"type": "response.done"})
		return true
	})
	requireTranslatedThenFinished(t, err, events, "最后。")
}

// The server commits a sentence when it hears a pause. Audio sent after that pause is not
// part of it, even when the commit is only noticed after that audio was sent.
func TestStopCommitsAudioSentAfterServerCommit(t *testing.T) {
	old := lateTranscriptDrain
	lateTranscriptDrain = 100 * time.Millisecond
	defer func() { lateTranscriptDrain = old }()

	for name, tc := range map[string]struct {
		rest        [][]byte
		wantCommits int
	}{
		"new sentence before stop": {rest: [][]byte{make([]byte, 5120)}, wantCommits: 1},
		"nothing new before stop":  {wantCommits: 0},
	} {
		t.Run(name, func(t *testing.T) {
			appends, commits := 0, 0
			err, events := runStopSession(t, func(ws *websocket.Conn, typeName string) bool {
				switch typeName {
				case "input_audio_buffer.append":
					if appends++; appends > 1 {
						return true
					}
					_ = ws.WriteJSON(map[string]any{"type": "input_audio_buffer.speech_stopped", "audio_end_ms": 160, "item_id": "in_1"})
					_ = ws.WriteJSON(map[string]any{"type": "input_audio_buffer.committed", "item_id": "in_1"})
					_ = ws.WriteJSON(map[string]any{"type": "conversation.item.input_audio_transcription.delta", "delta": "First"})
				case "input_audio_buffer.commit":
					commits++
				case "response.create":
					_ = ws.WriteJSON(map[string]any{"type": "response.created"})
					_ = ws.WriteJSON(map[string]any{"type": "response.output_audio_transcript.done", "item_id": "out_2", "transcript": "最后。"})
					_ = ws.WriteJSON(map[string]any{"type": "response.done"})
				}
				return true
			}, tc.rest...)
			if tc.wantCommits > 0 {
				requireTranslatedThenFinished(t, err, events, "最后。")
			} else if err != nil {
				t.Fatalf("Run: %v", err)
			}
			if commits != tc.wantCommits {
				t.Fatalf("commits = %d, want %d", commits, tc.wantCommits)
			}
		})
	}
}

// A failed response has no error frame. Without its own error the sentence would just be missing.
func TestFailedResponseEndsSession(t *testing.T) {
	for name, tc := range map[string]struct {
		response map[string]any
		wantErr  string // empty when the session goes on
	}{
		"failed with a message": {
			response: map[string]any{"status": "failed", "status_details": map[string]any{
				"type": "failed",
				"error": map[string]any{
					"type": "insufficient_quota", "code": "insufficient_quota", "message": "You exceeded your current quota.",
				},
			}},
			wantErr: "You exceeded your current quota.",
		},
		"failed with a code": {
			response: map[string]any{"status": "failed", "status_details": map[string]any{
				"type": "failed", "error": map[string]any{"type": "tokens", "code": "rate_limit_exceeded"},
			}},
			wantErr: "rate_limit_exceeded",
		},
		"failed without details": {
			response: map[string]any{"status": "failed", "status_details": nil},
			wantErr:  "OpenAI Realtime response failed",
		},
		"cancelled": {
			response: map[string]any{"status": "cancelled", "status_details": map[string]any{
				"type": "cancelled", "reason": "turn_detected",
			}},
		},
		"incomplete": {
			response: map[string]any{"status": "incomplete", "status_details": map[string]any{
				"type": "incomplete", "reason": "max_output_tokens",
			}},
		},
		"completed": {response: map[string]any{"status": "completed", "status_details": nil}},
	} {
		t.Run(name, func(t *testing.T) {
			err, events := runFakeUpstream(t, func(ws *websocket.Conn) {
				_ = ws.WriteJSON(map[string]any{"type": "response.created"})
				_ = ws.WriteJSON(map[string]any{"type": "response.done", "response": tc.response})
				_ = ws.WriteJSON(map[string]any{"type": "response.output_audio_transcript.done", "item_id": "out_2", "transcript": "下一句。"})
			})
			next := eventIndex(events, func(ev core.Event) bool { return ev.Type == "translation_done" })
			if tc.wantErr == "" {
				if err != nil || next < 0 {
					t.Fatalf("session must go on: err=%v events=%+v", err, events)
				}
				return
			}
			if err == nil || err.Error() != tc.wantErr || next >= 0 {
				t.Fatalf("err = %v, want %q; events=%+v", err, tc.wantErr, events)
			}
		})
	}
}
