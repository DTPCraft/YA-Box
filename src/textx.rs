//! The text inside documents, for searching their contents: plain text and code as they are,
//! Word (.docx), PowerPoint (.pptx), Excel (.xlsx) and LibreOffice (.odt, .ods, .odp) from the
//! XML inside them, RTF without its commands.

use std::io::Read;

/// Kinds of files whose text the index can keep.
pub fn has_text(name: &str) -> bool {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    PLAIN.contains(&ext.as_str()) || OFFICE.contains(&ext.as_str()) || ext == "rtf"
}

const PLAIN: &[&str] = &[
    "txt", "md", "markdown", "csv", "tsv", "json", "xml", "html", "htm", "css", "js", "ts", "py", "rs", "go", "java", "c", "h", "cpp", "hpp", "cs", "swift", "kt", "rb", "php", "sh", "bat", "ps1", "yml", "yaml",
    "toml", "ini", "cfg", "conf", "log", "srt", "vtt", "tex", "sql", "svg",
];
const OFFICE: &[&str] = &["docx", "pptx", "xlsx", "odt", "ods", "odp"];

fn strip_xml(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len() / 3);
    let mut in_tag = false;
    let mut tag = String::new();
    for c in xml.chars() {
        if c == '<' {
            in_tag = true;
            tag.clear();
        } else if c == '>' {
            in_tag = false;
            // Paragraphs, rows and cells end with a space so words don't run together.
            let t = tag.trim_start_matches('/');
            if tag.starts_with('/') && (t.starts_with("w:p") || t.starts_with("a:p") || t.starts_with("text:p") || t.starts_with("text:h") || t == "si" || t.starts_with("table:table-cell")) {
                out.push('\n');
            } else if t.starts_with("w:tab") || t.starts_with("text:s") {
                out.push(' ');
            }
        } else if in_tag {
            if tag.len() < 32 {
                tag.push(c);
            }
        } else {
            out.push(c);
        }
    }
    out.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'")
}

fn from_zip(bytes: &[u8], ext: &str) -> Option<String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    let mut names: Vec<String> = (0..zip.len()).filter_map(|i| zip.by_index(i).ok().and_then(|f| f.name().ok().map(|n| n.to_string()))).collect();
    names.sort();
    let wanted: Vec<String> = match ext {
        "docx" => names.into_iter().filter(|n| n == "word/document.xml" || n.starts_with("word/header") || n.starts_with("word/footer")).collect(),
        "pptx" => names.into_iter().filter(|n| n.starts_with("ppt/slides/slide") && n.ends_with(".xml")).collect(),
        "xlsx" => names.into_iter().filter(|n| n == "xl/sharedStrings.xml").collect(),
        _ => names.into_iter().filter(|n| n == "content.xml").collect(),
    };
    let mut text = String::new();
    for n in wanted {
        if let Ok(mut f) = zip.by_name(&n) {
            let mut s = String::new();
            if f.read_to_string(&mut s).is_ok() {
                text.push_str(&strip_xml(&s));
                text.push('\n');
            }
        }
    }
    Some(text)
}

fn from_rtf(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    let mut depth = 0i32;
    while let Some(c) = chars.next() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            '\\' => {
                // A command: letters and an optional number, then one space.
                let mut word = String::new();
                while let Some(&n) = chars.peek() {
                    if n.is_ascii_alphabetic() {
                        word.push(n);
                        chars.next();
                    } else {
                        break;
                    }
                }
                while let Some(&n) = chars.peek() {
                    if n.is_ascii_digit() || n == '-' {
                        chars.next();
                    } else {
                        break;
                    }
                }
                if chars.peek() == Some(&' ') {
                    chars.next();
                }
                if word == "par" || word == "line" {
                    out.push('\n');
                }
            }
            '\r' | '\n' => {}
            _ if depth <= 1 => out.push(c),
            _ => out.push(c),
        }
    }
    out
}

/// The text of a file, from its first bytes; at most `max` characters, lower case and with
/// spaces made single, ready to search in.
pub fn extract(name: &str, bytes: &[u8], max: usize) -> Option<String> {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    let raw = if OFFICE.contains(&ext.as_str()) {
        from_zip(bytes, &ext)?
    } else if ext == "rtf" {
        from_rtf(&String::from_utf8_lossy(bytes))
    } else if PLAIN.contains(&ext.as_str()) {
        let s = String::from_utf8_lossy(bytes).to_string();
        if matches!(ext.as_str(), "html" | "htm" | "xml" | "svg") {
            strip_xml(&s)
        } else {
            s
        }
    } else {
        return None;
    };
    let mut out = String::with_capacity(raw.len().min(max));
    let mut space = false;
    for c in raw.chars() {
        if c.is_whitespace() {
            if !space && !out.is_empty() {
                out.push(' ');
            }
            space = true;
        } else {
            out.extend(c.to_lowercase());
            space = false;
        }
        if out.len() >= max {
            break;
        }
    }
    Some(out.trim().to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn plain_and_html() {
        assert_eq!(super::extract("a.txt", b"Hola   Mundo\n", 100).unwrap(), "hola mundo");
        assert_eq!(super::extract("a.html", b"<p>Hola <b>YA!</b> Box</p>", 100).unwrap(), "hola ya! box");
        assert!(super::extract("a.jpg", b"xx", 100).is_none());
    }

    #[test]
    fn rtf() {
        let t = super::extract("a.rtf", br"{\rtf1\ansi{\fonttbl\f0 Helvetica;}\f0\fs24 Hola\par mundo}", 100).unwrap();
        assert!(t.contains("hola") && t.contains("mundo"), "{t}");
    }
}
