package core

import (
	"fmt"
	"strings"
	"sync"
	"time"
)

// SessionLatencySummary captures per-session streaming latency and stability
// counters without recording any audio payloads, transcripts, or credentials.
type SessionLatencySummary struct {
	SessionID                     string
	Provider                      string
	SourceLanguage                string
	TargetLanguages               []string
	Status                        string
	AudioInToFirstSourceMs        *int64
	AudioInToFirstTranslationMs   *int64
	AudioInToFirstAudioMs         *int64
	StopToFinishMs                *int64
	TotalDurationMs               int64
	InputAudioBytes               int64
	OutputAudioBytes              int64
	CaptionDuplicatesSuppressed   int
	CaptionFlickersSuppressed     int
}

// LogLine formats the summary as a single structured, secret-free log line.
func (s SessionLatencySummary) LogLine() string {
	fmtOpt := func(v *int64) string {
		if v == nil {
			return "na"
		}
		return fmt.Sprintf("%d", *v)
	}
	return fmt.Sprintf(
		"session_telemetry session=%s provider=%s src=%s targets=%s status=%s first_source_ms=%s ttft_ms=%s ttfa_ms=%s stop_to_finish_ms=%s total_ms=%d in_bytes=%d out_bytes=%d dup_suppressed=%d flicker_suppressed=%d",
		s.SessionID,
		s.Provider,
		s.SourceLanguage,
		strings.Join(s.TargetLanguages, ","),
		s.Status,
		fmtOpt(s.AudioInToFirstSourceMs),
		fmtOpt(s.AudioInToFirstTranslationMs),
		fmtOpt(s.AudioInToFirstAudioMs),
		fmtOpt(s.StopToFinishMs),
		s.TotalDurationMs,
		s.InputAudioBytes,
		s.OutputAudioBytes,
		s.CaptionDuplicatesSuppressed,
		s.CaptionFlickersSuppressed,
	)
}

// TelemetryHook receives completed session latency summaries (for example,
// to bridge into OpenTelemetry or Prometheus without coupling core to an SDK).
type TelemetryHook func(SessionLatencySummary)

// SessionTelemetry tracks per-session milestone timestamps safely across goroutines.
type SessionTelemetry struct {
	mu              sync.Mutex
	now             func() time.Time
	sessionID       string
	provider        string
	sourceLanguage  string
	targetLanguages []string
	startedAt       time.Time
	firstAudioInAt  time.Time
	firstSourceAt   time.Time
	firstTransAt    time.Time
	firstAudioOutAt time.Time
	stopAt          time.Time
	inBytes         int64
	outBytes        int64
	hook            TelemetryHook
}

// NewSessionTelemetry initializes a per-session latency tracker.
func NewSessionTelemetry(sessionID, provider, sourceLang string, targetLangs []string) *SessionTelemetry {
	return NewSessionTelemetryWithClock(sessionID, provider, sourceLang, targetLangs, time.Now, nil)
}

// NewSessionTelemetryWithClock allows deterministic clock injection in tests
// and an optional export hook for external observability systems.
func NewSessionTelemetryWithClock(
	sessionID, provider, sourceLang string,
	targetLangs []string,
	clock func() time.Time,
	hook TelemetryHook,
) *SessionTelemetry {
	if clock == nil {
		clock = time.Now
	}
	cp := append([]string(nil), targetLangs...)
	return &SessionTelemetry{
		now:             clock,
		sessionID:       sessionID,
		provider:        provider,
		sourceLanguage:  sourceLang,
		targetLanguages: cp,
		startedAt:       clock(),
		hook:            hook,
	}
}

// RecordAudioIn records an incoming client PCM audio chunk.
func (t *SessionTelemetry) RecordAudioIn(nBytes int) {
	if nBytes <= 0 {
		return
	}
	t.mu.Lock()
	defer t.mu.Unlock()
	if t.firstAudioInAt.IsZero() {
		t.firstAudioInAt = t.now()
	}
	t.inBytes += int64(nBytes)
}

// RecordStop marks when the client signaled end-of-speech.
func (t *SessionTelemetry) RecordStop() {
	t.mu.Lock()
	defer t.mu.Unlock()
	if t.stopAt.IsZero() {
		t.stopAt = t.now()
	}
}

// RecordEvent records first-caption and first-audio milestones from outgoing events.
func (t *SessionTelemetry) RecordEvent(e Event) {
	t.mu.Lock()
	defer t.mu.Unlock()
	now := t.now()
	switch e.Type {
	case "source_delta", "source_update", "source_done":
		if t.firstSourceAt.IsZero() && normalizeCaptionText(e) != "" {
			t.firstSourceAt = now
		}
	case "translation_delta", "translation_update", "translation_done":
		if t.firstTransAt.IsZero() && normalizeCaptionText(e) != "" {
			t.firstTransAt = now
		}
	case "audio":
		if e.Audio != "" {
			if t.firstAudioOutAt.IsZero() {
				t.firstAudioOutAt = now
			}
			// Approximate decoded PCM byte length from base64 payload without decoding.
			t.outBytes += int64((len(e.Audio) * 3) / 4)
		}
	}
}

// Finish computes the immutable SessionLatencySummary and invokes any registered hook.
func (t *SessionTelemetry) Finish(status string, capStats CaptionStabilizerStats) SessionLatencySummary {
	t.mu.Lock()
	endAt := t.now()
	origin := t.firstAudioInAt
	if origin.IsZero() {
		origin = t.startedAt
	}
	diffMs := func(target time.Time) *int64 {
		if target.IsZero() {
			return nil
		}
		v := max(int64(0), target.Sub(origin).Milliseconds())
		return &v
	}
	var stopToFinish *int64
	if !t.stopAt.IsZero() {
		v := max(int64(0), endAt.Sub(t.stopAt).Milliseconds())
		stopToFinish = &v
	}
	summary := SessionLatencySummary{
		SessionID:                   t.sessionID,
		Provider:                    t.provider,
		SourceLanguage:              t.sourceLanguage,
		TargetLanguages:             append([]string(nil), t.targetLanguages...),
		Status:                      status,
		AudioInToFirstSourceMs:      diffMs(t.firstSourceAt),
		AudioInToFirstTranslationMs: diffMs(t.firstTransAt),
		AudioInToFirstAudioMs:       diffMs(t.firstAudioOutAt),
		StopToFinishMs:              stopToFinish,
		TotalDurationMs:             max(int64(0), endAt.Sub(t.startedAt).Milliseconds()),
		InputAudioBytes:             t.inBytes,
		OutputAudioBytes:            t.outBytes,
		CaptionDuplicatesSuppressed: capStats.DuplicatesSuppressed,
		CaptionFlickersSuppressed:   capStats.FlickersSuppressed,
	}
	hook := t.hook
	t.mu.Unlock()

	if hook != nil {
		hook(summary)
	}
	return summary
}
