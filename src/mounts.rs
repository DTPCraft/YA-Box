//! Mounting a cloud as a disk of this computer, each system its own way:
//!
//! - Windows: a drive letter (`Y:`) through WinFsp, as a local disk (or a network drive).
//! - macOS: with the Mac's own NFS client, nothing to install (the disk appears in Finder's
//!   sidebar); with macFUSE (or FUSE-T) when installed and chosen, in /Volumes like any disk.
//! - Linux: FUSE (the fuse3 package), in `~/YA! Box/<disk>`.
//!
//! With the full cache, every program can open, edit and save the disk's files in place: they
//! are kept on this computer while in use and uploaded in the background.

use crate::model::{DriveCfg, MountMethod};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// What this computer can mount with.
#[derive(Clone, Debug, Default)]
pub struct Caps {
    /// The engine's ways of mounting (`mount/types`).
    pub types: Vec<String>,
    pub winfsp: bool,
    pub macfuse: bool,
    pub fuset: bool,
    pub fusermount: bool,
}

pub fn winfsp_installed() -> bool {
    if !cfg!(windows) {
        return false;
    }
    let pf86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".into());
    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".into());
    [pf86, pf].iter().any(|base| {
        let bin = Path::new(base).join("WinFsp").join("bin");
        bin.join("winfsp-x64.dll").exists() || bin.join("winfsp-a64.dll").exists()
    })
}

pub fn macfuse_installed() -> bool {
    cfg!(target_os = "macos") && (Path::new("/Library/Filesystems/macfuse.fs").exists() || Path::new("/usr/local/lib/libfuse.2.dylib").exists())
}

pub fn fuset_installed() -> bool {
    // `exists` follows the link: a FUSE-T left half uninstalled doesn't count.
    cfg!(target_os = "macos") && Path::new("/usr/local/lib/libfuse-t.dylib").exists() && Path::new("/Library/Application Support/fuse-t").exists()
}

pub fn fusermount_installed() -> bool {
    if !cfg!(target_os = "linux") {
        return false;
    }
    let paths = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&paths).any(|d| d.join("fusermount3").is_file() || d.join("fusermount").is_file())
}

pub fn caps(types: Vec<String>) -> Caps {
    Caps { types, winfsp: winfsp_installed(), macfuse: macfuse_installed(), fuset: fuset_installed(), fusermount: fusermount_installed() }
}

impl Caps {
    fn has(&self, t: &str) -> bool {
        self.types.iter().any(|x| x == t)
    }

    /// What mounting needs that this computer lacks, in plain words (None: ready).
    pub fn missing(&self) -> Option<&'static str> {
        use crate::i18n::t;
        if cfg!(windows) && !self.winfsp {
            return Some(t("Para montar las nubes como unidades, Windows necesita WinFsp (gratuito).", "To mount clouds as drives, Windows needs WinFsp (free)."));
        }
        if cfg!(target_os = "linux") && !self.fusermount {
            return Some(t("Para montar las nubes como discos, instala FUSE: sudo apt install fuse3", "To mount clouds as disks, install FUSE: sudo apt install fuse3"));
        }
        if self.types.is_empty() {
            return Some(t("El motor no sabe montar discos en este sistema.", "The engine can't mount disks on this system."));
        }
        None
    }

    /// How disks will mount here, in a few words.
    pub fn method_label(&self, method: MountMethod) -> String {
        use crate::i18n::t;
        if cfg!(windows) {
            return t("Unidad de Windows (WinFsp)", "Windows drive (WinFsp)").into();
        }
        if cfg!(target_os = "linux") {
            return t("Disco FUSE", "FUSE disk").into();
        }
        match self.mac_type(method) {
            Some("cmount") if self.macfuse => "macFUSE".into(),
            Some("cmount") => "FUSE-T".into(),
            Some("mount2") => "macFUSE".into(),
            Some(_) => t("NFS del Mac (sin instalar nada)", "The Mac's NFS (nothing to install)").into(),
            None => t("No disponible", "Not available").into(),
        }
    }

    fn mac_type(&self, method: MountMethod) -> Option<&'static str> {
        let fuse = if self.has("cmount") && (self.macfuse || self.fuset) {
            Some("cmount")
        } else if self.has("mount2") && self.macfuse {
            Some("mount2")
        } else {
            None
        };
        let nfs = self.has("nfsmount").then_some("nfsmount");
        match method {
            MountMethod::Nfs => nfs,
            MountMethod::Fuse => fuse.or(nfs),
            MountMethod::Auto => (if self.macfuse { fuse } else { None }).or(nfs).or(fuse),
        }
    }
}

/// A name that works as a folder or volume name on every system.
pub fn safe_name(label: &str) -> String {
    let s: String = label.chars().map(|c| if "/\\:*?\"<>|".contains(c) || c.is_control() { '-' } else { c }).collect();
    let s = s.trim().trim_matches('.').to_string();
    if s.is_empty() {
        "Disco".into()
    } else {
        s
    }
}

/// Where a disk mounts when nobody chose: the next free letter on Windows; `/Volumes/<disk>`
/// with macFUSE; `~/YA! Box/<disk>` otherwise.
pub fn default_mount_point(d: &DriveCfg, mount_type: &str, caps: &Caps) -> String {
    if cfg!(windows) {
        return "*".into();
    }
    if cfg!(target_os = "macos") && (mount_type == "mount2" || (mount_type == "cmount" && caps.macfuse)) {
        return format!("/Volumes/{}", safe_name(&d.label));
    }
    crate::paths::mount_root().join(safe_name(&d.label)).display().to_string()
}

/// What to ask the engine: its way of mounting, the place and the options.
pub struct Plan {
    pub mount_type: String,
    pub mount_point: String,
    pub params: Value,
}

pub fn plan(d: &DriveCfg, caps: &Caps, method: MountMethod) -> Result<Plan, String> {
    if let Some(m) = caps.missing() {
        return Err(m.into());
    }
    let mount_type = if cfg!(windows) {
        "cmount".to_string()
    } else if cfg!(target_os = "macos") {
        caps.mac_type(method).ok_or_else(|| crate::i18n::t("No hay forma de montar disponible.", "No way of mounting is available.").to_string())?.to_string()
    } else if caps.has("mount") {
        "mount".into()
    } else {
        caps.types.first().cloned().unwrap_or_else(|| "mount".into())
    };
    let mount_point = if d.mount_point.trim().is_empty() { default_mount_point(d, &mount_type, caps) } else { d.mount_point.trim().to_string() };
    let mut params = json!({
        "fs": d.fs(),
        "mountPoint": mount_point,
        "mountType": mount_type,
        "vfs_cache_mode": d.cache.engine(),
        "vfs_cache_max_size": format!("{}G", d.cache_gb.max(1)),
        "vfs_cache_max_age": "72h",
        "dir_cache_time": "2m",
        "read_only": d.read_only,
    });
    if mount_type != "nfsmount" {
        params["volname"] = json!(safe_name(&d.label));
    }
    if cfg!(windows) {
        params["network_mode"] = json!(d.network);
    }
    Ok(Plan { mount_type, mount_point, params })
}

/// Makes the folder a disk mounts in (macOS and Linux), when it mounts in a folder: it must
/// exist and be empty.
pub fn prepare(mount_point: &str, mount_type: &str, caps: &Caps) -> Result<(), String> {
    if cfg!(windows) || mount_point.starts_with("/Volumes/") && (mount_type == "mount2" || (mount_type == "cmount" && caps.macfuse)) {
        return Ok(());
    }
    let p = PathBuf::from(mount_point);
    std::fs::create_dir_all(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let busy = std::fs::read_dir(&p).map(|mut rd| rd.any(|e| e.map(|e| e.file_name() != ".DS_Store").unwrap_or(false))).unwrap_or(false);
    if busy {
        return Err(crate::i18n::ts(format!("La carpeta {} no está vacía: elige otra en Montaje.", p.display()), format!("The folder {} isn't empty: choose another in Mount.", p.display())));
    }
    Ok(())
}

/// After ejecting, the empty folder it used is removed (only if it is ours and empty).
pub fn tidy(mount_point: &str) {
    let p = Path::new(mount_point);
    if p.starts_with(crate::paths::mount_root()) {
        let _ = std::fs::remove_file(p.join(".DS_Store"));
        let _ = std::fs::remove_dir(p);
    }
}

/// Opens a folder (or a mounted disk) in Finder, Explorer or the desktop's file manager.
pub fn open_folder(path: &str) {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let target = if cfg!(windows) && path.len() == 2 && path.ends_with(':') { format!("{path}\\") } else { path.to_string() };
    let _ = std::process::Command::new(program).arg(target).spawn();
}

/// Opens a web page in the system's browser.
pub fn open_url(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(windows)]
    let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

/// Windows: the letters free for a new drive (D: to Z:).
pub fn free_letters() -> Vec<String> {
    if !cfg!(windows) {
        return vec![];
    }
    ('D'..='Z').map(|c| format!("{c}:")).filter(|l| !Path::new(&format!("{l}\\")).exists()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_prefers_nfs_without_macfuse() {
        let caps = Caps { types: vec!["mount2".into(), "nfsmount".into()], ..Default::default() };
        if cfg!(target_os = "macos") {
            assert_eq!(caps.mac_type(MountMethod::Auto), Some("nfsmount"));
            let with = Caps { macfuse: true, types: vec!["cmount".into(), "nfsmount".into()], ..Default::default() };
            assert_eq!(with.mac_type(MountMethod::Auto), Some("cmount"));
            assert_eq!(with.mac_type(MountMethod::Nfs), Some("nfsmount"));
        }
    }

    #[test]
    fn names_are_safe() {
        assert_eq!(safe_name("Fotos: 2026/Viaje"), "Fotos- 2026-Viaje");
        assert_eq!(safe_name("  "), "Disco");
    }
}
