//go:build windows

package main

import (
	"embed"
	"os"
	"path/filepath"

	"teleggo/internal/tdlib"
)

//go:embed libtdjson.dll libstdc++-6.dll libgcc_s_seh-1.dll libwinpthread-1.dll
var embeddedDLLs embed.FS

func init() {
	localAppData := os.Getenv("LOCALAPPDATA")
	if localAppData == "" {
		return
	}
	dir := filepath.Join(localAppData, "TelegGo", "bin")
	if err := os.MkdirAll(dir, 0755); err != nil {
		return
	}
	names := []string{
		"libtdjson.dll",
		"libstdc++-6.dll",
		"libgcc_s_seh-1.dll",
		"libwinpthread-1.dll",
	}
	for _, name := range names {
		data, err := embeddedDLLs.ReadFile(name)
		if err != nil {
			continue
		}
		dst := filepath.Join(dir, name)
		if info, err := os.Stat(dst); err == nil && info.Size() == int64(len(data)) {
			continue
		}
		_ = os.WriteFile(dst, data, 0644)
	}
	tdlib.SetDLLDir(dir)
}
