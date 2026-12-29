; YA! Box for Windows: one installer for every 64-bit PC. It carries YA! Box and its engine built
; for x64 (Intel and AMD) and for ARM64 (Snapdragon and other ARM PCs), sees which processor the
; PC has and installs only the ones made for it. YA! Box mounts the clouds as drives through
; WinFsp (free): when the PC doesn't have it, the installer offers to download it from its makers
; (github.com/winfsp/winfsp) and install it. Compiled with Inno Setup 6.3 or later by
; build-installer.ps1 or the GitHub build, which pass the version, the build and WinFsp's link:
;   ISCC.exe /DAppVersion=1.0.0 /DAppShort=1.0 /DAppBuild=A20261229-1 /DWinFspUrl=https://… packaging\windows\yabox.iss
; Paths are relative to this file; the programs and engines must be built first.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef AppShort
  #define AppShort AppVersion
#endif
#ifndef AppBuild
  #define AppBuild "A00000000-0"
#endif
#ifndef WinFspUrl
  #define WinFspUrl "https://github.com/winfsp/winfsp/releases/download/v2.2/winfsp-2.2.26323.msi"
#endif
#define Root "..\.."

[Setup]
AppId={{8A3D5C21-7B4E-4F19-9C2A-0BA0B0B0B001}
AppName=YA! Box
AppVersion={#AppVersion}
AppVerName=YA! Box {#AppShort} (Build {#AppBuild})
VersionInfoVersion={#AppVersion}
VersionInfoProductTextVersion={#AppShort} (Build {#AppBuild})
AppPublisher=YA! Box
AppComments=Tus nubes como discos de este equipo
DefaultDirName={autopf}\YA! Box
DefaultGroupName=YA! Box
DisableProgramGroupPage=yes
; Only for this user (no administrator needed) or, if chosen, for everyone. Installing WinFsp asks
; for the administrator's permission on its own.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=commandline dialog
MinVersion=10.0.19045
ArchitecturesAllowed=x64compatible or arm64
ArchitecturesInstallIn64BitMode=x64compatible or arm64
OutputDir={#Root}\target\dist
OutputBaseFilename=YA-Box-{#AppShort}-{#AppBuild}-Windows-Setup
SetupIconFile={#Root}\assets\icons-app\yabox.ico
UninstallDisplayIcon={app}\YABox.exe
UninstallDisplayName=YA! Box
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
; The engine keeps running while drives are mounted: it is closed to update or uninstall.
CloseApplications=yes

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
spanish.WinFspTask=Instalar WinFsp (gratuito), necesario para montar las nubes como unidades
english.WinFspTask=Install WinFsp (free), needed to mount clouds as drives
spanish.WinFspGroup=Unidades:
english.WinFspGroup=Drives:
spanish.WinFspInstalling=Instalando WinFsp…
english.WinFspInstalling=Installing WinFsp…
spanish.WinFspFailed=No se pudo descargar WinFsp. YA! Box lo ofrecerá en Ajustes ▸ Discos.
english.WinFspFailed=WinFsp couldn't be downloaded. YA! Box will offer it in Settings ▸ Disks.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "winfsp"; Description: "{cm:WinFspTask}"; GroupDescription: "{cm:WinFspGroup}"; Check: not WinFspInstalled

[Files]
; Exactly one of the two programs (and its engine) is installed.
Source: "{#Root}\target\x86_64-pc-windows-msvc\release\YABox.exe"; DestDir: "{app}"; Check: InstallX64; Flags: ignoreversion
Source: "{#Root}\engine\bin\windows-amd64\yabox-engine.exe"; DestDir: "{app}"; Check: InstallX64; Flags: ignoreversion
Source: "{#Root}\target\aarch64-pc-windows-msvc\release\YABox.exe"; DestDir: "{app}"; Check: InstallArm64; Flags: ignoreversion
Source: "{#Root}\engine\bin\windows-arm64\yabox-engine.exe"; DestDir: "{app}"; Check: InstallArm64; Flags: ignoreversion
Source: "{#Root}\assets\icons-app\yabox.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\engine\rclone\COPYING"; DestDir: "{app}"; DestName: "LICENSE-rclone.txt"; Flags: ignoreversion
Source: "{#Root}\assets\icons\LICENSE-lucide.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\YA! Box"; Filename: "{app}\YABox.exe"; Comment: "Tus nubes como discos de este equipo"
Name: "{autodesktop}\YA! Box"; Filename: "{app}\YABox.exe"; Tasks: desktopicon

[Registry]
; The «mount at login» entry YA! Box may have added goes when it is uninstalled.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "YA! Box"; Flags: uninsdeletevalue dontcreatekey
; And the «Nubes» section YA! Box pins to Explorer's navigation pane (src/desktop.rs).
Root: HKCU; Subkey: "Software\Classes\CLSID\{{6C2D3F58-1B7A-4E2C-9D35-5A0B8E7C4F21}"; Flags: uninsdeletekey dontcreatekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\Desktop\NameSpace\{{6C2D3F58-1B7A-4E2C-9D35-5A0B8E7C4F21}"; Flags: uninsdeletekey dontcreatekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel"; ValueType: none; ValueName: "{{6C2D3F58-1B7A-4E2C-9D35-5A0B8E7C4F21}"; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "msiexec.exe"; Parameters: "/i ""{tmp}\winfsp.msi"" /qb"; StatusMsg: "{cm:WinFspInstalling}"; Tasks: winfsp; Check: WinFspDownloaded; Flags: shellexec waituntilterminated
Filename: "{app}\YABox.exe"; Description: "{cm:LaunchProgram,YA! Box}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
; The engine stops (and every drive is ejected) before its files are removed.
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM yabox-engine.exe"; Flags: runhidden; RunOnceId: "StopEngine"

[Code]
var
  DownloadPage: TDownloadWizardPage;

// The PC's own processor decides: ARM64 PCs get the ARM64 build (they could run the x64 one only
// through emulation, more slowly); every other 64-bit PC gets the x64 build.
function InstallArm64: Boolean;
begin
  Result := Is64BitInstallMode and (ProcessorArchitecture = paArm64);
end;

function InstallX64: Boolean;
begin
  Result := Is64BitInstallMode and (ProcessorArchitecture <> paArm64);
end;

// WinFsp is installed when its installer recorded its folder, or its library is there.
function WinFspInstalled: Boolean;
var
  Dir: String;
begin
  Result := RegQueryStringValue(HKLM, 'SOFTWARE\WOW6432Node\WinFsp', 'InstallDir', Dir) or
    RegQueryStringValue(HKLM, 'SOFTWARE\WinFsp', 'InstallDir', Dir) or
    FileExists(ExpandConstant('{commonpf32}\WinFsp\bin\winfsp-x64.dll')) or
    FileExists(ExpandConstant('{commonpf32}\WinFsp\bin\winfsp-a64.dll'));
end;

function WinFspDownloaded: Boolean;
begin
  Result := FileExists(ExpandConstant('{tmp}\winfsp.msi'));
end;

function OnDownloadProgress(const Url, FileName: String; const Progress, ProgressMax: Int64): Boolean;
begin
  Result := True;
end;

procedure InitializeWizard;
begin
  DownloadPage := CreateDownloadPage(SetupMessage(msgWizardPreparing), SetupMessage(msgPreparingDesc), @OnDownloadProgress);
end;

// WinFsp is downloaded when «Instalar» is pressed; if it can't be, YA! Box is installed anyway.
function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (CurPageID = wpReady) and WizardIsTaskSelected('winfsp') then
  begin
    DownloadPage.Clear;
    DownloadPage.Add('{#WinFspUrl}', 'winfsp.msi', '');
    DownloadPage.Show;
    try
      try
        DownloadPage.Download;
      except
        SuppressibleMsgBox(ExpandConstant('{cm:WinFspFailed}') + #13#10 + GetExceptionMessage, mbInformation, MB_OK, IDOK);
      end;
    finally
      DownloadPage.Hide;
    end;
  end;
end;
