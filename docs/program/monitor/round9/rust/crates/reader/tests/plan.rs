//! The plan reader against its oracle: the approved drawing's extractor (`oracle/plan/extract2.mjs` and
//! `structure.mjs`, copied unchanged from `C:/planview-poc/v2/`) run on the frozen fixture `oracle/plan/fixture/` gave
//! `oracle/plan/expected.json` (`oracle/plan/run-oracle.mjs`). The Rust reader must give the same facts: no fact
//! missing, none extra, none with another value (numbers compared as `f64`, as JavaScript holds them).

use reader::plan::read_group;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The `now` run-oracle.mjs gave the extractor.
const NOW: f64 = 4_102_444_800_000.0;
/// The drawing's group name.
const GROUP_NAME: &str = "Session tool: round 9 design to the move to Rust";

fn oracle_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("oracle")
        .join("plan")
}

/// The drawing's six sessions; the fifth ran out of window and continues in a second file.
fn group() -> Vec<Vec<&'static str>> {
    vec![
        vec!["2161cf88"],
        vec!["a3167e3c"],
        vec!["c448ee79"],
        vec!["cf4dea8a"],
        vec!["5fad4d6f", "e2d4eef2"],
        vec!["d6598278"],
    ]
}

fn expected() -> Result<Value, String> {
    let text = std::fs::read_to_string(oracle_dir().join("expected.json"))
        .map_err(|e| format!("expected.json: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("expected.json: {e}"))
}

fn actual() -> Result<Value, String> {
    let data = read_group(&oracle_dir().join("fixture"), &group(), GROUP_NAME, NOW)
        .map_err(|e| e.to_string())?;
    serde_json::to_value(data).map_err(|e| e.to_string())
}

/// Every difference between two JSON values, as `path: expected | got`.
fn differences(want: &Value, got: &Value, at: &str, out: &mut Vec<String>) {
    match (want, got) {
        (Value::Number(a), Value::Number(b)) => {
            let (x, y) = (
                a.as_f64().unwrap_or(f64::NAN),
                b.as_f64().unwrap_or(f64::NAN),
            );
            if x.partial_cmp(&y) != Some(std::cmp::Ordering::Equal) {
                out.push(format!("{at}: {a} | {b}"));
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            for (k, v) in a {
                match b.get(k) {
                    Some(w) => differences(v, w, &format!("{at}.{k}"), out),
                    None => out.push(format!("{at}.{k}: missing")),
                }
            }
            for k in b.keys().filter(|k| !a.contains_key(*k)) {
                out.push(format!("{at}.{k}: extra"));
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                out.push(format!("{at}: {} items | {} items", a.len(), b.len()));
            }
            for (i, (v, w)) in a.iter().zip(b).enumerate() {
                differences(v, w, &format!("{at}[{i}]"), out);
            }
        }
        _ => {
            if want != got {
                let cut = |v: &Value| v.to_string().chars().take(100).collect::<String>();
                out.push(format!("{at}: {} | {}", cut(want), cut(got)));
            }
        }
    }
}

fn report(diffs: &[String]) -> String {
    let mut s = format!(
        "{} differences from the oracle; the first ones:\n",
        diffs.len()
    );
    for d in diffs.iter().take(40) {
        s.push_str("  ");
        s.push_str(d);
        s.push('\n');
    }
    s
}

/// Takes out the facts the drawing's extractor does not have, which the step up close shows (C-085): each command's `line`
/// (its command line) and each file's `writes` and `edits` (its changes by each tool). Every other fact is compared; the
/// lines are tested against the fixture on their own, the two counts against `times`.
fn without_lines(v: &mut Value, lines: &mut Vec<String>) {
    match v {
        Value::Object(o) => {
            if let Some(Value::Array(fs)) = o.get_mut("files") {
                for f in fs.iter_mut().filter_map(Value::as_object_mut) {
                    let n = |k: &str| f.get(k).and_then(Value::as_u64).unwrap_or(u64::MAX);
                    assert_eq!(
                        n("writes").saturating_add(n("edits")),
                        n("times"),
                        "writes and edits make up the changes of {:?}",
                        f.get("path")
                    );
                    f.remove("writes");
                    f.remove("edits");
                }
            }
            if let Some(Value::Array(cs)) = o.get_mut("commands") {
                for c in cs.iter_mut() {
                    if let Some(Value::String(l)) = c.as_object_mut().and_then(|c| c.remove("line"))
                    {
                        lines.push(l);
                    }
                }
            }
            for x in o.values_mut() {
                without_lines(x, lines);
            }
        }
        Value::Array(a) => {
            for x in a {
                without_lines(x, lines);
            }
        }
        _ => {}
    }
}

/// Every command line the fixture's transcripts ran (Bash and `PowerShell` inputs), the main files and the helpers'.
fn fixture_lines(dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
    for e in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let p = e.map_err(|e| e.to_string())?.path();
        if p.is_dir() {
            fixture_lines(&p, out)?;
            continue;
        }
        if p.extension().and_then(|x| x.to_str()) != Some("jsonl") {
            continue;
        }
        let text = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
        for line in text.lines() {
            let Ok(o) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            for c in o
                .pointer("/message/content")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let name = c.get("name").and_then(Value::as_str).unwrap_or_default();
                if (name == "Bash" || name == "PowerShell")
                    && let Some(cmd) = c.pointer("/input/command").and_then(Value::as_str)
                {
                    out.push(cmd.to_owned());
                }
            }
        }
    }
    Ok(())
}

#[test]
fn plan_matches_the_drawings_extractor_on_the_frozen_fixture() -> Result<(), String> {
    let mut diffs = Vec::new();
    let mut got = actual()?;
    without_lines(&mut got, &mut Vec::new());
    differences(&expected()?, &got, "", &mut diffs);
    assert!(diffs.is_empty(), "{}", report(&diffs));
    Ok(())
}

#[test]
fn plan_group_keeps_several_parents_as_a_dag() -> Result<(), String> {
    let got = actual()?;
    let two = got
        .pointer("/structure/twoParents")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    assert_eq!(
        two, 3,
        "the drawing measured three sessions with several parents"
    );
    Ok(())
}

#[test]
fn plan_of_the_long_session_has_nine_lists_and_twenty_six_steps() -> Result<(), String> {
    let got = actual()?;
    let lists = got
        .pointer("/sessions/0/plan/versions")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let steps = got
        .pointer("/sessions/0/plan/steps")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    // the checks' reading (pv-plan.mjs planOfTranscript): a reworded item is a step of its own
    assert_eq!((lists, steps), (9, 26));
    Ok(())
}

#[test]
fn plan_read_of_a_missing_transcript_is_an_error() {
    let missing = vec![vec!["ffffffff"]];
    assert!(read_group(&oracle_dir().join("fixture"), &missing, GROUP_NAME, NOW).is_err());
}

#[test]
fn plan_commands_keep_their_command_lines() -> Result<(), String> {
    let mut got = actual()?;
    let mut lines = Vec::new();
    without_lines(&mut got, &mut lines);
    let mut ran = Vec::new();
    fixture_lines(&oracle_dir().join("fixture"), &mut ran)?;
    assert!(lines.len() > 100, "{} command lines read", lines.len());
    let missing: Vec<&String> = lines.iter().filter(|l| !ran.contains(l)).collect();
    assert!(
        missing.is_empty(),
        "{} lines not run in the fixture: {:?}",
        missing.len(),
        missing.iter().take(3).collect::<Vec<_>>()
    );
    Ok(())
}
