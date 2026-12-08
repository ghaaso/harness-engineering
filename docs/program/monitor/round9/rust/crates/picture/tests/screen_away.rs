//! While you were away (picture 04; R-096): the stretch, the trees with their entries, the report quoted, a report that
//! stays new until he marks it seen (the picture holds where R-092 says a later message ends it), the refusals of the
//! stretch; and "not known" with the reason for every source that is not there.

use picture::layout::input::{ScreenSession, ScreensInput};
use picture::screens::planted::{self, CHILD, MADE, SESSION};
use picture::screens::{Says, ScreenArgs, away, head, is_quote, say};
use truth::said::{PlanBar, Report, Stretch, StretchEnd, Word};
use truth::{Basis, Known, Place, Rule, Source, Why};

const MIN: f64 = 60_000.0;

fn line(n: u64) -> Place {
    Place::SessionLine {
        file: "p2.jsonl".to_owned(),
        line: n,
    }
}

fn session_mut<'a>(input: &'a mut ScreensInput, id: &str) -> Option<&'a mut ScreenSession> {
    input.sessions.iter_mut().find(|s| s.id == id)
}

fn texts(a: &away::Away) -> Vec<String> {
    a.statements().iter().map(|s| s.text.clone()).collect()
}

#[test]
fn the_stretch_is_said_with_its_times_in_the_page_time_zone() {
    let a = away::away_at(&planted::away(), Some(0.0));
    assert_eq!(
        a.stretch.text,
        "Fri 22:16 to 05:41 \u{b7} 7 h 25 min with no message from you in this project"
    );
    assert_eq!(a.stretch.mark, Basis::WorkedOut);
    // in a zone five hours east the same stretch reads five hours later
    let east = away::away_at(&planted::away(), Some(300.0));
    assert!(
        east.stretch.text.starts_with("Sat 03:16 to 10:41"),
        "{}",
        east.stretch.text
    );
}

#[test]
fn without_a_time_zone_only_the_length_is_said() {
    let a = away::away(&planted::away());
    assert_eq!(
        a.stretch.text,
        "7 h 25 min with no message from you in this project"
    );
}

#[test]
fn an_open_stretch_runs_from_his_last_message_to_the_reading() {
    let mut input = planted::away();
    input.day.stretch = Known::worked_out(
        Stretch {
            from_ms: MADE - 90.0 * MIN,
            to: StretchEnd::Now,
        },
        Rule::BetweenYourMessages,
    );
    let a = away::away_at(&input, Some(0.0));
    assert_eq!(
        a.stretch.text,
        "Sat 04:16 to now \u{b7} 1 h 30 min with no message from you in this project"
    );
}

#[test]
fn a_tree_holds_the_report_of_the_session_it_started_quoted_and_dated() -> Result<(), String> {
    let a = away::away_at(&planted::away(), Some(0.0));
    let tree = a.trees.first().ok_or("no tree")?;
    assert_eq!(a.trees.len(), 1);
    assert_eq!(tree.session, SESSION);
    assert_eq!(tree.title.text, "Kit build coordinator");
    assert_eq!(tree.count.text, "1 entry");
    // the top session's own word was not sent: its state is not known, never invented
    assert_eq!(tree.state.mark, Basis::NotKnown);
    let e = tree.entries.first().ok_or("no entry")?;
    assert_eq!(e.when.text, "Sat 04:06");
    assert_eq!(e.word.text, "reported");
    assert_eq!(e.title.text, "collect: plant operation texts");
    assert_eq!(e.text.text, "\u{201c}Done; nothing waits.\u{201d}");
    assert!(is_quote(&e.text));
    Ok(())
}

#[test]
fn a_report_stays_new_after_a_later_message_of_his_until_he_marks_it_seen() -> Result<(), String> {
    // the stretch ended before the report (his message at 200 min ago, the report 100 min ago): still new
    let mut input = planted::away();
    input.day.stretch = Known::worked_out(
        Stretch {
            from_ms: MADE - 450.0 * MIN,
            to: StretchEnd::Message {
                ms: MADE - 200.0 * MIN,
            },
        },
        Rule::BetweenYourMessages,
    );
    let a = away::away_at(&input, Some(0.0));
    assert_eq!(a.entry_count(), 1, "a later message does not end new");
    // marked seen after the report: gone; marked before it: still there
    let seen = |ms: f64| {
        let mut i = input.clone();
        if let Some(s) = session_mut(&mut i, CHILD) {
            s.said.seen = Known::recorded(ms, line(1));
        }
        away::away_at(&i, Some(0.0)).entry_count()
    };
    assert_eq!(seen(MADE - 50.0 * MIN), 0);
    assert_eq!(seen(MADE - 150.0 * MIN), 1);
    Ok(())
}

#[test]
fn a_report_from_before_the_stretch_is_not_on_this_screen() {
    let mut input = planted::away();
    if let Some(s) = session_mut(&mut input, CHILD) {
        s.said.reports = Known::recorded(
            vec![Report {
                ms: MADE - 600.0 * MIN,
                text: "Old.".to_owned(),
            }],
            line(2),
        );
    }
    assert_eq!(away::away(&input).entry_count(), 0);
}

#[test]
fn a_session_stopped_with_no_report_comes_first_with_its_step_and_no_invented_time()
-> Result<(), String> {
    let mut input = planted::away();
    if let Some(s) = session_mut(&mut input, SESSION) {
        s.said.word = Known::worked_out(Word::StoppedNoReport, Rule::EndedWithNoReport);
        s.said.plan_bar = Known::recorded(
            PlanBar {
                done: 1,
                total: 3,
                current: Some("Check what the reading sessions left".to_owned()),
            },
            line(9),
        );
    }
    let a = away::away_at(&input, Some(0.0));
    let tree = a.trees.first().ok_or("no tree")?;
    assert_eq!(tree.count.text, "2 entries");
    let stopped = tree.entries.first().ok_or("no entry")?;
    assert_eq!(stopped.word.text, "stopped");
    assert_eq!(
        stopped.when.mark,
        Basis::NotKnown,
        "no record dates the stop"
    );
    assert_eq!(
        stopped.text.text,
        "It was on the step \u{201c}Check what the reading sessions left\u{201d}. Why it stopped is not recorded."
    );
    assert_eq!(tree.state.text, "stopped with no report");
    assert_eq!(
        tree.entries.get(1).map(|e| e.word.text.as_str()),
        Some("reported")
    );
    Ok(())
}

#[test]
fn the_refusals_of_the_stretch_are_counted_with_what_followed() {
    let a = away::away(&planted::away());
    assert_eq!(
        a.refusals.text,
        "1 while you were away, passed on the next try"
    );
    let mut input = planted::away();
    input.day.stretch = Known::worked_out(
        Stretch {
            from_ms: MADE - 60.0 * MIN,
            to: StretchEnd::Now,
        },
        Rule::BetweenYourMessages,
    );
    assert_eq!(away::away(&input).refusals.text, "None while you were away");
}

#[test]
fn the_head_counts_the_entries() {
    assert_eq!(head(&planted::away()).away.text, "1");
    assert_eq!(head(&ScreensInput::default()).away.mark, Basis::NotKnown);
}

#[test]
fn each_source_removed_says_not_known_with_its_reason() -> Result<(), String> {
    // no stretch: the screen and the refusals are not known, the reason is the data's
    let mut input = planted::away();
    input.day.stretch = truth::not_sent();
    let a = away::away(&input);
    assert_eq!(a.stretch.mark, Basis::NotKnown);
    assert_eq!(a.refusals.mark, Basis::NotKnown);
    assert!(a.trees.is_empty());
    // no hook logs and no refusals read: the refusals are not known, the tree stays
    let mut input = planted::away();
    input.day.refusals = Known::not_known(Why::SourceAbsent {
        source: Source::HookLogs,
    });
    let a = away::away(&input);
    assert_eq!(a.refusals.mark, Basis::NotKnown);
    assert_eq!(
        a.refusals.text,
        "Refused calls while you were away: not known"
    );
    assert_eq!(a.entry_count(), 1);
    // no desktop app: no reports, no word: the screen has no entry and invents none
    let mut input = planted::away();
    for s in &mut input.sessions {
        s.said.reports = truth::not_sent();
        s.said.word = truth::not_sent();
    }
    assert_eq!(away::away(&input).entry_count(), 0);
    // no reading time and no zone: a report cannot be dated
    let mut input = planted::away();
    input.made = truth::not_sent();
    let a = away::away(&input);
    let e = a
        .trees
        .first()
        .and_then(|t| t.entries.first())
        .ok_or("no entry")?;
    assert_eq!(e.when.mark, Basis::NotKnown);
    Ok(())
}

#[test]
fn the_page_reads_the_screen_through_say_with_the_zone_in_the_arguments() -> Result<(), String> {
    let args = ScreenArgs {
        tz_minutes: Some(0.0),
        ..ScreenArgs::default()
    };
    let (name, all) = say("04", &planted::away(), &args).ok_or("no screen")?;
    assert_eq!(name.name(), "away");
    // the stretch, the tree (title, state, count), one entry of four, the refusals
    assert_eq!(
        all.len(),
        1 + 3 + 4 + 1,
        "{:?}",
        all.iter().map(|s| &s.text).collect::<Vec<_>>()
    );
    assert!(
        all.first()
            .is_some_and(|s| s.text.starts_with("Fri 22:16 to 05:41"))
    );
    let a = away::away_at(&planted::away(), Some(0.0));
    assert_eq!(texts(&a).len(), all.len());
    Ok(())
}
