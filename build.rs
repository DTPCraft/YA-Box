//! Builds the table of interface icons (assets/icons/*.svg) that src/icons.rs embeds.
//! Windows: puts YA! Box's icon and name into YABox.exe (Explorer, taskbar, installer).
//! macOS: puts a small Info.plist into the program itself (its __TEXT,__info_plist section), so
//! the program run on its own (outside the app bundle, as while developing) is called YA! Box in
//! the menu bar and has the app's id. In the app bundle, packaging/macos/Info.plist is used.
use std::fmt::Write as _;

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons");
    println!("cargo:rerun-if-changed={}", dir.display());
    println!("cargo:rerun-if-changed=assets/yabox-icon.svg");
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
\t<key>CFBundleVersion</key>\n\t<string>{version}</string>\n\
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
            let ico = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons-app/yabox.ico");
            let mut res = winresource::WindowsResource::new();
            if ico.exists() {
                res.set_icon(&ico.display().to_string());
            }
            res.set("ProductName", "YA! Box");
            res.set("FileDescription", "YA! Box");
            res.set("CompanyName", "YA! Box");
            if let Err(e) = res.compile() {
                println!("cargo:warning=icon not embedded: {e}");
            }
        }
    }
}
