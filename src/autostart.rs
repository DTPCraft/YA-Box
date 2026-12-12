//! Opening YA! Box at login, to mount the disks marked «Montar al iniciar»: it starts as
//! `YABox --mount-all`, which mounts them with the engine in the background and closes (the
//! disks stay mounted). Each system its own way: a LaunchAgent on macOS, the Run key of the
//! registry on Windows, an autostart entry on Linux. Only done when the person ticks the option.

use std::path::PathBuf;

fn exe() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

#[cfg(target_os = "macos")]
fn agent() -> PathBuf {
    crate::paths::home().join("Library/LaunchAgents").join(format!("{}.plist", crate::brand::BUNDLE_ID))
}

pub fn is_on() -> bool {
    #[cfg(target_os = "macos")]
    {
        agent().exists()
    }
    #[cfg(windows)]
    {
        std::process::Command::new("reg")
            .args(["query", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run", "/v", crate::brand::NAME])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        crate::paths::home().join(".config/autostart/yabox.desktop").exists()
    }
}

pub fn set(on: bool) -> Result<(), String> {
    let exe = exe().ok_or("no se encuentra el programa")?;
    #[cfg(target_os = "macos")]
    {
        let path = agent();
        if on {
            let plist = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n\t<key>Label</key>\n\t<string>{}</string>\n\t<key>ProgramArguments</key>\n\t<array>\n\t\t<string>{}</string>\n\t\t<string>--mount-all</string>\n\t</array>\n\t<key>RunAtLoad</key>\n\t<true/>\n</dict>\n</plist>\n",
                crate::brand::BUNDLE_ID,
                exe.display().to_string().replace('&', "&amp;").replace('<', "&lt;")
            );
            std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
            std::fs::write(&path, plist).map_err(|e| e.to_string())
        } else {
            match std::fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e.to_string()),
            }
        }
    }
    #[cfg(windows)]
    {
        let key = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
        let status = if on {
            std::process::Command::new("reg").args(["add", key, "/v", crate::brand::NAME, "/t", "REG_SZ", "/d", &format!("\"{}\" --mount-all", exe.display()), "/f"]).status()
        } else {
            std::process::Command::new("reg").args(["delete", key, "/v", crate::brand::NAME, "/f"]).status()
        };
        match status {
            Ok(s) if s.success() || !on => Ok(()),
            Ok(s) => Err(format!("reg: {s}")),
            Err(e) => Err(e.to_string()),
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let path = crate::paths::home().join(".config/autostart/yabox.desktop");
        if on {
            let entry = format!("[Desktop Entry]\nType=Application\nName={}\nExec=\"{}\" --mount-all\nX-GNOME-Autostart-enabled=true\nNoDisplay=true\n", crate::brand::NAME, exe.display());
            std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
            std::fs::write(&path, entry).map_err(|e| e.to_string())
        } else {
            match std::fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e.to_string()),
            }
        }
    }
}
