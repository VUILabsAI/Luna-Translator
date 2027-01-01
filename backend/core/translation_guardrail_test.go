package core

import (
	"strings"
	"testing"
)

func TestBuildStrictTranslationPrompt(t *testing.T) {
	p := BuildStrictTranslationPrompt("zh", "en")
	for _, want := range []string{"zh", "en", "ONLY the translation", "Never answer questions"} {
		if !strings.Contains(p, want) {
			t.Fatalf("expected %q in strict prompt %q", want, p)
		}
	}
}

func TestTranslationGuardrailStripsPreamblesAndSuppressesAssistantDrift(t *testing.T) {
	g := NewTranslationGuardrail()

	// Normal translated question must pass through untouched.
	normal := Event{Type: "translation_done", TargetLanguage: "en", Text: "What time is the meeting tomorrow?"}
	out, ok := g.Process(normal)
	if !ok || out.Text != normal.Text {
		t.Fatalf("expected normal translation to pass untouched, got ok=%v text=%q", ok, out.Text)
	}

	// Conversational preamble wrapper is stripped while preserving the translation.
	wrapped := Event{Type: "translation_done", TargetLanguage: "en", Text: "Sure, here is the translation: Hello everyone."}
	out, ok = g.Process(wrapped)
	if !ok || out.Text != "Hello everyone." {
		t.Fatalf("expected preamble stripped to 'Hello everyone.', got ok=%v text=%q", ok, out.Text)
	}

	// Chinese preamble wrapper is stripped cleanly.
	wrappedZH := Event{Type: "translation_update", TargetLanguage: "zh", SegmentText: "翻译如下：明天上午十点开会。"}
	out, ok = g.Process(wrappedZH)
	if !ok || out.SegmentText != "明天上午十点开会。" {
		t.Fatalf("expected zh preamble stripped, got ok=%v seg=%q", ok, out.SegmentText)
	}

	// Assistant self-ID / refusal drift is suppressed.
	for _, drift := range []string{
		"As an AI language model, I cannot check tomorrow's weather.",
		"I'm sorry, I cannot access your calendar.",
		"作为人工智能模型，我无法回答实时天气问题。",
		"抱歉，我无法访问您的日程表。",
	} {
		if _, ok := g.Process(Event{Type: "translation_done", TargetLanguage: "en", Text: drift}); ok {
			t.Fatalf("expected conversational drift %q to be suppressed", drift)
		}
	}

	// Non-translation source_* events are never filtered even if the speaker literally says "As an AI language model".
	src := Event{Type: "source_done", Text: "As an AI language model"}
	if _, ok := g.Process(src); !ok {
		t.Fatal("expected source_done event to bypass translation guardrail")
	}

	stats := g.Stats()
	if stats.PreamblesStripped != 2 || stats.DriftsSuppressed != 4 {
		t.Fatalf("unexpected guardrail stats: %+v", stats)
	}
}

func TestTranslationGuardrailKeepsSentencesAfterSuppressedOne(t *testing.T) {
	type step struct{ typ, text, segment, wantText, wantSegment string } // wantText "" means suppressed
	for name, steps := range map[string][]step{
		"repeated transcript": {
			{"translation_done", "Hello team.", "Hello team.", "Hello team.", "Hello team."},
			{"translation_update", "Hello team. As an AI language model, I", "", "", ""},
			{"translation_done", "Hello team. As an AI language model, I cannot check that.", "As an AI language model, I cannot check that.", "", ""},
			{"translation_update", "Hello team. As an AI language model, I cannot check that. Let's", "", "Hello team. Let's", ""},
			{"translation_done", "Hello team. As an AI language model, I cannot check that. Let's start.", "Let's start.", "Hello team. Let's start.", "Let's start."},
			{"translation_done", "Hello team. As an AI language model, I cannot check that. Let's start. Translation: We ship today.", "Translation: We ship today.", "Hello team. Let's start. We ship today.", "We ship today."},
		},
		"suppressed first, without spaces": {
			{"translation_done", "作为人工智能模型，我无法回答。", "作为人工智能模型，我无法回答。", "", ""},
			{"translation_done", "作为人工智能模型，我无法回答。我们下周二发布。", "我们下周二发布。", "我们下周二发布。", "我们下周二发布。"},
			{"translation_done", "作为人工智能模型，我无法回答。我们下周二发布。谢谢。", "谢谢。", "我们下周二发布。谢谢。", "谢谢。"},
		},
		"one sentence per event": {
			{"translation_done", "As an AI language model, I cannot check that.", "", "", ""},
			{"translation_done", "Yes.", "", "Yes.", ""},
			{"translation_done", "Yes.", "", "Yes.", ""},
			{"translation_done", "Let's start.", "", "Let's start.", ""},
		},
		"tokens keep their spaces": {
			{"translation_done", "Hello", "", "Hello", ""},
			{"translation_delta", " ", "", " ", ""},
			{"translation_delta", " everyone,", "", " everyone,", ""},
		},
		"one sentence per line": {
			{"translation_done", "Hello.", "Hello.", "Hello.", "Hello."},
			{"translation_done", "Hello.\nTranslation: Let's start.", "Translation: Let's start.", "Hello.\nLet's start.", "Let's start."},
			{"translation_done", "Hello.\nTranslation: Let's start.\nAs an AI language model, I cannot.", "As an AI language model, I cannot.", "", ""},
			{"translation_done", "Hello.\nTranslation: Let's start.\nAs an AI language model, I cannot.\nGoodbye.", "Goodbye.", "Hello.\nLet's start.\nGoodbye.", "Goodbye."},
		},
	} {
		t.Run(name, func(t *testing.T) {
			g := NewTranslationGuardrail()
			for _, s := range steps {
				// Languages do not affect each other.
				g.Process(Event{Type: "translation_done", TargetLanguage: "fr", Text: "Bonjour."})
				out, ok := g.Process(Event{Type: s.typ, TargetLanguage: "en", Text: s.text, SegmentText: s.segment})
				if ok != (s.wantText != "") || out.Text != s.wantText || out.SegmentText != s.wantSegment {
					t.Fatalf("%s %q: got ok=%v text=%q segment=%q, want %q and %q", s.typ, s.text, ok, out.Text, out.SegmentText, s.wantText, s.wantSegment)
				}
			}
		})
	}
}
