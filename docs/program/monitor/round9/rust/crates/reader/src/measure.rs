//! The two measured files of the tool, made by the program itself: `links` (which part names or imports which)
//! and `rw` (which parts each session read and wrote). Port of `tool/src/measure/{common,links,rw}.mjs`.
//! `reader measure --repo <dir> --home <dir>` prints `{"links": ..., "rw": ...}`.

use crate::embedded::{self, Replay};
use crate::error::ReadError;
use crate::js;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Files above this many bytes are not read for names.
const BIG_FILE: u64 = 2_000_000;
/// A part with more files than this is found by its directory, not by each file.
const MANY_FILES: usize = 300;
/// Milliseconds in the six days from the base day to the day measured (Tue 24 Nov).
const DAY_OFFSET_MS: f64 = 8640.0 * 60_000.0;

fn regex(pattern: &str) -> Result<Regex, ReadError> {
    Regex::new(pattern).map_err(|e| ReadError::Regex {
        pattern: pattern.to_string(),
        message: e.to_string(),
    })
}

/// `norm`: forward slashes, no doubled slash.
#[must_use]
pub fn norm(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last = false;
    for c in s.chars() {
        let c = if c == '\\' { '/' } else { c };
        if c == '/' {
            if !last {
                out.push('/');
            }
            last = true;
        } else {
            last = false;
            out.push(c);
        }
    }
    out
}

// ---- ordering as `localeCompare` gives it for the names of parts and files -------------------------------

const PUNCT: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";

fn primary(c: char) -> u32 {
    if let Some(k) = PUNCT.find(c) {
        return u32::try_from(k).unwrap_or(0);
    }
    if c.is_ascii_digit() {
        return 100_u32.saturating_add(u32::from(c).saturating_sub(u32::from('0')));
    }
    if c.is_ascii_alphabetic() {
        let l = c.to_ascii_lowercase();
        return 200_u32.saturating_add(u32::from(l).saturating_sub(u32::from('a')));
    }
    1000_u32.saturating_add(u32::from(c))
}

/// Compares two names as `a.localeCompare(b)` does in the root locale: punctuation before digits before letters,
/// letters without regard to case first, and a lower-case letter before the same upper-case one.
#[must_use]
pub fn locale_cmp(a: &str, b: &str) -> Ordering {
    let p = a.chars().map(primary).cmp(b.chars().map(primary));
    if p != Ordering::Equal {
        return p;
    }
    // the same letters: the first difference of case decides, lower case first
    for (x, y) in a.chars().zip(b.chars()) {
        if x != y {
            return match (x.is_uppercase(), y.is_uppercase()) {
                (false, true) => Ordering::Less,
                (true, false) => Ordering::Greater,
                _ => x.cmp(&y),
            };
        }
    }
    Ordering::Equal
}

// ---- patterns of the parts ---------------------------------------------------------------------------------

/// One compiled place of a part: the path pattern and the text it came from.
struct Spec {
    re: Regex,
    glob: String,
    dir: bool,
}

fn braces(s: &str, brace: &Regex) -> Vec<String> {
    let Some(m) = brace.captures(s) else {
        return vec![s.to_string()];
    };
    let (Some(whole), Some(inner)) = (m.get(0), m.get(1)) else {
        return vec![s.to_string()];
    };
    let head = s.get(..whole.start()).unwrap_or("");
    let tail = s.get(whole.end()..).unwrap_or("");
    let mut out = Vec::new();
    for alt in inner.as_str().split(',') {
        let alt = alt.trim();
        if alt == "..." {
            continue;
        }
        out.extend(braces(&format!("{head}{alt}{tail}"), brace));
    }
    out
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if ".+^$()|[]\\".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

struct Rx {
    brace: Regex,
    special: Regex,
    angle: Regex,
}

impl Rx {
    fn new() -> Result<Self, ReadError> {
        Ok(Self {
            brace: regex(r"\{([^{}]*)\}")?,
            special: regex(
                r"^\(git\)$|^get_usage$|^update_plan$|^start_session$|^wrap_up$|^AskUserQuestion$|^Agent / Task$",
            )?,
            angle: regex(r"<[^>]+>")?,
        })
    }
}

fn pattern_specs(file: &str, rx: &Rx) -> Result<Vec<Spec>, ReadError> {
    const HOME: &str = "(?:[A-Za-z]:)?/.*?/Users/[^/]+";
    let mut specs = Vec::new();
    for p in braces(file, &rx.brace).iter().flat_map(|x| x.split(", ")) {
        if rx.special.is_match(p) {
            continue;
        }
        let q = if let Some(rest) = p.strip_prefix("~/") {
            format!("<HOME>/{rest}")
        } else if let Some(rest) = p.strip_prefix("C:/research-runs/") {
            format!("<RUNS>/{rest}")
        } else {
            p.to_string()
        };
        let dir = q.ends_with('/');
        let mut r = rx
            .angle
            .replace_all(&escape(&q), |c: &regex::Captures<'_>| {
                if c.get(0).is_some_and(|m| m.as_str() == "<HOME>") {
                    HOME.to_string()
                } else {
                    "[^/]*".to_string()
                }
            })
            .replace('*', "[^/]*");
        if q.ends_with(".md") && q.starts_with("docs/program/") && r.ends_with("\\.md") {
            r.truncate(r.len().saturating_sub(4));
            r.push_str("(?:-[A-Za-z0-9_.-]*)?\\.md");
        }
        let full = format!("^{r}{}", if dir { ".*" } else { "$" });
        specs.push(Spec {
            re: regex(&full)?,
            glob: q,
            dir,
        });
    }
    Ok(specs)
}

// ---- the repository ----------------------------------------------------------------------------------------

fn walk(dir: &str, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let is_dir = e.file_type().is_ok_and(|t| t.is_dir());
        let path = format!("{dir}/{name}");
        if is_dir {
            if name != "node_modules" && name != ".git" {
                walk(&path, out);
            }
        } else {
            out.push(path);
        }
    }
}

fn sort_units(v: &mut [String]) {
    v.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
}

/// A part of the map: its id and the places its files are named by.
struct Part {
    id: String,
    dummy: bool,
    specs: Vec<Spec>,
    files: Vec<String>,
}

fn load_parts(replay: &Replay, rx: &Rx, all: &[String]) -> Result<Vec<Part>, ReadError> {
    let mut parts = Vec::new();
    for p in &replay.parts {
        let id = js::text(js::get(p, "id")).unwrap_or("").to_string();
        let dummy = js::truthy(js::get(p, "dummy"));
        let file = js::text(js::get(p, "file")).unwrap_or("");
        let specs = if dummy {
            Vec::new()
        } else {
            pattern_specs(file, rx)?
        };
        let mut files: Vec<String> = Vec::new();
        if !dummy {
            let mut seen = HashSet::new();
            for s in &specs {
                if s.glob.starts_with("<HOME>") || s.glob.starts_with("<RUNS>") {
                    continue;
                }
                for f in all {
                    if s.re.is_match(f) && seen.insert(f.clone()) {
                        files.push(f.clone());
                    }
                }
            }
            sort_units(&mut files);
        }
        parts.push(Part {
            id,
            dummy,
            specs,
            files,
        });
    }
    Ok(parts)
}

/// The ids of the parts a path belongs to (`partsOfPath`).
fn parts_of_path(parts: &[Part], repo: &str, memory: &Regex, path: &str) -> Vec<String> {
    let mut p = norm(path);
    if let Some(rest) = p.strip_prefix("./") {
        p = rest.to_string();
    }
    let head = format!("{}/", repo.to_lowercase());
    if p.to_lowercase().starts_with(&head) {
        let cut = p
            .char_indices()
            .nth(repo.chars().count().saturating_add(1))
            .map_or(p.len(), |(i, _)| i);
        p = p.get(cut..).unwrap_or("").to_string();
    }
    let mut ids = Vec::new();
    for part in parts.iter().filter(|x| !x.dummy) {
        let hit = part.specs.iter().any(|s| {
            if s.glob.starts_with("<HOME>") {
                memory.is_match(&p)
            } else {
                s.re.is_match(&p)
            }
        });
        if hit {
            ids.push(part.id.clone());
        }
    }
    ids
}

// ---- links --------------------------------------------------------------------------------------------------

fn posix_normalize(p: &str) -> String {
    if p.is_empty() {
        return ".".to_string();
    }
    let abs = p.starts_with('/');
    let trailing = p.ends_with('/');
    let mut stack: Vec<&str> = Vec::new();
    for seg in p.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                if stack.last().is_some_and(|l| *l != "..") {
                    stack.pop();
                } else if !abs {
                    stack.push("..");
                }
            }
            s => stack.push(s),
        }
    }
    let mut out = stack.join("/");
    if out.is_empty() && !abs {
        out.push('.');
    }
    if trailing && !out.is_empty() && !out.ends_with('/') {
        out.push('/');
    }
    if abs {
        out.insert(0, '/');
    }
    out
}

fn dirname(p: &str) -> &str {
    match p.rfind('/') {
        None => ".",
        Some(0) => "/",
        Some(i) => p.get(..i).unwrap_or("."),
    }
}

/// `decodeURI`; `None` where it would throw.
fn decode_uri(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0usize;
    while let Some(&c) = b.get(i) {
        if c == b'%' {
            let hex = s.get(i.saturating_add(1)..i.saturating_add(3))?;
            let v = u8::from_str_radix(hex, 16).ok()?;
            if v.is_ascii() && b";/?:@&=+$,#".contains(&v) {
                out.extend_from_slice(b.get(i..i.saturating_add(3))?);
            } else {
                out.push(v);
            }
            i = i.saturating_add(3);
        } else {
            out.push(c);
            i = i.saturating_add(1);
        }
    }
    String::from_utf8(out).ok()
}

struct LinkRx {
    md: Regex,
    scheme: Regex,
    import: Regex,
    text: Regex,
}

fn resolve_rel(from: &str, spec: &str, owner: &HashMap<String, Vec<String>>) -> Option<String> {
    let spec = spec.split(['?', '#']).next().unwrap_or("");
    let joined = [dirname(from), spec]
        .iter()
        .filter(|x| !x.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("/");
    let base = posix_normalize(&joined);
    for ext in ["", ".mjs", ".js", ".json", "/index.mjs", "/index.js"] {
        let c = format!("{base}{ext}");
        if owner.contains_key(&c) {
            return Some(c);
        }
    }
    None
}

struct Entry {
    to: String,
    how: &'static str,
    file: String,
    line: usize,
}

fn link_lines(
    p: &Part,
    repo: &str,
    owner: &HashMap<String, Vec<String>>,
    needles: &[(String, String)],
    lx: &LinkRx,
) -> Vec<Entry> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut found: Vec<Entry> = Vec::new();
    if p.files.len() > MANY_FILES {
        return found;
    }
    for file in &p.files {
        if !lx.text.is_match(file) {
            continue;
        }
        let path = format!("{repo}/{file}");
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        if meta.len() > BIG_FILE {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        let pieces: Vec<&str> = text.split('\n').collect();
        let last = pieces.len().saturating_sub(1);
        for (i, piece) in pieces.iter().enumerate() {
            let l = if i < last {
                piece.strip_suffix('\r').unwrap_or(piece)
            } else {
                piece
            };
            let n = i.saturating_add(1);
            let nl = norm(l);
            let mut add = |to: &str, how: &'static str| {
                if to == p.id {
                    return;
                }
                if seen.insert(format!("{to}|{how}|{file}")) {
                    found.push(Entry {
                        to: to.to_string(),
                        how,
                        file: file.clone(),
                        line: n,
                    });
                }
            };
            if file.ends_with(".md") {
                for m in lx.md.captures_iter(l) {
                    let Some(t) = m.get(1).map(|x| x.as_str()) else {
                        continue;
                    };
                    if lx.scheme.is_match(t) {
                        continue;
                    }
                    let Some(dec) = decode_uri(t) else {
                        continue;
                    };
                    if let Some(r) = resolve_rel(file, &dec, owner)
                        && let Some(tos) = owner.get(&r)
                    {
                        for t in tos {
                            add(t, "link");
                        }
                    }
                }
            }
            for m in lx.import.captures_iter(l) {
                let Some(t) = m.get(1).map(|x| x.as_str()) else {
                    continue;
                };
                if t.starts_with('.')
                    && let Some(r) = resolve_rel(file, t, owner)
                    && let Some(tos) = owner.get(&r)
                {
                    for t in tos {
                        add(t, "import");
                    }
                }
            }
            for (nd, to) in needles {
                if let Some(k) = nl.find(nd.as_str()) {
                    let prev = nl
                        .get(..k)
                        .and_then(|s| s.chars().next_back())
                        .unwrap_or(' ');
                    let word =
                        prev.is_ascii_alphanumeric() || matches!(prev, '_' | '.' | '/' | '-');
                    if nd.contains('/') || !word {
                        add(to, "names");
                    }
                }
            }
        }
    }
    found.sort_by(|a, b| {
        locale_cmp(&a.to, &b.to)
            .then_with(|| locale_cmp(a.how, b.how))
            .then_with(|| locale_cmp(&a.file, &b.file))
    });
    found
}

fn links(parts: &[Part], repo: &str) -> Result<Value, ReadError> {
    let mut owner: HashMap<String, Vec<String>> = HashMap::new();
    let mut files = Map::new();
    for p in parts.iter().filter(|p| !p.dummy) {
        files.insert(p.id.clone(), json!(p.files));
        for f in &p.files {
            owner.entry(f.clone()).or_default().push(p.id.clone());
        }
    }
    let mut needles: Vec<(String, String)> = Vec::new();
    for p in parts.iter().filter(|p| !p.dummy && !p.files.is_empty()) {
        if p.files.len() <= MANY_FILES {
            for f in &p.files {
                needles.push((f.clone(), p.id.clone()));
            }
        } else {
            for s in &p.specs {
                let st = s
                    .glob
                    .split('/')
                    .filter(|x| !x.contains(['*', '<']))
                    .collect::<Vec<_>>()
                    .join("/");
                if !st.is_empty() && !s.glob.starts_with('<') {
                    needles.push((
                        format!("{st}{}", if s.dir { "/" } else { "" }),
                        p.id.clone(),
                    ));
                }
            }
        }
    }
    let lx = LinkRx {
        md: regex(r"\[[^\]]*\]\(([^)\s]+)\)")?,
        scheme: regex(r"(?i)^[a-z]+:")?,
        import: regex(
            r#"(?:import\s[^'"]*?from\s*|import\s*\(\s*|import\s+|require\s*\(\s*)['"]([^'"]+)['"]"#,
        )?,
        text: regex(r"(?i)\.(md|mjs|js|json|jsonl|sh|ps1|txt|html|css|cjs|ts|yml|yaml)$")?,
    };
    let mut out = Map::new();
    for p in parts.iter().filter(|p| !p.dummy) {
        let list: Vec<Value> = link_lines(p, repo, &owner, &needles, &lx)
            .into_iter()
            .map(|e| json!({"to": e.to, "how": e.how, "file": e.file, "line": e.line}))
            .collect();
        out.insert(p.id.clone(), Value::Array(list));
    }
    Ok(json!({"parts": out, "files": files}))
}

// ---- reads and writes ------------------------------------------------------------------------------------

struct WriteRx {
    redir: Regex,
    tee: Regex,
    content: Regex,
    copy: Regex,
    trim: Regex,
}

fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C)
}

/// The end of a here-document that starts with `<<` at `start`, as the pattern
/// `<<-?\s*(['"]?)([A-Za-z_]+)\1[^\n]*\n[^]*?\n\s*\2\s*(?=\n|$)` finds it.
fn heredoc_end(cmd: &str, start: usize) -> Option<usize> {
    let b = cmd.as_bytes();
    let byte = |i: usize| b.get(i).copied();
    let mut i = start.saturating_add(2);
    if byte(i) == Some(b'-') {
        i = i.saturating_add(1);
    }
    while byte(i).is_some_and(is_space) {
        i = i.saturating_add(1);
    }
    let quote = byte(i).filter(|c| *c == b'\'' || *c == b'"');
    if quote.is_some() {
        i = i.saturating_add(1);
    }
    let tag_start = i;
    while byte(i).is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') {
        i = i.saturating_add(1);
    }
    if i == tag_start {
        return None;
    }
    let tag = cmd.get(tag_start..i)?;
    if let Some(q) = quote {
        if byte(i) != Some(q) {
            return None;
        }
        i = i.saturating_add(1);
    }
    let header_end = cmd
        .get(i..)?
        .find('\n')?
        .saturating_add(i)
        .saturating_add(1);
    let mut p = header_end;
    loop {
        let nl = cmd.get(p..)?.find('\n')?.saturating_add(p);
        let mut w = nl.saturating_add(1);
        while byte(w).is_some_and(is_space) {
            w = w.saturating_add(1);
        }
        if cmd.get(w..).is_some_and(|r| r.starts_with(tag)) {
            let tag_end = w.saturating_add(tag.len());
            let mut run = tag_end;
            while byte(run).is_some_and(is_space) {
                run = run.saturating_add(1);
            }
            if run >= b.len() {
                return Some(b.len());
            }
            if let Some(seg) = cmd.get(tag_end..run)
                && let Some(k) = seg.rfind('\n')
            {
                return Some(tag_end.saturating_add(k));
            }
        }
        p = nl.saturating_add(1);
    }
}

fn drop_heredocs(cmd: &str) -> String {
    let mut out = String::new();
    let mut copied = 0usize;
    let mut at = 0usize;
    while let Some(rel) = cmd.get(at..).and_then(|t| t.find("<<")) {
        let start = at.saturating_add(rel);
        if let Some(end) = heredoc_end(cmd, start) {
            out.push_str(cmd.get(copied..start).unwrap_or(""));
            out.push('\n');
            copied = end;
            at = end;
        } else {
            at = start.saturating_add(1);
        }
    }
    out.push_str(cmd.get(copied..).unwrap_or(""));
    out
}

fn cmd_writes(cmd: &str, rx: &WriteRx) -> Vec<String> {
    let cmd = drop_heredocs(cmd);
    let mut res: Vec<String> = Vec::new();
    let mut put = |s: &str| {
        let c = norm(&rx.trim.replace_all(s, ""));
        if !res.contains(&c) {
            res.push(c);
        }
    };
    for re in [&rx.redir, &rx.tee, &rx.content] {
        for m in re.captures_iter(&cmd) {
            if let Some(x) = m.get(1) {
                put(x.as_str());
            }
        }
    }
    for m in rx.copy.captures_iter(&cmd) {
        let args: Vec<&str> = m
            .get(1)
            .map_or("", |x| x.as_str())
            .split_whitespace()
            .filter(|x| !x.starts_with('-'))
            .collect();
        if args.len() >= 2
            && let Some(last) = args.last()
        {
            put(last);
        }
    }
    res.into_iter()
        .map(|x| drive_form(&x))
        .filter(|x| keep_write(x))
        .collect()
}

/// `/c/dir` as `C:/dir`.
fn drive_form(x: &str) -> String {
    let mut it = x.chars();
    if it.next() == Some('/')
        && let Some(d) = it.next()
        && d.is_ascii_alphabetic()
        && it.next() == Some('/')
    {
        return format!("{}:/{}", d.to_ascii_uppercase(), it.as_str());
    }
    x.to_string()
}

fn keep_write(x: &str) -> bool {
    let lower = x.to_ascii_lowercase();
    !x.is_empty()
        && x.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_.~@%+:/-".contains(c))
        && x.contains(['.', '/'])
        && !(lower.starts_with("/dev/")
            || lower == "nul"
            || x.starts_with('&')
            || x.starts_with('$'))
        && !x.starts_with(|c: char| c.is_ascii_digit() || c == '&')
}

fn read_lines(path: &Path) -> Vec<String> {
    std::fs::read(path)
        .map(|b| {
            String::from_utf8_lossy(&b)
                .split('\n')
                .filter(|l| !l.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

struct Scan<'a> {
    parts: &'a [Part],
    repo: &'a str,
    memory: &'a Regex,
    wrx: &'a WriteRx,
    glob_start: &'a Regex,
    abs: &'a Regex,
    t0: f64,
}

/// Part id to (reads, writes).
type Bucket = std::collections::BTreeMap<String, (u64, u64)>;

impl Scan<'_> {
    fn add(&self, bucket: &mut Bucket, path: &str, write: bool, cwd: Option<&str>) {
        let mut path = norm(path);
        if let Some(c) = cwd.filter(|c| !c.is_empty())
            && !self.abs.is_match(&path)
        {
            path = norm(
                &Path::new(c)
                    .join(path.strip_prefix("./").unwrap_or(&path))
                    .to_string_lossy(),
            );
        }
        let mut ids = parts_of_path(self.parts, self.repo, self.memory, &path);
        if ids.is_empty() {
            for s in ["/x.md", "/x.mjs"] {
                let trimmed = path.strip_suffix('/').unwrap_or(&path);
                ids = parts_of_path(self.parts, self.repo, self.memory, &format!("{trimmed}{s}"));
                if !ids.is_empty() {
                    break;
                }
            }
        }
        for id in ids {
            let e = bucket.entry(id).or_insert((0, 0));
            if write {
                e.1 = e.1.saturating_add(1);
            } else {
                e.0 = e.0.saturating_add(1);
            }
        }
    }

    fn scan(&self, file: &Path, bucket: &mut Bucket) {
        for l in read_lines(file) {
            if !l.contains("\"tool_use\"") {
                continue;
            }
            let Ok(o) = serde_json::from_str::<Value>(&l) else {
                continue;
            };
            if let Some(ts) = js::get(&o, "timestamp").and_then(Value::as_str)
                && !ts.is_empty()
                && js::parse_time(ts) < self.t0
            {
                continue;
            }
            let Some(content) = js::path(&o, &["message", "content"]).and_then(Value::as_array)
            else {
                continue;
            };
            let cwd = js::get(&o, "cwd").and_then(Value::as_str);
            for b in content {
                if js::text(js::get(b, "type")) != Some("tool_use") {
                    continue;
                }
                let Some(i) = js::get(b, "input").filter(|i| js::truthy(Some(i))) else {
                    continue;
                };
                let name = js::text(js::get(b, "name")).unwrap_or("");
                let field = |k: &str| js::text(js::get(i, k)).filter(|s| !s.is_empty());
                if name == "Read"
                    && let Some(p) = field("file_path")
                {
                    self.add(bucket, p, false, cwd);
                } else if name == "Grep"
                    && let Some(p) = field("path")
                {
                    self.add(bucket, p, false, cwd);
                } else if name == "Glob" {
                    let dir = field("path").map_or(String::new(), |p| {
                        let n = norm(p);
                        format!("{}/", n.strip_suffix('/').unwrap_or(&n))
                    });
                    let pattern = field("pattern").unwrap_or("");
                    let squeezed = squeeze_stars(pattern);
                    let target = if !pattern.is_empty()
                        && self.glob_start.is_match(&norm(pattern))
                        && dir.is_empty()
                    {
                        squeezed
                    } else {
                        format!("{dir}{squeezed}")
                    };
                    self.add(bucket, &target, false, cwd);
                } else if let Some(p) = match name {
                    "Write" | "Edit" | "MultiEdit" => field("file_path"),
                    "NotebookEdit" => field("notebook_path"),
                    _ => None,
                } {
                    self.add(bucket, p, true, cwd);
                } else if name == "Bash"
                    && let Some(cmd) = field("command")
                {
                    for p in cmd_writes(cmd, self.wrx) {
                        self.add(bucket, &p, true, cwd);
                    }
                }
            }
        }
    }
}

/// `s.replace(/\*+/g, 'x')`.
fn squeeze_stars(s: &str) -> String {
    let mut out = String::new();
    let mut star = false;
    for c in s.chars() {
        if c == '*' {
            if !star {
                out.push('x');
            }
            star = true;
        } else {
            star = false;
            out.push(c);
        }
    }
    out
}

fn rw(parts: &[Part], repo: &str, home: &Path, sessions: &[String]) -> Result<Value, ReadError> {
    let wrx = WriteRx {
        redir: regex(r#"(?:^|\s)\d?>>?\s*["']?([^\s"'|;&<>)]+)"#)?,
        tee: regex(r#"\btee\s+(?:-a\s+)?["']?([^\s"'|;&<>]+)"#)?,
        content: regex(
            r#"(?:Set-Content|Add-Content|Out-File)\b[^|;\n]*?(?:-(?:Path|FilePath|LiteralPath)\s+)?["']?([A-Za-z]:[^\s"'|;]+|[A-Za-z0-9_./~-][^\s"'|;]*)"#,
        )?,
        copy: regex(r"\b(?:cp|mv|copy|move|Copy-Item|Move-Item)\b([^|;&\n]*)")?,
        trim: regex(r#"^["'`]|["'`;)]+$"#)?,
    };
    let memory = regex(r"/\.claude/projects/[^/]+/memory/")?;
    let glob_start = regex(r"^([A-Za-z]:|\.|[A-Za-z0-9_-]+/)")?;
    let abs = regex(r"^([A-Za-z]:|/|~)")?;
    let scan = Scan {
        parts,
        repo,
        memory: &memory,
        wrx: &wrx,
        glob_start: &glob_start,
        abs: &abs,
        t0: js::base_ms() + DAY_OFFSET_MS,
    };
    let proj = home.join(".claude").join("projects");
    let mut folders: Vec<PathBuf> = std::fs::read_dir(&proj)
        .map_err(|source| ReadError::Io {
            path: proj.clone(),
            source,
        })?
        .flatten()
        .map(|e| e.path())
        .collect();
    folders.sort();
    let mut out = Map::new();
    for sid in sessions {
        let mut bucket = Bucket::new();
        for d in &folders {
            let Ok(rd) = std::fs::read_dir(d) else {
                continue;
            };
            let mut names: Vec<String> = rd
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            let Some(t) = names
                .iter()
                .find(|n| n.starts_with(sid.as_str()) && n.ends_with(".jsonl"))
            else {
                continue;
            };
            scan.scan(&d.join(t), &mut bucket);
            let stem = t.strip_suffix(".jsonl").unwrap_or(t);
            let sub = d.join(stem).join("subagents");
            if let Ok(rd) = std::fs::read_dir(&sub) {
                let mut subs: Vec<PathBuf> = rd
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
                    .collect();
                subs.sort();
                for s in subs {
                    scan.scan(&s, &mut bucket);
                }
            }
        }
        let mut m = Map::new();
        for (id, (r, w)) in bucket {
            m.insert(id, json!({"read": r, "write": w}));
        }
        out.insert(sid.clone(), Value::Object(m));
    }
    Ok(Value::Object(out))
}

/// Measures the repository and the sessions: `{"links": {...}, "rw": {...}}`.
///
/// # Errors
/// A `ReadError` when the embedded parts, a pattern or the sessions folder cannot be read.
pub fn measure_all(repo: &Path, home: &Path) -> Result<Value, ReadError> {
    let repo = norm(&repo.to_string_lossy());
    let repo = repo.strip_suffix('/').unwrap_or(&repo).to_string();
    let replay = embedded::replay()?;
    let rx = Rx::new()?;
    let mut all = Vec::new();
    walk(&repo, &mut all);
    let all: Vec<String> = all
        .iter()
        .filter_map(|f| f.get(repo.len().saturating_add(1)..).map(str::to_string))
        .collect();
    let parts = load_parts(&replay, &rx, &all)?;
    let mut sessions: Vec<String> = replay.tags.keys().cloned().collect();
    sessions.sort();
    Ok(json!({
        "links": links(&parts, &repo)?,
        "rw": rw(&parts, &repo, home, &sessions)?,
    }))
}

/// Reads `--repo <dir> --home <dir>` of the measure command.
///
/// # Errors
/// `ReadError::Args` when one is missing.
pub fn parse_args(argv: &[String]) -> Result<(PathBuf, PathBuf), ReadError> {
    let find = |name: &str| -> Result<PathBuf, ReadError> {
        argv.iter()
            .position(|a| a == name)
            .and_then(|k| argv.get(k.saturating_add(1)))
            .map(PathBuf::from)
            .ok_or_else(|| ReadError::Args(format!("{name} is missing")))
    };
    Ok((find("--repo")?, find("--home")?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measure_order_puts_punctuation_digits_letters_and_lower_case_first() {
        assert_eq!(locale_cmp("a-b", "a.b"), Ordering::Less);
        assert_eq!(locale_cmp("a9", "ab"), Ordering::Less);
        assert_eq!(locale_cmp("B", "a"), Ordering::Greater);
        assert_eq!(locale_cmp("a", "A"), Ordering::Less);
        assert_eq!(locale_cmp("doc:a", "doc:a"), Ordering::Equal);
    }

    #[test]
    fn measure_paths_are_normalised_as_the_javascript_does() {
        assert_eq!(posix_normalize("a/b/../c"), "a/c");
        assert_eq!(posix_normalize("./x"), "x");
        assert_eq!(posix_normalize("a/.."), ".");
        assert_eq!(norm("C:\\a\\\\b//c"), "C:/a/b/c");
        assert_eq!(dirname("x.md"), ".");
    }

    #[test]
    fn measure_uri_decoding_keeps_reserved_characters() {
        assert_eq!(decode_uri("a%20b%23c").as_deref(), Some("a b%23c"));
        assert_eq!(decode_uri("a%zz"), None);
    }

    #[test]
    fn measure_heredoc_bodies_are_dropped() {
        let c = "cat > a.txt <<'EOF'\nx > b.txt\nEOF\necho hi > c.txt";
        assert_eq!(drop_heredocs(c), "cat > a.txt \n\necho hi > c.txt");
    }

    #[test]
    fn measure_a_file_pattern_with_braces_and_a_star_matches() {
        let specs = Rx::new().and_then(|rx| pattern_specs("docs/{a,b}/*.md", &rx));
        assert!(specs.is_ok_and(|s| s.len() == 2
            && s.iter().any(|x| x.re.is_match("docs/a/x.md"))
            && s.iter().any(|x| x.re.is_match("docs/b/x.md"))));
    }
}
