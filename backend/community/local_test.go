package community

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"

	"github.com/gorilla/websocket"
	"simultrans/core"
)

func TestLocalDeployment(t *testing.T) {
	local := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { http.Error(w, "private detail", 503) }))
	defer local.Close()
	t.Setenv("LOCAL_STT_URL", local.URL)
	t.Setenv("LOCAL_STT_MODEL", "sensevoice")
	t.Setenv("LOCAL_LLM_URL", local.URL)
	t.Setenv("LOCAL_LLM_MODEL", "translate")
	t.Setenv("LOCAL_TTS_URL", "")
	t.Setenv("OPENAI_API_KEY", "old-value")
	t.Setenv("DASHSCOPE_API_KEY", "old-value")
	t.Setenv("ENABLE_BAILIAN_TRANSLATE", "true")
	t.Setenv("DEMO_MODE", "false")
	t.Setenv("DATA_DIR", t.TempDir())
	a, err := New(FromEnv())
	if err != nil {
		t.Fatal(err)
	}
	if a.cfg.AliyunKey != "" || a.asr.Ready() || len(a.providers) != 1 {
		t.Fatal("unexpected cloud routing")
	}
	token := a.issueToken()
	_, config := request(t, a, "GET", "/api/config", token, nil)
	b, _ := json.Marshal(config)
	if config["defaultProvider"] != "local" || strings.Contains(string(b), local.URL) || !strings.Contains(string(b), "\"audioTargetLanguages\":[]") {
		t.Fatal("expected local captions only", config)
	}
	srv := httptest.NewServer(a)
	defer srv.Close()
	for _, targets := range [][]string{{"en", "fr"}, {"en"}} {
		_, ticket := request(t, a, "POST", "/api/consumer/ws/session", token, map[string]string{"provider": "local"})
		ws, _, err := websocket.DefaultDialer.Dial("ws"+strings.TrimPrefix(srv.URL, "http")+"/ws/translate", nil)
		if err != nil {
			t.Fatal(err)
		}
		defer ws.Close()
		ws.SetReadDeadline(time.Now().Add(4 * time.Second))
		if err := ws.WriteJSON(map[string]any{"type": "start", "sessionId": ticket["sessionId"], "ticket": ticket["ticket"], "provider": "local", "sourceLanguage": "zh", "targetLanguages": targets}); err != nil {
			t.Fatal(err)
		}
		var evt core.Event
		if err := ws.ReadJSON(&evt); err != nil {
			t.Fatal(err)
		}
		if len(targets) > 1 {
			if evt.Type != "error" {
				t.Fatal("expected single target limit")
			}
			continue
		}
		if evt.Type != "session_started" {
			t.Fatalf("unexpected session event %v", evt)
		}
		ws.WriteMessage(websocket.BinaryMessage, []byte{0, 24, 0, 34})
		ws.WriteJSON(map[string]string{"type": "stop"})
		for evt.Type != "error" {
			if err := ws.ReadJSON(&evt); err != nil {
				t.Fatal(err)
			}
		}
		if evt.Code != "local_endpoint_error" || !strings.Contains(evt.Error, "LOCAL_STT_URL") || strings.Contains(evt.Error, "private detail") {
			t.Fatalf("unexpected error %v", evt)
		}
	}
	t.Setenv("LOCAL_LLM_URL", "")
	if _, err := New(FromEnv()); err == nil {
		t.Fatal("incomplete local stack defaulted to cloud")
	}
}
