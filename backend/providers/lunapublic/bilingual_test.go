package lunapublic

import (
	"context"
	"encoding/binary"
	"encoding/json"
	"math"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"

	"github.com/gorilla/websocket"
)

func float32Bytes(samples ...float32) []byte {
	out := make([]byte, len(samples)*4)
	for i, s := range samples {
		binary.LittleEndian.PutUint32(out[i*4:], math.Float32bits(s))
	}
	return out
}

func TestBilingualAdapterTwoDirectionsAndAudio(t *testing.T) {
	upgrader := websocket.Upgrader{}
	var gotAuth string
	var gotStart bilingualStartRequest

	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		gotAuth = r.Header.Get("Authorization")
		ws, err := upgrader.Upgrade(w, r, nil)
		if err != nil {
			t.Errorf("upgrade: %v", err)
			return
		}
		defer ws.Close()

		_ = ws.WriteJSON(map[string]any{"type": "session_opened", "session_id": "bi-1"})
		if err := ws.ReadJSON(&gotStart); err != nil {
			t.Errorf("read start: %v", err)
			return
		}
		_ = ws.WriteJSON(map[string]any{"type": "started", "mod": gotStart.Mod, "enable_asr": true, "enable_tts": true, "enable_vad": true})

		// Receive one PCM chunk then finish.
		kind, _, err := ws.ReadMessage()
		if err != nil || kind != websocket.BinaryMessage {
			t.Errorf("expected binary PCM, got kind=%d err=%v", kind, err)
			return
		}
		// Turn 1: zh -> en
		_ = ws.WriteJSON(map[string]any{"type": "vad_started", "vad_id": 1, "start_ms": 0})
		_ = ws.WriteJSON(map[string]any{"type": "asr_partial", "vad_id": 1, "text": "你好"})
		_ = ws.WriteJSON(map[string]any{"type": "asr_final", "vad_id": 1, "text": "你好世界"})
		_ = ws.WriteJSON(map[string]any{"type": "direction", "vad_id": 1, "segment_id": "s1", "direction": "zh_to_en", "start_ms": 0})
		_ = ws.WriteJSON(map[string]any{"type": "translation", "vad_id": 1, "segment_id": "s1", "direction": "zh_to_en", "text": "Hello "})
		_ = ws.WriteJSON(map[string]any{"type": "translation", "vad_id": 1, "segment_id": "s1", "direction": "zh_to_en", "text": "world."})
		_ = ws.WriteJSON(map[string]any{"type": "speech_chunk", "vad_id": 1, "segment_id": "s1", "direction": "zh_to_en", "index": 0, "audio": map[string]any{"encoding": "pcm_f32le", "sample_rate": 24000, "samples": 2}})
		_ = ws.WriteMessage(websocket.BinaryMessage, float32Bytes(0.5, -0.5))
		_ = ws.WriteJSON(map[string]any{"type": "speech_done", "direction": "zh_to_en", "index": 0})
		_ = ws.WriteJSON(map[string]any{"type": "segment_complete", "vad_id": 1, "segment_id": "s1"})
		_ = ws.WriteJSON(map[string]any{"type": "vad_complete", "vad_id": 1, "start_ms": 0, "end_ms": 1200})

		// Wait for finish
		_, raw, err := ws.ReadMessage()
		if err != nil {
			t.Errorf("read finish: %v", err)
			return
		}
		var fin map[string]string
		_ = json.Unmarshal(raw, &fin)
		if fin["action"] != "finish" {
			t.Errorf("expected finish, got %s", raw)
		}

		// Turn 2: en -> zh
		_ = ws.WriteJSON(map[string]any{"type": "vad_started", "vad_id": "2", "start_ms": 1500})
		_ = ws.WriteJSON(map[string]any{"type": "asr_final", "vad_id": "2", "text": "Good morning"})
		_ = ws.WriteJSON(map[string]any{"type": "direction", "vad_id": "2", "segment_id": "s2", "direction": "en_to_zh", "start_ms": 1500})
		_ = ws.WriteJSON(map[string]any{"type": "translation", "vad_id": "2", "segment_id": "s2", "direction": "en_to_zh", "text": "早上好"})
		_ = ws.WriteJSON(map[string]any{"type": "segment_complete", "vad_id": "2", "segment_id": "s2"})
		_ = ws.WriteJSON(map[string]any{"type": "vad_complete", "vad_id": "2", "start_ms": 1500, "end_ms": 2500})
		_ = ws.WriteJSON(map[string]any{"type": "completed", "input_audio_ms": 2500})
	}))
	defer srv.Close()

	adapter := BilingualAdapter{
		APIKey:   "test-key",
		Endpoint: "ws" + strings.TrimPrefix(srv.URL, "http"),
		Mod:      "slow",
		Hotwords: []BilingualHotword{{ZH: "宇生月伴", EN: "VUI Labs"}},
	}
	audio := make(chan []byte, 1)
	audio <- make([]byte, 3200)
	close(audio)

	var got []BilingualEvent
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	if err := adapter.Run(ctx, true, audio, func(e BilingualEvent) bool {
		got = append(got, e)
		return true
	}); err != nil {
		t.Fatalf("Run failed: %v", err)
	}
	if gotAuth != "Bearer test-key" {
		t.Fatalf("got auth %q", gotAuth)
	}
	if gotStart.Action != "start" || gotStart.Mod != "slow" || !gotStart.EnableASR || !gotStart.EnableTTS || len(gotStart.Hotwords) != 1 {
		t.Fatalf("unexpected start request: %+v", gotStart)
	}

	var foundZHVerdict, foundENVerdict, foundENText, foundZHText, foundAudio bool
	for _, ev := range got {
		switch ev.Event.Type {
		case "utterance_side":
			if ev.SourceLanguage == "zh" && ev.Event.UtteranceID == "bvad-1" {
				foundZHVerdict = true
			}
			if ev.SourceLanguage == "en" && ev.Event.UtteranceID == "bvad-2" {
				foundENVerdict = true
			}
		case "translation_done":
			if ev.Event.TargetLanguage == "en" && ev.Event.EpochText == "Hello world." {
				foundENText = true
			}
			if ev.Event.TargetLanguage == "zh" && ev.Event.EpochText == "早上好" {
				foundZHText = true
			}
		case "audio":
			if ev.Event.TargetLanguage == "en" && ev.Event.SegmentID == "luna-bilingual-en-0" && ev.Event.Audio != "" {
				foundAudio = true
			}
		}
	}
	if !foundZHVerdict || !foundENVerdict || !foundENText || !foundZHText || !foundAudio {
		t.Fatalf("missing expected events: zhV=%v enV=%v enT=%v zhT=%v audio=%v got=%+v",
			foundZHVerdict, foundENVerdict, foundENText, foundZHText, foundAudio, got)
	}
}
