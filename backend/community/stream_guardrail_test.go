package community

import (
	"simultrans/core"
	"testing"
	"time"

	"github.com/gorilla/websocket"
)

func TestTranslateGuardrailOptInStripsPreambleAndSuppressesDrift(t *testing.T) {
	scripted := []core.Event{
		{Type: "translation_done", Text: "Sure, here is the translation: Hello team."},
		{Type: "translation_done", Text: "As an AI language model, I cannot answer that question."},
		{Type: "translation_done", Text: "Let's review the roadmap."},
	}

	runCase := func(enabled bool) []string {
		app := testApp(t, t.TempDir())
		app.cfg.TranslationGuardrailEnabled = enabled
		app.providers["demo"] = stabilizerScriptedProvider{name: "demo-guardrail", events: scripted}

		ws := dialCommunityStream(t, app, "demo")
		if err := ws.WriteMessage(websocket.BinaryMessage, make([]byte, 3200)); err != nil {
			t.Fatal(err)
		}
		if err := ws.WriteJSON(map[string]string{"type": "stop"}); err != nil {
			t.Fatal(err)
		}

		var dones []string
		_ = ws.SetReadDeadline(time.Now().Add(5 * time.Second))
		for {
			var ev core.Event
			if err := ws.ReadJSON(&ev); err != nil {
				t.Fatalf("read ws event: %v", err)
			}
			if ev.Type == "translation_done" {
				dones = append(dones, ev.Text)
			}
			if ev.Type == "state" && ev.State == "finished" {
				break
			}
		}
		_ = ws.Close()
		waitForSlotsDrained(t, app)
		return dones
	}

	// Disabled (default): all 3 frames pass untouched.
	gotOff := runCase(false)
	if len(gotOff) != 3 {
		t.Fatalf("disabled guardrail should forward all 3 events, got %d: %v", len(gotOff), gotOff)
	}

	// Enabled: preamble stripped on #1, assistant drift suppressed on #2, normal #3 preserved.
	gotOn := runCase(true)
	if len(gotOn) != 2 || gotOn[0] != "Hello team." || gotOn[1] != "Let's review the roadmap." {
		t.Fatalf("unexpected guardrail output: %v", gotOn)
	}
}
