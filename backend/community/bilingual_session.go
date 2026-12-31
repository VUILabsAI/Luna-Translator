package community

import (
	"context"
	"encoding/base64"
	"encoding/binary"
	"math"
	"strings"
	"sync"

	"simultrans/core"
	"simultrans/providers/lunapublic"
)

type conversationStartFrame struct {
	Version            int    `json:"version"`
	Top                string `json:"top"`
	Bottom             string `json:"bottom"`
	TurnMode           string `json:"turnMode"`
	LockedSide         string `json:"lockedSide,omitempty"`
	PrimarySide        string `json:"primarySide,omitempty"`
	SpeakerphonePolicy string `json:"speakerphonePolicy,omitempty"`
}

type conversationTurnState struct {
	mu                 sync.Mutex
	top                string
	bottom             string
	turnMode           string
	lockedSide         string
	primarySide        string
	speakerphonePolicy string
	revision           int
}

func newConversationTurnState(cfg *conversationStartFrame) *conversationTurnState {
	top := strings.ToLower(strings.TrimSpace(cfg.Top))
	bottom := strings.ToLower(strings.TrimSpace(cfg.Bottom))
	mode := "auto"
	locked := ""
	if strings.EqualFold(strings.TrimSpace(cfg.TurnMode), "manual") {
		mode = "manual"
		if cfg.LockedSide == "top" || cfg.LockedSide == "bottom" {
			locked = cfg.LockedSide
		}
	}
	primary := "bottom"
	if cfg.PrimarySide == "top" {
		primary = "top"
	}
	policy := "turn_end_play"
	if cfg.SpeakerphonePolicy == "immediate" {
		policy = "immediate"
	}
	return &conversationTurnState{
		top:                top,
		bottom:             bottom,
		turnMode:           mode,
		lockedSide:         locked,
		primarySide:        primary,
		speakerphonePolicy: policy,
		revision:           1,
	}
}

func isValidBilingualPair(top, bottom string) bool {
	top = strings.ToLower(strings.TrimSpace(top))
	bottom = strings.ToLower(strings.TrimSpace(bottom))
	return (top == "zh" && bottom == "en") || (top == "en" && bottom == "zh")
}

func (s *conversationTurnState) sideForLanguage(lang string) string {
	lang = strings.ToLower(strings.TrimSpace(lang))
	if lang == s.top {
		return "top"
	}
	if lang == s.bottom {
		return "bottom"
	}
	return "unknown"
}

func (s *conversationTurnState) current() (mode, locked string, revision int) {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.turnMode, s.lockedSide, s.revision
}

func (s *conversationTurnState) snapshotLocked() map[string]any {
	var locked any
	if s.lockedSide != "" {
		locked = s.lockedSide
	}
	return map[string]any{
		"version":            1,
		"top":                s.top,
		"bottom":             s.bottom,
		"turnMode":           s.turnMode,
		"lockedSide":         locked,
		"primarySide":        s.primarySide,
		"speakerphonePolicy": s.speakerphonePolicy,
		"revision":           s.revision,
	}
}

func (s *conversationTurnState) snapshot() map[string]any {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.snapshotLocked()
}

func (s *conversationTurnState) setTurn(mode, side string, expectedRevision int) (code string, snapshot map[string]any) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if expectedRevision > 0 && expectedRevision != s.revision {
		return "stale_revision", s.snapshotLocked()
	}
	switch strings.ToLower(strings.TrimSpace(mode)) {
	case "manual":
		if side != "top" && side != "bottom" {
			return "invalid_side", s.snapshotLocked()
		}
		s.turnMode = "manual"
		s.lockedSide = side
	case "auto":
		s.turnMode = "auto"
		s.lockedSide = ""
	default:
		return "invalid_mode", s.snapshotLocked()
	}
	s.revision++
	return "", s.snapshotLocked()
}

func demoToneBase64(freq float64, samples int) string {
	pcm := make([]byte, samples*2)
	for i := 0; i < samples; i++ {
		binary.LittleEndian.PutUint16(pcm[i*2:], uint16(int16(math.Sin(float64(i)*freq*2*math.Pi/24000)*1500)))
	}
	return base64.StdEncoding.EncodeToString(pcm)
}

func runDemoBilingual(ctx context.Context, audio <-chan []byte, emit func(lunapublic.BilingualEvent) bool) error {
	if !emit(lunapublic.BilingualEvent{Broadcast: true, Event: core.Event{Type: "state", State: "ready", VoiceMode: "default"}}) {
		return ctx.Err()
	}
	total := 0
	turn1 := false
	turn2 := false

	emitTurn1 := func() bool {
		if turn1 {
			return true
		}
		turn1 = true
		var start0, end1 int64 = 0, 1200
		const src1 = "你好，这是自由对话模拟体验，无需手动切换语言。"
		const tr1 = "Hello, this is a simulated free conversation without manual switching."
		return emit(lunapublic.BilingualEvent{SourceLanguage: "zh", Event: core.Event{Type: "utterance_side", UtteranceID: "bvad-demo-1"}}) &&
			emit(lunapublic.BilingualEvent{Broadcast: true, Event: core.Event{Type: "source_vad_state", State: "speech_start", UtteranceID: "bvad-demo-1", StartMs: &start0}}) &&
			emit(lunapublic.BilingualEvent{Broadcast: true, Event: core.Event{Type: "source_done", UtteranceID: "bvad-demo-1", SegmentID: "bvad-demo-1", SegmentText: src1, EpochText: src1, Text: src1, StartMs: &start0}}) &&
			emit(lunapublic.BilingualEvent{Event: core.Event{Type: "translation_done", TargetLanguage: "en", UtteranceID: "bvad-demo-1", SegmentID: "bseg-demo-1", SegmentText: tr1, EpochText: tr1, Text: tr1, StartMs: &start0}}) &&
			emit(lunapublic.BilingualEvent{Event: core.Event{Type: "audio_config", TargetLanguage: "en", SampleRate: 24000}}) &&
			emit(lunapublic.BilingualEvent{Event: core.Event{Type: "audio", TargetLanguage: "en", Audio: demoToneBase64(440, 2400), SegmentID: "luna-bilingual-en-0", UtteranceID: "bvad-demo-1"}}) &&
			emit(lunapublic.BilingualEvent{Event: core.Event{Type: "audio_done", TargetLanguage: "en", SegmentID: "luna-bilingual-en-0", UtteranceID: "bvad-demo-1"}}) &&
			emit(lunapublic.BilingualEvent{Broadcast: true, Event: core.Event{Type: "source_vad_commit", UtteranceID: "bvad-demo-1", EndMs: &end1}})
	}

	emitTurn2 := func() bool {
		if turn2 {
			return true
		}
		turn2 = true
		var start2, end2 int64 = 1500, 2600
		const src1 = "你好，这是自由对话模拟体验，无需手动切换语言。"
		const src2 = "Got it! Both speakers are detected automatically."
		const tr2 = "明白了！双方开口都会被自动识别并翻译。"
		return emit(lunapublic.BilingualEvent{SourceLanguage: "en", Event: core.Event{Type: "utterance_side", UtteranceID: "bvad-demo-2"}}) &&
			emit(lunapublic.BilingualEvent{Broadcast: true, Event: core.Event{Type: "source_vad_state", State: "speech_start", UtteranceID: "bvad-demo-2", StartMs: &start2}}) &&
			emit(lunapublic.BilingualEvent{Broadcast: true, Event: core.Event{Type: "source_done", UtteranceID: "bvad-demo-2", SegmentID: "bvad-demo-2", SegmentText: src2, EpochText: src2, Text: src1 + "\n" + src2, StartMs: &start2}}) &&
			emit(lunapublic.BilingualEvent{Event: core.Event{Type: "translation_done", TargetLanguage: "zh", UtteranceID: "bvad-demo-2", SegmentID: "bseg-demo-2", SegmentText: tr2, EpochText: tr2, Text: tr2, StartMs: &start2}}) &&
			emit(lunapublic.BilingualEvent{Event: core.Event{Type: "audio_config", TargetLanguage: "zh", SampleRate: 24000}}) &&
			emit(lunapublic.BilingualEvent{Event: core.Event{Type: "audio", TargetLanguage: "zh", Audio: demoToneBase64(523.25, 2400), SegmentID: "luna-bilingual-zh-0", UtteranceID: "bvad-demo-2"}}) &&
			emit(lunapublic.BilingualEvent{Event: core.Event{Type: "audio_done", TargetLanguage: "zh", SegmentID: "luna-bilingual-zh-0", UtteranceID: "bvad-demo-2"}}) &&
			emit(lunapublic.BilingualEvent{Broadcast: true, Event: core.Event{Type: "source_vad_commit", UtteranceID: "bvad-demo-2", EndMs: &end2}})
	}

	for {
		select {
		case <-ctx.Done():
			return ctx.Err()
		case b, ok := <-audio:
			if !ok {
				if total > 0 {
					if !emitTurn1() || !emitTurn2() {
						return ctx.Err()
					}
				}
				return nil
			}
			total += len(b)
			if total >= 16000 && !turn1 {
				if !emitTurn1() {
					return ctx.Err()
				}
			}
			if total >= 32000 && !turn2 {
				if !emitTurn2() {
					return ctx.Err()
				}
			}
		}
	}
}
