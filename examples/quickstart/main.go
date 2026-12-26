package main

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"io"
	"net/url"
	"os"
	"os/signal"
	"strings"
	"time"

	"github.com/gorilla/websocket"
)

const defaultV3Endpoint = "wss://api.vuilabs.cn/v1/interpret/stream"

// Preset voices on the Global v3 endpoint use the public speech backend.
const presetTTSBackend = "lunasi-tts-sc"

func resolveV3Endpoint(getenv func(string) string) (string, error) {
	raw := strings.TrimSpace(getenv("VUILABS_WS_BASE_URL"))
	if raw == "" {
		return defaultV3Endpoint, nil
	}
	u, err := url.Parse(raw)
	if err != nil || u.Host == "" || (u.Scheme != "wss" && u.Scheme != "ws") || u.User != nil || u.RawQuery != "" || u.Fragment != "" {
		return "", errors.New("VUILABS_WS_BASE_URL must be a ws:// or wss:// origin (for example wss://api.vuilabs.ai)")
	}
	switch strings.TrimRight(u.Path, "/") {
	case "":
		u.Path = "/v1/interpret/stream"
	case "/v1/interpret/stream":
		u.Path = "/v1/interpret/stream"
	default:
		return "", errors.New("VUILABS_WS_BASE_URL path must be empty or /v1/interpret/stream")
	}
	return u.String(), nil
}

func main() {
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt)
	code := run(ctx, os.Args[1:], os.Getenv, os.Stdout, os.Stderr)
	stop()
	os.Exit(code)
}

func run(ctx context.Context, args []string, getenv func(string) string, stdout, stderr io.Writer) int {
	flags := flag.NewFlagSet("Luna interpretation v3", flag.ContinueOnError)
	flags.SetOutput(stderr)
	input := flags.String("input", "", "16 kHz mono PCM16 WAV file")
	output := flags.String("output", "", "new WAV file for translated speech")
	source := flags.String("source", "zh", "v3 source language code")
	target := flags.String("target", "en", "v3 target language code")
	voice := flags.String("voice", "", "v3 preset voice ID; no voice cloning")
	textOnly := flags.Bool("text-only", false, "return translated text without speech")
	if err := flags.Parse(args); err != nil {
		if errors.Is(err, flag.ErrHelp) {
			return 0
		}
		return 2
	}
	if flags.NArg() != 0 || *input == "" || *source == "" || *target == "" ||
		(*textOnly && (*voice != "" || *output != "")) || (!*textOnly && (*voice == "" || *output == "")) {
		fmt.Fprintln(stderr, "required: -input and either -text-only or both -voice and -output")
		flags.PrintDefaults()
		return 2
	}
	apiKey := strings.TrimSpace(getenv("VUILABS_API_KEY"))
	if apiKey == "" {
		fmt.Fprintln(stderr, "set VUILABS_API_KEY to an authorized VUI Labs v3 API key")
		return 2
	}
	endpoint, err := resolveV3Endpoint(getenv)
	if err != nil {
		fmt.Fprintln(stderr, err)
		return 2
	}
	if *output != "" {
		if _, err := os.Lstat(*output); err == nil {
			fmt.Fprintln(stderr, "output already exists; choose a new file")
			return 2
		} else if !errors.Is(err, os.ErrNotExist) {
			fmt.Fprintln(stderr, err)
			return 2
		}
	}
	pcm, err := readWAV(*input)
	if err != nil {
		fmt.Fprintln(stderr, err)
		return 2
	}
	start := startRequest{Action: "start", Source: *source, Target: *target, EnableTTS: !*textOnly}
	if !*textOnly {
		start.VoiceMode, start.TTSBackend, start.Voice = "preset", presetTTSBackend, *voice
	}
	ctx, cancel := context.WithTimeout(ctx, 15*time.Minute+30*time.Second)
	defer cancel()
	result, err := interpret(ctx, websocket.DefaultDialer, endpoint, apiKey, start, pcm, stdout, stderr)
	if err == nil && !*textOnly {
		err = writeWAV(*output, result.sampleRate, result.pcm)
	}
	if err != nil {
		fmt.Fprintln(stderr, err)
		return 1
	}
	if !*textOnly {
		fmt.Fprintf(stderr, "Saved translated speech to %s\n", *output)
	}
	return 0
}
