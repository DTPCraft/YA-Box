//! The engine: rclone, built from its own source in engine/rclone, running in the background as
//! YA! Box's helper (`yabox-engine rcd`, rclone's remote control). YA! Box talks to it on this
//! computer only (127.0.0.1), with a user and a password made at each start and handed over in
//! its environment (never on its command line, which other people on the computer could read).
//!
//! The engine keeps running after the window closes while disks are mounted, so they stay
//! usable; YA! Box finds it again at its next start (engine.json) instead of starting another.
//!
//! On iPhone and iPad, where an app can't start programs, the engine is built into YA! Box
//! itself (engine/build-engine.sh ios: rclone's C library, librclone) and called directly.
#![cfg_attr(target_os = "ios", allow(dead_code, unused_imports))]

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct EngineInfo {
    pub port: u16,
    pub user: String,
    pub pass: String,
    pub pid: u32,
    pub program: String,
}

/// A way to call the running engine (cheap to clone: each call opens its own connection).
#[derive(Clone, Debug)]
pub struct Rc {
    pub info: EngineInfo,
}

fn b64(input: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in input.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

/// Percent-encodes a path for the engine's file server (keeps `/`).
fn url_path(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// A secret for this session: 32 letters and digits from the system's randomness.
fn random_token() -> String {
    let mut bytes = [0u8; 24];
    #[cfg(unix)]
    let filled = std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes)).is_ok();
    #[cfg(not(unix))]
    let filled = false;
    if !filled {
        use std::hash::{BuildHasher, Hasher};
        for (i, chunk) in bytes.chunks_mut(8).enumerate() {
            let mut h = std::collections::hash_map::RandomState::new().build_hasher();
            h.write_usize(i);
            h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
            h.write_u32(std::process::id());
            chunk.copy_from_slice(&h.finish().to_le_bytes()[..chunk.len()]);
        }
    }
    const A: &[u8] = b"abcdefghijkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    bytes.iter().map(|b| A[*b as usize % A.len()] as char).collect()
}

fn free_port() -> Result<u16, String> {
    let l = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    Ok(l.local_addr().map_err(|e| e.to_string())?.port())
}

impl Rc {
    fn addr(&self) -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], self.info.port))
    }

    fn request(&self, method: &str, path: &str, body: &[u8], timeout: Duration, limit: usize) -> Result<(u16, Vec<u8>), String> {
        let mut s = TcpStream::connect_timeout(&self.addr(), Duration::from_secs(3)).map_err(|e| format!("{}: {e}", crate::i18n::t("el motor no responde", "the engine doesn't answer")))?;
        let _ = s.set_read_timeout(Some(timeout));
        let _ = s.set_write_timeout(Some(Duration::from_secs(30)));
        let auth = b64(format!("{}:{}", self.info.user, self.info.pass).as_bytes());
        let head = format!(
            "{method} {path} HTTP/1.0\r\nHost: 127.0.0.1:{}\r\nAuthorization: Basic {auth}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
            self.info.port,
            body.len()
        );
        s.write_all(head.as_bytes()).map_err(|e| e.to_string())?;
        s.write_all(body).map_err(|e| e.to_string())?;
        // HTTP/1.0: the engine answers and closes, so everything up to the end is the answer.
        let mut buf = Vec::new();
        let mut chunk = [0u8; 64 * 1024];
        loop {
            match s.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if buf.len() > limit {
                        break;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {
                    return Err(crate::i18n::t("el motor tardó demasiado en responder", "the engine took too long to answer").into())
                }
                Err(e) => return Err(e.to_string()),
            }
        }
        let split = buf.windows(4).position(|w| w == b"\r\n\r\n").ok_or("respuesta incompleta del motor")?;
        let head = String::from_utf8_lossy(&buf[..split]).to_string();
        let status: u16 = head.split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
        Ok((status, buf[split + 4..].to_vec()))
    }

    /// Calls `method` (e.g. `operations/list`) with JSON parameters and returns its JSON answer;
    /// the engine's own error message when it fails.
    pub fn call_timeout(&self, method: &str, params: &Value, timeout: Duration) -> Result<Value, String> {
        #[cfg(target_os = "ios")]
        {
            let _ = timeout;
            return embedded::rpc(method, params);
        }
        #[cfg(not(target_os = "ios"))]
        self.call_http(method, params, timeout)
    }

    #[cfg(not(target_os = "ios"))]
    fn call_http(&self, method: &str, params: &Value, timeout: Duration) -> Result<Value, String> {
        let body = params.to_string();
        let (status, bytes) = self.request("POST", &format!("/{method}"), body.as_bytes(), timeout, usize::MAX)?;
        let v: Value = if bytes.is_empty() { json!({}) } else { serde_json::from_slice(&bytes).map_err(|e| format!("{method}: {e}"))? };
        if status != 200 {
            let msg = v.get("error").and_then(|e| e.as_str()).map(str::to_string).unwrap_or_else(|| format!("HTTP {status}"));
            return Err(msg);
        }
        Ok(v)
    }

    pub fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        self.call_timeout(method, &params, Duration::from_secs(120))
    }

    /// A long call, run as one of the engine's jobs (`_async`) and followed until it ends;
    /// `cancel` stops it. `tick` sees the job's state every so often.
    pub fn call_job(&self, method: &str, mut params: Value, cancel: &AtomicBool, mut tick: impl FnMut(&Value)) -> Result<Value, String> {
        params["_async"] = json!(true);
        let started = self.call(method, params)?;
        let jobid = started.get("jobid").and_then(|j| j.as_i64()).ok_or("el motor no dio número de trabajo")?;
        let mut wait = 120u64;
        loop {
            std::thread::sleep(Duration::from_millis(wait));
            wait = (wait + 60).min(600);
            if cancel.load(Ordering::Relaxed) {
                let _ = self.call("job/stop", json!({ "jobid": jobid }));
                return Err(crate::i18n::t("cancelado", "cancelled").into());
            }
            let st = self.call("job/status", json!({ "jobid": jobid }))?;
            if st.get("finished").and_then(|f| f.as_bool()) == Some(true) {
                if st.get("success").and_then(|f| f.as_bool()) == Some(true) {
                    return Ok(st.get("output").cloned().unwrap_or(json!({})));
                }
                return Err(st.get("error").and_then(|e| e.as_str()).unwrap_or("error").to_string());
            }
            tick(&st);
        }
    }

    /// The first `limit` bytes of a file of a cloud (the engine's file server, `--rc-serve`).
    pub fn read_file(&self, fs: &str, path: &str, limit: usize) -> Result<Vec<u8>, String> {
        #[cfg(target_os = "ios")]
        return embedded::read_file(fs, path, limit);
        #[cfg(not(target_os = "ios"))]
        self.read_file_http(fs, path, limit)
    }

    #[cfg(not(target_os = "ios"))]
    fn read_file_http(&self, fs: &str, path: &str, limit: usize) -> Result<Vec<u8>, String> {
        let url = format!("/%5B{}%5D/{}", url_path(fs), url_path(path.trim_start_matches('/')));
        let (status, mut bytes) = self.request("GET", &url, b"", Duration::from_secs(60), limit)?;
        if status != 200 {
            return Err(format!("HTTP {status}"));
        }
        bytes.truncate(limit);
        Ok(bytes)
    }

    pub fn alive(&self) -> bool {
        self.call_timeout("core/version", &json!({}), Duration::from_millis(1500)).is_ok()
    }
}

/// Reaches the engine left running by an earlier YA! Box, if it still answers.
pub fn find_running() -> Option<Rc> {
    let text = std::fs::read_to_string(crate::paths::engine_state()).ok()?;
    let info: EngineInfo = serde_json::from_str(&text).ok()?;
    let rc = Rc { info };
    rc.alive().then_some(rc)
}

fn save_state(info: &EngineInfo) {
    let path = crate::paths::engine_state();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(info) {
        let _ = std::fs::write(&path, text);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        }
    }
}

pub fn forget_state() {
    let _ = std::fs::remove_file(crate::paths::engine_state());
}

/// Starts the engine in the background (it outlives the window while disks are mounted) and
/// waits until it answers.
pub fn start(program: &Path) -> Result<Rc, String> {
    let port = free_port()?;
    let info = EngineInfo { port, user: "yabox".into(), pass: random_token(), pid: 0, program: program.display().to_string() };
    let data = crate::paths::data_dir();
    let cache = crate::paths::cache_dir();
    let _ = std::fs::create_dir_all(&data);
    let _ = std::fs::create_dir_all(cache.join("engine"));
    let log = crate::paths::engine_log();
    // A new log for each start (the previous one is kept beside it).
    if log.exists() {
        let _ = std::fs::rename(&log, log.with_extension("previous.log"));
    }
    let mut cmd = Command::new(program);
    cmd.arg("rcd")
        .arg("--rc-addr")
        .arg(format!("127.0.0.1:{port}"))
        .arg("--rc-serve")
        .arg("--rc-job-expire-duration")
        .arg("15m")
        .arg("--config")
        .arg(crate::paths::engine_config())
        .arg("--cache-dir")
        .arg(cache.join("engine"))
        .arg("--log-file")
        .arg(&log)
        .arg("--log-level")
        .arg("INFO")
        // Every service sees YA! Box, by name and version, in each request.
        .arg("--user-agent")
        .arg(format!("{}/{}", crate::brand::NAME, env!("CARGO_PKG_VERSION")))
        .env("RCLONE_RC_USER", &info.user)
        .env("RCLONE_RC_PASS", &info.pass)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Its own process group: closing a terminal or the window doesn't take it (or the disks) down.
        cmd.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No console window; its own group, so it outlives the window.
        cmd.creation_flags(0x0800_0000 | 0x0000_0200);
    }
    let mut child = cmd.spawn().map_err(|e| format!("{}: {e}", crate::i18n::t("no se pudo arrancar el motor", "couldn't start the engine")))?;
    let mut info = info;
    info.pid = child.id();
    let rc = Rc { info: info.clone() };
    for _ in 0..150 {
        std::thread::sleep(Duration::from_millis(100));
        if let Ok(Some(status)) = child.try_wait() {
            let tail = std::fs::read_to_string(&log).unwrap_or_default();
            let last: Vec<&str> = tail.lines().rev().take(3).collect();
            return Err(format!("{} ({status}): {}", crate::i18n::t("el motor se cerró al arrancar", "the engine closed as it started"), last.into_iter().rev().collect::<Vec<_>>().join(" / ")));
        }
        if rc.alive() {
            save_state(&info);
            // The engine lives on its own; YA! Box doesn't wait for it.
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            return Ok(rc);
        }
    }
    let _ = child.kill();
    Err(crate::i18n::t("el motor no respondió a tiempo", "the engine didn't answer in time").into())
}

/// Finds the running engine or starts one; true when it was started now.
#[cfg(target_os = "ios")]
pub fn connect_or_start() -> Result<(Rc, bool), String> {
    embedded::start()
}

/// Finds the running engine or starts one; true when it was started now.
#[cfg(not(target_os = "ios"))]
pub fn connect_or_start() -> Result<(Rc, bool), String> {
    if let Some(rc) = find_running() {
        return Ok((rc, false));
    }
    let program = crate::paths::engine_program().ok_or_else(|| {
        crate::i18n::t(
            "No está el motor de YA! Box (yabox-engine). Compílalo con engine/build-engine.sh o reinstala YA! Box.",
            "YA! Box's engine (yabox-engine) is missing. Build it with engine/build-engine.sh or reinstall YA! Box.",
        )
        .to_string()
    })?;
    start(&program).map(|rc| (rc, true))
}

/// Stops the engine: every disk is ejected first.
pub fn stop(rc: &Rc) {
    let _ = rc.call_timeout("mount/unmountall", &json!({}), Duration::from_secs(20));
    let _ = rc.call_timeout("core/quit", &json!({}), Duration::from_secs(5));
    forget_state();
}

/// The engine's version line, e.g. «v1.76.1».
pub fn version(rc: &Rc) -> String {
    rc.call("core/version", json!({})).ok().and_then(|v| v.get("version").and_then(|s| s.as_str()).map(str::to_string)).unwrap_or_default()
}

/// iPhone and iPad: the engine inside YA! Box (rclone's C library, linked by build.rs from
/// engine/bin/ios-arm64/libyaboxengine.a), called with the same requests as over HTTP.
#[cfg(target_os = "ios")]
mod embedded {
    use super::{EngineInfo, Rc};
    use serde_json::{json, Value};
    use std::ffi::{c_char, c_int, CStr, CString};

    #[repr(C)]
    struct RpcResult {
        output: *mut c_char,
        status: c_int,
    }

    extern "C" {
        fn RcloneInitialize();
        fn RcloneRPC(method: *mut c_char, input: *mut c_char) -> RpcResult;
        fn RcloneFreeString(s: *mut c_char);
    }

    pub fn rpc(method: &str, params: &Value) -> Result<Value, String> {
        let m = CString::new(method).map_err(|e| e.to_string())?;
        let input = CString::new(params.to_string()).map_err(|e| e.to_string())?;
        // The library only reads them (its C names lack «const»).
        let r = unsafe { RcloneRPC(m.as_ptr() as *mut c_char, input.as_ptr() as *mut c_char) };
        let text = if r.output.is_null() {
            String::new()
        } else {
            let s = unsafe { CStr::from_ptr(r.output) }.to_string_lossy().to_string();
            unsafe { RcloneFreeString(r.output) };
            s
        };
        let v: Value = if text.trim().is_empty() { json!({}) } else { serde_json::from_str(&text).map_err(|e| format!("{method}: {e}"))? };
        if r.status != 200 {
            return Err(v.get("error").and_then(|e| e.as_str()).map(str::to_string).unwrap_or_else(|| format!("{method}: {}", r.status)));
        }
        Ok(v)
    }

    /// Starts the engine once (its settings file in YA! Box's folder, YA! Box's name as its
    /// user agent); true the first time.
    pub fn start() -> Result<(Rc, bool), String> {
        static STARTED: std::sync::Once = std::sync::Once::new();
        let mut first = false;
        STARTED.call_once(|| {
            let _ = std::fs::create_dir_all(crate::paths::data_dir());
            let _ = std::fs::create_dir_all(crate::paths::cache_dir());
            unsafe { RcloneInitialize() };
            first = true;
        });
        rpc("config/setpath", &json!({ "path": crate::paths::engine_config().display().to_string() }))?;
        let _ = rpc("options/set", &json!({ "main": { "UserAgent": format!("{}/{}", crate::brand::NAME, env!("CARGO_PKG_VERSION")) } }));
        let info = EngineInfo { port: 0, user: String::new(), pass: String::new(), pid: std::process::id(), program: crate::brand::NAME.into() };
        Ok((Rc { info }, first))
    }

    /// The first `limit` bytes of a cloud's file: copied into the cache, read, and removed.
    pub fn read_file(fs: &str, path: &str, limit: usize) -> Result<Vec<u8>, String> {
        use std::io::Read;
        let dir = crate::paths::cache_dir().join("read");
        let _ = std::fs::create_dir_all(&dir);
        let name = format!("{}.part", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
        rpc("operations/copyfile", &json!({ "srcFs": fs, "srcRemote": path.trim_start_matches('/'), "dstFs": dir.display().to_string(), "dstRemote": name }))?;
        let file = dir.join(&name);
        let mut bytes = vec![];
        let r = std::fs::File::open(&file).and_then(|f| f.take(limit as u64).read_to_end(&mut bytes));
        let _ = std::fs::remove_file(&file);
        r.map_err(|e| e.to_string())?;
        Ok(bytes)
    }
}


#[cfg(test)]
mod tests {
    #[test]
    fn base64_matches() {
        assert_eq!(super::b64(b"yabox:secret"), "eWFib3g6c2VjcmV0");
        assert_eq!(super::b64(b"a"), "YQ==");
    }
}
