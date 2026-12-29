//! YA! Box's state and its conversation with the engine. The engine (rclone) does the work in
//! the background; every call is made from a worker thread and its answer comes back here as a
//! message, so the window never waits. The window itself is drawn in shell.rs and the ui_*.rs
//! files.

use crate::engine::Rc;
use crate::i18n::{t, tf};
use crate::index::{DriveIndex, FileKind};
use crate::model::{DriveCfg, Look, Settings};
use crate::theme::{self, Pal};
use eframe::egui;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Drives,
    Browse,
    Sync,
    Dupes,
    Rename,
    Index,
}

impl Mode {
    pub const ALL: [Mode; 6] = [Mode::Drives, Mode::Browse, Mode::Sync, Mode::Dupes, Mode::Rename, Mode::Index];

    pub fn label(self) -> &'static str {
        match self {
            Mode::Drives => t("Discos", "Disks"),
            Mode::Browse => t("Explorar", "Browse"),
            Mode::Sync => t("Sincronizar", "Sync"),
            Mode::Dupes => t("Duplicados", "Duplicates"),
            Mode::Rename => t("Renombrar", "Rename"),
            Mode::Index => t("Índice", "Index"),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Mode::Drives => "hard-drive",
            Mode::Browse => "folder-open",
            Mode::Sync => "arrow-right-left",
            Mode::Dupes => "copy",
            Mode::Rename => "text-cursor-input",
            Mode::Index => "scan-search",
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            Mode::Drives => t("Tus nubes como discos de este equipo: montar, expulsar y ajustar cada una.", "Your clouds as disks of this computer: mount, eject and set up each one."),
            Mode::Browse => t("Los archivos de cada nube: subir, descargar, copiar entre nubes, renombrar y compartir.", "Each cloud's files: upload, download, copy between clouds, rename and share."),
            Mode::Sync => t("Compara dos carpetas y mantenlas iguales, en dos vías o en una.", "Compare two folders and keep them alike, both ways or one way."),
            Mode::Dupes => t("Encuentra archivos repetidos en uno o varios discos y libera espacio.", "Find repeated files on one or more disks and free up space."),
            Mode::Rename => t("Renombra muchos archivos a la vez con reglas y vista previa.", "Rename many files at once with rules and a preview."),
            Mode::Index => t("Busca al instante en todos tus discos, montados o no, por nombre o por contenido.", "Search all your disks instantly, mounted or not, by name or by content."),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct About {
    pub total: i64,
    pub used: i64,
    pub free: i64,
}

#[derive(Clone, Debug, Default)]
pub struct DriveRt {
    pub about: Option<About>,
    pub mounted: Option<String>,
    pub busy: Option<String>,
    pub error: Option<String>,
    /// The engine has no connection with this name any more.
    pub missing: bool,
}

pub enum Msg {
    Engine(Result<(Rc, bool), String>),
    EngineInfo { version: String, types: Vec<String> },
    Remotes(Result<Vec<(String, String)>, String>),
    About(String, Result<About, String>),
    Mounted(String, Result<String, String>),
    Unmounted(String, Result<(), String>),
    Mounts(Vec<(String, String)>),
    Stats(Value),
    Listing { token: u64, result: Result<Vec<crate::index::Entry>, String> },
    Wizard(Result<Value, String>),
    Providers(Result<Vec<Value>, String>),
    IndexProgress(String, String),
    IndexDone(String, Result<DriveIndex, String>),
    DupesProgress(String),
    DupesDone(Result<Vec<crate::dupes::Group>, String>),
    DupesRemoved(Vec<(String, String, Result<(), String>)>),
    RenameFiles { key: (String, String, bool), result: Result<(Vec<(String, i64)>, Vec<String>), String> },
    RenameStep(usize, Result<(), String>),
    RenameDone(Vec<(String, String, String)>),
    Compare(Result<Vec<(crate::syncpairs::Diff, String)>, String>),
    SyncDone(usize, Result<String, String>),
    Toast(String, bool),
    /// A page to open in the browser (a sign-in, on phones and tablets).
    OpenUrl(String),
    /// The sign-in page shown inside YA! Box (iPhone and iPad) is no longer needed.
    CloseBrowser,
    OpDone { refresh: bool, result: Result<String, String> },
    Link(Result<String, String>),
}

/// Sends a message to the window and wakes it.
#[derive(Clone)]
pub struct Tx {
    tx: Sender<Msg>,
    pub ctx: egui::Context,
}

impl Tx {
    pub fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
        self.ctx.request_repaint();
    }
}

pub struct Toast {
    pub text: String,
    pub error: bool,
    pub until: f64,
}

/// The small windows of the YA! Box and Ayuda menus.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Info {
    About,
    Licences,
}

/// A question before doing something that can't be undone.
pub struct Confirm {
    pub title: String,
    pub body: String,
    pub button: String,
    pub danger: bool,
    pub action: ConfirmAction,
}

pub enum ConfirmAction {
    RemoveDrive(String),
    DeleteFiles(String, Vec<(String, bool)>),
    DeleteDupes,
    MoveDupes,
    Sync(usize),
    Rename,
}

pub struct Browse {
    pub remote: String,
    pub path: String,
    pub items: Vec<crate::index::Entry>,
    pub loading: bool,
    pub token: u64,
    pub selected: HashSet<String>,
    pub error: Option<String>,
    pub renaming: Option<(String, String)>,
    pub new_folder: Option<String>,
    /// Copy or move the selection to another disk: (disk, folder, move).
    pub transfer_to: Option<(String, String, bool)>,
    pub filter: String,
}

pub struct DupesUi {
    pub scope: HashSet<String>,
    pub crit: crate::dupes::Criterion,
    pub min_kb: u32,
    pub kind: Option<FileKind>,
    pub keep: crate::dupes::Keep,
    pub running: Option<String>,
    pub groups: Vec<crate::dupes::Group>,
    pub searched: bool,
    pub cancel: Arc<AtomicBool>,
    pub error: Option<String>,
    pub refresh_first: bool,
}

pub struct RenameUi {
    pub remote: String,
    pub folder: String,
    pub recursive: bool,
    pub filter: String,
    pub loaded: Option<(String, String, bool)>,
    pub loading: bool,
    pub files: Vec<(String, i64)>,
    pub others: Vec<String>,
    pub plan: Vec<crate::rename::PlanItem>,
    pub plan_key: String,
    pub running: Option<(usize, usize)>,
    pub undo: Vec<(String, String, String)>,
    pub error: Option<String>,
}

pub struct SyncUi {
    pub selected: usize,
    pub results: Vec<(crate::syncpairs::Diff, String)>,
    pub compared: Option<usize>,
    pub filter: Option<crate::syncpairs::Diff>,
    pub running: Option<String>,
    pub cancel: Arc<AtomicBool>,
    pub dry_run: bool,
    pub error: Option<String>,
}

pub struct IndexUi {
    pub query: String,
    pub kind: Option<FileKind>,
    pub in_text: bool,
    pub hits: Vec<crate::index::Hit>,
    pub total: usize,
    pub key: String,
    pub selected: Option<usize>,
    pub busy: HashMap<String, String>,
    pub cancel: HashMap<String, Arc<AtomicBool>>,
}

pub struct App {
    pub settings: Settings,
    pub pal: Pal,
    pub dark: bool,
    pub mode: Mode,
    pub rc: Option<Rc>,
    pub engine_error: Option<String>,
    pub engine_started_here: bool,
    pub engine_version: String,
    pub caps: crate::mounts::Caps,
    pub caps_known: bool,
    pub rt: HashMap<String, DriveRt>,
    pub selected: Option<String>,
    pub tx: Tx,
    pub rx: Receiver<Msg>,
    pub toasts: Vec<Toast>,
    pub wizard: Option<crate::ui_add::Wizard>,
    pub settings_open: bool,
    pub confirm: Option<Confirm>,
    pub browse: Browse,
    pub indexes: HashMap<String, DriveIndex>,
    pub index_ui: IndexUi,
    pub dupes: DupesUi,
    pub ren: RenameUi,
    pub sync: SyncUi,
    pub stats: Option<Value>,
    pub all_providers: Option<Vec<Value>>,
    pub mounted_once: bool,
    pub last_poll: f64,
    pub last_about: f64,
    pub frame: u64,
    pub screenshot: Option<PathBuf>,
    pub shot_started: Option<f64>,
    pub shot_requested: bool,
    pub shot_asked_at: f64,
    /// The frame (and the time) the test picture's mode was opened at: the picture waits for its
    /// windows to finish appearing.
    pub shot_mode_frame: Option<u64>,
    pub shot_mode_time: Option<f64>,
    pub shot_image: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
    pub top_search: String,
    pub info: Option<Info>,
    /// The Mac's own menu bar.
    #[cfg(target_os = "macos")]
    pub native_menu: Option<crate::menus::NativeMenu>,
}

pub fn system_dark(ctx: &egui::Context) -> bool {
    ctx.system_theme().map(|t| t == egui::Theme::Dark).unwrap_or(true)
}

impl App {
    pub fn new(cc: &eframe::CreationContext, screenshot: Option<PathBuf>) -> App {
        crate::trace("ventana creada");
        let mut settings = Settings::load();
        // The login item as the system has it (it may have been removed by hand).
        if crate::mounts::CAN_MOUNT {
            settings.start_at_login = crate::autostart::is_on();
        }
        crate::i18n::set(settings.lang.unwrap_or_else(crate::i18n::Lang::system));
        theme::install_fonts(&cc.egui_ctx);
        let dark = match settings.look {
            Look::Dark => true,
            Look::Light => false,
            Look::System => system_dark(&cc.egui_ctx),
        };
        let pal = Pal::new(dark);
        theme::apply_style(&cc.egui_ctx, &pal);
        let (tx, rx) = std::sync::mpsc::channel();
        let tx = Tx { tx, ctx: cc.egui_ctx.clone() };
        // The engine: found running or started, in the background.
        {
            let tx = tx.clone();
            std::thread::spawn(move || {
                let r = crate::engine::connect_or_start();
                tx.send(Msg::Engine(r));
            });
        }
        let mut indexes = HashMap::new();
        for d in &settings.drives {
            if let Some(ix) = crate::index::load(&d.remote) {
                indexes.insert(d.remote.clone(), ix);
            }
        }
        let selected = settings.drives.first().map(|d| d.remote.clone());
        let scope: HashSet<String> = settings.drives.iter().map(|d| d.remote.clone()).collect();
        let first_remote = selected.clone().unwrap_or_default();
        App {
            pal,
            dark,
            mode: Mode::Drives,
            rc: None,
            engine_error: None,
            engine_started_here: false,
            engine_version: String::new(),
            caps: Default::default(),
            caps_known: false,
            rt: HashMap::new(),
            selected,
            tx,
            rx,
            toasts: vec![],
            wizard: None,
            settings_open: false,
            confirm: None,
            browse: Browse { remote: first_remote.clone(), path: String::new(), items: vec![], loading: false, token: 0, selected: HashSet::new(), error: None, renaming: None, new_folder: None, transfer_to: None, filter: String::new() },
            indexes,
            index_ui: IndexUi { query: String::new(), kind: None, in_text: true, hits: vec![], total: 0, key: "\u{1}".into(), selected: None, busy: HashMap::new(), cancel: HashMap::new() },
            dupes: DupesUi { scope, crit: crate::dupes::Criterion::Content, min_kb: 1, kind: None, keep: crate::dupes::Keep::Newest, running: None, groups: vec![], searched: false, cancel: Arc::new(AtomicBool::new(false)), error: None, refresh_first: false },
            ren: RenameUi { remote: first_remote, folder: String::new(), recursive: false, filter: String::new(), loaded: None, loading: false, files: vec![], others: vec![], plan: vec![], plan_key: String::new(), running: None, undo: vec![], error: None },
            sync: SyncUi { selected: 0, results: vec![], compared: None, filter: None, running: None, cancel: Arc::new(AtomicBool::new(false)), dry_run: false, error: None },
            stats: None,
            all_providers: None,
            mounted_once: false,
            last_poll: 0.0,
            last_about: 0.0,
            frame: 0,
            screenshot,
            shot_started: None,
            shot_requested: false,
            shot_asked_at: 0.0,
            shot_mode_frame: None,
            shot_mode_time: None,
            shot_image: Arc::new(Mutex::new(None)),
            top_search: String::new(),
            info: None,
            #[cfg(target_os = "macos")]
            native_menu: Some(crate::menus::NativeMenu::install(&cc.egui_ctx)),
            settings,
        }
    }

    pub fn toast(&mut self, text: impl Into<String>, error: bool) {
        // The engine's own words speak of YA! Box.
        self.toasts.push(Toast { text: crate::identity::brand(&text.into()), error, until: 0.0 });
    }

    pub fn save(&self) {
        self.settings.save();
    }

    /// Runs `f` on a worker thread with the engine, if it is ready.
    pub fn work(&self, f: impl FnOnce(Rc, Tx) + Send + 'static) -> bool {
        match self.rc.clone() {
            Some(rc) => {
                let tx = self.tx.clone();
                std::thread::spawn(move || f(rc, tx));
                true
            }
            None => false,
        }
    }

    pub fn drive(&self, remote: &str) -> Option<&DriveCfg> {
        self.settings.drive(remote)
    }

    pub fn rt(&self, remote: &str) -> DriveRt {
        self.rt.get(remote).cloned().unwrap_or_default()
    }

    pub fn is_mounted(&self, remote: &str) -> bool {
        self.rt.get(remote).and_then(|r| r.mounted.as_ref()).is_some()
    }

    pub fn any_mounted(&self) -> bool {
        self.rt.values().any(|r| r.mounted.is_some())
    }

    // ---- The engine's answers ----

    pub fn drain(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            self.handle(m);
        }
    }

    fn handle(&mut self, m: Msg) {
        match m {
            Msg::Engine(Ok((rc, started))) => {
                crate::trace(if started { "motor arrancado" } else { "motor encontrado ya en marcha" });
                // Started by this window (not found running): a test picture stops it again.
                self.engine_started_here = started;
                self.rc = Some(rc);
                self.engine_error = None;
                self.refresh_remotes();
                self.work(|rc, tx| {
                    let version = crate::engine::version(&rc);
                    let types = rc.call("mount/types", json!({})).ok().and_then(|v| v.get("mountTypes").and_then(|a| a.as_array()).map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_string)).collect())).unwrap_or_default();
                    tx.send(Msg::EngineInfo { version, types });
                });
                self.poll_mounts();
            }
            Msg::Engine(Err(e)) => self.engine_error = Some(e),
            Msg::EngineInfo { version, types } => {
                crate::trace("motor listo (versión y formas de montar)");
                self.engine_version = version;
                self.caps = crate::mounts::caps(types);
                self.caps_known = true;
                // Test pictures of each mode (YABOX_SHOT_MODE=browse|sync|dupes|rename|index).
                if self.screenshot.is_some() {
                    self.shot_mode_actions();
                    self.shot_mode_frame = Some(self.frame);
                }
                // The disks marked «Montar al iniciar», once per start (never for test pictures).
                if !self.mounted_once && self.screenshot.is_none() {
                    self.mounted_once = true;
                    let auto: Vec<String> = self.settings.drives.iter().filter(|d| d.auto_mount).map(|d| d.remote.clone()).collect();
                    for r in auto {
                        if !self.is_mounted(&r) {
                            self.mount(&r);
                        }
                    }
                }
            }
            Msg::Remotes(Ok(list)) => {
                let names: HashSet<String> = list.iter().map(|(n, _)| n.clone()).collect();
                let mut changed = false;
                for (name, backend) in &list {
                    if self.settings.drive(name).is_none() {
                        let provider = crate::providers::by_backend(backend).map(|p| p.id.to_string()).unwrap_or_default();
                        self.settings.drives.push(DriveCfg { remote: name.clone(), label: name.clone(), backend: backend.clone(), provider, created: crate::fmtx::now_secs(), ..Default::default() });
                        self.dupes.scope.insert(name.clone());
                        changed = true;
                    }
                }
                for d in &self.settings.drives {
                    self.rt.entry(d.remote.clone()).or_default().missing = !names.contains(&d.remote);
                }
                if changed {
                    self.save();
                }
                if self.selected.is_none() {
                    self.selected = self.settings.drives.first().map(|d| d.remote.clone());
                }
                if self.ren.remote.is_empty() {
                    self.ren.remote = self.selected.clone().unwrap_or_default();
                }
                self.refresh_about_all();
            }
            Msg::Remotes(Err(e)) => self.toast(e, true),
            Msg::About(r, res) => {
                if let Ok(a) = res {
                    self.rt.entry(r).or_default().about = Some(a);
                }
            }
            Msg::Mounted(r, res) => {
                let label = self.drive(&r).map(|d| d.label.clone()).unwrap_or_default();
                let e = self.rt.entry(r.clone()).or_default();
                e.busy = None;
                match res {
                    Ok(mp) => {
                        e.mounted = Some(mp.clone());
                        e.error = None;
                        // Its icon and name in the system's lists, its shortcut on the desktop.
                        if let Some(d) = self.drive(&r).cloned() {
                            let (mp2, desk) = (mp.clone(), self.settings.desktop_icons);
                            std::thread::spawn(move || crate::desktop::on_mounted(&d, &mp2, desk));
                        }
                        self.toast(tf("{} montado en {}", "{} mounted on {}", &[&label, &mp]), false);
                    }
                    Err(err) => {
                        // The service's own errors about YA! Box's key, with their fix.
                        let err = crate::identity::explain(&err).unwrap_or(err);
                        e.error = Some(err.clone());
                        self.toast(tf("No se pudo montar {}: {}", "Couldn't mount {}: {}", &[&label, &err]), true);
                    }
                }
            }
            Msg::Unmounted(r, res) => {
                let d = self.drive(&r).cloned();
                let e = self.rt.entry(r).or_default();
                e.busy = None;
                match res {
                    Ok(()) => {
                        if let Some(mp) = e.mounted.take() {
                            crate::mounts::tidy(&mp);
                            if let Some(d) = d {
                                std::thread::spawn(move || crate::desktop::on_unmounted(&d, &mp));
                            }
                        }
                    }
                    Err(err) => e.error = Some(err),
                }
            }
            Msg::Mounts(list) => {
                // Which disk each mount is, by what it shows (`remote:` or `remote:folder`).
                for d in &self.settings.drives {
                    let found = list.iter().find(|(f, _)| f.split(':').next() == Some(d.remote.as_str()));
                    let e = self.rt.entry(d.remote.clone()).or_default();
                    if let Some((_, mp)) = found {
                        e.mounted = Some(mp.clone());
                    } else if e.busy.is_none() {
                        e.mounted = None;
                    }
                }
            }
            Msg::Stats(v) => self.stats = Some(v),
            Msg::Listing { token, result } => {
                if token == self.browse.token {
                    self.browse.loading = false;
                    match result {
                        Ok(mut items) => {
                            items.sort_by(|a, b| b.d.cmp(&a.d).then(a.name().to_lowercase().cmp(&b.name().to_lowercase())));
                            self.browse.items = items;
                            self.browse.error = None;
                        }
                        Err(e) => {
                            self.browse.items.clear();
                            self.browse.error = Some(crate::identity::explain(&e).unwrap_or(e));
                        }
                    }
                }
            }
            Msg::Wizard(res) => self.wizard_answer(res),
            Msg::Providers(res) => match res {
                Ok(list) => self.all_providers = Some(list),
                Err(e) => self.toast(e, true),
            },
            Msg::IndexProgress(r, text) => {
                self.index_ui.busy.insert(r, text);
            }
            Msg::IndexDone(r, res) => {
                self.index_ui.busy.remove(&r);
                self.index_ui.cancel.remove(&r);
                let waiting_dupes = self.dupes.running.as_deref() == Some("index");
                match res {
                    Ok(ix) => {
                        let label = ix.label.clone();
                        let n = ix.files;
                        self.indexes.insert(r, ix);
                        self.index_ui.key = "\u{1}".into();
                        self.toast(tf("Índice de {}: {} archivos", "{} indexed: {} files", &[&label, &crate::fmtx::count(n)]), false);
                    }
                    Err(e) => self.toast(e, true),
                }
                if waiting_dupes && self.index_ui.busy.is_empty() {
                    self.dupes.running = None;
                    self.find_dupes_now();
                }
            }
            Msg::DupesProgress(s) => self.dupes.running = Some(s),
            Msg::DupesDone(res) => {
                self.dupes.running = None;
                self.dupes.searched = true;
                match res {
                    Ok(mut g) => {
                        let order: Vec<String> = self.settings.drives.iter().map(|d| d.remote.clone()).collect();
                        crate::dupes::auto_mark(&mut g, self.dupes.keep, &order);
                        self.dupes.groups = g;
                        self.dupes.error = None;
                    }
                    Err(e) => self.dupes.error = Some(e),
                }
            }
            Msg::DupesRemoved(list) => {
                self.dupes.running = None;
                let mut ok = 0;
                let mut bad = 0;
                for (remote, path, res) in list {
                    for g in self.dupes.groups.iter_mut() {
                        for f in g.files.iter_mut() {
                            if f.remote == remote && f.entry.p == path {
                                if res.is_ok() {
                                    f.gone = true;
                                    f.marked = false;
                                    ok += 1;
                                } else {
                                    bad += 1;
                                }
                            }
                        }
                    }
                }
                self.dupes.groups.retain(|g| g.files.iter().filter(|f| !f.gone).count() > 1);
                let msg = if bad > 0 { tf("{} archivos quitados, {} con error", "{} files removed, {} failed", &[&ok, &bad]) } else { tf("{} archivos quitados", "{} files removed", &[&ok]) };
                self.toast(msg, bad > 0);
            }
            Msg::RenameFiles { key, result } => {
                self.ren.loading = false;
                match result {
                    Ok((files, others)) => {
                        self.ren.files = files;
                        self.ren.others = others;
                        self.ren.loaded = Some(key);
                        self.ren.error = None;
                        self.ren.plan_key.clear();
                    }
                    Err(e) => {
                        // Not asked again until the folder changes.
                        self.ren.loaded = Some(key);
                        self.ren.files.clear();
                        self.ren.others.clear();
                        self.ren.plan.clear();
                        self.ren.plan_key.clear();
                        self.ren.error = Some(e);
                    }
                }
            }
            Msg::RenameStep(i, res) => {
                if let Some(it) = self.ren.plan.get_mut(i) {
                    it.done = Some(res);
                }
                if let Some((d, _)) = self.ren.running.as_mut() {
                    *d += 1;
                }
            }
            Msg::RenameDone(undo) => {
                let n = undo.len();
                self.ren.running = None;
                self.ren.undo = undo;
                self.ren.loaded = None;
                self.toast(tf("{} archivos renombrados", "{} files renamed", &[&n]), false);
                let r = self.ren.remote.clone();
                self.refresh_index_soon(&r);
            }
            Msg::Compare(res) => {
                self.sync.running = None;
                match res {
                    Ok(r) => {
                        self.sync.results = r;
                        self.sync.compared = Some(self.sync.selected);
                        self.sync.error = None;
                    }
                    Err(e) => self.sync.error = Some(e),
                }
            }
            Msg::SyncDone(i, res) => {
                self.sync.running = None;
                let now = crate::fmtx::now_secs();
                let dry = self.sync.dry_run;
                if let Some(p) = self.settings.pairs.get_mut(i) {
                    match &res {
                        Ok(summary) => {
                            if !dry {
                                p.ready = true;
                                p.last_run = now;
                            }
                            p.last_result = summary.clone();
                        }
                        Err(e) => {
                            // A two-way sync that stopped half way starts over from a full
                            // comparison next time (the engine asks for it).
                            let lower = e.to_lowercase();
                            if lower.contains("resync") || lower.contains("bisync aborted") {
                                p.ready = false;
                            }
                            p.last_result = format!("Error: {e}");
                        }
                    }
                }
                self.save();
                let res = res.map_err(|e| crate::syncpairs::explain_error(&e));
                match res {
                    Ok(s) => {
                        let msg = if dry { tf("Simulación: {}", "Dry run: {}", &[&s]) } else { tf("Sincronizado: {}", "Synced: {}", &[&s]) };
                        self.toast(msg, false);
                        self.compare_pair(i);
                    }
                    Err(e) => {
                        self.sync.error = Some(e.clone());
                        self.toast(e, true);
                    }
                }
            }
            Msg::Toast(text, err) => self.toast(text, err),
            Msg::OpenUrl(url) => crate::mounts::open_url(&url),
            Msg::CloseBrowser => crate::mounts::close_browser(),
            Msg::OpDone { refresh, result } => {
                match result {
                    Ok(s) => {
                        if !s.is_empty() {
                            self.toast(s, false)
                        }
                    }
                    Err(e) => self.toast(e, true),
                }
                if refresh {
                    self.list_browse();
                }
            }
            Msg::Link(res) => match res {
                Ok(url) => {
                    self.tx.ctx.copy_text(url.clone());
                    self.toast(tf("Enlace copiado: {}", "Link copied: {}", &[&url]), false);
                }
                Err(e) => self.toast(e, true),
            },
        }
    }

    /// For test pictures: opens the mode named by YABOX_SHOT_MODE and does its work (finds the
    /// duplicates, compares the first pair, searches «YABOX_SHOT_QUERY»…), so each mode can be
    /// checked with something in it.
    fn shot_mode_actions(&mut self) {
        let Ok(mode) = std::env::var("YABOX_SHOT_MODE") else { return };
        // about: the About window (YA! Box's icon and logotype).
        if mode == "about" {
            self.info = Some(Info::About);
            return;
        }
        // signin:<service>: the wizard waiting for the sign-in in the browser.
        if let Some(id) = mode.strip_prefix("signin:") {
            self.open_wizard(Some(id));
            if let Some(w) = self.wizard.as_mut() {
                w.step = crate::ui_add::Step::Working;
                w.signin_state = "*oauth".into();
                w.status = t("Inicia sesión en la pestaña del navegador que se ha abierto y da permiso a YA! Box. Vuelve aquí al terminar.", "Sign in in the browser tab that opened and allow YA! Box. Come back here when you're done.").into();
            }
            return;
        }
        // keys:<service>: the wizard's step that asks for YA! Box's own key there.
        if let Some(id) = mode.strip_prefix("keys:") {
            self.open_wizard(Some(id));
            if let Some(w) = self.wizard.as_mut() {
                w.step = crate::ui_add::Step::Keys;
            }
            return;
        }
        if let Some(id) = mode.strip_prefix("add") {
            let id = id.trim_start_matches(':');
            self.open_wizard(if id.is_empty() { None } else { Some(id) });
            return;
        }
        if mode == "settings" {
            self.settings_open = true;
            return;
        }
        if mode == "dupes" {
            self.dupes.refresh_first = true;
        }
        let m = match mode.as_str() {
            "browse" => Mode::Browse,
            "sync" => Mode::Sync,
            "dupes" => Mode::Dupes,
            "rename" => Mode::Rename,
            "index" => Mode::Index,
            _ => Mode::Drives,
        };
        self.mode = m;
        match m {
            Mode::Browse => {
                self.browse.remote = self.selected.clone().unwrap_or_default();
                self.browse.path.clear();
                self.list_browse();
            }
            Mode::Dupes => self.find_dupes(),
            Mode::Sync => {
                if !self.settings.pairs.is_empty() {
                    self.compare_pair(0);
                }
            }
            Mode::Index => {
                self.index_ui.query = std::env::var("YABOX_SHOT_QUERY").unwrap_or_default();
                self.top_search = self.index_ui.query.clone();
            }
            _ => {}
        }
    }

    /// Something is still on its way (a test picture waits for it).
    pub fn busy_for_shot(&self) -> bool {
        self.browse.loading || self.dupes.running.is_some() || self.sync.running.is_some() || self.ren.loading || !self.index_ui.busy.is_empty()
    }

    // ---- Calls to the engine ----

    pub fn refresh_remotes(&self) {
        self.work(|rc, tx| {
            let r = rc.call("config/dump", json!({})).map(|v| {
                v.as_object()
                    .map(|m| m.iter().map(|(k, v)| (k.clone(), v.get("type").and_then(|t| t.as_str()).unwrap_or("").to_string())).collect::<Vec<_>>())
                    .unwrap_or_default()
            });
            tx.send(Msg::Remotes(r));
        });
    }

    pub fn refresh_about(&self, remote: &str) {
        let Some(d) = self.drive(remote) else { return };
        let fs = d.fs();
        let r = remote.to_string();
        self.work(move |rc, tx| {
            let res = rc.call("operations/about", json!({ "fs": fs })).map(|v| About {
                total: v.get("total").and_then(|x| x.as_i64()).unwrap_or(-1),
                used: v.get("used").and_then(|x| x.as_i64()).unwrap_or(-1),
                free: v.get("free").and_then(|x| x.as_i64()).unwrap_or(-1),
            });
            tx.send(Msg::About(r, res));
        });
    }

    pub fn refresh_about_all(&mut self) {
        let remotes: Vec<String> = self.settings.drives.iter().map(|d| d.remote.clone()).collect();
        for r in remotes {
            self.refresh_about(&r);
        }
    }

    pub fn poll_mounts(&self) {
        self.work(|rc, tx| {
            if let Ok(v) = rc.call("mount/listmounts", json!({})) {
                let list = v
                    .get("mountPoints")
                    .and_then(|a| a.as_array())
                    .map(|a| a.iter().map(|m| (m.get("Fs").and_then(|s| s.as_str()).unwrap_or("").to_string(), m.get("MountPoint").and_then(|s| s.as_str()).unwrap_or("").to_string())).collect())
                    .unwrap_or_default();
                tx.send(Msg::Mounts(list));
            }
            if let Ok(v) = rc.call("core/stats", json!({})) {
                tx.send(Msg::Stats(v));
            }
        });
    }

    pub fn mount(&mut self, remote: &str) {
        let Some(d) = self.drive(remote).cloned() else { return };
        if self.rc.is_none() {
            self.toast(t("El motor aún no está listo.", "The engine isn't ready yet."), true);
            return;
        }
        let plan = match crate::mounts::plan(&d, &self.caps, self.settings.mount_method) {
            Ok(p) => p,
            Err(e) => {
                self.toast(e, true);
                return;
            }
        };
        if let Err(e) = crate::mounts::prepare(&plan.mount_point, &plan.mount_type, &self.caps) {
            self.toast(e, true);
            return;
        }
        let e = self.rt.entry(remote.to_string()).or_default();
        e.busy = Some(t("Montando…", "Mounting…").into());
        e.error = None;
        let r = remote.to_string();
        let mp = plan.mount_point.clone();
        let params = plan.params;
        self.work(move |rc, tx| {
            // Finder files left waiting in this disk's cache (from before they were refused) would
            // be retried for ever: they go first.
            crate::mounts::purge_cache_junk(&r);
            let res = rc.call_timeout("mount/mount", &params, std::time::Duration::from_secs(90)).map(|v| v.get("mountPoint").and_then(|m| m.as_str()).unwrap_or(&mp).to_string());
            if res.is_err() {
                crate::mounts::tidy(&mp);
            }
            tx.send(Msg::Mounted(r, res));
        });
    }

    pub fn unmount(&mut self, remote: &str) {
        let Some(mp) = self.rt(remote).mounted else { return };
        let e = self.rt.entry(remote.to_string()).or_default();
        e.busy = Some(t("Expulsando…", "Ejecting…").into());
        let r = remote.to_string();
        self.work(move |rc, tx| {
            let res = rc.call_timeout("mount/unmount", &json!({ "mountPoint": mp }), std::time::Duration::from_secs(60)).map(|_| ());
            tx.send(Msg::Unmounted(r, res));
        });
    }

    pub fn open_mounted(&self, remote: &str, sub: &str) {
        if let Some(mp) = self.rt(remote).mounted {
            let path = if sub.is_empty() {
                mp
            } else if cfg!(windows) {
                format!("{}\\{}", mp.trim_end_matches('\\'), sub.replace('/', "\\"))
            } else {
                format!("{}/{}", mp.trim_end_matches('/'), sub)
            };
            crate::mounts::open_folder(&path);
        }
    }

    pub fn list_browse(&mut self) {
        let Some(d) = self.drive(&self.browse.remote).cloned() else { return };
        self.browse.token += 1;
        self.browse.loading = true;
        self.browse.selected.clear();
        let token = self.browse.token;
        let fs = d.fs();
        let path = self.browse.path.clone();
        if !self.work(move |rc, tx| {
            let res = rc.call("operations/list", json!({ "fs": fs, "remote": path, "opt": { "noMimeType": true } })).map(|v| crate::index::entries_from(&v, ""));
            tx.send(Msg::Listing { token, result: res });
        }) {
            self.browse.loading = false;
        }
    }

    pub fn start_index(&mut self, remote: &str) {
        if self.index_ui.busy.contains_key(remote) {
            return;
        }
        let Some(d) = self.drive(remote).cloned() else { return };
        let cancel = Arc::new(AtomicBool::new(false));
        self.index_ui.cancel.insert(remote.to_string(), cancel.clone());
        self.index_ui.busy.insert(remote.to_string(), t("Leyendo la lista de archivos…", "Reading the list of files…").into());
        let text_kb = self.settings.index_text.then_some(self.settings.index_text_kb);
        let r = remote.to_string();
        if !self.work(move |rc, tx| {
            let tx2 = tx.clone();
            let r2 = r.clone();
            let progress = move |p: crate::index::Progress| {
                let s = match p {
                    crate::index::Progress::Listing => t("Leyendo la lista de archivos…", "Reading the list of files…").to_string(),
                    crate::index::Progress::Listed(n) => tf("{} elementos", "{} items", &[&crate::fmtx::count(n)]),
                    crate::index::Progress::Reading { done, total } => tf("Leyendo documentos {}/{}", "Reading documents {}/{}", &[&done, &total]),
                };
                tx2.send(Msg::IndexProgress(r2.clone(), s));
            };
            let res = crate::index::build(&rc, &d.fs(), &d.remote, &d.label, text_kb, &cancel, &progress);
            tx.send(Msg::IndexDone(r, res));
        }) {
            self.index_ui.busy.remove(remote);
        }
    }

    pub fn refresh_index_soon(&mut self, remote: &str) {
        if self.indexes.contains_key(remote) {
            self.start_index(remote);
        }
    }

    pub fn find_dupes(&mut self) {
        // Disks without an index (or when asked to refresh) are indexed first.
        let scope: Vec<String> = self.settings.drives.iter().filter(|d| self.dupes.scope.contains(&d.remote)).map(|d| d.remote.clone()).collect();
        if scope.is_empty() {
            self.toast(t("Elige al menos un disco.", "Choose at least one disk."), true);
            return;
        }
        let need: Vec<String> = scope.iter().filter(|r| self.dupes.refresh_first || !self.indexes.contains_key(*r)).cloned().collect();
        if !need.is_empty() {
            if self.rc.is_none() {
                self.toast(t("El motor aún no está listo.", "The engine isn't ready yet."), true);
                return;
            }
            self.dupes.running = Some("index".into());
            for r in need {
                self.start_index(&r);
            }
            return;
        }
        self.find_dupes_now();
    }

    pub fn find_dupes_now(&mut self) {
        let scope: Vec<String> = self.settings.drives.iter().filter(|d| self.dupes.scope.contains(&d.remote)).map(|d| d.remote.clone()).collect();
        let indexes: Vec<DriveIndex> = scope.iter().filter_map(|r| self.indexes.get(r).cloned()).collect();
        let crit = self.dupes.crit;
        let min = self.dupes.min_kb as i64 * 1024;
        let kind = self.dupes.kind;
        let cancel = Arc::new(AtomicBool::new(false));
        self.dupes.cancel = cancel.clone();
        self.dupes.running = Some(t("Comparando…", "Comparing…").into());
        let rc = self.rc.clone();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let refs: Vec<&DriveIndex> = indexes.iter().collect();
            let tx2 = tx.clone();
            let res = crate::dupes::find(rc.as_ref(), &refs, crit, min, kind, &cancel, &move |e| match e {
                crate::dupes::Event::Fingerprinting { done, total } => tx2.send(Msg::DupesProgress(tf("Calculando huellas {}/{}", "Fingerprinting {}/{}", &[&done, &total]))),
            });
            tx.send(Msg::DupesDone(res));
        });
    }

    pub fn compare_pair(&mut self, i: usize) {
        let Some(pair) = self.settings.pairs.get(i).cloned() else { return };
        if !pair.a.is_set() || !pair.b.is_set() {
            self.toast(t("Elige las dos carpetas, A y B.", "Choose both folders, A and B."), true);
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.sync.cancel = cancel.clone();
        self.sync.running = Some(t("Comparando…", "Comparing…").into());
        self.sync.selected = i;
        if !self.work(move |rc, tx| {
            let r = crate::syncpairs::compare(&rc, &pair, &cancel);
            tx.send(Msg::Compare(r));
        }) {
            self.sync.running = None;
        }
    }

    pub fn run_pair(&mut self, i: usize) {
        let Some(pair) = self.settings.pairs.get(i).cloned() else { return };
        let cancel = Arc::new(AtomicBool::new(false));
        self.sync.cancel = cancel.clone();
        self.sync.running = Some(t("Sincronizando…", "Syncing…").into());
        let dry = self.sync.dry_run;
        if !self.work(move |rc, tx| {
            let mut tick = |_st: &Value| {};
            let r = crate::syncpairs::run(&rc, &pair, dry, &cancel, &mut tick);
            tx.send(Msg::SyncDone(i, r));
        }) {
            self.sync.running = None;
        }
    }

    /// «Mostrar los discos en el Escritorio» changed: each mounted disk's shortcut is made or removed.
    pub fn refresh_desktop_icons(&self) {
        let on = self.settings.desktop_icons;
        for d in &self.settings.drives {
            if let Some(mp) = self.rt(&d.remote).mounted {
                let d = d.clone();
                std::thread::spawn(move || {
                    crate::desktop::on_unmounted(&d, &mp);
                    crate::desktop::on_mounted(&d, &mp, on);
                });
            }
        }
    }

    /// A new pair of folders to compare and sync, chosen in its card.
    pub fn new_pair(&mut self) {
        let first = self.settings.drives.first().map(|d| d.remote.clone()).unwrap_or_default();
        let n = self.settings.pairs.len() + 1;
        self.settings.pairs.push(crate::syncpairs::SyncPair {
            name: tf("Par {}", "Pair {}", &[&n]),
            a: crate::syncpairs::Side { remote: String::new(), path: String::new() },
            b: crate::syncpairs::Side { remote: first, path: String::new() },
            ..Default::default()
        });
        self.sync.selected = self.settings.pairs.len() - 1;
        self.sync.results.clear();
        self.sync.compared = None;
        self.save();
    }

    pub fn remove_drive(&mut self, remote: &str) {
        let mp = self.rt(remote).mounted;
        let r = remote.to_string();
        self.work(move |rc, tx| {
            if let Some(mp) = mp {
                let _ = rc.call("mount/unmount", json!({ "mountPoint": mp }));
                crate::mounts::tidy(&mp);
            }
            let res = rc.call("config/delete", json!({ "name": r })).map(|_| String::new());
            tx.send(Msg::OpDone { refresh: false, result: res });
        });
        crate::index::forget(remote);
        self.indexes.remove(remote);
        self.settings.drives.retain(|d| d.remote != remote);
        self.rt.remove(remote);
        self.dupes.scope.remove(remote);
        if self.selected.as_deref() == Some(remote) {
            self.selected = self.settings.drives.first().map(|d| d.remote.clone());
        }
        self.save();
    }
}
