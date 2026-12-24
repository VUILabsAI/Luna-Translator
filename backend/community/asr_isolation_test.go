package community

import (
	"context"
	"sync/atomic"
	"testing"
	"time"

	"github.com/gorilla/websocket"

	"simultrans/core"
)

// stallingASR stands in for the optional source recognition.
type stallingASR struct {
	reads  bool          // consume audio, but never finish after Stop
	start  chan struct{} // consume audio once closed, then finish normally
	heard  *atomic.Int64
	exited chan struct{}
}

func (stallingASR) Name() string { return "stalling-asr" }
func (stallingASR) Ready() bool  { return true }
func (p stallingASR) Run(ctx context.Context, _ core.SessionConfig, audio <-chan []byte, events chan<- core.Event) error {
	if p.exited != nil {
		defer close(p.exited)
	}
	if p.start != nil {
		<-p.start
	}
	if p.reads || p.start != nil {
		for chunk := range audio {
			if p.heard != nil {
				p.heard.Add(int64(len(chunk)))
			}
		}
	}
	if p.start != nil {
		events <- core.Event{Type: "source_done", Text: "late but complete"}
		return nil
	}
	<-ctx.Done()
	return ctx.Err()
}

func sendAudio(t *testing.T, ws *websocket.Conn, chunks int) {
	t.Helper()
	for range chunks {
		if err := ws.WriteMessage(websocket.BinaryMessage, make([]byte, 1000)); err != nil {
			t.Fatal(err)
		}
	}
}

// readToFinish returns how often each event type arrived until the session finished.
func readToFinish(t *testing.T, ws *websocket.Conn) map[string]int {
	t.Helper()
	seen := map[string]int{}
	for {
		var event core.Event
		if err := ws.ReadJSON(&event); err != nil {
			t.Fatalf("session did not finish: %v (seen %v)", err, seen)
		}
		if event.Type == "error" {
			t.Fatalf("optional recognition interrupted the translation: %+v", event)
		}
		if event.Type == "asr_error" && event.Error != "" {
			t.Fatalf("recognition must be reported as stopped, not as reconnecting: %+v", event)
		}
		seen[event.Type]++
		if event.State == "finished" {
			return seen
		}
	}
}

func stopStream(t *testing.T, ws *websocket.Conn) {
	t.Helper()
	if err := ws.WriteJSON(map[string]string{"type": "stop"}); err != nil {
		t.Fatal(err)
	}
}

func TestStalledASRDoesNotEndTranslation(t *testing.T) {
	app := testApp(t, t.TempDir())
	app.providers["luna"] = demoProvider{}
	exited := make(chan struct{})
	app.asr = stallingASR{exited: exited}
	ws := dialCommunityStream(t, app, "luna")
	sendAudio(t, ws, 2*asrInputChunks)
	select {
	case <-exited:
	case <-time.After(2 * time.Second):
		t.Fatal("stalled recognition was not stopped")
	}
	stopStream(t, ws)
	if seen := readToFinish(t, ws); seen["translation_done"] != 1 || seen["asr_error"] != 1 {
		t.Fatalf("want one translation and one recognition warning, got %v", seen)
	}
}

func TestASRThatNeverFinishesDoesNotHoldTheSession(t *testing.T) {
	old := asrFinishTimeout
	asrFinishTimeout = 50 * time.Millisecond
	t.Cleanup(func() { asrFinishTimeout = old })
	app := testApp(t, t.TempDir())
	app.providers["luna"] = demoProvider{}
	app.asr = stallingASR{reads: true}
	ws := dialCommunityStream(t, app, "luna")
	sendAudio(t, ws, 40)
	stopStream(t, ws)
	if seen := readToFinish(t, ws); seen["translation_done"] != 1 || seen["asr_error"] != 1 {
		t.Fatalf("want one translation and one recognition warning, got %v", seen)
	}
}

func TestSlowASRStartLosesNoAudio(t *testing.T) {
	app := testApp(t, t.TempDir())
	app.providers["luna"] = demoProvider{}
	start, heard := make(chan struct{}), &atomic.Int64{}
	app.asr = stallingASR{start: start, heard: heard}
	ws := dialCommunityStream(t, app, "luna")
	const chunks = 200
	sendAudio(t, ws, chunks)
	stopStream(t, ws)
	time.AfterFunc(200*time.Millisecond, func() { close(start) })
	seen := readToFinish(t, ws)
	if seen["source_done"] != 2 || seen["asr_error"] != 0 {
		t.Fatalf("want the late transcript next to the demo one and no warning, got %v", seen)
	}
	if heard.Load() != chunks*1000 {
		t.Fatalf("recognition heard %d of %d bytes", heard.Load(), chunks*1000)
	}
}
