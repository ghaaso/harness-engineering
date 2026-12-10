//! 3-P: the platform facts of section 11 that the most hangs on (nos. 1, 2, 4 and 5).
//!
//! - `load`: fact 2, the fixed load of the leanest worker (D111): what its first request reads before any work.
//! - `prefix`: fact 1, whether workers of one kind read a shared list from the cache at their first request (D112), in
//!   each form a program can start (`3-fact1-forms`).
//! - `width`: fact 4, how many one-request workers start at once, and what refuses them (D120).
//! - `facts`: writes `PLATFORM-FACTS.md` from the rows, with fact 5 (the meter, read from every stream).
//!
//! Every request is `claude -p` with no tools (`3-worker-form`). Rows: `build/probe/<part>.jsonl`, one per request.
//! A request's stream is kept beside its row. The cap counts every row (`3-cap-P`); nothing starts above the meter
//! line (`3-meter-line`).

use crate::config::Config;
use crate::session::{Cap, Mode, Opts, Out, Usage, run_prog};
use crate::util::{Res, append_jsonl, f, iso, jsonl, now, read, uuid, write};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The parts, in the order they run.
const PARTS: [&str; 4] = ["load", "prefix", "width", "facts"];
/// What every probe request is asked for: one word, so output stays near nothing.
const OK: &str = "Reply with the single word ok.";

/// `kit3 probe --config <file> <part>`.
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    let part = args
        .iter()
        .map(String::as_str)
        .find(|a| PARTS.contains(a))
        .ok_or("usage: kit3 probe --config <build/config.json> <load|prefix|width|facts>")?;
    match part {
        "load" => load(&cfg),
        "prefix" => prefix(&cfg),
        "width" => width(&cfg),
        _ => facts(&cfg),
    }
}

/// The argument list of one worker: no tools, no MCP server, project settings only.
fn argv(model: &str, system: Option<&str>, extra: &[String]) -> Vec<String> {
    let mut a: Vec<String> = [
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
        "--model",
        model,
        "--tools",
        "",
        "--strict-mcp-config",
        "--setting-sources",
        "project",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    if let Some(s) = system {
        a.push("--system-prompt".to_owned());
        a.push(s.to_owned());
    }
    a.extend(extra.iter().cloned());
    a
}

/// Owned strings from literals.
fn own(xs: &[&str]) -> Vec<String> {
    xs.iter().map(|s| (*s).to_owned()).collect()
}

/// Runs one worker to its end, inside `limit` tokens.
fn ask(cfg: &Config, args: &[String], prompt: &str, stream: &Path, limit: u64) -> Res<Out> {
    let cwd = cfg.w("probe-cwd");
    std::fs::create_dir_all(&cwd).map_err(|e| format!("{}: {e}", cwd.display()))?;
    let lease = cfg.n("lease_min").unwrap_or(5).saturating_mul(60_000);
    let o = Opts {
        cwd: &cwd,
        prompt,
        mode: Mode::New(String::new()),
        model: "",
        tools: Vec::new(),
        deadline: now().saturating_add(lease),
        stream,
        stop_after_calls: None,
    };
    let mut cap = Cap { limit, spent: 0 };
    run_prog(&cfg.s("claude")?, args, &o, &mut cap)
}

/// The rows of one part.
fn rows_path(cfg: &Config, part: &str) -> PathBuf {
    cfg.out(&format!("probe/{part}.jsonl"))
}

/// A stream's path.
fn stream_path(cfg: &Config, name: &str) -> PathBuf {
    cfg.out(&format!("probe/streams/{name}.stream"))
}

/// Tokens spent by every row so far.
fn spent(cfg: &Config) -> u64 {
    ["meter", "load", "prefix", "width"]
        .iter()
        .flat_map(|p| jsonl(&rows_path(cfg, p)))
        .map(|r| r.pointer("/out/usage/sum").and_then(Value::as_u64).unwrap_or(0))
        .fold(0, u64::saturating_add)
}

/// What is left under the cap; an error once it is spent.
fn left(cfg: &Config) -> Res<u64> {
    let cap = cfg.need("cap_probe", "3-cap-P")?;
    let s = spent(cfg);
    cap.checked_sub(s)
        .filter(|l| *l > 0)
        .ok_or_else(|| format!("the probe's cap is spent ({s} of {cap} tokens; 3-cap-P)"))
}

/// The last meter reading in a stream (`rate_limit_event`): the weekly and five-hour use, the status, its time.
fn meter(out: &Out) -> Value {
    let mut last = Value::Null;
    for e in &out.events {
        let line = e.get("line").cloned().unwrap_or_default();
        if line.get("type").and_then(Value::as_str) == Some("rate_limit_event") {
            let i = line.get("rate_limit_info").cloned().unwrap_or_default();
            last = json!({
                "t": e.get("t"),
                "status": i.get("status"),
                "seven_day": i.pointer("/unifiedWindows/seven_day/utilization"),
                "five_hour": i.pointer("/unifiedWindows/five_hour/utilization"),
                "seven_day_resets": i.pointer("/unifiedWindows/seven_day/resetsAt"),
                "five_hour_resets": i.pointer("/unifiedWindows/five_hour/resetsAt"),
            });
        }
    }
    last
}

/// Whether the platform refused or held back the request: a window not `allowed…`, a retry on 429 or 529, no answer,
/// or a non-zero exit.
fn refused(out: &Out) -> Option<String> {
    for e in &out.events {
        let line = e.get("line").cloned().unwrap_or_default();
        let ty = line.get("type").and_then(Value::as_str).unwrap_or_default();
        let sub = line.get("subtype").and_then(Value::as_str).unwrap_or_default();
        if ty == "rate_limit_event" {
            let st = line.pointer("/rate_limit_info/status").and_then(Value::as_str).unwrap_or_default();
            if !st.starts_with("allowed") {
                return Some(format!("limit window {st}"));
            }
        }
        if ty == "system" && sub == "api_retry" && matches!(line.get("error_status").and_then(Value::as_u64), Some(429 | 529)) {
            return Some("API retry on 429 or 529".to_owned());
        }
    }
    if out.t_result.is_none() {
        return Some(out.stopped.clone().unwrap_or_else(|| "no answer".to_owned()));
    }
    if out.exit_code != Some(0) {
        return Some(format!("exit {:?}", out.exit_code));
    }
    None
}

/// Keeps one row.
fn row(cfg: &Config, part: &str, tags: &Value, out: &Out) -> Res<()> {
    let mut r = json!({"part": part, "t": now(), "iso": iso(now()), "out": out.json(), "meter": meter(out), "refused": refused(out)});
    if let (Some(m), Some(t)) = (r.as_object_mut(), tags.as_object()) {
        for (k, v) in t {
            m.insert(k.clone(), v.clone());
        }
    }
    append_jsonl(&rows_path(cfg, part), &r)
}

/// Reads the meter with one one-word request on the cheapest model and stops at the meter line (`3-meter-line`).
fn guard(cfg: &Config) -> Res<Value> {
    let line = cfg.v.get("meter_line").and_then(Value::as_f64).ok_or("config: `meter_line` is missing")?;
    let model = cfg.list("probe_models").first().cloned().ok_or("config: `probe_models` is empty")?;
    let args = argv(&model, None, &own(&["--no-session-persistence"]));
    let out = ask(cfg, &args, OK, &stream_path(cfg, &format!("meter-{}", now())), left(cfg)?)?;
    row(cfg, "meter", &json!({"model": model}), &out)?;
    let m = meter(&out);
    let week = m.get("seven_day").and_then(Value::as_f64).ok_or("no meter reading in the stream (rate_limit_event)")?;
    if week >= line {
        return Err(format!("the weekly meter reads {week}, at or above the line {line} (3-meter-line); nothing starts"));
    }
    Ok(m)
}

/// A first call's usage, or nothing.
fn first(out: &Out) -> Usage {
    out.first().unwrap_or_default()
}

/// Fact 2: the fixed load of the leanest worker, per form and model, twice in a row.
fn load(cfg: &Config) -> Res<String> {
    let m = guard(cfg)?;
    let minimal = cfg.s("minimal_system")?;
    let mut lines = vec![format!("meter before: {m}")];
    for model in cfg.list("probe_models") {
        for (form, sys) in [("default", None), ("minimal", Some(minimal.as_str()))] {
            for round in 1..=2u64 {
                let args = argv(&model, sys, &own(&["--no-session-persistence"]));
                let name = format!("load-{model}-{form}-{round}");
                let out = ask(cfg, &args, OK, &stream_path(cfg, &name), left(cfg)?)?;
                row(cfg, "load", &json!({"model": model, "form": form, "round": round}), &out)?;
                let u = first(&out);
                lines.push(format!(
                    "{model} {form} round {round}: input {} + cache write {} + cache read {} = {}; output {}; {}",
                    u.input,
                    u.cache_write,
                    u.cache_read,
                    u.prompt(),
                    u.output,
                    refused(&out).unwrap_or_else(|| "answered".to_owned())
                ));
            }
        }
    }
    Ok(lines.join("\n"))
}

/// One worker of a set: its arguments, its prompt, its stream's name.
struct Job {
    /// The argument list.
    args: Vec<String>,
    /// What goes on standard input.
    prompt: String,
    /// The stream's name.
    name: String,
}

/// Runs `jobs` side by side. With `hold`, the first runs alone until its answer has begun (its stream shows the first
/// partial message), and then the rest start together; without, all start together.
fn run_set(cfg: &Config, jobs: &[Job], hold: bool, limit: u64) -> Res<Vec<Res<Out>>> {
    let n = u64::try_from(jobs.len()).unwrap_or(u64::MAX).max(1);
    let each = limit.checked_div(n).unwrap_or(0);
    std::thread::scope(|s| {
        let mut handles = Vec::new();
        let mut rest: &[Job] = jobs;
        if hold && let Some((one, others)) = jobs.split_first() {
            let path = stream_path(cfg, &one.name);
            handles.push(s.spawn(move || ask(cfg, &one.args, &one.prompt, &stream_path(cfg, &one.name), each)));
            let until = now().saturating_add(120_000);
            loop {
                let begun = read(&path).is_ok_and(|t| t.contains("\"stream_event\"") || t.contains("\"type\":\"result\""));
                if begun || now() > until {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            rest = others;
        }
        for j in rest {
            handles.push(s.spawn(move || ask(cfg, &j.args, &j.prompt, &stream_path(cfg, &j.name), each)));
        }
        Ok(handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|_| Err("a worker thread stopped".to_owned())))
            .collect())
    })
}

/// Fact 1: the shared list read from the cache at the first request, per form and model.
fn prefix(cfg: &Config) -> Res<String> {
    let m = guard(cfg)?;
    let minimal = cfg.s("minimal_system")?;
    let list_text = read(Path::new(&cfg.s("prefix_list")?))?;
    let workers = usize::try_from(cfg.need("prefix_workers", "3-fact1-forms")?).unwrap_or(4).max(2);
    let mut lines = vec![format!("meter before: {m}")];
    for model in cfg.list("probe_models") {
        for form in ["system-hold", "system-all", "message-hold", "blocks-hold", "fork"] {
            let tag = uuid()?;
            let list = format!("Run tag {tag}.\n\nThe area's list (exact text, made by a program):\n\n{list_text}");
            let tail = |k: usize| format!("Place {k} of this run. {OK}");
            let name = |k: usize| format!("prefix-{model}-{form}-{tag}-{k}");
            let partial = own(&["--no-session-persistence", "--include-partial-messages"]);
            let mut jobs: Vec<Job> = Vec::new();
            let mut loader: Option<Out> = None;
            match form {
                "system-hold" | "system-all" => {
                    let sys = format!("{minimal}\n\n{list}");
                    for k in 1..=workers {
                        jobs.push(Job { args: argv(&model, Some(&sys), &partial), prompt: tail(k), name: name(k) });
                    }
                }
                "message-hold" => {
                    for k in 1..=workers {
                        jobs.push(Job { args: argv(&model, Some(&minimal), &partial), prompt: format!("{list}\n\n{}", tail(k)), name: name(k) });
                    }
                }
                "blocks-hold" => {
                    let mut extra = partial;
                    extra.extend(own(&["--input-format", "stream-json"]));
                    for k in 1..=workers {
                        let msg = json!({"type": "user", "message": {"role": "user", "content": [
                            {"type": "text", "text": list}, {"type": "text", "text": tail(k)}]}});
                        jobs.push(Job { args: argv(&model, Some(&minimal), &extra), prompt: format!("{msg}\n"), name: name(k) });
                    }
                }
                _ => {
                    let id = uuid()?;
                    let args = argv(&model, Some(&minimal), &own(&["--session-id", &id]));
                    let out = ask(cfg, &args, &format!("{list}\n\n{OK}"), &stream_path(cfg, &name(0)), left(cfg)?)?;
                    row(cfg, "prefix", &json!({"model": model, "form": form, "tag": tag, "worker": 0, "role": "loader"}), &out)?;
                    loader = Some(out);
                    for k in 1..=workers {
                        let new = uuid()?;
                        let extra = own(&["--resume", &id, "--fork-session", "--session-id", &new]);
                        jobs.push(Job { args: argv(&model, Some(&minimal), &extra), prompt: tail(k), name: name(k) });
                    }
                }
            }
            let hold = form.ends_with("-hold");
            let outs = run_set(cfg, &jobs, hold, left(cfg)?)?;
            let mut firsts: Vec<Usage> = Vec::new();
            for (k, o) in outs.into_iter().enumerate() {
                let o = o?;
                row(cfg, "prefix", &json!({"model": model, "form": form, "tag": tag, "worker": k.saturating_add(1), "held": hold && k > 0}), &o)?;
                firsts.push(first(&o));
            }
            lines.push(prefix_line(&model, form, loader.as_ref().map(first), &firsts));
        }
    }
    Ok(lines.join("\n"))
}

/// One line of fact 1: what the first worker wrote and what the later ones wrote and read.
fn prefix_line(model: &str, form: &str, loader: Option<Usage>, firsts: &[Usage]) -> String {
    let shown = |u: &Usage| format!("w {} r {} in {}", u.cache_write, u.cache_read, u.input);
    let mut s = format!("{model} {form}:");
    if let Some(l) = loader {
        s.push_str(&format!(" loader [{}]", shown(&l)));
    }
    for (k, u) in firsts.iter().enumerate() {
        s.push_str(&format!(" #{} [{}]", k.saturating_add(1), shown(u)));
    }
    s
}

/// Fact 4: widths of one-word workers started at the same moment, until one width is refused.
fn width(cfg: &Config) -> Res<String> {
    let m = guard(cfg)?;
    let minimal = cfg.s("minimal_system")?;
    let model = cfg.list("probe_models").first().cloned().ok_or("config: `probe_models` is empty")?;
    let mut lines = vec![format!("meter before: {m}")];
    let widths: Vec<u64> = cfg.v.get("widths").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).collect()).unwrap_or_default();
    for w in widths {
        let set = uuid()?;
        let jobs: Vec<Job> = (1..=w)
            .map(|k| Job {
                args: argv(&model, Some(&minimal), &own(&["--no-session-persistence"])),
                prompt: format!("Worker {k} of set {set}. {OK}"),
                name: format!("width-{w}-{set}-{k}"),
            })
            .collect();
        let outs = run_set(cfg, &jobs, false, left(cfg)?)?;
        let mut starts: Vec<u64> = Vec::new();
        let mut answers: Vec<u64> = Vec::new();
        let mut refusals: Vec<String> = Vec::new();
        for (k, o) in outs.into_iter().enumerate() {
            let o = o?;
            row(cfg, "width", &json!({"model": model, "width": w, "set": set, "worker": k.saturating_add(1)}), &o)?;
            if let Some(t) = o.t_first_line {
                starts.push(t.saturating_sub(o.t_spawn));
            }
            if let Some(t) = o.t_result {
                answers.push(t.saturating_sub(o.t_spawn));
            }
            if let Some(r) = refused(&o) {
                refusals.push(r);
            }
        }
        let (s_med, s_max) = med_max(&mut starts);
        let (a_med, a_max) = med_max(&mut answers);
        lines.push(format!(
            "width {w}: start median {s_med} ms, max {s_max} ms; answer median {a_med} ms, max {a_max} ms; refused {}: {}",
            refusals.len(),
            refusals.join("; ")
        ));
        if !refusals.is_empty() {
            lines.push(format!("width {w} was refused; wider sets are not tried (3-fact4-widths)"));
            break;
        }
    }
    Ok(lines.join("\n"))
}

/// The median and the largest of `xs` (sorted in place); zeros when empty.
fn med_max(xs: &mut [u64]) -> (u64, u64) {
    xs.sort_unstable();
    let mid = xs.len().checked_div(2).unwrap_or(0);
    (xs.get(mid).copied().unwrap_or(0), xs.last().copied().unwrap_or(0))
}

/// A row's first call.
fn row_first(r: &Value) -> Usage {
    r.pointer("/out/first_call").map(|u| Usage {
        input: u.get("input").and_then(Value::as_u64).unwrap_or(0),
        cache_write: u.get("cache_write").and_then(Value::as_u64).unwrap_or(0),
        cache_read: u.get("cache_read").and_then(Value::as_u64).unwrap_or(0),
        output: u.get("output").and_then(Value::as_u64).unwrap_or(0),
    })
    .unwrap_or_default()
}

/// A text field of a row.
fn tx<'a>(r: &'a Value, k: &str) -> &'a str {
    r.get(k).and_then(Value::as_str).unwrap_or_default()
}

/// Writes `PLATFORM-FACTS.md` from the rows.
fn facts(cfg: &Config) -> Res<String> {
    let mut md = String::from(
        "# Kit v3, stage 3-P: platform facts 1, 2, 4 and 5 (section 11)\n\nWritten by `kit3 probe facts` from the rows in `probe/*.jsonl`. Every figure is a first API call's usage as the stream reported it (input, cache write, cache read), or a time measured by the program. How each was asked: `config.json` decisions `3-worker-form`, `3-fact2-forms`, `3-fact1-forms`, `3-fact4-widths`, `3-fact5`.\n\n",
    );
    md.push_str("## Fact 2: the fixed load of the leanest worker (D111)\n\n| model | system prompt | round | input | cache write | cache read | load | output |\n|---|---|---|---|---|---|---|---|\n");
    for r in jsonl(&rows_path(cfg, "load")) {
        let u = row_first(&r);
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
            tx(&r, "model"),
            tx(&r, "form"),
            r.get("round").and_then(Value::as_u64).unwrap_or(0),
            u.input,
            u.cache_write,
            u.cache_read,
            u.prompt(),
            u.output
        ));
    }
    md.push_str("\n## Fact 1: a shared list read from the cache at the first request (D112)\n\nA later worker reads the list when its first call writes less than a tenth of what the first worker's first call wrote (`3-fact1-forms`). Worker 0 is the fork form's loader.\n\n| model | form | worker | held | cache write | cache read | input | reads the list |\n|---|---|---|---|---|---|---|---|\n");
    let rows = jsonl(&rows_path(cfg, "prefix"));
    let mut verdicts: Vec<String> = Vec::new();
    let mut tags: Vec<String> = Vec::new();
    for r in &rows {
        let t = tx(r, "tag").to_owned();
        if !tags.contains(&t) {
            tags.push(t);
        }
    }
    for tag in &tags {
        let set: Vec<&Value> = rows.iter().filter(|r| tx(r, "tag") == tag).collect();
        let base = set
            .iter()
            .find(|r| r.get("worker").and_then(Value::as_u64) == Some(1))
            .map(|r| row_first(r).cache_write)
            .unwrap_or(0)
            .max(set.iter().find(|r| r.get("worker").and_then(Value::as_u64) == Some(0)).map(|r| row_first(r).cache_write).unwrap_or(0));
        let mut later = 0u64;
        let mut reading = 0u64;
        for r in &set {
            let u = row_first(r);
            let k = r.get("worker").and_then(Value::as_u64).unwrap_or(0);
            let reads = k > 1 || (k == 1 && tx(r, "form") == "fork");
            let ok = u.cache_write.saturating_mul(10) < base;
            if reads {
                later = later.saturating_add(1);
                if ok {
                    reading = reading.saturating_add(1);
                }
            }
            md.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
                tx(r, "model"),
                tx(r, "form"),
                k,
                r.get("held").and_then(Value::as_bool).unwrap_or(false),
                u.cache_write,
                u.cache_read,
                u.input,
                if reads { if ok { "yes" } else { "no" } } else { "(writes it)" }
            ));
        }
        if let Some(r) = set.first() {
            verdicts.push(format!("- {} {}: {reading} of {later} later workers read the list", tx(r, "model"), tx(r, "form")));
        }
    }
    md.push_str("\nPer form:\n\n");
    md.push_str(&verdicts.join("\n"));
    md.push_str("\n\n## Fact 4: workers at once, and what refuses them (D120)\n\n| width | started | answered | refused | start median ms | start max ms | answer median ms | answer max ms |\n|---|---|---|---|---|---|---|---|\n");
    let wrows = jsonl(&rows_path(cfg, "width"));
    let mut widths: Vec<u64> = wrows.iter().filter_map(|r| r.get("width").and_then(Value::as_u64)).collect();
    widths.dedup();
    for w in widths {
        let set: Vec<&Value> = wrows.iter().filter(|r| r.get("width").and_then(Value::as_u64) == Some(w)).collect();
        let mut starts: Vec<u64> = Vec::new();
        let mut answers: Vec<u64> = Vec::new();
        let mut refusals = 0usize;
        for r in &set {
            let spawn = r.pointer("/out/t_spawn").and_then(Value::as_u64).unwrap_or(0);
            if let Some(t) = r.pointer("/out/t_first_line").and_then(Value::as_u64) {
                starts.push(t.saturating_sub(spawn));
            }
            if let Some(t) = r.pointer("/out/t_result").and_then(Value::as_u64) {
                answers.push(t.saturating_sub(spawn));
            }
            if r.get("refused").is_some_and(|v| !v.is_null()) {
                refusals = refusals.saturating_add(1);
            }
        }
        let (sm, sx) = med_max(&mut starts);
        let (am, ax) = med_max(&mut answers);
        md.push_str(&format!("| {w} | {} | {} | {refusals} | {sm} | {sx} | {am} | {ax} |\n", set.len(), answers.len()));
    }
    md.push_str("\n## Fact 5: whether a program can read the meter (D120)\n\nEvery request's stream carried these readings (`rate_limit_event`); the time is when the line arrived. How late a reading is needs a known workload alone: stage 3-P3.\n\n| time | part | weekly | five-hour | status |\n|---|---|---|---|---|\n");
    for part in ["meter", "load", "prefix", "width"] {
        for r in jsonl(&rows_path(cfg, part)) {
            let m = r.get("meter").cloned().unwrap_or_default();
            if m.is_null() {
                continue;
            }
            md.push_str(&format!(
                "| {} | {part} | {} | {} | {} |\n",
                iso(m.get("t").and_then(Value::as_u64).unwrap_or(0)),
                m.get("seven_day").cloned().unwrap_or_default(),
                m.get("five_hour").cloned().unwrap_or_default(),
                m.get("status").and_then(Value::as_str).unwrap_or_default()
            ));
        }
    }
    let total = spent(cfg);
    md.push_str(&format!("\nTokens spent by the probe (every row, all four kinds): {total} of the cap {} (`3-cap-P`). Share of the cap: {:.3}.\n", cfg.n("cap_probe").unwrap_or(0), f(total) / f(cfg.n("cap_probe").unwrap_or(1).max(1))));
    let path = cfg.out("PLATFORM-FACTS.md");
    write(&path, &md)?;
    Ok(format!("wrote {}", path.display()))
}
