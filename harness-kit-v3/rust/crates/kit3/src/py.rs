//! Test step 4's Python reader (the design's "one in a dynamic language", section 10; 4-OD2: pallets/click). Built
//! like `go.rs`, with no interpreter needed: it blanks comments and string literals (keeping line breaks), finds
//! statements at the start of lines by indentation, and cuts top-level `def`, `class` and assignments, and the methods
//! of top-level classes, each with its decorators. A cut whose brackets do not balance is marked unbalanced, which
//! implementation detail 3 treats as ambiguous. Section 11 says it plainly: "escapes its body or not" is told roughly
//! on dynamic code.

use crate::rs::{Item, Kind, line_of, line_starts, squash};
use kit_core::regex::Regex;
use crate::util::Res;
use std::collections::BTreeMap;
use std::path::Path;

/// The Python word for a kind this reader makes.
#[must_use]
pub const fn word(k: Kind) -> &'static str {
    match k {
        Kind::Fn => "def",
        Kind::Static => "var",
        _ => "class",
    }
}

/// `Class.name` or `name`.
#[must_use]
pub fn qual(i: &Item) -> String {
    match &i.owner {
        Some(o) => format!("{o}.{}", i.name),
        None => i.name.clone(),
    }
}

/// A test file by pytest's naming (`test_*.py`, `*_test.py`, or anything under a `tests` folder).
#[must_use]
pub fn is_test(file: &str) -> bool {
    let base = file.rsplit('/').next().unwrap_or(file);
    base.ends_with(".py") && (base.starts_with("test_") || base.ends_with("_test.py") || file.split('/').any(|p| p == "tests" || p == "test") || base == "conftest.py")
}

/// The byte at `i`, or 0.
fn at(b: &[u8], i: usize) -> u8 {
    b.get(i).copied().unwrap_or(0)
}

/// `src` with comments and string literals blanked to spaces (line breaks kept), so structure can be read by bytes.
#[must_use]
pub fn mask(src: &str) -> Vec<u8> {
    let b = src.as_bytes();
    let mut m = b.to_vec();
    let mut i = 0usize;
    let blank = |m: &mut Vec<u8>, a: usize, z: usize| {
        for k in a..z {
            if let Some(x) = m.get_mut(k)
                && *x != b'\n'
            {
                *x = b' ';
            }
        }
    };
    while i < b.len() {
        let c = at(b, i);
        if c == b'#' {
            let mut j = i;
            while j < b.len() && at(b, j) != b'\n' {
                j = j.saturating_add(1);
            }
            blank(&mut m, i, j);
            i = j;
            continue;
        }
        if c == b'\'' || c == b'"' {
            // A prefix (r, b, f, u and pairs) sits just before the quote; it is left as it is (letters, not structure).
            let mut k = i;
            let mut raw = false;
            while k > 0 && at(b, k.saturating_sub(1)).is_ascii_alphabetic() {
                k = k.saturating_sub(1);
                if matches!(at(b, k), b'r' | b'R') {
                    raw = true;
                }
            }
            let triple = at(b, i.saturating_add(1)) == c && at(b, i.saturating_add(2)) == c;
            let open = if triple { 3 } else { 1 };
            let mut j = i.saturating_add(open);
            loop {
                if j >= b.len() {
                    break;
                }
                let x = at(b, j);
                if x == b'\\' && !raw {
                    j = j.saturating_add(2);
                    continue;
                }
                if x == b'\\' && raw {
                    j = j.saturating_add(2);
                    continue;
                }
                if !triple && x == b'\n' {
                    break;
                }
                if x == c && (!triple || (at(b, j.saturating_add(1)) == c && at(b, j.saturating_add(2)) == c)) {
                    j = j.saturating_add(open);
                    break;
                }
                j = j.saturating_add(1);
            }
            let z = j.min(b.len());
            blank(&mut m, i, z);
            i = z;
            continue;
        }
        i = i.saturating_add(1);
    }
    m
}

/// One physical line of the masked text: its start and end offsets, its indent, whether it is blank, and the bracket
/// depth at its start (a line that starts inside brackets continues a statement).
#[derive(Debug, Clone, Copy)]
struct Line {
    a: usize,
    z: usize,
    indent: usize,
    blank: bool,
    cont: bool,
}

fn lines(m: &[u8]) -> Vec<Line> {
    let mut out = Vec::new();
    let mut depth = 0i64;
    let mut a = 0usize;
    let mut backslash = false;
    while a <= m.len() {
        let mut z = a;
        while z < m.len() && at(m, z) != b'\n' {
            z = z.saturating_add(1);
        }
        let text = m.get(a..z).unwrap_or_default();
        let indent = text.iter().take_while(|x| **x == b' ' || **x == b'\t').count();
        let blank = text.iter().all(u8::is_ascii_whitespace);
        out.push(Line { a, z, indent, blank, cont: depth > 0 || backslash });
        for x in text {
            match x {
                b'(' | b'[' | b'{' => depth = depth.saturating_add(1),
                b')' | b']' | b'}' => depth = depth.saturating_sub(1).max(0),
                _ => {}
            }
        }
        backslash = text.iter().rev().find(|x| !x.is_ascii_whitespace()) == Some(&b'\\');
        if z >= m.len() {
            break;
        }
        a = z.saturating_add(1);
    }
    out
}

/// The reader's patterns, made once.
#[derive(Debug)]
pub struct Py {
    head: Regex,
    assign: Regex,
    ident: Regex,
}

impl Py {
    /// Builds the patterns.
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            head: Regex::new(r"^(async[ \t]+def|def|class)[ \t]+([A-Za-z_][A-Za-z0-9_]*)").map_err(|e| e.to_string())?,
            assign: Regex::new(r"^([A-Za-z_][A-Za-z0-9_]*)[ \t]*(?::[^=]*)?=[^=]").map_err(|e| e.to_string())?,
            ident: Regex::new(r"[A-Za-z_][A-Za-z0-9_]*").map_err(|e| e.to_string())?,
        })
    }

    /// The items of `src` in order: top-level functions, classes and assignments, and the methods of top-level
    /// classes (owner = the class). Decorators belong to the item they decorate.
    #[must_use]
    pub fn items(&self, src: &str) -> Vec<Item> {
        let m = mask(src);
        let ls = lines(&m);
        let starts = line_starts(src);
        let mut out = Vec::new();
        self.level(src, &m, &ls, &starts, 0, ls.len(), 0, None, &mut out);
        out
    }

    /// Items at one indent between lines `from` and `to` (exclusive); `owner` for a class body.
    #[allow(clippy::too_many_arguments)]
    fn level(&self, src: &str, m: &[u8], ls: &[Line], starts: &[usize], from: usize, to: usize, indent: usize, owner: Option<&str>, out: &mut Vec<Item>) {
        let stmt = |k: usize| ls.get(k).is_some_and(|l| !l.blank && !l.cont && l.indent == indent);
        let mut k = from;
        while k < to {
            if !stmt(k) {
                k = k.saturating_add(1);
                continue;
            }
            // Decorators, then the statement they decorate.
            let first = k;
            let mut s = k;
            while s < to && stmt(s) && at(m, ls.get(s).map_or(0, |l| l.a.saturating_add(indent))) == b'@' {
                s = s.saturating_add(1);
                while s < to && ls.get(s).is_some_and(|l| l.blank || l.cont) {
                    s = s.saturating_add(1);
                }
            }
            let Some(sl) = ls.get(s) else { break };
            // The statement's end: the line before the next statement at this indent or less.
            let mut e = s.saturating_add(1);
            while e < to && ls.get(e).is_none_or(|l| l.blank || l.cont || l.indent > indent) {
                e = e.saturating_add(1);
            }
            let mut last = e.saturating_sub(1);
            while last > s && ls.get(last).is_some_and(|l| l.blank) {
                last = last.saturating_sub(1);
            }
            let text_at = |l: &Line| String::from_utf8_lossy(m.get(l.a.saturating_add(indent)..l.z).unwrap_or_default()).into_owned();
            let line_text = text_at(sl);
            let a = ls.get(first).map_or(0, |l| l.a);
            let z = ls.get(last).map_or(a, |l| l.z);
            if let Some(c) = self.head.captures(&line_text) {
                let kw = c.get(1).map_or("", |x| x.as_str());
                let name = c.get(2).map_or("", |x| x.as_str()).to_owned();
                let kind = if kw.ends_with("def") { Kind::Fn } else { Kind::Type };
                let head_end = header_end(m, sl.a.saturating_add(indent)).unwrap_or(sl.z);
                let body = m.get(a..z).unwrap_or_default();
                let balanced = balance(body);
                out.push(Item {
                    kind,
                    name: name.clone(),
                    owner: owner.map(str::to_owned),
                    module: String::new(),
                    start: a,
                    head_end,
                    end: z,
                    line: line_of(starts, a),
                    head_last_line: line_of(starts, head_end.saturating_sub(1)),
                    last_line: line_of(starts, z.saturating_sub(1).max(a)),
                    balanced,
                    body: true,
                });
                if kind == Kind::Type && owner.is_none() {
                    let inner = ls.get(s.saturating_add(1)..e).unwrap_or_default().iter().find(|l| !l.blank && !l.cont).map(|l| l.indent);
                    if let Some(ind) = inner.filter(|i| *i > indent) {
                        self.level(src, m, ls, starts, s.saturating_add(1), e, ind, Some(&name), out);
                    }
                }
            } else if owner.is_none()
                && first == s
                && let Some(c) = self.assign.captures(&line_text)
            {
                let name = c.get(1).map_or("", |x| x.as_str()).to_owned();
                out.push(Item {
                    kind: Kind::Static,
                    name,
                    owner: None,
                    module: String::new(),
                    start: a,
                    head_end: z,
                    end: z,
                    line: line_of(starts, a),
                    head_last_line: line_of(starts, z.saturating_sub(1).max(a)),
                    last_line: line_of(starts, z.saturating_sub(1).max(a)),
                    balanced: balance(m.get(a..z).unwrap_or_default()),
                    body: false,
                });
            }
            k = e;
        }
        let _ = src;
    }

    /// Each item's header (`def`/`class` line to its `:`, squashed; an assignment's whole text), keyed by
    /// `word qual`; several when a name is defined more than once.
    #[must_use]
    pub fn headers(&self, src: &str) -> BTreeMap<String, Vec<String>> {
        let mut h: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for i in self.items(src) {
            let text = src.get(i.start..i.head_end).unwrap_or_default();
            h.entry(format!("{} {}", word(i.kind), qual(&i))).or_default().push(squash(text));
        }
        h
    }

    /// Whether `code` (masked) uses the name `name` as a whole word.
    #[must_use]
    pub fn uses(&self, code: &str, name: &str) -> bool {
        let m = mask(code);
        let text = String::from_utf8_lossy(&m);
        self.ident.find_iter(&text).any(|x| x.as_str() == name)
    }
}

/// Just past the `:` that ends a `def` or `class` header starting at `a` (brackets balanced), in the masked text.
fn header_end(m: &[u8], a: usize) -> Option<usize> {
    let mut depth = 0i64;
    let mut i = a;
    while i < m.len() {
        match at(m, i) {
            b'(' | b'[' | b'{' => depth = depth.saturating_add(1),
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b':' if depth == 0 => return Some(i.saturating_add(1)),
            _ => {}
        }
        i = i.saturating_add(1);
    }
    None
}

/// Brackets balance in a masked cut.
fn balance(m: &[u8]) -> bool {
    let mut st: Vec<u8> = Vec::new();
    for x in m {
        match x {
            b'(' | b'[' | b'{' => st.push(*x),
            b')' | b']' | b'}' => {
                let want = match x {
                    b')' => b'(',
                    b']' => b'[',
                    _ => b'{',
                };
                if st.pop() != Some(want) {
                    return false;
                }
            }
            _ => {}
        }
    }
    st.is_empty()
}

/// The test functions of a test file: `qual` → text (pytest's `test*` functions and the `test*` methods of `Test*`
/// classes).
#[must_use]
pub fn test_functions(py: &Py, src: &str) -> BTreeMap<String, String> {
    py.items(src)
        .into_iter()
        .filter(|i| i.kind == Kind::Fn && i.name.starts_with("test") && i.owner.as_deref().is_none_or(|o| o.starts_with("Test")))
        .map(|i| (qual(&i), i.text(src).to_owned()))
        .collect()
}

/// Every `.py` file under `root` (hidden folders and `__pycache__` left out), from the root.
fn py_files(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![String::new()];
    while let Some(rel) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(root.join(&rel)) else { continue };
        for e in rd.filter_map(Result::ok) {
            let n = e.file_name().to_string_lossy().into_owned();
            let r = if rel.is_empty() { n.clone() } else { format!("{rel}/{n}") };
            if e.path().is_dir() {
                if !n.starts_with('.') && n != "__pycache__" {
                    stack.push(r);
                }
            } else if n.ends_with(".py") {
                out.push(r);
            }
        }
    }
    out.sort();
    out
}

/// The reader's check on a real tree (4-S2: "every cut re-reads at its file:line"): each item's cut equals its file's
/// lines from its first to its last line; unbalanced cuts are counted (ambiguous, detail 3); and for each top-level
/// function, the other files that use its name (users of a name, over-reporting on purpose, section 4.1).
pub fn selfcheck(py: &Py, root: &Path) -> Res<String> {
    let files = py_files(root);
    let texts: Vec<(String, String)> = files.iter().filter_map(|f| std::fs::read_to_string(root.join(f)).ok().map(|t| (f.clone(), t))).collect();
    let (mut items, mut unbalanced, mut headers) = (0usize, Vec::new(), 0usize);
    let mut differ = Vec::new();
    let mut kinds: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut fns: Vec<(String, String)> = Vec::new();
    for (f, src) in &texts {
        let all: Vec<&str> = src.split('\n').collect();
        for i in py.items(src) {
            items = items.saturating_add(1);
            let n = kinds.entry(word(i.kind)).or_default();
            *n = n.saturating_add(1);
            let want = all.get(i.line.saturating_sub(1)..i.last_line.min(all.len())).map(|l| l.join("\n")).unwrap_or_default();
            if i.text(src) != want {
                differ.push(format!("{f}:{} {}", i.line, qual(&i)));
            }
            if !i.balanced {
                unbalanced.push(format!("{f}:{} {}", i.line, qual(&i)));
            }
            if i.kind == Kind::Fn && i.owner.is_none() {
                fns.push((f.clone(), i.name));
            }
        }
        headers = headers.saturating_add(py.headers(src).values().map(Vec::len).sum::<usize>());
    }
    fns.sort();
    fns.dedup();
    let mut users: Vec<(usize, String)> = fns
        .iter()
        .filter(|(_, n)| !n.starts_with("test"))
        .map(|(f, n)| (texts.iter().filter(|(g, t)| g != f && py.uses(t, n)).count(), format!("{f}: {n}")))
        .collect();
    users.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let top: Vec<String> = users.iter().take(10).map(|(c, n)| format!("{n} ({c} files)")).collect();
    Ok(format!(
        "{} files, {items} items ({kinds:?}), {headers} headers; re-read differences {}: {:?}; unbalanced {}: {:?}; top-level functions used in other files, most first: {}",
        texts.len(),
        differ.len(),
        differ.iter().take(10).collect::<Vec<_>>(),
        unbalanced.len(),
        unbalanced.iter().take(10).collect::<Vec<_>>(),
        top.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "import os\n\nX: int = 3\n\n\n@decorate(\n    a=1,\n)\ndef f(a,\n      b):\n    \"\"\"Doc.\n\ndef not_an_item():\n\"\"\"\n    s = 'a # b'  # comment (\n    return (a +\n            b)\n\n\nclass C(Base):\n    y = 1\n\n    @property\n    def m(self) -> str:\n        return \"x\"\n\n    async def n(self):\n        pass\n\n\ndef test_g():\n    assert f(1, 2) == 3\n";

    #[test]
    fn items_are_cut_with_decorators_methods_and_strings_left_out() -> Result<(), String> {
        let py = Py::new()?;
        let it = py.items(SRC);
        let names: Vec<String> = it.iter().map(|i| format!("{} {}", word(i.kind), qual(i))).collect();
        assert_eq!(names, vec!["var X", "def f", "class C", "def C.m", "def C.n", "def test_g"]);
        let f = it.iter().find(|i| i.name == "f").ok_or("no f")?;
        assert!(f.text(SRC).starts_with("@decorate(") && f.text(SRC).ends_with("b)"));
        assert!(f.balanced);
        assert_eq!(f.line, 6);
        let h = py.headers(SRC);
        assert_eq!(h.get("def f").and_then(|v| v.first()).map(String::as_str), Some("@decorate( a=1, ) def f(a, b):"));
        let m = it.iter().find(|i| i.name == "m").ok_or("no m")?;
        assert!(m.text(SRC).starts_with("    @property"));
        assert!(py.uses(SRC, "Base") && !py.uses(SRC, "not_an_item") && !py.uses(SRC, "comment"));
        assert_eq!(test_functions(&py, SRC).keys().cloned().collect::<Vec<_>>(), vec!["test_g"]);
        assert!(is_test("tests/test_types.py") && !is_test("src/click/types.py"));
        Ok(())
    }
}
