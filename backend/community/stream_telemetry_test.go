package community

import (
	"bytes"
	"context"
	"encoding/base64"
	"log"
	"simultrans/core"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/gorilla/websocket"
)

type syncLogBuffer struct {
	mu  sync.Mutex
	buf bytes.Buffer
}

func (b *syncLogBuffer) Write(p []byte) (int, error) {
	b.mu.Lock()
	defer b.mu.Unlock()
	return b.buf.Write(p)
}

func (b *syncLogBuffer) String() string {
	b.mu.Lock()
	defer b.mu.Unlock()
	return b.buf.String()
}

type stabilizerScriptedProvider struct {
	name   string
	events []core.Event
}

func (p stabilizerScriptedProvider) Name() string { return p.name }
func (p stabilizerScriptedProvider) Ready() bool  { return true }
func (p stabilizerScriptedProvider) Run(ctx context.Context, _ core.SessionConfig, input <-chan []byte, out chan<- core.Event) error {
	for range input {
	}
	for _, e := range p.events {
		select {
		case out <- e:
		case <-ctx.Done():
			return ctx.Err()
		}
	}
	return nil
}

func TestTranslateStabilizerOptInAndTelemetryLog(t *testing.T) {
	scripted := []core.Event{
		{Type: "translation_update", Text: "secret-phrase one"},
		{Type: "translation_update", Text: "secret-phrase one"}, // exact duplicate preview
		{Type: "translation_update", Text: "secret-phrase one two"},
		{Type: "translation_update", Text: "secret-phrase one two three"},
		{Type: "translation_update", Text: "secret"}, // strict prefix truncation flicker
		{Type: "translation_update", Text: "revised short line"}, // legitimate shorter correction
		{Type: "translation_done", Text: "Yes."},
		{Type: "translation_done", Text: "Yes."}, // legitimate repeated utterance without SegmentID
		{Type: "audio", Audio: base64.StdEncoding.EncodeToString([]byte{1, 0, 2, 0})},
	}

	runCase := func(enabled bool) ([]core.Event, string) {
		var logBuf syncLogBuffer
		prevOut := log.Writer()
		log.SetOutput(&logBuf)
		defer log.SetOutput(prevOut)

		app := testApp(t, t.TempDir())
		app.cfg.CaptionStabilizerEnabled = enabled
		app.providers["demo"] = stabilizerScriptedProvider{name: "demo-scripted", events: scripted}

		ws := dialCommunityStream(t, app, "demo")
		if err := ws.WriteMessage(websocket.BinaryMessage, make([]byte, 3200)); err != nil {
			t.Fatal(err)
		}
		if err := ws.WriteJSON(map[string]string{"type": "stop"}); err != nil {
			t.Fatal(err)
		}

		var got []core.Event
		_ = ws.SetReadDeadline(time.Now().Add(5 * time.Second))
		for {
			var ev core.Event
			if err := ws.ReadJSON(&ev); err != nil {
				t.Fatalf("read ws event: %v", err)
			}
			got = append(got, ev)
			if ev.Type == "state" && ev.State == "finished" {
				break
			}
		}
		_ = ws.Close()
		waitForSlotsDrained(t, app)
		return got, logBuf.String()
	}

	// Default (opt-in disabled): all preview updates pass through untouched.
	gotOff, logOff := runCase(false)
	updatesOff := 0
	for _, ev := range gotOff {
		if ev.Type == "translation_update" {
			updatesOff++
		}
	}
	if updatesOff != 6 {
		t.Fatalf("disabled stabilizer should forward all 6 updates, got %d", updatesOff)
	}
	if !strings.Contains(logOff, "session_telemetry") || !strings.Contains(logOff, "status=finished") {
		t.Fatalf("expected session_telemetry finished log, got: %s", logOff)
	}
	if strings.Contains(logOff, "secret-phrase") {
		t.Fatalf("telemetry log must never leak transcript text: %s", logOff)
	}

	// Opt-in enabled: suppresses 1 exact duplicate + 1 truncation flicker,
	// preserves shorter revised correction and both repeated "Yes." done events.
	gotOn, logOn := runCase(true)
	var updatesOn, donesOn []string
	for _, ev := range gotOn {
		switch ev.Type {
		case "translation_update":
			updatesOn = append(updatesOn, ev.Text)
		case "translation_done":
			donesOn = append(donesOn, ev.Text)
		}
	}
	if len(updatesOn) != 4 {
		t.Fatalf("enabled stabilizer expected 4 updates (2 suppressed), got %d: %v", len(updatesOn), updatesOn)
	}
	if updatesOn[len(updatesOn)-1] != "revised short line" {
		t.Fatalf("expected shorter semantic revision to pass, got %v", updatesOn)
	}
	if len(donesOn) != 2 || donesOn[0] != "Yes." || donesOn[1] != "Yes." {
		t.Fatalf("expected both repeated 'Yes.' done events without SegmentID, got %v", donesOn)
	}
	for _, want := range []string{"session_telemetry", "status=finished", "dup_suppressed=1", "flicker_suppressed=1"} {
		if !strings.Contains(logOn, want) {
			t.Fatalf("expected %q in telemetry log: %s", want, logOn)
		}
	}
}

func TestTranslateDualSourceStreamStabilizerIsolation(t *testing.T) {
	app := testApp(t, t.TempDir())
	app.cfg.CaptionStabilizerEnabled = true
	app.providers["luna"] = stabilizerScriptedProvider{
		name: "luna-primary",
		events: []core.Event{
			{Type: "source_update", Text: "今"},
			{Type: "translation_done", Text: "Today."},
		},
	}
	app.asr = stabilizerScriptedProvider{
		name: "asr-sidecar",
		events: []core.Event{
			{Type: "source_update", Text: "今天我们"},
			{Type: "source_update", Text: "今天我们讲声音"},
			{Type: "source_update", Text: "今天我们讲声音传播"},
			{Type: "source_update", Text: "今"}, // flicker on ASR stream only
		},
	}

	ws := dialCommunityStream(t, app, "luna")
	if err := ws.WriteMessage(websocket.BinaryMessage, make([]byte, 3200)); err != nil {
		t.Fatal(err)
	}
	if err := ws.WriteJSON(map[string]string{"type": "stop"}); err != nil {
		t.Fatal(err)
	}

	var shortSourceCount int
	_ = ws.SetReadDeadline(time.Now().Add(5 * time.Second))
	for {
		var ev core.Event
		if err := ws.ReadJSON(&ev); err != nil {
			t.Fatalf("read ws event: %v", err)
		}
		if ev.Type == "source_update" && ev.Text == "今" {
			shortSourceCount++
		}
		if ev.Type == "state" && ev.State == "finished" {
			break
		}
	}
	_ = ws.Close()
	waitForSlotsDrained(t, app)

	// Primary stream's "今" must pass; ASR stream's "今" truncation flicker must be suppressed.
	if shortSourceCount != 1 {
		t.Fatalf("expected exactly 1 short source_update (primary allowed, asr flicker suppressed), got %d", shortSourceCount)
	}
}
