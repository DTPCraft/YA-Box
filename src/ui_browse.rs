//! Explorar: the files of a disk, straight from the cloud (mounted or not). Folders open with a
//! double click; the bar above uploads, downloads, makes folders, renames, copies or moves to
//! another cloud (the engine does it cloud to cloud, without passing through this computer when
//! the service allows it), shares a public link and deletes.

use crate::app::{App, Confirm, ConfirmAction, Msg};
use crate::i18n::{t, tf};
use crate::index::kind_of;
use crate::theme::{self, Tip};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use serde_json::json;
use std::sync::atomic::AtomicBool;

/// The engine's name for a folder inside a disk's place.
pub fn sub_fs(fs: &str, path: &str) -> String {
    let path = path.trim_matches('/');
    if path.is_empty() {
        fs.to_string()
    } else if fs.ends_with(':') || fs.ends_with('/') || fs.ends_with('\\') {
        format!("{fs}{path}")
    } else {
        format!("{fs}/{path}")
    }
}

impl App {
    fn browse_fs(&self) -> Option<String> {
        self.drive(&self.browse.remote).map(|d| d.fs())
    }

    fn enter(&mut self, path: String) {
        self.browse.path = path;
        self.browse.filter.clear();
        self.list_browse();
    }

    pub fn browse_view(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let Some(d) = self.drive(&self.browse.remote).cloned() else {
            ui.label(egui::RichText::new(t("Elige un disco a la izquierda.", "Choose a disk on the left.")).color(pal.muted));
            return;
        };
        let rect = ui.max_rect();
        theme::card(ui, &pal, rect, 12.0, |ui| {
            // Where we are: the disk and its folders, each one clickable.
            ui.horizontal(|ui| {
                let (c, icon) = crate::providers::look(&d.provider, &d.backend);
                let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                theme::provider_tile(ui.painter(), ui.ctx(), r, Color32::from_rgb(c[0], c[1], c[2]), icon);
                if ui.add(egui::Label::new(egui::RichText::new(&d.label).font(theme::semibold(14.0)).color(pal.ink)).sense(Sense::click())).clicked() {
                    self.enter(String::new());
                }
                let parts: Vec<String> = self.browse.path.split('/').filter(|s| !s.is_empty()).map(str::to_string).collect();
                let mut acc = String::new();
                for p in parts {
                    acc = if acc.is_empty() { p.clone() } else { format!("{acc}/{p}") };
                    ui.label(egui::RichText::new("›").color(pal.faint));
                    let target = acc.clone();
                    if ui.add(egui::Label::new(egui::RichText::new(&p).size(13.0).color(pal.ink)).sense(Sense::click())).clicked() {
                        self.enter(target);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    theme::text_field(ui, &mut self.browse.filter, t("Filtrar", "Filter"), 150.0, false);
                });
            });
            ui.add_space(6.0);
            self.browse_toolbar(ui, &d.label);
            ui.add_space(6.0);
            // The new folder's name, when one is being made.
            if self.browse.new_folder.is_some() {
                let mut done = None;
                ui.horizontal(|ui| {
                    crate::icons::paint(ui, "folder-plus", Rect::from_min_size(ui.cursor().min + Vec2::new(0.0, 4.0), Vec2::splat(15.0)), pal.accent);
                    ui.add_space(20.0);
                    let name = self.browse.new_folder.as_mut().unwrap();
                    let resp = theme::text_field(ui, name, t("Nombre de la carpeta", "Folder name"), 240.0, false);
                    resp.request_focus();
                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) || theme::primary_button(ui, &pal, t("Crear", "Create"), true).clicked() {
                        done = Some(true);
                    }
                    if ui.button(t("Cancelar", "Cancel")).clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        done = Some(false);
                    }
                });
                if let Some(ok) = done {
                    let name = self.browse.new_folder.take().unwrap_or_default();
                    if ok && !name.trim().is_empty() {
                        let fs = self.browse_fs().unwrap_or_default();
                        let remote = crate::rename::join(&self.browse.path, name.trim());
                        self.work(move |rc, tx| {
                            let res = rc.call("operations/mkdir", json!({ "fs": fs, "remote": remote })).map(|_| String::new());
                            tx.send(Msg::OpDone { refresh: true, result: res });
                        });
                    }
                }
            }
            // The rename of one item.
            if self.browse.renaming.is_some() {
                let mut done = None;
                ui.horizontal(|ui| {
                    crate::icons::paint(ui, "text-cursor-input", Rect::from_min_size(ui.cursor().min + Vec2::new(0.0, 4.0), Vec2::splat(15.0)), pal.accent);
                    ui.add_space(20.0);
                    let (_, new) = self.browse.renaming.as_mut().unwrap();
                    theme::text_field(ui, new, "", 280.0, false);
                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) || theme::primary_button(ui, &pal, t("Renombrar", "Rename"), true).clicked() {
                        done = Some(true);
                    }
                    if ui.button(t("Cancelar", "Cancel")).clicked() {
                        done = Some(false);
                    }
                });
                if let Some(ok) = done {
                    if let Some((old, new)) = self.browse.renaming.take() {
                        if ok && !new.trim().is_empty() && new != old {
                            self.rename_one(&old, new.trim());
                        }
                    }
                }
            }
            // Copy or move to another disk.
            if self.browse.transfer_to.is_some() {
                self.transfer_bar(ui);
            }
            self.file_table(ui);
        });
    }

    fn browse_toolbar(&mut self, ui: &mut egui::Ui, label: &str) {
        let pal = self.pal;
        let sel: Vec<(String, bool)> = self.browse.items.iter().filter(|e| self.browse.selected.contains(&e.p)).map(|e| (e.p.clone(), e.d)).collect();
        let mounted = self.is_mounted(&self.browse.remote);
        ui.horizontal_wrapped(|ui| {
            if theme::icon_button(ui, &pal, "arrow-up", 26.0, false, t("Carpeta de arriba", "Folder above")).clicked() && !self.browse.path.is_empty() {
                let up = self.browse.path.rsplit_once('/').map(|(a, _)| a.to_string()).unwrap_or_default();
                self.enter(up);
            }
            if theme::icon_button(ui, &pal, "refresh-cw", 26.0, false, t("Actualizar", "Refresh")).clicked() {
                self.list_browse();
            }
            ui.add_space(4.0);
            if theme::tool_button(ui, &pal, "folder-plus", t("Nueva carpeta", "New folder"), "").clicked() {
                self.browse.new_folder = Some(String::new());
            }
            if theme::tool_button(ui, &pal, "upload", t("Subir", "Upload"), t("Sube archivos de este equipo a esta carpeta", "Uploads files of this computer to this folder")).clicked() {
                self.upload();
            }
            // What acts on the selection: icon buttons (their name is their pop-up help), each
            // on its own so the row wraps cleanly.
            let any = !sel.is_empty();
            let one = sel.len() == 1;
            ui.add_space(6.0);
            let act = |ui: &mut egui::Ui, icon: &str, tip: &str, enabled: bool| -> bool { ui.add_enabled_ui(enabled, |ui| theme::icon_button(ui, &pal, icon, 28.0, false, tip).clicked()).inner };
            if act(ui, "download", t("Descargar lo elegido en una carpeta de este equipo", "Download the selection to a folder of this computer"), any) {
                self.download(sel.clone());
            }
            if act(ui, "arrow-right-left", t("Copiar o mover lo elegido a otra nube, de nube a nube", "Copy or move the selection to another cloud, cloud to cloud"), any) {
                let other = self.settings.drives.iter().find(|d| d.remote != self.browse.remote).map(|d| d.remote.clone()).unwrap_or_default();
                self.browse.transfer_to = Some((other, String::new(), false));
            }
            if act(ui, "text-cursor-input", t("Renombrar", "Rename"), one) {
                let name = sel[0].0.rsplit('/').next().unwrap_or("").to_string();
                self.browse.renaming = Some((sel[0].0.clone(), name));
            }
            if act(ui, "link", t("Crear un enlace público y copiarlo", "Make a public link and copy it"), one) {
                let fs = self.browse_fs().unwrap_or_default();
                let path = sel[0].0.clone();
                self.work(move |rc, tx| {
                    let r = rc.call("operations/publiclink", json!({ "fs": fs, "remote": path })).and_then(|v| v.get("url").and_then(|u| u.as_str()).map(str::to_string).ok_or_else(|| "sin enlace".to_string()));
                    tx.send(Msg::Link(r));
                });
            }
            if act(ui, "trash-2", t("Eliminar", "Delete"), any) {
                let n = sel.len();
                self.confirm = Some(Confirm {
                    title: tf("¿Eliminar {} elementos de {}?", "Delete {} items from {}?", &[&n, &label]),
                    body: t("Las carpetas se borran con todo lo que tienen. Algunos servicios (Google Drive, OneDrive, Box, Dropbox) los guardan en su papelera.", "Folders are deleted with everything in them. Some services (Google Drive, OneDrive, Box, Dropbox) keep them in their trash.").into(),
                    button: t("Eliminar", "Delete").into(),
                    danger: true,
                    action: ConfirmAction::DeleteFiles(self.browse.remote.clone(), sel.clone()),
                });
            }
            ui.add_space(6.0);
            if mounted && theme::tool_button(ui, &pal, "external-link", t("Abrir en el disco", "Open on the disk"), t("Abre esta carpeta en el Finder o el Explorador", "Opens this folder in Finder or Explorer")).clicked() {
                let path = self.browse.path.clone();
                let r = self.browse.remote.clone();
                self.open_mounted(&r, &path);
            }
        });
    }

    fn file_table(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let w = ui.available_width();
        let (hr, _) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::hover());
        let size_x = hr.right() - 210.0;
        let date_x = hr.right() - 130.0;
        for (x, text, align) in [(hr.left() + 34.0, t("Nombre", "Name"), Align2::LEFT_CENTER), (size_x + 60.0, t("Tamaño", "Size"), Align2::RIGHT_CENTER), (date_x, t("Modificado", "Modified"), Align2::LEFT_CENTER)] {
            ui.painter().text(Pos2::new(x, hr.center().y), align, text, theme::semibold(11.5), pal.muted);
        }
        ui.painter().line_segment([Pos2::new(hr.left(), hr.bottom()), Pos2::new(hr.right(), hr.bottom())], Stroke::new(1.0, pal.line));
        if self.browse.loading {
            ui.add_space(20.0);
            ui.vertical_centered(|ui| ui.add(egui::Spinner::new().size(20.0)));
            return;
        }
        if let Some(e) = self.browse.error.clone() {
            ui.add_space(14.0);
            ui.label(egui::RichText::new(e).size(12.0).color(pal.danger));
            return;
        }
        let filter = self.browse.filter.to_lowercase();
        let items: Vec<crate::index::Entry> = self.browse.items.iter().filter(|e| filter.is_empty() || e.name().to_lowercase().contains(&filter)).cloned().collect();
        if items.is_empty() {
            ui.add_space(20.0);
            ui.vertical_centered(|ui| ui.label(egui::RichText::new(t("Esta carpeta está vacía.", "This folder is empty.")).color(pal.muted)));
            return;
        }
        let row_h = 28.0;
        let mut open: Option<String> = None;
        let mut open_file: Option<String> = None;
        egui::ScrollArea::vertical().id_salt("files").auto_shrink([false, false]).show_rows(ui, row_h, items.len(), |ui, range| {
            for i in range {
                let e = &items[i];
                let (r, resp) = ui.allocate_exact_size(Vec2::new(w, row_h), Sense::click());
                let on = self.browse.selected.contains(&e.p);
                if on {
                    ui.painter().rect_filled(r, CornerRadius::same(6), pal.sel);
                } else if resp.hovered() {
                    ui.painter().rect_filled(r, CornerRadius::same(6), pal.hover);
                }
                let k = kind_of(e.name(), e.d);
                crate::icons::paint(ui, k.icon(), Rect::from_center_size(Pos2::new(r.left() + 16.0, r.center().y), Vec2::splat(16.0)), if e.d { pal.accent } else { pal.muted });
                let name_w = (size_x - r.left() - 50.0).max(40.0);
                let g = ui.painter().layout(e.name().to_string(), FontId::proportional(13.0), pal.ink, name_w);
                let g = if g.rows.len() > 1 { ui.painter().layout_no_wrap(truncate(e.name(), (name_w / 7.0) as usize), FontId::proportional(13.0), pal.ink) } else { g };
                ui.painter().galley(Pos2::new(r.left() + 34.0, r.center().y - 8.0), g, pal.ink);
                if !e.d {
                    ui.painter().text(Pos2::new(size_x + 60.0, r.center().y), Align2::RIGHT_CENTER, crate::fmtx::size(e.s), FontId::proportional(12.0), pal.muted);
                }
                ui.painter().text(Pos2::new(date_x, r.center().y), Align2::LEFT_CENTER, crate::fmtx::date(e.t), FontId::proportional(12.0), pal.muted);
                if resp.clicked() {
                    let multi = ui.input(|i| i.modifiers.command || i.modifiers.shift);
                    if !multi {
                        self.browse.selected.clear();
                    }
                    if on && multi {
                        self.browse.selected.remove(&e.p);
                    } else {
                        self.browse.selected.insert(e.p.clone());
                    }
                }
                if resp.double_clicked() {
                    // The engine's listing gives paths from the disk's top, folder included.
                    if e.d {
                        open = Some(e.p.clone());
                    } else {
                        open_file = Some(e.p.clone());
                    }
                }
            }
        });
        if let Some(p) = open {
            self.enter(p);
        }
        if let Some(p) = open_file {
            let r = self.browse.remote.clone();
            if self.is_mounted(&r) {
                if let Some(mp) = self.rt(&r).mounted {
                    let full = if cfg!(windows) { format!("{}\\{}", mp.trim_end_matches('\\'), p.replace('/', "\\")) } else { format!("{}/{}", mp.trim_end_matches('/'), p) };
                    crate::mounts::open_folder(&full);
                }
            } else {
                self.toast(t("Monta el disco para abrir sus archivos con tus programas, o descárgalos.", "Mount the disk to open its files with your programs, or download them."), false);
            }
        }
    }

    fn transfer_bar(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let drives: Vec<(String, String)> = self.settings.drives.iter().map(|d| (d.remote.clone(), d.label.clone())).collect();
        let mut go = None;
        theme::section_frame(&pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let Some((dest, folder, mv)) = self.browse.transfer_to.as_mut() else { return };
                ui.label(egui::RichText::new(t("Destino", "Destination")).size(12.5).color(pal.ink));
                let shown = drives.iter().find(|(r, _)| r == dest).map(|(_, l)| l.clone()).unwrap_or_default();
                theme::combo("dest").selected_text(shown).width(150.0).show_ui(ui, |ui| {
                    for (r, l) in &drives {
                        ui.selectable_value(dest, r.clone(), l);
                    }
                });
                theme::text_field(ui, folder, t("Carpeta (vacío: la raíz)", "Folder (empty: the top)"), 170.0, false);
                theme::checkbox(ui, mv, t("Mover", "Move")).tip(t("Mueve en lugar de copiar (se borra del origen)", "Moves instead of copying (removed from the source)"));
                if theme::primary_button(ui, &pal, if *mv { t("Mover", "Move") } else { t("Copiar", "Copy") }, !dest.is_empty()).clicked() {
                    go = Some((dest.clone(), folder.clone(), *mv));
                }
                if ui.button(t("Cancelar", "Cancel")).clicked() {
                    go = Some((String::new(), String::new(), false));
                }
            });
        });
        if let Some((dest, folder, mv)) = go {
            self.browse.transfer_to = None;
            if dest.is_empty() {
                return;
            }
            let Some(dst_fs) = self.drive(&dest).map(|d| d.fs()) else { return };
            let src_fs = self.browse_fs().unwrap_or_default();
            let sel: Vec<(String, bool)> = self.browse.items.iter().filter(|e| self.browse.selected.contains(&e.p)).map(|e| (e.p.clone(), e.d)).collect();
            let n = sel.len();
            let msg = if mv { tf("Moviendo {} elementos… (el progreso aparece en Actividad)", "Moving {} items… (progress shows in Activity)", &[&n]) } else { tf("Copiando {} elementos… (el progreso aparece en Actividad)", "Copying {} items… (progress shows in Activity)", &[&n]) };
            self.toast(msg, false);
            self.work(move |rc, tx| {
                let cancel = AtomicBool::new(false);
                let mut errors = vec![];
                for (path, is_dir) in &sel {
                    let name = path.rsplit('/').next().unwrap_or(path);
                    let dst_remote = crate::rename::join(folder.trim_matches('/'), name);
                    let r = if *is_dir {
                        let method = if mv { "sync/move" } else { "sync/copy" };
                        rc.call_job(method, json!({ "srcFs": sub_fs(&src_fs, path), "dstFs": sub_fs(&dst_fs, &dst_remote), "createEmptySrcDirs": true, "_filter": crate::syncpairs::junk_filter() }), &cancel, |_| {})
                    } else {
                        let method = if mv { "operations/movefile" } else { "operations/copyfile" };
                        rc.call_job(method, json!({ "srcFs": src_fs, "srcRemote": path, "dstFs": dst_fs, "dstRemote": dst_remote }), &cancel, |_| {})
                    };
                    if let Err(e) = r {
                        errors.push(format!("{name}: {e}"));
                    }
                }
                let res = if errors.is_empty() { Ok(tf("{} elementos listos en el destino", "{} items done at the destination", &[&n])) } else { Err(errors.join("\n")) };
                tx.send(Msg::OpDone { refresh: mv, result: res });
            });
        }
    }

    fn rename_one(&mut self, old: &str, new: &str) {
        let Some(fs) = self.browse_fs() else { return };
        let is_dir = self.browse.items.iter().find(|e| e.p == old).map(|e| e.d).unwrap_or(false);
        let from = old.to_string();
        let parent = old.rsplit_once('/').map(|(a, _)| a).unwrap_or("");
        let to = crate::rename::join(parent, new);
        self.work(move |rc, tx| {
            let cancel = AtomicBool::new(false);
            let r = if is_dir {
                rc.call_job("sync/move", json!({ "srcFs": sub_fs(&fs, &from), "dstFs": sub_fs(&fs, &to), "deleteEmptySrcDirs": true, "createEmptySrcDirs": true, "_filter": crate::syncpairs::junk_filter() }), &cancel, |_| {}).and_then(|_| rc.call("operations/rmdirs", json!({ "fs": fs, "remote": from })).or(Ok(json!({}))))
            } else {
                rc.call_job("operations/movefile", json!({ "srcFs": fs, "srcRemote": from, "dstFs": fs, "dstRemote": to }), &cancel, |_| {})
            };
            tx.send(Msg::OpDone { refresh: true, result: r.map(|_| String::new()) });
        });
    }

    pub fn delete_files(&mut self, remote: &str, items: Vec<(String, bool)>) {
        let Some(fs) = self.drive(remote).map(|d| d.fs()) else { return };
        self.work(move |rc, tx| {
            let cancel = AtomicBool::new(false);
            let mut errors = vec![];
            for (path, is_dir) in &items {
                let r = if *is_dir { rc.call_job("operations/purge", json!({ "fs": fs, "remote": path }), &cancel, |_| {}) } else { rc.call("operations/deletefile", json!({ "fs": fs, "remote": path })) };
                if let Err(e) = r {
                    errors.push(format!("{path}: {e}"));
                }
            }
            let n = items.len() - errors.len();
            let res = if errors.is_empty() { Ok(tf("{} elementos eliminados", "{} items deleted", &[&n])) } else { Err(errors.join("\n")) };
            tx.send(Msg::OpDone { refresh: true, result: res });
        });
    }

    pub fn upload(&mut self) {
        let Some(fs) = self.browse_fs() else { return };
        let Some(files) = crate::pick::files(t("Subir a YA! Box", "Upload to YA! Box")) else { return };
        let path = self.browse.path.clone();
        let n = files.len();
        self.toast(tf("Subiendo {} archivos… (el progreso aparece en Actividad)", "Uploading {} files… (progress shows in Activity)", &[&n]), false);
        self.work(move |rc, tx| {
            let cancel = AtomicBool::new(false);
            let mut errors = vec![];
            for f in &files {
                let (Some(dir), Some(name)) = (f.parent(), f.file_name()) else { continue };
                let name = name.to_string_lossy().to_string();
                let r = rc.call_job("operations/copyfile", json!({ "srcFs": dir.display().to_string(), "srcRemote": name, "dstFs": fs, "dstRemote": crate::rename::join(&path, &name) }), &cancel, |_| {});
                if let Err(e) = r {
                    errors.push(format!("{name}: {e}"));
                }
            }
            let res = if errors.is_empty() { Ok(tf("{} archivos subidos", "{} files uploaded", &[&n])) } else { Err(errors.join("\n")) };
            tx.send(Msg::OpDone { refresh: true, result: res });
        });
    }

    fn download(&mut self, sel: Vec<(String, bool)>) {
        let Some(fs) = self.browse_fs() else { return };
        let Some(dir) = crate::pick::folder(Some(t("Descargar en…", "Download to…"))) else { return };
        let n = sel.len();
        self.toast(tf("Descargando {} elementos…", "Downloading {} items…", &[&n]), false);
        self.work(move |rc, tx| {
            let cancel = AtomicBool::new(false);
            let local = dir.display().to_string();
            let mut errors = vec![];
            for (full, is_dir) in &sel {
                let name = full.rsplit('/').next().unwrap_or(full);
                let r = if *is_dir {
                    rc.call_job("sync/copy", json!({ "srcFs": sub_fs(&fs, &full), "dstFs": dir.join(name).display().to_string() }), &cancel, |_| {})
                } else {
                    rc.call_job("operations/copyfile", json!({ "srcFs": fs, "srcRemote": full, "dstFs": local, "dstRemote": name }), &cancel, |_| {})
                };
                if let Err(e) = r {
                    errors.push(format!("{name}: {e}"));
                }
            }
            let res = if errors.is_empty() { Ok(tf("{} elementos descargados en {}", "{} items downloaded to {}", &[&n, &local])) } else { Err(errors.join("\n")) };
            tx.send(Msg::OpDone { refresh: false, result: res });
        });
    }
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n.max(4) {
        s.to_string()
    } else {
        let keep: String = s.chars().take(n.max(4) - 1).collect();
        format!("{keep}…")
    }
}
