//! The app's name: what people see, and what its program, ids and folders are called.

/// The name people see (windows, menus, notices, installers).
pub const NAME: &str = "YA! Box";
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
