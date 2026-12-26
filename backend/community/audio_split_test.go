package community

import (
	"bytes"
	"encoding/base64"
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

// The macOS and iOS clients set maximumMessageSize to 1 MiB, and URLSession
// fails the WebSocket on a longer message.
func TestLongAudioChunkFitsTheMessageLimitOfNativeClients(t *testing.T) {
	const nativeLimit = 1 << 20
	sizes := []int{1000, 30 * 48_000, 480_000, 480_002}

	app := testApp(t, t.TempDir())
	app.providers["demo"] = burstProvider{sizes: sizes}
	server := httptest.NewServer(app)
	defer server.Close()
	status, ticket := request(t, app, "POST", "/api/consumer/ws/session", app.issueToken(), map[string]string{"provider": "demo"})
	if status != http.StatusOK {
		t.Fatalf("preflight: %d %+v", status, ticket)
	}
	ws, _, err := websocket.DefaultDialer.Dial("ws"+strings.TrimPrefix(server.URL, "http")+"/ws/translate", nil)
	if err != nil {
		t.Fatal(err)
	}
	defer ws.Close()
	_ = ws.SetReadDeadline(time.Now().Add(10 * time.Second))
	if err := ws.WriteJSON(map[string]any{
		"type": "start", "provider": "demo", "sessionId": ticket["sessionId"], "ticket": ticket["ticket"],
		"sourceLanguage": "en", "targetLanguages": []string{"zh"},
	}); err != nil {
		t.Fatal(err)
	}
	for range 2 {
		if err := ws.WriteMessage(websocket.BinaryMessage, make([]byte, 3200)); err != nil {
			t.Fatal(err)
		}
	}
	if err := ws.WriteJSON(map[string]string{"type": "stop"}); err != nil {
		t.Fatal(err)
	}

	var got []byte
	events := 0
	for {
		_, message, err := ws.ReadMessage()
		if err != nil {
			t.Fatal(err)
		}
		if len(message) > nativeLimit {
			t.Errorf("message of %d bytes, the native clients take %d", len(message), nativeLimit)
		}
		var event core.Event
		if err := json.Unmarshal(message, &event); err != nil {
			t.Fatal(err)
		}
		if event.Type == "audio" {
			pcm, err := base64.StdEncoding.DecodeString(event.Audio)
			if err != nil {
				t.Fatal(err)
			}
			if len(pcm)%2 != 0 {
				t.Errorf("an event with %d bytes splits a sample", len(pcm))
			}
			if event.TargetLanguage != "zh" {
				t.Errorf("target language %q", event.TargetLanguage)
			}
			got = append(got, pcm...)
			events++
		}
		if event.Type == "state" && event.State == "finished" {
			break
		}
	}

	var want []byte
	for i, size := range sizes {
		want = append(want, chunkPCM(i, size)...)
	}
	if !bytes.Equal(got, want) {
		t.Errorf("got %d bytes of audio, want %d", len(got), len(want))
	}
	if events != 1+3+1+2 {
		t.Errorf("got %d audio events", events)
	}
	replay, err := os.ReadFile(filepath.Join(app.cfg.DataDir, "audio", ticket["sessionId"].(string), "output-zh.wav"))
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(replay[44:], want) {
		t.Errorf("the replay holds %d bytes, want %d", len(replay)-44, len(want))
	}
}

func TestSplitAudioSharesTheDuration(t *testing.T) {
	pcm := make([]byte, 576_000)
	total := 12_000.0
	parts := splitAudio(core.Event{Type: "audio", AudioDurationMs: &total}, pcm)
	if len(parts) != 2 || *parts[0].AudioDurationMs != 10_000 || *parts[1].AudioDurationMs != 2_000 {
		t.Errorf("got %d parts, %v ms and %v ms", len(parts), *parts[0].AudioDurationMs, *parts[len(parts)-1].AudioDurationMs)
	}
	if total != 12_000 {
		t.Errorf("the original duration changed to %v ms", total)
	}
	for _, part := range splitAudio(core.Event{Type: "audio"}, pcm) {
		if part.AudioDurationMs != nil {
			t.Errorf("an unknown duration became %v ms", *part.AudioDurationMs)
		}
	}
}
