//! The app's name: what people see, and what its program, ids and folders are called.

/// The name people see (windows, menus, notices, installers).
pub const NAME: &str = "YA! Box";
/// The build (asked for on 2026-12-29): the stage's letter (A Alfa, B Beta, R Release Candidate,
/// F final), the date it was built (year, month, day) and, after the dash, which build of that
/// day: «A20261229-1». build.rs takes it from build.txt (packaging/next-build.sh).
pub const BUILD: &str = env!("YABOX_BUILD_STAMP");

/// The version as people read it: «1.0» (the third number only when it isn't 0, «1.0.1»).
pub fn version() -> String {
    let (major, minor, patch) = (env!("CARGO_PKG_VERSION_MAJOR"), env!("CARGO_PKG_VERSION_MINOR"), env!("CARGO_PKG_VERSION_PATCH"));
    if patch == "0" {
        format!("{major}.{minor}")
    } else {
        format!("{major}.{minor}.{patch}")
    }
}

/// The version with its build, as the About window shows it: «1.0 (Build A20261229-1)».
pub fn version_label() -> String {
    format!("{} (Build {BUILD})", version())
}

/// The name where only letters and digits fit (Linux package and program, file names).
pub const ID: &str = "yabox";
/// Its folders' name (data, caches, the index, the engine's settings).
pub const FOLDER: &str = "YA! Box";
/// The engine's program (rclone, built from engine/rclone), beside YA! Box's own (on iPhone and
/// iPad it is inside YA! Box's).
#[cfg_attr(any(target_os = "ios", target_os = "android"), allow(dead_code))]
pub const ENGINE: &str = if cfg!(windows) { "yabox-engine.exe" } else { "yabox-engine" };
// The id systems know it by, `app.yabox`, is written where each system reads it: the Info.plist
// files (packaging/macos and the one build.rs puts into the macOS program) and the login item
// (autostart.rs).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const BUNDLE_ID: &str = "app.yabox";
