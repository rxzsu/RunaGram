package tdlib

/*
// The "current" directory is populated by scripts/fetch-tdlib.sh (or Taskfile
// task fetch:tdlib) and points at the prebuilt TDLib version selected for the
// project. Keeping the path version-independent avoids editing this file on
// every TDLib bump.
#cgo CFLAGS: -I${SRCDIR}/../../third_party/tdlib/current/include
#cgo LDFLAGS: -L${SRCDIR}/../../third_party/tdlib/current/lib -ltdjson
#include <stdlib.h>
#include "td/telegram/td_json_client.h"
*/
import "C"
import (
	"encoding/json"
	"strings"
	"sync"
	"time"
	"unsafe"
)

// Client wraps a TDLib JSON client instance.
type Client struct {
	id   int
	stop chan struct{}
	once sync.Once
}

// NewClient creates a new TDLib client ID.
func NewClient() *Client {
	return &Client{
		id:   int(C.td_create_client_id()),
		stop: make(chan struct{}),
	}
}

// Send sends a JSON request asynchronously to TDLib.
func (c *Client) Send(payload any) error {
	data, err := json.Marshal(payload)
	if err != nil {
		return err
	}
	cStr := C.CString(string(data))
	defer C.free(unsafe.Pointer(cStr))
	C.td_send(C.int(c.id), cStr)
	return nil
}

// SendRaw sends a raw JSON string to TDLib.
func (c *Client) SendRaw(rawJSON string) {
	cStr := C.CString(rawJSON)
	defer C.free(unsafe.Pointer(cStr))
	C.td_send(C.int(c.id), cStr)
}

// Execute runs a synchronous TDLib request (e.g. setLogVerbosityLevel).
func Execute(payload any) (string, error) {
	data, err := json.Marshal(payload)
	if err != nil {
		return "", err
	}
	cStr := C.CString(string(data))
	defer C.free(unsafe.Pointer(cStr))
	res := C.td_execute(cStr)
	if res == nil {
		return "", nil
	}
	return C.GoString(res), nil
}

// ReceiveLoop polls td_receive and forwards raw JSON updates to handler.
func (c *Client) ReceiveLoop(handler func(rawJSON string)) {
	for {
		select {
		case <-c.stop:
			return
		default:
			res := C.td_receive(C.double(1.0))
			if res != nil {
				handler(C.GoString(res))
			}
		}
	}
}

// ReceiveLoopBatched polls td_receive and delivers updates as JSON arrays.
// TDLib emits hundreds of updates within milliseconds on startup; forwarding
// each one as a separate Wails event floods the IPC bridge. Batching keeps the
// original order and cuts the number of events by an order of magnitude.
func (c *Client) ReceiveLoopBatched(flush func(batchJSON string), window time.Duration) {
	var parts []string
	var deadline time.Time
	emit := func() {
		if len(parts) == 0 {
			return
		}
		batch := "[" + strings.Join(parts, ",") + "]"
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
		res := C.td_receive(C.double(0.005))
		if res != nil {
			if len(parts) == 0 {
				deadline = time.Now().Add(window)
			}
			parts = append(parts, C.GoString(res))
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
