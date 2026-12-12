//! Sincronizar: pairs of folders (A and B, on any disk or on this computer), compared file by
//! file (only in A, only in B, different, identical) and kept alike both ways, as a mirror or by
//! copying what is new.

use crate::app::{App, Confirm, ConfirmAction};
use crate::i18n::{t, ts};
use crate::syncpairs::{Conflict, Diff, Side, SyncMode, SyncPair};
use crate::theme::{self, Tip};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};

fn diff_color(d: Diff, pal: &theme::Pal) -> Color32 {
    match d {
        Diff::Same => pal.ok,
        Diff::OnlyA => pal.accent,
        Diff::OnlyB => Color32::from_rgb(0xAF, 0x7B, 0xFF),
        Diff::Differ => pal.warn,
        Diff::Error => pal.danger,
    }
}

impl App {
    fn side_editor(&mut self, ui: &mut egui::Ui, which: char, side: &mut Side) {
        let pal = self.pal;
        let drives: Vec<(String, String)> = self.settings.drives.iter().map(|d| (d.remote.clone(), d.label.clone())).collect();
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 10.0, if which == 'A' { pal.accent } else { Color32::from_rgb(0xAF, 0x7B, 0xFF) });
            ui.painter().text(r.center(), Align2::CENTER_CENTER, which.to_string(), theme::semibold(11.5), Color32::WHITE);
            let shown = if side.remote.is_empty() { t("Este equipo", "This computer").to_string() } else { drives.iter().find(|(r, _)| *r == side.remote).map(|(_, l)| l.clone()).unwrap_or_else(|| side.remote.clone()) };
            theme::combo(("side", which)).selected_text(shown).width(ui.available_width()).show_ui(ui, |ui| {
                ui.selectable_value(&mut side.remote, String::new(), t("Este equipo", "This computer"));
                for (r, l) in &drives {
                    ui.selectable_value(&mut side.remote, r.clone(), l);
                }
            });
        });
        ui.horizontal(|ui| {
            ui.add_space(26.0);
            let hint = if side.remote.is_empty() { t("Carpeta de este equipo", "A folder of this computer") } else { t("Carpeta (vacío: todo el disco)", "Folder (empty: the whole disk)") };
            let w = if side.remote.is_empty() { ui.available_width() - 70.0 } else { ui.available_width() };
            theme::text_field(ui, &mut side.path, hint, w, false);
            if side.remote.is_empty() && ui.button(t("Elegir…", "Choose…")).clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                    side.path = p.display().to_string();
                }
            }
        });
    }

    pub fn sync_options(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        // The pairs.
        theme::section_title(ui, &pal, t("Pares de carpetas", "Folder pairs"));
        let mut pick = None;
        for (i, p) in self.settings.pairs.iter().enumerate() {
            let on = i == self.sync.selected;
            let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::click());
            if on {
                ui.painter().rect_filled(r, CornerRadius::same(8), pal.sel);
            } else if resp.hovered() {
                ui.painter().rect_filled(r, CornerRadius::same(8), pal.hover);
            }
            crate::icons::paint(ui, if p.mode == SyncMode::TwoWay { "arrow-right-left" } else { "arrow-right" }, Rect::from_center_size(Pos2::new(r.left() + 16.0, r.center().y), Vec2::splat(15.0)), pal.accent);
            ui.painter().text(Pos2::new(r.left() + 32.0, r.top() + 13.0), Align2::LEFT_CENTER, &p.name, FontId::proportional(13.0), pal.ink);
            let sub = if p.last_run > 0 { ts(format!("{} · {}", p.mode.label(), crate::fmtx::ago(p.last_run)), format!("{} · {}", p.mode.label(), crate::fmtx::ago(p.last_run))) } else { p.mode.label().to_string() };
            ui.painter().text(Pos2::new(r.left() + 32.0, r.top() + 28.0), Align2::LEFT_CENTER, sub, FontId::proportional(11.0), pal.muted);
            if resp.clicked() {
                pick = Some(i);
            }
        }
        if let Some(i) = pick {
            if self.sync.selected != i {
                self.sync.selected = i;
                self.sync.results.clear();
                self.sync.compared = None;
            }
        }
        if theme::tool_button(ui, &pal, "plus", t("Nuevo par", "New pair"), t("Dos carpetas que quieres mantener iguales", "Two folders you want to keep alike")).clicked() {
            let first = self.settings.drives.first().map(|d| d.remote.clone()).unwrap_or_default();
            let n = self.settings.pairs.len() + 1;
            self.settings.pairs.push(SyncPair { name: ts(format!("Par {n}"), format!("Pair {n}")), a: Side { remote: String::new(), path: String::new() }, b: Side { remote: first, path: String::new() }, ..Default::default() });
            self.sync.selected = self.settings.pairs.len() - 1;
            self.sync.results.clear();
            self.sync.compared = None;
            self.save();
        }
        let i = self.sync.selected;
        let Some(mut pair) = self.settings.pairs.get(i).cloned() else {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(t("Crea un par: la carpeta A y la carpeta B, de cualquier nube o de este equipo.", "Make a pair: folder A and folder B, from any cloud or this computer.")).size(12.0).color(pal.muted));
            return;
        };
        let before = pair.clone();
        ui.add_space(6.0);
        theme::section(ui, &pal, "pair", t("Carpetas", "Folders"), t("A y B pueden estar en cualquier disco de YA! Box o en este equipo.", "A and B can be on any YA! Box disk or on this computer."), |ui| {
            theme::form_row(ui, &pal, t("Nombre", "Name"), 64.0, |ui| {
                theme::text_field(ui, &mut pair.name, "", ui.available_width(), false);
            });
            ui.add_space(4.0);
            let mut a = pair.a.clone();
            self.side_editor(ui, 'A', &mut a);
            ui.add_space(4.0);
            let mut b = pair.b.clone();
            self.side_editor(ui, 'B', &mut b);
            if a != pair.a || b != pair.b {
                pair.ready = false;
            }
            pair.a = a;
            pair.b = b;
        });
        theme::section(ui, &pal, "how", t("Cómo", "How"), pair.mode.help(), |ui| {
            theme::segmented(ui, &pal, &mut pair.mode, &[(SyncMode::TwoWay, SyncMode::TwoWay.label()), (SyncMode::Mirror, SyncMode::Mirror.label()), (SyncMode::Copy, SyncMode::Copy.label())], ui.available_width());
            ui.label(egui::RichText::new(pair.mode.help()).size(11.0).color(pal.muted));
            if pair.mode == SyncMode::TwoWay {
                theme::form_row_tip(ui, &pal, t("Conflictos", "Conflicts"), 80.0, t("Si un archivo cambió en A y en B desde la última vez", "When a file changed in both A and B since last time"), |ui| {
                    theme::combo("conflict").selected_text(pair.conflict.label()).width(ui.available_width()).show_ui(ui, |ui| {
                        for c in Conflict::ALL {
                            ui.selectable_value(&mut pair.conflict, c, c.label());
                        }
                    });
                });
            }
            theme::checkbox(ui, &mut pair.checksum, t("Comparar también el contenido", "Compare contents too")).tip(t("Además del tamaño y la fecha, compara las huellas de los archivos (más lento si hay que descargarlos)", "Besides size and date, compares the files' fingerprints (slower if they must be downloaded)"));
            theme::checkbox(ui, &mut self.sync.dry_run, t("Simular (no cambia nada)", "Dry run (changes nothing)"));
        });
        ui.add_space(6.0);
        let running = self.sync.running.clone();
        ui.horizontal(|ui| {
            if let Some(s) = &running {
                ui.add(egui::Spinner::new().size(14.0));
                ui.label(egui::RichText::new(s).size(12.0).color(pal.muted));
                if ui.button(t("Detener", "Stop")).clicked() {
                    self.sync.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            } else {
                if theme::tool_button(ui, &pal, "scan-search", t("Comparar", "Compare"), t("Muestra qué hay solo en A, solo en B y qué es distinto", "Shows what is only in A, only in B and what differs")).clicked() {
                    self.settings.pairs[i] = pair.clone();
                    self.compare_pair(i);
                }
                if theme::primary_button(ui, &pal, t("Sincronizar", "Sync"), pair.a.is_set() && pair.b.is_set()).clicked() {
                    self.settings.pairs[i] = pair.clone();
                    let first = !pair.ready && pair.mode == SyncMode::TwoWay;
                    let body = match pair.mode {
                        SyncMode::TwoWay if first => t("Es la primera vez: se unen las dos carpetas (lo que falta en una pasa a la otra; si un archivo es distinto, se resuelve como elegiste). Después solo se mueve lo que cambie.", "It's the first time: both folders are merged (what one lacks goes to the other; a file that differs is resolved as you chose). Afterwards only what changes moves."),
                        SyncMode::TwoWay => t("Lo nuevo, cambiado o borrado en cada carpeta pasa a la otra.", "What is new, changed or deleted in each folder goes to the other."),
                        SyncMode::Mirror => t("B quedará exactamente igual que A: lo que no esté en A se borrará de B.", "B will end up exactly like A: what isn't in A will be deleted from B."),
                        SyncMode::Copy => t("Se copia a B lo nuevo o cambiado en A. No se borra nada.", "What is new or changed in A is copied to B. Nothing is deleted."),
                    };
                    self.confirm = Some(Confirm { title: ts(format!("¿Sincronizar «{}»?", pair.name), format!("Sync «{}»?", pair.name)), body: body.into(), button: t("Sincronizar", "Sync").into(), danger: pair.mode == SyncMode::Mirror, action: ConfirmAction::Sync(i) });
                }
            }
        });
        if let Some(e) = &self.sync.error {
            ui.label(egui::RichText::new(e).size(11.5).color(pal.danger));
        }
        ui.add_space(8.0);
        if theme::tool_button(ui, &pal, "trash-2", t("Borrar este par", "Delete this pair"), t("Solo olvida el par; no toca las carpetas", "Only forgets the pair; the folders aren't touched")).clicked() {
            self.settings.pairs.remove(i);
            self.sync.selected = 0;
            self.sync.results.clear();
            self.sync.compared = None;
            self.save();
            return;
        }
        if pair != before {
            if let Some(slot) = self.settings.pairs.get_mut(i) {
                *slot = pair;
            }
            self.save();
        }
    }

    pub fn sync_view(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let rect = ui.max_rect();
        let pair = self.settings.pairs.get(self.sync.selected).cloned();
        theme::card(ui, &pal, rect, 14.0, |ui| {
            let Some(pair) = pair else {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                    crate::icons::paint(ui, "arrow-right-left", r, pal.faint);
                    ui.label(egui::RichText::new(t("Compara y sincroniza carpetas", "Compare and sync folders")).font(theme::semibold(16.0)).color(pal.ink));
                    ui.label(egui::RichText::new(t("Crea un par a la izquierda: dos carpetas de cualquier nube o de este equipo. YA! Box te muestra en qué se diferencian y las mantiene iguales, en dos vías o en una.", "Make a pair on the left: two folders from any cloud or this computer. YA! Box shows how they differ and keeps them alike, both ways or one way.")).size(12.5).color(pal.muted));
                });
                return;
            };
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&pair.name).font(theme::semibold(15.0)).color(pal.ink));
                ui.label(egui::RichText::new(format!("A: {}   ·   B: {}", pair.a.fs(), pair.b.fs())).size(11.5).color(pal.muted));
            });
            if !pair.last_result.is_empty() {
                ui.label(egui::RichText::new(ts(format!("Última vez: {} ({})", pair.last_result, crate::fmtx::ago(pair.last_run)), format!("Last time: {} ({})", pair.last_result, crate::fmtx::ago(pair.last_run)))).size(11.0).color(pal.muted));
            }
            ui.add_space(8.0);
            if self.sync.compared != Some(self.sync.selected) {
                ui.add_space(20.0);
                ui.vertical_centered(|ui| {
                    if self.sync.running.is_some() {
                        ui.add(egui::Spinner::new().size(22.0));
                    } else {
                        ui.label(egui::RichText::new(t("Pulsa Comparar para ver las diferencias.", "Press Compare to see the differences.")).color(pal.muted));
                    }
                });
                return;
            }
            // The counts, each one a filter.
            let kinds = [Diff::OnlyA, Diff::OnlyB, Diff::Differ, Diff::Same, Diff::Error];
            ui.horizontal_wrapped(|ui| {
                let all = self.sync.results.len();
                let on = self.sync.filter.is_none();
                if chip(ui, &pal, &ts(format!("Todo {all}"), format!("All {all}")), pal.muted, on).clicked() {
                    self.sync.filter = None;
                }
                for k in kinds {
                    let n = self.sync.results.iter().filter(|r| r.0 == k).count();
                    if n == 0 {
                        continue;
                    }
                    let on = self.sync.filter == Some(k);
                    if chip(ui, &pal, &format!("{} {n}", k.label()), diff_color(k, &pal), on).clicked() {
                        self.sync.filter = Some(k);
                    }
                }
            });
            ui.add_space(6.0);
            let rows: Vec<(Diff, String)> = self.sync.results.iter().filter(|r| self.sync.filter.map(|f| f == r.0).unwrap_or(true)).cloned().collect();
            if rows.is_empty() {
                ui.label(egui::RichText::new(t("Las dos carpetas están vacías.", "Both folders are empty.")).color(pal.muted));
                return;
            }
            let w = ui.available_width();
            egui::ScrollArea::vertical().id_salt("diffs").auto_shrink([false, false]).show_rows(ui, 26.0, rows.len(), |ui, range| {
                for i in range {
                    let (d, path) = &rows[i];
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, CornerRadius::same(5), pal.hover);
                    }
                    let c = diff_color(*d, &pal);
                    let tag = Rect::from_min_size(Pos2::new(r.left() + 4.0, r.center().y - 9.0), Vec2::new(86.0, 18.0));
                    ui.painter().rect_filled(tag, CornerRadius::same(9), theme::mix(pal.card, c, 0.22));
                    ui.painter().text(tag.center(), Align2::CENTER_CENTER, d.label(), FontId::proportional(11.0), c);
                    ui.painter().text(Pos2::new(tag.right() + 10.0, r.center().y), Align2::LEFT_CENTER, path, FontId::proportional(12.5), pal.ink);
                }
            });
        });
    }

    pub fn sync_inspector(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        ui.label(egui::RichText::new(t("Comparar y sincronizar", "Compare and sync")).font(theme::semibold(14.0)).color(pal.ink));
        ui.add_space(4.0);
        if self.sync.compared == Some(self.sync.selected) && !self.sync.results.is_empty() {
            theme::section(ui, &pal, "sum", t("Resumen", "Summary"), "", |ui| {
                for k in [Diff::OnlyA, Diff::OnlyB, Diff::Differ, Diff::Same, Diff::Error] {
                    let n = self.sync.results.iter().filter(|r| r.0 == k).count();
                    theme::form_row(ui, &pal, k.label(), 120.0, |ui| {
                        ui.painter().circle_filled(ui.cursor().min + Vec2::new(4.0, 12.0), 4.0, diff_color(k, &pal));
                        ui.add_space(12.0);
                        ui.label(egui::RichText::new(crate::fmtx::count(n)).size(12.5).color(pal.ink));
                    });
                }
            });
        }
        theme::section(ui, &pal, "modes", t("Los modos", "The modes"), "", |ui| {
            for m in [SyncMode::TwoWay, SyncMode::Mirror, SyncMode::Copy] {
                ui.label(egui::RichText::new(m.label()).font(theme::semibold(12.0)).color(pal.ink));
                ui.label(egui::RichText::new(m.help()).size(11.0).color(pal.muted));
                ui.add_space(3.0);
            }
        });
        self.engine_card(ui);
    }
}

/// A rounded filter chip with a coloured dot.
fn chip(ui: &mut egui::Ui, pal: &theme::Pal, text: &str, color: Color32, on: bool) -> egui::Response {
    let g = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(12.0), pal.ink);
    let (r, resp) = ui.allocate_exact_size(Vec2::new(g.size().x + 30.0, 24.0), Sense::click());
    let fill = if on { pal.sel } else if resp.hovered() { pal.hover } else { Color32::TRANSPARENT };
    ui.painter().rect_filled(r, CornerRadius::same(12), fill);
    ui.painter().rect_stroke(r, CornerRadius::same(12), Stroke::new(1.0, if on { pal.faint } else { pal.line }), egui::StrokeKind::Inside);
    ui.painter().circle_filled(Pos2::new(r.left() + 12.0, r.center().y), 4.0, color);
    ui.painter().galley(Pos2::new(r.left() + 21.0, r.center().y - g.size().y / 2.0), g, pal.ink);
    resp
}

pub fn filter_chip(ui: &mut egui::Ui, pal: &theme::Pal, text: &str, on: bool) -> egui::Response {
    chip(ui, pal, text, if on { pal.accent } else { pal.faint }, on)
}
