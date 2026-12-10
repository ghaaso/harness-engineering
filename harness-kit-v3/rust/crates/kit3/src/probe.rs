//! S4, the platform probe. Section 12 of the design: "None of the lines marked 'not exercised' was tried by us. Try
//! each before building on it; test step 1 is the first place to do so."
//!
//! Parts (`--part <name>`, default all in this order), each writing its facts to `step1/probe/facts.json` as it ends:
//! - `basics`: the start-up line, the bare prefix (system text and tools), and which instructions reach the window;
//! - `fork`: whether a copy of a session reads the cache its original wrote, and warm samples of each arm's ratio;
//! - `folder`: whether the cache is per folder;
//! - `stop`: whether an outside process can start, stop and wake a session;
//! - `lifetime`: how long a fork's and a resumed session's cached prefix lives (waits near 5 minutes, then near an
//!   hour if still warm), with expired samples of each ratio;
//! - `silence`: a cold start of every layer after the measured lifetime + 2 minutes of no session at all.
//!
//! `kit2 probe --config <...> --facts` writes `harness-kit-v2/step1/PLATFORM-FACTS.md` from what was measured.

use crate::config::Config;
use crate::prompts;
use crate::session::{self, Cap, Mode, Opts, Out};
use crate::util::{Res, append_jsonl, f, jsonl, now, opt, read, read_json, tree_hash, uuid, write, write_json};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The probe's state: its cap, its call count, its facts.
struct Probe<'a> {
    cfg: &'a Config,
    cap: Cap,
    n: usize,
    facts: Value,
    fixed: PathBuf,
    /// The last API response of any probe call (the last hit on the system and tools layer).
    last_hit: u64,
}

impl<'a> Probe<'a> {
    fn new(cfg: &'a Config) -> Res<Self> {
        let limit = cfg.need("cap_s4", "OD13 (the S4 cap)")?;
        let calls = jsonl(&cfg.out("probe/calls.jsonl"));
        let spent = calls
            .iter()
            .filter_map(|v| v.pointer("/out/usage/sum").and_then(Value::as_u64))
            .fold(0u64, u64::saturating_add);
        let last_hit = calls
            .iter()
            .filter_map(|v| {
                v.pointer("/out/calls")
                    .and_then(Value::as_array)
                    .and_then(|a| a.last())
                    .and_then(|c| c.get("t"))
                    .and_then(Value::as_u64)
            })
            .max()
            .unwrap_or(0);
        Ok(Self {
            cfg,
            cap: Cap { limit, spent },
            n: calls.len(),
            facts: read_json(&cfg.out("probe/facts.json")).unwrap_or_else(|_| json!({})),
            fixed: cfg.w("fixed"),
            last_hit,
        })
    }

    /// One probe call, logged to `step1/probe/calls.jsonl`.
    fn call(&mut self, label: &str, cwd: &Path, prompt: &str, mode: Mode, stop_after: Option<usize>) -> Res<Out> {
        self.n = self.n.saturating_add(1);
        let stream = self.cfg.out(&format!("probe/streams/{:03}-{label}.stream", self.n));
        let model = self.cfg.s("model")?;
        let mode_json = format!("{mode:?}");
        let o = Opts {
            cwd,
            prompt,
            mode,
            model: &model,
            tools: self.cfg.list("tools"),
            deadline: now().saturating_add(600_000),
            stream: &stream,
            stop_after_calls: stop_after,
        };
        let out = session::run(self.cfg, &o, &mut self.cap)?;
        append_jsonl(
            &self.cfg.out("probe/calls.jsonl"),
            &json!({"n": self.n, "label": label, "cwd": cwd, "mode": mode_json, "prompt_chars": prompt.len(), "out": out.json()}),
        )?;
        if let Some(t) = out.last_hit() {
            self.last_hit = self.last_hit.max(t);
        }
        if out.stopped.as_deref() == Some("token cap") {
            return Err(format!("the S4 token cap ({}) was reached", self.cap.limit));
        }
        if out.t_result.is_none() && stop_after.is_none() {
            return Err(format!(
                "probe call {label} gave no answer (exit {:?}); see {}",
                out.exit_code,
                stream.display()
            ));
        }
        Ok(out)
    }

    /// Records a fact.
    fn fact(&mut self, key: &str, v: Value) -> Res<()> {
        if let Some(m) = self.facts.as_object_mut() {
            m.insert(key.to_owned(), v);
        }
        write_json(&self.cfg.out("probe/facts.json"), &self.facts)
    }

    /// A number fact.
    fn num(&self, key: &str) -> Option<u64> {
        self.facts.get(key).and_then(Value::as_u64)
    }
}

/// `x / y`, 0 when `y` is 0, rounded to 3 places.
pub fn ratio(x: u64, y: u64) -> f64 {
    if y == 0 {
        return 0.0;
    }
    (f(x) / f(y) * 1000.0).round() / 1000.0
}

/// Arm (a)'s ratio: (cache read − bare prefix) ÷ the site record's tokens.
pub fn ratio_a(fork: &Out, bare: u64, record: u64) -> f64 {
    ratio(fork.first().map_or(0, |u| u.cache_read).saturating_sub(bare), record)
}

/// Arm (b)'s ratio: cache read ÷ bare prefix.
pub fn ratio_b(s: &Out, bare: u64) -> f64 {
    ratio(s.first().map_or(0, |u| u.cache_read), bare)
}

/// Arm (c)'s ratio: cache read ÷ the window before (the last call's prompt).
pub fn ratio_c(next: &Out, window: u64) -> f64 {
    ratio(next.first().map_or(0, |u| u.cache_read), window)
}

/// The share of a window's own part (beyond the bare prefix) that was read from the cache: (cache read − bare) ÷
/// (window − bare). It tells a lapsed session from a warm one even when the shared system layer is still warm.
pub fn beyond(next: &Out, bare: u64, window: u64) -> f64 {
    ratio(next.first().map_or(0, |u| u.cache_read).saturating_sub(bare), window.saturating_sub(bare))
}

/// `kit2 probe --config <...> [--part <name>] [--facts]`.
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    if args.iter().any(|a| a == "--facts") {
        return facts_md(&cfg);
    }
    let mut p = Probe::new(&cfg)?;
    let (h0, _) = tree_hash(&p.fixed)?;
    let parts: Vec<&str> = match opt(args, "--part") {
        Some(x) => vec![x],
        None => vec!["basics", "fork", "folder", "stop", "lifetime", "silence"],
    };
    for part in parts {
        match part {
            "basics" => basics(&mut p)?,
            "fork" => fork(&mut p)?,
            "folder" => folder(&mut p)?,
            "stop" => stop(&mut p)?,
            "lifetime" => lifetime(&mut p)?,
            "silence" => silence(&mut p)?,
            other => return Err(format!("no probe part `{other}`")),
        }
        append_jsonl(&cfg.out("probe/progress.jsonl"), &json!({"t": now(), "part": part, "spent": p.cap.spent}))?;
        kit_queue::sys::err(&format!("{part} done; S4 tokens so far {} of {}\n", p.cap.spent, p.cap.limit));
    }
    let (h1, n) = tree_hash(&p.fixed)?;
    let want = read_json(&cfg.out("site/fixed.json"))?;
    let same = want.get("hash").and_then(Value::as_str) == Some(h1.as_str()) && h0 == h1;
    p.fact("fixed_folder_unchanged", json!({"before": h0, "after": h1, "files": n, "same_as_made": same}))?;
    facts_md(&cfg)
}

/// The start-up line, the bare prefix, the instruction check.
fn basics(p: &mut Probe) -> Res<()> {
    let fixed = p.fixed.clone();
    let a = p.call("init", &fixed, prompts::OK, Mode::New(uuid()?), None)?;
    let b = p.call("bare", &fixed, "Reply with the single word: yes", Mode::New(uuid()?), None)?;
    let c = p.call("bare-again", &fixed, "Reply with the single word: no", Mode::New(uuid()?), None)?;
    let d = p.call("bare-third", &fixed, "Reply with the single word: maybe", Mode::New(uuid()?), None)?;
    // The first sessions in a folder can change the system text (the first trial read 3223 tokens in the second
    // session and 5007 in the third), so the bare prefix is what the last two new sessions both read.
    let rc = c.first().map_or(0, |u| u.cache_read);
    let bare = d.first().map_or(0, |u| u.cache_read);
    p.fact("init", a.init.clone())?;
    p.fact("bare_prefix", json!(bare))?;
    p.fact(
        "bare_calls",
        json!({"first_session": a.first().map(|u| u.json()), "second": b.first().map(|u| u.json()),
               "third": c.first().map(|u| u.json()), "fourth": d.first().map(|u| u.json()), "stable": rc == bare}),
    )?;
    if rc != bare {
        return Err(format!("the bare prefix is not stable: the third new session read {rc} tokens, the fourth {bare}"));
    }
    p.fact("warm_b", json!([ratio_b(&c, bare), ratio_b(&d, bare)]))?;
    let i = p.call("instructions", &fixed, prompts::INSTRUCTIONS, Mode::New(uuid()?), None)?;
    let text = i.result_text;
    let init_text = a.init.to_string();
    let first_line = |file: &str| {
        read(&fixed.join(file))
            .map(|t| t.lines().next().unwrap_or_default().to_owned())
            .unwrap_or_default()
    };
    let claude_md = first_line("CLAUDE.md");
    let agents_md = first_line("AGENTS.md");
    let markers = [
        "ELI12", "PONYTAIL", "ponytail", "i-have-adhd", "opendesigner", "eli12", "impeccable", "design-taste",
        "No artifacts, local only",
    ];
    let personal: Vec<&str> = markers
        .into_iter()
        .filter(|m| text.contains(m) || init_text.contains(m))
        .collect();
    p.fact(
        "instructions",
        json!({
            "answer": text,
            "repo_claude_md_quoted": !claude_md.is_empty() && text.contains(&claude_md),
            "repo_agents_md_quoted": !agents_md.is_empty() && text.contains(&agents_md),
            "claude_md_first_line": claude_md, "agents_md_first_line": agents_md,
            "personal_markers_found": personal,
            "init_keys": a.init.as_object().map(|m| m.keys().cloned().collect::<Vec<_>>()),
            "tools_offered": a.init.get("tools"), "mcp_servers": a.init.get("mcp_servers"),
            "skills": a.init.get("skills"), "plugins": a.init.get("plugins"), "agents": a.init.get("agents"),
            "slash_commands": a.init.get("slash_commands"), "events_at_start": a.events,
        }),
    )
}

/// Whether a fork reads its original's cache; warm samples of (a), (b) and (c).
fn fork(p: &mut Probe) -> Res<()> {
    let fixed = p.fixed.clone();
    let bare = p.num("bare_prefix").ok_or("run the basics part first")?;
    let record = read(&p.cfg.out("site/record.md"))?;
    let l = p.call("loader", &fixed, &prompts::loader(&record), Mode::New(uuid()?), None)?;
    let rec_tokens = l.first().map_or(0, |u| u.prompt()).saturating_sub(bare);
    let lt = session::transcript_path(&fixed, &l.session_id);
    let lines_before = read(&lt).map(|t| t.lines().count()).unwrap_or(0);
    let f1 = p.call("fork-1", &fixed, prompts::OK, Mode::Fork(l.session_id.clone(), uuid()?), None)?;
    let f2 = p.call("fork-2", &fixed, prompts::OK, Mode::Fork(l.session_id.clone(), uuid()?), None)?;
    let f3 = p.call("fork-3", &fixed, prompts::OK, Mode::Fork(l.session_id.clone(), uuid()?), None)?;
    let lines_after = read(&lt).map(|t| t.lines().count()).unwrap_or(0);
    // The (c) session holds the site record too, so its own part of the window is large, as a real worker's is.
    let sp = format!("Probe {}.\n\n{}", uuid()?, prompts::loader(&record));
    let s = p.call("session", &fixed, &sp, Mode::New(uuid()?), None)?;
    let r1 = p.call("resume-1", &fixed, prompts::OK, Mode::Resume(s.session_id.clone()), None)?;
    let r2 = p.call("resume-2", &fixed, prompts::OK, Mode::Resume(s.session_id.clone()), None)?;
    let n = p.call("new-after", &fixed, "Reply with the single word: maybe", Mode::New(uuid()?), None)?;
    let win = |o: &Out| o.last().map_or(0, |u| u.prompt());
    let forks: Vec<Value> = [&f1, &f2, &f3]
        .iter()
        .map(|f| json!({"session": f.session_id, "first_call": f.first().map(|u| u.json())}))
        .collect();
    let ids_differ = [&f1, &f2, &f3]
        .iter()
        .all(|f| f.session_id != l.session_id && !f.session_id.is_empty());
    p.fact("record_tokens", json!(rec_tokens))?;
    p.fact(
        "fork",
        json!({
            "loader": {"session": l.session_id, "first_call": l.first().map(|u| u.json())},
            "forks": forks,
            "fork_ids_differ_from_loader": ids_differ,
            "loader_transcript_lines_before_after": [lines_before, lines_after],
        }),
    )?;
    p.fact(
        "warm_a",
        json!([ratio_a(&f1, bare, rec_tokens), ratio_a(&f2, bare, rec_tokens), ratio_a(&f3, bare, rec_tokens)]),
    )?;
    p.fact("warm_c", json!([ratio_c(&r1, win(&s)), ratio_c(&r2, win(&r1))]))?;
    p.fact(
        "warm_c_beyond_bare",
        json!([beyond(&r1, bare, win(&s)), beyond(&r2, bare, win(&r1))]),
    )?;
    let mut wb: Vec<Value> = p.facts.get("warm_b").and_then(Value::as_array).cloned().unwrap_or_default();
    wb.push(json!(ratio_b(&n, bare)));
    p.fact("warm_b", json!(wb))
}

/// Whether the cache is per folder: the same message from a copy of the fixed folder at another path.
fn folder(p: &mut Probe) -> Res<()> {
    let fixed = p.fixed.clone();
    let twin = p.cfg.w("fixed-twin");
    if !twin.exists() {
        crate::check::clone_dir(&fixed, &twin)?;
    }
    let same = p.call("same-folder", &fixed, "Reply with the single word: yes", Mode::New(uuid()?), None)?;
    let other = p.call("other-folder", &twin, "Reply with the single word: yes", Mode::New(uuid()?), None)?;
    let again = p.call("other-folder-again", &twin, "Reply with the single word: no", Mode::New(uuid()?), None)?;
    p.fact(
        "folder",
        json!({
            "same_folder_first_call": same.first().map(|u| u.json()),
            "other_folder_first_call": other.first().map(|u| u.json()),
            "other_folder_second_session_first_call": again.first().map(|u| u.json()),
            "other_folder": twin,
        }),
    )
}

/// Whether an outside process can stop a session mid-work and wake it again.
fn stop(p: &mut Probe) -> Res<()> {
    let fixed = p.fixed.clone();
    let id = uuid()?;
    let s = p.call(
        "stop",
        &fixed,
        "Use the Read tool to read harness-kit/rust/DESIGN.md, then use the Glob tool to list harness-kit/rust/crates/*/Cargo.toml, then reply with the number of crates.",
        Mode::New(id.clone()),
        Some(1),
    )?;
    let still = crate::util::cmd("pgrep", &["-f", &id], None).unwrap_or_default();
    let tr = session::transcript_path(&fixed, &id);
    let w = p.call("wake", &fixed, prompts::OK, Mode::Resume(id), None)?;
    p.fact(
        "stop",
        json!({
            "stopped": s.stopped, "calls_before_stop": s.calls.len(), "tools_before_stop": s.tools,
            "processes_left_with_its_id": still.lines().count(), "transcript_kept": tr.exists(),
            "woken_answer": w.result_text, "wake_first_call": w.first().map(|u| u.json()),
        }),
    )
}

/// One sample of the lifetime part: a fork of a loader, or the next message of a session, after a wait.
struct Sample {
    kind: &'static str,
    wait_min: u64,
    session: String,
    /// When its prefix was last hit.
    hit: u64,
    /// The prefix the next call can read: the loader's record tokens (a), or the session's window (c).
    base: u64,
}

/// How long a fork's and a resumed session's cached prefix lives.
fn lifetime(p: &mut Probe) -> Res<()> {
    let fixed = p.fixed.clone();
    let bare = p.num("bare_prefix").ok_or("run the basics part first")?;
    let record = read(&p.cfg.out("site/record.md"))?;
    let mut rounds: Vec<Value> = Vec::new();
    for waits in [[4u64, 6, 6, 6], [55, 65, 65, 65]] {
        let mut samples: Vec<Sample> = Vec::new();
        for &w in &waits {
            let nonce = uuid()?;
            let lp = format!("Probe {nonce}.\n\n{}", prompts::loader(&record));
            let l = p.call(&format!("loader-w{w}"), &fixed, &lp, Mode::New(uuid()?), None)?;
            samples.push(Sample {
                kind: "a",
                wait_min: w,
                session: l.session_id.clone(),
                hit: l.last_hit().unwrap_or_else(now),
                base: l.first().map_or(0, |u| u.prompt()).saturating_sub(bare),
            });
            let sp = format!("Probe {}.\n\n{}", uuid()?, prompts::loader(&record));
            let s = p.call(&format!("session-w{w}"), &fixed, &sp, Mode::New(uuid()?), None)?;
            samples.push(Sample {
                kind: "c",
                wait_min: w,
                session: s.session_id.clone(),
                hit: s.last_hit().unwrap_or_else(now),
                base: s.last().map_or(0, |u| u.prompt()),
            });
        }
        samples.sort_by_key(|s| s.hit.saturating_add(s.wait_min.saturating_mul(60_000)));
        let mut results: Vec<Value> = Vec::new();
        for s in &samples {
            let due = s.hit.saturating_add(s.wait_min.saturating_mul(60_000));
            let t = now();
            if due > t {
                std::thread::sleep(Duration::from_millis(due.saturating_sub(t)));
            }
            let waited = now().saturating_sub(s.hit);
            // `ratio` is the arm's own ratio as the plan defines it; `own` is the share of the window beyond the bare
            // prefix that was read, which decides warm or lapsed for both arms.
            let (out, r, own) = if s.kind == "a" {
                let o = p.call(&format!("fork-w{}", s.wait_min), &fixed, prompts::OK, Mode::Fork(s.session.clone(), uuid()?), None)?;
                let r = ratio(o.first().map_or(0, |u| u.cache_read).saturating_sub(bare), s.base);
                (o, r, r)
            } else {
                let o = p.call(&format!("resume-w{}", s.wait_min), &fixed, prompts::OK, Mode::Resume(s.session.clone()), None)?;
                let r = ratio_c(&o, s.base);
                let own = beyond(&o, bare, s.base);
                (o, r, own)
            };
            results.push(json!({"arm": s.kind, "wait_min": s.wait_min, "waited_ms": waited, "ratio": r, "own": own,
                                "base": s.base, "first_call": out.first().map(|u| u.json())}));
        }
        let own_at = |w: Option<u64>| -> Vec<f64> {
            results
                .iter()
                .filter(|r| r.get("wait_min").and_then(Value::as_u64) == w)
                .filter_map(|r| r.get("own").and_then(Value::as_f64))
                .collect()
        };
        // Warm reads nearly all of the window's own part, lapsed reads none of it: the cut at one half only
        // separates the two, it is not the tolerance (that is proposed from the spread at the after-S4 stop).
        let warm_at_short = own_at(waits.first().copied()).iter().all(|r| *r >= 0.5);
        let cold_at_long = own_at(waits.last().copied()).iter().all(|r| *r < 0.5);
        rounds.push(json!({"waits_min": waits, "samples": results, "warm_at_shortest": warm_at_short, "lapsed_at_longest": cold_at_long}));
        p.fact("lifetime_rounds", json!(rounds))?;
        if !warm_at_short {
            p.fact("lifetime_min", Value::Null)?;
            return Err(format!("the cache had lapsed already at the shortest wait of {waits:?} minutes; see lifetime_rounds"));
        }
        if cold_at_long {
            // The lifetime lies between the shorter and the longer wait of this round: the documented value there.
            let life = if waits.first() == Some(&4) { 5 } else { 60 };
            p.fact("lifetime_min", json!(life))?;
            return Ok(());
        }
    }
    p.fact("lifetime_min", Value::Null)?;
    Err("forks and resumed sessions were still warm after 65 minutes; the lifetime is not what the design states".to_owned())
}

/// A cold start of every layer: no session at all for the lifetime + 2 minutes, then a new one.
fn silence(p: &mut Probe) -> Res<()> {
    let fixed = p.fixed.clone();
    let bare = p.num("bare_prefix").ok_or("run the basics part first")?;
    let life = p.num("lifetime_min").ok_or("run the lifetime part first")?;
    let due = p.last_hit.saturating_add(life.saturating_add(2).saturating_mul(60_000));
    let t = now();
    if due > t {
        std::thread::sleep(Duration::from_millis(due.saturating_sub(t)));
    }
    let waited = now().saturating_sub(p.last_hit);
    let s = p.call("after-silence", &fixed, prompts::OK, Mode::New(uuid()?), None)?;
    let s2 = p.call("after-silence-next", &fixed, "Reply with the single word: yes", Mode::New(uuid()?), None)?;
    p.fact(
        "silence",
        json!({"waited_ms": waited, "first_call": s.first().map(|u| u.json()), "ratio_b": ratio_b(&s, bare),
               "next_session_ratio_b": ratio_b(&s2, bare)}),
    )
}

/// `lo to hi (n samples)`.
fn span(v: &[f64]) -> String {
    let lo = v.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if v.is_empty() {
        "–".to_owned()
    } else {
        format!("{lo} to {hi} ({} samples)", v.len())
    }
}

/// The facts as a page: `harness-kit-v2/step1/PLATFORM-FACTS.md`.
fn facts_md(cfg: &Config) -> Res<String> {
    let fx = read_json(&cfg.out("probe/facts.json"))?;
    let calls = jsonl(&cfg.out("probe/calls.jsonl"));
    let spent = calls
        .iter()
        .filter_map(|v| v.pointer("/out/usage/sum").and_then(Value::as_u64))
        .fold(0u64, u64::saturating_add);
    let g = |k: &str| fx.get(k).cloned().unwrap_or(Value::Null);
    let pretty = |v: &Value| serde_json::to_string_pretty(v).unwrap_or_default();
    let nums = |k: &str| -> Vec<f64> {
        fx.get(k)
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_f64).collect())
            .unwrap_or_default()
    };
    let life = fx.get("lifetime_min").and_then(Value::as_u64);
    let (mut ea, mut ec, mut eco): (Vec<f64>, Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new(), Vec::new());
    for round in fx.get("lifetime_rounds").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
        for s in round.get("samples").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
            let w = s.get("wait_min").and_then(Value::as_u64).unwrap_or(0);
            let r = s.get("ratio").and_then(Value::as_f64).unwrap_or(0.0);
            if life.is_some_and(|l| w > l) {
                if s.get("arm").and_then(Value::as_str) == Some("c") {
                    ec.push(r);
                    eco.push(s.get("own").and_then(Value::as_f64).unwrap_or(0.0));
                } else {
                    ea.push(r);
                }
            }
        }
    }
    let eb: Vec<f64> = fx.pointer("/silence/ratio_b").and_then(Value::as_f64).into_iter().collect();
    let mut md = format!(
        "# Platform facts for test step 1 (S4)\n\nMeasured by `kit2 probe` with `{}`, model `{}`, in the fixed folder `{}`. Every call is in \
         `step1/probe/calls.jsonl` with its four token counts; every stream, with arrival times, in `step1/probe/streams/`. Tokens spent by \
         the probe: {spent} (sum of the four counts, the cap's rule), against the S4 cap of {}.\n\n",
        cfg.s("claude")?,
        cfg.s("model")?,
        cfg.w("fixed").display(),
        cfg.n("cap_s4").unwrap_or(0),
    );
    md.push_str(&format!(
        "## The cache ratios (OD10, OD11)\n\n| arm | ratio | warm samples | expired samples |\n|---|---|---|---|\n\
         | (a) fork of a loaded prefix | (first call's cache read − bare prefix) ÷ site-record tokens | {} | {} |\n\
         | (b) cold worker | first call's cache read ÷ bare prefix | {} | {} |\n\
         | (c) long-lived worker's next message | first call's cache read ÷ the window before it | {} | {} |\n\
         | (c), the window's own part | (first call's cache read − bare prefix) ÷ (the window before it − bare prefix) | {} | {} |\n\n\
         Bare prefix (system text and tools, read from the cache by a second new session): {} tokens. The loader's window beyond \
         the bare prefix (the site record, the loader's words, and any start-of-conversation text the CLI adds): {} tokens.\n\n\
         Lifetime of a fork's and a resumed session's cached prefix: {}.\n\n",
        span(&nums("warm_a")),
        span(&ea),
        span(&nums("warm_b")),
        span(&eb),
        span(&nums("warm_c")),
        span(&ec),
        span(&nums("warm_c_beyond_bare")),
        span(&eco),
        g("bare_prefix"),
        g("record_tokens"),
        life.map_or_else(
            || "not measured yet".to_owned(),
            |l| format!("{l} minutes (see the lifetime rounds below); step 1 uses {} minutes as \"expired\"", l.saturating_add(2))
        ),
    ));
    md.push_str("## Each line of the design's section 12 that step 1 rests on\n\n");
    for (title, key) in [
        ("A copy (fork) of a session reads the cache its original wrote", "fork"),
        ("The cache is per folder", "folder"),
        ("An outside process can start, copy, stop and wake a session", "stop"),
        ("How long a cached prefix lives", "lifetime_rounds"),
        ("A cold start after silence", "silence"),
        ("Which instructions reach a worker's window (OD7)", "instructions"),
        ("The bare prefix", "bare_calls"),
        ("The fixed folder", "fixed_folder_unchanged"),
        ("The start-up line", "init"),
    ] {
        md.push_str(&format!("### {title}\n\n```json\n{}\n```\n\n", pretty(&g(key))));
    }
    write(&cfg.out("PLATFORM-FACTS.md"), &md)?;
    Ok(md)
}
