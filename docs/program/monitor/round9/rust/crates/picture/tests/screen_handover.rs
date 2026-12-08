//! Hand over (picture 09; R-100): the list made from the records with no model; each row its own statements; a source
//! that is not there leaves a row out or says "not known" with the reason.

use picture::layout::input::{ScreenSession, ScreensInput};
use picture::screens::planted::{self, CHILD, MADE, SESSION};
use picture::screens::{Says, ScreenArgs, handover, say};
use truth::said::{Ask, AskFrom, PlanBar, Quote, Report, Under, Word};
use truth::{Basis, Known, Place, Rule, Source};

const MIN: f64 = 60_000.0;

fn line(session: &str, n: u64) -> Place {
    Place::SessionLine {
        file: format!("{session}.jsonl"),
        line: n,
    }
}

fn session_mut<'a>(input: &'a mut ScreensInput, id: &str) -> Option<&'a mut ScreenSession> {
    input.sessions.iter_mut().find(|s| s.id == id)
}

/// The planted tree with its coordinator stopped and the session it started reported.
fn stopped_tree() -> ScreensInput {
    let mut input = planted::handover();
    if let Some(s) = session_mut(&mut input, SESSION) {
        s.said.word = Known::worked_out(Word::StoppedNoReport, Rule::EndedWithNoReport);
        s.said.plan_bar = Known::recorded(
            PlanBar {
                done: 1,
                total: 3,
                current: Some("Check what the reading sessions left".to_owned()),
            },
            line(SESSION, 9),
        );
        s.said.under = Known::worked_out(
            Under {
                sessions: 6,
                layers: 2,
            },
            Rule::CountedFromFacts,
        );
    }
    if let Some(s) = session_mut(&mut input, CHILD) {
        s.said.word = Known::worked_out(Word::Reported, Rule::EndedWithAReport);
        s.said.reports = Known::recorded(
            vec![Report {
                ms: MADE - 100.0 * MIN,
                text: "Collected 12 texts.".to_owned(),
            }],
            line(CHILD, 50),
        );
    }
    input
}

#[test]
fn a_stopped_coordinator_needs_a_person_with_its_step_and_his_last_word() -> Result<(), String> {
    let h = handover::handover_at(&stopped_tree(), Some(0.0));
    assert_eq!(h.needs.count.text, "1 row");
    let r = h.needs.rows.first().ok_or("no row")?;
    assert_eq!(r.title.text, "Kit build coordinator");
    assert_eq!(
        r.says.text,
        "Stopped without a report, on the step \u{201c}Check what the reading sessions left\u{201d}. Why is not recorded. Your last word to it, Fri 21:26: \u{201c}start when limit resets\u{201d}"
    );
    assert!(r.ticked);
    Ok(())
}

#[test]
fn a_report_whose_coordinator_stopped_is_listed_as_not_picked_up() -> Result<(), String> {
    let h = handover::handover_at(&stopped_tree(), Some(0.0));
    assert_eq!(h.reported.count.text, "1 row");
    let r = h.reported.rows.first().ok_or("no row")?;
    assert_eq!(r.title.text, "collect: plant operation texts");
    assert_eq!(
        r.says.text,
        "Reported Sat 04:06: \u{201c}Collected 12 texts.\u{201d}"
    );
    // a report whose coordinator did not stop is not listed
    let h = handover::handover_at(&planted::handover(), Some(0.0));
    assert_eq!(h.reported.count.text, "None");
    Ok(())
}

#[test]
fn a_question_that_waits_is_a_row_with_the_question_quoted() -> Result<(), String> {
    let mut input = planted::handover();
    if let Some(s) = session_mut(&mut input, SESSION) {
        s.said.word = Known::worked_out(Word::AsksYou, Rule::AskedYou);
        s.said.asks = Known::recorded(
            vec![Ask {
                ms: MADE - 10.0 * MIN,
                question: "Start the build?".to_owned(),
                answers: vec![],
                from: AskFrom::Report,
            }],
            line(SESSION, 7),
        );
    }
    let h = handover::handover(&input);
    let r = h.needs.rows.first().ok_or("no row")?;
    assert!(
        r.says
            .text
            .starts_with("Asking you: \u{201c}Start the build?\u{201d}"),
        "{}",
        r.says.text
    );
    Ok(())
}

#[test]
fn what_runs_says_its_step_and_his_last_word_is_a_row_of_its_own() -> Result<(), String> {
    let mut input = planted::handover();
    if let Some(s) = session_mut(&mut input, SESSION) {
        s.said.word = Known::worked_out(Word::Working, Rule::InATurn);
        s.said.plan_bar = Known::recorded(
            PlanBar {
                done: 3,
                total: 6,
                current: Some("Start the picture of the screens".to_owned()),
            },
            line(SESSION, 4),
        );
        s.said.last_word = Known::recorded(
            Quote {
                ms: MADE - 6.0 * MIN,
                text: "start the repair".to_owned(),
            },
            line(SESSION, 5),
        );
    }
    let h = handover::handover_at(&input, Some(0.0));
    assert_eq!(h.running.count.text, "2 rows");
    let first = h.running.rows.first().ok_or("no row")?;
    assert_eq!(
        first.says.text,
        "Working, on step 4 of 6: \u{201c}Start the picture of the screens\u{201d}."
    );
    let last = h.running.rows.get(1).ok_or("no word row")?;
    assert_eq!(last.title.text, "Your last word to Kit build coordinator");
    assert_eq!(last.says.text, "05:40: \u{201c}start the repair\u{201d}");
    Ok(())
}

#[test]
fn tokens_are_set_against_the_cap_and_the_meter_is_the_last_reading() -> Result<(), String> {
    let h = handover::handover_at(&stopped_tree(), Some(0.0));
    let t = h.tokens.rows.first().ok_or("no row")?;
    assert_eq!(t.title.text, "Kit build coordinator and the 6 it started");
    assert_eq!(t.says.text, "98.1 M of 110 M, 89 % of the cap.");
    let meter = h.tokens.rows.last().ok_or("no meter")?;
    assert_eq!(meter.title.text, "Your plan\u{2019}s meter");
    assert_eq!(
        meter.says.text,
        "Five-hour 71 %, as read by a session at 05:43."
    );
    Ok(())
}

#[test]
fn without_a_cap_or_a_meter_the_row_says_so_and_is_not_ticked() -> Result<(), String> {
    let mut input = stopped_tree();
    if let Some(s) = session_mut(&mut input, SESSION) {
        s.said.cap = Known::not_known(truth::Why::SourceAbsent {
            source: Source::Briefs,
        });
    }
    input.day.meter = Known::not_known(truth::Why::SourceAbsent {
        source: Source::AppTools,
    });
    let h = handover::handover(&input);
    let t = h.tokens.rows.first().ok_or("no row")?;
    assert_eq!(t.says.text, "98.1 M; no cap in its records.");
    let meter = h.tokens.rows.last().ok_or("no meter")?;
    assert_eq!(meter.says.mark, Basis::NotKnown);
    assert!(!meter.ticked, "a row that is only not known is not ticked");
    Ok(())
}

#[test]
fn with_no_reading_every_statement_is_not_known_and_no_model_text_appears() {
    let h = handover::handover(&ScreensInput::default());
    for s in h.statements() {
        assert_eq!(s.mark, Basis::NotKnown, "{}", s.text);
        assert!(s.has_record());
    }
}

#[test]
fn the_page_reads_the_screen_through_say_in_the_order_it_draws() -> Result<(), String> {
    let args = ScreenArgs {
        tz_minutes: Some(0.0),
        ..ScreenArgs::default()
    };
    let (name, all) = say("09", &stopped_tree(), &args).ok_or("no screen")?;
    assert_eq!(name.name(), "handover");
    let h = handover::handover_at(&stopped_tree(), Some(0.0));
    assert_eq!(all.len(), h.statements().len());
    assert_eq!(
        all.first().map(|s| s.text.as_str()),
        Some("Put together from the records as read at 05:46")
    );
    Ok(())
}
