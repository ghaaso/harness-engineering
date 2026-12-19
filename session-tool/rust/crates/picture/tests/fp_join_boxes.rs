//! fp-M5c's oracle (PLAN.md step 2.7; R-091, R-090, R-028, R-031): one session, one box. The reader joins the files of
//! one session (a fork, a clear, the app's continuation: `firstPage[].files`) and the glue passes them in the day
//! (`sessionFiles`); the picture draws each such session as one box, on Now and in History, keyed by its first file;
//! a file the reader joined to no other stays its own box, whatever its tag or name (never a guess).
//!
//! The data plants the shapes fp-M1 found live (a pair of files, as 34bdbece and f0150aac, drawn as two top boxes) and
//! fp-M5's three-file chain, with the facts on every file of a session as the glue gives them. Every expected value is
//! the planted record (FM-01). On build (no `sessionFiles` in the day, a box per file) the pair and the chain are five
//! top boxes, and the session the pair's second file started floats under it: the tests below fail there.

use picture::layout::boxes::{BoxId, box_level_at, layers};
use picture::layout::hits::BoxKind;
use picture::layout::input::{
    Config, Day, FileFacts, Level, Memory, SessionFiles, SessionState, State,
};
use picture::layout::text::ApproxMeasure;
use picture::layout::{Ctx, Picture, layout_picture};
use serde_json::json;
use truth::{Known, Place, Rule, Starter, Status, Why};

type Res = Result<(), String>;

/// The minute on show: day 0, 16:40.
const NOW: f64 = 1000.0;

/// One planted file: id, tag, start, end, helpers it started.
type File = (&'static str, &'static str, f64, Option<f64>, usize);

/// The pair: one session he started, cleared and gone on in a second file, which then started KID. The first file has
/// no state at `NOW` (ended long before); the session waits for him (its second file's record).
const PAIR: [File; 2] = [
    ("34bdbece", "HERW", 100.0, Some(300.0), 1),
    ("f0150aac", "HER2", 300.0, None, 1),
];
/// The chain: one session in three files, joined by its fork and clear records; it works now.
const CHAIN: [File; 3] = [
    ("8cc1608b", "CHN1", 400.0, Some(500.0), 1),
    ("08ef62f2", "CHN2", 500.0, Some(600.0), 1),
    ("7a07b86e", "CHN3", 600.0, None, 1),
];
/// A session the pair's second file started (recorded): inside the pair's box.
const KID: File = ("1b7426f3", "KIDS", 650.0, None, 0);
/// A file the reader joined to no other, named and tagged like the pair: its own box (R-090).
const LONE: File = ("89f78c7f", "HER3", 700.0, None, 0);

fn all() -> Vec<File> {
    PAIR.iter()
        .chain(CHAIN.iter())
        .chain([KID, LONE].iter())
        .copied()
        .collect()
}

/// The reader's sessions as their files (`firstPage[].id` is the last file's): the pair, the chain, and the kid and
/// the lone file as sessions of one file each.
fn session_files() -> serde_json::Value {
    json!([
        { "id": "f0150aac", "files": ["34bdbece", "f0150aac"] },
        { "id": "7a07b86e", "files": ["8cc1608b", "08ef62f2", "7a07b86e"] },
        { "id": KID.0, "files": [KID.0] },
        { "id": LONE.0, "files": [LONE.0] },
    ])
}

/// The day as the glue hands it to the layout: one session per file, `sessionFiles` beside them (or not, as on build).
fn day(with_files: bool) -> Result<Day, String> {
    let sessions: Vec<serde_json::Value> = all()
        .iter()
        .map(|&(id, tag, start, end, helpers)| {
            let hs: Vec<serde_json::Value> = (0..helpers)
                .map(|k| {
                    json!({ "id": format!("{id}-h{k}"), "kind": "Explore", "model": "haiku",
                                 "start": start + 1.0, "end": start + 2.0, "parts": [] })
                })
                .collect();
            json!({ "id": id, "tag": tag, "name": "session HER", "start": start, "end": end,
                    "segs": [[start, start + 30.0]], "helpers": hs, "waits": [] })
        })
        .collect();
    let names: Vec<String> = (0..7).map(|d| format!("Day {d}")).collect();
    let mut d = json!({ "wkDay": 1440.0, "dayNames": names, "sessions": sessions, "parts": {}, "away": [] });
    if with_files && let Some(o) = d.as_object_mut() {
        o.insert("sessionFiles".into(), session_files());
    }
    serde_json::from_value(d).map_err(|e| format!("the day does not load: {e}"))
}

fn place(id: &str) -> Place {
    Place::SessionLine {
        file: format!("{id}.jsonl"),
        line: 1,
    }
}

/// One file's state with its session's facts (the glue gives every file of a session the session's facts).
fn state_of(id: &str, tag: &str, word: Status, starter: Known<Starter>) -> SessionState {
    let rule = match word {
        Status::Working => Rule::InATurn,
        Status::WaitsForYou => Rule::AskedYou,
        Status::Quiet => Rule::JustStopped,
        Status::Finished => Rule::SaidDone,
        Status::Abandoned => Rule::LeftUnfinished,
    };
    SessionState {
        id: id.into(),
        tag: tag.into(),
        state: "quiet".into(),
        status: Known::worked_out(word, rule),
        starter,
        ..SessionState::default()
    }
}

/// The state at `NOW`: the pair's first file has none (ended long before); the chain's first and last files have
/// one (its middle file none), each with the chain's facts; KID started by the pair's second file; LONE not known.
fn state() -> State {
    let you = |id: &str| Known::recorded(Starter::You, place(id));
    let sessions = vec![
        state_of("f0150aac", "HER2", Status::WaitsForYou, you("34bdbece")),
        state_of("8cc1608b", "CHN1", Status::Working, you("8cc1608b")),
        state_of("7a07b86e", "CHN3", Status::Working, you("8cc1608b")),
        state_of(
            KID.0,
            KID.1,
            Status::Quiet,
            Known::recorded(
                Starter::Session {
                    id: "f0150aac".into(),
                },
                place(KID.0),
            ),
        ),
        state_of(
            LONE.0,
            LONE.1,
            Status::Quiet,
            Known::not_known(Why::NoStarterRecord),
        ),
    ];
    State {
        clock: "16:40".into(),
        day: "Day 0".into(),
        sessions,
        ..State::default()
    }
}

fn picture(day: &Day, history: bool) -> Result<Picture, String> {
    let (st, files) = (state(), FileFacts::default());
    let cfg = Config {
        now: NOW,
        level: Level::All,
        history,
        max_w: Some(1870.0),
        ..Config::default()
    };
    let ctx = Ctx {
        day,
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

/// The session boxes drawn, by tag, sorted.
fn drawn(p: &Picture) -> Vec<String> {
    let mut t: Vec<String> = p
        .boxes
        .iter()
        .filter(|b| b.kind == BoxKind::Session)
        .map(|b| b.tag.clone())
        .collect();
    t.sort();
    t
}

fn index(day: &Day, id: &str) -> Result<usize, String> {
    day.sessions
        .iter()
        .position(|s| s.id == id)
        .ok_or_else(|| format!("{id} is not in the day"))
}

/// One box per session: the pair at its first file, the chain at its first file, the lone file at itself; KID inside.
const TOP: [&str; 3] = ["CHN1", "HER3", "HERW"];

#[test]
fn now_draws_one_box_per_session() -> Res {
    let got = drawn(&picture(&day(true)?, false)?);
    if got != TOP {
        return Err(format!("Now draws {got:?}, the sessions are {TOP:?}"));
    }
    Ok(())
}

#[test]
fn history_draws_one_box_per_session() -> Res {
    let got = drawn(&picture(&day(true)?, true)?);
    if got != TOP {
        return Err(format!("History draws {got:?}, the sessions are {TOP:?}"));
    }
    Ok(())
}

#[test]
fn a_joined_session_is_one_box_with_its_word_from_its_latest_file() -> Res {
    let d = day(true)?;
    let level = box_level_at(&d.sessions, &state().sessions, &[], &[], NOW);
    let ids: Vec<&str> = level.boxes.iter().map(|b| b.id.0.as_str()).collect();
    if ids != ["34bdbece", "8cc1608b", "89f78c7f"] {
        return Err(format!("the first page's boxes are {ids:?}"));
    }
    let (pair, chain) = match level.boxes.as_slice() {
        [p, c, _] => (p, c),
        _ => return Err("three boxes expected".into()),
    };
    // the pair: KID inside (started by its second file), the word and its record from the second file, both helpers
    let want = vec![index(&d, "34bdbece")?, index(&d, KID.0)?];
    if pair.members != want || pair.holder != index(&d, "f0150aac")? || pair.helpers != 2 {
        return Err(format!(
            "pair: members {:?} (want {want:?}), holder {}, helpers {}",
            pair.members, pair.holder, pair.helpers
        ));
    }
    if pair.status != Known::worked_out(Status::WaitsForYou, Rule::AskedYou)
        || !matches!(
            pair.starter,
            Known::Recorded {
                value: Starter::You,
                ..
            }
        )
        || !pair.waits_inside.is_empty()
    {
        return Err(format!(
            "pair: {:?}, {:?}, waits inside {:?}",
            pair.status, pair.starter, pair.waits_inside
        ));
    }
    // the chain: one session, nothing inside it (no chevron, no "works inside"), its word from its last file
    if chain.members != [index(&d, "8cc1608b")?]
        || chain.holder != index(&d, "7a07b86e")?
        || chain.helpers != 3
        || chain.works_inside
        || chain.status != Known::worked_out(Status::Working, Rule::InATurn)
    {
        return Err(format!(
            "chain: members {:?}, holder {}, helpers {}, works inside {}, {:?}",
            chain.members, chain.holder, chain.helpers, chain.works_inside, chain.status
        ));
    }
    Ok(())
}

#[test]
fn a_starter_naming_any_file_of_a_session_names_the_session() -> Res {
    let d = day(true)?;
    let l = layers(&d.sessions, &state().sessions, &[], &[], NOW);
    let head = index(&d, "34bdbece")?;
    let kid = l.starter.get(index(&d, KID.0)?).copied().flatten();
    let second = l.starter.get(index(&d, "f0150aac")?).copied().flatten();
    if kid != Some(head) || second.is_some() {
        return Err(format!(
            "KID's starter {kid:?} (want the pair at {head}); the pair's second file {second:?} (want none: he started the session)"
        ));
    }
    // opening the pair shows KID as its one box
    let open = box_level_at(
        &d.sessions,
        &state().sessions,
        &[],
        &[BoxId("34bdbece".into())],
        NOW,
    );
    let ids: Vec<&str> = open.boxes.iter().map(|b| b.id.0.as_str()).collect();
    if ids != [KID.0] {
        return Err(format!("the pair opens to {ids:?}"));
    }
    Ok(())
}

#[test]
fn a_box_keeps_its_id_when_the_session_goes_on_in_a_new_file() -> Res {
    let d = day(true)?;
    for m in [200.0, NOW] {
        let level = box_level_at(&d.sessions, &state().sessions, &[], &[], m);
        if level.boxes.first().map(|b| b.id.0.as_str()) != Some("34bdbece") {
            return Err(format!(
                "at minute {m} the first box is {:?}",
                level.boxes.first().map(|b| &b.id)
            ));
        }
    }
    Ok(())
}

#[test]
fn a_file_two_sessions_name_joins_neither() -> Res {
    let all: Vec<SessionFiles> = serde_json::from_value(json!([
        { "id": "b", "files": ["a", "b"] },
        { "id": "d", "files": ["a", "c", "d"] },
    ]))
    .map_err(|e| e.to_string())?;
    let owner = SessionFiles::owners(&all);
    let got: Vec<(&str, &str)> = owner.into_iter().collect();
    if got != [("b", "b"), ("c", "d"), ("d", "d")] {
        return Err(format!("owners {got:?}"));
    }
    Ok(())
}

#[test]
fn a_file_the_reader_joined_to_none_stays_its_own_box() -> Res {
    let d = day(true)?;
    let lone = d.sessions.get(index(&d, LONE.0)?).ok_or("LONE")?;
    let pair = d.sessions.get(index(&d, "34bdbece")?).ok_or("pair")?;
    if lone.joined.as_deref() != Some(LONE.0) || pair.joined.as_deref() != Some("f0150aac") {
        return Err(format!(
            "joined: LONE {:?}, pair {:?}",
            lone.joined, pair.joined
        ));
    }
    // with no `sessionFiles` no file is joined: every file is its own session (nothing guessed from tags or names)
    let plain = day(false)?;
    if plain.sessions.iter().any(|s| s.joined.is_some()) {
        return Err("a file joined with no sessionFiles".into());
    }
    let level = box_level_at(&plain.sessions, &state().sessions, &[], &[], NOW);
    if level.boxes.len() != 6 {
        return Err(format!(
            "{} boxes without the join, want 6 (one per file but KID)",
            level.boxes.len()
        ));
    }
    Ok(())
}
