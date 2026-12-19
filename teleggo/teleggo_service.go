package main

import (
	"encoding/base64"
	"encoding/json"
	"fmt"
	"log"
	"net"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"sync"
	"time"

	"teleggo/internal/media"
	"teleggo/internal/tdlib"

	"github.com/wailsapp/wails/v3/pkg/application"
)

type TDLibConfig struct {
	APIID             int    `json:"api_id"`
	APIHash           string `json:"api_hash"`
	UseTestDC         bool   `json:"use_test_dc"`
	DatabaseDirectory string `json:"database_directory"`
	FilesDirectory    string `json:"files_directory"`
}

const (
	appName    = "TelegGo"
	appVersion = "0.4.0"
)

// platformName returns a human-readable OS name for TDLib parameters instead
// of hardcoding the platform the binary was first built on.
func platformName() string {
	switch runtime.GOOS {
	case "windows":
		return "Windows"
	case "darwin":
		return "macOS"
	case "ios":
		return "iOS"
	case "android":
		return "Android"
	default:
		return runtime.GOOS
	}
}

type ProxySettings struct {
	Type     string `json:"type"`
	Server   string `json:"server"`
	Port     int    `json:"port"`
	Username string `json:"username"`
	Password string `json:"password"`
	Secret   string `json:"secret"`
}

type TeleggoService struct {
	app        *application.App
	window     *application.WebviewWindow
	client     *tdlib.Client
	config     TDLibConfig
	configPath  string
	filesDir    string
	databaseDir string
	mu          sync.Mutex

	// Updates emitted before the frontend is listening are buffered here and
	// replayed in one batch when it subscribes (see subscribeUpdates).
	updateMu         sync.Mutex
	updateSubscribed bool
	updateBuffer     []string
	mediaBaseURL     string

	// Updates are handed to the webview from a dedicated goroutine so a slow
	// webview (startup parsing, heavy re-render) never stalls the TDLib
	// receive loop. Order is kept because every producer sends while holding
	// updateMu.
	emitCh   chan json.RawMessage
	emitStop chan struct{}
	emitOnce sync.Once
}

// updateEmitQueue is large enough to absorb startup bursts without making the
// receive loop wait for the webview.
const updateEmitQueue = 512

func NewTeleggoService() *TeleggoService {
	s := &TeleggoService{
		emitCh:   make(chan json.RawMessage, updateEmitQueue),
		emitStop: make(chan struct{}),
	}
	s.startMediaServer()
	go s.runEmitter()
	return s
}

// runEmitter forwards queued update batches to the webview. Payloads are
// already valid JSON arrays, so json.RawMessage lets Wails splice them into
// the event message verbatim instead of escaping the whole batch as a string.
func (s *TeleggoService) runEmitter() {
	for {
		select {
		case <-s.emitStop:
			return
		case batch := <-s.emitCh:
			if s.app != nil {
				s.app.Event.Emit("tdlib:update", batch)
			}
		}
	}
}

// emitUpdate queues a JSON array batch for delivery. Callers must hold
// updateMu when ordering against subscribeUpdates() matters (all of them do).
func (s *TeleggoService) emitUpdate(batch string) {
	if s.app == nil {
		return
	}
	payload := json.RawMessage(batch)
	if s.emitCh == nil {
		// Service constructed as a bare struct (tests): deliver inline.
		s.app.Event.Emit("tdlib:update", payload)
		return
	}
	select {
	case s.emitCh <- payload:
	case <-s.emitStop:
	}
}

func (s *TeleggoService) startMediaServer() {
	ln, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		log.Printf("media server listen error: %v", err)
		return
	}
	s.mediaBaseURL = "http://" + ln.Addr().String()
	mux := http.NewServeMux()
	mux.HandleFunc("/tdmedia/", s.serveLocalMedia)
	go func() {
		if err := http.Serve(ln, mux); err != nil {
			log.Printf("media server stopped: %v", err)
		}
	}()
}

// MediaBaseURL returns the local HTTP base URL for streaming TDLib media files
// (works in both wails3 dev and production builds).
func (s *TeleggoService) MediaBaseURL() string {
	return s.mediaBaseURL
}

// SaveFileAs opens a native Save As dialog and copies a downloaded TDLib file there.
func (s *TeleggoService) SaveFileAs(srcPath string, defaultName string) (string, error) {
	if s.app == nil || srcPath == "" {
		return "", fmt.Errorf("app or source path is empty")
	}
	target, err := filepath.Abs(srcPath)
	if err != nil || !s.isAllowedMediaPath(target) {
		return "", fmt.Errorf("invalid source path")
	}
	dlg := s.app.Dialog.SaveFile().SetFilename(defaultName)
	if s.window != nil {
		dlg.AttachToWindow(s.window)
	}
	dst, err := dlg.PromptForSingleSelection()
	if err != nil || dst == "" {
		return "", err
	}
	data, err := os.ReadFile(target)
	if err != nil {
		return "", err
	}
	if err := os.WriteFile(dst, data, 0644); err != nil {
		return "", err
	}
	return dst, nil
}

func (s *TeleggoService) SetApp(app *application.App, win *application.WebviewWindow) {
	s.app = app
	s.window = win
}

// CleanupTempFiles removes stale upload/clip files from previous sessions.
func (s *TeleggoService) CleanupTempFiles() {
	dir := s.filesDir
	if dir == "" {
		dir = filepath.Join(userDataRoot(), "tdlib_files")
	}
	entries, err := os.ReadDir(dir)
	if err != nil {
		return
	}
	for _, entry := range entries {
		name := entry.Name()
		if !strings.HasPrefix(name, "upload_") && !strings.HasPrefix(name, "clip_") {
			continue
		}
		info, err := entry.Info()
		if err != nil || time.Since(info.ModTime()) <= 24*time.Hour {
			continue
		}
		_ = os.Remove(filepath.Join(dir, name))
	}
}

// Shutdown stops the TDLib receive loop and cleans up temporary files.
func (s *TeleggoService) Shutdown() {
	s.mu.Lock()
	client := s.client
	s.client = nil
	s.mu.Unlock()
	if client != nil {
		client.Close()
	}
	s.emitOnce.Do(func() {
		if s.emitStop != nil {
			close(s.emitStop)
		}
	})
	s.CleanupTempFiles()
}

// Window controls (for frameless iOS-style UI without traffic lights)
func (s *TeleggoService) MinimizeWindow() {
	if s.window != nil {
		s.window.Minimise()
	}
}

func (s *TeleggoService) ToggleMaximizeWindow() {
	if s.window == nil {
		return
	}
	if s.window.IsMaximised() {
		s.window.UnMaximise()
	} else {
		s.window.Maximise()
	}
}

func (s *TeleggoService) CloseWindow() {
	if s.window != nil {
		s.window.Close()
	}
}

// userDataRoot returns a per-user writable directory for config/session data.
func userDataRoot() string {
	if dir, err := os.UserConfigDir(); err == nil && dir != "" {
		return filepath.Join(dir, "TelegGo")
	}
	return filepath.Join(os.TempDir(), "TelegGo")
}

// executableDir returns the directory of the running binary.
func executableDir() string {
	exe, err := os.Executable()
	if err != nil {
		return ""
	}
	return filepath.Dir(exe)
}

func (s *TeleggoService) configCandidates() []string {
	var candidates []string
	if env := os.Getenv("TELEGGO_CONFIG"); env != "" {
		candidates = append(candidates, env)
	}
	if exeDir := executableDir(); exeDir != "" {
		candidates = append(candidates, filepath.Join(exeDir, "tdlib.config.json"))
	}
	candidates = append(candidates,
		"tdlib.config.json",
		filepath.Join("..", "tdlib.config.json"),
		filepath.Join(userDataRoot(), "tdlib.config.json"),
	)

	seen := make(map[string]struct{}, len(candidates))
	unique := candidates[:0]
	for _, p := range candidates {
		abs, err := filepath.Abs(p)
		if err != nil {
			abs = p
		}
		if _, ok := seen[abs]; ok {
			continue
		}
		seen[abs] = struct{}{}
		unique = append(unique, abs)
	}
	return unique
}

// ensureWritable creates dir and verifies that files can be written there.
func ensureWritable(dir string) error {
	if err := os.MkdirAll(dir, 0755); err != nil {
		return err
	}
	f, err := os.CreateTemp(dir, ".write-test-*")
	if err != nil {
		return err
	}
	name := f.Name()
	_ = f.Close()
	_ = os.Remove(name)
	return nil
}

// resolveWritableDir resolves a (possibly relative) data directory. Relative
// paths are kept next to the config file when that location is writable
// (development), otherwise they fall back to the per-user data directory
// (installed apps, where the install dir may be read-only).
func resolveWritableDir(baseDir, dir string) string {
	if filepath.IsAbs(dir) {
		if err := ensureWritable(dir); err != nil {
			log.Printf("cannot use data directory %s: %v", dir, err)
		}
		return dir
	}
	preferred := filepath.Join(baseDir, dir)
	if err := ensureWritable(preferred); err == nil {
		return preferred
	}
	fallback := filepath.Join(userDataRoot(), dir)
	if err := ensureWritable(fallback); err != nil {
		log.Printf("cannot create fallback data directory %s: %v", fallback, err)
	}
	return fallback
}

func (s *TeleggoService) applyPaths(cfg TDLibConfig, configPath string) TDLibConfig {
	if cfg.DatabaseDirectory == "" {
		cfg.DatabaseDirectory = "tdlib_data"
	}
	if cfg.FilesDirectory == "" {
		cfg.FilesDirectory = "tdlib_files"
	}
	base := filepath.Dir(configPath)
	cfg.DatabaseDirectory = resolveWritableDir(base, cfg.DatabaseDirectory)
	cfg.FilesDirectory = resolveWritableDir(base, cfg.FilesDirectory)
	s.configPath = configPath
	s.filesDir = cfg.FilesDirectory
	s.databaseDir = cfg.DatabaseDirectory
	return cfg
}

func (s *TeleggoService) loadConfig() (TDLibConfig, string, error) {
	for _, p := range s.configCandidates() {
		data, err := os.ReadFile(p)
		if err != nil {
			continue
		}
		var cfg TDLibConfig
		if err := json.Unmarshal(data, &cfg); err != nil {
			return TDLibConfig{}, p, fmt.Errorf("invalid %s: %w", p, err)
		}
		return cfg, p, nil
	}
	return TDLibConfig{}, "", fmt.Errorf("tdlib.config.json not found (searched next to the executable, in the working directory and in %s)", userDataRoot())
}

// HasCredentials checks if tdlib.config.json has a valid api_id and api_hash.
func (s *TeleggoService) HasCredentials() bool {
	cfg, _, err := s.loadConfig()
	if err != nil {
		return false
	}
	return cfg.APIID > 0 && cfg.APIHash != ""
}

// Start initializes TDLib and starts the update loop.
func (s *TeleggoService) Start() error {
	s.mu.Lock()
	defer s.mu.Unlock()

	if s.client != nil {
		return nil
	}

	cfg, path, err := s.loadConfig()
	if err != nil {
		return err
	}
	if cfg.APIID <= 0 || cfg.APIHash == "" {
		return fmt.Errorf("api_id or api_hash is empty in %s", path)
	}
	s.config = s.applyPaths(cfg, path)
	s.CleanupTempFiles()

	_, _ = tdlib.Execute(map[string]any{
		"@type":               "setLogVerbosityLevel",
		"new_verbosity_level": 0,
	})

	s.client = tdlib.NewClient()
	go s.client.ReceiveLoopBatched(func(batchJSON string) {
		// TDLib asks for parameters right after the client is created. Send
		// them from Go so opening the local database doesn't have to wait for
		// the webview to boot and call back into Go.
		if strings.Contains(batchJSON, "authorizationStateWaitTdlibParameters") {
			_ = s.SendTdlibParameters()
		}
		s.updateMu.Lock()
		if !s.updateSubscribed {
			// Keep updates until the frontend is listening, then replay them
			// in a single batch (keeps startup chats from being missed).
			if len(batchJSON) > 2 && len(s.updateBuffer) < 4096 {
				s.updateBuffer = append(s.updateBuffer, batchJSON[1:len(batchJSON)-1])
			}
			s.updateMu.Unlock()
			return
		}
		s.emitUpdate(batchJSON)
		s.updateMu.Unlock()
	}, 12*time.Millisecond)

	// Trigger initial authorizationStateWaitTdlibParameters
	return s.client.Send(map[string]any{
		"@type": "getAuthorizationState",
	})
}

// SendTdlibParameters sends the configured api_id/api_hash to TDLib.
func (s *TeleggoService) SendTdlibParameters() error {
	if s.client == nil {
		return fmt.Errorf("tdlib client not started")
	}
	return s.client.Send(map[string]any{
		"@type":                  "setTdlibParameters",
		"use_test_dc":            s.config.UseTestDC,
		"database_directory":     s.config.DatabaseDirectory,
		"files_directory":        s.config.FilesDirectory,
		"use_file_database":      true,
		"use_chat_info_database": true,
		"use_message_database":   true,
		"use_secret_chats":       false,
		"api_id":                 s.config.APIID,
		"api_hash":               s.config.APIHash,
		"system_language_code":   "ru",
		"device_model":           appName,
		"system_version":         platformName() + " (" + runtime.GOARCH + ")",
		"application_version":    appVersion,
	})
}

// SendRaw forwards any JSON request from the frontend to TDLib.
// The synthetic "teleggoSubscribe" request switches the update stream to live
// mode and replays everything TDLib emitted while the frontend was starting.
func (s *TeleggoService) SendRaw(rawJSON string) error {
	if strings.Contains(rawJSON, "teleggoSubscribe") {
		s.subscribeUpdates()
		return nil
	}
	if s.client == nil {
		return fmt.Errorf("tdlib client not started")
	}
	s.client.SendRaw(rawJSON)
	return nil
}

const (
	// Startup replay is split into small arrays so the webview can parse and
	// apply them in time-sliced chunks instead of one huge JSON.parse blocking
	// the main thread while the first chats are still rendering.
	updateBatchMaxItems = 128
	updateBatchMaxBytes = 64 * 1024
)

// splitUpdateBatches packs raw update objects into JSON arrays capped by item
// count and byte size. Order is preserved.
func splitUpdateBatches(items []string) []string {
	var out []string
	var cur []string
	size := 2
	for _, item := range items {
		if len(cur) > 0 && (len(cur) >= updateBatchMaxItems || size+len(item)+1 > updateBatchMaxBytes) {
			out = append(out, "["+strings.Join(cur, ",")+"]")
			cur = cur[:0]
			size = 2
		}
		cur = append(cur, item)
		size += len(item) + 1
	}
	if len(cur) > 0 {
		out = append(out, "["+strings.Join(cur, ",")+"]")
	}
	return out
}

func (s *TeleggoService) subscribeUpdates() {
	s.updateMu.Lock()
	defer s.updateMu.Unlock()
	if s.updateSubscribed {
		return
	}
	s.updateSubscribed = true
	if len(s.updateBuffer) == 0 {
		return
	}
	batches := splitUpdateBatches(s.updateBuffer)
	s.updateBuffer = nil
	// Queue while holding updateMu so newer updates can't overtake the replay;
	// the emitter goroutine delivers them in FIFO order.
	for _, batch := range batches {
		s.emitUpdate(batch)
	}
}

// SendRawBatch forwards several TDLib requests in one Wails call. The webview
// no longer pays a separate IPC round-trip per request when it fires a burst
// of getChat/getUser/getChatHistory calls.
func (s *TeleggoService) SendRawBatch(items []string) error {
	if s.client == nil {
		return fmt.Errorf("tdlib client not started")
	}
	for _, raw := range items {
		if raw == "" {
			continue
		}
		s.client.SendRaw(raw)
	}
	return nil
}

// DownloadFiles queues downloads for a batch of files in one IPC round-trip.
// TDLib still receives one downloadFile request per file, but the webview no
// longer pays a separate Wails call for every photo in a freshly opened chat.
func (s *TeleggoService) DownloadFiles(fileIDs []int64, priority int32) error {
	if s.client == nil {
		return fmt.Errorf("tdlib client not started")
	}
	for _, id := range fileIDs {
		if id <= 0 {
			continue
		}
		_ = s.client.Send(map[string]any{
			"@type":       "downloadFile",
			"file_id":     id,
			"priority":    priority,
			"offset":      0,
			"limit":       0,
			"synchronous": false,
		})
	}
	return nil
}

// AddProxy configures and enables a proxy in TDLib (socks5, http, mtproto).
func (s *TeleggoService) AddProxy(server string, port int, proxyType string, username string, password string, secret string) error {
	if s.client == nil {
		return fmt.Errorf("tdlib client not started")
	}
	var typeObj map[string]any
	switch proxyType {
	case "http":
		typeObj = map[string]any{
			"@type":     "proxyTypeHttp",
			"username":  username,
			"password":  password,
			"http_only": false,
		}
	case "mtproto":
		typeObj = map[string]any{
			"@type":  "proxyTypeMtproto",
			"secret": secret,
		}
	default:
		typeObj = map[string]any{
			"@type":    "proxyTypeSocks5",
			"username": username,
			"password": password,
		}
	}
	return s.client.Send(map[string]any{
		"@type": "addProxy",
		"proxy": map[string]any{
			"@type":  "proxy",
			"server": server,
			"port":   port,
			"type":   typeObj,
		},
		"enable": true,
	})
}

func proxySettingsPath() string {
	return filepath.Join(userDataRoot(), "proxy.json")
}

// LoadProxySettings reads saved proxy credentials from the user data
// directory. A missing file is not an error: an empty struct is returned.
func (s *TeleggoService) LoadProxySettings() (ProxySettings, error) {
	data, err := os.ReadFile(proxySettingsPath())
	if os.IsNotExist(err) {
		return ProxySettings{}, nil
	}
	if err != nil {
		return ProxySettings{}, err
	}
	var settings ProxySettings
	if err := json.Unmarshal(data, &settings); err != nil {
		return ProxySettings{}, err
	}
	return settings, nil
}

// SaveProxySettings stores proxy credentials outside the webview storage with
// owner-only permissions instead of leaving the password in localStorage.
func (s *TeleggoService) SaveProxySettings(settings ProxySettings) error {
	dir := userDataRoot()
	if err := os.MkdirAll(dir, 0700); err != nil {
		return err
	}
	data, err := json.MarshalIndent(settings, "", "  ")
	if err != nil {
		return err
	}
	return os.WriteFile(proxySettingsPath(), data, 0600)
}

// ReadLocalFileDataURL reads a downloaded TDLib file and returns a base64 data
// URL. Images are downscaled first: the frontend keeps these URLs in an LRU
// cache, so full-resolution files would otherwise stay in memory indefinitely.
func (s *TeleggoService) ReadLocalFileDataURL(path string) (string, error) {
	return media.DataURL(path, media.MaxSide)
}

// isAllowedMediaPath checks that the requested file is one TDLib downloaded.
// TDLib splits downloaded media between files_directory (photos, videos,
// documents) and database_directory (profile_photos, thumbnails, temp), so
// both roots must be accepted — otherwise every avatar and video-note
// thumbnail 404s while ordinary message photos still load.
func (s *TeleggoService) isAllowedMediaPath(target string) bool {
	filesRoot := s.filesDir
	if filesRoot == "" {
		filesRoot = s.ensureFilesDir()
	}
	roots := []struct {
		path          string
		requireSubdir bool
	}{
		{path: filesRoot},
		{path: s.databaseDir, requireSubdir: true},
	}
	for _, root := range roots {
		if root.path == "" {
			continue
		}
		rootAbs, err := filepath.Abs(root.path)
		if err != nil {
			continue
		}
		// Windows paths are case-insensitive, so compare them lowercased.
		rel, err := filepath.Rel(strings.ToLower(rootAbs), strings.ToLower(target))
		if err != nil || rel == ".." || strings.HasPrefix(rel, ".."+string(filepath.Separator)) {
			continue
		}
		// Never expose the TDLib database itself: only its media subfolders.
		if root.requireSubdir && !strings.Contains(rel, string(filepath.Separator)) {
			continue
		}
		return true
	}
	return false
}

// ServeLocalMedia streams a downloaded TDLib file to the webview. Videos are
// too large for base64 data URLs, and <video> needs HTTP range support for
// seeking, so the asset handler proxies them from the local TDLib folders.
func (s *TeleggoService) serveLocalMedia(w http.ResponseWriter, r *http.Request) {
	raw := r.URL.Query().Get("path")
	if raw == "" {
		http.NotFound(w, r)
		return
	}
	target, err := filepath.Abs(raw)
	if err != nil || !s.isAllowedMediaPath(target) {
		http.NotFound(w, r)
		return
	}
	// Downloaded media files never change once written, so let the webview
	// reuse them instead of re-reading from disk on every re-render.
	w.Header().Set("Access-Control-Allow-Origin", "*")
	// Downloaded media never changes after TDLib writes it, and the path is
	// content-addressed by TDLib's file id, so the webview can keep it forever.
	w.Header().Set("Cache-Control", "public, max-age=31536000, immutable")
	http.ServeFile(w, r, target)
}

func (s *TeleggoService) ensureFilesDir() string {
	if s.filesDir != "" {
		_ = os.MkdirAll(s.filesDir, 0755)
		return s.filesDir
	}
	dir := filepath.Join(userDataRoot(), "tdlib_files")
	_ = os.MkdirAll(dir, 0755)
	return dir
}

// SaveTempFileBase64 writes base64 file bytes into the TDLib files directory
// and returns an absolute path usable as inputFileLocal.
func (s *TeleggoService) SaveTempFileBase64(name string, base64Data string) (string, error) {
	raw, err := base64.StdEncoding.DecodeString(base64Data)
	if err != nil {
		return "", err
	}
	base := filepath.Base(name)
	if base == "." || base == string(filepath.Separator) || base == "" {
		base = "upload.bin"
	}
	// Chromium/WebView2 records voice notes as WebM/Opus instead of OGG/Opus.
	// Remux WebM/Opus packets losslessly into an OGG/Opus container so Telegram
	// treats them as native voice notes.
	if strings.HasPrefix(base, "voice_") && strings.HasSuffix(strings.ToLower(base), ".webm") {
		if ogg, err := media.WebmOpusToOgg(raw); err == nil {
			raw = ogg
			base = strings.TrimSuffix(base, filepath.Ext(base)) + ".ogg"
		}
	}
	dir := filepath.Join(s.ensureFilesDir(), "uploads", fmt.Sprintf("%d", time.Now().UnixNano()))
	if err := os.MkdirAll(dir, 0700); err != nil {
		return "", err
	}
	path := filepath.Join(dir, base)
	if err := os.WriteFile(path, raw, 0600); err != nil {
		return "", err
	}
	if abs, err := filepath.Abs(path); err == nil {
		return abs, nil
	}
	return path, nil
}

const clipboardScript = `
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing

try {
  $files = [System.Windows.Forms.Clipboard]::GetFileDropList()
  if ($null -ne $files -and $files.Count -gt 0) {
    foreach ($f in $files) { Write-Output $f }
    exit 0
  }
} catch { }

try {
  $img = [System.Windows.Forms.Clipboard]::GetImage()
  if ($null -ne $img) {
    $img.Save($env:TELEGGO_CLIP_IMAGE, [System.Drawing.Imaging.ImageFormat]::Png)
    $img.Dispose()
    Write-Output $env:TELEGGO_CLIP_IMAGE
    exit 0
  }
} catch { }

# Some screenshot tools put raw PNG bytes on the clipboard without a DIB.
try {
  $data = [System.Windows.Forms.Clipboard]::GetDataObject()
  if ($null -ne $data -and $data.GetDataPresent('PNG')) {
    $raw = $data.GetData('PNG')
    if ($raw -is [byte[]]) {
      [System.IO.File]::WriteAllBytes($env:TELEGGO_CLIP_IMAGE, $raw)
      Write-Output $env:TELEGGO_CLIP_IMAGE
      exit 0
    }
    if ($raw -is [System.IO.MemoryStream]) {
      [System.IO.File]::WriteAllBytes($env:TELEGGO_CLIP_IMAGE, $raw.ToArray())
      Write-Output $env:TELEGGO_CLIP_IMAGE
      exit 0
    }
  }
} catch { }

exit 0
`

func clipboardPaths(out string, stat func(string) (os.FileInfo, error)) []string {
	seen := make(map[string]struct{})
	var paths []string
	for _, line := range strings.Split(out, "\n") {
		p := strings.TrimSpace(line)
		if p == "" {
			continue
		}
		abs, absErr := filepath.Abs(p)
		if absErr != nil {
			abs = p
		}
		if _, ok := seen[abs]; ok {
			continue
		}
		if _, statErr := stat(abs); statErr != nil {
			continue
		}
		seen[abs] = struct{}{}
		paths = append(paths, abs)
	}
	return paths
}

// ReadClipboardFiles returns absolute paths of files (or of an image saved
// from the clipboard) currently copied in Explorer / another app. It returns
// an error when the clipboard contains neither files nor an image.
func (s *TeleggoService) ReadClipboardFiles() ([]string, error) {
	imagePath := filepath.Join(s.ensureFilesDir(), fmt.Sprintf("clip_%d.png", time.Now().UnixNano()))

	cmd := exec.Command("powershell.exe", "-NoProfile", "-NonInteractive", "-STA", "-ExecutionPolicy", "Bypass", "-Command", clipboardScript)
	cmd.Env = append(os.Environ(), "TELEGGO_CLIP_IMAGE="+imagePath)
	out, err := cmd.CombinedOutput()
	if err != nil {
		return nil, fmt.Errorf("clipboard read failed: %w: %s", err, strings.TrimSpace(string(out)))
	}

	paths := clipboardPaths(string(out), os.Stat)
	if len(paths) == 0 {
		return nil, fmt.Errorf("clipboard has no files")
	}
	return paths, nil
}

func photoMessageContent(filePath, caption string) map[string]any {
	content := map[string]any{
		"@type": "inputMessagePhoto",
		// TDLib 1.8.72 expects inputPhoto, not a bare inputFileLocal.
		"photo": map[string]any{
			"@type":                  "inputPhoto",
			"photo":                  map[string]any{"@type": "inputFileLocal", "path": filePath},
			"thumbnail":              nil,
			"video":                  nil,
			"added_sticker_file_ids": []int32{},
			"width":                  0,
			"height":                 0,
		},
	}
	if caption != "" {
		content["caption"] = map[string]any{
			"@type": "formattedText",
			"text":  caption,
		}
	}
	return content
}

// SendPhoto sends a local image file to a chat (or forum topic) from Go.
func (s *TeleggoService) SendPhoto(chatID int64, filePath string, caption string, topicID int32) error {
	if s.client == nil {
		return fmt.Errorf("tdlib client not started")
	}
	req := map[string]any{
		"@type":                 "sendMessage",
		"chat_id":               chatID,
		"input_message_content": photoMessageContent(filePath, caption),
	}
	if topicID > 0 {
		req["topic_id"] = map[string]any{
			"@type":          "messageTopicForum",
			"forum_topic_id": topicID,
		}
	}
	return s.client.Send(req)
}
