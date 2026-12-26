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
