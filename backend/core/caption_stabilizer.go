package core

import (
	"strings"
	"unicode"
)

// CaptionStabilizerConfig tunes live caption anti-flicker and duplicate suppression.
type CaptionStabilizerConfig struct {
	// ConfirmCount is the number of consecutive preview updates that must agree
	// on a prefix before it is treated as committed against transient truncation.
	// Zero uses the default (2); a negative value disables prefix-truncation suppression.
	ConfirmCount int
}

// CaptionStabilizerStats summarizes caption stabilization activity without
// capturing any user transcript content.
type CaptionStabilizerStats struct {
	UpdatesSeen          int
	DuplicatesSuppressed int
	FlickersSuppressed   int
	FinalizedSegments    int
}

type captionStreamState struct {
	lastUpdateText      string
	lastUpdateSegmentID string
	lastDoneText        string
	lastDoneSegmentID   string
	prevPreview         string
	candidatePrefix     string
	candidateStreak     int
	committedPrefix     string
}

// CaptionStabilizer reduces live caption flicker and suppresses duplicate
// preview/final caption events across providers. It is safe for single-goroutine
// use inside a session's event loop.
type CaptionStabilizer struct {
	confirmCount int
	streams      map[string]*captionStreamState
	stats        CaptionStabilizerStats
}

// NewCaptionStabilizer returns a provider-agnostic caption stabilizer.
func NewCaptionStabilizer(cfg CaptionStabilizerConfig) *CaptionStabilizer {
	confirm := cfg.ConfirmCount
	if confirm == 0 {
		confirm = 2
	}
	return &CaptionStabilizer{
		confirmCount: confirm,
		streams:      make(map[string]*captionStreamState),
	}
}

// Stats returns a snapshot of stabilization counters.
func (s *CaptionStabilizer) Stats() CaptionStabilizerStats {
	return s.stats
}

// Process filters a realtime Event using e.InputOrigin as the stream origin.
func (s *CaptionStabilizer) Process(e Event) (Event, bool) {
	return s.ProcessForStream(e.InputOrigin, e)
}

// ProcessForStream filters a realtime Event scoped by an explicit streamOrigin
// (for example, "asr" vs "primary") so dual source streams for the same target
// language never share or corrupt each other's preview state.
//
// It returns (event, true) when the event should be forwarded downstream, or
// (Event{}, false) when it is a redundant duplicate or transient truncation
// flicker preview that should be suppressed.
func (s *CaptionStabilizer) ProcessForStream(streamOrigin string, e Event) (Event, bool) {
	direction, kind, ok := splitCaptionEventType(e.Type)
	if !ok {
		return e, true
	}

	key := streamOrigin + ":" + direction + ":" + e.TargetLanguage
	st := s.streams[key]
	if st == nil {
		st = &captionStreamState{}
		s.streams[key] = st
	}

	// Explicit segment replacements or authoritative model outputs always pass
	// through and reset preview tracking so finalized state is never dropped.
	if len(e.ReplaceSegmentIDs) > 0 || e.ModelOutputAuthoritative {
		s.advanceStateOnEmit(st, kind, e)
		return e, true
	}

	text := normalizeCaptionText(e)
	if text == "" {
		return e, true
	}

	switch kind {
	case "update":
		s.stats.UpdatesSeen++
		if text == st.lastUpdateText && e.SegmentID == st.lastUpdateSegmentID {
			s.stats.DuplicatesSuppressed++
			return Event{}, false
		}

		if s.confirmCount > 0 && st.committedPrefix != "" && e.SegmentID == st.lastUpdateSegmentID {
			// Only suppress a shorter preview when it is a strict prefix truncation
			// of the previous preview that cuts into the committed prefix (transient
			// ASR/streaming jitter). Legitimate shorter semantic corrections with
			// revised wording are preserved.
			if strings.HasPrefix(st.prevPreview, text) && runeLen(text) < runeLen(st.committedPrefix) {
				s.stats.FlickersSuppressed++
				return Event{}, false
			}
		}

		// Update stable prefix candidate across consecutive preview snapshots.
		if s.confirmCount > 0 && st.prevPreview != "" && e.SegmentID == st.lastUpdateSegmentID {
			common := safeStablePrefix(longestCommonRunePrefix(st.prevPreview, text))
			if common != "" && strings.HasPrefix(common, st.committedPrefix) {
				if common == st.candidatePrefix || strings.HasPrefix(common, st.candidatePrefix) {
					if st.candidatePrefix == "" {
						st.candidatePrefix = common
						st.candidateStreak = 1
					} else {
						st.candidateStreak++
						if runeLen(common) > runeLen(st.candidatePrefix) {
							st.candidatePrefix = common
						}
					}
					if st.candidateStreak >= s.confirmCount && runeLen(st.candidatePrefix) > runeLen(st.committedPrefix) {
						st.committedPrefix = st.candidatePrefix
					}
				} else {
					st.candidatePrefix = common
					st.candidateStreak = 1
				}
			} else if !strings.HasPrefix(text, st.committedPrefix) {
				// Legitimate shorter or revised upstream correction resets the committed prefix.
				st.candidatePrefix = common
				st.candidateStreak = 1
				st.committedPrefix = common
			}
		} else if e.SegmentID != st.lastUpdateSegmentID {
			// New segment resets preview prefix state.
			st.candidatePrefix = ""
			st.candidateStreak = 0
			st.committedPrefix = ""
		}

		st.prevPreview = text
		st.lastUpdateText = text
		st.lastUpdateSegmentID = e.SegmentID
		return e, true

	case "done":
		// Only suppress duplicate *_done events that carry an explicit SegmentID
		// matching the last finalized segment. Utterances without SegmentIDs may
		// be legitimate repeated short sentences (e.g., "Yes." / "Yes.") and must
		// always be preserved.
		if e.SegmentID != "" && e.SegmentID == st.lastDoneSegmentID && text == st.lastDoneText {
			s.stats.DuplicatesSuppressed++
			return Event{}, false
		}
		s.advanceStateOnEmit(st, kind, e)
		return e, true

	default:
		return e, true
	}
}

func (s *CaptionStabilizer) advanceStateOnEmit(st *captionStreamState, kind string, e Event) {
	text := normalizeCaptionText(e)
	if kind == "done" {
		s.stats.FinalizedSegments++
		st.lastDoneText = text
		st.lastDoneSegmentID = e.SegmentID
		st.lastUpdateText = text
		st.lastUpdateSegmentID = e.SegmentID
		st.prevPreview = ""
		st.candidatePrefix = ""
		st.candidateStreak = 0
		st.committedPrefix = ""
	} else if kind == "update" {
		st.prevPreview = text
		st.lastUpdateText = text
		st.lastUpdateSegmentID = e.SegmentID
	}
}

func splitCaptionEventType(eventType string) (direction, kind string, ok bool) {
	switch eventType {
	case "source_update":
		return "source", "update", true
	case "source_done":
		return "source", "done", true
	case "translation_update":
		return "translation", "update", true
	case "translation_done":
		return "translation", "done", true
	default:
		return "", "", false
	}
}

func normalizeCaptionText(e Event) string {
	if t := strings.TrimSpace(e.SegmentText); t != "" {
		return t
	}
	return strings.TrimSpace(e.Text)
}

func longestCommonRunePrefix(a, b string) string {
	ra := []rune(a)
	rb := []rune(b)
	n := len(ra)
	if len(rb) < n {
		n = len(rb)
	}
	i := 0
	for i < n && ra[i] == rb[i] {
		i++
	}
	return string(ra[:i])
}

// safeStablePrefix trims an incomplete trailing Latin/ASCII word from a common
// prefix while preserving CJK characters cleanly.
func safeStablePrefix(prefix string) string {
	r := []rune(prefix)
	if len(r) == 0 {
		return ""
	}
	last := r[len(r)-1]
	if isCJK(last) || unicode.IsSpace(last) || unicode.IsPunct(last) {
		return strings.TrimRightFunc(prefix, unicode.IsSpace)
	}
	for i := len(r) - 1; i >= 0; i-- {
		if unicode.IsSpace(r[i]) || unicode.IsPunct(r[i]) || isCJK(r[i]) {
			return strings.TrimRightFunc(string(r[:i+1]), unicode.IsSpace)
		}
	}
	return ""
}

func isCJK(r rune) bool {
	return unicode.In(r, unicode.Han, unicode.Hiragana, unicode.Katakana, unicode.Hangul)
}

func runeLen(s string) int {
	return len([]rune(s))
}
