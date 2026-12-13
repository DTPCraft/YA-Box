//! YA! Box speaks the 25 languages of YA! Font, chosen the same way (Ajustes ▸ Idioma, a list of
//! each language in its own name). Every text is written in Spanish and English where it is used,
//! `t("Discos", "Disks")`; the other languages are in assets/i18n/<code>.json, each one a table from
//! the Spanish text to its translation (a text not in it yet shows in English).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

// LANG_FILES: (code, JSON) for every assets/i18n/<code>.json (build.rs lists them).
include!(concat!(env!("OUT_DIR"), "/i18n_table.rs"));

pub struct LangInfo {
    pub code: &'static str,
    pub name: &'static str,
}

/// The languages, in YA! Font's order and with its names.
pub const LANGS: [LangInfo; 25] = [
    LangInfo { code: "en", name: "English" },
    LangInfo { code: "es", name: "Español" },
    LangInfo { code: "fr", name: "Français" },
    LangInfo { code: "de", name: "Deutsch" },
    LangInfo { code: "it", name: "Italiano" },
    LangInfo { code: "pt", name: "Português (Brasil)" },
    LangInfo { code: "nl", name: "Nederlands" },
    LangInfo { code: "sv", name: "Svenska" },
    LangInfo { code: "da", name: "Dansk" },
    LangInfo { code: "nb", name: "Norsk bokmål" },
    LangInfo { code: "fi", name: "Suomi" },
    LangInfo { code: "pl", name: "Polski" },
    LangInfo { code: "cs", name: "Čeština" },
    LangInfo { code: "tr", name: "Türkçe" },
    LangInfo { code: "ro", name: "Română" },
    LangInfo { code: "hu", name: "Magyar" },
    LangInfo { code: "el", name: "Ελληνικά" },
    LangInfo { code: "ru", name: "Русский" },
    LangInfo { code: "uk", name: "Українська" },
    LangInfo { code: "id", name: "Bahasa Indonesia" },
    LangInfo { code: "vi", name: "Tiếng Việt" },
    LangInfo { code: "zh-Hans", name: "简体中文" },
    LangInfo { code: "zh-Hant", name: "繁體中文" },
    LangInfo { code: "ja", name: "日本語" },
    LangInfo { code: "ko", name: "한국어" },
];

/// A language: its place in `LANGS`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lang(pub usize);

impl Default for Lang {
    fn default() -> Self {
        Lang::ES
    }
}

impl Lang {
    pub const EN: Lang = Lang(0);
    pub const ES: Lang = Lang(1);

    pub fn code(self) -> &'static str {
        LANGS.get(self.0).map(|l| l.code).unwrap_or("es")
    }

    pub fn name(self) -> &'static str {
        LANGS.get(self.0).map(|l| l.name).unwrap_or("Español")
    }

    /// From a code such as «fr», «pt-BR», «zh-Hans-CN» or «ja_JP.UTF-8» (Spanish when unknown).
    pub fn from_code(code: &str) -> Lang {
        let c = code.replace('_', "-");
        let lower = c.to_ascii_lowercase();
        if lower.starts_with("zh") {
            let traditional = lower.contains("hant") || lower.contains("-tw") || lower.contains("-hk") || lower.contains("-mo");
            return Lang(LANGS.iter().position(|l| l.code == if traditional { "zh-Hant" } else { "zh-Hans" }).unwrap_or(1));
        }
        let base = lower.split(['-', '.']).next().unwrap_or("");
        let base = match base {
            "no" | "nn" => "nb",
            other => other,
        };
        Lang(LANGS.iter().position(|l| l.code == base).unwrap_or(1))
    }

    /// The system's language.
    pub fn system() -> Lang {
        for v in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(v) {
                if !val.is_empty() && val != "C" && val != "POSIX" && !val.starts_with("C.") {
                    return Lang::from_code(&val);
                }
            }
        }
        #[cfg(target_os = "macos")]
        {
            if let Ok(out) = std::process::Command::new("defaults").args(["read", "-g", "AppleLanguages"]).output() {
                let s = String::from_utf8_lossy(&out.stdout).to_string();
                if let Some(first) = s.split(['"', ',', '(', ')', '\n', ' ']).find(|w| w.len() >= 2) {
                    return Lang::from_code(first);
                }
            }
        }
        #[cfg(windows)]
        {
            if let Ok(out) = std::process::Command::new("powershell.exe").args(["-NoProfile", "-Command", "(Get-UICulture).Name"]).output() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Lang::from_code(&s);
                }
            }
        }
        Lang::ES
    }
}

// Saved by its code («es», «fr», «zh-Hans»); the earlier «Es» and «En» are still read.
impl Serialize for Lang {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for Lang {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Lang, D::Error> {
        let s = String::deserialize(d)?;
        Ok(match s.as_str() {
            "Es" => Lang::ES,
            "En" => Lang::EN,
            other => Lang::from_code(other),
        })
    }
}

static LANG: AtomicUsize = AtomicUsize::new(1);

pub fn set(lang: Lang) {
    LANG.store(lang.0, Ordering::Relaxed);
}

pub fn current() -> Lang {
    Lang(LANG.load(Ordering::Relaxed))
}

pub fn is_es() -> bool {
    LANG.load(Ordering::Relaxed) == 1
}

/// The translations of each language, read once from their files.
fn tables() -> &'static Vec<HashMap<&'static str, &'static str>> {
    static TABLES: OnceLock<Vec<HashMap<&'static str, &'static str>>> = OnceLock::new();
    TABLES.get_or_init(|| {
        LANGS
            .iter()
            .map(|l| {
                let json = LANG_FILES.iter().find(|(c, _)| *c == l.code).map(|(_, j)| *j).unwrap_or("{}");
                let map: HashMap<String, String> = serde_json::from_str(json).unwrap_or_default();
                map.into_iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| (&*Box::leak(k.into_boxed_str()), &*Box::leak(v.into_boxed_str()))).collect()
            })
            .collect()
    })
}

/// The text in the language in use.
pub fn t(es: &'static str, en: &'static str) -> &'static str {
    match LANG.load(Ordering::Relaxed) {
        1 => es,
        0 => en,
        i => tables().get(i).and_then(|m| m.get(es).copied()).unwrap_or(en),
    }
}

/// A text with values in it, translated like `t`: `tf("{} discos · {} montados", "{} disks · {}
/// mounted", &[&n, &m])`. Each `{}` of the template (in the language in use) takes the next value.
pub fn tf(es: &'static str, en: &'static str, args: &[&dyn std::fmt::Display]) -> String {
    fill(t(es, en), args)
}

/// Puts the values into a template's `{}`, in order (a missing value leaves the place empty).
pub fn fill(template: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut values = args.iter();
    let mut rest = template;
    while let Some(i) = rest.find("{}") {
        out.push_str(&rest[..i]);
        if let Some(v) = values.next() {
            out.push_str(&v.to_string());
        }
        rest = &rest[i + 2..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes() {
        assert_eq!(Lang::from_code("fr_FR.UTF-8").code(), "fr");
        assert_eq!(Lang::from_code("zh-Hant-TW").code(), "zh-Hant");
        assert_eq!(Lang::from_code("zh_CN").code(), "zh-Hans");
        assert_eq!(Lang::from_code("pt-BR").code(), "pt");
        assert_eq!(Lang::from_code("xx").code(), "es");
        let l: Lang = serde_json::from_str("\"En\"").unwrap();
        assert_eq!(l, Lang::EN);
    }

    #[test]
    fn templates_fill() {
        assert_eq!(fill("{} discos · {} montados", &[&3, &"0"]), "3 discos · 0 montados");
        assert_eq!(fill("Montado en {}", &[]), "Montado en ");
    }

    /// Every translation file reads, belongs to a language of the list and covers the texts.
    #[test]
    fn every_language_file_reads() {
        let texts: Vec<(String, String)> = serde_json::from_str(include_str!("../assets/i18n/strings.json")).unwrap();
        for (code, json) in LANG_FILES {
            let m: HashMap<String, String> = serde_json::from_str(json).unwrap_or_else(|e| panic!("{code}: {e}"));
            assert!(LANGS.iter().any(|l| l.code == *code), "{code} no está en la lista de idiomas");
            let missing: Vec<&str> = texts.iter().map(|(es, _)| es.as_str()).filter(|es| !es.is_empty() && !m.contains_key(*es)).collect();
            assert!(missing.is_empty(), "{code}: faltan {} textos, por ejemplo {:?}", missing.len(), missing.first());
            // A template keeps its places for the values.
            for (es, tr) in &m {
                assert_eq!(es.matches("{}").count(), tr.matches("{}").count(), "{code}: «{tr}» no tiene los mismos {{}} que «{es}»");
            }
        }
    }
}
