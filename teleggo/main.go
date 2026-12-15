package main

import (
	"embed"
	"log"
	"net/http"
	"strings"

	"github.com/wailsapp/wails/v3/pkg/application"
)

//go:embed all:frontend/dist
var assets embed.FS

func init() {
	application.RegisterEvent[string]("tdlib:update")
}

func main() {
	teleggo := NewTeleggoService()
	// Start TDLib right away so opening the local database runs in parallel
	// with WebView startup. Updates are buffered until the frontend subscribes.
	go func() { _ = teleggo.Start() }()
	assetsHandler := application.AssetFileServerFS(assets)

	app := application.New(application.Options{
		Name:        appName,
		Description: "iOS-style Telegram Desktop Client",
		OnShutdown:  teleggo.Shutdown,
		Services: []application.Service{
			application.NewService(teleggo),
		},
		Assets: application.AssetOptions{
			Handler: http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				if strings.HasPrefix(r.URL.Path, "/tdmedia/") {
					teleggo.serveLocalMedia(w, r)
					return
				}
				assetsHandler.ServeHTTP(w, r)
			}),
		},
		Mac: application.MacOptions{
			ApplicationShouldTerminateAfterLastWindowClosed: true,
		},
	})

	win := app.Window.NewWithOptions(application.WebviewWindowOptions{
		Title:            "TelegGo",
		Width:            1120,
		Height:           720,
		MinWidth:         820,
		MinHeight:        560,
		Frameless:        true,
		BackgroundColour: application.NewRGB(13, 13, 17),
		URL:              "/",
	})
	win.Show()

	teleggo.SetApp(app, win)

	if err := app.Run(); err != nil {
		log.Fatal(err)
	}
}
