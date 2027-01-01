// Package local runs an offline, single-target interpreting session.
package local

import (
	"context"
	"encoding/base64"
	"errors"
	"fmt"
	"os"
	"strconv"
	"strings"
	"time"

	"simultrans/core"
)

type Adapter struct {
	STT, LLM, TTS         Endpoint
	Voice, VoiceLanguage  string
	SilenceMS, MaxSeconds int
}

func FromEnv() *Adapter {
	number := func(key string, fallback int) int {
		if os.Getenv(key) == "" {
			return fallback
		}
		n, err := strconv.ParseUint(os.Getenv(key), 10, 32)
		if err != nil {
			return 0
		}
		return int(n)
	}
	endpoint := func(stage string) Endpoint {
		prefix := "LOCAL_" + stage + "_"
		return Endpoint{
			URL:     strings.TrimSpace(os.Getenv(prefix + "URL")),
			Model:   strings.TrimSpace(os.Getenv(prefix + "MODEL")),
			APIKey:  os.Getenv(prefix + "API_KEY"),
			Timeout: time.Duration(number(prefix+"TIMEOUT_MS", 30000)) * time.Millisecond,
		}
	}
	a := &Adapter{
		STT: endpoint("STT"), LLM: endpoint("LLM"), TTS: endpoint("TTS"),
		Voice:         strings.TrimSpace(os.Getenv("LOCAL_TTS_VOICE")),
		VoiceLanguage: strings.TrimSpace(os.Getenv("LOCAL_TTS_LANGUAGE")),
		SilenceMS:     number("LOCAL_SILENCE_MS", 500),
		MaxSeconds:    number("LOCAL_MAX_SECONDS", 12),
	}
	if a.STT.URL == "" && a.LLM.URL == "" && a.TTS.URL == "" {
		return nil
	}
	return a
}

func (a Adapter) Name() string { return "local" }

func (a Adapter) SupportsAudio(language string) bool {
	return a.TTS.URL != "" && (a.VoiceLanguage == "" || a.VoiceLanguage == language)
}

func (a Adapter) Ready() bool {
	return a.STT.valid() && a.LLM.valid() && (a.TTS.URL == "" || (a.TTS.valid() && a.Voice != "")) &&
		a.SilenceMS >= 400 && a.SilenceMS <= 700 && a.MaxSeconds >= 2 && a.MaxSeconds <= 30
}

var (
	ErrSTT = errors.New("Local transcription failed. Check LOCAL_STT_URL and the installed model.")
	ErrLLM = errors.New("Local translation failed. Check LOCAL_LLM_URL and streaming chat support.")
	ErrTTS = errors.New("Local speech synthesis failed. Check LOCAL_TTS_URL and the configured voice.")
)

func (a Adapter) Run(ctx context.Context, cfg core.SessionConfig, audio <-chan []byte, events chan<- core.Event) error {
	if !a.Ready() {
		return errors.New("invalid local provider configuration")
	}
	ctx, cancel := context.WithCancelCause(ctx)
	defer cancel(nil)
	emit := func(event core.Event) error {
		select {
		case events <- event:
			return nil
		case <-ctx.Done():
			return context.Cause(ctx)
		}
	}
	if err := emit(core.Event{Type: "state", State: "ready", VoiceMode: "default"}); err != nil {
		return err
	}
	// One bounded FIFO keeps playback ordered while the next utterance
	// is recognized and translated. Stop drains it, cancellation interrupts it.
	var speech chan string
	var finished chan struct{}
	if a.SupportsAudio(cfg.TargetLanguage) && !cfg.TextOnly {
		if err := emit(core.Event{Type: "audio_config", SampleRate: 24000}); err != nil {
			return err
		}
		speech = make(chan string, 2)
		finished = make(chan struct{})
		go func() {
			defer close(finished)
			for text := range speech {
				if ctx.Err() != nil {
					return
				}
				pcm, err := a.TTS.speak(ctx, text, a.Voice)
				if err != nil {
					cancel(ErrTTS)
					return
				}
				if emit(core.Event{Type: "audio", Audio: base64.StdEncoding.EncodeToString(pcm)}) != nil {
					return
				}
				if emit(core.Event{Type: "audio_done"}) != nil {
					return
				}
			}
		}()
	}
	var source, translated string
	process := func(pcm []byte, start, end int64) error {
		text, err := a.STT.transcribe(ctx, pcm, cfg.SourceLanguage)
		if err != nil {
			return ErrSTT
		}
		if text == "" {
			return nil
		}
		id := fmt.Sprintf("local-%d", start)
		source = core.JoinTranscript(source, text)
		if err := emit(core.NewTimedTextEvent("source_done", source, id, text, start, end)); err != nil {
			return err
		}
		var draft strings.Builder
		err = a.LLM.translate(ctx, text, cfg.SourceLanguage, cfg.TargetLanguage, func(part string) error {
			if draft.Len()+len(part) > 16384 {
				return ErrLLM
			}
			draft.WriteString(part)
			return emit(core.Event{Type: "translation_update", Text: core.JoinTranscript(translated, draft.String())})
		})
		sentence := strings.TrimSpace(draft.String())
		if err != nil || sentence == "" {
			return ErrLLM
		}
		translated = core.JoinTranscript(translated, sentence)
		if err := emit(core.NewTimedTextEvent("translation_done", translated, id, sentence, start, end)); err != nil {
			return err
		}
		if speech != nil {
			select {
			case speech <- sentence:
			case <-ctx.Done():
				return context.Cause(ctx)
			}
		}
		return nil
	}
	err := a.segment(ctx, audio, process)
	if err != nil {
		cancel(err)
	}
	if speech != nil {
		close(speech)
		<-finished
	}
	return context.Cause(ctx)
}
