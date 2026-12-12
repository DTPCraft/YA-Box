//! Ajustes: language and look, what happens when the window closes, opening at login, how the
//! disks mount on this system (and what it needs), and the engine.

use crate::app::{App, Msg};
use crate::i18n::{t, ts, Lang};
use crate::model::{Look, MountMethod};
use crate::theme::{self, Tip};
use eframe::egui::{self, Stroke, Vec2};
use serde_json::json;

const LICENSE_RCLONE: &str = include_str!("../engine/rclone/COPYING");
const LICENSE_LUCIDE: &str = include_str!("../assets/icons/LICENSE-lucide.txt");

impl App {
    pub fn settings_ui(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let pal = self.pal;
        // What the system really has (the login item may have been removed by hand).
        if ctx.input(|i| i.time) - self.settings_checked_at > 5.0 {
            self.settings_checked_at = ctx.input(|i| i.time);
            self.settings.start_at_login = crate::autostart::is_on();
        }
        let before = serde_json::to_string(&self.settings).unwrap_or_default();
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::unique("settings")).backdrop_color(egui::Color32::from_black_alpha(120)).frame(egui::Frame::NONE.fill(pal.card).corner_radius(14).stroke(Stroke::new(1.0, pal.line)).inner_margin(egui::Margin::same(20))).show(ctx, |ui| {
            ui.set_width(540.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(t("Ajustes", "Settings")).font(theme::semibold(17.0)).color(pal.ink));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    if theme::icon_button(ui, &pal, "x", 26.0, false, t("Cerrar", "Close")).clicked() {
                        close = true;
                    }
                });
            });
            ui.add_space(6.0);
            egui::ScrollArea::vertical().max_height(520.0).auto_shrink([false, true]).show(ui, |ui| {
                let lw = 150.0;
                theme::section(ui, &pal, "s-general", t("General", "General"), "", |ui| {
                    theme::form_row(ui, &pal, t("Idioma", "Language"), lw, |ui| {
                        let mut lang = self.settings.lang.unwrap_or_else(crate::i18n::current);
                        if theme::segmented(ui, &pal, &mut lang, &[(Lang::Es, "Español"), (Lang::En, "English")], 200.0) {
                            self.settings.lang = Some(lang);
                            crate::i18n::set(lang);
                        }
                    });
                    theme::form_row(ui, &pal, t("Apariencia", "Appearance"), lw, |ui| {
                        theme::segmented(ui, &pal, &mut self.settings.look, &[(Look::System, t("Sistema", "System")), (Look::Dark, t("Oscura", "Dark")), (Look::Light, t("Clara", "Light"))], 240.0);
                    });
                    theme::checkbox(ui, &mut self.settings.keep_mounted, t("Al cerrar la ventana, dejar los discos montados", "When the window closes, keep the disks mounted")).tip(t("El motor sigue funcionando en segundo plano para que los discos sigan disponibles", "The engine keeps running in the background so the disks stay available"));
                    let mut login = self.settings.start_at_login;
                    if theme::checkbox(ui, &mut login, t("Montar los discos al iniciar sesión", "Mount the disks at login")).tip(t("Monta los discos marcados «Montar al iniciar» cuando entras en tu cuenta", "Mounts the disks marked «Mount at start» when you log in")).changed() {
                        match crate::autostart::set(login) {
                            Ok(()) => self.settings.start_at_login = login,
                            Err(e) => self.toast(e, true),
                        }
                    }
                });
                theme::section(ui, &pal, "s-mount", t("Discos", "Disks"), t("Cómo se montan las nubes como discos en este sistema.", "How clouds mount as disks on this system."), |ui| {
                    if cfg!(target_os = "macos") {
                        theme::form_row(ui, &pal, t("Montar con", "Mount with"), lw, |ui| {
                            theme::segmented(ui, &pal, &mut self.settings.mount_method, &[(MountMethod::Auto, t("Automático", "Automatic")), (MountMethod::Nfs, "NFS"), (MountMethod::Fuse, "macFUSE")], 260.0);
                        });
                        ui.label(egui::RichText::new(t("NFS viene con el Mac: no hay que instalar nada. macFUSE (o FUSE-T) monta en /Volumes como cualquier disco, si lo tienes instalado.", "NFS comes with the Mac: nothing to install. macFUSE (or FUSE-T) mounts in /Volumes like any disk, if you have it installed.")).size(11.0).color(pal.muted));
                        let state = format!("macFUSE: {} · FUSE-T: {}", if self.caps.macfuse { t("instalado", "installed") } else { t("no", "no") }, if self.caps.fuset { t("instalado", "installed") } else { t("no", "no") });
                        ui.label(egui::RichText::new(state).size(11.0).color(pal.muted));
                    } else if cfg!(windows) {
                        let ok = self.caps.winfsp;
                        theme::status_dot(ui, if ok { pal.ok } else { pal.warn }, if ok { t("WinFsp instalado: las nubes se montan como unidades", "WinFsp installed: clouds mount as drives") } else { t("Falta WinFsp para montar unidades", "WinFsp is needed to mount drives") }, &pal);
                        if !ok && theme::tool_button(ui, &pal, "download", t("Descargar WinFsp", "Download WinFsp"), "").clicked() {
                            crate::mounts::open_url("https://winfsp.dev/rel/");
                        }
                    } else {
                        let ok = self.caps.fusermount;
                        theme::status_dot(ui, if ok { pal.ok } else { pal.warn }, if ok { t("FUSE listo", "FUSE ready") } else { t("Falta FUSE: sudo apt install fuse3", "FUSE is missing: sudo apt install fuse3") }, &pal);
                    }
                    ui.label(egui::RichText::new(ts(format!("Carpeta de los discos: {}", crate::paths::mount_root().display()), format!("Disks folder: {}", crate::paths::mount_root().display()))).size(11.0).color(pal.muted));
                });
                theme::section(ui, &pal, "s-engine", t("Motor", "Engine"), t("rclone, compilado desde su código fuente (engine/rclone).", "rclone, built from its source code (engine/rclone)."), |ui| {
                    let v = if self.engine_version.is_empty() { "—".into() } else { self.engine_version.clone() };
                    theme::form_row(ui, &pal, t("Versión", "Version"), lw, |ui| ui.label(egui::RichText::new(v).monospace().size(11.5)));
                    if let Some(rc) = &self.rc {
                        let prog = crate::engine::program_path(rc).display().to_string();
                        theme::form_row(ui, &pal, t("Programa", "Program"), lw, |ui| theme::path_label(ui, &pal, &prog));
                    }
                    let conf = crate::paths::engine_config().display().to_string();
                    theme::form_row(ui, &pal, t("Conexiones", "Connections"), lw, |ui| theme::path_label(ui, &pal, &conf));
                    ui.horizontal_wrapped(|ui| {
                        if theme::tool_button(ui, &pal, "file-text", t("Ver el registro", "Show the log"), "").clicked() {
                            crate::mounts::open_folder(&crate::paths::engine_log().display().to_string());
                        }
                        if theme::tool_button(ui, &pal, "download", t("Importar de rclone…", "Import from rclone…"), t("Trae las conexiones de un rclone.conf que ya tengas", "Brings the connections of an rclone.conf you already have")).clicked() {
                            self.import_rclone_conf();
                        }
                    });
                });
                // The licences of what YA! Box carries inside (rclone's MIT asks for its notice in
                // every copy, the program included).
                let key = egui::Id::unique(("section", "s-licences"));
                if ui.data(|d| d.get_temp::<bool>(key)).is_none() {
                    ui.data_mut(|d| d.insert_temp(key, false));
                }
                theme::section(ui, &pal, "s-licences", t("Licencias", "Licences"), t("El software libre que YA! Box lleva dentro.", "The free software YA! Box carries inside."), |ui| {
                    for (name, text) in [("rclone — MIT", LICENSE_RCLONE), ("Lucide — ISC", LICENSE_LUCIDE)] {
                        ui.label(egui::RichText::new(name).font(theme::semibold(12.0)).color(pal.ink));
                        egui::ScrollArea::vertical().id_salt(name).max_height(120.0).show(ui, |ui| {
                            ui.label(egui::RichText::new(text).monospace().size(10.0).color(pal.muted));
                        });
                        ui.add_space(4.0);
                    }
                });
                ui.add_space(4.0);
                ui.label(egui::RichText::new(format!("YA! Box {} · rclone (MIT) · iconos Lucide (ISC)", env!("CARGO_PKG_VERSION"))).size(10.5).color(pal.faint));
            });
        });
        if modal.should_close() || close {
            self.settings_open = false;
        }
        let after = serde_json::to_string(&self.settings).unwrap_or_default();
        if after != before {
            self.save();
        }
        let _ = Vec2::ZERO;
    }

    /// Brings the connections of an existing rclone.conf into YA! Box (those not already here).
    fn import_rclone_conf(&mut self) {
        let start = crate::paths::home().join(".config/rclone");
        let Some(path) = rfd::FileDialog::new().set_directory(start).add_filter("rclone.conf", &["conf"]).pick_file() else { return };
        let Ok(text) = std::fs::read_to_string(&path) else {
            self.toast(t("No se pudo leer el archivo.", "Couldn't read the file."), true);
            return;
        };
        let mut sections: Vec<(String, serde_json::Map<String, serde_json::Value>)> = vec![];
        for line in text.lines() {
            let l = line.trim();
            if l.starts_with('[') && l.ends_with(']') {
                sections.push((l[1..l.len() - 1].to_string(), serde_json::Map::new()));
            } else if let Some((k, v)) = l.split_once('=') {
                if let Some((_, m)) = sections.last_mut() {
                    m.insert(k.trim().to_string(), json!(v.trim()));
                }
            }
        }
        let existing: Vec<String> = self.settings.drives.iter().map(|d| d.remote.clone()).collect();
        let todo: Vec<(String, serde_json::Map<String, serde_json::Value>)> = sections.into_iter().filter(|(n, m)| !existing.contains(n) && m.contains_key("type")).collect();
        if todo.is_empty() {
            self.toast(t("No hay conexiones nuevas en ese archivo.", "No new connections in that file."), false);
            return;
        }
        self.work(move |rc, tx| {
            let mut ok = 0;
            for (name, mut m) in todo {
                let kind = m.remove("type").and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
                if rc.call("config/create", json!({ "name": name, "type": kind, "parameters": m, "opt": { "nonInteractive": true, "noObscure": true } })).is_ok() {
                    ok += 1;
                }
            }
            tx.send(Msg::OpDone { refresh: false, result: Ok(ts(format!("{ok} conexiones importadas"), format!("{ok} connections imported"))) });
        });
        // The new disks appear when the engine's list is read again.
        let tx = self.tx.clone();
        let rc = self.rc.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(2));
            if let Some(rc) = rc {
                let r = rc.call("config/dump", json!({})).map(|v| v.as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), v.get("type").and_then(|t| t.as_str()).unwrap_or("").to_string())).collect::<Vec<_>>()).unwrap_or_default());
                tx.send(Msg::Remotes(r));
            }
        });
    }
}
