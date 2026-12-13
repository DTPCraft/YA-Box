//! What YA! Box remembers: its settings and, for each connected disk, how it shows and mounts.
//! The connections themselves (accounts, keys, sign-in tokens) are kept by the engine in its
//! own file (yabox.conf), as rclone keeps them.

use crate::i18n::{t, Lang};
use serde::{Deserialize, Serialize};

/// How much of a disk's files are kept on this computer while they are used: «Completa» makes
/// the disk behave like a local one for every program (open, edit and save in place).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CacheMode {
    Off,
    Minimal,
    Writes,
    #[default]
    Full,
}

impl CacheMode {
    pub const ALL: [CacheMode; 4] = [CacheMode::Full, CacheMode::Writes, CacheMode::Minimal, CacheMode::Off];

    pub fn engine(self) -> &'static str {
        match self {
            CacheMode::Off => "off",
            CacheMode::Minimal => "minimal",
            CacheMode::Writes => "writes",
            CacheMode::Full => "full",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CacheMode::Full => t("Completa", "Full"),
            CacheMode::Writes => t("Al guardar", "On save"),
            CacheMode::Minimal => t("Mínima", "Minimal"),
            CacheMode::Off => t("Sin caché", "No cache"),
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            CacheMode::Full => t("Como un disco local: cualquier programa abre, edita y guarda en el sitio. Lo que se usa se guarda en este equipo y se sube en segundo plano.", "Like a local disk: any program opens, edits and saves in place. What is used is kept on this computer and uploaded in the background."),
            CacheMode::Writes => t("Lee directamente de la nube; lo que se guarda pasa antes por este equipo.", "Reads straight from the cloud; what is saved goes through this computer first."),
            CacheMode::Minimal => t("Casi sin copia local: algunos programas no podrán guardar en el disco.", "Almost no local copy: some programs won't be able to save on the disk."),
            CacheMode::Off => t("Solo para leer y copiar archivos enteros.", "Only for reading and copying whole files."),
        }
    }
}

/// How disks are mounted on macOS: the Mac's own NFS (nothing to install) or macFUSE/FUSE-T.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MountMethod {
    #[default]
    Auto,
    Nfs,
    Fuse,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Look {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct DriveCfg {
    /// Its name in the engine's settings (`google-drive`), what the engine calls it.
    pub remote: String,
    /// The name people see, and the disk's name in Finder and Explorer.
    pub label: String,
    /// The engine's kind of storage (`drive`, `onedrive`, `box`…).
    pub backend: String,
    /// Its entry in the catalogue (providers.rs), for its colour and icon.
    pub provider: String,
    /// A folder inside the cloud to mount instead of all of it.
    pub root: String,
    pub auto_mount: bool,
    pub read_only: bool,
    pub cache: CacheMode,
    /// The most the cache may take on this computer, in GB.
    pub cache_gb: u32,
    /// Where it mounts: a drive letter on Windows (`Y:`), a folder elsewhere; empty, automatic.
    pub mount_point: String,
    /// Windows: shown as a network drive instead of a local disk.
    pub network: bool,
    /// Included in the index (and so in searches and duplicates).
    pub indexed: bool,
    pub created: i64,
}

impl Default for DriveCfg {
    fn default() -> Self {
        DriveCfg {
            remote: String::new(),
            label: String::new(),
            backend: String::new(),
            provider: String::new(),
            root: String::new(),
            auto_mount: true,
            read_only: false,
            cache: CacheMode::Full,
            cache_gb: 10,
            mount_point: String::new(),
            network: false,
            indexed: true,
            created: 0,
        }
    }
}

impl DriveCfg {
    /// The engine's name for what this disk shows: `remote:` or `remote:folder`.
    pub fn fs(&self) -> String {
        format!("{}:{}", self.remote, self.root.trim_matches('/'))
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub lang: Option<Lang>,
    pub look: Look,
    pub drives: Vec<DriveCfg>,
    /// Closing the window leaves the disks mounted (the engine keeps running).
    pub keep_mounted: bool,
    pub start_at_login: bool,
    pub mount_method: MountMethod,
    /// The index also keeps the text of documents (txt, md, Word, LibreOffice…), to search inside.
    pub index_text: bool,
    pub index_text_kb: u32,
    pub left_open: bool,
    pub right_open: bool,
    pub rename_rules: Vec<crate::rename::RuleItem>,
    /// Folders kept alike (Comparar y sincronizar).
    pub pairs: Vec<crate::syncpairs::SyncPair>,
    pub welcome_seen: bool,
    /// YA! Box's own keys at each service (Ajustes ▸ Identidad), by kind of storage.
    pub identity: std::collections::HashMap<String, crate::identity::Keys>,
    /// Mounted disks also show on the desktop (with their service's icon).
    pub desktop_icons: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: None,
            look: Look::System,
            drives: vec![],
            keep_mounted: true,
            start_at_login: false,
            mount_method: MountMethod::Auto,
            index_text: false,
            index_text_kb: 512,
            left_open: true,
            right_open: true,
            rename_rules: crate::rename::default_rules(),
            pairs: vec![],
            welcome_seen: false,
            identity: Default::default(),
            desktop_icons: true,
        }
    }
}

impl Settings {
    pub fn load() -> Settings {
        std::fs::read_to_string(crate::paths::settings_file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        let path = crate::paths::settings_file();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }

    pub fn drive(&self, remote: &str) -> Option<&DriveCfg> {
        self.drives.iter().find(|d| d.remote == remote)
    }

    pub fn drive_mut(&mut self, remote: &str) -> Option<&mut DriveCfg> {
        self.drives.iter_mut().find(|d| d.remote == remote)
    }
}
