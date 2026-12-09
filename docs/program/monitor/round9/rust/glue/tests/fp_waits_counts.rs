//! fp-N6: the header's waiting count is traced to the boxes (design gate 21:05, serious 2). Nested waits: a box that
//! waits itself and holds two waiting sessions two levels down, a box with one wait inside, and a waiting session whose
//! box is not on show. The header's count is the boxes' sum (each box whose word is "asks you" counts 1, each closed
//! box's line "Under it: 3 asking you" its number) plus the ones the header names as not on show; the lines carry their
//! numbers at every width. The planted sessions carry the reader's status and its word as the reader's data carries
//! them today (R-092), so every box is drawn with the face of the approved pictures 01, 12, 13 (r58-1012).

use serde_json::{Value, json};

const BASE: f64 = 1_000_000.0;
const NOW: f64 = 2580.0;

/// Tag, start minute, starter (`None`: him), status, its word on the screens (R-092) and the rule of both, as the reader
/// works them out (`status::word`: asked you gives "asks you", said done "finished", work under it "working").
type Planted = (
    &'static str,
    f64,
    Option<&'static str>,
    &'static str,
    &'static str,
    &'static str,
);
const PLANTED: &[Planted] = &[
    // a box that waits itself (its holder) and holds two waits two levels down
    (
        "TOPA",
        1500.0,
        None,
        "waits for you",
        "asks you",
        "asked you",
    ),
    (
        "MIDA",
        1600.0,
        Some("topa"),
        "finished",
        "finished",
        "said done",
    ),
    (
        "LOWA",
        1700.0,
        Some("mida"),
        "waits for you",
        "asks you",
        "asked you",
    ),
    (
        "LOWB",
        1750.0,
        Some("mida"),
        "waits for you",
        "asks you",
        "asked you",
    ),
    // a box that holds one wait
    ("TOPB", 1800.0, None, "quiet", "working", "work under it"),
    (
        "KIDB",
        1900.0,
        Some("topb"),
        "waits for you",
        "asks you",
        "asked you",
    ),
    // a waiting session that ended (minute 1100) before the page's window opened (NOW - 1440 = 1140): in no box on show
    (
        "LATE",
        1000.0,
        None,
        "waits for you",
        "asks you",
        "asked you",
    ),
];

fn data() -> Value {
    let mut sessions = Vec::new();
    let mut facts = Vec::new();
    for &(tag, start, by, status, word, rule) in PLANTED {
        let id = tag.to_lowercase();
        let value = by.map_or_else(
            || json!({ "kind": "you" }),
            |s| json!({ "kind": "session", "id": s }),
        );
        let starter = json!({ "how": "recorded", "value": value,
                              "place": { "kind": "session_line", "file": format!("{id}.jsonl"), "line": 1 } });
        let status = json!({ "how": "worked out", "value": status, "rule": rule });
        let word = json!({ "how": "worked out", "value": word, "rule": rule });
        sessions.push(json!({
            "id": id, "tag": tag, "name": format!("session {tag}"),
            "start": start, "end": if tag == "LATE" { json!(1100.0) } else { Value::Null }, "segs": [[start, start + 20.0]],
            "helpers": [], "waits": [], "steps": [], "owner": [],
            "status": status, "starter": starter, "word": word,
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

/// The number of waits a closed box's line says: "Under it: 1 finished · 2 asking you" is 2 (pictures 01, 12).
fn noted(t: &str) -> Option<usize> {
    t.strip_prefix("Under it: ")?
        .split(" · ")
        .find_map(|part| part.strip_suffix(" asking you"))?
        .parse()
        .ok()
}

/// The numbers the closed boxes' lines say, in the order drawn. A line is read in one statement, or in the one wrapped
/// form the page draws where the box is too narrow (240 px): the statement "Under it: N" directly followed by the
/// statement "asking you" (ruling of the top session 23:37 UTC on ts-W3; no approved picture covers that width).
fn notes(texts: &[String]) -> Vec<usize> {
    let mut found = Vec::new();
    let mut rest = texts.iter().peekable();
    while let Some(t) = rest.next() {
        if let Some(n) = noted(t) {
            found.push(n);
        } else if let Some(n) = t
            .strip_prefix("Under it: ")
            .and_then(|tail| tail.parse::<usize>().ok())
            .filter(|_| {
                rest.peek()
                    .is_some_and(|next| next.as_str() == "asking you")
            })
        {
            found.push(n);
            rest.next();
        }
    }
    found
}

#[test]
fn the_header_count_is_the_sum_of_the_boxes_and_names_what_is_not_on_show() -> Result<(), String> {
    for w in [1870.0, 600.0, 240.0] {
        let (counts, texts) = page(w)?;
        let notes = notes(&texts);
        let in_notes: usize = notes.iter().sum();
        let own = texts.iter().filter(|t| t.as_str() == "asks you").count();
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
        // Worked out by hand from the scene before the program was run (second ruling on this test,
        // research-tree/build/TOOL-WRAPUP-STATE.md), by two approved changes:
        // - the page shows the 24 hours before now (the owner, 2026-12-03; `boxes::page_start`): minutes 1140 to 2580.
        //   LATE ended at 1100, before that window: not on show. The six others are on show.
        // - Now opens at layer 2 of 3 and gives the middle sessions boxes of their own (pictures 01, 12, 13; r58-1012):
        //   layer 1 is TOPA (asks you) and TOPB (working); layer 2 is MIDA (finished, under TOPA) and KIDB (asks you,
        //   under TOPB). Nothing folds (no two alike in one group). LOWA and LOWB, layer 3, are inside the box of MIDA,
        //   which has no box under it on show and so says "Under it: 2 asking you"; TOPA and TOPB have boxes under them
        //   on show, so neither has an "Under it" line; KIDB has no one under it.
        // So: the word "asks you" 2 (TOPA, KIDB), notes 2 (one line, the one of MIDA, of 2), not on show 1 (LATE), and
        // the header 5 (TOPA, LOWA, LOWB, KIDB, LATE) = 2 + 2 + 1. The three cases: TOPA asks itself with askers under
        // it, MIDA does not ask and has askers inside, LATE asks and is not on show.
        assert_eq!(in_notes, 2, "at {w} px: notes {texts:?}");
        assert_eq!(own, 2, "at {w} px: box words {texts:?}");
        assert_eq!(notes, vec![2], "at {w} px: {texts:?}");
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
