//! The menu bar: every command and option of YA! Box, by menu and submenu, with its keys — the
//! Mac's own menu bar (muda), and a bar at the top of the window on Windows and Linux, as YA!
//! Design does. The window keeps only what belongs to what is in front (the modes, the drawer, the
//! search and each card's own controls): nothing is offered in two menus.

use crate::app::{App, Confirm, ConfirmAction, Mode};
use crate::i18n::{t, tf, Lang};
use crate::model::{Look, MountMethod};
use eframe::egui;

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    About,
    Settings,
    Identity,
    Quit,
    CloseWindow,
    Minimize,
    Fullscreen,
    AddCloud,
    AddLocal,
    AddEncrypted,
    Import,
    SetMode(Mode),
    TogglePanels,
    ToggleLeft,
    ToggleRight,
    SelectDisk(String),
    Mount(String),
    Unmount(String),
    OpenDisk(String),
    IndexDisk(String),
    Reconnect(String),
    RemoveDisk(String),
    /// A disk's own menu (right click on it).
    Explore(String),
    DupesIn(String),
    RenameIn(String),
    CopyPath(String),
    DiskInfo(String),
    MountAll,
    UnmountAll,
    Method(MountMethod),
    KeepMounted,
    LoginItem,
    DesktopIcons,
    GetFuse,
    FindDupes,
    Compare,
    Sync,
    NewPair,
    LoadRename,
    ApplyRename,
    IndexAll,
    IndexText,
    Refresh,
    NewFolder,
    Upload,
    FocusSearch,
    Look(Look),
    Lang(Lang),
    Licences,
    EngineLog,
    Guide,
}

#[derive(Clone, Debug)]
pub enum MItem {
    Act { label: String, act: Action, key: Option<&'static str>, checked: Option<bool>, enabled: bool },
    Sep,
    Sub { label: String, items: Vec<MItem> },
}

fn a(label: &str, act: Action, key: Option<&'static str>) -> MItem {
    MItem::Act { label: label.into(), act, key, checked: None, enabled: true }
}

fn on(label: &str, act: Action, key: Option<&'static str>, enabled: bool) -> MItem {
    MItem::Act { label: label.into(), act, key, checked: None, enabled }
}

fn ck(label: &str, act: Action, key: Option<&'static str>, checked: bool) -> MItem {
    MItem::Act { label: label.into(), act, key, checked: Some(checked), enabled: true }
}

fn sub(label: &str, items: Vec<MItem>) -> MItem {
    MItem::Sub { label: label.into(), items }
}

/// The item's shortcut as each system writes it: ⇧⌘M on the Mac, Ctrl+Mayús+M elsewhere.
pub fn pretty_key(k: &str) -> String {
    let parts: Vec<&str> = k.split('+').collect();
    let key = parts.last().copied().unwrap_or("");
    let key = match key {
        "Tab" => "⇥".to_string(),
        "Comma" => ",".to_string(),
        other => other.to_string(),
    };
    if cfg!(target_os = "macos") {
        let mut s = String::new();
        for (m, sym) in [("Ctrl", "⌃"), ("Alt", "⌥"), ("Shift", "⇧"), ("Cmd", "⌘")] {
            if parts.contains(&m) {
                s.push_str(sym);
            }
        }
        s + &key
    } else {
        let mut s = String::new();
        for (m, name) in [("Cmd", "Ctrl"), ("Ctrl", "Ctrl"), ("Alt", "Alt"), ("Shift", t("Mayús", "Shift"))] {
            if parts.contains(&m) && !s.contains(name) {
                s.push_str(name);
                s.push('+');
            }
        }
        s + &key
    }
}

/// The item's shortcut as egui reads it from the keyboard.
fn parse_shortcut(k: &str) -> Option<egui::KeyboardShortcut> {
    let parts: Vec<&str> = k.split('+').collect();
    let mut m = egui::Modifiers::NONE;
    for p in &parts[..parts.len().saturating_sub(1)] {
        match *p {
            "Cmd" => m = m | egui::Modifiers::COMMAND,
            "Shift" => m = m | egui::Modifiers::SHIFT,
            "Alt" => m = m | egui::Modifiers::ALT,
            "Ctrl" => m = m | egui::Modifiers::CTRL,
            _ => {}
        }
    }
    let key = match *parts.last()? {
        "Tab" => egui::Key::Tab,
        "Comma" => egui::Key::Comma,
        other => egui::Key::from_name(other)?,
    };
    Some(egui::KeyboardShortcut::new(m, key))
}

fn collect_shortcuts(items: &[MItem], out: &mut Vec<(&'static str, Action)>) {
    for it in items {
        match it {
            MItem::Act { key: Some(k), act, enabled: true, .. } => out.push((k, act.clone())),
            MItem::Sub { items, .. } => collect_shortcuts(items, out),
            _ => {}
        }
    }
}

fn draw_items(ui: &mut egui::Ui, items: &[MItem], chosen: &mut Option<Action>) {
    for it in items {
        match it {
            MItem::Sep => {
                ui.separator();
            }
            MItem::Sub { label, items } => {
                egui::containers::menu::SubMenuButton::from_button(egui::Button::new(label.as_str()).right_text("›")).ui(ui, |ui| draw_items(ui, items, chosen));
            }
            MItem::Act { label, act, key, checked, enabled } => {
                let text = match checked {
                    Some(true) => format!("✓ {label}"),
                    Some(false) => format!("   {label}"),
                    None => label.clone(),
                };
                let mut b = egui::Button::new(text);
                if let Some(k) = key {
                    b = b.shortcut_text(pretty_key(k));
                }
                if ui.add_enabled(*enabled, b).clicked() {
                    *chosen = Some(act.clone());
                    ui.close();
                }
            }
        }
    }
}

/// A list of menu items in a pop-up (the drawer's chevron).
pub fn draw_menu_items(ui: &mut egui::Ui, items: &[MItem], chosen: &mut Option<Action>) {
    draw_items(ui, items, chosen)
}

impl App {
    /// A disk's own menu, on a right click on it anywhere it is shown: what can be done with that
    /// disk now (the same commands as the Discos menu, and a few that only make sense for one).
    pub fn disk_menu_items(&self, remote: &str) -> Vec<MItem> {
        let Some(d) = self.drive(remote) else { return vec![] };
        let r = remote.to_string();
        let mounted = self.is_mounted(remote);
        let busy = self.rt(remote).busy.is_some();
        let browser = crate::providers::by_id(&d.provider).map(|p| p.browser).unwrap_or(false);
        let mut items = vec![];
        if crate::mounts::CAN_MOUNT {
            if mounted {
                items.push(on(t("Abrir en el Finder o el Explorador", "Open in Finder or Explorer"), Action::OpenDisk(r.clone()), None, true));
                items.push(on(t("Expulsar", "Eject"), Action::Unmount(r.clone()), None, !busy));
            } else {
                items.push(on(t("Montar", "Mount"), Action::Mount(r.clone()), None, self.rc.is_some() && !busy));
            }
        }
        items.push(a(t("Explorar", "Browse"), Action::Explore(r.clone()), None));
        items.push(MItem::Sep);
        items.push(a(t("Indexar ahora", "Index now"), Action::IndexDisk(r.clone()), None));
        items.push(on(t("Buscar duplicados en este disco", "Find duplicates on this disk"), Action::DupesIn(r.clone()), None, self.dupes.running.is_none()));
        items.push(a(t("Renombrar archivos…", "Rename files…"), Action::RenameIn(r.clone()), None));
        if mounted {
            items.push(a(t("Copiar la ruta", "Copy the path"), Action::CopyPath(r.clone()), None));
        }
        items.push(MItem::Sep);
        if browser {
            items.push(a(t("Volver a iniciar sesión…", "Sign in again…"), Action::Reconnect(r.clone()), None));
        }
        items.push(a(t("Información del disco", "Disk information"), Action::DiskInfo(r.clone()), None));
        items.push(MItem::Sep);
        items.push(a(&tf("Quitar «{}»…", "Remove «{}»…", &[&d.label]), Action::RemoveDisk(r), None));
        items
    }

    /// Opens a disk's menu on a right click on `resp`; the chosen command runs at once.
    pub fn disk_context_menu(&mut self, resp: &egui::Response, remote: &str) {
        let items = self.disk_menu_items(remote);
        let mut chosen = None;
        resp.context_menu(|ui| {
            ui.set_min_width(230.0);
            draw_items(ui, &items, &mut chosen);
        });
        if let Some(act) = chosen {
            let ctx = resp.ctx.clone();
            self.action(act, &ctx);
        }
    }

    /// What the drawer's chevron lists: the panels that can be shown or hidden.
    pub fn view_items(&self) -> Vec<MItem> {
        let st = &self.settings;
        vec![
            ck(t("Opciones", "Options"), Action::ToggleLeft, Some("Ctrl+Cmd+O"), st.left_open),
            ck(t("Inspector", "Inspector"), Action::ToggleRight, Some("Ctrl+Cmd+I"), st.right_open),
            MItem::Sep,
            a(t("Mostrar u ocultar los paneles", "Show or hide the panels"), Action::TogglePanels, Some("Shift+Tab")),
            a(t("Pantalla completa", "Full screen"), Action::Fullscreen, Some("Ctrl+Cmd+F")),
        ]
    }

    /// The whole menu bar (the Mac's application menu is added by `NativeMenu`).
    pub fn menu_model(&self) -> Vec<(String, Vec<MItem>)> {
        let sel = self.selected.clone().unwrap_or_default();
        let has = !sel.is_empty() && self.drive(&sel).is_some();
        let label = self.drive(&sel).map(|d| d.label.clone()).unwrap_or_default();
        let mounted = self.is_mounted(&sel);
        let can_mount = crate::mounts::CAN_MOUNT;
        let st = &self.settings;
        let mut file = vec![
            a(t("Añadir nube…", "Add cloud…"), Action::AddCloud, Some("Cmd+N")),
            a(t("Añadir carpeta de este equipo…", "Add a folder of this computer…"), Action::AddLocal, Some("Shift+Cmd+N")),
            a(t("Añadir carpeta cifrada…", "Add encrypted folder…"), Action::AddEncrypted, None),
            MItem::Sep,
            a(t("Importar conexiones…", "Import connections…"), Action::Import, None),
        ];
        if !cfg!(target_os = "macos") {
            file.extend([MItem::Sep, a(t("Ajustes…", "Settings…"), Action::Settings, Some("Cmd+Comma")), MItem::Sep, a(t("Salir", "Quit"), Action::Quit, Some("Cmd+Q"))]);
        } else {
            file.extend([MItem::Sep, a(t("Cerrar ventana", "Close window"), Action::CloseWindow, Some("Cmd+W"))]);
        }
        let disks_list: Vec<MItem> = self.settings.drives.iter().map(|d| ck(&d.label, Action::SelectDisk(d.remote.clone()), None, d.remote == sel)).collect();
        let mut disks = vec![];
        if can_mount {
            disks.push(on(&if has { tf("Montar «{}»", "Mount «{}»", &[&label]) } else { t("Montar", "Mount").into() }, Action::Mount(sel.clone()), Some("Shift+Cmd+M"), has && !mounted && self.rc.is_some()));
            disks.push(on(&if has { tf("Expulsar «{}»", "Eject «{}»", &[&label]) } else { t("Expulsar", "Eject").into() }, Action::Unmount(sel.clone()), Some("Cmd+E"), mounted));
            disks.push(on(t("Abrir en el Finder o el Explorador", "Open in Finder or Explorer"), Action::OpenDisk(sel.clone()), Some("Cmd+O"), mounted));
            disks.push(MItem::Sep);
            disks.push(on(t("Montar todos", "Mount all"), Action::MountAll, None, !self.settings.drives.is_empty() && self.rc.is_some()));
            disks.push(on(t("Expulsar todos", "Eject all"), Action::UnmountAll, None, self.any_mounted()));
            disks.push(MItem::Sep);
        }
        disks.push(on(t("Indexar ahora", "Index now"), Action::IndexDisk(sel.clone()), None, has));
        disks.push(on(t("Volver a iniciar sesión…", "Sign in again…"), Action::Reconnect(sel.clone()), None, has && self.drive(&sel).and_then(|d| crate::providers::by_id(&d.provider)).map(|p| p.browser).unwrap_or(false)));
        disks.push(on(&if has { tf("Quitar «{}»…", "Remove «{}»…", &[&label]) } else { t("Quitar…", "Remove…").into() }, Action::RemoveDisk(sel.clone()), None, has));
        if !disks_list.is_empty() {
            disks.push(MItem::Sep);
            disks.push(sub(t("Elegir disco", "Choose disk"), disks_list));
        }
        if can_mount {
            let mut method = vec![ck(t("Automático", "Automatic"), Action::Method(MountMethod::Auto), None, st.mount_method == MountMethod::Auto)];
            if cfg!(target_os = "macos") {
                method.push(ck(t("Como disco local (macFUSE)", "As a local disk (macFUSE)"), Action::Method(MountMethod::Fuse), None, st.mount_method == MountMethod::Fuse));
                method.push(ck(t("Como servidor (NFS del Mac)", "As a server (the Mac's NFS)"), Action::Method(MountMethod::Nfs), None, st.mount_method == MountMethod::Nfs));
            }
            disks.push(MItem::Sep);
            disks.push(sub(t("Montar con", "Mount with"), method));
            disks.push(ck(t("Mostrar los discos en el Escritorio", "Show the disks on the desktop"), Action::DesktopIcons, None, st.desktop_icons));
            disks.push(ck(t("Dejar los discos montados al cerrar", "Keep the disks mounted when closing"), Action::KeepMounted, None, st.keep_mounted));
            disks.push(ck(t("Montar al iniciar sesión", "Mount at login"), Action::LoginItem, None, st.start_at_login));
            if let Some(get) = crate::mounts::driver_to_install(&self.caps) {
                disks.push(MItem::Sep);
                disks.push(a(get, Action::GetFuse, None));
            }
        }
        let pair = !self.settings.pairs.is_empty();
        let tools = vec![
            a(t("Nuevo par de carpetas", "New folder pair"), Action::NewPair, None),
            on(t("Comparar el par", "Compare the pair"), Action::Compare, Some("Shift+Cmd+C"), pair && self.sync.running.is_none()),
            on(t("Sincronizar el par…", "Sync the pair…"), Action::Sync, Some("Shift+Cmd+S"), pair && self.sync.running.is_none()),
            MItem::Sep,
            on(t("Buscar duplicados", "Find duplicates"), Action::FindDupes, Some("Shift+Cmd+D"), self.dupes.running.is_none() && !self.settings.drives.is_empty()),
            MItem::Sep,
            on(t("Cargar archivos para renombrar", "Load files to rename"), Action::LoadRename, None, !self.ren.remote.is_empty()),
            on(t("Renombrar…", "Rename…"), Action::ApplyRename, Some("Shift+Cmd+R"), self.ren.plan.iter().any(|p| p.status == crate::rename::Status::Ok) && self.ren.running.is_none()),
            MItem::Sep,
            on(t("Indexar todos los discos", "Index every disk"), Action::IndexAll, None, !self.settings.drives.is_empty()),
            ck(t("Indexar también el texto de los documentos", "Also index the text of documents"), Action::IndexText, None, st.index_text),
        ];
        let browse = self.mode == Mode::Browse;
        let edit = vec![
            on(t("Nueva carpeta", "New folder"), Action::NewFolder, Some("Shift+Cmd+F"), browse),
            on(t("Subir archivos…", "Upload files…"), Action::Upload, Some("Cmd+U"), browse && crate::mounts::HAS_FILE_DIALOGS),
            on(t("Actualizar", "Refresh"), Action::Refresh, Some("Cmd+R"), browse),
            MItem::Sep,
            a(t("Buscar en todos los discos", "Search every disk"), Action::FocusSearch, Some("Cmd+F")),
        ];
        let modes: Vec<MItem> = Mode::ALL
            .iter()
            .enumerate()
            .map(|(i, m)| ck(m.label(), Action::SetMode(*m), Some(["Cmd+1", "Cmd+2", "Cmd+3", "Cmd+4", "Cmd+5", "Cmd+6"][i]), self.mode == *m))
            .collect();
        let mut view = modes;
        view.push(MItem::Sep);
        view.extend(self.view_items());
        view.push(MItem::Sep);
        view.push(sub(t("Apariencia", "Appearance"), vec![
            ck(t("Como el sistema", "Like the system"), Action::Look(Look::System), None, st.look == Look::System),
            ck(t("Oscura", "Dark"), Action::Look(Look::Dark), None, st.look == Look::Dark),
            ck(t("Clara", "Light"), Action::Look(Look::Light), None, st.look == Look::Light),
        ]));
        let lang = st.lang.unwrap_or_else(crate::i18n::current);
        view.push(sub(t("Idioma", "Language"), crate::i18n::LANGS.iter().enumerate().map(|(i, l)| ck(l.name, Action::Lang(Lang(i)), None, lang == Lang(i))).collect()));
        let mut window = vec![a(t("Minimizar", "Minimize"), Action::Minimize, if cfg!(target_os = "macos") { Some("Cmd+M") } else { None })];
        if !cfg!(target_os = "macos") {
            window.push(a(t("Pantalla completa", "Full screen"), Action::Fullscreen, None));
        }
        let help = vec![
            a(t("Cómo presentar YA! Box ante cada servicio…", "How to introduce YA! Box to each service…"), Action::Guide, None),
            a(t("Identidad de YA! Box…", "YA! Box's identity…"), Action::Identity, None),
            MItem::Sep,
            a(t("Registro del motor", "Engine log"), Action::EngineLog, None),
            a(t("Licencias de terceros…", "Third-party licences…"), Action::Licences, None),
            MItem::Sep,
            a(t("Acerca de YA! Box", "About YA! Box"), Action::About, None),
        ];
        vec![
            (t("Archivo", "File").into(), file),
            (t("Edición", "Edit").into(), edit),
            (t("Discos", "Disks").into(), disks),
            (t("Herramientas", "Tools").into(), tools),
            (t("Visualización", "View").into(), view),
            (t("Ventana", "Window").into(), window),
            (t("Ayuda", "Help").into(), help),
        ]
    }

    /// Does a menu command.
    pub fn action(&mut self, act: Action, ctx: &egui::Context) {
        match act {
            Action::About => self.info = Some(crate::app::Info::About),
            Action::Licences => self.info = Some(crate::app::Info::Licences),
            Action::Settings => self.settings_open = true,
            Action::Identity => {
                self.settings_open = true;
                ctx.data_mut(|d| d.insert_temp(egui::Id::unique(("section", "s-identity")), true));
            }
            Action::Quit | Action::CloseWindow => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Action::Minimize => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
            Action::Fullscreen => {
                let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
            }
            Action::AddCloud => self.open_wizard(None),
            Action::AddLocal => self.open_wizard(Some("local")),
            Action::AddEncrypted => self.open_wizard(Some("crypt")),
            Action::Import => self.import_rclone_conf(),
            Action::SetMode(m) => self.set_mode(m),
            Action::TogglePanels => {
                let show = !(self.settings.left_open || self.settings.right_open);
                self.settings.left_open = show;
                self.settings.right_open = show;
                self.save();
            }
            Action::ToggleLeft => {
                self.settings.left_open = !self.settings.left_open;
                self.save();
            }
            Action::ToggleRight => {
                self.settings.right_open = !self.settings.right_open;
                self.save();
            }
            Action::SelectDisk(r) => self.select_drive(&r),
            Action::Mount(r) => self.mount(&r),
            Action::Unmount(r) => self.unmount(&r),
            Action::OpenDisk(r) => self.open_mounted(&r, ""),
            Action::IndexDisk(r) => self.start_index(&r),
            Action::Reconnect(r) => self.reconnect(&r),
            Action::Explore(r) => {
                self.select_drive(&r);
                self.set_mode(Mode::Browse);
            }
            Action::DupesIn(r) => {
                self.dupes.scope = std::iter::once(r).collect();
                self.set_mode(Mode::Dupes);
                self.find_dupes();
            }
            Action::RenameIn(r) => {
                self.ren.remote = r;
                self.ren.folder.clear();
                self.set_mode(Mode::Rename);
                self.load_rename_files();
            }
            Action::CopyPath(r) => {
                if let Some(mp) = self.rt(&r).mounted.clone() {
                    ctx.copy_text(mp);
                    self.toast(t("Ruta copiada.", "Path copied."), false);
                }
            }
            Action::DiskInfo(r) => {
                self.select_drive(&r);
                if !self.settings.right_open {
                    self.settings.right_open = true;
                    self.save();
                }
            }
            Action::RemoveDisk(r) => {
                if let Some(d) = self.drive(&r).cloned() {
                    self.confirm = Some(Confirm {
                        title: tf("¿Quitar {}?", "Remove {}?", &[&d.label]),
                        body: t("Se expulsa si está montado y YA! Box olvida la conexión y su índice. Tus archivos en la nube no se tocan.", "It is ejected if mounted, and YA! Box forgets the connection and its index. Your files in the cloud aren't touched.").into(),
                        button: t("Quitar", "Remove").into(),
                        danger: true,
                        action: ConfirmAction::RemoveDrive(r),
                    });
                }
            }
            Action::MountAll => {
                let all: Vec<String> = self.settings.drives.iter().filter(|d| d.backend != "alias").map(|d| d.remote.clone()).collect();
                for r in all {
                    if !self.is_mounted(&r) {
                        self.mount(&r);
                    }
                }
            }
            Action::UnmountAll => {
                let all: Vec<String> = self.settings.drives.iter().map(|d| d.remote.clone()).collect();
                for r in all {
                    if self.is_mounted(&r) {
                        self.unmount(&r);
                    }
                }
            }
            Action::Method(m) => {
                self.settings.mount_method = m;
                self.save();
                if m == MountMethod::Fuse && !self.caps.macfuse && !self.caps.fuset {
                    self.toast(t("Instala macFUSE para montar como disco local (Discos ▸ Instalar macFUSE).", "Install macFUSE to mount as a local disk (Disks ▸ Install macFUSE)."), true);
                }
            }
            Action::KeepMounted => {
                self.settings.keep_mounted = !self.settings.keep_mounted;
                self.save();
            }
            Action::LoginItem => {
                let want = !self.settings.start_at_login;
                match crate::autostart::set(want) {
                    Ok(()) => {
                        self.settings.start_at_login = want;
                        self.save();
                    }
                    Err(e) => self.toast(e, true),
                }
            }
            Action::DesktopIcons => {
                self.settings.desktop_icons = !self.settings.desktop_icons;
                self.save();
                if let Err(e) = crate::desktop::desktop_setting_changed(self.settings.desktop_icons) {
                    self.toast(e, true);
                }
                self.refresh_desktop_icons();
            }
            Action::GetFuse => crate::mounts::open_url(crate::mounts::driver_url()),
            Action::FindDupes => {
                self.set_mode(Mode::Dupes);
                self.find_dupes();
            }
            Action::Compare => {
                self.set_mode(Mode::Sync);
                let i = self.sync.selected;
                self.compare_pair(i);
            }
            Action::Sync => {
                self.set_mode(Mode::Sync);
                let i = self.sync.selected;
                if let Some(p) = self.settings.pairs.get(i) {
                    self.confirm = Some(Confirm { title: tf("¿Sincronizar «{}»?", "Sync «{}»?", &[&p.name]), body: p.mode.help().into(), button: t("Sincronizar", "Sync").into(), danger: p.mode == crate::syncpairs::SyncMode::Mirror, action: ConfirmAction::Sync(i) });
                }
            }
            Action::NewPair => {
                self.set_mode(Mode::Sync);
                self.new_pair();
            }
            Action::LoadRename => {
                self.set_mode(Mode::Rename);
                self.load_rename_files();
            }
            Action::ApplyRename => {
                let n = self.ren.plan.iter().filter(|p| p.status == crate::rename::Status::Ok).count();
                self.confirm = Some(Confirm { title: tf("¿Renombrar {} archivos?", "Rename {} files?", &[&n]), body: t("Podrás deshacerlo después con «Deshacer el último renombrado».", "You can undo it afterwards with «Undo the last rename».").into(), button: t("Renombrar", "Rename").into(), danger: false, action: ConfirmAction::Rename });
            }
            Action::IndexAll => {
                let all: Vec<String> = self.settings.drives.iter().map(|d| d.remote.clone()).collect();
                for r in all {
                    self.start_index(&r);
                }
            }
            Action::IndexText => {
                self.settings.index_text = !self.settings.index_text;
                self.save();
            }
            Action::Refresh => self.list_browse(),
            Action::NewFolder => self.browse.new_folder = Some(String::new()),
            Action::Upload => self.upload(),
            Action::FocusSearch => {
                self.set_mode(Mode::Index);
                ctx.memory_mut(|m| m.request_focus(egui::Id::unique("index-search")));
            }
            Action::Look(l) => {
                self.settings.look = l;
                self.save();
            }
            Action::Lang(l) => {
                self.settings.lang = Some(l);
                crate::i18n::set(l);
                self.save();
            }
            Action::EngineLog => crate::mounts::open_folder(&crate::paths::engine_log().display().to_string()),
            Action::Guide => crate::identity::open_guide(),
        }
    }

    /// The keys of the menus, when no text is being typed (the Mac's menu bar takes its own first).
    pub fn menu_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.text_edit_focused() || self.wizard.is_some() || self.confirm.is_some() {
            return;
        }
        let model = self.menu_model();
        let mut hits = vec![];
        for (_, items) in &model {
            collect_shortcuts(items, &mut hits);
        }
        collect_shortcuts(&self.view_items(), &mut hits);
        // Shortcuts with more modifier keys first (⇧⌘M before ⌘M).
        hits.sort_by_key(|(k, _)| std::cmp::Reverse(k.matches('+').count()));
        for (k, act) in hits {
            if let Some(sc) = parse_shortcut(k) {
                if ctx.input_mut(|i| i.consume_shortcut(&sc)) {
                    self.action(act, ctx);
                    return;
                }
            }
        }
    }

    /// The menu bar inside the window (Windows and Linux; the Mac has its own at the top of the
    /// screen).
    pub fn menu_bar(&mut self, ui: &mut egui::Ui) {
        let model = self.menu_model();
        let mut chosen = None;
        egui::MenuBar::new().ui(ui, |ui| {
            for (title, items) in &model {
                ui.menu_button(title, |ui| draw_items(ui, items, &mut chosen));
            }
        });
        if let Some(act) = chosen {
            let ctx = ui.ctx().clone();
            self.action(act, &ctx);
        }
    }

    #[cfg(target_os = "macos")]
    pub fn poll_native_menu(&mut self, ctx: &egui::Context) {
        let model = self.menu_model();
        let sig = signature(&model);
        if let Some(nm) = &mut self.native_menu {
            if nm.sig != sig {
                nm.rebuild(&model);
                nm.sig = sig;
            }
        }
        let ids: Vec<String> = std::mem::take(&mut *native::QUEUE.lock().unwrap());
        for id in ids {
            let act = self.native_menu.as_ref().and_then(|nm| nm.lookup(&id));
            if let Some(act) = act {
                self.action(act, ctx);
            }
        }
    }
}

#[cfg(target_os = "macos")]
fn signature(model: &[(String, Vec<MItem>)]) -> String {
    fn rec(items: &[MItem], s: &mut String) {
        for it in items {
            match it {
                MItem::Act { label, checked, enabled, .. } => {
                    s.push_str(label);
                    s.push(match checked {
                        Some(true) => '1',
                        Some(false) => '0',
                        None => '-',
                    });
                    s.push(if *enabled { 'e' } else { 'd' });
                }
                MItem::Sep => s.push('|'),
                MItem::Sub { label, items } => {
                    s.push_str(label);
                    s.push('{');
                    rec(items, s);
                    s.push('}');
                }
            }
        }
    }
    let mut s = String::new();
    for (t, items) in model {
        s.push_str(t);
        rec(items, &mut s);
    }
    s
}

#[cfg(target_os = "macos")]
pub use native::NativeMenu;

#[cfg(target_os = "macos")]
mod native {
    use super::*;
    use muda::{accelerator::Accelerator, CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
    use std::sync::Mutex;

    pub static QUEUE: Mutex<Vec<String>> = Mutex::new(Vec::new());

    pub struct NativeMenu {
        pub menu: Menu,
        pub actions: Vec<Action>,
        pub sig: String,
    }

    impl NativeMenu {
        pub fn install(ctx: &egui::Context) -> NativeMenu {
            let ctx2 = ctx.clone();
            muda::MenuEvent::set_event_handler(Some(move |e: muda::MenuEvent| {
                if let Ok(mut q) = QUEUE.lock() {
                    q.push(e.id.0.clone());
                }
                ctx2.request_repaint();
            }));
            NativeMenu { menu: Menu::new(), actions: vec![], sig: String::new() }
        }

        pub fn lookup(&self, id: &str) -> Option<Action> {
            let i: usize = id.strip_prefix("yb")?.parse().ok()?;
            self.actions.get(i).cloned()
        }

        fn add(&mut self, parent: &Submenu, items: &[MItem]) {
            for it in items {
                match it {
                    MItem::Sep => {
                        let _ = parent.append(&PredefinedMenuItem::separator());
                    }
                    MItem::Sub { label, items } => {
                        let s = Submenu::new(label, true);
                        self.add(&s, items);
                        let _ = parent.append(&s);
                    }
                    MItem::Act { label, act, key, checked, enabled } => {
                        let id = format!("yb{}", self.actions.len());
                        self.actions.push(act.clone());
                        // The drawer's ⇧⇥ stays with the window (Tab moves between fields).
                        let accel: Option<Accelerator> = key.filter(|k| !k.contains("Tab")).and_then(|k| k.replace("Cmd", "CmdOrCtrl").replace("Comma", ",").parse().ok());
                        match checked {
                            Some(on) => {
                                let _ = parent.append(&CheckMenuItem::with_id(id, label, *enabled, *on, accel));
                            }
                            None => {
                                let _ = parent.append(&MenuItem::with_id(id, label, *enabled, accel));
                            }
                        }
                    }
                }
            }
        }

        pub fn rebuild(&mut self, model: &[(String, Vec<MItem>)]) {
            self.actions.clear();
            let menu = Menu::new();
            let app_menu = Submenu::new("YA! Box", true);
            self.add(
                &app_menu,
                &[
                    MItem::Act { label: t("Acerca de YA! Box", "About YA! Box").into(), act: Action::About, key: None, checked: None, enabled: true },
                    MItem::Sep,
                    MItem::Act { label: t("Ajustes…", "Settings…").into(), act: Action::Settings, key: Some("Cmd+Comma"), checked: None, enabled: true },
                    MItem::Sep,
                ],
            );
            let _ = app_menu.append(&PredefinedMenuItem::services(Some(t("Servicios", "Services"))));
            let _ = app_menu.append(&PredefinedMenuItem::separator());
            let _ = app_menu.append(&PredefinedMenuItem::hide(Some(t("Ocultar YA! Box", "Hide YA! Box"))));
            let _ = app_menu.append(&PredefinedMenuItem::hide_others(Some(t("Ocultar otras", "Hide others"))));
            let _ = app_menu.append(&PredefinedMenuItem::show_all(Some(t("Mostrar todo", "Show all"))));
            let _ = app_menu.append(&PredefinedMenuItem::separator());
            self.add(&app_menu, &[MItem::Act { label: t("Salir de YA! Box", "Quit YA! Box").into(), act: Action::Quit, key: Some("Cmd+Q"), checked: None, enabled: true }]);
            let _ = menu.append(&app_menu);
            let window_title = t("Ventana", "Window");
            let help_title = t("Ayuda", "Help");
            for (title, items) in model {
                let s = Submenu::new(title, true);
                self.add(&s, items);
                if title == window_title {
                    let _ = s.append(&PredefinedMenuItem::separator());
                    let _ = s.append(&PredefinedMenuItem::bring_all_to_front(Some(t("Traer todo al frente", "Bring all to front"))));
                }
                let _ = menu.append(&s);
                if title == window_title {
                    s.set_as_windows_menu_for_nsapp();
                }
                if title == help_title {
                    s.set_as_help_menu_for_nsapp();
                }
            }
            menu.init_for_nsapp();
            self.menu = menu;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn keys_read_and_print() {
        let sc = super::parse_shortcut("Shift+Cmd+M").unwrap();
        assert!(sc.modifiers.shift && sc.modifiers.command);
        assert!(super::parse_shortcut("Cmd+Comma").is_some());
        assert!(super::parse_shortcut("Shift+Tab").is_some());
        if cfg!(target_os = "macos") {
            assert_eq!(super::pretty_key("Shift+Cmd+M"), "⇧⌘M");
        }
    }
}
