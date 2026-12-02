//! The ledger of `tools/check-got.mjs` (point 5 of the graph-of-thoughts rule), ported for point 4 of the gate:
//! `loadGraph`, `writerState`, `checkGot` and `ledger`, with the same bytes for the same records. Read only; no node
//! is started (FM-09).
//!
//! Kept from the JavaScript: `Date.parse` through [`js::date_parse`] (so its differences: a time with no zone is read
//! as UTC, and V8's other forms give NaN), file times as Node's `mtimeMs` (`sec * 1e3 + nsec / 1e6`), string order by
//! UTF-16 units, `String(v)` of values. Differs: `JSON.stringify` of an object-valued `op` or `t` writes its keys in
//! `serde_json`'s order, and a `Set` of parents holding objects counts equal objects once.

use super::form::{read, split_lines};
use crate::shared::input;
use crate::shared::js;
use crate::shared::paths;
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const PLAN: &str = "GRAPH-PLAN.md";
const THOUGHTS: &str = "thoughts.jsonl";
const OPS: [&str; 3] = ["generate", "aggregate", "refine"];
const TOP: &str = "top session";

/// One line of `thoughts.jsonl` and its line number.
struct Rec {
    v: Value,
    line: usize,
}

impl Rec {
    fn get(&self, k: &str) -> Option<&Value> {
        self.v.get(k)
    }
    fn str(&self, k: &str) -> Option<&str> {
        self.get(k).and_then(Value::as_str)
    }
    /// `t.id` of a recorded thought (always a string there).
    fn id(&self) -> &str {
        self.str("id").unwrap_or_default()
    }
    fn at(&self) -> f64 {
        time(self.get("at"))
    }
}

/// `loadGraph(folder)`.
struct Graph {
    dir: PathBuf,
    plan: Option<f64>,
    thoughts: Vec<Rec>,
    scores: Vec<Rec>,
    keeps: Vec<Rec>,
    finals: Vec<Rec>,
    faults: Vec<String>,
}

/// A whole number as JavaScript's number.
fn num(x: i64) -> f64 {
    x.to_string().parse().unwrap_or(f64::NAN)
}

/// `Date.parse(s)` of a value (`NaN` for a missing one).
fn time(v: Option<&Value>) -> f64 {
    v.map_or(f64::NAN, |v| {
        js::date_parse(&js::to_string(v)).map_or(f64::NAN, num)
    })
}

/// `cmp(a, b)` on numbers: `<` and `>`, so `NaN` is equal to everything.
fn cmp_num(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

/// `x || 0` on a number.
fn or_zero(x: f64) -> f64 {
    if x.is_nan() { 0.0 } else { x }
}

/// Node's `statSync(p).mtimeMs`.
fn mtime_ms(p: &Path) -> Option<f64> {
    let d = fs::metadata(p)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?;
    let sec: f64 = d.as_secs().to_string().parse().ok()?;
    Some(sec * 1e3 + f64::from(d.subsec_nanos()) / 1e6)
}

/// '`' + `String(s)` + '`'; a missing value is `undefined`.
fn q(v: Option<&Value>) -> String {
    format!("`{}`", js::display(v))
}

fn qs(s: &str) -> String {
    format!("`{s}`")
}

/// `JSON.stringify(v)` in a template (`undefined` for a missing value); objects keep `serde_json`'s key order.
fn stringify(v: Option<&Value>) -> String {
    match v {
        None => "undefined".to_owned(),
        Some(Value::String(s)) => js::quote(s),
        Some(Value::Number(n)) => n
            .as_f64()
            .map_or_else(|| n.to_string(), js::number_to_string),
        Some(Value::Array(items)) => format!(
            "[{}]",
            items
                .iter()
                .map(|i| stringify(Some(i)))
                .collect::<Vec<_>>()
                .join(",")
        ),
        Some(other) => other.to_string(),
    }
}

fn load_graph(dir: &Path) -> Graph {
    let mut g = Graph {
        dir: dir.to_path_buf(),
        plan: None,
        thoughts: Vec::new(),
        scores: Vec::new(),
        keeps: Vec::new(),
        finals: Vec::new(),
        faults: Vec::new(),
    };
    let plan = dir.join(PLAN);
    if plan.exists() {
        g.plan = mtime_ms(&plan);
    }
    let Some(text) = read(&dir.join(THOUGHTS)) else {
        g.faults
            .push(format!("There is no {THOUGHTS} in the folder."));
        return g;
    };
    for (i, l) in split_lines(&text).into_iter().enumerate() {
        let line = i.saturating_add(1);
        if js::trim(l).is_empty() {
            continue;
        }
        let Some(o) = input::parse_text(l) else {
            g.faults
                .push(format!("Line {line} of {THOUGHTS} is not valid JSON."));
            continue;
        };
        if !(o.is_object() || o.is_array()) {
            g.faults
                .push(format!("Line {line} of {THOUGHTS} is not a record."));
            continue;
        }
        let rec = Rec { v: o, line };
        match rec.str("t") {
            Some("thought") => g.thoughts.push(rec),
            Some("score") => g.scores.push(rec),
            Some("keep") => g.keeps.push(rec),
            Some("final") => g.finals.push(rec),
            _ => g.faults.push(format!(
                "Line {line} of {THOUGHTS} has an unknown \"t\" ({}); the kinds are thought, score, keep, final.",
                stringify(rec.get("t"))
            )),
        }
    }
    g
}

/// check-got's `norm`: backslash runs made `/`, Git Bash's `/c/` made `c:/` at the start or after one of
/// `\s'"=(:`, lower case.
fn norm(raw: &str) -> String {
    let mut slashed = String::new();
    let mut prev_back = false;
    for c in raw.chars() {
        if c == '\\' {
            if !prev_back {
                slashed.push('/');
            }
            prev_back = true;
        } else {
            slashed.push(c);
            prev_back = false;
        }
    }
    let s: Vec<char> = slashed.chars().collect();
    let drive_at = |i: usize| {
        s.get(i) == Some(&'/')
            && s.get(i.saturating_add(1))
                .is_some_and(char::is_ascii_alphabetic)
            && s.get(i.saturating_add(2)) == Some(&'/')
    };
    let mut out = String::new();
    let mut i = 0usize;
    while let Some(&c) = s.get(i) {
        let lead = js::is_space(c) || matches!(c, '\'' | '"' | '=' | '(' | ':');
        let start = if i == 0 && drive_at(0) {
            Some(0)
        } else if lead && drive_at(i.saturating_add(1)) {
            out.push(c);
            Some(i.saturating_add(1))
        } else {
            None
        };
        if let Some(d) = start {
            out.extend(s.get(d.saturating_add(1)));
            out.push_str(":/");
            i = d.saturating_add(3);
        } else {
            out.push(c);
            i = i.saturating_add(1);
        }
    }
    out.to_lowercase()
}

/// `norm(p)` of a value: `String(p || '')`.
fn norm_value(p: Option<&Value>) -> String {
    norm(
        &p.filter(|v| js::truthy(v))
            .map(js::to_string)
            .unwrap_or_default(),
    )
}

/// Who wrote a thought.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Writer {
    Top,
    Verified(String),
    NoTranscript(String),
    NoWrite(String),
}

/// What the ledger reads from outside the folder: the root and the projects folder of the transcripts.
struct Ctx<'a> {
    root: &'a Path,
    projects: &'a Path,
    found: HashMap<String, Option<PathBuf>>,
}

impl Ctx<'_> {
    /// `findTranscript(pdir, id)`: the first session folder, in sorted order, holding `subagents/agent-<id>.jsonl`.
    fn transcript(&mut self, id: &str) -> Option<PathBuf> {
        if let Some(f) = self.found.get(id) {
            return f.clone();
        }
        let mut sess: Vec<String> = fs::read_dir(self.projects)
            .map(|es| {
                es.flatten()
                    .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        sess.sort_by(|a, b| js::cmp_utf16(a, b));
        let found = sess
            .iter()
            .map(|s| {
                self.projects
                    .join(s)
                    .join("subagents")
                    .join(format!("agent-{id}.jsonl"))
            })
            .find(|p| p.exists());
        self.found.insert(id.to_owned(), found.clone());
        found
    }

    /// `relative(root, abs)` when `abs` lies below the root (the only case the JavaScript uses).
    fn below_root(&self, abs: &Path) -> Option<String> {
        let a = paths::slashes(abs);
        let r = paths::slashes(self.root);
        let a_parts: Vec<&str> = a.split('/').filter(|x| !x.is_empty()).collect();
        let r_parts: Vec<&str> = r.split('/').filter(|x| !x.is_empty()).collect();
        let below = a_parts.len() > r_parts.len()
            && a_parts
                .iter()
                .zip(&r_parts)
                .all(|(x, y)| x.to_lowercase() == y.to_lowercase());
        below.then(|| a_parts.get(r_parts.len()..).unwrap_or_default().join("\\"))
    }

    /// `writerState(thought, dir, opts)`.
    fn writer(&mut self, t: &Rec, dir: &Path) -> Writer {
        let by = t
            .get("by")
            .filter(|v| js::truthy(v))
            .map(js::to_string)
            .unwrap_or_default();
        if by == TOP {
            return Writer::Top;
        }
        let id = by.strip_prefix("agent-").unwrap_or(&by).to_owned();
        let Some(tp) = self.transcript(&id) else {
            return Writer::NoTranscript(id);
        };
        let file = t
            .get("file")
            .filter(|v| js::truthy(v))
            .map(js::to_string)
            .unwrap_or_default();
        let abs = paths::resolve(dir, &[&file]);
        let first = norm(&paths::slashes(&abs));
        let mut targets = vec![first.clone()];
        if let Some(rel) = self.below_root(&abs) {
            targets.push(norm(&rel));
        }
        let text = read(&tp).unwrap_or_default();
        let ls: Vec<&str> = text.split('\n').collect();
        let mut want: Vec<Value> = Vec::new();
        for l in &ls {
            if !l.contains("\"tool_use\"") {
                continue;
            }
            let Some(o) = input::parse_text(l) else {
                continue;
            };
            for b in super::reads::blocks_of(&o) {
                let Some(inp) = b.get("input").filter(|v| js::truthy(v)) else {
                    continue;
                };
                if b.get("type").and_then(Value::as_str) != Some("tool_use") {
                    continue;
                }
                let name = b.get("name").and_then(Value::as_str).unwrap_or_default();
                let id = b.get("id").cloned().unwrap_or(Value::Null);
                if matches!(name, "Write" | "Edit" | "MultiEdit" | "NotebookEdit") {
                    let p = inp
                        .get("file_path")
                        .filter(|v| js::truthy(v))
                        .or_else(|| inp.get("notebook_path"));
                    if norm_value(p) == first {
                        want.push(id);
                    }
                } else if matches!(name, "Bash" | "PowerShell")
                    && let Some(cmd) = inp.get("command").and_then(Value::as_str)
                {
                    let c = norm(cmd);
                    if targets.iter().any(|t| c.contains(t.as_str()))
                        && super::text::write_word(&super::text::chars(cmd), false)
                    {
                        want.push(id);
                    }
                }
            }
        }
        if !want.is_empty() {
            for l in &ls {
                if !l.contains("\"tool_result\"") {
                    continue;
                }
                let Some(o) = input::parse_text(l) else {
                    continue;
                };
                let hit = super::reads::blocks_of(&o).iter().any(|b| {
                    b.get("type").and_then(Value::as_str) == Some("tool_result")
                        && want.contains(b.get("tool_use_id").unwrap_or(&Value::Null))
                        && b.get("is_error") != Some(&Value::Bool(true))
                });
                if hit {
                    return Writer::Verified(id);
                }
            }
        }
        Writer::NoWrite(id)
    }
}

/// `checkGot`'s result, as `ledger` uses it.
struct Checked {
    faults: Vec<String>,
    g: Graph,
    /// Indexes into `g.thoughts` of the recorded thoughts (the first of each id).
    thoughts: Vec<usize>,
    by_id: HashMap<String, usize>,
    /// Indexes into `g.scores` by thought id.
    scores_of: HashMap<String, Vec<usize>>,
    parts: Vec<String>,
}

/// `d && typeof d === 'object' ? d.thought : d`.
fn dropped_id(d: &Value) -> Option<&Value> {
    if d.is_object() || d.is_array() {
        d.get("thought")
    } else {
        Some(d)
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// `(k.kept || []).includes(id)`.
///
/// # Errors
/// The `TypeError` of a truthy `kept` that is neither an array nor a string.
fn kept_includes(kept: Option<&Value>, id: &str) -> Result<bool, String> {
    match kept {
        None => Ok(false),
        Some(v) if !js::truthy(v) => Ok(false),
        Some(Value::Array(a)) => Ok(a.iter().any(|x| x.as_str() == Some(id))),
        Some(Value::String(s)) => Ok(s.contains(id)),
        Some(_) => Err("(k.kept || []).includes is not a function".to_owned()),
    }
}

/// The record-form faults of one thought (point 3 of the rule).
fn thought_faults(
    t: &Rec,
    dir: &Path,
    by_id: &HashMap<String, usize>,
    owners: &mut HashMap<String, String>,
    faults: &mut Vec<String>,
) {
    let n = qs(t.id());
    let op = t.str("op").filter(|o| OPS.contains(o));
    if op.is_none() {
        faults.push(format!(
            "Thought {n} has op {}; it must be generate, aggregate or refine.",
            stringify(t.get("op"))
        ));
    }
    if t.str("part").is_none_or(str::is_empty) {
        faults.push(format!("Thought {n} has no \"part\"."));
    }
    match t.get("parents").and_then(Value::as_array) {
        None => faults.push(format!("Thought {n} has no \"parents\" list.")),
        Some(ps) => {
            if op == Some("generate") && !ps.is_empty() {
                faults.push(format!(
                    "Thought {n} is a generate with parents; only a generate has none."
                ));
            }
            if let Some(o) = op.filter(|o| *o != "generate" && ps.is_empty()) {
                let an = if o == "aggregate" { "an" } else { "a" };
                faults.push(format!("Thought {n} is {an} {o} with no parents."));
            }
            for p in ps {
                if !p.as_str().is_some_and(|s| by_id.contains_key(s)) {
                    faults.push(format!(
                        "Thought {n} names a parent {} that is not recorded.",
                        q(Some(p))
                    ));
                }
            }
        }
    }
    if t.str("by").is_none_or(|b| js::trim(b).is_empty()) {
        faults.push(format!(
            "Thought {n} has no \"by\" (the run that wrote it, or \"top session\")."
        ));
    }
    if t.at().is_nan() {
        faults.push(format!("Thought {n} has no readable \"at\" time."));
    }
    let Some(f) = t.str("file").filter(|f| !f.is_empty()) else {
        faults.push(format!("Thought {n} has no \"file\"."));
        return;
    };
    let abs = paths::resolve(dir, &[f]);
    let key = norm(&paths::slashes(&abs));
    if let Some(o) = owners.get(&key) {
        faults.push(format!(
            "Thoughts {} and {n} share the file {}; each thought needs its own.",
            qs(o),
            qs(f)
        ));
    } else {
        owners.insert(key, t.id().to_owned());
    }
    match fs::metadata(&abs)
        .ok()
        .filter(fs::Metadata::is_file)
        .map(|m| m.len())
    {
        None => faults.push(format!("Thought {n}: its file {} does not exist.", qs(f))),
        Some(0) => faults.push(format!("Thought {n}: its file {} is empty.", qs(f))),
        Some(_) => {}
    }
}

/// The score faults (point 3) and the scores by thought.
fn score_faults(
    g: &Graph,
    by_id: &HashMap<String, usize>,
    faults: &mut Vec<String>,
) -> HashMap<String, Vec<usize>> {
    let mut scores_of: HashMap<String, Vec<usize>> = HashMap::new();
    for (k, s) in g.scores.iter().enumerate() {
        let wh = format!("The score on line {}", s.line);
        let Some(tid) = s.str("thought").filter(|x| by_id.contains_key(*x)) else {
            faults.push(format!(
                "{wh} is of a thought {} that is not recorded.",
                q(s.get("thought"))
            ));
            continue;
        };
        if s.str("by").is_none_or(|b| js::trim(b).is_empty()) {
            faults.push(format!("{wh} has no \"by\"."));
        }
        if !s
            .get("levels")
            .and_then(Value::as_object)
            .is_some_and(|m| !m.is_empty())
        {
            faults.push(format!(
                "{wh} has no \"levels\" (a level per profile of the criteria sheet)."
            ));
        }
        let key_in = |key: &str| s.v.as_object().is_some_and(|m| m.contains_key(key));
        if !key_in("vetoes") {
            faults.push(format!("{wh} has no \"vetoes\"."));
        }
        if !key_in("entries") {
            faults.push(format!("{wh} has no \"entries\"."));
        }
        if s.at().is_nan() {
            faults.push(format!("{wh} has no readable \"at\" time."));
            continue;
        }
        scores_of.entry(tid.to_owned()).or_default().push(k);
    }
    scores_of
}

/// `checkGot(folder)`: the minimums of point 4, in the JavaScript's order.
fn check_got(dir: &Path) -> Result<Checked, String> {
    let g = load_graph(dir);
    let mut faults = g.faults.clone();
    let mut by_id: HashMap<String, usize> = HashMap::new();
    for (k, t) in g.thoughts.iter().enumerate() {
        let Some(id) = t.str("id").filter(|s| !s.is_empty()) else {
            faults.push(format!("Thought on line {} has no \"id\".", t.line));
            continue;
        };
        if by_id.contains_key(id) {
            faults.push(format!("Thought {} is recorded twice.", qs(id)));
            continue;
        }
        by_id.insert(id.to_owned(), k);
    }
    let thoughts: Vec<usize> = (0..g.thoughts.len())
        .filter(|k| {
            g.thoughts
                .get(*k)
                .and_then(|t| t.str("id"))
                .is_some_and(|id| by_id.get(id) == Some(k))
        })
        .collect();
    let recs: Vec<&Rec> = thoughts.iter().filter_map(|k| g.thoughts.get(*k)).collect();
    let mut owners: HashMap<String, String> = HashMap::new();
    for t in &recs {
        thought_faults(t, &g.dir, &by_id, &mut owners, &mut faults);
    }
    let scores_of = score_faults(&g, &by_id, &mut faults);
    let score_times = |id: &str| -> Vec<f64> {
        scores_of
            .get(id)
            .map(|ks| {
                ks.iter()
                    .filter_map(|k| g.scores.get(*k))
                    .map(Rec::at)
                    .collect()
            })
            .unwrap_or_default()
    };
    let scored_by = |id: &str, at: f64| score_times(id).iter().any(|s| *s <= at);
    let scored_after = |id: &str, at: f64| score_times(id).iter().any(|s| *s >= at);

    // 1. The plan is older than every thought.
    if let Some(plan) = g.plan {
        let mut late: Vec<&str> = recs
            .iter()
            .filter(|t| !t.at().is_nan() && t.at() <= plan)
            .map(|t| t.id())
            .collect();
        late.sort_by(|a, b| js::cmp_utf16(a, b));
        if !late.is_empty() {
            let names: Vec<String> = late.iter().map(|x| qs(x)).collect();
            faults.push(format!(
                "The plan is not older than every thought: it was last changed after {} {} written (by \"at\").",
                names.join(", "),
                if late.len() > 1 { "were" } else { "was" }
            ));
        }
        let mut oldest: Option<(f64, &str)> = None;
        for t in &recs {
            let Some(f) = t.str("file") else {
                continue;
            };
            let Some(m) = mtime_ms(&paths::resolve(&g.dir, &[f])) else {
                continue;
            };
            if oldest.is_none_or(|(o, _)| m < o) {
                oldest = Some((m, f));
            }
        }
        if let Some((_, f)) = oldest.filter(|(m, _)| *m <= plan) {
            faults.push(format!(
                "The plan is not older than every thought: its file was changed after the oldest thought file ({}).",
                qs(f)
            ));
        }
    } else {
        faults.push(format!(
            "There is no {PLAN}: the plan must be written before the first thought."
        ));
    }
    // 2 and 3. Parts and generated thoughts.
    let mut generated: Vec<(String, usize)> = Vec::new();
    for t in &recs {
        if t.str("op") == Some("generate")
            && let Some(p) = t.str("part").filter(|p| !p.is_empty())
        {
            match generated.iter_mut().find(|x| x.0 == p) {
                Some(x) => x.1 = x.1.saturating_add(1),
                None => generated.push((p.to_owned(), 1)),
            }
        }
    }
    let mut parts: Vec<String> = generated.iter().map(|x| x.0.clone()).collect();
    parts.sort_by(|a, b| js::cmp_utf16(a, b));
    if parts.len() < 2 {
        let verb = if parts.len() == 1 { " has" } else { "s have" };
        faults.push(format!(
            "Only {} part{verb} generated thoughts; at least two parts are needed.",
            parts.len()
        ));
    }
    for p in &parts {
        let n = generated.iter().find(|x| &x.0 == p).map_or(0, |x| x.1);
        if n < 3 {
            faults.push(format!(
                "Part {} has {n} generated thought{}; at least three are needed.",
                qs(p),
                plural(n)
            ));
        }
    }
    // 4. A score before a thought is kept, dropped or made a parent.
    for k in &g.keeps {
        let at = k.at();
        if at.is_nan() {
            faults.push(format!(
                "The selection on line {} has no readable \"at\" time.",
                k.line
            ));
            continue;
        }
        let kept = k.get("kept");
        let mut ids: Vec<Option<&Value>> = Vec::new();
        if let Some(a) = kept.and_then(Value::as_array) {
            ids.extend(a.iter().map(Some));
        }
        if let Some(a) = k.get("dropped").and_then(Value::as_array) {
            ids.extend(a.iter().map(dropped_id));
        }
        for id in ids {
            let Some(sid) = id
                .and_then(Value::as_str)
                .filter(|s| by_id.contains_key(*s))
            else {
                faults.push(format!(
                    "The selection of part {} names {}, which is not recorded.",
                    q(k.get("part")),
                    q(id)
                ));
                continue;
            };
            if !scored_by(sid, at) {
                let verb = if kept_includes(kept, sid)? {
                    "kept"
                } else {
                    "dropped"
                };
                faults.push(format!(
                    "{} is {verb} in part {} without a score before the selection.",
                    qs(sid),
                    q(k.get("part"))
                ));
            }
        }
    }
    for t in &recs {
        let at = t.at();
        let Some(ps) = t
            .get("parents")
            .and_then(Value::as_array)
            .filter(|_| !at.is_nan())
        else {
            continue;
        };
        for p in ps
            .iter()
            .filter_map(Value::as_str)
            .filter(|p| by_id.contains_key(*p))
        {
            if !scored_by(p, at) {
                faults.push(format!(
                    "{} is a parent of {} without a score before {} was written.",
                    qs(p),
                    qs(t.id()),
                    qs(t.id())
                ));
            }
        }
    }
    // 5. Selections.
    for p in &parts {
        if !g.keeps.iter().any(|k| k.str("part") == Some(p.as_str())) {
            faults.push(format!(
                "Part {} has no selection (a \"keep\" record).",
                qs(p)
            ));
        }
    }
    for k in &g.keeps {
        let Some(kept) = k.get("kept").and_then(Value::as_array) else {
            faults.push(format!(
                "The selection on line {} has no \"kept\" list.",
                k.line
            ));
            continue;
        };
        let why = k.str("why").map(js::trim).unwrap_or_default();
        if kept.len() < 2 && why.is_empty() {
            faults.push(format!(
                "The selection of part {} keeps {} thought{} and does not say why only one could be kept (a \"why\" field).",
                q(k.get("part")),
                kept.len(),
                plural(kept.len())
            ));
        }
        let Some(ds) = k.get("dropped").and_then(Value::as_array) else {
            faults.push(format!(
                "The selection of part {} has no \"dropped\" list (it may be empty).",
                q(k.get("part"))
            ));
            continue;
        };
        for d in ds {
            let reason = (d.is_object() || d.is_array())
                && d.get("reason")
                    .and_then(Value::as_str)
                    .is_some_and(|r| !js::trim(r).is_empty());
            if !reason {
                faults.push(format!(
                    "{}, dropped in part {}, has no reason.",
                    q(dropped_id(d)),
                    q(k.get("part"))
                ));
            }
        }
    }
    // 6. Three scored aggregates with different sets of parents.
    let mut sets: Vec<String> = Vec::new();
    for t in &recs {
        if t.str("op") != Some("aggregate") {
            continue;
        }
        let Some(ps) = t.get("parents").and_then(Value::as_array) else {
            continue;
        };
        let mut uniq: Vec<&Value> = Vec::new();
        for p in ps {
            if !uniq.contains(&p) {
                uniq.push(p);
            }
        }
        if uniq.len() >= 2 && scores_of.get(t.id()).is_some_and(|v| !v.is_empty()) {
            let mut texts: Vec<String> = uniq
                .iter()
                .map(|v| {
                    if v.is_null() {
                        String::new()
                    } else {
                        js::to_string(v)
                    }
                })
                .collect();
            texts.sort_by(|a, b| js::cmp_utf16(a, b));
            let key = texts.join("\u{0}");
            if !sets.contains(&key) {
                sets.push(key);
            }
        }
    }
    if sets.len() < 3 {
        let (is, s) = if sets.len() == 1 {
            ("is", "")
        } else {
            ("are", "s")
        };
        faults.push(format!(
            "There {is} {} scored aggregate{s} with different sets of parents (each combining at least two thoughts); at least three are needed.",
            sets.len()
        ));
    }
    // 7. A refine of an aggregate, scored after it.
    let refines: Vec<&&Rec> = recs
        .iter()
        .filter(|t| {
            t.str("op") == Some("refine")
                && t.get("parents")
                    .and_then(Value::as_array)
                    .is_some_and(|ps| {
                        ps.iter().filter_map(Value::as_str).any(|p| {
                            by_id
                                .get(p)
                                .and_then(|k| g.thoughts.get(*k))
                                .is_some_and(|x| x.str("op") == Some("aggregate"))
                        })
                    })
        })
        .collect();
    if refines.is_empty() {
        faults.push("There is no refine whose parent is an aggregate.".to_owned());
    } else if !refines
        .iter()
        .any(|r| !r.at().is_nan() && scored_after(r.id(), r.at()))
    {
        faults.push("No refine of an aggregate has a score made after it was written.".to_owned());
    }
    // 8. The final thought.
    match g.finals.as_slice() {
        [] => {
            faults.push("There is no final record ({\"t\":\"final\",\"thought\":...}).".to_owned())
        }
        [f] => match f
            .str("thought")
            .and_then(|x| by_id.get(x))
            .and_then(|k| g.thoughts.get(*k))
        {
            None => faults.push(format!(
                "The final thought {} is not recorded.",
                q(f.get("thought"))
            )),
            Some(t) if !matches!(t.str("op"), Some("aggregate" | "refine")) => {
                let what = if t.str("op") == Some("generate") {
                    "a generate".to_owned()
                } else {
                    stringify(t.get("op"))
                };
                faults.push(format!(
                    "The final thought {} is {what}; it must be an aggregate or a refine.",
                    qs(t.id())
                ));
            }
            Some(_) => {}
        },
        many => faults.push(format!(
            "There are {} final records; there must be one.",
            many.len()
        )),
    }
    Ok(Checked {
        faults,
        g,
        thoughts,
        by_id,
        scores_of,
        parts,
    })
}

/// check-got's `fmt(v)`.
fn fmt(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => "none".to_owned(),
        Some(Value::Array(items)) if items.is_empty() => "none".to_owned(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|i| fmt(Some(i)))
            .collect::<Vec<_>>()
            .join("; "),
        Some(Value::Object(m)) if m.is_empty() => "none".to_owned(),
        Some(Value::Object(m)) => {
            let mut ks: Vec<&String> = m.keys().collect();
            ks.sort_by(|a, b| js::cmp_utf16(a, b));
            ks.iter()
                .map(|k| format!("{k}={}", fmt(m.get(k.as_str()))))
                .collect::<Vec<_>>()
                .join(", ")
        }
        Some(other) => {
            let text = js::to_string(other);
            let words: Vec<&str> = super::text::split_ws(js::trim(&text))
                .into_iter()
                .filter(|w| !w.is_empty())
                .collect();
            let s = words.join(" ");
            if s.is_empty() { "none".to_owned() } else { s }
        }
    }
}

/// The ledger's text for one checked graph.
struct Writeup<'a> {
    r: &'a Checked,
    writers: Vec<(String, Writer)>,
}

impl Writeup<'_> {
    fn who(&self, t: &Rec) -> String {
        match self.writers.iter().find(|w| w.0 == t.id()).map(|w| &w.1) {
            Some(Writer::Top) | None => {
                "written by the top session (cannot be confirmed)".to_owned()
            }
            Some(Writer::Verified(id)) => format!("written by run {}: confirmed", qs(id)),
            Some(Writer::NoTranscript(id) | Writer::NoWrite(id)) => {
                format!("written by run {}: not confirmed", qs(id))
            }
        }
    }

    fn score_lines(&self, t: &Rec) -> Vec<String> {
        let g = &self.r.g;
        let mut ss: Vec<&Rec> = self
            .r
            .scores_of
            .get(t.id())
            .map(|ks| ks.iter().filter_map(|k| g.scores.get(*k)).collect())
            .unwrap_or_default();
        if ss.is_empty() {
            return vec!["  - not scored".to_owned()];
        }
        ss.sort_by(|a, b| {
            cmp_num(a.at(), b.at())
                .then_with(|| js::cmp_utf16(&js::display(a.get("by")), &js::display(b.get("by"))))
                .then_with(|| a.line.cmp(&b.line))
        });
        ss.iter()
            .map(|s| {
                format!(
                    "  - scored by {}: levels {}; vetoes: {}; entries: {}",
                    qs(&fmt(s.get("by"))),
                    fmt(s.get("levels")),
                    fmt(s.get("vetoes")),
                    fmt(s.get("entries"))
                )
            })
            .collect()
    }

    fn item(&self, t: &Rec) -> Vec<String> {
        let ps = t
            .get("parents")
            .and_then(Value::as_array)
            .filter(|p| !p.is_empty())
            .map(|p| {
                let names: Vec<String> = p.iter().map(|x| q(Some(x))).collect();
                format!(", parents {}", names.join(", "))
            })
            .unwrap_or_default();
        let part = if t.str("op") == Some("generate") {
            String::new()
        } else {
            format!(", part {}", qs(&fmt(t.get("part"))))
        };
        let mut v = vec![format!(
            "- {} (file {}{part}{ps}), {}",
            qs(t.id()),
            qs(&fmt(t.get("file"))),
            self.who(t)
        )];
        v.extend(self.score_lines(t));
        v
    }

    fn selection(k: &Rec, number: Option<usize>, out: &mut Vec<String>) {
        let kept = k
            .get("kept")
            .and_then(Value::as_array)
            .filter(|a| !a.is_empty())
            .map_or_else(
                || "none".to_owned(),
                |a| a.iter().map(|x| q(Some(x))).collect::<Vec<_>>().join(", "),
            );
        let why = k
            .get("why")
            .filter(|w| w.as_str().is_some_and(|s| !js::trim(s).is_empty()))
            .map(|w| format!(" Why only one: {}", fmt(Some(w))))
            .unwrap_or_default();
        let num_text = number.map(|n| format!(" {n}")).unwrap_or_default();
        out.push(String::new());
        out.push(format!("Selection{num_text}: kept {kept}.{why}"));
        let ds = k
            .get("dropped")
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        if ds.is_empty() {
            out.push("Dropped: none.".to_owned());
            return;
        }
        out.push("Dropped:".to_owned());
        for d in ds {
            if d.is_object() || d.is_array() {
                out.push(format!(
                    "- {}: {}",
                    qs(&fmt(d.get("thought"))),
                    fmt(d.get("reason"))
                ));
            } else {
                out.push(format!("- {}: no reason given", qs(&fmt(Some(d)))));
            }
        }
    }
}

/// `ledger(folder, { root })`: the ledger as markdown, ending with a line feed.
///
/// # Errors
/// The message of the JavaScript's exception.
pub fn ledger(folder: &Path, root: &Path, projects: &Path) -> Result<String, String> {
    let r = check_got(&paths::normalize(folder))?;
    let g = &r.g;
    let mut ctx = Ctx {
        root,
        projects,
        found: HashMap::new(),
    };
    let mut out: Vec<String> = Vec::new();
    if r.faults.is_empty() {
        out.push("Every minimum is met.".to_owned());
    } else {
        out.push("Minimums not met:".to_owned());
        out.push(String::new());
        out.extend(r.faults.iter().map(|f| format!("- {f}")));
    }
    let recs: Vec<&Rec> = r
        .thoughts
        .iter()
        .filter_map(|k| g.thoughts.get(*k))
        .collect();
    let order = |a: &&Rec, b: &&Rec| {
        cmp_num(or_zero(a.at()), or_zero(b.at())).then_with(|| js::cmp_utf16(a.id(), b.id()))
    };
    let mut by_name = recs.clone();
    by_name.sort_by(|a, b| js::cmp_utf16(a.id(), b.id()));
    let writers: Vec<(String, Writer)> = by_name
        .iter()
        .map(|t| (t.id().to_owned(), ctx.writer(t, &g.dir)))
        .collect();
    let w = Writeup { r: &r, writers };
    let mut parts: Vec<String> = r.parts.clone();
    for k in &g.keeps {
        if let Some(p) = k.str("part").filter(|p| !p.is_empty())
            && !parts.iter().any(|x| x == p)
        {
            parts.push(p.to_owned());
        }
    }
    parts.sort_by(|a, b| js::cmp_utf16(a, b));
    for p in &parts {
        out.extend([
            String::new(),
            format!("### Part {}", qs(p)),
            String::new(),
            "Generated:".to_owned(),
            String::new(),
        ]);
        let mut gs: Vec<&Rec> = recs
            .iter()
            .copied()
            .filter(|t| t.str("op") == Some("generate") && t.str("part") == Some(p.as_str()))
            .collect();
        gs.sort_by(order);
        if gs.is_empty() {
            out.push("- none".to_owned());
        }
        for t in gs {
            out.extend(w.item(t));
        }
        let mut ks: Vec<&Rec> = g
            .keeps
            .iter()
            .filter(|k| k.str("part") == Some(p.as_str()))
            .collect();
        ks.sort_by(|a, b| cmp_num(a.at(), b.at()).then_with(|| a.line.cmp(&b.line)));
        if ks.is_empty() {
            out.push(String::new());
            out.push("No selection.".to_owned());
        }
        let many = ks.len() > 1;
        for (i, k) in ks.iter().enumerate() {
            Writeup::selection(k, many.then(|| i.saturating_add(1)), &mut out);
        }
    }
    for (title, op) in [("Aggregates", "aggregate"), ("Refinements", "refine")] {
        out.extend([String::new(), format!("### {title}"), String::new()]);
        let mut ts: Vec<&Rec> = recs
            .iter()
            .copied()
            .filter(|t| t.str("op") == Some(op))
            .collect();
        ts.sort_by(order);
        if ts.is_empty() {
            out.push("- none".to_owned());
        }
        for t in ts {
            out.extend(w.item(t));
        }
    }
    let mut other: Vec<&Rec> = recs
        .iter()
        .copied()
        .filter(|t| !t.str("op").is_some_and(|o| OPS.contains(&o)))
        .collect();
    other.sort_by(order);
    if !other.is_empty() {
        out.extend([
            String::new(),
            "### Thoughts with an unknown op".to_owned(),
            String::new(),
        ]);
        for t in other {
            out.extend(w.item(t));
        }
    }
    out.extend([String::new(), "### Final thought".to_owned(), String::new()]);
    let one = match g.finals.as_slice() {
        [f] => f
            .str("thought")
            .and_then(|x| r.by_id.get(x))
            .and_then(|k| g.thoughts.get(*k)),
        _ => None,
    };
    if let Some(f) = one {
        out.push(format!(
            "- {} ({}, file {})",
            qs(f.id()),
            fmt(f.get("op")),
            qs(&fmt(f.get("file")))
        ));
    } else if g.finals.is_empty() {
        out.push("- none recorded".to_owned());
    } else {
        out.extend(
            g.finals
                .iter()
                .map(|f| format!("- {}", qs(&fmt(f.get("thought"))))),
        );
    }
    out.extend([
        String::new(),
        "### Writers not confirmed".to_owned(),
        String::new(),
    ]);
    let un: Vec<&(String, Writer)> = w
        .writers
        .iter()
        .filter(|x| !matches!(x.1, Writer::Verified(_)))
        .collect();
    if un.is_empty() {
        out.push("- none".to_owned());
    }
    for (id, state) in un {
        let file = r
            .by_id
            .get(id)
            .and_then(|k| g.thoughts.get(*k))
            .map(|t| fmt(t.get("file")))
            .unwrap_or_default();
        let text = match state {
            Writer::Top | Writer::Verified(_) => "by the top session; never confirmed".to_owned(),
            Writer::NoTranscript(run) => {
                format!(
                    "by run {}; no transcript agent-{run}.jsonl was found",
                    qs(run)
                )
            }
            Writer::NoWrite(run) => format!(
                "by run {}; its transcript holds no write to {}",
                qs(run),
                qs(&file)
            ),
        };
        out.push(format!("- {}: {text}", qs(id)));
    }
    Ok(out.join("\n") + "\n")
}
