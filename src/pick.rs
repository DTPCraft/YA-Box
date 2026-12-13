//! The system's windows for choosing files and folders (macOS, Windows, Linux). Phones and
//! tablets have none here: uploads are hidden there, and downloads go to YA! Box's own folder
//! (the Files app shows it on iPhone and iPad; Android/data/app.yabox/files on Android).

use std::path::PathBuf;

/// A folder (`title` is the window's title, when given).
pub fn folder(title: Option<&str>) -> Option<PathBuf> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let mut d = rfd::FileDialog::new();
        if let Some(t) = title {
            d = d.set_title(t);
        }
        d.pick_folder()
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = title;
        let dir = crate::paths::user_files();
        let _ = std::fs::create_dir_all(&dir);
        Some(dir)
    }
}

/// One file.
pub fn file() -> Option<PathBuf> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        rfd::FileDialog::new().pick_file()
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        None
    }
}

/// Several files.
pub fn files(title: &str) -> Option<Vec<PathBuf>> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        rfd::FileDialog::new().set_title(title).pick_files()
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = title;
        None
    }
}

/// A settings file of the engine (`.conf`), starting in `start`.
pub fn conf_file(start: PathBuf) -> Option<PathBuf> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        rfd::FileDialog::new().set_directory(start).add_filter("conf", &["conf"]).pick_file()
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = start;
        None
    }
}
