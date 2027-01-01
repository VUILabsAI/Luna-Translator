package local

import (
	"bytes"
	"context"
	"encoding/binary"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"reflect"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	"simultrans/core"
)

func localTestAdapter(url string) Adapter {
	endpoint := func(path string) Endpoint {
		return Endpoint{URL: url + path, Model: "test-model", Timeout: 3 * time.Second}
	}
	return Adapter{STT: endpoint("/stt"), LLM: endpoint("/chat"), TTS: endpoint("/speech"), Voice: "test-voice", SilenceMS: 500, MaxSeconds: 2}
}

func TestSegmentBoundaries(t *testing.T) {
	loud := func(ms int) []byte { return bytes.Repeat([]byte{0, 32}, ms*16) }
	quiet := func(ms int) []byte { return make([]byte, ms*32) }
	for _, tc := range []struct {
		name string
		pcm  []byte
		want [][2]int64
	}{
		{"silent", quiet(3100), nil},
		{"pre-roll and stop", bytes.Join([][]byte{quiet(800), loud(100), quiet(1000), loud(35)}, nil), [][2]int64{{600, 1400}, {1700, 1935}}},
		{"hard cap", loud(4025), [][2]int64{{0, 2000}, {2000, 4000}, {4000, 4025}}},
	} {
		for _, step := range []int{127, 640, 32000} {
			t.Run(fmt.Sprintf("%s/%d", tc.name, step), func(t *testing.T) {
				in := make(chan []byte, 1+len(tc.pcm)/step)
				for i := 0; i < len(tc.pcm); i += step {
					in <- tc.pcm[i:min(i+step, len(tc.pcm))]
				}
				close(in)
				var got [][2]int64
				err := localTestAdapter("").segment(t.Context(), in, func(p []byte, start, end int64) error {
					if !bytes.Equal(p, tc.pcm[start*32:end*32]) {
						t.Fatal("PCM drift")
					}
					got = append(got, [2]int64{start, end})
					return nil
				})
				if err != nil || !reflect.DeepEqual(got, tc.want) {
					t.Fatalf("windows %v, error %v", got, err)
				}
			})
		}
	}
}

func TestPipelineOverlapAndOrderedDrain(t *testing.T) {
	var calls, synth atomic.Int32
	second := make(chan struct{})
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost {
			t.Error("expected POST")
		}
		switch r.URL.Path {
		case "/stt":
			f, _, err := r.FormFile("file")
			if err != nil {
				t.Error(err)
				return
			}
			defer f.Close()
			b, _ := io.ReadAll(f)
			if len(b) < 44 || string(b[:4]) != "RIFF" || binary.LittleEndian.Uint32(b[24:]) != 16000 || int(binary.LittleEndian.Uint32(b[40:])) != len(b)-44 || r.FormValue("model") != "test-model" || r.FormValue("language") != "zh" {
				t.Error("invalid WAV or multipart fields")
			}
			if r.Header.Get("Authorization") != "Bearer test-only" {
				t.Error("missing STT authorization")
			}
			if calls.Add(1) == 2 {
				close(second)
			}
			fmt.Fprint(w, "{\"text\":\"你好\"}")
		case "/chat":
			var req struct {
				Stream   bool
				Messages []struct{ Content string }
			}
			if json.NewDecoder(r.Body).Decode(&req) != nil || !req.Stream || len(req.Messages) != 2 || req.Messages[1].Content != "你好" || r.Header.Get("Authorization") != "" {
				t.Error("wrong chat request")
			}
			for _, v := range []string{"Hel", "lo!"} {
				fmt.Fprintf(w, "data: {\"choices\":[{\"delta\":{\"content\":%q}}]}\n\n", v)
			}
			fmt.Fprint(w, "data: [DONE]\n\n")
		case "/speech":
			var req map[string]string
			if json.NewDecoder(r.Body).Decode(&req) != nil || req["input"] != "Hello!" || req["voice"] != "test-voice" || req["response_format"] != "pcm" {
				t.Error("speech must use complete translation")
			}
			select {
			case <-second:
			case <-r.Context().Done():
				return
			}
			w.Header().Set("Content-Type", "audio/pcm")
			w.Write([]byte{byte(synth.Add(1)), 0})
		default:
			t.Error("unknown stage")
		}
	}))
	defer server.Close()
	a := localTestAdapter(server.URL)
	a.STT.APIKey = "test-only"
	in := make(chan []byte, 2)
	burst := append(bytes.Repeat([]byte{0, 32}, 1600), make([]byte, 16000)...)
	in <- burst
	in <- burst
	close(in)
	out := make(chan core.Event, 30)
	err := a.Run(t.Context(), core.SessionConfig{SourceLanguage: "zh", TargetLanguage: "en"}, in, out)
	if err != nil {
		t.Fatal(err)
	}
	close(out)
	var audio, source []string
	var done, updates int
	for ev := range out {
		switch ev.Type {
		case "audio":
			audio = append(audio, ev.Audio)
		case "source_done":
			source = append(source, ev.Text)
		case "translation_update":
			updates++
		case "translation_done":
			done++
		}
	}
	if !reflect.DeepEqual(audio, []string{"AQA=", "AgA="}) || len(source) != 2 || strings.Count(source[1], "你好") != 2 || done != 2 || updates != 4 {
		t.Fatalf("got %v %v %d %d", audio, source, done, updates)
	}
}

func TestLocalOnlyAndIncompleteResponses(t *testing.T) {
	a := localTestAdapter("http://127.0.0.1")
	if !a.Ready() {
		t.Fatal("loopback rejected")
	}
	for _, host := range []string{"https://example.org", "http://192.0.2.1", "ftp://localhost", "http://localhost.example.org", "http://[::]"} {
		a.STT.URL = host
		if a.Ready() {
			t.Errorf("accepted %s", host)
		}
	}
	var redirected atomic.Bool
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		switch r.URL.Path {
		case "/stt":
			http.Redirect(w, r, "/elsewhere", 307)
		case "/chat":
			fmt.Fprint(w, "data: {\"choices\":[{\"delta\":{\"content\":\"partial\"}}]}\n\n")
		case "/speech":
			fmt.Fprint(w, "{}")
		default:
			redirected.Store(true)
		}
	}))
	defer s.Close()
	a = localTestAdapter(s.URL)
	if _, err := a.STT.transcribe(t.Context(), []byte{0, 0}, "en"); err == nil || redirected.Load() {
		t.Fatal("redirect followed")
	}
	if err := a.LLM.translate(t.Context(), "hi", "en", "zh", func(string) error { return nil }); !errors.Is(err, io.ErrUnexpectedEOF) {
		t.Fatal(err)
	}
	if _, err := a.TTS.speak(t.Context(), "hi", a.Voice); err == nil {
		t.Fatal("accepted non-audio")
	}
}

func TestCancellationInterruptsRequest(t *testing.T) {
	started := make(chan struct{})
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		io.Copy(io.Discard, r.Body)
		close(started)
		<-r.Context().Done()
	}))
	defer s.Close()
	a := localTestAdapter(s.URL)
	in := make(chan []byte, 1)
	in <- bytes.Repeat([]byte{0, 32}, 32000)
	ctx, cancel := context.WithCancel(t.Context())
	defer cancel()
	ended := make(chan error, 1)
	go func() { ended <- a.Run(ctx, core.SessionConfig{}, in, make(chan core.Event, 2)) }()
	select {
	case <-started:
	case <-time.After(2 * time.Second):
		t.Fatal("request not started")
	}
	cancel()
	select {
	case err := <-ended:
		if !errors.Is(err, context.Canceled) {
			t.Fatal(err)
		}
	case <-time.After(time.Second):
		t.Fatal("request outlived session")
	}
}

func TestSilentAndCaptionOnly(t *testing.T) {
	var calls atomic.Int32
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		calls.Add(1)
		switch r.URL.Path {
		case "/stt":
			fmt.Fprint(w, "{\"text\":\"你好\"}")
		case "/chat":
			fmt.Fprint(w, "data: {\"choices\":[{\"delta\":{\"content\":\"Bonjour\"}}]}\n\ndata: [DONE]\n\n")
		default:
			t.Error("synthesis invoked for unsupported target")
		}
	}))
	defer s.Close()
	a := localTestAdapter(s.URL)
	a.VoiceLanguage = "en"
	if !a.SupportsAudio("en") || a.SupportsAudio("fr") {
		t.Fatal("wrong voice languages")
	}
	in := make(chan []byte, 2)
	in <- make([]byte, 64000)
	in <- bytes.Repeat([]byte{0, 32}, 1600)
	close(in)
	out := make(chan core.Event, 10)
	if err := a.Run(t.Context(), core.SessionConfig{SourceLanguage: "zh", TargetLanguage: "fr"}, in, out); err != nil {
		t.Fatal(err)
	}
	close(out)
	for e := range out {
		if strings.HasPrefix(e.Type, "audio") {
			t.Fatal("unexpected audio event")
		}
	}
	if calls.Load() != 2 {
		t.Fatalf("got %d calls", calls.Load())
	}
}

func TestTimeoutDuringSynthesisCancelsIdleSession(t *testing.T) {
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		io.Copy(io.Discard, r.Body)
		switch r.URL.Path {
		case "/stt":
			fmt.Fprint(w, "{\"text\":\"Hello\"}")
		case "/chat":
			fmt.Fprint(w, "data: {\"choices\":[{\"delta\":{\"content\":\"你好\"}}]}\n\ndata: [DONE]\n\n")
		default:
			<-r.Context().Done()
		}
	}))
	defer s.Close()
	a := localTestAdapter(s.URL)
	a.TTS.Timeout = 100 * time.Millisecond
	in := make(chan []byte, 1)
	in <- bytes.Repeat([]byte{0, 32}, 32000)
	ctx, cancel := context.WithTimeout(t.Context(), 3*time.Second)
	defer cancel()
	if err := a.Run(ctx, core.SessionConfig{SourceLanguage: "en", TargetLanguage: "zh"}, in, make(chan core.Event, 12)); !errors.Is(err, ErrTTS) {
		t.Fatalf("expected synthesis failure, got %v", err)
	}
}
