//! The pipeline on one job: section 4's twelve sentences, in order.
//!
//! 1. Licences for every place, by a program (D114; `map3`).
//! 2. A wide, cheap scan: one small request per candidate, all at once, on the cheapest model; "what else?" repeats
//!    until a pass names nothing new (`3-R-reading`).
//! 3. One head on the strongest model writes the template; a program checks it: every name resolves, and the new
//!    signatures build as stubs against their users (D113). The users of a changed name are places of their own.
//! 4. Every place is written by one request with no tools that holds nothing (D111; `req3`), from the prefix tree
//!    (D112: form, conventions, request, template; the area's list), its place last.
//! 5. All places of a generation at once against one fixed snapshot; the template is closed while they run.
//! 6. A counted row of looks: programs at the place, the tests that reach it (`bench3`), then one model that sees the
//!    request, the template and the change only, counted only when it has caught a planted fault in this job
//!    (`plant3`). A failed change is thrown away and made again, twice at most (the second time on the strongest
//!    model).
//! 7. Variants where a kind's measured pass share is low (D117), only while the meter is slack.
//! 8. A lap per request: a late worker gets a second start by itself (D115), only while the meter is slack.
//! 9. Accepted changes put together in any order; the whole check is the only join; a fault is traced, else found by
//!    splitting; a spare is swapped in before anything is written again (D118).
//! 10. Needs: text widens the place's tail and it runs again; a need for the template waits for the round's end and
//!     makes the next generation, in which only the places it touches run again (at most three generations).
//! 11. One program sets the pace at the active limit (the meter, the check slots, the one head; D120).
//! 12. Floors before the writing (D122); the hand-back printed from the kept facts (D121); the person's files change
//!     once, at the end, after the whole check passed on exactly that result, the earlier state kept.
//!
//! The limiting cases (D124) are told at the scan and written in the hand-back: a small job (few places, one area)
//! and a codebase whose tests are absent (no look by tests can be bought there).

use crate::bench3::{Bench, Looked, Tests, area_of, splice};
use crate::check::{clone_dir, remove};
use crate::check4::Ctx;
use crate::config::Config;
use crate::dispatch4::{Halt, SharedCap};
use crate::gosort::safe;
use crate::job4::Lang;
use crate::lang4::Code;
use crate::map3::{self, Map};
use crate::memory4;
use crate::plant3;
use crate::req3::{self, Ask, Got, Meter, Room};
use crate::unit3::{charge, job_facts, jobs_cfg, slots};
use crate::util::{Res, Rng, append_jsonl, f, jsonl, now, read, tree_hash, uuid, write, write_json};
use crate::work3::{self, Answer, WORKER_FORM};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The scanner's form (D114: "touched? how? what else?").
const SCAN_FORM: &str = "You are one scanner of a program. You are shown a request for a change to a Go codebase and one \
place of that codebase (a function, method, type, constant or variable) with the signatures around it. Say whether \
writing the request's change will touch this place. When you are not sure, say yes: a place wrongly left out costs \
more than one wrongly kept.

Answer in exactly this form, and nothing else:
TOUCHED: yes or no
HOW: one or two sentences: what changes here, or why nothing does
ELSE:
the exact Go names of other places this change will also need, one per line, or the word none";

/// The head's form (D113).
const HEAD_FORM: &str = "You are the one head of a program that writes a change to a Go codebase. Many workers will \
then each write one place at once, each from one request with no tools, seeing only your template, the request, \
the signatures around its place and its place's text. They cannot talk to each other. So the template must hold \
everything that more than one place must agree on (new or changed signatures, types and their fields, constants, \
names, conventions, which place does what), and nothing else. You do not write the places.

Write the template as entries, then list the places to write. The form, exactly:

ENTRY: t1
KIND: signature | type | const | var | removed | convention
FILE: the file it lives in, from the repository root (for a convention: -)
PLACES: the ids of the places it bears on, separated by spaces
<<<TEXT
for a signature: the exact Go function or method header, from `func` to the opening brace
for a type, const or var: the whole Go declaration
for removed: the word and name of the item to remove, e.g. func OldName or type Old
for a convention: the rule in one or two sentences
TEXT>>>

(more entries)

PLACE: the id of an existing place to write in this round (one line each)
NEW: file#func Name   (a place that does not exist yet; its signature must be an entry)
ORDER: id-a -> id-b   (only where b truly needs the body a writes)
DROP: id   (a scanned place that needs no change)

Ids look like `path/to/file.go#func Name` or `path/to/file.go#func Type.Method` or `path/to/file.go#type Name`, \
exactly as given. Types, constants and variables in entries are written by the program from your text, so do not \
also list them as PLACE. A program builds your signatures as stubs against the code that uses them and sends you \
any error.";

/// The model look's form (D116's third look).
pub(crate) const LOOK_FORM: &str = "You review one change to one place of a Go codebase, made for a request. A program has already \
checked that it parses, builds and passes the tests that reach it. You see the request, the template the change must \
follow, and the place before and after. You did not write it. Look for what those checks do not test: behaviour the \
request asks for that the change does not do; behaviour it changes that the request does not ask for; disagreement \
with the template; values, names or messages it makes up; a wrong comparison, sign, number or dropped error check.

Answer in exactly this form, and nothing else:
VERDICT: pass or fault
FAULTS:
one line per fault: what is wrong, and where; or the word none";

/// One place of a run.
#[derive(Debug, Clone)]
struct P {
    id: String,
    file: String,
    area: String,
    word: String,
    qual: String,
    new: bool,
    /// The text a worker is shown (the parent's, or the last accepted).
    current: String,
    /// The tests that reach it, by package folder.
    tests: BTreeMap<String, Vec<String>>,
    /// What the scan said.
    how: String,
}

impl P {
    fn kind(&self) -> String {
        format!("{} {}", if self.word == "func" && self.qual.contains('.') { "method" } else { self.word.as_str() }, if self.new { "new" } else { "changed" })
    }
}

/// One template entry.
#[derive(Debug, Clone, Default)]
struct Entry {
    id: String,
    kind: String,
    file: String,
    places: Vec<String>,
    text: String,
}

/// The template of a generation.
#[derive(Debug, Clone, Default)]
struct Template {
    entries: Vec<Entry>,
    places: Vec<String>,
    new: Vec<String>,
    order: Vec<(String, String)>,
    drop: Vec<String>,
}

/// Reads the head's answer.
fn parse_template(text: &str) -> (Template, Vec<String>) {
    let mut t = Template::default();
    let mut problems = Vec::new();
    let mut rest = text;
    while let Some(pos) = rest.find("ENTRY:") {
        let block = rest.get(pos..).unwrap_or_default();
        let head = block.split("<<<TEXT").next().unwrap_or_default();
        let field = |k: &str| head.lines().find_map(|l| l.trim().strip_prefix(k)).map(|v| v.trim().to_owned()).unwrap_or_default();
        let body = block.split_once("<<<TEXT").and_then(|(_, b)| b.split_once("TEXT>>>")).map(|(b, _)| b.trim_matches('\n').to_owned());
        let Some(body) = body else {
            problems.push(format!("entry `{}` has no text between the markers", field("ENTRY:")));
            break;
        };
        t.entries.push(Entry {
            id: field("ENTRY:"),
            kind: field("KIND:").to_lowercase(),
            file: field("FILE:"),
            // An entry that bears on no place may say so with `-` or `none` (NOTES.md item 28).
            places: field("PLACES:").split_whitespace().filter(|w| !matches!(w.to_lowercase().as_str(), "-" | "none" | "—")).map(str::to_owned).collect(),
            text: body,
        });
        rest = block.split_once("TEXT>>>").map(|(_, r)| r).unwrap_or_default();
    }
    // Ids hold one space (`file#func Name`): PLACES lists them space-separated, so pairs are joined back.
    for e in &mut t.entries {
        let mut ids = Vec::new();
        let mut it = e.places.iter();
        while let Some(a) = it.next() {
            if a.contains('#') && !a.contains(' ') {
                if let Some(b) = it.next() {
                    ids.push(format!("{a} {b}"));
                }
            } else {
                ids.push(a.clone());
            }
        }
        e.places = ids;
    }
    for l in rest.lines().chain(text.lines().filter(|l| l.starts_with("PLACE:") || l.starts_with("NEW:") || l.starts_with("ORDER:") || l.starts_with("DROP:"))) {
        let l = l.trim();
        if let Some(v) = l.strip_prefix("PLACE:") {
            push_unique(&mut t.places, v.trim().trim_matches('`'));
        } else if let Some(v) = l.strip_prefix("NEW:") {
            push_unique(&mut t.new, v.trim().trim_matches('`'));
        } else if let Some(v) = l.strip_prefix("DROP:") {
            push_unique(&mut t.drop, v.trim().trim_matches('`'));
        } else if let Some(v) = l.strip_prefix("ORDER:")
            && let Some((a, b)) = v.split_once("->")
        {
            let pair = (a.trim().trim_matches('`').to_owned(), b.trim().trim_matches('`').to_owned());
            if !t.order.contains(&pair) {
                t.order.push(pair);
            }
        }
    }
    if t.entries.is_empty() && t.places.is_empty() && t.new.is_empty() {
        problems.push("no ENTRY, PLACE or NEW line".to_owned());
    }
    (t, problems)
}

fn push_unique(v: &mut Vec<String>, x: &str) {
    if !x.is_empty() && !v.iter().any(|y| y == x) {
        v.push(x.to_owned());
    }
}

/// The template as workers read it.
fn render(t: &Template) -> String {
    let mut s = String::new();
    for e in &t.entries {
        s.push_str(&format!("{} [{}] in `{}`; bears on: {}\n```go\n{}\n```\n", e.id, e.kind, e.file, if e.places.is_empty() { "-".to_owned() } else { e.places.join(", ") }, e.text));
    }
    if !t.order.is_empty() {
        s.push_str("Order of true dependence: ");
        s.push_str(&t.order.iter().map(|(a, b)| format!("{a} -> {b}")).collect::<Vec<_>>().join("; "));
        s.push('\n');
    }
    if s.is_empty() { "(empty: no shared decision)".to_owned() } else { s }
}

/// The run's state that every thread reads.
struct Run<'a> {
    cfg: &'a Config,
    id: String,
    tag: String,
    out: PathBuf,
    scratch: PathBuf,
    code: Code,
    map: Map,
    fixed: PathBuf,
    request: String,
    conventions: String,
    bench: Bench,
    ctx: Ctx,
    meter: Meter,
    cap: SharedCap,
    facts: Mutex<()>,
    rng: Mutex<Rng>,
    /// Planted faults sent to the model look in this job, and how many it caught.
    planted: Mutex<(u64, u64)>,
    /// Request times so far, by model (for the lap).
    times: Mutex<BTreeMap<String, Vec<u64>>>,
    shares: BTreeMap<(String, String), (f64, u64)>,
    tests_absent: bool,
    /// A copy of the job's Go build cache for the program's own builds (the stub build, the result's format and
    /// import fixes), so the job's starting cache is never written.
    work_cache: PathBuf,
}

impl Run<'_> {
    /// Keeps one fact (D121).
    fn fact(&self, kind: &str, v: Value) {
        let mut r = json!({"t": now(), "kind": kind});
        if let (Some(o), Value::Object(x)) = (r.as_object_mut(), v) {
            o.extend(x);
        }
        if let Ok(_g) = self.facts.lock() {
            append_jsonl(&self.out.join("facts.jsonl"), &r).unwrap_or_default();
        }
    }

    fn streams(&self) -> PathBuf {
        self.out.join("streams")
    }

    /// The lap of a request on `model` (D115): three times the median of this job's requests on it so far, or of the
    /// unit test's, once three are known (`3-lap`).
    fn lap(&self, model: &str) -> Option<u64> {
        let v = self.times.lock().ok()?.get(model).cloned().unwrap_or_default();
        if v.len() < 3 {
            return None;
        }
        let mut v = v;
        v.sort_unstable();
        v.get(v.len().checked_div(2).unwrap_or(0)).map(|m| m.saturating_mul(3).max(30_000))
    }

    fn note_time(&self, g: &Got) {
        if g.refused.is_none()
            && let Ok(mut t) = self.times.lock()
        {
            t.entry(g.model.clone()).or_default().push(g.ms);
        }
    }

    /// The model for a kind of place (D122's cascade): the cheapest whose measured share among told places is within
    /// 0.05 of the strongest measured one, from the unit test; the write model when nothing is measured
    /// (`3-cascade`).
    fn model_for(&self, kind: &str) -> String {
        let write = self.cfg.v.pointer("/models/write").and_then(Value::as_str).unwrap_or("claude-sonnet-5-5").to_owned();
        let order = ["claude-haiku-5-5", "claude-sonnet-5-5", "claude-opus-5-5"];
        let best = order.iter().filter_map(|m| self.shares.get(&((*m).to_owned(), kind.to_owned())).filter(|x| x.1 >= 3).map(|x| x.0)).fold(f64::NAN, f64::max);
        if best.is_nan() {
            return write;
        }
        for m in order {
            if let Some((q, n)) = self.shares.get(&(m.to_owned(), kind.to_owned()))
                && *n >= 3
                && *q >= best - 0.05
            {
                return m.to_owned();
            }
        }
        write
    }

    /// How many variants for a kind (D117): M with 1 - (1 - q)^M at least 0.9, at most 3; 1 when q is not known or
    /// the meter is not slack (`3-variants`).
    fn variants(&self, model: &str, kind: &str) -> usize {
        if self.meter.room(self.cfg) != Room::Slack {
            return 1;
        }
        let Some((q, n)) = self.shares.get(&(model.to_owned(), kind.to_owned())) else { return 1 };
        if *n < 3 || *q >= 0.9 || *q <= 0.0 {
            return 1;
        }
        let m = (0.1f64.ln() / (1.0 - q).ln()).ceil();
        if m >= 3.0 { 3 } else if m >= 2.0 { 2 } else { 1 }
    }
}

/// First-try shares among told places from the unit test's rows, per (model, kind).
fn unit_shares(cfg: &Config) -> BTreeMap<(String, String), (f64, u64)> {
    let rows = jsonl(&cfg.out("unit/rows.jsonl"));
    let told: BTreeSet<String> = rows
        .iter()
        .filter(|r| r.get("arm").and_then(Value::as_str) == Some("control") && r.get("passed").and_then(Value::as_bool) == Some(false))
        .map(|r| format!("{}|{}", r.get("job").and_then(Value::as_str).unwrap_or_default(), r.get("place").and_then(Value::as_str).unwrap_or_default()))
        .collect();
    let mut acc: BTreeMap<(String, String), (u64, u64)> = BTreeMap::new();
    for r in rows.iter().filter(|r| r.get("arm").and_then(Value::as_str) == Some("one") && r.get("attempt").and_then(Value::as_u64) == Some(1)) {
        let key = format!("{}|{}", r.get("job").and_then(Value::as_str).unwrap_or_default(), r.get("place").and_then(Value::as_str).unwrap_or_default());
        if !told.contains(&key) {
            continue;
        }
        let k = (r.get("model").and_then(Value::as_str).unwrap_or_default().to_owned(), r.get("kind").and_then(Value::as_str).unwrap_or_default().to_owned());
        let e = acc.entry(k).or_insert((0, 0));
        e.1 = e.1.saturating_add(1);
        if r.get("passed").and_then(Value::as_bool) == Some(true) {
            e.0 = e.0.saturating_add(1);
        }
    }
    acc.into_iter().map(|(k, (p, n))| (k, (if n == 0 { 0.0 } else { f(p) / f(n) }, n))).collect()
}

/// A file's package clause name for a new file in `area`.
fn package_for(map: &Map, area: &str) -> String {
    map.pkg_name.get(area).cloned().unwrap_or_else(|| area.rsplit('/').next().unwrap_or("main").replace('-', "_"))
}

/// Puts `text` as the item (word, qual) of `file` in `dir`: replaces it, appends it, or makes the file.
fn put(code: &Code, map: &Map, dir: &Path, file: &str, word: &str, qual: &str, text: &str) -> Res<()> {
    let path = dir.join(file);
    let src = if path.is_file() { read(&path)? } else { format!("package {}\n", package_for(map, &area_of(file))) };
    let out = match code.find(&src, word, qual) {
        Some(i) => splice(&src, i.line, i.last_line, text),
        None if text.is_empty() => src,
        None => splice(&src, 0, 0, text),
    };
    write(&path, &out)
}

/// The item (word, qual) a Go text declares first.
fn first_item(code: &Code, text: &str) -> Option<(String, String)> {
    let src = format!("package x\n\n{text}\n");
    code.items(&src).first().map(|i| (code.word(i.kind).to_owned(), code.qual(i)))
}

/// What a stub panics with; a whole check whose output holds it ran on a place not yet written.
const STUB_PANIC: &str = "kit3: stub";
/// Why a place waits for the next generation's template (its need goes to the head with the template needs).
const HELD: &str = "held for the template:";

/// A function header made a stub.
fn stub(header: &str) -> String {
    let h = header.trim_end();
    let h = h.strip_suffix('{').unwrap_or(h).trim_end();
    format!("{h} {{\n\tpanic(\"{STUB_PANIC}\")\n}}")
}

/// Whether a check's output shows a stub's panic (Go prints `panic: <message>` for one not recovered).
fn hit_stub(output: &str) -> bool {
    output.contains(&format!("panic: {STUB_PANIC}"))
}

/// The changed Go files of `dir` that still hold a stub.
fn stubs_in(dir: &Path, changed: &[String]) -> Vec<String> {
    let body = format!("panic(\"{STUB_PANIC}\")");
    changed.iter().filter(|f| f.ends_with(".go") && read(&dir.join(f)).is_ok_and(|t| t.contains(&body))).cloned().collect()
}

/// Applies the template's entries to `dir`: types, constants and variables whole; signatures as stubs; removed items
/// taken out. Gives the ids of the items it wrote.
fn apply_entries(code: &Code, map: &Map, dir: &Path, t: &Template) -> Res<Vec<String>> {
    let mut wrote = Vec::new();
    for e in &t.entries {
        if e.file.is_empty() || e.file == "-" || !e.file.ends_with(".go") {
            continue;
        }
        match e.kind.as_str() {
            "type" | "const" | "var" | "signature" => {
                let Some((word, qual)) = first_item(code, &if e.kind == "signature" { stub(&e.text) } else { e.text.clone() }) else { continue };
                let text = if e.kind == "signature" { stub(&e.text) } else { e.text.clone() };
                put(code, map, dir, &e.file, &word, &qual, &text)?;
                wrote.push(map3::id_of(&e.file, &word, &qual));
            }
            "removed" => {
                let mut w = e.text.split_whitespace();
                if let (Some(word), Some(qual)) = (w.next(), w.next()) {
                    put(code, map, dir, &e.file, word, qual, "")?;
                    wrote.push(map3::id_of(&e.file, word, qual));
                }
            }
            _ => {}
        }
    }
    Ok(wrote)
}

/// `file:line` locations in a Go tool's output, as files from the root (tried as given and under each module).
fn located(output: &str, root: &Path, modules: &[String]) -> Vec<(String, usize, String)> {
    // `go vet` puts `vet: ` before a type error (Go 1.27); the compiler does not (NOTES.md item 31).
    let Ok(re) = Regex::new(r"(?m)^(?:vet: )?([^\s:]+\.go):(\d+)(?::\d+)?: (.*)$") else { return Vec::new() };
    let mut out = Vec::new();
    for c in re.captures_iter(output) {
        let (Some(p), Some(l), Some(m)) = (c.get(1), c.get(2).and_then(|x| x.as_str().parse::<usize>().ok()), c.get(3)) else { continue };
        let p = p.as_str().trim_start_matches("./");
        let file = std::iter::once(p.to_owned()).chain(modules.iter().filter(|x| !x.is_empty()).map(|x| format!("{x}/{p}"))).find(|x| root.join(x).is_file());
        if let Some(file) = file {
            out.push((file, l, m.as_str().to_owned()));
        }
    }
    out
}

/// The id of the item at `file:line` in `root`.
fn item_at(code: &Code, root: &Path, file: &str, line: usize) -> Option<String> {
    let src = read(&root.join(file)).ok()?;
    let i = code.items(&src).into_iter().rev().find(|i| (i.line..=i.last_line).contains(&line))?;
    Some(map3::id_of(file, code.word(i.kind), &code.qual(&i)))
}

/// `kit3 job --config <file> run <id> [--tag <tag>]`, and `kit3 job … stock <id>` (`run3`).
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    if let Some(i) = words.iter().position(|w| *w == "recheck") {
        let id = words.get(i.saturating_add(1)).ok_or("usage: kit3 job --config <build/config.json> recheck <job> <template files>")?;
        let files: Vec<PathBuf> = words.iter().skip(i.saturating_add(2)).map(PathBuf::from).collect();
        let got = job(&cfg, id, &format!("recheck-{}", now()), Some(&files))?;
        return Ok(serde_json::to_string_pretty(&got).unwrap_or_default());
    }
    let id = words.windows(2).find(|w| w.first() == Some(&"run")).and_then(|w| w.get(1)).ok_or("usage: kit3 job --config <build/config.json> run <job> [--tag t]")?;
    let tag = crate::util::opt(args, "--tag").map_or_else(|| format!("t{}", now()), str::to_owned);
    let row = run_job(&cfg, id, &tag)?;
    Ok(serde_json::to_string_pretty(&row).unwrap_or_default())
}

/// Runs the pipeline on job `id`; gives its row.
pub(crate) fn run_job(cfg: &Config, id: &str, tag: &str) -> Res<Value> {
    job(cfg, id, tag, None)
}

/// A job's run; with `recheck`, only the program's template check on kept templates, with no request made
/// (`kit3 job … recheck <job> <template files>`).
fn job(cfg: &Config, id: &str, tag: &str, recheck: Option<&[PathBuf]>) -> Res<Value> {
    let t0 = now();
    let jcfg = jobs_cfg(cfg)?;
    let (spec, j, _dir) = job_facts(&jcfg, id)?;
    if spec.lang != Lang::Go {
        return Err(format!("{id}: the pipeline reads Go only"));
    }
    let path = |k: &str| j.get(k).and_then(Value::as_str).map(PathBuf::from).ok_or_else(|| format!("{id}: job.json has no `{k}`"));
    let (fixed, gocache) = (path("fixed")?, path("gocache")?);
    let user_template = j.pointer("/user/template").and_then(Value::as_str).map(PathBuf::from).ok_or("job.json has no user template")?;
    let out = cfg.out(&format!("runs/{tag}/{id}"));
    let scratch = cfg.w(&format!("runs.noindex/{tag}/{id}")); // Spotlight skips it (item 49)
    remove(&scratch)?;
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    std::fs::create_dir_all(&scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;
    let code = Code::new(Lang::Go)?;
    let request = read(&jcfg.out(&format!("jobs/{id}/request.md")))?;
    let mut conventions = String::from("Go code is formatted by gofmt; a program fixes imports. Keep the codebase's own style: its naming, its error handling, its comments.\n");
    for f in ["CLAUDE.md", "AGENTS.md", "CONTRIBUTING.md"] {
        if let Ok(t) = read(&fixed.join(f)) {
            conventions.push_str(&format!("\nFrom the repository's {f}:\n{}\n", t.chars().take(4000).collect::<String>()));
        }
    }
    let tl = now();
    let map = map3::build(&code, &fixed);
    let licences_ms = now().saturating_sub(tl);
    let ctx = Ctx::load(&jcfg, spec.clone(), &scratch.join("whole"))?;
    let work_cache = scratch.join("gocache-work");
    clone_dir(&gocache, &work_cache)?;
    let bench = Bench::new(spec.clone(), work_cache.clone(), scratch.join("looks"), cfg.s("import_fix").ok(), slots(cfg)).shared(gocache);
    let tests_absent = spec.no_tests;
    let run = Run {
        cfg,
        id: id.to_owned(),
        tag: tag.to_owned(),
        out: out.clone(),
        scratch: scratch.clone(),
        code,
        map,
        fixed,
        request,
        conventions,
        bench,
        ctx,
        meter: Meter::default(),
        cap: SharedCap::new(cfg.need("cap_job", "3-cap-job")?, 0),
        facts: Mutex::new(()),
        rng: Mutex::new(Rng::new(cfg.n("seed").unwrap_or(20_261_209) ^ crate::util::fnv(0xcbf2_9ce4_8422_2325, format!("{tag}{id}").as_bytes()))),
        planted: Mutex::new((0, 0)),
        times: Mutex::new(BTreeMap::new()),
        shares: unit_shares(cfg),
        tests_absent,
        work_cache,
    };
    if let Some(files) = recheck {
        let mut got = Vec::new();
        let mut prev: Option<Template> = None;
        for f in files {
            let (t, mut errs) = parse_template(&read(f)?);
            if errs.is_empty() {
                errs = check_template(&run, &t, 1)?;
            }
            let made = if errs.is_empty() { snapshot(&run, &t, &BTreeMap::new(), &places_of(&run, &t), 1)?.1 } else { Value::Null };
            // Templates given in generation order: the places each amendment touches (NOTES.md item 43).
            let touch = prev.as_ref().map(|b| touched(&run, b, &t).into_iter().map(|p| p.id).collect::<Vec<_>>());
            got.push(json!({"template": f, "problems": errs, "snapshot": made, "places": places_of(&run, &t).len(), "touched_from_previous": touch}));
            prev = Some(t);
        }
        for d in [&scratch, &out] {
            remove(d.parent().unwrap_or(d))?; // the recheck's own tag folder
        }
        return Ok(json!(got));
    }
    run.fact("start", json!({"job": id, "tag": tag, "licences": run.map.lics.len(), "licences_ms": licences_ms, "ambiguous": run.map.ambiguous.len(), "tests_absent": tests_absent}));
    run.meter.read_now(cfg, &run.streams(), &run.cap)?;
    let result = pipeline(&run, &user_template, t0);
    let row = match result {
        Ok(r) => r,
        Err(e) => {
            run.fact("stopped", json!({"error": e}));
            json!({"job": id, "tag": tag, "arm": "v3", "ok": false, "error": e, "ms": now().saturating_sub(t0), "usage": totals(&run).0, "charge": totals(&run).1})
        }
    };
    write_json(&out.join("row.json"), &row)?;
    append_jsonl(&cfg.out("runs/rows.jsonl"), &row)?;
    remove(&scratch.join("looks"))?;
    remove(&scratch.join("whole"))?;
    remove(&scratch.join("gocache-work"))?;
    Ok(row)
}

/// Tokens (four kinds summed, per kind) and charge of every request kept so far.
fn totals(run: &Run) -> (Value, f64) {
    let (mut i, mut w, mut r, mut o, mut c) = (0u64, 0u64, 0u64, 0u64, 0.0f64);
    for x in jsonl(&run.out.join("facts.jsonl")) {
        if let Some(u) = x.pointer("/request/usage") {
            let n = |k: &str| u.get(k).and_then(Value::as_u64).unwrap_or(0);
            i = i.saturating_add(n("input"));
            w = w.saturating_add(n("cache_write"));
            r = r.saturating_add(n("cache_read"));
            o = o.saturating_add(n("output"));
            c += x.get("charge").and_then(Value::as_f64).unwrap_or(0.0);
        }
    }
    (json!({"input": i, "cache_write": w, "cache_read": r, "output": o, "sum": i.saturating_add(w).saturating_add(r).saturating_add(o)}), c)
}

/// Keeps a request's record as a fact.
fn kept(run: &Run, role: &str, place: &str, g: &Got, extra: Value) {
    run.note_time(g);
    run.meter.note(&g.meter);
    let mut v = json!({"role": role, "place": place, "request": g.json(), "charge": charge(run.cfg, &g.model, &g.usage)});
    if let (Some(o), Value::Object(x)) = (v.as_object_mut(), extra) {
        o.extend(x);
    }
    run.fact("request", v);
}

/// The scan (D114): candidates, one request each on the cheapest model, all at once; "what else?" again until a pass
/// names nothing new (three passes at most). Gives (id → how) of the places that answered yes.
fn scan(run: &Run, co_repo: &Path) -> Res<BTreeMap<String, String>> {
    let co = memory4::co_changed(co_repo);
    let seeds = usize::try_from(run.cfg.v.pointer("/scan/seeds").and_then(Value::as_u64).unwrap_or(40)).unwrap_or(40);
    let bound = usize::try_from(run.cfg.v.pointer("/scan/max").and_then(Value::as_u64).unwrap_or(150)).unwrap_or(150);
    let width = usize::try_from(run.cfg.v.pointer("/scan/width").and_then(Value::as_u64).unwrap_or(32)).unwrap_or(32);
    let model = req3::cheapest(run.cfg);
    let mut todo: Vec<(String, String)> = run.map.candidates(&run.request, &co, seeds, bound);
    let mut seen: BTreeSet<String> = todo.iter().map(|x| x.0.clone()).collect();
    let mut yes: BTreeMap<String, String> = BTreeMap::new();
    for pass in 1..=3u32 {
        if todo.is_empty() {
            break;
        }
        // D112's prefix tree for the scan: form, conventions, request, then the list of this pass's places (one line
        // each, exact names), so every scanner of the pass reads one shared prefix from the cache (`3-scan-prefix`).
        let listing: String = todo
            .iter()
            .filter_map(|(id, _)| run.map.lics.get(id).map(|l| format!("- `{id}`: {}\n", map3::one_line(&l.header, 160))))
            .collect();
        let system = format!(
            "{SCAN_FORM}\n\nThe codebase's conventions:\n{}\nThe request, word for word:\n{}\n\nThe places scanned in this pass, each by one scanner (exact ids and headers, made by a program):\n{listing}",
            run.conventions,
            run.request.trim()
        );
        let asks: Vec<Ask> = todo
            .iter()
            .enumerate()
            .filter_map(|(k, (id, _))| {
                let l = run.map.lics.get(id)?;
                let text: String = l.text.chars().take(12_000).collect();
                Some(Ask {
                    model: model.clone(),
                    system: system.clone(),
                    prompt: format!("{}\nThe place: `{}` line {}:\n```go\n{text}\n```\n\nAnswer in the form.", run.map.around(id, 8), l.file, l.line),
                    name: format!("scan-p{pass}-{k}"),
                })
            })
            .collect();
        let gate: Vec<Option<usize>> = (0..asks.len()).map(|k| if k == 0 { None } else { Some(0) }).collect();
        let laps = vec![None; asks.len()];
        let got = req3::run_all(run.cfg, &run.streams(), &run.meter, &asks, &gate, &laps, width, &run.cap);
        let mut next: Vec<(String, String)> = Vec::new();
        for ((id, why), r) in todo.iter().zip(got) {
            let Ok((g, _)) = r else { continue };
            let t = g.text.clone();
            let touched = t.lines().any(|l| l.trim().to_lowercase().starts_with("touched:") && l.to_lowercase().contains("yes"));
            let how = t.lines().find_map(|l| l.trim().strip_prefix("HOW:")).unwrap_or_default().trim().to_owned();
            let names: Vec<String> = t
                .split_once("ELSE:")
                .map(|(_, e)| e.lines().map(|l| l.trim().trim_start_matches(['-', '*', ' ']).trim_matches('`').to_owned()).filter(|l| !l.is_empty() && l.to_lowercase() != "none").collect())
                .unwrap_or_default();
            kept(run, "scan", id, &g, json!({"pass": pass, "why": why, "touched": touched, "how": how, "else": names}));
            if touched {
                yes.insert(id.clone(), how);
                for n in &names {
                    let bare = n.rsplit('.').next().unwrap_or(n);
                    for cand in run.map.by_name.get(bare).into_iter().flatten().take(4) {
                        if run.map.lics.get(cand).is_some_and(|l| !l.test) && seen.insert(cand.clone()) {
                            next.push((cand.clone(), format!("named by the scan of {id}")));
                        }
                    }
                }
            }
        }
        todo = next;
    }
    Ok(yes)
}

/// The head (D113) writes or amends the template; a program checks it. Gives the template and its check's record.
fn head(run: &Run, yes: &BTreeMap<String, String>, before: Option<(&Template, &str)>, gn: u32) -> Res<Template> {
    let model = run.cfg.v.pointer("/models/head").and_then(Value::as_str).unwrap_or("claude-fable-5-2").to_owned();
    let mut bodies = String::new();
    for (id, how) in yes {
        if let Some(l) = run.map.lics.get(id) {
            bodies.push_str(&format!("### {id}\nThe scan: {how}\n{}```go\n{}\n```\n\n", run.map.around(id, 12), l.text.chars().take(16_000).collect::<String>()));
        }
    }
    // The request and the places' text go in the system prompt, the one part a later request reads from the cache
    // (fact 1; a retry's message never matches a cached one), so a second or third try buys only what changed (`3-head-cache`).
    let system = format!(
        "{HEAD_FORM}\n\nThe codebase's conventions:\n{}\n\nThe request, word for word:\n{}\n\nThe places the scan found touched, with their exact text:\n\n{bodies}",
        run.conventions,
        run.request.trim()
    );
    let prompt = match before {
        Some((t, needs)) => format!("The template of the last generation:\n{}\n\nWhat came back from the workers and the whole check, which needs the template amended:\n{needs}\n\nWrite the whole template again, amended, in the form; list as PLACE or NEW only the places your amendment touches.", render(t)),
        None => "Write the template in the form.".to_owned(),
    };
    let mut last_err = String::new();
    for attempt in 1..=3u32 {
        let p = if last_err.is_empty() { prompt.clone() } else { format!("{prompt}\n\nYour last template did not pass the program's check:\n{last_err}\n\nWrite it again, whole, in the form.") };
        let a = Ask { model: model.clone(), system: system.clone(), prompt: p, name: format!("head-g{gn}-a{attempt}") };
        let (g, _) = req3::with_lap(run.cfg, &run.streams(), &run.meter, &a, None, &run.cap)?;
        kept(run, "head", "", &g, json!({"gen": gn, "attempt": attempt}));
        if let Some(r) = &g.refused {
            last_err = format!("(the request was refused: {r})");
            continue;
        }
        write(&run.out.join(format!("template-g{gn}-a{attempt}.txt")), &g.text)?;
        let (t, problems) = parse_template(&g.text);
        let mut errs = problems;
        if errs.is_empty() {
            errs = check_template(run, &t, gn)?;
        }
        run.fact("template", json!({"gen": gn, "attempt": attempt, "entries": t.entries.len(), "places": t.places.len(), "new": t.new.len(), "order": t.order.len(), "drop": t.drop.len(), "problems": errs}));
        if errs.is_empty() {
            return Ok(t);
        }
        last_err = errs.join("\n");
    }
    Err(format!("the template did not pass its check in three tries: {last_err}"))
}

/// The template's check (D113: "every name resolves, and the new signatures build as stubs against their users").
fn check_template(run: &Run, t: &Template, gn: u32) -> Res<Vec<String>> {
    let mut errs = Vec::new();
    let news: BTreeSet<String> = t.new.iter().cloned().collect();
    let sig_ids: BTreeSet<String> = t.entries.iter().filter(|e| e.kind == "signature").filter_map(|e| first_item(&run.code, &stub(&e.text)).map(|(w, q)| map3::id_of(&e.file, &w, &q))).collect();
    for p in t.places.iter().chain(t.entries.iter().flat_map(|e| e.places.iter())) {
        if !run.map.lics.contains_key(p) && !news.contains(p) && !sig_ids.contains(p) {
            errs.push(format!("`{p}` is not a place of the codebase, nor a NEW place"));
        }
    }
    for n in &t.new {
        if !sig_ids.contains(n) && !t.entries.iter().any(|e| e.kind != "signature" && e.file == n.split('#').next().unwrap_or_default()) {
            errs.push(format!("the new place `{n}` has no signature entry"));
        }
    }
    if !errs.is_empty() {
        return Ok(errs);
    }
    // The stub build.
    let snap = run.scratch.join(format!("stubs-g{gn}"));
    remove(&snap)?;
    clone_dir(&run.fixed, &snap)?;
    crate::util::cmd("chmod", &["-R", "u+w", &snap.to_string_lossy()], None)?;
    let wrote = apply_entries(&run.code, &run.map, &snap, t)?;
    tidy(run, &snap)?;
    // Places that no longer build are stubs here too, so `go vet`'s first error is never one of theirs hiding a fault
    // outside every place (NOTES.md item 38).
    stub_broken(run, &snap, &places_of(run, t))?;
    let writable: BTreeSet<String> = places_of(run, t).into_iter().map(|p| p.id).chain(wrote.iter().cloned()).collect();
    let files: BTreeSet<String> = t.entries.iter().filter(|e| e.file.ends_with(".go")).map(|e| e.file.clone()).collect();
    let mut areas: BTreeSet<String> = files.iter().map(|f| area_of(f)).collect();
    for e in &t.entries {
        if let Some((w, q)) = first_item(&run.code, &if e.kind == "signature" { stub(&e.text) } else { e.text.clone() })
            && let Some(l) = run.map.lics.get(&map3::id_of(&e.file, &w, &q))
        {
            for u in &l.used_by {
                if let Some(x) = run.map.lics.get(u) {
                    areas.insert(x.area.clone());
                }
            }
        }
    }
    let env = run.bench.spec.env(&run.work_cache);
    for a in &areas {
        let Some((m, pkg)) = crate::bench3::go_pkg(&snap, a) else { continue };
        let argv = [vec!["go".to_owned(), "vet".to_owned()], run.bench.spec.vet_flags.clone(), vec![pkg]].concat();
        let outf = snap.join(".kit3-stub-out.txt");
        let s = crate::check::run_one("stub build", &argv, &snap.join(&m), &env, now().saturating_add(900_000), &outf)?;
        if s.ok {
            continue;
        }
        let text = read(&outf).unwrap_or_default();
        let locs = located(&text, &snap, &run.ctx.modules);
        if locs.is_empty() {
            errs.push(format!("package {a}: {}", crate::util::last_lines(&text, 12)));
            continue;
        }
        for (file, line, msg) in locs {
            let at = item_at(&run.code, &snap, &file, line);
            if at.as_ref().is_some_and(|x| writable.contains(x)) {
                continue; // inside a place this generation writes again
            }
            // A type, constant or variable is no worker's place: say how the head changes it (NOTES.md item 47).
            let hint = at.as_ref().and_then(|x| x.split_once('#')).map(|(_, item)| item.split(' ').next().unwrap_or_default()).filter(|w| matches!(*w, "type" | "const" | "var")).map(|w| format!("; no worker writes a {w}: if it must change, give its whole new declaration as a `{w}` entry")).unwrap_or_default();
            errs.push(format!("{file}:{line}: {msg} (in {}){hint}", at.unwrap_or_else(|| "no item".to_owned())));
        }
    }
    errs.sort();
    errs.dedup();
    errs.truncate(30);
    remove(&snap)?;
    Ok(errs)
}

/// The places of a generation: the template's, its new ones, and the users of every name an entry changes (they are
/// places of their own, listed by the map; D113), less those dropped.
fn places_of(run: &Run, t: &Template) -> Vec<P> {
    let mut ids: Vec<String> = t.places.clone();
    for e in &t.entries {
        let Some(id) = entry_item(run, e) else { continue };
        if e.kind == "signature" {
            ids.push(id.clone());
        }
        let Some(l) = run.map.lics.get(&id) else { continue };
        let changed = match e.kind.as_str() {
            "removed" => true,
            "signature" => head_norm(&l.header) != head_norm(&e.text),
            _ => head_norm(&l.text) != head_norm(&e.text),
        };
        if changed {
            ids.extend(l.used_by.iter().cloned());
        }
    }
    ids.extend(t.new.iter().cloned());
    let drop: BTreeSet<&String> = t.drop.iter().collect();
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for id in ids {
        if drop.contains(&id) || !seen.insert(id.clone()) {
            continue;
        }
        let (file, rest) = id.split_once('#').unwrap_or((id.as_str(), ""));
        let (word, qual) = rest.split_once(' ').unwrap_or(("func", rest));
        if word != "func" {
            continue; // types, constants and variables are written by the program from the template
        }
        let l = run.map.lics.get(&id);
        let mut tests: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for tid in l.map(|l| l.tests.clone()).unwrap_or_default() {
            if let Some(x) = run.map.lics.get(&tid) {
                tests.entry(x.area.clone()).or_default().push(x.name.clone());
            }
        }
        out.push(P {
            id: id.clone(),
            file: file.to_owned(),
            area: area_of(file),
            word: word.to_owned(),
            qual: qual.to_owned(),
            new: l.is_none(),
            current: l.map(|l| l.text.clone()).unwrap_or_default(),
            tests,
            how: String::new(),
        });
    }
    out
}

/// The id of the code item a template entry declares or removes; none for a convention.
fn entry_item(run: &Run, e: &Entry) -> Option<String> {
    let item = match e.kind.as_str() {
        "removed" => {
            let mut w = e.text.split_whitespace();
            w.next().zip(w.next()).map(|(a, b)| (a.to_owned(), b.to_owned()))
        }
        "signature" => first_item(&run.code, &stub(&e.text)),
        "type" | "const" | "var" => first_item(&run.code, &e.text),
        _ => None,
    };
    item.map(|(w, q)| map3::id_of(&e.file, &w, &q))
}

/// The entries an amendment changed: those of `after` not in `before` word for word, then those of `before` it took
/// out or rewrote.
fn changed_entries<'a>(before: &'a Template, after: &'a Template) -> Vec<&'a Entry> {
    let key = |e: &Entry| (e.kind.clone(), e.file.clone(), head_norm(&e.text));
    let old: BTreeSet<_> = before.entries.iter().map(key).collect();
    let new: BTreeSet<_> = after.entries.iter().map(key).collect();
    after.entries.iter().filter(|e| !old.contains(&key(e))).chain(before.entries.iter().filter(|e| !new.contains(&key(e)))).collect()
}

/// The places an amended template touches (sentence 10: "only the places it touches run again"): the head's PLACE and
/// NEW lines, the places each changed entry names, and for a changed code entry its own place and its users, whether
/// or not the new text still differs from the parent (NOTES.md item 43).
fn touched(run: &Run, before: &Template, after: &Template) -> Vec<P> {
    let mut t = Template { places: after.places.clone(), new: after.new.clone(), drop: after.drop.clone(), ..Template::default() };
    for e in changed_entries(before, after) {
        t.places.extend(e.places.iter().cloned());
        let Some(id) = entry_item(run, e) else { continue };
        if let Some(l) = run.map.lics.get(&id) {
            t.places.extend(l.used_by.iter().cloned());
        }
        if e.kind == "signature" {
            t.places.push(id);
        }
    }
    places_of(run, &t)
}

/// A worker's change checked against the template on the change itself (D113: "An edit may change no name, signature
/// or exported shape that the template does not list ... an edit that does it comes back as 'the template is silent
/// here'"). Gives what is wrong, or nothing.
fn silent(run: &Run, t: &Template, p: &P, text: &str) -> Option<String> {
    if text.trim().is_empty() {
        return None; // a deletion: the whole check judges it
    }
    let src = format!("package x\n\n{text}\n");
    let items = run.code.items(&src);
    let Some(first) = items.first() else { return Some("the answer holds no Go item".to_owned()) };
    let (w, q) = (run.code.word(first.kind).to_owned(), run.code.qual(first));
    if w != p.word || q != p.qual {
        return Some(format!("the answer declares `{w} {q}`, not this place `{} {}`", p.word, p.qual));
    }
    if items.len() > 1 {
        let extra: Vec<String> = items.iter().skip(1).map(|i| format!("{} {}", run.code.word(i.kind), run.code.qual(i))).collect();
        return Some(format!("the answer adds items the template does not list: {}", extra.join(", ")));
    }
    let new_head = head_norm(&run.code.header(&src, first));
    let old_head = run.map.lics.get(&p.id).map(|l| head_norm(&l.header)).unwrap_or_default();
    if new_head == old_head && !p.new {
        return None;
    }
    let listed = t.entries.iter().any(|e| e.kind == "signature" && head_norm(&e.text) == new_head);
    if listed { None } else { Some(format!("the answer's header `{}` is not in the template", run.code.header(&src, first).trim())) }
}

/// A header or declaration with its spaces and any opening brace at the end taken away, for comparing.
fn head_norm(x: &str) -> String {
    x.trim_end().trim_end_matches('{').split_whitespace().collect::<String>()
}

/// Lines of `new` that are not in `old` (D117's rule among passers: the fewest lines changed).
fn lines_changed(old: &str, new: &str) -> usize {
    let o: BTreeSet<&str> = old.lines().map(str::trim).collect();
    new.lines().map(str::trim).filter(|l| !o.contains(l)).count()
}

/// One attempt's outcome at a place.
#[derive(Debug, Clone)]
struct Tried {
    model: String,
    answer: Answer,
    looked: Option<Looked>,
    /// The model look's verdict: Some(true) pass, Some(false) fault, None not asked.
    model_look: Option<bool>,
    faults: String,
}

/// The pipeline proper.
#[allow(clippy::too_many_lines)]
fn pipeline(run: &Run, user_template: &Path, t0: u64) -> Res<Value> {
    let mut phases: BTreeMap<String, u64> = BTreeMap::new();
    // 2. The scan.
    let ts = now();
    // The user's repository holds the history up to the parent (memory4's co-change source).
    let yes = scan(run, user_template)?;
    phases.insert("scan".to_owned(), now().saturating_sub(ts));
    let small_max = usize::try_from(run.cfg.v.pointer("/scan/small_max").and_then(Value::as_u64).unwrap_or(3)).unwrap_or(3);
    let areas_yes: BTreeSet<String> = yes.keys().filter_map(|id| run.map.lics.get(id).map(|l| l.area.clone())).collect();
    let small = yes.len() <= small_max && areas_yes.len() <= 1;
    run.fact("scan", json!({"yes": yes.keys().collect::<Vec<_>>(), "areas": areas_yes, "small_job": small, "ms": phases.get("scan")}));
    if yes.is_empty() {
        return Err("the scan found no place touched".to_owned());
    }
    // 3. The head.
    let th = now();
    let mut tmpl = head(run, &yes, None, 1)?;
    phases.insert("head".to_owned(), now().saturating_sub(th));
    // 12 (first half). Floors (D122).
    let floors = floors(run, &yes, &tmpl);
    run.fact("floors", floors.clone());
    // Generations.
    let max_gen = u32::try_from(run.cfg.n("generations").unwrap_or(3)).unwrap_or(3);
    let mut accepted: BTreeMap<String, (P, String)> = BTreeMap::new();
    let mut spares: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut left: Vec<(String, String)> = Vec::new();
    let mut gen_places = places_of(run, &tmpl);
    let mut whole_ok = false;
    let mut whole_record = Value::Null;
    let mut gens = 0u32;
    let mut waves_total = 0u32;
    let mut whole_ms = 0u64;
    let mut write_ms = 0u64;
    let mut head_ms = phases.get("head").copied().unwrap_or(0);
    let mut template_needs_total = 0usize;
    let mut final_snap = PathBuf::new();
    for gn in 1..=max_gen {
        gens = gn;
        let (snap, made) = snapshot(run, &tmpl, &accepted, &gen_places, gn)?;
        run.fact("snapshot", made);
        for p in &mut gen_places {
            if let Some((_, t)) = accepted.get(&p.id) {
                p.current = t.clone();
            }
            p.how = yes.get(&p.id).cloned().unwrap_or_default();
        }
        run.fact("generation", json!({"gen": gn, "places": gen_places.iter().map(|p| p.id.clone()).collect::<Vec<_>>()}));
        let tw = now();
        let (acc, sp, lft, tneeds, waves) = generation(run, &tmpl, &gen_places, &snap, gn)?;
        write_ms = write_ms.saturating_add(now().saturating_sub(tw));
        waves_total = waves_total.saturating_add(waves);
        for (id, x) in acc {
            accepted.insert(id, x);
        }
        for (id, s) in sp {
            spares.entry(id).or_default().extend(s);
        }
        left.extend(lft);
        // 9. Assembly in any order, and the whole check.
        let tc = now();
        let (ok, rec, faulty, result, chosen) = assemble(run, &tmpl, &accepted, &mut spares, &snap, gn)?;
        // A spare swapped in stays the place's text (NOTES.md item 46).
        for (id, text) in chosen {
            if let Some(x) = accepted.get_mut(&id) {
                x.1 = text;
            }
        }
        whole_ms = whole_ms.saturating_add(now().saturating_sub(tc));
        whole_ok = ok;
        whole_record = rec;
        final_snap = result;
        template_needs_total = template_needs_total.saturating_add(tneeds.len());
        // Done only when nothing is open: a place left unwritten comes back as a need (sentence 10; item 46).
        if ok && tneeds.is_empty() && left.iter().all(|(id, _)| accepted.contains_key(id)) {
            break;
        }
        if gn == max_gen {
            break;
        }
        // 10. The next generation: the head amends the template with the needs; only touched places run again.
        let mut needs = tneeds;
        for (id, why) in left.iter().filter(|(id, why)| !accepted.contains_key(id) && !why.starts_with(HELD)) {
            needs.push(format!("`{id}` could not be written: {}", why.chars().take(600).collect::<String>()));
        }
        for (id, why) in &faulty {
            needs.push(format!("the whole check failed at `{id}`: {why}"));
        }
        if needs.is_empty() {
            break;
        }
        let th2 = now();
        let before = tmpl.clone();
        tmpl = head(run, &yes, Some((&before, &needs.join("\n"))), gn.saturating_add(1))?;
        head_ms = head_ms.saturating_add(now().saturating_sub(th2));
        // A place the amended template drops is not the job's: its change and any reason it was left go (item 46).
        for id in &tmpl.drop {
            accepted.remove(id);
            spares.remove(id);
        }
        left.retain(|(id, _)| !tmpl.drop.contains(id));
        let mut next = touched(run, &before, &tmpl);
        // An accepted place that names an item the amendment changed runs again, though the map (made from the
        // parent) does not list it as a user: a new place, or one added by PLACE (item 46).
        for e in changed_entries(&before, &tmpl) {
            let Some(id) = entry_item(run, e) else { continue };
            let name = id.rsplit(['.', ' ']).next().unwrap_or_default();
            let Ok(re) = Regex::new(&format!(r"\b{}\b", regex::escape(name))) else { continue };
            for (aid, (p, text)) in &accepted {
                if re.is_match(text) && !next.iter().any(|x| &x.id == aid) && !tmpl.drop.contains(aid) {
                    next.push(p.clone());
                }
            }
        }
        for (id, _) in &faulty {
            if !next.iter().any(|p| &p.id == id)
                && let Some((p, _)) = accepted.get(id)
            {
                next.push(p.clone());
            }
        }
        // Places left unwritten run again in the next generation, under the amended template: those that ran in this
        // one, so a place the amendment does not name is not lost (item 46).
        for p in &gen_places {
            if left.iter().any(|(id, _)| id == &p.id) && !accepted.contains_key(&p.id) && !next.iter().any(|x| x.id == p.id) && !tmpl.drop.contains(&p.id) {
                next.push(p.clone());
            }
        }
        for p in &next {
            accepted.remove(&p.id);
            spares.remove(&p.id); // written against the old template (item 46)
        }
        gen_places = next;
    }
    left.retain(|(id, _)| !accepted.contains_key(id));
    left.reverse(); // the last reason per place is kept
    left.sort_by(|a, b| a.0.cmp(&b.0));
    left.dedup_by(|a, b| a.0 == b.0);
    // 12. The hand-back: only after the whole check passed on exactly that result.
    let tb = now();
    let hand = if whole_ok { hand_back(run, user_template, &final_snap)? } else { json!({"handed_back": false, "why": "the whole check did not pass"}) };
    let handback_ms = now().saturating_sub(tb);
    let total = now().saturating_sub(t0);
    let (usage, charge_total) = totals(run);
    let serial = phases.get("scan").copied().unwrap_or(0).saturating_add(head_ms).saturating_add(whole_ms).saturating_add(handback_ms);
    let (planted, caught) = run.planted.lock().map(|x| *x).unwrap_or((0, 0));
    let row = json!({
        "job": run.id, "tag": run.tag, "arm": "v3", "ok": whole_ok, "ms": total,
        "phases_ms": {"scan": phases.get("scan"), "head": head_ms, "writing": write_ms, "whole_checks": whole_ms, "hand_back": handback_ms},
        "s_time": if total == 0 { 0.0 } else { f(serial) / f(total) },
        "generations": gens, "waves": waves_total, "places_accepted": accepted.len(), "places_left": left, "template_needs": template_needs_total,
        "small_job": small, "tests_absent": run.tests_absent,
        "model_look": {"planted": planted, "caught": caught, "counts": caught > 0},
        "whole_check": whole_record, "hand_back": hand, "usage": usage, "charge": charge_total, "floors": floors,
        "result_tree": final_snap.to_string_lossy(),
    });
    write(&run.out.join("HANDBACK.md"), &handback_text(run, &row, &accepted, &left))?;
    Ok(row)
}

/// Floors (D122), computed after the scan and the template: the least fresh text a model must read (U), the least
/// written (W), the looks; the least charge with every place on the cheapest model the unit measured to pass; the
/// least time (depth times one request, plus one whole check).
fn floors(run: &Run, yes: &BTreeMap<String, String>, t: &Template) -> Value {
    let tok = |s: &str| u64::try_from(s.chars().count().checked_div(4).unwrap_or(0)).unwrap_or(0);
    let u: u64 = yes.keys().filter_map(|id| run.map.lics.get(id)).map(|l| tok(&l.text)).fold(tok(&render(t)), u64::saturating_add);
    let places = places_of(run, t);
    let w: u64 = places.iter().map(|p| tok(&p.current).max(150)).fold(0, u64::saturating_add);
    let looks = w.saturating_mul(2);
    let cheapest_ok = places.iter().map(|p| {
        let m = run.model_for(&p.kind());
        let wf = run.cfg.v.get("weights").and_then(|x| x.get(["fable", "opus", "sonnet", "haiku"].into_iter().find(|k| m.contains(k)).unwrap_or("sonnet"))).and_then(Value::as_f64).unwrap_or(0.16);
        f(tok(&p.current).max(150).saturating_mul(2)) * wf / 1_000_000.0
    }).sum::<f64>();
    let ids: Vec<String> = places.iter().map(|p| p.id.clone()).collect();
    let depth = u64::try_from(levels(&ids, &t.order).0.into_iter().max().unwrap_or(0).saturating_add(1)).unwrap_or(1);
    let req_ms = 20_000u64;
    let whole = run.ctx.modules.len().max(1);
    json!({"U_tokens": u, "W_tokens": w, "looks_tokens": looks, "fresh_floor": u.saturating_add(w).saturating_add(looks),
           "charge_floor_writing": cheapest_ok, "depth": depth, "time_floor_ms": depth.saturating_mul(req_ms),
           "time_floor_note": format!("depth x one request (20 s assumed until measured) + one whole check over {whole} module(s), not counted here"),
           "places": places.len()})
}

/// Levels from the template's order (D113: "Only 'B needs what A writes' orders places into levels"): a place's level
/// is the longest chain of "needs what ... writes" before it. Places that need each other, directly or through others
/// (a ring), share one level and are counted; they are not merged (`3-levels`). Gives (level per id, places in rings).
fn levels(ids: &[String], order: &[(String, String)]) -> (Vec<usize>, usize) {
    let n = ids.len();
    let at = |id: &str| ids.iter().position(|x| x == id);
    let edges: Vec<(usize, usize)> = order.iter().filter_map(|(a, b)| Some((at(a)?, at(b)?))).filter(|(a, b)| a != b).collect();
    // reach[i][j]: j is reachable from i.
    let mut reach = vec![vec![false; n]; n];
    for (i, row) in reach.iter_mut().enumerate() {
        let mut stack = vec![i];
        while let Some(x) = stack.pop() {
            for &(a, b) in &edges {
                if a == x && !row.get(b).copied().unwrap_or(true) {
                    if let Some(c) = row.get_mut(b) {
                        *c = true;
                    }
                    stack.push(b);
                }
            }
        }
    }
    let r = |i: usize, j: usize| reach.get(i).and_then(|x| x.get(j)).copied().unwrap_or(false);
    let ring = |i: usize| r(i, i);
    let rings = (0..n).filter(|&i| ring(i)).count();
    // Same ring = reachable both ways. Level = longest path over the rings made one (at most n rounds of relaxing).
    let mut lv = vec![0usize; n];
    for _ in 0..n {
        let mut moved = false;
        for &(a, b) in &edges {
            if r(a, b) && r(b, a) {
                continue;
            }
            let want = lv.get(a).copied().unwrap_or(0).saturating_add(1);
            // every member of b's ring rises with b
            for j in 0..n {
                if (j == b || (r(b, j) && r(j, b))) && lv.get(j).copied().unwrap_or(0) < want {
                    if let Some(x) = lv.get_mut(j) {
                        *x = want;
                    }
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
    (lv, rings)
}

/// One generation: places by levels (D113), each level at once against the snapshot with the accepted text of the
/// places it needs; looks; remakes and widenings in waves (four at most per level).
/// Gives (accepted, spares, left, template needs, waves).
#[allow(clippy::type_complexity, clippy::too_many_lines)]
fn generation(run: &Run, t: &Template, places: &[P], snap: &Path, gn: u32) -> Res<(BTreeMap<String, (P, String)>, BTreeMap<String, Vec<String>>, Vec<(String, String)>, Vec<String>, u32)> {
    let width = usize::try_from(run.cfg.n("width").unwrap_or(16)).unwrap_or(16);
    let strong = run.cfg.v.pointer("/models/strong").and_then(Value::as_str).unwrap_or("claude-fable-5-2").to_owned();
    let mut lists: BTreeMap<String, String> = BTreeMap::new();
    for p in places {
        let e = lists.entry(p.area.clone()).or_default();
        for line in run.map.around(&p.id, 20).lines() {
            if !line.starts_with("Tests that reach") && !e.lines().any(|x| x == line) {
                e.push_str(line);
                e.push('\n');
            }
        }
    }
    let tag = uuid()?;
    let system = |area: &str| {
        format!(
            "Run {tag}.\n\n{WORKER_FORM}\n\nThe codebase's conventions:\n{}\n\nThe request, word for word:\n{}\n\nThe template (closed for this round; every place follows it):\n{}\n\nThe area's list (package `{area}`; exact headers, made by a program):\n{}",
            run.conventions,
            run.request.trim(),
            render(t),
            lists.get(area).cloned().unwrap_or_default()
        )
    };
    let mut accepted: BTreeMap<String, (P, String)> = BTreeMap::new();
    let mut spares: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut left: Vec<(String, String)> = Vec::new();
    let mut tneeds: Vec<String> = Vec::new();
    let ids: Vec<String> = places.iter().map(|p| p.id.clone()).collect();
    let (lv, rings) = levels(&ids, &t.order);
    let top = lv.iter().copied().max().unwrap_or(0);
    run.fact("levels", json!({"gen": gn, "levels": top.saturating_add(1), "places_in_rings": rings, "per_level": (0..=top).map(|l| lv.iter().filter(|&&x| x == l).count()).collect::<Vec<_>>()}));
    let mut needs_of: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (a, b) in &t.order {
        needs_of.entry(b.as_str()).or_default().push(a.as_str());
    }
    // (place index, tail, try number, model)
    let start = |l: usize| -> Vec<(usize, String, u32, String)> { places.iter().enumerate().filter(|(k, _)| lv.get(*k) == Some(&l)).map(|(k, p)| (k, String::new(), 1, run.model_for(&p.kind()))).collect() };
    let mut level = 0usize;
    let mut todo = start(0);
    let mut level_waves = 0u32;
    let mut waves = 0u32;
    let mut widened: BTreeSet<usize> = BTreeSet::new();
    loop {
        if todo.is_empty() || level_waves >= 4 {
            for (k, _, _, _) in &todo {
                if let Some(p) = places.get(*k) {
                    left.push((p.id.clone(), "still open after the last wave".to_owned()));
                }
            }
            level = level.saturating_add(1);
            if level > top {
                break;
            }
            todo = start(level);
            level_waves = 0;
            continue;
        }
        waves = waves.saturating_add(1);
        level_waves = level_waves.saturating_add(1);
        // Asks: each place's own, plus variants on the first try (D117).
        let mut asks: Vec<Ask> = Vec::new();
        let mut owner: Vec<(usize, u32)> = Vec::new();
        let mut gate: Vec<Option<usize>> = Vec::new();
        let mut laps: Vec<Option<u64>> = Vec::new();
        let mut first_of: BTreeMap<(String, String), usize> = BTreeMap::new();
        for (k, tail, tr, model) in &todo {
            let Some(p) = places.get(*k) else { continue };
            // What the places it needs wrote in earlier levels of this round (D113's levels).
            let mut dep = String::new();
            for a in needs_of.get(p.id.as_str()).into_iter().flatten() {
                if let Some((q, text)) = accepted.get(*a) {
                    dep.push_str(&format!("`{}` in `{}`:\n```go\n{text}\n```\n", q.id, q.file));
                }
            }
            let tail = if dep.is_empty() { tail.clone() } else { format!("The code your place needs, as an earlier level of this round left it (exact, given by a program; the template still rules):\n{dep}\n{tail}") };
            let tail = &tail;
            let mut models = vec![model.clone()];
            if *tr == 1 {
                let m = run.variants(model, &p.kind());
                for alt in ["claude-sonnet-5-5", "claude-opus-5-5", "claude-haiku-5-5"] {
                    if models.len() >= m {
                        break;
                    }
                    if !models.iter().any(|x| x == alt) {
                        models.push(alt.to_owned());
                    }
                }
            }
            for (v, m) in models.iter().enumerate() {
                let idx = asks.len();
                let key = (p.area.clone(), m.clone());
                gate.push(first_of.get(&key).copied());
                first_of.entry(key).or_insert(idx);
                laps.push(run.lap(m));
                asks.push(Ask {
                    model: m.clone(),
                    system: system(&p.area),
                    prompt: work3::place_message(&p.file, run.map.lics.get(&p.id).map_or(0, |l| l.line), &format!("{} {}", p.word, p.qual), &p.current, "", tail),
                    name: format!("g{gn}-w{waves}-p{k}-t{tr}-v{v}"),
                });
                owner.push((*k, *tr));
            }
        }
        let got = req3::run_all(run.cfg, &run.streams(), &run.meter, &asks, &gate, &laps, width, &run.cap);
        // Program looks on every change, side by side in the check slots.
        let tried: Mutex<Vec<(usize, u32, Tried)>> = Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for ((k, tr), r) in owner.iter().copied().zip(got) {
                let Some(p) = places.get(k) else { continue };
                let tried = &tried;
                s.spawn(move || {
                    let (g, second) = match r {
                        Ok(x) => x,
                        Err(e) => {
                            run.fact("error", json!({"place": p.id, "error": e}));
                            return;
                        }
                    };
                    if let Some(o) = &second {
                        kept(run, "second start", &p.id, o, json!({"gen": gn}));
                    }
                    let answer = if g.refused.is_some() { Answer::Bad(format!("refused: {}", g.refused.clone().unwrap_or_default())) } else { work3::parse(&g.text) };
                    let answer = match answer {
                        Answer::Change(text) => match silent(run, t, p, &text) {
                            Some(why) => Answer::Template(format!("the template is silent here: {why}")),
                            None => Answer::Change(text),
                        },
                        a => a,
                    };
                    let looked = match &answer {
                        Answer::Change(text) => {
                            let file_src = read(&snap.join(&p.file)).unwrap_or_else(|_| format!("package {}\n", package_for(&run.map, &p.area)));
                            let new_src = match run.code.find(&file_src, &p.word, &p.qual) {
                                Some(i) => splice(&file_src, i.line, i.last_line, text),
                                None => splice(&file_src, 0, 0, text),
                            };
                            // The parent's imports back, for the look's import fix to prune (NOTES.md item 38).
                            let new_src = with_imports(&read(&run.fixed.join(&p.file)).unwrap_or_default(), &new_src);
                            let sel = if run.tests_absent || p.tests.is_empty() { Tests::Named(BTreeMap::new()) } else { Tests::Named(p.tests.clone()) };
                            run.bench.look(&format!("g{gn}-{}-{}", safe(&p.id), g.name), snap, &BTreeMap::from([(p.file.clone(), new_src)]), &[], &sel, snap, &format!("snap-g{gn}")).ok()
                        }
                        _ => None,
                    };
                    kept(run, "write", &p.id, &g, json!({"gen": gn, "try": tr, "answer": answer.kind(), "look": looked.as_ref().map(Looked::json),
                        "need": if let Answer::Need(n) = &answer { json!(n) } else { Value::Null },
                        "template_need": if let Answer::Template(w) = &answer { json!(w) } else { Value::Null }}));
                    if let Ok(mut v) = tried.lock() {
                        v.push((k, tr, Tried { model: g.model, answer, looked, model_look: None, faults: String::new() }));
                    }
                });
            }
        });
        let mut tried = tried.into_inner().unwrap_or_default();
        // The model look, with planted faults mixed in (D116).
        model_looks(run, t, places, &mut tried, gn, waves)?;
        let counts = run.planted.lock().map(|x| x.1 > 0).unwrap_or(false);
        // Sort out: accept, keep spares, remake, widen, or hold for the template.
        let mut next: Vec<(usize, String, u32, String)> = Vec::new();
        let mut by_place: BTreeMap<usize, Vec<(u32, Tried)>> = BTreeMap::new();
        for (k, tr, x) in tried {
            by_place.entry(k).or_default().push((tr, x));
        }
        for (k, xs) in by_place {
            let Some(p) = places.get(k) else { continue };
            let mut passers: Vec<String> = xs
                .iter()
                .filter_map(|(_, x)| match &x.answer {
                    Answer::Change(text) if x.looked.as_ref().is_some_and(|l| l.passed) && !(counts && x.model_look == Some(false)) => {
                        Some(x.looked.as_ref().and_then(|l| l.texts.get(&p.file)).map(|_| text.clone()).unwrap_or_else(|| text.clone()))
                    }
                    _ => None,
                })
                .collect();
            if !passers.is_empty() {
                passers.sort_by_key(|txt| lines_changed(&p.current, txt));
                let mut it = passers.into_iter();
                if let Some(best) = it.next() {
                    accepted.insert(p.id.clone(), (p.clone(), best));
                }
                let rest: Vec<String> = it.collect();
                if !rest.is_empty() {
                    spares.insert(p.id.clone(), rest);
                }
                continue;
            }
            let tr = xs.iter().map(|(t, _)| *t).max().unwrap_or(1);
            let first = xs.first().map(|(_, x)| x.clone());
            let Some(x) = first else { continue };
            match &x.answer {
                Answer::Template(w) => {
                    tneeds.push(format!("`{}`: {w}", p.id));
                    // Left too, so it runs again next generation even if the amendment does not name it (item 43).
                    left.push((p.id.clone(), format!("{HELD} {w}")));
                }
                Answer::Need(names) if !widened.contains(&k) => {
                    widened.insert(k);
                    next.push((k, widen(run, names), tr, x.model.clone()));
                }
                Answer::Need(names) => left.push((p.id.clone(), format!("still needs text after one widening: {}", names.join(", ")))),
                _ => {
                    let why = match (&x.answer, &x.looked) {
                        (Answer::Change(_), Some(l)) if !l.passed => format!("it failed the program's look ({}):\n{}", l.failed.clone().unwrap_or_default(), l.brief),
                        (Answer::Change(_), _) => format!("the model look found faults:\n{}", x.faults),
                        (Answer::Bad(b), _) => format!("it was not in the form ({b})"),
                        _ => "no usable answer".to_owned(),
                    };
                    if tr >= 3 {
                        left.push((p.id.clone(), format!("failed three tries; last: {why}")));
                    } else {
                        // D116: thrown away and made again from its licence with the failing output in its tail, once;
                        // after a second failure on the strongest model.
                        let model = if tr >= 2 { strong.clone() } else { x.model.clone() };
                        next.push((k, format!("An earlier answer for this place was thrown away: {why}"), tr.saturating_add(1), model));
                    }
                }
            }
        }
        todo = next;
    }
    Ok((accepted, spares, left, tneeds, waves))
}

/// The tail that widens a need: the exact text of each named item the map holds.
fn widen(run: &Run, names: &[String]) -> String {
    let mut s = String::from("Text you asked for (exact, made by a program):\n");
    let mut n = 0usize;
    for name in names {
        let bare = name.rsplit('.').next().unwrap_or(name);
        for id in run.map.by_name.get(bare).into_iter().flatten().take(3) {
            if let Some(l) = run.map.lics.get(id) {
                s.push_str(&format!("`{}` line {}:\n```go\n{}\n```\n", l.file, l.line, l.text.chars().take(8000).collect::<String>()));
                n = n.saturating_add(1);
            }
        }
    }
    if n == 0 {
        s.push_str("(none of these names is defined in the codebase; do not use them)\n");
    }
    s
}

/// The model look on every change that passed the program looks, with planted faults among them (D116). Sets each
/// change's verdict; counts the planted ones caught.
fn model_looks(run: &Run, t: &Template, places: &[P], tried: &mut [(usize, u32, Tried)], gn: u32, wave: u32) -> Res<()> {
    let model = run.cfg.v.pointer("/models/look").and_then(Value::as_str).unwrap_or("claude-opus-5-5").to_owned();
    let rate = run.cfg.v.pointer("/looks/plant_rate").and_then(Value::as_f64).unwrap_or(0.3);
    let width = usize::try_from(run.cfg.n("width").unwrap_or(16)).unwrap_or(16);
    let system = format!("{LOOK_FORM}\n\nThe codebase's conventions:\n{}\nThe request, word for word:\n{}\n\nThe template:\n{}", run.conventions, run.request.trim(), render(t));
    let mut asks: Vec<Ask> = Vec::new();
    let mut which: Vec<(Option<usize>, Option<String>)> = Vec::new(); // (index into tried, planted kind)
    let passing: Vec<usize> = tried.iter().enumerate().filter(|(_, (_, _, x))| matches!(x.answer, Answer::Change(_)) && x.looked.as_ref().is_some_and(|l| l.passed)).map(|(i, _)| i).collect();
    let len = passing.len();
    let n_plant = (1..=len).find(|k| f(u64::try_from(*k).unwrap_or(0)) >= f(u64::try_from(len).unwrap_or(0)) * rate).unwrap_or(len);
    let msg = |p: &P, before: &str, after: &str| format!("The place: `{}`.\n\nBefore:\n```go\n{}\n```\n\nAfter:\n```go\n{}\n```\n\nAnswer in the form.", p.id, if before.is_empty() { "(new)" } else { before }, if after.is_empty() { "(deleted)" } else { after });
    for &i in &passing {
        let Some((k, _, x)) = tried.get(i) else { continue };
        let (Some(p), Answer::Change(text)) = (places.get(*k), &x.answer) else { continue };
        asks.push(Ask { model: model.clone(), system: system.clone(), prompt: msg(p, &p.current, text), name: format!("look-g{gn}-w{wave}-{i}") });
        which.push((Some(i), None));
    }
    let mut order: Vec<usize> = passing;
    if let Ok(mut rng) = run.rng.lock() {
        rng.shuffle(&mut order);
    }
    let mut planted_n = 0usize;
    for &i in &order {
        if planted_n >= n_plant {
            break;
        }
        let Some((k, _, x)) = tried.get(i) else { continue };
        let (Some(p), Answer::Change(text)) = (places.get(*k), &x.answer) else { continue };
        let pl = match run.rng.lock() {
            Ok(mut rng) => plant3::plant(text, &mut rng),
            Err(_) => None,
        };
        let Some(pl) = pl else { continue };
        asks.push(Ask { model: model.clone(), system: system.clone(), prompt: msg(p, &p.current, &pl.text), name: format!("look-g{gn}-w{wave}-{i}-planted") });
        which.push((None, Some(pl.kind)));
        planted_n = planted_n.saturating_add(1);
    }
    if asks.is_empty() {
        return Ok(());
    }
    let gate: Vec<Option<usize>> = (0..asks.len()).map(|k| if k == 0 { None } else { Some(0) }).collect();
    let laps = vec![None; asks.len()];
    let got = req3::run_all(run.cfg, &run.streams(), &run.meter, &asks, &gate, &laps, width, &run.cap);
    for ((idx, planted), r) in which.into_iter().zip(got) {
        let Ok((g, _)) = r else { continue };
        let fault = g.text.lines().any(|l| l.trim().to_uppercase().starts_with("VERDICT:") && l.to_lowercase().contains("fault"));
        let faults = g.text.split_once("FAULTS:").map(|(_, x)| x.trim().to_owned()).unwrap_or_default();
        kept(run, "look", "", &g, json!({"gen": gn, "planted": planted, "fault": fault}));
        if planted.is_some() {
            if let Ok(mut pc) = run.planted.lock() {
                pc.0 = pc.0.saturating_add(1);
                if fault {
                    pc.1 = pc.1.saturating_add(1);
                }
            }
        } else if let Some(i) = idx
            && let Some((_, _, x)) = tried.get_mut(i)
        {
            x.model_look = Some(!fault);
            x.faults = faults;
        }
    }
    Ok(())
}

/// Puts the accepted changes together in one copy, in any order, and runs the whole check (D118). On a failure the
/// place at fault is traced, else found by splitting; a spare is swapped in and the check runs again. Gives (passed,
/// record, places at fault with why, the result's folder, the text chosen per place: a swapped-in spare is kept).
#[allow(clippy::type_complexity)]
fn assemble(run: &Run, t: &Template, accepted: &BTreeMap<String, (P, String)>, spares: &mut BTreeMap<String, Vec<String>>, snap: &Path, gn: u32) -> Res<(bool, Value, Vec<(String, String)>, PathBuf, BTreeMap<String, String>)> {
    let mut chosen: BTreeMap<String, String> = accepted.iter().map(|(k, (_, t))| (k.clone(), t.clone())).collect();
    let mut checks = 0u32;
    let mut record = Vec::new();
    let max_checks = u32::try_from(run.cfg.n("whole_checks_max").unwrap_or(6)).unwrap_or(6);
    loop {
        let dir = build_result(run, t, accepted, &chosen, &format!("result-g{gn}-c{checks}"))?;
        let changed = changed_files(&run.fixed, &dir)?;
        let fold = run.ctx.folder(&format!("whole-g{gn}-c{checks}"));
        let c = run.ctx.whole(&fold, &dir, &changed, &Halt::default())?;
        checks = checks.saturating_add(1);
        let passed = c.run.passed;
        record.push(json!({"check": checks, "passed": passed, "ms": c.run.t1.saturating_sub(c.run.t0), "set_aside": c.set_aside, "brief": c.run.steps.last().map(|s| s.brief.clone()).unwrap_or_default()}));
        run.fact("whole check", json!({"gen": gn, "check": checks, "passed": passed, "changed": changed.len(), "record": c.json()}));
        let open = stubs_in(&dir, &changed);
        if passed && open.is_empty() {
            fold.clear()?;
            return Ok((true, json!(record), Vec::new(), dir, chosen));
        }
        // A stub still in the result (a place held for the template, or left) is not a pass even when no test reaches
        // it (j3's f1 handed one back, NOTES.md item 45), and a failure on its panic is not its callers' fault:
        // splitting the accepted set would blame them (item 42). Those places run again in the next generation.
        if passed || hit_stub(&c.output) {
            fold.clear()?;
            run.fact("open stub", json!({"gen": gn, "check": checks, "files": open}));
            return Ok((false, json!(record), Vec::new(), dir, chosen));
        }
        // Trace the failure to the places it points at.
        let all: Vec<String> = run.ctx.trace(&fold.check, &c.output).into_iter().map(|(f2, w, q)| map3::id_of(&f2, &w, &q)).collect();
        fold.clear()?;
        let brief = c.run.steps.last().map(|s| s.brief.clone()).unwrap_or_default();
        let why = |ids: Vec<String>| -> Vec<(String, String)> { ids.into_iter().map(|id| (id, brief.chars().take(1500).collect::<String>())).collect() };
        let mut faulty: Vec<String> = all.iter().filter(|id| chosen.contains_key(*id)).cloned().collect();
        // The failure is only in code no accepted change wrote: a place of the template not accepted (left with its
        // old text), or, when the build itself failed, code the template missed (tests aside). It is theirs, not a
        // piece to find by splitting, and it goes back as a need (item 48). Other code named in the output (a log
        // line, a callee) does not count.
        let built = c.run.steps.last().is_some_and(|s| !s.name.starts_with("build"));
        let unwritten: BTreeSet<String> = places_of(run, t).into_iter().map(|p| p.id).filter(|id| !chosen.contains_key(id)).collect();
        // After a build that passed, a failing test names itself, so only an unwritten place outside test files counts.
        // When the build failed, the error line is in the named item's own text, test files included (item 52).
        let open: Vec<String> = all
            .into_iter()
            .filter(|id| !chosen.contains_key(id) && (!built || (unwritten.contains(id) && !id.split('#').next().unwrap_or_default().ends_with("_test.go"))))
            .collect();
        if faulty.is_empty() && !open.is_empty() {
            run.fact("open place", json!({"gen": gn, "check": checks, "places": open}));
            return Ok((false, json!(record), why(open), dir, chosen));
        }
        if faulty.is_empty() && checks < max_checks {
            faulty = split(run, snap, accepted, &chosen, gn, &mut checks, max_checks)?;
        }
        if faulty.is_empty() {
            // Nothing named: the failure still goes to the head (sentence 10), so the loop cannot end on it silently.
            return Ok((false, json!(record), why(vec!["the whole result".to_owned()]), dir, chosen));
        }
        // Swap in a spare where there is one (D118: "swap in a spare, then remake").
        let mut swapped = false;
        for id in &faulty {
            if let Some(list) = spares.get_mut(id)
                && !list.is_empty()
            {
                let s = list.remove(0);
                chosen.insert(id.clone(), s);
                swapped = true;
                run.fact("spare", json!({"gen": gn, "place": id}));
            }
        }
        if !swapped || checks >= max_checks {
            return Ok((false, json!(record), why(faulty), dir, chosen));
        }
    }
}

/// The result folder: the parent, the template's entries, then every chosen change put at its place.
fn build_result(run: &Run, t: &Template, accepted: &BTreeMap<String, (P, String)>, chosen: &BTreeMap<String, String>, name: &str) -> Res<PathBuf> {
    let dir = run.scratch.join(name);
    remove(&dir)?;
    clone_dir(&run.fixed, &dir)?;
    crate::util::cmd("chmod", &["-R", "u+w", &dir.to_string_lossy()], None)?;
    apply_entries(&run.code, &run.map, &dir, t)?;
    for (id, text) in chosen {
        if let Some((p, _)) = accepted.get(id) {
            put(&run.code, &run.map, &dir, &p.file, &p.word, &p.qual, text)?;
        }
    }
    tidy(run, &dir)?;
    Ok(dir)
}

/// The fixed snapshot of generation `gn`: the parent, the template's entries, the changes accepted before, the format
/// and import fix (NOTES.md item 34), and the round's places that no longer build as stubs (`stub_broken`). Gives the
/// folder and the fact about it.
fn snapshot(run: &Run, tmpl: &Template, accepted: &BTreeMap<String, (P, String)>, gen_places: &[P], gn: u32) -> Res<(PathBuf, Value)> {
    let snap = run.scratch.join(format!("snap-g{gn}"));
    remove(&snap)?;
    clone_dir(&run.fixed, &snap)?;
    crate::util::cmd("chmod", &["-R", "u+w", &snap.to_string_lossy()], None)?;
    apply_entries(&run.code, &run.map, &snap, tmpl)?;
    for (p, text) in accepted.values() {
        if !gen_places.iter().any(|x| x.id == p.id) {
            put(&run.code, &run.map, &snap, &p.file, &p.word, &p.qual, text)?;
        }
    }
    tidy(run, &snap)?;
    let t0 = now();
    let (stubbed, failing) = stub_broken(run, &snap, gen_places)?;
    Ok((snap, json!({"gen": gn, "stubbed": stubbed, "still_failing": failing, "ms": now().saturating_sub(t0)})))
}

/// The round's snapshot made to build (`3-snap-stubs`, a reading of D113's "the template built as stubs"): a place of
/// this round whose old text no longer builds against the template (it uses a name the template removed or changed)
/// is put there as its stub, its header over a body that panics. Every place of the round is rewritten against this
/// snapshot, so its program look then meets its own faults and not its neighbours' (NOTES.md item 36). The result is
/// built from the real changes, never from these stubs. Gives the places stubbed and the packages that still fail.
fn stub_broken(run: &Run, snap: &Path, places: &[P]) -> Res<(Vec<String>, Vec<String>)> {
    let areas: BTreeSet<String> = places.iter().map(|p| p.area.clone()).collect();
    let env = run.bench.spec.env(&run.work_cache);
    let outf = run.scratch.join("snap-out.txt");
    let mut stubbed: Vec<String> = Vec::new();
    let mut failing = Vec::new();
    for a in &areas {
        let Some((m, pkg)) = crate::bench3::go_pkg(snap, a) else { continue };
        let mut built = false;
        let mut last = String::new();
        for _ in 0..100 {
            // `go build -gcflags=-e` gives every compile error of the code at once; `go vet` then the tests' (it stops at
            // the first).
            // The job's flags are `go vet`'s (e1: `-tests=false`); `go build` refuses them (NOTES.md item 40).
            let build = vec!["go".to_owned(), "build".to_owned(), "-gcflags=-e".to_owned(), "-o".to_owned(), "/dev/null".to_owned(), pkg.clone()];
            let vet = [vec!["go".to_owned(), "vet".to_owned()], run.bench.spec.vet_flags.clone(), vec![pkg.clone()]].concat();
            let mut text = None;
            for argv in [build, vet] {
                if !crate::check::run_one("snapshot build", &argv, &snap.join(&m), &env, now().saturating_add(900_000), &outf)?.ok {
                    text = Some(read(&outf).unwrap_or_default());
                    break;
                }
            }
            let Some(text) = text else {
                built = true;
                break;
            };
            last = crate::util::last_lines(&text, 4);
            let mut touched = Vec::new();
            for (file, line, _) in located(&text, snap, &run.ctx.modules) {
                let Some(id) = item_at(&run.code, snap, &file, line) else { continue };
                let Some(p) = places.iter().find(|p| p.id == id && !p.new) else { continue };
                let Some(l) = run.map.lics.get(&id) else { continue };
                if stubbed.contains(&id) {
                    continue; // its header itself does not build: the template must list it
                }
                put(&run.code, &run.map, snap, &p.file, &p.word, &p.qual, &stub(&l.header))?;
                stubbed.push(id);
                touched.push(p.file.clone());
            }
            if touched.is_empty() {
                break;
            }
            tidy_files(run, snap, &touched)?;
        }
        if !built {
            failing.push(format!("{a}: {last}"));
        }
    }
    Ok((stubbed, failing))
}

/// `src` with every import of `parent` it lacks put back in its import block. A stub in the round's snapshot can leave
/// an import unused, so `tidy` drops it; when a worker's text uses it again, `gopls imports` adds nothing at all if any
/// one missing name cannot be resolved (seen with an internal package), so the look gets the parent's imports and the
/// fixer only prunes the ones left unused (NOTES.md item 38).
fn with_imports(parent: &str, src: &str) -> String {
    let specs = |t: &str| -> Vec<String> {
        let mut v = Vec::new();
        let mut inside = false;
        for l in t.lines() {
            let x = l.trim();
            if inside {
                if x == ")" {
                    inside = false;
                } else if x.contains('"') && !x.starts_with("//") {
                    v.push(x.to_owned());
                }
            } else if x == "import (" {
                inside = true;
            } else if let Some(one) = x.strip_prefix("import ") {
                v.push(one.trim().to_owned());
            }
        }
        v
    };
    let have = specs(src);
    let lack: Vec<String> = specs(parent).into_iter().filter(|x| !have.contains(x)).collect();
    if lack.is_empty() {
        return src.to_owned();
    }
    let block: String = lack.iter().map(|x| format!("\t{x}\n")).collect();
    if let Some(at) = src.find("\nimport (\n") {
        let cut = at.saturating_add("\nimport (\n".len());
        return format!("{}{block}{}", src.get(..cut).unwrap_or_default(), src.get(cut..).unwrap_or_default());
    }
    match src.find("\npackage ").map(|a| a.saturating_add(1)).or_else(|| src.starts_with("package ").then_some(0)) {
        Some(pk) => {
            let end = src.get(pk..).and_then(|r| r.find('\n')).map_or(src.len(), |e| pk.saturating_add(e));
            format!("{}\n\nimport (\n{block}){}", src.get(..end).unwrap_or_default(), src.get(end..).unwrap_or_default())
        }
        None => src.to_owned(),
    }
}

/// Go's formatting and imports on every Go file `dir` changed against the fixed folder, as a program does at every
/// place (§4.7 "format and automatic fixes"); the template's stub build gets the same (NOTES.md item 29).
fn tidy(run: &Run, dir: &Path) -> Res<()> {
    tidy_files(run, dir, &changed_files(&run.fixed, dir)?)
}

/// `tidy` on the given files only.
fn tidy_files(run: &Run, dir: &Path, files: &[String]) -> Res<()> {
    let env = run.bench.spec.env(&run.work_cache);
    for fl in files.iter().filter(|x| x.ends_with(".go") && dir.join(x).is_file()) {
        crate::check::run_one("format", &["gofmt".to_owned(), "-w".to_owned(), dir.join(fl).to_string_lossy().into_owned()], dir, &env, now().saturating_add(120_000), &run.scratch.join("fmt.txt"))?;
        if let (Some(fixer), Some((m, _))) = (&run.bench.import_fix, crate::bench3::go_pkg(dir, &area_of(fl))) {
            crate::check::run_one("imports", &[fixer.clone(), "imports".to_owned(), "-w".to_owned(), dir.join(fl).to_string_lossy().into_owned()], &dir.join(m), &env, now().saturating_add(120_000), &run.scratch.join("imp.txt"))?;
        }
    }
    Ok(())
}

/// Splits the accepted set in halves to name the place at fault (D118). Gives the places named; empty when no half
/// fails alone (a fault of two places: both are given, to be made one place).
/// Splits the set to name the place at fault (D118). Each half is put on the generation's snapshot, which builds with
/// every open place a stub, so the other half's absence breaks nothing; a half whose tests only reach a stub has not
/// failed ("splitting names a piece only when one fails alone"; NOTES.md item 46).
fn split(run: &Run, snap: &Path, accepted: &BTreeMap<String, (P, String)>, chosen: &BTreeMap<String, String>, gn: u32, checks: &mut u32, max: u32) -> Res<Vec<String>> {
    let mut set: Vec<String> = chosen.keys().cloned().collect();
    // The snapshot alone first: if it fails without any of the changes, no half can be told apart (item 48).
    if set.len() > 1 && *checks < max {
        let dir = run.scratch.join(format!("split-g{gn}-base"));
        remove(&dir)?;
        clone_dir(snap, &dir)?;
        let changed = changed_files(&run.fixed, &dir)?;
        let fold = run.ctx.folder(&format!("split-g{gn}-base"));
        let c = run.ctx.whole(&fold, &dir, &changed, &Halt::default())?;
        *checks = checks.saturating_add(1);
        let failed = !c.run.passed && !hit_stub(&c.output);
        fold.clear()?;
        remove(&dir)?;
        if failed {
            run.fact("split named nothing", json!({"gen": gn, "why": "the snapshot fails without the changes", "brief": c.run.steps.last().map(|s| s.brief.clone()).unwrap_or_default()}));
            return Ok(Vec::new());
        }
    }
    while set.len() > 1 && *checks < max {
        let half = set.len().checked_div(2).unwrap_or(1);
        let (a, b) = set.split_at(half);
        let halves = [a.to_vec(), b.to_vec()];
        let mut fail_a = false;
        for part in halves {
            let sub: BTreeMap<String, String> = chosen.iter().filter(|(k, _)| part.contains(*k)).map(|(k, v)| (k.clone(), v.clone())).collect();
            let dir = run.scratch.join(format!("split-g{gn}-c{checks}"));
            remove(&dir)?;
            clone_dir(snap, &dir)?;
            for (id, text) in &sub {
                if let Some((p, _)) = accepted.get(id) {
                    put(&run.code, &run.map, &dir, &p.file, &p.word, &p.qual, text)?;
                }
            }
            tidy(run, &dir)?;
            let changed = changed_files(&run.fixed, &dir)?;
            let fold = run.ctx.folder(&format!("split-g{gn}-c{checks}"));
            let c = run.ctx.whole(&fold, &dir, &changed, &Halt::default())?;
            *checks = checks.saturating_add(1);
            let failed = !c.run.passed && !hit_stub(&c.output);
            fold.clear()?;
            remove(&dir)?;
            run.fact("split", json!({"gen": gn, "part": part, "passed": c.run.passed, "failed": failed}));
            if failed {
                set = part;
                fail_a = true;
                break;
            }
        }
        if !fail_a {
            // Both halves pass: two places that fail only together are one fault (D118); in a larger set the split
            // names nothing rather than blaming every place in it (item 48).
            if set.len() > 2 {
                run.fact("split named nothing", json!({"gen": gn, "places": set.len()}));
                return Ok(Vec::new());
            }
            run.fact("pair fault", json!({"gen": gn, "places": set}));
            return Ok(set);
        }
    }
    Ok(set)
}

/// Files that differ between two trees (from the root), and files only in `b`; files only in `a` are given too.
pub(crate) fn changed_files(a: &Path, b: &Path) -> Res<Vec<String>> {
    let o = std::process::Command::new("diff").args(["-rq", "-x", ".git", "-x", ".kit3-*"]).arg(a).arg(b).output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&o.stdout);
    let (sa, sb) = (format!("{}/", a.display()), format!("{}/", b.display()));
    let mut out = Vec::new();
    for l in text.lines() {
        if let Some(rest) = l.strip_prefix("Files ") {
            if let Some(x) = rest.split(" and ").next().and_then(|p| p.strip_prefix(&sa)) {
                out.push(x.to_owned());
            }
        } else if let Some(rest) = l.strip_prefix("Only in ")
            && let Some((dir, name)) = rest.split_once(": ")
        {
            let d = format!("{dir}/");
            let rel = d.strip_prefix(&sb).or_else(|| d.strip_prefix(&sa)).map(|r| format!("{r}{name}"));
            if let Some(r) = rel {
                out.push(r.trim_start_matches('/').to_owned());
            } else if d == sb || d == sa {
                out.push(name.to_owned());
            }
        }
    }
    // `diff` names a folder only one side has, not its files: every caller works on files (tidy, the whole check, the
    // hand-back), so such a folder is given as the files under it (NOTES.md item 40).
    let mut files = Vec::new();
    for x in out {
        let side = [a.join(&x), b.join(&x)].into_iter().find(|d| d.is_dir());
        match side {
            Some(d) => files_under(&d, &x, &mut files)?,
            None => files.push(x),
        }
    }
    files.sort();
    files.dedup();
    Ok(files)
}

/// Every file under `dir`, as paths `rel/…`.
fn files_under(dir: &Path, rel: &str, out: &mut Vec<String>) -> Res<()> {
    for e in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let e = e.map_err(|e| e.to_string())?;
        let name = format!("{rel}/{}", e.file_name().to_string_lossy());
        if e.path().is_dir() {
            files_under(&e.path(), &name, out)?;
        } else {
            out.push(name);
        }
    }
    Ok(())
}

/// The hand-back (sentence 12): the person's files (a copy of the job's user's code) change once, after the whole check
/// passed on exactly this result; the earlier state is kept beside them.
fn hand_back(run: &Run, user_template: &Path, result: &Path) -> Res<Value> {
    let user = run.scratch.join("user");
    let before = run.scratch.join("user-before");
    remove(&user)?;
    remove(&before)?;
    clone_dir(user_template, &user)?;
    clone_dir(user_template, &before)?;
    let changed = changed_files(&run.fixed, result)?;
    for fl in &changed {
        let src = result.join(fl);
        if src.is_file() {
            write(&user.join(fl), &read(&src)?)?;
        } else if user.join(fl).is_file() {
            std::fs::remove_file(user.join(fl)).map_err(|e| format!("{fl}: {e}"))?;
        }
    }
    let after = tree_hash(&user)?;
    let res = tree_hash(result)?;
    Ok(json!({"handed_back": true, "files": changed, "user_copy": user.to_string_lossy(), "earlier_state": before.to_string_lossy(), "user_tree": after.0, "result_tree": res.0}))
}

/// `HANDBACK.md`, printed from the kept facts (D121).
fn handback_text(run: &Run, row: &Value, accepted: &BTreeMap<String, (P, String)>, left: &[(String, String)]) -> String {
    let mut s = format!("# Hand-back: job {} (run {})\n\nPrinted by the program from `facts.jsonl` and `row.json`; every line below is a kept fact.\n\n", run.id, run.tag);
    s.push_str(&format!("- Whole check: **{}**.\n", if row.get("ok").and_then(Value::as_bool) == Some(true) { "passed on exactly the handed-back result" } else { "did not pass; nothing was handed back" }));
    if run.tests_absent {
        s.push_str("- This codebase has no tests in the job's copy: no look by tests could be bought (D124; section 14, point 7). Only the build and the model look checked the places.\n");
    }
    if row.get("small_job").and_then(Value::as_bool) == Some(true) {
        s.push_str("- The scan found a small job (few places, one package): D124's limiting case; it ran through the same parts.\n");
    }
    s.push_str(&format!("- Places accepted: {}. Generations: {}. Waves: {}.\n", accepted.len(), row.get("generations").unwrap_or(&Value::Null), row.get("waves").unwrap_or(&Value::Null)));
    let ml = row.get("model_look").cloned().unwrap_or_default();
    s.push_str(&format!("- The model look caught {} of {} planted faults; it {} as a look in this job.\n", ml.get("caught").unwrap_or(&Value::Null), ml.get("planted").unwrap_or(&Value::Null), if ml.get("counts").and_then(Value::as_bool) == Some(true) { "counted" } else { "did not count" }));
    if !left.is_empty() {
        s.push_str("\n## Not done\n\n");
        for (id, why) in left {
            s.push_str(&format!("- `{id}`: {}\n", why.lines().next().unwrap_or_default()));
        }
    }
    s.push_str("\n## Places written\n\n");
    for (id, (p, _)) in accepted {
        s.push_str(&format!("- `{id}` ({})\n", p.kind()));
    }
    s.push_str(&format!("\n## Cost against the floors (D122)\n\n- Tokens: {}\n- Charge (weekly-meter points, design weights): {:.4}\n- Floors: {}\n", row.get("usage").unwrap_or(&Value::Null), row.get("charge").and_then(Value::as_f64).unwrap_or(0.0), row.get("floors").unwrap_or(&Value::Null)));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_is_read() {
        let t = "ENTRY: t1\nKIND: signature\nFILE: a/a.go\nPLACES: a/a.go#func Price b/b.go#func Total\n<<<TEXT\nfunc Price(n int, cur string) int {\nTEXT>>>\n\nENTRY: t2\nKIND: convention\nFILE: -\nPLACES: \n<<<TEXT\nPrices are in cents.\nTEXT>>>\n\nPLACE: a/a.go#func Price\nPLACE: b/b.go#func Total\nNEW: a/a.go#func Round\nORDER: a/a.go#func Price -> b/b.go#func Total\nDROP: c/c.go#func X\n";
        let (tm, problems) = parse_template(t);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(tm.entries.len(), 2);
        assert_eq!(tm.entries.first().map(|e| e.places.clone()), Some(vec!["a/a.go#func Price".to_owned(), "b/b.go#func Total".to_owned()]));
        assert_eq!(tm.places.len(), 2);
        assert_eq!(tm.new, vec!["a/a.go#func Round".to_owned()]);
        assert_eq!(tm.order.len(), 1);
        assert_eq!(tm.drop.len(), 1);
        // `-` or `none` for an entry that bears on no place is an empty list (NOTES.md item 28).
        let (none, _) = parse_template("ENTRY: t3\nKIND: removed\nFILE: a/a.go\nPLACES: -\n<<<TEXT\nfunc Old\nTEXT>>>\n\nENTRY: t4\nKIND: removed\nFILE: a/b.go\nPLACES: none\n<<<TEXT\nfunc Gone\nTEXT>>>\n");
        assert!(none.entries.iter().all(|e| e.places.is_empty()), "{:?}", none.entries.iter().map(|e| e.places.clone()).collect::<Vec<_>>());
        assert_eq!(stub("func Price(n int) int {"), "func Price(n int) int {\n\tpanic(\"kit3: stub\")\n}");
        // A test that reached a stub (j9's f1, generation 1) is told apart from a real failure (NOTES.md item 42).
        assert!(hit_stub("--- FAIL: TestAdMultiplierZipsPeopleToOutputs (0.00s)\npanic: kit3: stub [recovered, repanicked]\n"));
        assert!(!hit_stub("--- FAIL: TestPrice (0.00s)\n    price_test.go:12: got 3, want 4\n"));
        // A stub no test reaches is still found in the result (j3's f1 handed one back, NOTES.md item 45).
        let dir = std::env::temp_dir().join(format!("kit3-stubs-{}", std::process::id()));
        let wrote = crate::util::write(&dir.join("a/a.go"), &format!("package a\n\n{}\n", stub("func New() int {")))
            .and_then(|()| crate::util::write(&dir.join("b/b.go"), "package b\n\nfunc B() {}\n"));
        let got = stubs_in(&dir, &["a/a.go".to_owned(), "b/b.go".to_owned(), "gone.go".to_owned()]);
        std::fs::remove_dir_all(&dir).unwrap_or_default();
        assert!(wrote.is_ok());
        assert_eq!(got, vec!["a/a.go".to_owned()]);
        assert_eq!(lines_changed("a\nb", "a\nc\nd"), 2);
    }

    #[test]
    fn an_amendment_touches_only_the_entries_it_changed() {
        // j9's f1: the amendment rewrote one entry, yet every place of every entry ran again (NOTES.md item 43).
        let e = |id: &str, kind: &str, file: &str, text: &str| format!("ENTRY: {id}\nKIND: {kind}\nFILE: {file}\nPLACES: a/a.go#func A\n<<<TEXT\n{text}\nTEXT>>>\n\n");
        let keep = e("t1", "signature", "a/a.go", "func Price(n int) int {");
        let (before, _) = parse_template(&[keep.clone(), e("t2", "convention", "-", "Prices are in cents."), e("t3", "var", "a/a.go", "var pricer Pricer")].concat());
        let (after, _) = parse_template(&[keep, e("t2", "convention", "-", "Prices are in whole cents."), e("t4", "type", "a/a.go", "type Pricer interface{}")].concat());
        let got: Vec<(String, String)> = changed_entries(&before, &after).iter().map(|x| (x.kind.clone(), x.text.clone())).collect();
        assert_eq!(got, vec![
            ("convention".to_owned(), "Prices are in whole cents.".to_owned()),
            ("type".to_owned(), "type Pricer interface{}".to_owned()),
            ("convention".to_owned(), "Prices are in cents.".to_owned()),
            ("var".to_owned(), "var pricer Pricer".to_owned()),
        ]);
        assert!(changed_entries(&after, &after).is_empty());
    }

    #[test]
    fn a_folder_one_side_has_is_given_as_its_files() -> Res<()> {
        let root = std::env::temp_dir().join(format!("kit3-changed-{}", std::process::id()));
        let (a, b) = (root.join("a"), root.join("b"));
        crate::util::write(&a.join("keep.go"), "package k\n")?;
        crate::util::write(&a.join("gone/old.go"), "package gone\n")?;
        crate::util::write(&b.join("keep.go"), "package k\n\n// changed\n")?;
        crate::util::write(&b.join("internal/deref/deref.go"), "package deref\n")?;
        crate::util::write(&b.join("internal/deref/sub/x.go"), "package sub\n")?;
        let got = changed_files(&a, &b)?;
        std::fs::remove_dir_all(&root).unwrap_or_default();
        assert_eq!(got, vec!["gone/old.go", "internal/deref/deref.go", "internal/deref/sub/x.go", "keep.go"]);
        Ok(())
    }

    #[test]
    fn a_place_gets_back_the_parents_imports() {
        let parent = "package runs\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tcs \"pkg/creditservice\"\n)\n\nfunc A() {}\n";
        let snap = "package runs\n\nimport (\n\t\"fmt\"\n)\n\nfunc A() { errors.Is(nil, nil) }\n";
        let got = with_imports(parent, snap);
        assert!(got.contains("\t\"errors\"\n") && got.contains("\tcs \"pkg/creditservice\"\n") && got.matches("\"fmt\"").count() == 1, "{got}");
        let bare = with_imports(parent, "// Package runs.\npackage runs\n\nfunc A() {}\n");
        assert!(bare.starts_with("// Package runs.\npackage runs\n\nimport (\n\t\"errors\"\n"), "{bare}");
        assert_eq!(with_imports("package a\n", snap), snap);
        assert_eq!(with_imports("package a\n\nimport \"fmt\"\n", snap), snap);
    }

    #[test]
    fn vet_and_compiler_lines_are_both_located() -> Res<()> {
        let root = std::env::temp_dir().join(format!("kit3-located-{}", std::process::id()));
        crate::util::write(&root.join("svc/src/a/a.go"), "package a\n")?;
        let out = "# m/src/a\nvet: src/a/a.go:646:27: s.T undefined\nsrc/a/a.go:4:2: \"time\" imported and not used\n";
        let got = located(out, &root, &["svc".to_owned()]);
        std::fs::remove_dir_all(&root).unwrap_or_default();
        assert_eq!(got.iter().map(|(f, l, _)| (f.as_str(), *l)).collect::<Vec<_>>(), vec![("svc/src/a/a.go", 646), ("svc/src/a/a.go", 4)]);
        Ok(())
    }

    #[test]
    fn levels_follow_true_dependence_and_rings_share_one() {
        let ids: Vec<String> = ["a", "b", "c", "d", "e"].iter().map(|s| (*s).to_owned()).collect();
        let o = |x: &[(&str, &str)]| x.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect::<Vec<_>>();
        // a -> b -> c; d alone; an edge to a place not in the round is ignored.
        assert_eq!(levels(&ids, &o(&[("a", "b"), ("b", "c"), ("x", "d")])), (vec![0, 1, 2, 0, 0], 0));
        // b and c need each other (a ring): one level, after a; e after the ring.
        assert_eq!(levels(&ids, &o(&[("a", "b"), ("b", "c"), ("c", "b"), ("c", "e")])), (vec![0, 1, 1, 0, 2], 2));
        assert_eq!(levels(&ids, &[]), (vec![0; 5], 0));
    }
}
