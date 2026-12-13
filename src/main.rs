//! YA! Box on the desktop (macOS, Windows, Linux) and on iPhone and iPad: the whole app is the
//! library (src/lib.rs), which the Android package (mobile/) uses too.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> eframe::Result<()> {
    yabox::run()
}
