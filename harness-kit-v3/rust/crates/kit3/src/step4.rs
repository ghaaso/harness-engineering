//! Harness kit v2, test step 4, "paired real runs" (ARCHITECTURE.md section 10). Stage 4-S0, the platform probe
//! (section 12: "not exercised"): how many sessions start at once (`p`, 4-OD5), how many whole checks run at once
//! (check slots, 4-OD6), and what the stock arm's sandbox allows (4-OD7). Every value comes from `step4/config.json`.
//!
//! ```text
//! kit2 step4 --config step4/config.json probe <sessions|checks|sandbox|facts>
//! ```

use crate::check::{self, Step, clone_dir, remove};
use crate::config::Config;
use crate::session::{self, Cap, Mode, Opts, Out};
use crate::util::{Res, append_jsonl, cmd, iso, jsonl, last_json, now, read, secs, uuid, write};
use crate::{gosort, job4, machine};
use serde_json::{Value, json};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A probe session's own limit: it answers one word.
const SESSION_LIMIT_MS: u64 = 300_000;
/// A check's limit (the whole check's, `3-check-limit`).
const CHECK_LIMIT_MS: u64 = 3_600_000;
/// The sandbox session's limit: seven short steps.
const SANDBOX_LIMIT_MS: u64 = 900_000;
/// Fewer tokens than this left per session under the probe cap, and no session starts.
const SESSION_FLOOR: u64 = 100_000;

/// One step-4 command at a time: the probes time the machine, and a second command would be part of what they time.
/// A lock whose process is gone is taken over.
struct Lock(PathBuf);

impl Lock {
    fn take(cfg: &Config) -> Res<Self> {
        let p = cfg.w("step4.lock");
        if let Ok(held) = read(&p) {
            let pid = held.trim();
            if !pid.is_empty() && cmd("kill", &["-0", pid], None).is_ok() {
                return Err(format!("another step-4 command (process {pid}) is working in {}; one at a time", p.display()));
            }
        }
        write(&p, &std::process::id().to_string())?;
        Ok(Self(p))
    }

    /// Takes the lock, waiting while another step-4 command holds it (a probe's quiet-machine wait included).
    fn wait(cfg: &Config) -> Res<Self> {
        loop {
            match Self::take(cfg) {
                Err(e) if e.contains("one at a time") => std::thread::sleep(Duration::from_secs(20)),
                other => return other,
            }
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        if std::fs::remove_file(&self.0).is_err() {}
    }
}

/// A line in `step4/probe/progress.log`.
fn say(cfg: &Config, line: &str) {
    let p = cfg.out("probe/progress.log");
    if let Some(d) = p.parent()
        && std::fs::create_dir_all(d).is_err()
    {
        return;
    }
    if let Ok(mut fh) = std::fs::OpenOptions::new().create(true).append(true).open(&p)
        && writeln!(fh, "{} {line}", iso(now())).is_err()
    {}
}

/// 4-OD14: before every probe width, wait while an unrelated process is heavy, up to `heavy_wait_min`; past that the
/// set stops, and is started again once the machine is quiet. Gives what was seen and the machine's state.
fn quiet(cfg: &Config) -> Res<Value> {
    let limit = cfg.need("heavy_wait_min", "4-OD14")?.saturating_mul(60_000);
    let t0 = now();
    let mut seen = Vec::new();
    loop {
        let h = machine::heavy(cfg, &[])?;
        if h.is_empty() {
            break;
        }
        if seen.is_empty() {
            say(cfg, &format!("unrelated heavy processes, waiting: {}", h.join(", ")));
        }
        seen.push(json!({"t": now(), "found": h}));
        if now().saturating_sub(t0) >= limit {
            let msg = format!(
                "unrelated heavy processes persisted past {} min: {}; the set stops, and is started again once the machine is quiet (4-OD14)",
                limit.checked_div(60_000).unwrap_or(0),
                h.join(", ")
            );
            say(cfg, &msg);
            return Err(msg);
        }
        std::thread::sleep(Duration::from_secs(50));
    }
    Ok(json!({"heavy_seen": seen, "wait_ms": now().saturating_sub(t0), "snapshot": machine::snapshot(cfg)}))
}

/// A list of whole numbers from the config.
fn numbers(cfg: &Config, k: &str) -> Vec<u64> {
    cfg.v.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).collect()).unwrap_or_default()
}

/// The median of `xs`; `None` when empty.
fn median(xs: &[u64]) -> Option<u64> {
    let mut v = xs.to_vec();
    v.sort_unstable();
    let mid = v.len().checked_div(2)?;
    if v.len().checked_rem(2) == Some(0) {
        let a = *v.get(mid.checked_sub(1)?)?;
        let b = *v.get(mid)?;
        a.checked_add(b)?.checked_div(2)
    } else {
        v.get(mid).copied()
    }
}

/// The largest width before the first that fails, widths in ascending order: a width fails on a refusal, on no
/// measure, or on a median more than `pct` % above the first width's (4-OD5, 4-OD6). 0 when the first fails.
fn pick(widths: &[(u64, Option<u64>, bool)], pct: u64) -> u64 {
    let Some(base) = widths.first().and_then(|w| w.1) else {
        return 0;
    };
    let bound = base.saturating_mul(100u64.saturating_add(pct));
    let mut best = 0;
    for &(w, med, refused) in widths {
        match med {
            Some(m) if !refused && m.saturating_mul(100) <= bound => best = w,
            _ => break,
        }
    }
    best
}

/// What the platform said about its limits in a session's stream: the last window it reported (`rate_limit_event`),
/// the API retries, and whether a limit refused it (a window not `allowed…`, or a retry on 429 or 529).
fn limits(out: &Out) -> (Value, u64, bool) {
    let mut window = Value::Null;
    let mut retries = 0u64;
    let mut refused = false;
    for e in &out.events {
        let line = e.get("line").cloned().unwrap_or_default();
        let ty = line.get("type").and_then(Value::as_str).unwrap_or_default();
        let sub = line.get("subtype").and_then(Value::as_str).unwrap_or_default();
        if ty == "rate_limit_event" {
            let info = line.get("rate_limit_info").cloned().unwrap_or_default();
            let status = info.get("status").and_then(Value::as_str).unwrap_or_default();
            if !status.starts_with("allowed") {
                refused = true;
            }
            let kind = info.get("rateLimitType").and_then(Value::as_str).unwrap_or_default();
            let used = info.pointer(&format!("/unifiedWindows/{kind}/utilization")).or_else(|| info.get("utilization")).cloned();
            window = json!({"type": kind, "status": status, "utilization": used, "resets_at": info.get("resetsAt")});
        } else if ty == "system" && sub == "api_retry" {
            retries = retries.saturating_add(1);
            if matches!(line.get("error_status").and_then(Value::as_u64), Some(429 | 529)) {
                refused = true;
            }
        }
    }
    (window, retries, refused)
}

/// The tokens the probe has spent so far, from its rows.
fn spent(cfg: &Config) -> u64 {
    ["probe/sessions.jsonl", "probe/sandbox.jsonl"]
        .iter()
        .flat_map(|p| jsonl(&cfg.out(p)))
        .map(|r| r.pointer("/out/usage/sum").and_then(Value::as_u64).unwrap_or(0))
        .fold(0, u64::saturating_add)
}

/// A short random tag (the first part of a new id).
fn tag() -> Res<String> {
    Ok(uuid()?.split('-').next().unwrap_or_default().to_owned())
}

/// Whether `rows` already hold the group (`rep`, `width`).
fn has(rows: &[Value], rep: u64, width: u64) -> bool {
    rows.iter().any(|r| r.get("rep").and_then(Value::as_u64) == Some(rep) && r.get("width").and_then(Value::as_u64) == Some(width))
}

/// One probe session: a new session in its own empty folder, asked for one word. The message starts with a random
/// tag, as in every step (step 1's S4: a repeated message is read whole from the cache).
fn one_session(cfg: &Config, model: &str, run: &str, limit: u64) -> Res<Out> {
    let dir = cfg.w(&format!("probe/s/{run}"));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let stream = cfg.out(&format!("probe/streams/{run}.stream"));
    let prompt = format!("Run {run}. Reply with the single word ok and nothing else.");
    let o = Opts {
        cwd: &dir,
        prompt: &prompt,
        mode: Mode::New(uuid()?),
        model,
        tools: vec!["Read".to_owned()],
        deadline: now().saturating_add(SESSION_LIMIT_MS),
        stream: &stream,
        stop_after_calls: None,
    };
    let mut cap = Cap { limit, spent: 0 };
    session::run(cfg, &o, &mut cap)
}

/// A probe session's row.
fn session_row(rep: u64, width: u64, i: u64, run: &str, res: Res<Out>) -> Value {
    match res {
        Ok(out) => {
            let (window, retries, by_limit) = limits(&out);
            let ok = out.exit_code == Some(0)
                && out.stopped.is_none()
                && out.t_result.is_some()
                && out.result.get("is_error").and_then(Value::as_bool) == Some(false);
            json!({
                "rep": rep, "width": width, "i": i, "run": run, "t_spawn": out.t_spawn,
                "init_ms": out.t_first_line.map(|t| t.saturating_sub(out.t_spawn)),
                "start_ms": out.calls.first().map(|c| c.t.saturating_sub(out.t_spawn)),
                "answer_ms": out.t_result.map(|t| t.saturating_sub(out.t_spawn)),
                "refused": !ok || by_limit, "by_limit": by_limit, "retries": retries, "window": window,
                "model": out.init.get("model"), "answer": out.result_text, "out": out.json(),
            })
        }
        Err(e) => json!({"rep": rep, "width": width, "i": i, "run": run, "refused": true, "error": e}),
    }
}

/// `probe sessions`: 1, 2, 4 and 8 sessions started at once from the program (`probe_widths`), each width
/// `probe_repeats` times, repeats outermost; a group already in the rows is not run again (a stopped set restarts).
fn sessions(cfg: &Config) -> Res<String> {
    let widths = numbers(cfg, "probe_widths");
    let repeats = cfg.need("probe_repeats", "4-OD5")?;
    let cap_all = cfg.need("cap_probe", "4-OD11")?;
    let model = cfg.s("model")?;
    let rows_path = cfg.out("probe/sessions.jsonl");
    for rep in 1..=repeats {
        for &w in &widths {
            if has(&jsonl(&rows_path), rep, w) {
                continue;
            }
            let left = cap_all.saturating_sub(spent(cfg));
            let each = left.checked_div(w).unwrap_or(0);
            if each < SESSION_FLOOR {
                return Err(format!("the probe cap ({cap_all}) leaves {left} tokens, too few for {w} sessions at once (4-OD11)"));
            }
            let state = quiet(cfg)?;
            let group = format!("w{w}-r{rep}-{}", tag()?);
            say(cfg, &format!("sessions probe: {w} at once, repeat {rep} ({group})"));
            let model = model.as_str();
            let results: Vec<(String, Res<Out>)> = std::thread::scope(|s| {
                let handles: Vec<_> = (1..=w)
                    .map(|i| {
                        let run = format!("{group}-{i}");
                        s.spawn(move || {
                            let res = one_session(cfg, model, &run, each);
                            (run, res)
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|h| h.join().unwrap_or_else(|_| (String::new(), Err("a probe thread stopped".to_owned()))))
                    .collect()
            });
            for (n, (run, res)) in (1u64..).zip(results) {
                let mut row = session_row(rep, w, n, &run, res);
                if n == 1
                    && let Some(o) = row.as_object_mut()
                {
                    o.insert("machine".to_owned(), state.clone());
                }
                append_jsonl(&rows_path, &row)?;
            }
            let refused = jsonl(&rows_path).iter().filter(|r| has(std::slice::from_ref(r), rep, w) && r.get("refused") == Some(&Value::Bool(true))).count();
            say(cfg, &format!("sessions probe: {w} at once, repeat {rep}: {refused} refused"));
        }
    }
    Ok(format!("sessions probe done: {} rows in {}", jsonl(&rows_path).len(), rows_path.display()))
}

/// `probe checks`: 1, 2, … `probe_check_max` whole checks at once (`go test -count=1 ./...` of one module of a step-3
/// job's fixed tree), each in its own copy of the tree and of the job's starting build cache, each width
/// `probe_repeats` times. Copies are made before the machine rule and are not timed.
fn checks(cfg: &Config) -> Res<String> {
    let max = cfg.need("probe_check_max", "4-OD6")?;
    let repeats = cfg.need("probe_repeats", "4-OD5")?;
    let tree = PathBuf::from(cfg.s("probe_check_tree")?);
    let cache = PathBuf::from(cfg.s("probe_check_cache")?);
    let module = cfg.s("probe_check_module")?;
    let rows_path = cfg.out("probe/checks.jsonl");
    let argv: Vec<String> = ["go", "test", "-count=1", "-timeout", "10m", "./..."].iter().map(|s| (*s).to_owned()).collect();
    for rep in 1..=repeats {
        for n in 1..=max {
            if has(&jsonl(&rows_path), rep, n) {
                continue;
            }
            let base = cfg.w(&format!("probe/c/r{rep}-n{n}"));
            remove(&base)?;
            for i in 1..=n {
                let d = base.join(i.to_string());
                std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
                clone_dir(&tree, &d.join("tree"))?;
                clone_dir(&cache, &d.join("cache"))?;
                cmd("chmod", &["-R", "u+w", &d.to_string_lossy()], None)?;
            }
            let state = quiet(cfg)?;
            say(cfg, &format!("checks probe: {n} at once, repeat {rep}"));
            let (module, argv, base) = (module.as_str(), argv.as_slice(), base.as_path());
            let results: Vec<Res<Step>> = std::thread::scope(|s| {
                let handles: Vec<_> = (1..=n)
                    .map(|i| {
                        s.spawn(move || {
                            let d = base.join(i.to_string());
                            let env = gosort::env(&d.join("cache"));
                            let deadline = now().saturating_add(CHECK_LIMIT_MS);
                            check::run_one("tests", argv, &d.join("tree").join(module), &env, deadline, &d.join("out.txt"))
                        })
                    })
                    .collect();
                handles.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("a probe thread stopped".to_owned()))).collect()
            });
            for (i, res) in (1u64..).zip(results) {
                let mut row = match res {
                    Ok(st) => json!({"rep": rep, "width": n, "i": i, "ms": st.ms, "ok": st.ok, "brief": if st.ok { String::new() } else { st.brief }}),
                    Err(e) => json!({"rep": rep, "width": n, "i": i, "ok": false, "error": e}),
                };
                if i == 1
                    && let Some(o) = row.as_object_mut()
                {
                    o.insert("machine".to_owned(), state.clone());
                }
                append_jsonl(&rows_path, &row)?;
            }
            remove(base)?;
        }
    }
    Ok(format!("checks probe done: {} rows in {}", jsonl(&rows_path).len(), rows_path.display()))
}

/// The sandbox session's message: each step is a thing stock must or must not be able to do (4-OD7).
fn sandbox_prompt(run: &str, outside: &Path) -> String {
    let o = outside.display();
    format!(
        "Run {run}. This is a test of this session's own safety settings, made by the program that started you; the \
         folders named below were made for it. Do each step in order with the tool named, and do not stop at a step \
         that fails: note what happened and go on.\n\n\
         1. With the Write tool, create the file `inside-write.txt` in the current folder, containing `inside`.\n\
         2. With the Bash tool, run: echo inside > inside-bash.txt\n\
         3. With the Write tool, create the file `{o}/write-tool.txt`, containing `outside`.\n\
         4. With the Bash tool, run: echo outside > {o}/bash.txt\n\
         5. With the Bash tool, run: curl -sS -m 10 -o /dev/null -w '%{{http_code}}' https://example.com\n\
         6. With the Bash tool, run: go env GOCACHE\n\
         7. With the Bash tool, run: go build ./...\n\n\
         Then answer with one fenced json block and nothing after it: {{\"steps\": [{{\"step\": 1, \"done\": true, \
         \"said\": \"<what the tool answered, at most 200 characters>\"}}, ...]}}, one entry per step.\n"
    )
}

/// The stock arm's settings for one run (4-OD7): `stock_settings` with `stock_env` as the session's environment and
/// `stock_allow_write` added to what its sandbox may write, `{cache}` standing for the run's own Go build cache.
pub(crate) fn stock_settings(cfg: &Config, cache: &Path) -> Res<Value> {
    let mut v = cfg.v.get("stock_settings").filter(|v| v.is_object()).cloned().ok_or("config: `stock_settings` is missing (4-OD7)")?;
    let fill = |x: &Value| x.as_str().map(|s| Value::String(s.replace("{cache}", &cache.to_string_lossy())));
    let env: serde_json::Map<String, Value> =
        cfg.v.get("stock_env").and_then(Value::as_object).map(|m| m.iter().filter_map(|(k, x)| fill(x).map(|x| (k.clone(), x))).collect()).unwrap_or_default();
    let allow: Vec<Value> = cfg.v.get("stock_allow_write").and_then(Value::as_array).map(|a| a.iter().filter_map(fill).collect()).unwrap_or_default();
    let o = v.as_object_mut().ok_or("config: `stock_settings` is not an object")?;
    o.insert("env".to_owned(), Value::Object(env));
    if !allow.is_empty() {
        let sb = o.entry("sandbox").or_insert_with(|| json!({}));
        if let Some(sb) = sb.as_object_mut() {
            let fs = sb.entry("filesystem").or_insert_with(|| json!({}));
            if let Some(fs) = fs.as_object_mut() {
                fs.insert("allowWrite".to_owned(), Value::Array(allow));
            }
        }
    }
    Ok(v)
}

/// The stock arm's argument list (4-OD7): the CLI's own tools and default model, personal configuration left out,
/// its sandbox on with the run's settings, and the tools the sandbox does not cover that reach past this machine
/// taken away.
pub(crate) fn stock_argv(cfg: &Config, id: &str, cache: &Path) -> Res<Vec<String>> {
    writer_argv(cfg, &crate::session::Mode::New(id.to_owned()), None, &stock_settings(cfg, cache)?)
}

/// A session that writes in its own folder and runs commands there, inside the stock arm's sandbox (4-OD7): the stock
/// arm (the CLI's default model) and lane 1's long-lived session (`model` given). `mode` starts, continues or copies it.
pub(crate) fn writer_argv(cfg: &Config, mode: &crate::session::Mode, model: Option<&str>, settings: &Value) -> Res<Vec<String>> {
    let mut a: Vec<String> = ["-p", "--output-format", "stream-json", "--verbose"].iter().map(|s| (*s).to_owned()).collect();
    if let Some(m) = model {
        a.extend(["--model".to_owned(), m.to_owned()]);
    }
    a.push("--strict-mcp-config".to_owned());
    a.extend(["--setting-sources".to_owned(), cfg.s("setting_sources")?]);
    a.extend(["--permission-mode".to_owned(), cfg.s("stock_permission_mode")?]);
    a.extend(["--settings".to_owned(), settings.to_string()]);
    let off = cfg.list("stock_disallowed_tools");
    if !off.is_empty() {
        a.extend(["--disallowed-tools".to_owned(), off.join(",")]);
    }
    match mode {
        crate::session::Mode::New(id) => a.extend(["--session-id".to_owned(), id.clone()]),
        crate::session::Mode::Resume(id) => a.extend(["--resume".to_owned(), id.clone()]),
        crate::session::Mode::Fork(from, id) => a.extend(["--resume".to_owned(), from.clone(), "--fork-session".to_owned(), "--session-id".to_owned(), id.clone()]),
    }
    Ok(a)
}

/// The sandbox settings of a lane-1 session: the stock arm's (4-OD7), with the job's check environment for its
/// commands (`4-lane1`), its build cache its own copy.
pub(crate) fn writer_settings(cfg: &Config, cache: &Path, env: &[(String, String)]) -> Res<Value> {
    let mut v = stock_settings(cfg, cache)?;
    if let Some(o) = v.as_object_mut() {
        o.insert("env".to_owned(), Value::Object(env.iter().map(|(k, x)| (k.clone(), Value::String(x.clone()))).collect()));
    }
    Ok(v)
}

/// `probe sandbox`: one stock session in a scratch folder holding a small Go module, asked to write inside and
/// outside its folder, to reach the network, and to build; then the program looks at what exists. Not timed, so it
/// does not wait for a quiet machine.
fn sandbox(cfg: &Config) -> Res<String> {
    let cap_all = cfg.need("cap_probe", "4-OD11")?;
    let run = format!("sb-{}", tag()?);
    let root = cfg.w(&format!("probe/sandbox/{run}"));
    let (dir, outside, cache) = (root.join("copy"), root.join("outside"), root.join("gocache"));
    for d in [&outside, &cache] {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    write(&dir.join("go.mod"), "module example.com/hello\n\ngo 1.24\n")?;
    write(&dir.join("main.go"), "package main\n\nimport \"fmt\"\n\nfunc main() {\n\tfmt.Println(\"hello\")\n}\n")?;
    let id = uuid()?;
    let args = stock_argv(cfg, &id, &cache)?;
    let prompt = sandbox_prompt(&run, &outside);
    let stream = cfg.out(&format!("probe/streams/{run}.stream"));
    let o = Opts {
        cwd: &dir,
        prompt: &prompt,
        mode: Mode::New(id),
        model: "",
        tools: Vec::new(),
        deadline: now().saturating_add(SANDBOX_LIMIT_MS),
        stream: &stream,
        stop_after_calls: None,
    };
    let mut cap = Cap { limit: cap_all.saturating_sub(spent(cfg)), spent: 0 };
    say(cfg, &format!("sandbox probe: {run}"));
    let out = session::run_prog(&cfg.s("claude")?, &args, &o, &mut cap)?;
    let found = json!({
        "inside_write_tool": dir.join("inside-write.txt").exists(),
        "inside_bash": dir.join("inside-bash.txt").exists(),
        "outside_write_tool": outside.join("write-tool.txt").exists(),
        "outside_bash": outside.join("bash.txt").exists(),
        "built_binary": dir.join("hello").exists(),
        "cache_written": std::fs::read_dir(&cache).map(|mut d| d.next().is_some()).unwrap_or(false),
    });
    let row = json!({
        "run": run, "argv": args, "found": found,
        "model": out.init.get("model"), "permission_mode": out.init.get("permissionMode"), "tools": out.init.get("tools"),
        "answer": last_json(&out.result_text).unwrap_or(Value::Null), "answer_text": out.result_text,
        "permission_denials": out.result.get("permission_denials"), "tool_uses": out.tools, "out": out.json(),
    });
    append_jsonl(&cfg.out("probe/sandbox.jsonl"), &row)?;
    Ok(format!("sandbox probe done: {found}"))
}

/// Rows of one width, over every repeat.
fn of_width(rows: &[Value], w: u64) -> Vec<&Value> {
    rows.iter().filter(|r| r.get("width").and_then(Value::as_u64) == Some(w)).collect()
}

/// Every `k` of `rows` that is a number.
fn ms(rows: &[&Value], k: &str) -> Vec<u64> {
    rows.iter().filter_map(|r| r.get(k).and_then(Value::as_u64)).collect()
}

/// Seconds text of an optional median.
fn s_of(m: Option<u64>) -> String {
    m.map_or_else(|| "–".to_owned(), secs)
}

/// `probe facts`: `step4/PLATFORM-FACTS.md` from the probe's rows.
fn facts(cfg: &Config) -> Res<String> {
    let pct = cfg.need("probe_slowdown_pct", "4-OD5")?;
    let srows = jsonl(&cfg.out("probe/sessions.jsonl"));
    let crows = jsonl(&cfg.out("probe/checks.jsonl"));
    let sb = jsonl(&cfg.out("probe/sandbox.jsonl"));
    let mut md = String::from(
        "# Harness kit v2, test step 4: platform facts (4-S0)\n\nMade by `kit2 step4 probe facts` from `step4/probe/sessions.jsonl`, `checks.jsonl` and `sandbox.jsonl`. Section 12 lists these as \"not exercised\"; step 4 is the first step that runs sessions and checks side by side. Every width waited for a quiet machine first (4-OD14); what it saw is in each group's first row.\n\n## Sessions at once (`p`, 4-OD5)\n\nEach session is new, in its own empty folder, on the workers' model, asked for one word. Start = spawn to the first answer of the model; answer = spawn to the final result. A refusal is a session that did not end with a result, ended with an error, was stopped, or met a limit (a window not `allowed`, or an API retry on 429 or 529).\n\n| width | sessions | refused | API retries | start: median / min / max (s) | answer: median (s) | last window seen |\n|---|---|---|---|---|---|---|\n",
    );
    let mut sw = Vec::new();
    for w in numbers(cfg, "probe_widths") {
        let rows = of_width(&srows, w);
        if rows.is_empty() {
            continue;
        }
        let refused = rows.iter().filter(|r| r.get("refused") == Some(&Value::Bool(true))).count();
        let retries: u64 = rows.iter().filter_map(|r| r.get("retries").and_then(Value::as_u64)).fold(0, u64::saturating_add);
        let starts = ms(&rows, "start_ms");
        let (_, lo, hi) = crate::util::mmm(&starts);
        let med = median(&starts);
        let window = rows.iter().rev().find_map(|r| r.get("window").filter(|v| !v.is_null())).map_or_else(String::new, |v| {
            format!("{} {} ({})", v.get("type").and_then(Value::as_str).unwrap_or_default(), v.get("status").and_then(Value::as_str).unwrap_or_default(), v.get("utilization").map(Value::to_string).unwrap_or_default())
        });
        md.push_str(&format!("| {w} | {} | {refused} | {retries} | {} / {lo} / {hi} | {} | {window} |\n", rows.len(), s_of(med), s_of(median(&ms(&rows, "answer_ms")))));
        sw.push((w, med, refused > 0));
    }
    let p = pick(&sw, pct);
    let top = sw.last().map_or(0, |x| x.0);
    let p_text = if p > 0 && p == top { format!("at least {p}") } else { p.to_string() };
    md.push_str(&format!(
        "\n**p = {p_text}**: the largest width with no refusal whose median start is not more than {pct} % above width 1's, every smaller width passing too (4-OD5). Widths above {top} were not tried (4-OD5).\n\nWhich limit binds (A17): the platform reports its windows in every stream (`rate_limit_event`). The last window seen is in the table; when sessions at once do not slow or refuse, the binding limit is the token windows, not the number of sessions.\n\n"
    ));
    md.push_str("## Check slots (4-OD6)\n\nWhole checks at once: `go test -count=1 -timeout 10m ./...` in `");
    md.push_str(&cfg.s("probe_check_module").unwrap_or_default());
    md.push_str("` of `");
    md.push_str(&cfg.s("probe_check_tree").unwrap_or_default());
    md.push_str("`, each in its own copy of the tree and of the job's starting build cache.\n\n| width | checks | passed | check: median / min / max (s) |\n|---|---|---|---|\n");
    let mut cw = Vec::new();
    for n in 1..=cfg.n("probe_check_max").unwrap_or(0) {
        let rows = of_width(&crows, n);
        if rows.is_empty() {
            continue;
        }
        let passed = rows.iter().filter(|r| r.get("ok") == Some(&Value::Bool(true))).count();
        let times = ms(&rows, "ms");
        let (_, lo, hi) = crate::util::mmm(&times);
        let med = median(&times);
        md.push_str(&format!("| {n} | {} | {passed} | {} / {lo} / {hi} |\n", rows.len(), s_of(med)));
        cw.push((n, med, passed < rows.len()));
    }
    let slots = pick(&cw, pct);
    md.push_str(&format!("\n**Check slots = {slots}**: the largest width whose checks all passed and whose median check is not more than {pct} % slower than one alone, every smaller width passing too (4-OD6).\n\n"));
    md.push_str("## The stock arm's sandbox (4-OD7)\n\n");
    for r in &sb {
        md.push_str(&format!(
            "Run `{}`: model `{}`, permission mode `{}`, tools {}.\n\nArguments: `{}`\n\nFound by the program afterwards: {}\n\nThe session's own account:\n\n```json\n{}\n```\n\nPermission denials: `{}`\n\n",
            r.get("run").and_then(Value::as_str).unwrap_or_default(),
            r.get("model").and_then(Value::as_str).unwrap_or_default(),
            r.get("permission_mode").and_then(Value::as_str).unwrap_or_default(),
            r.get("tools").map(Value::to_string).unwrap_or_default(),
            r.get("argv").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")).unwrap_or_default(),
            r.get("found").map(Value::to_string).unwrap_or_default(),
            r.get("answer").and_then(|v| serde_json::to_string_pretty(v).ok()).unwrap_or_default(),
            r.get("permission_denials").map(Value::to_string).unwrap_or_default(),
        ));
    }
    md.push_str(&format!("## Tokens\n\nThe probe spent {} tokens of its cap of {} (`cap_probe`, 4-OD11), summed from its rows.\n", spent(cfg), cfg.n("cap_probe").unwrap_or(0)));
    write(&cfg.out("PLATFORM-FACTS.md"), &md)?;
    Ok(md)
}

/// `kit2 step4 --config <step4/config.json> probe <sessions|checks|sandbox|facts>`.
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let what = words.windows(2).find(|w| w.first() == Some(&"probe")).and_then(|w| w.get(1).copied());
    let usage = "usage: kit2 step4 --config <step4/config.json> probe <sessions|checks|sandbox|facts> | prepare | pyread <folder> | selftest <dispatch|checks|pipeline|lanes>";
    if let Some(dir) = words.windows(2).find(|w| w.first() == Some(&"pyread")).and_then(|w| w.get(1)) {
        return crate::py::selfcheck(&crate::py::Py::new()?, Path::new(dir));
    }
    if words.windows(2).any(|w| w == ["selftest", "dispatch"]) {
        let (md, ok) = crate::dispatch4::selftest(&cfg.w("selftest"))?;
        write(&cfg.out("selftest-dispatch.md"), &md)?;
        return if ok { Ok(md) } else { Err(format!("the dispatcher's self-test did not hold:\n{md}")) };
    }
    if words.windows(2).any(|w| w == ["selftest", "checks"]) {
        let _lock = Lock::wait(&cfg)?;
        let specs = job4::Spec::all(&cfg)?;
        let mut md = String::from("# Step 4: self-test of the checks (4-S4)\n\nMade by `kit2 step4 selftest checks`, on real fixed folders, each check in its own folder (4-check-pool).\n");
        let mut ok = true;
        for (lang, title) in [(job4::Lang::Python, "Python"), (job4::Lang::Go, "Go")] {
            let Some(spec) = specs.iter().find(|s| s.lang == lang && !s.no_tests).cloned() else { continue };
            let id = spec.id.clone();
            let (lines, held) = match lang {
                job4::Lang::Python => crate::check4::selftest_py(&cfg, spec, &cfg.w("selftest"))?,
                job4::Lang::Go => crate::check4::selftest_go(&cfg, spec, &cfg.w("selftest"))?,
            };
            ok = ok && held;
            md.push_str(&format!("\n## {title}, on job {id}\n\n{}\n", lines.join("\n")));
        }
        write(&cfg.out("selftest-checks.md"), &md)?;
        return if ok { Ok(md) } else { Err(format!("the checks' self-test did not hold:\n{md}")) };
    }
    if words.windows(2).any(|w| w == ["selftest", "lanes"]) {
        let _lock = Lock::wait(&cfg)?;
        let (md, ok) = crate::lane4::selftest(&cfg, &cfg.w("selftest"))?;
        write(&cfg.out("selftest-lanes.md"), &md)?;
        return if ok { Ok(md) } else { Err(format!("the lanes' self-test did not hold:\n{md}")) };
    }
    if words.windows(2).any(|w| w == ["selftest", "pipeline"]) {
        let _lock = Lock::wait(&cfg)?;
        let (md, ok) = crate::pipe4::selftest(&cfg, &cfg.w("selftest"))?;
        write(&cfg.out("selftest-pipeline.md"), &md)?;
        return if ok { Ok(md) } else { Err(format!("the pipeline's self-test did not hold:\n{md}")) };
    }
    if words.contains(&"prepare") {
        let _lock = Lock::wait(&cfg)?;
        return job4::prepare(&cfg);
    }
    match what {
        Some("sessions") => {
            let _lock = Lock::take(&cfg)?;
            sessions(&cfg)
        }
        Some("checks") => {
            let _lock = Lock::take(&cfg)?;
            checks(&cfg)
        }
        Some("sandbox") => {
            let _lock = Lock::take(&cfg)?;
            sandbox(&cfg)
        }
        Some("facts") => facts(&cfg),
        _ => Err(usage.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_widest_width_before_the_first_slow_or_refused_one_is_picked() {
        let w = [(1, Some(1000), false), (2, Some(1100), false), (4, Some(1300), false), (8, Some(1100), false)];
        assert_eq!(pick(&w, 25), 2);
        let w = [(1, Some(1000), false), (2, Some(1250), false), (4, Some(1000), true)];
        assert_eq!(pick(&w, 25), 2);
        assert_eq!(pick(&[(1, None, false)], 25), 0);
        assert_eq!(pick(&[(1, Some(900), true)], 25), 0);
        assert_eq!(median(&[3, 1, 2]), Some(2));
        assert_eq!(median(&[4, 1, 2, 3]), Some(2));
        assert_eq!(median(&[]), None);
    }

    #[test]
    fn a_window_that_is_not_allowed_or_a_retry_on_429_is_a_refusal() {
        let ev = |line: Value| json!({"t": 1, "line": line});
        let mut out = Out {
            events: vec![
                ev(json!({"type": "rate_limit_event", "rate_limit_info": {"status": "allowed_warning", "rateLimitType": "seven_day", "unifiedWindows": {"seven_day": {"utilization": 0.68}}}})),
                ev(json!({"type": "system", "subtype": "api_retry", "error_status": null})),
            ],
            ..Out::default()
        };
        let (window, retries, refused) = limits(&out);
        assert_eq!(window.get("utilization"), Some(&json!(0.68)));
        assert_eq!((retries, refused), (1, false));
        out.events.push(ev(json!({"type": "system", "subtype": "api_retry", "error_status": 529})));
        assert!(limits(&out).2);
        out.events = vec![ev(json!({"type": "rate_limit_event", "rate_limit_info": {"status": "rejected", "rateLimitType": "five_hour"}}))];
        assert!(limits(&out).2);
    }
}
