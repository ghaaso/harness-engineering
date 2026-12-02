//! fp-N1 (PLAN.md step 2.9; R-001, R-090, R-009): which sessions are top boxes at Now, and how their waits and starters
//! reach the page. The data plants the shapes of his live sessions of 2 Dec (rust-handback/fp-N0.md, read by fp-N1): a
//! root he started holding a session that waits two levels down (MMSA, DCLT, CPFT), and a root started by a session
//! not on the page (RMTA, by e3838c4f) holding a session that waits (PALT). Every expected value is that record, never
//! the new code's output (FM-01): the top boxes are the sessions he started and the ones whose starter is not on show;
//! a line comes from him only to his; a box with a wait inside says "waits inside"; the header counts both waits; and
//! the box whose starter is not on show says so, beside its "waits inside", at the first page's widths. On build the
//! starter shared the one note after the word and lost it to "waits inside" (and to the width): the last tests fail.

use picture::layout::hits::BoxKind;
use picture::layout::input::{Config, Day, FileFacts, Level, Memory, SessionState, State};
use picture::layout::text::ApproxMeasure;
use picture::layout::{Ctx, Picture, layout_picture};
use serde_json::json;
use truth::{Basis, Fact, Known, Place, Rule, Starter, Status};

type Res = Result<(), String>;

/// The minute on show: day 0, 16:40.
const NOW: f64 = 1000.0;
/// The session not on the page that started RMTA.
const GONE: &str = "e3838c4f";

#[derive(Clone, Copy)]
enum By {
    You,
    Session(&'static str),
}

/// Tag (its id is the tag in lower case), start minute, starter, status word.
const SESSIONS: &[(&str, f64, By, Status)] = &[
    ("RMTA", 100.0, By::Session(GONE), Status::Quiet),
    ("MMSA", 200.0, By::You, Status::Quiet),
    ("DCLT", 300.0, By::Session("mmsa"), Status::Finished),
    ("CPFT", 400.0, By::Session("dclt"), Status::WaitsForYou),
    ("PALT", 500.0, By::Session("rmta"), Status::WaitsForYou),
    ("PRAC", 600.0, By::You, Status::Finished),
];

fn id(tag: &str) -> String {
    tag.to_lowercase()
}

fn starter(tag: &str, by: By) -> Known<Starter> {
    let place = Place::SessionLine {
        file: format!("{}.jsonl", id(tag)),
        line: 1,
    };
    match by {
        By::You => Known::recorded(Starter::You, place),
        By::Session(s) => Known::recorded(Starter::Session { id: s.to_string() }, place),
    }
}

fn rule(s: Status) -> Rule {
    match s {
        Status::Working => Rule::InATurn,
        Status::WaitsForYou => Rule::AskedYou,
        Status::Quiet => Rule::WorkUnderIt,
        Status::Finished => Rule::SaidDone,
        Status::Abandoned => Rule::LeftUnfinished,
    }
}

fn day() -> Result<Day, String> {
    let sessions: Vec<serde_json::Value> = SESSIONS
        .iter()
        .map(|(tag, start, _, _)| {
            json!({ "id": id(tag), "tag": tag, "name": format!("session {tag}"), "start": start, "end": null,
                    "segs": [[start, start + 30.0]], "helpers": [], "waits": [] })
        })
        .collect();
    let names: Vec<String> = (0..7).map(|d| format!("Day {d}")).collect();
    serde_json::from_value(json!({
        "wkDay": 1440.0, "dayNames": names, "sessions": sessions, "parts": {}, "away": [],
    }))
    .map_err(|e| format!("the day does not load: {e}"))
}

fn state() -> State {
    let sessions = SESSIONS
        .iter()
        .map(|&(tag, _, by, w)| SessionState {
            id: id(tag),
            tag: tag.to_string(),
            state: "quiet".to_string(),
            status: Known::worked_out(w, rule(w)),
            starter: starter(tag, by),
            ..SessionState::default()
        })
        .collect();
    State {
        clock: "16:40".into(),
        day: "Day 0".into(),
        sessions,
        ..State::default()
    }
}

/// The first page at `width` px.
fn first_page(width: f64) -> Result<Picture, String> {
    let (day, st, files) = (day()?, state(), FileFacts::default());
    let cfg = Config {
        now: NOW,
        level: Level::All,
        max_w: Some(width),
        ..Config::default()
    };
    let ctx = Ctx {
        day: &day,
        state: &st,
        cfg: &cfg,
        files: &files,
        measure: &ApproxMeasure,
    };
    let p = layout_picture(&ctx, &mut Memory::default()).map_err(|e| format!("{e:?}"))?;
    if p.missing {
        return Err("the picture is missing".into());
    }
    Ok(p)
}

/// The first page's widths: the wide screen, and the narrow one the boxes wrap in (R-009).
const WIDTHS: [f64; 2] = [1870.0, 600.0];

fn texts(p: &Picture) -> Vec<&str> {
    p.list
        .statements()
        .iter()
        .map(|s| s.text.as_str())
        .collect()
}

/// The statements about `session`'s starter, with their marks.
fn starter_said<'a>(p: &'a Picture, session: &str) -> Vec<(&'a str, Basis)> {
    p.list
        .statements()
        .iter()
        .filter(|s| {
            s.topic()
                .is_some_and(|a| a.session() == session && a.fact() == Fact::Starter)
        })
        .map(|s| (s.text.as_str(), s.mark))
        .collect()
}

#[test]
fn the_top_boxes_are_his_sessions_and_the_one_whose_starter_is_not_on_show() -> Res {
    for w in WIDTHS {
        let p = first_page(w)?;
        let mut top: Vec<String> = p
            .boxes
            .iter()
            .filter(|b| b.kind == BoxKind::Session)
            .map(|b| b.tag.clone())
            .collect();
        top.sort();
        assert_eq!(top, ["MMSA", "PRAC", "RMTA"], "at {w} px");
    }
    Ok(())
}

#[test]
fn a_line_comes_from_him_only_to_the_sessions_he_started() -> Res {
    for w in WIDTHS {
        let p = first_page(w)?;
        let t = texts(&p);
        for his in ["MMSA started by you", "PRAC started by you"] {
            assert!(t.contains(&his), "at {w} px: no line says {his:?}: {t:?}");
        }
        assert!(
            !t.iter().any(|s| s.starts_with("RMTA started by")),
            "at {w} px: a line comes to RMTA: {t:?}"
        );
    }
    Ok(())
}

#[test]
fn the_header_counts_the_waits_two_levels_down_and_in_the_box_whose_starter_is_not_on_show() -> Res
{
    for w in WIDTHS {
        let p = first_page(w)?;
        let mut counted: Vec<&str> = p
            .header
            .counts
            .waits
            .sessions
            .iter()
            .map(|(_, t)| t.as_str())
            .collect();
        counted.sort_unstable();
        assert_eq!(counted, ["CPFT", "PALT"], "at {w} px");
        assert_eq!(
            p.header.counts.waits.statement.text, "2 sessions wait for you",
            "at {w} px"
        );
    }
    Ok(())
}

#[test]
fn each_box_holding_a_wait_says_waits_inside() -> Res {
    for w in WIDTHS {
        let p = first_page(w)?;
        let n = texts(&p).iter().filter(|t| **t == "1 waits inside").count();
        assert_eq!(n, 2, "at {w} px: MMSA and RMTA hold a wait");
    }
    Ok(())
}

#[test]
fn the_box_whose_starter_is_not_on_show_says_so_beside_its_wait_inside() -> Res {
    for w in WIDTHS {
        let p = first_page(w)?;
        let said = starter_said(&p, "rmta");
        let tab: Vec<&(&str, Basis)> = said
            .iter()
            .filter(|(t, _)| t.contains("not on show"))
            .collect();
        assert_eq!(tab.len(), 1, "at {w} px: {said:?}");
        assert!(
            tab.iter()
                .all(|(t, m)| *m == Basis::Recorded
                    && (t.contains(GONE) || *t == "starter not on show")),
            "at {w} px: {tab:?}"
        );
    }
    Ok(())
}

#[test]
fn a_box_his_line_shows_carries_no_starter_tab() -> Res {
    for w in WIDTHS {
        let p = first_page(w)?;
        for s in ["mmsa", "prac"] {
            let said = starter_said(&p, s);
            assert!(
                said.iter().all(|(t, _)| t.ends_with("started by you")),
                "at {w} px, {s}: {said:?}"
            );
        }
    }
    Ok(())
}
