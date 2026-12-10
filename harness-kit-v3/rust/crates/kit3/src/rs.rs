//! A scanner for Rust source that needs no build (the design's map is "built from syntax alone, per file, with no
//! build needed"). It blanks comments and string and character literals, finds item headers at the start of lines,
//! cuts each item's span by balanced brackets, and lists the names a piece of code uses.
//!
//! It is built for this step's commit finder and site record, on code shaped like kit v1's. Anything it cannot cut
//! cleanly is marked unbalanced, and the site record treats that as ambiguous (implementation detail 3).

use kit_core::regex::Regex;

/// What an item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `fn`
    Fn,
    /// `struct`
    Struct,
    /// `enum`
    Enum,
    /// `union`
    Union,
    /// `trait`
    Trait,
    /// `type`
    Type,
    /// `const`
    Const,
    /// `static`
    Static,
    /// `impl`
    Impl,
    /// `mod`
    Mod,
    /// `macro_rules!`
    Macro,
}

impl Kind {
    /// The keyword.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Fn => "fn",
            Self::Struct => "struct",
            Self::Enum => "enum",
            Self::Union => "union",
            Self::Trait => "trait",
            Self::Type => "type",
            Self::Const => "const",
            Self::Static => "static",
            Self::Impl => "impl",
            Self::Mod => "mod",
            Self::Macro => "macro_rules!",
        }
    }

    /// A kind that names a type.
    #[must_use]
    pub const fn is_type(self) -> bool {
        matches!(
            self,
            Self::Struct | Self::Enum | Self::Union | Self::Trait | Self::Type
        )
    }

    /// A kind whose header ends only at its `;` (its value may hold braces).
    const fn ends_at_semicolon(self) -> bool {
        matches!(self, Self::Const | Self::Static | Self::Type)
    }
}

/// One item of a file.
#[derive(Debug, Clone)]
pub struct Item {
    /// What it is.
    pub kind: Kind,
    /// Its name; for an `impl`, the type it is for.
    pub name: String,
    /// The `impl` or `trait` it sits in, for a function or associated item.
    pub owner: Option<String>,
    /// The inline modules it sits in, joined with `::` (empty at the file's top).
    pub module: String,
    /// Byte offset of the start of its first line (the keyword's line; attributes and doc comments are not part).
    pub start: usize,
    /// Byte offset just past the `{` or `;` that ends its header.
    pub head_end: usize,
    /// Byte offset just past its last byte.
    pub end: usize,
    /// 1-based line of `start`.
    pub line: usize,
    /// 1-based line of the header's end.
    pub head_last_line: usize,
    /// 1-based line of its last byte.
    pub last_line: usize,
    /// Brackets balance in the cut (and, in a header, `<` and `>` not counting `->` and `=>`).
    pub balanced: bool,
    /// It has a `{ ... }` body.
    pub body: bool,
}

impl Item {
    /// `Owner::name` or `name`.
    #[must_use]
    pub fn qual(&self) -> String {
        match &self.owner {
            Some(o) => format!("{o}::{}", self.name),
            None => self.name.clone(),
        }
    }

    /// The text of the body including its braces (empty when there is none).
    #[must_use]
    pub fn body_of<'a>(&self, src: &'a str) -> &'a str {
        if self.body {
            src.get(self.head_end.saturating_sub(1)..self.end)
                .unwrap_or_default()
        } else {
            ""
        }
    }

    /// The whole item, from the start of its first line.
    #[must_use]
    pub fn text<'a>(&self, src: &'a str) -> &'a str {
        src.get(self.start..self.end).unwrap_or_default()
    }

    /// What a worker is shown as this item's signature: a function's header up to its body's `{` (or its `;`); for
    /// a type, constant or macro the whole item, since its body is its definition.
    #[must_use]
    pub fn signature<'a>(&self, src: &'a str) -> &'a str {
        if self.kind == Kind::Fn || self.kind == Kind::Impl || self.kind == Kind::Mod {
            src.get(self.start..self.head_end).unwrap_or_default()
        } else {
            self.text(src)
        }
    }

    /// The 1-based line of the signature's last byte.
    #[must_use]
    pub const fn signature_last_line(&self) -> usize {
        match self.kind {
            Kind::Fn | Kind::Impl | Kind::Mod => self.head_last_line,
            _ => self.last_line,
        }
    }
}

/// How a name is used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum How {
    /// `name(`
    Call,
    /// `.name(`
    Method,
    /// `.name` not called
    Field,
    /// `q::name` (the segment before it)
    Path(String),
    /// `name!`
    Macro,
    /// anything else
    Plain,
}

/// One use of a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Use {
    /// The name.
    pub name: String,
    /// How it is used.
    pub how: How,
}

/// The scanner's patterns, made once.
#[derive(Debug)]
pub struct Scanner {
    head: Regex,
    ident: Regex,
}

/// Words that are never a name defined in a workspace.
const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self",
    "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "union", "bool", "char",
    "str", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32", "f64",
];

impl Scanner {
    /// Builds the patterns.
    pub fn new() -> Result<Self, String> {
        let head = Regex::new(
            r#"^[ \t]*(?:pub(?:[ \t]*\([^)]*\))?[ \t]+)?(?:(?:const|async|unsafe|default|extern(?:[ \t]+"[^"]*")?)[ \t]+)*(fn|struct|enum|union|trait|type|const|static|mod|impl|macro_rules!)(?:[^A-Za-z0-9_!]|$)"#,
        )
        .map_err(|e| e.to_string())?;
        let ident = Regex::new(r"[A-Za-z_][A-Za-z0-9_]*").map_err(|e| e.to_string())?;
        Ok(Self { head, ident })
    }

    /// The items of `src`, in order of their start.
    #[must_use]
    pub fn items(&self, src: &str) -> Vec<Item> {
        let m = mask(src);
        let text = String::from_utf8_lossy(&m);
        let starts = line_starts(src);
        let mut out: Vec<Item> = Vec::new();
        for (idx, &ls) in starts.iter().enumerate() {
            let le = starts
                .get(idx.saturating_add(1))
                .copied()
                .unwrap_or(m.len());
            let line = text.get(ls..le).unwrap_or_default();
            let Some(c) = self.head.captures(line) else {
                continue;
            };
            let Some(kw) = c.get(1) else { continue };
            let kind = match kw.as_str() {
                "fn" => Kind::Fn,
                "struct" => Kind::Struct,
                "enum" => Kind::Enum,
                "union" => Kind::Union,
                "trait" => Kind::Trait,
                "type" => Kind::Type,
                "const" => Kind::Const,
                "static" => Kind::Static,
                "mod" => Kind::Mod,
                "impl" => Kind::Impl,
                _ => Kind::Macro,
            };
            let after = ls.saturating_add(kw.end());
            let (head_end, end, balanced, body) = span(&m, after, kind);
            let name = if kind == Kind::Impl {
                impl_type(text.get(after..head_end).unwrap_or_default())
            } else {
                self.name_after(text.get(after..head_end).unwrap_or_default())
            };
            if name.is_empty() {
                continue;
            }
            out.push(Item {
                kind,
                name,
                owner: None,
                module: String::new(),
                start: ls,
                head_end,
                end,
                line: idx.saturating_add(1),
                head_last_line: line_of(&starts, head_end.saturating_sub(1)),
                last_line: line_of(&starts, end.saturating_sub(1)),
                balanced,
                body,
            });
        }
        // Owners and inline modules: the innermost enclosing impl/trait, and every enclosing mod.
        let frames: Vec<(Kind, String, usize, usize)> = out
            .iter()
            .filter(|i| i.body && matches!(i.kind, Kind::Impl | Kind::Trait | Kind::Mod))
            .map(|i| (i.kind, i.name.clone(), i.head_end, i.end))
            .collect();
        for it in &mut out {
            let inside = |a: usize, z: usize| a <= it.start && it.end <= z;
            it.owner = frames
                .iter()
                .filter(|(k, _, a, z)| *k != Kind::Mod && inside(*a, *z))
                .max_by_key(|(_, _, a, _)| *a)
                .map(|(_, n, _, _)| n.clone());
            it.module = frames
                .iter()
                .filter(|(k, _, a, z)| *k == Kind::Mod && inside(*a, *z))
                .map(|(_, n, _, _)| n.as_str())
                .collect::<Vec<_>>()
                .join("::");
        }
        out
    }

    /// The first identifier after a keyword (`r#` and `mut` skipped).
    fn name_after(&self, rest: &str) -> String {
        let rest = rest.trim_start();
        let rest = rest.strip_prefix("r#").unwrap_or(rest);
        let rest = rest
            .strip_prefix("mut ")
            .map_or(rest, str::trim_start);
        self.ident
            .find(rest)
            .filter(|m| m.start() == 0)
            .map(|m| m.as_str().to_owned())
            .unwrap_or_default()
    }

    /// The names used in `code` (comments and literals blanked first), each with how it is used, keywords left out.
    #[must_use]
    pub fn uses(&self, code: &str) -> Vec<Use> {
        let m = mask(code);
        let t = String::from_utf8_lossy(&m);
        let b = t.as_bytes();
        let mut out = Vec::new();
        for mt in self.ident.find_iter(&t) {
            let name = mt.as_str();
            if KEYWORDS.contains(&name) {
                continue;
            }
            // A digit or letter just before means this is the tail of a number such as `1e10` or `0x1f`.
            let before = b.get(..mt.start()).unwrap_or_default();
            if before
                .last()
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
            {
                continue;
            }
            let prev = before.iter().rev().find(|c| !c.is_ascii_whitespace());
            let after = b.get(mt.end()..).unwrap_or_default();
            let next = after.iter().find(|c| !c.is_ascii_whitespace());
            let called = next == Some(&b'(') || turbofish_call(after);
            let how = if next == Some(&b'!') && !after.starts_with(b"!=") {
                How::Macro
            } else if prev == Some(&b'.') {
                if called { How::Method } else { How::Field }
            } else if before.trim_ascii_end().ends_with(b"::") {
                let q = before.trim_ascii_end();
                let q = q.get(..q.len().saturating_sub(2)).unwrap_or_default();
                let q = String::from_utf8_lossy(q);
                let seg = self
                    .ident
                    .find_iter(&q)
                    .last()
                    .filter(|s| s.end() == q.trim_end().len())
                    .map(|s| s.as_str().to_owned())
                    .unwrap_or_default();
                How::Path(seg)
            } else if called {
                How::Call
            } else {
                How::Plain
            };
            out.push(Use {
                name: name.to_owned(),
                how,
            });
        }
        out
    }

    /// The identifiers in `code` (comments and literals blanked).
    #[must_use]
    pub fn idents(&self, code: &str) -> Vec<String> {
        let m = mask(code);
        let t = String::from_utf8_lossy(&m);
        self.ident
            .find_iter(&t)
            .map(|x| x.as_str().to_owned())
            .collect()
    }
}

/// `::<...>(` follows.
fn turbofish_call(after: &[u8]) -> bool {
    let a = after.trim_ascii_start();
    let Some(rest) = a.strip_prefix(b"::<") else {
        return false;
    };
    let mut depth = 1u32;
    for (i, c) in rest.iter().enumerate() {
        match c {
            b'<' => depth = depth.saturating_add(1),
            b'>' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return rest
                        .get(i.saturating_add(1)..)
                        .unwrap_or_default()
                        .trim_ascii_start()
                        .starts_with(b"(");
                }
            }
            _ => {}
        }
    }
    false
}

/// The type an `impl` header is for: the part after ` for ` when there is one, its last path segment, without
/// generic arguments.
fn impl_type(head: &str) -> String {
    let mut h = head.trim_start();
    if h.starts_with('<') {
        let mut depth = 0i32;
        let mut cut = h.len();
        for (i, c) in h.char_indices() {
            match c {
                '<' => depth = depth.saturating_add(1),
                '>' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        cut = i.saturating_add(1);
                        break;
                    }
                }
                _ => {}
            }
        }
        h = h.get(cut..).unwrap_or_default();
    }
    let h = h.trim_end_matches(['{', ';']).trim();
    let h = h.split(" where").next().unwrap_or_default();
    let ty = h.rsplit(" for ").next().unwrap_or(h).trim();
    let ty = ty.trim_start_matches('&').trim_start_matches("dyn ").trim();
    let base = ty.split('<').next().unwrap_or_default();
    base.rsplit("::").next().unwrap_or_default().trim().to_owned()
}

/// From `from` (just past the keyword): where the header ends, where the item ends, whether the cut balances, and
/// whether it has a body.
fn span(m: &[u8], from: usize, kind: Kind) -> (usize, usize, bool, bool) {
    let (mut paren, mut brack, mut brace, mut angle) = (0i64, 0i64, 0i64, 0i64);
    let mut prev = b' ';
    let mut i = from;
    while let Some(&c) = m.get(i) {
        match c {
            b'(' => paren = paren.saturating_add(1),
            b')' => paren = paren.saturating_sub(1),
            b'[' => brack = brack.saturating_add(1),
            b']' => brack = brack.saturating_sub(1),
            b'<' if !kind.ends_at_semicolon() => angle = angle.saturating_add(1),
            b'>' if !kind.ends_at_semicolon() && prev != b'-' && prev != b'=' => {
                angle = angle.saturating_sub(1);
            }
            b'{' if kind.ends_at_semicolon() => brace = brace.saturating_add(1),
            b'}' if kind.ends_at_semicolon() => brace = brace.saturating_sub(1),
            b'{' if paren == 0 && brack == 0 => {
                let head_end = i.saturating_add(1);
                let close = matching_brace(m, i);
                let end = close.map_or(m.len(), |z| z.saturating_add(1));
                return (head_end, end, angle == 0 && close.is_some(), true);
            }
            b';' if paren == 0 && brack == 0 && brace == 0 => {
                let end = i.saturating_add(1);
                return (end, end, angle == 0 || kind.ends_at_semicolon(), false);
            }
            _ => {}
        }
        if !c.is_ascii_whitespace() {
            prev = c;
        }
        i = i.saturating_add(1);
    }
    (m.len(), m.len(), false, false)
}

/// The index of the `}` that closes the `{` at `open`.
fn matching_brace(m: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0i64;
    for (i, c) in m.iter().enumerate().skip(open) {
        match c {
            b'{' => depth = depth.saturating_add(1),
            b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Byte offsets where lines start.
#[must_use]
pub fn line_starts(src: &str) -> Vec<usize> {
    let mut v = vec![0];
    v.extend(
        src.bytes()
            .enumerate()
            .filter(|(_, b)| *b == b'\n')
            .map(|(i, _)| i.saturating_add(1))
            .filter(|&i| i < src.len()),
    );
    v
}

/// The 1-based line holding byte `off`.
#[must_use]
pub fn line_of(starts: &[usize], off: usize) -> usize {
    match starts.binary_search(&off) {
        Ok(i) => i.saturating_add(1),
        Err(i) => i,
    }
}

/// The byte at `i`, or 0 past the end.
fn at(b: &[u8], i: usize) -> u8 {
    b.get(i).copied().unwrap_or(0)
}

/// The byte before `i` is part of an identifier.
fn ident_before(b: &[u8], i: usize) -> bool {
    i > 0
        && b.get(i.saturating_sub(1))
            .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
}

/// `src` with comments and the insides of string and character literals turned to spaces (line breaks kept, every
/// offset unchanged), so that brackets and names can be found by counting.
#[must_use]
pub fn mask(src: &str) -> Vec<u8> {
    mask_with(src, true)
}

/// `src` with comments blanked and, when `strings` is false, literals kept: two texts that differ only in comments
/// and spacing compare equal after this and [`squash`].
#[must_use]
pub fn uncommented(src: &str) -> String {
    String::from_utf8_lossy(&mask_with(src, false)).into_owned()
}

/// White space runs made one space, ends trimmed.
#[must_use]
pub fn squash(s: &str) -> String {
    s.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
}

/// [`mask`], with literals blanked only when `strings` is true.
fn mask_with(src: &str, strings: bool) -> Vec<u8> {
    let b = src.as_bytes();
    let n = b.len();
    let mut out = b.to_vec();
    let blank = |out: &mut Vec<u8>, a: usize, z: usize| {
        for c in out.iter_mut().take(z.min(n)).skip(a) {
            if *c != b'\n' {
                *c = b' ';
            }
        }
    };
    let next = |i: usize, k: usize| i.saturating_add(k);
    let mut i = 0usize;
    while i < n {
        let c = at(b, i);
        let c1 = at(b, next(i, 1));
        if c == b'/' && c1 == b'/' {
            let z = (i..n).find(|&k| at(b, k) == b'\n').unwrap_or(n);
            blank(&mut out, i, z);
            i = z;
            continue;
        }
        if c == b'/' && c1 == b'*' {
            let mut depth = 0u32;
            let mut j = i;
            while j < n {
                if at(b, j) == b'/' && at(b, next(j, 1)) == b'*' {
                    depth = depth.saturating_add(1);
                    j = next(j, 2);
                } else if at(b, j) == b'*' && at(b, next(j, 1)) == b'/' {
                    depth = depth.saturating_sub(1);
                    j = next(j, 2);
                    if depth == 0 {
                        break;
                    }
                } else {
                    j = next(j, 1);
                }
            }
            blank(&mut out, i, j);
            i = j;
            continue;
        }
        let prefixed = (c == b'b' || c == b'c') && !ident_before(b, i);
        if (c == b'r' && !ident_before(b, i)) || (prefixed && c1 == b'r') {
            let r_at = if c == b'r' { i } else { next(i, 1) };
            let mut j = next(r_at, 1);
            let mut hashes = 0usize;
            while at(b, j) == b'#' {
                hashes = hashes.saturating_add(1);
                j = next(j, 1);
            }
            if at(b, j) == b'"' {
                let from = next(j, 1);
                let mut k = from;
                while k < n
                    && !(at(b, k) == b'"' && (1..=hashes).all(|h| at(b, next(k, h)) == b'#'))
                {
                    k = next(k, 1);
                }
                if strings {
                    blank(&mut out, from, k);
                }
                i = next(k, next(hashes, 1));
                continue;
            }
        }
        if c == b'"' || (prefixed && c1 == b'"') {
            let q = if c == b'"' { i } else { next(i, 1) };
            let mut k = next(q, 1);
            while k < n {
                match at(b, k) {
                    b'\\' => k = next(k, 2),
                    b'"' => break,
                    _ => k = next(k, 1),
                }
            }
            if strings {
                blank(&mut out, next(q, 1), k);
            }
            i = next(k, 1);
            continue;
        }
        if c == b'\'' || (c == b'b' && c1 == b'\'' && !ident_before(b, i)) {
            let q = if c == b'\'' { i } else { next(i, 1) };
            let first = at(b, next(q, 1));
            if first == b'\\' {
                if let Some(z) = (next(q, 2)..next(q, 14).min(n)).find(|&k| at(b, k) == b'\'') {
                    if strings {
                        blank(&mut out, next(q, 1), z);
                    }
                    i = next(z, 1);
                    continue;
                }
            } else if first != b'\'' && first != 0 {
                let len = utf8_len(first);
                if at(b, next(q, next(len, 1))) == b'\'' {
                    if strings {
                        blank(&mut out, next(q, 1), next(q, next(len, 1)));
                    }
                    i = next(q, next(len, 2));
                    continue;
                }
            }
            i = next(q, 1);
            continue;
        }
        i = next(i, 1);
    }
    out
}

/// The length of the UTF-8 character that starts with byte `b`.
const fn utf8_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b >= 0xF0 {
        4
    } else if b >= 0xE0 {
        3
    } else {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = r#"//! doc
use std::path::Path;

/// A place.
struct Places {
    root: PathBuf,
    kit_end: Option<KitEnd>,
}

impl Places {
    fn of(ctx: &Context) -> Self {
        let s = "a { brace } in a string";
        let c = '{';
        Self { root: x(s, c), kit_end: None }
    }
}

fn decide(
    c: &Counted,
    kit_end: Option<&KitEnd>,
) -> Option<Vec<u16>> {
    // } a brace in a comment
    if let Some(k) = kit_end { Some(k.prog.encode_utf16().collect()) } else { None }
}

const LIST: [(&str, f64); 2] = [("a", 1.0), ("b", 2.0)];

fn lifetimes<'a>(x: &'a str) -> &'a str { x }

#[cfg(test)]
mod tests {
    fn helper() -> u8 { 1 }
}
"#;

    #[test]
    fn items_are_found_with_their_spans_owners_and_modules() -> Result<(), String> {
        let items = Scanner::new()?.items(SRC);
        let names: Vec<String> = items
            .iter()
            .map(|i| format!("{}:{}:{}", i.kind.word(), i.qual(), i.line))
            .collect();
        assert_eq!(
            names,
            vec![
                "struct:Places:5",
                "impl:Places:10",
                "fn:Places::of:11",
                "fn:decide:18",
                "const:LIST:26",
                "fn:lifetimes:28",
                "mod:tests:31",
                "fn:helper:32"
            ]
        );
        assert!(items.iter().all(|i| i.balanced));
        let decide = items.iter().find(|i| i.name == "decide");
        assert_eq!(decide.map(|d| (d.head_last_line, d.last_line)), Some((21, 24)));
        assert_eq!(
            decide.map(|d| d.signature(SRC)),
            Some("fn decide(\n    c: &Counted,\n    kit_end: Option<&KitEnd>,\n) -> Option<Vec<u16>> {")
        );
        assert_eq!(
            items.iter().find(|i| i.name == "helper").map(|i| i.module.as_str()),
            Some("tests")
        );
        let of = items.iter().find(|i| i.name == "of");
        assert_eq!(of.map(|i| i.last_line), Some(15));
        Ok(())
    }

    #[test]
    fn uses_tell_calls_methods_fields_and_paths_apart() -> Result<(), String> {
        let u = Scanner::new()?.uses("let x = Places::of(ctx); y.kit_end.as_ref(); decide(&c, None); w!(1); KitEnd { prog };");
        let has = |n: &str, h: How| u.iter().any(|x| x.name == n && x.how == h);
        assert!(has("of", How::Path("Places".into())));
        assert!(has("kit_end", How::Field));
        assert!(has("as_ref", How::Method));
        assert!(has("decide", How::Call));
        assert!(has("w", How::Macro));
        assert!(has("KitEnd", How::Plain));
        assert!(!u.iter().any(|x| x.name == "let"));
        Ok(())
    }

    #[test]
    fn masking_keeps_offsets_and_blanks_literals_and_comments() {
        let s = "a /* { */ \"}\" r#\"{\"# '}' 'a b";
        let m = mask(s);
        assert_eq!(m.len(), s.len());
        assert!(!m.contains(&b'{') && !m.contains(&b'}'));
    }
}
