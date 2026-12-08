//! `GET /session-file` (tt2-0002, r58-1011): the text of a file a session read or wrote by a tool call, wherever it
//! lies, and of no other path. The route reads the paths from the data the server already serves; the page cannot name
//! a free path. Refused: a path not in that session's lists, a path only shell text named, a secret-like name, a folder,
//! a file that is not text; no data yet is 503. Read only: nothing is opened or run.

use serde_json::{Value, json};
use server::session_file::serve;
use std::path::{Path, PathBuf};

fn dir(name: &str) -> Result<PathBuf, String> {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("session_file_{name}"));
    if d.exists() {
        std::fs::remove_dir_all(&d).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

fn entry(p: &Path, tool: &str) -> Value {
    json!({ "path": p.to_string_lossy(), "start": 1.0, "end": 2.0, "n": 1, "tool": tool })
}

fn query(session: &str, p: &Path) -> String {
    let enc: String = p
        .to_string_lossy()
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect();
    format!("session={session}&path={enc}")
}

fn reply(data: Option<&str>, q: &str) -> Result<(u16, Value), String> {
    let (status, body) = serve(data, q);
    let v: Value = serde_json::from_str(&body).map_err(|e| format!("{e}: {body}"))?;
    Ok((status, v))
}

#[test]
fn a_listed_file_is_served_and_a_path_not_in_the_data_is_refused() -> Result<(), String> {
    let d = dir("listed")?;
    let plan = d.join("plan.md");
    let other = d.join("other.md");
    let env = d.join(".env");
    let shell = d.join("shell.txt");
    let bin = d.join("blob.bin");
    let sub = d.join("sub");
    std::fs::write(&plan, "# Plan\nline two\n").map_err(|e| e.to_string())?;
    std::fs::write(&other, "not listed").map_err(|e| e.to_string())?;
    std::fs::write(&env, "KEY=1").map_err(|e| e.to_string())?;
    std::fs::write(&shell, "by a redirect").map_err(|e| e.to_string())?;
    std::fs::write(&bin, [1_u8, 0, 2, 0]).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&sub).map_err(|e| e.to_string())?;
    let data = json!({ "sessions": [
        { "id": "s1", "wrote": [entry(&plan, "Write"), entry(&env, "Write"), entry(&shell, "shell"), entry(&bin, "Write")],
          "read": [entry(&sub, "Glob")] },
        { "id": "s2", "wrote": [entry(&other, "Write")], "read": [] },
    ]})
    .to_string();
    let data = Some(data.as_str());

    let (s, v) = reply(data, &query("s1", &plan))?;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v.get("ok"), Some(&json!(true)));
    assert_eq!(
        v.get("text").and_then(Value::as_str),
        Some("# Plan\nline two\n")
    );
    assert!(
        v.get("mtime")
            .and_then(Value::as_f64)
            .is_some_and(|t| t > 0.0),
        "{v}"
    );

    for (who, p, why) in [
        ("s1", &other, "listed for another session only"),
        ("s1", &env, "a secret-like name"),
        ("s1", &shell, "named only by shell text"),
        ("s1", &sub, "a folder"),
        ("s3", &plan, "no such session"),
    ] {
        let (s, v) = reply(data, &query(who, p))?;
        assert!(s >= 400, "{why}: {s} {v}");
        assert_eq!(v.get("ok"), Some(&json!(false)), "{why}");
    }
    let (s, v) = reply(data, &query("s1", &bin))?;
    assert_eq!(v.get("ok"), Some(&json!(false)), "not text: {s} {v}");
    let (s, _) = reply(None, &query("s1", &plan))?;
    assert_eq!(s, 503);
    Ok(())
}
