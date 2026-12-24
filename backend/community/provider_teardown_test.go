package community

import (
	"context"
	"net"
	"net/http"
	"net/http/httptest"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	"github.com/gorilla/websocket"

	"simultrans/core"
	"simultrans/providers/aliyun"
	"simultrans/providers/gemini"
	"simultrans/providers/lunapublic"
	"simultrans/providers/openai"
	"simultrans/providers/qwenasr"
)

// slowReadConn makes a pending Read return a little after the connection was closed, so
// a Run that does not wait for its reader is caught every time.
type slowReadConn struct {
	net.Conn
	reading *atomic.Int32
}

func (c slowReadConn) Read(p []byte) (int, error) {
	c.reading.Add(1)
	defer c.reading.Add(-1)
	n, err := c.Conn.Read(p)
	if err != nil {
		time.Sleep(100 * time.Millisecond)
	}
	return n, err
}

// The caller may close `events` as soon as Run returns. A reader that is still running
// then panics with "send on closed channel".
func TestProvidersStopReadingBeforeRunReturns(t *testing.T) {
	upgrader := websocket.Upgrader{}
	greeted := make(chan struct{}, 1)
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		ws, err := upgrader.Upgrade(w, r, nil)
		if err != nil {
			return
		}
		defer ws.Close()
		for {
			if _, _, err := ws.ReadMessage(); err != nil {
				return
			}
			greeted <- struct{}{}
		}
	}))
	defer server.Close()
	endpoint := "ws" + strings.TrimPrefix(server.URL, "http")

	for name, provider := range map[string]func(*websocket.Dialer) core.Provider{
		"aliyun": func(d *websocket.Dialer) core.Provider {
			return aliyun.Adapter{APIKey: "test", Endpoint: endpoint, Dialer: d}
		},
		"gemini": func(d *websocket.Dialer) core.Provider {
			return gemini.Adapter{APIKey: "test", Endpoint: endpoint, Dialer: d}
		},
		"luna": func(d *websocket.Dialer) core.Provider {
			return lunapublic.Adapter{APIKey: "test", Endpoint: endpoint, Dialer: d}
		},
		"openai": func(d *websocket.Dialer) core.Provider {
			return openai.Adapter{APIKey: "test", Endpoint: endpoint, Dialer: d}
		},
		"qwen-asr": func(d *websocket.Dialer) core.Provider {
			return qwenasr.Adapter{APIKey: "test", Endpoint: endpoint, Dialer: d}
		},
	} {
		t.Run(name, func(t *testing.T) {
			var reading atomic.Int32
			dialer := &websocket.Dialer{NetDialContext: func(ctx context.Context, network, addr string) (net.Conn, error) {
				conn, err := (&net.Dialer{}).DialContext(ctx, network, addr)
				return slowReadConn{conn, &reading}, err
			}}
			ctx, cancel := context.WithCancel(context.Background())
			defer cancel()
			events := make(chan core.Event, 8)
			done := make(chan error, 1)
			go func() {
				done <- provider(dialer).Run(ctx, core.SessionConfig{TargetLanguage: "en"}, make(chan []byte), events)
			}()

			// The handshake reads too, but it is over once the first message arrives.
			select {
			case <-greeted:
			case err := <-done:
				t.Fatalf("Run returned before the session started: %v", err)
			}
			for reading.Load() == 0 {
				time.Sleep(time.Millisecond)
			}
			cancel()
			<-done
			if reading.Load() != 0 {
				t.Fatal("Run returned while its reader was still running")
			}
		})
	}
}
