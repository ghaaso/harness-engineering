//! The map and the licences (D114; sentence 1 of section 4): before a job, programs hold "a licence for every place
//! in it: its exact text, the signatures around it, the tests that reach it. No model reads anything for this."
//!
//! A place is a Go item (function, method, type, constant, variable) as kit2's reader cuts it. Its licence holds its
//! exact text, the headers of the items it uses and of the items that use it, the test functions that reach it, and a
//! key made from that content. Names resolve by package: a bare name to the item's own package, any name to the
//! packages its file imports (matched by the import path's last two segments). That over-reports, as the map is meant
//! to (section 12, "Kept": "built to over-report").
//!
//! Candidates for a job (D114): "the map's answer to the request's words, grown along who-uses-what edges and along the
//! repository's history of joint change, over-reporting".

use crate::lang4::Code;
use crate::memory4;
use crate::plan3::request_words;
use crate::rs::Kind;
use crate::util::{fnv, read};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// One place's licence.
#[derive(Debug, Clone, Default)]
pub(crate) struct Lic {
    /// `file#word qual`.
    pub(crate) id: String,
    /// File from the root.
    pub(crate) file: String,
    /// Its package folder.
    pub(crate) area: String,
    /// `func`, `type`, … (the reader's word).
    pub(crate) word: String,
    /// `Owner.name` or `name`.
    pub(crate) qual: String,
    /// The bare name.
    pub(crate) name: String,
    /// First and last line (1-based).
    pub(crate) line: usize,
    pub(crate) last_line: usize,
    /// The exact text.
    pub(crate) text: String,
    /// Its header (a function's signature; another item's text).
    pub(crate) header: String,
    /// In a `_test.go` file.
    pub(crate) test: bool,
    /// Ids of the items it uses.
    pub(crate) uses: Vec<String>,
    /// Ids of the items that use it.
    pub(crate) used_by: Vec<String>,
    /// Ids of the test functions that reach it (directly, or through one item that uses it).
    pub(crate) tests: Vec<String>,
    /// A key made from all of the above (D114: "a key made from that content").
    pub(crate) key: String,
}

impl Lic {
    /// The record kept (D121).
    pub(crate) fn json(&self) -> Value {
        json!({"id": self.id, "key": self.key, "file": self.file, "line": self.line, "last_line": self.last_line,
               "uses": self.uses.len(), "used_by": self.used_by.len(), "tests": self.tests.len()})
    }
}

/// The map of one tree: every licence, and the definitions by name.
#[derive(Debug, Default)]
pub(crate) struct Map {
    /// The tree.
    pub(crate) root: PathBuf,
    /// Every licence by id.
    pub(crate) lics: BTreeMap<String, Lic>,
    /// Ids by bare name.
    pub(crate) by_name: BTreeMap<String, Vec<String>>,
    /// The package clause's name per area.
    pub(crate) pkg_name: BTreeMap<String, String>,
    /// Ids defined more than once in their file (left out).
    pub(crate) ambiguous: BTreeSet<String>,
}

/// A file's import paths.
fn imports(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    for l in src.lines() {
        let t = l.trim();
        if t.starts_with("import (") {
            inside = true;
            continue;
        }
        if inside && t.starts_with(')') {
            inside = false;
            continue;
        }
        let quoted = |s: &str| s.split('"').nth(1).map(str::to_owned);
        if inside {
            if let Some(p) = quoted(t) {
                out.push(p);
            }
        } else if let Some(rest) = t.strip_prefix("import ")
            && let Some(p) = quoted(rest)
        {
            out.push(p);
        }
        if t.starts_with("func ") || t.starts_with("type ") {
            break;
        }
    }
    out
}

/// The last two segments of a slash path.
fn tail2(p: &str) -> String {
    let v: Vec<&str> = p.trim_end_matches('/').rsplit('/').take(2).collect();
    v.into_iter().rev().collect::<Vec<_>>().join("/")
}

/// The package clause's name in a Go source.
fn package_clause(src: &str) -> Option<String> {
    src.lines().map(str::trim).find_map(|l| l.strip_prefix("package ")).map(|n| n.split_whitespace().next().unwrap_or_default().to_owned())
}

/// The id of an item.
pub(crate) fn id_of(file: &str, word: &str, qual: &str) -> String {
    format!("{file}#{word} {qual}")
}

/// Builds the map of `root` (Go).
pub(crate) fn build(code: &Code, root: &Path) -> Map {
    let mut m = Map { root: root.to_path_buf(), ..Map::default() };
    // pass 1: items, texts, headers; the uses (names) of each; the imports of each file
    let mut names_used: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut file_imports: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut tail_area: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for area in code.areas(root) {
        tail_area.entry(area.rsplit('/').next().unwrap_or_default().to_owned()).or_default().push(area.clone());
        for f in code.files(root, &area) {
            let src = read(&root.join(&f)).unwrap_or_default();
            if let Some(p) = package_clause(&src) {
                m.pkg_name.entry(area.clone()).or_insert(p);
            }
            file_imports.insert(f.clone(), imports(&src));
            for i in code.items(&src) {
                if !i.balanced || matches!(i.kind, Kind::Mod | Kind::Macro | Kind::Impl) {
                    continue;
                }
                let word = code.word(i.kind).to_owned();
                let qual = code.qual(&i);
                let id = id_of(&f, &word, &qual);
                if m.lics.contains_key(&id) || m.ambiguous.contains(&id) {
                    // A name defined twice in one file (Go's `init`): ambiguous, never a place (kit2's detail 3).
                    m.lics.remove(&id);
                    m.ambiguous.insert(id);
                    continue;
                }
                let text = i.text(&src).to_owned();
                let used: BTreeSet<String> = code.go.uses(&text).into_iter().map(|u| u.name).filter(|n| *n != i.name).collect();
                names_used.insert(id.clone(), used);
                m.by_name.entry(i.name.clone()).or_default().push(id.clone());
                m.lics.insert(
                    id.clone(),
                    Lic {
                        id,
                        file: f.clone(),
                        area: area.clone(),
                        word,
                        qual,
                        name: i.name.clone(),
                        line: i.line,
                        last_line: i.last_line,
                        header: code.header(&src, &i),
                        text,
                        test: f.ends_with("_test.go"),
                        ..Lic::default()
                    },
                );
            }
        }
    }
    for v in m.by_name.values_mut() {
        v.retain(|id| !m.ambiguous.contains(id));
        v.dedup();
    }
    // pass 2: resolve each used name to definitions in the item's own package or an imported one
    let mut used_by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let ids: Vec<String> = m.lics.keys().cloned().collect();
    for id in &ids {
        let Some(l) = m.lics.get(id) else { continue };
        let mut allowed: BTreeSet<String> = BTreeSet::from([l.area.clone()]);
        for p in file_imports.get(&l.file).into_iter().flatten() {
            let last = p.rsplit('/').next().unwrap_or_default();
            for a in tail_area.get(last).into_iter().flatten() {
                if !a.contains('/') || tail2(a) == tail2(p) {
                    allowed.insert(a.clone());
                }
            }
        }
        let mut uses = Vec::new();
        for n in names_used.get(id).into_iter().flatten() {
            for d in m.by_name.get(n).into_iter().flatten() {
                if d != id && m.lics.get(d).is_some_and(|x| allowed.contains(&x.area)) {
                    uses.push(d.clone());
                    used_by.entry(d.clone()).or_default().insert(id.clone());
                }
            }
        }
        uses.sort();
        uses.dedup();
        if let Some(l) = m.lics.get_mut(id) {
            l.uses = uses;
        }
    }
    for (d, users) in used_by {
        if let Some(l) = m.lics.get_mut(&d) {
            l.used_by = users.into_iter().collect();
        }
    }
    // pass 3: tests that reach each place: test functions among its users, or among its users' users
    let is_test_fn = |m: &Map, id: &str| m.lics.get(id).is_some_and(|x| x.test && x.word == "func" && x.name.starts_with("Test"));
    let mut tests_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for id in &ids {
        let Some(l) = m.lics.get(id) else { continue };
        let mut t: BTreeSet<String> = BTreeSet::new();
        for u in &l.used_by {
            if is_test_fn(&m, u) {
                t.insert(u.clone());
            }
            for uu in m.lics.get(u).map(|x| x.used_by.clone()).unwrap_or_default() {
                if is_test_fn(&m, &uu) {
                    t.insert(uu);
                }
            }
        }
        tests_of.insert(id.clone(), t.into_iter().collect());
    }
    for (id, t) in tests_of {
        if let Some(l) = m.lics.get_mut(&id) {
            l.tests = t;
        }
    }
    // pass 4: the key
    let heads: BTreeMap<String, String> = m.lics.iter().map(|(k, l)| (k.clone(), l.header.clone())).collect();
    for l in m.lics.values_mut() {
        let mut h = fnv(0xcbf2_9ce4_8422_2325, l.text.as_bytes());
        for u in l.uses.iter().chain(l.used_by.iter()) {
            h = fnv(h, u.as_bytes());
            h = fnv(h, heads.get(u).map(String::as_bytes).unwrap_or_default());
        }
        for t in &l.tests {
            h = fnv(h, t.as_bytes());
        }
        l.key = format!("{h:016x}");
    }
    m
}

impl Map {
    /// The licence as text for a request: the place's exact text last, after the signatures around it (D112: "the
    /// exact signatures of what the area's places use and of what uses them"). At most `bound` items around.
    pub(crate) fn around(&self, id: &str, bound: usize) -> String {
        let Some(l) = self.lics.get(id) else { return String::new() };
        let mut s = String::new();
        let show = |s: &mut String, title: &str, ids: &[String]| {
            let shown: Vec<&String> = ids.iter().filter(|u| self.lics.get(*u).is_some_and(|x| !x.test)).take(bound).collect();
            if shown.is_empty() {
                return;
            }
            s.push_str(&format!("{title}\n"));
            for u in &shown {
                if let Some(x) = self.lics.get(*u) {
                    s.push_str(&format!("- {}:{}: {}\n", x.file, x.line, one_line(&x.header, 400)));
                }
            }
            let left = ids.len().saturating_sub(shown.len());
            if left > 0 {
                s.push_str(&format!("- ({left} more not shown)\n"));
            }
        };
        show(&mut s, "What this place uses (headers):", &l.uses);
        show(&mut s, "What uses this place (headers):", &l.used_by);
        if !l.tests.is_empty() {
            s.push_str(&format!("Tests that reach it: {}\n", l.tests.iter().take(bound).map(|t| t.rsplit(' ').next().unwrap_or_default()).collect::<Vec<_>>().join(", ")));
        }
        s
    }

    /// Candidates for a request (D114), most likely first, at most `bound`: places whose path, name or text holds the
    /// request's words; then one step along who-uses-what from the best of them; then places in the packages most often
    /// changed with theirs (`co`) that hold a request word. Test functions are left out (they are not written here).
    pub(crate) fn candidates(&self, request: &str, co: &BTreeMap<String, BTreeMap<String, usize>>, seeds: usize, bound: usize) -> Vec<(String, String)> {
        let words = request_words(request);
        let mut scored: Vec<(usize, &Lic)> = Vec::new();
        for l in self.lics.values().filter(|l| !l.test) {
            let name = split_words(&l.qual);
            let path = l.file.to_lowercase();
            let text = l.text.to_lowercase();
            let mut s = 0usize;
            for w in &words {
                if name.contains(w) {
                    s = s.saturating_add(3);
                }
                if path.contains(w.as_str()) {
                    s = s.saturating_add(1);
                }
                if text.contains(w.as_str()) {
                    s = s.saturating_add(1);
                }
            }
            if s > 0 {
                scored.push((s, l));
            }
        }
        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));
        let mut out: Vec<(String, String)> = Vec::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut push = |out: &mut Vec<(String, String)>, id: &str, why: &str| {
            if out.len() < bound && seen.insert(id.to_owned()) && self.lics.get(id).is_some_and(|x| !x.test) {
                out.push((id.to_owned(), why.to_owned()));
            }
        };
        let top: Vec<&Lic> = scored.iter().take(seeds).map(|(_, l)| *l).collect();
        for l in &top {
            push(&mut out, &l.id, "the request's words");
        }
        for l in &top {
            for u in l.used_by.iter().chain(l.uses.iter()) {
                push(&mut out, u, "uses or is used by a place the words found");
            }
        }
        let areas: BTreeSet<String> = top.iter().map(|l| l.area.clone()).collect();
        for a in &areas {
            for (b, _) in memory4::partners(co, a).into_iter().take(3) {
                for (_, l) in scored.iter().filter(|(_, l)| l.area == b) {
                    push(&mut out, &l.id, "in a package often changed with one the words found");
                }
            }
        }
        for (_, l) in scored.iter().skip(seeds) {
            push(&mut out, &l.id, "the request's words");
        }
        out
    }
}

/// A Go name split into lower-case words (`CostForRequest` → `cost for request`).
fn split_words(s: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for c in s.chars() {
        if c.is_uppercase() && prev_lower {
            out.push(' ');
        }
        if c == '.' || c == '_' {
            out.push(' ');
        } else {
            out.extend(c.to_lowercase());
        }
        prev_lower = c.is_lowercase() || c.is_ascii_digit();
    }
    out
}

/// Text on one line, at most `n` characters.
pub(crate) fn one_line(s: &str, n: usize) -> String {
    let t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > n { format!("{}…", t.chars().take(n).collect::<String>()) } else { t }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job4::Lang;
    use crate::util::{Res, write};

    #[test]
    fn licences_hold_text_users_tests_and_a_key() -> Res<()> {
        let dir = std::env::temp_dir().join(format!("kit3-map-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        write(&dir.join("go.mod"), "module example.com/m\n\ngo 1.22\n")?;
        write(&dir.join("a/a.go"), "package a\n\n// Price is the price.\nfunc Price(n int) int {\n\treturn n * 2\n}\n")?;
        write(&dir.join("b/b.go"), "package b\n\nimport \"example.com/m/a\"\n\nfunc Total(n int) int {\n\treturn a.Price(n) + 1\n}\n")?;
        write(&dir.join("b/b_test.go"), "package b\n\nimport \"testing\"\n\nfunc TestTotal(t *testing.T) {\n\tif Total(1) != 3 {\n\t\tt.Fatal(\"no\")\n\t}\n}\n")?;
        let code = Code::new(Lang::Go)?;
        let m = build(&code, &dir);
        let price = m.lics.get("a/a.go#func Price").ok_or("no Price")?;
        assert!(price.text.starts_with("func Price"));
        assert_eq!(price.used_by, vec!["b/b.go#func Total".to_owned()]);
        assert_eq!(price.tests, vec!["b/b_test.go#func TestTotal".to_owned()]);
        let total = m.lics.get("b/b.go#func Total").ok_or("no Total")?;
        assert_eq!(total.uses, vec!["a/a.go#func Price".to_owned()]);
        assert_eq!(price.key.len(), 16);
        let c = m.candidates("charge the price", &BTreeMap::new(), 5, 10);
        assert_eq!(c.first().map(|x| x.0.as_str()), Some("a/a.go#func Price"));
        assert!(c.iter().any(|x| x.0 == "b/b.go#func Total"));
        std::fs::remove_dir_all(&dir).ok();
        Ok(())
    }
}
