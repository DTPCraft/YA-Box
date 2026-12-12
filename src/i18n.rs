//! YA! Box speaks Spanish and English: every text is written in both where it is used,
//! `t("Discos", "Disks")`, and the language chosen in Settings (or the system's) picks one.

use std::sync::atomic::{AtomicU8, Ordering};

static LANG: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize, Default)]
pub enum Lang {
    #[default]
    Es,
    En,
}

impl Lang {
    /// The system's language: English when it says so, Spanish otherwise (the family's own).
    pub fn system() -> Lang {
        let vars = ["LC_ALL", "LC_MESSAGES", "LANG"];
        for v in vars {
            if let Ok(val) = std::env::var(v) {
                if !val.is_empty() {
                    return if val.to_ascii_lowercase().starts_with("en") { Lang::En } else { Lang::Es };
                }
            }
        }
        #[cfg(target_os = "macos")]
        {
            if let Ok(out) = std::process::Command::new("defaults").args(["read", "-g", "AppleLanguages"]).output() {
                let s = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
                let first = s.split(['"', ',', '(', '\n', ' ']).find(|w| w.len() >= 2).unwrap_or("");
                if first.starts_with("en") {
                    return Lang::En;
                }
            }
        }
        Lang::Es
    }
}

pub fn set(lang: Lang) {
    LANG.store(if lang == Lang::En { 1 } else { 0 }, Ordering::Relaxed);
}

pub fn current() -> Lang {
    if LANG.load(Ordering::Relaxed) == 1 {
        Lang::En
    } else {
        Lang::Es
    }
}

/// The text in the language in use.
pub fn t(es: &'static str, en: &'static str) -> &'static str {
    if LANG.load(Ordering::Relaxed) == 1 {
        en
    } else {
        es
    }
}

/// `t` for texts made at run time.
pub fn ts(es: String, en: String) -> String {
    if LANG.load(Ordering::Relaxed) == 1 {
        en
    } else {
        es
    }
}
