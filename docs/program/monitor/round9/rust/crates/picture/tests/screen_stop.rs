//! The stop dialog (picture 11; R-102, R-103): what stops, the helpers still running, what stays; each statement with
//! how it is known, and no state of the stop before it happened.

use picture::layout::input::ScreensInput;
use picture::screens::planted::{self, CHILD, SESSION};
use picture::screens::{Says, stop};
use truth::said::{PlanBar, Word};
use truth::{Basis, Known, Place, Rule, Starter, Why};

fn child_mut(input: &mut ScreensInput) -> Option<&mut picture::layout::input::ScreenSession> {
    input.sessions.iter_mut().find(|s| s.id == CHILD)
}

fn top_mut(input: &mut ScreensInput) -> Option<&mut picture::layout::input::ScreenSession> {
    input.sessions.iter_mut().find(|s| s.id == SESSION)
}

#[test]
fn the_dialog_names_what_stops_the_helper_running_and_what_stays() {
    let s = stop::stop(&planted::stop(), SESSION);
    assert_eq!(s.stops.text, "Kit build coordinator is working");
    assert_eq!(s.stops.mark, Basis::WorkedOut);
    assert_eq!(s.helpers.text, "It has 1 helper running");
    let stays: Vec<&str> = s.stays.iter().map(|t| t.text.as_str()).collect();
    assert_eq!(
        stays,
        ["collect: plant operation texts keeps working: it is a session of its own"]
    );
}

#[test]
fn the_step_is_named_only_when_the_plan_is_known() {
    let mut input = planted::stop();
    if let Some(s) = top_mut(&mut input) {
        s.said.plan_bar = Known::recorded(
            PlanBar {
                done: 0,
                total: 5,
                current: Some("Read the review brief".to_owned()),
            },
            Place::SessionLine {
                file: "p1.jsonl".to_owned(),
                line: 3,
            },
        );
    }
    let s = stop::stop(&input, SESSION);
    assert_eq!(
        s.stops.text,
        "Kit build coordinator is working on step 1 of 5, \u{201c}Read the review brief\u{201d}"
    );
    assert_eq!(s.stops.mark, Basis::WorkedOut);
    if let Some(t) = top_mut(&mut input) {
        t.said.plan_bar = Known::not_known(Why::NotSent);
    }
    assert_eq!(
        stop::stop(&input, SESSION).stops.text,
        "Kit build coordinator is working",
        "no plan: no step is made up"
    );
}

#[test]
fn a_session_with_no_helper_running_says_so() {
    let mut input = planted::stop();
    if let Some(c) = child_mut(&mut input) {
        c.said.word = Known::worked_out(Word::Reported, Rule::EndedWithAReport);
    }
    let s = stop::stop(&input, SESSION);
    assert_eq!(s.helpers.text, "It has no helper running");
    assert!(s.stays.is_empty());
    assert_eq!(s.helpers.mark, Basis::WorkedOut);
}

#[test]
fn a_session_that_does_not_work_has_no_turn_to_stop() {
    let mut input = planted::stop();
    if let Some(t) = top_mut(&mut input) {
        t.said.word = Known::worked_out(Word::Reported, Rule::EndedWithAReport);
    }
    let s = stop::stop(&input, SESSION);
    assert_eq!(
        s.stops.text,
        "Kit build coordinator is not in a turn now: there is no turn to stop"
    );
}

#[test]
fn the_stop_is_not_said_to_have_happened() {
    let s = stop::stop(&planted::stop(), SESSION);
    assert_eq!(s.state.text, "The stop: not known");
    assert_eq!(s.state.mark, Basis::NotKnown);
    for t in s.statements() {
        for word in ["saved", "delivered", "stopped"] {
            assert!(!t.text.contains(word), "{word} in {:?}", t.text);
        }
    }
}

#[test]
fn a_session_whose_start_is_not_known_leaves_the_helper_count_open() {
    let mut input = planted::stop();
    if let Some(c) = child_mut(&mut input) {
        c.starter = Known::not_known(Why::NoStarterRecord);
    }
    let s = stop::stop(&input, SESSION);
    assert_eq!(s.helpers.mark, Basis::NotKnown, "{:?}", s.helpers);
    assert!(s.helpers.text.contains("not known"), "{:?}", s.helpers.text);
    assert!(s.stays.is_empty(), "a guess is not listed as staying");
    // a session started by someone else is no helper of this one
    if let Some(c) = child_mut(&mut input) {
        c.starter = Known::recorded(
            Starter::You,
            Place::SessionLine {
                file: "p2.jsonl".to_owned(),
                line: 1,
            },
        );
    }
    let s = stop::stop(&input, SESSION);
    assert_eq!(s.helpers.text, "It has no helper running");
}

#[test]
fn a_session_with_no_word_or_no_record_says_not_known() {
    let mut input = planted::stop();
    if let Some(t) = top_mut(&mut input) {
        t.said.word = Known::not_known(Why::NotSent);
    }
    let s = stop::stop(&input, SESSION);
    assert_eq!(s.stops.text, "What stops: not known");
    assert_eq!(s.stops.mark, Basis::NotKnown);
    for who in ["nobody", SESSION] {
        let s = stop::stop(&ScreensInput::default(), who);
        assert!(
            s.statements()
                .iter()
                .all(|t| t.mark == Basis::NotKnown && t.has_record()),
            "{who}"
        );
    }
}

#[test]
fn every_statement_rests_on_a_record_and_carries_the_weakest_mark_under_it() {
    let s = stop::stop(&planted::stop(), SESSION);
    for t in s.statements() {
        assert!(t.has_record(), "{:?}", t.text);
        assert_eq!(t.mark, truth::weakest(&t.under), "{:?}", t.text);
    }
}
