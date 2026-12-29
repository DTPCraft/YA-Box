//! YA! Box: mounts Box, Google Drive, OneDrive and every cloud CloudMounter offers (and many more
//! the engine knows) as disks of this computer, usable by every program; compares and syncs
//! folders both ways, finds duplicates, renames in bulk and indexes the disks' contents. The
//! engine is rclone, built from its own source in engine/rclone. Part of the YA! family (YA! Font,
//! YA! Design), with its look.
//!
//! - `--screenshot <file.png>`: opens the window without taking focus, draws about 120 frames,
//!   saves the window's picture and quits (the automatic checks use it).
//! - `--mount-all`: mounts the disks marked «Montar al iniciar» with the engine in the background
//!   and quits (what runs at login).
//! - `--selftest`: starts the engine, lists what it can mount, and stops it (no window).
//! - `--write-icons <folder>`: writes the app's icon at every size the installers need.
//! - `--version`.

/// A line for the terminal that never stops YA! Box when nobody reads it: Windows closes the
/// output of a windowed program that isn't waited for, and `println!` would stop with an error.
macro_rules! say {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), $($arg)*);
    }};
}

/// The same for error messages.
macro_rules! warn {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

mod app;
mod autostart;
mod brand;
mod brands;
mod dupes;
mod engine;
mod fmtx;
mod i18n;
mod identity;
mod menus;
mod desktop;
mod icons;
mod index;
mod model;
mod mounts;
mod paths;
mod pick;
mod providers;
mod rename;
mod selftest;
mod shell;
mod syncpairs;
mod textx;
mod theme;
mod ui_add;
mod ui_browse;
mod ui_drives;
mod ui_dupes;
mod ui_index;
mod ui_rename;
mod ui_settings;
mod ui_sync;

use eframe::egui;
use std::path::PathBuf;

/// Mounts the disks marked «Montar al iniciar» and returns (no window).
fn mount_all() -> i32 {
    let settings = model::Settings::load();
    crate::i18n::set(settings.lang.unwrap_or_else(crate::i18n::Lang::system));
    let (rc, _) = match engine::connect_or_start() {
        Ok(r) => r,
        Err(e) => {
            warn!("{e}");
            return 1;
        }
    };
    let types = rc.call("mount/types", serde_json::json!({})).ok().and_then(|v| v.get("mountTypes").and_then(|a| a.as_array()).map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_string)).collect())).unwrap_or_default();
    let caps = mounts::caps(types);
    let mounted: Vec<String> = rc
        .call("mount/listmounts", serde_json::json!({}))
        .ok()
        .and_then(|v| v.get("mountPoints").and_then(|a| a.as_array()).map(|a| a.iter().filter_map(|m| m.get("Fs").and_then(|s| s.as_str()).map(|s| s.split(':').next().unwrap_or("").to_string())).collect()))
        .unwrap_or_default();
    let mut failed = 0;
    for d in settings.drives.iter().filter(|d| d.auto_mount && !mounted.contains(&d.remote)) {
        let r = mounts::plan(d, &caps, settings.mount_method).and_then(|p| {
            mounts::prepare(&p.mount_point, &p.mount_type, &caps)?;
            rc.call_timeout("mount/mount", &p.params, std::time::Duration::from_secs(90))
        });
        match r {
            Ok(_) => say!("{}: montado", d.label),
            Err(e) => {
                warn!("{}: {e}", d.label);
                failed += 1;
            }
        }
    }
    if failed > 0 {
        1
    } else {
        0
    }
}

/// Checks the engine without a window: it starts, says what it can mount, and stops.
fn selftest() -> i32 {
    match engine::connect_or_start() {
        Ok((rc, started)) => {
            say!("motor: {}", engine::version(&rc));
            let types = rc.call("mount/types", serde_json::json!({})).unwrap_or_default();
            say!("montaje: {types}");
            let remotes = rc.call("config/listremotes", serde_json::json!({})).unwrap_or_default();
            say!("conexiones: {remotes}");
            if started {
                engine::stop(&rc);
            }
            0
        }
        Err(e) => {
            warn!("motor: {e}");
            1
        }
    }
}

static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// YABOX_TRACE_START=1: how long each step of the start takes, in the terminal.
pub(crate) fn trace(step: &str) {
    let t = START.get_or_init(std::time::Instant::now).elapsed();
    if std::env::var_os("YABOX_TRACE_START").is_some() {
        warn!("arranque: {:>6} ms  {step}", t.as_millis());
    }
}

pub fn run() -> eframe::Result<()> {
    trace("programa");
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version") {
        say!("{} {}", brand::NAME, brand::version_label());
        return Ok(());
    }
    if let Some(i) = args.iter().position(|a| a == "--write-icons") {
        let dir = args.get(i + 1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        match icons::write_app_icons(&dir) {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                warn!("no se pudieron escribir los iconos: {e}");
                std::process::exit(1);
            }
        }
    }
    // --disk-icons <folder>: every service's disk icon in the three systems' looks, light and
    // dark (to check the drawings).
    if let Some(i) = args.iter().position(|a| a == "--disk-icons") {
        let dir = args.get(i + 1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        let _ = std::fs::create_dir_all(&dir);
        let mut failed = 0;
        for p in providers::ALL {
            for style in [icons::DiskStyle::Mac, icons::DiskStyle::Windows, icons::DiskStyle::Linux] {
                for dark in [false, true] {
                    let svg = icons::disk_svg(p.color, p.symbol(), style, dark);
                    let name = format!("{}-{}-{}.png", p.id, style.code(), if dark { "dark" } else { "light" });
                    let _ = std::fs::write(dir.join(name.replace(".png", ".svg")), &svg);
                    if icons::svg_png(&svg, 256).and_then(|png| std::fs::write(dir.join(&name), png).map_err(|e| e.to_string())).is_err() {
                        failed += 1;
                    }
                }
            }
        }
        let sample: Vec<([u8; 3], &str)> = ["gdrive", "onedrive", "dropbox", "box", "pcloud", "mega", "s3", "webdav", "local"].iter().filter_map(|id| providers::by_id(id)).map(|p| (p.color, p.symbol())).collect();
        if icons::disk_sheet(&sample, 128).and_then(|png| std::fs::write(dir.join("sheet.png"), png).map_err(|e| e.to_string())).is_err() {
            failed += 1;
        }
        std::process::exit(if failed == 0 { 0 } else { 1 });
    }
    if args.iter().any(|a| a == "--mount-all") {
        std::process::exit(mount_all());
    }
    if args.iter().any(|a| a == "--selftest") {
        std::process::exit(selftest());
    }
    if let Some(i) = args.iter().position(|a| a == "--selftest-oauth") {
        let dir = args.get(i + 1).map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("yabox-oauth"));
        std::process::exit(selftest::oauth(&dir));
    }
    if let Some(i) = args.iter().position(|a| a == "--make-demo") {
        let dir = args.get(i + 1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("demo"));
        std::process::exit(selftest::make_demo(&dir));
    }
    if let Some(i) = args.iter().position(|a| a == "--selftest-full") {
        let dir = args.get(i + 1).map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("yabox-selftest"));
        std::process::exit(selftest::run(&dir));
    }
    let screenshot = args.iter().position(|a| a == "--screenshot").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    // YABOX_WINDOW=WxH opens the window at another size (checks of small screens).
    let size = std::env::var("YABOX_WINDOW").ok().and_then(|v| v.split_once('x').and_then(|(w, h)| Some([w.parse::<f32>().ok()?, h.parse::<f32>().ok()?]))).unwrap_or([1280.0, 800.0]);
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(size)
        .with_min_inner_size([980.0, 620.0])
        .with_title(brand::NAME)
        // Linux: the window's app id, as its .desktop file names it.
        .with_app_id(brand::ID)
        .with_icon(std::sync::Arc::new(icons::window_icon()));
    // macOS: the top bar lives in the title bar (Pixelmator Pro's unified look).
    #[cfg(target_os = "macos")]
    {
        viewport = viewport.with_fullsize_content_view(true).with_titlebar_shown(false).with_title_shown(false);
    }
    // --screenshot: the window opens without taking focus, so a check never gets in the way of
    // what the person is doing; on Windows also behind other windows (a covered window still
    // draws there; on macOS and Linux it may stop drawing, so it isn't lowered).
    if screenshot.is_some() {
        // A window nobody can see may never draw: this always ends the run.
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(150));
            warn!("screenshot: la ventana no se dibujó en 150 s");
            std::process::exit(2);
        });
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };
    graphics(&mut options.wgpu_options);
    // macOS: with --screenshot the app doesn't come to the front either.
    #[cfg(target_os = "macos")]
    {
        if screenshot.is_some() {
            options.event_loop_builder = Some(Box::new(|b| {
                use winit::platform::macos::EventLoopBuilderExtMacOS;
                b.with_activate_ignoring_other_apps(false);
            }));
        }
    }
    eframe::run_native(brand::NAME, options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, screenshot)))))
}

/// The graphics device asks only for what YA! Box draws with, at the screen's own resolution:
/// small graphics chips, phones and tablets refuse egui's desktop defaults.
fn graphics(cfg: &mut eframe::egui_wgpu::WgpuConfiguration) {
    use eframe::egui_wgpu::{wgpu, WgpuSetup, WgpuSetupCreateNew};
    cfg.wgpu_setup = WgpuSetup::CreateNew(WgpuSetupCreateNew {
        device_descriptor: std::sync::Arc::new(|adapter: &wgpu::Adapter| {
            let have = adapter.limits();
            let base = if adapter.get_info().backend == wgpu::Backend::Gl { wgpu::Limits::downlevel_webgl2_defaults() } else { wgpu::Limits::downlevel_defaults() };
            let mut limits = base.using_resolution(have.clone()).using_alignment(have.clone());
            limits.max_texture_dimension_2d = have.max_texture_dimension_2d.min(8192);
            wgpu::DeviceDescriptor { label: Some(brand::NAME), required_limits: limits, ..Default::default() }
        }),
        ..WgpuSetupCreateNew::without_display_handle()
    });
}

/// Android: the activity's entry point (the `mobile` package builds it into the APK). YA! Box's
/// folders go in the app's own storage, and downloads where the Files app sees them.
#[cfg(target_os = "android")]
pub fn run_android(app: winit::platform::android::activity::AndroidApp) -> eframe::Result<()> {
    if let Some(dir) = app.internal_data_path() {
        let tmp = dir.join("tmp");
        let _ = std::fs::create_dir_all(&tmp);
        std::env::set_var("HOME", &dir);
        // The engine's temporary files (Android has no writable /tmp).
        std::env::set_var("TMPDIR", &tmp);
    }
    if let Some(dir) = app.external_data_path() {
        std::env::set_var("YABOX_USER_FILES", &dir);
    }
    let mut options = eframe::NativeOptions { android_app: Some(app), ..Default::default() };
    graphics(&mut options.wgpu_options);
    eframe::run_native(brand::NAME, options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, None)))))
}
