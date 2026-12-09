//! The screen One coordinator (picture 02; ts-S9; R-090, R-095, R-096, R-098): the coordinator and the sessions it
//! started in columns, "continued by" only between a session and the one that continued it, each box with its word,
//! report time, plan and tokens against its cap, and the side panel. Planted on picture 02's own sessions (the
//! approved picture's titles, words, times, plans and caps); every source removed in turn is drawn as not known.

use picture::layout::input::{PlanStep, ScreenSession, ScreenSideChat, ScreensInput, TakeOverFact};
use picture::screens::{Says, ScreenArgs, is_quote, say, tree};
use truth::said::{Cap, PlanBar, Quote, Report, Word};
use truth::{Basis, Known, Place, Rule, Source, Starter, Why};

/// Midnight UTC of Monday 7 December 2026, the day of picture 02.
const MON: f64 = 1_796_601_600_000.0;
/// The page's time zone of the picture (UTC+5), in minutes east of UTC.
const TZ: f64 = 300.0;
const ROOT: &str = "root";

/// `hh:mm` on that Monday, local time of the picture.
fn at(h: f64, m: f64) -> f64 {
    MON + ((h * 60.0 + m) - TZ) * 60_000.0
}

fn line(id: &str, n: u64) -> Place {
    Place::SessionLine {
        file: format!("{id}.jsonl"),
        line: n,
    }
}

fn session(id: &str, name: &str, by: &str) -> ScreenSession {
    let mut s = ScreenSession::new(id);
    s.name = name.to_owned();
    s.starter = if by.is_empty() {
        Known::recorded(Starter::You, line(id, 1))
    } else {
        Known::recorded(Starter::Session { id: by.to_owned() }, line(id, 1))
    };
    s
}

/// A session the coordinator started: its word, its last report at `hh:mm`, its plan's bar, its tokens and its cap.
fn kid(
    id: &str,
    name: &str,
    word: Word,
    hm: (f64, f64),
    bar: (u32, u32),
    tokens: (f64, f64),
) -> ScreenSession {
    let mut s = session(id, name, ROOT);
    let rule = if word == Word::NewReport {
        Rule::NoMessageFromYouSince
    } else {
        Rule::EndedWithAReport
    };
    s.said.word = Known::worked_out(word, rule);
    s.said.reports = Known::recorded(
        vec![Report {
            ms: at(hm.0, hm.1),
            text: format!("{name}: done."),
        }],
        line(id, 90),
    );
    s.said.plan_bar = Known::recorded(
        PlanBar {
            done: bar.0,
            total: bar.1,
            current: None,
        },
        line(id, 40),
    );
    s.said.tree_tokens = Known::worked_out(tokens.0 * 1e6, Rule::CountedFromFacts);
    s.said.cap = Known::recorded(
        Cap {
            tokens: tokens.1 * 1e6,
            quote: format!("token limit {} M", tokens.1),
        },
        line(id, 2),
    );
    s.said.first_message = Known::recorded(
        format!("Brief: {name}.\nThe rest of the brief."),
        line(id, 1),
    );
    s
}

fn take(by: &str, from: &str) -> TakeOverFact {
    TakeOverFact {
        by: by.to_owned(),
        from: from.to_owned(),
        rule: Rule::SuccessorOfASiblingsJob,
    }
}

/// Picture 02: the coordinator stopped with no report; three sessions it started reported and each was continued by a
/// later session it started, which carries a new report. The data lists them out of the tree's order.
fn picture_02() -> ScreensInput {
    let mut root = session(ROOT, "Harness architecture v2 design gaps", "");
    root.said.word = Known::worked_out(Word::StoppedNoReport, Rule::EndedWithNoReport);
    root.said.reports = Known::recorded(
        vec![Report {
            ms: at(19.0, 31.0),
            text: "Three reading sessions are started and each is waiting until the five-hour limit resets, then begins by itself.".to_owned(),
        }],
        line(ROOT, 300),
    );
    root.said.last_word = Known::recorded(
        Quote {
            ms: at(19.0, 28.0),
            text: "start when limit resets".to_owned(),
        },
        line(ROOT, 290),
    );
    root.said.plan_bar = Known::recorded(
        PlanBar {
            done: 0,
            total: 3,
            current: Some("Check what the reading sessions left and count tokens".to_owned()),
        },
        line(ROOT, 310),
    );
    root.plan = Some(vec![
        step(
            "Check what the reading sessions left and count tokens",
            "in_progress",
        ),
        step("Record the wave in the round's state file", "pending"),
        step("Report the counts and what is left", "pending"),
    ]);
    root.said.tree_tokens = Known::worked_out(98.1e6, Rule::CountedFromFacts);
    root.said.cap = Known::recorded(
        Cap {
            tokens: 110e6,
            quote: "under your 110 M cap".to_owned(),
        },
        line(ROOT, 250),
    );
    root.said.first_message =
        Known::recorded("Find the gaps of the v2 design.".to_owned(), line(ROOT, 1));
    let c1 = "Get and store the lost genetics and chemistry";
    let c2 = "Get and store what the session tree lost";
    let c3 = "Get and store what the kit\u{2019}s other fields lost";
    let sessions = vec![
        root,
        kid("c1", c1, Word::Reported, (19.0, 21.0), (0, 3), (24.0, 32.0)),
        kid(
            "d2",
            "Read the session tree\u{2019}s lost texts, group 1",
            Word::NewReport,
            (23.0, 18.0),
            (2, 5),
            (6.8, 12.5),
        ),
        kid("c2", c2, Word::Reported, (19.0, 12.0), (0, 7), (17.9, 30.0)),
        kid("c3", c3, Word::Reported, (19.0, 7.0), (0, 5), (15.7, 22.0)),
        kid(
            "d1",
            "Read the lost genetics and chemistry texts",
            Word::NewReport,
            (23.0, 22.0),
            (3, 7),
            (4.5, 12.5),
        ),
        kid(
            "d3",
            "Read the kit\u{2019}s other fields\u{2019} lost texts",
            Word::NewReport,
            (23.0, 15.0),
            (2, 6),
            (4.5, 12.0),
        ),
    ];
    ScreensInput {
        made: Known::recorded(
            at(2.0 + 24.0, 58.0),
            Place::Read {
                source: "the session store".to_owned(),
                at_ms: at(26.0, 58.0),
            },
        ),
        sessions,
        take_overs: Some(vec![take("d1", "c1"), take("d2", "c2"), take("d3", "c3")]),
        ..ScreensInput::default()
    }
}

fn step(text: &str, status: &str) -> PlanStep {
    PlanStep {
        text: Some(text.to_owned()),
        status: Some(status.to_owned()),
    }
}

fn screen(input: &ScreensInput) -> tree::Tree {
    tree::tree_at(input, ROOT, Some(TZ))
}

fn texts<'a>(
    t: &'a tree::Tree,
    f: impl Fn(&'a tree::TreeRow) -> &'a truth::Statement,
) -> Vec<&'a str> {
    t.rows.iter().map(|r| f(r).text.as_str()).collect()
}

#[test]
fn the_fixture_gives_picture_02s_boxes_in_columns_with_their_words_times_plans_and_tokens() {
    let t = screen(&picture_02());
    assert_eq!(t.title.text, "Harness architecture v2 design gaps");
    assert_eq!(t.shown.text, "6 sessions it started");
    assert_eq!(
        t.rows
            .iter()
            .map(|r| r.session.as_str())
            .collect::<Vec<_>>(),
        [ROOT, "c1", "d1", "c2", "d2", "c3", "d3"],
        "each continuation follows the session it continued"
    );
    assert_eq!(
        texts(&t, |r| &r.word),
        [
            "stopped, no report",
            "reported",
            "new report",
            "reported",
            "new report",
            "reported",
            "new report"
        ]
    );
    assert_eq!(
        texts(&t, |r| &r.reported),
        [
            "last report Mon 19:31",
            "Mon 19:21",
            "Mon 23:22",
            "Mon 19:12",
            "Mon 23:18",
            "Mon 19:07",
            "Mon 23:15"
        ]
    );
    assert_eq!(
        texts(&t, |r| &r.plan),
        [
            "0 of 3 steps marked done",
            "0 of 3 steps marked done",
            "3 of 7 steps marked done",
            "0 of 7 steps marked done",
            "2 of 5 steps marked done",
            "0 of 5 steps marked done",
            "2 of 6 steps marked done"
        ]
    );
    assert_eq!(
        texts(&t, |r| &r.tokens),
        [
            "98.1 of 110.0 M tokens",
            "24.0 of 32.0 M tokens",
            "4.5 of 12.5 M tokens",
            "17.9 of 30.0 M tokens",
            "6.8 of 12.5 M tokens",
            "15.7 of 22.0 M tokens",
            "4.5 of 12.0 M tokens"
        ]
    );
    let r1 = t.rows.get(1).ok_or("no row 1");
    assert_eq!(
        r1.map(|r| r.reason.text.as_str()),
        Ok("\u{201c}Brief: Get and store the lost genetics and chemistry.\u{201d}"),
        "the first line of its brief"
    );
    for r in &t.rows {
        assert_eq!(
            r.word.topic().map(|a| a.session()),
            Some(r.session.as_str()),
            "the word is about its session"
        );
    }
}

#[test]
fn continued_by_names_only_the_next_row_and_is_worked_out_from_the_take_over() {
    let t = screen(&picture_02());
    let cont = texts(&t, |r| &r.continued_by);
    assert_eq!(
        cont,
        [
            "Not continued",
            "Continued by Read the lost genetics and chemistry texts",
            "Not continued",
            "Continued by Read the session tree\u{2019}s lost texts, group 1",
            "Not continued",
            "Continued by Read the kit\u{2019}s other fields\u{2019} lost texts",
            "Not continued"
        ]
    );
    // every "continued by" names the title of the row right after it, so the page's line joins two neighbours of
    // one column and crosses no other box
    for (i, r) in t.rows.iter().enumerate() {
        if let Some(name) = r.continued_by.text.strip_prefix("Continued by ") {
            let next = t
                .rows
                .get(i.saturating_add(1))
                .map(|n| n.title.text.as_str());
            assert_eq!(next, Some(name), "row {i}");
            assert_eq!(r.continued_by.mark, Basis::WorkedOut);
        }
    }
}

#[test]
fn the_panel_says_how_the_word_is_known_the_plan_the_report_his_last_word_and_the_tokens_against_the_cap()
 {
    let t = screen(&picture_02());
    let p = &t.panel;
    assert!(p.how_word.text.contains("no report follows it"));
    assert_eq!(p.how_word.mark, Basis::WorkedOut);
    assert_eq!(p.why_stopped.text, "Why it stopped is not recorded.");
    assert_eq!(p.why_stopped.mark, Basis::NotKnown);
    assert_eq!(p.plan.text, "3 steps, 0 marked done");
    assert_eq!(
        p.plan_steps
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>(),
        [
            "Check what the reading sessions left and count tokens \u{b7} in progress",
            "Record the wave in the round's state file \u{b7} not begun",
            "Report the counts and what is left \u{b7} not begun"
        ]
    );
    assert_eq!(p.report_at.text, "Mon 19:31");
    assert!(is_quote(&p.last_report));
    assert!(p.last_report.text.contains("five-hour limit resets"));
    assert_eq!(p.word_at.text, "Mon 19:28");
    assert_eq!(p.last_word.text, "\u{201c}start when limit resets\u{201d}");
    assert_eq!(p.tokens.text, "98.1 of 110 M, 89 % of the cap");
    assert_eq!(p.tokens.mark, Basis::WorkedOut);
    assert_eq!(p.cap.text, "\u{201c}under your 110 M cap\u{201d}");
    assert!(is_quote(&p.cap), "the cap in the session's own words");
}

#[test]
fn a_session_with_no_cap_shows_no_cap_in_its_records_and_its_tokens_alone() {
    let mut input = picture_02();
    for s in &mut input.sessions {
        s.said.cap = Known::not_known(Why::SourceAbsent {
            source: Source::Briefs,
        });
    }
    let t = screen(&input);
    assert_eq!(t.panel.cap.text, "No cap in its records");
    assert_eq!(t.panel.cap.mark, Basis::NotKnown);
    assert_eq!(t.panel.tokens.text, "98.1 M");
    assert_eq!(t.panel.tokens.mark, Basis::WorkedOut);
    assert_eq!(
        t.rows.get(1).map(|r| r.tokens.text.as_str()),
        Some("24.0 M tokens")
    );
}

#[test]
fn without_take_overs_in_the_data_whether_it_was_continued_is_not_known_and_no_column_is_joined() {
    let mut input = picture_02();
    input.take_overs = None;
    let t = screen(&input);
    for r in &t.rows {
        assert_eq!(r.continued_by.text, "Whether it was continued: not known");
        assert_eq!(r.continued_by.mark, Basis::NotKnown);
    }
    assert_eq!(
        t.rows
            .iter()
            .map(|r| r.session.as_str())
            .collect::<Vec<_>>(),
        [ROOT, "c1", "d2", "c2", "c3", "d1", "d3"],
        "the data's order: nothing is joined"
    );
}

#[test]
fn a_continuation_by_a_session_outside_the_tree_is_named_as_outside_and_joins_nothing() {
    let mut input = picture_02();
    input
        .sessions
        .push(session("x", "Another coordinator's reader", ""));
    input.take_overs = Some(vec![take("x", "c1")]);
    let t = screen(&input);
    let c1 = t.rows.iter().find(|r| r.session == "c1");
    assert_eq!(
        c1.map(|r| r.continued_by.text.as_str()),
        Some("Continued by Another coordinator's reader, a session outside this tree")
    );
    assert!(!t.rows.iter().any(|r| r.session == "x"));
}

#[test]
fn each_source_removed_is_drawn_as_not_known_and_the_rest_stays() {
    // no desktop app: no reports and no plans
    let mut input = picture_02();
    for s in &mut input.sessions {
        s.said.reports = Known::not_known(Why::SourceAbsent {
            source: Source::AppTools,
        });
        s.said.plan_bar = Known::not_known(Why::SourceAbsent {
            source: Source::AppTools,
        });
        s.plan = None;
    }
    let t = screen(&input);
    for r in &t.rows {
        assert_eq!(r.reported.mark, Basis::NotKnown, "{}", r.reported.text);
        assert_eq!(r.plan.text, "No plan record yet");
        assert_eq!(r.plan.mark, Basis::NotKnown);
        assert_eq!(r.word.mark, Basis::WorkedOut, "the word stays");
        assert_ne!(r.tokens.mark, Basis::NotKnown, "the tokens stay");
    }
    assert_eq!(t.panel.last_report.mark, Basis::NotKnown);
    assert_eq!(t.panel.plan.mark, Basis::NotKnown);
    assert!(t.panel.plan_steps.is_empty());
    // no token count
    let mut input = picture_02();
    for s in &mut input.sessions {
        s.said.tree_tokens = truth::not_sent();
        s.tokens_total = None;
    }
    let t = screen(&input);
    assert_eq!(t.panel.tokens.mark, Basis::NotKnown);
    assert!(t.rows.iter().all(|r| r.tokens.mark == Basis::NotKnown));
    assert!(
        is_quote(&t.panel.cap),
        "the cap is still its record's words"
    );
    // no word
    let mut input = picture_02();
    for s in &mut input.sessions {
        s.said.word = truth::not_sent();
    }
    let t = screen(&input);
    assert!(t.rows.iter().all(|r| r.word.mark == Basis::NotKnown));
    assert_eq!(t.panel.how_word.mark, Basis::NotKnown);
    assert_eq!(t.panel.why_stopped.mark, Basis::NotKnown);
    // his messages not read
    let mut input = picture_02();
    for s in &mut input.sessions {
        s.said.last_word = truth::not_sent();
        s.said.first_message = truth::not_sent();
    }
    let t = screen(&input);
    assert_eq!(t.panel.last_word.mark, Basis::NotKnown);
    assert_eq!(t.panel.word_at.mark, Basis::NotKnown);
    assert!(t.rows.iter().all(|r| r.reason.mark == Basis::NotKnown));
}

#[test]
fn every_statement_carries_the_weakest_mark_under_it_and_a_record() {
    let t = screen(&picture_02());
    for s in t.statements() {
        assert!(s.has_record(), "{:?}", s.text);
        assert_eq!(s.mark, truth::weakest(&s.under), "{:?}", s.text);
    }
}

#[test]
fn a_coordinator_the_data_does_not_hold_says_not_known_and_draws_no_box() {
    let t = tree::tree(&picture_02(), "nobody");
    assert!(t.rows.is_empty());
    assert!(t.statements().iter().all(|s| s.mark == Basis::NotKnown));
    let t = tree::tree(&ScreensInput::default(), "");
    assert!(
        t.statements()
            .iter()
            .all(|s| s.mark == Basis::NotKnown && s.has_record())
    );
}

#[test]
fn with_no_session_named_the_screen_is_of_the_session_nows_headline_names() -> Result<(), String> {
    let args = ScreenArgs {
        tz_minutes: Some(TZ),
        ..ScreenArgs::default()
    };
    let (_, said) = say("02", &picture_02(), &args).ok_or("no screen 02")?;
    let first: Vec<&str> = said.iter().take(4).map(|s| s.text.as_str()).collect();
    assert_eq!(
        first,
        [
            "Harness architecture v2 design gaps",
            "6 sessions it started",
            "Harness architecture v2 design gaps",
            "stopped, no report"
        ]
    );
    assert!(
        said.iter().any(|s| s.text == "Mon 19:21"),
        "the page's time zone is used"
    );
    let named = ScreenArgs {
        session: Some("c1".to_owned()),
        ..args
    };
    let (_, said) = say("tree", &picture_02(), &named).ok_or("no screen tree")?;
    assert_eq!(
        said.get(1).map(|s| s.text.as_str()),
        Some("It started no session")
    );
    Ok(())
}

#[test]
fn the_data_s_first_page_take_overs_are_read_and_its_absence_is_not_sent() -> Result<(), String> {
    let with: ScreensInput = serde_json::from_str(
        r#"{"sessions": [], "firstPage": [{"id": "d1", "takes": {"from": "c1", "rule": "says it is the successor of a job one earlier session of the same starter had", "quote": "the reading successor"}}, {"id": "c1", "takes": null}, {"id": "c2"}]}"#,
    )
    .map_err(|e| e.to_string())?;
    assert_eq!(with.take_overs, Some(vec![take("d1", "c1")]));
    let without: ScreensInput =
        serde_json::from_str(r#"{"sessions": []}"#).map_err(|e| e.to_string())?;
    assert_eq!(without.take_overs, None);
    Ok(())
}

// ---- ts-W4: picture 02's last-record time and side-chat line ------------------------------------------------------------

/// The side chat of picture 02: split from "Get and store what the session tree lost" (c2), archived, 9.5 M of tokens;
/// no record says who started it, so it is no box of the tree.
const SIDE: &str = "s1";

fn archived_flag(id: &str, value: bool) -> Known<bool> {
    Known::recorded(
        value,
        Place::AppRecord {
            file: format!("local_{id}.json"),
            field: truth::AppField::IsArchived,
        },
    )
}

/// Picture 02 with each session's last record (the coordinator's at Mon 23:24, a box's at its report) and c2's side chat.
fn picture_02_with_records() -> ScreensInput {
    let mut input = picture_02();
    for s in &mut input.sessions {
        let last = if s.id == ROOT {
            Some(at(23.0, 24.0))
        } else {
            match &s.said.reports {
                Known::Recorded { value, .. } => value.last().map(|r| r.ms + 60_000.0),
                _ => None,
            }
        };
        if let Some(ms) = last {
            s.last_record = Known::recorded(ms, line(&s.id, 999));
        }
        s.side_chats = Known::worked_out(Vec::new(), Rule::CountedFromFacts);
        if s.id == "c2" {
            s.side_chats = Known::worked_out(
                vec![ScreenSideChat {
                    id: SIDE.to_owned(),
                    place: line(SIDE, 1),
                    archived: archived_flag(SIDE, true),
                }],
                Rule::CountedFromFacts,
            );
        }
    }
    let mut side = ScreenSession::new(SIDE);
    side.name = "Side chat".to_owned();
    side.starter = Known::not_known(Why::NoStarterRecord);
    side.said.tree_tokens = Known::worked_out(9.5e6, Rule::CountedFromFacts);
    side.side_chats = Known::worked_out(Vec::new(), Rule::CountedFromFacts);
    input.sessions.push(side);
    input
}

#[test]
fn the_coordinator_shows_its_last_record_time_and_how_long_before_the_reading() {
    let t = screen(&picture_02_with_records());
    assert_eq!(t.panel.last_record.text, "Mon 23:24, 3 h 34 min ago");
    assert_eq!(
        t.panel.last_record.mark,
        Basis::WorkedOut,
        "how long ago is counted"
    );
    assert_eq!(
        t.rows.first().map(|r| r.last_record.text.as_str()),
        Some("Mon 23:24")
    );
    assert_eq!(
        t.rows.first().map(|r| r.last_record.mark),
        Some(Basis::Recorded)
    );
    assert_eq!(
        texts(&t, |r| &r.last_record).get(1..),
        Some(
            &[
                "Mon 19:22",
                "Mon 23:23",
                "Mon 19:13",
                "Mon 23:19",
                "Mon 19:08",
                "Mon 23:16"
            ][..]
        )
    );
}

#[test]
fn a_side_chat_is_the_line_of_the_session_it_was_split_from_and_its_tokens_are_named_as_left_out() {
    let t = screen(&picture_02_with_records());
    assert_eq!(
        t.rows.len(),
        7,
        "the side chat has no starter record: no box"
    );
    assert_eq!(
        texts(&t, |r| &r.side_chats),
        [
            "No side chat",
            "No side chat",
            "No side chat",
            "1 side chat, archived",
            "No side chat",
            "No side chat",
            "No side chat"
        ]
    );
    let c2 = t.rows.get(3).ok_or("no c2 row");
    assert_eq!(c2.map(|r| r.side_chats.mark), Ok(Basis::WorkedOut));
    assert_eq!(
        t.panel.side_note.text,
        "The side chat\u{2019}s 9.5 M is left out: part of it is copied from the session it was split from."
    );
    assert_eq!(
        t.panel.side_note.mark,
        Basis::NotKnown,
        "the copied part is not separated by any record"
    );
}

#[test]
fn each_source_of_the_last_record_and_the_side_chats_removed_is_drawn_as_not_known() {
    // no dated record in its files
    let mut input = picture_02_with_records();
    for s in &mut input.sessions {
        s.last_record = Known::not_known(Why::NoRecord);
    }
    let t = screen(&input);
    assert!(t.rows.iter().all(|r| r.last_record.mark == Basis::NotKnown));
    assert_eq!(t.panel.last_record.text, "Its last record: not known");
    // the reader sent neither field (a session the first page does not hold, or an older reader)
    let mut input = picture_02();
    let t = screen(&input);
    assert!(t.rows.iter().all(|r| r.last_record.mark == Basis::NotKnown));
    assert!(t.rows.iter().all(|r| r.side_chats.mark == Basis::NotKnown));
    assert_eq!(t.panel.side_note.mark, Basis::NotKnown);
    // no app records: the side chat stays, whether it is archived is not known
    input = picture_02_with_records();
    for s in &mut input.sessions {
        if let Known::WorkedOut { value, .. } = &mut s.side_chats {
            for c in value.iter_mut() {
                c.archived = Known::not_known(Why::SourceAbsent {
                    source: Source::AppRecords,
                });
            }
        }
    }
    let t = screen(&input);
    let c2 = t
        .rows
        .get(3)
        .map(|r| (r.side_chats.text.as_str(), r.side_chats.mark));
    assert_eq!(
        c2,
        Some((
            "1 side chat; whether it is archived is not known",
            Basis::NotKnown
        ))
    );
    // the side chat's own session not in the data: its tokens are not known, the note says tokens without a figure
    input = picture_02_with_records();
    input.sessions.retain(|s| s.id != SIDE);
    let t = screen(&input);
    assert_eq!(
        t.panel.side_note.text,
        "The side chat\u{2019}s tokens are left out: part of it is copied from the session it was split from."
    );
    assert_eq!(t.panel.side_note.mark, Basis::NotKnown);
}

#[test]
fn the_new_statements_follow_every_earlier_one_so_no_place_moves() {
    let plain = screen(&picture_02());
    let full = screen(&picture_02_with_records());
    let a = plain.statements();
    let b = full.statements();
    assert_eq!(b.len(), a.len());
    let rows = full.rows.len();
    let earlier = a.len() - 2 - 2 * rows;
    let tail: Vec<&str> = b
        .get(earlier..)
        .unwrap_or_default()
        .iter()
        .map(|s| s.text.as_str())
        .collect();
    assert_eq!(tail.first().copied(), Some("Mon 23:24, 3 h 34 min ago"));
    assert_eq!(tail.get(2).copied(), Some("Mon 23:24"));
    assert_eq!(tail.get(3).copied(), Some("No side chat"));
    assert_eq!(
        b.get(..earlier)
            .unwrap_or_default()
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>(),
        a.get(..earlier)
            .unwrap_or_default()
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
    );
}
