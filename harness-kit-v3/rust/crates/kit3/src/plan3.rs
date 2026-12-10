//! Test step 3's planners (design part 4 and 4a) and rules that list places, for Go: the planner's answer form and
//! the program's check of it; joins applied to a folder in their stage; "every user of a name" listed by a program; the
//! planner's ranked part of the map (part 1's second outlet).
//!
//! The design's words this follows:
//! - "The top one fixes boxes, what crosses their borders, the rules that make places, which joins are doubtful and the
//!   second route; a box too large for one write gets its own planner" (part 4).
//! - "A join that changes an existing interface is staged: add the new, move the users, remove the old" (part 4): a
//!   join is applied before the places (`first`) or after them (`last`).
//! - "Where the places of a join are a set a program can list (every user of a name), the planner writes the rule and
//!   a program lists the places" (section 2, `rule`); the listing over-reports on purpose (part 1).
//! - "A model is shown a ranked, bounded part with the rest on request" (part 1).

use crate::go::{self, Go};
use crate::gosort::{JoinDef, find, splice};
use crate::util::{Res, read, write};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// A box: a part of the job with a border, as one or more Go packages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoxSpec {
    /// `b1`, ...
    pub id: String,
    /// Package folders from the repository root.
    pub packages: Vec<String>,
    /// What the box does for the request.
    pub what: String,
    /// Too large for one write: it gets a planner of its own.
    pub large: bool,
    /// Matters that touch every box: a last level, in one hand (part 4).
    pub last: bool,
}

/// A join: an exact item text, applied by a program in its stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinSpec {
    /// `j1`, ...
    pub id: String,
    /// File from the repository root.
    pub file: String,
    /// `func`, `type`, `const`, `var`, or `file` (a whole non-Go file, such as a migration).
    pub word: String,
    /// `Owner.Name` or `Name`; empty for a `file` join.
    pub qual: String,
    /// `add`, `change` or `remove`.
    pub action: String,
    /// The item's whole text as it will be (empty for `remove`).
    pub text: String,
    /// `first` (before the places) or `last` (after them).
    pub stage: String,
    /// The boxes whose places use it (more than one: it crosses a border).
    pub boxes: Vec<String>,
    /// What each place must keep.
    pub check: String,
    /// The planner marks it doubtful (part 4a).
    pub doubtful: bool,
    /// The second route, for a doubtful join.
    pub second_route: String,
}

impl JoinSpec {
    /// `word qual` (or the file for a `file` join).
    #[must_use]
    pub fn key(&self) -> String {
        if self.word == "file" { format!("file {}", self.file) } else { format!("{} {}", self.word, self.qual) }
    }

    /// Crosses a border: more than one box.
    #[must_use]
    pub fn border(&self) -> bool {
        self.boxes.len() > 1
    }
}

/// A rule: every user of a name in an area is a place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleSpec {
    /// The join it follows from.
    pub join: String,
    /// The name whose users are the places.
    pub name: String,
    /// The boxes whose packages are searched (empty: every box).
    pub boxes: Vec<String>,
    /// What each user must change.
    pub what: String,
}

/// A place the planner names, or a program lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceSpec {
    /// `file#Qual` for a Go function, `file` for a non-Go file.
    pub key: String,
    /// File from the repository root.
    pub file: String,
    /// The function (`Owner.Name` or `Name`); empty for a non-Go file.
    pub qual: String,
    /// Its box.
    pub box_id: String,
    /// What to change here.
    pub what: String,
    /// The places whose bodies it needs first (a chain).
    pub after: Vec<String>,
    /// Who made it: `planner`, `rule <join>`, or a finding.
    pub source: String,
}

impl PlaceSpec {
    /// The key of a place at `file` and `qual`.
    #[must_use]
    pub fn key_of(file: &str, qual: &str) -> String {
        if qual.is_empty() { file.to_owned() } else { format!("{file}#{qual}") }
    }

    /// A Go function place.
    #[must_use]
    pub fn is_go(&self) -> bool {
        !self.qual.is_empty()
    }
}

/// A plan, or a change to one (a delta: every list optional).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// Boxes named or changed.
    pub boxes: Vec<BoxSpec>,
    /// Joins added or changed (same id: changed).
    pub joins: Vec<JoinSpec>,
    /// Joins dropped, by id.
    pub drop_joins: Vec<String>,
    /// Rules.
    pub rules: Vec<RuleSpec>,
    /// Places named.
    pub places: Vec<PlaceSpec>,
    /// Places dropped, by key.
    pub drop_places: Vec<String>,
    /// Answers to findings: `{"finding": id, "answer": text}`.
    pub decisions: Vec<Value>,
    /// Free notes.
    pub notes: String,
}

/// The planner's answer form, sent with every planner message.
pub const PLAN_FORM: &str = "Answer with one fenced block tagged json, and nothing after it. Every string must be valid \
JSON: write a tab as \\t and a line break as \\n inside strings.\n\n```json\n\
{\"boxes\": [{\"id\": \"b1\", \"packages\": [\"<package folder from the repository root>\"], \"what\": \"<what this box does for the request>\", \"large\": false, \"last\": false}],\n \
\"joins\": [{\"id\": \"j1\", \"file\": \"<file from the repository root>\", \"item\": \"<func Name | func Owner.Name | type Name | const Name | var Name | file>\", \
\"action\": \"add | change | remove\", \"text\": \"<the item's whole text as it will be in the file; empty for remove>\", \"stage\": \"first | last\", \
\"boxes\": [\"<every box whose places use it>\"], \"check\": \"<what each place must keep>\", \"doubtful\": false, \"second_route\": \"<for a doubtful join>\"}],\n \
\"rules\": [{\"join\": \"j1\", \"name\": \"<an identifier>\", \"boxes\": [\"<boxes to search; empty for all>\"], \"what\": \"<what each user must change>\"}],\n \
\"places\": [{\"box\": \"b1\", \"file\": \"<file>\", \"item\": \"<func Name | func Owner.Name, or empty for a whole non-Go file>\", \"what\": \"<what to change here>\", \"after\": [\"<file#Name of places whose bodies this one needs first>\"]}],\n \
\"drop_joins\": [], \"drop_places\": [], \"decisions\": [{\"finding\": \"<id>\", \"answer\": \"<what you decided>\"}], \"notes\": \"\"}\n```\n\n\
How the program uses it:\n\
- A join is a decision more than one place shares, written exactly: a function's signature (its text may carry a stub \
body that a place then writes), a type, a constant, a variable, or a whole non-Go file such as a migration. The \
program applies it; nobody else may change it. To change an existing item, `text` is the item's span as it is cut: a \
function or a single declaration from its keyword; one spec inside a `( ... )` group without the keyword. A new \
item is added at the end of its file (a new file is created).\n\
- `stage`: `first` joins are applied before any place is worked, and must build with every existing user. A join \
that changes an existing interface is staged: add the new (`first`), move the users (places), remove the old (`last`, \
applied after the places).\n\
- Whenever the program applies or takes out a join in a Go file, it formats the file and fixes its imports (`gofmt`, \
then `gopls imports`: an import no longer used is removed, a missing one is added).\n\
- Before a box is released to workers, the program applies its `first` joins and runs `gofmt` and `go vet` on every \
package of the affected modules; a failure comes back to you.\n\
- A rule lists places by program: every function in the rule's boxes whose text uses `name` (it over-reports on \
purpose). A place outside every box comes back to you as a finding.\n\
- A place is one function, written by one worker in one go, or one non-Go file. `after` makes a chain: those places \
are worked first, and the same worker carries on along the chain.\n\
- A box marked `large` gets a planner of its own, which names that box's inner joins and places. A box marked \
`last` holds matters that touch every box: its places are worked after every other box, in one hand.\n\
- A whole file (`item` `file`) is a join when it is added or removed whole: a new migration, or a Go file of a \
package that goes away. A Go file that stays is changed item by item.\n\
- In a later answer (a change to the plan), give only what changes: a join with an existing id replaces it; \
`drop_joins` and `drop_places` remove; answer every finding in `decisions`.";

fn sv(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_owned()
}

fn list(v: &Value, k: &str) -> Vec<String> {
    v.get(k)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(|x| x.trim().to_owned()).filter(|x| !x.is_empty()).collect())
        .unwrap_or_default()
}

/// `func Owner.Name` → (`func`, `Owner.Name`); `file` → (`file`, ``); a bare name is a function.
fn item_of(s: &str) -> (String, String) {
    let t = s.trim();
    if t == "file" || t.is_empty() {
        return ("file".to_owned(), String::new());
    }
    for w in ["func", "type", "const", "var"] {
        if let Some(r) = t.strip_prefix(w).filter(|r| r.starts_with(' ')) {
            return (w.to_owned(), r.trim().trim_end_matches("()").to_owned());
        }
    }
    ("func".to_owned(), t.trim_end_matches("()").to_owned())
}

/// A path from the repository root that stays inside it.
fn clean_path(p: &str) -> Option<String> {
    let t = p.trim().trim_start_matches("./").trim_matches('`').to_owned();
    let ok = !t.is_empty() && !t.starts_with('/') && !t.split('/').any(|x| x == ".." || x.is_empty());
    ok.then_some(t)
}

/// The plan (or delta) in `v`, and the form's problems.
#[must_use]
pub fn parse_plan(v: &Value) -> (Plan, Vec<String>) {
    let mut p = Plan::default();
    let mut bad = Vec::new();
    if !v.is_object() {
        return (p, vec!["the json block is not an object".to_owned()]);
    }
    for b in v.get("boxes").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
        let id = sv(b, "id");
        let packages: Vec<String> = list(b, "packages").iter().filter_map(|x| clean_path(x)).collect();
        if id.is_empty() || packages.is_empty() {
            bad.push(format!("box `{id}`: needs an `id` and at least one package folder"));
            continue;
        }
        let flag = |k: &str| b.get(k).and_then(Value::as_bool) == Some(true);
        p.boxes.push(BoxSpec { id, packages, what: sv(b, "what"), large: flag("large"), last: flag("last") });
    }
    for j in v.get("joins").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
        let id = sv(j, "id");
        let (word, qual) = item_of(&sv(j, "item"));
        let action = sv(j, "action");
        let stage = if sv(j, "stage").is_empty() { "first".to_owned() } else { sv(j, "stage") };
        let text = j.get("text").and_then(Value::as_str).unwrap_or_default().to_owned();
        let Some(file) = clean_path(&sv(j, "file")) else {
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
        if word != "file" && (qual.is_empty() || !file.ends_with(".go")) {
            why.push("a Go item needs a `.go` file and a name".to_owned());
        }
        if word == "file" && file.ends_with(".go") && action == "change" {
            why.push("a Go file is changed item by item (`func Name`, `type Name`, ...); a whole Go file is only added or removed".to_owned());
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
            boxes: list(j, "boxes"),
            check: sv(j, "check"),
            doubtful: j.get("doubtful").and_then(Value::as_bool) == Some(true),
            second_route: sv(j, "second_route"),
        });
    }
    for r in v.get("rules").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
        let name = sv(r, "name");
        let ok = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_');
        if !ok {
            bad.push(format!("rule on `{name}`: `name` must be one identifier"));
            continue;
        }
        p.rules.push(RuleSpec { join: sv(r, "join"), name, boxes: list(r, "boxes"), what: sv(r, "what") });
    }
    for x in v.get("places").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
        let Some(file) = clean_path(&sv(x, "file")) else {
            bad.push(format!("place `{}`: `file` must be a path from the repository root", sv(x, "item")));
            continue;
        };
        let raw = sv(x, "item");
        let (word, qual) = item_of(&raw);
        let qual = if file.ends_with(".go") { qual } else { String::new() };
        if file.ends_with(".go") && (word != "func" || qual.is_empty()) {
            bad.push(format!("place `{file}` `{raw}`: a Go place is one function (`func Name` or `func Owner.Name`)"));
            continue;
        }
        p.places.push(PlaceSpec {
            key: PlaceSpec::key_of(&file, &qual),
            file,
            qual,
            box_id: sv(x, "box"),
            what: sv(x, "what"),
            after: list(x, "after"),
            source: "planner".to_owned(),
        });
    }
    p.drop_joins = list(v, "drop_joins");
    p.drop_places = list(v, "drop_places");
    p.decisions = v.get("decisions").and_then(Value::as_array).cloned().unwrap_or_default();
    p.notes = sv(v, "notes");
    (p, bad)
}

/// Problems of a whole plan: ids unique, every reference known, every place in a box.
#[must_use]
pub fn plan_problems(p: &Plan) -> Vec<String> {
    let mut bad = Vec::new();
    let boxes: BTreeSet<&str> = p.boxes.iter().map(|b| b.id.as_str()).collect();
    if boxes.len() != p.boxes.len() {
        bad.push("box ids repeat".to_owned());
    }
    if p.boxes.is_empty() {
        bad.push("no boxes".to_owned());
    }
    let joins: BTreeSet<&str> = p.joins.iter().map(|j| j.id.as_str()).collect();
    if joins.len() != p.joins.len() {
        bad.push("join ids repeat".to_owned());
    }
    let keys: BTreeSet<String> = p.joins.iter().map(JoinSpec::key).collect();
    if keys.len() != p.joins.len() {
        bad.push("two joins name the same item".to_owned());
    }
    for j in &p.joins {
        for b in &j.boxes {
            if !boxes.contains(b.as_str()) {
                bad.push(format!("join `{}`: box `{b}` is not named", j.id));
            }
        }
        if j.boxes.is_empty() {
            bad.push(format!("join `{}`: `boxes` is empty", j.id));
        }
    }
    for r in &p.rules {
        if !joins.contains(r.join.as_str()) {
            bad.push(format!("rule on `{}`: join `{}` is not named", r.name, r.join));
        }
        for b in &r.boxes {
            if !boxes.contains(b.as_str()) {
                bad.push(format!("rule on `{}`: box `{b}` is not named", r.name));
            }
        }
    }
    let places: BTreeSet<&str> = p.places.iter().map(|x| x.key.as_str()).collect();
    if places.len() != p.places.len() {
        bad.push("a place is named twice".to_owned());
    }
    for x in &p.places {
        if !boxes.contains(x.box_id.as_str()) {
            bad.push(format!("place `{}`: box `{}` is not named", x.key, x.box_id));
        }
        if let Some(b) = p.boxes.iter().find(|b| b.id == x.box_id) {
            let folder = go::package_of(&x.file);
            if !b.packages.contains(&folder) {
                bad.push(format!("place `{}`: its folder `{folder}` is not one of box `{}`'s packages", x.key, b.id));
            }
        }
        for a in &x.after {
            if !places.contains(a.as_str()) {
                bad.push(format!("place `{}`: `after` names `{a}`, which is not a named place", x.key));
            }
        }
    }
    bad
}

/// `base` with `delta` applied: same ids replace, new ids add, drops remove. Gives the joins changed or added, and
/// those dropped.
pub fn merge(base: &mut Plan, delta: &Plan) -> (Vec<String>, Vec<String>) {
    let mut changed = Vec::new();
    for b in &delta.boxes {
        match base.boxes.iter_mut().find(|x| x.id == b.id) {
            Some(x) => *x = b.clone(),
            None => base.boxes.push(b.clone()),
        }
    }
    for j in &delta.joins {
        match base.joins.iter_mut().find(|x| x.id == j.id) {
            Some(x) if *x == *j => {}
            Some(x) => {
                *x = j.clone();
                changed.push(j.id.clone());
            }
            None => {
                base.joins.push(j.clone());
                changed.push(j.id.clone());
            }
        }
    }
    let dropped: Vec<String> = delta.drop_joins.iter().filter(|d| base.joins.iter().any(|j| j.id == **d)).cloned().collect();
    base.joins.retain(|j| !delta.drop_joins.contains(&j.id));
    // A rule lists the places of its join: it goes with the join.
    base.rules.retain(|r| !delta.drop_joins.contains(&r.join));
    for r in &delta.rules {
        if !base.rules.contains(r) {
            base.rules.push(r.clone());
        }
    }
    for x in &delta.places {
        match base.places.iter_mut().find(|y| y.key == x.key) {
            Some(y) => *y = x.clone(),
            None => base.places.push(x.clone()),
        }
    }
    base.places.retain(|x| !delta.drop_places.contains(&x.key));
    if !delta.notes.is_empty() {
        base.notes = format!("{}\n{}", base.notes, delta.notes).trim().to_owned();
    }
    (changed, dropped)
}

/// The plan as JSON (for the record and for a box planner's message).
#[must_use]
pub fn plan_json(p: &Plan) -> Value {
    json!({
        "boxes": p.boxes.iter().map(|b| json!({"id": b.id, "packages": b.packages, "what": b.what, "large": b.large, "last": b.last})).collect::<Vec<_>>(),
        "joins": p.joins.iter().map(|j| json!({"id": j.id, "file": j.file, "item": if j.word == "file" { "file".to_owned() } else { format!("{} {}", j.word, j.qual) },
            "action": j.action, "text": j.text, "stage": j.stage, "boxes": j.boxes, "check": j.check, "doubtful": j.doubtful, "second_route": j.second_route})).collect::<Vec<_>>(),
        "rules": p.rules.iter().map(|r| json!({"join": r.join, "name": r.name, "boxes": r.boxes, "what": r.what})).collect::<Vec<_>>(),
        "places": p.places.iter().map(|x| json!({"key": x.key, "box": x.box_id, "file": x.file, "item": if x.qual.is_empty() { String::new() } else { format!("func {}", x.qual) }, "what": x.what, "after": x.after, "source": x.source})).collect::<Vec<_>>(),
        "notes": p.notes,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Joins applied to a folder.
// ---------------------------------------------------------------------------------------------------------------

/// The package clause for a new Go file in `dir`: the name the folder's other files use, else the folder's name.
fn package_clause(go_dir: &Path) -> String {
    let name = std::fs::read_dir(go_dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "go") && !p.to_string_lossy().ends_with("_test.go"))
        .find_map(|p| read(&p).ok()?.lines().find_map(|l| l.strip_prefix("package ").map(|n| n.trim().to_owned())))
        .unwrap_or_else(|| go_dir.file_name().map_or_else(|| "main".to_owned(), |n| n.to_string_lossy().into_owned()));
    format!("package {name}\n")
}

/// Applies one join in `dir`. Gives the changed file.
pub fn apply_join(go: &Go, dir: &Path, j: &JoinSpec) -> Result<String, String> {
    let path = dir.join(&j.file);
    if j.word == "file" {
        match j.action.as_str() {
            "remove" => {
                if path.is_file() {
                    std::fs::remove_file(&path).map_err(|e| format!("join `{}`: {e}", j.id))?;
                }
            }
            _ => write(&path, &j.text)?,
        }
        return Ok(j.file.clone());
    }
    let src = if path.is_file() {
        read(&path)?
    } else if j.action == "add" {
        path.parent().map(package_clause).unwrap_or_default()
    } else {
        return Err(format!("join `{}`: {} does not exist, so `{}` cannot be changed or removed there", j.id, j.file, j.qual));
    };
    let hits: Vec<_> = go.items(&src).into_iter().filter(|i| go::word(i.kind) == j.word && go::qual(i) == j.qual).collect();
    let out = match (j.action.as_str(), hits.as_slice()) {
        ("add", []) => format!("{}\n\n{}\n", src.trim_end(), j.text.trim_end()),
        ("add", _) => return Err(format!("join `{}` adds `{} {}`, but {} has it already; use `change`", j.id, j.word, j.qual, j.file)),
        ("change", [i]) => {
            // A spec inside a `( ... )` group is cut from its line's indent: keep that indent if the text has none.
            let lead: String = src.get(i.start..).unwrap_or_default().chars().take_while(|c| *c == '\t' || *c == ' ').collect();
            let t = j.text.trim_end();
            let with = if t.starts_with(char::is_whitespace) { t.to_owned() } else { format!("{lead}{t}") };
            splice(&src, i.start, i.end, &with)
        }
        ("remove", [i]) => {
            let end = if src.get(i.end..).is_some_and(|r| r.starts_with('\n')) { i.end.saturating_add(1) } else { i.end };
            // The item's doc comment (the `//` lines right above it) goes with it.
            let mut start = i.start;
            while let Some(prev) = src.get(..start).and_then(|h| h.strip_suffix('\n')) {
                let line_start = prev.rfind('\n').map_or(0, |k| k.saturating_add(1));
                if !prev.get(line_start..).is_some_and(|l| l.trim_start().starts_with("//")) {
                    break;
                }
                start = line_start;
            }
            splice(&src, start, end, "")
        }
        (_, []) => return Err(format!("join `{}`: `{} {}` is not found in {}", j.id, j.word, j.qual, j.file)),
        (_, _) => return Err(format!("join `{}`: `{} {}` is found more than once in {}", j.id, j.word, j.qual, j.file)),
    };
    if j.action != "remove" {
        let again: Vec<_> = go.items(&out).into_iter().filter(|i| go::word(i.kind) == j.word && go::qual(i) == j.qual).collect();
        match again.as_slice() {
            [i] if i.balanced => {}
            [_] => return Err(format!("join `{}`: `{} {}` does not cut cleanly after it is applied (brackets do not balance)", j.id, j.word, j.qual)),
            _ => return Err(format!("join `{}`: after it is applied, `{} {}` is found {} times in {}", j.id, j.word, j.qual, again.len(), j.file)),
        }
    }
    write(&path, &out)?;
    Ok(j.file.clone())
}

/// The seam's record of the applied Go joins: a function's header, any other item's whole text, as cut in `dir`.
pub fn seam_defs(go: &Go, dir: &Path, joins: &[JoinSpec]) -> Res<Vec<JoinDef>> {
    let mut out = Vec::new();
    for j in joins.iter().filter(|j| j.word != "file" && j.action != "remove") {
        let src = read(&dir.join(&j.file))?;
        let i = find(go, &src, &j.word, &j.qual).ok_or_else(|| format!("join `{}`: `{} {}` is not in {}", j.id, j.word, j.qual, j.file))?;
        out.push(JoinDef { word: j.word.clone(), qual: j.qual.clone(), file: j.file.clone(), signature: i.signature(&src).to_owned() });
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------
// Rules that list places, and the planner's part of the map.
// ---------------------------------------------------------------------------------------------------------------

/// The Go files directly in a package folder (tests included: a test is a user too).
#[must_use]
pub fn go_files(root: &Path, package: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(root.join(package))
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".go"))
        .map(|n| if package.is_empty() { n } else { format!("{package}/{n}") })
        .collect();
    v.sort();
    v
}

/// One user of a name: its file, the item's word, its name, and its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    /// File from the repository root.
    pub file: String,
    /// `func`, `type`, `const` or `var`.
    pub word: String,
    /// `Owner.Name` or `Name`.
    pub qual: String,
    /// 1-based line.
    pub line: usize,
}

/// Every item in `packages` whose text uses `name` as an identifier (comments and strings left out), except the items
/// in `skip` (`word qual` at a file). It over-reports on purpose: a local of the same name counts.
#[must_use]
pub fn users(go: &Go, root: &Path, packages: &[String], name: &str, skip: &BTreeSet<(String, String)>) -> Vec<User> {
    let mut out = Vec::new();
    for pkg in packages {
        for f in go_files(root, pkg) {
            let src = read(&root.join(&f)).unwrap_or_default();
            for i in go.items(&src) {
                let key = (f.clone(), format!("{} {}", go::word(i.kind), go::qual(&i)));
                if skip.contains(&key) {
                    continue;
                }
                if go.idents(i.text(&src)).iter().any(|x| x == name) {
                    out.push(User { file: f.clone(), word: go::word(i.kind).to_owned(), qual: go::qual(&i), line: i.line });
                }
            }
        }
    }
    out.dedup();
    out
}

/// Every Go package folder under `root` (folders holding a `.go` file), skipping vendored and hidden folders.
#[must_use]
pub fn packages(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![String::new()];
    while let Some(rel) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(root.join(&rel)) else { continue };
        let mut has_go = false;
        for e in rd.filter_map(Result::ok) {
            let n = e.file_name().to_string_lossy().into_owned();
            let p = if rel.is_empty() { n.clone() } else { format!("{rel}/{n}") };
            if e.path().is_dir() {
                if !n.starts_with('.') && n != "vendor" && n != "node_modules" && n != "testdata" {
                    stack.push(p);
                }
            } else if n.ends_with(".go") {
                has_go = true;
            }
        }
        if has_go {
            out.push(rel);
        }
    }
    out.sort();
    out
}

/// Words of the request worth matching (three letters or more, not common English).
pub(crate) fn request_words(request: &str) -> BTreeSet<String> {
    const COMMON: &[&str] = &[
        "the", "and", "for", "with", "that", "this", "from", "into", "are", "was", "not", "now", "one", "all", "its",
        "off", "per", "more", "than", "every", "each", "when", "which", "their", "then", "them", "they", "out", "has",
        "have", "own", "only", "also", "same", "new", "old", "use", "used", "uses", "via", "can", "but", "any",
    ];
    request
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|w| w.chars().count() >= 3 && !COMMON.contains(&w.as_str()) && !w.chars().all(|c| c.is_ascii_digit()))
        .collect()
}

/// The planner's ranked, bounded part of the map: every package with its files and package-level names, ranked by how
/// many of the request's words its path, files and names contain, cut at `bound` lines; the rest listed by path only.
#[must_use]
pub fn map_text(go: &Go, root: &Path, request: &str, bound: usize, only: Option<&[String]>) -> String {
    let words = request_words(request);
    let mut ranked: Vec<(usize, String, Vec<String>)> = Vec::new();
    for pkg in packages(root).into_iter().filter(|p| only.is_none_or(|o| o.contains(p))) {
        let mut lines = Vec::new();
        let mut hay = pkg.to_lowercase();
        for f in go_files(root, &pkg) {
            let src = read(&root.join(&f)).unwrap_or_default();
            let names: Vec<String> = go.items(&src).iter().map(|i| format!("{} {}", go::word(i.kind), go::qual(i))).collect();
            hay.push(' ');
            hay.push_str(&f.to_lowercase());
            for n in &names {
                hay.push(' ');
                hay.push_str(&n.to_lowercase());
            }
            let short = f.rsplit('/').next().unwrap_or_default().to_owned();
            lines.push(format!("  - {short}: {}", if names.is_empty() { "(no package-level items)".to_owned() } else { names.join(", ") }));
        }
        let score = words.iter().filter(|w| hay.contains(w.as_str())).count();
        ranked.push((score, pkg, lines));
    }
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let mut out = String::from(
        "Every Go package of the repository, ranked by how many of the request's words its path, files and names \
         contain (the score); each with its files and package-level items. Cut at a bound; the rest is listed by path \
         at the end. Read any file yourself for more.\n\n",
    );
    let mut used = 0usize;
    let mut rest = Vec::new();
    for (score, pkg, lines) in ranked {
        let need = lines.len().saturating_add(1);
        if used.saturating_add(need) > bound {
            rest.push(pkg);
            continue;
        }
        out.push_str(&format!("- `{}` (score {score})\n", if pkg.is_empty() { "." } else { &pkg }));
        for l in lines {
            out.push_str(&l);
            out.push('\n');
        }
        used = used.saturating_add(need);
    }
    if !rest.is_empty() {
        out.push_str(&format!("\nNot shown above ({} packages): {}\n", rest.len(), rest.join(", ")));
    }
    out
}

/// The joins whose names a piece of code uses (for a found place: does it touch a join?).
#[must_use]
pub fn touches(go: &Go, code: &str, joins: &[JoinSpec]) -> Vec<String> {
    let ids: BTreeSet<String> = go.idents(code).into_iter().collect();
    joins
        .iter()
        .filter(|j| j.word != "file" && ids.contains(j.qual.rsplit('.').next().unwrap_or_default()))
        .map(|j| j.id.clone())
        .collect()
}

/// Visits `k` after the places it needs.
fn visit(k: &str, by: &BTreeMap<&str, &PlaceSpec>, seen: &mut BTreeSet<String>, done: &mut Vec<String>) {
    if !seen.insert(k.to_owned()) {
        return;
    }
    if let Some(p) = by.get(k) {
        for a in &p.after {
            visit(a, by, seen, done);
        }
    }
    if by.contains_key(k) {
        done.push(k.to_owned());
    }
}

/// Places in the order they are worked: places of doubtful joins first, then the plan's order, every place after
/// the places it needs (`after`); a cycle is broken at its first place in that order.
#[must_use]
pub fn order(places: &[PlaceSpec], doubtful_first: &BTreeSet<String>) -> Vec<String> {
    let mut seq: Vec<&PlaceSpec> = places.iter().collect();
    seq.sort_by_key(|p| !doubtful_first.contains(&p.key));
    let by: BTreeMap<&str, &PlaceSpec> = places.iter().map(|p| (p.key.as_str(), p)).collect();
    let mut done: Vec<String> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for p in seq {
        visit(&p.key, &by, &mut seen, &mut done);
    }
    done
}

/// The longest chain through `after` edges, by a weight per place: (the keys along it, its weight).
#[must_use]
pub fn longest_chain(places: &[PlaceSpec], weight: &BTreeMap<String, u64>) -> (Vec<String>, u64) {
    let keys = order(places, &BTreeSet::new());
    let by: BTreeMap<&str, &PlaceSpec> = places.iter().map(|p| (p.key.as_str(), p)).collect();
    let mut best: BTreeMap<String, (u64, Vec<String>)> = BTreeMap::new();
    for k in &keys {
        let w = weight.get(k).copied().unwrap_or(0);
        let before = by
            .get(k.as_str())
            .and_then(|p| p.after.iter().filter_map(|a| best.get(a)).max_by_key(|x| x.0).cloned())
            .unwrap_or_default();
        let mut path = before.1;
        path.push(k.clone());
        best.insert(k.clone(), (before.0.saturating_add(w), path));
    }
    best.into_values().max_by_key(|x| x.0).map(|(w, p)| (p, w)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("kit2-plan3-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&d).unwrap_or_default();
        d
    }

    fn join(id: &str, file: &str, item: &str, action: &str, text: &str) -> JoinSpec {
        let (word, qual) = item_of(item);
        JoinSpec {
            id: id.to_owned(),
            file: file.to_owned(),
            word,
            qual,
            action: action.to_owned(),
            text: text.to_owned(),
            stage: "first".to_owned(),
            boxes: vec!["b1".to_owned()],
            check: String::new(),
            doubtful: false,
            second_route: String::new(),
        }
    }

    #[test]
    fn a_plan_parses_and_its_references_are_checked() {
        let v = json!({
            "boxes": [{"id": "b1", "packages": ["a"], "what": "x"}, {"id": "b2", "packages": ["b"], "large": true}],
            "joins": [{"id": "j1", "file": "a/a.go", "item": "func Price", "action": "change", "text": "func Price(p string) int { return 0 }", "boxes": ["b1", "b2"]}],
            "rules": [{"join": "j1", "name": "Price", "boxes": []}],
            "places": [{"box": "b1", "file": "a/a.go", "item": "func Price"}, {"box": "b3", "file": "x.sql", "item": "", "after": ["a/a.go#Price"]}]
        });
        let (p, bad) = parse_plan(&v);
        assert!(bad.is_empty(), "{bad:?}");
        assert_eq!(p.joins.first().map(|j| (j.stage.as_str(), j.border())), Some(("first", true)));
        let probs = plan_problems(&p);
        assert!(probs.iter().any(|x| x.contains("box `b3`")), "{probs:?}");
        let (_, bad) = parse_plan(&json!({"joins": [{"id": "j2", "file": "../x.go", "item": "func A", "action": "add", "text": "x"}]}));
        assert!(!bad.is_empty());
        let mut base = p;
        let (delta, _) = parse_plan(&json!({"joins": [{"id": "j1", "file": "a/a.go", "item": "func Price", "action": "change", "text": "func Price() int { return 1 }", "boxes": ["b1"]}], "drop_places": ["x.sql"]}));
        let (changed, dropped) = merge(&mut base, &delta);
        assert_eq!((changed, dropped), (vec!["j1".to_owned()], Vec::<String>::new()));
        assert_eq!(base.places.len(), 1);
    }

    #[test]
    fn joins_apply_in_place_and_a_bad_one_is_refused() -> Result<(), String> {
        let go = Go::new()?;
        let d = dir("apply");
        write(&d.join("p/a.go"), "package p\n\nfunc Price() int {\n\treturn 1\n}\n\nconst (\n\tA = 1\n\tB = 2\n)\n")?;
        apply_join(&go, &d, &join("j1", "p/a.go", "func Price", "change", "func Price(s string) int {\n\treturn len(s)\n}"))?;
        apply_join(&go, &d, &join("j2", "p/a.go", "const B", "change", "B = 3"))?;
        apply_join(&go, &d, &join("j3", "p/a.go", "func New", "add", "func New() {}"))?;
        let t = read(&d.join("p/a.go"))?;
        assert!(t.contains("func Price(s string) int") && t.contains("\tB = 3") && t.contains("func New() {}"), "{t}");
        assert!(apply_join(&go, &d, &join("j4", "p/a.go", "func New", "add", "func New() {}")).is_err());
        assert!(apply_join(&go, &d, &join("j5", "p/a.go", "func Gone", "remove", "")).is_err());
        apply_join(&go, &d, &join("j6", "p/a.go", "func New", "remove", ""))?;
        assert!(!read(&d.join("p/a.go"))?.contains("func New"));
        let defs = seam_defs(&go, &d, &[join("j1", "p/a.go", "func Price", "change", "")])?;
        assert_eq!(defs.first().map(|x| x.signature.trim_end().to_owned()), Some("func Price(s string) int {".to_owned()));
        apply_join(&go, &d, &join("j8", "p/new.go", "func Other", "add", "func Other() {}"))?;
        assert!(read(&d.join("p/new.go"))?.starts_with("package p\n"));
        apply_join(&go, &d, &join("j9", "db/192.sql", "file", "add", "ALTER TABLE x;\n"))?;
        assert_eq!(read(&d.join("db/192.sql"))?, "ALTER TABLE x;\n");
        Ok(())
    }

    #[test]
    fn a_rule_lists_every_user_and_the_order_keeps_chains() -> Result<(), String> {
        let go = Go::new()?;
        let d = dir("users");
        write(&d.join("p/a.go"), "package p\n\nfunc Price() int { return 1 }\n\nfunc Use() int {\n\treturn Price() // Price\n}\n\nfunc Not() string { return \"Price\" }\n")?;
        write(&d.join("q/b.go"), "package q\n\nimport \"x/p\"\n\nvar V = p.Price()\n\nfunc W() { _ = p.Price }\n")?;
        let skip: BTreeSet<(String, String)> = [("p/a.go".to_owned(), "func Price".to_owned())].into_iter().collect();
        let u = users(&go, &d, &["p".to_owned(), "q".to_owned()], "Price", &skip);
        let names: Vec<&str> = u.iter().map(|x| x.qual.as_str()).collect();
        assert_eq!(names, vec!["Use", "V", "W"]);
        assert_eq!(packages(&d), vec!["p".to_owned(), "q".to_owned()]);
        let pl = |k: &str, after: &[&str]| PlaceSpec {
            key: k.to_owned(),
            file: String::new(),
            qual: k.to_owned(),
            box_id: "b".to_owned(),
            what: String::new(),
            after: after.iter().map(|x| (*x).to_owned()).collect(),
            source: String::new(),
        };
        let ps = vec![pl("c", &["b"]), pl("a", &[]), pl("b", &["a"]), pl("d", &[])];
        let doubt: BTreeSet<String> = ["d".to_owned()].into_iter().collect();
        assert_eq!(order(&ps, &doubt), vec!["d", "a", "b", "c"]);
        let w: BTreeMap<String, u64> = [("a", 1), ("b", 2), ("c", 3), ("d", 10)].iter().map(|(k, v)| ((*k).to_owned(), *v)).collect();
        assert_eq!(longest_chain(&ps, &w), (vec!["d".to_owned()], 10));
        let w2: BTreeMap<String, u64> = [("a", 4), ("b", 4), ("c", 4), ("d", 10)].iter().map(|(k, v)| ((*k).to_owned(), *v)).collect();
        assert_eq!(longest_chain(&ps, &w2).1, 12);
        let m = map_text(&go, &d, "the Price of things", 400, None);
        assert!(m.contains("`p` (score 1)"), "{m}");
        let only = map_text(&go, &d, "the Price of things", 400, Some(&["q".to_owned()]));
        assert!(only.contains("`q`") && !only.contains("`p`"), "{only}");
        let tj = touches(&go, "func X() { _ = Price() }", &[join("j1", "p/a.go", "func Price", "change", "x")]);
        assert_eq!(tj, vec!["j1".to_owned()]);
        Ok(())
    }

    #[test]
    fn a_removed_item_takes_its_doc_comment_and_a_dropped_join_its_rules() -> Result<(), String> {
        let go = Go::new()?;
        let d = std::env::temp_dir().join(format!("kit2-plan3-rm-{}", std::process::id()));
        std::fs::remove_dir_all(&d).unwrap_or_default();
        write(&d.join("p/a.go"), "package p\n\n// Keep stays.\nfunc Keep() {}\n\n// Old is going.\n// It has two lines.\nfunc Old() {}\n")?;
        apply_join(&go, &d, &join("j1", "p/a.go", "func Old", "remove", ""))?;
        let after = read(&d.join("p/a.go"))?;
        assert!(!after.contains("Old") && after.contains("// Keep stays."), "{after}");
        let mut base = Plan { joins: vec![join("j1", "p/a.go", "func Old", "remove", "")], ..Plan::default() };
        base.rules.push(RuleSpec { join: "j1".into(), name: "Old".into(), boxes: Vec::new(), what: String::new() });
        let (_, dropped) = merge(&mut base, &Plan { drop_joins: vec!["j1".into()], ..Plan::default() });
        assert_eq!(dropped, vec!["j1".to_owned()]);
        assert!(base.rules.is_empty() && base.joins.is_empty());
        Ok(())
    }
}
