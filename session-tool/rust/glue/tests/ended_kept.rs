//! An ended session stays on show as today's page keeps it (unit fp-M7; S1 and S2 of the first-page verdict). The
//! oracle is today's rule, `endedShown` in `app/src-tauri/front/index.html`: an ended session stays while the reader
//! sends a status for it (recorded, worked out or not known) or its changes, else for 360 minutes after its end. The
//! glue's `state_json` dropped it after 360 minutes whatever the reader sent, so its starter and status, which the
//! state carries, were lost: the box said "not known" and no line came to it.
//!
//! The data has the shapes of the reader's records (`sessions` with `status` and `starter`, `firstPage` with the same
//! facts), none of their text. Driven through the glue's own exports, as the page drives it.

use serde_json::{Value, json};

/// The epoch ms of minute 0.
const BASE: f64 = 1_000_000.0;
/// The day shown starts at minute 1440 (00:00); the page is read and shown at 20:00.
const NOW: f64 = 2640.0;
/// A session that ended at 13:00, seven hours before the page's minute.
const ENDED: &str = "a7e1d0c4";

fn data() -> Value {
    let finished = json!({ "how": "worked out", "value": "finished", "rule": "said done" });
    let you = json!({ "how": "recorded", "value": { "kind": "you" },
                      "place": { "kind": "session_line", "file": "a7e1d0c4.jsonl", "line": 1 } });
    json!({
        "replayStart": 1440.0,
        "replayEnd": NOW,
        "baseMs": BASE,
        "madeMs": BASE + NOW * 60_000.0,
        "sessions": [{
            "id": ENDED, "tag": "OLD", "name": "Ended seven hours ago",
            "start": 1500.0, "end": NOW - 420.0, "segs": [[1500.0, NOW - 420.0]],
            "helpers": [], "waits": [], "steps": [], "owner": [],
            "status": finished, "starter": you,
        }],
        "firstPage": [{ "id": ENDED, "status": finished, "starter": you }],
        "parts": [],
        "events": [],
    })
}

/// The statements of the page at `NOW`, drawn once, about the session `id`'s `fact`: their marks.
fn marks_about(id: &str, fact: &str) -> Result<Vec<String>, String> {
    glue::update(&data().to_string()).map_err(|_| "update failed".to_owned())?;
    let set = json!({ "page": "now", "now": NOW, "level": 0, "paused": true, "instant": true });
    glue::input("set", 0.0, 0.0, 0.0, &set.to_string()).map_err(|_| "set failed".to_owned())?;
    glue::frame(1.0, 1870.0, 1000.0, 1000.0).map_err(|_| "frame failed".to_owned())?;
    let listed =
        glue::input("statements", 0.0, 0.0, 0.0, "").map_err(|_| "statements failed".to_owned())?;
    let listed: Value = serde_json::from_str(&listed).map_err(|e| e.to_string())?;
    let list = listed
        .get("statements")
        .and_then(Value::as_array)
        .ok_or("no statements")?;
    Ok(list
        .iter()
        .filter(|s| {
            s.pointer("/about/session").and_then(Value::as_str) == Some(id)
                && s.pointer("/about/fact").and_then(Value::as_str) == Some(fact)
        })
        .filter_map(|s| s.get("mark").and_then(Value::as_str).map(str::to_owned))
        .collect())
}

#[test]
fn a_session_ended_seven_hours_ago_with_a_status_keeps_its_status() -> Result<(), String> {
    let marks = marks_about(ENDED, "status")?;
    assert!(!marks.is_empty(), "nothing is said of its status");
    assert!(
        marks.iter().all(|m| m == "worked out"),
        "its status is said as {marks:?}, not as the reader worked it out"
    );
    Ok(())
}

#[test]
fn a_session_ended_seven_hours_ago_with_a_starter_keeps_its_starter() -> Result<(), String> {
    let marks = marks_about(ENDED, "starter")?;
    assert!(
        marks.iter().any(|m| m == "recorded"),
        "its recorded starter is not said: {marks:?}"
    );
    assert!(
        marks.iter().all(|m| m != "not known"),
        "its starter is said as not known: {marks:?}"
    );
    Ok(())
}
