//! The index: for each disk, every file and folder with its size, date and (where the cloud
//! gives it for free) its fingerprint (hash), kept on this computer so searches are instant and
//! work with the disk not mounted, or offline. Optionally the text inside documents too, to find
//! a file by what it says. Duplicates are found from it as well.

use crate::engine::Rc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entry {
    /// Path inside the disk.
    pub p: String,
    /// Size in bytes (-1 when unknown).
    pub s: i64,
    /// Modified, Unix seconds.
    pub t: i64,
    /// A folder.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub d: bool,
    /// Fingerprint, as `type:value` (`md5:…`), when known.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub h: String,
}

impl DriveIndex {
    /// The engine's name for the listed place (older indexes kept only the disk's name).
    pub fn fs_name(&self) -> String {
        if self.fs.is_empty() {
            format!("{}:", self.remote)
        } else {
            self.fs.clone()
        }
    }
}

impl Entry {
    pub fn name(&self) -> &str {
        self.p.rsplit('/').next().unwrap_or(&self.p)
    }

    pub fn dir(&self) -> &str {
        match self.p.rfind('/') {
            Some(i) => &self.p[..i],
            None => "",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct DriveIndex {
    pub remote: String,
    /// What was listed: `remote:` or `remote:folder`.
    #[serde(default)]
    pub fs: String,
    pub label: String,
    pub indexed_at: i64,
    pub hash_type: String,
    pub entries: Vec<Entry>,
    /// Text of documents, lower case: path → text.
    #[serde(default)]
    pub texts: HashMap<String, String>,
    pub files: usize,
    pub folders: usize,
    pub bytes: i64,
}

fn file_for(remote: &str) -> std::path::PathBuf {
    let safe: String = remote.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
    crate::paths::index_dir().join(format!("{safe}.json"))
}

pub fn load(remote: &str) -> Option<DriveIndex> {
    let text = std::fs::read(file_for(remote)).ok()?;
    serde_json::from_slice(&text).ok()
}

pub fn save(ix: &DriveIndex) -> Result<(), String> {
    let path = file_for(&ix.remote);
    std::fs::create_dir_all(crate::paths::index_dir()).map_err(|e| e.to_string())?;
    let data = serde_json::to_vec(ix).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, data).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

pub fn forget(remote: &str) {
    let _ = std::fs::remove_file(file_for(remote));
}

/// What a disk's cloud can say about itself: its fingerprints and whether they are cheap.
pub struct FsInfo {
    pub hashes: Vec<String>,
    pub slow_hash: bool,
}

pub fn fs_info(rc: &Rc, fs: &str) -> FsInfo {
    let v = rc.call("operations/fsinfo", json!({ "fs": fs })).unwrap_or(Value::Null);
    let hashes = v.get("Hashes").and_then(|h| h.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let slow_hash = v.get("Features").and_then(|f| f.get("SlowHash")).and_then(|b| b.as_bool()).unwrap_or(true);
    FsInfo { hashes, slow_hash }
}

/// The fingerprint to keep: md5 where there is one (most clouds), else sha1, else the cloud's own.
pub fn preferred_hash(hashes: &[String]) -> Option<String> {
    for h in ["md5", "sha1", "sha256", "quickxor", "dropbox", "whirlpool", "crc32"] {
        if hashes.iter().any(|x| x == h) {
            return Some(h.to_string());
        }
    }
    hashes.first().cloned()
}

/// The systems' own bookkeeping files (Finder's .DS_Store and ._ files, Windows' Thumbs.db and
/// desktop.ini): never shown, indexed, renamed or counted as duplicates.
pub fn is_system_file(name: &str) -> bool {
    let n = name.rsplit('/').next().unwrap_or(name);
    n == ".DS_Store" || n.starts_with("._") || n.eq_ignore_ascii_case("Thumbs.db") || n.eq_ignore_ascii_case("desktop.ini") || n == ".localized" || n == "Icon\r"
}

/// Turns the engine's listing (rclone's lsjson) into entries.
pub fn entries_from(list: &Value, hash: &str) -> Vec<Entry> {
    list.get("list")
        .and_then(|l| l.as_array())
        .map(|a| {
            a.iter()
                .filter(|it| !it.get("Path").and_then(|s| s.as_str()).map(is_system_file).unwrap_or(false))
                .map(|it| {
                    let p = it.get("Path").and_then(|s| s.as_str()).unwrap_or("").to_string();
                    let d = it.get("IsDir").and_then(|b| b.as_bool()).unwrap_or(false);
                    let s = if d { -1 } else { it.get("Size").and_then(|n| n.as_i64()).unwrap_or(-1) };
                    let t = it.get("ModTime").and_then(|s| s.as_str()).map(crate::fmtx::parse_rfc3339).unwrap_or(0);
                    let h = if hash.is_empty() {
                        String::new()
                    } else {
                        it.get("Hashes").and_then(|h| h.get(hash)).and_then(|v| v.as_str()).filter(|v| !v.is_empty()).map(|v| format!("{hash}:{v}")).unwrap_or_default()
                    };
                    Entry { p, s, t, d, h }
                })
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Clone, Debug)]
pub enum Progress {
    Listing,
    Listed(usize),
    Reading { done: usize, total: usize },
}

/// Lists a whole disk (and reads its documents' text when asked) into a new index.
pub fn build(rc: &Rc, fs: &str, remote: &str, label: &str, text_kb: Option<u32>, cancel: &AtomicBool, progress: &dyn Fn(Progress)) -> Result<DriveIndex, String> {
    progress(Progress::Listing);
    let info = fs_info(rc, fs);
    let hash = if info.slow_hash { None } else { preferred_hash(&info.hashes) };
    let mut opt = json!({ "recurse": true, "noMimeType": true });
    if let Some(h) = &hash {
        opt["showHash"] = json!(true);
        opt["hashTypes"] = json!([h]);
    }
    // Fast listing where the cloud allows it (one call for the whole tree).
    let params = json!({ "fs": fs, "remote": "", "opt": opt, "_config": { "UseListR": true } });
    let out = rc.call_job("operations/list", params, cancel, |_| {})?;
    let hash_name = hash.clone().unwrap_or_default();
    let entries = entries_from(&out, &hash_name);
    progress(Progress::Listed(entries.len()));
    let files = entries.iter().filter(|e| !e.d).count();
    let folders = entries.len() - files;
    let bytes = entries.iter().filter(|e| !e.d && e.s > 0).map(|e| e.s).sum();
    let mut ix = DriveIndex { remote: remote.to_string(), fs: fs.to_string(), label: label.to_string(), indexed_at: crate::fmtx::now_secs(), hash_type: hash_name, entries, texts: HashMap::new(), files, folders, bytes };
    if let Some(kb) = text_kb {
        let limit = kb as i64 * 1024;
        // Text already read for an unchanged file (same size and date) is kept.
        let old = load(remote);
        let todo: Vec<&Entry> = ix.entries.iter().filter(|e| !e.d && e.s >= 0 && e.s <= limit && crate::textx::has_text(e.name())).collect();
        let total = todo.len();
        let mut texts = HashMap::new();
        for (i, e) in todo.iter().enumerate() {
            if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(crate::i18n::t("cancelado", "cancelled").into());
            }
            let reused = old.as_ref().and_then(|o| {
                let same = o.entries.iter().any(|x| x.p == e.p && x.s == e.s && x.t == e.t);
                if same {
                    o.texts.get(&e.p).cloned()
                } else {
                    None
                }
            });
            let text = match reused {
                Some(t) => Some(t),
                None => rc.read_file(fs, &e.p, limit as usize).ok().and_then(|bytes| crate::textx::extract(e.name(), &bytes, 48 * 1024)),
            };
            if let Some(t) = text.filter(|t| !t.is_empty()) {
                texts.insert(e.p.clone(), t);
            }
            if i % 8 == 0 || i + 1 == total {
                progress(Progress::Reading { done: i + 1, total });
            }
        }
        ix.texts = texts;
    }
    save(&ix)?;
    Ok(ix)
}

/// Kinds of files, by their extension.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum FileKind {
    Folder,
    Document,
    Image,
    Video,
    Audio,
    Archive,
    Code,
    Other,
}

impl FileKind {
    pub const FILTERS: [Option<FileKind>; 8] = [None, Some(FileKind::Document), Some(FileKind::Image), Some(FileKind::Video), Some(FileKind::Audio), Some(FileKind::Archive), Some(FileKind::Code), Some(FileKind::Folder)];

    pub fn label(k: Option<FileKind>) -> &'static str {
        use crate::i18n::t;
        match k {
            None => t("Todo", "All"),
            Some(FileKind::Folder) => t("Carpetas", "Folders"),
            Some(FileKind::Document) => t("Documentos", "Documents"),
            Some(FileKind::Image) => t("Imágenes", "Images"),
            Some(FileKind::Video) => t("Vídeo", "Video"),
            Some(FileKind::Audio) => t("Audio", "Audio"),
            Some(FileKind::Archive) => t("Comprimidos", "Archives"),
            Some(FileKind::Code) => t("Código", "Code"),
            Some(FileKind::Other) => t("Otros", "Other"),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            FileKind::Folder => "folder",
            FileKind::Document => "file-text",
            FileKind::Image => "image",
            FileKind::Video => "film",
            FileKind::Audio => "music",
            FileKind::Archive => "archive",
            FileKind::Code => "file-code",
            FileKind::Other => "file",
        }
    }
}

pub fn kind_of(name: &str, is_dir: bool) -> FileKind {
    if is_dir {
        return FileKind::Folder;
    }
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "pdf" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "pages" | "xls" | "xlsx" | "ods" | "csv" | "numbers" | "ppt" | "pptx" | "odp" | "key" | "epub" | "tex" => FileKind::Document,
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "heic" | "heif" | "tif" | "tiff" | "bmp" | "svg" | "raw" | "cr2" | "cr3" | "nef" | "arw" | "dng" | "psd" | "afphoto" | "pxd" | "avif" | "jxl" => FileKind::Image,
        "mp4" | "mov" | "m4v" | "mkv" | "avi" | "wmv" | "webm" | "mts" | "m2ts" | "3gp" => FileKind::Video,
        "mp3" | "m4a" | "aac" | "wav" | "flac" | "aiff" | "aif" | "ogg" | "opus" | "wma" => FileKind::Audio,
        "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "dmg" | "iso" => FileKind::Archive,
        "rs" | "py" | "js" | "ts" | "go" | "java" | "c" | "h" | "cpp" | "cs" | "swift" | "kt" | "rb" | "php" | "html" | "css" | "json" | "xml" | "yml" | "yaml" | "toml" | "sh" | "sql" => FileKind::Code,
        _ => FileKind::Other,
    }
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub remote: String,
    pub label: String,
    pub entry: Entry,
    /// A piece of the document's text around what was found.
    pub snippet: Option<String>,
}

/// Searches the indexes: every word of `query` in the name or path (and in the text, when
/// kept), of the kind asked for; newest first, at most `limit`.
pub fn search(indexes: &[&DriveIndex], query: &str, kind: Option<FileKind>, in_text: bool, limit: usize) -> (Vec<Hit>, usize) {
    let q = query.trim().to_lowercase();
    let words: Vec<&str> = q.split_whitespace().collect();
    let mut hits = vec![];
    let mut total = 0;
    for ix in indexes {
        for e in &ix.entries {
            if let Some(k) = kind {
                if kind_of(e.name(), e.d) != k {
                    continue;
                }
            }
            let path = e.p.to_lowercase();
            let mut snippet = None;
            let found = if words.is_empty() {
                true
            } else if words.iter().all(|w| path.contains(w)) {
                true
            } else if in_text {
                match ix.texts.get(&e.p) {
                    Some(text) if words.iter().all(|w| text.contains(w) || path.contains(w)) => {
                        let first = words.iter().find_map(|w| text.find(w)).unwrap_or(0);
                        let mut a = first.saturating_sub(40);
                        while a > 0 && !text.is_char_boundary(a) {
                            a -= 1;
                        }
                        let mut b = (first + 80).min(text.len());
                        while b < text.len() && !text.is_char_boundary(b) {
                            b += 1;
                        }
                        snippet = Some(format!("…{}…", &text[a..b]));
                        true
                    }
                    _ => false,
                }
            } else {
                false
            };
            if found {
                total += 1;
                if hits.len() < limit * 4 {
                    hits.push(Hit { remote: ix.remote.clone(), label: ix.label.clone(), entry: e.clone(), snippet });
                }
            }
        }
    }
    hits.sort_by(|a, b| b.entry.t.cmp(&a.entry.t));
    hits.truncate(limit);
    (hits, total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_to_entries() {
        let v = json!({"list": [
            {"Path": "a.txt", "Name": "a.txt", "Size": 13, "ModTime": "2026-12-12T00:59:50Z", "IsDir": false, "Hashes": {"md5": "8133"}},
            {"Path": "sub", "Name": "sub", "Size": 96, "ModTime": "2026-12-12T00:59:50Z", "IsDir": true}
        ]});
        let e = entries_from(&v, "md5");
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].h, "md5:8133");
        assert!(e[1].d && e[1].s == -1);
    }

    #[test]
    fn search_words_anywhere() {
        let ix = DriveIndex {
            remote: "r".into(),
            label: "R".into(),
            entries: vec![Entry { p: "Viajes/Roma 2026/foto.jpg".into(), s: 10, t: 5, d: false, h: String::new() }, Entry { p: "notas.txt".into(), s: 3, t: 9, d: false, h: String::new() }],
            texts: [("notas.txt".to_string(), "la reunión del martes".to_string())].into_iter().collect(),
            ..Default::default()
        };
        assert_eq!(search(&[&ix], "roma foto", None, false, 10).1, 1);
        assert_eq!(search(&[&ix], "martes", None, true, 10).1, 1);
        assert_eq!(search(&[&ix], "martes", None, false, 10).1, 0);
        assert_eq!(search(&[&ix], "", Some(FileKind::Image), false, 10).1, 1);
    }
}
