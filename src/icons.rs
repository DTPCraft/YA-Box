//! Interface icons: the Lucide line icons the YA! family uses (assets/icons, ISC licence) plus a
//! few drawn in the same line, rasterised with resvg at the size and screen density they are shown
//! at, white, and tinted when painted (like template images on macOS). Also YA! Box's own icon
//! and the files every installer needs (`--write-icons`).

use eframe::egui::{self, Color32, Pos2, Rect, TextureHandle, Ui};
use std::cell::RefCell;
use std::collections::HashMap;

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

/// A service's icon as a drawing: its colour in the family's rounded square, lighter at the
/// top, with the white line glyph of its kind (the disks show it in Finder, Explorer and on the
/// desktop).
pub fn service_svg(color: [u8; 3], glyph: &str) -> String {
    let inner = ICONS
        .iter()
        .find(|(n, _)| *n == glyph)
        .map(|(_, s)| {
            let start = s.find("<svg").and_then(|i| s[i..].find('>').map(|j| i + j + 1)).unwrap_or(0);
            let end = s.rfind("</svg>").unwrap_or(s.len());
            s[start..end].replace("currentColor", "#ffffff")
        })
        .unwrap_or_default();
    let light = |c: u8| (c as f32 + (255.0 - c as f32) * 0.18) as u8;
    let dark = |c: u8| (c as f32 * 0.86) as u8;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1024 1024\"><defs><linearGradient id=\"g\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#{:02X}{:02X}{:02X}\"/><stop offset=\"1\" stop-color=\"#{:02X}{:02X}{:02X}\"/></linearGradient></defs><rect x=\"100\" y=\"100\" width=\"824\" height=\"824\" rx=\"186\" fill=\"url(#g)\"/><g transform=\"translate(272 272) scale(20)\" fill=\"none\" stroke=\"#ffffff\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{inner}</g></svg>",
        light(color[0]),
        light(color[1]),
        light(color[2]),
        dark(color[0]),
        dark(color[1]),
        dark(color[2])
    )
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
