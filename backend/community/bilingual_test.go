package community

import (
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/gorilla/websocket"
)

func loginAndPreflight(t *testing.T, srv *httptest.Server, provider string) (sessionID, ticket string) {
	t.Helper()
	resp, err := http.Post(srv.URL+"/api/community/login", "application/json", strings.NewReader(`{"password":"test-password-1234"}`))
	if err != nil {
		t.Fatalf("login: %v", err)
	}
	defer resp.Body.Close()
	if resp.StatusCode != 200 {
		t.Fatalf("login status %d", resp.StatusCode)
	}
	var login struct{ AccessToken string }
	if err := json.NewDecoder(resp.Body).Decode(&login); err != nil {
		t.Fatalf("decode login: %v", err)
	}

	req, _ := http.NewRequest(http.MethodPost, srv.URL+"/api/consumer/ws/session", bytes.NewBufferString(`{"provider":"`+provider+`"}`))
	req.Header.Set("Authorization", "Bearer "+login.AccessToken)
	req.Header.Set("Content-Type", "application/json")
	pResp, err := http.DefaultClient.Do(req)
	if err != nil {
		t.Fatalf("preflight: %v", err)
	}
	defer pResp.Body.Close()
	if pResp.StatusCode != 200 {
		t.Fatalf("preflight status %d", pResp.StatusCode)
	}
	var out struct {
		SessionID string `json:"sessionId"`
		Ticket    string `json:"ticket"`
	}
	if err := json.NewDecoder(pResp.Body).Decode(&out); err != nil {
		t.Fatalf("decode preflight: %v", err)
	}
	return out.SessionID, out.Ticket
}

func TestConfigConversationAutoCapability(t *testing.T) {
	cases := []struct {
		name         string
		cfg          Config
		want         bool
		wantEndpoint string
	}{
		{name: "demo enabled", cfg: Config{DataDir: t.TempDir(), Password: "test-password-1234", Demo: true}, want: true},
		{name: "luna enabled", cfg: Config{DataDir: t.TempDir(), Password: "test-password-1234", LunaKey: "k", LunaURL: "wss://example.com/v1/realtime/translate"}, want: true, wantEndpoint: "wss://example.com/v1/realtime/translate/bilingual"},
		{name: "luna bilingual disabled via off", cfg: Config{DataDir: t.TempDir(), Password: "test-password-1234", LunaKey: "k", LunaURL: "wss://simultrans.lunalabs.cn/v1/realtime/translate", LunaBilingualURL: "off"}, want: false, wantEndpoint: ""},
		{name: "custom non-standard luna url requires explicit bilingual url", cfg: Config{DataDir: t.TempDir(), Password: "test-password-1234", LunaKey: "k", LunaURL: "wss://gateway.internal/ws"}, want: false, wantEndpoint: ""},
		{name: "openai only disabled", cfg: Config{DataDir: t.TempDir(), Password: "test-password-1234", OpenAIKey: "sk-test"}, want: false},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			app, err := New(tc.cfg)
			if err != nil {
				t.Fatalf("New: %v", err)
			}
			if tc.wantEndpoint != "" && app.lunaBilingual.Endpoint != tc.wantEndpoint {
				t.Fatalf("bilingual endpoint got %q, want %q", app.lunaBilingual.Endpoint, tc.wantEndpoint)
			}
			if tc.name == "luna bilingual disabled via off" || tc.name == "custom non-standard luna url requires explicit bilingual url" {
				if app.lunaBilingual.Endpoint != "" {
					t.Fatalf("expected empty bilingual endpoint, got %q", app.lunaBilingual.Endpoint)
				}
			}
			rec := httptest.NewRecorder()
			app.ServeHTTP(rec, httptest.NewRequest(http.MethodGet, "/api/config", nil))
			if rec.Code != 200 {
				t.Fatalf("status %d", rec.Code)
			}
			var body struct {
				ConversationAuto struct {
					Version            int      `json:"version"`
					Enabled            bool     `json:"enabled"`
					SupportedProviders []string `json:"supportedProviders"`
					SupportedLanguages []string `json:"supportedLanguages"`
				} `json:"conversationAuto"`
			}
			if err := json.Unmarshal(rec.Body.Bytes(), &body); err != nil {
				t.Fatalf("unmarshal: %v", err)
			}
			if body.ConversationAuto.Enabled != tc.want || body.ConversationAuto.Version != 1 {
				t.Fatalf("got %+v, want enabled=%v", body.ConversationAuto, tc.want)
			}
		})
	}
}

func TestBilingualDemoSessionAndAudioPersistence(t *testing.T) {
	dir := t.TempDir()
	app, err := New(Config{DataDir: dir, Password: "test-password-1234", Demo: true})
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	srv := httptest.NewServer(app)
	defer srv.Close()

	sid, ticket := loginAndPreflight(t, srv, "demo")
	wsURL := "ws" + strings.TrimPrefix(srv.URL, "http") + "/ws/translate?ticket=" + ticket
	ws, _, err := websocket.DefaultDialer.Dial(wsURL, nil)
	if err != nil {
		t.Fatalf("dial: %v", err)
	}
	defer ws.Close()

	if err := ws.WriteJSON(map[string]any{
		"type":            "start",
		"sessionId":       sid,
		"ticket":          ticket,
		"provider":        "demo",
		"sourceLanguage":  "auto",
		"targetLanguages": []string{"en", "zh"},
		"conversation": map[string]any{
			"version":            1,
			"top":                "en",
			"bottom":             "zh",
			"turnMode":           "auto",
			"primarySide":        "bottom",
			"speakerphonePolicy": "turn_end_play",
		},
	}); err != nil {
		t.Fatalf("send start: %v", err)
	}

	if err := ws.WriteMessage(websocket.BinaryMessage, make([]byte, 16000)); err != nil {
		t.Fatalf("send audio 1: %v", err)
	}
	if err := ws.WriteMessage(websocket.BinaryMessage, make([]byte, 16000)); err != nil {
		t.Fatalf("send audio 2: %v", err)
	}
	if err := ws.WriteJSON(map[string]string{"type": "stop"}); err != nil {
		t.Fatalf("send stop: %v", err)
	}

	_ = ws.SetReadDeadline(time.Now().Add(5 * time.Second))
	var sawConvStarted, sawZHVerdict, sawENVerdict, sawENTrans, sawZHTrans, sawENFinished, sawZHFinished bool
	for !(sawENFinished && sawZHFinished) {
		var ev map[string]any
		if err := ws.ReadJSON(&ev); err != nil {
			t.Fatalf("read event: %v", err)
		}
		switch ev["type"] {
		case "session_started":
			if conv, ok := ev["conversation"].(map[string]any); ok && conv["turnMode"] == "auto" {
				sawConvStarted = true
			}
		case "utterance_side":
			if ev["sourceLanguage"] == "zh" && ev["side"] == "bottom" {
				sawZHVerdict = true
			}
			if ev["sourceLanguage"] == "en" && ev["side"] == "top" {
				sawENVerdict = true
			}
		case "translation_done":
			if ev["targetLanguage"] == "en" {
				sawENTrans = true
			}
			if ev["targetLanguage"] == "zh" {
				sawZHTrans = true
			}
		case "state":
			if ev["state"] == "finished" && ev["targetLanguage"] == "en" {
				sawENFinished = true
			}
			if ev["state"] == "finished" && ev["targetLanguage"] == "zh" {
				sawZHFinished = true
			}
		}
	}
	if !sawConvStarted || !sawZHVerdict || !sawENVerdict || !sawENTrans || !sawZHTrans {
		t.Fatalf("missing events: started=%v zhV=%v enV=%v enT=%v zhT=%v", sawConvStarted, sawZHVerdict, sawENVerdict, sawENTrans, sawZHTrans)
	}
	for _, kind := range []string{"output-en.wav", "output-zh.wav"} {
		path := filepath.Join(dir, "audio", sid, kind)
		if st, err := os.Stat(path); err != nil || st.Size() <= 44 {
			t.Fatalf("expected persisted %s: err=%v", path, err)
		}
	}
}

func TestBilingualLunaTurnControlAndStaleRevision(t *testing.T) {
	upgrader := websocket.Upgrader{}
	mockUpstream := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		ws, err := upgrader.Upgrade(w, r, nil)
		if err != nil {
			return
		}
		defer ws.Close()
		_ = ws.WriteJSON(map[string]any{"type": "session_opened", "session_id": "up-1"})
		var start map[string]any
		if err := ws.ReadJSON(&start); err != nil {
			return
		}
		_ = ws.WriteJSON(map[string]any{"type": "started", "mod": "fast", "enable_asr": true, "enable_tts": true, "enable_vad": true})
		for {
			kind, data, err := ws.ReadMessage()
			if err != nil {
				return
			}
			if kind == websocket.TextMessage && strings.Contains(string(data), "finish") {
				_ = ws.WriteJSON(map[string]any{"type": "completed", "input_audio_ms": 100})
				return
			}
		}
	}))
	defer mockUpstream.Close()

	app, err := New(Config{
		DataDir:          t.TempDir(),
		Password:         "test-password-1234",
		LunaKey:          "test-luna-key",
		LunaURL:          "ws" + strings.TrimPrefix(mockUpstream.URL, "http"),
		LunaBilingualURL: "ws" + strings.TrimPrefix(mockUpstream.URL, "http"),
		LunaBilingualMod: "fast",
	})
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	srv := httptest.NewServer(app)
	defer srv.Close()

	sid, ticket := loginAndPreflight(t, srv, "luna")
	wsURL := "ws" + strings.TrimPrefix(srv.URL, "http") + "/ws/translate?ticket=" + ticket
	ws, _, err := websocket.DefaultDialer.Dial(wsURL, nil)
	if err != nil {
		t.Fatalf("dial: %v", err)
	}
	defer ws.Close()

	_ = ws.WriteJSON(map[string]any{
		"type":            "start",
		"sessionId":       sid,
		"ticket":          ticket,
		"provider":        "luna",
		"sourceLanguage":  "auto",
		"targetLanguages": []string{"en", "zh"},
		"conversation":    map[string]any{"version": 1, "top": "en", "bottom": "zh", "turnMode": "auto"},
	})

	_ = ws.SetReadDeadline(time.Now().Add(5 * time.Second))
	readUntil := func(match func(map[string]any) bool) map[string]any {
		for {
			var ev map[string]any
			if err := ws.ReadJSON(&ev); err != nil {
				t.Fatalf("readUntil: %v", err)
			}
			if match(ev) {
				return ev
			}
		}
	}

	readUntil(func(ev map[string]any) bool { return ev["type"] == "session_started" })
	readUntil(func(ev map[string]any) bool { return ev["type"] == "state" && ev["state"] == "ready" })

	// Lock top side (revision 1 -> 2).
	_ = ws.WriteJSON(map[string]any{"type": "set_conversation_turn", "mode": "manual", "side": "top", "revision": 1, "requestId": "r1"})
	ack1 := readUntil(func(ev map[string]any) bool { return ev["type"] == "conversation_turn_state" && ev["requestId"] == "r1" })
	conv1 := ack1["conversation"].(map[string]any)
	if conv1["turnMode"] != "manual" || conv1["lockedSide"] != "top" || conv1["revision"].(float64) != 2 {
		t.Fatalf("unexpected ack1: %+v", ack1)
	}

	// Send stale revision 1.
	_ = ws.WriteJSON(map[string]any{"type": "set_conversation_turn", "mode": "auto", "revision": 1, "requestId": "r2"})
	ack2 := readUntil(func(ev map[string]any) bool { return ev["type"] == "conversation_turn_state" && ev["requestId"] == "r2" })
	if ack2["code"] != "stale_revision" {
		t.Fatalf("expected stale_revision, got %+v", ack2)
	}

	// Resume auto (revision 2 -> 3).
	_ = ws.WriteJSON(map[string]any{"type": "set_conversation_turn", "mode": "auto", "revision": 2, "requestId": "r3"})
	ack3 := readUntil(func(ev map[string]any) bool { return ev["type"] == "conversation_turn_state" && ev["requestId"] == "r3" })
	conv3 := ack3["conversation"].(map[string]any)
	if conv3["turnMode"] != "auto" || conv3["lockedSide"] != nil || conv3["revision"].(float64) != 3 {
		t.Fatalf("unexpected ack3: %+v", ack3)
	}

	_ = ws.WriteJSON(map[string]string{"type": "stop"})
	var enDone, zhDone bool
	readUntil(func(ev map[string]any) bool {
		if ev["type"] == "state" && ev["state"] == "finished" {
			if ev["targetLanguage"] == "en" {
				enDone = true
			}
			if ev["targetLanguage"] == "zh" {
				zhDone = true
			}
		}
		return enDone && zhDone
	})
}
