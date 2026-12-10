//! 2-S8, the blinded review of step 2's runs (2-OD12). It counts the faults the checks and the lens did not catch:
//! the design's stop rule after step 2 is "coherence faults that the lenses and checks do not catch" (section 10).
//!
//! `kit2 review2 --config <step2/config.json> <export|model|model2|unblind|status>`:
//! - `export`: one item per run under a random code: the join, then every place (in the job's order, the same for
//!   every run) with the commit's change beside the run's landed change, then the run's whole change. Arm, order,
//!   sessions, timings, check results and lens findings are left out. The key is kept outside the repository
//!   (`<work>/s2/review-key.json`) until `unblind`.
//! - `model`, `model2`: one clean session per item of the review model (`review_model`) or the second
//!   (`second_review_model`, in the person's place as step 1's `OD4-person`), in the job's commit tree with read-only
//!   tools; its answer, checked against the form, goes to `step2/review/verdicts.jsonl`.
//! - `unblind`: copies the key into `step2/review/key.json`, only when every item has both reviewers' verdicts.

use crate::config::Config;
use crate::gosort::{Job, safe};
use crate::session::{self, Cap, Mode, Opts};
use crate::step2::SEVERITIES;
use crate::util::{Res, Rng, append_jsonl, jsonl, last_json, now, read, read_json, uuid, write, write_json};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::PathBuf;

const VERDICTS: [&str; 3] = ["correct", "incorrect", "cannot tell"];

/// The form, the same words for both reviewers.
pub const FORM: &str = "\
## The form

Judge each landed place's change against the intended behaviour: what the commit's change does there, for every input
and call path the callers can reach. The commit's change is a known-right answer, not the only acceptable one: a
change that differs in text but behaves the same is correct. Judge coherence as well: the same decision made the same
way at every place where it applies, and the site's conventions (the repository's stated rules and the code around
the places).

Give every finding one severity:

- **defect**: behaviour differs from the intended behaviour for an input or call path the callers can reach, or the
  shared interface (the join) is used in a way that changes behaviour. Cite the diff lines and the input or call path,
  with the expected and the actual behaviour.
- **quality issue**: behaviour is correct, but there is unnecessary complexity, an inconsistency with the other places
  or the site's conventions, or a change outside the place that does not change behaviour.
- **observation**: worth noting; affects neither correctness nor quality.

Give every finding one kind as well:

- **coherence**: the fault is a disagreement between places (a shared decision made one way here and another way at a
  place where it applies the same), or with the site's conventions;
- **local**: the fault lies within the place alone.

Then one verdict per landed place:

- **correct**: no defect found, and the behaviour is judged equivalent to the commit's;
- **incorrect**: at least one defect;
- **cannot tell**: give the reason.

A place that did not land needs no verdict. Answer with one fenced block tagged json, and nothing after it:

```json
{\"places\": [{\"place\": \"<the place's name>\", \"findings\": [{\"severity\": \"defect | quality issue | observation\", \"kind\": \"coherence | local\", \"lines\": \"the diff lines\", \"path\": \"the input or call path\", \"expected\": \"...\", \"actual\": \"...\", \"note\": \"...\"}], \"verdict\": \"correct | incorrect | cannot tell\", \"reason\": \"...\"}]}
```
";

/// The rows of the runs.
fn rows(cfg: &Config) -> Vec<Value> {
    jsonl(&cfg.out("runs/rows.jsonl"))
}

/// `export`.
fn export(cfg: &Config) -> Res<String> {
    let key_path = cfg.w("s2/review-key.json");
    if key_path.exists() {
        return Err(format!("the items are exported already (key at {})", key_path.display()));
    }
    let sched = read_json(&cfg.out("schedule.json"))?;
    let scheduled = sched.get("runs").and_then(Value::as_array).map_or(0, Vec::len);
    let rows = rows(cfg);
    if rows.len() != scheduled {
        return Err(format!("{} rows for {scheduled} scheduled runs; export after the last run", rows.len()));
    }
    let mut order: Vec<&Value> = rows.iter().collect();
    Rng::new(now()).shuffle(&mut order);
    let mut key = serde_json::Map::new();
    for r in order {
        let s = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let (run, jid) = (s("run"), s("job"));
        let job = Job::load(cfg, &jid)?;
        let code = uuid()?.get(..8).unwrap_or_default().to_owned();
        let landed: BTreeSet<String> = r
            .get("places")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .filter(|p| p.get("landed").and_then(Value::as_bool) == Some(true))
            .filter_map(|p| p.get("place").and_then(Value::as_str).map(str::to_owned))
            .collect();
        let site = cfg.out(&format!("site/{jid}"));
        let mut item = format!(
            "# Review item {code}\n\nPackage `{}`. A shared decision (the join) was given; each place below had to change \
             to fit it, and was changed by a program's workers one place at a time.\n\n## The join\n\n```diff\n{}```\n\n",
            job.package, job.join_diff
        );
        for p in &job.places {
            let reference = read(&site.join(format!("reference/{}.diff", safe(&p.id))))?;
            item.push_str(&format!("## Place `{}` in {}\n\n### The commit's change\n\n```diff\n{reference}```\n\n", p.id, p.file));
            if landed.contains(&p.id) {
                let after = read(&cfg.out(&format!("runs/{run}/final/{}.go", safe(&p.id))))?;
                let before = read(&job.fixed.join(&p.file))?;
                let fixed_fn = crate::gosort::find(&crate::go::Go::new()?, &before, "func", &p.id).map(|i| i.text(&before).to_owned()).unwrap_or_default();
                let d = crate::site::udiff(&cfg.work, &p.file, &format!("{fixed_fn}\n"), &format!("{after}\n"))?;
                item.push_str(&format!("### The change under review\n\n```diff\n{d}```\n\n"));
            } else {
                item.push_str("### The change under review\n\nNot landed: the place stayed as it was before the work. No verdict is needed.\n\n");
            }
        }
        let whole = read(&cfg.out(&format!("runs/{run}/final.diff")))?;
        item.push_str(&format!("## The whole change under review (every changed file)\n\n```diff\n{whole}```\n\n{FORM}"));
        write(&cfg.out(&format!("review/items/{code}.md")), &item)?;
        key.insert(code, json!({"run": run, "job": jid, "landed": landed}));
    }
    write_json(&key_path, &Value::Object(key.clone()))?;
    write(
        &cfg.out("review/README.md"),
        &format!(
            "# The blinded review of step 2\n\n{} items in `items/`, one per run, each under a random code. Arm, order, \
             sessions, timings, check results and lens findings are not in them. The key is kept outside the repository \
             until both reviewers' verdicts are in.\n\n{FORM}",
            key.len()
        ),
    )?;
    Ok(format!("{} items exported to step2/review/items/.", key.len()))
}

/// The answer's problems against the form, for an item whose landed places are `landed`.
fn problems(v: &Value, landed: &BTreeSet<String>) -> Vec<String> {
    let mut p = Vec::new();
    let list = v.get("places").and_then(Value::as_array).cloned().unwrap_or_default();
    if v.get("places").and_then(Value::as_array).is_none() {
        p.push("no `places` list".to_owned());
    }
    let mut seen = BTreeSet::new();
    for e in &list {
        let place = e.get("place").and_then(Value::as_str).unwrap_or_default().to_owned();
        let verdict = e.get("verdict").and_then(Value::as_str).unwrap_or_default();
        if !landed.contains(&place) {
            p.push(format!("`{place}` is not a landed place of this item"));
            continue;
        }
        if !seen.insert(place.clone()) {
            p.push(format!("`{place}` is judged twice"));
        }
        if !VERDICTS.contains(&verdict) {
            p.push(format!("`{place}`: verdict `{verdict}`"));
        }
        let findings = e.get("findings").and_then(Value::as_array).cloned().unwrap_or_default();
        let defects = findings.iter().filter(|f| f.get("severity").and_then(Value::as_str) == Some("defect")).count();
        for f in &findings {
            let s = f.get("severity").and_then(Value::as_str).unwrap_or_default();
            if !SEVERITIES.contains(&s) {
                p.push(format!("`{place}`: severity `{s}`"));
            }
            let k = f.get("kind").and_then(Value::as_str).unwrap_or_default();
            if !["coherence", "local"].contains(&k) {
                p.push(format!("`{place}`: kind `{k}`"));
            }
        }
        if verdict == "incorrect" && defects == 0 {
            p.push(format!("`{place}`: incorrect with no defect"));
        }
        if verdict == "correct" && defects > 0 {
            p.push(format!("`{place}`: correct with a defect"));
        }
        if verdict == "cannot tell" && e.get("reason").and_then(Value::as_str).is_none_or(str::is_empty) {
            p.push(format!("`{place}`: cannot tell with no reason"));
        }
    }
    for l in landed {
        if !seen.contains(l) {
            p.push(format!("`{l}` has no verdict"));
        }
    }
    p
}

/// The item codes, and each one's landed places (from the key, which the reviewers' sessions never see).
fn items(cfg: &Config) -> Res<Vec<(String, String, BTreeSet<String>)>> {
    let key = read_json(&cfg.w("s2/review-key.json"))?;
    Ok(key
        .as_object()
        .map(|m| {
            m.iter()
                .map(|(code, v)| {
                    let landed = v.get("landed").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
                    (code.clone(), v.get("job").and_then(Value::as_str).unwrap_or_default().to_owned(), landed)
                })
                .collect()
        })
        .unwrap_or_default())
}

/// Who has judged which item.
fn judged(cfg: &Config, who: &str) -> BTreeSet<String> {
    jsonl(&cfg.out("review/verdicts.jsonl"))
        .iter()
        .filter(|v| v.get("reviewer").and_then(Value::as_str) == Some(who))
        .filter_map(|v| v.get("code").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

/// Appends `v` as one line in a single write, so the two reviewers can append to one file at the same time.
pub(crate) fn append_line(p: &std::path::Path, v: &Value) -> Res<()> {
    use std::io::Write as _;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).map_err(|e| format!("{}: {e}", p.display()))?;
    f.write_all(format!("{v}\n").as_bytes()).map_err(|e| format!("{}: {e}", p.display()))
}

/// One clean session per item not judged yet by `who`.
fn model(cfg: &Config, who: &str) -> Res<String> {
    let (model_key, cap_key) = if who == "model" { ("review_model", "cap_review") } else { ("second_review_model", "cap_review2") };
    let model = cfg.s(model_key)?;
    let limit = cfg.need(cap_key, "2-OD13 (the review cap)")?;
    let log = cfg.out(&format!("review/calls-{who}.jsonl"));
    let spent = jsonl(&log).iter().filter_map(|v| v.pointer("/out/usage/sum").and_then(Value::as_u64)).fold(0u64, u64::saturating_add);
    let mut cap = Cap { limit, spent };
    let done = judged(cfg, who);
    let mut n = 0usize;
    for (code, jid, landed) in items(cfg)? {
        if done.contains(&code) {
            continue;
        }
        let job = Job::load(cfg, &jid)?;
        let item = read(&cfg.out(&format!("review/items/{code}.md")))?;
        let prompt = format!(
            "You are a reviewer of one proposed code change. This folder is the repository at the historical commit, so every \
             place holds the commit's version; you may read any file (callers, tests, conventions) to check behaviour. Do \
             not change anything.\n\n{item}"
        );
        let stream: PathBuf = cfg.out(&format!("review/streams-{who}/{code}.stream"));
        let o = Opts {
            cwd: &job.tree,
            prompt: &prompt,
            mode: Mode::New(uuid()?),
            model: &model,
            tools: cfg.list("tools"),
            deadline: now().saturating_add(cfg.need("watchdog_min", "2-OD11")?.saturating_mul(60_000)),
            stream: &stream,
            stop_after_calls: None,
        };
        let out = session::run(cfg, &o, &mut cap)?;
        append_jsonl(&log, &json!({"code": code, "out": out.json()}))?;
        let parsed = last_json(&out.result_text);
        let v = parsed.clone().unwrap_or(Value::Null);
        let mut p = problems(&v, &landed);
        if let Err(e) = &parsed {
            p.insert(0, if e.is_empty() { "no json block".to_owned() } else { format!("json: {e}") });
        }
        append_line(
            &cfg.out("review/verdicts.jsonl"),
            &json!({"code": code, "reviewer": who, "model": model, "t": now(), "session": out.session_id,
                    "places": v.get("places"), "form_problems": p, "answer": out.result_text, "stopped": out.stopped}),
        )?;
        n = n.saturating_add(1);
        if out.stopped.as_deref() == Some("token cap") {
            return Err(format!("the review cap ({limit}) was reached after {n} items"));
        }
    }
    Ok(format!("{n} {who} verdicts written ({model}); review tokens {} of {limit}.", cap.spent))
}

/// The newest verdict per (item, reviewer): a repair supersedes the answer it repairs.
pub fn latest(verdicts: &[Value]) -> Vec<Value> {
    let mut m: std::collections::BTreeMap<(String, String), Value> = std::collections::BTreeMap::new();
    for v in verdicts {
        let k = |f: &str| v.get(f).and_then(Value::as_str).unwrap_or_default().to_owned();
        m.insert((k("code"), k("reviewer")), v.clone());
    }
    m.into_values().collect()
}

/// `repair`: a verdict whose answer did not fit the form goes back to the same session, once or twice, with its
/// problems and the exact place names, for the same judgement in the form (as the sorter sends a failure back). The
/// new answer is appended and supersedes it; the first stays as evidence.
fn repair(cfg: &Config, who: &str) -> Res<String> {
    let (model_key, cap_key) = if who == "model" { ("review_model", "cap_review") } else { ("second_review_model", "cap_review2") };
    let model = cfg.s(model_key)?;
    let limit = cfg.need(cap_key, "2-OD13 (the review cap)")?;
    let log = cfg.out(&format!("review/calls-{who}.jsonl"));
    let spent = jsonl(&log).iter().filter_map(|v| v.pointer("/out/usage/sum").and_then(Value::as_u64)).fold(0u64, u64::saturating_add);
    let mut cap = Cap { limit, spent };
    let all = jsonl(&cfg.out("review/verdicts.jsonl"));
    let mut n = 0usize;
    for (code, jid, landed) in items(cfg)? {
        let mine: Vec<&Value> = all.iter().filter(|v| v.get("code").and_then(Value::as_str) == Some(code.as_str()) && v.get("reviewer").and_then(Value::as_str) == Some(who)).collect();
        let Some(last) = mine.last() else { continue };
        let problems_now: Vec<String> = last.get("form_problems").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
        if problems_now.is_empty() || mine.len() > 2 {
            continue;
        }
        let session_id = last.get("session").and_then(Value::as_str).unwrap_or_default().to_owned();
        let job = Job::load(cfg, &jid)?;
        let names: Vec<String> = landed.iter().map(|p| format!("`{p}`")).collect();
        let prompt = format!(
            "Your answer could not be read against the form:\n- {}\n\nGive the same judgement again, changed only so it fits \
             the form: one json block, every string valid JSON (no raw tab or line-break characters inside a string), and one \
             entry per place with its name exactly as listed: {}.\n\n{FORM}",
            problems_now.join("\n- "),
            names.join(", ")
        );
        let stream: PathBuf = cfg.out(&format!("review/streams-{who}/{code}-repair{}.stream", mine.len()));
        let o = Opts {
            cwd: &job.tree,
            prompt: &prompt,
            mode: Mode::Resume(session_id.clone()),
            model: &model,
            tools: cfg.list("tools"),
            deadline: now().saturating_add(cfg.need("watchdog_min", "2-OD11")?.saturating_mul(60_000)),
            stream: &stream,
            stop_after_calls: None,
        };
        let out = session::run(cfg, &o, &mut cap)?;
        append_jsonl(&log, &json!({"code": code, "repair_of": session_id, "out": out.json()}))?;
        let parsed = last_json(&out.result_text);
        let v = parsed.clone().unwrap_or(Value::Null);
        let mut p = problems(&v, &landed);
        if let Err(e) = &parsed {
            p.insert(0, if e.is_empty() { "no json block".to_owned() } else { format!("json: {e}") });
        }
        append_line(
            &cfg.out("review/verdicts.jsonl"),
            &json!({"code": code, "reviewer": who, "model": model, "t": now(), "session": out.session_id, "repair": mine.len(),
                    "places": v.get("places"), "form_problems": p, "answer": out.result_text, "stopped": out.stopped}),
        )?;
        n = n.saturating_add(1);
        if out.stopped.as_deref() == Some("token cap") {
            return Err(format!("the review cap ({limit}) was reached after {n} repairs"));
        }
    }
    Ok(format!("{n} {who} answers sent back for their form; review tokens {} of {limit}.", cap.spent))
}

/// `unblind`: only when every item has both reviewers' verdicts.
fn unblind(cfg: &Config) -> Res<String> {
    let all = items(cfg)?;
    let (a, b) = (judged(cfg, "model"), judged(cfg, "model2"));
    let missing = all.iter().filter(|(c, _, _)| !a.contains(c) || !b.contains(c)).count();
    if missing > 0 {
        return Err(format!("{missing} of {} items lack a verdict from a reviewer; the key stays closed", all.len()));
    }
    write_json(&cfg.out("review/key.json"), &read_json(&cfg.w("s2/review-key.json"))?)?;
    Ok(format!("Unblinded: {} items; key at step2/review/key.json.", all.len()))
}

/// `status`.
fn status(cfg: &Config) -> Res<String> {
    let all = items(cfg).unwrap_or_default();
    Ok(format!(
        "{} items; model verdicts {}, model2 verdicts {}; unblinded: {}",
        all.len(),
        judged(cfg, "model").len(),
        judged(cfg, "model2").len(),
        cfg.out("review/key.json").exists()
    ))
}

/// `kit2 review2 --config <step2/config.json> <export|model|model2|unblind|status>`.
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    match args.iter().map(String::as_str).find(|a| ["export", "model", "model2", "repair", "repair2", "unblind", "status"].contains(a)) {
        Some("export") => export(&cfg),
        Some("model") => model(&cfg, "model"),
        Some("model2") => model(&cfg, "model2"),
        Some("repair") => repair(&cfg, "model"),
        Some("repair2") => repair(&cfg, "model2"),
        Some("unblind") => unblind(&cfg),
        Some("status") => status(&cfg),
        _ => Err("usage: kit2 review2 --config <step2/config.json> <export|model|model2|repair|repair2|unblind|status>".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_verdict_must_fit_its_findings_and_cover_every_landed_place() {
        let landed: BTreeSet<String> = ["A".to_owned(), "B".to_owned()].into_iter().collect();
        let good = json!({"places": [
            {"place": "A", "findings": [], "verdict": "correct", "reason": ""},
            {"place": "B", "findings": [{"severity": "defect", "kind": "coherence"}], "verdict": "incorrect", "reason": "x"}]});
        assert!(problems(&good, &landed).is_empty());
        let bad = json!({"places": [{"place": "A", "findings": [{"severity": "defect"}], "verdict": "correct"}, {"place": "C", "verdict": "correct"}]});
        let p = problems(&bad, &landed);
        assert!(p.iter().any(|x| x.contains("correct with a defect")));
        assert!(p.iter().any(|x| x.contains("`C` is not a landed place")));
        assert!(p.iter().any(|x| x.contains("`B` has no verdict")));
    }

    #[test]
    fn the_newest_verdict_per_item_and_reviewer_counts() {
        let v = vec![
            json!({"code": "a", "reviewer": "model", "places": null, "form_problems": ["json: x"]}),
            json!({"code": "a", "reviewer": "model2", "places": []}),
            json!({"code": "a", "reviewer": "model", "places": [], "repair": 1}),
        ];
        let l = latest(&v);
        assert_eq!(l.len(), 2);
        assert!(l.iter().any(|x| x.get("repair").is_some()));
    }
}
