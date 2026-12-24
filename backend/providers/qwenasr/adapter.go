package qwenasr

import (
	"context"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"net/http"
	"net/url"
	"strings"
	"sync/atomic"
	"time"

	"github.com/gorilla/websocket"

	"simultrans/core"
)

const defaultModel = "qwen3-asr-flash-realtime"

// finishDrainTimeout bounds how long Run waits for session.finished after
// sending session.finish, so a stalled upstream cannot hang the session.
var finishDrainTimeout = 45 * time.Second

// writeTimeout bounds one write, so an upstream that stops reading cannot
// block Run once the connection's buffers are full.
var writeTimeout = 20 * time.Second

// errFinishTimeout is returned when session.finished does not arrive within finishDrainTimeout.
var errFinishTimeout = errors.New("Qwen ASR 会话结束超时")

type Adapter struct {
	APIKey      string
	WorkspaceID string
	Region      string
	Endpoint    string
	Model       string
	Dialer      *websocket.Dialer
}

func (a Adapter) Name() string { return "qwen-asr-realtime" }

func (a Adapter) Ready() bool {
	return strings.TrimSpace(a.APIKey) != "" &&
		(strings.TrimSpace(a.Endpoint) != "" || strings.TrimSpace(a.WorkspaceID) != "")
}

func (a Adapter) Run(
	ctx context.Context,
	config core.SessionConfig,
	audio <-chan []byte,
	events chan<- core.Event,
) error {
	if !a.Ready() {
		return errors.New("Qwen ASR Realtime 未配置：请设置 API Key 和 Workspace ID")
	}
	endpoint, err := a.endpointURL()
	if err != nil {
		return err
	}
	dialer := a.Dialer
	if dialer == nil {
		dialer = websocket.DefaultDialer
	}
	headers := http.Header{}
	headers.Set("Authorization", "Bearer "+strings.TrimSpace(a.APIKey))
	connection, response, err := dialer.DialContext(ctx, endpoint, headers)
	if err != nil {
		if response != nil {
			return fmt.Errorf("连接 Qwen ASR Realtime 失败（HTTP %d）: %w", response.StatusCode, err)
		}
		return fmt.Errorf("连接 Qwen ASR Realtime 失败: %w", err)
	}
	defer connection.Close()
	connection.SetReadLimit(16 << 20)
	ctx, cancel := context.WithCancel(ctx)
	defer cancel()
	go func() {
		<-ctx.Done()
		_ = connection.Close()
	}()

	writeJSON := func(payload any) error {
		_ = connection.SetWriteDeadline(time.Now().Add(writeTimeout))
		return connection.WriteJSON(payload)
	}

	ids := eventIDs{}
	if err := writeJSON(sessionUpdate(config, ids.next())); err != nil {
		return fmt.Errorf("发送 Qwen ASR 会话配置失败: %w", err)
	}

	readDone := make(chan error, 1)
	readerExited := make(chan struct{})
	go func() {
		defer close(readerExited)
		readDone <- readEvents(ctx, connection, events)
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
				if err := writeJSON(map[string]any{
					"event_id": ids.next(),
					"type":     "session.finish",
				}); err != nil {
					return fmt.Errorf("结束 Qwen ASR 会话失败: %w", err)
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
			if len(chunk)%2 != 0 {
				return fmt.Errorf("Qwen ASR PCM16 音频长度无效: %d", len(chunk))
			}
			if err := writeJSON(map[string]any{
				"event_id": ids.next(),
				"type":     "input_audio_buffer.append",
				"audio":    base64.StdEncoding.EncodeToString(chunk),
			}); err != nil {
				return fmt.Errorf("发送 Qwen ASR 音频失败: %w", err)
			}
		}
	}
}

func (a Adapter) endpointURL() (string, error) {
	endpoint := strings.TrimSpace(a.Endpoint)
	if endpoint == "" {
		region := strings.TrimSpace(a.Region)
		if region == "" {
			region = "cn-beijing"
		}
		if region == "singapore" {
			region = "ap-southeast-1"
		}
		endpoint = fmt.Sprintf(
			"wss://%s.%s.maas.aliyuncs.com/api-ws/v1/realtime",
			strings.TrimSpace(a.WorkspaceID),
			region,
		)
	}
	parsed, err := url.Parse(endpoint)
	if err != nil {
		return "", fmt.Errorf("QWEN_ASR_REALTIME_URL 无效: %w", err)
	}
	if (parsed.Scheme != "ws" && parsed.Scheme != "wss") || parsed.Host == "" {
		return "", errors.New("QWEN_ASR_REALTIME_URL 必须是有效的 ws/wss 地址")
	}
	model := strings.TrimSpace(a.Model)
	if model == "" {
		model = defaultModel
	}
	query := parsed.Query()
	query.Set("model", model)
	parsed.RawQuery = query.Encode()
	return parsed.String(), nil
}

func sessionUpdate(config core.SessionConfig, eventID string) map[string]any {
	language := strings.TrimSpace(config.SourceLanguage)
	if language == "" {
		language = "zh"
	}
	transcription := map[string]any{}
	// Qwen ASR enables language detection when this field is omitted. The
	// VUILabs Qwen2.5 route uses "auto" in our shared session contract, but
	// "auto" is not a valid Qwen ASR language code and must not be forwarded.
	if !strings.EqualFold(language, "auto") {
		transcription["language"] = language
	}
	return map[string]any{
		"event_id": eventID,
		"type":     "session.update",
		"session": map[string]any{
			"input_audio_format":        "pcm",
			"sample_rate":               16000,
			"input_audio_transcription": transcription,
			"turn_detection": map[string]any{
				"type":                "server_vad",
				"threshold":           0.0,
				"silence_duration_ms": 400,
			},
		},
	}
}

func readEvents(
	ctx context.Context,
	connection *websocket.Conn,
	events chan<- core.Event,
) error {
	normalizer := sourceNormalizer{}
	for {
		_, payload, err := connection.ReadMessage()
		if err != nil {
			return err
		}
		var message map[string]any
		if err := json.Unmarshal(payload, &message); err != nil {
			continue
		}
		typeName, _ := message["type"].(string)
		if typeName == "error" || typeName == "conversation.item.input_audio_transcription.failed" {
			return errors.New(asrErrorMessage(message))
		}
		if event, ok := normalizer.normalize(typeName, message); ok {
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

type sourceNormalizer struct {
	items     core.FinishedItems
	committed string
}

func (n *sourceNormalizer) normalize(typeName string, payload map[string]any) (core.Event, bool) {
	switch typeName {
	case "conversation.item.input_audio_transcription.text":
		preview := core.JoinTranscript(
			core.StripASRReplacementRunes(stringField(payload, "text")),
			core.StripASRReplacementRunes(stringField(payload, "stash")),
		)
		if preview == "" {
			return core.Event{}, false
		}
		return core.Event{
			Type:        "source_update",
			Text:        core.JoinTranscript(n.committed, preview),
			SegmentID:   firstString(payload, "item_id"),
			SegmentText: preview,
		}, true
	case "conversation.item.input_audio_transcription.completed":
		raw := strings.TrimSpace(core.StripASRReplacementRunes(stringField(payload, "transcript")))
		var part string
		n.committed, part = n.items.Commit(n.committed, firstString(payload, "item_id"), raw, true)
		if n.committed == "" {
			return core.Event{}, false
		}
		return core.Event{
			Type:        "source_done",
			Text:        n.committed,
			SegmentID:   firstString(payload, "item_id", "event_id"),
			SegmentText: part,
		}, true
	default:
		return core.Event{}, false
	}
}

type eventIDs struct {
	value atomic.Uint64
}

func (ids *eventIDs) next() string {
	return fmt.Sprintf("event_%d", ids.value.Add(1))
}

func stringField(payload map[string]any, key string) string {
	value, _ := payload[key].(string)
	return value
}

func firstString(payload map[string]any, keys ...string) string {
	for _, key := range keys {
		if value := strings.TrimSpace(stringField(payload, key)); value != "" {
			return value
		}
	}
	return ""
}

func asrErrorMessage(payload map[string]any) string {
	if nested, ok := payload["error"].(map[string]any); ok {
		if message := firstString(nested, "message", "code"); message != "" {
			return message
		}
	}
	if message := firstString(payload, "message", "code"); message != "" {
		return message
	}
	encoded, _ := json.Marshal(payload)
	return string(encoded)
}
