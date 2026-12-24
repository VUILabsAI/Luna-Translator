package community

import (
	"context"
	"net/http/httptest"
	"os"
	"path/filepath"
	"simultrans/core"
	"strings"
	"testing"
	"time"

	"github.com/gorilla/websocket"
)

func TestSessionStartedAnnouncesTimeLimit(t *testing.T) {
	app := testApp(t, t.TempDir())
	server := httptest.NewServer(app)
	defer server.Close()
	_, admitted := request(t, app, "POST", "/api/consumer/ws/session", app.issueToken(), map[string]string{"provider": "demo"})
	ws, _, err := websocket.DefaultDialer.Dial("ws"+strings.TrimPrefix(server.URL, "http")+"/ws/translate", nil)
	if err != nil {
		t.Fatal(err)
	}
	defer ws.Close()
	_ = ws.SetReadDeadline(time.Now().Add(3 * time.Second))
	before := time.Now().UnixMilli()
	if err := ws.WriteJSON(map[string]any{"type": "start", "provider": "demo", "sessionId": admitted["sessionId"], "ticket": admitted["ticket"], "sourceLanguage": "zh", "targetLanguages": []string{"en"}}); err != nil {
		t.Fatal(err)
	}
	var started struct {
		Type                     string
		TimeLimitMs, StartedAtMs int64
	}
	if err := ws.ReadJSON(&started); err != nil || started.Type != "session_started" {
		t.Fatalf("start stream: %+v %v", started, err)
	}
	received := time.Now().UnixMilli()
	_ = ws.WriteJSON(map[string]string{"type": "cancel"})
	waitForSlotsDrained(t, app)
	if started.TimeLimitMs != sessionTimeout.Milliseconds() || started.StartedAtMs < before || started.StartedAtMs > received {
		t.Fatalf("session_started does not announce the session limit: %+v", started)
	}
}

// lastWordsProvider still owes a translation when its input ends.
type lastWordsProvider struct{}

func (lastWordsProvider) Name() string { return "last-words-test" }
func (lastWordsProvider) Ready() bool  { return true }
func (lastWordsProvider) Run(ctx context.Context, _ core.SessionConfig, input <-chan []byte, out chan<- core.Event) error {
	for range input {
	}
	select {
	case <-time.After(350 * time.Millisecond):
		out <- core.Event{Type: "translation_done", Text: "last words"}
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}

func TestTimeLimitLetsProvidersFinish(t *testing.T) {
	prev := sessionTimeout
	sessionTimeout = 250 * time.Millisecond
	t.Cleanup(func() { sessionTimeout = prev })
	for _, tc := range []struct {
		name    string
		stopped bool
	}{{"speaking at the limit", false}, {"stopped before the limit", true}} {
		t.Run(tc.name, func(t *testing.T) {
			dir := t.TempDir()
			app := testApp(t, dir)
			app.providers["demo"] = lastWordsProvider{}
			ws := dialCommunityStream(t, app, "demo")
			if tc.stopped {
				_ = ws.WriteJSON(map[string]string{"type": "stop"})
			}
			ending, translated := false, false
			for {
				var event struct{ Type, Reason, State, Text string }
				if err := ws.ReadJSON(&event); err != nil {
					t.Fatalf("session was cut off: ending=%t translated=%t: %v", ending, translated, err)
				}
				if event.Type == "session_ending" && event.Reason == "session_time_limit" {
					ending = true
					// The Web client answers with stop and may have audio in flight.
					_ = ws.WriteMessage(websocket.BinaryMessage, make([]byte, 3200))
					_ = ws.WriteJSON(map[string]string{"type": "stop"})
				}
				translated = translated || event.Text == "last words"
				if event.State == "finished" {
					break
				}
			}
			if ending == tc.stopped || !translated {
				t.Fatalf("session_ending=%t translated=%t", ending, translated)
			}
			if entries, _ := os.ReadDir(filepath.Join(dir, "audio")); len(entries) != 0 {
				t.Fatalf("archived a session without input: %v", entries)
			}
		})
	}
}

func TestCancelDiscardsRecording(t *testing.T) {
	dir := t.TempDir()
	app := testApp(t, dir)
	ws := dialCommunityStream(t, app, "demo")
	if err := ws.WriteMessage(websocket.BinaryMessage, make([]byte, 32000)); err != nil {
		t.Fatal(err)
	}
	if err := ws.WriteJSON(map[string]string{"type": "cancel"}); err != nil {
		t.Fatal(err)
	}
	waitForSlotsDrained(t, app)
	entries, err := os.ReadDir(filepath.Join(dir, "audio"))
	if len(entries) != 0 || (err != nil && !os.IsNotExist(err)) {
		t.Fatalf("unexpected archived recording: %v %v", entries, err)
	}
}

func TestPruneExpiredShares(t *testing.T) {
	dir := t.TempDir()
	app := testApp(t, dir)
	path := filepath.Join(dir, "state.json")
	if err := os.WriteFile(path, []byte(`{"records":{},"shares":{"expired":{},"live":{"expiresAt":"2099-01-01T00:00:00Z"}}}`), 0600); err != nil {
		t.Fatal(err)
	}
	app = testApp(t, dir)
	check := func() {
		data, err := os.ReadFile(path)
		if err != nil || strings.Contains(string(data), "expired") || len(app.state.Shares) != 1 || app.state.Shares["live"].ExpiresAt.IsZero() {
			t.Errorf("unexpected shares: %s %v", data, err)
		}
	}
	check()
	app.state.Shares["expired"] = Share{}
	if err := app.save(); err != nil {
		t.Fatal(err)
	}
	check()
}

func TestDrainPersistsRecording(t *testing.T) {
	dir := t.TempDir()
	app := testApp(t, dir)
	ws := dialCommunityStream(t, app, "demo")
	if err := ws.WriteMessage(websocket.BinaryMessage, make([]byte, 32000)); err != nil {
		t.Fatal(err)
	}
	for {
		var event struct{ Type string }
		if err := ws.ReadJSON(&event); err != nil {
			t.Fatal(err)
		}
		if event.Type == "audio_done" {
			break
		}
	}
	select {
	case <-app.DrainSockets():
	case <-time.After(3 * time.Second):
		t.Fatal("socket did not drain")
	}
	files, err := filepath.Glob(filepath.Join(dir, "audio", "*", "input.wav"))
	if err != nil || len(files) != 1 {
		t.Fatalf("missing recording: %v %v", files, err)
	}
	if data, err := os.ReadFile(files[0]); err != nil || len(data) != 32044 {
		t.Fatalf("incomplete WAV: %d bytes, %v", len(data), err)
	}
}

func TestPruneArchives(t *testing.T) {
	app := testApp(t, t.TempDir())
	now := time.Now()
	old := now.Add(-archiveGrace - time.Hour)
	live, history, recent, orphan := "cs-"+randomID(), "cs-"+randomID(), "cs-"+randomID(), "cs-"+randomID()
	app.active[live] = true
	app.state.Records["history"] = map[string]any{"sessionId": "first:" + history}
	root := filepath.Join(app.cfg.DataDir, "audio")
	foreign := "cs-" + randomID()
	dirs := map[string]time.Time{foreign: old, live: old, history: old, recent: now, orphan: old, "other": old}
	for name, stamp := range dirs {
		dir := filepath.Join(root, name)
		if err := os.MkdirAll(dir, 0700); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(dir, "input.wav"), []byte("pcm"), 0600); err != nil {
			t.Fatal(err)
		}
		if name == foreign {
			if err := os.WriteFile(filepath.Join(dir, "notes.txt"), nil, 0600); err != nil {
				t.Fatal(err)
			}
		}
		if err := os.Chtimes(dir, stamp, stamp); err != nil {
			t.Fatal(err)
		}
	}
	if err := app.pruneArchives(t.Context(), now); err != nil {
		t.Fatal(err)
	}
	for name := range dirs {
		_, err := os.Stat(filepath.Join(root, name, "input.wav"))
		if name == orphan && !os.IsNotExist(err) || name != orphan && err != nil {
			t.Errorf("archive %s: %v", name, err)
		}
	}
}
