//! Adding a cloud: choose the service, fill in what it needs (nothing for those that sign in in
//! the web browser) and YA! Box connects it with the engine, step by step (rclone's own
//! configuration questions, asked here in plain words); at the end, it mounts as a disk.

use crate::app::{App, Msg};
use crate::i18n::{t, tf};
use crate::model::DriveCfg;
use crate::providers::{Group, Kind, Provider, ALL};
use crate::theme::{self, Tip};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Pick,
    Form,
    /// YA! Box's own key at the service, asked before the first sign-in there.
    Keys,
    Working,
    Question,
    Done,
}

pub struct Wizard {
    pub step: Step,
    pub provider: Option<&'static Provider>,
    /// A kind of storage from the engine's full list («Todos los servicios»).
    pub generic: Option<Value>,
    pub label: String,
    pub values: HashMap<String, String>,
    /// Encrypted folders: the disk and the folder in it.
    pub inside: (String, String),
    pub remote: String,
    pub question: Option<Value>,
    pub state: String,
    pub answer: String,
    pub error: Option<String>,
    pub mount_now: bool,
    pub filter: String,
    pub show_all: bool,
    /// Signing in again to an existing disk.
    pub reconnect: bool,
    pub status: String,
    pub created: bool,
    /// The engine's step that starts the sign-in in the browser (to start it again cleanly).
    pub signin_state: String,
    /// «Reintentar» was pressed: the sign-in in progress is stopped and started again.
    pub restart: bool,
    /// Keys typed for this service when YA! Box has none of its own there yet.
    pub keys: crate::identity::Keys,
    /// The person chose to connect without YA! Box's own key this time.
    pub keys_skipped: bool,
    /// Ask every question of the engine instead of taking the usual answers (SharePoint, shared drives…).
    pub advanced: bool,
}

impl Wizard {
    fn backend(&self) -> String {
        if let Some(p) = self.provider {
            return p.backend.to_string();
        }
        self.generic.as_ref().and_then(|g| g.get("Name")).and_then(|n| n.as_str()).unwrap_or("").to_string()
    }

    fn display_name(&self) -> String {
        if let Some(p) = self.provider {
            return p.label().to_string();
        }
        crate::providers::backend_name(&self.backend())
    }
}

/// The engine's configuration questions, in plain words (others show the engine's own help).
fn question_title(name: &str) -> Option<&'static str> {
    Some(match name {
        "config_change_team_drive" => t("¿Quieres usar una unidad compartida de Google Drive?", "Do you want to use a Google Drive shared drive?"),
        "config_team_drive" => t("Elige la unidad compartida", "Choose the shared drive"),
        "config_type" => t("¿Qué quieres conectar?", "What do you want to connect?"),
        "config_driveid" => t("Elige la unidad", "Choose the drive"),
        "config_drive_ok" => t("¿Es esta la unidad correcta?", "Is this the right drive?"),
        "config_site" | "config_site_url" => t("Dirección del sitio de SharePoint", "SharePoint site address"),
        "config_search_term" => t("Busca el sitio de SharePoint", "Search for the SharePoint site"),
        "config_2fa" | "2fa" | "config_code" => t("Código de verificación", "Verification code"),
        "config_refresh_token" => t("¿Pedir un acceso nuevo?", "Ask for new access?"),
        "config_login_token" | "config_token" => t("Código de inicio de sesión", "Login token"),
        "config_mountpoint" => t("Elige la carpeta", "Choose the folder"),
        "config_device" => t("Elige el dispositivo", "Choose the device"),
        "config_root_folder_id" => t("Carpeta raíz", "Root folder"),
        "config_shared_client_id" => t("Google necesita la clave de YA! Box", "Google needs YA! Box's key"),
        "client_id" | "config_client_id" => t("ID de cliente de YA! Box", "YA! Box's client ID"),
        "client_secret" | "config_client_secret" => t("Secreto de cliente de YA! Box", "YA! Box's client secret"),
        _ => return None,
    })
}

/// The usual answer to an engine's question, given without asking (the person signs in and the
/// disk is ready, as CloudMounter does): OneDrive's own drive, no Google shared drive.
fn usual_answer(name: &str, option: &Value) -> Option<String> {
    let default = || option.get("DefaultStr").and_then(|d| d.as_str()).map(str::to_string).or_else(|| option.get("Default").and_then(|d| d.as_str()).map(str::to_string));
    match name {
        "config_type" => Some("onedrive".into()),
        "config_driveid" => default().filter(|d| !d.is_empty()).or_else(|| option.get("Examples").and_then(|e| e.as_array()).and_then(|a| a.first()).and_then(|x| x.get("Value")).and_then(|v| v.as_str()).map(str::to_string)),
        "config_drive_ok" => Some("true".into()),
        "config_change_team_drive" => Some("false".into()),
        _ => None,
    }
}

impl App {
    pub fn open_wizard(&mut self, id: Option<&str>) {
        let mut w = Wizard {
            step: Step::Pick,
            provider: None,
            generic: None,
            label: String::new(),
            values: HashMap::new(),
            inside: (self.settings.drives.iter().find(|d| d.backend != "crypt").map(|d| d.remote.clone()).unwrap_or_default(), "YA! Box Cifrado".into()),
            remote: String::new(),
            question: None,
            state: String::new(),
            answer: String::new(),
            error: None,
            mount_now: true,
            filter: String::new(),
            show_all: false,
            reconnect: false,
            status: String::new(),
            created: false,
            signin_state: String::new(),
            restart: false,
            keys: Default::default(),
            keys_skipped: false,
            advanced: false,
        };
        match id {
            Some("*") => {
                w.show_all = true;
                self.load_providers();
            }
            Some(id) => {
                if let Some(p) = crate::providers::by_id(id) {
                    self.wizard_pick(&mut w, p);
                }
            }
            None => {}
        }
        self.wizard = Some(w);
    }

    fn wizard_pick(&self, w: &mut Wizard, p: &'static Provider) {
        w.provider = Some(p);
        w.generic = None;
        w.step = Step::Form;
        w.error = None;
        w.values.clear();
        for f in p.fields {
            if !f.default.is_empty() {
                w.values.insert(f.key.to_string(), f.default.to_string());
            }
        }
        let taken: Vec<String> = self.settings.drives.iter().map(|d| d.label.clone()).collect();
        let mut label = p.label().to_string();
        let mut n = 2;
        while taken.iter().any(|x| x == &label) {
            label = format!("{} {n}", p.label());
            n += 1;
        }
        w.label = label;
        w.mount_now = p.backend != "alias";
    }

    fn load_providers(&self) {
        if self.all_providers.is_some() {
            return;
        }
        self.work(|rc, tx| {
            let r = rc.call("config/providers", json!({})).map(|v| v.get("providers").and_then(|p| p.as_array()).cloned().unwrap_or_default());
            tx.send(Msg::Providers(r));
        });
    }

    /// Signing in again to a disk (its access ran out, or to move it to YA! Box's own key).
    pub fn reconnect(&mut self, remote: &str) {
        let Some(d) = self.drive(remote).cloned() else { return };
        self.open_wizard(Some(&d.provider));
        let ask_keys = self.missing_keys(&d.backend);
        if let Some(w) = self.wizard.as_mut() {
            w.reconnect = true;
            w.remote = remote.to_string();
            w.label = d.label.clone();
            w.created = true;
            w.mount_now = false;
            if ask_keys {
                w.step = Step::Keys;
                return;
            }
        }
        self.reconnect_start();
    }

    /// The sign-in of a disk again, with YA! Box's own key when it has one there (the disk then
    /// moves to it).
    fn reconnect_start(&mut self) {
        let Some(w) = self.wizard.as_mut() else { return };
        w.step = Step::Working;
        w.error = None;
        w.status = t("Abriendo el navegador para iniciar sesión…", "Opening the browser to sign in…").into();
        let r = w.remote.clone();
        let mut params = serde_json::Map::new();
        if !w.keys_skipped {
            if let Some(k) = crate::identity::keys_for(&self.settings, &w.backend()) {
                params.insert("client_id".into(), json!(k.client_id.trim()));
                params.insert("client_secret".into(), json!(k.client_secret.trim()));
            }
        }
        self.work(move |rc, tx| {
            let cancel = AtomicBool::new(false);
            let res = rc.call_job("config/update", json!({ "name": r, "parameters": params, "opt": { "nonInteractive": true, "obscure": true } }), &cancel, |_| {});
            tx.send(Msg::Wizard(res));
        });
    }

    /// A service that signs in in the browser where YA! Box has no key of its own yet (its page
    /// would show the engine's generic name instead of «YA! Box»).
    fn missing_keys(&self, backend: &str) -> bool {
        crate::identity::service(backend).is_some() && crate::identity::keys_for(&self.settings, backend).is_none()
    }

    fn wizard_connect(&mut self) {
        let Some(w) = self.wizard.as_mut() else { return };
        // What the form says, checked.
        let mut params = serde_json::Map::new();
        if let Some(p) = w.provider {
            for (k, v) in p.fixed {
                params.insert(k.to_string(), json!(v));
            }
            for f in p.fields {
                let v = if f.kind == Kind::DriveFolder {
                    if w.inside.0.is_empty() {
                        String::new()
                    } else {
                        let d = self.settings.drive(&w.inside.0).map(|d| d.fs()).unwrap_or_else(|| format!("{}:", w.inside.0));
                        let sep = if d.ends_with(':') { "" } else { "/" };
                        format!("{d}{sep}{}", w.inside.1.trim_matches('/'))
                    }
                } else {
                    w.values.get(f.key).cloned().unwrap_or_default()
                };
                if f.required && v.trim().is_empty() {
                    w.error = Some(tf("Falta «{}».", "«{}» is missing.", &[&t(f.es, f.en)]));
                    return;
                }
                if !v.trim().is_empty() {
                    let v = if f.kind == Kind::File || f.kind == Kind::Folder { v.trim().replacen('~', &crate::paths::home().display().to_string(), 1) } else { v.trim().to_string() };
                    params.insert(f.key.to_string(), json!(v));
                }
            }
        } else if let Some(g) = &w.generic {
            for o in g.get("Options").and_then(|o| o.as_array()).cloned().unwrap_or_default() {
                let name = o.get("Name").and_then(|n| n.as_str()).unwrap_or("").to_string();
                if let Some(v) = w.values.get(&name) {
                    if !v.trim().is_empty() {
                        params.insert(name, json!(v.trim()));
                    }
                }
            }
        }
        if w.label.trim().is_empty() {
            w.error = Some(t("Ponle un nombre al disco.", "Give the disk a name.").into());
            return;
        }
        // YA! Box introduces itself with its own keys where it has them (the sign-in page then
        // says «YA! Box»): the ones given in Ajustes ▸ Identidad, or built in. Without them, it
        // asks for them first.
        let backend_name = w.backend();
        let browser = w.provider.map(|p| p.browser).unwrap_or(false);
        if browser && !w.keys_skipped && crate::identity::service(&backend_name).is_some() && crate::identity::keys_for(&self.settings, &backend_name).is_none() {
            w.step = Step::Keys;
            w.error = None;
            return;
        }
        if browser && !w.keys_skipped {
            if let Some(k) = crate::identity::keys_for(&self.settings, &backend_name) {
                params.insert("client_id".into(), json!(k.client_id.trim()));
                if !k.client_secret.trim().is_empty() {
                    params.insert("client_secret".into(), json!(k.client_secret.trim()));
                }
            }
        }
        let taken: Vec<String> = self.settings.drives.iter().map(|d| d.remote.clone()).collect();
        w.remote = crate::providers::remote_id(&w.label, &taken);
        w.step = Step::Working;
        w.error = None;
        w.created = true;
        let browser = w.provider.map(|p| p.browser).unwrap_or(false);
        w.status = if browser { t("Abriendo el navegador para iniciar sesión…", "Opening the browser to sign in…").into() } else { t("Conectando…", "Connecting…").into() };
        let name = w.remote.clone();
        let backend = w.backend();
        let params = Value::Object(params);
        self.work(move |rc, tx| {
            let cancel = AtomicBool::new(false);
            let res = rc.call_job("config/create", json!({ "name": name, "type": backend, "parameters": params, "opt": { "nonInteractive": true, "obscure": true } }), &cancel, |_| {});
            tx.send(Msg::Wizard(res));
        });
    }

    fn wizard_continue(&mut self, answer: String) {
        let Some(w) = self.wizard.as_mut() else { return };
        w.step = Step::Working;
        w.error = None;
        let is_local = w.question.as_ref().and_then(|q| q.get("Name")).and_then(|n| n.as_str()) == Some("config_is_local");
        if is_local {
            // Kept to start the sign-in again cleanly («Reintentar»).
            w.signin_state = w.state.clone();
        }
        w.status = if is_local { t("Inicia sesión en la pestaña del navegador que se ha abierto y da permiso a YA! Box. Vuelve aquí al terminar.", "Sign in in the browser tab that opened and allow YA! Box. Come back here when you're done.").into() } else { t("Conectando…", "Connecting…").into() };
        let name = w.remote.clone();
        let state = w.state.clone();
        // Phones and tablets: the engine can't open the browser there, so YA! Box opens the
        // sign-in page itself as soon as the engine has it ready.
        let open_page = is_local && cfg!(any(target_os = "android", target_os = "ios"));
        self.work(move |rc, tx| {
            if open_page {
                let (rc2, tx2) = (rc.clone(), tx.clone());
                std::thread::spawn(move || {
                    for _ in 0..80 {
                        std::thread::sleep(std::time::Duration::from_millis(250));
                        let url = rc2.call("config/oauthstatus", json!({})).ok().and_then(|v| v.get("authUrl").and_then(|u| u.as_str()).map(str::to_string)).filter(|u| !u.is_empty());
                        if let Some(url) = url {
                            tx2.send(Msg::OpenUrl(url));
                            return;
                        }
                    }
                });
            }
            let cancel = AtomicBool::new(false);
            let res = rc.call_job("config/update", json!({ "name": name, "parameters": {}, "opt": { "nonInteractive": true, "continue": true, "obscure": true, "state": state, "result": answer } }), &cancel, |_| {});
            if open_page {
                tx.send(Msg::CloseBrowser);
            }
            tx.send(Msg::Wizard(res));
        });
    }

    /// The engine's answer to a step: another question, done, or an error.
    pub fn wizard_answer(&mut self, res: Result<Value, String>) {
        let Some(w) = self.wizard.as_mut() else { return };
        // «Reintentar»: the sign-in that was stopped starts again from its first step, in one
        // new browser tab (two sign-in tabs at once make Microsoft answer AADSTS165000).
        if w.restart && !w.signin_state.is_empty() {
            w.restart = false;
            w.state = w.signin_state.clone();
            w.question = Some(json!({ "Name": "config_is_local" }));
            self.wizard_continue("true".into());
            return;
        }
        match res {
            Err(e) => {
                let e = crate::identity::brand(&e);
                w.error = Some(e);
                w.step = if w.reconnect { Step::Working } else if w.question.is_some() { Step::Question } else { Step::Form };
                w.status.clear();
            }
            Ok(out) => {
                let state = out.get("State").and_then(|s| s.as_str()).unwrap_or("").to_string();
                let error = out.get("Error").and_then(|s| s.as_str()).unwrap_or("").to_string();
                let option = out.get("Option").cloned().filter(|o| !o.is_null());
                if state.is_empty() {
                    if !error.is_empty() {
                        w.error = Some(error);
                        w.step = Step::Form;
                        return;
                    }
                    w.step = Step::Done;
                    w.status.clear();
                    if !w.reconnect {
                        let p = w.provider;
                        let backend = w.backend();
                        let d = DriveCfg {
                            remote: w.remote.clone(),
                            label: w.label.trim().to_string(),
                            backend: backend.clone(),
                            provider: p.map(|p| p.id.to_string()).unwrap_or_default(),
                            auto_mount: backend != "alias",
                            created: crate::fmtx::now_secs(),
                            ..Default::default()
                        };
                        let remote = d.remote.clone();
                        self.settings.drives.retain(|x| x.remote != remote);
                        self.settings.drives.push(d);
                        self.dupes.scope.insert(remote.clone());
                        self.selected = Some(remote.clone());
                        self.save();
                        self.refresh_remotes();
                        self.refresh_about(&remote);
                    }
                    return;
                }
                let name = option.as_ref().and_then(|o| o.get("Name")).and_then(|n| n.as_str()).unwrap_or("").to_string();
                w.state = state;
                w.question = option.clone();
                w.error = if error.is_empty() { None } else { Some(crate::identity::brand(&error)) };
                // Asked of every service that signs in in the browser: yes, this computer has one.
                if name == "config_is_local" || (w.reconnect && name == "config_refresh_token") {
                    self.wizard_continue("true".into());
                    return;
                }
                // The keys typed for this service (Google, without YA! Box's own built in): the
                // engine asks for them one at a time after «use your own key».
                if !w.keys.client_id.trim().is_empty() {
                    match name.as_str() {
                        "config_shared_client_id" => {
                            self.wizard_continue("false".into());
                            return;
                        }
                        "client_id" | "config_client_id" => {
                            let id = w.keys.client_id.trim().to_string();
                            self.wizard_continue(id);
                            return;
                        }
                        "client_secret" | "config_client_secret" => {
                            let secret = w.keys.client_secret.trim().to_string();
                            self.wizard_continue(secret);
                            return;
                        }
                        _ => {}
                    }
                }
                // The usual answers (OneDrive's own drive, no Google shared drive) unless every
                // question was asked for.
                if !w.advanced {
                    if let Some(a) = option.as_ref().and_then(|o| usual_answer(&name, o)) {
                        self.wizard_continue(a);
                        return;
                    }
                }
                let default = option.as_ref().and_then(|o| o.get("DefaultStr").and_then(|d| d.as_str()).map(str::to_string).or_else(|| o.get("Default").map(|d| match d {
                    Value::String(s) => s.clone(),
                    Value::Null => String::new(),
                    other => other.to_string(),
                }))).unwrap_or_default();
                if let Some(w) = self.wizard.as_mut() {
                    w.answer = default;
                    w.step = Step::Question;
                }
            }
        }
    }

    fn wizard_cancel(&mut self) {
        if let Some(w) = self.wizard.take() {
            if w.created && !w.reconnect && w.step != Step::Done {
                let name = w.remote.clone();
                self.work(move |rc, _tx| {
                    let _ = rc.call("config/oauthstop", json!({}));
                    let _ = rc.call("config/delete", json!({ "name": name }));
                });
            } else if w.step == Step::Working {
                self.work(|rc, _tx| {
                    let _ = rc.call("config/oauthstop", json!({}));
                });
            }
        }
    }

    pub fn wizard_ui(&mut self, ctx: &egui::Context) {
        if self.wizard.is_none() {
            return;
        }
        let pal = self.pal;
        let mut close = false;
        let mut finish = false;
        let modal = egui::Modal::new(egui::Id::unique("wizard")).backdrop_color(Color32::from_black_alpha(120)).frame(egui::Frame::NONE.fill(pal.card).corner_radius(14).stroke(Stroke::new(1.0, pal.line)).inner_margin(egui::Margin::same(20))).show(ctx, |ui| {
            ui.set_width(700.0);
            let step = self.wizard.as_ref().map(|w| w.step).unwrap_or(Step::Pick);
            if step != Step::Form {
                ui.set_min_height(300.0);
            }
            // The header.
            ui.horizontal(|ui| {
                // The service's own tile once it is chosen; YA! Box's icon before.
                let service = self.wizard.as_ref().and_then(|w| w.provider).filter(|_| step != Step::Pick);
                if let Some(p) = service {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    theme::provider_tile(ui.painter(), ui.ctx(), r, Color32::from_rgb(p.color[0], p.color[1], p.color[2]), p.symbol());
                } else if let Some(tex) = crate::icons::app_icon(ui.ctx(), 64) {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    ui.painter().image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                ui.vertical(|ui| {
                    let title = match step {
                        Step::Pick => t("Añadir una nube o un servidor", "Add a cloud or a server").to_string(),
                        Step::Done => t("Listo", "Done").to_string(),
                        _ => self.wizard.as_ref().map(|w| w.display_name()).unwrap_or_default(),
                    };
                    ui.label(egui::RichText::new(title).font(theme::semibold(16.0)).color(pal.ink));
                    let sub = match step {
                        Step::Pick => t("Elige el servicio: se montará como un disco de este equipo.", "Choose the service: it will mount as a disk of this computer."),
                        Step::Form => t("Lo que hace falta para conectarlo.", "What it needs to connect."),
                        Step::Keys => t("Para que su página de inicio de sesión diga «YA! Box».", "So its sign-in page says «YA! Box»."),
                        Step::Working | Step::Question => t("Conectando con el servicio.", "Connecting to the service."),
                        Step::Done => t("La conexión está guardada en este equipo.", "The connection is saved on this computer."),
                    };
                    ui.label(egui::RichText::new(sub).size(12.0).color(pal.muted));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    if theme::icon_button(ui, &pal, "x", 26.0, false, t("Cerrar", "Close")).clicked() {
                        close = true;
                    }
                });
            });
            ui.add_space(10.0);
            match step {
                Step::Pick => self.wizard_pick_ui(ui),
                Step::Form => self.wizard_form_ui(ui),
                Step::Keys => self.wizard_keys_ui(ui),
                Step::Working => self.wizard_working_ui(ui, &mut close),
                Step::Question => self.wizard_question_ui(ui),
                Step::Done => {
                    if self.wizard_done_ui(ui) {
                        finish = true;
                    }
                }
            }
        });
        if modal.should_close() && self.wizard.as_ref().map(|w| w.step != Step::Working).unwrap_or(true) {
            close = true;
        }
        if finish {
            if let Some(w) = self.wizard.take() {
                if w.mount_now && !w.reconnect {
                    let r = w.remote.clone();
                    // The engine has just saved the connection: mount once it is known.
                    self.mount(&r);
                }
                if w.reconnect {
                    self.toast(t("Sesión renovada.", "Signed in again."), false);
                }
            }
        } else if close {
            self.wizard_cancel();
        }
    }

    fn wizard_pick_ui(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let mut picked: Option<&'static Provider> = None;
        let mut picked_generic: Option<Value> = None;
        let show_all = self.wizard.as_ref().map(|w| w.show_all).unwrap_or(false);
        egui::ScrollArea::vertical().id_salt("wizard-pick").max_height(400.0).auto_shrink([false, true]).show(ui, |ui| {
            if !show_all {
                for (group, title) in [(Group::Cloud, t("Nubes", "Clouds")), (Group::Server, t("Servidores y almacenamiento", "Servers and storage")), (Group::More, t("Más con YA! Box", "More with YA! Box"))] {
                    theme::section_title(ui, &pal, title);
                    let list: Vec<&'static Provider> = ALL.iter().filter(|p| p.group == group).collect();
                    let w = ui.available_width();
                    let cols = 5;
                    let tw = (w - 8.0 * (cols as f32 - 1.0)) / cols as f32;
                    for row in list.chunks(cols) {
                        let (rr, _) = ui.allocate_exact_size(Vec2::new(w, 70.0), Sense::hover());
                        for (i, p) in row.iter().enumerate() {
                            let cr = Rect::from_min_size(Pos2::new(rr.left() + i as f32 * (tw + 8.0), rr.top()), Vec2::new(tw, 64.0));
                            let resp = ui.interact(cr, ui.scope_id().with(("wpick", p.id)), Sense::click());
                            ui.painter().rect_filled(cr, CornerRadius::same(10), if resp.hovered() { pal.hover } else if pal.dark { Color32::from_white_alpha(6) } else { Color32::from_black_alpha(5) });
                            let tile = Rect::from_center_size(Pos2::new(cr.center().x, cr.top() + 22.0), Vec2::splat(28.0));
                            theme::provider_tile(ui.painter(), ui.ctx(), tile, Color32::from_rgb(p.color[0], p.color[1], p.color[2]), p.symbol());
                            ui.painter().text(Pos2::new(cr.center().x, cr.bottom() - 12.0), Align2::CENTER_CENTER, p.label(), FontId::proportional(11.5), pal.ink);
                            if resp.tip(t(p.es, p.en)).clicked() {
                                picked = Some(p);
                            }
                        }
                    }
                    ui.add_space(4.0);
                }
                ui.add_space(4.0);
                if theme::tool_button(ui, &pal, "list", t("Todos los servicios del motor (más de 70)…", "Every service the engine knows (70+)…"), "").clicked() {
                    if let Some(w) = self.wizard.as_mut() {
                        w.show_all = true;
                    }
                    self.load_providers();
                }
            } else {
                ui.horizontal(|ui| {
                    if theme::tool_button(ui, &pal, "chevron-left", t("Volver", "Back"), "").clicked() {
                        if let Some(w) = self.wizard.as_mut() {
                            w.show_all = false;
                        }
                    }
                    if let Some(w) = self.wizard.as_mut() {
                        theme::text_field(ui, &mut w.filter, t("Buscar servicio", "Search service"), 260.0, false);
                    }
                });
                ui.add_space(6.0);
                match self.all_providers.clone() {
                    None => {
                        ui.horizontal(|ui| {
                            ui.add(egui::Spinner::new().size(14.0));
                            ui.label(t("Pidiendo la lista al motor…", "Asking the engine for the list…"));
                        });
                    }
                    Some(list) => {
                        let filter = self.wizard.as_ref().map(|w| w.filter.to_lowercase()).unwrap_or_default();
                        for p in list.iter() {
                            if p.get("Hide").and_then(|h| h.as_bool()).unwrap_or(false) {
                                continue;
                            }
                            let name = p.get("Name").and_then(|n| n.as_str()).unwrap_or("");
                            let desc = p.get("Description").and_then(|n| n.as_str()).unwrap_or("");
                            if !filter.is_empty() && !name.to_lowercase().contains(&filter) && !desc.to_lowercase().contains(&filter) {
                                continue;
                            }
                            let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
                            if resp.hovered() {
                                ui.painter().rect_filled(r, CornerRadius::same(7), pal.hover);
                            }
                            let (c, icon) = crate::providers::look("", name);
                            theme::provider_tile(ui.painter(), ui.ctx(), Rect::from_min_size(Pos2::new(r.left() + 6.0, r.top() + 5.0), Vec2::splat(24.0)), Color32::from_rgb(c[0], c[1], c[2]), icon);
                            ui.painter().text(Pos2::new(r.left() + 40.0, r.center().y), Align2::LEFT_CENTER, crate::providers::backend_name(name), theme::semibold(12.5), pal.ink);
                            ui.painter().text(Pos2::new(r.left() + 200.0, r.center().y), Align2::LEFT_CENTER, desc, FontId::proportional(12.0), pal.muted);
                            if resp.clicked() {
                                if let Some(known) = crate::providers::by_backend(name) {
                                    picked = Some(known);
                                } else {
                                    picked_generic = Some(p.clone());
                                }
                            }
                        }
                    }
                }
            }
        });
        if let Some(p) = picked {
            let mut w = self.wizard.take().unwrap();
            self.wizard_pick(&mut w, p);
            self.wizard = Some(w);
        } else if let Some(g) = picked_generic {
            if let Some(w) = self.wizard.as_mut() {
                let name = g.get("Name").and_then(|n| n.as_str()).unwrap_or("").to_string();
                w.label = crate::providers::backend_name(&name);
                w.values.clear();
                for o in g.get("Options").and_then(|o| o.as_array()).cloned().unwrap_or_default() {
                    if let (Some(n), Some(d)) = (o.get("Name").and_then(|n| n.as_str()), o.get("DefaultStr").and_then(|d| d.as_str())) {
                        if !d.is_empty() {
                            w.values.insert(n.to_string(), d.to_string());
                        }
                    }
                }
                w.generic = Some(g);
                w.provider = None;
                w.step = Step::Form;
                w.error = None;
            }
        }
    }

    fn wizard_form_ui(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let drives: Vec<(String, String)> = self.settings.drives.iter().filter(|d| d.backend != "crypt").map(|d| (d.remote.clone(), d.label.clone())).collect();
        let mut back = false;
        let mut connect = false;
        let Some(w) = self.wizard.as_mut() else { return };
        let lw = 170.0;
        egui::ScrollArea::vertical().id_salt("wizard-form").max_height(330.0).auto_shrink([false, true]).show(ui, |ui| {
            if let Some(p) = w.provider {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                    theme::provider_tile(ui.painter(), ui.ctx(), r, Color32::from_rgb(p.color[0], p.color[1], p.color[2]), p.symbol());
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(t(p.es, p.en)).size(12.5).color(pal.muted));
                });
                ui.add_space(10.0);
            }
            theme::form_row(ui, &pal, t("Nombre del disco", "Disk name"), lw, |ui| {
                theme::text_field(ui, &mut w.label, "", 300.0, false);
            });
            if let Some(p) = w.provider {
                for f in p.fields {
                    let label = t(f.es, f.en);
                    let label = if f.required { label.to_string() } else { label.to_string() };
                    theme::form_row(ui, &pal, &label, lw, |ui| {
                        let v = w.values.entry(f.key.to_string()).or_default();
                        match f.kind {
                            Kind::Text | Kind::Number => {
                                theme::text_field(ui, v, f.hint, 300.0, false);
                            }
                            Kind::Password => {
                                theme::text_field(ui, v, "", 300.0, true);
                            }
                            Kind::Bool => {
                                let mut on = v == "true";
                                if theme::checkbox(ui, &mut on, "").changed() {
                                    *v = on.to_string();
                                }
                            }
                            Kind::Choice(opts) => {
                                let shown = opts.iter().find(|(k, _)| k == v).map(|(_, l)| l.to_string()).unwrap_or_else(|| v.clone());
                                theme::combo(("choice", f.key)).selected_text(shown).width(300.0).show_ui(ui, |ui| {
                                    for (k, l) in opts.iter() {
                                        ui.selectable_value(v, k.to_string(), *l);
                                    }
                                });
                            }
                            Kind::Folder | Kind::File => {
                                theme::text_field(ui, v, f.hint, 220.0, false);
                                if crate::mounts::HAS_FILE_DIALOGS && ui.button(t("Elegir…", "Choose…")).clicked() {
                                    let picked = if f.kind == Kind::Folder { crate::pick::folder(None) } else { crate::pick::file() };
                                    if let Some(path) = picked {
                                        *v = path.display().to_string();
                                        if f.kind == Kind::Folder {
                                            if let Some(name) = path.file_name() {
                                                w.label = name.to_string_lossy().to_string();
                                            }
                                        }
                                    }
                                }
                            }
                            Kind::DriveFolder => {
                                let shown = drives.iter().find(|(r, _)| *r == w.inside.0).map(|(_, l)| l.clone()).unwrap_or_else(|| t("Elige un disco", "Choose a disk").into());
                                theme::combo("inside").selected_text(shown).width(150.0).show_ui(ui, |ui| {
                                    for (r, l) in &drives {
                                        ui.selectable_value(&mut w.inside.0, r.clone(), l);
                                    }
                                });
                                theme::text_field(ui, &mut w.inside.1, f.hint, 142.0, false).tip(t("La carpeta de ese disco donde se guardará todo cifrado", "The folder of that disk where everything is kept encrypted"));
                            }
                        }
                    });
                }
                if p.browser {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        crate::icons::paint(ui, "globe", Rect::from_min_size(ui.cursor().min + Vec2::new(0.0, 2.0), Vec2::splat(15.0)), pal.accent);
                        ui.add_space(20.0);
                        ui.label(egui::RichText::new(t("Al pulsar Conectar se abre tu navegador: inicia sesión en tu cuenta y da permiso. YA! Box no ve tu contraseña.", "Pressing Connect opens your browser: sign in to your account and allow access. YA! Box never sees your password.")).size(12.0).color(pal.muted));
                    });
                    if matches!(p.backend, "onedrive" | "drive") {
                        theme::checkbox(ui, &mut w.advanced, t("Elegir qué conectar (SharePoint, unidades compartidas…)", "Choose what to connect (SharePoint, shared drives…)"));
                    }
                }
                if p.backend == "crypt" {
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(t("Guarda la contraseña en un lugar seguro: sin ella no se pueden recuperar los archivos.", "Keep the password somewhere safe: without it the files can't be recovered.")).size(12.0).color(pal.warn));
                }
            } else if let Some(g) = &w.generic {
                let desc = g.get("Description").and_then(|d| d.as_str()).unwrap_or("");
                ui.label(egui::RichText::new(desc).size(12.0).color(pal.muted));
                ui.add_space(6.0);
                for o in g.get("Options").and_then(|o| o.as_array()).cloned().unwrap_or_default() {
                    if o.get("Advanced").and_then(|a| a.as_bool()).unwrap_or(false) {
                        continue;
                    }
                    let name = o.get("Name").and_then(|n| n.as_str()).unwrap_or("").to_string();
                    if name.is_empty() || name.starts_with("client_") || name == "token" || name == "auth_url" || name == "token_url" {
                        continue;
                    }
                    let help = o.get("Help").and_then(|h| h.as_str()).unwrap_or("").lines().next().unwrap_or("").to_string();
                    let password = o.get("IsPassword").and_then(|b| b.as_bool()).unwrap_or(false);
                    let is_bool = o.get("Type").and_then(|t| t.as_str()) == Some("bool");
                    let examples: Vec<(String, String)> = o.get("Examples").and_then(|e| e.as_array()).map(|a| a.iter().map(|x| (x.get("Value").and_then(|v| v.as_str()).unwrap_or("").to_string(), x.get("Help").and_then(|v| v.as_str()).unwrap_or("").lines().next().unwrap_or("").to_string())).collect()).unwrap_or_default();
                    let exclusive = o.get("Exclusive").and_then(|b| b.as_bool()).unwrap_or(false);
                    theme::form_row_tip(ui, &pal, &name, lw, &help, |ui| {
                        let v = w.values.entry(name.clone()).or_default();
                        if is_bool {
                            let mut on = v == "true";
                            if theme::checkbox(ui, &mut on, "").changed() {
                                *v = on.to_string();
                            }
                        } else if !examples.is_empty() && exclusive {
                            theme::combo(("gen", name.clone())).selected_text(v.clone()).width(300.0).show_ui(ui, |ui| {
                                for (k, l) in &examples {
                                    ui.selectable_value(v, k.clone(), format!("{k} — {l}"));
                                }
                            });
                        } else {
                            theme::text_field(ui, v, "", 300.0, password);
                        }
                    });
                }
            }
        });
        if let Some(e) = &w.error {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(e).size(12.0).color(pal.danger));
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button(t("Atrás", "Back")).clicked() {
                back = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::primary_button(ui, &pal, t("Conectar", "Connect"), self.rc.is_some()).clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    connect = true;
                }
            });
        });
        if back {
            if let Some(w) = self.wizard.as_mut() {
                w.step = Step::Pick;
                w.error = None;
            }
        }
        if connect {
            self.wizard_connect();
        }
    }

    fn wizard_working_ui(&mut self, ui: &mut egui::Ui, close: &mut bool) {
        let pal = self.pal;
        let (status, error, browser) = match self.wizard.as_ref() {
            Some(w) => (w.status.clone(), w.error.clone(), w.provider.map(|p| p.browser).unwrap_or(false)),
            None => return,
        };
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            if error.is_none() {
                ui.add(egui::Spinner::new().size(28.0));
                ui.add_space(12.0);
            }
            ui.label(egui::RichText::new(&status).size(13.5).color(pal.ink));
            if let Some(e) = &error {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(e).size(12.0).color(pal.danger));
            }
            let signing_in = browser && error.is_none() && self.wizard.as_ref().map(|w| !w.signin_state.is_empty()).unwrap_or(false);
            let backend = self.wizard.as_ref().map(|w| w.backend()).unwrap_or_default();
            let google = crate::identity::needs_own_key(&backend);
            if signing_in {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(t(
                        "Si la página del servicio muestra un error (por ejemplo AADSTS165000 de Microsoft), cierra esa pestaña y pulsa Reintentar: se abre una sola pestaña nueva. Para usar otro navegador, copia el enlace y pégalo allí.",
                        "If the service's page shows an error (such as Microsoft's AADSTS165000), close that tab and press Retry: one new tab opens. To use another browser, copy the link and paste it there.",
                    ))
                    .size(11.5)
                    .color(pal.muted),
                );
                // Google's errors with a key just registered, each with its fix in the console.
                if google {
                    ui.add_space(6.0);
                    for (title, fix) in [
                        (
                            "Error 403: access_denied",
                            t("La app está «en pruebas»: añade tu cuenta de Google en Usuarios de prueba (o publica la app).", "The app is «in testing»: add your Google account under Test users (or publish the app)."),
                        ),
                        (
                            "Error 400: redirect_uri_mismatch",
                            t("El ID de cliente no es de tipo «App de escritorio» (los de «Aplicación web» no aceptan esta dirección): crea uno de ese tipo y pégalo en Revisar la clave.", "The client ID isn't a «Desktop app» one («Web application» ones don't take this address): create one of that kind and paste it in Check the key."),
                        ),
                        (
                            "Error 401: invalid_client",
                            t("El ID o el secreto no coinciden con los de la consola: revisa la clave.", "The ID or the secret doesn't match the console's: check the key."),
                        ),
                    ] {
                        ui.label(egui::RichText::new(format!("{title} — {fix}")).size(11.0).color(pal.muted));
                    }
                }
            }
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 360.0).max(0.0) / 2.0);
                if signing_in {
                    if theme::tool_button(ui, &pal, "refresh-cw", t("Reintentar", "Retry"), t("Detiene este inicio de sesión y abre uno nuevo, limpio", "Stops this sign-in and opens a new, clean one")).clicked() {
                        if let Some(w) = self.wizard.as_mut() {
                            w.restart = true;
                            w.status = t("Volviendo a empezar el inicio de sesión…", "Starting the sign-in again…").into();
                        }
                        self.work(|rc, _tx| {
                            let _ = rc.call("config/oauthstop", json!({}));
                        });
                    }
                    if theme::tool_button(ui, &pal, "copy", t("Copiar enlace", "Copy link"), t("Para abrir el inicio de sesión en otro navegador", "To open the sign-in in another browser")).clicked() {
                        self.work(|rc, tx| {
                            let r = rc.call("config/oauthstatus", json!({})).and_then(|v| v.get("authUrl").and_then(|u| u.as_str()).map(str::to_string).ok_or_else(|| t("El inicio de sesión aún no está listo.", "The sign-in isn't ready yet.").to_string()));
                            match r {
                                Ok(url) => {
                                    tx.ctx.copy_text(url);
                                    tx.send(Msg::Toast(t("Enlace copiado: pégalo en tu navegador.", "Link copied: paste it in your browser.").into(), false));
                                }
                                Err(e) => tx.send(Msg::Toast(e, true)),
                            }
                        });
                    }
                }
            });
            // Google: the console's fixes, and the key itself, one click away.
            if signing_in && google {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 470.0).max(0.0) / 2.0);
                    if theme::tool_button(ui, &pal, "user", t("Usuarios de prueba", "Test users"), "https://console.cloud.google.com/auth/audience").clicked() {
                        crate::mounts::open_url("https://console.cloud.google.com/auth/audience");
                    }
                    if theme::tool_button(ui, &pal, "external-link", t("Clientes de OAuth", "OAuth clients"), "https://console.cloud.google.com/auth/clients").clicked() {
                        crate::mounts::open_url("https://console.cloud.google.com/auth/clients");
                    }
                    if theme::tool_button(ui, &pal, "key-round", t("Revisar la clave", "Check the key"), t("Vuelve al paso de la clave de YA! Box, con la que tienes ahora", "Back to YA! Box's key step, with the one you have now")).clicked() {
                        self.wizard_review_keys();
                    }
                });
            }
            ui.add_space(8.0);
            if ui.button(t("Cancelar", "Cancel")).clicked() {
                *close = true;
            }
        });
    }

    /// Back to the key step during a sign-in (a key typed wrong, or a new client made in the
    /// console): the sign-in in progress stops, and a disk being added is not kept half made.
    fn wizard_review_keys(&mut self) {
        let Some(w) = self.wizard.as_mut() else { return };
        let backend = w.backend();
        let half_made = (w.created && !w.reconnect).then(|| w.remote.clone());
        w.keys = crate::identity::keys_for(&self.settings, &backend).unwrap_or_default();
        w.keys_skipped = false;
        w.step = Step::Keys;
        w.error = None;
        w.signin_state.clear();
        w.question = None;
        if half_made.is_some() {
            w.created = false;
        }
        self.work(move |rc, _tx| {
            let _ = rc.call("config/oauthstop", json!({}));
            if let Some(name) = half_made {
                let _ = rc.call("config/delete", json!({ "name": name }));
            }
        });
    }

    /// YA! Box's own key at a service that signs in in the browser, asked before the first
    /// sign-in there: the three steps to get it (free, once), the return address to give, and the
    /// two fields (kept in Ajustes ▸ Identidad for every disk of that service).
    fn wizard_keys_ui(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let mut go: Option<bool> = None;
        let mut cancel = false;
        let Some(w) = self.wizard.as_mut() else { return };
        let backend = w.backend();
        let Some(s) = crate::identity::service(&backend) else {
            w.keys_skipped = true;
            w.step = if w.reconnect { Step::Working } else { Step::Form };
            return;
        };
        let name = w.display_name();
        ui.label(egui::RichText::new(tf("Presenta YA! Box ante {}", "Introduce YA! Box to {}", &[&name])).font(theme::semibold(14.0)).color(pal.ink));
        ui.label(
            egui::RichText::new(tf(
                "Para que la página de {} diga «YA! Box» y le dé acceso, YA! Box necesita su propia clave allí. Es gratis y se hace una sola vez:",
                "So {}'s page says «YA! Box» and gives it access, YA! Box needs its own key there. It's free and done once:",
                &[&name],
            ))
            .size(11.5)
            .color(pal.muted),
        );
        ui.add_space(6.0);
        let step = |ui: &mut egui::Ui, n: &str, text: &str| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(n).font(theme::semibold(12.0)).color(pal.accent));
                ui.label(egui::RichText::new(text).size(12.0).color(pal.ink));
            });
        };
        step(ui, "1", t("Abre la consola del servicio e inicia sesión con tu cuenta.", "Open the service's console and sign in with your account."));
        step(ui, "2", t("Crea una app llamada «YA! Box» con esta dirección de vuelta:", "Create an app named «YA! Box» with this return address:"));
        ui.horizontal(|ui| {
            ui.add_space(18.0);
            ui.label(egui::RichText::new(s.redirect).monospace().size(12.0).color(pal.ink));
            if ui.small_button(t("Copiar", "Copy")).clicked() {
                ui.ctx().copy_text(s.redirect.to_string());
            }
        });
        step(ui, "3", t("Copia su ID de cliente y su secreto y pégalos aquí.", "Copy its client ID and secret and paste them here."));
        // Straight to each form of the console, in order.
        let steps = crate::identity::console_steps(&backend);
        ui.horizontal_wrapped(|ui| {
            ui.add_space(18.0);
            for (label, url) in &steps {
                if theme::tool_button(ui, &pal, "external-link", label, url).clicked() {
                    crate::mounts::open_url(url);
                }
            }
            if steps.is_empty() && theme::tool_button(ui, &pal, "external-link", t("Abrir consola", "Open console"), s.console).clicked() {
                crate::mounts::open_url(s.console);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.add_space(18.0);
            if theme::tool_button(ui, &pal, "image", t("Icono de YA! Box para la consola", "YA! Box's icon for the console"), t("Súbelo en la consola: la página de inicio de sesión mostrará el icono de YA! Box", "Upload it in the console: the sign-in page will show YA! Box's icon")).clicked() {
                crate::identity::reveal_icon();
            }
            if theme::tool_button(ui, &pal, "book-open", t("Guía paso a paso", "Step-by-step guide"), t("Cómo presentar YA! Box ante cada servicio", "How to introduce YA! Box to each service")).clicked() {
                crate::identity::open_guide();
            }
        });
        ui.add_space(6.0);
        theme::form_row(ui, &pal, t("ID de cliente", "Client ID"), 130.0, |ui| {
            theme::text_field(ui, &mut w.keys.client_id, "", 420.0, false);
        });
        theme::form_row(ui, &pal, t("Secreto de cliente", "Client secret"), 130.0, |ui| {
            theme::text_field(ui, &mut w.keys.client_secret, "", 420.0, true);
        });
        if let Some(e) = &w.error {
            ui.label(egui::RichText::new(e).size(12.0).color(pal.danger));
        }
        ui.add_space(10.0);
        let ready = !w.keys.client_id.trim().is_empty();
        ui.horizontal(|ui| {
            if ui.button(t("Cancelar", "Cancel")).clicked() {
                cancel = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::primary_button(ui, &pal, t("Continuar", "Continue"), ready).clicked() {
                    go = Some(true);
                }
                // Google has no other way (its page would show another app and refuse it).
                if !crate::identity::needs_own_key(&backend)
                    && ui.button(t("Conectar sin clave propia", "Connect without its own key")).on_hover_text(t("La página del servicio no dirá «YA! Box» (mostrará el nombre genérico del motor). Podrás pasar el disco a la clave de YA! Box después con Discos ▸ Volver a iniciar sesión.", "The service's page won't say «YA! Box» (it will show the engine's generic name). You can move the disk to YA! Box's key later with Disks ▸ Sign in again.")).clicked()
                {
                    go = Some(false);
                }
            });
        });
        if let Some(own) = go {
            let reconnect = w.reconnect;
            if own {
                let keys = crate::identity::Keys { client_id: w.keys.client_id.trim().to_string(), client_secret: w.keys.client_secret.trim().to_string() };
                let key = crate::identity::settings_key(&backend);
                self.settings.identity.insert(key, keys);
                self.save();
            } else {
                w.keys_skipped = true;
            }
            if reconnect {
                self.reconnect_start();
            } else {
                self.wizard_connect();
            }
        } else if cancel {
            self.wizard_cancel();
        }
    }

    /// Google asks for YA! Box's own key (its shared one is retired): where to get it, and the
    /// two fields to paste it (kept in Ajustes ▸ Identidad for the next time).
    fn google_keys_ui(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let mut go: Option<bool> = None;
        let mut cancel = false;
        let Some(w) = self.wizard.as_mut() else { return };
        ui.label(egui::RichText::new(t("Google necesita la clave de YA! Box", "Google needs YA! Box's key")).font(theme::semibold(14.0)).color(pal.ink));
        ui.label(
            egui::RichText::new(t(
                "Google ya no acepta claves compartidas: YA! Box se presenta con la suya, registrada una vez en Google Cloud (es gratis; la guía IDENTIDAD-ANTE-LOS-SERVICIOS.md lo explica paso a paso). Pega aquí su ID y su secreto de cliente: YA! Box los guarda en Ajustes ▸ Identidad para las próximas veces.",
                "Google no longer accepts shared keys: YA! Box introduces itself with its own, registered once in Google Cloud (it's free; the guide IDENTIDAD-ANTE-LOS-SERVICIOS.md explains it step by step). Paste its client ID and secret here: YA! Box keeps them in Settings ▸ Identity for next time.",
            ))
            .size(11.5)
            .color(pal.muted),
        );
        ui.add_space(8.0);
        theme::form_row(ui, &pal, t("ID de cliente", "Client ID"), 130.0, |ui| {
            theme::text_field(ui, &mut w.keys.client_id, "….apps.googleusercontent.com", 420.0, false);
        });
        theme::form_row(ui, &pal, t("Secreto de cliente", "Client secret"), 130.0, |ui| {
            theme::text_field(ui, &mut w.keys.client_secret, "", 420.0, true);
        });
        if theme::tool_button(ui, &pal, "external-link", t("Abrir Google Cloud", "Open Google Cloud"), t("Credenciales ▸ Crear credenciales ▸ ID de cliente de OAuth ▸ App de escritorio", "Credentials ▸ Create credentials ▸ OAuth client ID ▸ Desktop app")).clicked() {
            crate::mounts::open_url("https://console.cloud.google.com/apis/credentials");
        }
        if let Some(e) = &w.error {
            ui.label(egui::RichText::new(e).size(12.0).color(pal.danger));
        }
        ui.add_space(10.0);
        let ready = !w.keys.client_id.trim().is_empty();
        ui.horizontal(|ui| {
            if ui.button(t("Cancelar", "Cancel")).clicked() {
                cancel = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::primary_button(ui, &pal, t("Continuar", "Continue"), ready).clicked() {
                    go = Some(true);
                }
            });
        });
        if let Some(own) = go {
            if own {
                let keys = w.keys.clone();
                let backend = w.backend();
                self.settings.identity.insert(crate::identity::settings_key(&backend), keys);
                self.save();
                self.wizard_continue("false".into());
            } else {
                self.wizard_continue("true".into());
            }
        } else if cancel {
            self.wizard_cancel();
        }
    }

    fn wizard_question_ui(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let mut go: Option<String> = None;
        let mut cancel = false;
        if self.wizard.as_ref().and_then(|w| w.question.as_ref()).and_then(|q| q.get("Name")).and_then(|n| n.as_str()) == Some("config_shared_client_id") {
            self.google_keys_ui(ui);
            return;
        }
        let Some(w) = self.wizard.as_mut() else { return };
        let q = w.question.clone().unwrap_or(Value::Null);
        let name = q.get("Name").and_then(|n| n.as_str()).unwrap_or("").to_string();
        // The engine's own help speaks of YA! Box.
        let help = crate::identity::brand(q.get("Help").and_then(|h| h.as_str()).unwrap_or(""));
        let title = question_title(&name).map(str::to_string).unwrap_or_else(|| help.lines().next().unwrap_or(&name).to_string());
        let is_bool = q.get("Type").and_then(|t| t.as_str()) == Some("bool");
        let password = q.get("IsPassword").and_then(|b| b.as_bool()).unwrap_or(false);
        let examples: Vec<(String, String)> = q.get("Examples").and_then(|e| e.as_array()).map(|a| a.iter().map(|x| (x.get("Value").and_then(|v| v.as_str()).map(str::to_string).unwrap_or_else(|| x.get("Value").map(|v| v.to_string()).unwrap_or_default()), x.get("Help").and_then(|v| v.as_str()).unwrap_or("").to_string())).collect()).unwrap_or_default();
        ui.label(egui::RichText::new(&title).font(theme::semibold(14.0)).color(pal.ink));
        if question_title(&name).is_some() || help.lines().count() > 1 {
            let rest: String = if question_title(&name).is_some() { help.clone() } else { help.lines().skip(1).collect::<Vec<_>>().join("\n") };
            if !rest.trim().is_empty() {
                ui.label(egui::RichText::new(rest.trim()).size(11.5).color(pal.muted));
            }
        }
        ui.add_space(8.0);
        egui::ScrollArea::vertical().id_salt("wizard-q").max_height(260.0).auto_shrink([false, true]).show(ui, |ui| {
            if is_bool {
                ui.horizontal(|ui| {
                    if theme::primary_button(ui, &pal, t("Sí", "Yes"), true).clicked() {
                        go = Some("true".into());
                    }
                    if ui.button(t("No", "No")).clicked() {
                        go = Some("false".into());
                    }
                });
            } else if !examples.is_empty() {
                for (v, h) in &examples {
                    let on = w.answer == *v;
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
                    if on {
                        ui.painter().rect_filled(r, CornerRadius::same(7), pal.sel);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(r, CornerRadius::same(7), pal.hover);
                    }
                    let text = if h.is_empty() { v.clone() } else { format!("{}  ·  {v}", h.lines().next().unwrap_or("")) };
                    ui.painter().text(Pos2::new(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, text, FontId::proportional(12.5), pal.ink);
                    if resp.clicked() {
                        w.answer = v.clone();
                    }
                    if resp.double_clicked() {
                        go = Some(v.clone());
                    }
                }
                if !q.get("Exclusive").and_then(|b| b.as_bool()).unwrap_or(false) {
                    theme::text_field(ui, &mut w.answer, "", 300.0, password);
                }
            } else {
                theme::text_field(ui, &mut w.answer, "", 360.0, password);
            }
        });
        if let Some(e) = &w.error {
            ui.label(egui::RichText::new(e).size(12.0).color(pal.danger));
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button(t("Cancelar", "Cancel")).clicked() {
                cancel = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !is_bool && theme::primary_button(ui, &pal, t("Continuar", "Continue"), true).clicked() {
                    go = Some(w.answer.clone());
                }
            });
        });
        if let Some(a) = go {
            self.wizard_continue(a);
        } else if cancel {
            self.wizard_cancel();
        }
    }

    /// True when «Terminar» is pressed.
    fn wizard_done_ui(&mut self, ui: &mut egui::Ui) -> bool {
        let pal = self.pal;
        let Some(w) = self.wizard.as_mut() else { return false };
        let mut done = false;
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 28.0, pal.ok);
            crate::icons::paint(ui, "check", r.shrink(14.0), Color32::WHITE);
            ui.add_space(12.0);
            let text = if w.reconnect { tf("{} vuelve a estar conectado.", "{} is connected again.", &[&w.label]) } else { tf("{} está conectado.", "{} is connected.", &[&w.label]) };
            ui.label(egui::RichText::new(text).font(theme::semibold(15.0)).color(pal.ink));
            ui.add_space(14.0);
            if !w.reconnect && w.backend() != "alias" {
                theme::checkbox(ui, &mut w.mount_now, t("Montarlo ahora como disco", "Mount it now as a disk"));
                ui.add_space(10.0);
            }
            if theme::primary_button(ui, &pal, t("Terminar", "Finish"), true).clicked() {
                done = true;
            }
        });
        done
    }
}
