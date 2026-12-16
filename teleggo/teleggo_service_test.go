package main

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"net/url"
	"os"
	"path/filepath"
	"reflect"
	"runtime"
	"strings"
	"testing"
	"time"
)

func TestPlatformName(t *testing.T) {
	want := map[string]string{
		"windows": "Windows",
		"darwin":  "macOS",
		"ios":     "iOS",
		"android": "Android",
	}[runtime.GOOS]
	if want == "" {
		want = runtime.GOOS
	}
	if got := platformName(); got != want {
		t.Fatalf("platformName() = %q, want %q", got, want)
	}
}

func TestResolveWritableDir(t *testing.T) {
	base := t.TempDir()
	got := resolveWritableDir(base, "tdlib_data")
	want := filepath.Join(base, "tdlib_data")
	if got != want {
		t.Fatalf("resolveWritableDir() = %q, want %q", got, want)
	}
	if info, err := os.Stat(got); err != nil || !info.IsDir() {
		t.Fatalf("directory %q was not created: %v", got, err)
	}

	absolute := filepath.Join(t.TempDir(), "absolute")
	if got := resolveWritableDir(base, absolute); got != absolute {
		t.Fatalf("absolute path = %q, want %q", got, absolute)
	}
}

func TestApplyPaths(t *testing.T) {
	dir := t.TempDir()
	cfgPath := filepath.Join(dir, "tdlib.config.json")
	if err := os.WriteFile(cfgPath, []byte(`{"api_id":1,"api_hash":"x"}`), 0600); err != nil {
		t.Fatal(err)
	}
	s := &TeleggoService{}
	cfg := s.applyPaths(TDLibConfig{}, cfgPath)
	if cfg.DatabaseDirectory != filepath.Join(dir, "tdlib_data") {
		t.Errorf("database dir = %q", cfg.DatabaseDirectory)
	}
	if cfg.FilesDirectory != filepath.Join(dir, "tdlib_files") {
		t.Errorf("files dir = %q", cfg.FilesDirectory)
	}
	if s.configPath != cfgPath || s.filesDir != cfg.FilesDirectory {
		t.Error("service paths were not updated")
	}
}

func TestProxySettingsRoundTrip(t *testing.T) {
	t.Setenv("APPDATA", t.TempDir())
	t.Setenv("XDG_CONFIG_HOME", t.TempDir())
	s := &TeleggoService{}
	loaded, err := s.LoadProxySettings()
	if err != nil || loaded != (ProxySettings{}) {
		t.Fatalf("missing settings = %#v, %v", loaded, err)
	}
	settings := ProxySettings{Type: "socks5", Server: "127.0.0.1", Port: 1080, Password: "secret"}
	if err := s.SaveProxySettings(settings); err != nil {
		t.Fatal(err)
	}
	loaded, err = s.LoadProxySettings()
	if err != nil {
		t.Fatal(err)
	}
	if loaded != settings {
		t.Fatalf("loaded = %#v, want %#v", loaded, settings)
	}
}

func TestCleanupTempFiles(t *testing.T) {
	dir := t.TempDir()
	old := filepath.Join(dir, "upload_1.png")
	fresh := filepath.Join(dir, "clip_2.png")
	keep := filepath.Join(dir, "photo.jpg")
	for _, p := range []string{old, fresh, keep} {
		if err := os.WriteFile(p, []byte("x"), 0600); err != nil {
			t.Fatal(err)
		}
	}
	oldTime := time.Now().Add(-25 * time.Hour)
	if err := os.Chtimes(old, oldTime, oldTime); err != nil {
		t.Fatal(err)
	}

	s := &TeleggoService{filesDir: dir}
	s.CleanupTempFiles()
	if _, err := os.Stat(old); !os.IsNotExist(err) {
		t.Errorf("old upload file was not removed: %v", err)
	}
	for _, p := range []string{fresh, keep} {
		if _, err := os.Stat(p); err != nil {
			t.Errorf("file %s should be kept: %v", p, err)
		}
	}
}

func TestPhotoMessageContent(t *testing.T) {
	path := filepath.Join("C:", "tmp", "shot.png")
	content := photoMessageContent(path, "caption")
	if content["@type"] != "inputMessagePhoto" {
		t.Fatalf("content type = %v", content["@type"])
	}
	photo, ok := content["photo"].(map[string]any)
	if !ok || photo["@type"] != "inputPhoto" {
		t.Fatalf("photo must be inputPhoto: %#v", content["photo"])
	}
	file, ok := photo["photo"].(map[string]any)
	if !ok || file["@type"] != "inputFileLocal" || file["path"] != path {
		t.Fatalf("photo.photo must be inputFileLocal with the path: %#v", photo["photo"])
	}
	caption, ok := content["caption"].(map[string]any)
	if !ok || caption["text"] != "caption" {
		t.Fatalf("unexpected caption: %#v", content["caption"])
	}

	empty := photoMessageContent(path, "")
	if _, exists := empty["caption"]; exists {
		t.Error("empty caption should be omitted")
	}
}

func TestClipboardPaths(t *testing.T) {
	existing := filepath.Join(t.TempDir(), "shot.png")
	missing := filepath.Join(t.TempDir(), "gone.png")
	out := existing + "\r\n" + existing + "\n" + missing + "\n\n"

	got := clipboardPaths(out, func(path string) (os.FileInfo, error) {
		if path == existing {
			return nil, nil
		}
		return nil, os.ErrNotExist
	})
	if want := []string{existing}; !reflect.DeepEqual(got, want) {
		t.Fatalf("clipboardPaths() = %v, want %v", got, want)
	}
}

func TestConfigCandidatesHonorEnvironmentOverride(t *testing.T) {
	dir := t.TempDir()
	custom := filepath.Join(dir, "custom.json")
	t.Setenv("TELEGGO_CONFIG", custom)

	s := &TeleggoService{}
	candidates := s.configCandidates()
	if len(candidates) == 0 || candidates[0] != custom {
		t.Fatalf("first candidate = %v, want %s", candidates, custom)
	}
	seen := make(map[string]bool)
	for _, p := range candidates {
		if seen[p] {
			t.Fatalf("duplicate candidate: %s", p)
		}
		seen[p] = true
	}
}

func TestServeLocalMedia(t *testing.T) {
	filesDir := t.TempDir()
	dbDir := t.TempDir()
	photoDir := filepath.Join(filesDir, "photos")
	avatarDir := filepath.Join(dbDir, "profile_photos")
	for _, dir := range []string{photoDir, avatarDir} {
		if err := os.MkdirAll(dir, 0755); err != nil {
			t.Fatal(err)
		}
	}
	photo := filepath.Join(photoDir, "тест.jpg")
	avatar := filepath.Join(avatarDir, "аватар.jpg")
	secret := filepath.Join(dbDir, "db.sqlite")
	for path, data := range map[string]string{
		photo:  "fake photo",
		avatar: "fake avatar",
		secret: "not media",
	} {
		if err := os.WriteFile(path, []byte(data), 0644); err != nil {
			t.Fatal(err)
		}
	}
	s := &TeleggoService{filesDir: filesDir, databaseDir: dbDir}

	cases := []struct {
		name string
		path string
		code int
		body string
	}{
		{"message photo", photo, http.StatusOK, "fake photo"},
		{"profile photo in database dir", avatar, http.StatusOK, "fake avatar"},
		{"database file itself", secret, http.StatusNotFound, ""},
		{"outside both dirs", filepath.Join(os.TempDir(), "outside.jpg"), http.StatusNotFound, ""},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			req := httptest.NewRequest(http.MethodGet, "/tdmedia/?path="+url.QueryEscape(tc.path), nil)
			rr := httptest.NewRecorder()
			s.serveLocalMedia(rr, req)
			if rr.Code != tc.code {
				t.Fatalf("status = %d, want %d; body = %q", rr.Code, tc.code, rr.Body.String())
			}
			if tc.body != "" && rr.Body.String() != tc.body {
				t.Fatalf("body = %q, want %q", rr.Body.String(), tc.body)
			}
		})
	}
}

func TestSplitUpdateBatches(t *testing.T) {
	if got := splitUpdateBatches(nil); len(got) != 0 {
		t.Fatalf("empty input produced %d batches", len(got))
	}

	// Small buffer stays in one valid JSON array.
	small := []string{`{"a":1}`, `{"b":2}`}
	got := splitUpdateBatches(small)
	if len(got) != 1 || got[0] != `[{"a":1},{"b":2}]` {
		t.Fatalf("small batches = %v", got)
	}

	// Item-count cap splits into chunks of at most updateBatchMaxItems.
	many := make([]string, updateBatchMaxItems*2+5)
	for i := range many {
		many[i] = `{"n":1}`
	}
	got = splitUpdateBatches(many)
	if len(got) != 3 {
		t.Fatalf("got %d batches, want 3", len(got))
	}
	total := 0
	for _, batch := range got {
		var parsed []map[string]any
		if err := json.Unmarshal([]byte(batch), &parsed); err != nil {
			t.Fatalf("batch is not valid JSON: %v", err)
		}
		total += len(parsed)
	}
	if total != len(many) {
		t.Fatalf("total items = %d, want %d", total, len(many))
	}

	// Byte-size cap splits before the limit is exceeded.
	big := []string{
		`{"pad":"` + strings.Repeat("x", updateBatchMaxBytes/2) + `"}`,
		`{"pad":"` + strings.Repeat("y", updateBatchMaxBytes/2) + `"}`,
	}
	got = splitUpdateBatches(big)
	if len(got) != 2 {
		t.Fatalf("byte cap produced %d batches, want 2", len(got))
	}
}
