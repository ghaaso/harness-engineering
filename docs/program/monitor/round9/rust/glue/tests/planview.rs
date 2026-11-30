//! Tests of the plan view's glue (unit pv-view-2). `src/planview.rs` is loaded by path, so these run on the host
//! whether or not the crate root declares the module yet.
//!
//! The oracle is the checks themselves (FM-01: expected values from JavaScript, never from the new code): the walk's
//! states go to `migration/checks/pv-plan.mjs` (`judge`, C-081 to C-086, unit pv-checks), with the transcripts of the
//! reader's frozen fixture as the truth of each session's plan. The data is the reader's output on that fixture.

#[path = "../src/planview.rs"]
mod planview;

use std::path::{Path, PathBuf};
use std::process::Command;

use planview::PlanView;
use serde_json::{Value, json};

fn rust_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn data() -> Result<String, String> {
    let f = rust_dir().join("crates/reader/oracle/plan/expected.json");
    std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))
}

fn view() -> Result<PlanView, String> {
    let mut v = PlanView::default();
    v.update(&data()?)?;
    Ok(v)
}

/// Opens `path` and gives the state without the string table.
fn at(v: &mut PlanView, path: &Value) -> Result<Value, String> {
    v.open(&path.to_string(), -300.0)?;
    let mut s = v.state()?;
    if let Some(o) = s.as_object_mut() {
        o.remove("strings");
    }
    Ok(s)
}

fn first_enter(s: &Value) -> Option<String> {
    s.get("boxes")?
        .as_array()?
        .iter()
        .find(|b| b.get("enter") == Some(&json!(true)) && b.get("stub") != Some(&json!(true)))
        .and_then(|b| b.get("key")?.as_str().map(str::to_owned))
}

/// The check's walk (`walk()` of pv-plan.mjs) from each session of the group: the group view, then into the first box
/// that can be entered, down to a step; then everything at once.
fn walk(v: &mut PlanView) -> Result<Vec<Value>, String> {
    let group = at(v, &json!([]))?;
    let sessions: Vec<String> = group
        .get("boxes")
        .and_then(Value::as_array)
        .ok_or("no boxes on the group view")?
        .iter()
        .filter(|b| b.get("enter") == Some(&json!(true)))
        .filter_map(|b| b.get("key")?.as_str().map(str::to_owned))
        .collect();
    let mut states = vec![group];
    for sid in sessions {
        let mut path = vec![sid];
        let mut cur = at(v, &json!(path))?;
        loop {
            let next = first_enter(&cur);
            states.push(cur);
            let Some(k) = next else { break };
            if path.len() >= 3 {
                break;
            }
            path.push(k);
            cur = at(v, &json!(path))?;
        }
    }
    states.push(at(v, &json!("all"))?);
    Ok(states)
}

const JUDGE: &str = r"import fs from 'node:fs';
import { pathToFileURL } from 'node:url';
const [mod, statesFile, truthsFile] = process.argv.slice(2);
const m = await import(pathToFileURL(mod).href);
const states = JSON.parse(fs.readFileSync(statesFile, 'utf8'));
const truths = {};
for (const [k, f] of Object.entries(JSON.parse(fs.readFileSync(truthsFile, 'utf8')))) truths[k] = fs.readFileSync(f, 'utf8');
const out = {};
for (const id of m.PV_IDS) out[id] = m.judge(id, states, truths);
console.log(JSON.stringify(out));
";

fn judge(states: &[Value]) -> Result<Value, String> {
    let dir = std::env::temp_dir().join(format!("pv-view-2-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let fixture = rust_dir().join("crates/reader/oracle/plan/fixture");
    let mut truths = serde_json::Map::new();
    for s in states {
        if let Some(id) = s.get("session").and_then(Value::as_str) {
            let f = fixture.join(format!("{id}.jsonl"));
            truths.insert(id.to_owned(), json!(f.to_string_lossy()));
        }
    }
    let (sf, tf, js) = (
        dir.join("states.json"),
        dir.join("truths.json"),
        dir.join("judge.mjs"),
    );
    std::fs::write(&sf, json!(states).to_string()).map_err(|e| e.to_string())?;
    std::fs::write(&tf, Value::Object(truths).to_string()).map_err(|e| e.to_string())?;
    std::fs::write(&js, JUDGE).map_err(|e| e.to_string())?;
    let module = rust_dir().join("../migration/checks/pv-plan.mjs");
    let out = Command::new("node")
        .arg(&js)
        .arg(&module)
        .arg(&sf)
        .arg(&tf)
        .output()
        .map_err(|e| format!("node: {e}"))?;
    if !out.status.success() {
        return Err(format!("node: {}", String::from_utf8_lossy(&out.stderr)));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("judge output: {e}"))
}

#[test]
fn planview_walk_passes_the_checks_c081_to_c086() -> Result<(), String> {
    let mut v = view()?;
    let states = walk(&mut v)?;
    assert!(states.len() >= 20, "{} states walked", states.len());
    let verdicts = judge(&states)?;
    let mut failed = Vec::new();
    for id in ["C-081", "C-082", "C-083", "C-084", "C-085", "C-086"] {
        let r = verdicts
            .get(id)
            .ok_or_else(|| format!("{id}: no verdict"))?;
        if r.get("pass") != Some(&json!(true)) {
            failed.push(format!(
                "{id}: {}",
                r.get("value").cloned().unwrap_or_default()
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
    Ok(())
}

#[test]
fn planview_boxes_lead_down_and_the_path_leads_back() -> Result<(), String> {
    let mut v = view()?;
    let g = at(&mut v, &json!([]))?;
    assert_eq!(g.get("level"), Some(&json!("group")));
    let sid = first_enter(&g).ok_or("no session to go into")?;
    let s = at(&mut v, &json!([sid]))?;
    assert_eq!(s.get("level"), Some(&json!("session")));
    let part = first_enter(&s).ok_or("no part to go into")?;
    let p = at(&mut v, &json!([sid, part]))?;
    assert_eq!(p.get("level"), Some(&json!("part")));
    // the crumbs lead back up: the group, the session, the part
    let crumbs = p
        .get("crumbs")
        .and_then(Value::as_array)
        .ok_or("no crumbs")?;
    assert_eq!(crumbs.len(), 3);
    assert_eq!(crumbs.first().and_then(|c| c.get("path")), Some(&json!([])));
    assert_eq!(p.get("up"), Some(&json!([sid])));
    let up = at(&mut v, &json!("up"))?;
    assert_eq!(up.get("level"), Some(&json!("session")));
    let all = at(&mut v, &json!("all"))?;
    assert_eq!(all.get("level"), Some(&json!("all")));
    let one = at(&mut v, &json!("one"))?;
    assert_eq!(one.get("level"), Some(&json!("session")));
    Ok(())
}

#[test]
fn planview_draw_list_is_three_buffers_after_their_lengths() -> Result<(), String> {
    let mut v = view()?;
    let flat = v.open("[]", -300.0)?;
    let lens: Vec<usize> = flat
        .iter()
        .take(3)
        .map(|x| format!("{x}").parse::<usize>().map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    assert_eq!(lens.iter().sum::<usize>().saturating_add(3), flat.len());
    assert!(lens.iter().all(|&n| n > 0) || lens.get(2) == Some(&0));
    Ok(())
}

#[test]
fn planview_bad_input_is_an_error_not_a_panic() -> Result<(), String> {
    let mut empty = PlanView::default();
    assert!(empty.open("[]", 0.0).is_err(), "no data yet");
    assert!(empty.state().is_err());
    assert!(empty.update("{").is_err());
    assert!(empty.update("{\"sessions\": []}").is_err());
    let mut v = view()?;
    assert!(v.open("not json", 0.0).is_err());
    assert!(v.open("[\"no such session\"]", 0.0).is_err());
    assert!(v.open("[1, 2]", 0.0).is_err());
    assert!(v.open("{}", 0.0).is_err());
    // the view is still usable after an error
    assert!(v.open("[]", f64::NAN).is_ok());
    Ok(())
}

#[test]
fn planview_exports_answer() -> Result<(), String> {
    let text = data()?;
    planview::plan_update(&text).map_err(|_| "plan_update failed")?;
    let flat = planview::plan_open("[]", -300.0).map_err(|_| "plan_open failed")?;
    assert!(flat.len() > 3);
    let st = planview::plan_state().map_err(|_| "plan_state failed")?;
    assert!(st.contains("\"level\":\"group\""));
    Ok(())
}
