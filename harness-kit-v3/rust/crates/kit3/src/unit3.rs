//! 3-U, the unit (section 11, no. 6): "the pass share and the charge per landed place of one request against a short
//! session, per kind and model; request times and their spread." D111 ends if "on the same real places a one-request
//! worker's charge per landed place, all tries counted, is not below a short session's; or more than about half the
//! places still answer 'I need' after one widening."
//!
//! The places are the functions and methods each job's reference commit changed or added. Each is set back to the
//! parent's text (or taken out, when new) in a copy of the reference tree, so everything else of the change is in
//! place; the program looks then grade a written place by the reference's own build and tests (`3-U-places`).
//! Shared decisions come from a template a program cut from the reference change: the new and changed headers, and
//! the changed types, constants and variables whole (`3-U-template`), so the unit is measured apart from the head
//! (D123: the unit before the template). Arms (`3-U-arms`): one request on each of `unit.models`, with one remake
//! after a failed look and one widening after a need (D116: two tries); and a short session on `unit.session_model`
//! with read-only tools in a copy where the commit's test files are at the parent's text, three proposals at most,
//! each failure sent back in a few lines (kit2's sorter).
//!
//! `kit3 unit --config build/config.json run [--only f1,f3] [--arms one,session]`, then `report`.

use crate::bench3::{Bench, Looked, Tests, splice};
use crate::check::{clone_dir, remove};
use crate::config::Config;
use crate::dispatch4::{Halt, SharedCap, run_prog_shared};
use crate::gosort::safe;
use crate::job4::{Lang, Spec};
use crate::lang4::Code;
use crate::map3::{self, Map};
use crate::req3::{self, Ask, Got, Meter};
use crate::session::{self, Mode, Opts, Usage};
use crate::util::{Res, append_jsonl, f, jsonl, now, read, read_json, uuid, write};
use crate::work3::{self, Answer, WORKER_FORM};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// One place of the unit test.
#[derive(Debug, Clone)]
struct Place {
    job: String,
    id: String,
    file: String,
    area: String,
    word: String,
    qual: String,
    /// Lines of the item in the reference tree.
    line: usize,
    last_line: usize,
    new: bool,
    parent_text: String,
    ref_text: String,
    /// The check base: the reference tree with this place set back.
    check_base: PathBuf,
    /// The session's folder base: the check base with the commit's test files at the parent's text.
    worker_base: PathBuf,
}

impl Place {
    fn kind(&self) -> String {
        format!("{} {}", if self.word == "func" && self.qual.contains('.') { "method" } else { self.word.as_str() }, if self.new { "new" } else { "changed" })
    }
}

/// One job's unit material.
struct JobU {
    id: String,
    request: String,
    template: String,
    reference: PathBuf,
    map: Map,
    bench: Bench,
    places: Vec<Place>,
    lists: BTreeMap<String, String>,
}

/// The weights of the meter per million tokens (section 3): fresh per model, and a cached re-read.
pub(crate) fn charge(cfg: &Config, model: &str, u: &Usage) -> f64 {
    let w = cfg.v.get("weights").cloned().unwrap_or_default();
    let key = ["fable", "opus", "sonnet", "haiku"].into_iter().find(|k| model.contains(k)).unwrap_or("opus");
    let wf = w.get(key).and_then(Value::as_f64).unwrap_or(0.43);
    let wc = w.get("cached").and_then(Value::as_f64).unwrap_or(0.0046);
    let fresh = u.input.saturating_add(u.cache_write).saturating_add(u.output);
    (f(fresh) * wf + f(u.cache_read) * wc) / 1_000_000.0
}

/// The jobs' kit2 config.
pub(crate) fn jobs_cfg(cfg: &Config) -> Res<Config> {
    let p = cfg.s("jobs_config")?;
    let abs = if Path::new(&p).is_absolute() { PathBuf::from(&p) } else { cfg.out(&p) };
    Config::load(&["--config".to_owned(), abs.to_string_lossy().into_owned()])
}

/// A job's spec and facts.
pub(crate) fn job_facts(jcfg: &Config, id: &str) -> Res<(Spec, Value, PathBuf)> {
    let spec = Spec::all(jcfg)?.into_iter().find(|s| s.id == id).ok_or_else(|| format!("no job {id}"))?;
    let dir = jcfg.out(&format!("jobs/{id}"));
    let j = read_json(&dir.join("job.json"))?;
    Ok((spec, j, dir))
}

/// The files the commit changed, from `job.json`.
pub(crate) fn changed_files(j: &Value) -> Vec<String> {
    let v = j.get("changed").cloned().unwrap_or_default();
    let v = v.as_str().and_then(|s| serde_json::from_str::<Value>(s).ok()).unwrap_or(v);
    v.as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
}

/// The unit's material for one job: places, template, lists, copies.
fn prepare(cfg: &Config, jcfg: &Config, id: &str, scratch: &Path) -> Res<JobU> {
    let (spec, j, dir) = job_facts(jcfg, id)?;
    if spec.lang != Lang::Go {
        return Err(format!("{id}: the unit test reads Go only"));
    }
    let path = |k: &str| j.get(k).and_then(Value::as_str).map(PathBuf::from).ok_or_else(|| format!("{id}: job.json has no `{k}`"));
    let (fixed, reference, gocache) = (path("fixed")?, path("reference")?, path("gocache")?);
    let request = read(&dir.join("request.md"))?;
    let code = Code::new(Lang::Go)?;
    let map = map3::build(&code, &reference);
    let tests_changed: Vec<String> = changed_files(&j).into_iter().filter(|f| f.ends_with("_test.go")).collect();
    let mut places = Vec::new();
    let mut tmpl: Vec<String> = Vec::new();
    let touched: BTreeSet<String> = changed_files(&j).into_iter().collect();
    for l in map.lics.values().filter(|l| !l.test && touched.contains(&l.file)) {
        let psrc = read(&fixed.join(&l.file)).unwrap_or_default();
        let old = code.find(&psrc, &l.word, &l.qual);
        let old_text = old.as_ref().map(|i| i.text(&psrc).to_owned()).unwrap_or_default();
        if old.is_some() && old_text == l.text {
            continue;
        }
        let new = old.is_none();
        if l.word != "func" {
            tmpl.push(format!("- {} `{}` in `{}`, exact text:\n```go\n{}\n```", if new { "new" } else { "changed" }, l.qual, l.file, l.text));
            continue;
        }
        let old_head = old.as_ref().map(|i| code.header(&psrc, i)).unwrap_or_default();
        if new {
            tmpl.push(format!("- new function in `{}`: `{}`", l.file, map3::one_line(&l.header, 600)));
        } else if old_head != l.header {
            tmpl.push(format!("- changed signature in `{}`: `{}` becomes `{}`", l.file, map3::one_line(&old_head, 600), map3::one_line(&l.header, 600)));
        }
        places.push(Place {
            job: id.to_owned(),
            id: l.id.clone(),
            file: l.file.clone(),
            area: l.area.clone(),
            word: l.word.clone(),
            qual: l.qual.clone(),
            line: l.line,
            last_line: l.last_line,
            new,
            parent_text: old_text,
            ref_text: l.text.clone(),
            check_base: PathBuf::new(),
            worker_base: PathBuf::new(),
        });
    }
    // Deleted items are template matters too.
    for f in changed_files(&j).iter().filter(|f| f.ends_with(".go") && !f.ends_with("_test.go")) {
        let (psrc, rsrc) = (read(&fixed.join(f)).unwrap_or_default(), read(&reference.join(f)).unwrap_or_default());
        for i in code.items(&psrc) {
            if code.find(&rsrc, code.word(i.kind), &code.qual(&i)).is_none() {
                tmpl.push(format!("- removed: `{} {}` in `{f}`", code.word(i.kind), code.qual(&i)));
            }
        }
    }
    // Copies: the check base and the session's base per place.
    for p in &mut places {
        let root = scratch.join("bases").join(id).join(safe(&p.id));
        remove(&root)?;
        std::fs::create_dir_all(&root).map_err(|e| format!("{}: {e}", root.display()))?;
        let (cb, wb) = (root.join("check"), root.join("worker"));
        clone_dir(&reference, &cb)?;
        crate::util::cmd("chmod", &["-R", "u+w", &cb.to_string_lossy()], None)?;
        let src = read(&cb.join(&p.file))?;
        write(&cb.join(&p.file), &splice(&src, p.line, p.last_line, &p.parent_text))?;
        clone_dir(&cb, &wb)?;
        for t in &tests_changed {
            if fixed.join(t).is_file() {
                write(&wb.join(t), &read(&fixed.join(t))?)?;
            } else if wb.join(t).is_file() {
                std::fs::remove_file(wb.join(t)).map_err(|e| format!("{t}: {e}"))?;
            }
        }
        p.check_base = cb;
        p.worker_base = wb;
    }
    let bound = usize::try_from(cfg.v.pointer("/unit/around_bound").and_then(Value::as_u64).unwrap_or(25)).unwrap_or(25);
    let mut lists: BTreeMap<String, String> = BTreeMap::new();
    for p in &places {
        let e = lists.entry(p.area.clone()).or_default();
        for line in map.around(&p.id, bound).lines() {
            if !line.starts_with("Tests that reach") && !e.lines().any(|x| x == line) {
                e.push_str(line);
                e.push('\n');
            }
        }
    }
    let template = if tmpl.is_empty() { "(nothing: no place's signature changes)".to_owned() } else { tmpl.join("\n") };
    let bench = Bench::new(spec, gocache, scratch.join("looks").join(id), cfg.s("import_fix").ok(), slots(cfg));
    Ok(JobU { id: id.to_owned(), request, template, reference, map, bench, places, lists })
}

/// The control (`3-U-control`): each place's check base looked at with no answer in it. A place whose set-back text
/// already passes cannot tell a right answer from a wrong one; the report counts places the checks can tell apart.
fn controls(cfg: &Config, j: &JobU, lock: &Mutex<()>) -> Res<()> {
    let done: BTreeSet<String> = jsonl(&rows_path(cfg)).iter().filter(|r| r.get("arm").and_then(Value::as_str) == Some("control") && r.get("job").and_then(Value::as_str) == Some(j.id.as_str())).filter_map(|r| r.get("place").and_then(Value::as_str).map(str::to_owned)).collect();
    std::thread::scope(|s| {
        for p in j.places.iter().filter(|p| !done.contains(&p.id)) {
            s.spawn(move || {
                let r = (|| -> Res<()> {
                    let text = read(&p.check_base.join(&p.file))?;
                    let l = j.bench.look(&format!("control-{}-{}", j.id, safe(&p.id)), &p.check_base, &BTreeMap::from([(p.file.clone(), text)]), &[], &Tests::Package, &j.reference, &format!("ref-{}", j.id))?;
                    keep(cfg, lock, &json!({"t": now(), "job": j.id, "place": p.id, "kind": p.kind(), "arm": "control", "passed": l.passed, "failed": l.failed, "look": l.json()}))
                })();
                if let Err(e) = r {
                    crate::util::append_jsonl(&rows_path(cfg).with_file_name("errors.jsonl"), &json!({"t": now(), "job": j.id, "place": p.id, "error": e})).unwrap_or_default();
                }
            });
        }
    });
    Ok(())
}

/// The machine's check slots (`3-check-slots`).
pub(crate) fn slots(cfg: &Config) -> usize {
    usize::try_from(cfg.n("check_slots").unwrap_or(4)).unwrap_or(4)
}

/// The shared prefix of one area (D112).
fn system(j: &JobU, area: &str) -> String {
    format!(
        "{WORKER_FORM}\n\nThe request, word for word:\n{}\n\nThe template (made by a program from the reference change; this is a unit test of the worker):\n{}\n\nThe area's list (package `{area}`; exact headers, made by a program):\n{}",
        j.request.trim(),
        j.template,
        j.lists.get(area).cloned().unwrap_or_default()
    )
}

/// The texts to look at: the place's file in the check base with the answer spliced in.
fn texts_for(p: &Place, new_text: &str) -> Res<BTreeMap<String, String>> {
    let src = read(&p.check_base.join(&p.file))?;
    // In the check base the place holds the parent's text (or nothing, when new): find its lines there again.
    let code = Code::new(Lang::Go)?;
    let t = match code.find(&src, &p.word, &p.qual) {
        Some(i) => splice(&src, i.line, i.last_line, new_text),
        None => splice(&src, 0, 0, new_text),
    };
    Ok(BTreeMap::from([(p.file.clone(), t)]))
}

/// The tail that widens a need (sentence 10: "A need for text opens more of the code to that place and it runs
/// again"): the exact text of each named item the map holds.
fn widen(map: &Map, names: &[String]) -> String {
    let mut s = String::from("Text you asked for (exact, made by a program):\n");
    let mut n = 0usize;
    for name in names {
        let bare = name.rsplit('.').next().unwrap_or(name);
        for id in map.by_name.get(bare).into_iter().flatten().take(3) {
            if let Some(l) = map.lics.get(id) {
                s.push_str(&format!("`{}` line {}:\n```go\n{}\n```\n", l.file, l.line, l.text));
                n = n.saturating_add(1);
            }
        }
    }
    if n == 0 {
        s.push_str("(none of these names is defined in the codebase)\n");
    }
    s
}

/// The rows file.
fn rows_path(cfg: &Config) -> PathBuf {
    cfg.out("unit/rows.jsonl")
}

/// Keeps one row.
fn keep(cfg: &Config, lock: &Mutex<()>, r: &Value) -> Res<()> {
    let _g = lock.lock().map_err(|_| "the rows' lock is poisoned".to_owned())?;
    append_jsonl(&rows_path(cfg), r)
}

/// `kit3 unit …`.
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    if args.iter().any(|a| a == "report") {
        return report(&cfg);
    }
    if args.iter().any(|a| a == "looks") {
        return looks(&cfg, args);
    }
    if args.iter().any(|a| a == "looks-report") {
        return looks_report(&cfg);
    }
    if !args.iter().any(|a| a == "run") {
        return Err("usage: kit3 unit --config <build/config.json> run [--only f1,f3] [--arms one,session] | report".to_owned());
    }
    let only: Option<Vec<String>> = crate::util::opt(args, "--only").map(|s| s.split(',').map(str::to_owned).collect());
    let arms: Vec<String> = crate::util::opt(args, "--arms").unwrap_or("one,session").split(',').map(str::to_owned).collect();
    let jcfg = jobs_cfg(&cfg)?;
    let ids: Vec<String> = Spec::all(&jcfg)?.into_iter().filter(|s| s.lang == Lang::Go).map(|s| s.id).filter(|i| only.as_ref().is_none_or(|o| o.contains(i))).collect();
    let scratch = cfg.w("unit");
    let streams = cfg.out("unit/streams");
    let cap = SharedCap::new(cfg.need("cap_unit", "3-cap-U")?, spent(&cfg));
    let meter = Meter::default();
    meter.read_now(&cfg, &streams, &cap)?;
    let lock = Mutex::new(());
    let mut lines = Vec::new();
    for id in ids {
        let j = prepare(&cfg, &jcfg, &id, &scratch)?;
        lines.push(format!("{id}: {} places", j.places.len()));
        controls(&cfg, &j, &lock)?;
        if arms.iter().any(|a| a == "one") {
            one_request(&cfg, &j, &meter, &cap, &streams, &lock)?;
        }
        if arms.iter().any(|a| a == "session") {
            sessions(&cfg, &j, &meter, &cap, &streams, &lock)?;
        }
        remove(&scratch.join("bases").join(&id))?;
    }
    lines.push(report(&cfg)?);
    Ok(lines.join("\n"))
}

/// Tokens of every row so far.
fn spent(cfg: &Config) -> u64 {
    jsonl(&rows_path(cfg)).iter().map(|r| r.pointer("/usage/sum").and_then(Value::as_u64).unwrap_or(0)).fold(0, u64::saturating_add)
}

/// One request per place and model; then remakes and widenings, once.
fn one_request(cfg: &Config, j: &JobU, meter: &Meter, cap: &SharedCap, streams: &Path, lock: &Mutex<()>) -> Res<()> {
    let models: Vec<String> = cfg.v.pointer("/unit/models").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
    let width = usize::try_from(cfg.v.pointer("/unit/width").and_then(Value::as_u64).unwrap_or(16)).unwrap_or(16);
    let tag = uuid()?;
    for model in &models {
        // Attempt 1: every place at once; the first of each area opens it for the others (D112).
        let mut asks = Vec::new();
        let mut gate = Vec::new();
        let mut first_of: BTreeMap<String, usize> = BTreeMap::new();
        for (k, p) in j.places.iter().enumerate() {
            asks.push(Ask {
                model: model.clone(),
                system: format!("Run {tag}.\n\n{}", system(j, &p.area)),
                prompt: work3::place_message(&p.file, p.line, "", &p.parent_text, "", ""),
                name: format!("{}-{}-{}-a1", j.id, short(model), k),
            });
            gate.push(first_of.get(&p.area).copied());
            first_of.entry(p.area.clone()).or_insert(k);
        }
        let laps = vec![None; asks.len()];
        let got = req3::run_all(cfg, streams, meter, &asks, &gate, &laps, width, cap);
        // Looks, and what goes again.
        let mut again: Vec<(usize, String, &'static str)> = Vec::new();
        let results: Mutex<Vec<(usize, Res<Value>)>> = Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for (k, r) in got.into_iter().enumerate() {
                let Some(p) = j.places.get(k) else { continue };
                let res = &results;
                s.spawn(move || {
                    let v = attempt_row(cfg, j, p, "one", 1, r.map(|x| x.0), lock);
                    if let Ok(mut rs) = res.lock() {
                        rs.push((k, v));
                    }
                });
            }
        });
        for (k, v) in results.into_inner().unwrap_or_default() {
            let v = v?;
            match v.get("answer").and_then(Value::as_str) {
                Some("change") if v.get("passed").and_then(Value::as_bool) != Some(true) => {
                    again.push((k, format!("Your earlier answer for this place was thrown away: it failed the program's look ({}).\n{}", v.get("failed").and_then(Value::as_str).unwrap_or("?"), v.get("brief").and_then(Value::as_str).unwrap_or_default()), "remake"));
                }
                Some("bad form") => again.push((k, "Your earlier answer was not in the form. Answer in the form.".to_owned(), "remake")),
                Some("need") => {
                    let names: Vec<String> = v.get("need").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
                    again.push((k, widen(&j.map, &names), "widened"));
                }
                _ => {}
            }
        }
        // Attempt 2: the remake (D116: "made again from its licence with the failing output in its tail, once") or the
        // widening (sentence 10).
        let asks2: Vec<Ask> = again
            .iter()
            .filter_map(|(k, tail, why)| {
                let p = j.places.get(*k)?;
                Some(Ask {
                    model: model.clone(),
                    system: format!("Run {tag}.\n\n{}", system(j, &p.area)),
                    prompt: work3::place_message(&p.file, p.line, "", &p.parent_text, "", tail),
                    name: format!("{}-{}-{}-a2-{why}", j.id, short(model), k),
                })
            })
            .collect();
        let gate2 = vec![None; asks2.len()];
        let laps2 = vec![None; asks2.len()];
        let got2 = req3::run_all(cfg, streams, meter, &asks2, &gate2, &laps2, width, cap);
        std::thread::scope(|s| {
            for ((k, _, why), r) in again.iter().zip(got2) {
                let Some(p) = j.places.get(*k) else { continue };
                let why = *why;
                s.spawn(move || {
                    if let Err(e) = attempt_row(cfg, j, p, if why == "widened" { "one-widened" } else { "one" }, 2, r.map(|x| x.0), lock) {
                        crate::util::append_jsonl(&rows_path(cfg).with_file_name("errors.jsonl"), &json!({"t": now(), "error": e})).unwrap_or_default();
                    }
                });
            }
        });
    }
    Ok(())
}

/// A model's short name.
fn short(model: &str) -> &str {
    ["fable", "opus", "sonnet", "haiku"].into_iter().find(|k| model.contains(k)).unwrap_or(model)
}

/// Grades one answer and keeps its row; gives the row.
fn attempt_row(cfg: &Config, j: &JobU, p: &Place, arm: &str, attempt: u64, r: Res<Got>, lock: &Mutex<()>) -> Res<Value> {
    let g = match r {
        Ok(g) => g,
        Err(e) => {
            let row = json!({"t": now(), "job": j.id, "place": p.id, "kind": p.kind(), "arm": arm, "attempt": attempt, "answer": "error", "error": e});
            keep(cfg, lock, &row)?;
            return Ok(row);
        }
    };
    let a = if g.refused.is_some() { Answer::Bad(format!("refused: {}", g.refused.clone().unwrap_or_default())) } else { work3::parse(&g.text) };
    let looked: Option<Looked> = match &a {
        Answer::Change(t) => Some(j.bench.look(&format!("{}-{}", g.name, now()), &p.check_base, &texts_for(p, t)?, &[], &Tests::Package, &j.reference, &format!("ref-{}", j.id))?),
        _ => None,
    };
    let row = json!({
        "t": now(), "job": j.id, "place": p.id, "kind": p.kind(), "arm": arm, "model": g.model, "attempt": attempt,
        "answer": a.kind(), "need": if let Answer::Need(n) = &a { json!(n) } else { Value::Null },
        "template": if let Answer::Template(w) = &a { json!(w) } else { Value::Null },
        "passed": looked.as_ref().map(|l| l.passed), "failed": looked.as_ref().and_then(|l| l.failed.clone()),
        "brief": looked.as_ref().map(|l| l.brief.chars().take(1500).collect::<String>()), "undefined": looked.as_ref().map(|l| l.undefined.clone()),
        "look": looked.as_ref().map(Looked::json), "same_as_reference": if let Answer::Change(t) = &a { json!(t.trim() == p.ref_text.trim()) } else { Value::Null },
        "usage": g.usage.json(), "charge": charge(cfg, &g.model, &g.usage), "ms": g.ms, "begun_ms": g.begun_ms, "request": g.json(),
    });
    keep(cfg, lock, &row)?;
    Ok(row)
}

/// The short-session arm: per place, a session with read-only tools in its own copy, three proposals at most.
fn sessions(cfg: &Config, j: &JobU, meter: &Meter, cap: &SharedCap, streams: &Path, lock: &Mutex<()>) -> Res<()> {
    let model = cfg.v.pointer("/unit/session_model").and_then(Value::as_str).unwrap_or("claude-sonnet-5-5").to_owned();
    let tries = cfg.v.pointer("/unit/session_attempts").and_then(Value::as_u64).unwrap_or(3);
    let width = usize::try_from(cfg.v.pointer("/unit/session_width").and_then(Value::as_u64).unwrap_or(6)).unwrap_or(6);
    let tools: Vec<String> = ["Read", "Grep", "Glob"].iter().map(|s| (*s).to_owned()).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..width.max(1) {
            s.spawn(|| {
                loop {
                    let k = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let Some(p) = j.places.get(k) else { return };
                    if let Err(e) = one_session(cfg, j, p, k, &model, &tools, tries, meter, cap, streams, lock) {
                        crate::util::append_jsonl(&rows_path(cfg).with_file_name("errors.jsonl"), &json!({"t": now(), "job": j.id, "place": p.id, "error": e})).unwrap_or_default();
                    }
                }
            });
        }
    });
    Ok(())
}

/// One place's session.
#[allow(clippy::too_many_arguments)]
fn one_session(cfg: &Config, j: &JobU, p: &Place, k: usize, model: &str, tools: &[String], tries: u64, meter: &Meter, cap: &SharedCap, streams: &Path, lock: &Mutex<()>) -> Res<()> {
    let root = cfg.w("unit").join("sessions").join(&j.id).join(format!("p{k}"));
    remove(&root)?;
    std::fs::create_dir_all(root.parent().unwrap_or(&root)).map_err(|e| e.to_string())?;
    clone_dir(&p.worker_base, &root)?;
    let id = uuid()?;
    let mut prompt = format!(
        "{WORKER_FORM}\n\nYou may read the code in this folder with your tools (Read, Grep, Glob); you cannot change it. A program applies your answer and checks it.\n\nThe request, word for word:\n{}\n\nThe template (made by a program from the reference change):\n{}\n\n{}",
        j.request.trim(),
        j.template,
        work3::place_message(&p.file, p.line, "", &p.parent_text, "", "")
    );
    for attempt in 1..=tries {
        meter.wait(cfg, streams, cap)?;
        let stream = streams.join(format!("{}-session-{k}-a{attempt}.stream", j.id));
        let o = Opts {
            cwd: &root,
            prompt: &prompt,
            mode: if attempt == 1 { Mode::New(id.clone()) } else { Mode::Resume(id.clone()) },
            model,
            tools: tools.to_vec(),
            deadline: now().saturating_add(cfg.n("lease_min").unwrap_or(10).saturating_mul(60_000)),
            stream: &stream,
            stop_after_calls: None,
        };
        let out = run_prog_shared(&cfg.s("claude")?, &session::argv(cfg, &o), &o, cap, &Halt::default())?;
        let usage = req3::usage_of(&out, &stream);
        let g = Got {
            name: format!("{}-session-{k}-a{attempt}", j.id),
            model: model.to_owned(),
            text: out.result_text.clone(),
            ms: out.t_result.unwrap_or(out.t_exit).saturating_sub(out.t_spawn),
            begun_ms: None,
            refused: req3::refused_of(&out),
            meter: req3::meter_of(&out),
            usage,
            stream,
        };
        meter.note(&g.meter);
        let row = attempt_row(cfg, j, p, "session", attempt, Ok(g), lock)?;
        let passed = row.get("passed").and_then(Value::as_bool) == Some(true);
        if passed || row.get("answer").and_then(Value::as_str) == Some("error") {
            break;
        }
        prompt = match row.get("answer").and_then(Value::as_str) {
            Some("change") => format!("Your answer failed the program's look ({}):\n{}\n\nAnswer again in the form.", row.get("failed").and_then(Value::as_str).unwrap_or("?"), row.get("brief").and_then(Value::as_str).unwrap_or_default()),
            Some("need") => "You have tools: read what you need, then answer with form 1.".to_owned(),
            _ => "Answer in the form.".to_owned(),
        };
    }
    remove(&root)?;
    Ok(())
}

/// Median, 90th percentile and maximum.
fn spread(mut v: Vec<u64>) -> (u64, u64, u64) {
    v.sort_unstable();
    let at = |q: usize| -> u64 {
        if v.is_empty() {
            return 0;
        }
        let i = v.len().saturating_sub(1).saturating_mul(q).checked_div(100).unwrap_or(0);
        v.get(i).copied().unwrap_or(0)
    };
    (at(50), at(90), v.last().copied().unwrap_or(0))
}

/// `UNIT.md` from the rows.
/// A row's tokens and charge, read again from its kept stream's result line when there is one: rows written before
/// `req3::timed` read the stream's `<ms>\t<json>` lines counted output only from the stream's first message.
fn row_cost(cfg: &Config, r: &Value) -> (u64, f64) {
    let name = r.pointer("/request/name").and_then(Value::as_str).unwrap_or_default();
    let model = r.get("model").and_then(Value::as_str).unwrap_or_default();
    if !name.is_empty()
        && let Some(u) = req3::stream_usage(&cfg.out(&format!("unit/streams/{name}.stream")))
    {
        return (u.sum(), charge(cfg, model, &u));
    }
    (r.pointer("/usage/sum").and_then(Value::as_u64).unwrap_or(0), r.get("charge").and_then(Value::as_f64).unwrap_or(0.0))
}

fn report(cfg: &Config) -> Res<String> {
    let rows = jsonl(&rows_path(cfg));
    // Per (arm, model): places, landed, first-try passes, tokens and charge (all tries), times.
    #[derive(Default)]
    struct Acc {
        places: BTreeSet<String>,
        tell: BTreeSet<String>,
        landed: BTreeSet<String>,
        first: BTreeSet<String>,
        needs1: BTreeSet<String>,
        needs2: BTreeSet<String>,
        template: BTreeSet<String>,
        tokens: u64,
        charge: f64,
        charge_told: f64,
        ms: Vec<u64>,
        made_up: u64,
        same: u64,
    }
    let mut acc: BTreeMap<(String, String, String), Acc> = BTreeMap::new();
    let tell: BTreeSet<String> = rows
        .iter()
        .filter(|r| r.get("arm").and_then(Value::as_str) == Some("control") && r.get("passed").and_then(Value::as_bool) == Some(false))
        .map(|r| format!("{}|{}", r.get("job").and_then(Value::as_str).unwrap_or_default(), r.get("place").and_then(Value::as_str).unwrap_or_default()))
        .collect();
    let controls = rows.iter().filter(|r| r.get("arm").and_then(Value::as_str) == Some("control")).count();
    for r in rows.iter().filter(|r| r.get("arm").and_then(Value::as_str) != Some("control")) {
        let s = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let arm = if s("arm") == "session" { "short session".to_owned() } else { "one request".to_owned() };
        let place = format!("{}|{}", s("job"), s("place"));
        for kind in [s("kind"), "all".to_owned()] {
            let a = acc.entry((arm.clone(), s("model"), kind)).or_default();
            a.places.insert(place.clone());
            if tell.contains(&place) {
                a.tell.insert(place.clone());
            }
            let attempt = r.get("attempt").and_then(Value::as_u64).unwrap_or(0);
            if r.get("passed").and_then(Value::as_bool) == Some(true) {
                a.landed.insert(place.clone());
                if attempt == 1 {
                    a.first.insert(place.clone());
                }
            }
            match s("answer").as_str() {
                "need" if attempt == 1 => {
                    a.needs1.insert(place.clone());
                }
                "need" => {
                    a.needs2.insert(place.clone());
                }
                "template" => {
                    a.template.insert(place.clone());
                }
                _ => {}
            }
            let (tokens, ch) = row_cost(cfg, r);
            a.tokens = a.tokens.saturating_add(tokens);
            a.charge += ch;
            if tell.contains(&place) {
                a.charge_told += ch;
            }
            if let Some(ms) = r.get("ms").and_then(Value::as_u64) {
                a.ms.push(ms);
            }
            a.made_up = a.made_up.saturating_add(r.get("undefined").and_then(Value::as_array).map(|x| u64::try_from(x.len()).unwrap_or(0)).unwrap_or(0));
            if r.get("same_as_reference").and_then(Value::as_bool) == Some(true) {
                a.same = a.same.saturating_add(1);
            }
        }
    }
    let n = |x: usize| u64::try_from(x).unwrap_or(0);
    let share = |a: usize, b: usize| if b == 0 { 0.0 } else { f(n(a)) / f(n(b)) };
    let mut md = String::from(
        "# Kit v3, stage 3-U: the unit (section 11, no. 6)\n\nMade by `kit3 unit report` from `unit/rows.jsonl`. Each place is a function or method a real commit changed or added; it was set back to the parent's text in a copy of the reference tree, and an answer is graded by the reference's own build and tests of its package (failures the reference itself has are set aside). \"One request\": no tools, the shared prefix in the system prompt, one remake after a failed look and one widening after a need (D116, sentence 10). \"Short session\": read-only tools in a copy with the commit's tests at the parent's text, three proposals at most, each failure sent back. Charge is in points of the weekly meter, from the design's weights per model (section 3; `BLOCKERS.md` B1: fact 3 not measured). All tries are counted.\n\n",
    );
    md.push_str(&format!("Controls: {controls} places looked at with no answer; {} of them fail as set back, so the checks can tell a right answer there (\"told\" below). A place that passes as set back proves nothing about an answer.\n\n", tell.len()));
    md.push_str("| arm | model | kind | places | told | landed of told | landed | landed share | first-try share | needs at try 1 | needs after widening | template asks | tokens per landed place | charge per landed place (points) | request ms median / p90 / max | made-up names | same text as the reference |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    // (charge per landed place, needs after widening share, charge per landed told place, landed share of told)
    let mut verdict: BTreeMap<String, (f64, f64, f64, f64)> = BTreeMap::new();
    for ((arm, model, kind), a) in &acc {
        let landed = a.landed.len();
        let per = |x: f64| if landed == 0 { f64::INFINITY } else { x / f(n(landed)) };
        let (m50, m90, mx) = spread(a.ms.clone());
        md.push_str(&format!(
            "| {arm} | {model} | {kind} | {} | {} | {} | {landed} | {:.2} | {:.2} | {} | {} | {} | {:.0} | {:.4} | {m50} / {m90} / {mx} | {} | {} |\n",
            a.places.len(),
            a.tell.len(),
            a.landed.intersection(&a.tell).count(),
            share(landed, a.places.len()),
            share(a.first.len(), a.places.len()),
            a.needs1.len(),
            a.needs2.len(),
            a.template.len(),
            per(f(a.tokens)),
            per(a.charge),
            a.made_up,
            a.same
        ));
        if kind == "all" {
            let lt = a.landed.intersection(&a.tell).count();
            let told_per = if lt == 0 { f64::INFINITY } else { a.charge_told / f(n(lt)) };
            verdict.insert(format!("{arm} / {model}"), (per(a.charge), share(a.needs2.len(), a.places.len()), told_per, share(lt, a.tell.len())));
        }
    }
    md.push_str("\n## Against D111's refutation line\n\n");
    let session = verdict.iter().find(|(k, _)| k.starts_with("short session")).map(|(_, v)| v.0);
    let told = verdict.iter().find(|(k, _)| k.starts_with("short session")).map(|(_, v)| (v.2, v.3));
    for (k, (c, needs, _, _)) in &verdict {
        if k.starts_with("one request") {
            let below = session.map(|s| *c < s);
            md.push_str(&format!(
                "- {k}: charge per landed place {c:.4} against the short session's {}: {}; places still needing text after one widening: {:.0} %.\n",
                session.map(|s| format!("{s:.4}")).unwrap_or_else(|| "(not run)".to_owned()),
                match below {
                    Some(true) => "below (the unit pays)",
                    Some(false) => "not below on this model",
                    None => "no comparison",
                },
                needs * 100.0
            ));
        }
    }
    // 3-verdict-rule, after 6: "the unit does not pay" when, on the places the checks can tell, one request's charge
    // per landed place is above the short session's on every model, or its landed share is below the short
    // session's by more than a quarter on every model.
    if let Some((sc, ss)) = told {
        let ones: Vec<(&String, f64, f64)> = verdict.iter().filter(|(k, _)| k.starts_with("one request")).map(|(k, v)| (k, v.2, v.3)).collect();
        let dear = !ones.is_empty() && ones.iter().all(|(_, c, _)| *c > sc);
        let short = !ones.is_empty() && ones.iter().all(|(_, _, l)| *l < ss * 0.75);
        md.push_str(&format!(
            "\nOn the told places only (`3-verdict-rule`): the short session's charge per landed place {sc:.4}, landed share {ss:.2}; {}.\n\n**Verdict after no. 6:** {}\n",
            ones.iter().map(|(k, c, l)| format!("{} {c:.4}, {l:.2}", k.trim_start_matches("one request / "))).collect::<Vec<_>>().join("; "),
            if dear || short { "the unit does not pay (D111's refutation line is met)." } else { "the unit pays: at least one model's one request lands a told place for less than the short session and its landed share is within a quarter of the short session's (D111 holds)." }
        ));
    }
    write(&cfg.out("UNIT.md"), &md)?;
    Ok(md)
}

/// Stage 3-M (section 11, no. 8): miss shares by planted faults, per look. Each place's reference text is a change
/// known to be right; faults planted in it (`plant3`) are known faults. Each goes through D116's row as the pipeline
/// runs it: the program looks (parse, format and imports, build) and the tests of its package, in the session's base
/// (the commit's own test files at the parent's text, as the pipeline's workers meet them), then the model look on
/// another model, which sees the request, the template and the place before and after. The reference text itself is
/// the control: a place whose control fails the program looks, or that the model calls a fault, is shown apart.
/// `kit3 unit --config build/config.json looks [--only f3,e1] [--per 2] [--places 12]`.
fn looks(cfg: &Config, args: &[String]) -> Res<String> {
    let only: Option<Vec<String>> = crate::util::opt(args, "--only").map(|s| s.split(',').map(str::to_owned).collect());
    let per = crate::util::opt(args, "--per").and_then(|x| x.parse::<usize>().ok()).unwrap_or(2);
    let max_places = crate::util::opt(args, "--places").and_then(|x| x.parse::<usize>().ok()).unwrap_or(12);
    let jcfg = jobs_cfg(cfg)?;
    let ids: Vec<String> = Spec::all(&jcfg)?.into_iter().filter(|s| s.lang == Lang::Go).map(|s| s.id).filter(|i| only.as_ref().is_none_or(|o| o.contains(i))).collect();
    let scratch = cfg.w("looks3");
    let streams = cfg.out("looks/streams");
    let rows_file = cfg.out("looks/rows.jsonl");
    let spent_before: u64 = jsonl(&rows_file).iter().map(|r| r.pointer("/usage/sum").and_then(Value::as_u64).unwrap_or(0)).fold(0, u64::saturating_add);
    let cap = SharedCap::new(cfg.need("cap_looks", "3-cap-M")?, spent_before);
    let meter = Meter::default();
    meter.read_now(cfg, &streams, &cap)?;
    let model = cfg.v.pointer("/models/look").and_then(Value::as_str).unwrap_or("claude-opus-5-5").to_owned();
    let width = usize::try_from(cfg.v.pointer("/unit/width").and_then(Value::as_u64).unwrap_or(16)).unwrap_or(16);
    let mut rng = crate::util::Rng::new(cfg.n("seed").unwrap_or(20_261_209) ^ crate::util::fnv(0xcbf2_9ce4_8422_2325, b"3-M looks"));
    let done: BTreeSet<String> = jsonl(&rows_file).iter().filter_map(|r| r.get("job").and_then(Value::as_str).map(str::to_owned)).collect();
    let mut lines = Vec::new();
    for id in ids.into_iter().filter(|i| !done.contains(i)) {
        let j = prepare(cfg, &jcfg, &id, &scratch)?;
        // The faults: per place its control (None), then up to `per` planted faults of different kinds.
        let mut items: Vec<(usize, Option<crate::plant3::Planted>)> = Vec::new();
        for (k, p) in j.places.iter().enumerate().filter(|(_, p)| p.word == "func" && !p.ref_text.trim().is_empty()).take(max_places) {
            items.push((k, None));
            let mut kinds: BTreeSet<String> = BTreeSet::new();
            for _ in 0..per.saturating_mul(4) {
                if kinds.len() >= per {
                    break;
                }
                if let Some(pl) = crate::plant3::plant(&p.ref_text, &mut rng)
                    && kinds.insert(pl.kind.clone())
                {
                    items.push((k, Some(pl)));
                }
            }
        }
        // D116's first rows: programs, then the package's tests, in the session's base (the bench's slots pace it).
        let looked: Mutex<BTreeMap<usize, Res<Looked>>> = Mutex::new(BTreeMap::new());
        std::thread::scope(|s| {
            for (i, (k, pl)) in items.iter().enumerate() {
                let Some(p) = j.places.get(*k) else { continue };
                let (j, looked) = (&j, &looked);
                s.spawn(move || {
                    let text = pl.as_ref().map_or(p.ref_text.as_str(), |x| x.text.as_str());
                    let r = texts_for_base(p, &p.worker_base, text).and_then(|t| j.bench.look(&format!("m-{}-{i}", j.id), &p.worker_base, &t, &[], &Tests::Package, &p.worker_base, &format!("wb-{}", safe(&p.id))));
                    if let Ok(mut m) = looked.lock() {
                        m.insert(i, r);
                    }
                });
            }
        });
        let looked = looked.into_inner().unwrap_or_default();
        // The model look on every item, controls included.
        let system = format!("{}\n\nThe request, word for word:\n{}\n\nThe template:\n{}", crate::pipe3::LOOK_FORM, j.request.trim(), j.template);
        let asks: Vec<Ask> = items
            .iter()
            .enumerate()
            .filter_map(|(i, (k, pl))| {
                let p = j.places.get(*k)?;
                let after = pl.as_ref().map_or(p.ref_text.as_str(), |x| x.text.as_str());
                let before = if p.parent_text.is_empty() { "(new)" } else { p.parent_text.as_str() };
                Some(Ask {
                    model: model.clone(),
                    system: system.clone(),
                    prompt: format!("The place: `{}`.\n\nBefore:\n```go\n{before}\n```\n\nAfter:\n```go\n{after}\n```\n\nAnswer in the form.", p.id),
                    name: format!("m-{}-{i}", j.id),
                })
            })
            .collect();
        let gate: Vec<Option<usize>> = (0..asks.len()).map(|k| if k == 0 { None } else { Some(0) }).collect();
        let laps = vec![None; asks.len()];
        let got = req3::run_all(cfg, &streams, &meter, &asks, &gate, &laps, width, &cap);
        for ((i, (k, pl)), g) in items.iter().enumerate().zip(got) {
            let Some(p) = j.places.get(*k) else { continue };
            let lk = looked.get(&i);
            let (failed, look_json, look_err) = match lk {
                Some(Ok(l)) => (l.failed.clone(), l.json(), Value::Null),
                Some(Err(e)) => (None, Value::Null, json!(e)),
                None => (None, Value::Null, json!("not looked")),
            };
            let (fault, faults, usage, ch, refused) = match &g {
                Ok((g, _)) => (
                    g.text.lines().any(|l| l.trim().to_uppercase().starts_with("VERDICT:") && l.to_lowercase().contains("fault")),
                    g.text.split_once("FAULTS:").map(|(_, x)| x.trim().chars().take(800).collect::<String>()).unwrap_or_default(),
                    g.usage.json(),
                    charge(cfg, &g.model, &g.usage),
                    g.refused.clone(),
                ),
                Err(e) => (false, String::new(), Value::Null, 0.0, Some(e.clone())),
            };
            let row = json!({
                "job": j.id, "place": p.id, "kind": p.kind(), "planted": pl.as_ref().map(|x| x.kind.clone()), "planted_line": pl.as_ref().map(|x| x.line),
                "programs_caught": matches!(failed.as_deref(), Some("parse" | "format" | "build")), "tests_caught": failed.as_deref() == Some("tests"),
                "failed": failed, "look": look_json, "look_error": look_err, "model_fault": fault, "model_faults": faults, "model_refused": refused,
                "usage": usage, "charge": ch, "t": now(),
            });
            append_jsonl(&rows_file, &row)?;
        }
        lines.push(format!("{id}: {} items", items.len()));
        remove(&scratch.join("bases").join(&id))?;
    }
    lines.push(looks_report(cfg)?);
    Ok(lines.join("\n"))
}

/// `texts_for` with the place found in another base.
fn texts_for_base(p: &Place, base: &Path, new_text: &str) -> Res<BTreeMap<String, String>> {
    let src = read(&base.join(&p.file))?;
    let code = Code::new(Lang::Go)?;
    let out = match code.find(&src, &p.word, &p.qual) {
        Some(i) => splice(&src, i.line, i.last_line, new_text),
        None => splice(&src, 0, 0, new_text),
    };
    Ok(BTreeMap::from([(p.file.clone(), out)]))
}

/// `build/LOOKS.md` from `looks/rows.jsonl`, and the joint table of several attempts from the unit test's rows.
fn looks_report(cfg: &Config) -> Res<String> {
    let rows = jsonl(&cfg.out("looks/rows.jsonl"));
    let b = |r: &Value, k: &str| r.get(k).and_then(Value::as_bool) == Some(true);
    let place_key = |r: &Value| format!("{}|{}", r.get("job").and_then(Value::as_str).unwrap_or_default(), r.get("place").and_then(Value::as_str).unwrap_or_default());
    // Controls: the reference's own text. A place whose control fails the program looks cannot measure them.
    let controls: Vec<&Value> = rows.iter().filter(|r| r.get("planted").is_none_or(Value::is_null)).collect();
    let good: BTreeSet<String> = controls.iter().filter(|r| r.get("failed").is_none_or(Value::is_null) && r.get("look_error").is_none_or(Value::is_null)).map(|r| place_key(r)).collect();
    let false_alarms = controls.iter().filter(|r| b(r, "model_fault")).count();
    let planted: Vec<&Value> = rows.iter().filter(|r| r.get("planted").is_some_and(|x| !x.is_null()) && good.contains(&place_key(r))).collect();
    let n = planted.len();
    let pc = planted.iter().filter(|r| b(r, "programs_caught")).count();
    let tc = planted.iter().filter(|r| b(r, "tests_caught")).count();
    let past_programs = n.saturating_sub(pc);
    let untested: Vec<&&Value> = planted.iter().filter(|r| !b(r, "programs_caught") && !b(r, "tests_caught")).collect();
    let mc_all = planted.iter().filter(|r| b(r, "model_fault")).count();
    let mc_untested = untested.iter().filter(|r| b(r, "model_fault")).count();
    let share = |a: usize, b: usize| if b == 0 { "–".to_owned() } else { format!("{:.0} %", 100.0 * f(u64::try_from(a).unwrap_or(0)) / f(u64::try_from(b).unwrap_or(0))) };
    let mut md = String::from("# Kit v3, stage 3-M: what each look misses (section 11, no. 8)\n\nMade by `kit3 unit looks-report` from `looks/rows.jsonl`. Each place's reference text (the real commit's, known right) had faults planted in it by a program (`plant3`: a flipped comparison, a changed number, a flipped boolean, a dropped error check, a flipped sign); each fault went through D116's row as the pipeline runs it: the program looks (parse, format and imports, build), then the tests of its package in the session's base (the commit's own test files at the parent's text, as a worker meets them), then the model look (Opus) that sees the request, the template and the place before and after. The reference text itself is the control. A planted fault can leave the behaviour unchanged (an equivalent change); such a fault counts as missed by every look, so every miss share below is an upper bound.\n\n");
    md.push_str(&format!("Places measured: {} (their control passes the program looks). Controls the model look called a fault (false alarms): {false_alarms} of {}.\n\n", good.len(), controls.len()));
    md.push_str("| look | sees | caught | missed (share) |\n|---|---|---|---|\n");
    md.push_str(&format!("| programs (parse, format, build) | all {n} faults | {pc} | {} |\n", share(n.saturating_sub(pc), n)));
    md.push_str(&format!("| tests of the package | the {past_programs} the programs passed | {tc} | {} |\n", share(past_programs.saturating_sub(tc), past_programs)));
    md.push_str(&format!("| model look (Opus) | all {n} faults | {mc_all} | {} |\n", share(n.saturating_sub(mc_all), n)));
    md.push_str(&format!("| model look, on what programs and tests do not catch | {} faults | {mc_untested} | {} |\n", untested.len(), share(untested.len().saturating_sub(mc_untested), untested.len())));
    // Joint table.
    let mut joint: BTreeMap<(bool, bool, bool), usize> = BTreeMap::new();
    for r in &planted {
        let c = joint.entry((b(r, "programs_caught"), b(r, "tests_caught"), b(r, "model_fault"))).or_insert(0);
        *c = c.saturating_add(1);
    }
    md.push_str("\n## The joint table of the looks (each planted fault once)\n\n| programs | tests | model | faults |\n|---|---|---|---|\n");
    for ((a, t, m), c) in &joint {
        let y = |x: bool| if x { "caught" } else { "missed" };
        md.push_str(&format!("| {} | {} | {} | {c} |\n", y(*a), y(*t), y(*m)));
    }
    // Per kind of fault.
    let mut by_kind: BTreeMap<String, (usize, usize, usize, usize)> = BTreeMap::new();
    for r in &planted {
        let e = by_kind.entry(r.get("planted").and_then(Value::as_str).unwrap_or_default().to_owned()).or_default();
        e.0 = e.0.saturating_add(1);
        e.1 = e.1.saturating_add(usize::from(b(r, "programs_caught")));
        e.2 = e.2.saturating_add(usize::from(b(r, "tests_caught")));
        e.3 = e.3.saturating_add(usize::from(b(r, "model_fault")));
    }
    md.push_str("\n## Per kind of planted fault\n\n| kind | faults | programs caught | tests caught | model caught |\n|---|---|---|---|---|\n");
    for (k, (a, p, t, m)) in &by_kind {
        md.push_str(&format!("| {k} | {a} | {p} | {t} | {m} |\n"));
    }
    // The joint table of several attempts (D117): first tries of one request on the three models, per told place.
    let unit = jsonl(&rows_path(cfg));
    let told: BTreeSet<String> = unit.iter().filter(|r| r.get("arm").and_then(Value::as_str) == Some("control") && r.get("passed").and_then(Value::as_bool) == Some(false)).map(|r| place_key(r)).collect();
    let mut per_place: BTreeMap<String, BTreeMap<String, bool>> = BTreeMap::new();
    for r in unit.iter().filter(|r| r.get("arm").and_then(Value::as_str) == Some("one") && r.get("attempt").and_then(Value::as_u64) == Some(1)) {
        let key = place_key(r);
        if told.contains(&key) {
            per_place.entry(key).or_default().insert(short(r.get("model").and_then(Value::as_str).unwrap_or_default()).to_owned(), b(r, "passed"));
        }
    }
    let mut pattern: BTreeMap<String, usize> = BTreeMap::new();
    for m in per_place.values().filter(|m| m.len() >= 3) {
        let pat = m.iter().map(|(k, v)| format!("{k} {}", if *v { "pass" } else { "fail" })).collect::<Vec<_>>().join(", ");
        let c = pattern.entry(pat).or_insert(0);
        *c = c.saturating_add(1);
    }
    md.push_str("\n## The joint table of several attempts (D117)\n\nFirst tries of one request on each of the three models at the same told place (the unit test, stage 3-U). If the attempts' failures were independent, \"all fail\" would be rare compared with the product of the single-model fail shares; many \"all fail\" places mean that variants by model buy little there.\n\n| models' first tries | places |\n|---|---|\n");
    for (k, c) in &pattern {
        md.push_str(&format!("| {k} | {c} |\n"));
    }
    let total = per_place.values().filter(|m| m.len() >= 3).count();
    let fails: BTreeMap<&str, usize> = ["haiku", "sonnet", "opus"].iter().map(|m| (*m, per_place.values().filter(|x| x.len() >= 3 && x.get(*m) == Some(&false)).count())).collect();
    let all_fail = per_place.values().filter(|x| x.len() >= 3 && x.values().all(|v| !v)).count();
    let expected: f64 = fails.values().map(|c| if total == 0 { 0.0 } else { f(u64::try_from(*c).unwrap_or(0)) / f(u64::try_from(total).unwrap_or(1)) }).product::<f64>() * f(u64::try_from(total).unwrap_or(0));
    md.push_str(&format!("\nPlaces with all three: {total}. All three fail: {all_fail}; if independent: {expected:.1}. Single-model fails: {fails:?}.\n"));
    let fa = share(false_alarms, controls.len());
    md.push_str(&format!("\n## The design's line for no. 8\n\n\"After 8, model looks miss nearly everything programs do not test: only codebases with strong tests qualify.\" Counted by `3-verdict-rule` (90 % or more of the planted faults missed by the model look). Here the model look missed {} of all planted faults and {} of those the programs and tests did not catch; its false-alarm share on the controls was {fa}. {}\n",
        share(n.saturating_sub(mc_all), n), share(untested.len().saturating_sub(mc_untested), untested.len()),
        if n == 0 { "No faults yet." } else if n.saturating_sub(mc_all).saturating_mul(10) >= n.saturating_mul(9) { "**The line is crossed: the design ends here for codebases without strong tests.**" } else { "The line is not crossed." }));
    write(&cfg.out("LOOKS.md"), &md)?;
    Ok(md)
}

