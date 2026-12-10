//! 2-S9, the report of test step 2 (design section 10: "faults per place found by the checks and by a lens; tokens per
//! landed place, by kind"; it ends the design if "coherence faults that the lenses and checks do not catch").
//!
//! `kit2 report2 --config <step2/config.json> [--calibration]` writes `step2/REPORT.md` from the rows, the logged
//! sessions, their transcripts and the review (or `step2/calibration/REPORT.md` for the calibration runs, without a
//! review). Output tokens are taken from the transcripts, once per message id (step 1 found the stream's count is
//! taken at a message's start); input and cache counts are the same in both.

use crate::config::Config;
use crate::session::{self, Usage};
use crate::util::{Res, jsonl, read_json, secs, write};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(crate) fn s<'a>(v: &'a Value, p: &str) -> &'a str {
    v.pointer(p).and_then(Value::as_str).unwrap_or_default()
}

pub(crate) fn n(v: &Value, p: &str) -> u64 {
    v.pointer(p).and_then(Value::as_u64).unwrap_or(0)
}

pub(crate) fn arr<'a>(v: &'a Value, p: &str) -> &'a [Value] {
    v.pointer(p).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default()
}

/// A run's tokens: per session kind, from the transcripts once per message id (output from the transcript's final
/// count); the logged sum beside it.
/// Tokens by session kind.
pub(crate) type Tokens = BTreeMap<String, Usage>;

pub(crate) fn run_tokens(dir: &Path, row: &Value) -> (Tokens, u64, u64) {
    let calls = jsonl(&dir.join(s(row, "/run")).join("calls.jsonl"));
    let run_dir = PathBuf::from(s(row, "/run_dir"));
    let sessions: BTreeSet<&str> = calls.iter().map(|c| s(c, "/out/session_id")).filter(|x| !x.is_empty()).collect();
    let mut output: BTreeMap<String, u64> = BTreeMap::new();
    for id in sessions {
        for v in kit_core::transcript::json_lines(&session::transcript_path(&run_dir, id), |l| l.contains("\"usage\"")) {
            if let (Some(mid), Some(o)) =
                (v.pointer("/message/id").and_then(Value::as_str), v.pointer("/message/usage/output_tokens").and_then(Value::as_u64))
            {
                output.insert(mid.to_owned(), o);
            }
        }
    }
    let mut by: Tokens = BTreeMap::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut logged = 0u64;
    for c in &calls {
        logged = logged.saturating_add(n(c, "/out/usage/sum"));
        let who = s(c, "/who").to_owned();
        for k in arr(c, "/out/calls") {
            let id = s(k, "/id").to_owned();
            if !seen.insert(id.clone()) {
                continue;
            }
            let g = |f: &str| n(k, &format!("/usage/{f}"));
            let u = Usage { input: g("input"), cache_write: g("cache_write"), cache_read: g("cache_read"), output: output.get(&id).copied().unwrap_or_else(|| g("output")) };
            let e = by.entry(who.clone()).or_default();
            *e = e.plus(&u);
        }
    }
    let tx = by.values().fold(Usage::default(), |a, u| a.plus(u)).sum();
    (by, logged, tx)
}

/// Integer division as text with two decimals.
pub(crate) fn per2(x: u64, d: u64) -> String {
    if d == 0 {
        return "–".to_owned();
    }
    let h = x.saturating_mul(100).checked_div(d).unwrap_or(0);
    format!("{}.{:02}", h.checked_div(100).unwrap_or(0), h.checked_rem(100).unwrap_or(0))
}

/// `text` and a line end.
pub(crate) fn ln(md: &mut String, text: &str) {
    md.push_str(text);
    md.push('\n');
}

/// Integer division as text with one decimal.
fn per(x: u64, d: u64) -> String {
    if d == 0 {
        return "–".to_owned();
    }
    let tenths = x.saturating_mul(10).checked_div(d).unwrap_or(0);
    format!("{}.{}", tenths.checked_div(10).unwrap_or(0), tenths.checked_rem(10).unwrap_or(0))
}

/// Review verdicts by run: reviewer → place → (verdict, defects, coherence defects).
type Review = BTreeMap<String, BTreeMap<String, BTreeMap<String, (String, usize, usize)>>>;

fn review(cfg: &Config) -> Review {
    let key = read_json(&cfg.out("review/key.json")).unwrap_or_default();
    let mut r: Review = BTreeMap::new();
    for v in crate::review2::latest(&jsonl(&cfg.out("review/verdicts.jsonl"))) {
        let Some(run) = key.pointer(&format!("/{}/run", s(&v, "/code"))).and_then(Value::as_str) else { continue };
        let who = s(&v, "/reviewer").to_owned();
        for p in arr(&v, "/places") {
            let defects: Vec<&Value> = arr(p, "/findings").iter().filter(|f| s(f, "/severity") == "defect").collect();
            let coh = defects.iter().filter(|f| s(f, "/kind") == "coherence").count();
            r.entry(run.to_owned())
                .or_default()
                .entry(who.clone())
                .or_default()
                .insert(s(p, "/place").to_owned(), (s(p, "/verdict").to_owned(), defects.len(), coh));
        }
    }
    r
}

/// `kit2 report2 --config <...> [--calibration]`.
#[allow(clippy::too_many_lines)]
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    let cal = args.iter().any(|a| a == "--calibration");
    let dir = if cal { cfg.out("calibration") } else { cfg.out("runs") };
    let rows = jsonl(&dir.join("rows.jsonl"));
    if rows.is_empty() {
        return Err(format!("no rows in {}", dir.display()));
    }
    let rev = if cal { Review::new() } else { review(&cfg) };
    let unblinded = cfg.out("review/key.json").exists();
    let mut md = String::new();
    let title = if cal { "calibration (not a result)" } else { "report" };
    ln(&mut md, &format!("# Harness kit v2, test step 2: {title}\n\n\
         An exploratory pilot: {} runs ({} per arm per job by 2-OD3), two jobs from fomi-backend's history. It is not \
         conclusive statistical evidence. Every value's source is in `step2/config.json` → `decisions`; the plan is the \
         plan file named there. Nothing here was checked by anyone outside the rig and the two model reviewers (C10: they \
         are the same model family as the workers; the second reviewer is the lens's model).\n",
        rows.len(),
        cfg.n("runs_per_arm").unwrap_or(0)
    ));
    ln(&mut md, "## What is measured\n\n\
         - **Arms.** S: small workers, one fork of a loader per place, each handed every entry landed so far. L: one worker, \
         the loader session itself sent each place in turn. Same order of places in both arms of a repetition.\n\
         - **Faults per place, by who found them** (2-OD15): failed sorter attempts by check (syntax; format; build and \
         types; tests; seam; and the program's refusals); whole-check failures after the last place traced to a place; \
         the lens's findings; and the blinded review's defects.\n\
         - **Not caught** (2-OD12): a defect the review finds at a place that landed, in a run whose whole check passed, \
         where the lens reported nothing at that place. A **coherence** fault is one the reviewer marked `coherence` (a \
         disagreement between places, or with the site's conventions).\n\
         - **Tokens per landed place, by kind** (input, cache write, cache read, output) and by session kind (loader, \
         worker, specialist, lens), from the transcripts once per message id.\n\
         - Times are recorded, not judged (step 2 measures faults and tokens).\n");

    // Runs.
    ln(&mut md, "## Runs\n\n| run | job | arm | landed | by specialist | left | whole check | lens findings (d/q/o) | review defects (model / model2) | tokens (transcripts) | time |\n|---|---|---|---|---|---|---|---|---|---|---|");
    let mut totals: BTreeMap<(String, String), (u64, u64, Tokens)> = BTreeMap::new();
    let mut logged_all = 0u64;
    let mut tx_all = 0u64;
    for r in &rows {
        let run = s(r, "/run");
        let (by, logged, tx) = run_tokens(&dir, r);
        logged_all = logged_all.saturating_add(logged);
        tx_all = tx_all.saturating_add(tx);
        let lens = arr(r, "/lens/findings");
        let sev = |x: &str| lens.iter().filter(|f| s(f, "/severity") == x).count();
        let rd = |who: &str| {
            rev.get(run).and_then(|m| m.get(who)).map_or_else(|| "–".to_owned(), |m| m.values().map(|(_, d, _)| *d).sum::<usize>().to_string())
        };
        let spec = arr(r, "/places").iter().filter(|p| s(p, "/landed_by") == "specialist").count();
        ln(&mut md, &format!("| {run} | {} | {} | {} of {} | {spec} | {} | {} | {}/{}/{} | {} / {} | {tx} | {} s |",
            s(r, "/job"),
            s(r, "/arm"),
            n(r, "/landed"),
            n(r, "/places_total"),
            n(r, "/left"),
            if r.pointer("/whole_check/passed").and_then(Value::as_bool) == Some(true) { "passed" } else { "failed" },
            sev("defect"),
            sev("quality issue"),
            sev("observation"),
            rd("model"),
            rd("model2"),
            secs(n(r, "/t1").saturating_sub(n(r, "/t0")))
        ));
        let e = totals.entry((s(r, "/job").to_owned(), s(r, "/arm").to_owned())).or_default();
        e.0 = e.0.saturating_add(n(r, "/landed"));
        e.1 = e.1.saturating_add(1);
        for (who, u) in by {
            let x = e.2.entry(who).or_default();
            *x = x.plus(&u);
        }
    }

    // Faults by who found them, per job and arm.
    ln(&mut md, "\n## Faults per place, by who found them\n\nPer job and arm, summed over its runs; per place = divided by the places worked.\n\n| job | arm | places worked | failed sorter attempts | by check | whole check: traced to a place | not traced | lens defects / quality / observations | review defects: model | model2 | not caught (model / model2) | coherence, not caught (model / model2) |\n|---|---|---|---|---|---|---|---|---|---|---|---|");
    let mut keys: Vec<(String, String)> = totals.keys().cloned().collect();
    keys.sort();
    let mut uncaught_list: Vec<String> = Vec::new();
    let mut coh_by: BTreeMap<(String, &str), usize> = BTreeMap::new();
    let mut coh_strict: BTreeMap<(String, &str), usize> = BTreeMap::new();
    for (job, arm) in &keys {
        let rs: Vec<&Value> = rows.iter().filter(|r| s(r, "/job") == job && s(r, "/arm") == arm).collect();
        let worked: usize = rs.iter().map(|r| arr(r, "/places").len()).sum();
        let mut by_check: BTreeMap<String, usize> = BTreeMap::new();
        for r in &rs {
            for p in arr(r, "/places") {
                for f in arr(p, "/failed_attempts_by_check") {
                    let c = by_check.entry(f.as_str().unwrap_or_default().to_owned()).or_insert(0);
                    *c = c.saturating_add(1);
                }
            }
        }
        let failed: usize = by_check.values().sum();
        let traced: usize = rs.iter().map(|r| arr(r, "/whole_check/traced").len()).sum();
        let untraced: usize = rs.iter().map(|r| arr(r, "/whole_check/untraced").len()).sum();
        let lens_sev = |x: &str| rs.iter().map(|r| arr(r, "/lens/findings").iter().filter(|f| s(f, "/severity") == x).count()).sum::<usize>();
        let mut cells = Vec::new();
        let mut unc = Vec::new();
        let mut unc_coh = Vec::new();
        for who in ["model", "model2"] {
            let mut d = 0usize;
            let mut u = 0usize;
            let mut uc = 0usize;
            for r in &rs {
                let run = s(r, "/run");
                let whole = r.pointer("/whole_check/passed").and_then(Value::as_bool) == Some(true);
                let lens_at: BTreeSet<&str> = arr(r, "/lens/findings").iter().map(|f| s(f, "/place")).collect();
                let lens_def_at: BTreeSet<&str> = arr(r, "/lens/findings").iter().filter(|f| s(f, "/severity") == "defect").map(|f| s(f, "/place")).collect();
                for (place, (_, defects, coh)) in rev.get(run).and_then(|m| m.get(who)).cloned().unwrap_or_default() {
                    d = d.saturating_add(defects);
                    if whole && !lens_def_at.contains(place.as_str()) {
                        let c = coh_strict.entry((arm.clone(), who)).or_insert(0);
                        *c = c.saturating_add(coh);
                    }
                    if whole && defects > 0 && !lens_at.contains(place.as_str()) {
                        u = u.saturating_add(defects);
                        uc = uc.saturating_add(coh);
                        uncaught_list.push(format!("- {run} ({job}, arm {arm}), `{place}`, {who}: {defects} defect(s), {coh} coherence"));
                    }
                }
            }
            let shown = |x: usize| if rev.is_empty() { "–".to_owned() } else { x.to_string() };
            let c = coh_by.entry((arm.clone(), who)).or_insert(0);
            *c = c.saturating_add(uc);
            cells.push(shown(d));
            unc.push(shown(u));
            unc_coh.push(shown(uc));
        }
        let checks: Vec<String> = by_check.iter().map(|(k, v)| format!("{k}: {v}")).collect();
        ln(&mut md, &format!("| {job} | {arm} | {worked} | {failed} ({}/place) | {} | {traced} | {untraced} | {}/{}/{} | {} | {} | {} | {} |",
            per2(u64::try_from(failed).unwrap_or(0), u64::try_from(worked).unwrap_or(0)),
            if checks.is_empty() { "–".to_owned() } else { checks.join("; ") },
            lens_sev("defect"),
            lens_sev("quality issue"),
            lens_sev("observation"),
            cells.first().cloned().unwrap_or_default(),
            cells.get(1).cloned().unwrap_or_default(),
            unc.join(" / "),
            unc_coh.join(" / ")
        ));
    }
    if !cal && unblinded {
        let g = |arm: &str, who: &str| coh_by.get(&(arm.to_owned(), who)).copied().unwrap_or(0);
        let (s2, l2, s1, l1) = (g("S", "model2"), g("L", "model2"), g("S", "model"), g("L", "model"));
        let h = |arm: &str, who: &str| coh_strict.get(&(arm.to_owned(), who)).copied().unwrap_or(0);
        ln(&mut md, &format!(
            "\n## The stop rule, as decided before the runs (`2-verdict-rule`)\n\n\
             Coherence defects not caught by the checks or the lens, all runs of each arm:\n\n\
             | reviewer | arm S (small workers) | arm L (one worker) |\n|---|---|---|\n\
             | model2 (in the person's place; primary) | {s2} | {l2} |\n| model | {s1} | {l1} |\n\n\
             By the rule: step 2 **{}** (S {} L, by the primary reviewer). The first model's counts {}.\n",
            if s2 > l2 { "ends the design" } else { "holds" },
            if s2 > l2 { "above" } else if s2 == l2 { "equal to" } else { "below" },
            if (s1 > l1) == (s2 > l2) { "point the same way" } else { "point the other way, so the reviewers disagree on the outcome" }
        ));
        ln(&mut md, &format!(
            "A stricter view, shown beside the rule and not part of it: only a lens finding of severity `defect` at the place \
             counts as caught.\n\n| reviewer | arm S | arm L |\n|---|---|---|\n| model2 | {} | {} |\n| model | {} | {} |\n",
            h("S", "model2"), h("L", "model2"), h("S", "model"), h("L", "model")
        ));
    }
    if !cal && unblinded {
        let key = read_json(&cfg.out("review/key.json")).unwrap_or_default();
        let by_run: BTreeMap<&str, &Value> = rows.iter().map(|r| (s(r, "/run"), r)).collect();
        ln(&mut md, "\n## Each review defect beside the lens's notes at the same place\n\nThe first 160 characters of each note. Whether a lens note names the same fault is a reading, not a count; it is left to the reader.\n");
        for v in crate::review2::latest(&jsonl(&cfg.out("review/verdicts.jsonl"))) {
            let run = key.pointer(&format!("/{}/run", s(&v, "/code"))).and_then(Value::as_str).unwrap_or_default();
            let Some(r) = by_run.get(run) else { continue };
            for p in arr(&v, "/places") {
                let place = s(p, "/place");
                for d in arr(p, "/findings").iter().filter(|f| s(f, "/severity") == "defect") {
                    let cut = |t: &str| t.chars().take(160).collect::<String>().replace('\n', " ");
                    let note = if s(d, "/note").is_empty() { s(d, "/text") } else { s(d, "/note") };
                    ln(&mut md, &format!("- {run} (arm {}), `{place}`, {} ({}): {}", s(r, "/arm"), s(&v, "/reviewer"), s(d, "/kind"), cut(note)));
                    for f in arr(r, "/lens/findings").iter().filter(|f| s(f, "/place") == place) {
                        ln(&mut md, &format!("  - lens, {}: {}", s(f, "/severity"), cut(s(f, "/note"))));
                    }
                }
            }
        }
    }
    if !cal {
        ln(&mut md, &format!("\nReview unblinded: {unblinded}. Faults not caught, one line per place and reviewer:\n\n{}\n",
            if uncaught_list.is_empty() { "- none".to_owned() } else { uncaught_list.join("\n") }
        ));
    }

    // Tokens per landed place, by kind.
    ln(&mut md, "\n## Tokens per landed place, by kind\n\nPer job and arm: the sum over its runs divided by the places that landed. Session kinds: loader (the S arm's loaders; the L arm's first and any restarted session's first message), worker, specialist, lens.\n\n| job | arm | runs | landed | input | cache write | cache read | output | all | loader | worker | specialist | lens |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for (job, arm) in &keys {
        let Some((landed, runs, by)) = totals.get(&(job.clone(), arm.clone())) else { continue };
        let all = by.values().fold(Usage::default(), |a, u| a.plus(u));
        let w = |k: &str| per(by.get(k).map_or(0, Usage::sum), *landed);
        ln(&mut md, &format!("| {job} | {arm} | {runs} | {landed} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            per(all.input, *landed),
            per(all.cache_write, *landed),
            per(all.cache_read, *landed),
            per(all.output, *landed),
            per(all.sum(), *landed),
            w("loader"),
            w("worker"),
            w("specialist"),
            w("lens")
        ));
    }

    // Entries and reads.
    let mut entry_items: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut reads: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for r in &rows {
        let arm = s(r, "/arm").to_owned();
        for p in arr(r, "/places") {
            for a in arr(p, "/attempts") {
                let e = entry_items.entry(arm.clone()).or_default();
                for k in ["decided", "found", "half_done"] {
                    for i in arr(a, &format!("/entry/{k}")) {
                        e.0 = e.0.saturating_add(1);
                        if s(i, "/checked") == "hint" {
                            e.1 = e.1.saturating_add(1);
                        }
                    }
                }
                let x = reads.entry(arm.clone()).or_default();
                x.0 = x.0.saturating_add(arr(a, "/reads").len());
                x.1 = x.1.saturating_add(1);
            }
        }
    }
    ln(&mut md, "\n## Entries and registered reads\n\n| arm | entry items written | of them hints (nothing a program could check) | registered reads | attempts |\n|---|---|---|---|---|");
    for (arm, (items, hints)) in &entry_items {
        let (rd, at) = reads.get(arm).copied().unwrap_or_default();
        ln(&mut md, &format!("| {arm} | {items} | {hints} | {rd} | {at} |"));
    }

    // Limits.
    let all_v = jsonl(&cfg.out("review/verdicts.jsonl"));
    let repaired = all_v.iter().filter(|v| v.get("repair").is_some()).count();
    ln(&mut md, &format!(
        "\n## Limits\n\n\
         - A pilot: {} runs, two jobs from one codebase (Go, fomi-backend). Counts of 0 to 8 per cell; no difference here is \
         a measured effect.\n\
         - Every session is one model family (C10). The lens and the second reviewer (`model2`, in the person's place) are \
         the same model, Fable 5.2, so their agreement is not independent.\n\
         - Whether a review defect and a lens note at the same place are the same fault is not counted by a program; the \
         list above lets a reader judge. The rule counts a place as caught when the lens said anything there.\n\
         - Review answers sent back once for their form only (the same session, the same item): {repaired}. The first \
         answers stay in `review/verdicts.jsonl`; the newest per item and reviewer counts.\n\
         - The sorter's check copy holds the commit's text at places not yet landed, so a place is checked against the \
         commit's neighbours, not against what later workers will write; the whole check after the last place covers the \
         combination.\n\
         - Fomi's tests run with the network reachable (nothing in the check environment stops a connection); no API key \
         reaches them.\n\
         - Failed attempts include answers that did not fit the form (for example raw tab characters inside a JSON \
         string), shown as `could not be applied`, apart from check failures.\n\
         - Entries are the workers' own accounts; an item a program could not check is counted as a hint.\n",
        rows.len()
    ));

    // Checks of the report.
    let fixed_ok = rows.iter().all(|r| r.get("fixed_unchanged").and_then(Value::as_bool) == Some(true));
    let ends: BTreeMap<String, usize> = rows.iter().fold(BTreeMap::new(), |mut m, r| {
        let c = m.entry(s(r, "/end").to_owned()).or_insert(0);
        *c = c.saturating_add(1);
        m
    });
    let sched = read_json(&cfg.out("schedule.json")).unwrap_or_default();
    ln(&mut md, &format!("\n## Checks of this report\n\n\
         - Rows: {}{}.\n\
         - Run ends: {ends:?}.\n\
         - The fixed folders were unchanged after every run: {fixed_ok}.\n\
         - Tokens (four counts summed): {logged_all} in the rig's log of every invocation; {tx_all} with output from the \
         transcripts, once per message id.\n",
        rows.len(),
        if cal { String::new() } else { format!(" for {} scheduled runs", arr(&sched, "/runs").len()) }
    ));
    let out = if cal { cfg.out("calibration/REPORT.md") } else { cfg.out("REPORT.md") };
    write(&out, &md)?;
    let summary = json!({"rows": rows.len(), "tokens": tx_all, "logged": logged_all});
    Ok(format!("{} written: {summary}", out.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn per_place_figures_have_one_decimal() {
        assert_eq!(per(10, 4), "2.5");
        assert_eq!(per(1, 0), "–");
        assert_eq!(per2(2, 21), "0.09");
    }
}
