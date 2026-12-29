//! Builds the table of interface icons (assets/icons/*.svg) that src/icons.rs embeds.
//! Windows: puts YA! Box's icon and name into YABox.exe (Explorer, taskbar, installer).
//! macOS: puts a small Info.plist into the program itself (its __TEXT,__info_plist section), so
//! the program run on its own (outside the app bundle, as while developing) is called YA! Box in
//! the menu bar and has the app's id. In the app bundle, packaging/macos/Info.plist is used.
use std::fmt::Write as _;

fn main() {
    // The project's folder as it is now (read when the script runs: the folder may be renamed).
    let dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("assets/icons");
    println!("cargo:rerun-if-changed={}", dir.display());
    println!("cargo:rerun-if-changed=assets/yabox-drawing.svg");
    println!("cargo:rerun-if-changed=assets/yabox-logo.svg");
    println!("cargo:rerun-if-changed=build.rs");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter_map(|e| {
                    let p = e.path();
                    (p.extension().and_then(|x| x.to_str()) == Some("svg")).then(|| p.file_stem().unwrap().to_string_lossy().to_string())
                })
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    let mut out = String::from("pub static ICONS: &[(&str, &str)] = &[\n");
    for n in &names {
        let path = dir.join(format!("{n}.svg"));
        let _ = writeln!(out, "    ({n:?}, include_str!({:?})),", path.display().to_string());
    }
    out.push_str("];\n");
    let out_dir = std::env::var("OUT_DIR").unwrap();
    std::fs::write(std::path::Path::new(&out_dir).join("icons_table.rs"), out).unwrap();

    // The translations (assets/i18n/<code>.json; strings.json is the list of texts to translate).
    let i18n = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("assets/i18n");
    println!("cargo:rerun-if-changed={}", i18n.display());
    let mut langs: Vec<String> = std::fs::read_dir(&i18n)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter_map(|e| {
                    let p = e.path();
                    let stem = p.file_stem()?.to_string_lossy().to_string();
                    (p.extension().and_then(|x| x.to_str()) == Some("json") && stem != "strings").then_some(stem)
                })
                .collect()
        })
        .unwrap_or_default();
    langs.sort();
    let mut table = String::from("pub static LANG_FILES: &[(&str, &str)] = &[\n");
    for code in &langs {
        let path = i18n.join(format!("{code}.json"));
        let _ = writeln!(table, "    ({code:?}, include_str!({:?})),", path.display().to_string());
    }
    table.push_str("];\n");
    std::fs::write(std::path::Path::new(&out_dir).join("i18n_table.rs"), table).unwrap();

    // The build (asked for on 2026-12-29), «A20261229-1»: the stage (Cargo.toml's
    // [package.metadata.yabox] stage), the date it was built and which build of that day.
    // build.txt keeps it (packaging/next-build.sh writes the next one), so the installers GitHub
    // makes say the same as the app installed on this computer; YABOX_BUILD gives another.
    let manifest_dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    println!("cargo:rerun-if-changed={}", manifest_dir.join("build.txt").display());
    println!("cargo:rerun-if-env-changed=YABOX_BUILD");
    let stamp = build_stamp(&manifest_dir);
    println!("cargo:rustc-env=YABOX_BUILD_STAMP={stamp}");
    // Apple's build number takes digits and dots only: the date and the day's build, «20261229.1».
    let apple_build = format!("{}.{}", &stamp[1..9], &stamp[10..]);

    // YA! Box's own keys at each service, built into the program (so nobody who installs it has
    // to give any, as with CloudMounter or ExpanDrive): from the build's environment (GitHub's
    // secrets) or, for builds on this computer, from claves-servicios.env (not uploaded).
    let keys_file = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("claves-servicios.env");
    println!("cargo:rerun-if-changed={}", keys_file.display());
    if let Ok(text) = std::fs::read_to_string(&keys_file) {
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            let Some((name, value)) = line.split_once('=') else { continue };
            let (name, value) = (name.trim(), value.trim().trim_matches('"'));
            let wanted = name.starts_with("YABOX_") && (name.ends_with("_CLIENT_ID") || name.ends_with("_CLIENT_SECRET"));
            println!("cargo:rerun-if-env-changed={name}");
            if wanted && !value.is_empty() && std::env::var(name).map(|v| v.is_empty()).unwrap_or(true) {
                println!("cargo:rustc-env={name}={value}");
            }
        }
    }
    // iPhone and iPad: the engine is built into the app (engine/build-engine.sh ios makes
    // engine/bin/ios-arm64/libyaboxengine.a), with the system libraries it calls.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        let lib = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("engine/bin/ios-arm64");
        println!("cargo:rerun-if-changed={}", lib.join("libyaboxengine.a").display());
        println!("cargo:rustc-link-search=native={}", lib.display());
        println!("cargo:rustc-link-lib=static=yaboxengine");
        for fw in ["CoreFoundation", "Foundation", "Security", "SystemConfiguration"] {
            println!("cargo:rustc-link-lib=framework={fw}");
        }
        println!("cargo:rustc-link-lib=resolv");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
        let plist = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\">\n<dict>\n\
\t<key>CFBundleName</key>\n\t<string>YA! Box</string>\n\
\t<key>CFBundleDisplayName</key>\n\t<string>YA! Box</string>\n\
\t<key>CFBundleIdentifier</key>\n\t<string>app.yabox</string>\n\
\t<key>CFBundleShortVersionString</key>\n\t<string>{version}</string>\n\
\t<key>CFBundleVersion</key>\n\t<string>{apple_build}</string>\n\
\t<key>CFBundleInfoDictionaryVersion</key>\n\t<string>6.0</string>\n\
</dict>\n</plist>\n"
        );
        let path = std::path::Path::new(&out_dir).join("Info.plist");
        if std::fs::write(&path, plist).is_ok() {
            println!("cargo:rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__info_plist,{}", path.display());
        }
    }
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let ico = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("assets/icons-app/yabox.ico");
            let mut res = winresource::WindowsResource::new();
            if ico.exists() {
                res.set_icon(&ico.display().to_string());
            }
            res.set("ProductName", "YA! Box");
            res.set("FileDescription", "YA! Box");
            res.set("CompanyName", "YA! Box");
            // «1.0 (Build A20261229-1)», as the About window shows it.
            let v = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
            let short = v.strip_suffix(".0").filter(|s| s.matches('.').count() == 1).unwrap_or(&v).to_string();
            res.set("ProductVersion", &format!("{short} (Build {stamp})"));
            if let Err(e) = res.compile() {
                println!("cargo:warning=icon not embedded: {e}");
            }
        }
    }
}

/// Whether `s` is a build: a stage's letter (A, B, R or F), eight digits of date, a dash and the
/// day's number.
fn is_stamp(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 11 && b"ABRF".contains(&b[0]) && b[1..9].iter().all(u8::is_ascii_digit) && b[9] == b'-' && b[10..].iter().all(u8::is_ascii_digit)
}

/// This build: YABOX_BUILD, else build.txt, else (neither there) the stage with today's date and 1.
fn build_stamp(dir: &std::path::Path) -> String {
    let given = std::env::var("YABOX_BUILD").ok().map(|s| s.trim().to_string()).filter(|s| is_stamp(s));
    let kept = || std::fs::read_to_string(dir.join("build.txt")).ok().map(|s| s.trim().to_string()).filter(|s| is_stamp(s));
    if let Some(s) = given.or_else(kept) {
        return s;
    }
    let stage = std::fs::read_to_string(dir.join("Cargo.toml"))
        .ok()
        .and_then(|t| t.lines().find_map(|l| l.trim().strip_prefix("stage = \"").and_then(|r| r.chars().next())))
        .filter(|c| "ABRF".contains(*c))
        .unwrap_or('A');
    let days = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86_400).unwrap_or(0) as i64;
    let (y, m, d) = civil_from_days(days);
    format!("{stage}{y:04}{m:02}{d:02}-1")
}

/// Days since 1970-01-01 as year, month and day (Howard Hinnant's «civil_from_days»).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
