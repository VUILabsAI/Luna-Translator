package core

import (
	"strings"
	"testing"
	"time"
)

func TestSessionTelemetryComputesMilestonesAndRedactsContent(t *testing.T) {
	base := time.Unix(1_700_000_000, 0)
	current := base
	clock := func() time.Time { return current }

	var hookSummary *SessionLatencySummary
	tel := NewSessionTelemetryWithClock(
		"cs-test-session",
		"luna",
		"zh",
		[]string{"en", "ja"},
		clock,
		func(s SessionLatencySummary) { hookSummary = &s },
	)

	current = base.Add(200 * time.Millisecond)
	tel.RecordAudioIn(3200)

	current = base.Add(700 * time.Millisecond)
	tel.RecordEvent(Event{Type: "source_update", Text: "secret transcript should never be logged"})

	current = base.Add(1400 * time.Millisecond)
	tel.RecordEvent(Event{Type: "translation_update", Text: "secret translation should never be logged"})

	current = base.Add(1950 * time.Millisecond)
	tel.RecordEvent(Event{Type: "audio", Audio: "AAAA"})

	current = base.Add(5000 * time.Millisecond)
	tel.RecordStop()

	current = base.Add(5600 * time.Millisecond)
	summary := tel.Finish("finished", CaptionStabilizerStats{DuplicatesSuppressed: 3, FlickersSuppressed: 1})

	if summary.AudioInToFirstSourceMs == nil || *summary.AudioInToFirstSourceMs != 500 {
		t.Fatalf("expected first_source_ms=500, got %v", summary.AudioInToFirstSourceMs)
	}
	if summary.AudioInToFirstTranslationMs == nil || *summary.AudioInToFirstTranslationMs != 1200 {
		t.Fatalf("expected ttft_ms=1200, got %v", summary.AudioInToFirstTranslationMs)
	}
	if summary.AudioInToFirstAudioMs == nil || *summary.AudioInToFirstAudioMs != 1750 {
		t.Fatalf("expected ttfa_ms=1750, got %v", summary.AudioInToFirstAudioMs)
	}
	if summary.StopToFinishMs == nil || *summary.StopToFinishMs != 600 {
		t.Fatalf("expected stop_to_finish_ms=600, got %v", summary.StopToFinishMs)
	}
	if hookSummary == nil || hookSummary.SessionID != "cs-test-session" {
		t.Fatal("expected telemetry hook to receive completed summary")
	}

	line := summary.LogLine()
	if strings.Contains(line, "secret") {
		t.Fatalf("telemetry log line must never leak user text: %s", line)
	}
	for _, want := range []string{"provider=luna", "ttft_ms=1200", "ttfa_ms=1750", "dup_suppressed=3", "flicker_suppressed=1"} {
		if !strings.Contains(line, want) {
			t.Fatalf("expected %q in log line %q", want, line)
		}
	}
}
