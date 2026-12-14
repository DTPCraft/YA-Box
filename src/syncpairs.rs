//! Comparing two folders (of any disks, or of this computer) and keeping them alike: in both
//! directions (what changed on either side goes to the other, with conflicts resolved as chosen),
//! as a mirror (B becomes exactly A) or copying only what is new in A. The engine does it in the
//! clouds themselves (rclone's check, bisync, sync and copy).

use crate::engine::Rc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SyncMode {
    /// Both ways (bisync).
    #[default]
    TwoWay,
    /// B becomes a copy of A: what isn't in A is deleted in B.
    Mirror,
    /// What is new or changed in A is copied to B; nothing is deleted.
    Copy,
}

impl SyncMode {
    pub fn label(self) -> &'static str {
        use crate::i18n::t;
        match self {
            SyncMode::TwoWay => t("Dos vías", "Two-way"),
            SyncMode::Mirror => t("Espejo A → B", "Mirror A → B"),
            SyncMode::Copy => t("Copiar A → B", "Copy A → B"),
        }
    }

    pub fn help(self) -> &'static str {
        use crate::i18n::t;
        match self {
            SyncMode::TwoWay => t("Lo que cambie en cualquiera de las dos carpetas (archivos nuevos, editados o borrados) pasa a la otra.", "What changes in either folder (new, edited or deleted files) goes to the other."),
            SyncMode::Mirror => t("B queda igual que A: lo que no está en A se borra de B.", "B ends up exactly like A: what isn't in A is deleted from B."),
            SyncMode::Copy => t("Lo nuevo o cambiado en A se copia a B; no se borra nada.", "What is new or changed in A is copied to B; nothing is deleted."),
        }
    }
}

/// Which version wins when a file changed on both sides since the last two-way sync.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Conflict {
    #[default]
    Newer,
    PathA,
    PathB,
    KeepBoth,
}

impl Conflict {
    pub const ALL: [Conflict; 4] = [Conflict::Newer, Conflict::PathA, Conflict::PathB, Conflict::KeepBoth];

    pub fn label(self) -> &'static str {
        use crate::i18n::t;
        match self {
            Conflict::Newer => t("Gana el más reciente", "The newest wins"),
            Conflict::PathA => t("Gana A", "A wins"),
            Conflict::PathB => t("Gana B", "B wins"),
            Conflict::KeepBoth => t("Conservar los dos (renombrados)", "Keep both (renamed)"),
        }
    }

    fn engine(self) -> &'static str {
        match self {
            Conflict::Newer => "newer",
            Conflict::PathA => "path1",
            Conflict::PathB => "path2",
            Conflict::KeepBoth => "none",
        }
    }
}

/// One side of a pair: a disk (by its name in the engine) and a folder in it, or a folder of
/// this computer (`remote` empty, `path` absolute).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Side {
    pub remote: String,
    pub path: String,
}

impl Side {
    pub fn fs(&self) -> String {
        if self.remote.is_empty() {
            self.path.clone()
        } else {
            format!("{}:{}", self.remote, self.path.trim_matches('/'))
        }
    }

    pub fn is_set(&self) -> bool {
        !self.remote.is_empty() || !self.path.trim().is_empty()
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct SyncPair {
    pub name: String,
    pub a: Side,
    pub b: Side,
    pub mode: SyncMode,
    pub conflict: Conflict,
    /// Compare contents (fingerprints) too, not only size and date.
    pub checksum: bool,
    /// The first two-way sync has been done (later ones only move what changed).
    pub ready: bool,
    pub last_run: i64,
    pub last_result: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Diff {
    Same,
    OnlyA,
    OnlyB,
    Differ,
    Error,
}

impl Diff {
    pub fn label(self) -> &'static str {
        use crate::i18n::t;
        match self {
            Diff::Same => t("Iguales", "Identical"),
            Diff::OnlyA => t("Solo en A", "Only in A"),
            Diff::OnlyB => t("Solo en B", "Only in B"),
            Diff::Differ => t("Distintos", "Different"),
            Diff::Error => t("Con error", "With errors"),
        }
    }
}

/// What a desktop leaves in every folder it shows (Finder's .DS_Store and ._ files, Windows'
/// Thumbs.db and desktop.ini, the hidden folders of a Mac's disks): never compared, synced or
/// copied between clouds. Some services refuse them (Dropbox), and one refused file stopped a
/// whole two-way sync («bisync aborted»).
pub fn junk_filter() -> Value {
    json!({
        "ExcludeRule": [
            ".DS_Store", "._*", "Thumbs.db", "desktop.ini", ".dropbox", ".dropbox.attr",
            ".Spotlight-V100/**", ".Trashes/**", ".fseventsd/**", ".TemporaryItems/**", ".DocumentRevisions-V100/**"
        ],
        "IgnoreCase": true
    })
}

/// The engine's message for a sync that stopped, in plain words.
pub fn explain_error(e: &str) -> String {
    if let Some(text) = crate::identity::explain(e) {
        return text;
    }
    let lower = e.to_lowercase();
    if lower.contains("must run --resync") || lower.contains("bisync aborted") {
        return crate::i18n::tf(
            "La sincronización se detuvo a mitad ({}). La próxima vez YA! Box vuelve a comparar las dos carpetas enteras.",
            "The sync stopped half way ({}). Next time YA! Box compares both folders in full again.",
            &[&e.lines().next().unwrap_or(e)],
        );
    }
    if lower.contains("disallowed - not uploading") {
        return crate::i18n::tf("Ese servicio no admite el nombre de un archivo: {}", "That service doesn't accept a file's name: {}", &[&e]);
    }
    e.to_string()
}

/// Compares the two folders: every file, and where it is (rclone's check, combined report).
pub fn compare(rc: &Rc, pair: &SyncPair, cancel: &AtomicBool) -> Result<Vec<(Diff, String)>, String> {
    let params = json!({
        "srcFs": pair.a.fs(),
        "dstFs": pair.b.fs(),
        "download": pair.checksum && !same_hashes(rc, pair),
        "combined": true,
        "match": true,
        "missingOnSrc": true,
        "missingOnDst": true,
        "differ": true,
        "error": true,
        "_filter": junk_filter(),
    });
    // Differences are not a failure here (the engine says success: false): the report is the point.
    let out = rc.call_job("operations/check", params, cancel, |_| {})?;
    Ok(parse_combined(&out))
}

/// Both sides share a kind of fingerprint, so contents compare without downloading.
fn same_hashes(rc: &Rc, pair: &SyncPair) -> bool {
    let a = crate::index::fs_info(rc, &pair.a.fs()).hashes;
    let b = crate::index::fs_info(rc, &pair.b.fs()).hashes;
    a.iter().any(|h| b.contains(h))
}

pub fn parse_combined(out: &Value) -> Vec<(Diff, String)> {
    let mut rows: Vec<(Diff, String)> = out
        .get("combined")
        .and_then(|c| c.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|l| l.as_str())
                .filter(|l| !crate::index::is_system_file(l.get(2..).unwrap_or("")))
                .filter_map(|l| {
                    let (mark, path) = l.split_at(l.char_indices().nth(1).map(|(i, _)| i).unwrap_or(1));
                    let path = path.trim_start().to_string();
                    let d = match mark {
                        "=" => Diff::Same,
                        "+" => Diff::OnlyA,
                        "-" => Diff::OnlyB,
                        "*" => Diff::Differ,
                        "!" => Diff::Error,
                        _ => return None,
                    };
                    Some((d, path))
                })
                .collect()
        })
        .unwrap_or_default();
    rows.sort_by(|a, b| a.1.cmp(&b.1));
    rows
}

/// Runs the pair's sync. Returns a short summary.
pub fn run(rc: &Rc, pair: &SyncPair, dry_run: bool, cancel: &AtomicBool, tick: &mut dyn FnMut(&Value)) -> Result<String, String> {
    let a = pair.a.fs();
    let b = pair.b.fs();
    let mut cfg = json!({});
    if pair.checksum {
        cfg["CheckSum"] = json!(true);
    }
    if dry_run {
        cfg["DryRun"] = json!(true);
    }
    let group = format!("sync-{}", crate::fmtx::now_secs());
    let out = match pair.mode {
        SyncMode::TwoWay => {
            let workdir = crate::paths::cache_dir().join("bisync");
            let _ = std::fs::create_dir_all(&workdir);
            let mut p = json!({
                "path1": a,
                "path2": b,
                "dryRun": dry_run,
                "resync": !pair.ready,
                "conflictResolve": pair.conflict.engine(),
                "conflictLoser": "num",
                "createEmptySrcDirs": true,
                "resilient": true,
                "recover": true,
                "maxDelete": 50,
                "workdir": workdir.display().to_string(),
                "_group": group,
                "_config": cfg,
                "_filter": junk_filter(),
            });
            if !pair.ready {
                p["resyncMode"] = json!(if pair.conflict == Conflict::PathB { "path2" } else if pair.conflict == Conflict::PathA { "path1" } else { "newer" });
            }
            if pair.checksum {
                p["compare"] = json!("size,modtime,checksum");
            }
            rc.call_job("sync/bisync", p, cancel, |st| tick(st))?
        }
        SyncMode::Mirror => rc.call_job("sync/sync", json!({ "srcFs": a, "dstFs": b, "createEmptySrcDirs": true, "_group": group, "_config": cfg, "_filter": junk_filter() }), cancel, |st| tick(st))?,
        SyncMode::Copy => rc.call_job("sync/copy", json!({ "srcFs": a, "dstFs": b, "createEmptySrcDirs": true, "_group": group, "_config": cfg, "_filter": junk_filter() }), cancel, |st| tick(st))?,
    };
    let _ = out;
    // What moved, from the job's own stats.
    let stats = rc.call("core/stats", json!({ "group": group })).unwrap_or(Value::Null);
    let transfers = stats.get("transfers").and_then(|v| v.as_i64()).unwrap_or(0);
    let deletes = stats.get("deletes").and_then(|v| v.as_i64()).unwrap_or(0);
    let bytes = stats.get("bytes").and_then(|v| v.as_i64()).unwrap_or(0);
    let _ = rc.call("core/stats-delete", json!({ "group": group }));
    Ok(crate::i18n::tf("{} copiados ({}), {} borrados", "{} copied ({}), {} deleted", &[&transfers, &crate::fmtx::size(bytes), &deletes]))
}

#[cfg(test)]
mod tests {
    #[test]
    fn combined_report() {
        let v = serde_json::json!({"combined": ["= a.txt", "+ solo-a.txt", "- solo-b.txt", "* distinto.txt", "! roto.bin"]});
        let r = super::parse_combined(&v);
        use super::Diff::*;
        assert_eq!(r.len(), 5);
        assert!(r.iter().any(|x| x.0 == Same && x.1 == "a.txt"));
        assert!(r.iter().any(|x| x.0 == Error && x.1 == "roto.bin"));
        assert!(r.iter().any(|x| x.0 == OnlyA && x.1 == "solo-a.txt"));
        assert!(r.iter().any(|x| x.0 == OnlyB && x.1 == "solo-b.txt"));
        assert!(r.iter().any(|x| x.0 == Differ && x.1 == "distinto.txt"));
    }
}
