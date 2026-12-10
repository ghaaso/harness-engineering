//! Test step 2's Go support (2-OD1, the user's choice of 4 Dec: real Go commits from fomi-backend). Built like
//! `rs.rs`, with no build needed: it blanks comments and literals, finds top-level declarations at the start of lines
//! (gofmt puts them at column 0), cuts each by balanced brackets and Go's line-end rule, and lists the names a piece of
//! code uses. Anything it cannot cut cleanly, or that is incomplete alone, is marked unbalanced, which implementation
//! detail 3 treats as ambiguous.
//!
//! It also holds the Go commit finder (`kit2 gocommits`) and a reader self-check on real files (`kit2 goread`).

use crate::commits::{Join, Place, Site};
use crate::git;
use crate::rs::{How, Item, Kind, Use, line_of, line_starts, squash};
use crate::util::{Res, opt, write};
use kit_core::regex::Regex;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The Go keyword for a kind this reader makes.
#[must_use]
pub const fn word(k: Kind) -> &'static str {
    match k {
        Kind::Fn => "func",
        Kind::Static => "var",
        Kind::Const => "const",
        _ => "type",
    }
}

/// `Owner.name` or `name`.
#[must_use]
pub fn qual(i: &Item) -> String {
    match &i.owner {
        Some(o) => format!("{o}.{}", i.name),
        None => i.name.clone(),
    }
}

/// Words that are never a name a package defines.
const KEYWORDS: &[&str] = &[
    "break", "case", "chan", "const", "continue", "default", "defer", "else", "fallthrough", "for", "func", "go",
    "goto", "if", "import", "interface", "map", "package", "range", "return", "select", "struct", "switch", "type",
    "var", "nil", "true", "false", "iota", "_",
];

/// The reader's patterns, made once.
#[derive(Debug)]
pub struct Go {
    head: Regex,
    ident: Regex,
}

impl Go {
    /// Builds the patterns.
    pub fn new() -> Res<Self> {
        let head = Regex::new(r"^(func|type|const|var)(?:[ \t(]|$)").map_err(|e| e.to_string())?;
        let ident = Regex::new(r"[\p{L}_][\p{L}\p{Nd}_]*").map_err(|e| e.to_string())?;
        Ok(Self { head, ident })
    }

    /// The top-level declarations of `src`, in order: one item per function or method, and one per name a `type`,
    /// `const` or `var` spec declares.
    #[must_use]
    pub fn items(&self, src: &str) -> Vec<Item> {
        let m = mask(src);
        let text = String::from_utf8_lossy(&m);
        let starts = line_starts(src);
        let mut out: Vec<Item> = Vec::new();
        let mut skip_to = 0usize;
        for (idx, &ls) in starts.iter().enumerate() {
            if ls < skip_to {
                continue;
            }
            let le = starts.get(idx.saturating_add(1)).copied().unwrap_or(m.len());
            let line = text.get(ls..le).unwrap_or_default();
            let Some(kw) = self.head.captures(line).and_then(|c| c.get(1)) else {
                continue;
            };
            let after = ls.saturating_add(kw.end());
            let found = match kw.as_str() {
                "func" => self.func(&m, &text, &starts, ls, after).into_iter().collect(),
                "type" => self.decl(&m, &text, &starts, ls, after, Kind::Type),
                "const" => self.decl(&m, &text, &starts, ls, after, Kind::Const),
                _ => self.decl(&m, &text, &starts, ls, after, Kind::Static),
            };
            skip_to = found.iter().map(|i| i.end).max().unwrap_or(ls);
            out.extend(found);
        }
        out
    }

    /// A function or method whose `func` keyword ends at `after`.
    fn func(&self, m: &[u8], text: &str, starts: &[usize], ls: usize, after: usize) -> Option<Item> {
        let mut i = skip_blank(m, after);
        let mut owner = None;
        if at(m, i) == b'(' {
            let close = matching(m, i, b'(', b')')?;
            owner = Some(receiver_type(text.get(i.saturating_add(1)..close)?));
            i = skip_blank(m, close.saturating_add(1));
        }
        let name = self.ident_at(text, i)?;
        i = i.saturating_add(name.len());
        let line = line_of(starts, ls);
        let item = |head_end: usize, end: usize, balanced: bool, body: bool| Item {
            kind: Kind::Fn,
            name: name.clone(),
            owner: owner.clone(),
            module: String::new(),
            start: ls,
            head_end,
            end,
            line,
            head_last_line: line_of(starts, head_end.saturating_sub(1)),
            last_line: line_of(starts, end.saturating_sub(1)),
            balanced,
            body,
        };
        let (mut paren, mut brack) = (0i64, 0i64);
        while let Some(&c) = m.get(i) {
            match c {
                b'(' => paren = paren.saturating_add(1),
                b')' => paren = paren.saturating_sub(1),
                b'[' => brack = brack.saturating_add(1),
                b']' => brack = brack.saturating_sub(1),
                b'{' if paren == 0 && brack == 0 => {
                    let before = text.get(..i).unwrap_or_default().trim_end();
                    if ends_with_word(before, "interface") || ends_with_word(before, "struct") {
                        // A result type's own braces (`interface{}`), not the body.
                        i = matching(m, i, b'{', b'}').map_or(m.len(), |z| z.saturating_add(1));
                        continue;
                    }
                    let close = matching(m, i, b'{', b'}');
                    let end = close.map_or(m.len(), |z| z.saturating_add(1));
                    return Some(item(i.saturating_add(1), end, close.is_some(), true));
                }
                b'\n' if paren == 0 && brack == 0 => return Some(item(i, i, true, false)),
                _ => {}
            }
            if paren < 0 || brack < 0 {
                return Some(item(i, i, false, false));
            }
            i = i.saturating_add(1);
        }
        Some(item(m.len(), m.len(), false, false))
    }

    /// The specs of a `type`, `const` or `var` declaration whose keyword ends at `after`: the single form, or each
    /// spec of a `( ... )` group.
    fn decl(&self, m: &[u8], text: &str, starts: &[usize], ls: usize, after: usize, kind: Kind) -> Vec<Item> {
        let i = skip_blank(m, after);
        let mut out = Vec::new();
        let mut push = |from: usize, (end, balanced): (usize, bool), item_start: usize| {
            let spec = text.get(from..end).unwrap_or_default();
            let (names, rest) = self.spec_names(spec, kind);
            // A `const` spec with names only repeats the previous spec's value (iota): incomplete alone.
            let complete = !(kind == Kind::Const && rest.trim().is_empty());
            for name in names {
                out.push(Item {
                    kind,
                    name,
                    owner: None,
                    module: String::new(),
                    start: item_start,
                    head_end: end,
                    end,
                    line: line_of(starts, item_start),
                    head_last_line: line_of(starts, end.saturating_sub(1)),
                    last_line: line_of(starts, end.saturating_sub(1)),
                    balanced: balanced && complete,
                    body: false,
                });
            }
        };
        if at(m, i) != b'(' {
            push(i, spec_end(m, i, m.len()), ls);
            return out;
        }
        let close = matching(m, i, b'(', b')').unwrap_or(m.len());
        let mut j = next_line(m, i);
        while j < close {
            if at(m, j) == b'\t' && is_ident_start(at(m, j.saturating_add(1))) {
                let from = j.saturating_add(1);
                let cut = spec_end(m, from, close);
                push(from, cut, j);
                j = cut.0;
            }
            j = next_line(m, j);
        }
        out
    }

    /// The names a spec declares (`a, b int = ...`: `a` and `b`; a type spec: its one name), and the text after them.
    fn spec_names<'a>(&self, spec: &'a str, kind: Kind) -> (Vec<String>, &'a str) {
        let mut rest = spec.trim_start();
        let mut names = Vec::new();
        while let Some(n) = self.ident.find(rest).filter(|x| x.start() == 0) {
            names.push(n.as_str().to_owned());
            rest = rest.get(n.end()..).unwrap_or_default().trim_start();
            if kind == Kind::Type {
                break;
            }
            match rest.strip_prefix(',') {
                Some(r) => rest = r.trim_start(),
                None => break,
            }
        }
        (names, rest)
    }

    /// The identifier starting exactly at byte `i` of `text`.
    fn ident_at(&self, text: &str, i: usize) -> Option<String> {
        self.ident
            .find(text.get(i..)?)
            .filter(|x| x.start() == 0)
            .map(|x| x.as_str().to_owned())
    }

    /// The identifiers in `code` (comments and literals blanked).
    #[must_use]
    pub fn idents(&self, code: &str) -> Vec<String> {
        let m = mask(code);
        let t = String::from_utf8_lossy(&m);
        self.ident.find_iter(&t).map(|x| x.as_str().to_owned()).collect()
    }

    /// The names used in `code`, each with how: `.name(` a method, `.name` a field or a name from another package,
    /// `name(` a call, else plain. Keywords left out.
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
            let dot = mt.start() > 0 && b.get(mt.start().saturating_sub(1)) == Some(&b'.');
            let call = b.get(mt.end()..).unwrap_or_default().trim_ascii_start().starts_with(b"(");
            let how = match (dot, call) {
                (true, true) => How::Method,
                (true, false) => How::Field,
                (false, true) => How::Call,
                (false, false) => How::Plain,
            };
            out.push(Use { name: name.to_owned(), how });
        }
        out
    }
}

/// The receiver's type name: `s *Server[T]` gives `Server`.
fn receiver_type(recv: &str) -> String {
    let last = recv.split_whitespace().last().unwrap_or_default();
    let base = last.trim_start_matches('*');
    base.split('[').next().unwrap_or_default().to_owned()
}

/// `s` ends with the whole word `w`.
fn ends_with_word(s: &str, w: &str) -> bool {
    s.strip_suffix(w)
        .is_some_and(|r| !r.ends_with(|c: char| c.is_alphanumeric() || c == '_'))
}

/// From `from`: where a spec ends (at the first line break outside brackets after a token that ends a statement, by
/// Go's semicolon rule), and whether it balances. A closer below zero (the group's `)`) ends it unbalanced.
fn spec_end(m: &[u8], from: usize, limit: usize) -> (usize, bool) {
    let (mut paren, mut brack, mut brace) = (0i64, 0i64, 0i64);
    let (mut last, mut last2) = (0u8, 0u8);
    let mut i = from;
    while i < limit {
        let c = at(m, i);
        match c {
            b'(' => paren = paren.saturating_add(1),
            b')' => paren = paren.saturating_sub(1),
            b'[' => brack = brack.saturating_add(1),
            b']' => brack = brack.saturating_sub(1),
            b'{' => brace = brace.saturating_add(1),
            b'}' => brace = brace.saturating_sub(1),
            b'\n' if paren == 0 && brack == 0 && brace == 0 && ends_statement(last, last2) => return (i, true),
            _ => {}
        }
        if paren < 0 || brack < 0 || brace < 0 {
            return (i, false);
        }
        if !c.is_ascii_whitespace() {
            last2 = last;
            last = c;
        }
        i = i.saturating_add(1);
    }
    (limit, paren == 0 && brack == 0 && brace == 0 && ends_statement(last, last2))
}

/// A line whose last token ends in `last` (after `last2`) gets an automatic semicolon (the Go spec's rule).
fn ends_statement(last: u8, last2: u8) -> bool {
    last.is_ascii_alphanumeric()
        || last >= 0x80
        || matches!(last, b'_' | b'"' | b'`' | b'\'' | b')' | b']' | b'}')
        || (last == b'+' && last2 == b'+')
        || (last == b'-' && last2 == b'-')
}

/// The index of the closer that matches the opener at `open`.
fn matching(m: &[u8], open: usize, o: u8, c: u8) -> Option<usize> {
    let mut depth = 0i64;
    for (i, &x) in m.iter().enumerate().skip(open) {
        if x == o {
            depth = depth.saturating_add(1);
        } else if x == c {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// The first byte at or after `i` that is not a space or tab.
fn skip_blank(m: &[u8], mut i: usize) -> usize {
    while matches!(at(m, i), b' ' | b'\t') {
        i = i.saturating_add(1);
    }
    i
}

/// The start of the line after the one holding byte `i`.
fn next_line(m: &[u8], i: usize) -> usize {
    (i..m.len())
        .find(|&k| at(m, k) == b'\n')
        .map_or(m.len(), |k| k.saturating_add(1))
}

/// A byte that can start an identifier.
const fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c >= 0x80
}

/// The byte at `i`, or 0 past the end.
fn at(b: &[u8], i: usize) -> u8 {
    b.get(i).copied().unwrap_or(0)
}

/// `src` with comments and the insides of string, raw string and rune literals turned to spaces, every offset
/// unchanged. Line breaks are kept, except inside raw strings, where they are blanked too so that a raw string never
/// ends a declaration by Go's line rule.
#[must_use]
pub fn mask(src: &str) -> Vec<u8> {
    mask_with(src, true)
}

/// `src` with comments blanked and literals kept: two texts that differ only in comments and spacing compare equal
/// after this and [`squash`].
#[must_use]
pub fn uncommented(src: &str) -> String {
    String::from_utf8_lossy(&mask_with(src, false)).into_owned()
}

/// [`mask`], with literals blanked only when `strings` is true.
fn mask_with(src: &str, strings: bool) -> Vec<u8> {
    let b = src.as_bytes();
    let n = b.len();
    let mut out = b.to_vec();
    let blank = |out: &mut Vec<u8>, a: usize, z: usize, lines: bool| {
        for c in out.iter_mut().take(z.min(n)).skip(a) {
            if lines || *c != b'\n' {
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
            blank(&mut out, i, z, false);
            i = z;
        } else if c == b'/' && c1 == b'*' {
            let z = (next(i, 2)..n)
                .find(|&k| at(b, k) == b'*' && at(b, next(k, 1)) == b'/')
                .map_or(n, |k| next(k, 2));
            blank(&mut out, i, z, false);
            i = z;
        } else if c == b'`' {
            let z = (next(i, 1)..n).find(|&k| at(b, k) == b'`').unwrap_or(n);
            if strings {
                blank(&mut out, next(i, 1), z, true);
            }
            i = next(z, 1);
        } else if c == b'"' || c == b'\'' {
            let mut k = next(i, 1);
            while k < n {
                match at(b, k) {
                    b'\\' => k = next(k, 2),
                    b'\n' => break,
                    x if x == c => break,
                    _ => k = next(k, 1),
                }
            }
            if strings {
                blank(&mut out, next(i, 1), k, false);
            }
            i = next(k, 1);
        } else {
            i = next(i, 1);
        }
    }
    out
}

/// A function whose body changed: its file, the item in the parent and at the commit, both texts, and the changed
/// lines (old side, new side).
type FnChange = (String, Item, Item, String, String, Vec<usize>, Vec<usize>);

/// The identity of an item across two versions of a file.
fn key(i: &Item) -> (Kind, Option<String>, String) {
    (i.kind, i.owner.clone(), i.name.clone())
}

/// Lines `a..=z` overlap `lines`.
fn touches(lines: &[usize], a: usize, z: usize) -> bool {
    lines.iter().any(|l| (a..=z).contains(l))
}

/// The text of lines `wanted` (1-based) of `src` that fall in `a..=z`.
fn lines_in(src: &str, wanted: &[usize], a: usize, z: usize) -> String {
    src.lines()
        .enumerate()
        .filter(|(i, _)| {
            let n = i.saturating_add(1);
            (a..=z).contains(&n) && wanted.contains(&n)
        })
        .map(|(_, l)| l)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The package folder of a file: its folder, or `.` at the repository's top.
#[must_use]
pub fn package_of(file: &str) -> String {
    let d = Path::new(file).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    if d.is_empty() { ".".to_owned() } else { d }
}

/// A Go file of package `dir` itself (not a test, not a subfolder's).
#[must_use]
pub fn in_package(file: &str, dir: &str) -> bool {
    file.ends_with(".go") && !file.ends_with("_test.go") && package_of(file) == dir
}

/// The joins and places of package `dir` from `parent` to `commit`, by step 1's rule (`commits::analyse`): a join is
/// a new item, a function whose signature changed, or a type, constant or variable whose definition changed; a place
/// is an existing function whose body changed and whose changed lines use a join's name. Test files are neither.
pub fn analyse(go: &Go, repo: &Path, parent: &str, commit: &str, dir: &str) -> Res<Site> {
    let mut site = Site::default();
    let mut fn_changes: Vec<FnChange> = Vec::new();
    let same = |a: &str, b: &str| squash(&uncommented(a)) == squash(&uncommented(b));
    for file in git::changed(repo, parent, commit, dir)?
        .into_iter()
        .filter(|f| in_package(f, dir))
    {
        let p = git::show(repo, parent, &file).unwrap_or_default();
        let c = git::show(repo, commit, &file).unwrap_or_default();
        let (old, new) = git::changed_lines(repo, parent, commit, &file)?;
        let ip = go.items(&p);
        let ic = go.items(&c);
        for it in &ic {
            if !touches(&new, it.line, it.last_line) {
                continue;
            }
            let before = ip.iter().find(|x| key(x) == key(it));
            let head_changed = before.is_some_and(|b| !same(b.signature(&p), it.signature(&c)));
            let is_join = match (it.kind, before) {
                (_, None) => true,
                (Kind::Fn, Some(_)) => head_changed,
                (_, Some(b)) => !same(b.text(&p), it.text(&c)),
            };
            if !it.balanced && (is_join || it.kind == Kind::Fn) {
                site.notes.push(format!("{file}:{} `{}` changed but could not be cut cleanly", it.line, qual(it)));
                continue;
            }
            if is_join {
                let mut names: BTreeSet<String> = BTreeSet::new();
                names.insert(it.name.clone());
                if let Some(b) = before {
                    let was: BTreeSet<String> = go.idents(b.signature(&p)).into_iter().collect();
                    names.extend(go.idents(it.signature(&c)).into_iter().filter(|n| !was.contains(n)));
                }
                site.joins.push(Join {
                    file: file.clone(),
                    kind: it.kind,
                    qual: qual(it),
                    names,
                    new: before.is_none(),
                    line: it.line,
                });
            }
            if it.kind == Kind::Fn
                && let Some(b) = before
                && !same(b.body_of(&p), it.body_of(&c))
            {
                fn_changes.push((file.clone(), b.clone(), it.clone(), p.clone(), c.clone(), old.clone(), new.clone()));
            }
        }
        for it in ip.iter().filter(|x| touches(&old, x.line, x.last_line)) {
            if !ic.iter().any(|x| key(x) == key(it)) {
                site.notes.push(format!("{file}:{} `{}` removed", it.line, qual(it)));
            }
        }
    }
    let join_names: BTreeSet<String> = site.joins.iter().flat_map(|j| j.names.iter().cloned()).collect();
    for (file, b, it, p, c, old, new) in fn_changes {
        let changed = format!(
            "{}\n{}",
            lines_in(&c, &new, it.line, it.last_line),
            lines_in(&p, &old, b.line, b.last_line)
        );
        let mentions: BTreeSet<String> = go
            .idents(&changed)
            .into_iter()
            .filter(|n| join_names.contains(n) && *n != it.name)
            .collect();
        if mentions.is_empty() {
            site.notes.push(format!("{file}:{} `{}` changed without using a join", it.line, qual(&it)));
            continue;
        }
        site.places.push(Place { file, qual: qual(&it), module: String::new(), line: it.line, mentions });
    }
    Ok(site)
}

/// `kit2 gocommits --repo <dir> [--rev <rev>] [--out <file.json>]`: every commit where one Go package gained or
/// changed a shared item and two or more of its existing functions changed to use it. Read-only on the repository.
pub fn commits_main(args: &[String]) -> Res<String> {
    let repo = Path::new(opt(args, "--repo").ok_or("--repo <dir> is required")?);
    let rev = opt(args, "--rev").unwrap_or("HEAD");
    let go = Go::new()?;
    let mut rows = Vec::new();
    let mut seen = 0usize;
    let mut errors: Vec<String> = Vec::new();
    for (c, subject) in git::commits(repo, rev, "*.go")? {
        seen = seen.saturating_add(1);
        let parent = format!("{c}^");
        let Ok(files) = git::changed(repo, &parent, &c, "*.go") else {
            continue;
        };
        let dirs: BTreeSet<String> = files
            .iter()
            .filter(|f| f.ends_with(".go") && !f.ends_with("_test.go"))
            .map(|f| package_of(f))
            .collect();
        for dir in dirs {
            let site = match analyse(&go, repo, &parent, &c, &dir) {
                Ok(s) => s,
                Err(e) => {
                    errors.push(format!("{} {dir}: {e}", c.get(..9).unwrap_or_default()));
                    continue;
                }
            };
            if site.joins.is_empty() || site.places.len() < 2 {
                continue;
            }
            rows.push(json!({
                "commit": c, "subject": subject, "package": dir,
                "joins": site.joins.iter().map(|j| json!({"kind": word(j.kind), "qual": j.qual, "file": j.file, "line": j.line, "new": j.new})).collect::<Vec<_>>(),
                "places": site.places.iter().map(|p| json!({"qual": p.qual, "file": p.file, "line": p.line, "uses": p.mentions})).collect::<Vec<_>>(),
                "notes": site.notes,
            }));
        }
    }
    let n_places = |r: &serde_json::Value| r.get("places").and_then(serde_json::Value::as_array).map_or(0, Vec::len);
    rows.sort_by_key(|r| std::cmp::Reverse(n_places(r)));
    if let Some(out) = opt(args, "--out") {
        write(Path::new(out), &serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?)?;
    }
    let mut md = format!(
        "# 2-S1: Go commits where a package gained or changed a shared item and two or more existing functions use it\n\n\
         {seen} commits touching `.go` files read; {} candidates (commit × package), most places first.\n\n\
         | commit | subject | package | joins | places | notes |\n|---|---|---|---|---|---|\n",
        rows.len()
    );
    for r in &rows {
        let s = |k: &str| r.get(k).and_then(serde_json::Value::as_str).unwrap_or_default().to_owned();
        let len = |k: &str| r.get(k).and_then(serde_json::Value::as_array).map_or(0, Vec::len);
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            s("commit").get(..9).unwrap_or_default(),
            s("subject").replace('|', "/"),
            s("package"),
            len("joins"),
            len("places"),
            len("notes")
        ));
    }
    if !errors.is_empty() {
        md.push_str(&format!("\n{} package diffs could not be read:\n\n", errors.len()));
        for e in &errors {
            md.push_str(&format!("- {}\n", e.replace('\n', " ")));
        }
    }
    Ok(md)
}

/// `kit2 goread <dir>...`: the reader's self-check on real files. Every item of every non-test `.go` file is cut, and
/// each cut must balance and re-read exactly at its file and lines; names defined twice in a package are listed.
pub fn read_main(args: &[String]) -> Res<String> {
    let go = Go::new()?;
    let mut out = String::from("| package | files | items | unbalanced | re-read differs | names twice |\n|---|---|---|---|---|---|\n");
    let mut problems = String::new();
    for dir in args {
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .map_err(|e| format!("{dir}: {e}"))?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.to_str().is_some_and(|s| s.ends_with(".go") && !s.ends_with("_test.go")))
            .collect();
        files.sort();
        let (mut n, mut unbalanced, mut differs) = (0usize, 0usize, 0usize);
        let mut names: BTreeMap<String, usize> = BTreeMap::new();
        for f in &files {
            let src = crate::util::read(f)?;
            for it in go.items(&src) {
                n = n.saturating_add(1);
                if it.owner.is_none() {
                    let e = names.entry(it.name.clone()).or_insert(0);
                    *e = e.saturating_add(1);
                }
                if !it.balanced {
                    unbalanced = unbalanced.saturating_add(1);
                    problems.push_str(&format!("- unbalanced: {}:{} `{}`\n", f.display(), it.line, qual(&it)));
                    continue;
                }
                let sig = it.signature(&src);
                let reread = src
                    .lines()
                    .skip(it.line.saturating_sub(1))
                    .take(it.signature_last_line().saturating_add(1).saturating_sub(it.line))
                    .collect::<Vec<_>>()
                    .join("\n");
                if sig.is_empty() || !reread.starts_with(sig) {
                    differs = differs.saturating_add(1);
                    problems.push_str(&format!("- re-read differs: {}:{} `{}`\n", f.display(), it.line, qual(&it)));
                }
            }
        }
        let twice: Vec<String> = names.into_iter().filter(|(_, k)| *k > 1).map(|(n, _)| n).collect();
        for t in &twice {
            problems.push_str(&format!("- defined more than once in {dir}: `{t}`\n"));
        }
        out.push_str(&format!("| {dir} | {} | {n} | {unbalanced} | {differs} | {} |\n", files.len(), twice.len()));
    }
    if !problems.is_empty() {
        out.push('\n');
        out.push_str(&problems);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "package internal\n\
\n\
import \"fmt\"\n\
\n\
// Brain reads `func Fake() {` in a comment.\n\
type Brain struct {\n\
\tname string // a { brace in a comment\n\
}\n\
\n\
type (\n\
\tAlias = Brain\n\
\tPair[T any] struct{ a, b T }\n\
)\n\
\n\
const (\n\
\tLow = iota\n\
\tHigh\n\
)\n\
\n\
var a, b = 1, f(\n\
\t2,\n\
)\n\
\n\
const raw = `x\n\
func Fake() {\n\
}`\n\
\n\
func (b *Brain[T]) Plan(x int) (interface{}, error) {\n\
\treturn fmt.Sprint(\"}\"), nil\n\
}\n\
\n\
func Any() interface{} {\n\
\treturn b.Plan(1)\n\
}\n";

    #[test]
    fn declarations_are_cut_with_owners_groups_and_go_line_ends() -> Result<(), String> {
        let go = Go::new()?;
        let items = go.items(SRC);
        let got: Vec<(String, &str, bool)> = items.iter().map(|i| (qual(i), word(i.kind), i.balanced)).collect();
        let want: Vec<(String, &str, bool)> = vec![
            ("Brain".into(), "type", true),
            ("Alias".into(), "type", true),
            ("Pair".into(), "type", true),
            ("Low".into(), "const", true),
            ("High".into(), "const", false),
            ("a".into(), "var", true),
            ("b".into(), "var", true),
            ("raw".into(), "const", true),
            ("Brain.Plan".into(), "func", true),
            ("Any".into(), "func", true),
        ];
        assert_eq!(got, want);
        let plan = items.iter().find(|i| i.name == "Plan").ok_or("no Plan")?;
        assert_eq!(plan.signature(SRC), "func (b *Brain[T]) Plan(x int) (interface{}, error) {");
        assert_eq!(plan.body_of(SRC), "{\n\treturn fmt.Sprint(\"}\"), nil\n}");
        let any = items.iter().find(|i| i.name == "Any").ok_or("no Any")?;
        assert_eq!(any.signature(SRC), "func Any() interface{} {");
        let var_a = items.iter().find(|i| i.name == "a").ok_or("no a")?;
        assert_eq!(var_a.text(SRC), "var a, b = 1, f(\n\t2,\n)");
        let pair = items.iter().find(|i| i.name == "Pair").ok_or("no Pair")?;
        assert_eq!(pair.text(SRC), "\tPair[T any] struct{ a, b T }");
        Ok(())
    }

    #[test]
    fn uses_tell_methods_fields_and_calls_apart() -> Result<(), String> {
        let go = Go::new()?;
        let u = go.uses("x := b.Plan(1) + b.name + Any() + Low // High()\n s := \"Pair(\"");
        let pick = |n: &str| u.iter().find(|x| x.name == n).map(|x| x.how.clone());
        assert_eq!(pick("Plan"), Some(How::Method));
        assert_eq!(pick("name"), Some(How::Field));
        assert_eq!(pick("Any"), Some(How::Call));
        assert_eq!(pick("Low"), Some(How::Plain));
        assert_eq!(pick("High"), None);
        assert_eq!(pick("Pair"), None);
        Ok(())
    }

    #[test]
    fn package_files_leave_out_tests_and_subfolders() {
        assert!(in_package("svc/internal/brain.go", "svc/internal"));
        assert!(!in_package("svc/internal/brain_test.go", "svc/internal"));
        assert!(!in_package("svc/internal/sub/x.go", "svc/internal"));
        assert!(in_package("main.go", "."));
        assert_eq!(package_of("main.go"), ".");
    }
}
