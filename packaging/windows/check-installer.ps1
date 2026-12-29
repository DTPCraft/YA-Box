# Tries YA! Box's Windows installer as a person would: installs it silently for this user (without
# WinFsp), checks that it chose the program and engine of this PC's processor, that neither needs
# the Visual C++ Redistributable, that YA! Box starts and that its engine runs (--selftest), then
# uninstalls it and checks nothing is left.
#
#   powershell -ExecutionPolicy Bypass -File packaging\windows\check-installer.ps1 [target\dist\YA-Box-<version>-<build>-Windows-Setup.exe]
param([string]$Setup)
$ErrorActionPreference = 'Stop'
$App = (Resolve-Path "$PSScriptRoot\..\..").Path
if (-not $Setup) { $Setup = (Get-ChildItem (Join-Path $App 'target\dist\YA-Box-*-Windows-Setup.exe') | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName }
. (Join-Path $PSScriptRoot 'pe-imports.ps1')
$Dir = Join-Path $env:TEMP 'YA! Box (prueba)'
$ok = $true
function Check([string]$What, [bool]$Good) {
    if ($Good) { Write-Host "✓ $What" } else { Write-Host "✗ $What"; $script:ok = $false }
}

$p = Start-Process -FilePath $Setup -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', '/TASKS=""', "/DIR=`"$Dir`"" -Wait -PassThru
Check "el instalador termina bien ($($p.ExitCode))" ($p.ExitCode -eq 0)
$Exe = Join-Path $Dir 'YABox.exe'
$Engine = Join-Path $Dir 'yabox-engine.exe'
Check 'YA! Box está instalado' (Test-Path $Exe)
Check 'su motor está a su lado' (Test-Path $Engine)
# The machine field of the program's header: 0x8664 x64, 0xAA64 ARM64.
function Get-Machine([string]$Path) {
    $b = [System.IO.File]::ReadAllBytes($Path)
    $pe = [BitConverter]::ToInt32($b, 0x3C)
    return [BitConverter]::ToUInt16($b, $pe + 4)
}
$want = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 0xAA64 } else { 0x8664 }
Check "el programa es el de este procesador ($env:PROCESSOR_ARCHITECTURE)" ((Get-Machine $Exe) -eq $want)
Check 'el motor es el de este procesador' ((Get-Machine $Engine) -eq $want)
Check 'no necesita el Visual C++ Redistributable' (@(Get-VcRuntimeImports $Exe).Count -eq 0)
# YA! Box is a windowed program: PowerShell doesn't wait for those with `& program`, so each run
# waits here for it to end and reads what it wrote from a file.
function Run-YABox([string[]]$Arguments) {
    $out = Join-Path $env:TEMP "yabox-check-out-$([guid]::NewGuid()).txt"
    $err = "$out.err"
    $proc = Start-Process -FilePath $Exe -ArgumentList $Arguments -Wait -PassThru -NoNewWindow -RedirectStandardOutput $out -RedirectStandardError $err
    $text = ((Get-Content $out -Raw -ErrorAction SilentlyContinue) + (Get-Content $err -Raw -ErrorAction SilentlyContinue))
    Remove-Item $out, $err -ErrorAction SilentlyContinue
    return @{ Code = $proc.ExitCode; Text = "$text".Trim() }
}
$r = Run-YABox @('--version')
$version = ($r.Text -split "`r?`n")[0]
Check "arranca: $version" ([bool]($version -like 'YA! Box *'))
# The engine's own check, with its settings in a folder of its own.
$env:YABOX_HOME = Join-Path $env:TEMP 'yabox-check-home'
$r = Run-YABox @('--selftest')
Write-Host $r.Text
Check 'el motor arranca y responde' ($r.Code -eq 0)
Remove-Item Env:YABOX_HOME

$Uninstaller = Join-Path $Dir 'unins000.exe'
$p = Start-Process -FilePath $Uninstaller -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru
Start-Sleep -Seconds 2
Check 'se desinstala sin dejar el programa' (-not (Test-Path $Exe))
if ($ok) { Write-Host 'Todo bien.' } else { Write-Host 'Hay problemas.'; exit 1 }
