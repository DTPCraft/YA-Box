//! `--selftest-full <empty folder>`: everything YA! Box asks of the engine, done for real with
//! folders of this computer (no cloud account needed), through the same code the window uses:
//! connect a folder as a disk, index it (with the text of documents), find duplicates, rename in
//! bulk and undo, compare two folders, sync them both ways (and again after a change on each
//! side), mount the disk, read and write through it, and eject. Everything stays inside the
//! given folder (its own settings, engine and mounts). Prints each step; fails if one does.

use crate::engine::Rc;
use crate::syncpairs::{Diff, Side, SyncMode, SyncPair};
use serde_json::json;
use std::path::Path;
use std::sync::atomic::AtomicBool;

fn write(p: &Path, text: &str) {
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, text);
}

struct Steps {
    failed: usize,
}

impl Steps {
    fn check(&mut self, name: &str, r: Result<String, String>) -> bool {
        match r {
            Ok(s) => {
                say!("ok    {name}: {s}");
                true
            }
            Err(e) => {
                say!("FALLA {name}: {e}");
                self.failed += 1;
                false
            }
        }
    }
}

fn names(rc: &Rc, fs: &str) -> Vec<String> {
    rc.call("operations/list", json!({ "fs": fs, "remote": "", "opt": { "recurse": true, "filesOnly": true, "noMimeType": true } }))
        .ok()
        .and_then(|v| v.get("list").and_then(|l| l.as_array()).map(|a| a.iter().filter_map(|i| i.get("Path").and_then(|p| p.as_str()).map(str::to_string)).collect()))
        .unwrap_or_default()
}

/// `--make-demo <folder>`: sample folders (photos, documents, a backup) with duplicates, and a
/// YA! Box home for them (YABOX_HOME=<folder>/home), to try every mode without a cloud account.
pub fn make_demo(base: &Path) -> i32 {
    let _ = std::fs::create_dir_all(base);
    let base = std::fs::canonicalize(base).unwrap_or_else(|_| base.to_path_buf());
    let fotos = base.join("fotos");
    let docs = base.join("docs");
    let respaldo = base.join("respaldo");
    for n in ["0412", "0413", "0414", "0415", "0416", "0417"] {
        write(&fotos.join(format!("Viaje Roma 2026/IMG_{n}.JPG")), &format!("foto {n} {}", "x".repeat(250_000)));
    }
    for n in ["0101", "0102", "0103"] {
        write(&fotos.join(format!("Familia/IMG_{n}.JPG")), &format!("familia {n} {}", "y".repeat(480_000)));
    }
    write(&fotos.join("Familia/IMG_0412 copia.JPG"), &format!("foto 0412 {}", "x".repeat(250_000)));
    write(&fotos.join("IMG_0101.JPG"), &format!("familia 0101 {}", "y".repeat(480_000)));
    write(&respaldo.join("Fotos/IMG_0413.JPG"), &format!("foto 0413 {}", "x".repeat(250_000)));
    write(&docs.join("Trabajo/Presupuesto 2027.md"), "Presupuesto anual 2027\nReunión del martes con el equipo de diseño. YA! Box.\n");
    write(&docs.join("Trabajo/acta martes.txt"), "Acta de la reunión del martes: revisar el logo y la web.\n");
    write(&docs.join("Personal/compra.txt"), "Lista de la compra: pan, café, fruta\n");
    write(&docs.join("Personal/viaje roma.md"), "Ideas para el viaje a Roma: Coliseo, Trastevere\n");
    write(&respaldo.join("Trabajo/acta martes.txt"), "Acta de la reunión del martes: revisar el logo y la web.\n");
    write(&respaldo.join("Trabajo/Presupuesto 2027.md"), "versión antigua del presupuesto\n");
    write(&respaldo.join("notas viejas.txt"), "solo en el respaldo\n");
    let home = base.join("home");
    let conf = format!("[fotos]\ntype = alias\nremote = {}\n\n[documentos]\ntype = alias\nremote = {}\n\n[respaldo]\ntype = alias\nremote = {}\n", fotos.display(), docs.display(), respaldo.display());
    write(&home.join("yabox.conf"), &conf);
    let mut s = crate::model::Settings::default();
    for (remote, label) in [("fotos", "Fotos"), ("documentos", "Documentos"), ("respaldo", "Respaldo")] {
        s.drives.push(crate::model::DriveCfg { remote: remote.into(), label: label.into(), backend: "alias".into(), provider: "local".into(), auto_mount: false, ..Default::default() });
    }
    s.pairs.push(SyncPair { name: "Documentos ↔ Respaldo".into(), a: Side { remote: "documentos".into(), path: String::new() }, b: Side { remote: "respaldo".into(), path: String::new() }, mode: SyncMode::TwoWay, ..Default::default() });
    s.index_text = true;
    if let Ok(text) = serde_json::to_string_pretty(&s) {
        write(&home.join("settings.json"), &text);
    }
    say!("Ejemplo listo: YABOX_HOME={}", home.display());
    0
}

/// `--selftest-oauth <empty folder>`: the first steps of a browser sign-in (Box), as the «Añadir
/// nube» wizard takes them, without signing in: the engine asks «use a web browser?», YA! Box
/// answers yes, the engine prepares the service's sign-in page (its address is checked) and the
/// sign-in is then cancelled. Run with RCLONE_AUTH_NO_OPEN_BROWSER=true to keep the browser shut.
pub fn oauth(base: &Path) -> i32 {
    let _ = std::fs::create_dir_all(base);
    let base = std::fs::canonicalize(base).unwrap_or_else(|_| base.to_path_buf());
    std::env::set_var("YABOX_HOME", base.join("home"));
    let mut s = Steps { failed: 0 };
    let (rc, started) = match crate::engine::connect_or_start() {
        Ok(r) => r,
        Err(e) => {
            say!("FALLA motor: {e}");
            return 1;
        }
    };
    let stop = AtomicBool::new(false);
    let first = rc.call_job("config/create", json!({ "name": "box-prueba", "type": "box", "parameters": {}, "opt": { "nonInteractive": true, "obscure": true } }), &stop, |_| {});
    let asked = first.as_ref().ok().and_then(|v| v.get("Option").and_then(|o| o.get("Name")).and_then(|n| n.as_str()).map(str::to_string)).unwrap_or_default();
    let state = first.as_ref().ok().and_then(|v| v.get("State").and_then(|s| s.as_str()).map(str::to_string)).unwrap_or_default();
    s.check("primera pregunta del motor", if asked == "config_is_local" { Ok(format!("{asked} (estado {state})")) } else { Err(format!("{first:?}")) });
    if asked == "config_is_local" {
        // The answer starts the sign-in; it waits for the person, so it runs on its own.
        let rc2 = rc.clone();
        let st = state.clone();
        std::thread::spawn(move || {
            let never = AtomicBool::new(false);
            let _ = rc2.call_job("config/update", json!({ "name": "box-prueba", "parameters": {}, "opt": { "nonInteractive": true, "continue": true, "obscure": true, "state": st, "result": "true" } }), &never, |_| {});
        });
        let mut url = String::new();
        for _ in 0..40 {
            std::thread::sleep(std::time::Duration::from_millis(250));
            if let Ok(v) = rc.call("config/oauthstatus", json!({})) {
                if let Some(u) = v.get("authUrl").and_then(|u| u.as_str()) {
                    url = u.to_string();
                    break;
                }
            }
        }
        s.check("página de inicio de sesión preparada", if url.starts_with("http://127.0.0.1:53682/") { Ok(url.split('?').next().unwrap_or("").to_string()) } else { Err(format!("«{url}»")) });
        let stopped = rc.call("config/oauthstop", json!({}));
        s.check("cancelar el inicio de sesión", stopped.map(|_| "cancelado".into()));
        let _ = rc.call("config/delete", json!({ "name": "box-prueba" }));
    }
    if started {
        crate::engine::stop(&rc);
    }
    if s.failed == 0 {
        say!("Todo bien.");
        0
    } else {
        say!("{} pasos fallaron.", s.failed);
        1
    }
}

pub fn run(base: &Path) -> i32 {
    let base = match std::fs::canonicalize(base) {
        Ok(b) => b,
        Err(_) => {
            let _ = std::fs::create_dir_all(base);
            std::fs::canonicalize(base).unwrap_or_else(|_| base.to_path_buf())
        }
    };
    std::env::set_var("YABOX_HOME", base.join("home"));
    std::env::set_var("YABOX_MOUNTS", base.join("mnt"));
    let a = base.join("a");
    let b = base.join("b");
    write(&a.join("IMG_001.JPG"), "foto uno");
    write(&a.join("IMG_002.JPG"), "foto dos");
    write(&a.join("notas.txt"), "La reunión del martes con el equipo de diseño");
    write(&a.join("copias/notas.txt"), "La reunión del martes con el equipo de diseño");
    write(&a.join("informe.md"), "# Informe\nPresupuesto anual de YA! Box");
    write(&b.join("solo-en-b.txt"), "esto solo está en B");
    let mut s = Steps { failed: 0 };
    let (rc, started) = match crate::engine::connect_or_start() {
        Ok(r) => r,
        Err(e) => {
            say!("FALLA motor: {e}");
            return 1;
        }
    };
    s.check("motor", Ok(crate::engine::version(&rc)));
    // 1. A folder of this computer as a disk (the alias kind, as «Carpeta de este equipo»).
    let created = rc.call("config/create", json!({ "name": "prueba", "type": "alias", "parameters": { "remote": a.display().to_string() }, "opt": { "nonInteractive": true, "obscure": true } }));
    s.check("conectar carpeta", created.map(|_| "prueba:".into()));
    let fs = "prueba:";
    // 2. The index, with the documents' text.
    let stop = AtomicBool::new(false);
    let ix = crate::index::build(&rc, fs, "prueba", "Prueba", Some(64), &stop, &|_| {});
    let ix_ok = s.check(
        "índice",
        ix.as_ref().map_err(|e| e.clone()).and_then(|ix| {
            if ix.files == 5 && ix.texts.len() == 3 && ix.entries.iter().any(|e| e.h.starts_with("md5:") || e.h.is_empty()) {
                Ok(format!("{} archivos, {} con texto", ix.files, ix.texts.len()))
            } else {
                Err(format!("{} archivos, {} con texto (se esperaban 5 y 3)", ix.files, ix.texts.len()))
            }
        }),
    );
    if ix_ok {
        let ix = ix.as_ref().unwrap();
        let (hits, total) = crate::index::search(&[ix], "martes", None, true, 10);
        s.check("buscar por contenido", if total == 2 { Ok(format!("{} resultados: {}", total, hits.iter().map(|h| h.entry.p.clone()).collect::<Vec<_>>().join(", "))) } else { Err(format!("{total} resultados (se esperaban 2)")) });
        // 3. Duplicates: notas.txt twice.
        let groups = crate::dupes::find(Some(&rc), &[ix], crate::dupes::Criterion::Content, 1, None, &stop, &|_| {});
        s.check("duplicados", groups.and_then(|g| if g.len() == 1 && g[0].files.len() == 2 { Ok(format!("1 grupo: {}", g[0].files.iter().map(|f| f.entry.p.clone()).collect::<Vec<_>>().join(" = "))) } else { Err(format!("{} grupos", g.len())) }));
    }
    // 4. Bulk rename and undo.
    {
        use crate::rename::{ExtMode, Rule, RuleItem};
        let rules = vec![
            RuleItem { on: true, rule: Rule::Replace { find: "IMG_".into(), with: "Viaje ".into(), regex: false, case: false } },
            RuleItem { on: true, rule: Rule::Extension { mode: ExtMode::Lower } },
        ];
        let all = names(&rc, fs);
        let files: Vec<(String, i64)> = all.iter().filter(|p| !p.contains('/')).map(|p| (p.clone(), 0)).collect();
        let plan = crate::rename::plan(&files, &rules, &all);
        let jobs = crate::rename::jobs(&plan);
        let undo = crate::rename::execute(&rc, fs, &jobs, &mut |_, _| {});
        let after = names(&rc, fs);
        s.check("renombrar", if after.contains(&"Viaje 001.jpg".to_string()) && after.contains(&"Viaje 002.jpg".to_string()) { Ok(format!("{} renombrados", undo.len())) } else { Err(format!("quedó: {after:?}")) });
        let failed = crate::rename::undo(&rc, &undo);
        let back = names(&rc, fs);
        s.check("deshacer", if failed == 0 && back.contains(&"IMG_001.JPG".to_string()) { Ok("nombres restaurados".into()) } else { Err(format!("quedó: {back:?}")) });
    }
    // 5. Compare and sync two folders both ways.
    let mut pair = SyncPair { name: "prueba".into(), a: Side { remote: String::new(), path: a.display().to_string() }, b: Side { remote: String::new(), path: b.display().to_string() }, mode: SyncMode::TwoWay, ..Default::default() };
    let cmp = crate::syncpairs::compare(&rc, &pair, &stop);
    s.check("comparar", cmp.and_then(|r| {
        let only_a = r.iter().filter(|x| x.0 == Diff::OnlyA).count();
        let only_b = r.iter().filter(|x| x.0 == Diff::OnlyB).count();
        if only_a == 5 && only_b == 1 {
            Ok(format!("solo en A {only_a}, solo en B {only_b}"))
        } else {
            Err(format!("solo en A {only_a}, solo en B {only_b}: {r:?}"))
        }
    }));
    // What the Finder leaves in each folder stays where it is (Dropbox refuses it, and a refused
    // file used to stop the whole two-way sync).
    write(&a.join(".DS_Store"), "Finder");
    write(&a.join("._informe.md"), "AppleDouble");
    let first = crate::syncpairs::run(&rc, &pair, false, &stop, &mut |_| {});
    let ok_first = s.check("sincronizar dos vías (primera vez)", first);
    if ok_first {
        pair.ready = true;
        let both = a.join("solo-en-b.txt").exists() && b.join("informe.md").exists() && b.join("copias/notas.txt").exists();
        s.check("las dos carpetas iguales", if both { Ok("A y B tienen todo".into()) } else { Err("faltan archivos".into()) });
        let junk = b.join(".DS_Store").exists() || b.join("._informe.md").exists();
        s.check("archivos ocultos del sistema fuera", if junk { Err(".DS_Store o ._ llegaron a B".into()) } else { Ok(".DS_Store y ._ no se copian".into()) });
        // A change on each side.
        std::thread::sleep(std::time::Duration::from_millis(1100));
        write(&b.join("nuevo-en-b.txt"), "creado en B después");
        write(&a.join("informe.md"), "# Informe\nPresupuesto anual de YA! Box, revisado en A");
        let _ = std::fs::remove_file(b.join("IMG_002.JPG"));
        let second = crate::syncpairs::run(&rc, &pair, false, &stop, &mut |_| {});
        if s.check("sincronizar dos vías (cambios)", second) {
            let to_a = a.join("nuevo-en-b.txt").exists();
            let to_b = std::fs::read_to_string(b.join("informe.md")).map(|t| t.contains("revisado")).unwrap_or(false);
            let deleted = !a.join("IMG_002.JPG").exists();
            s.check("cambios en las dos direcciones", if to_a && to_b && deleted { Ok("nuevo de B en A, editado de A en B, borrado de B en A".into()) } else { Err(format!("B→A {to_a}, A→B {to_b}, borrado {deleted}")) });
        }
    }
    // 6. Mount, read and write through the disk, eject.
    let types: Vec<String> = rc.call("mount/types", json!({})).ok().and_then(|v| v.get("mountTypes").and_then(|a| a.as_array()).map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_string)).collect())).unwrap_or_default();
    let caps = crate::mounts::caps(types);
    let d = crate::model::DriveCfg { remote: "prueba".into(), label: "Prueba YA".into(), backend: "alias".into(), ..Default::default() };
    // YABOX_TEST_MOUNT=nfs tries the Mac's own NFS (the way that needs nothing installed).
    let method = if std::env::var("YABOX_TEST_MOUNT").as_deref() == Ok("nfs") { crate::model::MountMethod::Nfs } else { crate::model::MountMethod::Auto };
    match crate::mounts::plan(&d, &caps, method) {
        Err(e) => {
            s.check("montar", Err(e));
        }
        Ok(p) => {
            let mounted = crate::mounts::prepare(&p.mount_point, &p.mount_type, &caps).and_then(|_| rc.call_timeout("mount/mount", &p.params, std::time::Duration::from_secs(60)));
            if s.check("montar", mounted.map(|v| format!("{} con {}", v.get("mountPoint").and_then(|m| m.as_str()).unwrap_or(""), p.mount_type))) {
                let mp = Path::new(&p.mount_point);
                // How the system lists it (the volume's name comes from what is mounted).
                if let Ok(out) = std::process::Command::new("mount").output() {
                    let line = String::from_utf8_lossy(&out.stdout).lines().find(|l| l.contains(&p.mount_point)).map(str::to_string).unwrap_or_default();
                    s.check("el sistema lo ve como", if line.is_empty() { Err("no aparece en mount".into()) } else { Ok(line) });
                }
                let read = std::fs::read_to_string(mp.join("notas.txt")).map_err(|e| e.to_string());
                s.check("leer por el disco", read.map(|t| t.chars().take(24).collect()));
                let wrote = std::fs::write(mp.join("escrito-por-el-disco.txt"), "hola desde el disco montado").map_err(|e| e.to_string());
                s.check("escribir por el disco", wrote.map(|_| "escrito".into()));
                // The Finder's own files never reach the cloud (some refuse them).
                let junk = std::fs::write(mp.join(".DS_Store"), "Finder");
                s.check("sin archivos del Finder en la nube", match junk {
                    Err(_) => Ok(".DS_Store rechazado".into()),
                    Ok(_) => Err(".DS_Store se pudo escribir".into()),
                });
                std::thread::sleep(std::time::Duration::from_secs(7));
                s.check("subido a la carpeta", if a.join("escrito-por-el-disco.txt").exists() { Ok("el archivo llegó".into()) } else { Err("no llegó".into()) });
                let un = rc.call_timeout("mount/unmount", &json!({ "mountPoint": p.mount_point }), std::time::Duration::from_secs(60));
                crate::mounts::tidy(&p.mount_point);
                s.check("expulsar", un.map(|_| "desmontado".into()));
            }
        }
    }
    if started {
        crate::engine::stop(&rc);
    }
    if s.failed == 0 {
        say!("Todo bien.");
        0
    } else {
        say!("{} pasos fallaron.", s.failed);
        1
    }
}
