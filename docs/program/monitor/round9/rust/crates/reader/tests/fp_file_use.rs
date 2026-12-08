//! Every file a session read or wrote is kept by its path, whatever project it lies in (tt2-0002, r58-1011): a session
//! of a project with no `.claude` folder, no hook logs and paths outside the repository the tool was started in lists
//! its reads and writes in the page's data, one entry to a path with its count. A PowerShell comparison or a redirect to
//! `$null` is no file written. Nothing here needs the network, hook logs or a `.claude` folder.

use reader::convert::to_tool_data;
use reader::embedded::{parts_index, replay};
use reader::error::Diag;
use reader::snapshot::{Sources, read_snapshot_with};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

/// 20:00 local on 1 Dec, as the other first-page tests read it.
const NOW_MS: i64 = 1_796_137_200_000;
const NOW: f64 = 1_796_137_200_000.0;
const SID: &str = "f2f2f2f2-0000-4000-8000-0000000000f2";

fn at(min: i32) -> String {
    let ms = NOW_MS.saturating_sub(i64::from(min).saturating_mul(60_000));
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .unwrap_or_default()
}

fn call(id: &str, min: i32, name: &str, input: &Value) -> Value {
    json!({"type": "assistant", "timestamp": at(min), "sessionId": SID, "cwd": "C:\\proj",
           "message": {"id": format!("msg_{id}"), "role": "assistant", "model": "claude-opus-4-5",
                       "content": [{"type": "tool_use", "id": id, "name": name, "input": input}],
                       "stop_reason": "tool_use", "usage": {"input_tokens": 10, "output_tokens": 5}}})
}

/// The page's data of the one session of a project folder that holds only its transcript.
fn data_of(name: &str) -> Result<Value, String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("fp_file_use_{name}"));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    let proj = dir.join("projects").join("C--proj");
    std::fs::create_dir_all(&proj).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir.join("repo")).map_err(|e| e.to_string())?;
    let lines = [
        json!({"type": "user", "timestamp": at(30), "sessionId": SID, "cwd": "C:\\proj",
               "message": {"role": "user", "content": "Write the plan."}}),
        call(
            "t1",
            29,
            "Read",
            &json!({"file_path": "C:\\proj\\docs\\a.md"}),
        ),
        call(
            "t2",
            28,
            "Write",
            &json!({"file_path": "C:\\proj\\out\\plan.md", "content": "x"}),
        ),
        call(
            "t3",
            27,
            "Edit",
            &json!({"file_path": "C:\\proj\\out\\plan.md", "old_string": "x", "new_string": "y"}),
        ),
        call(
            "t4",
            26,
            "PowerShell",
            &json!({"command": "if ($a -gt 3 -and $x > 2) { 'big' }"}),
        ),
        call("t5", 25, "PowerShell", &json!({"command": "'x' > $null"})),
    ];
    let body: String = lines.iter().map(|v| format!("{v}\n")).collect();
    std::fs::write(proj.join(format!("{SID}.jsonl")), body).map_err(|e| e.to_string())?;
    let px = parts_index().map_err(|e| e.to_string())?;
    let sources = Sources {
        store: dir.join("projects"),
        repo: dir.join("repo"),
        only: Vec::new(),
    };
    let snap = read_snapshot_with(&sources, &[], NOW, &px, &mut Diag::default())
        .map_err(|e| e.to_string())?;
    let data = to_tool_data(
        &snap,
        &replay().map_err(|e| e.to_string())?,
        &[],
        &BTreeMap::new(),
        NOW,
        0,
    );
    serde_json::to_value(&data).map_err(|e| e.to_string())
}

/// `(path, n, tool)` of each entry of a session's list `key`.
fn entries(s: &Value, key: &str) -> Vec<(String, u64, String)> {
    s.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|w| {
                    (
                        w.get("path")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned(),
                        w.get("n").and_then(Value::as_u64).unwrap_or(0),
                        w.get("tool")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_session_of_another_project_lists_its_reads_and_writes_by_path() -> Result<(), String> {
    let data = data_of("lists")?;
    let s = data
        .get("sessions")
        .and_then(Value::as_array)
        .and_then(|a| {
            a.iter().find(|s| {
                s.get("id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| !id.is_empty() && SID.starts_with(id))
            })
        })
        .ok_or("the session is not in the data")?;
    assert_eq!(
        entries(s, "wrote"),
        vec![("C:\\proj\\out\\plan.md".to_owned(), 2, "Write".to_owned())],
        "one entry to the written path, two calls; the PowerShell comparison and `$null` are no file"
    );
    assert_eq!(
        entries(s, "read"),
        vec![("C:\\proj\\docs\\a.md".to_owned(), 1, "Read".to_owned())]
    );
    Ok(())
}
