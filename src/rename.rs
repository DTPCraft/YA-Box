//! Renaming many files at once: a list of rules applied in order to each name (replace text or
//! a pattern, add text, number, change case, remove characters, the date, the extension, clean
//! up), a preview of every new name with the clashes marked, and the renames done in the cloud
//! itself (no download) by the engine, with the last batch undoable.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CaseMode {
    Lower,
    Upper,
    Title,
    Sentence,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum ExtMode {
    Keep,
    Lower,
    Upper,
    Set(String),
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Rule {
    Replace { find: String, with: String, regex: bool, case: bool },
    Insert { text: String, at_start: bool },
    Number { start: i64, step: i64, digits: usize, at_start: bool, sep: String },
    Case { mode: CaseMode },
    Remove { first: usize, last: usize },
    Date { format: String, at_start: bool, sep: String },
    Extension { mode: ExtMode },
    Clean { trim: bool, collapse: bool, spaces: String, accents: bool },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct RuleItem {
    pub on: bool,
    pub rule: Rule,
}

impl Rule {
    pub fn title(&self) -> &'static str {
        use crate::i18n::t;
        match self {
            Rule::Replace { .. } => t("Reemplazar", "Replace"),
            Rule::Insert { .. } => t("Añadir texto", "Add text"),
            Rule::Number { .. } => t("Numerar", "Number"),
            Rule::Case { .. } => t("Mayúsculas y minúsculas", "Upper and lower case"),
            Rule::Remove { .. } => t("Quitar caracteres", "Remove characters"),
            Rule::Date { .. } => t("Fecha", "Date"),
            Rule::Extension { .. } => t("Extensión", "Extension"),
            Rule::Clean { .. } => t("Limpiar", "Clean up"),
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Rule::Replace { .. } => "replace",
            Rule::Insert { .. } => "plus",
            Rule::Number { .. } => "hash",
            Rule::Case { .. } => "case-upper",
            Rule::Remove { .. } => "minus",
            Rule::Date { .. } => "calendar",
            Rule::Extension { .. } => "file",
            Rule::Clean { .. } => "sparkles",
        }
    }

    /// A new rule of each kind, for the «Añadir regla» menu.
    pub fn samples() -> Vec<Rule> {
        vec![
            Rule::Replace { find: String::new(), with: String::new(), regex: false, case: false },
            Rule::Insert { text: String::new(), at_start: true },
            Rule::Number { start: 1, step: 1, digits: 3, at_start: false, sep: " ".into() },
            Rule::Case { mode: CaseMode::Lower },
            Rule::Remove { first: 0, last: 0 },
            Rule::Date { format: "AAAA-MM-DD".into(), at_start: true, sep: " ".into() },
            Rule::Extension { mode: ExtMode::Lower },
            Rule::Clean { trim: true, collapse: true, spaces: String::new(), accents: false },
        ]
    }
}

pub fn default_rules() -> Vec<RuleItem> {
    vec![
        RuleItem { on: true, rule: Rule::Replace { find: String::new(), with: String::new(), regex: false, case: false } },
        RuleItem { on: false, rule: Rule::Number { start: 1, step: 1, digits: 3, at_start: false, sep: " ".into() } },
    ]
}

/// «Ñandú Café» → «Nandu Cafe».
pub fn strip_accents(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => 'a',
            'Á' | 'À' | 'Ä' | 'Â' | 'Ã' | 'Å' => 'A',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'É' | 'È' | 'Ë' | 'Ê' => 'E',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'Í' | 'Ì' | 'Ï' | 'Î' => 'I',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'O',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'Ú' | 'Ù' | 'Ü' | 'Û' => 'U',
            'ñ' => 'n',
            'Ñ' => 'N',
            'ç' => 'c',
            'Ç' => 'C',
            other => other,
        })
        .collect()
}

fn split_ext(name: &str) -> (String, String) {
    match name.rfind('.') {
        Some(i) if i > 0 && i < name.len() - 1 => (name[..i].to_string(), name[i + 1..].to_string()),
        _ => (name.to_string(), String::new()),
    }
}

fn title_case(s: &str) -> String {
    let mut out = String::new();
    let mut start = true;
    for c in s.chars() {
        if c.is_alphanumeric() {
            if start {
                out.extend(c.to_uppercase());
            } else {
                out.extend(c.to_lowercase());
            }
            start = false;
        } else {
            out.push(c);
            start = c == ' ' || c == '-' || c == '_' || c == '.' || c == '(';
        }
    }
    out
}

fn date_text(format: &str, secs: i64) -> String {
    let (y, m, d, h, mi, s) = crate::fmtx::parts(secs + crate::fmtx::local_offset());
    format
        .replace("AAAA", &format!("{y:04}"))
        .replace("YYYY", &format!("{y:04}"))
        .replace("AA", &format!("{:02}", y % 100))
        .replace("YY", &format!("{:02}", y % 100))
        .replace("MM", &format!("{m:02}"))
        .replace("DD", &format!("{d:02}"))
        .replace("hh", &format!("{h:02}"))
        .replace("mm", &format!("{mi:02}"))
        .replace("ss", &format!("{s:02}"))
}

/// The new name of one file: `index` is its place in the list (numbering), `mtime` its date.
pub fn apply(rules: &[RuleItem], name: &str, index: usize, mtime: i64) -> String {
    let (mut stem, mut ext) = split_ext(name);
    for item in rules.iter().filter(|r| r.on) {
        match &item.rule {
            Rule::Replace { find, with, regex, case } => {
                if find.is_empty() {
                    continue;
                }
                if *regex {
                    let pat = if *case { find.clone() } else { format!("(?i){find}") };
                    if let Ok(re) = regex::Regex::new(&pat) {
                        stem = re.replace_all(&stem, with.as_str()).to_string();
                    }
                } else if *case {
                    stem = stem.replace(find.as_str(), with);
                } else {
                    let pat = format!("(?i){}", regex::escape(find));
                    if let Ok(re) = regex::Regex::new(&pat) {
                        stem = re.replace_all(&stem, regex::NoExpand(with)).to_string();
                    }
                }
            }
            Rule::Insert { text, at_start } => {
                if *at_start {
                    stem = format!("{text}{stem}");
                } else {
                    stem.push_str(text);
                }
            }
            Rule::Number { start, step, digits, at_start, sep } => {
                let n = start + step * index as i64;
                let num = if n < 0 { format!("-{:0w$}", -n, w = *digits) } else { format!("{n:0w$}", w = *digits) };
                stem = if *at_start { format!("{num}{sep}{stem}") } else { format!("{stem}{sep}{num}") };
            }
            Rule::Case { mode } => {
                stem = match mode {
                    CaseMode::Lower => stem.to_lowercase(),
                    CaseMode::Upper => stem.to_uppercase(),
                    CaseMode::Title => title_case(&stem),
                    CaseMode::Sentence => {
                        let lower = stem.to_lowercase();
                        let mut c = lower.chars();
                        match c.next() {
                            Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                            None => lower,
                        }
                    }
                };
            }
            Rule::Remove { first, last } => {
                let chars: Vec<char> = stem.chars().collect();
                let a = (*first).min(chars.len());
                let b = chars.len().saturating_sub(*last).max(a);
                stem = chars[a..b].iter().collect();
            }
            Rule::Date { format, at_start, sep } => {
                let d = date_text(format, mtime);
                stem = if *at_start { format!("{d}{sep}{stem}") } else { format!("{stem}{sep}{d}") };
            }
            Rule::Extension { mode } => {
                ext = match mode {
                    ExtMode::Keep => ext,
                    ExtMode::Lower => ext.to_lowercase(),
                    ExtMode::Upper => ext.to_uppercase(),
                    ExtMode::Set(e) => e.trim_start_matches('.').to_string(),
                };
            }
            Rule::Clean { trim, collapse, spaces, accents } => {
                if *accents {
                    stem = strip_accents(&stem);
                }
                if *collapse {
                    while stem.contains("  ") {
                        stem = stem.replace("  ", " ");
                    }
                }
                if *trim {
                    stem = stem.trim().to_string();
                }
                if !spaces.is_empty() {
                    stem = stem.replace(' ', spaces);
                }
            }
        }
    }
    if ext.is_empty() {
        stem
    } else {
        format!("{stem}.{ext}")
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// The name stays as it is.
    Same,
    Ok,
    /// Another file has (or would get) that name.
    Clash,
    /// Empty, or with characters no system accepts in a name.
    Invalid,
}

#[derive(Clone, Debug)]
pub struct PlanItem {
    /// Its folder inside the disk ("" at the top).
    pub dir: String,
    pub old: String,
    pub new: String,
    pub status: Status,
    pub done: Option<Result<(), String>>,
}

/// The files to rename: (path inside the disk, date).
pub fn plan(files: &[(String, i64)], rules: &[RuleItem], others: &[String]) -> Vec<PlanItem> {
    let mut items: Vec<PlanItem> = files
        .iter()
        .enumerate()
        .map(|(i, (path, mtime))| {
            let (dir, old) = match path.rfind('/') {
                Some(k) => (path[..k].to_string(), path[k + 1..].to_string()),
                None => (String::new(), path.clone()),
            };
            let new = apply(rules, &old, i, *mtime);
            let status = if new == old {
                Status::Same
            } else if new.trim().is_empty() || new.contains('/') || new.contains('\\') || new.chars().any(|c| c.is_control()) || new == "." || new == ".." {
                Status::Invalid
            } else {
                Status::Ok
            };
            PlanItem { dir, old, new, status, done: None }
        })
        .collect();
    // Clashes: two new names alike in one folder (without minding case, as Windows, macOS and
    // most clouds), or a new name that an untouched file already has.
    let mut seen: std::collections::HashMap<(String, String), usize> = Default::default();
    for (i, it) in items.iter().enumerate() {
        if it.status == Status::Invalid {
            continue;
        }
        let key = (it.dir.to_lowercase(), it.new.to_lowercase());
        if let Some(&j) = seen.get(&key) {
            let _ = j;
        } else {
            seen.insert(key, i);
        }
    }
    let mut counts: std::collections::HashMap<(String, String), usize> = Default::default();
    for it in items.iter().filter(|i| i.status != Status::Invalid) {
        *counts.entry((it.dir.to_lowercase(), it.new.to_lowercase())).or_default() += 1;
    }
    let renamed_from: std::collections::HashSet<(String, String)> = items.iter().filter(|i| i.status == Status::Ok).map(|i| (i.dir.to_lowercase(), i.old.to_lowercase())).collect();
    let untouched: std::collections::HashSet<(String, String)> = others
        .iter()
        .map(|p| match p.rfind('/') {
            Some(k) => (p[..k].to_lowercase(), p[k + 1..].to_lowercase()),
            None => (String::new(), p.to_lowercase()),
        })
        .filter(|k| !renamed_from.contains(k))
        .collect();
    for it in items.iter_mut() {
        if it.status != Status::Ok {
            continue;
        }
        let key = (it.dir.to_lowercase(), it.new.to_lowercase());
        let own = (it.dir.to_lowercase(), it.old.to_lowercase());
        if counts.get(&key).copied().unwrap_or(0) > 1 || (untouched.contains(&key) && key != own) {
            it.status = Status::Clash;
        }
    }
    items
}

/// Does the renames (index in the plan, from, to) in the disk `fs` with the engine; `step` hears
/// each one. Returns what undoes them: (fs, new path, old path).
pub fn execute(rc: &crate::engine::Rc, fs: &str, jobs: &[(usize, String, String)], step: &mut dyn FnMut(usize, Result<(), String>)) -> Vec<(String, String, String)> {
    use serde_json::json;
    let mut undo = vec![];
    for (i, from, to) in jobs {
        // Only the case changes: through a temporary name (most clouds ignore case).
        let r = if from.to_lowercase() == to.to_lowercase() {
            let tmp = format!("{to}.yabox-tmp");
            rc.call("operations/movefile", json!({ "srcFs": fs, "srcRemote": from, "dstFs": fs, "dstRemote": tmp })).and_then(|_| rc.call("operations/movefile", json!({ "srcFs": fs, "srcRemote": tmp, "dstFs": fs, "dstRemote": to })))
        } else {
            rc.call("operations/movefile", json!({ "srcFs": fs, "srcRemote": from, "dstFs": fs, "dstRemote": to }))
        };
        if r.is_ok() {
            undo.push((fs.to_string(), to.clone(), from.clone()));
        }
        step(*i, r.map(|_| ()));
    }
    undo
}

/// Puts the names back (the list `execute` returned); returns how many failed.
pub fn undo(rc: &crate::engine::Rc, undo: &[(String, String, String)]) -> usize {
    undo.iter().rev().filter(|(fs, now, before)| rc.call("operations/movefile", serde_json::json!({ "srcFs": fs, "srcRemote": now, "dstFs": fs, "dstRemote": before })).is_err()).count()
}

/// The plan's renames to do: (index, from, to).
pub fn jobs(plan: &[PlanItem]) -> Vec<(usize, String, String)> {
    plan.iter().enumerate().filter(|(_, p)| p.status == Status::Ok && p.done.is_none()).map(|(i, p)| (i, join(&p.dir, &p.old), join(&p.dir, &p.new))).collect()
}

/// A folder path joined with a name.
pub fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_string()
    } else {
        format!("{dir}/{name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_apply_in_order() {
        let rules = vec![
            RuleItem { on: true, rule: Rule::Replace { find: "IMG_".into(), with: "Viaje ".into(), regex: false, case: false } },
            RuleItem { on: true, rule: Rule::Number { start: 1, step: 1, digits: 3, at_start: false, sep: " - ".into() } },
            RuleItem { on: true, rule: Rule::Extension { mode: ExtMode::Lower } },
        ];
        assert_eq!(apply(&rules, "img_0042.JPG", 4, 0), "Viaje 0042 - 005.jpg");
    }

    #[test]
    fn regex_and_case() {
        let rules = vec![
            RuleItem { on: true, rule: Rule::Replace { find: r"(\d{4})(\d{2})(\d{2})".into(), with: "$1-$2-$3".into(), regex: true, case: true } },
            RuleItem { on: true, rule: Rule::Case { mode: CaseMode::Title } },
        ];
        assert_eq!(apply(&rules, "foto 20261212 playa.png", 0, 0), "Foto 2026-12-12 Playa.png");
    }

    #[test]
    fn clashes_are_marked() {
        let rules = vec![RuleItem { on: true, rule: Rule::Replace { find: "a".into(), with: "b".into(), regex: false, case: false } }];
        let files = vec![("x/a.txt".to_string(), 0), ("x/b.txt".to_string(), 0)];
        let p = plan(&files, &rules, &["x/a.txt".into(), "x/b.txt".into()]);
        assert_eq!(p[0].status, Status::Clash);
        assert_eq!(p[1].status, Status::Same);
    }

    #[test]
    fn accents_and_spaces() {
        let rules = vec![RuleItem { on: true, rule: Rule::Clean { trim: true, collapse: true, spaces: "_".into(), accents: true } }];
        assert_eq!(apply(&rules, "  Canción   del  año .mp3", 0, 0), "Cancion_del_ano.mp3");
    }
}
