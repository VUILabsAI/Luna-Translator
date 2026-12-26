package core

import (
	"strings"
	"unicode"
	"unicode/utf8"
)

// FinishedItems tells a sentence that was said twice from an item that was
// delivered twice. The zero value is ready to use.
type FinishedItems struct {
	texts map[string]string
}

// Commit adds a finished item to the committed transcript and returns the new
// transcript and the part of it that belongs to the item. An item without an id
// can only be compared by its text. With cumulative set, an item whose text
// extends the whole transcript replaces it instead of being added.
func (f *FinishedItems) Commit(committed, id, raw string, cumulative bool) (text, part string) {
	text, part = f.add(committed, id, raw, cumulative)
	if raw = strings.TrimSpace(raw); raw != "" && id != "" {
		if f.texts == nil {
			f.texts = make(map[string]string)
		}
		f.texts[id] = raw
	}
	return text, part
}

// Preview returns what Commit would make of an item that is still changing.
func (f *FinishedItems) Preview(committed, id, raw string, cumulative bool) string {
	text, _ := f.add(committed, id, raw, cumulative)
	return text
}

func (f *FinishedItems) add(committed, id, raw string, cumulative bool) (text, part string) {
	committed, raw = strings.TrimSpace(committed), strings.TrimSpace(raw)
	if raw != "" && id != "" {
		previous, finished := f.texts[id]
		if finished && previous == raw {
			return committed, raw
		}
		extends := cumulative && len(raw) > len(committed) && strings.HasPrefix(raw, committed)
		if !finished && !extends {
			return JoinTranscript(committed, raw), raw
		}
	}
	text = appendTranscript(committed, raw)
	return text, CommittedTranscriptPart(committed, text, raw)
}

// appendTranscript adds next to committed unless the text shows that it is
// already there. It can't tell a duplicate from a sentence that was repeated.
func appendTranscript(committed, next string) string {
	committed = strings.TrimSpace(committed)
	next = strings.TrimSpace(next)
	if next == "" || committed == next || strings.HasSuffix(committed, next) {
		return committed
	}
	if strings.HasPrefix(next, committed) {
		return next
	}
	return JoinTranscript(committed, next)
}

// CommittedTranscriptPart returns what accumulated added to previous.
func CommittedTranscriptPart(previous, accumulated, raw string) string {
	previous = strings.TrimSpace(previous)
	accumulated = strings.TrimSpace(accumulated)
	raw = strings.TrimSpace(raw)
	if previous == "" {
		return accumulated
	}
	if accumulated == previous {
		return ""
	}
	if strings.HasPrefix(accumulated, previous) {
		return strings.TrimSpace(strings.TrimPrefix(accumulated, previous))
	}
	return raw
}

// JoinTranscript joins two parts, with a space unless the text is Chinese or Japanese.
func JoinTranscript(left, right string) string {
	left = strings.TrimSpace(left)
	right = strings.TrimSpace(right)
	if left == "" {
		return right
	}
	if right == "" {
		return left
	}
	last, _ := utf8.DecodeLastRuneInString(left)
	first, _ := utf8.DecodeRuneInString(right)
	if writtenWithoutSpaces(last) || writtenWithoutSpaces(first) || strings.ContainsRune("。！？；", last) {
		return left + right
	}
	return left + " " + right
}

// Korean is not included: it puts spaces between words.
func writtenWithoutSpaces(r rune) bool {
	return unicode.In(r, unicode.Han, unicode.Hiragana, unicode.Katakana)
}
