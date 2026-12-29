# YA! Box for Windows: builds it and its engine (rclone, from engine\rclone) for x64 and for ARM64
# and makes one installer that installs the right ones on each PC (and offers WinFsp, which
# mounting needs): target\dist\YA-Box-<version>-<build>-Windows-Setup.exe, such as
# YA-Box-1.0-A20261229-1-Windows-Setup.exe.
#
#   powershell -ExecutionPolicy Bypass -File packaging\windows\build-installer.ps1           builds first
#   powershell -ExecutionPolicy Bypass -File packaging\windows\build-installer.ps1 -NoBuild  uses what is already built
#
# Needs Rust, Visual Studio's C++ build tools with the ARM64 component («MSVC … ARM64/ARM64EC build
# tools»), Go 1.26 or later (the engine) and Inno Setup 6.3 or later, whatever folder its version
# uses; if Inno Setup is missing, the script installs it with winget or Chocolatey, or else from
# its makers' releases on GitHub (jrsoftware/issrc). This file is saved with a byte-order mark, so
# Windows PowerShell 5 reads its accents right.
param([switch]$NoBuild)
$ErrorActionPreference = 'Stop'
$App = (Resolve-Path "$PSScriptRoot\..\..").Path
Set-Location $App
$Version = ([regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([^"]+)"')).Groups[1].Value
# The version as people read it (1.0) and the build (build.txt, as packaging/version.sh reads it):
# the installer is YA-Box-1.0-A20261229-1-Windows-Setup.exe and says «YA! Box 1.0 (Build …)».
$Short = if ($Version -match '^(\d+\.\d+)\.0$') { $Matches[1] } else { $Version }
$Build = if (Test-Path build.txt) { (Get-Content build.txt -Raw).Trim() } else { '' }
if ($Build -notmatch '^[ABRF]\d{8}-\d+$') {
    $Stage = ([regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^stage = "([ABRF])"')).Groups[1].Value
    if (-not $Stage) { $Stage = 'A' }
    $Build = "$Stage$((Get-Date).ToUniversalTime().ToString('yyyyMMdd'))-1"
}
$Targets = 'x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc'
$Engines = @{ 'x86_64-pc-windows-msvc' = 'engine\bin\windows-amd64\yabox-engine.exe'; 'aarch64-pc-windows-msvc' = 'engine\bin\windows-arm64\yabox-engine.exe' }

if (-not $NoBuild) {
    foreach ($t in $Targets) {
        rustup target add $t | Out-Null
        cargo build --release --target $t
        if ($LASTEXITCODE -ne 0) { throw "No se pudo compilar para $t" }
    }
    & (Join-Path $App 'engine\build-engine.ps1')
}
foreach ($t in $Targets) {
    if (-not (Test-Path "target\$t\release\YABox.exe")) { throw "Falta target\$t\release\YABox.exe: compílalo primero (sin -NoBuild)." }
    if (-not (Test-Path $Engines[$t])) { throw "Falta $($Engines[$t]): compílalo con engine\build-engine.ps1." }
}

# YA! Box carries Microsoft's C runtime inside (.cargo/config.toml: +crt-static). One that asks for
# its DLLs (VCRUNTIME140.dll...) doesn't start on a PC without the Visual C++ Redistributable, as
# many ARM64 PCs are. The engine is Go: it never asks for them.
. (Join-Path $PSScriptRoot 'pe-imports.ps1')
foreach ($t in $Targets) {
    $exe = Join-Path $App "target\$t\release\YABox.exe"
    $needs = @(Get-VcRuntimeImports $exe)
    if ($needs.Count -gt 0) { throw "$exe pide $($needs -join ', '), que muchos PC (sobre todo ARM64) no tienen: compílalo con el runtime de C dentro (.cargo/config.toml)." }
    Write-Host "${t}: no necesita el Visual C++ Redistributable."
}

# WinFsp's installer (MSI), its latest version on its makers' GitHub; if GitHub doesn't answer,
# the one known to work (the installer downloads it only on PCs without WinFsp).
$WinFspUrl = 'https://github.com/winfsp/winfsp/releases/download/v2.2/winfsp-2.2.26323.msi'
try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    $release = Invoke-RestMethod -Uri 'https://api.github.com/repos/winfsp/winfsp/releases/latest' -Headers @{ 'User-Agent' = 'YA-Box-build' }
    $found = ($release.assets | Where-Object { $_.name -match '^winfsp-[\d.]+\.msi$' } | Select-Object -First 1).browser_download_url
    if ($found) { $WinFspUrl = $found }
} catch {
    Write-Warning "No se pudo preguntar a GitHub por la última versión de WinFsp: $($_.Exception.Message)"
}
Write-Host "WinFsp: $WinFspUrl"

# Inno Setup's compiler (ISCC.exe), whatever version installed it and wherever (the newest from 6.3,
# the first that knows ARM64 PCs). Its version comes from where Inno Setup's installer recorded it
# in Windows: ISCC.exe's own file information says 0.0.0.0, which means «not said».
$MinVersion = [version]'6.3'
$OwnInno = Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup (YA! Box)'
$Looked = New-Object System.Collections.Generic.List[string]

function ConvertTo-Version([string]$Text) {
    $m = [regex]::Match([string]$Text, '\d+(\.\d+){1,3}')
    if (-not $m.Success) { return $null }
    $v = [version]$m.Value
    if ($v -eq [version]'0.0' -or $v -eq [version]'0.0.0' -or $v -eq [version]'0.0.0.0') { return $null }
    return $v
}

function Get-FileVersion([string]$Path) {
    try {
        $info = (Get-Item $Path).VersionInfo
        foreach ($text in @($info.ProductVersion, $info.FileVersion)) {
            $v = ConvertTo-Version $text
            if ($v) { return $v }
        }
    } catch {}
    return $null
}

function Get-PathKey([string]$Path) {
    try { return [System.IO.Path]::GetFullPath($Path).TrimEnd('\').ToLowerInvariant() } catch { return $Path.ToLowerInvariant() }
}

function Find-Iscc {
    $found = New-Object System.Collections.Generic.List[string]
    $recorded = @{}
    $cmd = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if ($cmd) { $found.Add($cmd.Source) }
    $keys = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall',
            'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall',
            'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall'
    foreach ($k in $keys) {
        if (-not $Looked.Contains("$k\Inno Setup*")) { $Looked.Add("$k\Inno Setup*") }
        Get-ChildItem $k -ErrorAction SilentlyContinue | Where-Object { $_.PSChildName -like 'Inno Setup*' } | ForEach-Object {
            $item = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue
            if ($item -and $item.InstallLocation) {
                $exe = Join-Path $item.InstallLocation 'ISCC.exe'
                $found.Add($exe)
                $v = ConvertTo-Version $item.DisplayVersion
                if ($v) { $recorded[(Get-PathKey $exe)] = $v }
            }
        }
    }
    $roots = @(${env:ProgramFiles(x86)}, $env:ProgramFiles, $env:ProgramW6432, (Join-Path $env:LOCALAPPDATA 'Programs')) | Where-Object { $_ } | Select-Object -Unique
    foreach ($r in $roots) {
        if (-not $Looked.Contains("$r\Inno Setup*")) { $Looked.Add("$r\Inno Setup*") }
        Get-ChildItem -Path $r -Directory -Filter 'Inno Setup*' -ErrorAction SilentlyContinue | ForEach-Object {
            Get-ChildItem -Path $_.FullName -Filter 'ISCC.exe' -Recurse -Depth 1 -ErrorAction SilentlyContinue | ForEach-Object { $found.Add($_.FullName) }
        }
    }
    $best = $null
    $bestVersion = $null
    $unknown = $null
    $seen = @{}
    foreach ($c in $found) {
        $key = Get-PathKey $c
        if ($seen.ContainsKey($key) -or -not (Test-Path $c)) { continue }
        $seen[$key] = $true
        $v = $recorded[$key]
        if (-not $v) { $v = Get-FileVersion $c }
        if (-not $v) {
            Write-Host "Inno Setup (versión sin indicar) en $c"
            if (-not $unknown -or $c -notlike '*\chocolatey\bin\*') { $unknown = $c }
            continue
        }
        if ($v -lt $MinVersion) {
            Write-Host "Inno Setup $v en $c es anterior a la 6.3: no sirve."
            continue
        }
        Write-Host "Inno Setup $v en $c"
        if (-not $best -or $v -gt $bestVersion) {
            $best = $c
            $bestVersion = $v
        }
    }
    if (-not $best -and $unknown) { $best = $unknown }
    if ($best) { Write-Host "Se usa: $best" }
    return $best
}

function Install-InnoSetup {
    if (Get-Command winget -ErrorAction SilentlyContinue) {
        Write-Host 'Instalando Inno Setup con winget...'
        winget install --id JRSoftware.InnoSetup --exact --silent --accept-package-agreements --accept-source-agreements | Out-Host
        if (Find-Iscc) { return }
    }
    if (Get-Command choco -ErrorAction SilentlyContinue) {
        Write-Host 'Instalando Inno Setup con Chocolatey...'
        choco upgrade innosetup -y --no-progress | Out-Host
        if (Find-Iscc) { return }
    }
    $setup = Join-Path $env:TEMP 'innosetup-instalador.exe'
    try {
        $url = $null
        try {
            $release = Invoke-RestMethod -Uri 'https://api.github.com/repos/jrsoftware/issrc/releases/latest' -Headers @{ 'User-Agent' = 'YA-Box-build' }
            $url = ($release.assets | Where-Object { $_.name -match '^innosetup-[\d.]+\.exe$' } | Select-Object -First 1).browser_download_url
        } catch {
            Write-Warning "No se pudo preguntar a GitHub por la última versión de Inno Setup: $($_.Exception.Message)"
        }
        if (-not $url) { $url = 'https://github.com/jrsoftware/issrc/releases/download/is-6_7_3/innosetup-6.7.3.exe' }
        Write-Host "Descargando Inno Setup: $url"
        Invoke-WebRequest -Uri $url -OutFile $setup -UseBasicParsing
        $sig = Get-AuthenticodeSignature $setup
        Write-Host "Firma del instalador de Inno Setup: $($sig.Status) $($sig.SignerCertificate.Subject)"
        if ($sig.Status -ne 'Valid' -and $sig.Status -ne 'NotSigned') { throw "la firma del instalador descargado no es válida ($($sig.Status))" }
        $p = Start-Process -FilePath $setup -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-', '/CURRENTUSER', "/DIR=`"$OwnInno`"" -Wait -PassThru
        if ($p.ExitCode -ne 0) { Write-Warning "El instalador de Inno Setup terminó con el código $($p.ExitCode)." }
    } catch {
        Write-Warning "No se pudo descargar o instalar Inno Setup: $($_.Exception.Message)"
    }
}

$Iscc = Find-Iscc
if (-not $Iscc) {
    Install-InnoSetup
    $Iscc = Find-Iscc
    if (-not $Iscc) {
        throw "Falta Inno Setup 6.3 o posterior (se buscó en el PATH y en: $($Looked -join '; ')). Descárgalo de https://jrsoftware.org/isdl.php"
    }
}

New-Item -ItemType Directory -Force (Join-Path $App 'target\dist') | Out-Null
& $Iscc "/DAppVersion=$Version" "/DAppShort=$Short" "/DAppBuild=$Build" "/DWinFspUrl=$WinFspUrl" (Join-Path $App 'packaging\windows\yabox.iss')
if ($LASTEXITCODE -ne 0) { throw 'Inno Setup no pudo crear el instalador.' }
$Setup = Join-Path $App "target\dist\YA-Box-$Short-$Build-Windows-Setup.exe"
Write-Host "Listo: $Setup ($([math]::Round((Get-Item $Setup).Length / 1MB, 1)) MB)"
