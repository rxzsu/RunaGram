# Запуск TelegGo локально.
#
#   .\run.ps1          собрать (если нужно) и запустить bin\teleggo.exe
#   .\run.ps1 -Dev     режим разработки с горячей перезагрузкой (wails3 dev)
#   .\run.ps1 -NoBuild просто запустить уже собранный exe
#
# Требуется: Go, Bun, MinGW GCC (cgo), Wails v3, TDLib в ..\third_party\tdlib.

param(
    [switch]$Dev,
    [switch]$NoBuild
)

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $MyInvocation.MyCommand.Path)

# cgo требует gcc в PATH.
$gccBin = 'C:\tools\mingw64\bin'
if ((Test-Path $gccBin) -and ($env:PATH -notlike "*$gccBin*")) {
    $env:PATH = "$gccBin;$env:PATH"
}
$env:CGO_ENABLED = '1'

$wails = Join-Path $env:USERPROFILE 'go\bin\wails3.exe'
if (-not (Test-Path $wails)) {
    $cmd = Get-Command wails3 -ErrorAction SilentlyContinue
    if (-not $cmd) { throw 'wails3 не найден. Установи: go install github.com/wailsapp/wails/v3/cmd/wails3@v3.1.0' }
    $wails = $cmd.Source
}

if ($Dev) {
    & $wails dev -config ./build/config.yml -port 9245
    exit $LASTEXITCODE
}

if (-not $NoBuild) {
    & $wails build
    if ($LASTEXITCODE -ne 0) { throw "Сборка не удалась (код $LASTEXITCODE)" }
}

$exe = Join-Path (Get-Location) 'bin\teleggo.exe'
if (-not (Test-Path $exe)) { throw "Нет $exe — сначала собери без -NoBuild" }
Start-Process -FilePath $exe -WorkingDirectory (Get-Location)
