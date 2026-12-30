//! Interface icons: the Lucide line icons the YA! family uses (assets/icons, ISC licence) plus a
//! few drawn in the same line, rasterised with resvg at the size and screen density they are shown
//! at, white, and tinted when painted (like template images on macOS). Also YA! Box's own icon
//! and the files every installer needs (`--write-icons`).

use eframe::egui::{self, Color32, Pos2, Rect, TextureHandle, Ui};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;

include!(concat!(env!("OUT_DIR"), "/icons_table.rs"));

/// The person's drawing for YA! Box's icon (2026-12-29, «YA! Box App Icon.svg» in the «YA! Iconos»
/// folder): the open box, the two arrows of syncing and the YA! family's asterisk.
pub const DRAWING_SVG: &str = include_str!("../assets/yabox-drawing.svg");
/// The «YA! Box» logotype, the person's too («YA! Box Logo.svg»; the About window).
pub const LOGO_SVG: &str = include_str!("../assets/yabox-logo.svg");

/// How a drawing is coloured: as drawn, for a dark tile or background, or in one colour (white).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Light,
    Dark,
    Mono,
}

/// An SVG's elements (what is inside its `<svg>`, in a group with the `<svg>`'s own style, such
/// as its fill rule and its round line joins) and their box in its own units, strokes included
/// (measured without its page size, so both are in the same units).
fn parts_of(svg: &str) -> (String, [f32; 4]) {
    let open = svg.find("<svg").and_then(|i| svg[i..].find('>').map(|j| (i, i + j + 1)));
    let start = open.map(|(_, e)| e).unwrap_or(0);
    let end = svg.rfind("</svg>").unwrap_or(svg.len());
    let style = open
        .and_then(|(s, e)| {
            let tag = &svg[s..e];
            let v = tag.find(" style=\"")? + 8;
            tag[v..].find('"').map(|n| tag[v..v + n].to_string())
        })
        .unwrap_or_default();
    let inner = format!("<g style=\"{style}\">{}</g>", &svg[start..end]);
    let bare = format!("<svg xmlns=\"http://www.w3.org/2000/svg\">{inner}</svg>");
    let bbox = resvg::usvg::Tree::from_str(&bare, &resvg::usvg::Options::default())
        .ok()
        .map(|t| {
            let r = t.root().abs_stroke_bounding_box();
            [r.x(), r.y(), r.width(), r.height()]
        })
        .unwrap_or([0.0, 0.0, 1024.0, 1024.0]);
    (inner, bbox)
}

fn drawing_parts() -> &'static (String, [f32; 4]) {
    static PARTS: std::sync::OnceLock<(String, [f32; 4])> = std::sync::OnceLock::new();
    PARTS.get_or_init(|| parts_of(DRAWING_SVG))
}

/// A colour as an SVG drawing writes it: `#RRGGBB`, `#RGB`, `rgb(r,g,b)`, `white` or `black`.
fn parse_color(v: &str) -> Option<[u8; 3]> {
    let v = v.trim();
    if let Some(h) = v.strip_prefix('#') {
        let h: String = if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h.to_string() };
        let n = u32::from_str_radix(&h, 16).ok().filter(|_| h.len() == 6)?;
        return Some([(n >> 16) as u8, (n >> 8) as u8, n as u8]);
    }
    if let Some(body) = v.strip_prefix("rgb(").and_then(|b| b.strip_suffix(')')) {
        let p: Vec<u8> = body.split(',').filter_map(|s| s.trim().parse().ok()).collect();
        return (p.len() == 3).then(|| [p[0], p[1], p[2]]);
    }
    match v.to_ascii_lowercase().as_str() {
        "white" => Some([255; 3]),
        "black" => Some([0; 3]),
        _ => None,
    }
}

/// Every fill and stroke colour of an SVG's elements (as attributes or in their `style`) changed
/// by `f` (whether it is a stroke, and the colour), which may leave it as it is (`None`).
fn map_paint(svg: &str, f: impl Fn(bool, [u8; 3]) -> Option<String>) -> String {
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    loop {
        let next = ["fill:", "stroke:", "fill=\"", "stroke=\""].iter().filter_map(|k| rest.find(k).map(|i| (i, *k))).min_by_key(|(i, _)| *i);
        let Some((i, key)) = next else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..i + key.len()]);
        rest = &rest[i + key.len()..];
        let end = rest.find([';', '"', '\'']).unwrap_or(rest.len());
        match parse_color(&rest[..end]).and_then(|c| f(key.starts_with("stroke"), c)) {
            Some(new) => out.push_str(&new),
            None => out.push_str(&rest[..end]),
        }
        rest = &rest[end..];
    }
    out
}

/// Whether a colour is one of the drawing's near-whites (the box's faces).
fn is_face(c: [u8; 3]) -> bool {
    c.iter().all(|v| *v >= 230)
}

fn recolor(inner: &str, look: Look) -> String {
    match look {
        Look::Light => inner.to_string(),
        // On dark: the box's faces dark like the tile, its lines and the arrows a lighter violet,
        // its sides a little lighter; the asterisk stays green.
        Look::Dark => map_paint(inner, |_, c| match c {
            c if is_face(c) => Some("#2C2A34".into()),
            [100, 50, 200] => Some("#9C7DFF".into()),
            [110, 60, 210] => Some("#7A50E4".into()),
            [64, 64, 135] => Some("#6E64C8".into()),
            _ => None,
        }),
        // One colour (Android's themed icons tint it): white where the drawing has colour, and the
        // faces cut out (black, in a mask: what they cover stays hidden, as in the drawing).
        Look::Mono => map_paint(&inner.replace("fill-opacity:0.95", "fill-opacity:1"), |_, c| Some(if is_face(c) { "#000000".into() } else { "#FFFFFF".into() })),
    }
}

/// The drawing fitted into a `size` square centred on (`cx`, `cy`).
fn drawing_in(cx: f32, cy: f32, size: f32, look: Look) -> String {
    let (inner, [x, y, w, h]) = drawing_parts();
    let k = size / w.max(*h);
    let (tx, ty) = (cx - (x + w / 2.0) * k, cy - (y + h / 2.0) * k);
    let drawing = format!("<g transform=\"translate({tx:.2} {ty:.2}) scale({k:.5})\">{}</g>", recolor(inner, look));
    if look == Look::Mono {
        // White through the drawing's own shapes (the cut-out faces hide what is under them).
        format!(
            "<defs><mask id=\"mono\" maskUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" width=\"1024\" height=\"1024\">{drawing}</mask></defs>\
             <rect width=\"1024\" height=\"1024\" fill=\"#FFFFFF\" mask=\"url(#mono)\"/>"
        )
    } else {
        drawing
    }
}

/// The YA! family's tile (YA! Font's and YA! Design's): a rounded square of continuous curvature
/// round (`cx`, `cy`), `r` from the centre to each side.
fn squircle(cx: f32, cy: f32, r: f32) -> String {
    let n = 5.0f32;
    let mut d = String::new();
    for i in 0..=240 {
        let a = i as f32 / 240.0 * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        let x = cx + r * c.signum() * c.abs().powf(2.0 / n);
        let y = cy + r * s.signum() * s.abs().powf(2.0 / n);
        let _ = write!(d, "{}{x:.2},{y:.2} ", if i == 0 { "M" } else { "L" });
    }
    d.push('Z');
    d
}

/// The drawing's size on the icon's 1024 points (its tile is 824): 598, the share of the tile YA!
/// Font's drawing takes (asked for on 2026-12-29: YA! Box's icon in its tile as YA! Font's).
const DRAWING_ON_TILE: f32 = 598.0;
/// The tile's colours, light (top, bottom) and dark.
const TILE_LIGHT: (&str, &str) = ("#FFFFFF", "#F1EEF8");
const TILE_DARK: (&str, &str) = ("#3A3843", "#23212A");
/// The colour behind the drawing where the system draws the tile itself (Android's adaptive icon),
/// by day and at night (as YA! Font's).
pub const TILE_COLOR: &str = "#FFFFFF";
pub const TILE_COLOR_NIGHT: &str = "#23212A";

/// The icon on the YA! family's tile, drawn as YA! Font draws its own (its src/appicon.rs,
/// 2026-12-29): the outline macOS apps share (824 of the 1024 points), Apple's shadow 12 points
/// straight down (ten outlines growing to 14 points as they fade), the plate light or dark with a
/// hairline edge, macOS 26's glass edge (a light rim inside the outline, brightest at the top left,
/// and the bottom edge a little darker, as light falls from above) and the drawing in the middle.
fn compose_icon(dark: bool) -> String {
    let tile = squircle(512.0, 512.0, 412.0);
    let (top, bottom) = if dark { TILE_DARK } else { TILE_LIGHT };
    let mut defs = format!(
        "<path id=\"t\" d=\"{tile}\"/><clipPath id=\"inside\"><path d=\"{tile}\"/></clipPath>\
         <linearGradient id=\"plate\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"100\" x2=\"0\" y2=\"924\"><stop offset=\"0\" stop-color=\"{top}\"/><stop offset=\"1\" stop-color=\"{bottom}\"/></linearGradient>\
         <linearGradient id=\"shade\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"{:.2}\" x2=\"0\" y2=\"924\"><stop offset=\"0\" stop-color=\"#000000\" stop-opacity=\"0\"/><stop offset=\"1\" stop-color=\"#000000\" stop-opacity=\"{:.4}\"/></linearGradient>",
        100.0 + 824.0 * 0.82,
        (if dark { 40.0 } else { 14.0 }) / 255.0
    );
    let mut shadow = String::new();
    for i in 0..10 {
        let k = i as f32 / 9.0;
        let alpha = ((if dark { 30.0 } else { 20.0 }) * (1.0 - k * 0.85)).round().max(1.0) / 255.0;
        let s = (412.0 + 14.0 * k) / 412.0;
        let _ = write!(shadow, "<use xlink:href=\"#t\" transform=\"translate(512 524) scale({s:.5}) translate(-512 -512)\" fill=\"#000000\" fill-opacity=\"{alpha:.4}\"/>");
    }
    // The glass edge: three rims (32, 14 and 5 points wide, half of each inside the tile), each
    // fading from the top left to the bottom right.
    let (strong, weak): (u32, u32) = if dark { (110, 26) } else { (235, 90) };
    let mut rims = String::new();
    for (n, (width, div)) in [(32, 5), (14, 2), (5, 1)].into_iter().enumerate() {
        let (a, b) = (strong / div, weak / div);
        let _ = write!(
            defs,
            "<linearGradient id=\"rim{n}\" gradientUnits=\"userSpaceOnUse\" x1=\"100\" y1=\"100\" x2=\"924\" y2=\"924\"><stop offset=\"0\" stop-color=\"#FFFFFF\" stop-opacity=\"{:.4}\"/><stop offset=\"0.55\" stop-color=\"#FFFFFF\" stop-opacity=\"{:.4}\"/><stop offset=\"1\" stop-color=\"#FFFFFF\" stop-opacity=\"{:.4}\"/></linearGradient>",
            a as f32 / 255.0,
            ((a + b) / 3) as f32 / 255.0,
            b as f32 / 255.0
        );
        let _ = write!(rims, "<use xlink:href=\"#t\" fill=\"none\" stroke=\"url(#rim{n})\" stroke-width=\"{width}\"/>");
    }
    let (edge, edge_opacity) = if dark { ("#FFFFFF", 28.0 / 255.0) } else { ("#000000", 30.0 / 255.0) };
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" viewBox=\"0 0 1024 1024\">\n\
         <!-- YA! Box's icon (the person's drawing, 2026-12-29), on the YA! family's tile, as YA! Font's. -->\n\
         <defs>{defs}</defs>\n{shadow}\n\
         <use xlink:href=\"#t\" fill=\"url(#plate)\"/>\n\
         <use xlink:href=\"#t\" fill=\"none\" stroke=\"{edge}\" stroke-opacity=\"{edge_opacity:.4}\" stroke-width=\"2\"/>\n\
         <g clip-path=\"url(#inside)\">{rims}<use xlink:href=\"#t\" fill=\"none\" stroke=\"url(#shade)\" stroke-width=\"10\"/></g>\n\
         {}\n</svg>\n",
        drawing_in(512.0, 512.0, DRAWING_ON_TILE, if dark { Look::Dark } else { Look::Light })
    )
}

/// YA! Box's icon: the person's drawing on the family's tile, light, or dark (the window's dark
/// appearance).
pub fn app_svg(dark: bool) -> &'static str {
    static LIGHT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    static DARK: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    if dark {
        DARK.get_or_init(|| compose_icon(true))
    } else {
        LIGHT.get_or_init(|| compose_icon(false))
    }
}

/// The «YA! Box» logotype cut to its own size (and lighter on a dark background).
pub fn wordmark_svg(dark: bool) -> String {
    static PARTS: std::sync::OnceLock<(String, [f32; 4])> = std::sync::OnceLock::new();
    let (inner, [x, y, w, h]) = PARTS.get_or_init(|| parts_of(LOGO_SVG));
    let inner = if dark { map_paint(inner, |_, c| (c == [100, 50, 200]).then(|| "#A68BFF".to_string())) } else { inner.clone() };
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{x:.2} {y:.2} {w:.2} {h:.2}\">{inner}</svg>")
}

/// The logotype's width over its height.
pub fn wordmark_aspect() -> f32 {
    let (_, [_, _, w, h]) = parts_of(LOGO_SVG);
    if h > 0.0 {
        w / h
    } else {
        3.0
    }
}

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

/// YA! Box's icon as a texture (the wizard, About), light or dark as the window is.
pub fn app_icon(ctx: &egui::Context, px: u32) -> Option<TextureHandle> {
    let dark = ctx.theme() == egui::Theme::Dark;
    let key = (format!("__app:{dark}"), px);
    if let Some(t) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return t;
    }
    let made = rasterize(app_svg(dark), px).map(|pm| {
        let img = egui::ColorImage::from_rgba_premultiplied([px as usize, px as usize], pm.data());
        ctx.load_texture("yabox-icon", img, egui::TextureOptions::LINEAR)
    });
    CACHE.with(|c| c.borrow_mut().insert(key, made.clone()));
    made
}

/// The «YA! Box» logotype as a texture `px` wide (and its height), light or dark as the window is.
pub fn wordmark_texture(ctx: &egui::Context, px: u32) -> Option<(TextureHandle, [u32; 2])> {
    let dark = ctx.theme() == egui::Theme::Dark;
    let h = ((px as f32) / wordmark_aspect()).round().max(1.0) as u32;
    let key = (format!("__logo:{dark}"), px);
    if let Some(t) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return t.map(|t| (t, [px, h]));
    }
    let made = (|| {
        let tree = resvg::usvg::Tree::from_str(&wordmark_svg(dark), &resvg::usvg::Options::default()).ok()?;
        let size = tree.size();
        let mut pm = resvg::tiny_skia::Pixmap::new(px, h)?;
        let k = px as f32 / size.width();
        resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(k, k), &mut pm.as_mut());
        let img = egui::ColorImage::from_rgba_premultiplied([px as usize, h as usize], pm.data());
        Some(ctx.load_texture("yabox-logo", img, egui::TextureOptions::LINEAR))
    })();
    CACHE.with(|c| c.borrow_mut().insert(key, made.clone()));
    made.map(|t| (t, [px, h]))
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

/// The sizes of the icon theme on Linux (every view of the file managers and menus: lists, icons
/// small to huge; the drawing itself, scalable, for the rest).
pub const LINUX_SIZES: [u32; 11] = [16, 22, 24, 32, 48, 64, 96, 128, 256, 512, 1024];

/// The sizes in the Windows .ico files: Explorer's views (details, lists, small to extra-large
/// icons, tiles) at every screen scale from 100 to 400 %.
pub const ICO_SIZES: [u32; 15] = [16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 128, 256];

/// The Android launcher icon's sizes: its folder under res/ and its width in pixels.
pub const ANDROID_ICONS: [(&str, u32); 5] = [("mipmap-mdpi", 48), ("mipmap-hdpi", 72), ("mipmap-xhdpi", 96), ("mipmap-xxhdpi", 144), ("mipmap-xxxhdpi", 192)];

/// The layered icon's description (Icon Composer's .icon): the tile's light gradient and one layer,
/// the drawing, with a soft shadow, for every square icon (Mac, iPhone, iPad). macOS and iOS 26
/// draw its tile and light, and make its dark, tinted and clear looks by themselves.
pub const LAYERED_ICON_JSON: &str = r#"{
  "fill" : {
    "linear-gradient" : [
      "srgb:1.00000,1.00000,1.00000,1.00000",
      "srgb:0.94510,0.93333,0.97255,1.00000"
    ]
  },
  "groups" : [
    {
      "layers" : [
        {
          "image-name" : "dibujo.svg",
          "name" : "dibujo"
        }
      ],
      "shadow" : {
        "kind" : "neutral",
        "opacity" : 0.5
      },
      "translucency" : {
        "enabled" : false,
        "value" : 0.5
      }
    }
  ],
  "supported-platforms" : {
    "squares" : "shared"
  }
}
"#;

/// Android's adaptive icon (its launcher masks it to its own shape) with its monochrome layer for
/// themed icons, which follow the light and dark themes (Android 13 and later).
pub const ANDROID_ADAPTIVE_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/ic_launcher_background"/>
    <foreground android:drawable="@mipmap/ic_launcher_foreground"/>
    <monochrome android:drawable="@mipmap/ic_launcher_monochrome"/>
</adaptive-icon>
"#;

/// The drawing alone on a 1024 canvas, as large as it is on a tile that fills `tile` of it.
fn drawing_svg(tile: f32, look: Look) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1024 1024\">{}</svg>\n",
        drawing_in(512.0, 512.0, DRAWING_ON_TILE * tile / 824.0, look)
    )
}

/// The layered icon's drawing layer: the drawing filling the canvas as it fills the tile.
pub fn layered_icon_drawing() -> String {
    drawing_svg(1024.0, Look::Light)
}

/// iPhone and iPad: the tile filling the whole square (iOS rounds the corners itself and shows
/// transparent pixels as black).
fn ios_icon_svg() -> String {
    let (top, bottom) = TILE_LIGHT;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1024 1024\"><defs><linearGradient id=\"tile\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{top}\"/><stop offset=\"1\" stop-color=\"{bottom}\"/></linearGradient></defs>\
         <rect width=\"1024\" height=\"1024\" fill=\"url(#tile)\"/>{}</svg>\n",
        drawing_in(512.0, 512.0, DRAWING_ON_TILE * 1024.0 / 824.0, Look::Light)
    )
}

/// The iPhone and iPad icon as PNG without transparency (red, green, blue), `px` wide.
fn ios_icon_png(px: u32) -> Result<Vec<u8>, String> {
    use image::ImageEncoder as _;
    let rgba = rasterize(&ios_icon_svg(), px).ok_or("no se pudo dibujar el icono")?.take_demultiplied();
    let rgb: Vec<u8> = rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let mut out = vec![];
    image::codecs::png::PngEncoder::new(&mut out).write_image(&rgb, px, px, image::ExtendedColorType::Rgb8).map_err(|e| e.to_string())?;
    Ok(out)
}

/// The app's icon at every size the installers use (`--write-icons <folder>`), for every system
/// and every view of its files, light and dark (asked for on 2026-12-28, as YA! Design's):
/// - Linux: `yabox-<n>.png` at `LINUX_SIZES` (the icon theme's apps) and `yabox.svg` (scalable);
/// - Windows: `yabox.ico` at `ICO_SIZES` (up to 48 as 32-bit bitmaps, which every Windows tool
///   reads, the larger ones as PNG); kept as assets/icons-app/yabox.ico, which build.rs puts
///   inside YABox.exe;
/// - the Mac: `yabox.icns` (16 to 512 points, 1× and 2×) and `YABox.icon` (layered: macOS 26
///   makes its dark, tinted and clear looks from it; packaging/macos/build-dmg.sh compiles it);
/// - iPhone and iPad: `yabox-ios-1024.png` (kept as packaging/ios/AppIcon-1024.png) and the same
///   layered icon for iOS 26's dark and tinted looks;
/// - Android: `android/<mipmap-…>/ic_launcher.png` (older launchers), the adaptive icon's
///   foreground and monochrome layers (themed icons, light and dark), its night foreground
///   (`mipmap-night-…`), `mipmap-anydpi-v26/ic_launcher.xml` and `values[-night]/
///   ic_launcher_background.xml` (all kept in mobile/res);
/// - `yabox-dark-<n>.png` and `yabox-dark.svg`: the icon on the dark tile (the window's own icon
///   in its dark appearance).
pub fn write_app_icons(dir: &std::path::Path) -> Result<(), String> {
    let write = |p: std::path::PathBuf, bytes: &[u8]| -> Result<(), String> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, bytes).map_err(|e| e.to_string())
    };
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for px in LINUX_SIZES {
        write(dir.join(format!("yabox-{px}.png")), &svg_png(app_svg(false), px)?)?;
        write(dir.join(format!("yabox-dark-{px}.png")), &svg_png(app_svg(true), px)?)?;
    }
    write(dir.join("yabox.svg"), app_svg(false).as_bytes())?;
    write(dir.join("yabox-dark.svg"), app_svg(true).as_bytes())?;
    write(dir.join("yabox.ico"), &ico_bytes(app_svg(false))?)?;
    write(dir.join("yabox.icns"), &icns_bytes(app_svg(false))?)?;
    write(dir.join("yabox-ios-1024.png"), &ios_icon_png(1024)?)?;
    write(dir.join("YABox.icon").join("icon.json"), LAYERED_ICON_JSON.as_bytes())?;
    write(dir.join("YABox.icon").join("Assets").join("dibujo.svg"), layered_icon_drawing().as_bytes())?;
    let android = dir.join("android");
    // The layers are 108 dp to the icon's 48; the launcher shows their middle 72 dp as the tile (as
    // YA! Font's), and the drawing takes the same share of it as on the tile, inside the 66 dp
    // circle every launcher keeps whole. At night (the system's dark theme) the drawing in its dark
    // look on the family's dark tile colour.
    let tile = 1024.0 * 72.0 / 108.0;
    for (folder, px) in ANDROID_ICONS {
        write(android.join(folder).join("ic_launcher.png"), &svg_png(app_svg(false), px)?)?;
        let layer = px * 108 / 48;
        write(android.join(folder).join("ic_launcher_foreground.png"), &svg_png(&drawing_svg(tile, Look::Light), layer)?)?;
        write(android.join(folder).join("ic_launcher_monochrome.png"), &svg_png(&drawing_svg(tile, Look::Mono), layer)?)?;
        let night = folder.replace("mipmap-", "mipmap-night-");
        write(android.join(night).join("ic_launcher_foreground.png"), &svg_png(&drawing_svg(tile, Look::Dark), layer)?)?;
    }
    write(android.join("mipmap-anydpi-v26").join("ic_launcher.xml"), ANDROID_ADAPTIVE_XML.as_bytes())?;
    let background = |c: &str| format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n    <color name=\"ic_launcher_background\">{c}</color>\n</resources>\n");
    write(android.join("values").join("ic_launcher_background.xml"), background(TILE_COLOR).as_bytes())?;
    write(android.join("values-night").join("ic_launcher_background.xml"), background(TILE_COLOR_NIGHT).as_bytes())
}

/// A drawing as a Windows .ico at `ICO_SIZES`: up to 48 pixels as 32-bit bitmaps (which every
/// Windows tool reads), the larger sizes as PNG.
pub fn ico_bytes(svg: &str) -> Result<Vec<u8>, String> {
    let sizes = ICO_SIZES;
    let mut images: Vec<Vec<u8>> = vec![];
    for &px in &sizes {
        if px > 48 {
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

/// macOS: the Dock's icon while YA! Box runs, light or dark as the system is (eframe sets it only
/// once, at the start). The pixels are copied into the image (it keeps its own).
#[cfg(target_os = "macos")]
pub fn set_dock_icon(dark: bool) {
    use objc2::AnyThread as _;
    use objc2_app_kit::{NSApplication, NSBitmapImageRep, NSDeviceRGBColorSpace, NSImage};
    use objc2_foundation::{MainThreadMarker, NSSize};
    let Some(mtm) = MainThreadMarker::new() else { return };
    let px = 512u32;
    let Some(pm) = rasterize(app_svg(dark), px) else { return };
    let rgba = pm.take_demultiplied();
    unsafe {
        let Some(rep) = NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            px as isize,
            px as isize,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            (px * 4) as isize,
            32,
        ) else {
            return;
        };
        let data = rep.bitmapData();
        if data.is_null() {
            return;
        }
        std::ptr::copy_nonoverlapping(rgba.as_ptr(), data, rgba.len().min((px * px * 4) as usize));
        let image = NSImage::initWithSize(NSImage::alloc(), NSSize::new(px as f64, px as f64));
        image.addRepresentation(&rep);
        NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&image));
    }
}

/// The window icon (straight RGBA), light or dark as the system is when YA! Box starts.
pub fn window_icon() -> egui::IconData {
    match rasterize(app_svg(crate::theme::system_is_dark()), 256) {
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
        for dark in [false, true] {
            assert!(super::rasterize(super::app_svg(dark), 64).is_some());
        }
    }

    /// The person's drawing is measured by what is drawn, and lands whole inside the tile (as large
    /// in it as YA! Font's, clear of its rounded corners).
    #[test]
    fn drawing_fits_the_tile() {
        let (_, [x, y, w, h]) = super::drawing_parts();
        assert!(*w > 50.0 && *h > 50.0, "medida del dibujo: {x} {y} {w} {h}");
        // The drawing alone, as large as on the tile: every pixel of it inside the tile's shape.
        let px = 256u32;
        let alone = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1024 1024\">{}</svg>", super::drawing_in(512.0, 512.0, super::DRAWING_ON_TILE, super::Look::Light));
        let pm = super::rasterize(&alone, px).unwrap();
        let r = 412.0 * px as f32 / 1024.0;
        let (mut drawn, mut lo, mut hi) = (0usize, [px; 2], [0u32; 2]);
        for yy in 0..px {
            for xx in 0..px {
                if pm.pixel(xx, yy).map(|p| p.alpha()).unwrap_or(0) > 24 {
                    drawn += 1;
                    lo = [lo[0].min(xx), lo[1].min(yy)];
                    hi = [hi[0].max(xx), hi[1].max(yy)];
                    let (dx, dy) = ((xx as f32 + 0.5 - px as f32 / 2.0).abs() / r, (yy as f32 + 0.5 - px as f32 / 2.0).abs() / r);
                    assert!(dx.powi(5) + dy.powi(5) <= 1.0, "el dibujo se sale del recuadro en {xx},{yy}");
                }
            }
        }
        // As large in the tile as YA! Font's drawing: 598 of the icon's 1024 points, its longer side.
        let side = super::DRAWING_ON_TILE * px as f32 / 1024.0;
        let longer = (hi[0] - lo[0]).max(hi[1] - lo[1]) as f32 + 1.0;
        assert!((longer - side).abs() <= 3.0, "el dibujo mide {longer} píxeles de {px}; el de YA! Font, {side}");
        assert!(drawn as f32 > side * side / 4.0, "el dibujo ocupa su recuadro ({drawn} píxeles)");
        // The icon's corners stay clear (the tile is rounded) and its middle is drawn on.
        let icon = super::rasterize(super::app_svg(false), 128).unwrap();
        assert_eq!(icon.pixel(1, 1).map(|p| p.alpha()), Some(0));
        assert!(icon.pixel(64, 64).map(|p| p.alpha()).unwrap_or(0) > 0);
        let (_, [_, _, lw, lh]) = super::parts_of(super::LOGO_SVG);
        assert!(lw > lh * 2.0, "el logotipo es más ancho que alto: {lw} × {lh}");
    }

    /// The drawing's own colours are found and changed for the dark icon and the one-colour one.
    #[test]
    fn drawing_takes_each_look() {
        let (inner, _) = super::drawing_parts();
        let dark = super::recolor(inner, super::Look::Dark);
        assert!(dark.contains("#9C7DFF") && dark.contains("#2C2A34"), "el icono oscuro cambia sus colores");
        let mono = super::recolor(inner, super::Look::Mono);
        assert!(!mono.contains("rgb("), "el icono de un color no deja colores");
        assert_eq!(super::parse_color("rgb(100,50,200)"), Some([100, 50, 200]));
        assert_eq!(super::parse_color("#fff"), Some([255, 255, 255]));
        assert!(super::wordmark_svg(true).contains("#A68BFF"));
    }
}
