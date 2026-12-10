//! 2-S1, the jobs: each candidate Go commit from `kit2 gocommits` checked as step 1's S2 checked its site, so that
//! the owner can pick the jobs (2-OD1, 2-OD2) knowing which places are usable.
//!
//! Per candidate: the commit's tree is exported (no `.git`) to a scratch folder; Fomi's checks run there with no
//! download allowed (`GOPROXY=off`); then each place alone is set back to the parent's body and the checks run again.
//! Step 1's suitability rule: the checks pass at the commit, fail with the place set back, and the signatures the
//! place uses cut cleanly. Because Fomi's package tests can already fail at a commit, a second view is reported beside
//! it (a recommendation for the owner, not applied): tests that fail at the commit itself are left out, so a set-back
//! counts as failing only on a build or vet failure or on a test that passed at the commit.
//!
//! Nothing is written to the repository; it is read with `git show`, `git diff` and `git archive`.

use crate::check::{Step, run_one};
use crate::commits::Place;
use crate::git;
use crate::go::{self, Go};
use crate::rs::{How, Item, Kind};
use crate::util::{Res, cmd, now, opt, read, read_json, write};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The checks of one state of the package: the steps in §4.7 order up to the first failure, and the tests that
/// failed.
struct Checked {
    steps: Vec<Step>,
    failing_tests: BTreeSet<String>,
}

impl Checked {
    /// The first step that failed.
    fn failed_at(&self) -> Option<&str> {
        self.steps.iter().find(|s| !s.ok).map(|s| s.name.as_str())
    }

    /// Every step passed except, at most, the test step with test failures only (no build failure).
    fn builds(&self) -> bool {
        self.steps.iter().all(|s| s.ok || (s.name == "test" && !self.failing_tests.is_empty()))
    }

    /// The record kept.
    fn json(&self) -> Value {
        json!({
            "steps": self.steps.iter().map(|s| json!({"name": s.name, "ms": s.ms, "ok": s.ok, "brief": s.brief})).collect::<Vec<_>>(),
            "failing_tests": self.failing_tests,
        })
    }
}

/// The environment every Go check gets: a few basics, and Go set so that nothing is downloaded, `go.mod` is never
/// edited, the local toolchain is used, and builds share one cache in the work folder.
fn env(work: &Path) -> Vec<(String, String)> {
    let mut e: Vec<(String, String)> = ["HOME", "USER", "LOGNAME", "PATH", "TMPDIR", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok().map(|v| ((*k).to_owned(), v)))
        .collect();
    for (k, v) in [
        ("GOPROXY", "off"),
        ("GOFLAGS", "-mod=readonly"),
        ("GOTOOLCHAIN", "local"),
        ("GOWORK", "off"),
    ] {
        e.push((k.to_owned(), v.to_owned()));
    }
    e.push(("GOCACHE".to_owned(), work.join("gocache").to_string_lossy().into_owned()));
    e
}

/// The folder holding the `go.mod` nearest above `pkg` in `tree`, as a path from the tree's root.
fn module_root(tree: &Path, pkg: &str) -> Option<String> {
    Path::new(pkg)
        .ancestors()
        .find(|a| tree.join(a).join("go.mod").is_file())
        .map(|a| a.to_string_lossy().into_owned())
}

/// Runs the package's checks in `tree`, in §4.7 order (syntax, format, build and types, tests), each ended at
/// `deadline`. `files` are the changed files, from the module root.
fn run_checks(tree: &Path, module: &str, pkg_rel: &str, files: &[String], env: &[(String, String)], work: &Path, deadline: u64) -> Res<Checked> {
    let cwd = tree.join(module);
    let out = work.join("check-out.txt");
    let mut fmt_cmd = vec![
        "sh".to_owned(),
        "-c".to_owned(),
        "out=$(gofmt -l \"$@\") || exit 1; [ -z \"$out\" ] || { echo \"not gofmt-formatted:\"; echo \"$out\"; exit 1; }".to_owned(),
        "format".to_owned(),
    ];
    fmt_cmd.extend(files.iter().cloned());
    let mut syntax_cmd = vec!["gofmt".to_owned(), "-e".to_owned(), "-l".to_owned()];
    syntax_cmd.extend(files.iter().cloned());
    let target = format!("./{pkg_rel}");
    let plan: Vec<(&str, Vec<String>)> = vec![
        ("syntax", syntax_cmd),
        ("format", fmt_cmd),
        ("vet", vec!["go".into(), "vet".into(), target.clone()]),
        ("test", vec!["go".into(), "test".into(), "-count=1".into(), "-timeout".into(), "10m".into(), target]),
    ];
    let mut steps = Vec::new();
    let mut failing_tests = BTreeSet::new();
    for (name, argv) in plan {
        let step = run_one(name, &argv, &cwd, env, deadline, &out)?;
        if name == "test" && !step.ok {
            let text = read(&out).unwrap_or_default();
            failing_tests = text
                .lines()
                .filter_map(|l| l.trim_start().strip_prefix("--- FAIL: "))
                .filter_map(|l| l.split_whitespace().next())
                .map(str::to_owned)
                .collect();
        }
        let ok = step.ok;
        steps.push(step);
        if !ok {
            break;
        }
    }
    Ok(Checked { steps, failing_tests })
}

/// `text` with the byte range `a..z` replaced by `with`.
fn splice(text: &str, a: usize, z: usize, with: &str) -> String {
    format!(
        "{}{with}{}",
        text.get(..a).unwrap_or_default(),
        text.get(z..).unwrap_or_default()
    )
}

/// The function a place names, in `src`.
fn find_fn(go: &Go, src: &str, p: &Place) -> Option<Item> {
    go.items(src)
        .into_iter()
        .find(|i| i.kind == Kind::Fn && go::qual(i) == p.qual)
}

/// One package-level definition: file, item, and the file's text.
struct Def {
    file: String,
    item: Item,
}

/// How a name the place uses resolved: skipped, one definition, or several.
enum Found {
    Skip,
    One(usize),
    Many(Vec<usize>),
}

/// A definition's signature, checked (detail 3): it balances, and the file re-read at its lines starts with exactly the
/// cut text. `Err` says why not.
fn cut<'a>(d: &Def, text: &'a str) -> Result<&'a str, String> {
    let sig = d.item.signature(text);
    let reread = text
        .lines()
        .skip(d.item.line.saturating_sub(1))
        .take(d.item.signature_last_line().saturating_add(1).saturating_sub(d.item.line))
        .collect::<Vec<_>>()
        .join("\n");
    if !d.item.balanced || sig.is_empty() {
        Err(format!("{}:{} `{}` does not cut cleanly alone", d.file, d.item.line, go::qual(&d.item)))
    } else if !reread.starts_with(sig) {
        Err(format!("{}:{} `{}` differs when read again", d.file, d.item.line, go::qual(&d.item)))
    } else {
        Ok(sig)
    }
}

/// The signatures a place uses, cut and re-read (detail 3); the reasons any is ambiguous; and, apart, the method
/// names with several definitions (ambiguous by step 1's rule; under Rec B every definition is shown instead).
fn signatures(go: &Go, defs: &[Def], src: &BTreeMap<String, String>, place: &Item, place_text: &str) -> (Vec<Value>, Vec<String>, Vec<String>) {
    let mut sigs = Vec::new();
    let mut ambiguous = Vec::new();
    let mut many: Vec<String> = Vec::new();
    let mut seen: BTreeSet<usize> = BTreeSet::new();
    let pick = |v: Vec<usize>| match v.len() {
        0 => Found::Skip,
        1 => v.first().map_or(Found::Skip, |&i| Found::One(i)),
        _ => Found::Many(v),
    };
    for u in go.uses(place_text) {
        let n = u.name.as_str();
        let found = match u.how {
            How::Field => Found::Skip,
            How::Method => {
                let all: Vec<usize> = (0..defs.len())
                    .filter(|&i| defs.get(i).is_some_and(|d| d.item.kind == Kind::Fn && d.item.owner.is_some() && d.item.name == n))
                    .collect();
                let mine: Vec<usize> = all
                    .iter()
                    .copied()
                    .filter(|&i| defs.get(i).is_some_and(|d| d.item.owner.is_some() && d.item.owner == place.owner))
                    .collect();
                if mine.len() == 1 { pick(mine) } else { pick(all) }
            }
            _ => pick(
                (0..defs.len())
                    .filter(|&i| defs.get(i).is_some_and(|d| d.item.owner.is_none() && d.item.name == n && n != "init"))
                    .collect(),
            ),
        };
        match found {
            Found::Skip => {}
            Found::One(i) => {
                let Some(d) = defs.get(i) else { continue };
                let is_self = d.item.kind == Kind::Fn && go::qual(&d.item) == go::qual(place);
                if is_self || !seen.insert(i) {
                    continue;
                }
                let text = src.get(&d.file).map(String::as_str).unwrap_or_default();
                match cut(d, text) {
                    Ok(sig) => sigs.push(json!({"file": d.file, "line": d.item.line, "item": format!("{} {}", go::word(d.item.kind), go::qual(&d.item)), "signature": sig})),
                    Err(why) => ambiguous.push(why),
                }
            }
            Found::Many(is) => {
                let wheres: Vec<String> = is
                    .iter()
                    .filter_map(|&i| defs.get(i))
                    .map(|d| format!("{}:{} `{}`", d.file, d.item.line, go::qual(&d.item)))
                    .collect();
                let line = format!("`{n}` ({:?}) has {} definitions: {}", u.how, is.len(), wheres.join(", "));
                if u.how != How::Method {
                    if !ambiguous.contains(&line) {
                        ambiguous.push(line);
                    }
                    continue;
                }
                // Rec B: a method name defined on several types; every definition is cut, to be shown together.
                if many.contains(&line) {
                    continue;
                }
                many.push(line);
                for &i in &is {
                    let Some(d) = defs.get(i) else { continue };
                    if !seen.insert(i) {
                        continue;
                    }
                    let text = src.get(&d.file).map(String::as_str).unwrap_or_default();
                    match cut(d, text) {
                        Ok(sig) => sigs.push(json!({"file": d.file, "line": d.item.line, "item": format!("{} {}", go::word(d.item.kind), go::qual(&d.item)), "signature": sig, "one_of_several": n})),
                        Err(why) => ambiguous.push(why),
                    }
                }
            }
        }
    }
    (sigs, ambiguous, many)
}

/// One candidate checked; its record.
fn job(go: &Go, repo: &Path, work: &Path, cand: &Value) -> Res<Value> {
    let s = |k: &str| cand.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
    let (commit, pkg) = (s("commit"), s("package"));
    let parent = format!("{commit}^");
    let short = commit.get(..9).unwrap_or_default().to_owned();
    let site = go::analyse(go, repo, &parent, &commit, &pkg)?;
    let dir = work.join("jobs").join(&short);
    let tree = dir.join("tree");
    if !tree.exists() {
        std::fs::create_dir_all(&tree).map_err(|e| e.to_string())?;
        cmd(
            "sh",
            &["-c", "git -C \"$1\" archive \"$2\" | tar -x -C \"$3\"", "export", &repo.to_string_lossy(), &commit, &tree.to_string_lossy()],
            None,
        )?;
    }
    let module = module_root(&tree, &pkg).ok_or_else(|| format!("{short}: no go.mod above {pkg}"))?;
    let from_module = |f: &str| {
        Path::new(f)
            .strip_prefix(&module)
            .map_or_else(|_| f.to_owned(), |p| p.to_string_lossy().into_owned())
    };
    let pkg_rel = from_module(&pkg);
    let changed: BTreeSet<String> = site
        .joins
        .iter()
        .map(|j| j.file.clone())
        .chain(site.places.iter().map(|p| p.file.clone()))
        .collect();
    let changed_rel: Vec<String> = changed.iter().map(|f| from_module(f)).collect();
    let env = env(work);
    let deadline = || now().saturating_add(1_200_000);

    // Set-back texts: per place alone, and per file with every place set back (the fixed folder's state).
    let mut commit_text: BTreeMap<String, String> = BTreeMap::new();
    let mut fixed_text: BTreeMap<String, String> = BTreeMap::new();
    let mut alone: Vec<(Place, String, Option<Item>)> = Vec::new();
    let mut by_file: BTreeMap<String, Vec<(usize, usize, String)>> = BTreeMap::new();
    for p in &site.places {
        let c = git::show(repo, &commit, &p.file).unwrap_or_default();
        let pt = git::show(repo, &parent, &p.file).unwrap_or_default();
        let (Some(ic), Some(ip)) = (find_fn(go, &c, p), find_fn(go, &pt, p)) else {
            alone.push((p.clone(), String::new(), None));
            continue;
        };
        let (a, z) = (ic.head_end.saturating_sub(1), ic.end);
        let body = ip.body_of(&pt).to_owned();
        alone.push((p.clone(), splice(&c, a, z, &body), Some(ic)));
        by_file.entry(p.file.clone()).or_default().push((a, z, body));
        commit_text.insert(p.file.clone(), c);
    }
    for (file, mut cuts) in by_file {
        let mut t = commit_text.get(&file).cloned().unwrap_or_default();
        cuts.sort_by_key(|(a, _, _)| std::cmp::Reverse(*a));
        for (a, z, body) in cuts {
            t = splice(&t, a, z, &body);
        }
        fixed_text.insert(file, t);
    }

    // The package as the fixed folder would hold it, for the signatures.
    let mut src: BTreeMap<String, String> = BTreeMap::new();
    for e in std::fs::read_dir(tree.join(&pkg)).map_err(|e| e.to_string())?.filter_map(Result::ok) {
        let name = e.file_name().to_string_lossy().into_owned();
        let file = format!("{pkg}/{name}");
        if go::in_package(&file, &pkg) {
            let text = fixed_text.get(&file).cloned().map_or_else(|| read(&e.path()), Ok)?;
            src.insert(file, text);
        }
    }
    let defs: Vec<Def> = src
        .iter()
        .flat_map(|(f, t)| go.items(t).into_iter().map(|item| Def { file: f.clone(), item }))
        .collect();

    // Checks at the commit, then with each place alone set back.
    let base = run_checks(&tree, &module, &pkg_rel, &changed_rel, &env, work, deadline())?;
    let strict_base = base.failed_at().is_none();
    let relaxed_base = base.builds();
    let mut rows = Vec::new();
    for (p, text, ic) in &alone {
        if !relaxed_base {
            // Unusable under every rule; the set-back runs are skipped to save time.
            rows.push(json!({"place": p.qual, "file": p.file, "suitable": false, "why_not": "the package does not build at the commit"}));
            continue;
        }
        let Some(ic) = ic else {
            rows.push(json!({"place": p.qual, "file": p.file, "suitable": false, "why_not": "not found at the commit or in the parent"}));
            continue;
        };
        let path = tree.join(&p.file);
        let original = read(&path)?;
        write(&path, text)?;
        let run = run_checks(&tree, &module, &pkg_rel, &changed_rel, &env, work, deadline());
        write(&path, &original)?;
        let run = run?;
        let ftext = fixed_text.get(&p.file).cloned().unwrap_or_default();
        let fixed_item = find_fn(go, &ftext, p);
        let (sigs, amb, many) = fixed_item.as_ref().map_or_else(
            || (Vec::new(), vec!["the place is not found in the fixed text".to_owned()], Vec::new()),
            |fi| signatures(go, &defs, &src, fi, fi.text(&ftext)),
        );
        let new_failures: BTreeSet<&String> = run.failing_tests.difference(&base.failing_tests).collect();
        // Step 1's rule (S); Rec A: tests failing at the commit left out; Rec B: a method name with several
        // definitions shown with all of them; and both (AB).
        let checks_s = strict_base && run.failed_at().is_some();
        let checks_a = relaxed_base && (!run.builds() || !new_failures.is_empty());
        let clear_s = amb.is_empty() && many.is_empty();
        let clear_b = amb.is_empty();
        let why = |base_ok: bool, fails: bool, clear: bool| {
            if !base_ok {
                "the checks fail at the commit"
            } else if !fails {
                "the checks pass with the place set back"
            } else if !clear {
                "signature extraction ambiguous"
            } else {
                ""
            }
        };
        rows.push(json!({
            "place": p.qual, "file": p.file, "line_commit": ic.line, "uses_joins": p.mentions,
            "set_back_fails_at": run.failed_at(), "new_failing_tests": new_failures,
            "feedback_when_set_back": run.steps.iter().find(|s| !s.ok).map(|s| s.brief.clone()),
            "signatures": sigs, "ambiguous": amb, "method_several_definitions": many,
            "suitable": checks_s && clear_s, "why_not": why(strict_base, checks_s, clear_s),
            "suitable_a": checks_a && clear_s, "why_not_a": why(relaxed_base, checks_a, clear_s),
            "suitable_b": checks_s && clear_b, "why_not_b": why(strict_base, checks_s, clear_b),
            "suitable_ab": checks_a && clear_b, "why_not_ab": why(relaxed_base, checks_a, clear_b),
        }));
    }
    let count = |k: &str| rows.iter().filter(|r| r.get(k).and_then(Value::as_bool) == Some(true)).count();
    Ok(json!({
        "commit": commit, "subject": s("subject"), "package": pkg, "module": module,
        "joins": site.joins.iter().map(|j| json!({"kind": go::word(j.kind), "qual": j.qual, "file": j.file, "line": j.line, "new": j.new})).collect::<Vec<_>>(),
        "notes": site.notes,
        "baseline": base.json(), "baseline_passes": strict_base, "baseline_builds": relaxed_base,
        "places": rows, "suitable": count("suitable"), "suitable_a": count("suitable_a"),
        "suitable_b": count("suitable_b"), "suitable_ab": count("suitable_ab"),
        "tree": tree,
    }))
}

/// `kit2 gojobs --repo <dir> --candidates <gocommits.json> --work <dir> --out <step2 folder> [--min-places <n>]
/// [--commits <id,id>]`: checks the candidates with at least `n` places (or the commits named) and writes
/// `S1-jobs.md` and `site/jobs.json` under `--out`.
pub fn main(args: &[String]) -> Res<String> {
    let repo = PathBuf::from(opt(args, "--repo").ok_or("--repo is required")?);
    let work = PathBuf::from(opt(args, "--work").ok_or("--work is required")?);
    let out = PathBuf::from(opt(args, "--out").ok_or("--out is required")?);
    let cands = read_json(Path::new(opt(args, "--candidates").ok_or("--candidates is required")?))?;
    let min: usize = opt(args, "--min-places").map_or(Ok(2), str::parse).map_err(|e| format!("--min-places: {e}"))?;
    let only: Vec<&str> = opt(args, "--commits").map(|c| c.split(',').collect()).unwrap_or_default();
    let go = Go::new()?;
    let mut jobs = Vec::new();
    for c in cands.as_array().ok_or("candidates: not a list")? {
        let id = c.get("commit").and_then(Value::as_str).unwrap_or_default();
        let n = c.get("places").and_then(Value::as_array).map_or(0, Vec::len);
        let wanted = if only.is_empty() { n >= min } else { only.iter().any(|o| id.starts_with(o)) };
        if !wanted {
            continue;
        }
        let rec = job(&go, &repo, &work, c).unwrap_or_else(|e| json!({"commit": id, "error": e}));
        crate::util::append_jsonl(&work.join("jobs.progress.jsonl"), &rec)?;
        jobs.push(rec);
    }
    write(&out.join("site/jobs.json"), &serde_json::to_string_pretty(&jobs).map_err(|e| e.to_string())?)?;
    let md = report(&jobs);
    write(&out.join("S1-jobs.md"), &md)?;
    Ok(md)
}

/// The 2-S1 stop's table.
fn report(jobs: &[Value]) -> String {
    let mut md = String::from(
        "# 2-S1 stop: candidate jobs from fomi-backend, checked\n\n\
         Each candidate's tree was exported at the commit and Fomi's checks run there with no download allowed: `gofmt -e`\n\
         and `gofmt -l` on the changed files, `go vet` and `go test -count=1 -timeout 10m` for the package. Then each place\n\
         alone was set back to the parent's body and the checks run again.\n\n\
         Suitable places per candidate, under four rules:\n\n\
         - **S, step 1's rule:** the checks pass at the commit, fail with the place set back, and every signature the\n  place uses cuts cleanly with one definition per name.\n\
         - **A (Rec, not applied):** as S, but a test that already fails at the commit counts neither way.\n\
         - **B (Rec, not applied):** as S, but a method name with several definitions in the package is shown with all of\n  them instead of being ambiguous.\n\
         - **AB:** both recommendations.\n\n\
         | commit | subject | package | joins | places | checks at the commit | S | A | B | AB |\n|---|---|---|---|---|---|---|---|---|---|\n",
    );
    for j in jobs {
        let s = |k: &str| j.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        if let Some(e) = j.get("error").and_then(Value::as_str) {
            md.push_str(&format!("| {} | error: {} | | | | | | | | |\n", s("commit").get(..9).unwrap_or_default(), e.replace('|', "/")));
            continue;
        }
        let len = |k: &str| j.get(k).and_then(Value::as_array).map_or(0, Vec::len);
        let base = if j.get("baseline_passes").and_then(Value::as_bool) == Some(true) {
            "pass".to_owned()
        } else {
            let failing = j.pointer("/baseline/failing_tests").and_then(Value::as_array).map_or(0, Vec::len);
            let at = j
                .pointer("/baseline/steps")
                .and_then(Value::as_array)
                .and_then(|a| a.iter().find(|x| x.get("ok").and_then(Value::as_bool) == Some(false)))
                .and_then(|x| x.get("name").and_then(Value::as_str))
                .unwrap_or("?")
                .to_owned();
            if at == "test" && failing > 0 { format!("{failing} tests fail") } else { format!("fails at {at}") }
        };
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {base} | {} | {} | {} | {} |\n",
            s("commit").get(..9).unwrap_or_default(),
            s("subject").replace('|', "/"),
            s("package"),
            len("joins"),
            len("places"),
            j.get("suitable").and_then(Value::as_u64).unwrap_or_default(),
            j.get("suitable_a").and_then(Value::as_u64).unwrap_or_default(),
            j.get("suitable_b").and_then(Value::as_u64).unwrap_or_default(),
            j.get("suitable_ab").and_then(Value::as_u64).unwrap_or_default(),
        ));
    }
    md.push_str("\nPer place (set-back result, signatures, ambiguity) and every extracted signature: `step2/site/jobs.json`.\n");
    md
}
