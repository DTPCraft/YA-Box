//! Mounting a cloud as a disk of this computer, each system its own way:
//!
//! - Windows: a drive letter (`Y:`) through WinFsp, as a local disk (or a network drive).
//! - macOS: with macFUSE (or FUSE-T) when installed, each disk a local volume of its own (Finder
//!   lists it under Ubicaciones by its name); without it, the Mac's own NFS client, nothing to
//!   install (all the disks then show as one server, «localhost»). Both in `~/YA! Box/<disk>`.
//! - Linux: FUSE (the fuse3 package), in `~/YA! Box/<disk>`.
//!
//! With the full cache, every program can open, edit and save the disk's files in place: they
//! are kept on this computer while in use and uploaded in the background.

use crate::model::{DriveCfg, MountMethod};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The system lets programs mount disks (desktops yes; Android and iOS don't).
pub const CAN_MOUNT: bool = !cfg!(any(target_os = "android", target_os = "ios"));
/// The system's file windows (open, save, choose a folder) are there.
pub const HAS_FILE_DIALOGS: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// What to install so the disks behave as local disks, when it's missing: macFUSE on the Mac (the
/// disks then show with the computer's own, with their icon), WinFsp on Windows, FUSE on Linux.
pub fn driver_to_install(caps: &Caps) -> Option<&'static str> {
    use crate::i18n::t;
    if cfg!(target_os = "macos") && !caps.macfuse {
        Some(t("Instalar macFUSE (discos locales con su icono)…", "Install macFUSE (local disks with their icon)…"))
    } else if cfg!(windows) && !caps.winfsp {
        Some(t("Instalar WinFsp (necesario para montar)…", "Install WinFsp (needed to mount)…"))
    } else if cfg!(target_os = "linux") && !caps.fusermount {
        Some(t("Cómo instalar FUSE (necesario para montar)…", "How to install FUSE (needed to mount)…"))
    } else {
        None
    }
}

/// Where that driver is downloaded from its makers.
pub fn driver_url() -> &'static str {
    if cfg!(target_os = "macos") {
        "https://macfuse.github.io/"
    } else if cfg!(windows) {
        "https://winfsp.dev/rel/"
    } else {
        "https://github.com/libfuse/libfuse#installation"
    }
}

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
        if !CAN_MOUNT {
            return Some(t("En este sistema las nubes no se montan como discos: usa Explorar, Sincronizar, Duplicados, Renombrar e Índice.", "On this system clouds don't mount as disks: use Browse, Sync, Duplicates, Rename and Index."));
        }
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

/// Where a disk mounts when nobody chose: the next free letter on Windows; `~/YA! Box/<disk>`
/// elsewhere. With macFUSE the disk is a volume of its own wherever its folder is (Finder lists it
/// under Locations, on the desktop and in Open and Save by its name); the engine needs the folder
/// to exist, and only the system may make folders in /Volumes.
pub fn default_mount_point(d: &DriveCfg, _mount_type: &str, _caps: &Caps) -> String {
    if cfg!(windows) {
        return "*".into();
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
    // The disk's name (with the NFS of the Mac too: the engine then mounts it by that name, so
    // Finder shows «Google Drive» and not «localhost»).
    params["volname"] = json!(safe_name(&d.label));
    // macFUSE: a local disk (Finder lists it with the computer's disks, on the desktop and in every
    // Open and Save window) with the service's own icon.
    if cfg!(target_os = "macos") && caps.macfuse && (mount_type == "cmount" || mount_type == "mount2") {
        let mut opts = vec!["local".to_string()];
        if let Some((icns, _, _)) = crate::desktop::icon_files(d) {
            opts.push(format!("volicon={}", icns.display()));
        }
        params["option"] = json!(opts);
    }
    if cfg!(windows) {
        params["network_mode"] = json!(d.network);
    }
    Ok(Plan { mount_type, mount_point, params })
}

/// Makes the folder a disk mounts in (macOS and Linux), when it mounts in a folder: it must
/// exist and be empty.
pub fn prepare(mount_point: &str, _mount_type: &str, _caps: &Caps) -> Result<(), String> {
    if cfg!(windows) {
        return Ok(());
    }
    let p = PathBuf::from(mount_point);
    std::fs::create_dir_all(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let busy = std::fs::read_dir(&p).map(|mut rd| rd.any(|e| e.map(|e| e.file_name() != ".DS_Store").unwrap_or(false))).unwrap_or(false);
    if busy {
        return Err(crate::i18n::tf("La carpeta {} no está vacía: elige otra en Montaje.", "The folder {} isn't empty: choose another in Mount.", &[&p.display()]));
    }
    Ok(())
}

/// Whether a file is one a desktop keeps for itself in each folder (Finder's .DS_Store and ._
/// files, Windows' Thumbs.db and desktop.ini): they never go to the clouds.
pub fn is_desktop_junk(name: &str) -> bool {
    let n = name.to_lowercase();
    n == ".ds_store" || n.starts_with("._") || n == "thumbs.db" || n == "desktop.ini"
}

/// Removes such files from a disk's cache of opened files (YA! Box's own cache), with their
/// records: left there, the engine would keep trying to upload them.
pub fn purge_cache_junk(remote: &str) {
    let base = crate::paths::cache_dir().join("engine");
    for sub in ["vfs", "vfsMeta"] {
        let root = base.join(sub).join(remote);
        let mut stack = vec![root];
        while let Some(dir) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&dir) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                match e.file_type() {
                    Ok(t) if t.is_dir() => stack.push(p),
                    Ok(t) if t.is_file() && is_desktop_junk(&e.file_name().to_string_lossy()) => {
                        let _ = std::fs::remove_file(&p);
                    }
                    _ => {}
                }
            }
        }
    }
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
    // Phones and tablets: their own Files app shows YA! Box's folder; nothing to open here.
    if cfg!(any(target_os = "android", target_os = "ios")) {
        return;
    }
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

/// Opens a web page in the system's browser (on iPhone and iPad, Safari's view inside YA! Box:
/// YA! Box, and the engine waiting for the sign-in, keep running under it).
pub fn open_url(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(windows)]
    let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    #[cfg(target_os = "android")]
    if let Err(e) = android::open_url(url) {
        eprintln!("YA! Box: no se pudo abrir {url}: {e}");
    }
    #[cfg(target_os = "ios")]
    ios::open_url(url);
    #[cfg(all(unix, not(any(target_os = "macos", target_os = "android", target_os = "ios"))))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

/// Closes the sign-in page opened inside YA! Box (iPhone and iPad), once the sign-in is done.
pub fn close_browser() {
    #[cfg(target_os = "ios")]
    ios::close_browser();
}

#[cfg(target_os = "android")]
mod android {
    use jni::objects::{JObject, JValue};

    /// An «open this address» request (ACTION_VIEW), as any Android app opens a link.
    pub fn open_url(url: &str) -> Result<(), String> {
        let ctx = ndk_context::android_context();
        let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }.map_err(|e| e.to_string())?;
        let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
        let activity = unsafe { JObject::from_raw(ctx.context().cast()) };
        let result = (|| -> jni::errors::Result<()> {
            let jurl = env.new_string(url)?;
            let uri = env.call_static_method("android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[JValue::Object(&jurl)])?.l()?;
            let action = env.new_string("android.intent.action.VIEW")?;
            let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;Landroid/net/Uri;)V", &[JValue::Object(&action), JValue::Object(&uri)])?;
            // FLAG_ACTIVITY_NEW_TASK: the browser opens as its own task.
            env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(0x1000_0000)])?;
            env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
            Ok(())
        })();
        if result.is_err() {
            // A Java exception (no browser, say) must not stay pending.
            let _ = env.exception_clear();
        }
        result.map_err(|e| e.to_string())
    }
}

#[cfg(target_os = "ios")]
mod ios {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_foundation::{NSString, NSURL};

    // Safari's view (SFSafariViewController) lives in this framework.
    #[link(name = "SafariServices", kind = "framework")]
    extern "C" {}

    /// The view YA! Box shows its pages in (the top one of the app's window).
    unsafe fn top_controller() -> *mut AnyObject {
        let app: *mut AnyObject = msg_send![class!(UIApplication), sharedApplication];
        if app.is_null() {
            return std::ptr::null_mut();
        }
        let window: *mut AnyObject = msg_send![app, keyWindow];
        if window.is_null() {
            return std::ptr::null_mut();
        }
        let mut vc: *mut AnyObject = msg_send![window, rootViewController];
        while !vc.is_null() {
            let next: *mut AnyObject = msg_send![vc, presentedViewController];
            if next.is_null() {
                break;
            }
            vc = next;
        }
        vc
    }

    pub fn open_url(url: &str) {
        unsafe {
            let Some(u) = NSURL::URLWithString(&NSString::from_str(url)) else { return };
            let top = top_controller();
            if top.is_null() {
                return;
            }
            let safari: *mut AnyObject = msg_send![class!(SFSafariViewController), alloc];
            let safari: *mut AnyObject = msg_send![safari, initWithURL: &*u];
            if safari.is_null() {
                return;
            }
            let none: *const AnyObject = std::ptr::null();
            let _: () = msg_send![top, presentViewController: safari, animated: true, completion: none];
            // The view now belongs to the screen showing it.
            let _: () = msg_send![safari, release];
        }
    }

    pub fn close_browser() {
        unsafe {
            let app: *mut AnyObject = msg_send![class!(UIApplication), sharedApplication];
            if app.is_null() {
                return;
            }
            let window: *mut AnyObject = msg_send![app, keyWindow];
            if window.is_null() {
                return;
            }
            let root: *mut AnyObject = msg_send![window, rootViewController];
            if root.is_null() {
                return;
            }
            let shown: *mut AnyObject = msg_send![root, presentedViewController];
            if !shown.is_null() {
                let none: *const AnyObject = std::ptr::null();
                let _: () = msg_send![root, dismissViewControllerAnimated: true, completion: none];
            }
        }
    }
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
