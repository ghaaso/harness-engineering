//! Refusal 2, the form: `checkHypothesis(text, root)` and `learningIndex` of the JavaScript hook, faults worded as it
//! words them.

use super::text::{chars, is_word, lit_cs, word_end, word_start};
use crate::shared::js;
use std::collections::HashSet;
use std::path::Path;

/// The labels of a decision block, in their order.
pub const LABELS: [&str; 7] = [
    "Depends on",
    "Alternatives",
    "Ruled out",
    "Choice",
    "Why",
    "Rests on",
    "Refuted if",
];
/// The learning file of each kind of reference: `N` neural, `D` data.
pub const LEARNING_N: &str = "docs/program/learning/MECHANISMS-NEURAL.md";
/// See [`LEARNING_N`].
pub const LEARNING_D: &str = "docs/program/learning/MECHANISMS-DATA.md";
const SECTION_BEFORE: &str = "graph of decisions";
const SECTION_AFTER: &str = "Consistency across the decisions";

/// The learning file of kind `N` or `D`.
#[must_use]
pub fn learning(kind: char) -> &'static str {
    if kind == 'N' { LEARNING_N } else { LEARNING_D }
}

/// `text.split(/\r?\n/)`.
#[must_use]
pub fn split_lines(text: &str) -> Vec<&str> {
    let pieces: Vec<&str> = text.split('\n').collect();
    let last = pieces.len().saturating_sub(1);
    pieces
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            if i < last {
                p.strip_suffix('\r').unwrap_or(p)
            } else {
                p
            }
        })
        .collect()
}

/// A file read as `readFileSync(p, 'utf8')` inside a `try`: `None` when it cannot be read.
#[must_use]
pub fn read(p: &Path) -> Option<String> {
    std::fs::read(p)
        .ok()
        .map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// The entries (`**9.5 `) and sections (`## 9.`) of one learning file.
struct Index {
    entries: HashSet<String>,
    sections: HashSet<String>,
}

/// The digits at the start of `s` and what follows them.
fn digits(s: &str) -> (&str, &str) {
    let n = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    (
        s.get(..n).unwrap_or_default(),
        s.get(n..).unwrap_or_default(),
    )
}

/// `learningIndex(root, kind)`: `^\*\*(\d+\.\d+)[\s.*]` gives an entry, `^## (\d+)\.` a section; `None` when the
/// file cannot be read.
fn index(root: &Path, kind: char) -> Option<Index> {
    let text = read(&root.join(learning(kind)))?;
    let mut idx = Index {
        entries: HashSet::new(),
        sections: HashSet::new(),
    };
    for l in split_lines(&text) {
        if let Some(rest) = l.strip_prefix("**") {
            let (a, r) = digits(rest);
            if let Some(r) = r.strip_prefix('.').filter(|_| !a.is_empty()) {
                let (b, r) = digits(r);
                if !b.is_empty() && r.starts_with(|c: char| js::is_space(c) || c == '.' || c == '*')
                {
                    idx.entries.insert(format!("{a}.{b}"));
                }
            }
        }
        if let Some(rest) = l.strip_prefix("## ") {
            let (a, r) = digits(rest);
            if !a.is_empty() && r.starts_with('.') {
                idx.sections.insert(a.to_owned());
            }
        }
    }
    Some(idx)
}

/// A decision block: `### D1.` or `### M1.` and its lines.
struct Block<'a> {
    name: String,
    line: usize,
    body: Vec<&'a str>,
}

/// `BLOCK_RE` (`^### ([DM])(\d+)\.`): the block's name.
fn block_name(l: &str) -> Option<String> {
    let rest = l.strip_prefix("### ")?;
    let mut cs = rest.chars();
    let k = cs.next().filter(|c| matches!(c, 'D' | 'M'))?;
    let (d, r) = digits(cs.as_str());
    (!d.is_empty() && r.starts_with('.')).then(|| format!("{k}{d}"))
}

/// `/^#{1,3} /`.
fn is_heading(l: &str) -> bool {
    let n = l.chars().take_while(|&c| c == '#').count();
    (1..=3).contains(&n) && l.get(n..).is_some_and(|r| r.starts_with(' '))
}

/// `**<label>.**` at the start of a line.
fn label_prefix(lab: &str) -> String {
    format!("**{lab}.**")
}

/// One of the reference kinds **Rests on.** allows: `\b[ND] \d+(?:\.\d+)?\b`, `\brecord:\s*\S`,
/// `\bassumption\b` (any case), `\bcount first:\s*\S` (any case).
fn allowed_reference(body: &str) -> bool {
    let s = chars(body);
    let nonspace_after = |k: usize| {
        s.get(k..)
            .and_then(|r| r.iter().find(|c| !js::is_space(**c)))
            .is_some()
    };
    (0..s.len()).any(|i| {
        if !word_start(&s, i) {
            return false;
        }
        let nd = s.get(i).is_some_and(|c| matches!(c, 'N' | 'D'))
            && s.get(i.saturating_add(1)) == Some(&' ')
            && {
                let d0 = i.saturating_add(2);
                let mut e = d0;
                while s.get(e).is_some_and(char::is_ascii_digit) {
                    e = e.saturating_add(1);
                }
                e > d0 && word_end(&s, e)
            };
        nd || (lit_cs(&s, i, "record:") && nonspace_after(i.saturating_add(7)))
            || (super::text::lit_ci(&s, i, "assumption") && word_end(&s, i.saturating_add(10)))
            || (super::text::lit_ci(&s, i, "count first:") && nonspace_after(i.saturating_add(12)))
    })
}

/// `(?<![A-Za-z0-9_])([ND]) (\d+)(?:\.(\d+))?(?![\d])`, every match of the line in order: the kind, the section and
/// the entry digits.
fn references(l: &str) -> Vec<(char, String, Option<String>)> {
    let s = chars(l);
    let run = |from: usize| {
        let mut e = from;
        while s.get(e).is_some_and(char::is_ascii_digit) {
            e = e.saturating_add(1);
        }
        (
            e,
            s.get(from..e)
                .map(|d| d.iter().collect::<String>())
                .unwrap_or_default(),
        )
    };
    let mut out = Vec::new();
    let mut i = 0usize;
    while let Some(&c) = s.get(i) {
        let free = i
            .checked_sub(1)
            .and_then(|p| s.get(p))
            .is_none_or(|p| !is_word(*p));
        if free && matches!(c, 'N' | 'D') && s.get(i.saturating_add(1)) == Some(&' ') {
            let (e, a) = run(i.saturating_add(2));
            if !a.is_empty() {
                let (end, b) = if s.get(e) == Some(&'.') {
                    let (f, b) = run(e.saturating_add(1));
                    if b.is_empty() {
                        (e, None)
                    } else {
                        (f, Some(b))
                    }
                } else {
                    (e, None)
                };
                out.push((c, a, b));
                i = end;
                continue;
            }
        }
        i = i.saturating_add(1);
    }
    out
}

/// `/\brecord:\s*`?([^\s;`'"]+)/g`: the captured paths of the line, in order.
fn records(l: &str) -> Vec<String> {
    let s = chars(l);
    let free = |c: char| !(js::is_space(c) || matches!(c, ';' | '`' | '\'' | '"'));
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < s.len() {
        if word_start(&s, i) && lit_cs(&s, i, "record:") {
            let mut q = i.saturating_add(7);
            while s.get(q).is_some_and(|c| js::is_space(*c)) {
                q = q.saturating_add(1);
            }
            if s.get(q) == Some(&'`') {
                q = q.saturating_add(1);
            }
            let mut e = q;
            while s.get(e).is_some_and(|c| free(*c)) {
                e = e.saturating_add(1);
            }
            if e > q {
                out.push(s.get(q..e).map(|p| p.iter().collect()).unwrap_or_default());
                i = e;
                continue;
            }
        }
        i = i.saturating_add(1);
    }
    out
}

/// Node's `path.isAbsolute` on Windows, or a drive letter and a colon (`/^[A-Za-z]:/`).
#[must_use]
pub fn js_absolute(p: &str) -> bool {
    let mut cs = p.chars();
    match cs.next() {
        Some('/' | '\\') => true,
        Some(c) if c.is_ascii_alphabetic() => cs.next() == Some(':'),
        _ => false,
    }
}

/// `checkHypothesis(text, root)`: the faults of the form, in the JavaScript's order and words (empty when it holds).
#[must_use]
pub fn check(text: &str, root: &Path) -> Vec<String> {
    let mut faults = Vec::new();
    let lines = split_lines(text);
    let mut blocks: Vec<Block<'_>> = Vec::new();
    let mut open = false;
    for (i, l) in lines.iter().enumerate() {
        if let Some(name) = block_name(l) {
            blocks.push(Block {
                name,
                line: i.saturating_add(1),
                body: Vec::new(),
            });
            open = true;
        } else if is_heading(l) {
            open = false;
        } else if let Some(b) = blocks.last_mut().filter(|_| open) {
            b.body.push(l);
        }
    }
    let (Some(first), Some(last)) = (blocks.first(), blocks.last()) else {
        return vec![
            "no decision block: each decision needs a heading \"### D1. Title\" (data) or \"### M1. Title\" (model)."
                .to_owned(),
        ];
    };
    let h2: Vec<(usize, String)> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.starts_with("## "))
        .map(|(i, l)| (i.saturating_add(1), l.to_lowercase()))
        .collect();
    if !h2
        .iter()
        .any(|(n, l)| *n < first.line && l.contains(SECTION_BEFORE))
    {
        faults.push(format!(
            "no \"## \" heading containing \"{SECTION_BEFORE}\" before the first decision block."
        ));
    }
    let after = SECTION_AFTER.to_lowercase();
    if !h2.iter().any(|(n, l)| *n > last.line && l.contains(&after)) {
        faults.push(format!(
            "no \"## \" heading containing \"{SECTION_AFTER}\" after the last decision block."
        ));
    }
    for b in &blocks {
        let pos: Vec<Option<usize>> = LABELS
            .iter()
            .map(|lab| {
                let p = label_prefix(lab);
                b.body.iter().position(|l| l.starts_with(&p))
            })
            .collect();
        let missing: Vec<String> = LABELS
            .iter()
            .zip(&pos)
            .filter(|(_, p)| p.is_none())
            .map(|(lab, _)| format!("**{lab}.**"))
            .collect();
        if !missing.is_empty() {
            faults.push(format!(
                "{} (line {}): missing {} at the start of a line.",
                b.name,
                b.line,
                missing.join(", ")
            ));
        }
        let present: Vec<(&str, usize)> = LABELS
            .iter()
            .zip(&pos)
            .filter_map(|(lab, p)| p.map(|at| (*lab, at)))
            .collect();
        if present.windows(2).any(|w| matches!(w, [a, b] if b.1 < a.1)) {
            faults.push(format!(
                "{} (line {}): labels out of order; the order is {}.",
                b.name,
                b.line,
                LABELS.join(", ")
            ));
        }
        let mut starts: Vec<usize> = present.iter().map(|x| x.1).collect();
        starts.sort_unstable();
        for &(lab, at) in &present {
            let end = starts
                .iter()
                .copied()
                .find(|&s| s > at)
                .unwrap_or(b.body.len());
            let head = b
                .body
                .get(at)
                .and_then(|l| l.strip_prefix(&label_prefix(lab)))
                .unwrap_or_default();
            let mut parts = vec![head];
            parts.extend(b.body.get(at.saturating_add(1)..end).unwrap_or_default());
            let joined = parts.join("\n");
            let body = js::trim(&joined);
            if body.is_empty() {
                faults.push(format!(
                    "{} (line {}): **{lab}.** has no text.",
                    b.name, b.line
                ));
            }
            if lab == "Rests on" && !body.is_empty() && !allowed_reference(body) {
                faults.push(format!(
                    "{} (line {}): **Rests on.** names no reference of an allowed kind (N x.y, D x.y, record: <path>, assumption, count first: <what>).",
                    b.name, b.line
                ));
            }
        }
    }
    let mut seen: HashSet<String> = HashSet::new();
    let (mut neural, mut data): (Option<Option<Index>>, Option<Option<Index>>) = (None, None);
    for (i, l) in lines.iter().enumerate() {
        let n = i.saturating_add(1);
        for (k, a, b) in references(l) {
            let r = match &b {
                Some(b) => format!("{k} {a}.{b}"),
                None => format!("{k} {a}"),
            };
            if !seen.insert(r.clone()) {
                continue;
            }
            let slot = if k == 'N' { &mut neural } else { &mut data };
            let idx = slot.get_or_insert_with(|| index(root, k));
            let file = learning(k).rsplit('/').next().unwrap_or_default();
            let Some(idx) = idx else {
                faults.push(format!(
                    "line {n}: {r} cannot be checked: {} is missing.",
                    learning(k)
                ));
                continue;
            };
            let found = match &b {
                Some(b) => idx.entries.contains(&format!("{a}.{b}")),
                None => idx.sections.contains(&a),
            };
            if !found {
                let why = match &b {
                    Some(b) => format!("no line starting \"**{a}.{b} \""),
                    None => format!("no section \"## {a}.\""),
                };
                faults.push(format!("line {n}: {r} is not in {file} ({why})."));
            }
        }
        for m in records(l) {
            let p = m.trim_end_matches(['.', ',', ')', ']']);
            if !seen.insert(format!("record:{p}")) {
                continue;
            }
            let abs = if js_absolute(p) {
                Path::new(p).to_path_buf()
            } else {
                root.join(p)
            };
            if !abs.exists() {
                faults.push(format!(
                    "line {n}: record: {p} does not exist in the repository."
                ));
            }
        }
    }
    faults
}
