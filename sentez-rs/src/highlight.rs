//! Küçük, bağımlılıksız sözdizimi renklendirici (GitHub açık/koyu renkleri).
use crate::theme::{mono, Pal};
use egui::text::{LayoutJob, TextFormat};
use egui::Color32;

#[derive(Clone, Copy, PartialEq)]
enum T {
    Plain,
    Kw,
    Str,
    Num,
    Fun,
    Com,
    Ty,
    Tag,
    Attr,
}

fn color(t: T, p: &Pal) -> Color32 {
    let c = |l: u32, d: u32| {
        let v = if p.dark { d } else { l };
        Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
    };
    match t {
        T::Plain => p.fg,
        T::Kw => c(0xcf222e, 0xff7b72),
        T::Str => c(0x0a3069, 0xa5d6ff),
        T::Num | T::Attr => c(0x0550ae, 0x79c0ff),
        T::Fun => c(0x8250df, 0xd2a8ff),
        T::Com => c(0x6e7781, 0x8b949e),
        T::Ty => c(0x953800, 0xffa657),
        T::Tag => c(0x116329, 0x7ee787),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum L {
    Rust,
    Py,
    Js,
    Html,
    Css,
    Json,
    Sh,
    Sql,
    C,
    Plain,
}

fn lang_of(s: &str) -> L {
    match s.to_lowercase().as_str() {
        "rust" | "rs" => L::Rust,
        "python" | "py" => L::Py,
        "js" | "javascript" | "ts" | "typescript" | "tsx" | "jsx" => L::Js,
        "html" | "xml" | "svg" | "vue" => L::Html,
        "css" | "scss" => L::Css,
        "json" => L::Json,
        "sh" | "bash" | "shell" | "zsh" | "yaml" | "yml" | "toml" => L::Sh,
        "sql" => L::Sql,
        "c" | "cpp" | "java" | "go" | "cs" | "csharp" | "php" | "kotlin" | "swift" | "dart" => L::C,
        "" | "txt" | "text" | "md" | "markdown" => L::Plain,
        _ => L::C,
    }
}

fn keywords(l: L) -> &'static [&'static str] {
    match l {
        L::Rust => &["as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while"],
        L::Py => &["and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except", "False", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "None", "nonlocal", "not", "or", "pass", "raise", "return", "True", "try", "while", "with", "yield", "print"],
        L::Js => &["async", "await", "break", "case", "catch", "class", "const", "continue", "default", "delete", "do", "else", "export", "extends", "false", "finally", "for", "from", "function", "if", "import", "in", "instanceof", "interface", "let", "new", "null", "of", "return", "static", "super", "switch", "this", "throw", "true", "try", "type", "typeof", "undefined", "var", "void", "while", "yield"],
        L::C => &["abstract", "bool", "break", "case", "catch", "char", "class", "const", "continue", "default", "do", "double", "else", "enum", "extends", "false", "final", "finally", "float", "for", "func", "function", "go", "if", "implements", "import", "int", "interface", "long", "namespace", "new", "null", "package", "private", "protected", "public", "return", "short", "static", "struct", "switch", "this", "throw", "true", "try", "using", "var", "void", "while", "fun", "val", "let"],
        L::Sh => &["if", "then", "else", "elif", "fi", "for", "while", "do", "done", "case", "esac", "function", "in", "echo", "export", "return", "true", "false", "cd", "ls", "git", "npm", "cargo", "sudo"],
        L::Sql => &["select", "from", "where", "insert", "into", "values", "update", "set", "delete", "create", "table", "drop", "alter", "join", "left", "right", "inner", "on", "group", "by", "order", "limit", "and", "or", "not", "null", "as", "distinct", "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE", "CREATE", "TABLE", "DROP", "JOIN", "ON", "GROUP", "BY", "ORDER", "LIMIT", "AND", "OR", "NOT", "NULL", "AS"],
        L::Json => &["true", "false", "null"],
        _ => &[],
    }
}

pub fn code_job(code: &str, lang: &str, p: &Pal, size: f32, wrap: Option<f32>) -> LayoutJob {
    let l = lang_of(lang);
    let chars: Vec<char> = code.chars().collect();
    let n = chars.len();
    let mut toks: Vec<(T, String)> = vec![];
    let mut push = |t: T, s: String| {
        if s.is_empty() {
            return;
        }
        if let Some(last) = toks.last_mut() {
            if last.0 == t {
                last.1.push_str(&s);
                return;
            }
        }
        toks.push((t, s));
    };
    let kws = keywords(l);
    let line_c: Option<&str> = match l {
        L::Rust | L::Js | L::C => Some("//"),
        L::Py | L::Sh => Some("#"),
        L::Sql => Some("--"),
        _ => None,
    };
    let block = matches!(l, L::Rust | L::Js | L::C | L::Css | L::Sql);
    let starts = |i: usize, pat: &str| -> bool {
        let pc: Vec<char> = pat.chars().collect();
        i + pc.len() <= n && chars[i..i + pc.len()] == pc[..]
    };
    let mut i = 0;
    let mut in_tag = false;
    while i < n {
        let c = chars[i];
        // yorumlar
        if l == L::Html && starts(i, "<!--") {
            let mut j = i;
            while j < n && !starts(j, "-->") {
                j += 1;
            }
            j = (j + 3).min(n);
            push(T::Com, chars[i..j].iter().collect());
            i = j;
            continue;
        }
        if block && starts(i, "/*") {
            let mut j = i + 2;
            while j < n && !starts(j, "*/") {
                j += 1;
            }
            j = (j + 2).min(n);
            push(T::Com, chars[i..j].iter().collect());
            i = j;
            continue;
        }
        if let Some(lc) = line_c {
            if starts(i, lc) && !(l == L::Rust && false) {
                let mut j = i;
                while j < n && chars[j] != '\n' {
                    j += 1;
                }
                push(T::Com, chars[i..j].iter().collect());
                i = j;
                continue;
            }
        }
        // metinler
        if c == '"' || c == '\'' || c == '`' {
            let lifetime = l == L::Rust && c == '\'' && i + 2 < n && chars[i + 1].is_alphabetic() && chars[i + 2] != '\'';
            if !lifetime {
                let mut j = i + 1;
                while j < n {
                    if chars[j] == '\\' {
                        j += 2;
                        continue;
                    }
                    if chars[j] == c || (chars[j] == '\n' && c != '`') {
                        break;
                    }
                    j += 1;
                }
                let end = (j + 1).min(n);
                let s: String = chars[i..end].iter().collect();
                let mut k = end;
                while k < n && chars[k] == ' ' {
                    k += 1;
                }
                let is_key = l == L::Json && k < n && chars[k] == ':';
                push(if is_key { T::Attr } else { T::Str }, s);
                i = end;
                continue;
            }
        }
        if l == L::Html {
            if c == '<' && i + 1 < n && (chars[i + 1].is_alphabetic() || chars[i + 1] == '/' || chars[i + 1] == '!') {
                let mut j = i + 1;
                while j < n && (chars[j].is_alphanumeric() || chars[j] == '/' || chars[j] == '!' || chars[j] == '-') {
                    j += 1;
                }
                push(T::Plain, "<".into());
                push(T::Tag, chars[i + 1..j].iter().collect());
                in_tag = true;
                i = j;
                continue;
            }
            if c == '>' {
                in_tag = false;
            }
            if in_tag && (c.is_alphabetic() || c == '-') {
                let mut j = i;
                while j < n && (chars[j].is_alphanumeric() || chars[j] == '-' || chars[j] == ':') {
                    j += 1;
                }
                push(T::Attr, chars[i..j].iter().collect());
                i = j;
                continue;
            }
        }
        if c.is_ascii_digit() {
            let mut j = i;
            while j < n && (chars[j].is_ascii_alphanumeric() || chars[j] == '.' || chars[j] == '_') {
                j += 1;
            }
            push(T::Num, chars[i..j].iter().collect());
            i = j;
            continue;
        }
        if c.is_alphabetic() || c == '_' || c == '$' {
            let mut j = i;
            while j < n && (chars[j].is_alphanumeric() || chars[j] == '_' || chars[j] == '$' || (l == L::Css && chars[j] == '-')) {
                j += 1;
            }
            let w: String = chars[i..j].iter().collect();
            let mut k = j;
            while k < n && chars[k] == ' ' {
                k += 1;
            }
            let t = if kws.contains(&w.as_str()) {
                T::Kw
            } else if k < n && (chars[k] == '(' || (l == L::Rust && chars[k] == '!')) && l != L::Html {
                T::Fun
            } else if w.chars().next().map(|f| f.is_uppercase()).unwrap_or(false) && w.len() > 1 && l != L::Html {
                T::Ty
            } else if l == L::Css && k < n && chars[k] == ':' {
                T::Attr
            } else {
                T::Plain
            };
            push(t, w);
            i = j;
            continue;
        }
        push(T::Plain, c.to_string());
        i += 1;
    }

    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap.unwrap_or(f32::INFINITY);
    for (t, s) in toks {
        job.append(
            &s,
            0.0,
            TextFormat {
                font_id: mono(size),
                color: color(t, p),
                italics: t == T::Com,
                line_height: Some(size * 1.6),
                ..Default::default()
            },
        );
    }
    job
}
