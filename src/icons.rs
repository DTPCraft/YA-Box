//! Interface icons: the Lucide line icons the YA! family uses (assets/icons, ISC licence) plus a
//! few drawn in the same line, rasterised with resvg at the size and screen density they are shown
//! at, white, and tinted when painted (like template images on macOS). Also YA! Box's own icon
//! and the files every installer needs (`--write-icons`).

use eframe::egui::{self, Color32, Pos2, Rect, TextureHandle, Ui};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;

include!(concat!(env!("OUT_DIR"), "/icons_table.rs"));

pub const APP_ICON_SVG: &str = include_str!("../assets/yabox-icon.svg");

thread_local! {
    static CACHE: RefCell<HashMap<(String, u32), Option<TextureHandle>>> = RefCell::new(HashMap::new());
}

fn svg_source(name: &str) -> Option<String> {
    let s = ICONS.iter().find(|(n, _)| *n == name)?.1;
    // White strokes, a touch thinner than Lucide's 2 px for a calmer, Apple-like line.
    Some(s.replace("currentColor", "#ffffff").replace("stroke-width=\"2\"", "stroke-width=\"1.8\""))
}

pub fn rasterize(svg: &str, px: u32) -> Option<resvg::tiny_skia::Pixmap> {
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(svg, &opt).ok()?;
    let size = tree.size();
    let scale = px as f32 / size.width().max(size.height());
    let mut pm = resvg::tiny_skia::Pixmap::new(px, px)?;
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pm.as_mut());
    Some(pm)
}

fn texture(ctx: &egui::Context, name: &str, px: u32) -> Option<TextureHandle> {
    let key = (name.to_string(), px);
    if let Some(t) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return t;
    }
    let made = svg_source(name).and_then(|svg| rasterize(&svg, px)).map(|pm| {
        let img = egui::ColorImage::from_rgba_premultiplied([px as usize, px as usize], pm.data());
        ctx.load_texture(format!("icon-{name}-{px}"), img, egui::TextureOptions::LINEAR)
    });
    CACHE.with(|c| c.borrow_mut().insert(key, made.clone()));
    made
}

/// Paints icon `name` filling `rect`, tinted with `color`.
pub fn paint(ui: &Ui, name: &str, rect: Rect, color: Color32) {
    paint_with(ui.painter(), ui.ctx(), name, rect, color);
}

pub fn paint_with(p: &egui::Painter, ctx: &egui::Context, name: &str, rect: Rect, color: Color32) {
    let ppp = ctx.pixels_per_point();
    let px = ((rect.width().max(rect.height())) * ppp).round().clamp(8.0, 256.0) as u32;
    if let Some(tex) = texture(ctx, name, px) {
        p.image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), color);
    }
}

/// YA! Box's icon as a texture (welcome, About).
pub fn app_icon(ctx: &egui::Context, px: u32) -> Option<TextureHandle> {
    let key = ("__app".to_string(), px);
    if let Some(t) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return t;
    }
    let made = rasterize(APP_ICON_SVG, px).map(|pm| {
        let img = egui::ColorImage::from_rgba_premultiplied([px as usize, px as usize], pm.data());
        ctx.load_texture("yabox-icon", img, egui::TextureOptions::LINEAR)
    });
    CACHE.with(|c| c.borrow_mut().insert(key, made.clone()));
    made
}

/// A drawing (SVG) as PNG bytes, `px` wide.
pub fn svg_png(svg: &str, px: u32) -> Result<Vec<u8>, String> {
    use image::ImageEncoder as _;
    let pm = rasterize(svg, px).ok_or("no se pudo dibujar el icono")?;
    let rgba = pm.take_demultiplied();
    let mut out = vec![];
    image::codecs::png::PngEncoder::new(&mut out).write_image(&rgba, px, px, image::ExtendedColorType::Rgba8).map_err(|e| e.to_string())?;
    Ok(out)
}

/// The app's icon at every size the installers use (`--write-icons <folder>`): `yabox-<n>.png`
/// from 16 to 1024 pixels (Linux), `yabox.icns` (the Mac) and `yabox.ico` (Windows: the small
/// sizes as 32-bit bitmaps, 256 as PNG); for iPhone and iPad `yabox-ios-1024.png` (the whole
/// square: iOS rounds its corners), and Android's launcher icons in `android/mipmap-*`.
pub fn write_app_icons(dir: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for px in [16, 32, 48, 64, 128, 256, 512, 1024] {
        std::fs::write(dir.join(format!("yabox-{px}.png")), svg_png(APP_ICON_SVG, px)?).map_err(|e| e.to_string())?;
    }
    std::fs::write(dir.join("yabox.ico"), ico_bytes(APP_ICON_SVG)?).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("yabox.icns"), icns_bytes(APP_ICON_SVG)?).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("yabox-ios-1024.png"), svg_png(&full_bleed(APP_ICON_SVG), 1024)?).map_err(|e| e.to_string())?;
    for (density, px) in [("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)] {
        let d = dir.join("android").join(format!("mipmap-{density}"));
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        std::fs::write(d.join("ic_launcher.png"), svg_png(APP_ICON_SVG, px)?).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The icon filling its whole square (iPhone and iPad draw their own rounded corners): the
/// rounded square of the drawing, without margins or corners.
pub fn full_bleed(svg: &str) -> String {
    svg.replace("viewBox=\"0 0 1024 1024\"", "viewBox=\"100 100 824 824\"")
        .replace("rx=\"186\"", "rx=\"0\"")
        .lines()
        .filter(|l| !l.contains("stroke-opacity=\"0.10\""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A drawing as a Windows .ico (16 to 256 pixels: the small sizes as 32-bit bitmaps, which every
/// Windows tool reads, and 256 as PNG).
pub fn ico_bytes(svg: &str) -> Result<Vec<u8>, String> {
    let sizes = [16u32, 24, 32, 48, 64, 128, 256];
    let mut images: Vec<Vec<u8>> = vec![];
    for &px in &sizes {
        if px == 256 {
            images.push(svg_png(svg, px)?);
            continue;
        }
        let rgba = rasterize(svg, px).ok_or("no se pudo dibujar el icono")?.take_demultiplied();
        let mask_row = px.div_ceil(32) * 4;
        let mut b = vec![];
        for v in [40u32, px, px * 2] {
            b.extend(v.to_le_bytes());
        }
        b.extend(1u16.to_le_bytes());
        b.extend(32u16.to_le_bytes());
        for v in [0u32, px * px * 4 + mask_row * px, 0, 0, 0, 0] {
            b.extend(v.to_le_bytes());
        }
        for y in (0..px).rev() {
            for x in 0..px {
                let i = ((y * px + x) * 4) as usize;
                b.extend([rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
            }
        }
        b.resize(b.len() + (mask_row * px) as usize, 0);
        images.push(b);
    }
    let mut ico = vec![];
    for v in [0u16, 1, sizes.len() as u16] {
        ico.extend(v.to_le_bytes());
    }
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (px, data) in sizes.iter().zip(&images) {
        let d = if *px >= 256 { 0 } else { *px as u8 };
        ico.extend([d, d, 0, 0]);
        ico.extend(1u16.to_le_bytes());
        ico.extend(32u16.to_le_bytes());
        ico.extend((data.len() as u32).to_le_bytes());
        ico.extend(offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for data in &images {
        ico.extend(data);
    }
    Ok(ico)
}

/// A drawing as the Mac's .icns, written here (iconutil refuses icon sets on recent macOS): one
/// PNG per size.
pub fn icns_bytes(svg: &str) -> Result<Vec<u8>, String> {
    let mut entries = vec![];
    for (code, px) in [(b"icp4", 16u32), (b"icp5", 32), (b"ic11", 32), (b"ic12", 64), (b"ic07", 128), (b"ic13", 256), (b"ic08", 256), (b"ic14", 512), (b"ic09", 512), (b"ic10", 1024)] {
        let png = svg_png(svg, px)?;
        entries.extend(code);
        entries.extend((png.len() as u32 + 8).to_be_bytes());
        entries.extend(png);
    }
    let mut icns = b"icns".to_vec();
    icns.extend((entries.len() as u32 + 8).to_be_bytes());
    icns.extend(entries);
    Ok(icns)
}


/// The drawing inside a line icon of assets/icons, in white (to place in a larger drawing).
fn glyph_paths(glyph: &str) -> String {
    ICONS
        .iter()
        .find(|(n, _)| *n == glyph)
        .map(|(_, s)| {
            let start = s.find("<svg").and_then(|i| s[i..].find('>').map(|j| i + j + 1)).unwrap_or(0);
            let end = s.rfind("</svg>").unwrap_or(s.len());
            s[start..end].replace("currentColor", "#ffffff")
        })
        .unwrap_or_default()
}

/// The look of the system YA! Box runs on, for the disks' icons.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiskStyle {
    /// A Mac's external disk: a soft aluminium (or graphite) slab.
    Mac,
    /// Windows 11's drive: flat, with a darker front edge and its light.
    Windows,
    /// GNOME's (Adwaita) drive: flat, two-tone, rounder.
    Linux,
}

impl DiskStyle {
    pub fn host() -> DiskStyle {
        if cfg!(target_os = "macos") {
            DiskStyle::Mac
        } else if cfg!(windows) {
            DiskStyle::Windows
        } else {
            DiskStyle::Linux
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            DiskStyle::Mac => "mac",
            DiskStyle::Windows => "win",
            DiskStyle::Linux => "linux",
        }
    }
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

/// The system's bold interface font (San Francisco, Segoe UI, Ubuntu, Cantarell, Noto, DejaVu,
/// Roboto), read once: the disks' letters are drawn in it, so they look like the system's own.
fn mark_font() -> Option<&'static [u8]> {
    static FONT: std::sync::OnceLock<Option<&'static [u8]>> = std::sync::OnceLock::new();
    *FONT.get_or_init(|| {
        let candidates = [
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/SFCompact.ttf",
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
            "C:\\Windows\\Fonts\\segoeuib.ttf",
            "C:\\Windows\\Fonts\\arialbd.ttf",
            "/usr/share/fonts/truetype/ubuntu/Ubuntu-B.ttf",
            "/usr/share/fonts/truetype/ubuntu/Ubuntu[wdth,wght].ttf",
            "/usr/share/fonts/opentype/cantarell/Cantarell-VF.otf",
            "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/system/fonts/Roboto-Regular.ttf",
        ];
        // The first one whose letters can be read as outlines (some system fonts keep theirs in
        // formats only the system reads).
        candidates.iter().filter_map(|p| crate::theme::map_font(p)).find(|b| letter_outline(b, 'A').map(|d| !d.is_empty()).unwrap_or(false))
    })
}

/// A letter's outline in a font (to check the font can be drawn from).
fn letter_outline(font: &[u8], c: char) -> Option<String> {
    let mut face = ttf_parser::Face::parse(font, 0).ok()?;
    let _ = face.set_variation(ttf_parser::Tag::from_bytes(b"wght"), 700.0);
    let mut path = PathData { d: String::new(), dx: 0.0 };
    face.outline_glyph(face.glyph_index(c)?, &mut path);
    Some(path.d)
}

/// A glyph's outline as SVG path data (font units, y downwards), shifted right by `dx`.
struct PathData {
    d: String,
    dx: f32,
}

impl ttf_parser::OutlineBuilder for PathData {
    fn move_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.d, "M{:.1} {:.1}", x + self.dx, -y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.d, "L{:.1} {:.1}", x + self.dx, -y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let _ = write!(self.d, "Q{:.1} {:.1} {:.1} {:.1}", x1 + self.dx, -y1, x + self.dx, -y);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let _ = write!(self.d, "C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}", x1 + self.dx, -y1, x2 + self.dx, -y2, x + self.dx, -y);
    }
    fn close(&mut self) {
        self.d.push('Z');
    }
}

/// Letters as a white drawing in the system's bold font, fitted into a `w`×`h` box centred on
/// (`cx`, `cy`) (the capitals' height fills `h`).
fn mark_svg(letters: &str, cx: f32, cy: f32, w: f32, h: f32) -> Option<String> {
    let mut face = ttf_parser::Face::parse(mark_font()?, 0).ok()?;
    // Variable fonts (San Francisco, Ubuntu, Cantarell): their bold.
    let _ = face.set_variation(ttf_parser::Tag::from_bytes(b"wght"), 700.0);
    let mut path = PathData { d: String::new(), dx: 0.0 };
    for c in letters.chars() {
        let g = face.glyph_index(c)?;
        face.outline_glyph(g, &mut path);
        path.dx += face.glyph_hor_advance(g).unwrap_or(0) as f32;
    }
    let width = path.dx.max(1.0);
    let cap = face.capital_height().map(|c| c as f32).filter(|c| *c > 0.0).unwrap_or(face.units_per_em() as f32 * 0.7);
    let scale = (w / width).min(h / cap);
    let (tx, ty) = (cx - width * scale / 2.0, cy + cap * scale / 2.0);
    Some(format!("<path d=\"{}\" fill=\"#ffffff\" transform=\"translate({tx:.1} {ty:.1}) scale({scale:.5})\"/>", path.d))
}

/// A service's look for a symbol (`brand:<id>`, else a line icon on the given colour).
fn look_of(color: [u8; 3], symbol: &str) -> crate::brands::Brand {
    if let Some(b) = symbol.strip_prefix("brand:").and_then(crate::brands::brand) {
        return b;
    }
    // The line icon of that name (as the icon table keeps it), else a cloud.
    let glyph = ICONS.iter().find(|(n, _)| *n == symbol).map(|(n, _)| *n).unwrap_or("cloud");
    crate::brands::Brand { body: color, logo: crate::brands::Logo::Glyph(glyph) }
}

/// The logo drawn in a `size` square centred on (`cx`, `cy`); `body` is the colour of what it
/// sits on (the parts cut out of a white logo).
fn logo_svg(logo: &crate::brands::Logo, body: [u8; 3], cx: f32, cy: f32, size: f32) -> String {
    use crate::brands::Logo;
    match logo {
        Logo::Svg(s) => format!("<g transform=\"translate({:.1} {:.1}) scale({:.4})\">{}</g>", cx - size / 2.0, cy - size / 2.0, size / 100.0, s.replace("BODY", &hex(body))),
        Logo::Letters(l) => {
            let (w, h) = if l.chars().count() > 2 { (size * 0.9, size * 0.34) } else { (size * 0.78, size * 0.46) };
            mark_svg(l, cx, cy, w, h).unwrap_or_default()
        }
        Logo::Glyph(g) => {
            let k = size * 0.8 / 24.0;
            format!(
                "<g transform=\"translate({:.1} {:.1}) scale({k:.3})\" fill=\"none\" stroke=\"#ffffff\" stroke-width=\"1.9\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</g>",
                cx - 12.0 * k,
                cy - 12.0 * k,
                glyph_paths(g)
            )
        }
    }
}

/// A mounted disk's icon (Finder, Explorer, the file managers, the desktop): a disk in the look
/// of the system it runs on (an external disk on the Mac, Windows 11's drive, GNOME's), light or
/// dark as the system is, its body in the service's corporate colour and the service's logo in
/// white, large on its face.
pub fn disk_svg(color: [u8; 3], symbol: &str, style: DiskStyle, dark: bool) -> String {
    let look = look_of(color, symbol);
    let lift = |c: [u8; 3], k: f32| hex(c.map(|v| (v as f32 + (255.0 - v as f32) * k) as u8));
    let sink = |c: [u8; 3], k: f32| hex(c.map(|v| (v as f32 * (1.0 - k)) as u8));
    // The body: its face (top to bottom) and its front band (top to bottom), the service's colour
    // lit from above (a touch deeper in the dark appearance).
    let c = look.body;
    let (face_top, face_bottom, band_top, band_bottom) = if dark {
        (lift(c, 0.12), sink(c, 0.22), sink(c, 0.30), sink(c, 0.58))
    } else {
        (lift(c, 0.26), sink(c, 0.04), sink(c, 0.10), sink(c, 0.40))
    };
    let defs = format!(
        "<defs>\
         <linearGradient id=\"face\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{face_top}\"/><stop offset=\"1\" stop-color=\"{face_bottom}\"/></linearGradient>\
         <linearGradient id=\"band\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{band_top}\"/><stop offset=\"1\" stop-color=\"{band_bottom}\"/></linearGradient>\
         <linearGradient id=\"sheen\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\"><stop offset=\"0\" stop-color=\"#FFFFFF\" stop-opacity=\"0.38\"/><stop offset=\"0.55\" stop-color=\"#FFFFFF\" stop-opacity=\"0\"/></linearGradient>\
         <radialGradient id=\"shadow\" cx=\"0.5\" cy=\"0.5\" r=\"0.5\"><stop offset=\"0\" stop-color=\"#000000\" stop-opacity=\"{}\"/><stop offset=\"1\" stop-color=\"#000000\" stop-opacity=\"0\"/></radialGradient>\
         </defs>",
        if dark { "0.55" } else { "0.32" }
    );
    let led = "<circle cx=\"0\" cy=\"0\" r=\"22\" fill=\"#30D158\" fill-opacity=\"0.28\"/><circle cx=\"0\" cy=\"0\" r=\"11\" fill=\"#34E05F\"/>";
    let body = match style {
        // An external disk seen from a little above: its face narrower at the back, a lit edge,
        // the logo large in the middle, and the front with its slot and its light.
        DiskStyle::Mac => {
            let face = "M300 96 H724 Q800 96 808 170 L870 716 Q878 790 802 790 H222 Q146 790 154 716 L216 170 Q224 96 300 96 Z";
            format!(
                "<ellipse cx=\"512\" cy=\"914\" rx=\"420\" ry=\"62\" fill=\"url(#shadow)\"/>\
                 <rect x=\"150\" y=\"732\" width=\"724\" height=\"168\" rx=\"66\" fill=\"url(#band)\"/>\
                 <rect x=\"150\" y=\"732\" width=\"724\" height=\"168\" rx=\"66\" fill=\"none\" stroke=\"#000000\" stroke-opacity=\"0.22\" stroke-width=\"4\"/>\
                 <rect x=\"236\" y=\"826\" width=\"520\" height=\"20\" rx=\"10\" fill=\"#000000\" fill-opacity=\"0.22\"/>\
                 <g transform=\"translate(806 836)\">{led}</g>\
                 <path d=\"{face}\" fill=\"url(#face)\"/>\
                 <path d=\"{face}\" fill=\"url(#sheen)\"/>\
                 <path d=\"{face}\" fill=\"none\" stroke=\"#FFFFFF\" stroke-opacity=\"{}\" stroke-width=\"7\"/>\
                 <path d=\"{face}\" fill=\"none\" stroke=\"#000000\" stroke-opacity=\"0.20\" stroke-width=\"3\"/>\
                 {}",
                if dark { "0.22" } else { "0.65" },
                logo_svg(&look.logo, c, 512.0, 440.0, 380.0)
            )
        }
        // Windows 11's drive: a wide slab, its top lighter, a darker front with the light at the
        // left; the logo on its top.
        DiskStyle::Windows => format!(
            "<ellipse cx=\"512\" cy=\"820\" rx=\"440\" ry=\"50\" fill=\"url(#shadow)\"/>\
             <rect x=\"96\" y=\"236\" width=\"832\" height=\"560\" rx=\"72\" fill=\"url(#face)\"/>\
             <path d=\"M96 652 H928 V724 A72 72 0 0 1 856 796 H168 A72 72 0 0 1 96 724 Z\" fill=\"url(#band)\"/>\
             <rect x=\"96\" y=\"236\" width=\"832\" height=\"560\" rx=\"72\" fill=\"url(#sheen)\"/>\
             <rect x=\"96\" y=\"236\" width=\"832\" height=\"560\" rx=\"72\" fill=\"none\" stroke=\"#000000\" stroke-opacity=\"0.22\" stroke-width=\"4\"/>\
             <rect x=\"170\" y=\"712\" width=\"132\" height=\"18\" rx=\"9\" fill=\"#34E05F\"/>\
             {}",
            logo_svg(&look.logo, c, 512.0, 440.0, 330.0)
        ),
        // GNOME's drive: rounder, two-tone, the light as a dot on its front.
        DiskStyle::Linux => format!(
            "<ellipse cx=\"512\" cy=\"836\" rx=\"420\" ry=\"52\" fill=\"url(#shadow)\"/>\
             <rect x=\"112\" y=\"220\" width=\"800\" height=\"592\" rx=\"110\" fill=\"url(#face)\"/>\
             <path d=\"M112 664 H912 V702 A110 110 0 0 1 802 812 H222 A110 110 0 0 1 112 702 Z\" fill=\"url(#band)\"/>\
             <rect x=\"112\" y=\"220\" width=\"800\" height=\"592\" rx=\"110\" fill=\"none\" stroke=\"#000000\" stroke-opacity=\"0.18\" stroke-width=\"4\"/>\
             <g transform=\"translate(812 740)\">{led}</g>\
             {}",
            logo_svg(&look.logo, c, 512.0, 440.0, 340.0)
        ),
    };
    // 10 % larger than its first drawing: the disk fills more of its icon.
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1024 1024\">{defs}<g transform=\"translate(512 500) scale(1.1) translate(-512 -500)\">{body}</g></svg>")
}

/// A service's tile in YA! Box's own window (lists, cards, the wizard): a rounded square in the
/// service's corporate colour with its logo in white.
pub fn tile_svg(color: [u8; 3], symbol: &str, dark: bool) -> String {
    let _ = dark;
    let look = look_of(color, symbol);
    let c = look.body;
    let (top, bottom) = (hex(c.map(|v| (v as f32 + (255.0 - v as f32) * 0.16) as u8)), hex(c.map(|v| (v as f32 * 0.88) as u8)));
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\"><defs><linearGradient id=\"t\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{top}\"/><stop offset=\"1\" stop-color=\"{bottom}\"/></linearGradient></defs>\
         <rect x=\"0\" y=\"0\" width=\"100\" height=\"100\" rx=\"24\" fill=\"url(#t)\"/>\
         <rect x=\"0.75\" y=\"0.75\" width=\"98.5\" height=\"98.5\" rx=\"23.5\" fill=\"none\" stroke=\"#000000\" stroke-opacity=\"0.10\" stroke-width=\"1.5\"/>{}</svg>",
        logo_svg(&look.logo, c, 50.0, 50.0, 70.0)
    )
}

/// A service's tile as a texture, at `px` pixels.
pub fn tile_texture(ctx: &egui::Context, color: [u8; 3], symbol: &str, px: u32, dark: bool) -> Option<TextureHandle> {
    let key = (format!("tile:{symbol}:{dark}:{:?}", color), px);
    if let Some(t) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return t;
    }
    let made = rasterize(&tile_svg(color, symbol, dark), px).map(|pm| {
        let img = egui::ColorImage::from_rgba_premultiplied([px as usize, px as usize], pm.data());
        ctx.load_texture(format!("tile-{symbol}-{px}"), img, egui::TextureOptions::LINEAR)
    });
    CACHE.with(|c| c.borrow_mut().insert(key, made.clone()));
    made
}

/// A sheet of disk icons to look at together: one row per service, one column per system and
/// theme (on a light or dark backdrop), as PNG.
pub fn disk_sheet(services: &[([u8; 3], &str)], cell: u32) -> Result<Vec<u8>, String> {
    use resvg::tiny_skia::{Color, Pixmap, PixmapPaint, Rect as SkRect, Transform};
    let looks = [(DiskStyle::Mac, false), (DiskStyle::Mac, true), (DiskStyle::Windows, false), (DiskStyle::Windows, true), (DiskStyle::Linux, false), (DiskStyle::Linux, true)];
    let (w, h) = (cell * looks.len() as u32, cell * services.len() as u32);
    let mut sheet = Pixmap::new(w, h).ok_or("hoja vacía")?;
    for (col, (style, dark)) in looks.iter().enumerate() {
        let bg = if *dark { Color::from_rgba8(30, 30, 32, 255) } else { Color::from_rgba8(242, 242, 245, 255) };
        let mut paint = resvg::tiny_skia::Paint::default();
        paint.set_color(bg);
        if let Some(r) = SkRect::from_xywh((col as u32 * cell) as f32, 0.0, cell as f32, h as f32) {
            sheet.fill_rect(r, &paint, Transform::identity(), None);
        }
        for (row, (color, glyph)) in services.iter().enumerate() {
            let pm = rasterize(&disk_svg(*color, glyph, *style, *dark), cell).ok_or("no se pudo dibujar")?;
            sheet.draw_pixmap((col as u32 * cell) as i32, (row as u32 * cell) as i32, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
    }
    use image::ImageEncoder as _;
    let rgba = sheet.take_demultiplied();
    let mut out = vec![];
    image::codecs::png::PngEncoder::new(&mut out).write_image(&rgba, w, h, image::ExtendedColorType::Rgba8).map_err(|e| e.to_string())?;
    Ok(out)
}

/// The window icon (straight RGBA).
pub fn window_icon() -> egui::IconData {
    match rasterize(APP_ICON_SVG, 256) {
        Some(pm) => egui::IconData { rgba: pm.take_demultiplied(), width: 256, height: 256 },
        None => egui::IconData::default(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_icon_draws() {
        for (name, _) in super::ICONS {
            let svg = super::svg_source(name).unwrap();
            assert!(super::rasterize(&svg, 32).is_some(), "{name} no se dibuja");
        }
        assert!(super::rasterize(super::APP_ICON_SVG, 64).is_some());
    }
}
