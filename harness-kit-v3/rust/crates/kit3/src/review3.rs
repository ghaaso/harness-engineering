//! 3-S8, the blinded review of step 3's runs (Rec `3-review`): the two model reviewers of step 2 read each run's whole
//! change against the request and the reference commit, and give one verdict for the job with findings.
//!
//! `kit2 review3 --config <step3/config.json> <export|model|model2|repair|repair2|unblind|status>`, as `review2`:
//! items under random codes (the run, its order, sessions, timings, checks and lens findings left out); the key outside
//! the repository (`<work>/s3/review-key.json`) until both reviewers' verdicts are in.

use crate::config::Config;
use crate::review2::{append_line, latest};
use crate::session::{self, Cap, Mode, Opts};
use crate::step2::SEVERITIES;
use crate::step3::Job3;
use crate::util::{Res, Rng, append_jsonl, jsonl, last_json, now, read, read_json, uuid, write, write_json};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const VERDICTS: [&str; 3] = ["correct", "incorrect", "cannot tell"];

/// The form, the same words for both reviewers.
pub const FORM: &str = "\
## The form

Judge the whole change under review against the request: does it do what the request asks, for every input and call
path the callers can reach? The reference commit is a known-right answer, not the only acceptable one: a change that
differs in text but behaves the same is correct, and a change that leaves out part of what the request asks is not.
Judge coherence as well: the same decision made the same way at every place where it applies, and the repository's
conventions (its stated rules and the code around the changes).

Give every finding one severity:

- **defect**: behaviour differs from what the request needs for an input or call path the callers can reach, or part
  of the request is not done. Cite the diff lines and the input or call path, with the expected and the actual
  behaviour.
- **quality issue**: behaviour is right, but there is unnecessary complexity, an inconsistency between the changes or
  with the conventions, or a change the request did not need that does not change behaviour.
- **observation**: worth noting; affects neither correctness nor quality.

Give every finding one kind as well:

- **coherence**: a disagreement between changes (a shared decision made one way here and another way where it applies
  the same), or with the conventions;
- **local**: the fault lies within one change alone.

Then one verdict for the whole change:

- **correct**: no defect found;
- **incorrect**: at least one defect;
- **cannot tell**: give the reason.

Answer with one fenced block tagged json, and nothing after it:

```json
{\"findings\": [{\"severity\": \"defect | quality issue | observation\", \"kind\": \"coherence | local\", \"at\": \"<file:line>\", \"lines\": \"the diff lines\", \"path\": \"the input or call path\", \"expected\": \"...\", \"actual\": \"...\", \"note\": \"...\"}], \"verdict\": \"correct | incorrect | cannot tell\", \"reason\": \"...\"}
```
";

/// `export`.
fn export(cfg: &Config) -> Res<String> {
    let key_path = cfg.w("s3/review-key.json");
    if key_path.exists() {
        return Err(format!("the items are exported already (key at {})", key_path.display()));
    }
    let sched = read_json(&cfg.out("schedule.json"))?;
    let scheduled = sched.get("runs").and_then(Value::as_array).map_or(0, Vec::len);
    let rows = jsonl(&cfg.out("runs/rows.jsonl"));
    if rows.len() != scheduled {
        return Err(format!("{} rows for {scheduled} scheduled runs; export after the last run", rows.len()));
    }
    let mut order: Vec<&Value> = rows.iter().collect();
    Rng::new(now()).shuffle(&mut order);
    let mut key = serde_json::Map::new();
    for r in order {
        let s = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let (run, jid) = (s("run"), s("job"));
        let code = uuid()?.get(..8).unwrap_or_default().to_owned();
        let request = read(&cfg.out(&format!("jobs/{jid}/request.md")))?;
        let reference = read(&cfg.out(&format!("jobs/{jid}/reference.diff")))?;
        let whole = read(&cfg.out(&format!("runs/{run}/final.diff")))?;
        let item = format!(
            "# Review item {code}\n\n## The request\n\n{}\n\n## The reference commit's change\n\n```diff\n{reference}```\n\n\
             ## The change under review (every changed file)\n\n```diff\n{whole}```\n\n{FORM}",
            request.trim()
        );
        write(&cfg.out(&format!("review/items/{code}.md")), &item)?;
        key.insert(code, json!({"run": run, "job": jid}));
    }
    write_json(&key_path, &Value::Object(key.clone()))?;
    write(
        &cfg.out("review/README.md"),
        &format!(
            "# The blinded review of step 3\n\n{} items in `items/`, one per run, each under a random code: the request, the \
             reference commit's change, and the run's whole change. The run, its order, sessions, timings, check results and \
             lens findings are not in them. The key is kept outside the repository until both reviewers' verdicts are in.\n\n{FORM}",
            key.len()
        ),
    )?;
    Ok(format!("{} items exported to step3/review/items/.", key.len()))
}

/// The answer's problems against the form.
fn problems(v: &Value) -> Vec<String> {
    let mut p = Vec::new();
    let verdict = v.get("verdict").and_then(Value::as_str).unwrap_or_default();
    if !VERDICTS.contains(&verdict) {
        p.push(format!("verdict `{verdict}`"));
    }
    let findings = v.get("findings").and_then(Value::as_array).cloned().unwrap_or_default();
    if v.get("findings").and_then(Value::as_array).is_none() {
        p.push("no `findings` list".to_owned());
    }
    for (k, f) in findings.iter().enumerate() {
        let n = k.saturating_add(1);
        let s = f.get("severity").and_then(Value::as_str).unwrap_or_default();
        if !SEVERITIES.contains(&s) {
            p.push(format!("finding {n}: severity `{s}`"));
        }
        let kind = f.get("kind").and_then(Value::as_str).unwrap_or_default();
        if !["coherence", "local"].contains(&kind) {
            p.push(format!("finding {n}: kind `{kind}`"));
        }
    }
    let defects = findings.iter().filter(|f| f.get("severity").and_then(Value::as_str) == Some("defect")).count();
    if verdict == "incorrect" && defects == 0 {
        p.push("incorrect with no defect".to_owned());
    }
    if verdict == "correct" && defects > 0 {
        p.push("correct with a defect".to_owned());
    }
    if verdict == "cannot tell" && v.get("reason").and_then(Value::as_str).is_none_or(str::is_empty) {
        p.push("cannot tell with no reason".to_owned());
    }
    p
}

/// The item codes and their jobs (from the key, which the reviewers' sessions never see).
fn items(cfg: &Config) -> Res<Vec<(String, String)>> {
    let key = read_json(&cfg.w("s3/review-key.json"))?;
    Ok(key
        .as_object()
        .map(|m| m.iter().map(|(code, v)| (code.clone(), v.get("job").and_then(Value::as_str).unwrap_or_default().to_owned())).collect())
        .unwrap_or_default())
}

fn judged(cfg: &Config, who: &str) -> BTreeSet<String> {
    jsonl(&cfg.out("review/verdicts.jsonl"))
        .iter()
        .filter(|v| v.get("reviewer").and_then(Value::as_str) == Some(who))
        .filter_map(|v| v.get("code").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

/// One clean session per item not judged yet by `who` (`model`, `model2`), or, with `repair`, the newest answer that
/// did not fit the form sent back to its session (at most twice per item).
fn model(cfg: &Config, who: &str, repair: bool) -> Res<String> {
    let (model_key, cap_key) = if who == "model" { ("review_model", "cap_review") } else { ("second_review_model", "cap_review2") };
    let model = cfg.s(model_key)?;
    let limit = cfg.need(cap_key, "3-OD10 (the review cap)")?;
    let log = cfg.out(&format!("review/calls-{who}.jsonl"));
    let spent = jsonl(&log).iter().filter_map(|v| v.pointer("/out/usage/sum").and_then(Value::as_u64)).fold(0u64, u64::saturating_add);
    let mut cap = Cap { limit, spent };
    let all = jsonl(&cfg.out("review/verdicts.jsonl"));
    let done = judged(cfg, who);
    let mut n = 0usize;
    for (code, jid) in items(cfg)? {
        let mine: Vec<&Value> = all.iter().filter(|v| v.get("code").and_then(Value::as_str) == Some(code.as_str()) && v.get("reviewer").and_then(Value::as_str) == Some(who)).collect();
        let (prompt, mode, tag) = if repair {
            let Some(last) = mine.last() else { continue };
            let bad: Vec<String> = last.get("form_problems").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
            if bad.is_empty() || mine.len() > 2 {
                continue;
            }
            let session_id = last.get("session").and_then(Value::as_str).unwrap_or_default().to_owned();
            let prompt = format!(
                "Your answer could not be read against the form:\n- {}\n\nGive the same judgement again, changed only so it fits \
                 the form: one json block, every string valid JSON (no raw tab or line-break characters inside a string).\n\n{FORM}",
                bad.join("\n- ")
            );
            (prompt, Mode::Resume(session_id), format!("-repair{}", mine.len()))
        } else {
            if done.contains(&code) {
                continue;
            }
            let item = read(&cfg.out(&format!("review/items/{code}.md")))?;
            let prompt = format!(
                "You are a reviewer of one proposed code change. This folder is the repository before the change; you may read \
                 any file (callers, tests, conventions) to check behaviour. Do not change anything.\n\n{item}"
            );
            (prompt, Mode::New(uuid()?), String::new())
        };
        let job = Job3::load(cfg, &jid)?;
        let stream = cfg.out(&format!("review/streams-{who}/{code}{tag}.stream"));
        let o = Opts {
            cwd: &job.fixed,
            prompt: &prompt,
            mode,
            model: &model,
            tools: cfg.list("tools"),
            deadline: now().saturating_add(cfg.need("watchdog_min", "2-OD11")?.saturating_mul(60_000)),
            stream: &stream,
            stop_after_calls: None,
        };
        let out = session::run(cfg, &o, &mut cap)?;
        append_jsonl(&log, &json!({"code": code, "repair": repair, "out": out.json()}))?;
        let parsed = last_json(&out.result_text);
        let v = parsed.clone().unwrap_or(Value::Null);
        let mut p = problems(&v);
        if let Err(e) = &parsed {
            p.insert(0, if e.is_empty() { "no json block".to_owned() } else { format!("json: {e}") });
        }
        append_line(
            &cfg.out("review/verdicts.jsonl"),
            &json!({"code": code, "reviewer": who, "model": model, "t": now(), "session": out.session_id, "repair": if repair { json!(mine.len()) } else { Value::Null },
                    "verdict": v.get("verdict"), "reason": v.get("reason"), "findings": v.get("findings"), "form_problems": p, "answer": out.result_text, "stopped": out.stopped}),
        )?;
        n = n.saturating_add(1);
        if out.stopped.as_deref() == Some("token cap") {
            return Err(format!("the review cap ({limit}) was reached after {n} answers"));
        }
    }
    Ok(format!("{n} {who} answers written ({model}{}); review tokens {} of {limit}.", if repair { ", repairs" } else { "" }, cap.spent))
}

/// `unblind`: only when every item has both reviewers' verdicts that fit the form (their newest answers).
fn unblind(cfg: &Config) -> Res<String> {
    let all = items(cfg)?;
    let newest = latest(&jsonl(&cfg.out("review/verdicts.jsonl")));
    let ok = |code: &str, who: &str| {
        newest.iter().any(|v| {
            v.get("code").and_then(Value::as_str) == Some(code)
                && v.get("reviewer").and_then(Value::as_str) == Some(who)
                && v.get("form_problems").and_then(Value::as_array).is_some_and(Vec::is_empty)
        })
    };
    let missing = all.iter().filter(|(c, _)| !ok(c, "model") || !ok(c, "model2")).count();
    if missing > 0 {
        return Err(format!("{missing} of {} items lack a verdict that fits the form from a reviewer; the key stays closed", all.len()));
    }
    write_json(&cfg.out("review/key.json"), &read_json(&cfg.w("s3/review-key.json"))?)?;
    Ok(format!("Unblinded: {} items; key at step3/review/key.json.", all.len()))
}

fn status(cfg: &Config) -> Res<String> {
    let all = items(cfg).unwrap_or_default();
    Ok(format!(
        "{} items; model answers {}, model2 answers {}; unblinded: {}",
        all.len(),
        judged(cfg, "model").len(),
        judged(cfg, "model2").len(),
        cfg.out("review/key.json").exists()
    ))
}

/// `kit2 review3 --config <step3/config.json> <export|model|model2|repair|repair2|unblind|status>`.
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    match args.iter().map(String::as_str).find(|a| ["export", "model", "model2", "repair", "repair2", "unblind", "status"].contains(a)) {
        Some("export") => export(&cfg),
        Some("model") => model(&cfg, "model", false),
        Some("model2") => model(&cfg, "model2", false),
        Some("repair") => model(&cfg, "model", true),
        Some("repair2") => model(&cfg, "model2", true),
        Some("unblind") => unblind(&cfg),
        Some("status") => status(&cfg),
        _ => Err("usage: kit2 review3 --config <step3/config.json> <export|model|model2|repair|repair2|unblind|status>".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_verdict_must_fit_its_findings() {
        let good = json!({"findings": [{"severity": "defect", "kind": "local"}], "verdict": "incorrect", "reason": "x"});
        assert!(problems(&good).is_empty());
        let bad = json!({"findings": [{"severity": "defect", "kind": "both"}], "verdict": "correct"});
        let p = problems(&bad);
        assert!(p.iter().any(|x| x.contains("correct with a defect")), "{p:?}");
        assert!(p.iter().any(|x| x.contains("kind `both`")), "{p:?}");
        assert!(problems(&json!({"findings": [], "verdict": "cannot tell"})).iter().any(|x| x.contains("no reason")));
    }
}
