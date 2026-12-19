package tdlib

import (
	"encoding/json"
	"path/filepath"
	"strings"
	"sync"
	"time"

	"github.com/ebitengine/purego"
	"golang.org/x/sys/windows"
)

var (
	dllDir   string
	loadOnce sync.Once
	loadErr  error

	tdCreateClientID func() int32
	tdSend           func(clientID int32, request string)
	tdExecute        func(request string) *byte
	tdReceive        func(timeout float64) *byte
)

// SetDLLDir sets the directory containing libtdjson.dll and its runtime DLLs.
func SetDLLDir(dir string) {
	dllDir = dir
}

func ensureLoaded() {
	loadOnce.Do(func() {
		path := "libtdjson.dll"
		if dllDir != "" {
			_ = windows.SetDllDirectory(dllDir)
			path = filepath.Join(dllDir, "libtdjson.dll")
		}
		h, err := windows.LoadLibrary(path)
		if err != nil {
			loadErr = err
			return
		}
		lib := uintptr(h)
		purego.RegisterLibFunc(&tdCreateClientID, lib, "td_create_client_id")
		purego.RegisterLibFunc(&tdSend, lib, "td_send")
		purego.RegisterLibFunc(&tdExecute, lib, "td_execute")
		purego.RegisterLibFunc(&tdReceive, lib, "td_receive")
	})
	if loadErr != nil {
		panic("tdlib: failed to load libtdjson.dll: " + loadErr.Error())
	}
}

func goStringFromPtr(p *byte) string {
	if p == nil {
		return ""
	}
	return windows.BytePtrToString(p)
}

// Client wraps a TDLib JSON client instance.
type Client struct {
	id   int
	stop chan struct{}
	once sync.Once
}

// NewClient creates a new TDLib client ID.
func NewClient() *Client {
	ensureLoaded()
	return &Client{
		id:   int(tdCreateClientID()),
		stop: make(chan struct{}),
	}
}

// Send sends a JSON request asynchronously to TDLib.
func (c *Client) Send(payload any) error {
	ensureLoaded()
	data, err := json.Marshal(payload)
	if err != nil {
		return err
	}
	tdSend(int32(c.id), string(data))
	return nil
}

// SendRaw sends a raw JSON string to TDLib.
func (c *Client) SendRaw(rawJSON string) {
	ensureLoaded()
	tdSend(int32(c.id), rawJSON)
}

// Execute runs a synchronous TDLib request (e.g. setLogVerbosityLevel).
func Execute(payload any) (string, error) {
	ensureLoaded()
	data, err := json.Marshal(payload)
	if err != nil {
		return "", err
	}
	res := tdExecute(string(data))
	if res == nil {
		return "", nil
	}
	return goStringFromPtr(res), nil
}

// ReceiveLoop polls td_receive and forwards raw JSON updates to handler.
func (c *Client) ReceiveLoop(handler func(rawJSON string)) {
	ensureLoaded()
	for {
		select {
		case <-c.stop:
			return
		default:
			res := tdReceive(1.0)
			if res != nil {
				handler(goStringFromPtr(res))
			}
		}
	}
}

// ReceiveLoopBatched polls td_receive and delivers updates as JSON arrays.
// TDLib emits hundreds of updates within milliseconds on startup; forwarding
// each one as a separate Wails event floods the IPC bridge. Batching keeps the
// original order and cuts the number of events by an order of magnitude.
func (c *Client) ReceiveLoopBatched(flush func(batchJSON string), window time.Duration) {
	ensureLoaded()
	var parts []string
	var deadline time.Time
	emit := func() {
		if len(parts) == 0 {
			return
		}
		batch := "[" + strings.Join(parts, ",") + "]"
		// Drop references so the (potentially large) update strings can be
		// collected while the backing array is reused.
		for i := range parts {
			parts[i] = ""
		}
		parts = parts[:0]
		flush(batch)
	}
	for {
		select {
		case <-c.stop:
			emit()
			return
		default:
		}
		res := tdReceive(0.005)
		if res != nil {
			if len(parts) == 0 {
				deadline = time.Now().Add(window)
			}
			parts = append(parts, goStringFromPtr(res))
			if len(parts) >= 96 {
				emit()
			}
			continue
		}
		if len(parts) > 0 && (len(parts) == 1 || !time.Now().Before(deadline)) {
			// A lone update (e.g. a response to getChatHistory or a file
			// download completion) is delivered right after the first empty
			// poll instead of waiting out the whole batching window.
			emit()
		}
	}
}

// Close stops the receive loop.
func (c *Client) Close() {
	c.once.Do(func() {
		close(c.stop)
	})
}
