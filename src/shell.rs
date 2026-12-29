//! YA! Box's window, Pixelmator Pro's way as the YA! family arranges it: a slim top bar (in the
//! title bar on macOS) with the modes in a capsule, the chosen one in the accent colour; on the
//! left the disks' strip (one tile per disk, as Pixelmator shows its tools) and the options of the
//! mode in use on a floating card; the work in the middle; the inspector on the right. Every card
//! floats on the canvas with the same gap around it.

use crate::app::{App, ConfirmAction, Mode};
use crate::i18n::{t, tf};
use crate::model::Look;
use crate::theme::{self, capsule_knob, capsule_track, Pal, Tip};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::sync::atomic::Ordering;

pub const TOP_H: f32 = 40.0;
const LICENSE_ENGINE: &str = include_str!("../engine/rclone/COPYING");
const LICENSE_FUSE: &str = "Las cabeceras de la biblioteca FUSE de macFUSE (https://github.com/osxfuse/fuse) se usan al compilar el motor.\nThis program can be distributed under the terms of the GNU LGPLv2.";
const LICENSE_LUCIDE: &str = include_str!("../assets/icons/LICENSE-lucide.txt");
pub const LEFT_W: f32 = 290.0;
pub const RIGHT_W: f32 = 300.0;
pub const GAP: f32 = 10.0;

impl App {
    fn apply_look(&mut self, ctx: &egui::Context) {
        // The system's own appearance: the mounted disks' icons (Explorer, the desktop) and the
        // Dock's icon follow it.
        if let Some(system) = ctx.system_theme() {
            let dark = system == egui::Theme::Dark;
            let changed = theme::set_system_dark(dark);
            if changed && self.frame > 1 {
                self.refresh_desktop_icons();
            }
            // After eframe set its own (light) icon in the first frames, then at every change.
            #[cfg(target_os = "macos")]
            if self.frame == 3 || (changed && self.frame > 3) {
                crate::icons::set_dock_icon(dark);
            }
        }
        let dark = match self.settings.look {
            Look::Dark => true,
            Look::Light => false,
            Look::System => crate::app::system_dark(ctx),
        };
        if dark != self.dark || self.frame == 1 {
            self.dark = dark;
            self.pal = Pal::new(dark);
            theme::apply_style(ctx, &self.pal);
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let busy = self.rt.values().any(|r| r.busy.is_some()) || !self.index_ui.busy.is_empty() || self.sync.running.is_some() || self.dupes.running.is_some() || self.ren.running.is_some();
        let transferring = self.stats.as_ref().and_then(|s| s.get("transferring")).and_then(|a| a.as_array()).map(|a| !a.is_empty()).unwrap_or(false);
        // Less often when nothing is mounted or moving (the window then barely wakes up).
        let mounted = self.rt.values().any(|r| r.mounted.is_some());
        let every = if busy || transferring {
            1.0
        } else if mounted {
            4.0
        } else {
            10.0
        };
        if self.rc.is_some() && now - self.last_poll > every {
            self.last_poll = now;
            self.poll_mounts();
        }
        if self.rc.is_some() && self.frame > 10 && now - self.last_about > 300.0 {
            self.last_about = now;
            self.refresh_about_all();
        }
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(every));
    }

    fn screenshot_step(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot.clone() else { return };
        // Keeps drawing while unfocused.
        ctx.request_repaint();
        let now = ctx.input(|i| i.time);
        let started = *self.shot_started.get_or_insert(now);
        // Waits for the engine (a few seconds at most), then about 120 frames.
        let waiting = ((self.rc.is_none() && self.engine_error.is_none()) || (self.rc.is_some() && !self.caps_known) || self.busy_for_shot()) && now - started < 15.0;
        // A window opened for the picture (Ajustes, a wizard) fades in: it gets a second and 20
        // frames to finish.
        let settled = match self.shot_mode_frame {
            Some(f) => {
                let t = *self.shot_mode_time.get_or_insert(now);
                self.frame >= f + 20 && now - t >= 1.0
            }
            None => std::env::var("YABOX_SHOT_MODE").is_err() || self.engine_error.is_some() || now - started > 15.0,
        };
        let ready = (self.frame >= 120 || (now - started >= 4.0 && self.frame >= 10)) && !waiting && settled;
        if self.shot_requested && now - self.shot_asked_at > 3.0 {
            self.shot_requested = false;
        }
        if now - started > 60.0 {
            eprintln!("screenshot: no picture after 60 s");
            self.finish_engine_for_test();
            std::process::exit(1);
        }
        if ready && !self.shot_requested {
            self.shot_requested = true;
            self.shot_asked_at = now;
            let slot = self.shot_image.clone();
            let repaint = ctx.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                *slot.lock().unwrap() = Some(img);
                repaint.request_repaint();
            })));
        }
        let shot = self.shot_image.lock().unwrap().take();
        if let Some(img) = shot {
            let [w, h] = img.size;
            let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
            if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Err(e) = buf.save(&path) {
                    eprintln!("could not save screenshot: {e}");
                }
            }
            self.finish_engine_for_test();
            std::process::exit(0);
        }
    }

    /// A test picture leaves nothing running: the engine it started stops with it.
    fn finish_engine_for_test(&self) {
        if let Some(rc) = &self.rc {
            if self.engine_started_here && !self.any_mounted() {
                crate::engine::stop(rc);
            }
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let rect = ui.max_rect();
        // The empty bar moves the window (it is the title bar on macOS); a double click zooms it.
        let drag = ui.interact(rect, ui.scope_id().with("titlebar"), Sense::click_and_drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            let max = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
        }
        let lead = if cfg!(target_os = "macos") { 78.0 } else { 10.0 };
        let cy = rect.center().y;
        let ch = 26.0;
        // The drawer, YA! Design's: its icon shows or hides both panels (⇧⇥), and its chevron
        // lists everything that can be shown or hidden.
        let pr = Rect::from_min_size(Pos2::new(rect.left() + lead, cy - ch / 2.0), Vec2::new(60.0, ch));
        capsule_track(ui.painter(), pr, &pal);
        let split = pr.left() + 33.0;
        let dr = Rect::from_min_max(pr.min, Pos2::new(split, pr.bottom())).shrink(2.0);
        let dresp = ui.interact(dr, ui.scope_id().with("drawer"), Sense::click());
        let shown = self.settings.left_open || self.settings.right_open;
        if dresp.hovered() {
            ui.painter().rect_filled(dr, CornerRadius::same((dr.height() / 2.0) as u8), pal.hover);
        }
        crate::icons::paint(ui, if shown { "panel-left" } else { "panel-left" }, Rect::from_center_size(dr.center(), Vec2::splat(15.0)), if dresp.hovered() || shown { pal.ink } else { pal.muted });
        if dresp.tip(t("Mostrar u ocultar los paneles de opciones e inspector (⇧⇥)", "Show or hide the options and inspector panels (⇧⇥)")).clicked() {
            let ctx = ui.ctx().clone();
            self.action(crate::menus::Action::TogglePanels, &ctx);
        }
        theme::capsule_divider(ui.painter(), split, pr, &pal);
        let vr = Rect::from_min_max(Pos2::new(split, pr.top()), pr.max).shrink(2.0);
        let vresp = ui.interact(vr, ui.scope_id().with("view-chevron"), Sense::click());
        let vopen = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&vresp));
        if vopen || vresp.hovered() {
            ui.painter().rect_filled(vr, CornerRadius::same((vr.height() / 2.0) as u8), if vopen { pal.sel } else { pal.hover });
        }
        theme::chevron(ui.painter(), vr.center() + Vec2::new(0.0, 0.5), 8.0, theme::Dir::Down, if vopen || vresp.hovered() { pal.ink } else { pal.muted });
        let vresp = if vopen { vresp } else { vresp.tip(t("Mostrar u ocultar: opciones, inspector, pantalla completa…", "Show or hide: options, inspector, full screen…")) };
        let items = self.view_items();
        let mut chosen = None;
        egui::Popup::menu(&vresp).show(|ui| {
            ui.set_min_width(250.0);
            crate::menus::draw_menu_items(ui, &items, &mut chosen);
        });
        if let Some(act) = chosen {
            let ctx = ui.ctx().clone();
            self.action(act, &ctx);
        }
        // The modes, the chosen one in the accent colour (as YA! Design's Draw · Form · Pixel).
        let font = FontId::proportional(12.5);
        let widths: Vec<f32> = Mode::ALL.iter().map(|m| ui.painter().layout_no_wrap(m.label().to_string(), font.clone(), pal.ink).size().x + 40.0).collect();
        let total: f32 = widths.iter().sum::<f32>() + 4.0;
        let mx = (rect.center().x - total / 2.0).max(pr.right() + 16.0);
        let mr = Rect::from_min_size(Pos2::new(mx, cy - ch / 2.0), Vec2::new(total, ch));
        capsule_track(ui.painter(), mr, &pal);
        let mut x = mr.left() + 2.0;
        for (m, w) in Mode::ALL.iter().zip(widths) {
            let r = Rect::from_min_size(Pos2::new(x, mr.top() + 2.0), Vec2::new(w, ch - 4.0));
            x += w;
            let resp = ui.interact(r, ui.scope_id().with(("mode", *m as u8)), Sense::click());
            let on = self.mode == *m;
            if on {
                capsule_knob(ui.painter(), r, &pal, true);
            } else if resp.hovered() {
                ui.painter().rect_filled(r, CornerRadius::same(11), pal.hover);
            }
            let col = if on { Color32::WHITE } else if resp.hovered() { pal.ink } else { pal.muted };
            crate::icons::paint(ui, m.icon(), Rect::from_center_size(Pos2::new(r.left() + 17.0, r.center().y), Vec2::splat(14.0)), col);
            ui.painter().text(Pos2::new(r.left() + 29.0, r.center().y), Align2::LEFT_CENTER, m.label(), font.clone(), col);
            if resp.tip(m.help()).clicked() {
                self.set_mode(*m);
            }
        }
        // At the right, the search of every disk (every other command is in the menu bar).
        let rx = rect.right() - 12.0;
        let sw = (rx - mr.right() - 16.0).clamp(0.0, 260.0);
        if sw > 110.0 {
            let sr = Rect::from_min_size(Pos2::new(rx - sw, cy - ch / 2.0), Vec2::new(sw, ch));
            capsule_track(ui.painter(), sr, &pal);
            crate::icons::paint(ui, "search", Rect::from_center_size(Pos2::new(sr.left() + 15.0, sr.center().y), Vec2::splat(13.0)), pal.muted);
            let inner = Rect::from_min_max(Pos2::new(sr.left() + 27.0, sr.top() + 4.0), Pos2::new(sr.right() - 10.0, sr.bottom() - 4.0));
            let resp = ui.put(inner, egui::TextEdit::singleline(&mut self.top_search).hint_text(t("Buscar en todos los discos", "Search every disk")).frame(egui::Frame::NONE).margin(egui::Margin::ZERO));
            if resp.changed() {
                self.index_ui.query = self.top_search.clone();
                if self.mode != Mode::Index {
                    self.set_mode(Mode::Index);
                }
            }
        }
    }

    pub fn set_mode(&mut self, m: Mode) {
        self.mode = m;
        match m {
            Mode::Browse => {
                if let Some(sel) = self.selected.clone() {
                    if self.browse.remote != sel {
                        self.browse.remote = sel;
                        self.browse.path.clear();
                        self.browse.items.clear();
                    }
                }
                if self.browse.items.is_empty() && !self.browse.loading {
                    self.list_browse();
                }
            }
            Mode::Rename => {
                if self.ren.remote.is_empty() {
                    self.ren.remote = self.selected.clone().unwrap_or_default();
                }
            }
            _ => {}
        }
    }

    pub fn select_drive(&mut self, remote: &str) {
        self.selected = Some(remote.to_string());
        if self.mode == Mode::Browse && self.browse.remote != remote {
            self.browse.remote = remote.to_string();
            self.browse.path.clear();
            self.list_browse();
        }
        if self.mode == Mode::Rename {
            self.ren.remote = remote.to_string();
            self.ren.folder.clear();
        }
    }

    fn left_card(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let full = ui.max_rect();
        let rect = Rect::from_min_max(Pos2::new(full.left() + GAP, full.top() + GAP), Pos2::new(full.right(), full.bottom() - GAP));
        let mode = self.mode;
        theme::card(ui, &pal, rect, 12.0, |ui| {
            // The mode's name, as Pixelmator titles the tool's options.
            let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
            crate::icons::paint(ui, mode.icon(), Rect::from_center_size(Pos2::new(r.left() + 8.0, r.center().y), Vec2::splat(15.0)), pal.accent);
            let title = ui.painter().text(Pos2::new(r.left() + 22.0, r.center().y), Align2::LEFT_CENTER, mode.label(), theme::semibold(13.5), pal.ink);
            let _ = title;
            ui.add_space(6.0);
            egui::ScrollArea::vertical().id_salt("left-scroll").max_width(ui.available_width()).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_width(ui.available_width());
                match mode {
                    Mode::Drives => self.mount_options(ui),
                    Mode::Browse => self.drives_list(ui),
                    Mode::Sync => self.sync_options(ui),
                    Mode::Dupes => self.dupes_options(ui),
                    Mode::Rename => self.rename_options(ui),
                    Mode::Index => self.index_options(ui),
                }
                ui.add_space(6.0);
            });
        });
    }

    fn right_card(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let full = ui.max_rect();
        let rect = Rect::from_min_max(Pos2::new(full.left(), full.top() + GAP), Pos2::new(full.right() - GAP, full.bottom() - GAP));
        let mode = self.mode;
        theme::card(ui, &pal, rect, 12.0, |ui| {
            egui::ScrollArea::vertical().id_salt("right-scroll").max_width(ui.available_width()).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_width(ui.available_width());
                match mode {
                    Mode::Drives | Mode::Browse => self.drive_inspector(ui),
                    Mode::Sync => self.sync_inspector(ui),
                    Mode::Dupes => self.dupes_inspector(ui),
                    Mode::Rename => self.rename_inspector(ui),
                    Mode::Index => self.index_inspector(ui),
                }
                ui.add_space(8.0);
                self.activity(ui);
                ui.add_space(6.0);
            });
        });
    }

    fn center(&mut self, ui: &mut egui::Ui) {
        let full = ui.max_rect();
        let rect = Rect::from_min_max(Pos2::new(full.left() + GAP, full.top() + GAP), Pos2::new(full.right() - GAP, full.bottom() - GAP));
        let mode = self.mode;
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)), |ui| match mode {
            Mode::Drives => self.drives_view(ui),
            Mode::Browse => self.browse_view(ui),
            Mode::Sync => self.sync_view(ui),
            Mode::Dupes => self.dupes_view(ui),
            Mode::Rename => self.rename_view(ui),
            Mode::Index => self.index_view(ui),
        });
    }

    /// What the engine is moving now: files with their progress.
    fn activity(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let Some(stats) = self.stats.clone() else { return };
        let list = stats.get("transferring").and_then(|a| a.as_array()).cloned().unwrap_or_default();
        if list.is_empty() {
            return;
        }
        theme::section(ui, &pal, "activity", t("Actividad", "Activity"), t("Archivos que el motor está subiendo o bajando ahora.", "Files the engine is uploading or downloading now."), |ui| {
            let speed = stats.get("speed").and_then(|v| v.as_f64()).unwrap_or(0.0);
            ui.label(egui::RichText::new(tf("{}/s en total", "{}/s in total", &[&crate::fmtx::size(speed as i64)])).size(11.5).color(pal.muted));
            for tr in list.iter().take(6) {
                let name = tr.get("name").and_then(|s| s.as_str()).unwrap_or("");
                let pct = tr.get("percentage").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                ui.label(egui::RichText::new(name.rsplit('/').next().unwrap_or(name)).size(12.0).color(pal.ink));
                theme::bar(ui, &pal, ui.available_width(), pct / 100.0, pal.accent);
            }
        });
    }

    fn toasts_ui(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        for tst in self.toasts.iter_mut() {
            if tst.until == 0.0 {
                tst.until = now + if tst.error { 7.0 } else { 4.0 };
            }
        }
        self.toasts.retain(|tst| tst.until > now);
        if self.toasts.is_empty() {
            return;
        }
        let pal = self.pal;
        let screen = ctx.content_rect();
        let mut y = screen.bottom() - 24.0;
        for (i, tst) in self.toasts.iter().rev().take(3).enumerate() {
            let galley = ctx.fonts_mut(|f| f.layout(tst.text.clone(), FontId::proportional(12.5), Color32::WHITE, 520.0));
            let size = galley.size() + Vec2::new(40.0, 16.0);
            let r = Rect::from_min_size(Pos2::new(screen.center().x - size.x / 2.0, y - size.y), size);
            y = r.top() - 8.0;
            let error = tst.error;
            egui::Area::new(egui::Id::unique(("toast", i))).order(egui::Order::Tooltip).fixed_pos(r.min).interactable(false).show(ctx, |ui| {
                let p = ui.painter();
                p.add(egui::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(r, CornerRadius::same(10)));
                p.rect_filled(r, CornerRadius::same(10), if error { Color32::from_rgb(0x4A, 0x22, 0x22) } else { Color32::from_rgb(0x2A, 0x2A, 0x2E) });
                p.circle_filled(Pos2::new(r.left() + 15.0, r.center().y), 4.0, if error { pal.danger } else { pal.ok });
                p.galley(Pos2::new(r.left() + 28.0, r.top() + 8.0), galley, Color32::WHITE);
            });
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
    }

    /// About YA! Box, and the licences of the free software it carries (the engine's MIT licence
    /// asks for its notice in every copy).
    fn info_ui(&mut self, ctx: &egui::Context) {
        let Some(info) = self.info else { return };
        let pal = self.pal;
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::unique("info")).backdrop_color(Color32::from_black_alpha(120)).frame(egui::Frame::NONE.fill(pal.card).corner_radius(14).stroke(Stroke::new(1.0, pal.line)).inner_margin(egui::Margin::same(22))).show(ctx, |ui| {
            match info {
                crate::app::Info::About => {
                    // Square, as the YA! family's About windows (asked for on 2026-12-29): the icon
                    // on top, the logotype under it in the same proportion as in YA! Font's and
                    // YA! Design's (the icon 112 points, the logotype 200 wide), then the version
                    // with its build, what YA! Box does and its family; the button at the foot.
                    const SIDE: f32 = 360.0;
                    ui.set_width(SIDE);
                    ui.set_height(SIDE);
                    let ppp = ui.ctx().pixels_per_point();
                    let image = |ui: &mut egui::Ui, id: egui::TextureId, size: Vec2| {
                        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
                        ui.painter().image(id, r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    };
                    ui.vertical_centered(|ui| {
                        ui.add_space(16.0);
                        if let Some(tex) = crate::icons::app_icon(ui.ctx(), (112.0 * ppp).ceil().clamp(112.0, 512.0) as u32) {
                            image(ui, tex.id(), Vec2::splat(112.0));
                        }
                        // The «YA! Box» logotype (the person's), drawn at the screen's density.
                        match crate::icons::wordmark_texture(ui.ctx(), (200.0 * ppp).round() as u32) {
                            Some((tex, [w, h])) => image(ui, tex.id(), Vec2::new(200.0, 200.0 * h as f32 / w.max(1) as f32)),
                            None => {
                                ui.label(egui::RichText::new("YA! Box").font(theme::semibold(20.0)).color(pal.ink));
                            }
                        }
                        ui.add_space(6.0);
                        // «Versión 1.0 (Build A20261229-1)»: the stage, the date and the day's build.
                        ui.label(egui::RichText::new(tf("Versión {}", "Version {}", &[&crate::brand::version_label()])).size(12.0).color(pal.muted));
                        ui.add_space(14.0);
                        ui.label(egui::RichText::new(t("Tus nubes como discos de este equipo: monta, sincroniza, busca duplicados, renombra e indexa.", "Your clouds as disks of this computer: mount, sync, find duplicates, rename and index.")).size(12.5).color(pal.ink));
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new(t("De la familia YA! (YA! Font, YA! Design).", "Of the YA! family (YA! Font, YA! Design).")).size(11.5).color(pal.muted));
                    });
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                        ui.add_space(6.0);
                        if theme::primary_button(ui, &pal, t("Cerrar", "Close"), true).clicked() {
                            close = true;
                        }
                    });
                }
                crate::app::Info::Licences => {
                    ui.set_width(560.0);
                    ui.label(egui::RichText::new(t("Licencias de terceros", "Third-party licences")).font(theme::semibold(16.0)).color(pal.ink));
                    ui.label(egui::RichText::new(t("YA! Box lleva dentro software libre; estas son sus licencias.", "YA! Box carries free software inside; these are its licences.")).size(11.5).color(pal.muted));
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                        for (name, text) in [(t("Motor de sincronización y montaje (licencia MIT)", "Sync and mount engine (MIT licence)"), LICENSE_ENGINE), (t("Cabeceras de FUSE para macOS (LGPL v2)", "FUSE headers for macOS (LGPL v2)"), LICENSE_FUSE), (t("Iconos Lucide (licencia ISC)", "Lucide icons (ISC licence)"), LICENSE_LUCIDE)] {
                            ui.label(egui::RichText::new(name).font(theme::semibold(12.0)).color(pal.ink));
                            ui.label(egui::RichText::new(text).monospace().size(10.0).color(pal.muted));
                            ui.add_space(8.0);
                        }
                    });
                    ui.add_space(6.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::primary_button(ui, &pal, t("Cerrar", "Close"), true).clicked() {
                            close = true;
                        }
                    });
                }
            }
        });
        if close || modal.should_close() {
            self.info = None;
        }
    }

    fn confirm_ui(&mut self, ctx: &egui::Context) {
        let Some(c) = &self.confirm else { return };
        let pal = self.pal;
        let (title, body, button, danger) = (c.title.clone(), c.body.clone(), c.button.clone(), c.danger);
        let mut answer = None;
        egui::Modal::new(egui::Id::unique("confirm")).backdrop_color(Color32::from_black_alpha(120)).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.label(egui::RichText::new(title).font(theme::semibold(15.0)).color(pal.ink));
            ui.add_space(6.0);
            ui.label(egui::RichText::new(body).size(12.5).color(pal.muted));
            ui.add_space(14.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let resp = if danger { danger_button(ui, &pal, &button) } else { theme::primary_button(ui, &pal, &button, true) };
                if resp.clicked() {
                    answer = Some(true);
                }
                if ui.button(t("Cancelar", "Cancel")).clicked() {
                    answer = Some(false);
                }
            });
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            answer = Some(false);
        }
        if let Some(yes) = answer {
            if let Some(c) = self.confirm.take() {
                if yes {
                    self.do_confirmed(c.action);
                }
            }
        }
    }

    fn do_confirmed(&mut self, action: ConfirmAction) {
        match action {
            ConfirmAction::RemoveDrive(r) => self.remove_drive(&r),
            ConfirmAction::DeleteFiles(r, items) => self.delete_files(&r, items),
            ConfirmAction::DeleteDupes => self.remove_dupes(false),
            ConfirmAction::MoveDupes => self.remove_dupes(true),
            ConfirmAction::Sync(i) => self.run_pair(i),
            ConfirmAction::Rename => self.apply_rename(),
        }
    }
}

/// A button for what can't be undone: filled in the danger colour.
pub fn danger_button(ui: &mut egui::Ui, pal: &Pal, text: &str) -> egui::Response {
    let font = FontId::proportional(13.0);
    let g = ui.painter().layout_no_wrap(text.to_string(), font, Color32::WHITE);
    let (r, resp) = ui.allocate_exact_size(Vec2::new(g.size().x + 26.0, 26.0), Sense::click());
    ui.painter().rect_filled(r, CornerRadius::same(7), if resp.hovered() { theme::mix(pal.danger, Color32::WHITE, 0.1) } else { pal.danger });
    ui.painter().galley(r.center() - g.size() / 2.0, g, Color32::WHITE);
    resp
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        self.frame += 1;
        if self.frame <= 2 {
            crate::trace(if self.frame == 1 { "primer cuadro" } else { "segundo cuadro (ya se ve)" });
        }
        self.drain();
        self.apply_look(&ctx);
        self.screenshot_step(&ctx);
        self.poll(&ctx);
        let pal = self.pal;
        // The menu bar: the Mac's own at the top of the screen; a bar in the window elsewhere.
        #[cfg(target_os = "macos")]
        self.poll_native_menu(&ctx);
        if !cfg!(target_os = "macos") {
            egui::Panel::top("menubar").exact_size(26.0).show_separator_line(false).frame(egui::Frame::NONE.fill(pal.panel).inner_margin(egui::Margin::symmetric(8, 2))).show(root, |ui| self.menu_bar(ui));
        }
        self.menu_shortcuts(&ctx);
        // The cards float on the canvas: no lines between the panels.
        egui::Panel::top("topbar").exact_size(TOP_H).show_separator_line(false).frame(egui::Frame::NONE.fill(pal.panel)).show(root, |ui| {
            let r = ui.max_rect();
            ui.painter().line_segment([Pos2::new(r.left(), r.bottom() - 0.5), Pos2::new(r.right(), r.bottom() - 0.5)], Stroke::new(1.0, pal.line));
            self.top_bar(ui)
        });
        if self.settings.left_open {
            egui::Panel::left("options").exact_size(LEFT_W + GAP).resizable(false).show_separator_line(false).frame(egui::Frame::NONE.fill(pal.pasteboard)).show(root, |ui| self.left_card(ui));
        }
        if self.settings.right_open {
            egui::Panel::right("inspector").exact_size(RIGHT_W + GAP).resizable(false).show_separator_line(false).frame(egui::Frame::NONE.fill(pal.pasteboard)).show(root, |ui| self.right_card(ui));
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(pal.pasteboard)).show(root, |ui| self.center(ui));
        self.wizard_ui(&ctx);
        self.settings_ui(&ctx);
        self.info_ui(&ctx);
        self.confirm_ui(&ctx);
        self.toasts_ui(&ctx);
    }

    fn on_exit(&mut self) {
        self.settings.save();
        if self.screenshot.is_some() {
            return;
        }
        // Closing the window: the disks stay mounted (the engine keeps running) when asked to;
        // otherwise the engine stops and every disk is ejected.
        if let Some(rc) = &self.rc {
            if !(self.settings.keep_mounted && self.any_mounted()) {
                for c in self.index_ui.cancel.values() {
                    c.store(true, Ordering::Relaxed);
                }
                crate::engine::stop(rc);
            }
        }
    }
}
