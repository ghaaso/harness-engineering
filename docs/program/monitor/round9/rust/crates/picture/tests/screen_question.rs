//! The screen A question (picture 03; R-095, R-103): the question in its own words, the report before it, the answers it
//! offers, each statement with how it is known; with no question or no source, "not known" and never a guess.

use picture::layout::input::ScreensInput;
use picture::screens::planted::{self, SESSION};
use picture::screens::{Says, ScreenArgs, question, say};
use truth::said::{Ask, AskFrom, Word};
use truth::{Basis, Known, Place, Rule, Source, Why};

fn texts(q: &question::Question) -> Vec<(String, Basis)> {
    q.statements()
        .into_iter()
        .map(|s| (s.text.clone(), s.mark))
        .collect()
}

fn session_mut(input: &mut ScreensInput) -> Option<&mut picture::layout::input::ScreenSession> {
    input.sessions.iter_mut().find(|s| s.id == SESSION)
}

#[test]
fn the_planted_question_is_said_with_its_report_and_its_two_answers() {
    let q = question::question(&planted::question(), SESSION);
    assert_eq!(
        q.asking.text,
        "Kit build coordinator is asking you a question"
    );
    assert_eq!(q.question.text, "Which way shall I go on?");
    assert_eq!(q.question.mark, Basis::Recorded);
    assert_eq!(q.report.text, "\u{201c}Two ways to go on.\u{201d}");
    assert!(picture::screens::is_quote(&q.report));
    assert_eq!(q.offers.text, "It offers 2 answers");
    let answers: Vec<&str> = q.answers.iter().map(|a| a.text.as_str()).collect();
    assert_eq!(answers, ["The first", "The second"]);
    assert_eq!(
        q.asking.mark,
        Basis::WorkedOut,
        "that it asks is worked out from the word"
    );
}

#[test]
fn the_answer_states_are_not_said_before_they_happened() {
    let q = question::question(&planted::question(), SESSION);
    assert_eq!(q.state.text, "Your answer: not known");
    assert_eq!(q.state.mark, Basis::NotKnown);
    let all = texts(&q);
    for word in ["saved", "delivered", "applied"] {
        assert!(
            all.iter().all(|(t, _)| !t.contains(word)),
            "{word} is said by {all:?}"
        );
    }
}

#[test]
fn the_wait_and_the_time_are_counted_from_the_ask_and_the_reading() {
    let input = planted::question();
    let said = |tz: Option<f64>| {
        let args = ScreenArgs {
            session: Some(SESSION.to_owned()),
            tz_minutes: tz,
            ..ScreenArgs::default()
        };
        say("question", &input, &args).map(|(_, all)| all.get(1).cloned())
    };
    // MADE 1_765_000_000_000 ms is 2025-12-06 05:46:40 UTC; asked 20 minutes before: 05:26
    let utc = said(Some(0.0)).flatten().map(|s| (s.text, s.mark));
    assert_eq!(
        utc,
        Some(("Asked 05:26, waiting 20 min".to_owned(), Basis::WorkedOut))
    );
    let west = said(Some(-300.0)).flatten().map(|s| s.text);
    assert_eq!(west.as_deref(), Some("Asked 00:26, waiting 20 min"));
    let no_zone = said(None).flatten().map(|s| s.text);
    assert_eq!(
        no_zone.as_deref(),
        Some("Asked 20 min before this was read"),
        "no time zone: no time of day is made up"
    );
}

#[test]
fn the_report_quoted_is_the_last_one_written_before_the_question() {
    let mut input = planted::question();
    if let Some(s) = session_mut(&mut input) {
        s.said.reports = Known::recorded(
            vec![
                truth::said::Report {
                    ms: planted::MADE - 90.0 * 60_000.0,
                    text: "An old report".to_owned(),
                },
                truth::said::Report {
                    ms: planted::MADE - 21.0 * 60_000.0,
                    text: "The one before the question".to_owned(),
                },
                truth::said::Report {
                    ms: planted::MADE - 2.0 * 60_000.0,
                    text: "Written after".to_owned(),
                },
            ],
            Place::SessionLine {
                file: "p1.jsonl".to_owned(),
                line: 9,
            },
        );
    }
    let q = question::question(&input, SESSION);
    assert_eq!(q.report.text, "\u{201c}The one before the question\u{201d}");
    if let Some(s) = session_mut(&mut input) {
        s.said.reports = Known::recorded(
            Vec::new(),
            Place::SessionLine {
                file: "p1.jsonl".to_owned(),
                line: 9,
            },
        );
    }
    let none = question::question(&input, SESSION);
    assert_eq!(none.report.text, "No report before the question");
}

#[test]
fn a_question_with_no_offered_answer_says_so_as_a_fact() {
    let mut input = planted::question();
    if let Some(s) = session_mut(&mut input) {
        s.said.asks = Known::recorded(
            vec![Ask {
                ms: planted::MADE - 5.0 * 60_000.0,
                question: "Anything to add?".to_owned(),
                answers: Vec::new(),
                from: AskFrom::Card,
            }],
            Place::SessionLine {
                file: "p1.jsonl".to_owned(),
                line: 12,
            },
        );
    }
    let q = question::question(&input, SESSION);
    assert_eq!(q.offers.text, "It offers no answer");
    assert_eq!(q.offers.mark, Basis::Recorded);
    assert!(q.answers.is_empty());
}

#[test]
fn a_session_that_does_not_ask_is_not_said_to_ask() {
    let mut input = planted::question();
    if let Some(s) = session_mut(&mut input) {
        s.said.word = Known::worked_out(Word::Working, Rule::InATurn);
    }
    let q = question::question(&input, SESSION);
    assert_eq!(
        q.asking.text,
        "Kit build coordinator is not asking you a question now"
    );
    assert!(q.answers.is_empty());
    assert!(
        texts(&q).iter().all(|(t, _)| !t.contains("Which way")),
        "an old question is not shown as waiting"
    );
}

#[test]
fn each_missing_source_leaves_its_statement_not_known_with_its_reason() {
    // no question card or report in the data (a terminal-only Claude Code with no app tools): not known, no guess
    let mut gone = planted::question();
    if let Some(s) = session_mut(&mut gone) {
        s.said.asks = Known::not_known(Why::SourceAbsent {
            source: Source::AppTools,
        });
        s.said.reports = Known::not_known(Why::SourceAbsent {
            source: Source::AppTools,
        });
    }
    let q = question::question(&gone, SESSION);
    assert_eq!(q.question.text, "The question: not known");
    assert_eq!(q.question.mark, Basis::NotKnown);
    assert_eq!(q.report.mark, Basis::NotKnown);
    assert_eq!(q.offers.mark, Basis::NotKnown);
    assert!(q.answers.is_empty());
    assert!(q.question.has_record() && q.report.has_record());
    // no status word: nothing says it asks
    let mut no_word = planted::question();
    if let Some(s) = session_mut(&mut no_word) {
        s.said.word = Known::not_known(Why::NotSent);
    }
    let w = question::question(&no_word, SESSION);
    assert!(
        [&w.asking, &w.question, &w.report]
            .iter()
            .all(|s| s.mark == Basis::NotKnown)
    );
    // no reading time: the wait is not made up, the time of day still stands
    let mut no_read = planted::question();
    no_read.made = Known::not_known(Why::NotSent);
    let args = ScreenArgs {
        session: Some(SESSION.to_owned()),
        tz_minutes: Some(0.0),
        ..ScreenArgs::default()
    };
    let asked = say("question", &no_read, &args).and_then(|(_, all)| all.get(1).cloned());
    assert_eq!(asked.map(|s| s.text).as_deref(), Some("Asked 05:26"));
    // no session of that id: everything not known
    let q = question::question(&planted::question(), "nobody");
    assert!(
        q.statements()
            .iter()
            .all(|s| s.mark == Basis::NotKnown && s.has_record())
    );
    // no data at all
    let q = question::question(&ScreensInput::default(), SESSION);
    assert!(
        q.statements()
            .iter()
            .all(|s| s.mark == Basis::NotKnown && s.has_record())
    );
}

#[test]
fn every_statement_rests_on_a_record_and_carries_the_weakest_mark_under_it() {
    let q = question::question(&planted::question(), SESSION);
    for s in q.statements() {
        assert!(s.has_record(), "{:?}", s.text);
        assert_eq!(s.mark, truth::weakest(&s.under), "{:?}", s.text);
    }
}
