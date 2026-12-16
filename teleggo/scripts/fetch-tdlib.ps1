param(
    [string]$Version = $(if ($env:TD_VERSION) { $env:TD_VERSION } else { "1.8.72" }),
    [string]$Repo = $(if ($env:TELEGGO_TDLIB_REPO) { $env:TELEGGO_TDLIB_REPO } else { "rxzsu/TelegGo" }),
    [string]$ZipPath = $env:TELEGGO_TDLIB_ZIP
)

# Downloads prebuilt TDLib (Windows x64, MinGW) from TelegGo releases and
# installs it into third_party/tdlib/current, the path used by cgo in
# internal/tdlib/client.go.
$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$Dest = Join-Path $Root "third_party\tdlib"
$Current = Join-Path $Dest "current"
$Name = "tdlib-v$Version-windows-x64"
$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("teleggo-tdlib-" + [guid]::NewGuid().ToString("N"))

New-Item -ItemType Directory -Force -Path $Tmp | Out-Null
try {
    if (-not $ZipPath) {
        $ZipPath = Join-Path $Tmp "$Name.zip"
        $Url = "https://github.com/$Repo/releases/download/tdlib-v$Version/$Name.zip"
        Write-Host "Downloading $Url"
        Invoke-WebRequest -Uri $Url -OutFile $ZipPath -UseBasicParsing
    }

    $Extract = Join-Path $Tmp "extract"
    Write-Host "Extracting $(Split-Path -Leaf $ZipPath)"
    Expand-Archive -LiteralPath $ZipPath -DestinationPath $Extract -Force

    $Header = Get-ChildItem -Path $Extract -Recurse -Filter "td_json_client.h" |
        Where-Object { $_.FullName -match 'include[\\/]td[\\/]telegram[\\/]td_json_client\.h$' } |
        Select-Object -First 1
    if (-not $Header) {
        throw "td_json_client.h not found in the archive"
    }

    $Src = $Header.FullName
    $Src = Split-Path -Parent $Src  # td\telegram
    $Src = Split-Path -Parent $Src  # td
    $Src = Split-Path -Parent $Src  # include
    $Src = Split-Path -Parent $Src  # archive root

    if (-not (Test-Path (Join-Path $Src "lib\libtdjson.dll.a"))) {
        throw "missing lib\libtdjson.dll.a in the archive"
    }
    $dllInBin = Test-Path (Join-Path $Src "bin\libtdjson.dll")
    $dllInLib = Test-Path (Join-Path $Src "lib\libtdjson.dll")
    if (-not $dllInBin -and -not $dllInLib) {
        throw "missing libtdjson.dll in the archive"
    }

    Write-Host "Installing TDLib $Version -> $Current"
    if (Test-Path $Current) {
        Remove-Item -Recurse -Force $Current
    }
    New-Item -ItemType Directory -Force -Path $Current | Out-Null
    Copy-Item -Path (Join-Path $Src "*") -Destination $Current -Recurse -Force
    Remove-Item -Recurse -Force (Join-Path $Current "lib\cmake") -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force (Join-Path $Current "lib\pkgconfig") -ErrorAction SilentlyContinue

    # cgo needs the import library in lib/ and the runtime DLL in bin/.
    $dll = Join-Path $Current "bin\libtdjson.dll"
    if (-not (Test-Path $dll)) {
        $libDll = Join-Path $Current "lib\libtdjson.dll"
        if (Test-Path $libDll) {
            New-Item -ItemType Directory -Force -Path (Join-Path $Current "bin") | Out-Null
            Move-Item -Path $libDll -Destination $dll
        }
    }

    $info = Join-Path $Current "BUILD_INFO.txt"
    if (Test-Path $info) {
        Write-Host ""
        Get-Content $info
    }

    # wails3 dev compiles embed_dlls_windows.go, which expects all four DLLs
    # next to the Go sources. Mirror them from the fetched bundle so a fresh
    # clone works without copying binaries by hand.
    $EmbedDir = $Root
    $EmbedNames = @(
        "libtdjson.dll",
        "libstdc++-6.dll",
        "libgcc_s_seh-1.dll",
        "libwinpthread-1.dll"
    )
    foreach ($name in $EmbedNames) {
        $src = Join-Path $Current "bin\$name"
        if (-not (Test-Path $src)) {
            $src = Join-Path $Current "lib\$name"
        }
        if (Test-Path $src) {
            Copy-Item -LiteralPath $src -Destination (Join-Path $EmbedDir $name) -Force
            Write-Host "Embedded $name -> $EmbedDir"
        } else {
            Write-Warning "Embedded DLL not found in bundle: $name"
        }
    }

    Write-Host ""
    Write-Host "Done. Build with: go build . or wails3 dev"
}
finally {
    Remove-Item -Recurse -Force $Tmp -ErrorAction SilentlyContinue
}
