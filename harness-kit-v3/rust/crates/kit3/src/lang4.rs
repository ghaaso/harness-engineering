//! Test step 4's one face over the two languages of its jobs (4-OD2: one repository in a dynamic language): Go, by
//! step 3's reader and plan code, and Python, by `py.rs` (4-S2). Items, headers, areas (a Go package; a Python
//! folder), users of a name, the planner's part of the map, the plan's form and parse, applying a join, a site record,
//! and the classification of a landed change (section 6: staying inside its body or escaping it).

use crate::go::{self, Go};
use crate::job4::Lang;
use crate::plan3::{self, BoxSpec, JoinSpec, Plan, PlaceSpec, RuleSpec, User};
use crate::py::{self, Py};
use crate::rs::{Item, Kind};
use crate::util::{Res, read, write};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The reader of one job's language.
pub(crate) struct Code {
    pub(crate) lang: Lang,
    pub(crate) go: Go,
    pub(crate) py: Py,
}

/// Folders no reader enters.
fn skipped(name: &str) -> bool {
    name.starts_with('.') || ["vendor", "node_modules", "testdata", "venv", "build", "dist", "__pycache__"].contains(&name)
}

impl Code {
    pub(crate) fn new(lang: Lang) -> Res<Self> {
        Ok(Self { lang, go: Go::new()?, py: Py::new()? })
    }

    /// `go` or `py`, the code files' extension.
    pub(crate) const fn ext(&self) -> &'static str {
        match self.lang {
            Lang::Go => "go",
            Lang::Python => "py",
        }
    }

    /// The language's name in messages.
    pub(crate) const fn name(&self) -> &'static str {
        match self.lang {
            Lang::Go => "Go",
            Lang::Python => "Python",
        }
    }

    /// A code file of this language.
    pub(crate) fn is_code(&self, f: &str) -> bool {
        f.ends_with(&format!(".{}", self.ext()))
    }

    /// The function word: `func` or `def`.
    pub(crate) const fn func(&self) -> &'static str {
        match self.lang {
            Lang::Go => "func",
            Lang::Python => "def",
        }
    }

    pub(crate) fn items(&self, src: &str) -> Vec<Item> {
        match self.lang {
            Lang::Go => self.go.items(src),
            Lang::Python => self.py.items(src),
        }
    }

    pub(crate) const fn word(&self, k: Kind) -> &'static str {
        match self.lang {
            Lang::Go => go::word(k),
            Lang::Python => py::word(k),
        }
    }

    pub(crate) fn qual(&self, i: &Item) -> String {
        match self.lang {
            Lang::Go => go::qual(i),
            Lang::Python => py::qual(i),
        }
    }

    /// `word qual` of an item.
    pub(crate) fn key(&self, i: &Item) -> String {
        format!("{} {}", self.word(i.kind), self.qual(i))
    }

    /// The item `word qual` in `src`, when it is there once or more (the first).
    pub(crate) fn find(&self, src: &str, word: &str, qual: &str) -> Option<Item> {
        self.items(src).into_iter().find(|i| self.word(i.kind) == word && self.qual(i) == qual)
    }

    /// An item's header: a Go function's signature, a Python `def`/`class` line to its `:`; any other item's text.
    pub(crate) fn header(&self, src: &str, i: &Item) -> String {
        match self.lang {
            Lang::Go => i.signature(src).to_owned(),
            Lang::Python => src.get(i.start..i.head_end).unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" "),
        }
    }

    /// Each item by `word qual`, with its headers (several when a name is defined more than once).
    pub(crate) fn headers(&self, src: &str) -> BTreeMap<String, Vec<String>> {
        let mut m: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for i in self.items(src) {
            m.entry(self.key(&i)).or_default().push(self.header(src, &i));
        }
        m
    }

    /// The area (a Go package folder; a Python folder) of a file: its folder, `.` at the root.
    pub(crate) fn area_of(file: &str) -> String {
        go::package_of(file)
    }

    /// The code files directly in an area (tests included: a test is a user too).
    pub(crate) fn files(&self, root: &Path, area: &str) -> Vec<String> {
        let dir = if area == "." { String::new() } else { area.to_owned() };
        let mut v: Vec<String> = std::fs::read_dir(root.join(&dir))
            .ok()
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|e| e.path().is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| self.is_code(n))
            .map(|n| if dir.is_empty() { n } else { format!("{dir}/{n}") })
            .collect();
        v.sort();
        v
    }

    /// Every area under `root` (a folder holding a code file), `.` for the root.
    pub(crate) fn areas(&self, root: &Path) -> Vec<String> {
        let mut out = Vec::new();
        let mut stack = vec![String::new()];
        while let Some(rel) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(root.join(&rel)) else { continue };
            let mut has = false;
            for e in rd.filter_map(Result::ok) {
                let n = e.file_name().to_string_lossy().into_owned();
                if e.path().is_dir() {
                    if !skipped(&n) {
                        stack.push(if rel.is_empty() { n } else { format!("{rel}/{n}") });
                    }
                } else if self.is_code(&n) {
                    has = true;
                }
            }
            if has {
                out.push(if rel.is_empty() { ".".to_owned() } else { rel });
            }
        }
        out.sort();
        out
    }

    /// Whether `code` uses `name` as an identifier (comments and strings left out).
    pub(crate) fn uses(&self, code: &str, name: &str) -> bool {
        match self.lang {
            Lang::Go => self.go.idents(code).iter().any(|x| x == name),
            Lang::Python => self.py.uses(code, name),
        }
    }

    /// Every item in `areas` whose text uses `name`, except those in `skip` (file, `word qual`). It over-reports on
    /// purpose (section 4: "safe when it over-reports").
    pub(crate) fn users(&self, root: &Path, areas: &[String], name: &str, skip: &BTreeSet<(String, String)>) -> Vec<User> {
        if self.lang == Lang::Go {
            let pk: Vec<String> = areas.iter().map(|a| if a == "." { String::new() } else { a.clone() }).collect();
            return plan3::users(&self.go, root, &pk, name, skip);
        }
        let mut out = Vec::new();
        for a in areas {
            for f in self.files(root, a) {
                let src = read(&root.join(&f)).unwrap_or_default();
                for i in self.items(&src) {
                    if skip.contains(&(f.clone(), self.key(&i))) {
                        continue;
                    }
                    if self.py.uses(i.text(&src), name) {
                        out.push(User { file: f.clone(), word: self.word(i.kind).to_owned(), qual: self.qual(&i), line: i.line });
                    }
                }
            }
        }
        out.dedup();
        out
    }

    /// The planner's ranked, bounded part of the map (part 1's second outlet): every area with its files and items,
    /// ranked by the request's words, cut at `bound` lines; the rest by path.
    pub(crate) fn map_text(&self, root: &Path, request: &str, bound: usize) -> String {
        if self.lang == Lang::Go {
            return plan3::map_text(&self.go, root, request, bound, None);
        }
        let words = plan3::request_words(request);
        let mut ranked: Vec<(usize, String, Vec<String>)> = Vec::new();
        for area in self.areas(root) {
            let mut lines = Vec::new();
            let mut hay = area.to_lowercase();
            for f in self.files(root, &area) {
                let src = read(&root.join(&f)).unwrap_or_default();
                let names: Vec<String> = self.items(&src).iter().map(|i| self.key(i)).collect();
                hay.push(' ');
                hay.push_str(&f.to_lowercase());
                for n in &names {
                    hay.push(' ');
                    hay.push_str(&n.to_lowercase());
                }
                let short = f.rsplit('/').next().unwrap_or_default().to_owned();
                lines.push(format!("  - {short}: {}", if names.is_empty() { "(no items)".to_owned() } else { names.join(", ") }));
            }
            ranked.push((words.iter().filter(|w| hay.contains(w.as_str())).count(), area, lines));
        }
        ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        let mut out = String::from(
            "Every Python folder of the repository, ranked by how many of the request's words its path, files and names \
             contain (the score); each with its files and items (top-level `def`, `class` and assignments, and the methods \
             of top-level classes). Cut at a bound; the rest is listed by path at the end. Read any file yourself for more.\n\n",
        );
        let mut used = 0usize;
        let mut rest = Vec::new();
        for (score, area, lines) in ranked {
            let need = lines.len().saturating_add(1);
            if used.saturating_add(need) > bound {
                rest.push(area);
                continue;
            }
            out.push_str(&format!("- `{area}` (score {score})\n"));
            for l in lines {
                out.push_str(&l);
                out.push('\n');
            }
            used = used.saturating_add(need);
        }
        if !rest.is_empty() {
            out.push_str(&format!("\nNot shown above ({} folders): {}\n", rest.len(), rest.join(", ")));
        }
        out
    }

    /// The planner's answer form in this language's words.
    pub(crate) fn plan_form(&self) -> String {
        match self.lang {
            Lang::Go => plan3::PLAN_FORM.to_owned(),
            Lang::Python => plan3::PLAN_FORM
                .replace("<func Name | func Owner.Name | type Name | const Name | var Name | file>", "<def name | def Class.name | class Name | var NAME | file>")
                .replace("<func Name | func Owner.Name, or empty for a whole non-Go file>", "<def name | def Class.name, or empty for a whole file that is not Python>")
                .replace("<package folder from the repository root>", "<folder from the repository root>")
                .replace(
                    "Whenever the program applies or takes out a join in a Go file, it formats the file and fixes its imports (`gofmt`, \
then `gopls imports`: an import no longer used is removed, a missing one is added).",
                    "Whenever the program applies or takes out a join in a Python file, it formats the file with the repository's formatter.",
                )
                .replace(
                    "runs `gofmt` and `go vet` on every \
package of the affected modules",
                    "runs the syntax and format checks and the type checker (mypy, with the repository's settings)",
                )
                .replace("every function in the rule's boxes whose text uses `name`", "every item in the rule's boxes whose text uses `name`")
                .replace("or one non-Go file", "or one file that is not Python")
                .replace("a Go file of a \
package that goes away. A Go file that stays is changed item by item.", "a Python file that goes away. A Python file that stays is changed item by item.")
                .replace("a whole non-Go file such as a migration", "a whole file that is not Python")
                .replace("A new \
item is added at the end of its file (a new file is created).", "A new item is added at the end of its file (a new file is created); a new method `def Class.name` at the end of its class."),
        }
    }

    /// The plan (or delta) in `v`, and the form's problems: step 3's parse for Go; for Python the same checks with
    /// Python's words (`def`, `class`, `var`; a place is one `def`, or one whole file that is not Python).
    pub(crate) fn parse_plan(&self, v: &Value) -> (Plan, Vec<String>) {
        if self.lang == Lang::Go {
            return plan3::parse_plan(v);
        }
        parse_py(v)
    }

    /// Applies one join in `dir` (a Go join by step 3's code). Gives the changed file.
    pub(crate) fn apply_join(&self, dir: &Path, j: &JoinSpec) -> Result<String, String> {
        if self.lang == Lang::Go {
            return plan3::apply_join(&self.go, dir, j);
        }
        let path = dir.join(&j.file);
        if j.word == "file" {
            if j.action == "remove" {
                if path.is_file() {
                    std::fs::remove_file(&path).map_err(|e| format!("join `{}`: {e}", j.id))?;
                }
            } else {
                write(&path, &j.text)?;
            }
            return Ok(j.file.clone());
        }
        let src = if path.is_file() {
            read(&path)?
        } else if j.action == "add" && !j.qual.contains('.') {
            String::new()
        } else {
            return Err(format!("join `{}`: {} does not exist, so `{} {}` cannot be changed or removed there", j.id, j.file, j.word, j.qual));
        };
        let hits: Vec<Item> = self.items(&src).into_iter().filter(|i| self.word(i.kind) == j.word && self.qual(i) == j.qual).collect();
        let t = j.text.trim_end();
        let out = match (j.action.as_str(), hits.as_slice()) {
            ("add", []) => match j.qual.split_once('.') {
                Some((class, _)) => {
                    let c = self.find(&src, "class", class).ok_or_else(|| format!("join `{}`: class `{class}` is not found in {}", j.id, j.file))?;
                    let with = if t.starts_with(char::is_whitespace) { t.to_owned() } else { indent(t, "    ") };
                    crate::gosort::splice(&src, c.end, c.end, &format!("\n\n{with}"))
                }
                None if src.trim().is_empty() => format!("{t}\n"),
                None => format!("{}\n\n\n{t}\n", src.trim_end()),
            },
            ("add", _) => return Err(format!("join `{}` adds `{} {}`, but {} has it already; use `change`", j.id, j.word, j.qual, j.file)),
            ("change", [i]) => {
                let lead: String = src.get(i.start..).unwrap_or_default().chars().take_while(|c| *c == ' ' || *c == '\t').collect();
                let with = if lead.is_empty() || t.starts_with(char::is_whitespace) { t.to_owned() } else { indent(t, &lead) };
                crate::gosort::splice(&src, i.start, i.end, &with)
            }
            ("remove", [i]) => {
                let end = if src.get(i.end..).is_some_and(|r| r.starts_with('\n')) { i.end.saturating_add(1) } else { i.end };
                crate::gosort::splice(&src, i.start, end, "")
            }
            (_, []) => return Err(format!("join `{}`: `{} {}` is not found in {}", j.id, j.word, j.qual, j.file)),
            (_, _) => return Err(format!("join `{}`: `{} {}` is found more than once in {}", j.id, j.word, j.qual, j.file)),
        };
        if j.action != "remove" {
            let again = self.items(&out).into_iter().filter(|i| self.word(i.kind) == j.word && self.qual(i) == j.qual).count();
            if again != 1 {
                return Err(format!("join `{}`: after it is applied, `{} {}` is found {again} times in {}", j.id, j.word, j.qual, j.file));
            }
        }
        write(&path, &out)?;
        Ok(j.file.clone())
    }

    /// How a landed change to `file` escapes its body (empty: it stays inside): an item added or removed, a header
    /// changed, or a file that is not code (section 6).
    pub(crate) fn escapes(&self, file: &str, before: &str, after: &str) -> Vec<String> {
        if before == after {
            return Vec::new();
        }
        if !self.is_code(file) {
            return vec![format!("a file that is not {} changed", self.name())];
        }
        let (b, a) = (self.headers(before), self.headers(after));
        let keys: BTreeSet<&String> = b.keys().chain(a.keys()).collect();
        keys.into_iter()
            .filter_map(|k| match (b.get(k), a.get(k)) {
                (None, Some(_)) => Some(format!("adds `{k}`")),
                (Some(_), None) => Some(format!("removes `{k}`")),
                (Some(x), Some(y)) if x != y => Some(format!("changes the header of `{k}`")),
                _ => None,
            })
            .collect()
    }

    /// A site's record (section 2), made by programs: its places' exact text, the headers of what they use from the
    /// same area, the conventions, the checks. Gives it and its source files (registered reads).
    pub(crate) fn site_record(&self, root: &Path, site: &str, places: &[&PlaceSpec], conv: &[String], checks: &str) -> (String, BTreeSet<String>) {
        let mut sources: BTreeSet<String> = BTreeSet::new();
        let mut text_places = String::new();
        let mut used: BTreeSet<String> = BTreeSet::new();
        let mut mine: BTreeSet<String> = BTreeSet::new();
        let lang = self.ext();
        for p in places {
            sources.insert(p.file.clone());
            let src = read(&root.join(&p.file)).unwrap_or_default();
            if p.qual.is_empty() {
                let shown = if src.is_empty() { "(it does not exist yet)".to_owned() } else { format!("````\n{}\n````", src.trim_end()) };
                text_places.push_str(&format!("### the file {}\n\n{shown}\n\n", p.file));
                continue;
            }
            mine.insert(p.qual.clone());
            match self.find(&src, self.func(), &p.qual) {
                Some(i) => {
                    text_places.push_str(&format!("### `{}`, {}:{}\n\n```{lang}\n{}\n```\n\n", p.qual, p.file, i.line, i.text(&src)));
                    let tests = crate::memory4::tests_touching(self, root, p.qual.rsplit('.').next().unwrap_or_default());
                    if !tests.is_empty() {
                        let more = if tests.len() > 10 { format!(" and {} more", tests.len().saturating_sub(10)) } else { String::new() };
                        text_places.push_str(&format!("Tests that touch it (the map): {}{more}.\n\n", tests.iter().take(10).map(|t| format!("`{t}`")).collect::<Vec<_>>().join(", ")));
                    }
                    let code = i.text(&src);
                    for f in self.files(root, &Self::area_of(&p.file)) {
                        let s = read(&root.join(&f)).unwrap_or_default();
                        for x in self.items(&s) {
                            if self.uses(code, &x.name) {
                                used.insert(x.name);
                            }
                        }
                    }
                }
                None => text_places.push_str(&format!("### `{}`, {} (not in the code yet)\n\n", p.qual, p.file)),
            }
        }
        let mut sigs = String::new();
        let mut n = 0usize;
        for f in self.files(root, site) {
            let src = read(&root.join(&f)).unwrap_or_default();
            for i in self.items(&src) {
                // A site loaded ahead, before its places are known, lists every header of its area (rule 2).
                if (!places.is_empty() && !used.contains(&i.name)) || mine.contains(&self.qual(&i)) || n >= 80 {
                    continue;
                }
                sigs.push_str(&format!("### {}, {f}:{}\n\n```{lang}\n{}\n```\n\n", self.key(&i), i.line, self.header(&src, &i).trim_end()));
                sources.insert(f.clone());
                n = n.saturating_add(1);
            }
        }
        let mut conv_text = String::new();
        for f in conv {
            if let Ok(t) = read(&root.join(f)) {
                conv_text.push_str(&format!("### {f}\n\n````\n{}\n````\n\n", t.trim_end()));
                sources.insert(f.clone());
            }
        }
        if conv_text.is_empty() {
            conv_text.push_str("The repository states no conventions file. The conventions are the code around the places.\n\n");
        }
        let record = format!(
            "# Site record: `{site}` (this folder, as it is now)\n\nMade by programs (`kit2 step4`). The texts below are exact \
             copies of the files in this folder.\n\n## Places\n\n{text_places}## Headers of what the places use (defined in \
             this area; cut out by a program)\n\n{}## Conventions\n\n{conv_text}## Checks\n\n{checks}\n\n## Account\n\n(empty)\n",
            if sigs.is_empty() { "(none found)\n\n".to_owned() } else { sigs }
        );
        (record, sources)
    }

    /// The joins whose names `code` uses (does a found place touch a join?).
    pub(crate) fn touches(&self, code: &str, joins: &[JoinSpec]) -> Vec<String> {
        joins
            .iter()
            .filter(|j| j.word != "file" && self.uses(code, j.qual.rsplit('.').next().unwrap_or_default()))
            .map(|j| j.id.clone())
            .collect()
    }
}

/// `t` with `lead` before every line that is not empty.
fn indent(t: &str, lead: &str) -> String {
    t.lines().map(|l| if l.is_empty() { String::new() } else { format!("{lead}{l}") }).collect::<Vec<_>>().join("\n")
}

fn sv(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_owned()
}

fn list(v: &Value, k: &str) -> Vec<String> {
    v.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(|s| s.trim().to_owned()).collect()).unwrap_or_default()
}

/// A path from the repository root that stays inside it.
fn clean_path(p: &str) -> Option<String> {
    let t = p.trim().trim_start_matches("./").trim_matches('`').to_owned();
    let ok = !t.is_empty() && !t.starts_with('/') && !t.split('/').any(|x| x == ".." || x.is_empty());
    ok.then_some(t)
}

/// `def Class.name` → (`def`, `Class.name`); `file` → (`file`, ``); a bare name is a `def`.
fn item_py(s: &str) -> (String, String) {
    let t = s.trim();
    if t == "file" || t.is_empty() {
        return ("file".to_owned(), String::new());
    }
    for w in ["def", "class", "var"] {
        if let Some(r) = t.strip_prefix(w).filter(|r| r.starts_with(' ')) {
            return (w.to_owned(), r.trim().trim_end_matches("()").to_owned());
        }
    }
    let t = t.strip_prefix("async def ").unwrap_or(t);
    ("def".to_owned(), t.trim_end_matches("()").to_owned())
}

/// Step 3's parse (`plan3::parse_plan`) with Python's words.
fn parse_py(v: &Value) -> (Plan, Vec<String>) {
    let mut p = Plan::default();
    let mut bad = Vec::new();
    if !v.is_object() {
        return (p, vec!["the json block is not an object".to_owned()]);
    }
    let arr = |k: &str| v.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    for b in arr("boxes") {
        let id = sv(&b, "id");
        let packages: Vec<String> = list(&b, "packages").iter().filter_map(|x| clean_path(x)).collect();
        if id.is_empty() || packages.is_empty() {
            bad.push(format!("box `{id}`: needs an `id` and at least one folder"));
            continue;
        }
        let flag = |k: &str| b.get(k).and_then(Value::as_bool) == Some(true);
        p.boxes.push(BoxSpec { id, packages, what: sv(&b, "what"), large: flag("large"), last: flag("last") });
    }
    for j in arr("joins") {
        let id = sv(&j, "id");
        let (word, qual) = item_py(&sv(&j, "item"));
        let action = sv(&j, "action");
        let stage = if sv(&j, "stage").is_empty() { "first".to_owned() } else { sv(&j, "stage") };
        let text = j.get("text").and_then(Value::as_str).unwrap_or_default().to_owned();
        let Some(file) = clean_path(&sv(&j, "file")) else {
            bad.push(format!("join `{id}`: `file` must be a path from the repository root"));
            continue;
        };
        let mut why = Vec::new();
        if id.is_empty() {
            why.push("no `id`".to_owned());
        }
        if !["add", "change", "remove"].contains(&action.as_str()) {
            why.push(format!("action `{action}`"));
        }
        if !["first", "last"].contains(&stage.as_str()) {
            why.push(format!("stage `{stage}`"));
        }
        if action != "remove" && text.trim().is_empty() {
            why.push("empty `text`".to_owned());
        }
        if word != "file" && (qual.is_empty() || !file.ends_with(".py")) {
            why.push("a Python item needs a `.py` file and a name".to_owned());
        }
        if word == "file" && file.ends_with(".py") && action == "change" {
            why.push("a Python file is changed item by item (`def name`, `class Name`, ...); a whole Python file is only added or removed".to_owned());
        }
        if !why.is_empty() {
            bad.push(format!("join `{id}`: {}", why.join("; ")));
            continue;
        }
        p.joins.push(JoinSpec {
            id,
            file,
            word,
            qual,
            action,
            text,
            stage,
            boxes: list(&j, "boxes"),
            check: sv(&j, "check"),
            doubtful: j.get("doubtful").and_then(Value::as_bool) == Some(true),
            second_route: sv(&j, "second_route"),
        });
    }
    for r in arr("rules") {
        let name = sv(&r, "name");
        if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
            bad.push(format!("rule on `{name}`: `name` must be one identifier"));
            continue;
        }
        p.rules.push(RuleSpec { join: sv(&r, "join"), name, boxes: list(&r, "boxes"), what: sv(&r, "what") });
    }
    for x in arr("places") {
        let Some(file) = clean_path(&sv(&x, "file")) else {
            bad.push(format!("place `{}`: `file` must be a path from the repository root", sv(&x, "item")));
            continue;
        };
        let raw = sv(&x, "item");
        let (word, qual) = item_py(&raw);
        let qual = if file.ends_with(".py") { qual } else { String::new() };
        if file.ends_with(".py") && (word != "def" || qual.is_empty()) {
            bad.push(format!("place `{file}` `{raw}`: a Python place is one function (`def name` or `def Class.name`)"));
            continue;
        }
        p.places.push(PlaceSpec {
            key: PlaceSpec::key_of(&file, &qual),
            file,
            qual,
            box_id: sv(&x, "box"),
            what: sv(&x, "what"),
            after: list(&x, "after"),
            source: "planner".to_owned(),
        });
    }
    p.drop_joins = list(v, "drop_joins");
    p.drop_places = list(v, "drop_places");
    p.decisions = v.get("decisions").and_then(Value::as_array).cloned().unwrap_or_default();
    p.notes = sv(v, "notes");
    (p, bad)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_python_plan_is_read_and_its_joins_apply() -> Res<()> {
        let code = Code::new(Lang::Python)?;
        let v = json!({"boxes": [{"id": "b1", "packages": ["src/pkg"], "what": "w"}],
            "joins": [{"id": "j1", "file": "src/pkg/a.py", "item": "def Box.size", "action": "add", "text": "def size(self) -> int:\n    return 1", "stage": "first", "boxes": ["b1"], "check": "c"},
                      {"id": "j2", "file": "src/pkg/a.py", "item": "def old", "action": "remove", "text": "", "stage": "last", "boxes": ["b1"], "check": "c"}],
            "places": [{"box": "b1", "file": "src/pkg/a.py", "item": "def Box.open", "what": "use size"}, {"box": "b1", "file": "src/pkg/a.py", "item": "class Box", "what": "x"}]});
        let (p, bad) = code.parse_plan(&v);
        assert_eq!(p.joins.len(), 2);
        assert_eq!(p.places.len(), 1);
        assert_eq!(bad.len(), 1, "a class is not a place: {bad:?}");
        let dir = std::env::temp_dir().join(format!("kit2-lang4-{}", std::process::id()));
        write(&dir.join("src/pkg/a.py"), "class Box:\n    def open(self):\n        return 0\n\n\ndef old():\n    pass\n")?;
        for j in &p.joins {
            code.apply_join(&dir, j)?;
        }
        let after = read(&dir.join("src/pkg/a.py"))?;
        assert!(code.find(&after, "def", "Box.size").is_some(), "{after}");
        assert!(code.find(&after, "def", "old").is_none(), "{after}");
        assert_eq!(code.escapes("src/pkg/a.py", "def f(a):\n    return a\n", "def f(a):\n    return a + 1\n"), Vec::<String>::new());
        assert_eq!(code.escapes("src/pkg/a.py", "def f(a):\n    return a\n", "def f(a, b):\n    return a\n").len(), 1);
        crate::check::remove(&dir)?;
        Ok(())
    }
}
