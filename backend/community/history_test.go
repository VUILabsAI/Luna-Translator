package community

import (
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestHistoryAcceptsLongConversations(t *testing.T) {
	app := testApp(t, t.TempDir())
	_, login := request(t, app, "POST", "/api/community/login", "", map[string]string{"password": "a-long-deployment-test-password"})
	token, _ := login["accessToken"].(string)
	if token == "" {
		t.Fatal("no access token")
	}
	save := func(sessionID string) (int, map[string]any) {
		return request(t, app, "POST", "/api/consumer/history", token, map[string]any{
			"sessionId": sessionID, "provider": "demo", "sourceText": "hello", "completionReason": "client_stopped",
		})
	}

	// 158 turns is the first count that did not fit into the former 8,192 bytes.
	turns := make([]string, 158)
	for i := range turns {
		turns[i] = "cs-" + randomID()
	}
	conversation := strings.Join(turns, ":")
	status, record := save(conversation)
	if status != http.StatusCreated {
		t.Fatalf("saving %d turns (%d bytes) returned %d: %v", len(turns), len(conversation), status, record)
	}
	id, _ := record["id"].(string)
	if status, again := save(conversation); status != http.StatusCreated || again["id"] != id {
		t.Fatalf("saving again returned %d and record %v, want %s", status, again["id"], id)
	}

	// Deleting the conversation still finds the recording of its last turn.
	recording := filepath.Join(app.cfg.DataDir, "audio", turns[len(turns)-1])
	if err := os.MkdirAll(recording, 0700); err != nil {
		t.Fatal(err)
	}
	if status, _ := request(t, app, "DELETE", "/api/consumer/history/"+id, token, nil); status != http.StatusOK {
		t.Fatalf("deleting returned %d", status)
	}
	if _, err := os.Stat(recording); !os.IsNotExist(err) {
		t.Errorf("recording of the last turn is still there: %v", err)
	}

	if status, _ := save(strings.Repeat("x", maxHistorySessionID+1)); status != http.StatusBadRequest {
		t.Errorf("an oversized session ID returned %d", status)
	}
	if status, _ := save(""); status != http.StatusBadRequest {
		t.Errorf("an empty session ID returned %d", status)
	}
}
