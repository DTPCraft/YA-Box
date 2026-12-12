# YA! Box's engine for Windows: rclone, built from its own source in engine\rclone, for x64 and
# ARM64 (with rclone's «cmount», which mounts through WinFsp; no C compiler needed).
#
#   powershell -ExecutionPolicy Bypass -File engine\build-engine.ps1            both processors
#   powershell -ExecutionPolicy Bypass -File engine\build-engine.ps1 -Arch arm64
#
# The programs land in engine\bin\windows-<amd64|arm64>\yabox-engine.exe. Needs Go 1.26 or later
# (https://go.dev/dl/). This file is saved with a byte-order mark, so Windows PowerShell 5 reads
# its accents right.
param([string[]]$Arch = @('amd64', 'arm64'))
$ErrorActionPreference = 'Stop'
$Here = $PSScriptRoot
$App = (Resolve-Path "$Here\..").Path
if (-not (Get-Command go -ErrorAction SilentlyContinue)) { throw 'Falta Go 1.26 o posterior: https://go.dev/dl/' }
$RcloneVersion = ([regex]::Match((Get-Content "$Here\rclone\fs\versiontag.go" -Raw), 'VersionTag = "([^"]+)"')).Groups[1].Value
$Version = ([regex]::Match((Get-Content "$App\Cargo.toml" -Raw), '(?m)^version = "([^"]+)"')).Groups[1].Value
$env:GOTOOLCHAIN = 'local'
$env:GOFLAGS = '-modcacherw'
$env:CGO_ENABLED = '0'
$env:GOOS = 'windows'
Push-Location "$Here\rclone"
try {
    foreach ($a in $Arch) {
        $out = Join-Path $Here "bin\windows-$a\yabox-engine.exe"
        New-Item -ItemType Directory -Force (Split-Path $out) | Out-Null
        $env:GOARCH = $a
        Write-Host "Motor de YA! Box (rclone $RcloneVersion) para windows/$a con cmount…"
        go build -trimpath -tags cmount -ldflags "-s -w -X github.com/rclone/rclone/fs.Version=$RcloneVersion-yabox$Version" -o $out .
        if ($LASTEXITCODE -ne 0) { throw "No se pudo compilar el motor para $a" }
        Write-Host "Listo: $out"
    }
} finally {
    Pop-Location
    Remove-Item Env:GOARCH, Env:GOOS -ErrorAction SilentlyContinue
}
