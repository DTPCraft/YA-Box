//! Renombrar: the files of a folder of a disk (and its subfolders, if wanted), a list of rules
//! applied in order, a live preview of every new name with the clashes marked, and the renames
//! done in the cloud itself, with the last batch undoable.

use crate::app::{App, Confirm, ConfirmAction, Msg};
use crate::i18n::{t, ts};
use crate::rename::{CaseMode, ExtMode, Rule, RuleItem, Status};
use crate::theme::{self, Tip};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Sense, Vec2};
use serde_json::json;
use std::sync::atomic::AtomicBool;

fn matches_filter(name: &str, filter: &str) -> bool {
    let f = filter.trim().to_lowercase();
    if f.is_empty() {
        return true;
    }
    let n = name.to_lowercase();
    // «jpg, png» or «*.jpg»: extensions; anything else: text in the name.
    let exts: Vec<String> = f.split([',', ' ', ';']).filter(|s| !s.is_empty()).map(|s| s.trim_start_matches('*').trim_start_matches('.').to_string()).collect();
    let looks_like_exts = f.contains('*') || f.contains(',') || exts.iter().all(|e| e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()));
    if looks_like_exts && exts.iter().any(|e| n.ends_with(&format!(".{e}"))) {
        return true;
    }
    n.contains(&f)
}

impl App {
    fn rename_key(&self) -> (String, String, bool) {
        (self.ren.remote.clone(), self.ren.folder.trim_matches('/').to_string(), self.ren.recursive)
    }

    pub fn load_rename_files(&mut self) {
        let key = self.rename_key();
        let Some(fs) = self.drive(&key.0).map(|d| d.fs()) else { return };
        self.ren.loading = true;
        self.ren.error = None;
        let k = key.clone();
        if !self.work(move |rc, tx| {
            let cancel = AtomicBool::new(false);
            let res = rc.call_job("operations/list", json!({ "fs": fs, "remote": k.1, "opt": { "recurse": k.2, "noMimeType": true, "filesOnly": false } }), &cancel, |_| {}).map(|v| {
                let entries = crate::index::entries_from(&v, "");
                let files: Vec<(String, i64)> = entries.iter().filter(|e| !e.d).map(|e| (e.p.clone(), e.t)).collect();
                let all: Vec<String> = entries.iter().map(|e| e.p.clone()).collect();
                (files, all)
            });
            tx.send(Msg::RenameFiles { key: k, result: res });
        }) {
            self.ren.loading = false;
        }
    }

    fn rule_editor(ui: &mut egui::Ui, pal: &theme::Pal, rule: &mut Rule) {
        let lw = 78.0;
        match rule {
            Rule::Replace { find, with, regex, case } => {
                theme::form_row(ui, pal, t("Buscar", "Find"), lw, |ui| theme::text_field(ui, find, "", ui.available_width(), false));
                theme::form_row(ui, pal, t("Cambiar por", "Replace with"), lw, |ui| theme::text_field(ui, with, "", ui.available_width(), false));
                ui.horizontal(|ui| {
                    theme::checkbox(ui, regex, t("Patrón", "Pattern")).tip(t("Expresión regular: (\\d+) captura números; usa $1 al cambiar", "Regular expression: (\\d+) captures numbers; use $1 when replacing"));
                    theme::checkbox(ui, case, t("Mayúsculas exactas", "Match case"));
                });
            }
            Rule::Insert { text, at_start } => {
                theme::form_row(ui, pal, t("Texto", "Text"), lw, |ui| theme::text_field(ui, text, "", ui.available_width(), false));
                theme::segmented(ui, pal, at_start, &[(true, t("Al principio", "At the start")), (false, t("Al final", "At the end"))], ui.available_width());
            }
            Rule::Number { start, step, digits, at_start, sep } => {
                ui.horizontal(|ui| {
                    ui.label(t("Desde", "From"));
                    ui.add(egui::DragValue::new(start));
                    ui.label(t("paso", "step"));
                    ui.add(egui::DragValue::new(step).range(1..=1000));
                    ui.label(t("cifras", "digits"));
                    ui.add(egui::DragValue::new(digits).range(1..=8));
                });
                ui.horizontal(|ui| {
                    ui.label(t("Separador", "Separator"));
                    theme::text_field(ui, sep, "", 50.0, false);
                });
                theme::segmented(ui, pal, at_start, &[(true, t("Al principio", "At the start")), (false, t("Al final", "At the end"))], ui.available_width());
            }
            Rule::Case { mode } => {
                theme::segmented(ui, pal, mode, &[(CaseMode::Lower, "abc"), (CaseMode::Upper, "ABC"), (CaseMode::Title, "Abc Def"), (CaseMode::Sentence, "Abc def")], ui.available_width());
            }
            Rule::Remove { first, last } => {
                ui.horizontal(|ui| {
                    ui.label(t("Primeros", "First"));
                    ui.add(egui::DragValue::new(first).range(0..=200));
                    ui.label(t("Últimos", "Last"));
                    ui.add(egui::DragValue::new(last).range(0..=200));
                });
            }
            Rule::Date { format, at_start, sep } => {
                theme::form_row(ui, pal, t("Formato", "Format"), lw, |ui| theme::text_field(ui, format, "AAAA-MM-DD", ui.available_width(), false).tip(t("AAAA año, MM mes, DD día, hh hora, mm minutos, ss segundos (fecha de modificación)", "YYYY year, MM month, DD day, hh hour, mm minutes, ss seconds (modified date)")));
                ui.horizontal(|ui| {
                    ui.label(t("Separador", "Separator"));
                    theme::text_field(ui, sep, "", 50.0, false);
                });
                theme::segmented(ui, pal, at_start, &[(true, t("Al principio", "At the start")), (false, t("Al final", "At the end"))], ui.available_width());
            }
            Rule::Extension { mode } => {
                let mut kind = match mode {
                    ExtMode::Keep => 0,
                    ExtMode::Lower => 1,
                    ExtMode::Upper => 2,
                    ExtMode::Set(_) => 3,
                };
                if theme::segmented(ui, pal, &mut kind, &[(0, t("Igual", "Keep")), (1, "abc"), (2, "ABC"), (3, t("Cambiar", "Set"))], ui.available_width()) {
                    *mode = match kind {
                        0 => ExtMode::Keep,
                        1 => ExtMode::Lower,
                        2 => ExtMode::Upper,
                        _ => ExtMode::Set("jpg".into()),
                    };
                }
                if let ExtMode::Set(e) = mode {
                    theme::form_row(ui, pal, t("Nueva", "New"), lw, |ui| theme::text_field(ui, e, "jpg", 80.0, false));
                }
            }
            Rule::Clean { trim, collapse, spaces, accents } => {
                theme::checkbox(ui, trim, t("Quitar espacios de los extremos", "Trim spaces at the ends"));
                theme::checkbox(ui, collapse, t("Un solo espacio entre palabras", "One space between words"));
                theme::checkbox(ui, accents, t("Quitar acentos (á → a, ñ → n)", "Remove accents (á → a, ñ → n)"));
                let mut sp = match spaces.as_str() {
                    "_" => 1,
                    "-" => 2,
                    _ => 0,
                };
                ui.horizontal(|ui| {
                    ui.label(t("Espacios", "Spaces"));
                    if theme::segmented(ui, pal, &mut sp, &[(0, t("Dejar", "Keep")), (1, "_"), (2, "-")], ui.available_width()) {
                        *spaces = ["", "_", "-"][sp].to_string();
                    }
                });
            }
        }
    }

    pub fn rename_options(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let drives: Vec<(String, String)> = self.settings.drives.iter().map(|d| (d.remote.clone(), d.label.clone())).collect();
        theme::section(ui, &pal, "src", t("Archivos", "Files"), t("Los archivos de esta carpeta (y de sus subcarpetas, si quieres) que cumplan el filtro.", "The files of this folder (and its subfolders, if you want) that match the filter."), |ui| {
            theme::form_row(ui, &pal, t("Disco", "Disk"), 64.0, |ui| {
                let shown = drives.iter().find(|(r, _)| *r == self.ren.remote).map(|(_, l)| l.clone()).unwrap_or_else(|| t("Elige un disco", "Choose a disk").into());
                theme::combo("rdisk").selected_text(shown).width(ui.available_width()).show_ui(ui, |ui| {
                    for (r, l) in &drives {
                        ui.selectable_value(&mut self.ren.remote, r.clone(), l);
                    }
                });
            });
            theme::form_row(ui, &pal, t("Carpeta", "Folder"), 64.0, |ui| {
                theme::text_field(ui, &mut self.ren.folder, t("(la raíz)", "(the top)"), ui.available_width(), false);
            });
            if self.browse.remote == self.ren.remote && !self.browse.path.is_empty() && self.browse.path != self.ren.folder && ui.small_button(ts(format!("Usar «{}» de Explorar", self.browse.path), format!("Use «{}» from Browse", self.browse.path))).clicked() {
                self.ren.folder = self.browse.path.clone();
            }
            theme::checkbox(ui, &mut self.ren.recursive, t("Incluir subcarpetas", "Include subfolders"));
            theme::form_row(ui, &pal, t("Filtro", "Filter"), 64.0, |ui| {
                theme::text_field(ui, &mut self.ren.filter, t("jpg, png o un texto", "jpg, png or some text"), ui.available_width(), false);
            });
            ui.horizontal(|ui| {
                if self.ren.loading {
                    ui.add(egui::Spinner::new().size(14.0));
                } else if theme::tool_button(ui, &pal, "refresh-cw", t("Cargar archivos", "Load files"), "").clicked() {
                    self.load_rename_files();
                }
            });
        });
        // The rules.
        theme::section_title(ui, &pal, t("Reglas (en orden)", "Rules (in order)"));
        let mut rules = self.settings.rename_rules.clone();
        let mut remove = None;
        let mut swap = None;
        let n = rules.len();
        for (i, item) in rules.iter_mut().enumerate() {
            theme::section_frame(&pal).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    theme::checkbox(ui, &mut item.on, "");
                    crate::icons::paint(ui, item.rule.icon(), egui::Rect::from_min_size(ui.cursor().min + Vec2::new(0.0, 4.0), Vec2::splat(14.0)), pal.accent);
                    ui.add_space(18.0);
                    ui.label(egui::RichText::new(item.rule.title()).font(theme::semibold(12.0)).color(pal.ink));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::icon_button(ui, &pal, "x", 20.0, false, t("Quitar regla", "Remove rule")).clicked() {
                            remove = Some(i);
                        }
                        if i + 1 < n && theme::icon_button(ui, &pal, "arrow-down", 20.0, false, t("Bajar", "Down")).clicked() {
                            swap = Some((i, i + 1));
                        }
                        if i > 0 && theme::icon_button(ui, &pal, "arrow-up", 20.0, false, t("Subir", "Up")).clicked() {
                            swap = Some((i, i - 1));
                        }
                    });
                });
                if item.on {
                    Self::rule_editor(ui, &pal, &mut item.rule);
                }
            });
            ui.add_space(4.0);
        }
        if let Some(i) = remove {
            rules.remove(i);
        }
        if let Some((a, b)) = swap {
            rules.swap(a, b);
        }
        let add = theme::tool_button(ui, &pal, "plus", t("Añadir regla", "Add rule"), "");
        egui::Popup::menu(&add).show(|ui| {
            for r in Rule::samples() {
                if ui.button(r.title()).clicked() {
                    rules.push(RuleItem { on: true, rule: r });
                }
            }
        });
        if rules != self.settings.rename_rules {
            self.settings.rename_rules = rules;
            self.save();
        }
    }

    fn refresh_plan(&mut self) {
        let key = format!("{:?}|{}|{:?}|{}", self.settings.rename_rules, self.ren.filter, self.ren.loaded, self.ren.files.len());
        if key == self.ren.plan_key && !self.ren.plan.is_empty() || (key == self.ren.plan_key && self.ren.files.is_empty()) {
            return;
        }
        if self.ren.running.is_some() {
            return;
        }
        let files: Vec<(String, i64)> = self.ren.files.iter().filter(|(p, _)| matches_filter(p.rsplit('/').next().unwrap_or(p), &self.ren.filter)).cloned().collect();
        self.ren.plan = crate::rename::plan(&files, &self.settings.rename_rules, &self.ren.others);
        self.ren.plan_key = key;
    }

    pub fn rename_view(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        if self.ren.loaded.as_ref() != Some(&self.rename_key()) && !self.ren.loading && self.rc.is_some() && !self.ren.remote.is_empty() && self.ren.running.is_none() {
            self.load_rename_files();
        }
        self.refresh_plan();
        let rect = ui.max_rect();
        theme::card(ui, &pal, rect, 14.0, |ui| {
            let changing = self.ren.plan.iter().filter(|p| p.status == Status::Ok).count();
            let clashes = self.ren.plan.iter().filter(|p| p.status == Status::Clash || p.status == Status::Invalid).count();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(t("Vista previa", "Preview")).font(theme::semibold(15.0)).color(pal.ink));
                ui.label(egui::RichText::new(format!("{} · {}", crate::fmtx::files(self.ren.plan.len()), ts(format!("{} cambian", crate::fmtx::count(changing)), format!("{} change", crate::fmtx::count(changing))))).size(12.0).color(pal.muted));
                if clashes > 0 {
                    ui.label(egui::RichText::new(ts(format!("{clashes} con conflicto (se saltan)"), format!("{clashes} clash (skipped)"))).size(12.0).color(pal.danger));
                }
            });
            if let Some(e) = &self.ren.error {
                ui.label(egui::RichText::new(e).size(12.0).color(pal.danger));
            }
            ui.add_space(6.0);
            if self.ren.loading {
                ui.add_space(20.0);
                ui.vertical_centered(|ui| ui.add(egui::Spinner::new().size(20.0)));
                return;
            }
            if self.ren.plan.is_empty() {
                ui.add_space(20.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(if self.settings.drives.is_empty() { t("Añade un disco para renombrar sus archivos.", "Add a disk to rename its files.") } else { t("No hay archivos que renombrar aquí.", "There are no files to rename here.") }).color(pal.muted));
                });
                return;
            }
            let w = ui.available_width();
            let half = (w - 40.0) / 2.0;
            let plan = self.ren.plan.clone();
            egui::ScrollArea::vertical().id_salt("rplan").auto_shrink([false, false]).show_rows(ui, 26.0, plan.len(), |ui, range| {
                for i in range {
                    let it = &plan[i];
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, CornerRadius::same(5), pal.hover);
                    }
                    let (col, dot) = match (&it.done, it.status) {
                        (Some(Ok(())), _) => (pal.ok, pal.ok),
                        (Some(Err(_)), _) => (pal.danger, pal.danger),
                        (None, Status::Ok) => (pal.ink, pal.accent),
                        (None, Status::Same) => (pal.muted, pal.faint),
                        (None, _) => (pal.danger, pal.danger),
                    };
                    ui.painter().circle_filled(Pos2::new(r.left() + 8.0, r.center().y), 3.5, dot);
                    let old = if it.dir.is_empty() { it.old.clone() } else { format!("{}/{}", it.dir, it.old) };
                    ui.painter().text(Pos2::new(r.left() + 20.0, r.center().y), Align2::LEFT_CENTER, clip(&old, half - 24.0), FontId::proportional(12.0), pal.muted);
                    ui.painter().text(Pos2::new(r.left() + half + 6.0, r.center().y), Align2::LEFT_CENTER, "→", FontId::proportional(12.0), pal.faint);
                    ui.painter().text(Pos2::new(r.left() + half + 26.0, r.center().y), Align2::LEFT_CENTER, clip(&it.new, half - 10.0), FontId::proportional(12.5), col);
                    if let Some(Err(e)) = &it.done {
                        resp.on_hover_text(e);
                    } else if it.status == Status::Clash {
                        resp.on_hover_text(t("Otro archivo de la carpeta tiene o tendría este nombre", "Another file in the folder has or would get this name"));
                    }
                }
            });
        });
    }

    pub fn rename_inspector(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        ui.label(egui::RichText::new(t("Renombrar en masa", "Bulk rename")).font(theme::semibold(14.0)).color(pal.ink));
        ui.add_space(4.0);
        let changing = self.ren.plan.iter().filter(|p| p.status == Status::Ok).count();
        theme::section(ui, &pal, "apply", t("Aplicar", "Apply"), t("Los nombres cambian en la nube misma, sin descargar nada. Los conflictos se saltan.", "Names change in the cloud itself, without downloading anything. Clashes are skipped."), |ui| {
            match self.ren.running {
                Some((done, total)) => {
                    ui.label(egui::RichText::new(ts(format!("Renombrando {done}/{total}…"), format!("Renaming {done}/{total}…"))).size(12.5).color(pal.ink));
                    theme::bar(ui, &pal, ui.available_width(), done as f32 / total.max(1) as f32, pal.accent);
                }
                None => {
                    let label = ts(format!("Renombrar {} archivos", crate::fmtx::count(changing)), format!("Rename {} files", crate::fmtx::count(changing)));
                    if theme::primary_button(ui, &pal, &label, changing > 0 && self.rc.is_some()).clicked() {
                        self.confirm = Some(Confirm { title: ts(format!("¿Renombrar {changing} archivos?"), format!("Rename {changing} files?")), body: t("Podrás deshacerlo después con «Deshacer el último renombrado».", "You can undo it afterwards with «Undo the last rename».").into(), button: t("Renombrar", "Rename").into(), danger: false, action: ConfirmAction::Rename });
                    }
                    if !self.ren.undo.is_empty() && theme::tool_button(ui, &pal, "undo-2", t("Deshacer el último renombrado", "Undo the last rename"), "").clicked() {
                        self.undo_rename();
                    }
                }
            }
        });
        theme::section(ui, &pal, "tips", t("Ejemplos", "Examples"), "", |ui| {
            for (a, b) in [
                (t("IMG_0042.JPG → Viaje 001.jpg", "IMG_0042.JPG → Trip 001.jpg"), t("Reemplazar «IMG_» por «Viaje», Numerar al final, Extensión abc.", "Replace «IMG_» with «Trip», Number at the end, Extension abc.")),
                (t("informe final.docx → 2026-12-12 informe final.docx", "final report.docx → 2026-12-12 final report.docx"), t("Fecha al principio con AAAA-MM-DD.", "Date at the start with YYYY-MM-DD.")),
                (t("Canción  Nº 5.mp3 → Cancion_N_5.mp3", "Song  No 5.mp3 → Song_No_5.mp3"), t("Limpiar: quitar acentos y espacios por «_».", "Clean up: remove accents and spaces as «_».")),
            ] {
                ui.label(egui::RichText::new(a).size(11.5).color(pal.ink));
                ui.label(egui::RichText::new(b).size(11.0).color(pal.muted));
                ui.add_space(3.0);
            }
        });
        let _ = Color32::TRANSPARENT;
    }

    pub fn apply_rename(&mut self) {
        let Some(fs) = self.drive(&self.ren.remote).map(|d| d.fs()) else { return };
        let jobs = crate::rename::jobs(&self.ren.plan);
        if jobs.is_empty() {
            return;
        }
        self.ren.running = Some((0, jobs.len()));
        self.work(move |rc, tx| {
            let tx2 = tx.clone();
            let undo = crate::rename::execute(&rc, &fs, &jobs, &mut |i, r| tx2.send(Msg::RenameStep(i, r)));
            tx.send(Msg::RenameDone(undo));
        });
    }

    fn undo_rename(&mut self) {
        let undo = std::mem::take(&mut self.ren.undo);
        let n = undo.len();
        self.work(move |rc, tx| {
            let errors = crate::rename::undo(&rc, &undo);
            let res = if errors == 0 { Ok(ts(format!("Deshecho: {n} nombres restaurados"), format!("Undone: {n} names restored"))) } else { Err(ts(format!("{errors} nombres no se pudieron restaurar"), format!("{errors} names couldn't be restored"))) };
            tx.send(Msg::OpDone { refresh: false, result: res });
        });
        self.ren.loaded = None;
    }
}

/// Cuts a text to fit `width` points (roughly), with «…».
fn clip(s: &str, width: f32) -> String {
    let max = (width / 6.6).max(6.0) as usize;
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let tail: String = s.chars().rev().take(max - 1).collect::<Vec<_>>().into_iter().rev().collect();
        format!("…{tail}")
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn filters() {
        assert!(super::matches_filter("Foto.JPG", "jpg, png"));
        assert!(super::matches_filter("a.png", "*.png"));
        assert!(!super::matches_filter("a.gif", "jpg"));
        assert!(super::matches_filter("informe final.pdf", "informe"));
    }
}
