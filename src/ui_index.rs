//! Índice: every disk's list of files kept on this computer, searched instantly by name, path
//! or (when kept) the text inside documents, with the disk mounted or not; and what each disk's
//! index holds.

use crate::app::{App, Mode};
use crate::i18n::{t, ts};
use crate::index::{kind_of, DriveIndex, FileKind};
use crate::theme::{self, Tip};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Vec2};

impl App {
    fn run_search(&mut self) {
        let key = format!("{}|{:?}|{}|{}", self.index_ui.query, self.index_ui.kind, self.index_ui.in_text, self.indexes.values().map(|i| i.indexed_at).sum::<i64>());
        if key == self.index_ui.key {
            return;
        }
        let included: Vec<&DriveIndex> = self.indexes.values().filter(|ix| self.drive(&ix.remote).map(|d| d.indexed).unwrap_or(false)).collect();
        let (hits, total) = crate::index::search(&included, &self.index_ui.query, self.index_ui.kind, self.index_ui.in_text, 400);
        self.index_ui.hits = hits;
        self.index_ui.total = total;
        self.index_ui.key = key;
        self.index_ui.selected = None;
    }

    pub fn index_options(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        theme::section(ui, &pal, "disks", t("Discos indexados", "Indexed disks"), t("Cada disco guarda aquí la lista de sus archivos; se actualiza cuando lo pides (y tras renombrar).", "Each disk keeps its list of files here; it updates when you ask (and after renaming)."), |ui| {
            if self.settings.drives.is_empty() {
                ui.label(egui::RichText::new(t("Añade un disco primero.", "Add a disk first.")).size(12.0).color(pal.muted));
            }
            for d in self.settings.drives.clone() {
                let busy = self.index_ui.busy.get(&d.remote).cloned();
                let info = self.indexes.get(&d.remote).map(|i| (i.files, i.indexed_at));
                ui.horizontal(|ui| {
                    let (c, icon) = crate::providers::look(&d.provider, &d.backend);
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                    theme::provider_tile(ui.painter(), ui.ctx(), r, Color32::from_rgb(c[0], c[1], c[2]), icon);
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(&d.label).size(12.5).color(pal.ink));
                        let sub = match (&busy, info) {
                            (Some(b), _) => b.clone(),
                            (None, Some((n, at))) => ts(format!("{} archivos · {}", crate::fmtx::count(n), crate::fmtx::ago(at)), format!("{} files · {}", crate::fmtx::count(n), crate::fmtx::ago(at))),
                            (None, None) => t("Sin indexar", "Not indexed").into(),
                        };
                        ui.label(egui::RichText::new(sub).size(11.0).color(pal.muted));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if busy.is_some() {
                            if theme::icon_button(ui, &pal, "x", 22.0, false, t("Detener", "Stop")).clicked() {
                                if let Some(c) = self.index_ui.cancel.get(&d.remote) {
                                    c.store(true, std::sync::atomic::Ordering::Relaxed);
                                }
                            }
                            ui.add(egui::Spinner::new().size(14.0));
                        } else if theme::icon_button(ui, &pal, "refresh-cw", 22.0, false, t("Indexar ahora", "Index now")).clicked() {
                            self.start_index(&d.remote);
                        }
                    });
                });
                ui.add_space(2.0);
            }
            if !self.settings.drives.is_empty() && theme::tool_button(ui, &pal, "scan-search", t("Indexar todo", "Index everything"), "").clicked() {
                for d in self.settings.drives.clone() {
                    self.start_index(&d.remote);
                }
            }
        });
        let before = (self.settings.index_text, self.settings.index_text_kb);
        theme::section(ui, &pal, "content", t("Contenido", "Contents"), t("Guarda también el texto de los documentos (txt, md, Word, PowerPoint, Excel, LibreOffice, RTF, código…) para buscar por lo que dicen. Descarga cada documento una vez, hasta el tamaño elegido.", "Also keeps the text of documents (txt, md, Word, PowerPoint, Excel, LibreOffice, RTF, code…) to search by what they say. Downloads each document once, up to the chosen size."), |ui| {
            theme::checkbox(ui, &mut self.settings.index_text, t("Indexar el texto de los documentos", "Index the text of documents"));
            ui.add_enabled_ui(self.settings.index_text, |ui| {
                theme::form_row(ui, &pal, t("Hasta", "Up to"), 60.0, |ui| {
                    ui.add(egui::DragValue::new(&mut self.settings.index_text_kb).range(16..=20_480).suffix(" KB"));
                });
            });
        });
        if before != (self.settings.index_text, self.settings.index_text_kb) {
            self.save();
        }
        theme::section(ui, &pal, "kinds", t("Tipo", "Kind"), "", |ui| {
            ui.horizontal_wrapped(|ui| {
                for k in FileKind::FILTERS {
                    let on = self.index_ui.kind == k;
                    if crate::ui_sync::filter_chip(ui, &pal, FileKind::label(k), on).clicked() {
                        self.index_ui.kind = k;
                    }
                }
            });
            theme::checkbox(ui, &mut self.index_ui.in_text, t("Buscar también dentro de los documentos", "Search inside documents too"));
        });
    }

    pub fn index_view(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        self.run_search();
        let rect = ui.max_rect();
        theme::card(ui, &pal, rect, 14.0, |ui| {
            // The big search field.
            let (sr, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::hover());
            theme::capsule_track(ui.painter(), sr, &pal);
            crate::icons::paint(ui, "search", Rect::from_center_size(Pos2::new(sr.left() + 20.0, sr.center().y), Vec2::splat(16.0)), pal.muted);
            let inner = Rect::from_min_max(Pos2::new(sr.left() + 38.0, sr.top() + 8.0), Pos2::new(sr.right() - 14.0, sr.bottom() - 6.0));
            let resp = ui.put(inner, egui::TextEdit::singleline(&mut self.index_ui.query).hint_text(t("Busca por nombre, carpeta o contenido en todos tus discos", "Search by name, folder or contents on all your disks")).frame(egui::Frame::NONE).font(FontId::proportional(15.0)).margin(egui::Margin::ZERO));
            if resp.changed() {
                self.top_search = self.index_ui.query.clone();
            }
            ui.add_space(8.0);
            if self.indexes.is_empty() {
                ui.add_space(24.0);
                ui.vertical_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                    crate::icons::paint(ui, "scan-search", r, pal.faint);
                    ui.label(egui::RichText::new(t("Indexa tus discos", "Index your disks")).font(theme::semibold(16.0)).color(pal.ink));
                    ui.label(egui::RichText::new(t("Pulsa «Indexar todo» a la izquierda. Después encontrarás cualquier archivo al instante, aunque el disco no esté montado o no tengas conexión.", "Press «Index everything» on the left. Then you'll find any file instantly, even with the disk not mounted or offline.")).size(12.5).color(pal.muted));
                });
                return;
            }
            ui.label(egui::RichText::new(ts(format!("{} resultados", crate::fmtx::count(self.index_ui.total)), format!("{} results", crate::fmtx::count(self.index_ui.total)))).size(12.0).color(pal.muted));
            ui.add_space(4.0);
            let hits = self.index_ui.hits.clone();
            let w = ui.available_width();
            let mut pick = None;
            egui::ScrollArea::vertical().id_salt("hits").auto_shrink([false, false]).show_rows(ui, 44.0, hits.len(), |ui, range| {
                for i in range {
                    let h = &hits[i];
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 44.0), Sense::click());
                    let on = self.index_ui.selected == Some(i);
                    if on {
                        ui.painter().rect_filled(r, CornerRadius::same(7), pal.sel);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(r, CornerRadius::same(7), pal.hover);
                    }
                    let k = kind_of(h.entry.name(), h.entry.d);
                    crate::icons::paint(ui, k.icon(), Rect::from_center_size(Pos2::new(r.left() + 18.0, r.center().y), Vec2::splat(18.0)), if h.entry.d { pal.accent } else { pal.muted });
                    ui.painter().text(Pos2::new(r.left() + 38.0, r.top() + 13.0), Align2::LEFT_CENTER, h.entry.name(), FontId::proportional(13.0), pal.ink);
                    let sub = match &h.snippet {
                        Some(s) => s.clone(),
                        None => format!("{} · {}", h.label, h.entry.dir()),
                    };
                    ui.painter().text(Pos2::new(r.left() + 38.0, r.top() + 31.0), Align2::LEFT_CENTER, clip(&sub, w - 260.0), FontId::proportional(11.5), pal.muted);
                    if !h.entry.d {
                        ui.painter().text(Pos2::new(r.right() - 120.0, r.center().y), Align2::RIGHT_CENTER, crate::fmtx::size(h.entry.s), FontId::proportional(11.5), pal.muted);
                    }
                    ui.painter().text(Pos2::new(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, crate::fmtx::date(h.entry.t), FontId::proportional(11.0), pal.muted);
                    if resp.clicked() {
                        pick = Some(i);
                    }
                    if resp.double_clicked() {
                        pick = Some(i);
                        self.reveal_hit(h.clone());
                    }
                }
            });
            if let Some(i) = pick {
                self.index_ui.selected = Some(i);
            }
        });
    }

    fn reveal_hit(&mut self, h: crate::index::Hit) {
        self.selected = Some(h.remote.clone());
        self.browse.remote = h.remote.clone();
        self.browse.path = if h.entry.d { h.entry.p.clone() } else { h.entry.dir().to_string() };
        self.mode = Mode::Browse;
        self.list_browse();
        if !h.entry.d {
            self.browse.selected.insert(h.entry.p.clone());
        }
    }

    pub fn index_inspector(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let hit = self.index_ui.selected.and_then(|i| self.index_ui.hits.get(i).cloned());
        let Some(h) = hit else {
            ui.label(egui::RichText::new(t("Índice", "Index")).font(theme::semibold(14.0)).color(pal.ink));
            let files: usize = self.indexes.values().map(|i| i.files).sum();
            let bytes: i64 = self.indexes.values().map(|i| i.bytes).sum();
            let texts: usize = self.indexes.values().map(|i| i.texts.len()).sum();
            theme::section(ui, &pal, "itotal", t("En total", "In total"), "", |ui| {
                theme::form_row(ui, &pal, t("Discos", "Disks"), 110.0, |ui| ui.label(crate::fmtx::count(self.indexes.len())));
                theme::form_row(ui, &pal, t("Archivos", "Files"), 110.0, |ui| ui.label(crate::fmtx::count(files)));
                theme::form_row(ui, &pal, t("Tamaño", "Size"), 110.0, |ui| ui.label(crate::fmtx::size(bytes)));
                theme::form_row(ui, &pal, t("Con texto", "With text"), 110.0, |ui| ui.label(crate::fmtx::count(texts)));
            });
            self.engine_card(ui);
            return;
        };
        let k = kind_of(h.entry.name(), h.entry.d);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
            crate::icons::paint(ui, k.icon(), r, pal.accent);
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(h.entry.name()).font(theme::semibold(13.5)).color(pal.ink));
                ui.label(egui::RichText::new(FileKind::label(Some(k))).size(11.5).color(pal.muted));
            });
        });
        theme::section(ui, &pal, "hinfo", t("Información", "Information"), "", |ui| {
            theme::form_row(ui, &pal, t("Disco", "Disk"), 80.0, |ui| ui.label(&h.label));
            theme::form_row(ui, &pal, t("Carpeta", "Folder"), 80.0, |ui| ui.label(if h.entry.dir().is_empty() { "/" } else { h.entry.dir() }));
            if !h.entry.d {
                theme::form_row(ui, &pal, t("Tamaño", "Size"), 80.0, |ui| ui.label(crate::fmtx::size(h.entry.s)));
            }
            theme::form_row(ui, &pal, t("Modificado", "Modified"), 80.0, |ui| ui.label(crate::fmtx::date(h.entry.t)));
            if !h.entry.h.is_empty() {
                theme::form_row(ui, &pal, t("Huella", "Fingerprint"), 80.0, |ui| ui.label(egui::RichText::new(&h.entry.h).monospace().size(10.5)));
            }
        });
        if let Some(s) = &h.snippet {
            theme::section(ui, &pal, "hsnip", t("Encontrado en el texto", "Found in the text"), "", |ui| {
                ui.label(egui::RichText::new(s).size(11.5).color(pal.muted));
            });
        }
        ui.horizontal_wrapped(|ui| {
            if theme::tool_button(ui, &pal, "folder-open", t("Mostrar en Explorar", "Show in Browse"), "").clicked() {
                self.reveal_hit(h.clone());
            }
            if self.is_mounted(&h.remote) && theme::tool_button(ui, &pal, "external-link", t("Abrir", "Open"), t("Lo abre con su programa desde el disco montado", "Opens it with its program from the mounted disk")).clicked() {
                self.open_mounted(&h.remote, &h.entry.p);
            }
            if theme::tool_button(ui, &pal, "copy", t("Copiar ruta", "Copy path"), "").clicked() {
                let path = match self.rt(&h.remote).mounted {
                    Some(mp) => format!("{}/{}", mp.trim_end_matches('/'), h.entry.p),
                    None => format!("{}:{}", h.remote, h.entry.p),
                };
                ui.ctx().copy_text(path);
            }
        })
        .response
        .tip("");
    }
}

fn clip(s: &str, width: f32) -> String {
    let max = (width / 6.4).max(8.0) as usize;
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let keep: String = s.chars().take(max - 1).collect();
        format!("{keep}…")
    }
}
