//! The screen Tokens (picture 07; R-098, R-103): per tree and per session against the cap a record states, else "No cap in
//! its records"; the 24-hour total; the plan's meter as the last reading a session made, with its time; every source
//! removed is drawn as not known.

use picture::layout::input::{ScreenSession, ScreensInput};
use picture::screens::{Says, ScreenArgs, say, tokens};
use truth::said::{Cap, Meter, MeterWindow};
use truth::{Basis, Known, Place, Rule, Source, Starter, Why};

const MON: f64 = 1_796_601_600_000.0;
const TZ: f64 = 300.0;

fn at(h: f64, m: f64) -> f64 {
    MON + ((h * 60.0 + m) - TZ) * 60_000.0
}

fn place(id: &str) -> Place {
    Place::SessionLine {
        file: format!("{id}.jsonl"),
        line: 3,
    }
}

fn top(id: &str, name: &str, tokens: f64, cap: Option<f64>) -> ScreenSession {
    let mut s = ScreenSession::new(id);
    s.name = name.to_owned();
    s.starter = Known::recorded(Starter::You, place(id));
    s.said.tree_tokens = Known::worked_out(tokens, Rule::CountedFromFacts);
    s.said.cap = match cap {
        Some(c) => Known::recorded(
            Cap {
                tokens: c,
                quote: format!("under your {} M cap", c / 1e6),
            },
            place(id),
        ),
        None => Known::not_known(Why::SourceAbsent {
            source: Source::Briefs,
        }),
    };
    s
}

fn kid(id: &str, by: &str, name: &str, tokens: f64, cap: Option<f64>) -> ScreenSession {
    let mut s = top(id, name, tokens, cap);
    s.starter = Known::recorded(Starter::Session { id: by.to_owned() }, place(id));
    s
}

fn meter() -> Known<Meter> {
    Known::recorded(
        Meter {
            read_ms: at(2.0, 55.0),
            session: "t1".to_owned(),
            windows: vec![
                MeterWindow {
                    label: "five-hour".to_owned(),
                    percent_used: 71.0,
                    resets: "04:10".to_owned(),
                },
                MeterWindow {
                    label: "week".to_owned(),
                    percent_used: 70.0,
                    resets: "Thu 11:00".to_owned(),
                },
            ],
        },
        place("t1"),
    )
}

fn data() -> ScreensInput {
    ScreensInput {
        made: Known::recorded(
            at(23.0, 0.0),
            Place::Read {
                source: "the session store".to_owned(),
                at_ms: at(23.0, 0.0),
            },
        ),
        sessions: vec![
            top(
                "t1",
                "Harness architecture v2 design gaps",
                98_100_000.0,
                Some(110_000_000.0),
            ),
            kid(
                "k1",
                "t1",
                "Get and store the lost genetics",
                24_000_000.0,
                Some(32_000_000.0),
            ),
            kid(
                "k2",
                "t1",
                "Read the lost texts",
                4_500_000.0,
                Some(12_000_000.0),
            ),
            top(
                "t2",
                "Session tool Rust migration orchestration",
                20_100_000.0,
                None,
            ),
            kid(
                "k3",
                "t2",
                "Build the reader",
                6_000_000.0,
                Some(11_400_000.0),
            ),
        ],
        day: truth::said::DaySaid {
            tokens_24h: Known::worked_out(141_400_000.0, Rule::CountedFromFacts),
            meter: meter(),
            ..truth::said::DaySaid::default()
        },
        ..ScreensInput::default()
    }
}

#[test]
fn the_headline_names_the_tree_that_has_used_the_most_of_its_cap() {
    let t = tokens::tokens_at(&data(), Some(TZ));
    assert_eq!(
        t.headline.text,
        "Harness architecture v2 design gaps and its sessions have used 89 % of their cap"
    );
    assert_eq!(t.total_24h.text, "141.4 M tokens in the last 24 hours");
    assert_eq!(t.total_24h.mark, Basis::WorkedOut);
}

#[test]
fn each_tree_is_drawn_against_its_cap_and_each_session_under_it_against_its_own()
-> Result<(), String> {
    let t = tokens::tokens_at(&data(), Some(TZ));
    let names: Vec<&str> = t.trees.iter().map(|x| x.title.text.as_str()).collect();
    assert_eq!(
        names,
        [
            "Harness architecture v2 design gaps",
            "Session tool Rust migration orchestration"
        ],
        "the biggest first"
    );
    let first = t.trees.first().ok_or("no tree")?;
    assert_eq!(first.used.text, "98.1 M");
    assert_eq!(
        first.cap.text,
        "89 % of its 110.0 M cap, \u{201c}under your 110 M cap\u{201d}"
    );
    assert_eq!(
        first.started.text,
        "2 sessions it started, the fullest is at 75 % of its cap"
    );
    let kids: Vec<(&str, &str)> = first
        .children
        .iter()
        .map(|c| (c.title.text.as_str(), c.used.text.as_str()))
        .collect();
    assert_eq!(
        kids,
        [
            ("Get and store the lost genetics", "24.0 M"),
            ("Read the lost texts", "4.5 M")
        ]
    );
    Ok(())
}

#[test]
fn a_tree_with_no_cap_in_its_records_says_so_and_never_a_made_up_one() -> Result<(), String> {
    let t = tokens::tokens_at(&data(), Some(TZ));
    let second = t.trees.get(1).ok_or("no second tree")?;
    assert_eq!(second.cap.text, "No cap in its records");
    assert_eq!(second.used.text, "20.1 M");
    assert_eq!(
        second.started.text,
        "1 session it started, the fullest is at 53 % of its cap"
    );
    Ok(())
}

#[test]
fn the_meter_is_the_last_reading_with_its_time_and_the_tool_does_not_claim_to_read_it() {
    let t = tokens::tokens_at(&data(), Some(TZ));
    assert_eq!(
        t.meter.text,
        "Your plan's meter, read by a session at 02:55"
    );
    assert_eq!(t.windows_head.text, "2 windows");
    let w: Vec<(&str, &str, &str)> = t
        .windows
        .iter()
        .map(|w| {
            (
                w.label.text.as_str(),
                w.percent.text.as_str(),
                w.resets.text.as_str(),
            )
        })
        .collect();
    assert_eq!(
        w,
        [
            ("Five-hour", "71 %", "resets 04:10"),
            ("Week", "70 %", "resets Thu 11:00")
        ]
    );
    assert_eq!(t.meter_note.mark, Basis::NotKnown);
}

#[test]
fn no_meter_reading_gives_not_known_and_no_windows() {
    let mut input = data();
    input.day.meter = Known::not_known(Why::SourceAbsent {
        source: Source::AppTools,
    });
    let t = tokens::tokens_at(&input, Some(TZ));
    assert_eq!(t.meter.text, "Your plan's meter: not known");
    assert_eq!(t.meter.mark, Basis::NotKnown);
    assert!(t.windows.is_empty());
    assert_eq!(t.windows_head.mark, Basis::NotKnown);
    assert_eq!(t.trees.len(), 2, "the rest of the screen stands");
}

#[test]
fn no_briefs_means_no_cap_anywhere_and_the_headline_says_so() {
    let mut input = data();
    for s in &mut input.sessions {
        s.said.cap = Known::not_known(Why::SourceAbsent {
            source: Source::Briefs,
        });
    }
    let t = tokens::tokens_at(&input, Some(TZ));
    assert_eq!(t.headline.text, "No session states a cap in its records");
    assert!(t.headline.has_record());
    assert!(
        t.trees
            .iter()
            .all(|x| x.cap.text == "No cap in its records")
    );
}

#[test]
fn the_total_of_the_day_not_sent_is_not_known_and_tree_tokens_not_known_are_too() {
    let mut input = data();
    input.day.tokens_24h = Known::not_known(Why::NotSent);
    if let Some(s) = input.sessions.first_mut() {
        s.said.tree_tokens = Known::not_known(Why::NoRecord);
    }
    let t = tokens::tokens_at(&input, Some(TZ));
    assert_eq!(t.total_24h.text, "Tokens in the last 24 hours: not known");
    assert_eq!(
        t.trees.last().map(|x| x.used.mark),
        Some(Basis::NotKnown),
        "unknown tokens come last"
    );
    assert_eq!(
        t.trees
            .last()
            .map(|x| x.cap.text.starts_with("Cap 110.0 M")),
        Some(true)
    );
}

#[test]
fn empty_data_says_not_known_everywhere_and_the_page_gets_every_statement_with_its_record()
-> Result<(), String> {
    let t = tokens::tokens(&ScreensInput::default());
    assert!(t.trees.is_empty());
    assert!(
        t.statements()
            .iter()
            .all(|s| s.mark == Basis::NotKnown && s.has_record())
    );
    let args = ScreenArgs {
        tz_minutes: Some(TZ),
        ..ScreenArgs::default()
    };
    let (_, all) = say("tokens", &data(), &args).ok_or("no screen named tokens")?;
    assert!(all.iter().all(truth::Statement::has_record));
    assert_eq!(
        all.len(),
        tokens::tokens_at(&data(), Some(TZ)).statements().len()
    );
    Ok(())
}
