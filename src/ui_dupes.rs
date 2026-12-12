//! Duplicados: where to look (one or more disks, compared with each other too), how to compare
//! (same content, same name and size, same name), and the groups found with the copies to remove
//! marked by a rule (keep the newest, the oldest, the shortest path…), changeable one by one.
//! The marked ones are deleted (to the service's trash where it has one) or moved to a folder.

use crate::app::{App, Confirm, ConfirmAction, Msg};
use crate::dupes::{Criterion, Keep};
use crate::i18n::{t, ts};
use crate::index::FileKind;
use crate::theme::{self, Tip};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use serde_json::json;

impl App {
    pub fn dupes_options(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        theme::section(ui, &pal, "where", t("Dónde buscar", "Where to look"), t("Los discos elegidos se comparan entre sí: un archivo repetido en dos nubes también aparece.", "The chosen disks are compared with each other: a file repeated in two clouds shows too."), |ui| {
            if self.settings.drives.is_empty() {
                ui.label(egui::RichText::new(t("Añade un disco primero.", "Add a disk first.")).size(12.0).color(pal.muted));
            }
            for d in self.settings.drives.clone() {
                let mut on = self.dupes.scope.contains(&d.remote);
                let ix = self.indexes.get(&d.remote).map(|i| crate::fmtx::count(i.files));
                let label = match ix {
                    Some(n) => ts(format!("{} ({} archivos)", d.label, n), format!("{} ({} files)", d.label, n)),
                    None => ts(format!("{} (sin índice)", d.label), format!("{} (not indexed)", d.label)),
                };
                if theme::checkbox(ui, &mut on, label).changed() {
                    if on {
                        self.dupes.scope.insert(d.remote.clone());
                    } else {
                        self.dupes.scope.remove(&d.remote);
                    }
                }
            }
            theme::checkbox(ui, &mut self.dupes.refresh_first, t("Actualizar los índices antes", "Refresh the indexes first")).tip(t("Vuelve a leer los discos; si no, usa el índice guardado (al instante)", "Reads the disks again; otherwise uses the saved index (instant)"));
        });
        theme::section(ui, &pal, "howd", t("Cómo comparar", "How to compare"), t("«Mismo contenido» es lo más seguro: compara las huellas de los archivos (las que dan las nubes o, si no, las calcula el motor).", "«Same content» is the safest: it compares the files' fingerprints (the clouds' own or, if not, computed by the engine)."), |ui| {
            for c in [Criterion::Content, Criterion::NameSize, Criterion::Name] {
                let on = self.dupes.crit == c;
                if ui.add(egui::RadioButton::new(on, c.label())).clicked() {
                    self.dupes.crit = c;
                }
            }
            ui.add_space(4.0);
            theme::form_row_tip(ui, &pal, t("Desde", "From"), 70.0, t("Deja fuera los archivos más pequeños", "Leaves out smaller files"), |ui| {
                ui.add(egui::DragValue::new(&mut self.dupes.min_kb).range(0..=10_000_000).suffix(" KB"));
            });
            theme::form_row(ui, &pal, t("Tipo", "Kind"), 70.0, |ui| {
                theme::combo("dkind").selected_text(FileKind::label(self.dupes.kind)).width(ui.available_width()).show_ui(ui, |ui| {
                    for k in FileKind::FILTERS.into_iter().filter(|k| *k != Some(FileKind::Folder)) {
                        ui.selectable_value(&mut self.dupes.kind, k, FileKind::label(k));
                    }
                });
            });
        });
        ui.add_space(6.0);
        match self.dupes.running.clone() {
            Some(s) => {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(14.0));
                    let text = if s == "index" { t("Indexando los discos…", "Indexing the disks…").to_string() } else { s };
                    ui.label(egui::RichText::new(text).size(12.0).color(pal.muted));
                    if ui.button(t("Detener", "Stop")).clicked() {
                        self.dupes.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                        for c in self.index_ui.cancel.values() {
                            c.store(true, std::sync::atomic::Ordering::Relaxed);
                        }
                    }
                });
            }
            None => {
                if theme::primary_button(ui, &pal, t("Buscar duplicados", "Find duplicates"), !self.dupes.scope.is_empty()).clicked() {
                    self.find_dupes();
                }
            }
        }
        if let Some(e) = &self.dupes.error {
            ui.label(egui::RichText::new(e).size(11.5).color(pal.danger));
        }
    }

    pub fn dupes_view(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let rect = ui.max_rect();
        let disks = self.settings.drives.len();
        theme::card(ui, &pal, rect, 14.0, |ui| {
            if self.dupes.groups.is_empty() {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                    crate::icons::paint(ui, if self.dupes.searched { "circle-check" } else { "copy" }, r, if self.dupes.searched { pal.ok } else { pal.faint });
                    let (title, body) = if self.dupes.searched {
                        (t("No hay duplicados", "No duplicates"), t("Con estos ajustes no se encontró ningún archivo repetido.", "No repeated file was found with these settings."))
                    } else {
                        (t("Busca archivos repetidos", "Find repeated files"), t("Elige los discos a la izquierda y pulsa Buscar duplicados. YA! Box compara sus índices y te dice cuánto espacio puedes liberar.", "Choose the disks on the left and press Find duplicates. YA! Box compares their indexes and tells you how much space you can free."))
                    };
                    ui.label(egui::RichText::new(title).font(theme::semibold(16.0)).color(pal.ink));
                    ui.label(egui::RichText::new(body).size(12.5).color(pal.muted));
                    if disks == 0 {
                        ui.add_space(10.0);
                        if theme::primary_button(ui, &pal, t("Añadir nube", "Add cloud"), true).clicked() {
                            self.open_wizard(None);
                        }
                    }
                });
                return;
            }
            let wasted: i64 = self.dupes.groups.iter().map(|g| g.wasted()).sum();
            let files: usize = self.dupes.groups.iter().map(|g| g.files.len()).sum();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(ts(format!("{} grupos · {} archivos", crate::fmtx::count(self.dupes.groups.len()), crate::fmtx::count(files)), format!("{} groups · {} files", crate::fmtx::count(self.dupes.groups.len()), crate::fmtx::count(files)))).font(theme::semibold(14.0)).color(pal.ink));
                ui.label(egui::RichText::new(ts(format!("{} repetidos", crate::fmtx::size(wasted)), format!("{} repeated", crate::fmtx::size(wasted)))).size(12.5).color(pal.warn));
            });
            ui.add_space(6.0);
            let w = ui.available_width();
            let groups = self.dupes.groups.len();
            egui::ScrollArea::vertical().id_salt("dupes").auto_shrink([false, false]).show(ui, |ui| {
                for gi in 0..groups.min(500) {
                    let g = &self.dupes.groups[gi];
                    let name = g.files.first().map(|f| f.entry.name().to_string()).unwrap_or_default();
                    let size = g.size;
                    let n = g.files.len();
                    let (hr, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
                    let kind = crate::index::kind_of(&name, false);
                    crate::icons::paint(ui, kind.icon(), Rect::from_center_size(Pos2::new(hr.left() + 10.0, hr.center().y), Vec2::splat(15.0)), pal.accent);
                    ui.painter().text(Pos2::new(hr.left() + 24.0, hr.center().y), Align2::LEFT_CENTER, &name, theme::semibold(12.5), pal.ink);
                    ui.painter().text(Pos2::new(hr.right() - 4.0, hr.center().y), Align2::RIGHT_CENTER, ts(format!("{n} copias · {}", crate::fmtx::size(size)), format!("{n} copies · {}", crate::fmtx::size(size))), FontId::proportional(11.5), pal.muted);
                    for fi in 0..n {
                        let f = self.dupes.groups[gi].files[fi].clone();
                        if f.gone {
                            continue;
                        }
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::click());
                        if resp.hovered() {
                            ui.painter().rect_filled(r, CornerRadius::same(5), pal.hover);
                        }
                        let mut marked = f.marked;
                        let cr = Rect::from_min_size(Pos2::new(r.left() + 24.0, r.top()), Vec2::new(18.0, r.height()));
                        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cr));
                        if theme::checkbox(&mut child, &mut marked, "").tip(t("Marcado para quitar", "Marked to remove")).changed() {
                            self.dupes.groups[gi].files[fi].marked = marked;
                        }
                        let col = if marked { pal.muted } else { pal.ink };
                        let tag = if marked { t("quitar", "remove") } else { t("conservar", "keep") };
                        let tag_c = if marked { pal.danger } else { pal.ok };
                        ui.painter().text(Pos2::new(r.left() + 48.0, r.center().y), Align2::LEFT_CENTER, tag, FontId::proportional(10.5), tag_c);
                        ui.painter().text(Pos2::new(r.left() + 108.0, r.center().y), Align2::LEFT_CENTER, format!("{}  ·  {}", f.label, f.entry.p), FontId::proportional(12.0), col);
                        ui.painter().text(Pos2::new(r.right() - 4.0, r.center().y), Align2::RIGHT_CENTER, crate::fmtx::date(f.entry.t), FontId::proportional(11.0), pal.muted);
                        if resp.clicked() {
                            self.dupes.groups[gi].files[fi].marked = !marked;
                        }
                    }
                    ui.add_space(4.0);
                    let (lr, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
                    ui.painter().line_segment([lr.left_center(), lr.right_center()], Stroke::new(1.0, pal.line));
                    ui.add_space(4.0);
                }
                if groups > 500 {
                    ui.label(egui::RichText::new(ts(format!("…y {} grupos más (se quitan también al eliminar los marcados).", groups - 500), format!("…and {} more groups (also removed when deleting the marked ones).", groups - 500))).size(11.5).color(pal.muted));
                }
            });
        });
    }

    pub fn dupes_inspector(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        ui.label(egui::RichText::new(t("Duplicados", "Duplicates")).font(theme::semibold(14.0)).color(pal.ink));
        ui.add_space(4.0);
        let marked: Vec<(String, String, i64)> = self.dupes.groups.iter().flat_map(|g| g.files.iter().filter(|f| f.marked && !f.gone).map(|f| (f.remote.clone(), f.entry.p.clone(), f.entry.s))).collect();
        let bytes: i64 = marked.iter().map(|m| m.2.max(0)).sum();
        theme::section(ui, &pal, "keep", t("Qué conservar", "What to keep"), t("En cada grupo se conserva uno y se marcan los demás para quitarlos. Puedes cambiar cada casilla.", "In each group one is kept and the rest are marked to remove. You can change each box."), |ui| {
            theme::combo("keep").selected_text(self.dupes.keep.label()).width(ui.available_width()).show_ui(ui, |ui| {
                for k in [Keep::Newest, Keep::Oldest, Keep::ShortestPath, Keep::FirstDisk] {
                    ui.selectable_value(&mut self.dupes.keep, k, k.label());
                }
            });
            if theme::tool_button(ui, &pal, "list-checks", t("Marcar con esta regla", "Mark with this rule"), "").clicked() {
                let order: Vec<String> = self.settings.drives.iter().map(|d| d.remote.clone()).collect();
                crate::dupes::auto_mark(&mut self.dupes.groups, self.dupes.keep, &order);
            }
        });
        theme::section(ui, &pal, "free", t("Liberar espacio", "Free up space"), "", |ui| {
            ui.label(egui::RichText::new(ts(format!("{} marcados · {}", crate::fmtx::count(marked.len()), crate::fmtx::size(bytes)), format!("{} marked · {}", crate::fmtx::count(marked.len()), crate::fmtx::size(bytes)))).size(13.0).color(pal.ink));
            ui.add_space(4.0);
            let any = !marked.is_empty() && self.dupes.running.is_none();
            ui.add_enabled_ui(any, |ui| {
                if theme::tool_button(ui, &pal, "folder", t("Mover a «YA! Box Duplicados»", "Move to «YA! Box Duplicates»"), t("Los aparta en una carpeta de su mismo disco, para revisarlos antes de borrar", "Sets them aside in a folder of the same disk, to review them before deleting")).clicked() {
                    self.confirm = Some(Confirm { title: ts(format!("¿Mover {} archivos?", marked.len()), format!("Move {} files?", marked.len())), body: t("Cada archivo va a la carpeta «YA! Box Duplicados» de su disco, con su ruta.", "Each file goes to the «YA! Box Duplicates» folder of its disk, with its path.").into(), button: t("Mover", "Move").into(), danger: false, action: ConfirmAction::MoveDupes });
                }
                ui.add_space(2.0);
                if crate::shell::danger_button(ui, &pal, t("Eliminar los marcados", "Delete the marked ones")).clicked() {
                    self.confirm = Some(Confirm {
                        title: ts(format!("¿Eliminar {} archivos ({})?", marked.len(), crate::fmtx::size(bytes)), format!("Delete {} files ({})?", marked.len(), crate::fmtx::size(bytes))),
                        body: t("Google Drive, OneDrive, Box y Dropbox los guardan en su papelera; en otros servicios se borran para siempre.", "Google Drive, OneDrive, Box and Dropbox keep them in their trash; on other services they are deleted for good.").into(),
                        button: t("Eliminar", "Delete").into(),
                        danger: true,
                        action: ConfirmAction::DeleteDupes,
                    });
                }
            });
        });
        self.engine_card(ui);
    }

    /// Deletes (or moves aside) the marked copies.
    pub fn remove_dupes(&mut self, move_aside: bool) {
        let targets: Vec<(String, String, String)> = self.dupes.groups.iter().flat_map(|g| g.files.iter().filter(|f| f.marked && !f.gone).map(|f| (f.remote.clone(), f.fs.clone(), f.entry.p.clone()))).collect();
        if targets.is_empty() {
            return;
        }
        self.dupes.running = Some(if move_aside { t("Moviendo…", "Moving…") } else { t("Eliminando…", "Deleting…") }.into());
        let folder = t("YA! Box Duplicados", "YA! Box Duplicates").to_string();
        self.work(move |rc, tx| {
            let mut out = vec![];
            for (remote, fs, path) in targets {
                let r = if move_aside {
                    rc.call("operations/movefile", json!({ "srcFs": fs, "srcRemote": path, "dstFs": fs, "dstRemote": format!("{folder}/{path}") }))
                } else {
                    rc.call("operations/deletefile", json!({ "fs": fs, "remote": path }))
                }
                .map(|_| ());
                out.push((remote, path, r));
            }
            tx.send(Msg::DupesRemoved(out));
        });
        let scope: Vec<String> = self.dupes.scope.iter().cloned().collect();
        for r in scope {
            if let Some(ix) = self.indexes.get_mut(&r) {
                ix.indexed_at = 0;
            }
        }
        let _ = Color32::TRANSPARENT;
    }
}
