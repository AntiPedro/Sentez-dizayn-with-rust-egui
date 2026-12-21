//! Mesaj içindeki ``` kod bloklarını ayıklar; dosya adlarını tahmin eder (orijinal codeBlocks.ts ile aynı mantık).
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct CodeFile {
    pub lang: String,
    pub code: String,
    pub name: String,
    pub path: String,
}

pub enum Seg {
    Text(String),
    Code { lang: String, code: String, open: bool },
}

fn fence_lang(line: &str) -> Option<String> {
    let t = line.trim_end();
    let rest = t.strip_prefix("```")?;
    let rest = rest.trim();
    if rest.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '+' || c == '-') {
        Some(rest.to_string())
    } else {
        None
    }
}

fn is_close(line: &str) -> bool {
    line.trim_end() == "```"
}

/// Metni düz metin ve kod blokları olarak böler (akış sırasında kapanmamış blok `open`).
pub fn segments(text: &str) -> Vec<Seg> {
    let text = text.replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out = vec![];
    let mut buf: Vec<&str> = vec![];
    let mut i = 0;
    while i < lines.len() {
        if let Some(lang) = fence_lang(lines[i]) {
            if !buf.is_empty() {
                out.push(Seg::Text(buf.join("\n")));
                buf.clear();
            }
            i += 1;
            let mut code = vec![];
            while i < lines.len() && !is_close(lines[i]) {
                code.push(lines[i]);
                i += 1;
            }
            let open = i >= lines.len();
            i += 1;
            out.push(Seg::Code { lang, code: code.join("\n"), open });
        } else {
            buf.push(lines[i]);
            i += 1;
        }
    }
    if !buf.is_empty() {
        out.push(Seg::Text(buf.join("\n")));
    }
    out
}

pub fn has_open_fence(text: &str) -> bool {
    let mut open = false;
    for l in text.replace("\r\n", "\n").split('\n') {
        if fence_lang(l).is_some() {
            if open && is_close(l) {
                open = false;
            } else if !open {
                open = true;
            }
        }
    }
    open
}

pub fn ext_for(lang: &str) -> &'static str {
    match lang.to_lowercase().as_str() {
        "javascript" | "js" => "js",
        "typescript" | "ts" => "ts",
        "tsx" => "tsx",
        "jsx" => "jsx",
        "python" | "py" => "py",
        "html" => "html",
        "css" => "css",
        "json" => "json",
        "bash" | "sh" | "shell" => "sh",
        "sql" => "sql",
        "java" => "java",
        "c" => "c",
        "cpp" => "cpp",
        "csharp" => "cs",
        "go" => "go",
        "rust" => "rs",
        "php" => "php",
        "ruby" => "rb",
        "yaml" | "yml" => "yml",
        "markdown" | "md" => "md",
        "xml" => "xml",
        "svg" => "svg",
        "kotlin" => "kt",
        "swift" => "swift",
        _ => "txt",
    }
}

fn default_name(lang: &str) -> Option<&'static str> {
    match lang {
        "html" => Some("index.html"),
        "css" => Some("style.css"),
        "js" | "javascript" => Some("script.js"),
        "svg" => Some("image.svg"),
        _ => None,
    }
}

fn is_file_name(s: &str) -> bool {
    if s.is_empty() || !s.chars().all(|c| c.is_alphanumeric() || "_@./-".contains(c)) {
        return false;
    }
    match s.rsplit_once('.') {
        Some((name, ext)) => !name.is_empty() && (1..=6).contains(&ext.len()) && ext.chars().all(|c| c.is_ascii_alphanumeric()),
        None => false,
    }
}

fn hint_from_first_line(first: &str) -> Option<String> {
    let t = first.trim_start();
    let t = ["<!--", "//", "/*", "#"].iter().find_map(|m| t.strip_prefix(m))?;
    let mut t = t.trim_start();
    for pre in ["filename", "dosya", "file"] {
        if t.to_lowercase().starts_with(pre) {
            t = t[pre.len()..].trim_start_matches(':').trim_start();
            break;
        }
    }
    let tok: String = t.chars().take_while(|c| c.is_alphanumeric() || "_@./-".contains(*c)).collect();
    if is_file_name(&tok) {
        Some(tok)
    } else {
        None
    }
}

fn hint_from_before(before: &str) -> Option<String> {
    let mut t = before.trim();
    t = t.trim_start_matches('#').trim_start();
    t = t.trim_start_matches("**");
    let low = t.to_lowercase();
    for pre in ["dosya:", "file:", "dosya", "file"] {
        if low.starts_with(pre) {
            t = t[pre.len()..].trim_start();
            break;
        }
    }
    let t = t.trim_matches(|c: char| c == '`' || c == '*' || c == ':' || c.is_whitespace());
    if is_file_name(t) {
        Some(t.to_string())
    } else {
        None
    }
}

pub fn extract_code_blocks(text: &str) -> Vec<CodeFile> {
    let text = text.replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    struct Raw {
        lang: String,
        code: String,
        before: String,
    }
    let mut raw = vec![];
    let mut i = 0;
    while i < lines.len() {
        let Some(lang) = fence_lang(lines[i]) else {
            i += 1;
            continue;
        };
        let mut b = i as i64 - 1;
        while b >= 0 && lines[b as usize].trim().is_empty() {
            b -= 1;
        }
        let before = if b >= 0 { lines[b as usize].to_string() } else { String::new() };
        i += 1;
        let mut code = vec![];
        while i < lines.len() && !is_close(lines[i]) {
            code.push(lines[i]);
            i += 1;
        }
        i += 1;
        raw.push(Raw { lang, code: code.join("\n"), before });
    }
    let mut used: HashMap<String, usize> = HashMap::new();
    raw.into_iter()
        .map(|b| {
            let key = b.lang.to_lowercase();
            let first = b.code.split('\n').next().unwrap_or("");
            let hinted = hint_from_first_line(first).or_else(|| hint_from_before(&b.before));
            let mut path = hinted
                .or_else(|| default_name(&key).map(|s| s.to_string()))
                .unwrap_or_else(|| format!("kod.{}", ext_for(&key)));
            path = path.trim_start_matches("./").trim_start_matches('/').to_string();
            let n = used.entry(path.clone()).and_modify(|c| *c += 1).or_insert(1);
            if *n > 1 {
                path = match path.rsplit_once('.') {
                    Some((a, e)) => format!("{a}-{n}.{e}"),
                    None => format!("{path}-{n}"),
                };
            }
            let name = path.rsplit('/').next().unwrap_or(&path).to_string();
            CodeFile { lang: key, code: b.code, name, path }
        })
        .collect()
}

pub fn lang_label(lang: &str) -> String {
    match lang.to_lowercase().as_str() {
        "html" => "HTML".into(),
        "css" => "CSS".into(),
        "js" | "javascript" => "JavaScript".into(),
        "ts" | "typescript" => "TypeScript".into(),
        "tsx" => "TSX".into(),
        "jsx" => "JSX".into(),
        "py" | "python" => "Python".into(),
        "json" => "JSON".into(),
        "sh" | "bash" => "Shell".into(),
        "sql" => "SQL".into(),
        "svg" => "SVG".into(),
        "md" | "markdown" => "Markdown".into(),
        "java" => "Java".into(),
        "go" => "Go".into(),
        "rust" => "Rust".into(),
        "php" => "PHP".into(),
        "" => "Kod".into(),
        other => other.to_string(),
    }
}
