//! Finding duplicates on the disks (in one, or between several): files with the same content
//! (same size and same fingerprint), or the same name and size, or the same name. Sizes are
//! compared first; only files that share a size are fingerprinted, and only when the cloud
//! didn't already give their fingerprint (then the engine computes it, downloading if needed).

use crate::engine::Rc;
use crate::index::{DriveIndex, Entry, FileKind};
use serde_json::json;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Criterion {
    /// Same size and same fingerprint: truly the same file.
    Content,
    /// Same name (without minding case) and same size.
    NameSize,
    /// Same name only.
    Name,
}

impl Criterion {
    pub fn label(self) -> &'static str {
        use crate::i18n::t;
        match self {
            Criterion::Content => t("Mismo contenido", "Same content"),
            Criterion::NameSize => t("Mismo nombre y tamaño", "Same name and size"),
            Criterion::Name => t("Mismo nombre", "Same name"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct DupeFile {
    pub remote: String,
    /// The engine's name for the disk's place (`remote:` or `remote:folder`).
    pub fs: String,
    pub label: String,
    pub entry: Entry,
    /// Marked to be removed.
    pub marked: bool,
    pub gone: bool,
}

#[derive(Clone, Debug)]
pub struct Group {
    pub size: i64,
    pub files: Vec<DupeFile>,
}

impl Group {
    /// The space freed by keeping one.
    pub fn wasted(&self) -> i64 {
        self.size.max(0) * (self.files.len() as i64 - 1).max(0)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Keep {
    Newest,
    Oldest,
    ShortestPath,
    FirstDisk,
}

impl Keep {
    pub fn label(self) -> &'static str {
        use crate::i18n::t;
        match self {
            Keep::Newest => t("Conservar el más reciente", "Keep the newest"),
            Keep::Oldest => t("Conservar el más antiguo", "Keep the oldest"),
            Keep::ShortestPath => t("Conservar el de ruta más corta", "Keep the shortest path"),
            Keep::FirstDisk => t("Conservar el del primer disco", "Keep the one on the first disk"),
        }
    }
}

/// Marks every file of each group but one, by the rule.
pub fn auto_mark(groups: &mut [Group], keep: Keep, disk_order: &[String]) {
    for g in groups.iter_mut() {
        let idx = (0..g.files.len()).filter(|&i| !g.files[i].gone);
        let keep_i = match keep {
            Keep::Newest => idx.max_by_key(|&i| g.files[i].entry.t),
            Keep::Oldest => idx.min_by_key(|&i| g.files[i].entry.t),
            Keep::ShortestPath => idx.min_by_key(|&i| (g.files[i].entry.p.len(), g.files[i].entry.p.clone())),
            Keep::FirstDisk => idx.min_by_key(|&i| (disk_order.iter().position(|r| *r == g.files[i].remote).unwrap_or(usize::MAX), g.files[i].entry.p.len())),
        };
        for (i, f) in g.files.iter_mut().enumerate() {
            f.marked = !f.gone && Some(i) != keep_i;
        }
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    Fingerprinting { done: usize, total: usize },
}

/// The duplicates in the indexes. `min_size` leaves small files out; `kind` keeps one kind.
pub fn find(rc: Option<&Rc>, indexes: &[&DriveIndex], crit: Criterion, min_size: i64, kind: Option<FileKind>, cancel: &AtomicBool, progress: &dyn Fn(Event)) -> Result<Vec<Group>, String> {
    let mut files: Vec<DupeFile> = vec![];
    for ix in indexes {
        for e in &ix.entries {
            if e.d || e.s < min_size.max(0) {
                continue;
            }
            if crit != Criterion::Name && e.s <= 0 {
                continue;
            }
            if let Some(k) = kind {
                if crate::index::kind_of(e.name(), false) != k {
                    continue;
                }
            }
            files.push(DupeFile { remote: ix.remote.clone(), fs: ix.fs_name(), label: ix.label.clone(), entry: e.clone(), marked: false, gone: false });
        }
    }
    let mut groups: Vec<Group> = match crit {
        Criterion::Name => group_by(files, |f| f.entry.name().to_lowercase()),
        Criterion::NameSize => group_by(files, |f| format!("{}\u{0}{}", f.entry.name().to_lowercase(), f.entry.s)),
        Criterion::Content => {
            let by_size = group_by(files, |f| f.entry.s.to_string());
            // Within a size: files whose fingerprints can be compared as they are, and the rest,
            // fingerprinted with md5 by the engine.
            let need: usize = by_size.iter().map(|g| g.files.iter().filter(|f| !f.entry.h.starts_with("md5:")).count()).sum::<usize>();
            let mut done = 0;
            let mut out = vec![];
            for mut g in by_size {
                let types: std::collections::HashSet<&str> = g.files.iter().map(|f| f.entry.h.split(':').next().unwrap_or("")).collect();
                let comparable = types.len() == 1 && !types.contains("");
                if !comparable {
                    for f in g.files.iter_mut().filter(|f| !f.entry.h.starts_with("md5:")) {
                        if cancel.load(Ordering::Relaxed) {
                            return Err(crate::i18n::t("cancelado", "cancelled").into());
                        }
                        if let Some(rc) = rc {
                            let r = rc.call("operations/hashsumfile", json!({ "fs": f.fs, "remote": f.entry.p, "hashType": "md5", "download": true }));
                            if let Ok(v) = r {
                                if let Some(h) = v.get("hash").and_then(|h| h.as_str()) {
                                    f.entry.h = format!("md5:{h}");
                                }
                            }
                        }
                        done += 1;
                        progress(Event::Fingerprinting { done, total: need });
                    }
                }
                let size = g.size;
                for mut sub in group_by(std::mem::take(&mut g.files), |f| f.entry.h.clone()) {
                    // Files without a fingerprint can't be said to be equal.
                    if sub.files.first().map(|f| f.entry.h.is_empty()).unwrap_or(true) {
                        continue;
                    }
                    sub.size = size;
                    out.push(sub);
                }
            }
            out
        }
    };
    groups.retain(|g| g.files.len() > 1);
    groups.sort_by(|a, b| b.wasted().cmp(&a.wasted()).then(b.files.len().cmp(&a.files.len())));
    Ok(groups)
}

fn group_by(files: Vec<DupeFile>, key: impl Fn(&DupeFile) -> String) -> Vec<Group> {
    let mut map: HashMap<String, Vec<DupeFile>> = HashMap::new();
    for f in files {
        map.entry(key(&f)).or_default().push(f);
    }
    map.into_values()
        .filter(|v| v.len() > 1)
        .map(|mut v| {
            v.sort_by(|a, b| a.remote.cmp(&b.remote).then(a.entry.p.cmp(&b.entry.p)));
            let size = v.iter().map(|f| f.entry.s).max().unwrap_or(0);
            Group { size, files: v }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ix(remote: &str, files: &[(&str, i64, &str)]) -> DriveIndex {
        DriveIndex { remote: remote.into(), label: remote.into(), entries: files.iter().map(|(p, s, h)| Entry { p: p.to_string(), s: *s, t: 0, d: false, h: h.to_string() }).collect(), ..Default::default() }
    }

    #[test]
    fn same_content_across_disks() {
        let a = ix("a", &[("x/foto.jpg", 100, "md5:1"), ("y/otra.jpg", 100, "md5:2"), ("z.txt", 5, "md5:3")]);
        let b = ix("b", &[("copia.jpg", 100, "md5:1")]);
        let stop = AtomicBool::new(false);
        let g = find(None, &[&a, &b], Criterion::Content, 1, None, &stop, &|_| {}).unwrap();
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].files.len(), 2);
        assert_eq!(g[0].wasted(), 100);
    }

    #[test]
    fn names_ignore_case() {
        let a = ix("a", &[("A/Informe.PDF", 10, ""), ("B/informe.pdf", 12, "")]);
        let stop = AtomicBool::new(false);
        assert_eq!(find(None, &[&a], Criterion::Name, 0, None, &stop, &|_| {}).unwrap().len(), 1);
        assert_eq!(find(None, &[&a], Criterion::NameSize, 0, None, &stop, &|_| {}).unwrap().len(), 0);
    }

    #[test]
    fn keeps_one_per_group() {
        let a = ix("a", &[("1.jpg", 100, "md5:1"), ("dir/deeper/1.jpg", 100, "md5:1")]);
        let stop = AtomicBool::new(false);
        let mut g = find(None, &[&a], Criterion::Content, 1, None, &stop, &|_| {}).unwrap();
        auto_mark(&mut g, Keep::ShortestPath, &[]);
        assert!(!g[0].files.iter().find(|f| f.entry.p == "1.jpg").unwrap().marked);
        assert!(g[0].files.iter().find(|f| f.entry.p != "1.jpg").unwrap().marked);
    }
}
