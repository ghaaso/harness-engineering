//! 3-S9, the report of test step 3 (design section 10: "Planning by levels on real jobs. Borders changed after
//! release; found places that touched a join; the share of the work on the longest chain of dependent decisions"; it
//! ends the design if "borders that do not hold, or a chain share that stays large on most jobs").
//!
//! `kit2 report3 --config <step3/config.json> [--calibration]` writes `step3/REPORT.md` from the rows, the logged
//! sessions, their transcripts and the review (or `step3/calibration/REPORT.md`, without a review). The stop rule is
//! the config's `3-verdict-rule`, decided before the first run.

use crate::config::Config;
use crate::report2::{arr, ln, n, per2, run_tokens, s};
use crate::session::Usage;
use crate::util::{Res, f, jsonl, read_json, secs, write};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// A share as text with two decimals.
fn share(x: Option<f64>) -> String {
    x.map_or_else(|| "–".to_owned(), |v| format!("{v:.2}"))
}

/// A run's figures for the stop rule.
struct Fig {
    released: bool,
    redo: u64,
    off_chain: u64,
    s_time: Option<f64>,
}

/// Landed work that a join written after release took over (`3-taken-over`): a landed place that is no longer in the
/// final plan, whose item a join added or changed after release now holds. The kit's `redo_tokens` counts only the
/// places it re-opened, and a place the planner dropped in the same answer is not re-opened, so its thrown-away tokens
/// are counted here. Returns (tokens under border joins, tokens under inner joins, the places).
fn taken_over(r: &Value) -> (u64, u64, Vec<String>) {
    let in_plan: BTreeSet<&str> = arr(r, "/plan/places").iter().map(|p| s(p, "/key")).collect();
    let (mut border, mut inner, mut keys) = (0u64, 0u64, Vec::new());
    for (list, is_border) in [("/measures/borders_changed_after_release", true), ("/measures/inner_joins_changed_after_release", false)] {
        for rec in arr(r, list).iter().filter(|x| s(x, "/action") != "dropped") {
            let Some(j) = arr(r, "/plan/joins").iter().find(|j| s(j, "/id") == s(rec, "/join")) else { continue };
            let name = s(j, "/item").split_whitespace().last().unwrap_or_default();
            let key = format!("{}#{name}", s(j, "/file"));
            if name.is_empty() || in_plan.contains(key.as_str()) || keys.contains(&key) {
                continue;
            }
            let work: Vec<&Value> = arr(r, "/places").iter().filter(|p| s(p, "/place") == key).collect();
            if !work.iter().any(|p| s(p, "/end") == "landed") {
                continue;
            }
            let t: u64 = work.iter().flat_map(|p| arr(p, "/attempts").iter()).map(|a| n(a, "/usage/sum")).sum();
            if is_border { border = border.saturating_add(t) } else { inner = inner.saturating_add(t) }
            keys.push(key);
        }
    }
    (border, inner, keys)
}

fn fig(r: &Value) -> Fig {
    Fig {
        released: r.get("released").and_then(Value::as_bool) == Some(true),
        redo: n(r, "/measures/border_redo_tokens").saturating_add(taken_over(r).0),
        off_chain: n(r, "/measures/chain_share/off_chain_tokens"),
        s_time: r.pointer("/measures/chain_share/s_time").and_then(Value::as_f64),
    }
}

/// The newest review verdict per run and reviewer: (verdict, defects, coherence defects).
fn review(cfg: &Config) -> BTreeMap<String, BTreeMap<String, (String, usize, usize)>> {
    let key = read_json(&cfg.out("review/key.json")).unwrap_or_default();
    let mut r: BTreeMap<String, BTreeMap<String, (String, usize, usize)>> = BTreeMap::new();
    for v in crate::review2::latest(&jsonl(&cfg.out("review/verdicts.jsonl"))) {
        let Some(run) = key.pointer(&format!("/{}/run", s(&v, "/code"))).and_then(Value::as_str) else { continue };
        let defects: Vec<&Value> = arr(&v, "/findings").iter().filter(|x| s(x, "/severity") == "defect").collect();
        let coh = defects.iter().filter(|x| s(x, "/kind") == "coherence").count();
        r.entry(run.to_owned()).or_default().insert(s(&v, "/reviewer").to_owned(), (s(&v, "/verdict").to_owned(), defects.len(), coh));
    }
    r
}

/// `kit2 report3 --config <...> [--calibration]`.
#[allow(clippy::too_many_lines)]
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    let cal = args.iter().any(|a| a == "--calibration");
    let dir = cfg.out(if cal { "calibration" } else { "runs" });
    let rows = jsonl(&dir.join("rows.jsonl"));
    let rule = cfg
        .v
        .get("decisions")
        .and_then(Value::as_array)
        .and_then(|d| d.iter().find(|x| s(x, "/id") == "3-verdict-rule"))
        .map(|x| s(x, "/value").to_owned());
    let rev = if cal { BTreeMap::new() } else { review(&cfg) };
    let mut md = String::new();
    ln(&mut md, &format!("# Harness kit v2, test step 3{}: planning by levels on real jobs\n", if cal { " — calibration (not a result)" } else { "" }));
    ln(
        &mut md,
        "Made by `kit2 report3` from the rows, the logged sessions and their transcripts, and the review. Design section \
         10: \"Borders changed after release; found places that touched a join; the share of the work on the longest chain \
         of dependent decisions.\" It ends the design if \"borders that do not hold, or a chain share that stays large on \
         most jobs\". A pilot: few runs per job, one model family (C10), no independent check of the design.\n",
    );

    // Runs.
    ln(&mut md, "## Runs\n");
    ln(&mut md, "`places` counts the final plan; `landed` counts every place that landed, so it also holds landed places a join later took over (`3-taken-over`).\n");
    ln(&mut md, "| run | job | end | places | landed | of them taken over by a join | left | no change | never worked | whole check | boxes | joins | rules | planner messages | tokens (transcripts) | time |");
    ln(&mut md, "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    let mut tokens_by_kind: BTreeMap<String, Usage> = BTreeMap::new();
    let mut run_tok: BTreeMap<String, u64> = BTreeMap::new();
    for r in &rows {
        let (by, _logged, tx) = run_tokens(&dir, r);
        for (k, u) in by {
            let e = tokens_by_kind.entry(k).or_default();
            *e = e.plus(&u);
        }
        run_tok.insert(s(r, "/run").to_owned(), tx);
        ln(
            &mut md,
            &format!(
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {tx} | {} |",
                s(r, "/run"),
                s(r, "/job"),
                s(r, "/end"),
                n(r, "/places_total"),
                n(r, "/landed"),
                taken_over(r).2.len(),
                n(r, "/left"),
                arr(r, "/no_change").len(),
                arr(r, "/not_worked").len(),
                if r.pointer("/whole_check/passed").and_then(Value::as_bool) == Some(true) { "passed" } else { "not passed" },
                n(r, "/boxes"),
                n(r, "/joins"),
                n(r, "/rules"),
                arr(r, "/planners").len(),
                secs(n(r, "/t1").saturating_sub(n(r, "/t0")))
            ),
        );
    }

    for r in rows.iter().filter(|r| !arr(r, "/after_errors").is_empty()) {
        ln(&mut md, &format!("\nRun {}: failed after the work: {}", s(r, "/run"), arr(r, "/after_errors").iter().filter_map(Value::as_str).collect::<Vec<_>>().join("; ")));
    }

    // The three measures.
    ln(&mut md, "\n## The three measures, per run\n");
    ln(&mut md, "Border redo tokens = the places the kit re-opened, plus landed work a border join took over (`3-taken-over`, counted by this report from the row); the stop rule uses their sum.\n");
    ln(&mut md, "| run | job | borders changed after release | their redo tokens (re-opened) | landed work they took over (tokens) | inner joins changed after release | off-chain tokens | found | found touching a join | s (time) | s (places) | longest chain of places |");
    ln(&mut md, "|---|---|---|---|---|---|---|---|---|---|---|---|");
    for r in &rows {
        ln(
            &mut md,
            &format!(
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                s(r, "/run"),
                s(r, "/job"),
                n(r, "/measures/border_changes"),
                n(r, "/measures/border_redo_tokens"),
                taken_over(r).0,
                arr(r, "/measures/inner_joins_changed_after_release").len(),
                n(r, "/measures/chain_share/off_chain_tokens"),
                n(r, "/measures/found_total"),
                n(r, "/measures/found_touching_a_join"),
                share(r.pointer("/measures/chain_share/s_time").and_then(Value::as_f64)),
                share(r.pointer("/measures/chain_share/s_places").and_then(Value::as_f64)),
                arr(r, "/measures/chain_share/path/chain").len()
            ),
        );
    }

    // The stop rule.
    ln(&mut md, "\n## The stop rule\n");
    match &rule {
        Some(t) => ln(&mut md, &format!("Decided before the first run (`3-verdict-rule`): {t}\n")),
        None => ln(&mut md, "**No `3-verdict-rule` is in the config: the rule was not decided before the runs.**\n"),
    }
    let mut jobs: BTreeMap<String, Vec<Fig>> = BTreeMap::new();
    for r in &rows {
        jobs.entry(s(r, "/job").to_owned()).or_default().push(fig(r));
    }
    ln(&mut md, "| job | runs | runs that reached release | mean border redo tokens | mean off-chain tokens | borders hold | mean s (time) | chain share large |");
    ln(&mut md, "|---|---|---|---|---|---|---|---|");
    let (mut bad_borders, mut large_chain) = (0usize, 0usize);
    for (j, figs) in &jobs {
        let rel: Vec<&Fig> = figs.iter().filter(|x| x.released).collect();
        let k = u64::try_from(rel.len()).unwrap_or(0);
        let redo = rel.iter().map(|x| x.redo).sum::<u64>().checked_div(k).unwrap_or(0);
        let off = rel.iter().map(|x| x.off_chain).sum::<u64>().checked_div(k).unwrap_or(0);
        let times: Vec<f64> = rel.iter().filter_map(|x| x.s_time).collect();
        let mean_s = (!times.is_empty()).then(|| times.iter().sum::<f64>() / f(u64::try_from(times.len()).unwrap_or(1)));
        let holds = !rel.is_empty() && redo <= off;
        let large = mean_s.is_some_and(|v| v >= 0.5);
        bad_borders = bad_borders.saturating_add(usize::from(!holds));
        large_chain = large_chain.saturating_add(usize::from(large));
        ln(
            &mut md,
            &format!(
                "| {j} | {} | {} | {redo} | {off} | {} | {} | {} |",
                figs.len(),
                rel.len(),
                if holds { "yes" } else { "no" },
                share(mean_s),
                if large { "yes" } else { "no" }
            ),
        );
    }
    let ends = bad_borders >= 2 || large_chain >= 2;
    ln(
        &mut md,
        &format!(
            "\nBorders do not hold on {bad_borders} of {} jobs; the chain share stays large on {large_chain} of {} jobs. \
             **{}**\n",
            jobs.len(),
            jobs.len(),
            if cal {
                "Calibration: not judged."
            } else if rule.is_none() {
                "Not judged: no rule was decided before the runs."
            } else if ends {
                "By the rule, step 3 ends the design."
            } else {
                "By the rule, step 3 holds."
            }
        ),
    );

    // D94 and D98.
    let sum = |p: &str| rows.iter().map(|r| n(r, p)).sum::<u64>();
    let found = sum("/measures/found_total");
    let touch = sum("/measures/found_touching_a_join");
    let escaping = sum("/measures/escaping_changes");
    let in_flight: u64 = rows.iter().flat_map(|r| arr(r, "/measures/registration").iter()).filter(|x| s(x, "/class") == "escaping").map(|x| n(x, "/in_flight")).sum();
    let told = sum("/measures/sessions_told");
    let reloaded = sum("/measures/sites_reloaded");
    let reads_none: usize = rows.iter().flat_map(|r| arr(r, "/places").iter()).flat_map(|p| arr(p, "/attempts").iter()).filter(|a| arr(a, "/reads").is_empty()).count();
    let attempts: usize = rows.iter().flat_map(|r| arr(r, "/places").iter()).map(|p| arr(p, "/attempts").len()).sum();
    ln(&mut md, "## The decisions step 3 tests\n");
    ln(
        &mut md,
        &format!(
            "- **D94, planning by levels.** Refuted if \"borders change after their boxes were given away so often that \
             re-opened boxes cost more than dividing gained\" (the stop rule's first half, above), \"or most found places \
             touch a join, so that everything queues at planners again\": {touch} of {found} found places touched a join \
             ({} %); {}.",
            per2(touch.saturating_mul(100), found),
            if found > 0 && touch.saturating_mul(2) > found { "most did" } else { "most did not" }
        ),
    );
    let mut sources: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    for x in rows.iter().flat_map(|r| arr(r, "/measures/found").iter()) {
        let from = s(x, "/from");
        let e = sources.entry(if from.starts_with("the worker at") { "a worker's change outside its place" } else { from }).or_default();
        *e = (e.0.saturating_add(1), e.1.saturating_add(u64::from(x.get("touches_join").and_then(Value::as_bool) == Some(true))));
    }
    ln(
        &mut md,
        &format!(
            "  Found places by where they came from (touching a join / all): {}.",
            sources.iter().map(|(k, (all, t))| format!("{k} {t} / {all}")).collect::<Vec<_>>().join("; ")
        ),
    );
    ln(
        &mut md,
        &format!(
            "- **D98, registration.** Refuted if \"notices of escaping changes stop most work in flight on real jobs\": {escaping} \
             escaping changes landed while {in_flight} pieces of work were in flight (loaded sites and live sessions, summed \
             over the changes); the program stopped {reloaded} loaded sites whose sources read the changed file (each \
             is loaded again before its next worker) and told {told} live sessions whose reads met it ({}). \"Or the reads that matter are ones no program sees\": {reads_none} \
             of {attempts} attempts registered no read (their sessions read nothing beyond the record, or read in ways the \
             program does not see); the review below shows whether faults came from unseen reads.\n",
            if in_flight > 0 && reloaded.saturating_add(told).saturating_mul(2) > in_flight { "most work in flight was stopped" } else { "most work in flight was not stopped" }
        ),
    );

    // Faults by who found them.
    ln(&mut md, "## Faults, by who found them\n");
    ln(&mut md, "| run | failed attempts by check | whole-check rounds failed | lens defects | lens quality issues | review (model) | review (model2) |");
    ln(&mut md, "|---|---|---|---|---|---|---|");
    for r in &rows {
        let mut by_check: BTreeMap<String, usize> = BTreeMap::new();
        for p in arr(r, "/places") {
            for c in arr(p, "/failed_attempts_by_check") {
                let e = by_check.entry(c.as_str().unwrap_or_default().to_owned()).or_insert(0);
                *e = e.saturating_add(1);
            }
        }
        let checks: Vec<String> = by_check.iter().map(|(k, v)| format!("{k}: {v}")).collect();
        let rounds_failed = arr(r, "/whole_check/rounds").iter().filter(|x| x.get("passed").and_then(Value::as_bool) != Some(true)).count();
        let lens = arr(r, "/lens/findings");
        let sev = |x: &str| lens.iter().filter(|l| s(l, "/severity") == x).count();
        let rv = |who: &str| {
            rev.get(s(r, "/run")).and_then(|m| m.get(who)).map_or_else(|| "–".to_owned(), |(v, d, c)| format!("{v}; {d} defects ({c} coherence)"))
        };
        ln(
            &mut md,
            &format!(
                "| {} | {} | {rounds_failed} | {} | {} | {} | {} |",
                s(r, "/run"),
                if checks.is_empty() { "none".to_owned() } else { checks.join("; ") },
                sev("defect"),
                sev("quality issue"),
                rv("model"),
                rv("model2")
            ),
        );
    }

    // Tokens.
    ln(&mut md, "\n## Tokens, by session kind (all runs; output from the transcripts, once per message id)\n");
    ln(&mut md, "| kind | input | cache write | cache read | output | sum |");
    ln(&mut md, "|---|---|---|---|---|---|");
    for (k, u) in &tokens_by_kind {
        ln(&mut md, &format!("| {k} | {} | {} | {} | {} | {} |", u.input, u.cache_write, u.cache_read, u.output, u.sum()));
    }
    let total: u64 = run_tok.values().sum();
    ln(&mut md, &format!("\nAll runs: {total} tokens.\n"));

    // Checks of the report.
    if !cal {
        let mut kept: Vec<String> = std::fs::read_dir(cfg.out("")).map(|d| d.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.join("WHY.md").is_file()).collect::<Vec<_>>()).unwrap_or_default().iter().map(|p| {
            let title = crate::util::read(&p.join("WHY.md")).unwrap_or_default().lines().next().unwrap_or_default().trim_start_matches("# ").to_owned();
            format!("- `step3/{}/`: {title}", p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
        }).collect();
        kept.sort();
        if !kept.is_empty() {
            ln(&mut md, "## Kept as evidence, not results\n");
            ln(&mut md, "Each folder's `WHY.md` says what happened, what was fixed and what it cost; those tokens are not in the totals above.\n");
            ln(&mut md, &format!("{}\n", kept.join("\n")));
        }
    }

    ln(&mut md, "## Checks of this report\n");
    let fixed_ok = rows.iter().all(|r| r.get("fixed_unchanged").and_then(Value::as_bool) == Some(true));
    ln(&mut md, &format!("- every run's fixed folder unchanged: {fixed_ok}"));
    if !cal {
        let sched = read_json(&cfg.out("schedule.json")).ok();
        let scheduled = sched.as_ref().and_then(|v| v.get("runs")).and_then(Value::as_array).map_or(0, Vec::len);
        ln(&mut md, &format!("- rows equal scheduled runs: {} ({} of {scheduled})", rows.len() == scheduled, rows.len()));
        ln(&mut md, &format!("- review unblinded after every verdict: {}", cfg.out("review/key.json").exists()));
    }
    let out = cfg.out(if cal { "calibration/REPORT.md" } else { "REPORT.md" });
    write(&out, &md)?;
    Ok(format!("{} written ({} rows).", out.display(), rows.len()))
}

#[cfg(test)]
mod tests {
    use super::taken_over;
    use serde_json::json;

    #[test]
    fn landed_work_a_border_join_took_over_is_counted_once() {
        let row = |in_plan: bool| {
            let places = if in_plan { json!([{"key": "a.go#F"}]) } else { json!([]) };
            json!({
                "plan": {"places": places, "joins": [{"id": "j1", "file": "a.go", "item": "func F"}, {"id": "j2", "file": "a.go", "item": "func F"}]},
                "places": [{"place": "a.go#F", "end": "landed", "attempts": [{"usage": {"sum": 50}}, {"usage": {"sum": 7}}]}],
                "measures": {
                    "borders_changed_after_release": [{"join": "j1", "action": "added"}, {"join": "j2", "action": "changed"}],
                    "inner_joins_changed_after_release": [{"join": "j1", "action": "dropped"}]
                }
            })
        };
        assert_eq!(taken_over(&row(false)), (57, 0, vec!["a.go#F".to_owned()]));
        assert_eq!(taken_over(&row(true)), (0, 0, Vec::<String>::new()));
    }
}
