//! The mounted disks in the system's own places, with their service's icon, as CloudMounter and
//! similar apps show them:
//!
//! - macOS: with macFUSE the disk mounts in /Volumes as a local disk (Finder's sidebar under
//!   Ubicaciones, every app's Open and Save windows, and the desktop when Finder shows disks
//!   there) with the service's icon (mounts.rs passes it). «Mostrar los discos en el Escritorio»
//!   turns on Finder's own setting for disks and servers on the desktop.
//! - Windows: the drive letter gets the service's icon and the disk's name in Explorer (This PC,
//!   the navigation pane, every Open and Save window), and a shortcut on the desktop.
//! - Linux: the disk mounts in the person's folder (file managers list it in their sidebar) and
//!   gets a launcher with the service's icon on the desktop.

use crate::model::DriveCfg;
use std::path::PathBuf;

/// The service's icon files, made once from its colour and glyph: (.icns, .ico, .png).
pub fn icon_files(d: &DriveCfg) -> Option<(PathBuf, PathBuf, PathBuf)> {
    let (color, glyph) = crate::providers::look(&d.provider, &d.backend);
    let key = if d.provider.is_empty() { d.backend.replace(' ', "-") } else { d.provider.clone() };
    let dir = crate::paths::cache_dir().join("icons");
    let (icns, ico, png) = (dir.join(format!("{key}.icns")), dir.join(format!("{key}.ico")), dir.join(format!("{key}.png")));
    if !(icns.exists() && ico.exists() && png.exists()) {
        std::fs::create_dir_all(&dir).ok()?;
        let svg = crate::icons::service_svg(color, glyph);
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
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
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
