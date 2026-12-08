//! ts-S16 (R-001 as changed; the owner's pictures 01 to 14): every drawn word, tip and statement of every view names a
//! session by its title, never by its code; the code stays the key of a click. The data plants codes that no title
//! holds, so a code in any text is a code the layout wrote. The same scan on the layout with titles off finds the
//! codes, so the scan can see them.

use picture::layout::draw::{Element, Layer};
use picture::layout::input::{Config, Day, FileFacts, FileUse, Level, Memory, SessionState, State};
use picture::layout::text::ApproxMeasure;
use picture::layout::{Ctx, Picture, layout_picture};
use serde_json::json;
use truth::{Known, Place, Rule, Starter, Status};

type Res = Result<(), String>;

const NOW: f64 = 1000.0;
/// (code, title, start, starter code or none)
const SESSIONS: &[(&str, &str, f64, Option<&str>)] = &[
    ("QZX1", "Fix the login form", 100.0, None),
    ("QZX2", "Check the invoice export", 200.0, Some("QZX1")),
    ("QZX3", "Write the release notes", 300.0, None),
];

fn id(tag: &str) -> String {
    tag.to_lowercase()
}

fn day() -> Result<Day, String> {
    let sessions: Vec<serde_json::Value> = SESSIONS
        .iter()
        .map(|(tag, name, start, _)| {
            json!({ "id": id(tag), "tag": tag, "name": name, "start": start, "end": null,
                    "segs": [[start, start + 30.0]],
                    "helpers": [{ "id": format!("h{tag}"), "kind": "Explore", "model": "Haiku", "start": start,
                                  "end": start + 20.0, "parts": ["f1"] }],
                    "waits": [] })
        })
        .collect();
    let names: Vec<String> = (0..7).map(|d| format!("Day {d}")).collect();
    serde_json::from_value(json!({
        "wkDay": 1440.0, "dayNames": names, "sessions": sessions, "away": [],
        "parts": {
            "hook:a": { "name": "Tier hook", "group": "Hooks" },
            "f1": { "name": "login.rs", "group": "Scripts", "file": "src/login.rs" }
        },
    }))
    .map_err(|e| format!("the day does not load: {e}"))
}

fn state() -> State {
    let sessions = SESSIONS
        .iter()
        .map(|&(tag, _, _, by)| SessionState {
            id: id(tag),
            tag: tag.to_string(),
            state: "working".to_string(),
            status: Known::worked_out(Status::Working, Rule::InATurn),
            starter: by.map_or_else(
                || {
                    Known::recorded(
                        Starter::You,
                        Place::SessionLine {
                            file: format!("{}.jsonl", id(tag)),
                            line: 1,
                        },
                    )
                },
                |b| {
                    Known::recorded(
                        Starter::Session { id: id(b) },
                        Place::SessionLine {
                            file: format!("{}.jsonl", id(tag)),
                            line: 1,
                        },
                    )
                },
            ),
            marks: vec![picture::layout::input::Mark {
                tag: tag.to_string(),
                part: "hook:a".into(),
                result: if tag == "QZX1" { "failed" } else { "refused" }.into(),
            }],
            ..SessionState::default()
        })
        .collect();
    State {
        clock: "16:40".into(),
        day: "Day 0".into(),
        sessions,
        marks: vec![picture::layout::input::Mark {
            tag: "QZX1".into(),
            part: "hook:a".into(),
            result: "failed".into(),
        }],
        ..State::default()
    }
}

fn cfg(level: Level, open: &str, group: Option<&[&str]>, titles: bool) -> Config {
    Config {
        now: NOW,
        level,
        open: open.to_string(),
        group: group.map(|g| g.iter().map(|t| (*t).to_string()).collect()),
        max_w: Some(1870.0),
        files_of: vec![FileUse {
            part: "f1".into(),
            last: 900.0,
        }],
        titles,
        ..Config::default()
    }
}

fn picture(cfg: &Config) -> Result<Picture, String> {
    let (day, st, files) = (day()?, state(), FileFacts::default());
    let ctx = Ctx {
        day: &day,
        state: &st,
        cfg,
        files: &files,
        measure: &ApproxMeasure,
    };
    let p = layout_picture(&ctx, &mut Memory::default()).map_err(|e| format!("{e:?}"))?;
    if p.missing {
        return Err("the picture is missing".into());
    }
    Ok(p)
}

/// Every word of the drawing a person can read: text content, pop-up tips of the keyed nodes, the statements, the
/// way back and the header's sentence on several sessions.
fn words(p: &Picture) -> Result<Vec<String>, String> {
    fn walk(e: &Element, out: &mut Vec<String>) {
        if let Some(t) = &e.text {
            out.push(t.clone());
        }
        for (k, v) in &e.attrs {
            if k == "tip"
                && let picture::layout::draw::Decoded::Str(s) = v
            {
                out.push(s.clone());
            }
        }
        for c in &e.children {
            walk(c, out);
        }
    }
    let mut out = Vec::new();
    for layer in [Layer::Nodes, Layer::Lines, Layer::Over] {
        for e in p.list.decode(layer).map_err(|e| format!("{e:?}"))? {
            walk(&e, &mut out);
        }
    }
    out.extend(p.list.statements().iter().map(|s| s.text.clone()));
    out.extend(p.header.path.iter().map(|s| s.label.clone()));
    out.push(p.header.rel.clone());
    Ok(out)
}

fn codes_in(p: &Picture) -> Result<Vec<String>, String> {
    Ok(words(p)?
        .into_iter()
        .filter(|w| SESSIONS.iter().any(|(tag, ..)| w.contains(tag)))
        .collect())
}

const VIEWS: &[(&str, Level, &str, Option<&[&str]>)] = &[
    ("all sessions", Level::All, "", None),
    ("hooks", Level::Hooks, "", None),
    ("one session", Level::Session, "QZX2", None),
    ("a group", Level::Session, "", Some(&["QZX1", "QZX2"])),
    ("its files", Level::Files, "QZX2", None),
];

#[test]
fn no_view_draws_a_session_code() -> Res {
    let mut bad = Vec::new();
    for (name, level, open, group) in VIEWS {
        let p = picture(&cfg(*level, open, *group, true))?;
        for w in codes_in(&p)? {
            bad.push(format!("{name}: {w}"));
        }
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(format!("codes drawn: {bad:?}"))
    }
}

#[test]
fn the_scan_sees_the_codes_when_titles_are_off() -> Res {
    for (name, level, open, group) in VIEWS {
        if codes_in(&picture(&cfg(*level, open, *group, false))?)?.is_empty() {
            return Err(format!(
                "{name}: the scan found no code in the frozen layout"
            ));
        }
    }
    Ok(())
}

#[test]
fn the_titles_are_drawn_where_the_codes_were() -> Res {
    for (name, level, open, group) in VIEWS {
        let p = picture(&cfg(*level, open, *group, true))?;
        let w = words(&p)?.join(" | ");
        let any = SESSIONS.iter().any(|(_, title, ..)| w.contains(title));
        if !any {
            return Err(format!("{name}: no title is drawn: {w}"));
        }
    }
    Ok(())
}

#[test]
fn a_click_still_names_the_session_by_its_code() -> Res {
    let p = picture(&cfg(Level::All, "", None, true))?;
    if p.boxes.iter().any(|b| b.tag == "QZX1") {
        Ok(())
    } else {
        Err("no box is keyed by the code".into())
    }
}
