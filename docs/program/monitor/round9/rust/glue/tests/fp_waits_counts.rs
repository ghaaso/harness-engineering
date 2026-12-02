//! fp-N6: the header's waiting count is traced to the boxes (design gate 21:05, serious 2). Nested waits: a box that
//! waits itself and holds two waiting sessions two levels down, a box with one wait inside, and a waiting session whose
//! box is not on show. The header's count is the boxes' sum (each box that waits counts 1, each note "3 wait inside"
//! its number) plus the ones the header names as not on show; the notes carry their numbers at every width.

use serde_json::{Value, json};

const BASE: f64 = 1_000_000.0;
const NOW: f64 = 2580.0;

/// Tag, start minute, starter (`None`: him), status word and its rule.
const PLANTED: &[(&str, f64, Option<&str>, &str, &str)] = &[
    // a box that waits itself (its holder) and holds two waits two levels down
    ("TOPA", 1500.0, None, "waits for you", "asked you"),
    ("MIDA", 1600.0, Some("topa"), "finished", "said done"),
    ("LOWA", 1700.0, Some("mida"), "waits for you", "asked you"),
    ("LOWB", 1750.0, Some("mida"), "waits for you", "asked you"),
    // a box that holds one wait
    ("TOPB", 1800.0, None, "quiet", "work under it"),
    ("KIDB", 1900.0, Some("topb"), "waits for you", "asked you"),
    // a waiting session that ended before the day began: in no box on show
    ("LATE", 1000.0, None, "waits for you", "asked you"),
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
            "start": start, "end": if tag == "LATE" { json!(1300.0) } else { Value::Null }, "segs": [[start, start + 20.0]],
            "helpers": [], "waits": [], "steps": [], "owner": [],
            "status": status, "starter": starter,
        }));
        facts.push(json!({ "id": id, "files": [id], "status": status, "starter": starter }));
    }
    json!({
        "replayStart": 1440.0, "replayEnd": 2800.0, "baseMs": BASE, "madeMs": BASE + NOW * 60_000.0,
        "sessions": sessions, "firstPage": facts, "parts": [], "events": [],
    })
}

fn page(width: f64) -> Result<(Value, Vec<String>), String> {
    glue::update(&data().to_string()).map_err(|_| "update failed".to_owned())?;
    let set = json!({ "page": "now", "now": NOW, "level": 0, "paused": true, "instant": true });
    glue::input("set", 0.0, 0.0, 0.0, &set.to_string()).map_err(|_| "set failed".to_owned())?;
    glue::frame(1.0, width, 1000.0, 1000.0).map_err(|_| "frame failed".to_owned())?;
    let counts = glue::counts().map_err(|_| "counts failed".to_owned())?;
    let counts: Value = serde_json::from_str(&counts).map_err(|e| e.to_string())?;
    let listed =
        glue::input("statements", 0.0, 0.0, 0.0, "").map_err(|_| "statements failed".to_owned())?;
    let listed: Value = serde_json::from_str(&listed).map_err(|e| e.to_string())?;
    let texts = listed
        .get("statements")
        .and_then(Value::as_array)
        .ok_or("no statements")?
        .iter()
        .filter_map(|s| s.get("text").and_then(Value::as_str).map(str::to_owned))
        .collect();
    Ok((counts, texts))
}

/// The number a note says: "3 wait inside" is 3, "1 waits inside" is 1.
fn noted(t: &str) -> Option<usize> {
    let n = t
        .strip_suffix(" wait inside")
        .or_else(|| t.strip_suffix(" waits inside"))?;
    n.parse().ok()
}

#[test]
fn the_header_count_is_the_sum_of_the_boxes_and_names_what_is_not_on_show() -> Result<(), String> {
    for w in [1870.0, 600.0, 240.0] {
        let (counts, texts) = page(w)?;
        let in_notes: usize = texts.iter().filter_map(|t| noted(t)).sum();
        let own = texts
            .iter()
            .filter(|t| t.as_str() == "waits for you")
            .count();
        let header_n = counts
            .pointer("/waits/n")
            .and_then(Value::as_u64)
            .ok_or("no n")?;
        let off = counts
            .pointer("/waits/notOnShow")
            .and_then(Value::as_u64)
            .ok_or("no notOnShow")?;
        let text = counts
            .pointer("/waits/text")
            .and_then(Value::as_str)
            .unwrap_or_default();
        // TOPA waits itself and holds two (its box), TOPB holds one, LATE is not on show
        assert_eq!(in_notes, 3, "at {w} px: notes {texts:?}");
        assert_eq!(own, 1, "at {w} px: box words {texts:?}");
        assert!(
            texts.iter().any(|t| t == "2 wait inside"),
            "at {w} px: {texts:?}"
        );
        assert!(
            texts.iter().any(|t| t == "1 waits inside"),
            "at {w} px: {texts:?}"
        );
        assert_eq!(header_n, 5, "at {w} px: {counts}");
        assert_eq!(off, 1, "at {w} px: {counts}");
        let boxes_sum = (in_notes + own) as u64;
        assert_eq!(
            header_n,
            boxes_sum + off,
            "at {w} px: header is the boxes' sum and the rest"
        );
        assert_eq!(text, "5 sessions wait for you, 1 not on show", "at {w} px");
    }
    Ok(())
}
