//! Stage 3-J (section 11, no. 10): paired whole jobs, the v3 pipeline against the vendor's session as shipped, each
//! job at least twice per arm, also on codebases that are not the owner's. Both arms of one pair run side by side, so
//! they meet the same machine and the same account; both results are judged alike, by the whole check and by the
//! commit's own held-out tests, which neither arm ever sees (`3-J-runs`).
//!
//! `kit3 pair --config build/config.json run [--jobs f3,t1] [--tag t] [--runs 2]`, then `… report [--tag t]`.
//! Rows: `build/pair/<tag>/rows.jsonl`; report: `build/REPORT.md`.

use crate::check::{clone_dir, remove};
use crate::check4::Ctx;
use crate::config::Config;
use crate::dispatch4::{self, Halt, SharedCap};
use crate::job4::{Held, put_heldout, run_heldout};
use crate::pipe3;
use crate::req3;
use crate::session::{Mode, Opts};
use crate::step4::{stock_settings, writer_argv};
use crate::unit3::{charge, job_facts, jobs_cfg};
use crate::util::{Res, Rng, append_jsonl, cmd, f, jsonl, mmm, now, opt, read, uuid, write, write_json};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The jobs in the jobs config, in its order.
fn all_jobs(jcfg: &Config) -> Vec<String> {
    jcfg.v.get("jobs").and_then(Value::as_array).map(|a| a.iter().filter_map(|j| j.get("id").and_then(Value::as_str).map(str::to_owned)).collect()).unwrap_or_default()
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

/// `kit3 pair …`.
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    let tag = opt(args, "--tag").unwrap_or("j1").to_owned();
    if args.iter().any(|a| a == "report") {
        return report(&cfg, &tag);
    }
    if args.iter().any(|a| a == "mend") {
        return mend(&cfg, &tag, opt(args, "--rejudge"));
    }
    if !args.iter().any(|a| a == "run") {
        return Err("usage: kit3 pair --config <build/config.json> run|report [--jobs a,b] [--tag t] [--runs n]".to_owned());
    }
    let jcfg = jobs_cfg(&cfg)?;
    let jobs: Vec<String> = opt(args, "--jobs").map_or_else(|| all_jobs(&jcfg), |s| s.split(',').map(str::to_owned).collect());
    let runs = opt(args, "--runs").and_then(|x| x.parse::<u64>().ok()).or_else(|| cfg.n("runs_per_arm")).unwrap_or(2);
    // The seeded order: every job's first pair, then every job's second, each round in its own shuffled order.
    let mut rng = Rng::new(cfg.n("seed").unwrap_or(20_261_209) ^ crate::util::fnv(0xcbf2_9ce4_8422_2325, tag.as_bytes()));
    let mut schedule: Vec<(String, u64)> = Vec::new();
    for r in 1..=runs {
        let mut round = jobs.clone();
        rng.shuffle(&mut round);
        schedule.extend(round.into_iter().map(|j| (j, r)));
    }
    let dir = cfg.out(&format!("pair/{tag}"));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    write_json(&dir.join("schedule.json"), &json!(schedule))?;
    let rows_path = dir.join("rows.jsonl");
    let mut done = 0usize;
    for (job, r) in &schedule {
        let have: BTreeSet<String> = jsonl(&rows_path).iter().map(|x| format!("{}|{}|{}", x.get("job").and_then(Value::as_str).unwrap_or_default(), x.get("arm").and_then(Value::as_str).unwrap_or_default(), x.get("run").and_then(Value::as_u64).unwrap_or(0))).collect();
        let want_v3 = !have.contains(&format!("{job}|v3|{r}"));
        let want_stock = !have.contains(&format!("{job}|stock|{r}"));
        if !want_v3 && !want_stock {
            continue;
        }
        say(&cfg, &format!("pair {job} r{r}: v3 {want_v3}, stock {want_stock}"));
        let (a, b) = std::thread::scope(|s| {
            let v3 = want_v3.then(|| s.spawn(|| v3_arm(&cfg, &jcfg, job, &tag, *r)));
            let st = want_stock.then(|| s.spawn(|| stock_arm(&cfg, &jcfg, job, &tag, *r)));
            (v3.map(|h| h.join().unwrap_or_else(|_| Err("the v3 arm's thread failed".to_owned()))), st.map(|h| h.join().unwrap_or_else(|_| Err("the stock arm's thread failed".to_owned()))))
        });
        for (arm, res) in [("v3", a), ("stock", b)] {
            let Some(res) = res else { continue };
            let row = match res {
                Ok(row) => row,
                Err(e) => json!({"job": job, "arm": arm, "run": r, "error": e}),
            };
            append_jsonl(&rows_path, &row)?;
            done = done.saturating_add(1);
        }
    }
    report(&cfg, &tag)?;
    Ok(format!("{done} arm runs written to {}", rows_path.display()))
}

/// One row per job, arm and run: a later row (a mended one) takes the earlier one's place; the file keeps both.
fn last_per_run(rows: Vec<Value>) -> Vec<Value> {
    let key = |r: &Value| ["job", "arm", "run"].map(|k| r.get(k).map(Value::to_string).unwrap_or_default());
    let mut out: Vec<Value> = Vec::new();
    for r in rows {
        match out.iter_mut().find(|x| key(x) == key(&r)) {
            Some(x) => *x = r,
            None => out.push(r),
        }
    }
    out
}

/// `pair … mend`: a v3 arm that failed after its pipeline finished (the pipeline's row kept in
/// `runs/<tag>-r<n>/<job>/row.json`) is judged again and its row appended, marked `mended`; with `--rejudge <job>`,
/// every run of that job too, marked `rejudged`.
fn mend(cfg: &Config, tag: &str, rejudge: Option<&str>) -> Res<String> {
    let jcfg = jobs_cfg(cfg)?;
    let rows_path = cfg.out(&format!("pair/{tag}/rows.jsonl"));
    let mut n = 0usize;
    for r in last_per_run(jsonl(&rows_path)) {
        let (Some(job), Some(run), Some(err)) = (r.get("job").and_then(Value::as_str), r.get("run").and_then(Value::as_u64), r.get("error").and_then(Value::as_str)) else { continue };
        let kept = cfg.out(&format!("runs/{tag}-r{run}/{job}/row.json"));
        if r.get("arm").and_then(Value::as_str) != Some("v3") || !kept.is_file() {
            continue;
        }
        let row: Value = serde_json::from_str(&read(&kept)?).map_err(|e| format!("{}: {e}", kept.display()))?;
        let ms = row.get("ms").and_then(Value::as_u64).unwrap_or(0);
        let mut new = v3_row(cfg, &jcfg, job, tag, run, &row, ms)?;
        if let Some(o) = new.as_object_mut() {
            o.insert("mended".to_owned(), json!(err));
        }
        append_jsonl(&rows_path, &new)?;
        n = n.saturating_add(1);
    }
    // `--rejudge <job>`: every run of the job judged again by the judge as it now is, on the tree it handed back.
    if let Some(job) = rejudge {
        for r in last_per_run(jsonl(&rows_path)) {
            let (Some(arm), Some(run), Some(tree)) = (r.get("arm").and_then(Value::as_str), r.get("run").and_then(Value::as_u64), r.get("tree").and_then(Value::as_str)) else { continue };
            if r.get("job").and_then(Value::as_str) != Some(job) || r.get("judge").is_none() {
                continue;
            }
            let judged = judge(cfg, &jcfg, job, Path::new(tree), &format!("{tag}-{job}-{arm}-r{run}"))?;
            let mut new = r.clone();
            if let Some(o) = new.as_object_mut() {
                o.insert("judge_before".to_owned(), r.get("judge").cloned().unwrap_or_default());
                o.insert("judge".to_owned(), judged);
                o.insert("rejudged".to_owned(), json!("judged again by the judge as it now is (NOTES item 25)"));
            }
            append_jsonl(&rows_path, &new)?;
            n = n.saturating_add(1);
        }
    }
    report(cfg, tag)?;
    Ok(format!("{n} rows mended in {}", rows_path.display()))
}

fn say(cfg: &Config, msg: &str) {
    if append_jsonl(&cfg.out("pair/log.jsonl"), &json!({"t": now(), "msg": msg})).is_err() {}
}

/// The v3 arm: the pipeline (`pipe3`), then the judge on the person's files it handed back (or on the files
/// unchanged when it handed nothing back).
fn v3_arm(cfg: &Config, jcfg: &Config, job: &str, tag: &str, r: u64) -> Res<Value> {
    let t0 = now();
    let run_tag = format!("{tag}-r{r}");
    let row = pipe3::run_job(cfg, job, &run_tag)?;
    let ms = now().saturating_sub(t0);
    v3_row(cfg, jcfg, job, tag, r, &row, ms)
}

/// The v3 arm's row from the pipeline's row: the judge on what it handed back, or on the person's files unchanged.
fn v3_row(cfg: &Config, jcfg: &Config, job: &str, tag: &str, r: u64, row: &Value, ms: u64) -> Res<Value> {
    let (_, j, _) = job_facts(jcfg, job)?;
    let tree = match row.pointer("/hand_back/user_copy").and_then(Value::as_str) {
        Some(p) if row.get("ok").and_then(Value::as_bool) == Some(true) => PathBuf::from(p),
        _ => {
            let t = cfg.w(&format!("pair/{tag}/{job}-v3-r{r}-unchanged"));
            remove(&t)?;
            if let Some(p) = t.parent() {
                std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
            }
            clone_dir(&PathBuf::from(j.pointer("/user/template").and_then(Value::as_str).ok_or("job.json has no user template")?), &t)?;
            t
        }
    };
    let judged = judge(cfg, jcfg, job, &tree, &format!("{tag}-{job}-v3-r{r}"))?;
    Ok(json!({"job": job, "arm": "v3", "run": r, "ms": ms, "handed_back": row.get("ok"), "usage": row.get("usage"), "charge": row.get("charge"),
              "judge": judged, "pipeline": row, "tree": tree}))
}

/// The stock arm (`3-stock`): the CLI as shipped, given the request word for word in a fresh copy of the person's
/// files, inside its sandbox, with its own copy of the job's Go build cache.
fn stock_arm(cfg: &Config, jcfg: &Config, job: &str, tag: &str, r: u64) -> Res<Value> {
    let (spec, j, _) = job_facts(jcfg, job)?;
    let root = cfg.s("stock_root").map(PathBuf::from).unwrap_or_else(|_| cfg.w("pair"));
    req3::outside_instructions(&root)?;
    let dir = root.join(format!("{tag}/{job}-stock-r{r}"));
    remove(&dir)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let (copy, cache) = (dir.join("copy"), dir.join("gocache"));
    let path = |k: &str| j.pointer(k).and_then(Value::as_str).map(PathBuf::from).ok_or_else(|| format!("{job}: job.json has no `{k}`"));
    clone_dir(&path("/user/template")?, &copy)?;
    // A job without tests gives the vendor's session the files without them, as the v3 arm reads them (NOTES item 25).
    without(&copy, &strings(j.get("stripped")))?;
    clone_dir(&path("/gocache")?, &cache)?;
    let mut settings = stock_settings(cfg, &cache)?;
    // The job's own settings (e1's module cache) join the stock arm's environment, as every arm's sessions have them.
    if let Some(env) = settings.get_mut("env").and_then(Value::as_object_mut) {
        for (k, v) in &spec.env {
            env.insert(k.clone(), json!(v));
        }
    }
    let request = read(&jcfg.out(&format!("jobs/{job}/request.md")))?;
    let mode = Mode::New(uuid()?);
    let argv = writer_argv(cfg, &mode, None, &settings)?;
    let stream = cfg.out(&format!("pair/{tag}/streams/{job}-stock-r{r}.stream"));
    if let Some(p) = stream.parent() {
        std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    let limit = cfg.n("stock_limit_min").unwrap_or(60).saturating_mul(60_000);
    let o = Opts { cwd: &copy, prompt: &request, mode, model: "", tools: Vec::new(), deadline: now().saturating_add(limit), stream: &stream, stop_after_calls: None };
    let cap = SharedCap::new(cfg.need("cap_stock", "3-stock")?, 0);
    let t0 = now();
    let out = dispatch4::run_prog_shared(&cfg.s("claude")?, &argv, &o, &cap, &Halt::default())?;
    let ms = now().saturating_sub(t0);
    let per_model = req3::stream_models(&stream).or_else(|| req3::transcript_models(&stream)).unwrap_or_default();
    let usage = if per_model.is_empty() { req3::usage_of(&out, &stream) } else { per_model.iter().fold(crate::session::Usage::default(), |a, (_, x)| a.plus(x)) };
    let ch: f64 = per_model.iter().map(|(m, u)| charge(cfg, m, u)).sum();
    let judged = judge(cfg, jcfg, job, &copy, &format!("{tag}-{job}-stock-r{r}"))?;
    Ok(json!({"job": job, "arm": "stock", "run": r, "ms": ms, "handed_back": true, "usage": usage.json(), "charge": ch,
              "models": per_model.iter().map(|(m, u)| json!({"model": m, "usage": u.json()})).collect::<Vec<_>>(),
              "refused": req3::refused_of(&out), "tool_uses": out.tools.len(), "answer": out.result_text.chars().take(3000).collect::<String>(),
              "judge": judged, "tree": copy}))
}

/// `dir` with the files `rel` taken out (writable first: copies of prepared folders are read-only).
fn without(dir: &Path, rel: &[String]) -> Res<()> {
    cmd("chmod", &["-R", "u+w", &dir.to_string_lossy()], None)?;
    for x in rel {
        let p = dir.join(x);
        if p.is_file() {
            std::fs::remove_file(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
    }
    Ok(())
}

/// The judge, the same for both arms: the whole check (part 9, failures of the parent set aside) on the person's
/// files as handed back, then the commit's held-out tests put into a copy of them (4-heldout, 4-heldout-count).
fn judge(cfg: &Config, jcfg: &Config, job: &str, tree: &Path, label: &str) -> Res<Value> {
    let (spec, j, _) = job_facts(jcfg, job)?;
    let fixed = PathBuf::from(j.get("fixed").and_then(Value::as_str).ok_or("job.json has no `fixed`")?);
    let scratch = cfg.w(&format!("pair-judge/{label}"));
    remove(&scratch)?;
    std::fs::create_dir_all(&scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;
    // A job whose tests were taken out (`4-no-tests`) is judged without them, as its fixed folder is: v2's
    // preparation left them in the person's history, so both arms' trees still hold them (NOTES item 25).
    let stripped = strings(j.get("stripped"));
    let bare = scratch.join("tree");
    let tree: &Path = if stripped.is_empty() {
        tree
    } else {
        clone_dir(tree, &bare)?;
        without(&bare, &stripped)?;
        &bare
    };
    // The CLI's own `.claude` folders (session state a stock run leaves) are not the person's code.
    let changed: Vec<String> = pipe3::changed_files(&fixed, tree)?.into_iter().filter(|x| !x.starts_with(".git/") && x != ".git" && !x.split('/').any(|c| c == ".claude")).collect();
    let ctx = Ctx::load(jcfg, spec.clone(), &scratch.join("whole"))?;
    let fold = ctx.folder("whole");
    let c = ctx.whole(&fold, tree, &changed, &Halt::default())?;
    fold.clear()?;
    let held = Held { files: strings(j.pointer("/heldout/files")), run: strings(j.pointer("/heldout/run")), counted: strings(j.pointer("/heldout/counted")) };
    let at_ref: BTreeSet<String> = strings(j.pointer("/heldout/pass_at_reference")).into_iter().collect();
    let (check, cache) = (scratch.join("held"), scratch.join("gocache"));
    clone_dir(tree, &check)?;
    cmd("chmod", &["-R", "u+w", &check.to_string_lossy()], None)?;
    clone_dir(&PathBuf::from(j.get("gocache").and_then(Value::as_str).unwrap_or_default()), &cache)?;
    let held_dir = PathBuf::from(j.pointer("/heldout/dir").and_then(Value::as_str).unwrap_or_default());
    put_heldout(spec.lang, &held, &held_dir, &check)?;
    let hr = run_heldout(&spec, &held, &check, &cache, &scratch.join("held.txt"))?;
    let counted: Vec<&String> = held.counted.iter().filter(|k| at_ref.contains(*k)).collect();
    // 4-heldout-count: a counted function whose package does not build on the result is a build fault, reported apart.
    let unbuilt: Vec<String> = counted.iter().filter(|k| hr.of(spec.lang, k) == "no build").map(|k| (*k).clone()).collect();
    let failing: Vec<String> = counted.iter().filter(|k| !matches!(hr.of(spec.lang, k).as_str(), "pass" | "no build")).map(|k| format!("{k}: {}", hr.of(spec.lang, k))).collect();
    write(&cfg.out(&format!("pair/judge/{label}-heldout.txt")), &hr.text)?;
    let lines = diff_lines(&fixed, tree, &changed);
    remove(&scratch)?;
    Ok(json!({
        "whole_passed": c.run.passed, "whole": c.json(), "whole_brief": c.run.steps.last().map(|s| s.brief.chars().take(2000).collect::<String>()),
        "changed": changed, "lines_changed": lines, "stripped_before_judging": stripped.len(),
        "heldout_counted": counted.len(), "heldout_pass": counted.len().saturating_sub(failing.len()).saturating_sub(unbuilt.len()), "heldout_failing": failing,
        "heldout_unbuilt": unbuilt, "heldout_unbuilt_text": crate::util::last_lines(&hr.text, 30), "heldout_ms": hr.ms,
        "faults": u64::from(!c.run.passed).saturating_add(u64::try_from(failing.len()).unwrap_or(0)),
    }))
}

/// Lines added or removed against the parent, over the changed files (`diff -u`).
fn diff_lines(fixed: &Path, tree: &Path, changed: &[String]) -> u64 {
    let mut n = 0u64;
    for fl in changed {
        let (a, b) = (fixed.join(fl), tree.join(fl));
        let a = if a.is_file() { a } else { PathBuf::from("/dev/null") };
        let b = if b.is_file() { b } else { PathBuf::from("/dev/null") };
        if let Ok(o) = std::process::Command::new("diff").arg("-u").arg(&a).arg(&b).output() {
            n = n.saturating_add(u64::try_from(String::from_utf8_lossy(&o.stdout).lines().filter(|l| (l.starts_with('+') && !l.starts_with("+++")) || (l.starts_with('-') && !l.starts_with("---"))).count()).unwrap_or(0));
        }
    }
    n
}

/// `build/REPORT.md` from the rows: per job and arm, then the design's line for no. 10, then v3's own figures (the
/// scan, the template, the looks, s).
fn report(cfg: &Config, tag: &str) -> Res<String> {
    let rows = last_per_run(jsonl(&cfg.out(&format!("pair/{tag}/rows.jsonl"))));
    let g = |r: &Value, p: &str| r.pointer(p).cloned().unwrap_or(Value::Null);
    let u = |r: &Value, p: &str| r.pointer(p).and_then(Value::as_u64).unwrap_or(0);
    let mut md = format!(
        "# Kit v3, stage 3-J: paired whole jobs (section 11, no. 10)\n\nMade by `kit3 pair report --tag {tag}` from `pair/{tag}/rows.jsonl`. Each pair runs the v3 pipeline and the vendor's session as shipped (`3-stock`) side by side on one job, from the same request word for word and the same files. Both results are judged alike: the whole check on the person's files as handed back (failures the parent already had set aside), and the commit's own held-out tests, which neither arm saw (`3-J-runs`). A fault is a failing whole check, or a held-out test function that passes at the reference and fails on the result; one whose package does not build on the result (often because the test calls a helper only the real commit added) is a build fault, reported apart (v2's `4-heldout-count`, `3-verdict-rule`). v3 hands back only after its own whole check passes; when it hands back nothing, the person's files are judged unchanged. Charge is in points of the weekly meter from the design's weights (`BLOCKERS.md` B1).\n\n## Every run\n\n| job | arm | run | handed back | whole check | held-out pass | faults | build faults | lines changed | minutes | tokens | charge |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n"
    );
    // A stock row's tokens and charge are read again from its kept stream (rows written before the reader took
    // `modelUsage` show nothing for a session with two result lines).
    let rows: Vec<Value> = rows
        .into_iter()
        .map(|mut r| {
            if r.get("arm").and_then(Value::as_str) == Some("stock")
                && let (Some(job), Some(n)) = (r.get("job").and_then(Value::as_str).map(str::to_owned), r.get("run").and_then(Value::as_u64))
                && let st = cfg.out(&format!("pair/{tag}/streams/{job}-stock-r{n}.stream"))
                && let Some(per) = req3::stream_models(&st).or_else(|| req3::transcript_models(&st))
            {
                let mut total = crate::session::Usage::default();
                for (_, x) in &per {
                    total.input = total.input.saturating_add(x.input);
                    total.output = total.output.saturating_add(x.output);
                    total.cache_read = total.cache_read.saturating_add(x.cache_read);
                    total.cache_write = total.cache_write.saturating_add(x.cache_write);
                }
                let ch: f64 = per.iter().map(|(m, x)| charge(cfg, m, x)).sum();
                if let Some(o) = r.as_object_mut() {
                    o.insert("usage".to_owned(), total.json());
                    o.insert("charge".to_owned(), json!(ch));
                    o.insert("models".to_owned(), json!(per.iter().map(|(m, x)| json!({"model": m, "usage": x.json()})).collect::<Vec<_>>()));
                }
            }
            r
        })
        .collect();
    let mut sorted = rows.clone();
    sorted.sort_by_key(|r| (r.get("job").and_then(Value::as_str).unwrap_or_default().to_owned(), r.get("arm").and_then(Value::as_str).unwrap_or_default().to_owned(), u(r, "/run")));
    for r in &sorted {
        if let Some(e) = r.get("error") {
            md.push_str(&format!("| {} | {} | {} | error: {} | | | | | | | | |\n", g(r, "/job"), g(r, "/arm"), g(r, "/run"), e.as_str().unwrap_or_default().chars().take(160).collect::<String>().replace('|', "/")));
            continue;
        }
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} of {} | {} | {} | {} | {:.1} | {} | {:.3} |\n",
            g(r, "/job").as_str().unwrap_or_default(),
            g(r, "/arm").as_str().unwrap_or_default(),
            u(r, "/run"),
            if g(r, "/handed_back").as_bool() == Some(true) { "yes" } else { "no" },
            if g(r, "/judge/whole_passed").as_bool() == Some(true) { "pass" } else { "fail" },
            u(r, "/judge/heldout_pass"),
            u(r, "/judge/heldout_counted"),
            u(r, "/judge/faults"),
            r.pointer("/judge/heldout_unbuilt").and_then(Value::as_array).map_or(0, Vec::len),
            u(r, "/judge/lines_changed"),
            f(u(r, "/ms")) / 60_000.0,
            u(r, "/usage/sum"),
            r.get("charge").and_then(Value::as_f64).unwrap_or(0.0),
        ));
    }
    // Per arm.
    md.push_str("\n## Per arm\n\n| arm | runs | handed back | faults after the hand-back | held-out pass | seconds (median, min, max) | thousand tokens (median) | charge (sum) |\n|---|---|---|---|---|---|---|---|\n");
    let mut faults = [0u64; 2];
    for (k, arm) in ["v3", "stock"].iter().enumerate() {
        let rs: Vec<&Value> = rows.iter().filter(|r| r.get("arm").and_then(Value::as_str) == Some(arm) && r.get("error").is_none()).collect();
        let fl: u64 = rs.iter().filter(|r| g(r, "/handed_back").as_bool() == Some(true)).map(|r| u(r, "/judge/faults")).sum();
        if let Some(x) = faults.get_mut(k) {
            *x = fl;
        }
        let hb = rs.iter().filter(|r| g(r, "/handed_back").as_bool() == Some(true)).count();
        let (hp, hc): (u64, u64) = rs.iter().fold((0, 0), |a, r| (a.0.saturating_add(u(r, "/judge/heldout_pass")), a.1.saturating_add(u(r, "/judge/heldout_counted"))));
        let mins: Vec<u64> = rs.iter().map(|r| u(r, "/ms")).collect();
        let (m0, m1, m2) = mmm(&mins);
        let toks: Vec<u64> = rs.iter().map(|r| u(r, "/usage/sum")).collect();
        let ch: f64 = rs.iter().map(|r| r.get("charge").and_then(Value::as_f64).unwrap_or(0.0)).sum();
        md.push_str(&format!("| {arm} | {} | {hb} | {fl} | {hp} of {hc} | {m0}, {m1}, {m2} | {} | {ch:.3} |\n", rs.len(), mmm(&toks).0));
    }
    let [fv, fs] = faults;
    md.push_str(&format!(
        "\n## The design's line for no. 10\n\n\"After 10, more faults after the hand-back than the vendor's session.\" Counted by `3-verdict-rule`: faults in results that were handed back, over all runs. v3: **{fv}**; the vendor's session: **{fs}**. {}\n\nA run v3 did not hand back has no fault after the hand-back, but the job is not done; the table above shows it as \"no\" and its held-out figure on the unchanged files.\n",
        if rows.is_empty() { "No runs yet." } else if fv > fs { "**v3 has more: by the design's line, the design ends here.**" } else { "v3 has no more: the design's line is not crossed." }
    ));
    // v3's own figures.
    md.push_str("\n## v3's own figures per run\n\n| job | run | scan yes | places accepted | left | generations | waves | template needs | planted caught | s (time) | phases ms |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    for r in sorted.iter().filter(|r| r.get("arm").and_then(Value::as_str) == Some("v3") && r.get("error").is_none()) {
        let p = g(r, "/pipeline");
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} of {} | {:.2} | {} |\n",
            g(r, "/job").as_str().unwrap_or_default(),
            u(r, "/run"),
            scan_yes(cfg, &p),
            u(&p, "/places_accepted"),
            p.get("places_left").and_then(Value::as_array).map_or(0, Vec::len),
            u(&p, "/generations"),
            u(&p, "/waves"),
            u(&p, "/template_needs"),
            u(&p, "/model_look/caught"),
            u(&p, "/model_look/planted"),
            p.get("s_time").and_then(Value::as_f64).unwrap_or(0.0),
            g(&p, "/phases_ms"),
        ));
    }
    md.push_str("\nLimits: a pilot (two runs per arm per job, five jobs, one model family; one Python job left out, `3-jobs`). The account was shared with two other sessions all night, so times carry their load; both arms of a pair ran at once, so they met the same load. Fact 3 is not measured, so the charge uses the design's weights.\n");
    write(&cfg.out("REPORT.md"), &md)?;
    derived(cfg, &rows)?;
    Ok(md)
}

/// A share in whole per cent, or a dash when nothing was counted.
fn pct(a: usize, b: usize) -> String {
    if b == 0 { "–".to_owned() } else { format!("{:.0} %", 100.0 * f(u64::try_from(a).unwrap_or(0)) / f(u64::try_from(b).unwrap_or(1))) }
}

fn st(r: &Value, k: &str) -> String {
    r.get(k).and_then(Value::as_str).unwrap_or_default().to_owned()
}

/// Per model: places, needs at first, needs after one widening, template named (the unit test's rows).
type NeedSets = (BTreeSet<String>, BTreeSet<String>, BTreeSet<String>, BTreeSet<String>);

/// Stages 3-N and 3-T, read from the kept facts of the unit test and of every v3 run: `NEEDS.md` (no. 7: needs per
/// place after the scan and after one widening; the share that names the template) and `TEMPLATE.md` (no. 9: the
/// template on real jobs; generations to settle; s).
fn derived(cfg: &Config, rows: &[Value]) -> Res<()> {
    let unit = jsonl(&cfg.out("unit/rows.jsonl"));
    let mut md = String::from(
        "# Kit v3, stage 3-N: needs (section 11, no. 7)\n\nMade by `kit3 pair report` from the unit test's rows (`unit/rows.jsonl`) and the v3 runs' kept facts (`runs/*/*/facts.jsonl`). A need is a worker's answer \"I need X\" (text it was not shown); one widening adds the exact text of the names it asked for and asks again (sentence 10). A template need is \"the template is silent here\", from the worker or from the program's check of its change (`3-silent`).\n\n## The unit test (one request per place; the template made from the real commit)\n\n| model | places | need at first | still need after one widening | name the template |\n|---|---|---|---|---|\n",
    );
    let mut by_model: BTreeMap<String, NeedSets> = BTreeMap::new();
    for r in unit.iter().filter(|r| st(r, "arm").starts_with("one")) {
        let key = format!("{}|{}", st(r, "job"), st(r, "place"));
        let e = by_model.entry(st(r, "model")).or_default();
        e.0.insert(key.clone());
        let attempt = r.get("attempt").and_then(Value::as_u64).unwrap_or(0);
        match st(r, "answer").as_str() {
            "need" if st(r, "arm") == "one" && attempt == 1 => {
                e.1.insert(key);
            }
            "need" if st(r, "arm") == "one-widened" => {
                e.2.insert(key);
            }
            "template" => {
                e.3.insert(key);
            }
            _ => {}
        }
    }
    let mut unit_tpl = (0usize, 0usize);
    for (m, (all, n1, n2, t)) in &by_model {
        md.push_str(&format!("| {m} | {} | {} ({}) | {} ({}) | {} ({}) |\n", all.len(), n1.len(), pct(n1.len(), all.len()), n2.len(), pct(n2.len(), all.len()), t.len(), pct(t.len(), all.len())));
        unit_tpl = (unit_tpl.0.saturating_add(t.len()), unit_tpl.1.saturating_add(all.len()));
    }
    md.push_str("\n## The v3 runs (the template written by the head)\n\n| job | run | places written | need at first | still need after one widening | name the template | left |\n|---|---|---|---|---|---|---|\n");
    let mut tpl = String::from(
        "# Kit v3, stage 3-T: the template on real jobs (section 11, no. 9)\n\nMade by `kit3 pair report` from each v3 run's kept facts. The head (Fable) writes the template from the request and the places the scan found; a program checks it (every name resolves; new and changed signatures build as stubs against their users) and sends errors back, three tries at most (`3-head-tries`). A generation is one closed round of every place against one snapshot; a template need or a failing whole check makes the next one, three at most. s is the share of the run's time spent in parts that run alone (the scan, the head, the whole checks, the hand-back).\n\n| job | run | scan: candidates, yes | head tries | entries | places | dropped | stub-check problems | generations | template needs | whole checks | passed | s (time) | minutes |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    let (mut places_all, mut places_tpl) = (0usize, 0usize);
    let mut settled = (0usize, 0usize);
    let mut s_by_job: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut v3rows: Vec<&Value> = rows.iter().filter(|r| r.get("arm").and_then(Value::as_str) == Some("v3") && r.get("pipeline").is_some()).collect();
    v3rows.sort_by_key(|r| (st(r, "job"), r.get("run").and_then(Value::as_u64).unwrap_or(0)));
    for r in v3rows {
        let p = r.get("pipeline").cloned().unwrap_or_default();
        let (tag, job) = (st(&p, "tag"), st(&p, "job"));
        let facts = jsonl(&cfg.out(&format!("runs/{tag}/{job}/facts.jsonl")));
        let mut written: BTreeSet<String> = BTreeSet::new();
        let (mut n1, mut n2, mut tn) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        let mut candidates = 0usize;
        for x in facts.iter().filter(|x| st(x, "kind") == "request") {
            match st(x, "role").as_str() {
                "scan" if x.get("pass").and_then(Value::as_u64) == Some(1) => candidates = candidates.saturating_add(1),
                "write" => {
                    let place = st(x, "place");
                    written.insert(place.clone());
                    let try_n = x.get("try").and_then(Value::as_u64).unwrap_or(1);
                    match st(x, "answer").as_str() {
                        "need" if try_n == 1 && !n1.contains(&place) => {
                            n1.insert(place);
                        }
                        "need" => {
                            n2.insert(place);
                        }
                        "template" => {
                            tn.insert(place);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        let run_n = r.get("run").cloned().unwrap_or(Value::Null);
        let left = p.get("places_left").and_then(Value::as_array).map_or(0, Vec::len);
        md.push_str(&format!("| {job} | {run_n} | {} | {} | {} | {} | {left} |\n", written.len(), n1.len(), n2.len(), tn.len()));
        places_all = places_all.saturating_add(written.len());
        places_tpl = places_tpl.saturating_add(tn.len());
        let tfacts: Vec<&Value> = facts.iter().filter(|x| st(x, "kind") == "template").collect();
        let last_t = tfacts.last().map(|x| (*x).clone()).unwrap_or_default();
        let problems: usize = tfacts.iter().map(|x| x.get("problems").and_then(Value::as_array).map_or(0, Vec::len)).sum();
        let yes = facts.iter().find(|x| st(x, "kind") == "scan").and_then(|x| x.get("yes")).and_then(Value::as_array).map_or(0, Vec::len);
        let wholes = facts.iter().filter(|x| st(x, "kind") == "whole check").count();
        let ok = p.get("ok").and_then(Value::as_bool) == Some(true);
        let gens = p.get("generations").and_then(Value::as_u64).unwrap_or(0);
        let s_t = p.get("s_time").and_then(Value::as_f64).unwrap_or(0.0);
        settled = (settled.0.saturating_add(usize::from(ok)), settled.1.saturating_add(1));
        s_by_job.entry(job.clone()).or_default().push(s_t);
        let g = |k: &str| last_t.get(k).cloned().unwrap_or(Value::Null);
        tpl.push_str(&format!(
            "| {job} | {run_n} | {candidates}, {yes} | {} | {} | {} | {} | {problems} | {gens} | {} | {wholes} | {} | {s_t:.2} | {:.1} |\n",
            tfacts.len(),
            g("entries"),
            g("places"),
            g("drop"),
            p.get("template_needs").cloned().unwrap_or(Value::Null),
            if ok { "yes" } else { "no" },
            f(p.get("ms").and_then(Value::as_u64).unwrap_or(0)) / 60_000.0,
        ));
    }
    let crossed7 = if places_all == 0 { "No v3 runs yet." } else if places_tpl.saturating_mul(2) > places_all { "**The line is crossed.**" } else { "The line is not crossed." };
    md.push_str(&format!(
        "\n## The design's line for no. 7\n\n\"After 7 and 9, most places send the template back\" (`3-verdict-rule`: more than half the places written in the v3 runs). v3 runs: {places_tpl} of {places_all} places ({}); the unit test: {} of {} places by model ({}). {crossed7}\n",
        pct(places_tpl, places_all),
        unit_tpl.0,
        unit_tpl.1,
        pct(unit_tpl.0, unit_tpl.1),
    ));
    let high_s = s_by_job
        .values()
        .filter(|v| {
            let mut v: Vec<f64> = (*v).clone();
            v.sort_by(f64::total_cmp);
            v.get(v.len().checked_div(2).unwrap_or(0)).copied().unwrap_or(0.0) > 0.5
        })
        .count();
    let crossed_g = if settled.1 == 0 { "" } else if settled.0.saturating_mul(2) < settled.1 { "**The line is crossed.**" } else { "The line is not crossed." };
    let crossed_s = if s_by_job.is_empty() { "" } else if high_s.saturating_mul(2) > s_by_job.len() { "**The line is crossed: at most twice as fast.**" } else { "The line is not crossed." };
    tpl.push_str(&format!(
        "\n## The design's lines for no. 9\n\n- \"Generations do not settle within three\" (`3-verdict-rule`: most v3 runs end without a passing whole check): {} of {} runs passed. {crossed_g}\n- \"s above a half on most jobs\" (median of each job's runs): {high_s} of {} jobs. {crossed_s}\n",
        settled.0,
        settled.1,
        s_by_job.len(),
    ));
    write(&cfg.out("NEEDS.md"), &md)?;
    write(&cfg.out("TEMPLATE.md"), &tpl)?;
    Ok(())
}


/// How many places the scan answered yes to, from the run's kept facts.
fn scan_yes(cfg: &Config, p: &Value) -> usize {
    let (Some(tag), Some(job)) = (p.get("tag").and_then(Value::as_str), p.get("job").and_then(Value::as_str)) else { return 0 };
    jsonl(&cfg.out(&format!("runs/{tag}/{job}/facts.jsonl"))).iter().find(|x| x.get("kind").and_then(Value::as_str) == Some("scan")).and_then(|x| x.get("yes")).and_then(Value::as_array).map_or(0, Vec::len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_row_takes_its_runs_place_in_order() {
        let rows = vec![
            json!({"job": "f2", "arm": "v3", "run": 1, "error": "cp failed"}),
            json!({"job": "f2", "arm": "stock", "run": 1}),
            json!({"job": "f2", "arm": "v3", "run": 1, "mended": "cp failed"}),
            json!({"job": "f2", "arm": "v3", "run": 2}),
        ];
        let out = last_per_run(rows);
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].get("mended").and_then(Value::as_str), Some("cp failed"));
        assert_eq!(out[1].get("arm").and_then(Value::as_str), Some("stock"));
    }
}
