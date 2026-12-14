//! YA! Box's look: the YA! family's (YA! Font, YA! Design), after Pixelmator Pro — the system
//! font, macOS colours for the dark and light look, floating rounded cards with a soft shadow and
//! a hairline edge on a canvas as dark as the window, neutral grey selections, groups of controls
//! in capsules (the chosen mode in the accent colour), Apple's small checkboxes (on/off options
//! are always checkboxes, never sliding switches) and descriptions as pop-up help instead of grey
//! text.

use eframe::egui::{self, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Response, Sense, Shadow, Stroke, Ui, Vec2};

#[derive(Clone, Copy, PartialEq)]
pub struct Pal {
    pub dark: bool,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub line: Color32,
    /// The window background (top bar, behind the cards).
    pub panel: Color32,
    /// The floating cards.
    pub card: Color32,
    pub hover: Color32,
    /// Selected rows: neutral grey, as Finder and YA! Font show their selection.
    pub sel: Color32,
    pub field: Color32,
    /// The canvas, behind the cards (Pixelmator Pro's: as dark as the window).
    pub pasteboard: Color32,
    pub warn: Color32,
    pub ok: Color32,
    pub danger: Color32,
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

impl Pal {
    pub fn new(dark: bool) -> Pal {
        if dark {
            let panel = Color32::from_rgb(0x1E, 0x1E, 0x1F);
            let accent = Color32::from_rgb(0x0A, 0x84, 0xFF);
            Pal {
                dark,
                accent,
                accent_soft: mix(panel, accent, 0.30),
                ink: Color32::from_rgb(0xE2, 0xE2, 0xE4),
                muted: Color32::from_rgb(0x9A, 0x9A, 0xA0),
                faint: Color32::from_rgb(0x62, 0x62, 0x68),
                line: Color32::from_rgb(0x34, 0x34, 0x37),
                panel,
                card: mix(panel, Color32::WHITE, 0.055),
                hover: mix(panel, Color32::WHITE, 0.10),
                sel: mix(panel, Color32::WHITE, 0.17),
                field: Color32::from_rgb(0x1F, 0x1F, 0x22),
                pasteboard: Color32::from_rgb(0x1A, 0x1A, 0x1B),
                warn: Color32::from_rgb(0xE8, 0x9A, 0x5A),
                ok: Color32::from_rgb(0x32, 0xD1, 0x5A),
                danger: Color32::from_rgb(0xFF, 0x5F, 0x57),
            }
        } else {
            let panel = Color32::from_rgb(0xF4, 0xF4, 0xF6);
            let accent = Color32::from_rgb(0x00, 0x7A, 0xFF);
            Pal {
                dark,
                accent,
                accent_soft: mix(panel, accent, 0.16),
                ink: Color32::from_rgb(0x1D, 0x1D, 0x1F),
                muted: Color32::from_rgb(0x6E, 0x6E, 0x73),
                faint: Color32::from_rgb(0xAE, 0xAE, 0xB2),
                line: Color32::from_rgb(0xD9, 0xD9, 0xDE),
                panel,
                card: Color32::WHITE,
                hover: Color32::from_rgb(0xEA, 0xEA, 0xEE),
                sel: Color32::from_rgb(0xDE, 0xDE, 0xE3),
                field: Color32::WHITE,
                pasteboard: Color32::from_rgb(0xE2, 0xE2, 0xE7),
                warn: Color32::from_rgb(0xC0, 0x6A, 0x2B),
                ok: Color32::from_rgb(0x1E, 0x9E, 0x45),
                danger: Color32::from_rgb(0xD7, 0x3A, 0x31),
            }
        }
    }

    pub fn visuals(&self) -> egui::Visuals {
        let mut v = if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        v.panel_fill = self.panel;
        v.window_fill = self.card;
        v.window_stroke = Stroke::new(1.0, self.line);
        v.window_corner_radius = CornerRadius::same(12);
        v.menu_corner_radius = CornerRadius::same(8);
        v.extreme_bg_color = self.field;
        v.text_edit_bg_color = Some(self.field);
        v.faint_bg_color = self.hover;
        let focus = if self.dark { Color32::from_rgb(0x4C, 0x9A, 0xF5) } else { Color32::from_rgb(0x00, 0x62, 0xDB) };
        v.selection.bg_fill = if self.dark { mix(self.card, self.accent, 0.24) } else { mix(Color32::WHITE, self.accent, 0.20) };
        v.selection.stroke = Stroke::new(1.0, focus);
        v.hyperlink_color = self.accent;
        v.slider_trailing_fill = true;
        v.handle_shape = egui::style::HandleShape::Circle;
        v.window_shadow = Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(if self.dark { 120 } else { 45 }) };
        v.popup_shadow = Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(if self.dark { 110 } else { 40 }) };
        let (fill, hover, press, border, border_hover) = if self.dark {
            (Color32::from_rgb(0x38, 0x38, 0x3D), Color32::from_rgb(0x42, 0x42, 0x47), Color32::from_rgb(0x4A, 0x4A, 0x50), Color32::from_rgb(0x55, 0x55, 0x5B), Color32::from_rgb(0x68, 0x68, 0x6F))
        } else {
            (Color32::WHITE, Color32::from_rgb(0xF6, 0xF6, 0xF8), Color32::from_rgb(0xE8, 0xE8, 0xEC), Color32::from_rgb(0xC4, 0xC4, 0xCA), Color32::from_rgb(0xAE, 0xAE, 0xB5))
        };
        for (w, f, b) in [(&mut v.widgets.inactive, fill, border), (&mut v.widgets.hovered, hover, border_hover), (&mut v.widgets.active, press, focus), (&mut v.widgets.open, press, border_hover)] {
            w.weak_bg_fill = f;
            w.bg_fill = f;
            w.bg_stroke = Stroke::new(1.0, b);
            w.corner_radius = CornerRadius::same(6);
            w.expansion = 0.0;
            w.fg_stroke = Stroke::new(1.0, self.ink);
        }
        v.widgets.inactive.bg_fill = if self.dark { Color32::from_rgb(0x3A, 0x3A, 0x3F) } else { Color32::from_rgb(0xDC, 0xDC, 0xE0) };
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.line);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.ink);
        v.widgets.noninteractive.bg_fill = self.card;
        v.widgets.noninteractive.weak_bg_fill = self.card;
        v.widgets.noninteractive.corner_radius = CornerRadius::same(6);
        v
    }
}

/// The system's interface font (San Francisco on macOS, Segoe UI on Windows, the desktop's on
/// Linux), read in place as YA! Font and YA! Design do; a semibold cut for titles.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Some(bytes) = system_font() {
        fonts.font_data.insert("system".into(), std::sync::Arc::new(egui::FontData::from_static(bytes)));
        let mut semi = egui::FontData::from_static(bytes);
        semi.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", 640.0)]);
        fonts.font_data.insert("system-semibold".into(), std::sync::Arc::new(semi));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "system".into());
        let mut semi_list = vec!["system-semibold".to_string()];
        semi_list.extend(fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
        fonts.families.insert(FontFamily::Name("semibold".into()), semi_list);
    }
    if !fonts.families.contains_key(&FontFamily::Name("semibold".into())) {
        let p = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
        fonts.families.insert(FontFamily::Name("semibold".into()), p);
    }
    // Chinese, Japanese and Korean (the language list always shows them by their own names), from
    // fonts already on the computer, as YA! Font does.
    for (name, bytes) in fallback_fonts() {
        // Their glyphs sit higher than the system font's letters: lowered to share its line.
        let mut data = egui::FontData::from_static(bytes);
        data.tweak.y_offset_factor = 0.18;
        fonts.font_data.insert(name.to_string(), std::sync::Arc::new(data));
        for fam in [FontFamily::Proportional, FontFamily::Monospace, FontFamily::Name("semibold".into())] {
            fonts.families.entry(fam).or_default().push(name.to_string());
        }
    }
    ctx.set_fonts(fonts);
}

/// A font file mapped from the disk for the whole run: the system reads only the parts that are
/// drawn (the Chinese, Japanese and Korean fonts are 20 to 55 MB each).
pub fn map_font(path: &str) -> Option<&'static [u8]> {
    let file = std::fs::File::open(path).ok()?;
    // Safety: the system's font files are only read, and don't change while YA! Box runs.
    let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
    Some(&Box::leak(Box::new(map))[..])
}

/// The system's interface font, mapped once.
fn system_font() -> Option<&'static [u8]> {
    static FONT: std::sync::OnceLock<Option<&'static [u8]>> = std::sync::OnceLock::new();
    *FONT.get_or_init(|| {
        [
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/HelveticaNeue.ttc",
            "C:\\Windows\\Fonts\\segoeui.ttf",
            "/usr/share/fonts/truetype/ubuntu/Ubuntu[wdth,wght].ttf",
            "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
            "/usr/share/fonts/opentype/cantarell/Cantarell-VF.otf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]
        .iter()
        .find_map(|p| map_font(p))
    })
}

/// The fallback fonts, mapped once (and kept, since the fonts are set again when the look changes).
fn fallback_fonts() -> &'static [(String, &'static [u8])] {
    static FONTS: std::sync::OnceLock<Vec<(String, &'static [u8])>> = std::sync::OnceLock::new();
    FONTS.get_or_init(|| {
        let candidates = [
            "/System/Library/Fonts/Hiragino Sans GB.ttc",
            "/System/Library/Fonts/AppleSDGothicNeo.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
            "C:\\Windows\\Fonts\\msyh.ttc",
            "C:\\Windows\\Fonts\\msjh.ttc",
            "C:\\Windows\\Fonts\\YuGothM.ttc",
            "C:\\Windows\\Fonts\\malgun.ttf",
            "/system/fonts/NotoSansCJK-Regular.ttc",
        ];
        candidates.iter().enumerate().filter_map(|(i, path)| map_font(path).map(|bytes| (format!("fallback-{i}"), bytes))).collect()
    })
}

/// The system's own appearance (not YA! Box's chosen look): 0 light, 1 dark, 2 not known yet.
static SYSTEM_DARK: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(2);

/// The window tells it each frame; true when it changed (the disks' icons follow it).
pub fn set_system_dark(dark: bool) -> bool {
    SYSTEM_DARK.swap(dark as u8, std::sync::atomic::Ordering::Relaxed) != dark as u8
}

/// Whether the system shows its dark appearance: the disks' icons in Finder, Explorer and on the
/// desktop are drawn to match. Without a window (mounting at login), asked to the system.
pub fn system_is_dark() -> bool {
    match SYSTEM_DARK.load(std::sync::atomic::Ordering::Relaxed) {
        0 => false,
        1 => true,
        _ => {
            #[cfg(target_os = "macos")]
            {
                std::process::Command::new("defaults").args(["read", "-g", "AppleInterfaceStyle"]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim() == "Dark").unwrap_or(false)
            }
            #[cfg(windows)]
            {
                std::process::Command::new("reg")
                    .args(["query", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "/v", "SystemUsesLightTheme"])
                    .output()
                    .map(|o| String::from_utf8_lossy(&o.stdout).contains("0x0"))
                    .unwrap_or(false)
            }
            #[cfg(target_os = "linux")]
            {
                std::process::Command::new("gsettings").args(["get", "org.gnome.desktop.interface", "color-scheme"]).output().map(|o| String::from_utf8_lossy(&o.stdout).contains("dark")).unwrap_or(false)
            }
            #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
            {
                false
            }
        }
    }
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn apply_style(ctx: &egui::Context, pal: &Pal) {
    ctx.set_theme(if pal.dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|s| {
        use egui::TextStyle;
        s.visuals = pal.visuals();
        s.spacing.button_padding = Vec2::new(9.0, 3.0);
        s.spacing.interact_size.y = 24.0;
        s.spacing.item_spacing = Vec2::new(6.0, 5.0);
        s.spacing.icon_width = 14.0;
        s.spacing.icon_width_inner = 9.0;
        s.spacing.combo_width = 120.0;
        s.spacing.slider_width = 120.0;
        s.spacing.menu_margin = egui::Margin::same(6);
        // Dialogs (adding a cloud, settings) may be taller than egui's default floating area.
        s.spacing.default_area_size = Vec2::new(780.0, 720.0);
        s.text_styles.insert(TextStyle::Body, FontId::proportional(13.0));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(13.0));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(11.0));
        s.text_styles.insert(TextStyle::Heading, semibold(17.0));
        s.text_styles.insert(TextStyle::Monospace, FontId::monospace(12.0));
        s.interaction.tooltip_delay = 0.5;
        s.interaction.tooltip_grace_time = 0.0;
        s.interaction.show_tooltips_only_when_still = true;
        s.spacing.tooltip_width = 300.0;
        s.animation_time = 0.12;
    });
}

/// Pop-up help that shows when the pointer rests on a control and goes as soon as it moves (the
/// family's rule).
pub trait Tip: Sized {
    fn tip(self, text: impl Into<egui::WidgetText>) -> Self;
}

impl Tip for Response {
    fn tip(self, text: impl Into<egui::WidgetText>) -> Self {
        let moving = self.ctx.input(|i| i.pointer.delta().length_sq() > 0.01 || i.pointer.any_down() || i.pointer.any_pressed());
        if moving {
            if self.hovered() {
                self.ctx.request_repaint_after_secs(0.55);
            }
            return self;
        }
        self.on_hover_text(text)
    }
}

pub const CARD_RADIUS: u8 = 12;

/// The family's floating card: soft shadow, fill and hairline edge.
pub fn paint_card(ui: &Ui, rect: Rect, pal: &Pal) {
    let p = ui.painter();
    let shadow = Shadow { offset: [0, 2], blur: 14, spread: 0, color: Color32::from_black_alpha(if pal.dark { 90 } else { 26 }) };
    p.add(shadow.as_shape(rect, CornerRadius::same(CARD_RADIUS)));
    p.rect_filled(rect, CornerRadius::same(CARD_RADIUS), pal.card);
    let edge = if pal.dark { Color32::from_white_alpha(22) } else { Color32::from_black_alpha(18) };
    p.rect_stroke(rect, CornerRadius::same(CARD_RADIUS), Stroke::new(1.0, edge), egui::StrokeKind::Inside);
}

/// A card's content: the card painted, then `add` laid out inside it with its margin.
pub fn card<R>(ui: &mut Ui, pal: &Pal, rect: Rect, margin: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    paint_card(ui, rect, pal);
    let inner = rect.shrink(margin);
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
        ui.set_clip_rect(rect.shrink(1.0));
        add(ui)
    })
    .inner
}

/// A square icon button (tools, panel buttons). `on` draws it selected.
pub fn icon_button(ui: &mut Ui, pal: &Pal, icon: &str, size: f32, on: bool, tip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        if on {
            ui.painter().rect_filled(rect, CornerRadius::same(6), pal.sel);
        } else if hovered {
            ui.painter().rect_filled(rect, CornerRadius::same(6), pal.hover);
        }
        let col = if on || hovered { pal.ink } else { pal.muted };
        let isz = (size * 0.60).round().clamp(12.0, 22.0);
        crate::icons::paint(ui, icon, Rect::from_center_size(rect.center(), Vec2::splat(isz)), col);
    }
    let name = if tip.is_empty() { icon.to_string() } else { tip.lines().next().unwrap_or(tip).to_string() };
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &name));
    if tip.is_empty() {
        resp
    } else {
        resp.tip(tip)
    }
}

/// Which way a chevron points.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// The host system's chevron: thin and round-capped on macOS, lighter on Windows, heavier on
/// Linux.
pub fn chevron(p: &egui::Painter, c: Pos2, size: f32, dir: Dir, color: Color32) {
    let (stroke, depth) = if cfg!(target_os = "macos") {
        (1.6, 0.5)
    } else if cfg!(windows) {
        (1.3, 0.5)
    } else {
        (1.9, 0.55)
    };
    let (half, d) = (size / 2.0, size * depth / 2.0);
    let pts = match dir {
        Dir::Down => [c + Vec2::new(-half, -d), c + Vec2::new(0.0, d), c + Vec2::new(half, -d)],
        Dir::Up => [c + Vec2::new(-half, d), c + Vec2::new(0.0, -d), c + Vec2::new(half, d)],
        Dir::Right => [c + Vec2::new(-d, -half), c + Vec2::new(d, 0.0), c + Vec2::new(-d, half)],
        Dir::Left => [c + Vec2::new(d, -half), c + Vec2::new(-d, 0.0), c + Vec2::new(d, half)],
    };
    let s = Stroke::new(stroke * (size / 9.0).clamp(0.55, 1.4), color);
    p.add(egui::Shape::line(pts.to_vec(), s));
    for q in pts {
        p.circle_filled(q, s.width / 2.0, color);
    }
}

/// The pop-up menu's indicator, as the system draws it: macOS's stacked chevrons, one elsewhere.
pub fn combo_icon(ui: &Ui, rect: Rect, v: &egui::style::WidgetVisuals, _open: bool) {
    let c = rect.center();
    let color = v.fg_stroke.color;
    if cfg!(target_os = "macos") {
        chevron(ui.painter(), c - Vec2::new(0.0, 2.6), 6.0, Dir::Up, color);
        chevron(ui.painter(), c + Vec2::new(0.0, 2.6), 6.0, Dir::Down, color);
    } else {
        chevron(ui.painter(), c, 8.0, Dir::Down, color);
    }
}

/// A drop-down list with the system's pop-up indicator.
pub fn combo(id: impl std::hash::Hash + std::fmt::Debug) -> egui::ComboBox<'static> {
    egui::ComboBox::from_id_salt(id).icon(combo_icon)
}

/// The track of a group of related controls: a capsule a little darker than the bar, with a
/// hairline edge (the family groups every set of controls this way).
pub fn capsule_track(p: &egui::Painter, r: Rect, pal: &Pal) {
    let radius = CornerRadius::same((r.height() / 2.0).round() as u8);
    let fill = if pal.dark { Color32::from_rgb(0x16, 0x16, 0x17) } else { Color32::from_rgb(0xE6, 0xE6, 0xEA) };
    p.rect_filled(r, radius, fill);
    let edge = if pal.dark { Color32::from_white_alpha(20) } else { Color32::from_black_alpha(22) };
    p.rect_stroke(r, radius, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
}

/// The chosen item inside a capsule track: the accent (the chosen mode) or a raised neutral knob.
pub fn capsule_knob(p: &egui::Painter, r: Rect, pal: &Pal, accent: bool) {
    let radius = CornerRadius::same((r.height() / 2.0).round() as u8);
    if accent {
        p.rect_filled(r, radius, pal.accent);
    } else {
        p.add(Shadow { offset: [0, 1], blur: 3, spread: 0, color: Color32::from_black_alpha(if pal.dark { 70 } else { 35 }) }.as_shape(r, radius));
        p.rect_filled(r, radius, if pal.dark { Color32::from_rgb(0x4A, 0x4A, 0x4F) } else { Color32::WHITE });
    }
}

/// A hairline between two parts of one capsule.
#[allow(dead_code)]
pub fn capsule_divider(p: &egui::Painter, x: f32, r: Rect, pal: &Pal) {
    let c = if pal.dark { Color32::from_white_alpha(34) } else { Color32::from_black_alpha(34) };
    p.line_segment([Pos2::new(x, r.top() + 6.0), Pos2::new(x, r.bottom() - 6.0)], Stroke::new(1.0, c));
}

/// macOS segmented control in the family's grouping style: options side by side in a capsule
/// track, the chosen one raised. Labels may be `icon:<name>`.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, pal: &Pal, value: &mut T, options: &[(T, &str)], width: f32) -> bool {
    let h = 24.0;
    let n = options.len().max(1) as f32;
    let width = width.min(ui.available_width()).max(30.0 * n);
    let (rect, base) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    capsule_track(ui.painter(), rect, pal);
    let w = rect.width() / n;
    let widest = options.iter().filter(|(_, l)| !l.starts_with("icon:")).map(|(_, l)| ui.painter().layout_no_wrap(l.to_string(), FontId::proportional(12.0), pal.ink).size().x).fold(0.0, f32::max);
    let size = if widest > w - 8.0 { (12.0 * (w - 8.0) / widest).max(9.0) } else { 12.0 };
    let mut changed = false;
    for (i, (v, label)) in options.iter().enumerate() {
        let r = Rect::from_min_size(Pos2::new(rect.left() + w * i as f32, rect.top()), Vec2::new(w, h)).shrink(2.0);
        let resp = ui.interact(r, base.id.with(("seg", i)), Sense::click());
        let on = *value == *v;
        if on {
            capsule_knob(ui.painter(), r, pal, false);
        } else if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same((r.height() / 2.0) as u8), pal.hover);
        }
        if let Some(icon) = label.strip_prefix("icon:") {
            let col = if on { pal.ink } else { pal.muted };
            crate::icons::paint(ui, icon, Rect::from_center_size(r.center(), Vec2::splat(15.0)), col);
        } else {
            ui.painter().text(r.center(), Align2::CENTER_CENTER, *label, FontId::proportional(size), if on { pal.ink } else { pal.muted });
        }
        if resp.clicked() && !on {
            *value = *v;
            changed = true;
        }
    }
    changed
}

/// The card every group of options is drawn in: a shade lighter than its panel, a hairline edge.
pub fn section_frame(pal: &Pal) -> egui::Frame {
    let fill = if pal.dark { Color32::from_white_alpha(9) } else { Color32::from_black_alpha(9) };
    let edge = if pal.dark { Color32::from_white_alpha(14) } else { Color32::from_black_alpha(14) };
    egui::Frame::NONE.fill(fill).stroke(Stroke::new(1.0, edge)).corner_radius(10).inner_margin(egui::Margin { left: 10, right: 10, top: 8, bottom: 9 })
}

/// A group of options in its card, with its title (Pixelmator Pro's tool options); its
/// description is the title's pop-up help. The chevron at the right folds it.
pub fn section<R>(ui: &mut Ui, pal: &Pal, id: &str, title: &str, help: &str, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let key = egui::Id::unique(("section", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(true);
    ui.add_space(3.0);
    section_frame(pal)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::click());
            ui.painter().text(r.left_center(), Align2::LEFT_CENTER, title, semibold(12.0), pal.ink);
            chevron(ui.painter(), Pos2::new(r.right() - 6.0, r.center().y), 8.0, if open { Dir::Down } else { Dir::Right }, if resp.hovered() { pal.ink } else { pal.muted });
            if resp.clicked() {
                open = !open;
                ui.data_mut(|d| d.insert_temp(key, open));
            }
            if !help.is_empty() {
                resp.tip(help);
            }
            if open {
                ui.add_space(5.0);
                Some(add(ui))
            } else {
                None
            }
        })
        .inner
}

/// The side of the checkbox's square.
pub const CHECK_SIZE: f32 = 14.0;

/// The app's checkbox: Apple's small rounded square, the accent with a white tick when on. Its
/// name sits at its right and answers clicks too.
pub struct Check<'a> {
    on: &'a mut bool,
    text: egui::WidgetText,
}

impl<'a> Check<'a> {
    pub fn new(on: &'a mut bool, text: impl Into<egui::WidgetText>) -> Self {
        Check { on, text: text.into() }
    }
}

impl egui::Widget for Check<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Check { on, text } = self;
        let gap = 6.0;
        let galley = (!text.is_empty()).then(|| text.into_galley(ui, None, (ui.available_width() - CHECK_SIZE - gap).max(10.0), egui::TextStyle::Body));
        let text_size = galley.as_ref().map(|g| g.size()).unwrap_or(Vec2::ZERO);
        let w = CHECK_SIZE + if galley.is_some() { gap + text_size.x } else { 0.0 };
        let h = text_size.y.max(ui.spacing().interact_size.y);
        let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
        if resp.clicked() {
            *on = !*on;
            resp.mark_changed();
        }
        let label = galley.as_ref().map(|g| g.text().to_string()).unwrap_or_default();
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *on, &label));
        if ui.is_rect_visible(rect) {
            let pal = Pal::new(ui.visuals().dark_mode);
            let square = Rect::from_center_size(Pos2::new(rect.left() + CHECK_SIZE / 2.0, rect.center().y), Vec2::splat(CHECK_SIZE));
            paint_check(ui, &pal, square, *on, &resp);
            if let Some(g) = galley {
                let pos = Pos2::new(square.right() + gap, rect.center().y - g.size().y / 2.0);
                ui.painter().galley(pos, g, ui.visuals().text_color());
            }
        }
        resp
    }
}

/// `ui.checkbox`, drawn as the app's checkbox.
pub fn checkbox(ui: &mut Ui, on: &mut bool, text: impl Into<egui::WidgetText>) -> Response {
    ui.add(Check::new(on, text))
}

fn paint_check(ui: &Ui, pal: &Pal, r: Rect, on: bool, resp: &Response) {
    let p = ui.painter();
    let radius = CornerRadius::same(4);
    if on {
        let fill = if resp.is_pointer_button_down_on() { mix(pal.accent, Color32::BLACK, 0.18) } else { pal.accent };
        p.rect_filled(r, radius, fill);
        let pt = |x: f32, y: f32| Pos2::new(r.left() + x * r.width(), r.top() + y * r.height());
        p.add(egui::Shape::line(vec![pt(0.25, 0.52), pt(0.43, 0.70), pt(0.76, 0.30)], Stroke::new(1.8, Color32::WHITE)));
    } else {
        let (fill, edge, edge_hover) = if pal.dark {
            (Color32::from_rgb(0x2C, 0x2C, 0x30), Color32::from_rgb(0x5E, 0x5E, 0x64), Color32::from_rgb(0x7C, 0x7C, 0x84))
        } else {
            (Color32::WHITE, Color32::from_rgb(0xB0, 0xB0, 0xB6), Color32::from_rgb(0x8E, 0x8E, 0x95))
        };
        let fill = if resp.is_pointer_button_down_on() { mix(fill, pal.accent, 0.15) } else { fill };
        p.rect(r, radius, fill, Stroke::new(1.0, if resp.hovered() { edge_hover } else { edge }), egui::StrokeKind::Inside);
    }
}

/// A section title inside a card, YA! Font's style: small, muted, sentence case.
pub fn section_title(ui: &mut Ui, pal: &Pal, title: &str) {
    ui.add_space(2.0);
    ui.label(egui::RichText::new(title).font(semibold(11.5)).color(pal.muted));
}

/// The main action of a card or window: filled with the accent colour, white text.
pub fn primary_button(ui: &mut Ui, pal: &Pal, text: &str, enabled: bool) -> Response {
    let font = FontId::proportional(13.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, Color32::WHITE);
    let size = Vec2::new(galley.size().x + 26.0, 26.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    if ui.is_rect_visible(rect) {
        let fill = if !enabled {
            mix(pal.card, pal.accent, 0.35)
        } else if resp.is_pointer_button_down_on() {
            mix(pal.accent, Color32::BLACK, 0.18)
        } else if resp.hovered() {
            mix(pal.accent, Color32::WHITE, 0.10)
        } else {
            pal.accent
        };
        ui.painter().rect_filled(rect, CornerRadius::same(7), fill);
        let col = if enabled { Color32::WHITE } else { Color32::from_white_alpha(150) };
        ui.painter().galley(rect.center() - galley.size() / 2.0, galley, col);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, text));
    resp
}

/// A quiet button with an icon before its name (toolbars of the cards).
pub fn tool_button(ui: &mut Ui, pal: &Pal, icon: &str, text: &str, tip: &str) -> Response {
    let font = FontId::proportional(12.5);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, pal.ink);
    let icon_w = if icon.is_empty() { 0.0 } else { 20.0 };
    let size = Vec2::new(galley.size().x + icon_w + 16.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if resp.is_pointer_button_down_on() {
            pal.sel
        } else if resp.hovered() {
            pal.hover
        } else if pal.dark {
            Color32::from_white_alpha(10)
        } else {
            Color32::from_black_alpha(8)
        };
        ui.painter().rect_filled(rect, CornerRadius::same(7), fill);
        let edge = if pal.dark { Color32::from_white_alpha(18) } else { Color32::from_black_alpha(18) };
        ui.painter().rect_stroke(rect, CornerRadius::same(7), Stroke::new(1.0, edge), egui::StrokeKind::Inside);
        let mut x = rect.left() + 8.0;
        if !icon.is_empty() {
            crate::icons::paint(ui, icon, Rect::from_center_size(Pos2::new(x + 8.0, rect.center().y), Vec2::splat(15.0)), pal.ink);
            x += icon_w;
        }
        ui.painter().galley(Pos2::new(x, rect.center().y - galley.size().y / 2.0), galley, pal.ink);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
    if tip.is_empty() {
        resp
    } else {
        resp.tip(tip)
    }
}

/// A thin rounded bar filled to `frac` (space used, progress).
pub fn bar(ui: &mut Ui, pal: &Pal, width: f32, frac: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 6.0), Sense::hover());
    let track = if pal.dark { Color32::from_white_alpha(24) } else { Color32::from_black_alpha(20) };
    ui.painter().rect_filled(rect, CornerRadius::same(3), track);
    let f = frac.clamp(0.0, 1.0);
    if f > 0.0 {
        let filled = Rect::from_min_size(rect.min, Vec2::new((rect.width() * f).max(6.0), rect.height()));
        ui.painter().rect_filled(filled, CornerRadius::same(3), color);
    }
}

/// A service's tile: its colour as a soft diagonal gradient in a rounded square, with the white
/// line icon of its kind (no logos: the colour and the name tell which one it is).
pub fn provider_tile(p: &egui::Painter, ctx: &egui::Context, rect: Rect, color: Color32, icon: &str) {
    // A service with its logo (brands.rs): its own tile, drawn at the screen's density.
    if icon.starts_with("brand:") {
        let px = (rect.width() * ctx.pixels_per_point()).round().clamp(16.0, 256.0) as u32;
        if let Some(tex) = crate::icons::tile_texture(ctx, [color.r(), color.g(), color.b()], icon, px, ctx.theme() == egui::Theme::Dark) {
            p.image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            return;
        }
    }
    let r = (rect.width() * 0.24).round().clamp(4.0, 40.0) as u8;
    p.rect_filled(rect, CornerRadius::same(r), mix(color, Color32::BLACK, 0.06));
    // A soft light from above: a lighter upper half, rounded at its top corners.
    let upper = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.center().y));
    p.rect_filled(upper, CornerRadius { nw: r, ne: r, sw: 0, se: 0 }, Color32::from_white_alpha(26));
    // A kind of storage: its line icon on its colour.
    let isz = (rect.width() * 0.52).round();
    crate::icons::paint_with(p, ctx, icon, Rect::from_center_size(rect.center(), Vec2::splat(isz)), Color32::WHITE);
}

/// A small coloured dot with a word beside it (a disk's state).
pub fn status_dot(ui: &mut Ui, color: Color32, text: &str, pal: &Pal) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(8.0, 16.0), Sense::hover());
        ui.painter().circle_filled(r.center(), 3.5, color);
        ui.label(egui::RichText::new(text).size(11.5).color(pal.muted));
    });
}

/// A labelled row of a form: the name on the left in a fixed column, the control on the right.
pub fn form_row<R>(ui: &mut Ui, pal: &Pal, label: &str, label_w: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(label_w, 24.0), Sense::hover());
        ui.painter().text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, label, FontId::proportional(12.5), pal.ink);
        add(ui)
    })
    .inner
}

/// `form_row` whose name shows `tip` as pop-up help.
pub fn form_row_tip<R>(ui: &mut Ui, pal: &Pal, label: &str, label_w: f32, tip: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        let (r, resp) = ui.allocate_exact_size(Vec2::new(label_w, 24.0), Sense::hover());
        ui.painter().text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, label, FontId::proportional(12.5), pal.ink);
        if !tip.is_empty() {
            resp.tip(tip);
        }
        add(ui)
    })
    .inner
}

/// A long path on one line, cut with «…» where it doesn't fit; the whole of it as pop-up help.
pub fn path_label(ui: &mut Ui, pal: &Pal, path: &str) -> Response {
    ui.add(egui::Label::new(egui::RichText::new(path).size(11.0).color(pal.muted)).truncate()).on_hover_text(path)
}

/// A single-line text field filling `width`.
pub fn text_field(ui: &mut Ui, value: &mut String, hint: &str, width: f32, password: bool) -> Response {
    // `desired_width` is the text's width: the margins (6 + 6) go around it, so the field takes
    // exactly `width` (wider fields pushed the cards out of place).
    let w = (width.min(ui.available_width()) - 12.0).max(24.0);
    ui.add(egui::TextEdit::singleline(value).hint_text(hint).desired_width(w).password(password).margin(egui::Margin::symmetric(6, 3)))
}
