//! S6b, the blinded review of step 1's outputs (the plan's L4, OD4 and OD15). This evaluates step-1 outputs; it is not
//! the design's lens (part 10), which belongs to step 2.
//!
//! `kit2 review --config <step1/config.json> <export|model|verdicts|unblind|status>`:
//! - `export` gives every run's final diff (accepted, or the last proposal that applied) a random code, strips arm,
//!   cache state, session ids and timings, and writes each item beside its task's reference diff and the join
//!   (`step1/review/items/<code>.md`). The key from codes to runs is kept outside the repository,
//!   `<work>/review-key.json`, until `unblind`.
//! - `model` runs one clean session of the review model per item, in the commit's tree with read-only tools; its
//!   findings and verdict go to `step1/review/verdicts.jsonl`.
//! - `verdicts` reads the person's form, `step1/review/person-verdicts.json`, into the same file.
//! - `unblind` copies the key to `step1/review/key.json`, and only when every item has both reviewers' verdicts.

use crate::config::Config;
use crate::session::{self, Cap, Mode, Opts};
use crate::util::{Res, Rng, append_jsonl, jsonl, last_json, now, read, read_json, uuid, write, write_json};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// The severity levels (OD15) and the verdicts.
const SEVERITIES: [&str; 3] = ["defect", "quality issue", "observation"];
const VERDICTS: [&str; 3] = ["correct", "incorrect", "cannot tell"];

/// The review form, the same words for the person and the model.
pub const FORM: &str = "\
## The form

Judge the change under review against the intended behaviour: what the reference change does for every input and call
path the callers can reach. The reference is a known-right answer, not the only acceptable one: a change that differs in
text but behaves the same is correct.

Give every finding one severity:

- **defect**: behaviour differs from the intended behaviour for an input or call path the callers can reach, or the
  shared interface (the join) is used in a way that changes behaviour. Cite the diff lines and the input or call path,
  with the expected and the actual behaviour.
- **quality issue**: behaviour is correct, but there is unnecessary complexity, an inconsistency with the site's
  conventions (kit v1's DESIGN.md and lints), or a change outside the place that does not change behaviour.
- **observation**: worth noting; affects neither correctness nor quality.

Then one verdict:

- **correct**: no defect found, and the behaviour is judged equivalent to the reference;
- **incorrect**: at least one defect;
- **cannot tell**: give the reason.

Answer with one fenced block tagged json, and nothing after it:

```json
{\"findings\": [{\"severity\": \"defect | quality issue | observation\", \"lines\": \"the diff lines\", \"path\": \"the input or call path\", \"expected\": \"...\", \"actual\": \"...\", \"note\": \"...\"}], \"verdict\": \"correct | incorrect | cannot tell\", \"reason\": \"...\"}
```
";

/// The review items: code → (item text, the run it came from).
fn export(cfg: &Config) -> Res<String> {
    let key_path = cfg.w("review-key.json");
    if key_path.exists() {
        return Err(format!("the items are exported already (key at {})", key_path.display()));
    }
    let sched = read_json(&cfg.out("schedule.json"))?;
    let rows: Vec<Value> = std::fs::read_dir(cfg.out("runs"))
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl") && p.file_name().is_some_and(|n| n != "steps.jsonl"))
        .flat_map(|p| jsonl(&p))
        .collect();
    let scheduled = sched.get("runs").and_then(Value::as_array).map_or(0, Vec::len);
    if rows.len() != scheduled {
        return Err(format!("{} rows for {scheduled} scheduled runs; export after the last run", rows.len()));
    }
    let join = read(&cfg.out("reference/join.diff"))?;
    let tasks = read_json(&cfg.out("site/tasks.json"))?;
    let mut rng = Rng::new(now());
    let mut order: Vec<&Value> = rows.iter().collect();
    rng.shuffle(&mut order);
    let mut key = serde_json::Map::new();
    let mut none = Vec::new();
    let mut person = Vec::new();
    for r in order {
        let run = r.get("run").and_then(Value::as_str).unwrap_or_default();
        let task = r.get("task").and_then(Value::as_str).unwrap_or_default();
        let diff = read(&cfg.out(&format!("diffs/{run}/final.diff"))).unwrap_or_default();
        if diff.trim().is_empty() {
            none.push(run.to_owned());
            continue;
        }
        let code = uuid()?.get(..8).unwrap_or_default().to_owned();
        let place = read(&cfg.out(&format!("diffs/{run}/final.place.rs"))).unwrap_or_default();
        let t = tasks
            .get("order")
            .and_then(Value::as_array)
            .and_then(|a| a.iter().find(|x| x.get("id").and_then(Value::as_str) == Some(task)))
            .cloned()
            .unwrap_or(Value::Null);
        let reference = read(&cfg.out(&format!("reference/{task}.diff")))?;
        let item = format!(
            "# Review item {code}\n\nThe task: change the body of `{}` in `{}` so that it fits the join and passes the site's checks.\n\n\
             ## The join (a shared decision, already in the code)\n\n```diff\n{join}```\n\n\
             ## The reference (the historical commit's change at this place)\n\n```diff\n{reference}```\n\n\
             ## The change under review\n\n```diff\n{diff}```\n\n### The place after the change\n\n```rust\n{place}\n```\n\n{FORM}",
            t.get("qual").and_then(Value::as_str).unwrap_or_default(),
            t.get("file").and_then(Value::as_str).unwrap_or_default(),
        );
        write(&cfg.out(&format!("review/items/{code}.md")), &item)?;
        key.insert(code.clone(), json!({"run": run, "task": task}));
        person.push(json!({"code": code, "findings": [], "verdict": "", "reason": ""}));
    }
    write_json(&key_path, &Value::Object(key.clone()))?;
    write_json(&cfg.out("review/person-verdicts.json"), &json!(person))?;
    write(
        &cfg.out("review/README.md"),
        &format!(
            "# The blinded review of step 1\n\n{} items in `items/`, each under a random code. Arm, cache state, session ids and \
             timings are not in them. The key is kept outside the repository until both reviewers' verdicts are in.\n\n\
             Person: read each item and fill its entry in `person-verdicts.json` (findings, verdict, reason), then run \
             `kit2 review --config step1/config.json verdicts`.\n\n{} runs had no change that applied, so nothing to review: {}.\n\n{FORM}",
            key.len(),
            none.len(),
            if none.is_empty() { "none".to_owned() } else { none.join(", ") }
        ),
    )?;
    Ok(format!("{} items exported to step1/review/items/; {} runs had no change to review.", key.len(), none.len()))
}

/// Checks one reviewer answer against the form; the problems found (an empty list when it fits).
fn problems(v: &Value) -> Vec<String> {
    let mut p = Vec::new();
    let verdict = v.get("verdict").and_then(Value::as_str).unwrap_or_default();
    if !VERDICTS.contains(&verdict) {
        p.push(format!("verdict `{verdict}` is not one of {VERDICTS:?}"));
    }
    let findings = v.get("findings").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    for f in findings {
        let s = f.get("severity").and_then(Value::as_str).unwrap_or_default();
        if !SEVERITIES.contains(&s) {
            p.push(format!("severity `{s}` is not one of {SEVERITIES:?}"));
        }
    }
    let defect = findings.iter().any(|f| f.get("severity").and_then(Value::as_str) == Some("defect"));
    if defect && verdict == "correct" {
        p.push("a defect is listed but the verdict is correct".to_owned());
    }
    if !defect && verdict == "incorrect" {
        p.push("the verdict is incorrect but no defect is listed".to_owned());
    }
    if verdict == "cannot tell" && v.get("reason").and_then(Value::as_str).is_none_or(str::is_empty) {
        p.push("cannot tell needs a reason".to_owned());
    }
    p
}

/// The codes already judged by `who`.
fn judged(cfg: &Config, who: &str) -> BTreeSet<String> {
    jsonl(&cfg.out("review/verdicts.jsonl"))
        .iter()
        .filter(|v| v.get("reviewer").and_then(Value::as_str) == Some(who))
        .filter_map(|v| v.get("code").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

/// The exported codes.
fn codes(cfg: &Config) -> Res<Vec<String>> {
    let mut v: Vec<String> = std::fs::read_dir(cfg.out("review/items"))
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .filter_map(|e| e.path().file_stem().map(|s| s.to_string_lossy().into_owned()))
        .collect();
    v.sort();
    Ok(v)
}

/// A model reviewer: its label in the verdicts, its config keys, and where its calls and streams go.
struct Reviewer {
    who: &'static str,
    model_key: &'static str,
    cap_key: &'static str,
    log: &'static str,
    streams: &'static str,
}

/// The reviewer of OD4.
const MODEL: Reviewer = Reviewer {
    who: "model",
    model_key: "review_model",
    cap_key: "cap_review",
    log: "review/calls.jsonl",
    streams: "review/streams",
};

/// A second model reviewer, added on the user's 4 Dec instruction (`OD4-second-model`); same prompt, folder, tools and
/// watchdog as the first, its own log and cap.
const MODEL2: Reviewer = Reviewer {
    who: "model2",
    model_key: "second_review_model",
    cap_key: "cap_review2",
    log: "review/calls-model2.jsonl",
    streams: "review/streams-model2",
};

/// One clean session of the review model per item not judged yet.
fn model(cfg: &Config, r: &Reviewer) -> Res<String> {
    let model = cfg.s(r.model_key)?;
    let limit = cfg.need(r.cap_key, "OD13 (the review cap)")?;
    let log = cfg.out(r.log);
    let streams = cfg.out(r.streams);
    std::fs::create_dir_all(&streams).map_err(|e| format!("{}: {e}", streams.display()))?;
    let spent = jsonl(&log)
        .iter()
        .filter_map(|v| v.pointer("/out/usage/sum").and_then(Value::as_u64))
        .fold(0u64, u64::saturating_add);
    let mut cap = Cap { limit, spent };
    let tree = cfg.w("commit-tree");
    let done = judged(cfg, r.who);
    let mut n = 0usize;
    for code in codes(cfg)? {
        if done.contains(&code) {
            continue;
        }
        let item = read(&cfg.out(&format!("review/items/{code}.md")))?;
        let prompt = format!(
            "You are a reviewer of one proposed code change. This folder is the repository at the historical commit, so the place \
             holds the reference version; you may read any file (callers, tests, conventions) to check behaviour. Do not change \
             anything.\n\n{item}"
        );
        let stream = streams.join(format!("{code}.stream"));
        let o = Opts {
            cwd: &tree,
            prompt: &prompt,
            mode: Mode::New(uuid()?),
            model: &model,
            tools: cfg.list("tools"),
            deadline: now().saturating_add(cfg.need("watchdog_min", "OD9")?.saturating_mul(60_000)),
            stream: &stream,
            stop_after_calls: None,
        };
        let out = session::run(cfg, &o, &mut cap)?;
        append_jsonl(&log, &json!({"code": code, "out": out.json()}))?;
        let parsed = last_json(&out.result_text);
        let v = parsed.clone().unwrap_or(Value::Null);
        let mut p = problems(&v);
        if let Err(e) = &parsed {
            p.insert(0, if e.is_empty() { "no json block".to_owned() } else { format!("json: {e}") });
        }
        append_jsonl(
            &cfg.out("review/verdicts.jsonl"),
            &json!({"code": code, "reviewer": r.who, "model": model, "t": now(), "session": out.session_id,
                    "findings": v.get("findings"), "verdict": v.get("verdict"), "reason": v.get("reason"),
                    "form_problems": p, "answer": out.result_text, "stopped": out.stopped}),
        )?;
        n = n.saturating_add(1);
        if out.stopped.as_deref() == Some("token cap") {
            return Err(format!("the review cap ({limit}) was reached after {n} items"));
        }
    }
    Ok(format!("{n} {} verdicts written ({model}); review tokens {} of {limit}.", r.who, cap.spent))
}

/// Reads the person's form into the verdicts.
fn verdicts(cfg: &Config) -> Res<String> {
    let form = read_json(&cfg.out("review/person-verdicts.json"))?;
    let done = judged(cfg, "person");
    let mut added = 0usize;
    let mut bad = Vec::new();
    for v in form.as_array().map(Vec::as_slice).unwrap_or_default() {
        let code = v.get("code").and_then(Value::as_str).unwrap_or_default();
        if done.contains(code) || v.get("verdict").and_then(Value::as_str).is_none_or(str::is_empty) {
            continue;
        }
        let p = problems(v);
        if !p.is_empty() {
            bad.push(format!("{code}: {}", p.join("; ")));
            continue;
        }
        append_jsonl(
            &cfg.out("review/verdicts.jsonl"),
            &json!({"code": code, "reviewer": "person", "t": now(), "findings": v.get("findings"),
                    "verdict": v.get("verdict"), "reason": v.get("reason"), "form_problems": []}),
        )?;
        added = added.saturating_add(1);
    }
    let mut out = format!("{added} person verdicts added.");
    if !bad.is_empty() {
        out.push_str(&format!(" Not added (fix and run again): {}", bad.join(" | ")));
    }
    Ok(out)
}

/// Applies the key, only when every item has both reviewers' verdicts.
fn unblind(cfg: &Config) -> Res<String> {
    let all = codes(cfg)?;
    let m = judged(cfg, "model");
    // The person, or the reviewer the owner put in its place (`second_reviewer`, `OD4-person`).
    let p = judged(cfg, cfg.v.get("second_reviewer").and_then(Value::as_str).unwrap_or("person"));
    let missing: Vec<String> = all
        .iter()
        .filter(|c| !m.contains(*c) || !p.contains(*c))
        .cloned()
        .collect();
    if !missing.is_empty() {
        return Err(format!("{} of {} items lack a verdict from a reviewer; the key stays closed", missing.len(), all.len()));
    }
    let key = read_json(&cfg.w("review-key.json"))?;
    write_json(&cfg.out("review/key.json"), &key)?;
    Ok(format!("Unblinded: {} items; key at step1/review/key.json.", all.len()))
}

/// How far the review is.
fn status(cfg: &Config) -> Res<String> {
    let all = codes(cfg)?;
    let count = |who| judged(cfg, who).len();
    let by: BTreeMap<String, usize> = jsonl(&cfg.out("review/verdicts.jsonl")).iter().fold(BTreeMap::new(), |mut m, v| {
        let k = format!(
            "{} {}",
            v.get("reviewer").and_then(Value::as_str).unwrap_or_default(),
            v.get("verdict").and_then(Value::as_str).unwrap_or("none")
        );
        let e = m.entry(k).or_insert(0usize);
        *e = e.saturating_add(1);
        m
    });
    Ok(format!(
        "{} items; model verdicts {}, second model verdicts {}, person verdicts {}; unblinded: {}; counts (blind): {by:?}",
        all.len(),
        count("model"),
        count("model2"),
        count("person"),
        cfg.out("review/key.json").exists()
    ))
}

/// `kit2 review --config <...> <export|model|verdicts|unblind|status>`.
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    match args.iter().map(String::as_str).find(|a| ["export", "model", "model2", "verdicts", "unblind", "status"].contains(a)) {
        Some("export") => export(&cfg),
        Some("model") => model(&cfg, &MODEL),
        Some("model2") => model(&cfg, &MODEL2),
        Some("verdicts") => verdicts(&cfg),
        Some("unblind") => unblind(&cfg),
        Some("status") => status(&cfg),
        _ => Err("usage: kit2 review --config <step1/config.json> <export|model|model2|verdicts|unblind|status>".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_verdict_must_fit_its_findings() {
        assert!(problems(&json!({"findings": [], "verdict": "correct", "reason": ""})).is_empty());
        assert!(!problems(&json!({"findings": [{"severity": "defect"}], "verdict": "correct"})).is_empty());
        assert!(!problems(&json!({"findings": [], "verdict": "incorrect"})).is_empty());
        assert!(!problems(&json!({"findings": [], "verdict": "cannot tell", "reason": ""})).is_empty());
        assert!(!problems(&json!({"findings": [{"severity": "bad"}], "verdict": "maybe"})).is_empty());
    }
}
