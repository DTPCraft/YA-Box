//! The disks: the list on the options card, the disks' cards in the middle (or the welcome with
//! every service to connect, when there is none yet) and the selected disk's inspector (space,
//! how it mounts, its index, its connection).

use crate::app::{App, Confirm, ConfirmAction, Mode};
use crate::i18n::{t, ts};
use crate::model::{CacheMode, DriveCfg};
use crate::providers::{Group, ALL};
use crate::theme::{self, Tip};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};

pub fn drive_color(d: &DriveCfg) -> Color32 {
    let (c, _) = crate::providers::look(&d.provider, &d.backend);
    Color32::from_rgb(c[0], c[1], c[2])
}

impl App {
    /// A disk's state in a few words.
    pub fn state_text(&self, remote: &str) -> (String, Color32) {
        let pal = self.pal;
        let rt = self.rt(remote);
        if rt.missing {
            return (t("Conexión no encontrada", "Connection not found").into(), pal.danger);
        }
        if let Some(b) = rt.busy {
            return (b, pal.warn);
        }
        if let Some(mp) = rt.mounted {
            return (ts(format!("Montado en {mp}"), format!("Mounted on {mp}")), pal.ok);
        }
        if rt.error.is_some() {
            return (t("No se pudo montar", "Couldn't mount").into(), pal.danger);
        }
        (t("Sin montar", "Not mounted").into(), pal.faint)
    }

    fn space_text(&self, remote: &str) -> Option<(String, f32)> {
        let a = self.rt(remote).about?;
        if a.used < 0 {
            return None;
        }
        if a.total > 0 {
            let frac = a.used as f32 / a.total as f32;
            Some((ts(format!("{} de {}", crate::fmtx::size(a.used), crate::fmtx::size(a.total)), format!("{} of {}", crate::fmtx::size(a.used), crate::fmtx::size(a.total))), frac))
        } else {
            Some((ts(format!("{} usados", crate::fmtx::size(a.used)), format!("{} used", crate::fmtx::size(a.used))), 0.0))
        }
    }

    /// The options card in Discos and Explorar: every disk, grouped, with its state.
    pub fn drives_list(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let drives = self.settings.drives.clone();
        if drives.is_empty() {
            ui.add_space(4.0);
            ui.label(egui::RichText::new(t("Aún no hay discos. Añade tu primera nube: Google Drive, OneDrive, Box, Dropbox…", "No disks yet. Add your first cloud: Google Drive, OneDrive, Box, Dropbox…")).size(12.0).color(pal.muted));
            ui.add_space(8.0);
            if theme::primary_button(ui, &pal, t("Añadir nube", "Add cloud"), true).clicked() {
                self.open_wizard(None);
            }
        }
        let clouds: Vec<&DriveCfg> = drives.iter().filter(|d| d.backend != "alias").collect();
        let local: Vec<&DriveCfg> = drives.iter().filter(|d| d.backend == "alias").collect();
        for (title, list) in [(t("Nubes y servidores", "Clouds and servers"), clouds), (t("Carpetas de este equipo", "This computer's folders"), local)] {
            if list.is_empty() {
                continue;
            }
            theme::section_title(ui, &pal, title);
            for d in list {
                let on = self.selected.as_deref() == Some(&d.remote);
                let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::click());
                if on {
                    ui.painter().rect_filled(r, CornerRadius::same(8), pal.sel);
                } else if resp.hovered() {
                    ui.painter().rect_filled(r, CornerRadius::same(8), pal.hover);
                }
                let (c, icon) = crate::providers::look(&d.provider, &d.backend);
                let tile = Rect::from_min_size(Pos2::new(r.left() + 6.0, r.center().y - 15.0), Vec2::splat(30.0));
                theme::provider_tile(ui.painter(), ui.ctx(), tile, Color32::from_rgb(c[0], c[1], c[2]), icon);
                ui.painter().text(Pos2::new(tile.right() + 10.0, r.top() + 15.0), Align2::LEFT_CENTER, &d.label, FontId::proportional(13.0), pal.ink);
                let (state, col) = self.state_text(&d.remote);
                let short = if self.is_mounted(&d.remote) { t("Montado", "Mounted").to_string() } else { state.clone() };
                ui.painter().circle_filled(Pos2::new(tile.right() + 13.0, r.top() + 32.0), 3.2, col);
                ui.painter().text(Pos2::new(tile.right() + 21.0, r.top() + 32.0), Align2::LEFT_CENTER, short, FontId::proportional(11.0), pal.muted);
                if let Some((_, frac)) = self.space_text(&d.remote) {
                    let br = Rect::from_min_size(Pos2::new(r.right() - 58.0, r.top() + 29.5), Vec2::new(48.0, 5.0));
                    ui.painter().rect_filled(br, CornerRadius::same(3), if pal.dark { Color32::from_white_alpha(24) } else { Color32::from_black_alpha(20) });
                    if frac > 0.0 {
                        ui.painter().rect_filled(Rect::from_min_size(br.min, Vec2::new((br.width() * frac).max(5.0), br.height())), CornerRadius::same(3), drive_color(d));
                    }
                }
                let double = resp.double_clicked();
                if resp.tip(&state).clicked() {
                    let remote = d.remote.clone();
                    self.select_drive(&remote);
                }
                if double {
                    let remote = d.remote.clone();
                    self.select_drive(&remote);
                    self.set_mode(Mode::Browse);
                }
            }
            ui.add_space(6.0);
        }
        if !drives.is_empty() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if theme::tool_button(ui, &pal, "plus", t("Añadir nube", "Add cloud"), "").clicked() {
                    self.open_wizard(None);
                }
                if theme::tool_button(ui, &pal, "monitor", t("Carpeta local", "Local folder"), t("Añade una carpeta de este equipo para buscar duplicados, renombrar, indexar o sincronizar", "Add a folder of this computer to find duplicates, rename, index or sync")).clicked() {
                    self.open_wizard(Some("local"));
                }
            });
        }
    }

    /// The middle in Discos: the disks' cards, or the welcome.
    pub fn drives_view(&mut self, ui: &mut egui::Ui) {
        if self.settings.drives.is_empty() {
            self.welcome(ui);
            return;
        }
        let pal = self.pal;
        let drives = self.settings.drives.clone();
        egui::ScrollArea::vertical().id_salt("drives-cards").auto_shrink([false, false]).show(ui, |ui| {
            let w = ui.available_width();
            let cols = ((w + 12.0) / 312.0).floor().max(1.0) as usize;
            let card_w = (w - 12.0 * (cols as f32 - 1.0)) / cols as f32;
            let card_h = 168.0;
            let mut items: Vec<Option<&DriveCfg>> = drives.iter().map(Some).collect();
            items.push(None);
            for row in items.chunks(cols) {
                let (rr, _) = ui.allocate_exact_size(Vec2::new(w, card_h), Sense::hover());
                for (i, it) in row.iter().enumerate() {
                    let r = Rect::from_min_size(Pos2::new(rr.left() + i as f32 * (card_w + 12.0), rr.top()), Vec2::new(card_w, card_h));
                    match it {
                        Some(d) => self.drive_card(ui, r, d),
                        None => {
                            let resp = ui.interact(r, ui.scope_id().with("add-card"), Sense::click());
                            let edge = if resp.hovered() { pal.accent } else { pal.faint };
                            ui.painter().rect_stroke(r.shrink(1.0), CornerRadius::same(12), Stroke::new(1.2, edge), egui::StrokeKind::Inside);
                            crate::icons::paint(ui, "plus", Rect::from_center_size(r.center() - Vec2::new(0.0, 12.0), Vec2::splat(22.0)), if resp.hovered() { pal.accent } else { pal.muted });
                            ui.painter().text(r.center() + Vec2::new(0.0, 16.0), Align2::CENTER_CENTER, t("Añadir nube o servidor", "Add a cloud or server"), FontId::proportional(13.0), if resp.hovered() { pal.accent } else { pal.muted });
                            if resp.clicked() {
                                self.open_wizard(None);
                            }
                        }
                    }
                }
                ui.add_space(12.0);
            }
        });
    }

    fn drive_card(&mut self, ui: &mut egui::Ui, r: Rect, d: &DriveCfg) {
        let pal = self.pal;
        let on = self.selected.as_deref() == Some(&d.remote);
        let bg = ui.interact(r, ui.scope_id().with(("card", &d.remote)), Sense::click());
        theme::paint_card(ui, r, &pal);
        if on {
            ui.painter().rect_stroke(r, CornerRadius::same(12), Stroke::new(2.0, pal.accent), egui::StrokeKind::Inside);
        }
        if bg.clicked() {
            self.select_drive(&d.remote);
        }
        if bg.double_clicked() {
            self.select_drive(&d.remote);
            self.set_mode(Mode::Browse);
        }
        let (c, icon) = crate::providers::look(&d.provider, &d.backend);
        let tile = Rect::from_min_size(r.min + Vec2::new(16.0, 16.0), Vec2::splat(44.0));
        theme::provider_tile(ui.painter(), ui.ctx(), tile, Color32::from_rgb(c[0], c[1], c[2]), icon);
        ui.painter().text(Pos2::new(tile.right() + 12.0, tile.top() + 12.0), Align2::LEFT_CENTER, &d.label, theme::semibold(15.0), pal.ink);
        ui.painter().text(Pos2::new(tile.right() + 12.0, tile.top() + 32.0), Align2::LEFT_CENTER, crate::providers::backend_name(&d.backend), FontId::proportional(12.0), pal.muted);
        let (state, col) = self.state_text(&d.remote);
        let sy = tile.bottom() + 18.0;
        ui.painter().circle_filled(Pos2::new(r.left() + 20.0, sy), 3.5, col);
        let galley = ui.painter().layout(state, FontId::proportional(12.0), pal.muted, r.width() - 46.0);
        ui.painter().galley(Pos2::new(r.left() + 30.0, sy - 8.0), galley, pal.muted);
        if let Some((text, frac)) = self.space_text(&d.remote) {
            let br = Rect::from_min_size(Pos2::new(r.left() + 16.0, sy + 20.0), Vec2::new(r.width() - 32.0, 6.0));
            ui.painter().rect_filled(br, CornerRadius::same(3), if pal.dark { Color32::from_white_alpha(24) } else { Color32::from_black_alpha(20) });
            if frac > 0.0 {
                ui.painter().rect_filled(Rect::from_min_size(br.min, Vec2::new((br.width() * frac.min(1.0)).max(6.0), br.height())), CornerRadius::same(3), drive_color(d));
            }
            ui.painter().text(Pos2::new(br.left(), br.bottom() + 10.0), Align2::LEFT_CENTER, text, FontId::proportional(11.0), pal.muted);
        }
        // The buttons along the bottom.
        let rt = self.rt(&d.remote);
        let by = r.bottom() - 40.0;
        let mut ui2 = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(Pos2::new(r.left() + 14.0, by), Pos2::new(r.right() - 14.0, r.bottom() - 10.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        if rt.busy.is_some() {
            ui2.add(egui::Spinner::new().size(16.0));
        } else if rt.mounted.is_some() {
            if theme::tool_button(&mut ui2, &pal, "folder-open", t("Abrir", "Open"), t("Abre el disco en el Finder o el Explorador", "Opens the disk in Finder or Explorer")).clicked() {
                self.open_mounted(&d.remote, "");
            }
            if theme::tool_button(&mut ui2, &pal, "eject", t("Expulsar", "Eject"), t("Desmonta el disco (los cambios pendientes se suben antes)", "Unmounts the disk (pending changes are uploaded first)")).clicked() {
                self.unmount(&d.remote);
            }
        } else if !rt.missing {
            if theme::primary_button(&mut ui2, &pal, t("Montar", "Mount"), self.rc.is_some()).tip(t("Lo monta como un disco de este equipo", "Mounts it as a disk of this computer")).clicked() {
                self.mount(&d.remote);
            }
        }
        if theme::tool_button(&mut ui2, &pal, "folder", t("Explorar", "Browse"), "").clicked() {
            self.select_drive(&d.remote);
            self.set_mode(Mode::Browse);
        }
    }

    /// No disk yet: what YA! Box does and every service to connect, CloudMounter's first.
    fn welcome(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        egui::ScrollArea::vertical().id_salt("welcome").auto_shrink([false, false]).show(ui, |ui| {
            let w = ui.available_width();
            ui.add_space(18.0);
            let (hr, _) = ui.allocate_exact_size(Vec2::new(w, 76.0), Sense::hover());
            if let Some(tex) = crate::icons::app_icon(ui.ctx(), 144) {
                ui.painter().image(tex.id(), Rect::from_center_size(Pos2::new(hr.center().x, hr.center().y), Vec2::splat(76.0)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
            ui.add_space(10.0);
            let (tr, _) = ui.allocate_exact_size(Vec2::new(w, 54.0), Sense::hover());
            ui.painter().text(Pos2::new(tr.center().x, tr.top() + 12.0), Align2::CENTER_CENTER, t("Tus nubes, como discos de este equipo", "Your clouds, as disks of this computer"), theme::semibold(21.0), pal.ink);
            ui.painter().text(
                Pos2::new(tr.center().x, tr.top() + 40.0),
                Align2::CENTER_CENTER,
                t("Monta Google Drive, OneDrive, Box y más; busca duplicados, renombra en masa, sincroniza e indexa todo.", "Mount Google Drive, OneDrive, Box and more; find duplicates, rename in bulk, sync and index everything."),
                FontId::proportional(13.0),
                pal.muted,
            );
            ui.add_space(14.0);
            for (group, title) in [(Group::Cloud, t("Nubes", "Clouds")), (Group::Server, t("Servidores y almacenamiento", "Servers and storage")), (Group::More, t("Más con YA! Box", "More with YA! Box"))] {
                let list: Vec<&crate::providers::Provider> = ALL.iter().filter(|p| p.group == group).collect();
                let inner_w = (w - 40.0).min(980.0);
                let x0 = (w - inner_w) / 2.0;
                let (r, _) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::hover());
                ui.painter().text(Pos2::new(r.left() + x0, r.center().y), Align2::LEFT_CENTER, title, theme::semibold(12.0), pal.muted);
                let cols = ((inner_w + 10.0) / 158.0).floor().max(2.0) as usize;
                let tw = (inner_w - 10.0 * (cols as f32 - 1.0)) / cols as f32;
                for row in list.chunks(cols) {
                    let (rr, _) = ui.allocate_exact_size(Vec2::new(w, 92.0), Sense::hover());
                    for (i, p) in row.iter().enumerate() {
                        let cr = Rect::from_min_size(Pos2::new(rr.left() + x0 + i as f32 * (tw + 10.0), rr.top()), Vec2::new(tw, 84.0));
                        let resp = ui.interact(cr, ui.scope_id().with(("svc", p.id)), Sense::click());
                        theme::paint_card(ui, cr, &pal);
                        if resp.hovered() {
                            ui.painter().rect_stroke(cr, CornerRadius::same(12), Stroke::new(1.5, pal.accent), egui::StrokeKind::Inside);
                        }
                        let tile = Rect::from_center_size(Pos2::new(cr.center().x, cr.top() + 30.0), Vec2::splat(34.0));
                        theme::provider_tile(ui.painter(), ui.ctx(), tile, Color32::from_rgb(p.color[0], p.color[1], p.color[2]), p.icon);
                        ui.painter().text(Pos2::new(cr.center().x, cr.bottom() - 16.0), Align2::CENTER_CENTER, p.name, FontId::proportional(12.5), pal.ink);
                        if resp.tip(crate::i18n::t(p.es, p.en)).clicked() {
                            self.open_wizard(Some(p.id));
                        }
                    }
                }
                ui.add_space(8.0);
            }
            ui.add_space(4.0);
            ui.vertical_centered(|ui| {
                if theme::tool_button(ui, &pal, "list", t("Todos los servicios del motor (más de 70)…", "Every service the engine knows (70+)…"), "").clicked() {
                    self.open_wizard(Some("*"));
                }
            });
            ui.add_space(20.0);
        });
    }

    /// The selected disk's inspector.
    pub fn drive_inspector(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let Some(mut d) = self.selected.clone().and_then(|r| self.drive(&r).cloned()) else {
            self.about_card(ui);
            self.engine_card(ui);
            return;
        };
        let remote = d.remote.clone();
        let before = d.clone();
        let rt = self.rt(&remote);
        // Its name and kind.
        let (hr, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), Sense::hover());
        let (c, icon) = crate::providers::look(&d.provider, &d.backend);
        let tile = Rect::from_min_size(hr.min + Vec2::new(0.0, 4.0), Vec2::splat(40.0));
        theme::provider_tile(ui.painter(), ui.ctx(), tile, Color32::from_rgb(c[0], c[1], c[2]), icon);
        ui.painter().text(Pos2::new(tile.right() + 10.0, tile.top() + 11.0), Align2::LEFT_CENTER, &d.label, theme::semibold(15.0), pal.ink);
        ui.painter().text(Pos2::new(tile.right() + 10.0, tile.top() + 30.0), Align2::LEFT_CENTER, crate::providers::backend_name(&d.backend), FontId::proportional(12.0), pal.muted);
        ui.add_space(4.0);
        let (state, col) = self.state_text(&remote);
        theme::status_dot(ui, col, &state, &pal);
        if let Some(e) = &rt.error {
            ui.label(egui::RichText::new(e).size(11.0).color(pal.danger));
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if rt.mounted.is_some() {
                if theme::tool_button(ui, &pal, "folder-open", t("Abrir", "Open"), "").clicked() {
                    self.open_mounted(&remote, "");
                }
                if theme::tool_button(ui, &pal, "eject", t("Expulsar", "Eject"), "").clicked() {
                    self.unmount(&remote);
                }
            } else if rt.busy.is_none() && !rt.missing && theme::primary_button(ui, &pal, t("Montar", "Mount"), self.rc.is_some()).clicked() {
                self.mount(&remote);
            }
        });
        // Space.
        theme::section(ui, &pal, "space", t("Espacio", "Space"), t("Lo que usa este disco en la nube y lo que queda libre.", "What this disk uses in the cloud and what is left."), |ui| {
            match rt.about {
                Some(a) if a.used >= 0 => {
                    let frac = if a.total > 0 { a.used as f32 / a.total as f32 } else { 0.0 };
                    theme::bar(ui, &pal, ui.available_width(), frac, Color32::from_rgb(c[0], c[1], c[2]));
                    let line = |ui: &mut egui::Ui, k: &str, v: i64| {
                        theme::form_row(ui, &pal, k, 90.0, |ui| ui.label(egui::RichText::new(crate::fmtx::size(v)).size(12.5).color(pal.ink)));
                    };
                    line(ui, t("Usado", "Used"), a.used);
                    if a.free >= 0 {
                        line(ui, t("Libre", "Free"), a.free);
                    }
                    if a.total > 0 {
                        line(ui, t("Total", "Total"), a.total);
                    }
                }
                _ => {
                    ui.label(egui::RichText::new(t("Este servicio no informa de su espacio.", "This service doesn't report its space.")).size(11.5).color(pal.muted));
                }
            }
        });
        // How it mounts.
        let mounted = rt.mounted.is_some();
        theme::section(ui, &pal, "mount", t("Montaje", "Mount"), t("Cómo aparece este disco en el sistema. Los cambios se aplican la próxima vez que se monte.", "How this disk appears in the system. Changes apply the next time it mounts."), |ui| {
            theme::form_row(ui, &pal, t("Nombre", "Name"), 90.0, |ui| {
                theme::text_field(ui, &mut d.label, "", ui.available_width(), false);
            });
            if cfg!(windows) {
                theme::form_row(ui, &pal, t("Unidad", "Drive"), 90.0, |ui| {
                    let shown = if d.mount_point.is_empty() { t("Automática", "Automatic").to_string() } else { d.mount_point.clone() };
                    theme::combo("letter").selected_text(shown).width(ui.available_width()).show_ui(ui, |ui| {
                        ui.selectable_value(&mut d.mount_point, String::new(), t("Automática", "Automatic"));
                        for l in crate::mounts::free_letters() {
                            ui.selectable_value(&mut d.mount_point, l.clone(), l);
                        }
                    });
                });
                theme::checkbox(ui, &mut d.network, t("Como unidad de red", "As a network drive")).tip(t("Windows lo muestra como unidad de red en lugar de disco local", "Windows shows it as a network drive instead of a local disk"));
            } else {
                theme::form_row(ui, &pal, t("Carpeta", "Folder"), 90.0, |ui| {
                    let hint = crate::paths::mount_root().join(crate::mounts::safe_name(&d.label)).display().to_string();
                    theme::text_field(ui, &mut d.mount_point, &hint, ui.available_width(), false).tip(t("Vacío: automática", "Empty: automatic"));
                });
            }
            theme::form_row_tip(ui, &pal, t("Caché", "Cache"), 90.0, d.cache.help(), |ui| {
                theme::combo("cache").selected_text(d.cache.label()).width(ui.available_width() - 4.0).show_ui(ui, |ui| {
                    for m in CacheMode::ALL {
                        ui.selectable_value(&mut d.cache, m, m.label()).on_hover_text(m.help());
                    }
                });
            });
            theme::form_row_tip(ui, &pal, t("Hasta", "Up to"), 90.0, t("Lo más que puede ocupar la caché de este disco en este equipo", "The most this disk's cache may take on this computer"), |ui| {
                ui.add(egui::DragValue::new(&mut d.cache_gb).range(1..=2000).suffix(" GB"));
            });
            theme::checkbox(ui, &mut d.auto_mount, t("Montar al iniciar", "Mount at start")).tip(t("Se monta al abrir YA! Box (y al iniciar sesión, si está activado en Ajustes)", "Mounts when YA! Box opens (and at login, if turned on in Settings)"));
            theme::checkbox(ui, &mut d.read_only, t("Solo lectura", "Read only"));
            ui.label(egui::RichText::new(ts(format!("Método: {}", self.caps.method_label(self.settings.mount_method)), format!("Method: {}", self.caps.method_label(self.settings.mount_method)))).size(11.0).color(pal.muted));
            if mounted && d != before {
                ui.label(egui::RichText::new(t("Expulsa y vuelve a montar para aplicar los cambios.", "Eject and mount again to apply the changes.")).size(11.0).color(pal.warn));
            }
        });
        // Its index.
        let busy = self.index_ui.busy.get(&remote).cloned();
        let ix = self.indexes.get(&remote).map(|i| (i.files, i.bytes, i.indexed_at, i.texts.len()));
        theme::section(ui, &pal, "dindex", t("Índice", "Index"), t("La lista de todo lo que hay en el disco, guardada en este equipo para buscar al instante y encontrar duplicados.", "The list of everything on the disk, kept on this computer to search instantly and find duplicates."), |ui| {
            match ix {
                Some((files, bytes, at, texts)) => {
                    ui.label(egui::RichText::new(ts(format!("{} archivos · {}", crate::fmtx::count(files), crate::fmtx::size(bytes)), format!("{} files · {}", crate::fmtx::count(files), crate::fmtx::size(bytes)))).size(12.0).color(pal.ink));
                    let mut line = ts(format!("Actualizado {}", crate::fmtx::ago(at)), format!("Updated {}", crate::fmtx::ago(at)));
                    if texts > 0 {
                        line += &ts(format!(" · {texts} documentos con texto"), format!(" · {texts} documents with text"));
                    }
                    ui.label(egui::RichText::new(line).size(11.0).color(pal.muted));
                }
                None => {
                    ui.label(egui::RichText::new(t("Sin indexar todavía.", "Not indexed yet.")).size(11.5).color(pal.muted));
                }
            }
            theme::checkbox(ui, &mut d.indexed, t("Incluir en búsquedas y duplicados", "Include in searches and duplicates"));
            ui.horizontal(|ui| match &busy {
                Some(b) => {
                    ui.add(egui::Spinner::new().size(14.0));
                    ui.label(egui::RichText::new(b).size(11.5).color(pal.muted));
                }
                None => {
                    if theme::tool_button(ui, &pal, "refresh-cw", t("Indexar ahora", "Index now"), "").clicked() {
                        self.start_index(&remote);
                    }
                }
            });
        });
        // The connection.
        theme::section(ui, &pal, "conn", t("Conexión", "Connection"), t("Cómo se conecta YA! Box con este servicio.", "How YA! Box connects to this service."), |ui| {
            theme::form_row(ui, &pal, t("Motor", "Engine"), 90.0, |ui| ui.label(egui::RichText::new(format!("{}:", d.remote)).monospace().size(11.5).color(pal.muted)));
            theme::form_row(ui, &pal, t("Carpeta raíz", "Root folder"), 90.0, |ui| {
                theme::text_field(ui, &mut d.root, t("(toda la nube)", "(the whole cloud)"), ui.available_width(), false).tip(t("Monta solo esta carpeta de la nube", "Mounts only this folder of the cloud"));
            });
            ui.horizontal_wrapped(|ui| {
                let browser = crate::providers::by_id(&d.provider).map(|p| p.browser).unwrap_or(false);
                if browser && theme::tool_button(ui, &pal, "refresh-cw", t("Volver a iniciar sesión", "Sign in again"), t("Pide un acceso nuevo en el navegador (si el servicio dejó de responder)", "Asks for new access in the browser (if the service stopped answering)")).clicked() {
                    self.reconnect(&remote);
                }
                if theme::tool_button(ui, &pal, "trash-2", t("Quitar", "Remove"), t("Quita este disco de YA! Box (no borra nada en la nube)", "Removes this disk from YA! Box (deletes nothing in the cloud)")).clicked() {
                    self.confirm = Some(Confirm {
                        title: ts(format!("¿Quitar {}?", d.label), format!("Remove {}?", d.label)),
                        body: t("Se expulsa si está montado y YA! Box olvida la conexión y su índice. Tus archivos en la nube no se tocan.", "It is ejected if mounted, and YA! Box forgets the connection and its index. Your files in the cloud aren't touched.").into(),
                        button: t("Quitar", "Remove").into(),
                        danger: true,
                        action: ConfirmAction::RemoveDrive(remote.clone()),
                    });
                }
            });
        });
        if d != before {
            if let Some(slot) = self.settings.drive_mut(&remote) {
                *slot = d;
            }
            self.save();
        }
        ui.add_space(6.0);
        self.engine_card(ui);
    }

    /// With no disk chosen: what YA! Box does, one line per mode (each one opens it).
    fn about_card(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        ui.label(egui::RichText::new("YA! Box").font(theme::semibold(15.0)).color(pal.ink));
        ui.label(egui::RichText::new(t("Tus nubes como discos de verdad, y las herramientas para ordenarlas.", "Your clouds as real disks, and the tools to tidy them.")).size(11.5).color(pal.muted));
        ui.add_space(6.0);
        for m in Mode::ALL {
            let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(r, CornerRadius::same(8), pal.hover);
            }
            let ir = Rect::from_center_size(Pos2::new(r.left() + 18.0, r.center().y), Vec2::splat(26.0));
            ui.painter().rect_filled(ir, CornerRadius::same(7), theme::mix(pal.card, pal.accent, 0.18));
            crate::icons::paint(ui, m.icon(), ir.shrink(6.0), pal.accent);
            ui.painter().text(Pos2::new(r.left() + 40.0, r.top() + 14.0), Align2::LEFT_CENTER, m.label(), theme::semibold(12.5), pal.ink);
            let g = ui.painter().layout(m.help().to_string(), FontId::proportional(10.5), pal.muted, r.width() - 46.0);
            let g = if g.rows.len() > 1 { ui.painter().layout_no_wrap(format!("{}…", m.help().chars().take(((r.width() - 46.0) / 5.4) as usize).collect::<String>()), FontId::proportional(10.5), pal.muted) } else { g };
            ui.painter().galley(Pos2::new(r.left() + 40.0, r.top() + 24.0), g, pal.muted);
            if resp.tip(m.help()).clicked() {
                self.set_mode(m);
            }
        }
        ui.add_space(6.0);
    }

    /// The engine's state: ready (and its version) or what went wrong.
    pub fn engine_card(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        theme::section(ui, &pal, "engine", t("Motor", "Engine"), t("rclone, compilado desde su código fuente dentro de YA! Box. Hace el trabajo en segundo plano.", "rclone, built from its source code inside YA! Box. It does the work in the background."), |ui| {
            if let Some(e) = &self.engine_error {
                theme::status_dot(ui, pal.danger, t("No disponible", "Not available"), &pal);
                ui.label(egui::RichText::new(e).size(11.0).color(pal.danger));
            } else if self.rc.is_some() {
                let v = if self.engine_version.is_empty() { "…".to_string() } else { format!("rclone {}", self.engine_version.trim_end_matches("-yabox")) };
                theme::status_dot(ui, pal.ok, &ts(format!("Listo · {v}"), format!("Ready · {v}")), &pal);
                if self.caps_known {
                    ui.label(egui::RichText::new(ts(format!("Monta con: {}", self.caps.method_label(self.settings.mount_method)), format!("Mounts with: {}", self.caps.method_label(self.settings.mount_method)))).size(11.0).color(pal.muted));
                    if let Some(m) = self.caps.missing() {
                        ui.label(egui::RichText::new(m).size(11.0).color(pal.warn));
                    }
                }
            } else {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(14.0));
                    ui.label(egui::RichText::new(t("Arrancando…", "Starting…")).size(12.0).color(pal.muted));
                });
            }
        });
    }
}
