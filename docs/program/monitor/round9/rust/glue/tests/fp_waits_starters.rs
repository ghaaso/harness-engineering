//! fp-N1: the waits and the starters of his live sessions reach the page through the glue (R-001, R-090, C-007's
//! count). The data has the shapes of the reader's records of 2 Dec (rust-handback/fp-N0.md, read by fp-N1): a root
//! he started holding a session that waits two levels down, and a root started by a session not on the page holding
//! a session that waits; `sessions` and `firstPage` carry the same facts, none of their text. Driven through the
//! glue's own exports, as the page drives it, at the read's minute.

use serde_json::{Value, json};

/// The epoch ms of minute 0.
const BASE: f64 = 1_000_000.0;
/// The day shown starts at minute 1440 (00:00); the page is read and shown at 19:00.
const NOW: f64 = 2580.0;
/// The session not on the page that started RMTA.
const GONE: &str = "e3838c4f";

/// Tag, start minute, starter (`None`: him), status word and its rule.
const PLANTED: &[(&str, f64, Option<&str>, &str, &str)] = &[
    ("RMTA", 1500.0, Some(GONE), "quiet", "work under it"),
    ("MMSA", 1600.0, None, "quiet", "work under it"),
    ("DCLT", 1700.0, Some("mmsa"), "finished", "said done"),
    ("CPFT", 1800.0, Some("dclt"), "waits for you", "asked you"),
    ("PALT", 1900.0, Some("rmta"), "waits for you", "asked you"),
];

fn data() -> Value {
    let mut sessions = Vec::new();
    let mut facts = Vec::new();
    for &(tag, start, by, word, rule) in PLANTED {
        let id = tag.to_lowercase();
        let value = by.map_or_else(
            || json!({ "kind": "you" }),
            |s| json!({ "kind": "session", "id": s }),
        );
        let starter = json!({ "how": "recorded", "value": value,
                              "place": { "kind": "session_line", "file": format!("{id}.jsonl"), "line": 1 } });
        let status = json!({ "how": "worked out", "value": word, "rule": rule });
        sessions.push(json!({
            "id": id, "tag": tag, "name": format!("session {tag}"),
            "start": start, "end": null, "segs": [[start, start + 20.0]],
            "helpers": [], "waits": [], "steps": [], "owner": [],
            "status": status, "starter": starter,
        }));
        facts.push(json!({ "id": id, "files": [id], "status": status, "starter": starter }));
    }
    json!({
        "replayStart": 1440.0, "replayEnd": NOW, "baseMs": BASE, "madeMs": BASE + NOW * 60_000.0,
        "sessions": sessions, "firstPage": facts, "parts": [], "events": [],
    })
}

/// The page at `NOW`, drawn once at `width` px: its counts and its statements.
fn page(width: f64) -> Result<(Value, Vec<Value>), String> {
    glue::update(&data().to_string()).map_err(|_| "update failed".to_owned())?;
    let set = json!({ "page": "now", "now": NOW, "level": 0, "paused": true, "instant": true });
    glue::input("set", 0.0, 0.0, 0.0, &set.to_string()).map_err(|_| "set failed".to_owned())?;
    glue::frame(1.0, width, 1000.0, 1000.0).map_err(|_| "frame failed".to_owned())?;
    let counts = glue::counts().map_err(|_| "counts failed".to_owned())?;
    let counts: Value = serde_json::from_str(&counts).map_err(|e| e.to_string())?;
    let listed =
        glue::input("statements", 0.0, 0.0, 0.0, "").map_err(|_| "statements failed".to_owned())?;
    let listed: Value = serde_json::from_str(&listed).map_err(|e| e.to_string())?;
    let list = listed
        .get("statements")
        .and_then(Value::as_array)
        .ok_or("no statements")?
        .clone();
    Ok((counts, list))
}

fn text(s: &Value) -> &str {
    s.get("text").and_then(Value::as_str).unwrap_or_default()
}

#[test]
fn both_waits_reach_the_header_count_and_each_box_says_waits_inside() -> Result<(), String> {
    for w in [1870.0, 600.0] {
        let (counts, list) = page(w)?;
        assert_eq!(
            counts.pointer("/waits/text").and_then(Value::as_str),
            Some("2 sessions wait for you"),
            "at {w} px: {counts}"
        );
        let inside = list.iter().filter(|s| text(s) == "1 waits inside").count();
        assert_eq!(inside, 2, "at {w} px: MMSA and RMTA each hold a wait");
    }
    Ok(())
}

#[test]
fn the_box_started_by_a_session_not_on_show_says_so_and_has_no_line_from_him() -> Result<(), String>
{
    for w in [1870.0, 600.0] {
        let (_, list) = page(w)?;
        let about_rmta: Vec<&Value> = list
            .iter()
            .filter(|s| {
                s.pointer("/about/session").and_then(Value::as_str) == Some("rmta")
                    && s.pointer("/about/fact").and_then(Value::as_str) == Some("starter")
            })
            .collect();
        assert!(
            about_rmta.iter().any(|s| text(s).contains("not on show")
                && s.get("mark").and_then(Value::as_str) == Some("recorded")),
            "at {w} px: RMTA's starter is not said as recorded and not on show: {about_rmta:?}"
        );
        assert!(
            !list.iter().any(|s| {
                s.pointer("/about/session").and_then(Value::as_str) == Some("rmta")
                    && text(s).ends_with(" started by you")
            }),
            "at {w} px: a line from him comes to RMTA"
        );
        assert!(
            list.iter().any(|s| {
                s.pointer("/about/session").and_then(Value::as_str) == Some("mmsa")
                    && text(s).ends_with(" started by you")
            }),
            "at {w} px: no line from him to MMSA"
        );
    }
    Ok(())
}
