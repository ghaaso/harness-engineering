//! The one request of v3 (D111) and the meter (D120).
//!
//! A request is `claude -p` with no tools, no MCP server, project settings only and no saved session. Its system
//! prompt is the minimal one followed by the shared prefix (D112: the fixed form, the conventions, the template and the
//! area's list), because fact 1 found later workers read a list from the cache only there, and only once the first
//! worker's answer has begun (`PLATFORM-FACTS.md`; `3-prefix-form`). The place comes last, in the message.
//!
//! The meter is read from every stream (`rate_limit_event`). Nothing starts at or above a window's line; optional
//! spending (second starts, variants) stops at the set point, the line less the reading's error less the largest rise
//! seen between two readings (D120; `3-meter-line`).

use crate::config::Config;
use crate::dispatch4::{Halt, SharedCap, run_prog_shared};
use crate::session::{Mode, Opts, Out, Usage};
use crate::util::{Res, append_jsonl, now, read};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::mpsc;
use std::time::Duration;

/// One request to make.
#[derive(Debug, Clone)]
pub(crate) struct Ask {
    /// The model.
    pub(crate) model: String,
    /// The shared prefix (after the minimal system prompt).
    pub(crate) system: String,
    /// The message: the place last.
    pub(crate) prompt: String,
    /// The stream's name (unique in the run).
    pub(crate) name: String,
}

/// One request's outcome.
#[derive(Debug, Clone, Default)]
pub(crate) struct Got {
    /// The stream's name.
    pub(crate) name: String,
    /// The model asked.
    pub(crate) model: String,
    /// The answer's text.
    pub(crate) text: String,
    /// Spawn to the answer (or the end).
    pub(crate) ms: u64,
    /// Spawn to the first partial message (the answer has begun).
    pub(crate) begun_ms: Option<u64>,
    /// Why it gave no usable answer, when it did not.
    pub(crate) refused: Option<String>,
    /// The last meter reading in its stream.
    pub(crate) meter: Value,
    /// Its usage, all four kinds; output from the result line (the stream's own count is taken at the start).
    pub(crate) usage: Usage,
    /// The stream file.
    pub(crate) stream: PathBuf,
}

impl Got {
    /// The record kept per request (D121).
    pub(crate) fn json(&self) -> Value {
        json!({"name": self.name, "model": self.model, "ms": self.ms, "begun_ms": self.begun_ms, "refused": self.refused,
               "meter": self.meter, "usage": self.usage.json(), "chars": self.text.chars().count()})
    }
}

/// The argument list of one request. A system prompt over 100 kB goes by file: the whole argument list of a process
/// is limited to 1 MB on this machine (`getconf ARG_MAX`), and the head's prompt holds every touched place's text.
pub(crate) fn argv(cfg: &Config, model: &str, system: &str) -> Res<Vec<String>> {
    let minimal = cfg.s("minimal_system").unwrap_or_default();
    let sys = if system.is_empty() { minimal } else { format!("{minimal}\n\n{system}") };
    let (flag, sys) = if sys.len() > 100_000 {
        let p = cfg.w(&format!("req-system/{:016x}.txt", crate::util::fnv(0xcbf2_9ce4_8422_2325, sys.as_bytes())));
        if !p.is_file() {
            crate::util::write(&p, &sys)?;
        }
        ("--system-prompt-file", p.to_string_lossy().into_owned())
    } else {
        ("--system-prompt", sys)
    };
    Ok([
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
        "--include-partial-messages",
        "--no-session-persistence",
        "--model",
        model,
        "--tools",
        "",
        "--strict-mcp-config",
        "--setting-sources",
        "project",
        flag,
        &sys,
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect())
}

/// The last meter reading in a stream.
pub(crate) fn meter_of(out: &Out) -> Value {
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

/// Why the platform gave no usable answer: a window not `allowed…`, a retry on 429 or 529, no answer, a non-zero
/// exit, or a stop from outside.
pub(crate) fn refused_of(out: &Out) -> Option<String> {
    for e in &out.events {
        let line = e.get("line").cloned().unwrap_or_default();
        let ty = line.get("type").and_then(Value::as_str).unwrap_or_default();
        if ty == "rate_limit_event" {
            let st = line.pointer("/rate_limit_info/status").and_then(Value::as_str).unwrap_or_default();
            if !st.starts_with("allowed") {
                return Some(format!("limit window {st}"));
            }
        }
    }
    if let Some(s) = &out.stopped {
        return Some(s.clone());
    }
    if out.t_result.is_none() {
        return Some("no answer".to_owned());
    }
    if out.result.get("is_error").and_then(Value::as_bool) == Some(true) {
        return Some(format!("error: {}", out.result_text.chars().take(200).collect::<String>()));
    }
    None
}

/// The usage of a request: the result line's count per model when present (it has the true output), else the
/// stream's.
pub(crate) fn usage_of(out: &Out, stream: &Path) -> Usage {
    stream_usage(stream).unwrap_or_else(|| out.usage())
}

/// The result line's count per model, from a kept stream, if the stream has one.
pub(crate) fn stream_models(stream: &Path) -> Option<Vec<(String, Usage)>> {
    let text = read(stream).ok()?;
    for line in text.lines().rev() {
        if !line.contains("\"type\":\"result\"") {
            continue;
        }
        let Some((_, v)) = timed(line) else { continue };
        // `modelUsage` is the session's total per model (a session with several result lines ends with an empty
        // "since last result"); a one-request run has both equal.
        let Some(m) = ["modelUsage", "model_usage_since_last_result"].iter().find_map(|k| v.get(*k).and_then(Value::as_object).filter(|m| !m.is_empty())) else { continue };
        return Some(
            m.iter()
                .map(|(model, x)| {
                    let n = |k: &str| x.get(k).and_then(Value::as_u64).unwrap_or(0);
                    (model.clone(), Usage { input: n("inputTokens"), output: n("outputTokens"), cache_read: n("cacheReadInputTokens"), cache_write: n("cacheCreationInputTokens") })
                })
                .collect(),
        );
    }
    None
}

/// Per model from the session's transcript and its helpers' transcripts, once per message id with the final count,
/// for a stream with no result line (a session the cap or the clock ended): the stream's own output count is the one
/// sent at a message's start.
pub(crate) fn transcript_models(stream: &Path) -> Option<Vec<(String, Usage)>> {
    let text = read(stream).ok()?;
    let init = text.lines().find_map(|l| timed(l).map(|(_, v)| v).filter(|v| v.get("subtype").and_then(Value::as_str) == Some("init")))?;
    let main = crate::session::transcript_path(Path::new(init.get("cwd")?.as_str()?), init.get("session_id")?.as_str()?);
    let mut files = vec![main.clone()];
    if let Ok(rd) = std::fs::read_dir(main.with_extension("").join("subagents")) {
        files.extend(rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "jsonl")));
    }
    let mut last: std::collections::BTreeMap<String, (String, Usage)> = std::collections::BTreeMap::new();
    for fl in &files {
        for v in kit_core::transcript::json_lines(fl, |l| l.contains("\"usage\"")) {
            let (Some(id), Some(model), Some(u)) = (v.pointer("/message/id").and_then(Value::as_str), v.pointer("/message/model").and_then(Value::as_str), v.pointer("/message/usage")) else { continue };
            if model != "<synthetic>" {
                last.insert(id.to_owned(), (model.to_owned(), Usage::of(u)));
            }
        }
    }
    let mut per: std::collections::BTreeMap<String, Usage> = std::collections::BTreeMap::new();
    for (m, u) in last.into_values() {
        let e = per.entry(m).or_default();
        *e = e.plus(&u);
    }
    (!per.is_empty()).then(|| per.into_iter().collect())
}

/// The result line's count per model, summed, from a kept stream (it has the true output), if the stream has one.
pub(crate) fn stream_usage(stream: &Path) -> Option<Usage> {
    let text = read(stream).ok()?;
    for line in text.lines().rev() {
        if !line.contains("\"type\":\"result\"") {
            continue;
        }
        let Some((_, v)) = timed(line) else { continue };
        let Some(m) = ["modelUsage", "model_usage_since_last_result"].iter().find_map(|k| v.get(*k).and_then(Value::as_object).filter(|m| !m.is_empty())) else { continue };
        let mut u = Usage::default();
        for x in m.values() {
            let n = |k: &str| x.get(k).and_then(Value::as_u64).unwrap_or(0);
            u.input = u.input.saturating_add(n("inputTokens"));
            u.output = u.output.saturating_add(n("outputTokens"));
            u.cache_read = u.cache_read.saturating_add(n("cacheReadInputTokens"));
            u.cache_write = u.cache_write.saturating_add(n("cacheCreationInputTokens"));
        }
        return Some(u);
    }
    None
}

/// One line of a kept stream: `<ms>\t<json>` (the session driver's form), or a json object with `t` and `line`.
fn timed(line: &str) -> Option<(u64, Value)> {
    if let Some((t, j)) = line.split_once('\t')
        && let (Ok(t), Ok(v)) = (t.trim().parse::<u64>(), serde_json::from_str::<Value>(j))
    {
        return Some((t, v));
    }
    let v: Value = serde_json::from_str(line).ok()?;
    let t = v.get("t").and_then(Value::as_u64).unwrap_or(0);
    Some((t, v.get("line").cloned().unwrap_or(v)))
}

/// Spawn to the first partial message, from the stream's timed lines.
fn begun_of(out: &Out, stream: &Path) -> Option<u64> {
    let text = read(stream).unwrap_or_default();
    for line in text.lines() {
        if line.contains("\"stream_event\"") {
            let (t, _) = timed(line)?;
            return Some(t.saturating_sub(out.t_spawn));
        }
    }
    None
}

/// Refuses a folder that has instruction files above it (`3-cwd`): the CLI reads `CLAUDE.md`, `.claude/CLAUDE.md` and
/// `.claude/rules` in every folder above its working folder, so a folder under the home folder brings in the person's
/// own `~/.claude/CLAUDE.md` even with `--setting-sources project` (found 10 Dec on the stock arm of f2).
pub(crate) fn outside_instructions(p: &Path) -> Res<()> {
    for a in p.ancestors() {
        for f in ["CLAUDE.md", ".claude/CLAUDE.md", ".claude/rules", "AGENTS.md"] {
            if a.join(f).exists() {
                return Err(format!("{} has `{}` above it, which the CLI would read; use a folder outside it (`req_cwd`, `stock_root`)", p.display(), a.join(f).display()));
            }
        }
    }
    Ok(())
}

/// Runs one request to its end (or its stop), inside the shared cap.
pub(crate) fn one(cfg: &Config, dir: &Path, a: &Ask, cap: &SharedCap, halt: &Halt) -> Res<Got> {
    let cwd = cfg.s("req_cwd").map(PathBuf::from).unwrap_or_else(|_| cfg.w("req-cwd"));
    outside_instructions(&cwd)?;
    std::fs::create_dir_all(&cwd).map_err(|e| format!("{}: {e}", cwd.display()))?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let stream = dir.join(format!("{}.stream", a.name));
    let lease = cfg.n("lease_min").unwrap_or(10).saturating_mul(60_000);
    let o = Opts {
        cwd: &cwd,
        prompt: &a.prompt,
        mode: Mode::New(String::new()),
        model: "",
        tools: Vec::new(),
        deadline: now().saturating_add(lease),
        stream: &stream,
        stop_after_calls: None,
    };
    let out = run_prog_shared(&cfg.s("claude")?, &argv(cfg, &a.model, &a.system)?, &o, cap, halt)?;
    let usage = usage_of(&out, &stream);
    Ok(Got {
        name: a.name.clone(),
        model: a.model.clone(),
        text: out.result_text.clone(),
        ms: out.t_result.unwrap_or(out.t_exit).saturating_sub(out.t_spawn),
        begun_ms: begun_of(&out, &stream),
        refused: refused_of(&out),
        meter: meter_of(&out),
        usage,
        stream,
    })
}

/// Where the meter stands for the next start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Room {
    /// Below the set point: optional spending is allowed (D110's first region).
    Slack,
    /// Between the set point and the line: optional spending is given up, in order (D110).
    Active,
    /// At or above a line: nothing new starts.
    Full,
}

/// The meter as the program knows it: the last readings and the largest rise between two readings, per window.
#[derive(Debug, Default)]
pub(crate) struct Meter {
    state: Mutex<MeterState>,
}

#[derive(Debug, Default, Clone)]
struct MeterState {
    week: Option<f64>,
    five: Option<f64>,
    week_rise: f64,
    five_rise: f64,
    five_resets: Option<u64>,
    week_resets: Option<u64>,
}

/// The reading's error: it comes in whole hundredths (fact 5).
const READ_ERROR: f64 = 0.01;

impl Meter {
    /// Takes a reading from a stream's last `rate_limit_event`.
    pub(crate) fn note(&self, m: &Value) {
        let (Some(w), Some(f5)) = (m.get("seven_day").and_then(Value::as_f64), m.get("five_hour").and_then(Value::as_f64)) else { return };
        let Ok(mut s) = self.state.lock() else { return };
        if let Some(old) = s.week {
            s.week_rise = s.week_rise.max(w - old);
        }
        if let Some(old) = s.five {
            s.five_rise = s.five_rise.max(f5 - old);
        }
        s.week = Some(w);
        s.five = Some(f5);
        s.five_resets = m.get("five_hour_resets").and_then(Value::as_u64);
        s.week_resets = m.get("seven_day_resets").and_then(Value::as_u64);
    }

    /// The last readings (weekly, five-hour).
    pub(crate) fn readings(&self) -> (Option<f64>, Option<f64>) {
        self.state.lock().map(|s| (s.week, s.five)).unwrap_or((None, None))
    }

    /// Where the meter stands: lines from the config (`meter_line`, `meter_line_5h`).
    pub(crate) fn room(&self, cfg: &Config) -> Room {
        let line = cfg.v.get("meter_line").and_then(Value::as_f64).unwrap_or(0.85);
        let line5 = cfg.v.get("meter_line_5h").and_then(Value::as_f64).unwrap_or(0.9);
        let Ok(s) = self.state.lock().map(|s| s.clone()) else { return Room::Full };
        let (w, f5) = (s.week.unwrap_or(0.0), s.five.unwrap_or(0.0));
        if w >= line || f5 >= line5 {
            return Room::Full;
        }
        let set = line - READ_ERROR - s.week_rise.max(0.0);
        let set5 = line5 - READ_ERROR - s.five_rise.max(0.0);
        if w >= set || f5 >= set5 { Room::Active } else { Room::Slack }
    }

    /// Waits while a window is at its line: every five minutes one one-word request on the cheapest model reads the
    /// meter again. Each wait is kept in `waits.jsonl` under `dir`.
    pub(crate) fn wait(&self, cfg: &Config, dir: &Path, cap: &SharedCap) -> Res<()> {
        let mut n = 0u64;
        while self.room(cfg) == Room::Full {
            let (w, f5) = self.readings();
            append_jsonl(&dir.join("waits.jsonl"), &json!({"t": now(), "weekly": w, "five_hour": f5, "why": "a window is at its line (3-meter-line)"}))?;
            std::thread::sleep(Duration::from_secs(300));
            n = n.saturating_add(1);
            let a = Ask { model: cheapest(cfg), system: String::new(), prompt: "Reply with the single word ok.".to_owned(), name: format!("meter-wait-{}-{n}", now()) };
            let g = one(cfg, &dir.join("meter"), &a, cap, &Halt::default())?;
            self.note(&g.meter);
        }
        Ok(())
    }

    /// Reads the meter once (one one-word request on the cheapest model).
    pub(crate) fn read_now(&self, cfg: &Config, dir: &Path, cap: &SharedCap) -> Res<Value> {
        let a = Ask { model: cheapest(cfg), system: String::new(), prompt: "Reply with the single word ok.".to_owned(), name: format!("meter-{}", now()) };
        let g = one(cfg, &dir.join("meter"), &a, cap, &Halt::default())?;
        self.note(&g.meter);
        Ok(g.meter)
    }
}

/// The cheapest model (`models.scan`).
pub(crate) fn cheapest(cfg: &Config) -> String {
    cfg.v.pointer("/models/scan").and_then(Value::as_str).unwrap_or("claude-haiku-5-5").to_owned()
}

/// One request with its lap (D115): when it has not answered within `lap_ms` and the meter is slack, a second start of
/// the same request fires by itself; the first answer is taken and the other is stopped. Gives the answer used and,
/// when a second start fired, the other's record (kept, D121).
pub(crate) fn with_lap(cfg: &Config, dir: &Path, meter: &Meter, a: &Ask, lap_ms: Option<u64>, cap: &SharedCap) -> Res<(Got, Option<Got>)> {
    meter.wait(cfg, dir, cap)?;
    let (tx, rx) = mpsc::channel::<(usize, Res<Got>)>();
    let (ha, hb) = (Halt::default(), Halt::default());
    let second = Ask { name: format!("{}-second", a.name), ..a.clone() };
    std::thread::scope(|s| {
        let t1 = tx.clone();
        let h0 = &ha;
        s.spawn(move || {
            let r = one(cfg, dir, a, cap, h0);
            if t1.send((0, r)).is_err() {}
        });
        let mut fired = false;
        let first = match lap_ms.map(Duration::from_millis) {
            Some(lap) => match rx.recv_timeout(lap) {
                Ok(x) => Some(x),
                Err(_) => None,
            },
            None => None,
        };
        let got0 = if let Some(x) = first {
            x
        } else {
            if lap_ms.is_some() && meter.room(cfg) == Room::Slack {
                fired = true;
                let t2 = tx.clone();
                let h1 = &hb;
                let b = &second;
                s.spawn(move || {
                    let r = one(cfg, dir, b, cap, h1);
                    if t2.send((1, r)).is_err() {}
                });
            }
            rx.recv().map_err(|e| format!("a request's thread ended without an answer: {e}"))?
        };
        // The first answer that came back: stop the other.
        let (i, r) = got0;
        let mut used = r?;
        let mut other: Option<Got> = None;
        if fired {
            if i == 0 { hb.set() } else { ha.set() }
            if let Ok((_, r2)) = rx.recv() {
                other = r2.ok();
            }
            // A first answer that was refused gives way to the other when the other answered.
            if used.refused.is_some()
                && let Some(o) = other.take_if(|o| o.refused.is_none())
            {
                other = Some(std::mem::replace(&mut used, o));
            }
        }
        meter.note(&used.meter);
        Ok((used, other))
    })
}

/// Runs `asks` with at most `width` at once. `gate[k]` names an earlier ask that must have begun its answer before ask
/// `k` starts (D112: later workers of an area wait for the first one's answer to begin, so they read its list from the
/// cache); a gate that has not begun within two minutes, or has ended, opens. `lap[k]` is that ask's lap (D115).
pub(crate) fn run_all(cfg: &Config, dir: &Path, meter: &Meter, asks: &[Ask], gate: &[Option<usize>], lap: &[Option<u64>], width: usize, cap: &SharedCap) -> Vec<Res<(Got, Option<Got>)>> {
    let n = asks.len();
    let state: Mutex<Vec<u8>> = Mutex::new(vec![0u8; n]); // 0 waiting, 1 taken, 2 done
    let results: Mutex<Vec<Option<Res<(Got, Option<Got>)>>>> = Mutex::new((0..n).map(|_| None).collect());
    let started: Mutex<Vec<u64>> = Mutex::new(vec![0u64; n]);
    let open = |k: usize| -> bool {
        let Some(Some(g)) = gate.get(k) else { return true };
        let st = state.lock().map(|s| s.get(*g).copied().unwrap_or(2)).unwrap_or(2);
        if st == 2 {
            return true;
        }
        if st == 0 {
            return false;
        }
        let t0 = started.lock().map(|s| s.get(*g).copied().unwrap_or(0)).unwrap_or(0);
        if now().saturating_sub(t0) > 120_000 {
            return true;
        }
        let name = asks.get(*g).map(|a| a.name.clone()).unwrap_or_default();
        read(&dir.join(format!("{name}.stream"))).is_ok_and(|t| t.contains("\"stream_event\"") || t.contains("\"type\":\"result\""))
    };
    std::thread::scope(|s| {
        for _ in 0..width.max(1).min(n.max(1)) {
            s.spawn(|| {
                loop {
                    let snap: Vec<u8> = state.lock().map(|s| s.clone()).unwrap_or_default();
                    let waiting: Vec<usize> = (0..n).filter(|k| snap.get(*k).copied() == Some(0)).collect();
                    if waiting.is_empty() {
                        return;
                    }
                    // The first waiting ask whose gate is open, claimed under the lock (another thread may take it).
                    let mut pick: Option<usize> = None;
                    for k in waiting {
                        if !open(k) {
                            continue;
                        }
                        if let Ok(mut st) = state.lock()
                            && let Some(x) = st.get_mut(k)
                            && *x == 0
                        {
                            *x = 1;
                            pick = Some(k);
                            break;
                        }
                    }
                    let Some(k) = pick else {
                        std::thread::sleep(Duration::from_millis(50));
                        continue;
                    };
                    if let Ok(mut t) = started.lock()
                        && let Some(x) = t.get_mut(k)
                    {
                        *x = now();
                    }
                    let r = match asks.get(k) {
                        Some(a) => with_lap(cfg, dir, meter, a, lap.get(k).copied().flatten(), cap),
                        None => Err("no such request".to_owned()),
                    };
                    if let Ok(mut rs) = results.lock()
                        && let Some(x) = rs.get_mut(k)
                    {
                        *x = Some(r);
                    }
                    if let Ok(mut st) = state.lock()
                        && let Some(x) = st.get_mut(k)
                    {
                        *x = 2;
                    }
                }
            });
        }
    });
    results.into_inner().unwrap_or_default().into_iter().map(|r| r.unwrap_or_else(|| Err("not run".to_owned()))).collect()
}

/// The answer's json object: the last balanced `{…}` in the text (a fenced block or bare).
pub(crate) fn answer_json(text: &str) -> Result<Value, String> {
    crate::util::last_json(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_system_prompt_goes_by_file_and_a_small_one_inline() -> Res<()> {
        let t = std::env::temp_dir().join(format!("kit3-argv-{}", std::process::id()));
        let cfg = Config { v: json!({"minimal_system": "m"}), step1: t.join("out"), repo: t.clone(), commit: String::new(), krate: String::new(), work: t.join("work") };
        let small = argv(&cfg, "x", "short")?;
        assert!(small.windows(2).any(|w| w[0] == "--system-prompt" && w[1] == "m\n\nshort"));
        let big = "y".repeat(150_000);
        let a = argv(&cfg, "x", &big)?;
        let file = a.windows(2).find(|w| w[0] == "--system-prompt-file").map(|w| w[1].clone()).ok_or("no file flag")?;
        assert_eq!(read(Path::new(&file))?, format!("m\n\n{big}"));
        std::fs::remove_dir_all(&t).unwrap_or_default();
        Ok(())
    }

    #[test]
    fn a_folder_below_instruction_files_is_refused() {
        let root = std::env::temp_dir().join(format!("kit3-oi-{}", std::process::id()));
        let below = root.join("a/b");
        std::fs::create_dir_all(root.join("a/.claude")).ok();
        std::fs::create_dir_all(&below).ok();
        assert!(outside_instructions(&below).is_ok());
        std::fs::write(root.join("a/.claude/CLAUDE.md"), "x").ok();
        assert!(outside_instructions(&below).is_err());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_kept_stream_line_is_read() {
        let l = "1796839224384\t{\"type\":\"result\",\"model_usage_since_last_result\":{\"m\":{\"outputTokens\":3911}}}";
        let (t, v) = timed(l).unwrap_or_default();
        assert_eq!(t, 1_796_839_224_384);
        assert_eq!(v.pointer("/model_usage_since_last_result/m/outputTokens").and_then(Value::as_u64), Some(3911));
    }
}
