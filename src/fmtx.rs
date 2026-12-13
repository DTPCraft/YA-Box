//! Sizes, dates and counts written the way people read them.

use crate::i18n::{is_es, t, tf};

/// A language's decimal mark and thousands separator: «1,5» and «12 345» in Spanish, «1.5» and
/// «12,345» in English, «1,5» and «12.345» in German.
fn marks(code: &str) -> (char, char) {
    match code {
        "en" | "zh-Hans" | "zh-Hant" | "ja" | "ko" => ('.', ','),
        "de" | "it" | "pt" | "nl" | "da" | "id" | "vi" | "tr" | "ro" | "el" => (',', '.'),
        // es fr sv nb fi pl cs hu ru uk
        _ => (',', ' '),
    }
}

/// 1 536 → «1,5 KB» (Spanish) or «1.5 KB» (English), with the decimal mark of the language in
/// use; powers of 1024, as Finder and Explorer.
pub fn size(bytes: i64) -> String {
    if bytes < 0 {
        return "—".into();
    }
    let units = ["B", "KB", "MB", "GB", "TB", "PB"];
    let mut v = bytes as f64;
    let mut u = 0;
    while v >= 1024.0 && u < units.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    let s = if u == 0 {
        format!("{bytes} B")
    } else if v >= 100.0 {
        format!("{v:.0} {}", units[u])
    } else {
        format!("{v:.1} {}", units[u])
    };
    let (dec, _) = marks(crate::i18n::current().code());
    if dec == '.' {
        s
    } else {
        s.replace('.', &dec.to_string())
    }
}

/// 12345 → «12 345» (Spanish), «12,345» (English) or «12.345» (German): the thousands separator
/// of the language in use.
pub fn count(n: usize) -> String {
    let s = n.to_string();
    let (_, sep) = marks(crate::i18n::current().code());
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

/// «1 archivo», «12 archivos» (in the language in use).
pub fn files(n: usize) -> String {
    if n == 1 {
        tf("1 archivo", "1 file", &[])
    } else {
        tf("{} archivos", "{} files", &[&count(n)])
    }
}

/// Days since 1970-01-01 → (year, month, day) (the proleptic Gregorian calendar).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Unix seconds → (year, month, day, hour, minute, second), in UTC.
pub fn parts(secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil(days);
    (y, m, d, (rem / 3600) as u32, ((rem % 3600) / 60) as u32, (rem % 60) as u32)
}

/// A date as a list shows it: «12/12/2026 09:41».
pub fn date(secs: i64) -> String {
    if secs <= 0 {
        return "—".into();
    }
    let (y, m, d, h, mi, _) = parts(secs + local_offset());
    if is_es() {
        format!("{d:02}/{m:02}/{y} {h:02}:{mi:02}")
    } else {
        format!("{y}-{m:02}-{d:02} {h:02}:{mi:02}")
    }
}

/// The local time's distance from UTC, in seconds (read once from the system).
pub fn local_offset() -> i64 {
    use std::sync::OnceLock;
    static OFF: OnceLock<i64> = OnceLock::new();
    *OFF.get_or_init(|| {
        #[cfg(unix)]
        {
            if let Ok(out) = std::process::Command::new("date").arg("+%z").output() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if s.len() == 5 {
                    let sign = if s.starts_with('-') { -1 } else { 1 };
                    let h: i64 = s[1..3].parse().unwrap_or(0);
                    let m: i64 = s[3..5].parse().unwrap_or(0);
                    return sign * (h * 3600 + m * 60);
                }
            }
        }
        0
    })
}

/// RFC 3339 («2026-12-12T00:59:50.104-05:00» or «…Z») → Unix seconds.
pub fn parse_rfc3339(s: &str) -> i64 {
    let b = s.as_bytes();
    if b.len() < 19 {
        return 0;
    }
    let num = |a: usize, n: usize| -> i64 { s.get(a..a + n).and_then(|x| x.parse().ok()).unwrap_or(0) };
    let (y, mo, d, h, mi, se) = (num(0, 4), num(5, 2), num(8, 2), num(11, 2), num(14, 2), num(17, 2));
    // Days from the civil date (inverse of `civil`).
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = if y2 >= 0 { y2 } else { y2 - 399 } / 400;
    let yoe = y2 - era * 400;
    let mp = if mo > 2 { mo - 3 } else { mo + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let mut secs = days * 86_400 + h * 3600 + mi * 60 + se;
    // The zone: «Z» or «±hh:mm» after the seconds (and their fraction).
    let mut i = 19;
    if b.get(i) == Some(&b'.') {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    if let Some(&c) = b.get(i) {
        if c == b'+' || c == b'-' {
            let oh = num(i + 1, 2);
            let om = num(i + 4, 2);
            let off = oh * 3600 + om * 60;
            secs -= if c == b'+' { off } else { -off };
        }
    }
    secs
}

pub fn now_secs() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// «hace 5 min», «hace 2 h», «hace 3 días» (in the language in use).
pub fn ago(secs: i64) -> String {
    if secs <= 0 {
        return t("nunca", "never").into();
    }
    let d = (now_secs() - secs).max(0);
    if d < 60 {
        t("ahora mismo", "just now").into()
    } else if d < 3600 {
        tf("hace {} min", "{} min ago", &[&(d / 60)])
    } else if d < 86_400 {
        tf("hace {} h", "{} h ago", &[&(d / 3600)])
    } else if d < 2 * 86_400 {
        tf("hace 1 día", "1 day ago", &[])
    } else {
        tf("hace {} días", "{} days ago", &[&(d / 86_400)])
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn dates_round_trip() {
        let s = super::parse_rfc3339("2026-12-12T00:59:50.104004260-05:00");
        assert_eq!(super::parts(s), (2026, 12, 12, 5, 59, 50));
        assert_eq!(super::parse_rfc3339("1970-01-01T00:00:00Z"), 0);
    }

    #[test]
    fn number_marks() {
        assert_eq!(super::marks("en"), ('.', ','));
        assert_eq!(super::marks("ja"), ('.', ','));
        assert_eq!(super::marks("de"), (',', '.'));
        assert_eq!(super::marks("el"), (',', '.'));
        assert_eq!(super::marks("es"), (',', ' '));
        assert_eq!(super::marks("uk"), (',', ' '));
    }
}
