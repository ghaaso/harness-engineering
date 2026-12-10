//! S7, the report of test step 1 (an exploratory pilot): `harness-kit-v2/step1/REPORT.md`, made only from the raw
//! rows, the call log, the probe's facts, the self-test and the review's verdicts, so every figure can be made again.

use crate::config::Config;
use crate::session;
use crate::util::{Res, iso, jsonl, mmm, read, read_json, secs, write};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// A number at a JSON pointer.
fn n(v: &Value, p: &str) -> Option<u64> {
    v.pointer(p).and_then(Value::as_u64)
}

/// A text at a JSON pointer.
fn s<'v>(v: &'v Value, p: &str) -> &'v str {
    v.pointer(p).and_then(Value::as_str).unwrap_or_default()
}

/// `median (min–max)` of milliseconds as seconds; a dash when empty.
fn spread(xs: &[u64]) -> String {
    if xs.is_empty() {
        return "–".to_owned();
    }
    let (m, lo, hi) = mmm(xs);
    format!("{m} s ({lo}–{hi})")
}

/// The median of whole numbers (the mean of the middle two for an even count); 0 when empty.
fn median(xs: &[u64]) -> u64 {
    let mut v = xs.to_vec();
    v.sort_unstable();
    let mid = v.len().checked_div(2).unwrap_or(0);
    if v.len().checked_rem(2) == Some(0) {
        let a = v.get(mid.saturating_sub(1)).copied().unwrap_or(0);
        let b = v.get(mid).copied().unwrap_or(0);
        a.saturating_add(b).checked_div(2).unwrap_or(0)
    } else {
        v.get(mid).copied().unwrap_or(0)
    }
}

/// The rows of every run.
fn rows(cfg: &Config) -> Vec<Value> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(cfg.out("runs"))
        .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    files.sort();
    files
        .iter()
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl") && p.file_name().is_some_and(|f| f != "steps.jsonl"))
        .flat_map(|p| jsonl(p))
        .collect()
}

/// Output tokens per message id, from the transcripts of the logged sessions (the final count of each message).
fn transcript_output(cfg: &Config, calls: &[Value]) -> BTreeMap<String, u64> {
    let fixed = cfg.w("fixed");
    let sessions: BTreeSet<&str> = calls.iter().filter_map(|c| c.pointer("/out/session_id").and_then(Value::as_str)).collect();
    let mut out = BTreeMap::new();
    for id in sessions {
        for v in kit_core::transcript::json_lines(&session::transcript_path(&fixed, id), |l| l.contains("\"usage\"")) {
            if let (Some(mid), Some(o)) =
                (v.pointer("/message/id").and_then(Value::as_str), v.pointer("/message/usage/output_tokens").and_then(Value::as_u64))
            {
                out.insert(mid.to_owned(), o);
            }
        }
    }
    out
}

/// The rows with their output tokens taken from the transcripts, in memory only (the rows on disk are kept as they are).
/// The stream gives a message's output count at its start, the transcript its final count (found in S6); input, cache
/// write and cache read are the same in both. Task T alone, and (c)'s P + T, from the logged calls of each attempt
/// (labels `<task>-<n>`; (c)'s expired P under `prep-p-<run>`).
fn with_transcript_output(mut rows: Vec<Value>, calls: &[Value], out_of: &BTreeMap<String, u64>) -> Vec<Value> {
    let output = |run: &str, task: &str| -> u64 {
        calls
            .iter()
            .filter(|c| {
                s(c, "/run") == run
                    && s(c, "/label")
                        .strip_prefix(task)
                        .and_then(|x| x.strip_prefix('-'))
                        .is_some_and(|x| !x.is_empty() && x.chars().all(|ch| ch.is_ascii_digit()))
            })
            .flat_map(|c| c.pointer("/out/calls").and_then(Value::as_array).cloned().unwrap_or_default())
            .map(|k| {
                k.get("id").and_then(Value::as_str).and_then(|id| out_of.get(id)).copied().or_else(|| n(&k, "/usage/output")).unwrap_or(0)
            })
            .fold(0, u64::saturating_add)
    };
    for r in &mut rows {
        let (run, task, p) = (s(r, "/run").to_owned(), s(r, "/task").to_owned(), s(r, "/c/p_task").to_owned());
        let t_out = output(&run, &task);
        if let Some(u) = r.pointer_mut("/t/usage").and_then(Value::as_object_mut) {
            let old = u.get("output").and_then(Value::as_u64).unwrap_or(0);
            if let Some(sum) = u.get("sum").and_then(Value::as_u64) {
                u.insert("sum".to_owned(), json!(sum.saturating_sub(old).saturating_add(t_out)));
            }
            u.insert("output".to_owned(), json!(t_out));
        }
        if !p.is_empty() {
            let p_out = output(&run, &p).saturating_add(output(&format!("prep-p-{run}"), &p));
            if let Some(u) = r.pointer_mut("/c/p_plus_t_usage").and_then(Value::as_object_mut) {
                u.insert("output".to_owned(), json!(t_out.saturating_add(p_out)));
            }
        }
    }
    rows
}

/// The observed cache state of a row, by the approved cut for its arm (OD11); `None` when no cut is set.
fn observed(cfg: &Config, r: &Value) -> Option<&'static str> {
    let cut = cfg.v.pointer(&format!("/observed_warm_min/{}", s(r, "/arm"))).and_then(Value::as_f64)?;
    let ratio = r.pointer("/cache/ratio").and_then(Value::as_f64)?;
    Some(if ratio >= cut { "warm" } else { "expired" })
}

/// One person's or model's verdict per run, after unblinding: run → reviewer → verdict row.
fn verdicts(cfg: &Config) -> Option<BTreeMap<String, BTreeMap<String, Value>>> {
    let key = read_json(&cfg.out("review/key.json")).ok()?;
    let mut out: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
    for v in jsonl(&cfg.out("review/verdicts.jsonl")) {
        let code = s(&v, "/code").to_owned();
        let Some(run) = key.pointer(&format!("/{code}/run")).and_then(Value::as_str) else {
            continue;
        };
        out.entry(run.to_owned()).or_default().insert(s(&v, "/reviewer").to_owned(), v.clone());
    }
    Some(out)
}

/// The reviewer in the person's slot and its name in the report: the person, or the reviewer the owner put in its place
/// (`second_reviewer`, `OD4-person`).
fn second(cfg: &Config) -> (&str, &'static str) {
    let who = cfg.v.get("second_reviewer").and_then(Value::as_str).unwrap_or("person");
    (who, if who == "person" { "person" } else { "second model" })
}

/// The verdict that counts (OD15, Rec: the person's is primary; `pw` is the reviewer in the person's slot).
fn verdict_of(v: Option<&BTreeMap<String, Value>>, pw: &str) -> Option<String> {
    let v = v?;
    v.get(pw).or_else(|| v.get("model")).map(|x| s(x, "/verdict").to_owned())
}

/// Lines changed (added + removed) in a unified diff.
fn diff_size(d: &str) -> usize {
    d.lines()
        .filter(|l| (l.starts_with('+') && !l.starts_with("+++")) || (l.starts_with('-') && !l.starts_with("---")))
        .count()
}

/// `kit2 report --config <step1/config.json>`.
#[expect(clippy::too_many_lines, reason = "the report is one page, written top to bottom")]
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    let sched = read_json(&cfg.out("schedule.json"))?;
    let facts = read_json(&cfg.out("probe/facts.json")).unwrap_or(Value::Null);
    let calls = jsonl(&cfg.out("calls.jsonl"));
    let out_of = transcript_output(&cfg, &calls);
    let rows = with_transcript_output(rows(&cfg), &calls, &out_of);
    let scheduled = sched.get("runs").and_then(Value::as_array).cloned().unwrap_or_default();
    let tasks: Vec<String> = sched
        .get("tasks_in_order")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    let cells = [("a", "warm"), ("a", "expired"), ("b", "warm"), ("b", "expired"), ("c", "warm"), ("c", "expired")];
    let arm_name = |a: &str| match a {
        "a" => "(a) fork of a loaded prefix",
        "b" => "(b) cold worker",
        _ => "(c) long-lived worker's next place",
    };
    let ver = verdicts(&cfg);
    let unblinded = ver.is_some();
    let invalid_c = |r: &Value| r.get("invalid_c").and_then(Value::as_bool) == Some(true);
    let passed = |r: &Value| r.pointer("/t/passed").and_then(Value::as_bool) == Some(true);
    let fcw = |r: &Value| n(r, "/t/first_correct_write_ms");
    let pp = |r: &Value| n(r, "/t/passed_place_ms");
    let in_cell = |r: &Value, a: &str, st: &str| s(r, "/arm") == a && s(r, "/state") == st;
    let mut md = String::new();

    // Header.
    md.push_str(&format!(
        "# Harness kit v2, test step 1: the switch, at one site — report\n\nMade {} by `kit2 report` from the raw rows. \
         **An exploratory pilot**: {} runs per arm and cache state, so these figures describe what happened here and are not \
         conclusive statistical evidence. **T = {} distinct tasks** (real places of one kit v1 commit, `{}`, crate `{}`) for \
         {} scheduled runs; each task ran several times, so runs of one task are not independent.\n\n",
        iso(crate::util::now()),
        n(&sched, "/runs_per_cell").unwrap_or(0),
        tasks.len(),
        cfg.commit.get(..8).unwrap_or_default(),
        cfg.krate,
        scheduled.len()
    ));
    md.push_str(
        "## Definitions\n\n\
         - **First correct write (L2, the primary measure)**: from the worker's start (process spawned for (a) and (b); task T's \
         message sent for (c)) to the moment it emitted the proposal that then passed the site's checks. It includes the model \
         work of every attempt up to it, and the application, checks and feedback of earlier failed attempts. \"Correct\" here \
         is the design's own sense: the sorter \"keeps the first attempt that passes\" its checks (§4.7), \"the checks that \
         count are programs\" (A7).\n\
         - **L4-confirmed first correct write (secondary)**: the same time, counted only when the blinded review found the \
         final change correct.\n\
         - **Passed place**: from the start to the end of the passing proposal's checks.\n\
         - **L1** the proposal applied; **L2** the checks passed; **L3** nothing outside the place changed (a program's diff \
         span, graded by the reviewers); **L4** the behaviour is right for every input and call path the callers reach \
         (blinded reviewers).\n\n\
         **What produced each figure (C1).** Times: the rig's clock on each streamed line and on each check. Tokens: once per \
         message id, input, cache write, cache read and output apart; the first three as the CLI streamed them, output from \
         the transcripts (the stream gives a message's output count at its start, before the answer is written). L1–L3: programs \
         (`kit2 step1`). L4: two reviewers, each blind to arm, cache state and timing (who they are: Limitations). **No independent check \
         of the design exists (C10)**: the rig, the tasks and this report were made by the same team that tests the design; \
         every model reviewer is of the same family as the workers.\n\n",
    );

    // Verification.
    let by_run: BTreeMap<String, &Value> = rows.iter().map(|r| (s(r, "/run").to_owned(), r)).collect();
    let missing: Vec<String> = scheduled
        .iter()
        .filter_map(|r| r.get("id").and_then(Value::as_str))
        .filter(|id| !by_run.contains_key(*id))
        .map(str::to_owned)
        .collect();
    let fixed = cfg.w("fixed");
    let sessions: BTreeSet<String> = calls
        .iter()
        .filter_map(|c| c.pointer("/out/session_id").and_then(Value::as_str))
        .filter(|x| !x.is_empty())
        .map(str::to_owned)
        .collect();
    let no_transcript: Vec<&String> = sessions.iter().filter(|id| !session::transcript_path(&fixed, id).exists()).collect();
    let logged: u64 = calls.iter().filter_map(|c| n(c, "/out/usage/sum")).fold(0, u64::saturating_add);
    // A fork's transcript starts with its original's lines, so transcripts are summed once per message id over all.
    let mut per_id: BTreeMap<String, u64> = BTreeMap::new();
    for id in &sessions {
        for v in kit_core::transcript::json_lines(&session::transcript_path(&fixed, id), |l| l.contains("\"usage\"")) {
            if let (Some(mid), Some(u)) = (v.pointer("/message/id").and_then(Value::as_str), v.pointer("/message/usage")) {
                per_id.insert(mid.to_owned(), session::Usage::of(u).sum());
            }
        }
    }
    let from_transcripts: u64 = per_id.values().copied().fold(0, u64::saturating_add);
    let logged_out: u64 = calls.iter().filter_map(|c| n(c, "/out/usage/output")).fold(0, u64::saturating_add);
    let tx_out: u64 = out_of.values().copied().fold(0, u64::saturating_add);
    let fixed_changed: Vec<&str> = rows.iter().filter(|r| r.pointer("/fixed/same").and_then(Value::as_bool) != Some(true)).map(|r| s(r, "/run")).collect();
    md.push_str(&format!(
        "## Checks of this report\n\n\
         - Rows: {} for {} scheduled runs{}.\n\
         - Sessions: {}; without a transcript: {}.\n\
         - Tokens (four counts summed): {logged} in the rig's log of every invocation, {from_transcripts} in the transcripts \
         (once per message id); without output, {} and {}. Output: {logged_out} streamed, {tx_out} in the transcripts (the \
         stream's count is taken at a message's start; the tables use the transcripts'). The step-1 cap was {}.\n\
         - The fixed folder was the same before and after every run: {}.\n\
         - The review key was applied only after every verdict of both reviewers was in: {}.\n\
         - S5 self-test: {}.\n\n",
        rows.len(),
        scheduled.len(),
        if missing.is_empty() { String::new() } else { format!(" (missing: {})", missing.join(", ")) },
        sessions.len(),
        if no_transcript.is_empty() { "none".to_owned() } else { no_transcript.iter().map(|x| x.as_str()).collect::<Vec<_>>().join(", ") },
        logged.saturating_sub(logged_out),
        from_transcripts.saturating_sub(tx_out),
        cfg.n("cap_step1").unwrap_or(0),
        if fixed_changed.is_empty() { "yes".to_owned() } else { format!("NO for {}", fixed_changed.join(", ")) },
        if unblinded { "yes (unblinded)" } else { "not unblinded yet; L4 is reported blind, as counts only" },
        read_json(&cfg.out("selftest.json")).ok().and_then(|v| v.get("ok").and_then(Value::as_bool)).map_or("not run", |ok| if ok { "passed" } else { "FAILED" }),
    ));

    // Results by cell, primary view (intended state).
    md.push_str(
        "## Results by arm and cache state (primary view: the intended state)\n\nTimes are median (minimum–maximum) over the runs \
         that passed. (c) counts task T alone; its invalid runs (task P did not pass) are left out of this table and listed \
         under worker C.\n\n| arm | cache | runs | passed | first correct write (L2) | passed place | attempts (median) | model work per run | checks per run | tokens per run: input / cache write / cache read / output (median) |\n|---|---|---|---|---|---|---|---|---|---|\n",
    );
    for (a, st) in cells {
        let rs: Vec<&Value> = rows.iter().filter(|r| in_cell(r, a, st) && !invalid_c(r)).collect();
        let ok: Vec<&&Value> = rs.iter().filter(|r| passed(r)).collect();
        let tok = |k: &str| median(&rs.iter().filter_map(|r| n(r, &format!("/t/usage/{k}"))).collect::<Vec<_>>());
        md.push_str(&format!(
            "| {} | {st} | {} | {} | {} | {} | {} | {} | {} | {} / {} / {} / {} |\n",
            arm_name(a),
            rs.len(),
            ok.len(),
            spread(&ok.iter().filter_map(|r| fcw(r)).collect::<Vec<_>>()),
            spread(&ok.iter().filter_map(|r| pp(r)).collect::<Vec<_>>()),
            median(&rs.iter().filter_map(|r| n(r, "/t/attempts_used")).collect::<Vec<_>>()),
            spread(&rs.iter().filter_map(|r| n(r, "/t/model_ms")).collect::<Vec<_>>()),
            spread(&rs.iter().filter_map(|r| n(r, "/t/check_ms")).collect::<Vec<_>>()),
            tok("input"),
            tok("cache_write"),
            tok("cache_read"),
            tok("output"),
        ));
    }

    // The design's tests.
    let fcw_of = |a: &str, st: &str| spread(&rows.iter().filter(|r| in_cell(r, a, st) && passed(r) && !invalid_c(r)).filter_map(&fcw).collect::<Vec<_>>());
    let pp_of = |a: &str, st: &str| spread(&rows.iter().filter(|r| in_cell(r, a, st) && passed(r) && !invalid_c(r)).filter_map(&pp).collect::<Vec<_>>());
    let lapsed_warm_a = rows.iter().filter(|r| in_cell(r, "a", "warm") && observed(&cfg, r) == Some("expired")).count();
    md.push_str(&format!(
        "\n## The design's tests, beside the results\n\n\
         - **D93** ((a) against (b), first correct write): warm (a) {} against warm (b) {}; lapsed (a) {} against lapsed (b) {}. \
         Prefixes that lapsed although meant warm: {lapsed_warm_a} of the warm (a) runs{}.\n\
         - **D92** ((a) against (c), time to a correct place): warm (a) {} against warm (c) {}; lapsed (a) {} against lapsed (c) {} \
         (task T alone; see worker C for P + T).\n\n\
         The verdict is left to the user and the owner. If step 1 fails, the design (§10) says the long-lived worker is built \
         instead. Step 2 is not started without the user's word.\n\n",
        fcw_of("a", "warm"),
        fcw_of("b", "warm"),
        fcw_of("a", "expired"),
        fcw_of("b", "expired"),
        if cfg.v.get("observed_warm_min").is_none() { " (no observed-state cut is set)" } else { "" },
        pp_of("a", "warm"),
        pp_of("c", "warm"),
        pp_of("a", "expired"),
        pp_of("c", "expired"),
    ));

    // Every run.
    md.push_str(
        "## Every run, in the order run\n\n| step | run | task | arm | intended | observed | ratio | end | attempts | first correct write | passed place | model / checks | tokens in / cw / cr / out | final diff |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    let mut ordered: Vec<&Value> = rows.iter().collect();
    ordered.sort_by_key(|r| n(r, "/step").unwrap_or(0));
    for r in &ordered {
        let obs = observed(&cfg, r).unwrap_or("–");
        let flag = if obs != "–" && obs != s(r, "/state") { " (cache setup failed)" } else { "" };
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {obs}{flag} | {} | {}{} | {} | {} | {} | {} / {} | {} / {} / {} / {} | [diff](diffs/{}/final.diff){} |\n",
            n(r, "/step").unwrap_or(0),
            s(r, "/run"),
            s(r, "/task"),
            s(r, "/arm"),
            s(r, "/state"),
            r.pointer("/cache/ratio").and_then(Value::as_f64).map_or_else(|| "–".to_owned(), |x| x.to_string()),
            s(r, "/t/end"),
            if invalid_c(r) { ", invalid C" } else { "" },
            n(r, "/t/attempts_used").unwrap_or(0),
            fcw(r).map_or_else(|| "–".to_owned(), |x| format!("{} s", secs(x))),
            pp(r).map_or_else(|| "–".to_owned(), |x| format!("{} s", secs(x))),
            secs(n(r, "/t/model_ms").unwrap_or(0)),
            secs(n(r, "/t/check_ms").unwrap_or(0)),
            n(r, "/t/usage/input").unwrap_or(0),
            n(r, "/t/usage/cache_write").unwrap_or(0),
            n(r, "/t/usage/cache_read").unwrap_or(0),
            n(r, "/t/usage/output").unwrap_or(0),
            s(r, "/run"),
            if r.pointer("/final_diff/accepted").and_then(Value::as_bool) == Some(true) { " accepted" } else { "" },
        ));
    }

    // By task.
    md.push_str("\n## By task: runs (passed) in each cell\n\n| task | lines changed in the reference |");
    for (a, st) in cells {
        md.push_str(&format!(" {a} {st} |"));
    }
    md.push_str("\n|---|---|");
    for _ in cells {
        md.push_str("---|");
    }
    md.push('\n');
    for t in &tasks {
        let size = diff_size(&read(&cfg.out(&format!("reference/{t}.diff"))).unwrap_or_default());
        md.push_str(&format!("| {t} | {size} |"));
        for (a, st) in cells {
            let rs: Vec<&Value> = rows.iter().filter(|r| in_cell(r, a, st) && s(r, "/task") == t).collect();
            md.push_str(&format!(" {} ({}) |", rs.len(), rs.iter().filter(|r| passed(r)).count()));
        }
        md.push('\n');
    }

    // Cache.
    md.push_str(&format!(
        "\n## Cache states\n\nEvery wait was timed from the last cache hit on the prefix in question, and the state is then read \
         from tokens. Lifetime measured by S4: {} min; \"expired\" means {} min without a hit. Ratios: (a) (first call's cache \
         read − bare prefix) ÷ the loader's record tokens; (b) first call's cache read ÷ bare prefix; (c) first call's cache \
         read ÷ the window before T. (b) caches only the system and tools layer; (c)'s window also holds task P, so it is \
         larger than (a)'s. The cut between observed warm and expired per arm: {}.\n\n| arm | intended | runs | ratio median (min–max) | observed warm | observed expired | time since the prefix's last hit, median |\n|---|---|---|---|---|---|---|\n",
        n(&sched, "/lifetime_min").unwrap_or(0),
        n(&sched, "/expired_after_min").unwrap_or(0),
        cfg.v.get("observed_warm_min").map_or_else(|| "not set".to_owned(), Value::to_string),
    ));
    for (a, st) in cells {
        let rs: Vec<&Value> = rows.iter().filter(|r| in_cell(r, a, st)).collect();
        let mut ratios: Vec<f64> = rs.iter().filter_map(|r| r.pointer("/cache/ratio").and_then(Value::as_f64)).collect();
        ratios.sort_by(f64::total_cmp);
        let lo = ratios.first().copied().unwrap_or(0.0);
        let hi = ratios.last().copied().unwrap_or(0.0);
        let mid = ratios.get(ratios.len().checked_div(2).unwrap_or(0)).copied().unwrap_or(0.0);
        md.push_str(&format!(
            "| {a} | {st} | {} | {mid} ({lo}–{hi}) | {} | {} | {} |\n",
            rs.len(),
            rs.iter().filter(|r| observed(&cfg, r) == Some("warm")).count(),
            rs.iter().filter(|r| observed(&cfg, r) == Some("expired")).count(),
            secs(median(&rs.iter().filter_map(|r| n(r, "/cache/since_prefix_last_hit_ms")).collect::<Vec<_>>())),
        ));
    }
    if cfg.v.get("observed_warm_min").is_some() {
        md.push_str("\nSecondary view, grouped by the observed state (first correct write, passed runs):\n\n| arm | observed | runs | first correct write |\n|---|---|---|---|\n");
        for (a, st) in cells {
            let rs: Vec<&Value> = rows.iter().filter(|r| s(r, "/arm") == a && observed(&cfg, r) == Some(st) && !invalid_c(r)).collect();
            md.push_str(&format!(
                "| {a} | {st} | {} | {} |\n",
                rs.len(),
                spread(&rs.iter().filter(|r| passed(r)).filter_map(|r| fcw(r)).collect::<Vec<_>>())
            ));
        }
    }

    // Worker C.
    md.push_str("\n## Worker C: task T alone, and P + T\n\nP is the task before T in the seeded order. Its time and tokens, failed attempts included, are in the combined cost; the gap between P and T is shown apart.\n\n| run | P | P passed (attempts) | P time | gap P→T | T alone | P + T time | T tokens in / cw / cr / out | P + T tokens in / cw / cr / out | valid |\n|---|---|---|---|---|---|---|---|---|---|\n");
    for r in ordered.iter().filter(|r| s(r, "/arm") == "c") {
        md.push_str(&format!(
            "| {} | {} | {} ({}) | {} s | {} s | {} s | {} s | {} / {} / {} / {} | {} / {} / {} / {} | {} |\n",
            s(r, "/run"),
            s(r, "/c/p_task"),
            r.pointer("/c/p_passed").and_then(Value::as_bool).unwrap_or(false),
            n(r, "/c/p_attempts").unwrap_or(0),
            secs(n(r, "/c/p_ms").unwrap_or(0)),
            secs(n(r, "/c/gap_p_to_t_ms").unwrap_or(0)),
            secs(n(r, "/t/run_ms").unwrap_or(0)),
            secs(n(r, "/c/p_plus_t_ms").unwrap_or(0)),
            n(r, "/t/usage/input").unwrap_or(0),
            n(r, "/t/usage/cache_write").unwrap_or(0),
            n(r, "/t/usage/cache_read").unwrap_or(0),
            n(r, "/t/usage/output").unwrap_or(0),
            n(r, "/c/p_plus_t_usage/input").unwrap_or(0),
            n(r, "/c/p_plus_t_usage/cache_write").unwrap_or(0),
            n(r, "/c/p_plus_t_usage/cache_read").unwrap_or(0),
            n(r, "/c/p_plus_t_usage/output").unwrap_or(0),
            if invalid_c(r) { "**invalid C** (P did not pass; T is diagnostic only)" } else { "yes" },
        ));
    }

    // Correctness, apart from timing.
    let attempts: Vec<&Value> = rows.iter().flat_map(|r| r.pointer("/t/attempts").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default()).collect();
    let l1_fail = attempts.iter().filter(|a| a.get("l1_applied").and_then(Value::as_bool) == Some(false)).count();
    let l2_fail = attempts.iter().filter(|a| a.get("l1_applied").and_then(Value::as_bool) == Some(true) && a.get("l2_passed").and_then(Value::as_bool) == Some(false)).count();
    let l3: Vec<String> = rows
        .iter()
        .filter_map(|r| {
            let last = r.pointer("/t/attempts").and_then(Value::as_array).and_then(|a| a.last())?;
            let o = last.get("l3_outside_the_place").and_then(Value::as_array).filter(|o| !o.is_empty())?;
            Some(format!("{}: {}", s(r, "/run"), o.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("; ")))
        })
        .collect();
    md.push_str(&format!(
        "\n## Correctness (kept apart from timing)\n\nAttempts: {}; L1 failed (did not apply): {l1_fail}; applied but L2 failed \
         (checks): {l2_fail}. Final changes with L3 flags (something outside the place changed): {}.\n\n",
        attempts.len(),
        if l3.is_empty() { "none".to_owned() } else { l3.join(" | ") }
    ));
    let all_v = jsonl(&cfg.out("review/verdicts.jsonl"));
    let (pw, pname) = second(&cfg);
    if let Some(v) = &ver {
        md.push_str(&format!("L4, after unblinding (the {pname}'s verdict counts; \"cannot tell\" is not counted as correct and is its own group):\n\n| run | arm | cache | {pname} | model | agree | defects ({pname} / model) |\n|---|---|---|---|---|---|---|\n"));
        let mut disagreements = Vec::new();
        for r in &ordered {
            let run = s(r, "/run");
            let e = v.get(run);
            let get = |who: &str| e.and_then(|m| m.get(who)).map(|x| s(x, "/verdict").to_owned()).unwrap_or_else(|| "–".to_owned());
            let defects = |who: &str| {
                e.and_then(|m| m.get(who))
                    .and_then(|x| x.get("findings").and_then(Value::as_array).map(|f| f.iter().filter(|g| s(g, "/severity") == "defect").count()))
                    .unwrap_or(0)
            };
            let (pv, mv) = (get(pw), get("model"));
            if pv != mv && pv != "–" && mv != "–" {
                let reason = |who: &str| e.and_then(|m| m.get(who)).map(|x| s(x, "/reason").to_owned()).unwrap_or_default();
                disagreements.push(format!("- {run}: {pname} {pv} ({}) / model {mv} ({})", reason(pw), reason("model")));
            }
            md.push_str(&format!(
                "| {run} | {} | {} | {pv} | {mv} | {} | {} / {} |\n",
                s(r, "/arm"),
                s(r, "/state"),
                if pv == mv { "yes" } else { "no" },
                defects(pw),
                defects("model")
            ));
        }
        md.push_str(&format!("\nDisagreements:\n\n{}\n\n", if disagreements.is_empty() { "none".to_owned() } else { disagreements.join("\n") }));
        md.push_str("L4-confirmed first correct write (passed runs the review found correct):\n\n| arm | cache | runs counted | first correct write |\n|---|---|---|---|\n");
        for (a, st) in cells {
            let rs: Vec<u64> = rows
                .iter()
                .filter(|r| in_cell(r, a, st) && passed(r) && !invalid_c(r) && verdict_of(v.get(s(r, "/run")), pw).as_deref() == Some("correct"))
                .filter_map(&fcw)
                .collect();
            md.push_str(&format!("| {a} | {st} | {} | {} |\n", rs.len(), spread(&rs)));
        }
    } else {
        let count = |who: &str, verdict: &str| all_v.iter().filter(|x| s(x, "/reviewer") == who && s(x, "/verdict") == verdict).count();
        md.push_str(&format!(
            "L4 is not unblinded yet (the {pname}'s review is not in), so verdicts cannot be joined to arms. Blind counts: model \
             {} correct, {} incorrect, {} cannot tell; {pname} {} correct, {} incorrect, {} cannot tell.\n\n",
            count("model", "correct"),
            count("model", "incorrect"),
            count("model", "cannot tell"),
            count(pw, "correct"),
            count(pw, "incorrect"),
            count(pw, "cannot tell"),
        ));
    }
    let sev = |who: &str, level: &str| {
        all_v
            .iter()
            .filter(|x| s(x, "/reviewer") == who)
            .flat_map(|x| x.get("findings").and_then(Value::as_array).cloned().unwrap_or_default())
            .filter(|f| s(f, "/severity") == level)
            .count()
    };
    md.push_str(&format!(
        "\nFindings by severity (OD15): {pname} {} defects, {} quality issues, {} observations; model {} defects, {} quality issues, {} observations.\n\n",
        sev(pw, "defect"),
        sev(pw, "quality issue"),
        sev(pw, "observation"),
        sev("model", "defect"),
        sev("model", "quality issue"),
        sev("model", "observation"),
    ));

    // Interruptions.
    md.push_str("## Interrupted, stopped and failed runs\n\n");
    let mut any = false;
    for r in &ordered {
        let end = s(r, "/t/end");
        let events: usize = r.pointer("/t/attempts").and_then(Value::as_array).map_or(0, |a| a.iter().map(|x| x.get("events").and_then(Value::as_array).map_or(0, Vec::len)).sum());
        if end != "passed" || events > 0 || r.get("setup_failed").is_some() {
            any = true;
            md.push_str(&format!("- {}: ended \"{end}\"; {events} unusual stream lines (retries, errors, notices)\n", s(r, "/run")));
        }
    }
    if !any {
        md.push_str("None.\n");
    }

    // Limitations.
    md.push_str(&format!(
        "\n## Limitations that affect the comparison\n\n\
         - {} runs per cell over T = {} tasks: an exploratory pilot; tasks repeat across runs.\n\
         - One site, one commit, one crate (`{}`), chosen by the commit finder's rule (OD1); kit v1's history had no commit \
         where a signature changed with two existing callers, so the joins are new or changed shared definitions.\n\
         - The arms share the system and tools layer of the cache. Interleaving means one run can warm it for another; \
         (b)'s expired runs come after a silence of every session, and (a)'s and (c)'s expired runs come after (b)'s, with \
         that layer warm again; their ratios measure only their own prefix.\n\
         - Each (a) run had its own loader, so a fork's cache state could be set; the loader's cost is in the row's \
         preparation, not in the timed run.\n\
         - The bare prefix was measured as {} tokens (S4); a run that crossed midnight carries a new date in its system text.\n\
         - The worker sees the fixed folder, where every place of the site is set back; its proposal is checked in a copy \
         where only its own place is set back.\n\
         - The repository's AGENTS.md is in the folder but the CLI does not load it at start (only CLAUDE.md); the same for \
         every arm.\n\
         - The CLI puts the logged-in account's email address (one line, from the login, not from a settings file) into \
         every worker's first message; no CLI switch removes it; the same for every arm.\n\
         - The repository's own hooks (`.claude/settings.json`, kept under OD7) name Windows paths; on this Mac each fails \
         to start (exit 1), sends nothing to the model, and costs one `node` start per hook per tool call, in every arm.\n\
         - {}\n\
         - Power: {} of {} runs started or ended on battery (`machine.mains_before` / `mains_after` in each row); runs did \
         not wait for mains: {}.\n",
        n(&sched, "/runs_per_cell").unwrap_or(0),
        tasks.len(),
        cfg.krate,
        facts.get("bare_prefix").cloned().unwrap_or_else(|| json!("–")),
        if second(&cfg).0 == "person" {
            "The model reviewer is of the same model family as the workers (OD4).".to_owned()
        } else {
            format!(
                "No person reviewed. On the owner's word (4 Dec, `OD4-person`) a second model, {}, took the person's place, and its \
                 verdict counts where the person's would (OD15). Both model reviewers ({} and {}) are of the same model family as \
                 the workers (OD4), so they may share blind spots.",
                cfg.s("second_review_model")?,
                cfg.s("review_model")?,
                cfg.s("second_review_model")?
            )
        },
        rows.iter()
            .filter(|r| {
                r.pointer("/machine/mains_before") == Some(&json!(false)) || r.pointer("/machine/mains_after") == Some(&json!(false))
            })
            .count(),
        rows.len(),
        if cfg.v.get("require_mains") == Some(&json!(false)) {
            "yes, by the user's decision of 3 Dec, which overrides OD14's mains rule"
        } else {
            "no (OD14)"
        },
    ));
    md.push_str(&format!(
        "\n## Settings and where they came from\n\nModel {} (workers and loader), review model {}{}, CLI {}, attempts {}, watchdog {} \
         min, seed {}. Every value's source is in `step1/config.json` (`decisions`).\n",
        cfg.s("model")?,
        cfg.s("review_model")?,
        if second(&cfg).0 == "person" { String::new() } else { format!(", second review model {}", cfg.s("second_review_model")?) },
        s(&sched, "/cli"),
        cfg.n("attempts").unwrap_or(0),
        cfg.n("watchdog_min").unwrap_or(0),
        n(&sched, "/seed").unwrap_or(0),
    ));
    write(&cfg.out("REPORT.md"), &md)?;
    Ok(format!("Wrote step1/REPORT.md ({} rows).", rows.len()))
}
