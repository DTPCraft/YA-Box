//! Ajustes: language and look, YA! Box's identity at each service (its own keys, so the sign-in
//! pages say «YA! Box»), and the engine. How disks mount is in the Discos menu and its options
//! card; nothing is set in two places.

use crate::app::{App, Msg};
use crate::i18n::{t, tf, Lang};
use crate::model::Look;
use crate::theme::{self, Tip};
use eframe::egui::{self, Stroke};
use serde_json::json;

impl App {
    pub fn settings_ui(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let pal = self.pal;
        let before = serde_json::to_string(&self.settings).unwrap_or_default();
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::unique("settings")).backdrop_color(egui::Color32::from_black_alpha(120)).frame(egui::Frame::NONE.fill(pal.card).corner_radius(14).stroke(Stroke::new(1.0, pal.line)).inner_margin(egui::Margin::same(20))).show(ctx, |ui| {
            ui.set_width(600.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(t("Ajustes", "Settings")).font(theme::semibold(17.0)).color(pal.ink));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    if theme::icon_button(ui, &pal, "x", 26.0, false, t("Cerrar", "Close")).clicked() {
                        close = true;
                    }
                });
            });
            ui.add_space(6.0);
            egui::ScrollArea::vertical().max_height(560.0).auto_shrink([false, true]).show(ui, |ui| {
                let lw = 150.0;
                theme::section(ui, &pal, "s-general", t("General", "General"), "", |ui| {
                    // As YA! Font chooses it: every language by its own name, in one list.
                    theme::form_row(ui, &pal, t("Idioma", "Language"), lw, |ui| {
                        let mut lang = self.settings.lang.unwrap_or_else(crate::i18n::current);
                        let before = lang;
                        theme::combo("language").selected_text(lang.name()).width(240.0).height(320.0).show_ui(ui, |ui| {
                            for (i, l) in crate::i18n::LANGS.iter().enumerate() {
                                ui.selectable_value(&mut lang, Lang(i), l.name);
                            }
                        });
                        if lang != before {
                            self.settings.lang = Some(lang);
                            crate::i18n::set(lang);
                        }
                    });
                    ui.label(egui::RichText::new(t("El idioma de los menús, los mensajes y los avisos de YA! Box.", "The language of YA! Box's menus, messages and notices.")).size(11.0).color(pal.muted));
                    theme::form_row(ui, &pal, t("Apariencia", "Appearance"), lw, |ui| {
                        theme::segmented(ui, &pal, &mut self.settings.look, &[(Look::System, t("Sistema", "System")), (Look::Dark, t("Oscura", "Dark")), (Look::Light, t("Clara", "Light"))], 240.0);
                    });
                });
                self.identity_section(ui);
                theme::section(ui, &pal, "s-engine", t("Motor", "Engine"), t("El motor de YA! Box, que trabaja en segundo plano.", "YA! Box's engine, which works in the background."), |ui| {
                    let v = if self.engine_version.is_empty() { "—".into() } else { self.engine_version.split('-').next().unwrap_or("").trim_start_matches('v').to_string() };
                    theme::form_row(ui, &pal, t("Versión", "Version"), lw, |ui| ui.label(egui::RichText::new(format!("YA! Box {} · {}", crate::brand::version_label(), v)).size(11.5)));
                    let conf = crate::paths::engine_config().display().to_string();
                    theme::form_row(ui, &pal, t("Conexiones", "Connections"), lw, |ui| theme::path_label(ui, &pal, &conf));
                    let cache = crate::paths::cache_dir().display().to_string();
                    theme::form_row(ui, &pal, t("Caché", "Cache"), lw, |ui| theme::path_label(ui, &pal, &cache));
                });
            });
        });
        if modal.should_close() || close {
            self.settings_open = false;
        }
        let after = serde_json::to_string(&self.settings).unwrap_or_default();
        if after != before {
            self.save();
        }
    }

    /// YA! Box's own keys at each service that signs in in the browser: where to register YA!
    /// Box, the address to give, and the two fields for the keys.
    fn identity_section(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        theme::section(
            ui,
            &pal,
            "s-identity",
            t("Identidad de YA! Box ante los servicios", "YA! Box's identity at the services"),
            t(
                "Con sus propias claves, la página de inicio de sesión de cada servicio dice «YA! Box». Se consiguen gratis registrando YA! Box una vez en la consola de cada servicio (Ayuda ▸ Cómo presentar YA! Box ante cada servicio).",
                "With its own keys, each service's sign-in page says «YA! Box». They're free: register YA! Box once at each service's console (Help ▸ How to introduce YA! Box to each service).",
            ),
            |ui| {
                ui.label(egui::RichText::new(t("Regístrala como «YA! Box» con la dirección de vuelta indicada y pega aquí el ID y el secreto de cliente.", "Register it as «YA! Box» with the return address shown and paste its client ID and secret here.")).size(11.0).color(pal.muted));
                ui.add_space(4.0);
                let mut shown_google = false;
                for s in crate::identity::SERVICES {
                    let google = s.backend.starts_with("google") || s.backend == "drive";
                    if google && shown_google {
                        continue;
                    }
                    let key = if google { "drive".to_string() } else { s.backend.to_string() };
                    let name = if google { "Google (Drive, Fotos, Cloud Storage)" } else { s.name };
                    shown_google |= google;
                    let built_in = crate::identity::keys_for(&crate::model::Settings::default(), s.backend).is_some();
                    let mut k = self.settings.identity.get(&key).cloned().unwrap_or_default();
                    let before = k.clone();
                    theme::section_frame(&pal).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(name).font(theme::semibold(12.5)).color(pal.ink));
                            let state = if !k.client_id.trim().is_empty() {
                                (t("con clave propia", "with its own key"), pal.ok)
                            } else if built_in {
                                (t("clave incluida al compilar", "key built in"), pal.ok)
                            } else {
                                (t("sin clave propia", "without its own key"), pal.warn)
                            };
                            ui.label(egui::RichText::new(state.0).size(11.0).color(state.1));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button(t("Abrir consola", "Open console")).on_hover_text(s.console).clicked() {
                                    crate::mounts::open_url(s.console);
                                }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(t("Dirección de vuelta:", "Return address:")).size(11.0).color(pal.muted));
                            ui.label(egui::RichText::new(s.redirect).monospace().size(11.0).color(pal.ink));
                            if ui.small_button(t("Copiar", "Copy")).clicked() {
                                ui.ctx().copy_text(s.redirect.to_string());
                            }
                        });
                        theme::form_row(ui, &pal, t("ID de cliente", "Client ID"), 110.0, |ui| {
                            theme::text_field(ui, &mut k.client_id, "", ui.available_width(), false);
                        });
                        theme::form_row(ui, &pal, t("Secreto", "Secret"), 110.0, |ui| {
                            theme::text_field(ui, &mut k.client_secret, "", ui.available_width(), true).tip(t("Algunos servicios no lo piden (déjalo vacío)", "Some services don't ask for it (leave it empty)"));
                        });
                    });
                    ui.add_space(3.0);
                    if k != before {
                        if k.client_id.trim().is_empty() && k.client_secret.trim().is_empty() {
                            self.settings.identity.remove(&key);
                        } else {
                            self.settings.identity.insert(key, k);
                        }
                    }
                }
                ui.label(egui::RichText::new(t("Los discos ya conectados siguen con la clave con la que se conectaron: usa Discos ▸ Volver a iniciar sesión para pasarlos a la nueva.", "Disks already connected keep the key they were connected with: use Disks ▸ Sign in again to move them to the new one.")).size(11.0).color(pal.muted));
            },
        );
    }

    /// Brings the connections of an existing engine settings file (rclone.conf) into YA! Box
    /// (those not already here).
    pub fn import_rclone_conf(&mut self) {
        let start = crate::paths::home().join(".config/rclone");
        let Some(path) = crate::pick::conf_file(start) else { return };
        self.import_conf_file(&path);
    }

    pub fn import_conf_file(&mut self, path: &std::path::Path) {
        let Ok(text) = std::fs::read_to_string(path) else {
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
            tx.send(Msg::OpDone { refresh: false, result: Ok(tf("{} conexiones importadas", "{} connections imported", &[&ok])) });
            // The new disks appear when the engine's list is read again.
            let r = rc.call("config/dump", json!({})).map(|v| v.as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), v.get("type").and_then(|t| t.as_str()).unwrap_or("").to_string())).collect::<Vec<_>>()).unwrap_or_default());
            tx.send(Msg::Remotes(r));
        });
    }
}
