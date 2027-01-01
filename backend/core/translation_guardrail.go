package core

import (
	"fmt"
	"regexp"
	"strings"
)

// TranslationGuardrailStats summarizes guardrail enforcement without capturing
// any user transcript content.
type TranslationGuardrailStats struct {
	EventsChecked     int
	PreamblesStripped int
	DriftsSuppressed  int
}

// BuildStrictTranslationPrompt returns a concise, provider-agnostic system
// instruction enforcing translation-only behavior for LLM-backed realtime models.
func BuildStrictTranslationPrompt(sourceLang, targetLang string) string {
	src := strings.TrimSpace(sourceLang)
	tgt := strings.TrimSpace(targetLang)
	if src == "" {
		src = "the spoken language"
	}
	if tgt == "" {
		tgt = "the target language"
	}
	return fmt.Sprintf(
		"You are a simultaneous interpreter translating from %s into %s. "+
			"Output ONLY the translation of what the speaker says. "+
			"Never answer questions, never add explanations or preambles, and never reply as an assistant.",
		src, tgt,
	)
}

var (
	// High-confidence conversational preambles that wrap an otherwise valid translation.
	conversationalPreamblePatterns = []*regexp.Regexp{
		regexp.MustCompile(`(?i)^\s*(?:sure[!,.]?\s*)?(?:here(?:'s| is)\s+the\s+translation\s*[:：-]\s*)`),
		regexp.MustCompile(`(?i)^\s*translation\s*[:：]\s*`),
		regexp.MustCompile(`^\s*(?:好的[，,。！!]?\s*)?(?:以下是翻译|翻译如下|译文如下|翻译结果)\s*[:：]\s*`),
	}

	// High-confidence assistant self-ID / refusal replies indicating the model
	// answered the speaker instead of translating.
	conversationalDriftPatterns = []*regexp.Regexp{
		regexp.MustCompile(`(?i)\bas an ai(?:\s+language)?\s+model\b`),
		regexp.MustCompile(`(?i)^\s*(?:i(?:'m| am)\s+sorry[,.]?\s+)?i\s+(?:cannot|can't|do not|don't)\s+(?:answer|access|provide|help with|browse)\b`),
		regexp.MustCompile(`(?i)^\s*how\s+can\s+i\s+(?:help|assist)\s+you\s+today\b`),
		regexp.MustCompile(`^\s*(?:作为(?:一个)?人工智能|作为\s*AI\s*(?:语言)?模型)`),
		regexp.MustCompile(`^\s*(?:抱歉|对不起)[，,]?\s*我无法(?:回答|提供|访问|获取)`),
	}
)

// TranslationGuardrail detects and filters conversational assistant drift in
// translated captions (for example, when an LLM-backed realtime model answers
// a speaker's question instead of translating it). Safe for single-goroutine
// use inside a session's event loop.
type TranslationGuardrail struct {
	stats TranslationGuardrailStats
	done  map[string]guardedTranscript // by target language
}

// guardedTranscript is the text of the last translation_done event, as it came
// from the provider and as it was forwarded.
type guardedTranscript struct {
	raw, clean string
}

// NewTranslationGuardrail returns a provider-agnostic translation output guardrail.
func NewTranslationGuardrail() *TranslationGuardrail {
	return &TranslationGuardrail{done: make(map[string]guardedTranscript)}
}

// Stats returns a snapshot of guardrail counters.
func (g *TranslationGuardrail) Stats() TranslationGuardrailStats {
	return g.stats
}

// Process inspects a translation_* event. It strips conversational preambles
// when present and suppresses high-confidence assistant refusal/chat drift.
// Non-translation events and authoritative outputs pass through untouched.
//
// Some providers repeat all finished sentences in Text. Only the part after
// them is new, so a suppressed sentence does not take later ones with it.
func (g *TranslationGuardrail) Process(e Event) (Event, bool) {
	switch e.Type {
	case "translation_delta", "translation_update", "translation_done":
	default:
		return e, true
	}

	done := g.done[e.TargetLanguage]
	finish := func(clean string) {
		if e.Type == "translation_done" && e.Text != "" {
			g.done[e.TargetLanguage] = guardedTranscript{raw: e.Text, clean: clean}
		}
	}

	if e.ModelOutputAuthoritative || len(e.ReplaceSegmentIDs) > 0 {
		finish(e.Text)
		return e, true
	}

	g.stats.EventsChecked++

	if e.Type == "translation_delta" || !strings.HasPrefix(e.Text, done.raw) {
		done = guardedTranscript{}
	}
	added := e.Text[len(done.raw):]
	text, strippedText, driftedText := g.filterField(added)
	segment, strippedSegment, driftedSegment := g.filterField(e.SegmentText)
	if driftedText || driftedSegment {
		g.stats.DriftsSuppressed++
		finish(done.clean)
		return Event{}, false
	}
	if strippedText || strippedSegment {
		g.stats.PreamblesStripped++
	}
	switch {
	case done.clean == done.raw && !strippedText:
		text = done.clean + text
	case done.clean != "" && strings.HasPrefix(added, "\n"):
		text = done.clean + "\n" + strings.TrimSpace(text)
	default:
		text = JoinTranscript(done.clean, text)
	}
	finish(text)
	if (text != e.Text || segment != e.SegmentText) && strings.TrimSpace(text+segment) == "" {
		// Nothing is left of this event.
		return Event{}, false
	}
	e.Text, e.SegmentText = text, segment
	return e, true
}

func (g *TranslationGuardrail) filterField(raw string) (cleaned string, stripped bool, drifted bool) {
	trimmed := strings.TrimSpace(raw)
	if trimmed == "" {
		return raw, false, false
	}
	for _, pat := range conversationalDriftPatterns {
		if pat.MatchString(trimmed) {
			return "", false, true
		}
	}
	cur := raw
	for _, pat := range conversationalPreamblePatterns {
		if loc := pat.FindStringIndex(cur); loc != nil && loc[0] == 0 {
			cur = cur[loc[1]:]
			stripped = true
		}
	}
	if stripped {
		for _, pat := range conversationalDriftPatterns {
			if pat.MatchString(strings.TrimSpace(cur)) {
				return "", false, true
			}
		}
	}
	return cur, stripped, false
}
