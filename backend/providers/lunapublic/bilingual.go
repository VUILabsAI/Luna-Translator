package lunapublic

import (
	"context"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"net/http"
	"net/url"
	"strings"
	"time"

	"github.com/gorilla/websocket"

	"simultrans/core"
)

// DefaultBilingualEndpoint is the documented public ZH<->EN bilingual WebSocket API.
const DefaultBilingualEndpoint = "wss://simultrans.lunalabs.cn/v1/realtime/translate/bilingual"

// BilingualAdapter streams 16 kHz mono PCM16 to the Luna Public Bilingual API
// and normalizes bidirectional ASR, translation, direction, and TTS events.
type BilingualAdapter struct {
	APIKey, Endpoint, Mod string
	Hotwords              []BilingualHotword
	Dialer                *websocket.Dialer
}

// BilingualEvent wraps a normalized core.Event with bilingual routing metadata.
// Broadcast events (e.g. ready state, source transcript, VAD boundaries) apply to
// both target languages. When Event.Type is "utterance_side", SourceLanguage holds
// the detected language ("zh" or "en") for the utterance.
type BilingualEvent struct {
	Event          core.Event
	Broadcast      bool
	SourceLanguage string
}

type bilingualStartRequest struct {
	Action    string             `json:"action"`
	Mod       string             `json:"mod"`
	EnableASR bool               `json:"enable_asr"`
	EnableTTS bool               `json:"enable_tts"`
	Hotwords  []BilingualHotword `json:"hotwords,omitempty"`
}

func (a BilingualAdapter) Ready() bool {
	return strings.TrimSpace(a.APIKey) != "" && strings.TrimSpace(a.Endpoint) != ""
}

func (a BilingualAdapter) Run(ctx context.Context, enableTTS bool, audio <-chan []byte, emit func(BilingualEvent) bool) error {
	if !a.Ready() {
		return errors.New("LUNA_API_KEY is not configured")
	}
	u, err := url.Parse(a.Endpoint)
	if err != nil || u.Host == "" || (u.Scheme != "wss" && u.Scheme != "ws") {
		return errors.New("invalid Luna bilingual WebSocket URL")
	}
	mod := "fast"
	if strings.EqualFold(strings.TrimSpace(a.Mod), "slow") {
		mod = "slow"
	}
	dialer := a.Dialer
	if dialer == nil {
		dialer = &websocket.Dialer{Proxy: http.ProxyFromEnvironment, HandshakeTimeout: 20 * time.Second}
	}
	ws, resp, err := dialer.DialContext(ctx, a.Endpoint, http.Header{"Authorization": []string{"Bearer " + a.APIKey}})
	if err != nil {
		if resp != nil {
			return fmt.Errorf("Luna bilingual handshake rejected (HTTP %d)", resp.StatusCode)
		}
		return errors.New("Luna bilingual connection unavailable")
	}
	defer ws.Close()
	ws.SetReadLimit(8 << 20)

	ctx, cancel := context.WithCancel(ctx)
	defer cancel()
	go func() { <-ctx.Done(); _ = ws.Close() }()

	done := make(chan error, 1)
	opened := make(chan struct{})
	started := make(chan struct{})
	readerExited := make(chan struct{})
	go func() {
		defer close(readerExited)
		done <- receiveBilingual(ctx, ws, emit, opened, started)
	}()
	defer func() {
		cancel()
		_ = ws.Close()
		<-readerExited
	}()

	select {
	case <-ctx.Done():
		return ctx.Err()
	case err := <-done:
		return err
	case <-time.After(30 * time.Second):
		return errors.New("Luna bilingual session_opened timed out")
	case <-opened:
	}

	start := bilingualStartRequest{
		Action:    "start",
		Mod:       mod,
		EnableASR: true,
		EnableTTS: enableTTS,
		Hotwords:  a.Hotwords,
	}
	_ = ws.SetWriteDeadline(time.Now().Add(20 * time.Second))
	if err := ws.WriteJSON(start); err != nil {
		return errors.New("could not start Luna bilingual session")
	}

	select {
	case <-ctx.Done():
		return ctx.Err()
	case err := <-done:
		return err
	case <-time.After(30 * time.Second):
		return errors.New("Luna bilingual start timed out")
	case <-started:
	}

	for {
		select {
		case <-ctx.Done():
			return ctx.Err()
		case err := <-done:
			return err
		case pcm, ok := <-audio:
			_ = ws.SetWriteDeadline(time.Now().Add(20 * time.Second))
			if !ok {
				if ws.WriteJSON(map[string]string{"action": "finish"}) != nil {
					return errors.New("could not finish Luna bilingual session")
				}
				select {
				case err := <-done:
					return err
				case <-ctx.Done():
					return ctx.Err()
				case <-time.After(190 * time.Second):
					return errors.New("Luna bilingual completion timed out")
				}
			}
			if len(pcm) == 0 {
				continue
			}
			if len(pcm)%2 != 0 {
				return errors.New("invalid PCM16 frame")
			}
			for len(pcm) > 0 {
				chunk := pcm
				if len(chunk) > 32000 {
					chunk = pcm[:32000]
				}
				pcm = pcm[len(chunk):]
				if ws.WriteMessage(websocket.BinaryMessage, chunk) != nil {
					return errors.New("Luna bilingual audio connection interrupted")
				}
			}
		}
	}
}

func jsonID(raw json.RawMessage) string {
	if len(raw) == 0 {
		return ""
	}
	var s string
	if json.Unmarshal(raw, &s) == nil {
		return strings.TrimSpace(s)
	}
	var n json.Number
	if json.Unmarshal(raw, &n) == nil {
		return strings.TrimSpace(n.String())
	}
	return strings.Trim(strings.TrimSpace(string(raw)), `"`)
}

func joinLines(prefix, next string) string {
	prefix = strings.TrimSpace(prefix)
	next = strings.TrimSpace(next)
	if prefix == "" {
		return next
	}
	if next == "" {
		return prefix
	}
	return prefix + "\n" + next
}

func resolveBilingualDirection(direction, sourceLang, targetLang string) (string, string) {
	switch strings.ToLower(strings.TrimSpace(direction)) {
	case "zh_to_en":
		return "zh", "en"
	case "en_to_zh":
		return "en", "zh"
	}
	src := strings.ToLower(strings.TrimSpace(sourceLang))
	dst := strings.ToLower(strings.TrimSpace(targetLang))
	if (src == "zh" && dst == "en") || (src == "en" && dst == "zh") {
		return src, dst
	}
	return "", ""
}

type bilingualSegmentState struct {
	vadID       string
	utteranceID string
	src         string
	dst         string
	startMs     *int64
	text        string
}

type bilingualPendingAudio struct {
	samples     int
	rate        int
	dst         string
	utteranceID string
	segID       string
}

func receiveBilingual(
	ctx context.Context,
	ws *websocket.Conn,
	emit func(BilingualEvent) bool,
	opened chan<- struct{},
	started chan<- struct{},
) error {
	openedOnce := false
	startedOnce := false
	var pending *bilingualPendingAudio
	outputRate := 0

	vadStartMs := map[string]*int64{}
	vadSource := map[string]string{}
	vadSourceFinal := map[string]bool{}
	vadSegments := map[string]map[string][]string{}
	vadCommittedTargets := map[string]map[string]bool{}
	segments := map[string]*bilingualSegmentState{}
	completedSource := ""
	completedTarget := map[string]string{"en": "", "zh": ""}

	epochTextFor := func(vadID, dst string) string {
		var b strings.Builder
		for _, segID := range vadSegments[vadID][dst] {
			if seg := segments[segID]; seg != nil {
				b.WriteString(seg.text)
			}
		}
		return b.String()
	}

	registerSegment := func(vadID, segID, src, dst string, startMs *int64) *bilingualSegmentState {
		if seg := segments[segID]; seg != nil {
			if seg.src == "" {
				seg.src = src
			}
			if seg.dst == "" {
				seg.dst = dst
			}
			if seg.startMs == nil && startMs != nil {
				seg.startMs = startMs
			}
			return seg
		}
		seg := &bilingualSegmentState{
			vadID:       vadID,
			utteranceID: "bvad-" + vadID,
			src:         src,
			dst:         dst,
			startMs:     startMs,
		}
		segments[segID] = seg
		if vadSegments[vadID] == nil {
			vadSegments[vadID] = map[string][]string{}
		}
		vadSegments[vadID][dst] = append(vadSegments[vadID][dst], segID)
		return seg
	}

	for {
		kind, data, err := ws.ReadMessage()
		if err != nil {
			return errors.New("Luna bilingual closed before completed")
		}
		if kind == websocket.BinaryMessage {
			if pending == nil || len(data) != pending.samples*4 {
				return errors.New("invalid Luna bilingual audio frame")
			}
			pcm, err := Float32ToPCM16(data)
			if err != nil {
				return err
			}
			p := pending
			pending = nil
			if !emit(BilingualEvent{Event: core.Event{
				Type:           "audio_config",
				TargetLanguage: p.dst,
				SampleRate:     p.rate,
			}}) {
				return ctx.Err()
			}
			if !emit(BilingualEvent{Event: core.Event{
				Type:           "audio",
				TargetLanguage: p.dst,
				Audio:          base64.StdEncoding.EncodeToString(pcm),
				SegmentID:      p.segID,
				UtteranceID:    p.utteranceID,
			}}) {
				return ctx.Err()
			}
			continue
		}
		if pending != nil {
			return errors.New("missing Luna bilingual audio frame")
		}

		var ev struct {
			Type       string          `json:"type"`
			Code       string          `json:"code"`
			VADID      json.RawMessage `json:"vad_id"`
			SegmentID  json.RawMessage `json:"segment_id"`
			Direction  string          `json:"direction"`
			SourceLang string          `json:"source_lang"`
			TargetLang string          `json:"target_lang"`
			Text       string          `json:"text"`
			Index      *int            `json:"index"`
			StartMs    *int64          `json:"start_ms"`
			EndMs      *int64          `json:"end_ms"`
			Audio      struct {
				Encoding   string `json:"encoding"`
				SampleRate int    `json:"sample_rate"`
				Samples    int    `json:"samples"`
			} `json:"audio"`
		}
		if json.Unmarshal(data, &ev) != nil {
			return errors.New("invalid Luna bilingual event")
		}

		vadID := jsonID(ev.VADID)
		segID := jsonID(ev.SegmentID)
		utteranceID := ""
		if vadID != "" {
			utteranceID = "bvad-" + vadID
		}

		switch ev.Type {
		case "session_opened":
			if !openedOnce {
				close(opened)
				openedOnce = true
			}
		case "started":
			if !startedOnce {
				close(started)
				startedOnce = true
			}
			if !emit(BilingualEvent{Broadcast: true, Event: core.Event{Type: "state", State: "ready", VoiceMode: "clone"}}) {
				return ctx.Err()
			}
		case "vad_started":
			if vadID == "" {
				continue
			}
			if ev.StartMs != nil {
				v := *ev.StartMs
				vadStartMs[vadID] = &v
			}
			if !emit(BilingualEvent{Broadcast: true, Event: core.Event{
				Type:        "source_vad_state",
				State:       "speech_start",
				UtteranceID: utteranceID,
				StartMs:     vadStartMs[vadID],
			}}) {
				return ctx.Err()
			}
		case "asr_partial":
			if vadID == "" {
				continue
			}
			vadSource[vadID] = ev.Text
			cumulative := joinLines(completedSource, ev.Text)
			if !emit(BilingualEvent{Broadcast: true, Event: core.Event{
				Type:        "source_update",
				UtteranceID: utteranceID,
				SegmentID:   utteranceID,
				SegmentText: ev.Text,
				EpochText:   ev.Text,
				Text:        cumulative,
				StartMs:     vadStartMs[vadID],
			}}) {
				return ctx.Err()
			}
		case "asr_final":
			if vadID == "" {
				continue
			}
			vadSource[vadID] = ev.Text
			if !vadSourceFinal[vadID] {
				vadSourceFinal[vadID] = true
				completedSource = joinLines(completedSource, ev.Text)
			}
			if !emit(BilingualEvent{Broadcast: true, Event: core.Event{
				Type:        "source_done",
				UtteranceID: utteranceID,
				SegmentID:   utteranceID,
				SegmentText: ev.Text,
				EpochText:   ev.Text,
				Text:        completedSource,
				StartMs:     vadStartMs[vadID],
			}}) {
				return ctx.Err()
			}
		case "direction":
			src, dst := resolveBilingualDirection(ev.Direction, ev.SourceLang, ev.TargetLang)
			if src == "" || dst == "" || vadID == "" {
				continue
			}
			var startMs *int64
			if ev.StartMs != nil {
				v := *ev.StartMs
				startMs = &v
			}
			if segID != "" {
				registerSegment(vadID, segID, src, dst, startMs)
			}
			if !emit(BilingualEvent{SourceLanguage: src, Event: core.Event{
				Type:        "utterance_side",
				UtteranceID: utteranceID,
			}}) {
				return ctx.Err()
			}
		case "translation":
			seg := segments[segID]
			if seg == nil {
				src, dst := resolveBilingualDirection(ev.Direction, ev.SourceLang, ev.TargetLang)
				if dst == "" || vadID == "" || segID == "" {
					continue
				}
				seg = registerSegment(vadID, segID, src, dst, vadStartMs[vadID])
			}
			seg.text += ev.Text
			epochText := epochTextFor(seg.vadID, seg.dst)
			cumulative := joinLines(completedTarget[seg.dst], epochText)
			if !emit(BilingualEvent{Event: core.Event{
				Type:                     "model_output",
				TargetLanguage:           seg.dst,
				UtteranceID:              seg.utteranceID,
				SegmentID:                "bseg-" + segID,
				SegmentText:              seg.text,
				EpochText:                epochText,
				Text:                     cumulative,
				ModelOutputAuthoritative: true,
			}}) {
				return ctx.Err()
			}
		case "segment_complete":
			seg := segments[segID]
			if seg == nil || seg.text == "" {
				continue
			}
			epochText := epochTextFor(seg.vadID, seg.dst)
			cumulative := joinLines(completedTarget[seg.dst], epochText)
			if !emit(BilingualEvent{Event: core.Event{
				Type:           "translation_done",
				TargetLanguage: seg.dst,
				UtteranceID:    seg.utteranceID,
				SegmentID:      "bseg-" + segID,
				SegmentText:    seg.text,
				EpochText:      epochText,
				Text:           cumulative,
				StartMs:        seg.startMs,
			}}) {
				return ctx.Err()
			}
		case "vad_complete":
			if vadID == "" {
				continue
			}
			if !vadSourceFinal[vadID] && strings.TrimSpace(vadSource[vadID]) != "" {
				vadSourceFinal[vadID] = true
				completedSource = joinLines(completedSource, vadSource[vadID])
				if !emit(BilingualEvent{Broadcast: true, Event: core.Event{
					Type:        "source_done",
					UtteranceID: utteranceID,
					SegmentID:   utteranceID,
					SegmentText: vadSource[vadID],
					EpochText:   vadSource[vadID],
					Text:        completedSource,
					StartMs:     vadStartMs[vadID],
				}}) {
					return ctx.Err()
				}
			}
			if vadCommittedTargets[vadID] == nil {
				vadCommittedTargets[vadID] = map[string]bool{}
			}
			for _, dst := range []string{"en", "zh"} {
				if vadCommittedTargets[vadID][dst] {
					continue
				}
				epochText := epochTextFor(vadID, dst)
				if strings.TrimSpace(epochText) != "" {
					completedTarget[dst] = joinLines(completedTarget[dst], epochText)
					vadCommittedTargets[vadID][dst] = true
				}
			}
			var endMs *int64
			if ev.EndMs != nil {
				v := *ev.EndMs
				endMs = &v
			}
			if !emit(BilingualEvent{Broadcast: true, Event: core.Event{
				Type:        "source_vad_commit",
				UtteranceID: utteranceID,
				EndMs:       endMs,
			}}) {
				return ctx.Err()
			}
		case "speech", "speech_chunk":
			_, dst := resolveBilingualDirection(ev.Direction, ev.SourceLang, ev.TargetLang)
			if seg := segments[segID]; seg != nil {
				if dst == "" {
					dst = seg.dst
				}
				if utteranceID == "" {
					utteranceID = seg.utteranceID
				}
			}
			if dst == "" {
				return errors.New("missing direction for Luna bilingual audio frame")
			}
			rate := ev.Audio.SampleRate
			samples := ev.Audio.Samples
			if ev.Audio.Encoding != "pcm_f32le" || (rate != 16000 && rate != 24000) || samples <= 0 || samples > 2<<20 {
				return errors.New("unsupported Luna bilingual audio format")
			}
			if outputRate != 0 && rate != outputRate {
				return errors.New("Luna bilingual output sample rate changed")
			}
			outputRate = rate
			index := 0
			if ev.Index != nil {
				index = *ev.Index
			}
			pending = &bilingualPendingAudio{
				samples:     samples,
				rate:        rate,
				dst:         dst,
				utteranceID: utteranceID,
				segID:       fmt.Sprintf("luna-bilingual-%s-%d", dst, index),
			}
		case "speech_done":
			_, dst := resolveBilingualDirection(ev.Direction, ev.SourceLang, ev.TargetLang)
			if seg := segments[segID]; seg != nil {
				if dst == "" {
					dst = seg.dst
				}
				if utteranceID == "" {
					utteranceID = seg.utteranceID
				}
			}
			if dst == "" {
				continue
			}
			index := 0
			if ev.Index != nil {
				index = *ev.Index
			}
			if !emit(BilingualEvent{Event: core.Event{
				Type:           "audio_done",
				TargetLanguage: dst,
				SegmentID:      fmt.Sprintf("luna-bilingual-%s-%d", dst, index),
				UtteranceID:    utteranceID,
			}}) {
				return ctx.Err()
			}
		case "error":
			return fmt.Errorf("Luna Bilingual API error: %s", ev.Code)
		case "completed":
			return nil
		}
	}
}
