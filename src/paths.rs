//! Where YA! Box keeps things on each system.
//!
//! - macOS: `~/Library/Application Support/YA! Box`, caches in `~/Library/Caches/YA! Box`.
//! - Windows: `%APPDATA%\YA! Box`, caches in `%LOCALAPPDATA%\YA! Box\Cache`.
//! - Linux: `$XDG_DATA_HOME/YA! Box` (`~/.local/share/YA! Box`), caches in `~/.cache/yabox`.
//!
//! The disks mount (on macOS and Linux) in `~/YA! Box/<disk>`; on Windows each one gets a drive
//! letter. `YABOX_HOME` moves everything into another folder (tests, a portable copy).

use std::path::PathBuf;

/// The person's home folder (HOME, or USERPROFILE on Windows).
pub fn home() -> PathBuf {
    std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_default()
}

fn env_dir(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Settings, the engine's connections (yabox.conf), the index.
pub fn data_dir() -> PathBuf {
    if let Some(p) = env_dir("YABOX_HOME") {
        return p;
    }
    let parent = if cfg!(any(target_os = "macos", target_os = "ios")) {
        home().join("Library/Application Support")
    } else if cfg!(windows) {
        env_dir("APPDATA").unwrap_or_else(|| home().join("AppData").join("Roaming"))
    } else {
        env_dir("XDG_DATA_HOME").unwrap_or_else(|| home().join(".local/share"))
    };
    parent.join(crate::brand::FOLDER)
}

/// Files that can be made again: the disks' cache of opened files, the engine's log.
pub fn cache_dir() -> PathBuf {
    if let Some(p) = env_dir("YABOX_HOME") {
        return p.join("Cache");
    }
    if cfg!(any(target_os = "macos", target_os = "ios")) {
        home().join("Library/Caches").join(crate::brand::FOLDER)
    } else if cfg!(windows) {
        env_dir("LOCALAPPDATA").unwrap_or_else(|| home().join("AppData").join("Local")).join(crate::brand::FOLDER).join("Cache")
    } else {
        env_dir("XDG_CACHE_HOME").unwrap_or_else(|| home().join(".cache")).join(crate::brand::ID)
    }
}

/// The engine's own settings file: the clouds' connections (rclone's format; passwords obscured,
/// sign-in tokens as each service gives them).
pub fn engine_config() -> PathBuf {
    data_dir().join("yabox.conf")
}

/// Where the running engine can be reached (its port and its password for this session).
pub fn engine_state() -> PathBuf {
    data_dir().join("engine.json")
}

pub fn settings_file() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn index_dir() -> PathBuf {
    data_dir().join("index")
}

pub fn engine_log() -> PathBuf {
    cache_dir().join("engine.log")
}

/// The folder the disks mount in (macOS and Linux): `~/YA! Box`.
pub fn mount_root() -> PathBuf {
    if let Some(p) = env_dir("YABOX_MOUNTS") {
        return p;
    }
    home().join(crate::brand::FOLDER)
}

/// Phones and tablets: the folder downloads go to, which the system's Files app shows (iPhone
/// and iPad: On My iPhone ▸ YA! Box; Android: Android/data/app.yabox/files/YA! Box).
#[cfg(any(target_os = "android", target_os = "ios"))]
pub fn user_files() -> PathBuf {
    if cfg!(target_os = "ios") {
        return home().join("Documents");
    }
    env_dir("YABOX_USER_FILES").unwrap_or_else(home).join(crate::brand::FOLDER)
}

/// The engine's program: beside YA! Box's (installed copies), else the one built in
/// engine/bin while developing, else `YABOX_ENGINE`, else an rclone on the PATH. On Android it
/// is libyaboxengine.so, which Android installs beside YA! Box's own library.
#[cfg_attr(target_os = "ios", allow(dead_code))]
pub fn engine_program() -> Option<PathBuf> {
    if let Some(p) = env_dir("YABOX_ENGINE").filter(|p| p.is_file()) {
        return Some(p);
    }
    #[cfg(target_os = "android")]
    return android_engine();
    #[cfg(not(target_os = "android"))]
    desktop_engine()
}

/// Android: YA! Box's library is mapped from its folder, and the engine is beside it.
#[cfg(target_os = "android")]
fn android_engine() -> Option<PathBuf> {
    let maps = std::fs::read_to_string("/proc/self/maps").ok()?;
    maps.lines()
        .filter_map(|l| l.find('/').map(|i| &l[i..]))
        .filter(|p| p.ends_with("/libyabox_mobile.so"))
        .filter_map(|p| std::path::Path::new(p).parent().map(|d| d.join("libyaboxengine.so")))
        .find(|p| p.is_file())
}

#[cfg(not(target_os = "android"))]
#[cfg_attr(target_os = "ios", allow(dead_code))]
fn desktop_engine() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let beside = dir.join(crate::brand::ENGINE);
            if beside.is_file() {
                return Some(beside);
            }
            // Linux package: /usr/lib/yabox/yabox-engine next to /usr/lib/yabox/YABox.
            let lib = dir.join("../lib/yabox").join(crate::brand::ENGINE);
            if lib.is_file() {
                return Some(lib);
            }
        }
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("engine/bin");
    let os = if cfg!(target_os = "macos") {
        "darwin"
    } else if cfg!(windows) {
        "windows"
    } else {
        "linux"
    };
    let arch = if cfg!(target_arch = "aarch64") { "arm64" } else { "amd64" };
    for d in [format!("{os}-{arch}"), format!("{os}-universal")] {
        let p = dev.join(d).join(crate::brand::ENGINE);
        if p.is_file() {
            return Some(p);
        }
    }
    let rclone = if cfg!(windows) { "rclone.exe" } else { "rclone" };
    std::env::var_os("PATH").and_then(|paths| std::env::split_paths(&paths).map(|d| d.join(rclone)).find(|p| p.is_file()))
}
