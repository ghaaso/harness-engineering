//! Pages and the files a publish call names (`splitHtml`, `decode`, `scanFile`, `artifactFiles` of
//! `owner-report.mjs`), and the three parts of Node's Windows `path` module the hook uses on them (`extname`,
//! `basename`, `isAbsolute`).

use super::labels::{Found, Mode, Rules, find_labels};
use super::scan::{add, at, at_is, boundary, chars, find, is_word, lit, replace, run, text};
use crate::shared::{js, paths};
use serde_json::{Map, Value};
use std::path::Path;

/// The extensions read as text (`TEXT_EXT`).
const TEXT_EXT: [&str; 13] = [
    ".html",
    ".htm",
    ".svg",
    ".md",
    ".markdown",
    ".txt",
    ".csv",
    ".tsv",
    ".js",
    ".mjs",
    ".cjs",
    ".json",
    ".jsonl",
];

/// `/` or `\`.
fn is_sep(c: char) -> bool {
    c == '/' || c == '\\'
}

/// Where the last part of a Windows path may start: after `C:` when the path starts with a drive.
fn root_len(c: &[char]) -> usize {
    if at(c, 1) == Some(':') && at_is(c, 0, |x| x.is_ascii_alphabetic()) {
        2
    } else {
        0
    }
}

/// Node's `path.win32.extname`: the last part's text from its last dot, or nothing when the part has no dot, starts
/// with its only dot, or is `..`.
#[must_use]
pub fn extname(p: &str) -> String {
    let c = chars(p);
    let start = root_len(&c);
    let mut start_dot: Option<usize> = None;
    let mut start_part = start;
    let mut end: Option<usize> = None;
    let mut matched_slash = true;
    let mut pre_dot: i8 = 0;
    for i in (start..c.len()).rev() {
        let ch = at(&c, i).unwrap_or('/');
        if is_sep(ch) {
            if !matched_slash {
                start_part = add(i, 1);
                break;
            }
            continue;
        }
        if end.is_none() {
            matched_slash = false;
            end = Some(add(i, 1));
        }
        if ch == '.' {
            if start_dot.is_none() {
                start_dot = Some(i);
            } else if pre_dot != 1 {
                pre_dot = 1;
            }
        } else if start_dot.is_some() {
            pre_dot = -1;
        }
    }
    match (start_dot, end) {
        (Some(d), Some(e))
            if pre_dot != 0 && !(pre_dot == 1 && add(d, 1) == e && d == add(start_part, 1)) =>
        {
            text(&c, d, e)
        }
        _ => String::new(),
    }
}

/// Node's `path.win32.basename`: the last part, trailing separators left out.
#[must_use]
pub fn file_name(p: &str) -> String {
    let c = chars(p);
    let start = root_len(&c);
    let mut end = c.len();
    while end > start && at_is(&c, end.saturating_sub(1), is_sep) {
        end = end.saturating_sub(1);
    }
    let from = (start..end)
        .rev()
        .find(|i| at_is(&c, *i, is_sep))
        .map_or(start, |i| add(i, 1));
    text(&c, from, end)
}

/// Node's `path.win32.isAbsolute`: starts with a separator, or with a drive, a colon and a separator.
#[must_use]
pub fn is_absolute(p: &str) -> bool {
    let c = chars(p);
    at_is(&c, 0, is_sep) || (root_len(&c) == 2 && at_is(&c, 2, is_sep))
}

/// The digits of `&#<digits>;` or `&#x<hex>;` as `String.fromCodePoint` gives them, a space where it throws (beyond
/// U+10FFFF). A surrogate, which JavaScript keeps alone, becomes U+FFFD: it is no letter, digit or space either way.
fn code_point(digits: &[char], radix: u32) -> String {
    let d: String = digits.iter().collect();
    let d = d.trim_start_matches('0');
    let n = if d.len() > 12 {
        None
    } else if d.is_empty() {
        Some(0)
    } else {
        u64::from_str_radix(d, radix).ok()
    };
    match n
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n <= 0x10_FFFF)
    {
        Some(n) => char::from_u32(n).unwrap_or('\u{FFFD}').to_string(),
        None => " ".to_owned(),
    }
}

/// `&#(\d+);` and, case folded, `&#x([0-9a-f]+);`: where the digits start and end.
fn entity_digits(s: &[char], i: usize, hex: bool) -> Option<(usize, usize)> {
    let mut p = lit(s, i, "&#", false)?;
    if hex {
        p = lit(s, p, "x", true)?;
    }
    let e = run(s, p, |c| {
        if hex {
            c.is_ascii_hexdigit()
        } else {
            c.is_ascii_digit()
        }
    });
    (e > p && at(s, e) == Some(';')).then_some((p, e))
}

/// One pass of entity replacement.
fn entities(s: &[char], hex: bool) -> Vec<char> {
    let radix = if hex { 16 } else { 10 };
    replace(
        s,
        |s, i| entity_digits(s, i, hex).map(|(_, e)| add(e, 1)),
        |m| {
            let digits = entity_digits(m, 0, hex)
                .and_then(|(a, b)| m.get(a..b))
                .unwrap_or_default();
            code_point(digits, radix)
        },
    )
}

/// `decode(s)`: the HTML entities the hook knows, replaced in its order.
#[must_use]
pub fn decode(s: &str) -> String {
    let s = s
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'");
    let s: String = entities(&entities(&chars(&s), false), true)
        .into_iter()
        .collect();
    s.replace("&amp;", "&")
}

/// `<!--[\s\S]*?-->`.
fn comment(s: &[char], i: usize) -> Option<usize> {
    let p = lit(s, i, "<!--", false)?;
    find(s, p, "-->", false).map(|(_, e)| e)
}

/// The next `</name` at or after `j`, case folded: its start and end.
fn find_close(s: &[char], j: usize, name: &str) -> Option<(usize, usize)> {
    (j..s.len()).find_map(|a| {
        lit(s, a, "</", false)
            .and_then(|b| lit(s, b, name, true))
            .map(|e| (a, e))
    })
}

/// `<name\b[^>]*>([\s\S]*?)<\/name\s*>`, case folded: the end of the block and where its content starts and ends.
fn block(s: &[char], i: usize, name: &str) -> Option<(usize, usize, usize)> {
    let p = lit(s, i, "<", false).and_then(|p| lit(s, p, name, true))?;
    if at_is(s, p, is_word) {
        return None;
    }
    let gt = (p..s.len()).find(|j| at(s, *j) == Some('>'))?;
    let from = add(gt, 1);
    let mut j = from;
    loop {
        let (a, b) = find_close(s, j, name)?;
        let t = run(s, b, js::is_space);
        if at(s, t) == Some('>') {
            return Some((add(t, 1), from, a));
        }
        j = add(a, 1);
    }
}

/// `<[^>]*>`.
fn tag(s: &[char], i: usize) -> Option<usize> {
    if at(s, i) != Some('<') {
        return None;
    }
    (add(i, 1)..s.len())
        .find(|j| at(s, *j) == Some('>'))
        .map(|j| add(j, 1))
}

/// One attribute at `i` of a tag: its end and its text.
fn attr(t: &[char], i: usize) -> Option<(usize, String)> {
    if !boundary(t, i) {
        return None;
    }
    let q = ["title", "alt", "aria-label", "placeholder"]
        .iter()
        .find_map(|n| lit(t, i, n, true))?;
    let e = run(t, q, js::is_space);
    if at(t, e) != Some('=') {
        return None;
    }
    let u = run(t, add(e, 1), js::is_space);
    let quote = at(t, u).filter(|c| *c == '"' || *c == '\'')?;
    let close = (add(u, 1)..t.len()).find(|j| at(t, *j) == Some(quote))?;
    Some((add(close, 1), text(t, add(u, 1), close)))
}

/// The attribute texts of one tag: `\b(?:title|alt|aria-label|placeholder)\s*=\s*("([^"]*)"|'([^']*)')`, case
/// folded, every match from the left.
fn attrs(t: &[char], out: &mut Vec<String>) {
    let mut i = 0usize;
    while i < t.len() {
        match attr(t, i) {
            Some((end, value)) => {
                out.push(value);
                i = end;
            }
            None => i = add(i, 1),
        }
    }
}

/// `splitHtml(h)`: the visible text (with the title, alt, aria-label and placeholder texts), decoded, and the
/// scripts' code.
#[must_use]
pub fn split_html(h: &str) -> (String, String) {
    let h = replace(&chars(h), comment, |_| " ".to_owned());
    let mut scripts = Vec::new();
    let h = replace(
        &h,
        |s, i| block(s, i, "script").map(|(e, _, _)| e),
        |m| {
            if let Some((_, a, b)) = block(m, 0, "script") {
                scripts.push(text(m, a, b));
            }
            " ".to_owned()
        },
    );
    let h = replace(
        &h,
        |s, i| block(s, i, "style").map(|(e, _, _)| e),
        |_| " ".to_owned(),
    );
    let mut found = Vec::new();
    let h: String = replace(&h, tag, |t| {
        attrs(t, &mut found);
        " ".to_owned()
    })
    .into_iter()
    .collect();
    (
        decode(&format!("{h}\n{}", found.join("\n"))),
        scripts.join("\n"),
    )
}

/// What `scanFile` gives back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scanned {
    /// The labels found.
    pub found: Found,
    /// The file was read.
    pub read: bool,
    /// A text file that could not be read.
    pub missing: bool,
}

/// `scanFile(R, p)`: a page as text and scripts, a markdown or plain text file as text, any other text file as data;
/// a file of another kind is not read.
#[must_use]
pub fn scan_file(r: &Rules, p: &str) -> Scanned {
    let ext = extname(p).to_lowercase();
    if !TEXT_EXT.contains(&ext.as_str()) {
        return Scanned::default();
    }
    let Ok(bytes) = std::fs::read(Path::new(p)) else {
        return Scanned {
            missing: true,
            ..Scanned::default()
        };
    };
    let s = String::from_utf8_lossy(&bytes);
    let found = match ext.as_str() {
        ".html" | ".htm" | ".svg" => {
            let (text_part, data) = split_html(&s);
            let mut f = find_labels(r, &text_part, Mode::Text);
            f.merge(find_labels(r, &data, Mode::Data));
            f
        }
        ".md" | ".markdown" | ".txt" | ".csv" | ".tsv" => find_labels(r, &s, Mode::Text),
        _ => find_labels(r, &s, Mode::Data),
    };
    Scanned {
        found,
        read: true,
        missing: false,
    }
}

/// `artifactFiles(ti, cwd)`: every local file a publish call names, made absolute (an absolute name is kept as it
/// is written), each once. `files_order` is the order of the keys of `files` when it is an object, as JavaScript
/// walks them; `here` is the program's folder, against which a relative `cwd` is resolved.
#[must_use]
pub fn artifact_files(
    ti: &Map<String, Value>,
    files_order: Option<&[String]>,
    here: &Path,
    cwd: &str,
) -> Vec<String> {
    let resolve = |b: &str, p: &str| paths::resolve(here, &[b, p]).to_string_lossy().into_owned();
    let abs = |p: &str, b: &str| {
        if is_absolute(p) {
            p.to_owned()
        } else {
            resolve(b, p)
        }
    };
    let base = match ti.get("root").and_then(Value::as_str) {
        Some(root) if !root.is_empty() => abs(root, cwd),
        _ => cwd.to_owned(),
    };
    let mut out: Vec<String> = Vec::new();
    if let Some(p) = ti
        .get("file_path")
        .and_then(Value::as_str)
        .filter(|p| !p.is_empty())
    {
        out.push(abs(p, cwd));
    }
    if let Some(Value::Array(list)) = ti.get("file_paths") {
        out.extend(list.iter().filter_map(Value::as_str).map(|p| abs(p, cwd)));
    }
    match ti.get("files") {
        Some(Value::Array(list)) => out.extend(
            list.iter()
                .filter_map(|e| e.get("path").and_then(Value::as_str))
                .map(|p| abs(p, &base)),
        ),
        Some(Value::Object(map)) => {
            let keys: Vec<String> =
                files_order.map_or_else(|| map.keys().cloned().collect(), <[String]>::to_vec);
            for key in &keys {
                let src = match map.get(key) {
                    Some(Value::String(s)) => Some(s.as_str()),
                    Some(Value::Object(o)) => o.get("from").and_then(Value::as_str),
                    _ => None,
                };
                if let Some(s) = src {
                    out.push(abs(s, &base));
                }
            }
        }
        _ => {}
    }
    let mut once = Vec::with_capacity(out.len());
    for p in out {
        if !once.contains(&p) {
            once.push(p);
        }
    }
    once
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extname_takes_the_last_dot_of_the_last_part() {
        let got: Vec<String> = [
            "a/b.c.HTML",
            ".png",
            "x.",
            "a/..",
            "C:.png",
            "a.b/c",
            "d\\e.pdf\\",
        ]
        .iter()
        .map(|p| extname(p))
        .collect();
        assert_eq!(got, [".HTML", "", ".", "", "", "", ".pdf"]);
    }

    #[test]
    fn basename_drops_trailing_separators() {
        assert_eq!(
            file_name("C:\\x\\harness-engineering\\"),
            "harness-engineering"
        );
    }

    #[test]
    fn absolute_means_a_separator_or_a_drive_and_a_separator() {
        let got: Vec<bool> = ["/a", "\\a", "C:/a", "C:a", "a/b"]
            .iter()
            .map(|p| is_absolute(p))
            .collect();
        assert_eq!(got, [true, true, true, false, false]);
    }

    #[test]
    fn decode_replaces_entities_in_the_hook_order() {
        assert_eq!(
            decode("&amp;lt; &#65;&#X42;&#x110000; &#38;#67;"),
            "&lt; AB  &#67;"
        );
    }

    #[test]
    fn split_html_keeps_text_and_attributes_and_takes_scripts_apart() {
        let (t, d) = split_html(
            "<p title='a b'>Hi<!-- r57-0001 --></p><SCRIPT type=x>const a=\"q\";</script ><style>p{}</style><img alt=\"pic\">",
        );
        assert_eq!(
            (t.as_str(), d.as_str()),
            (" Hi     \na b\npic", "const a=\"q\";")
        );
    }

    #[test]
    fn an_unclosed_script_is_left_as_a_tag() {
        let (t, d) = split_html("<script>x");
        assert_eq!((t.as_str(), d.as_str()), (" x\n", ""));
    }

    #[test]
    fn artifact_files_reads_every_form_once() {
        let mut ti = Map::new();
        ti.insert("file_path".to_owned(), Value::from("C:/p/index.html"));
        ti.insert("root".to_owned(), Value::from("C:/r"));
        let mut files = Map::new();
        files.insert("a".to_owned(), Value::from("a.json"));
        files.insert(
            "b".to_owned(),
            serde_json::json!({ "from": "C:/p/index.html" }),
        );
        files.insert("c".to_owned(), Value::Null);
        ti.insert("files".to_owned(), Value::Object(files));
        let got = artifact_files(&ti, None, Path::new("C:\\"), "C:\\cwd");
        assert_eq!(got, ["C:/p/index.html", "C:\\r\\a.json"]);
    }
}
