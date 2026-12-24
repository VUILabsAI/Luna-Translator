package aliyun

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

const (
	defaultModel           = "qwen3.5-livetranslate-flash-realtime"
	aliyunOutputSampleRate = 24000
)

// finishDrainTimeout bounds how long Run waits for session.finished after
// session.finish has been sent. A variable so tests can shorten it.
var finishDrainTimeout = 45 * time.Second

// errFinishTimeout is returned when session.finished does not arrive within finishDrainTimeout.
var errFinishTimeout = errors.New("阿里云会话结束超时")

type Adapter struct {
	APIKey      string
	WorkspaceID string
	Region      string
	Endpoint    string
	Model       string
	Dialer      *websocket.Dialer
}

func (a Adapter) Name() string { return "aliyun" }

func (a Adapter) Ready() bool {
	return a.APIKey != "" && (a.Endpoint != "" || a.WorkspaceID != "")
}

func (a Adapter) Run(ctx context.Context, config core.SessionConfig, audio <-chan []byte, events chan<- core.Event) error {
	if !a.Ready() {
		return errors.New("阿里云未配置：请设置 ALIYUN_API_KEY 和 ALIYUN_WORKSPACE_ID")
	}

	endpoint, err := a.endpointURL()
	if err != nil {
		return err
	}
	header := http.Header{"Authorization": []string{"Bearer " + a.APIKey}}
	dialer := a.Dialer
	if dialer == nil {
		dialer = websocket.DefaultDialer
	}
	connection, response, err := dialer.DialContext(ctx, endpoint, header)
	if err != nil {
		if response != nil {
			return fmt.Errorf("连接阿里云失败（HTTP %d）: %w", response.StatusCode, err)
		}
		return fmt.Errorf("连接阿里云失败: %w", err)
	}
	defer connection.Close()
	ctx, cancel := context.WithCancel(ctx)
	defer cancel()
	go func() {
		<-ctx.Done()
		_ = connection.Close()
	}()

	if err := connection.WriteJSON(sessionUpdate(config)); err != nil {
		return fmt.Errorf("发送会话配置失败: %w", err)
	}
	events <- core.Event{Type: "state", State: "connected"}
	if !config.TextOnly {
		events <- core.Event{Type: "audio_config", SampleRate: aliyunOutputSampleRate}
	}

	readDone := make(chan error, 1)
	readerExited := make(chan struct{})
	go func() {
		defer close(readerExited)
		readDone <- a.readEvents(ctx, connection, events, core.VoiceModeForClone(config.VoiceClone))
	}()
	// The reader must be gone before Run returns: the caller may close `events` right after.
	defer func() {
		cancel()
		_ = connection.Close()
		<-readerExited
	}()

	for {
		select {
		case <-ctx.Done():
			return ctx.Err()
		case err := <-readDone:
			return err
		case chunk, ok := <-audio:
			if !ok {
				if err := connection.WriteJSON(map[string]any{"type": "session.finish"}); err != nil {
					return fmt.Errorf("结束会话失败: %w", err)
				}
				timer := time.NewTimer(finishDrainTimeout)
				defer timer.Stop()
				select {
				case err := <-readDone:
					return err
				case <-ctx.Done():
					return ctx.Err()
				case <-timer.C:
					return errFinishTimeout
				}
			}
			if len(chunk) == 0 {
				continue
			}
			if err := connection.WriteJSON(map[string]any{
				"type":  "input_audio_buffer.append",
				"audio": encodeBase64(chunk),
			}); err != nil {
				return fmt.Errorf("发送音频失败: %w", err)
			}
		}
	}
}

func (a Adapter) endpointURL() (string, error) {
	endpoint := a.Endpoint
	if endpoint == "" {
		region := a.Region
		if region == "" {
			region = "cn-beijing"
		}
		domainRegion := region
		if region == "singapore" || region == "ap-southeast-1" {
			domainRegion = "ap-southeast-1"
		}
		endpoint = fmt.Sprintf("wss://%s.%s.maas.aliyuncs.com/api-ws/v1/realtime", a.WorkspaceID, domainRegion)
	}
	parsed, err := url.Parse(endpoint)
	if err != nil {
		return "", fmt.Errorf("ALIYUN_REALTIME_URL 无效: %w", err)
	}
	query := parsed.Query()
	model := a.Model
	if model == "" {
		model = defaultModel
	}
	query.Set("model", model)
	parsed.RawQuery = query.Encode()
	return parsed.String(), nil
}

func sessionUpdate(config core.SessionConfig) map[string]any {
	voice := config.Voice
	if voice == "" {
		voice = "Tina"
	}
	if config.VoiceClone {
		voice = "default"
	}
	session := map[string]any{
		"modalities":          []string{"text", "audio"},
		"voice":               voice,
		"enable_voice_clone":  config.VoiceClone,
		"sample_rate":         16000,
		"input_audio_format":  "pcm",
		"output_audio_format": "pcm",
		"input_audio_transcription": map[string]string{
			"model":    "qwen3-asr-flash-realtime",
			"language": languageOr(config.SourceLanguage, "zh"),
		},
		"translation": map[string]string{
			"language": languageOr(config.TargetLanguage, "en"),
		},
	}
	if config.TextOnly {
		session["modalities"] = []string{"text"}
		delete(session, "voice")
		delete(session, "enable_voice_clone")
		delete(session, "output_audio_format")
	} else if config.VoiceClone {
		frequency := config.VoiceCloneFrequency
		if frequency != "always" {
			frequency = "once"
		}
		session["voice_clone_options"] = map[string]string{"frequency": frequency}
	}
	return map[string]any{
		"type":    "session.update",
		"session": session,
	}
}

func (a Adapter) readEvents(
	ctx context.Context,
	connection *websocket.Conn,
	events chan<- core.Event,
	voiceMode string,
) error {
	normalizer := streamNormalizer{readyVoiceMode: voiceMode}
	for {
		_, message, err := connection.ReadMessage()
		if err != nil {
			return err
		}
		var payload map[string]any
		if err := json.Unmarshal(message, &payload); err != nil {
			continue
		}
		typeName, _ := payload["type"].(string)
		if typeName == "error" {
			// Returned (not emitted) so the consumer reports exactly one error.
			return errors.New(errorMessage(payload))
		}
		event, emit := normalizer.normalize(typeName, payload)
		if emit {
			select {
			case events <- event:
			case <-ctx.Done():
				return ctx.Err()
			}
		}
		if typeName == "session.finished" {
			return nil
		}
	}
}

func normalizeEvent(typeName string, payload map[string]any) (core.Event, bool) {
	normalizer := streamNormalizer{}
	return normalizer.normalize(typeName, payload)
}

type streamNormalizer struct {
	sourceItems          core.FinishedItems
	translationItems     core.FinishedItems
	sourceCommitted      string
	translationCommitted string
	readyVoiceMode       string
}

func (n *streamNormalizer) normalize(typeName string, payload map[string]any) (core.Event, bool) {
	switch typeName {
	case "conversation.item.input_audio_transcription.text":
		preview := core.JoinTranscript(firstString(payload, "text"), firstString(payload, "stash"))
		return core.Event{Type: "source_update", Text: core.JoinTranscript(n.sourceCommitted, preview)}, preview != ""
	case "conversation.item.input_audio_transcription.completed":
		raw := firstString(payload, "transcript", "text")
		segmentID := firstString(payload, "item_id")
		var part string
		n.sourceCommitted, part = n.sourceItems.Commit(n.sourceCommitted, segmentID, raw, true)
		return core.Event{
			Type:        "source_done",
			Text:        n.sourceCommitted,
			SegmentID:   segmentID,
			SegmentText: part,
		}, n.sourceCommitted != ""
	case "response.audio_transcript.text", "response.text.text":
		preview := core.JoinTranscript(firstString(payload, "text"), firstString(payload, "stash"))
		return core.Event{Type: "translation_update", Text: core.JoinTranscript(n.translationCommitted, preview)}, preview != ""
	case "response.audio_transcript.done", "response.text.done":
		raw := firstString(payload, "transcript", "text")
		segmentID := firstString(payload, "item_id", "response_id")
		var part string
		n.translationCommitted, part = n.translationItems.Commit(n.translationCommitted, segmentID, raw, true)
		return core.Event{
			Type:        "translation_done",
			Text:        n.translationCommitted,
			SegmentID:   segmentID,
			SegmentText: part,
		}, n.translationCommitted != ""
	case "response.audio.delta":
		audio := firstString(payload, "delta", "audio")
		if audio == "" {
			return core.Event{}, false
		}
		return core.Event{
			Type:            "audio",
			Audio:           audio,
			SegmentID:       firstString(payload, "item_id", "response_id"),
			AudioDurationMs: pcm16Base64DurationMs(audio, aliyunOutputSampleRate),
		}, true
	case "response.audio.done":
		segmentID := firstString(payload, "item_id", "response_id")
		return core.Event{Type: "audio_done", SegmentID: segmentID}, segmentID != ""
	case "session.updated":
		return core.Event{Type: "state", State: "ready", VoiceMode: n.readyVoiceMode}, true
	case "session.finished":
		return core.Event{Type: "state", State: "finished"}, true
	default:
		return core.Event{}, false
	}
}

func pcm16Base64DurationMs(encoded string, sampleRate int) *float64 {
	decoded, err := base64.StdEncoding.DecodeString(encoded)
	if err != nil || sampleRate <= 0 || len(decoded)%2 != 0 {
		return nil
	}
	duration := float64(len(decoded)) * 1000 / float64(sampleRate*2)
	return &duration
}

func firstString(payload map[string]any, keys ...string) string {
	for _, key := range keys {
		if value, ok := payload[key].(string); ok && value != "" {
			return value
		}
	}
	return ""
}

func errorMessage(payload map[string]any) string {
	if message := firstString(payload, "message", "error"); message != "" {
		return message
	}
	if nested, ok := payload["error"].(map[string]any); ok {
		if message := firstString(nested, "message", "code"); message != "" {
			return message
		}
	}
	encoded, _ := json.Marshal(payload)
	return string(encoded)
}

func languageOr(value, fallback string) string {
	if strings.TrimSpace(value) == "" {
		return fallback
	}
	return value
}
