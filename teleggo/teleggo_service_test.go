package main

import (
	"encoding/base64"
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

func TestSplitUpdateBatchesKeepsOrderAndOversizedItem(t *testing.T) {
	items := []string{`{"n":1}`, `{"n":2}`, `{"n":3}`, `{"n":4}`}
	got := splitUpdateBatches(items)
	if len(got) != 1 || got[0] != `[{"n":1},{"n":2},{"n":3},{"n":4}]` {
		t.Fatalf("small input order changed: %v", got)
	}

	// An item larger than the byte cap must still be emitted on its own.
	huge := `{"pad":"` + strings.Repeat("x", updateBatchMaxBytes+10) + `"}`
	got = splitUpdateBatches([]string{`{"a":1}`, huge, `{"b":2}`})
	if len(got) != 3 {
		t.Fatalf("oversized item produced %d batches, want 3", len(got))
	}
	if got[0] != `[{"a":1}]` || got[1] != "["+huge+"]" || got[2] != `[{"b":2}]` {
		t.Fatalf("unexpected batches around oversized item")
	}
}

func TestIsAllowedMediaPath(t *testing.T) {
	filesDir := filepath.Join(t.TempDir(), "tdlib_files")
	dbDir := filepath.Join(t.TempDir(), "tdlib_data")
	s := &TeleggoService{filesDir: filesDir, databaseDir: dbDir}

	allowed := []string{
		filepath.Join(filesDir, "photo.jpg"),
		filepath.Join(filesDir, "photos", "nested", "photo.jpg"),
		filepath.Join(dbDir, "profile_photos", "avatar.jpg"),
		filepath.Join(dbDir, "thumbnails", "t.jpg"),
	}
	for _, target := range allowed {
		if !s.isAllowedMediaPath(target) {
			t.Errorf("expected %q to be allowed", target)
		}
	}

	denied := []string{
		filepath.Join(dbDir, "db.sqlite"),
		filepath.Join(dbDir, "key.bin"),
		filepath.Join(os.TempDir(), "outside.jpg"),
		// Sibling directory sharing the filesDir prefix must not pass.
		filesDir + "2" + string(filepath.Separator) + "photo.jpg",
	}
	for _, target := range denied {
		if s.isAllowedMediaPath(target) {
			t.Errorf("expected %q to be denied", target)
		}
	}

	// Windows-style mixed case must still resolve to the same root.
	if runtime.GOOS == "windows" {
		upper := strings.ToUpper(filepath.Join(filesDir, "photo.jpg"))
		if !s.isAllowedMediaPath(upper) {
			t.Errorf("expected case-insensitive path %q to be allowed", upper)
		}
	}

	// Without an explicit filesDir the default user data folder is used.
	t.Setenv("APPDATA", t.TempDir())
	t.Setenv("XDG_CONFIG_HOME", t.TempDir())
	fallback := &TeleggoService{}
	defaultTarget := filepath.Join(userDataRoot(), "tdlib_files", "photos", "a.jpg")
	if !fallback.isAllowedMediaPath(defaultTarget) {
		t.Errorf("expected default files dir path %q to be allowed", defaultTarget)
	}
}

func TestSaveTempFileBase64(t *testing.T) {
	filesDir := t.TempDir()
	s := &TeleggoService{filesDir: filesDir}
	payload := []byte("hello voice")
	encoded := base64.StdEncoding.EncodeToString(payload)

	path, err := s.SaveTempFileBase64("hello.txt", encoded)
	if err != nil {
		t.Fatalf("SaveTempFileBase64 failed: %v", err)
	}
	if !filepath.IsAbs(path) {
		t.Errorf("path %q is not absolute", path)
	}
	data, err := os.ReadFile(path)
	if err != nil || string(data) != string(payload) {
		t.Fatalf("saved content = %q, %v", data, err)
	}
	uploads := filepath.Join(filesDir, "uploads")
	if rel, err := filepath.Rel(uploads, path); err != nil || strings.HasPrefix(rel, "..") {
		t.Errorf("saved file %q is outside uploads dir %q", path, uploads)
	}

	// Directory traversal in the name is stripped to its base name.
	traversal, err := s.SaveTempFileBase64("../../evil.txt", encoded)
	if err != nil {
		t.Fatalf("traversal save failed: %v", err)
	}
	if filepath.Base(traversal) != "evil.txt" {
		t.Errorf("base name = %q, want evil.txt", filepath.Base(traversal))
	}
	if rel, err := filepath.Rel(uploads, traversal); err != nil || strings.HasPrefix(rel, "..") {
		t.Errorf("traversal file %q escaped uploads dir", traversal)
	}

	// A dot-only name falls back to upload.bin.
	dotName, err := s.SaveTempFileBase64(".", encoded)
	if err != nil {
		t.Fatalf("dot save failed: %v", err)
	}
	if filepath.Base(dotName) != "upload.bin" {
		t.Errorf("dot name base = %q, want upload.bin", filepath.Base(dotName))
	}

	// Invalid base64 must fail without writing anything.
	if _, err := s.SaveTempFileBase64("bad.bin", "%%%not-base64%%%"); err == nil {
		t.Error("expected invalid base64 to return an error")
	}

	// A non-WebM voice file is kept as-is when the remuxer rejects it.
	voicePath, err := s.SaveTempFileBase64("voice_123.webm", encoded)
	if err != nil {
		t.Fatalf("voice fallback save failed: %v", err)
	}
	if filepath.Ext(voicePath) != ".webm" {
		t.Errorf("invalid webm should keep its extension, got %q", voicePath)
	}
}

func TestServeLocalMediaHeadersAndMissingPath(t *testing.T) {
	filesDir := t.TempDir()
	target := filepath.Join(filesDir, "photo.jpg")
	if err := os.WriteFile(target, []byte("data"), 0644); err != nil {
		t.Fatal(err)
	}
	s := &TeleggoService{filesDir: filesDir}

	req := httptest.NewRequest(http.MethodGet, "/tdmedia/?path="+url.QueryEscape(target), nil)
	rr := httptest.NewRecorder()
	s.serveLocalMedia(rr, req)
	if rr.Code != http.StatusOK {
		t.Fatalf("status = %d, want 200", rr.Code)
	}
	if got := rr.Header().Get("Cache-Control"); got != "public, max-age=31536000, immutable" {
		t.Errorf("Cache-Control = %q", got)
	}
	if got := rr.Header().Get("Access-Control-Allow-Origin"); got != "*" {
		t.Errorf("CORS header = %q", got)
	}

	for _, rawURL := range []string{"/tdmedia/", "/tdmedia/?path=", "/tdmedia/?path=" + url.QueryEscape(filepath.Join(filesDir, "..", "secret.txt"))} {
		rr := httptest.NewRecorder()
		s.serveLocalMedia(rr, httptest.NewRequest(http.MethodGet, rawURL, nil))
		if rr.Code != http.StatusNotFound {
			t.Errorf("%s: status = %d, want 404", rawURL, rr.Code)
		}
	}
}

func TestLoadProxySettingsRejectsInvalidJSON(t *testing.T) {
	t.Setenv("APPDATA", t.TempDir())
	t.Setenv("XDG_CONFIG_HOME", t.TempDir())
	if err := os.MkdirAll(userDataRoot(), 0700); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(proxySettingsPath(), []byte("{not json"), 0600); err != nil {
		t.Fatal(err)
	}
	s := &TeleggoService{}
	if _, err := s.LoadProxySettings(); err == nil {
		t.Fatal("expected invalid proxy.json to return an error")
	}
}

func TestEnsureWritableRejectsFile(t *testing.T) {
	file := filepath.Join(t.TempDir(), "not-a-dir")
	if err := os.WriteFile(file, []byte("x"), 0600); err != nil {
		t.Fatal(err)
	}
	if err := ensureWritable(file); err == nil {
		t.Fatal("expected ensureWritable to fail when the path is a file")
	}
}

func TestLoadConfigAndCredentials(t *testing.T) {
	t.Chdir(t.TempDir())
	dir := t.TempDir()
	cfgPath := filepath.Join(dir, "tdlib.config.json")
	t.Setenv("TELEGGO_CONFIG", cfgPath)
	s := &TeleggoService{}

	if s.HasCredentials() {
		t.Fatal("missing config must not report credentials")
	}
	if _, _, err := s.loadConfig(); err == nil {
		t.Fatal("expected error when config is missing")
	}

	if err := os.WriteFile(cfgPath, []byte(`{"api_id": 123, "api_hash": "abc"}`), 0600); err != nil {
		t.Fatal(err)
	}
	cfg, path, err := s.loadConfig()
	if err != nil {
		t.Fatalf("loadConfig failed: %v", err)
	}
	if cfg.APIID != 123 || cfg.APIHash != "abc" || path != cfgPath {
		t.Fatalf("unexpected config: %#v from %s", cfg, path)
	}
	if !s.HasCredentials() {
		t.Fatal("valid config must report credentials")
	}

	// Zero api_id or empty hash is rejected by Start before touching TDLib.
	empty := filepath.Join(t.TempDir(), "empty.json")
	if err := os.WriteFile(empty, []byte(`{"api_id": 0, "api_hash": ""}`), 0600); err != nil {
		t.Fatal(err)
	}
	t.Setenv("TELEGGO_CONFIG", empty)
	if s.HasCredentials() {
		t.Fatal("empty api_id/api_hash must not report credentials")
	}
	if err := (&TeleggoService{}).Start(); err == nil || !strings.Contains(err.Error(), "api_id or api_hash is empty") {
		t.Fatalf("Start() error = %v", err)
	}

	// Invalid JSON is reported as a config error.
	if err := os.WriteFile(cfgPath, []byte(`{oops`), 0600); err != nil {
		t.Fatal(err)
	}
	t.Setenv("TELEGGO_CONFIG", cfgPath)
	if _, _, err := s.loadConfig(); err == nil || !strings.Contains(err.Error(), "invalid") {
		t.Fatalf("expected invalid config error, got %v", err)
	}
}

func TestLoadConfigSearchesCurrentDirectory(t *testing.T) {
	dir := t.TempDir()
	t.Chdir(dir)
	t.Setenv("TELEGGO_CONFIG", "")
	t.Setenv("APPDATA", t.TempDir())
	t.Setenv("XDG_CONFIG_HOME", t.TempDir())
	if err := os.WriteFile(filepath.Join(dir, "tdlib.config.json"), []byte(`{"api_id": 7, "api_hash": "h"}`), 0600); err != nil {
		t.Fatal(err)
	}
	cfg, _, err := (&TeleggoService{}).loadConfig()
	if err != nil {
		t.Fatalf("loadConfig from cwd failed: %v", err)
	}
	if cfg.APIID != 7 {
		t.Fatalf("api_id = %d, want 7", cfg.APIID)
	}
}

func TestNilClientGuards(t *testing.T) {
	s := &TeleggoService{}
	if err := s.DownloadFiles([]int64{1}, 10); err == nil {
		t.Error("DownloadFiles should fail without a client")
	}
	if err := s.SendRaw(`{"@type":"getMe"}`); err == nil {
		t.Error("SendRaw should fail without a client")
	}
	if err := s.SendPhoto(1, "a.png", "", 0); err == nil {
		t.Error("SendPhoto should fail without a client")
	}
	if err := s.AddProxy("127.0.0.1", 1080, "socks5", "", "", ""); err == nil {
		t.Error("AddProxy should fail without a client")
	}
	if err := s.SendTdlibParameters(); err == nil {
		t.Error("SendTdlibParameters should fail without a client")
	}
	// The synthetic subscribe request is handled locally and never needs a client.
	if err := s.SendRaw(`{"@type":"teleggoSubscribe"}`); err != nil {
		t.Errorf("teleggoSubscribe should succeed without a client: %v", err)
	}
	if !s.updateSubscribed {
		t.Error("teleggoSubscribe must mark updates as subscribed")
	}
}

func TestSubscribeUpdatesReplaysBufferedUpdates(t *testing.T) {
	s := &TeleggoService{}
	s.updateBuffer = []string{`{"@type":"updateX"}`, `{"@type":"updateY"}`}
	s.subscribeUpdates()
	if !s.updateSubscribed {
		t.Fatal("expected updateSubscribed to be true")
	}
	if s.updateBuffer != nil {
		t.Fatalf("buffer should be cleared after replay, got %v", s.updateBuffer)
	}
	// Calling it again is a no-op and keeps the subscription flag.
	s.subscribeUpdates()
	if !s.updateSubscribed {
		t.Fatal("subscription flag must stay set")
	}
}

func TestSaveFileAsRejectsEmptyInput(t *testing.T) {
	s := &TeleggoService{}
	if _, err := s.SaveFileAs("", "name.txt"); err == nil {
		t.Error("empty source path must fail")
	}
	if _, err := s.SaveFileAs(filepath.Join(t.TempDir(), "x"), "name.txt"); err == nil {
		t.Error("nil app must fail")
	}
}

func TestMediaServerServesAllowedFile(t *testing.T) {
	filesDir := t.TempDir()
	target := filepath.Join(filesDir, "photo.jpg")
	if err := os.WriteFile(target, []byte("served"), 0644); err != nil {
		t.Fatal(err)
	}
	s := NewTeleggoService()
	s.filesDir = filesDir
	base := s.MediaBaseURL()
	if !strings.HasPrefix(base, "http://127.0.0.1:") {
		t.Fatalf("unexpected media base url: %q", base)
	}

	resp, err := http.Get(base + "/tdmedia/?path=" + url.QueryEscape(target))
	if err != nil {
		t.Fatalf("GET media failed: %v", err)
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		t.Fatalf("status = %d, want 200", resp.StatusCode)
	}
	if cc := resp.Header.Get("Cache-Control"); !strings.Contains(cc, "immutable") || !strings.Contains(cc, "max-age=31536000") {
		t.Fatalf("Cache-Control = %q, want long-lived immutable", cc)
	}
	body := make([]byte, 6)
	if _, err := resp.Body.Read(body); err != nil && string(body) != "served" {
		t.Fatalf("body = %q, %v", body, err)
	}

	outside := filepath.Join(os.TempDir(), "definitely-not-media.jpg")
	resp2, err := http.Get(base + "/tdmedia/?path=" + url.QueryEscape(outside))
	if err != nil {
		t.Fatalf("GET outside failed: %v", err)
	}
	resp2.Body.Close()
	if resp2.StatusCode != http.StatusNotFound {
		t.Fatalf("outside status = %d, want 404", resp2.StatusCode)
	}
}

func TestSendRawBatchGuards(t *testing.T) {
	s := &TeleggoService{}
	if err := s.SendRawBatch([]string{`{"@type":"getMe"}`}); err == nil {
		t.Fatal("SendRawBatch without a client must fail")
	}
}

func TestEmitUpdateWithoutAppIsNoop(t *testing.T) {
	// Bare struct (no channels, no app): must not panic or block.
	s := &TeleggoService{}
	s.emitUpdate(`[{"@type":"updateX"}]`)
	s.emitUpdate("")

	// Shutdown on a bare struct is idempotent and safe without an emitter.
	s.Shutdown()
	s.Shutdown()
}

func TestShutdownStopsEmitter(t *testing.T) {
	s := NewTeleggoService()
	s.Shutdown()
	// Second shutdown must not close the stop channel twice.
	s.Shutdown()
	select {
	case _, ok := <-s.emitCh:
		_ = ok
	case <-time.After(50 * time.Millisecond):
	}
}
