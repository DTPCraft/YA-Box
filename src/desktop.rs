//! The mounted disks in the system's own places, with their service's icon, as CloudMounter and
//! similar apps show them:
//!
//! - macOS: with macFUSE each disk is a local volume of its own, by its name (Finder's sidebar
//!   under Ubicaciones, every app's Open and Save windows, and the desktop when Finder shows disks
//!   there) with its service's icon (mounts.rs passes it); its folder is `~/YA! Box/<disk>`.
//!   «Mostrar los discos en el Escritorio» turns on Finder's own setting for disks and servers on
//!   the desktop.
//!   Finder has no room for sections of an app's own: each disk is listed by itself under
//!   Ubicaciones (where CloudMounter's and the other cloud apps' are).
//! - Windows: the drive letter gets the service's icon and the disk's name in Explorer (This PC,
//!   every Open and Save window), and a shortcut on the desktop. Explorer's navigation pane also
//!   gets a «Nubes» section (a folder pinned to it, as OneDrive and Dropbox pin theirs) with each
//!   mounted cloud in it, one by one.
//! - Linux: the disk mounts in the person's folder and gets a bookmark of its own in the file
//!   manager's sidebar (GNOME Files and the other GTK ones) and a launcher with the service's
//!   icon on the desktop.

use crate::model::DriveCfg;
use std::path::PathBuf;

/// Windows: the id of the «Nubes» section of Explorer's navigation pane (YA! Box's own).
#[cfg(windows)]
const CLOUDS_CLSID: &str = "{6C2D3F58-1B7A-4E2C-9D35-5A0B8E7C4F21}";

/// Windows: the folder the «Nubes» section shows (one link per mounted cloud; the section's name
/// follows the language, the folder's stays).
#[cfg(windows)]
fn clouds_folder() -> PathBuf {
    crate::paths::data_dir().join("Nubes")
}

/// Windows: pins the «Nubes» folder to Explorer's navigation pane, for this person only (their
/// part of the registry; the uninstaller takes it away).
#[cfg(windows)]
fn pin_clouds_section() {
    let folder = clouds_folder();
    let _ = std::fs::create_dir_all(&folder);
    let name = crate::i18n::t("Nubes", "Clouds");
    let icon = std::env::current_exe().map(|e| format!("{},0", e.display())).unwrap_or_default();
    let base = format!("HKCU\\Software\\Classes\\CLSID\\{CLOUDS_CLSID}");
    let reg = |args: &[&str]| {
        let _ = std::process::Command::new("reg").args(args).output();
    };
    let target = folder.display().to_string();
    reg(&["add", &base, "/ve", "/d", name, "/f"]);
    reg(&["add", &format!("{base}\\DefaultIcon"), "/ve", "/d", &icon, "/f"]);
    reg(&["add", &base, "/v", "System.IsPinnedToNameSpaceTree", "/t", "REG_DWORD", "/d", "1", "/f"]);
    reg(&["add", &base, "/v", "SortOrderIndex", "/t", "REG_DWORD", "/d", "66", "/f"]);
    reg(&["add", &format!("{base}\\InProcServer32"), "/ve", "/t", "REG_EXPAND_SZ", "/d", "%SystemRoot%\\system32\\shell32.dll", "/f"]);
    reg(&["add", &format!("{base}\\Instance"), "/v", "CLSID", "/d", "{0E5AAE11-A475-4c5b-AB00-C66DE400274E}", "/f"]);
    reg(&["add", &format!("{base}\\Instance\\InitPropertyBag"), "/v", "Attributes", "/t", "REG_DWORD", "/d", "17", "/f"]);
    reg(&["add", &format!("{base}\\Instance\\InitPropertyBag"), "/v", "TargetFolderPath", "/t", "REG_EXPAND_SZ", "/d", &target, "/f"]);
    reg(&["add", &format!("{base}\\ShellFolder"), "/v", "FolderValueFlags", "/t", "REG_DWORD", "/d", "40", "/f"]);
    reg(&["add", &format!("{base}\\ShellFolder"), "/v", "Attributes", "/t", "REG_DWORD", "/d", "4034920525", "/f"]);
    reg(&["add", &format!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Desktop\\NameSpace\\{CLOUDS_CLSID}"), "/ve", "/d", name, "/f"]);
    reg(&["add", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\HideDesktopIcons\\NewStartPanel", "/v", CLOUDS_CLSID, "/t", "REG_DWORD", "/d", "1", "/f"]);
}

/// Linux: the file manager's bookmarks (GNOME Files and the other GTK ones read this file).
#[cfg(target_os = "linux")]
fn bookmarks_file() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| crate::paths::home().join(".config")).join("gtk-3.0/bookmarks")
}

/// A path as a file:// address (spaces and the other special characters escaped).
#[cfg(target_os = "linux")]
fn file_uri(path: &str) -> String {
    let mut out = String::from("file://");
    for b in path.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Linux: the disk gets (or loses) its own bookmark in the file manager's sidebar.
#[cfg(target_os = "linux")]
fn set_bookmark(mount_point: &str, label: &str, on: bool) {
    let file = bookmarks_file();
    let uri = file_uri(mount_point);
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let mut lines: Vec<String> = text.lines().filter(|l| l.split(' ').next() != Some(uri.as_str())).map(str::to_string).collect();
    if on {
        lines.push(format!("{uri} {label}"));
    }
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut out = lines.join("\n");
    out.push('\n');
    if out.trim() != text.trim() {
        let _ = std::fs::write(&file, out);
    }
}

/// The disk's icon files (.icns, .ico, .png): a disk in this system's look, light or dark as the
/// system is now, with its service's colour and letters. Made once per look.
pub fn icon_files(d: &DriveCfg) -> Option<(PathBuf, PathBuf, PathBuf)> {
    let (color, symbol) = crate::providers::look(&d.provider, &d.backend);
    let style = crate::icons::DiskStyle::host();
    let dark = crate::theme::system_is_dark();
    let service = if d.provider.is_empty() { d.backend.replace(' ', "-") } else { d.provider.clone() };
    let key = format!("{service}-{}-{}-v4", style.code(), if dark { "dark" } else { "light" });
    let dir = crate::paths::cache_dir().join("icons");
    let (icns, ico, png) = (dir.join(format!("{key}.icns")), dir.join(format!("{key}.ico")), dir.join(format!("{key}.png")));
    if !(icns.exists() && ico.exists() && png.exists()) {
        std::fs::create_dir_all(&dir).ok()?;
        let svg = crate::icons::disk_svg(color, symbol, style, dark);
        std::fs::write(&icns, crate::icons::icns_bytes(&svg).ok()?).ok()?;
        std::fs::write(&ico, crate::icons::ico_bytes(&svg).ok()?).ok()?;
        std::fs::write(&png, crate::icons::svg_png(&svg, 256).ok()?).ok()?;
    }
    Some((icns, ico, png))
}

/// The person's desktop folder (on Linux, the one named in user-dirs.dirs: «Escritorio»…).
#[cfg_attr(target_os = "macos", allow(dead_code))]
#[cfg_attr(windows, allow(dead_code))] // Windows asks the system for its Desktop.
pub fn desktop_dir() -> Option<PathBuf> {
    let home = crate::paths::home();
    if cfg!(target_os = "linux") {
        if let Ok(text) = std::fs::read_to_string(home.join(".config/user-dirs.dirs")) {
            for line in text.lines() {
                if let Some(v) = line.strip_prefix("XDG_DESKTOP_DIR=") {
                    let p = PathBuf::from(v.trim_matches('"').replace("$HOME", &home.display().to_string()));
                    if p.is_dir() {
                        return Some(p);
                    }
                }
            }
        }
    }
    let d = home.join("Desktop");
    d.is_dir().then_some(d)
}

#[cfg(windows)]
fn safe(label: &str) -> String {
    crate::mounts::safe_name(label)
}

#[cfg(windows)]
fn powershell(script: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
        .creation_flags(0x0800_0000)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// A disk has just mounted at `mount_point`.
pub fn on_mounted(d: &DriveCfg, mount_point: &str, on_desktop: bool) {
    let icons = icon_files(d);
    #[cfg(windows)]
    {
        let letter = mount_point.trim_end_matches('\\').trim_end_matches(':').to_string();
        if letter.len() == 1 {
            let key = format!("HKCU\\Software\\Classes\\Applications\\Explorer.exe\\Drives\\{letter}");
            if let Some((_, ico, _)) = &icons {
                let _ = std::process::Command::new("reg").args(["add", &format!("{key}\\DefaultIcon"), "/ve", "/d", &ico.display().to_string(), "/f"]).output();
            }
            let _ = std::process::Command::new("reg").args(["add", &format!("{key}\\DefaultLabel"), "/ve", "/d", &d.label, "/f"]).output();
            // The cloud, by itself, in the «Nubes» section of the navigation pane: a link to its
            // drive (a junction, which Explorer opens and unfolds like the folder it points to).
            pin_clouds_section();
            let link = clouds_folder().join(safe(&d.label));
            if !link.exists() {
                let made = std::process::Command::new("cmd")
                    .args(["/C", "mklink", "/J", &link.display().to_string(), &format!("{letter}:\\")])
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false);
                if !made {
                    // A network drive can't be a junction's target: a shortcut instead.
                    let script = format!(
                        "$s = (New-Object -ComObject WScript.Shell).CreateShortcut('{}.lnk'); $s.TargetPath = '{letter}:\\'; $s.Save()",
                        link.display().to_string().replace('\'', "''")
                    );
                    let _ = powershell(&script);
                }
            }
            if on_desktop {
                let ico = icons.as_ref().map(|i| i.1.display().to_string()).unwrap_or_default();
                let name = safe(&d.label).replace('\'', "''");
                let script = format!(
                    "$s = (New-Object -ComObject WScript.Shell).CreateShortcut([IO.Path]::Combine([Environment]::GetFolderPath('Desktop'), '{name}.lnk')); $s.TargetPath = '{letter}:\\'; $s.IconLocation = '{}'; $s.Description = 'YA! Box'; $s.Save()",
                    ico.replace('\'', "''")
                );
                let _ = powershell(&script);
            }
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // Its own bookmark in the file manager's sidebar.
        #[cfg(target_os = "linux")]
        set_bookmark(mount_point, &d.label, true);
        if on_desktop {
            if let Some(dir) = desktop_dir() {
                let icon = icons.as_ref().map(|i| i.2.display().to_string()).unwrap_or_else(|| "drive-harddisk".into());
                let file = dir.join(format!("yabox-{}.desktop", d.remote));
                let entry = format!("[Desktop Entry]\nType=Link\nName={}\nURL=file://{}\nIcon={}\nComment=YA! Box\n", d.label, mount_point, icon);
                if std::fs::write(&file, entry).is_ok() {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755));
                    // GNOME asks before opening a launcher it doesn't trust; YA! Box made it.
                    let _ = std::process::Command::new("gio").args(["set", &file.display().to_string(), "metadata::trusted", "true"]).output();
                }
            }
        }
    }
    let _ = (&icons, mount_point, on_desktop);
}

/// A disk was ejected: what was added for it goes.
pub fn on_unmounted(d: &DriveCfg, mount_point: &str) {
    #[cfg(windows)]
    {
        let letter = mount_point.trim_end_matches('\\').trim_end_matches(':').to_string();
        if letter.len() == 1 {
            let _ = std::process::Command::new("reg").args(["delete", &format!("HKCU\\Software\\Classes\\Applications\\Explorer.exe\\Drives\\{letter}"), "/f"]).output();
        }
        let name = safe(&d.label).replace('\'', "''");
        let _ = powershell(&format!("Remove-Item -LiteralPath ([IO.Path]::Combine([Environment]::GetFolderPath('Desktop'), '{name}.lnk')) -ErrorAction SilentlyContinue"));
        // Its link in «Nubes»: removing a junction removes only the link, never what it shows.
        let link = clouds_folder().join(safe(&d.label));
        let _ = std::fs::remove_dir(&link);
        let _ = std::fs::remove_file(PathBuf::from(format!("{}.lnk", link.display())));
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        #[cfg(target_os = "linux")]
        set_bookmark(mount_point, &d.label, false);
        if let Some(dir) = desktop_dir() {
            let _ = std::fs::remove_file(dir.join(format!("yabox-{}.desktop", d.remote)));
        }
    }
    let _ = (d, mount_point);
}

/// «Mostrar los discos en el Escritorio» changed. On the Mac it is Finder's own setting (disks and
/// connected servers on the desktop), applied by restarting Finder; elsewhere each disk's shortcut
/// is made or removed as it mounts.
pub fn desktop_setting_changed(on: bool) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let v = if on { "true" } else { "false" };
        for key in ["ShowExternalHardDrivesOnDesktop", "ShowMountedServersOnDesktop"] {
            let st = std::process::Command::new("defaults").args(["write", "com.apple.finder", key, "-bool", v]).status().map_err(|e| e.to_string())?;
            if !st.success() {
                return Err(format!("defaults: {st}"));
            }
        }
        let _ = std::process::Command::new("killall").arg("Finder").status();
    }
    let _ = on;
    Ok(())
}
