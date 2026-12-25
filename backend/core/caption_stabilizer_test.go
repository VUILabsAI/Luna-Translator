package core

import "testing"

func TestCaptionStabilizerSuppressesExactDuplicatesAndPreservesRepeatedDoneWithoutID(t *testing.T) {
	s := NewCaptionStabilizer(CaptionStabilizerConfig{})

	e1 := Event{Type: "translation_update", TargetLanguage: "en", Text: "Hello world"}
	if _, ok := s.Process(e1); !ok {
		t.Fatal("expected first update to pass")
	}
	if _, ok := s.Process(e1); ok {
		t.Fatal("expected identical duplicate update to be suppressed")
	}

	// Repeated finalized segments WITH identical SegmentID are duplicates.
	d1 := Event{Type: "translation_done", TargetLanguage: "en", SegmentID: "seg-1", SegmentText: "Hello world."}
	if _, ok := s.Process(d1); !ok {
		t.Fatal("expected first done segment to pass")
	}
	if _, ok := s.Process(d1); ok {
		t.Fatal("expected duplicate done segment with same SegmentID to be suppressed")
	}

	// Legitimate repeated short sentences WITHOUT SegmentID must be preserved.
	rep := Event{Type: "translation_done", TargetLanguage: "en", Text: "Yes."}
	if _, ok := s.Process(rep); !ok {
		t.Fatal("expected first 'Yes.' to pass")
	}
	if _, ok := s.Process(rep); !ok {
		t.Fatal("expected repeated 'Yes.' without SegmentID to be preserved")
	}

	stats := s.Stats()
	if stats.DuplicatesSuppressed != 2 {
		t.Fatalf("expected 2 duplicates suppressed, got %d", stats.DuplicatesSuppressed)
	}
	if stats.FinalizedSegments != 3 {
		t.Fatalf("expected 3 finalized segments, got %d", stats.FinalizedSegments)
	}
}

func TestCaptionStabilizerSuppressesTruncationFlickerButAllowsShorterRevision(t *testing.T) {
	s := NewCaptionStabilizer(CaptionStabilizerConfig{ConfirmCount: 2})

	for _, txt := range []string{"Hello world", "Hello world today", "Hello world today we"} {
		if _, ok := s.Process(Event{Type: "translation_update", TargetLanguage: "en", Text: txt}); !ok {
			t.Fatalf("expected monotonic update %q to pass", txt)
		}
	}

	// Pure prefix truncation cutting into committed prefix is suppressed as flicker.
	if _, ok := s.Process(Event{Type: "translation_update", TargetLanguage: "en", Text: "Hel"}); ok {
		t.Fatal("expected transient truncation flicker to be suppressed")
	}
	if s.Stats().FlickersSuppressed != 1 {
		t.Fatalf("expected 1 flicker suppressed, got %d", s.Stats().FlickersSuppressed)
	}

	// A legitimate shorter semantic correction with revised wording must pass through.
	if _, ok := s.Process(Event{Type: "translation_update", TargetLanguage: "en", Text: "Hi there"}); !ok {
		t.Fatal("expected legitimate shorter revision to be preserved")
	}
}

func TestCaptionStabilizerIsolatesDualSourceStreamsAndLanguages(t *testing.T) {
	s := NewCaptionStabilizer(CaptionStabilizerConfig{ConfirmCount: 2})

	for _, txt := range []string{"今天我们", "今天我们讲声音", "今天我们讲声音传播"} {
		if _, ok := s.ProcessForStream("asr", Event{Type: "source_update", TargetLanguage: "en", Text: txt}); !ok {
			t.Fatalf("expected asr update %q to pass", txt)
		}
	}
	// Primary provider emitting a shorter source preview for the same target language
	// must not collide with the ASR stream's committed prefix.
	if _, ok := s.ProcessForStream("primary", Event{Type: "source_update", TargetLanguage: "en", Text: "今"}); !ok {
		t.Fatal("expected primary source stream to be isolated from asr stream")
	}
	// ASR stream itself still suppresses truncation flicker.
	if _, ok := s.ProcessForStream("asr", Event{Type: "source_update", TargetLanguage: "en", Text: "今"}); ok {
		t.Fatal("expected asr stream truncation flicker to be suppressed")
	}
}
