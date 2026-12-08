//! The screen Now (pictures 01, 10, 12, 13; R-092, R-095): what needs him, the sessions of the layers on show with their
//! word, plan bar and step, the folds; with a source removed the statements are "not known", never a value (R-103).
//!
//! The words under test are the picture's own, from `docs/program/session-tool-picture-2026-12-08/facts.json`
//! (screen "01 Now"): "stopped without a report", "No session is asking you a question.".

use picture::layout::input::{ScreenSession, ScreensInput};
use picture::screens::planted::{self, CHILD, SESSION};
use picture::screens::{Layer, Says, ScreenArgs, now, say};
use truth::said::{PlanBar, Word};
use truth::{Basis, Known, Place, Rule, Source, Starter, Why};

const PICTURE_STOPPED: &str = "stopped without a report";
const PICTURE_NONE: &str = "No session is asking you a question.";

fn line(id: &str) -> Place {
    Place::SessionLine {
        file: format!("{id}.jsonl"),
        line: 1,
    }
}

/// A session with a title, a starter and a word.
fn session(id: &str, name: &str, by: Option<&str>, word: Option<Word>) -> ScreenSession {
    let mut s = ScreenSession::new(id);
    s.name = name.to_owned();
    s.starter = match by {
        None => Known::recorded(Starter::You, line(id)),
        Some(p) => Known::recorded(Starter::Session { id: p.to_owned() }, line(id)),
    };
    if let Some(w) = word {
        s.said.word = Known::worked_out(w, Rule::InATurn);
    }
    s
}

fn plan(s: &mut ScreenSession, done: u32, total: u32, current: Option<&str>) {
    s.said.plan_bar = Known::recorded(
        PlanBar {
            done,
            total,
            current: current.map(str::to_owned),
        },
        line(&s.id),
    );
}

fn input(sessions: Vec<ScreenSession>) -> ScreensInput {
    ScreensInput {
        sessions,
        ..ScreensInput::default()
    }
}

fn titles(n: &now::Now) -> Vec<&str> {
    n.rows.iter().map(|r| r.title.text.as_str()).collect()
}

#[test]
fn the_planted_now_says_who_asks_and_lists_the_tree_with_its_word_plan_and_step() {
    let n = now::now(&planted::now(), Layer(2));
    assert_eq!(
        n.needs_you.text,
        "Kit build coordinator is asking you a question."
    );
    assert_eq!(n.needs_you.mark, Basis::WorkedOut);
    assert_eq!(
        n.needs_you.topic().map(|a| (a.session(), a.value())),
        Some((SESSION, Some("asks you")))
    );
    assert_eq!(n.layer.text, "Layer 2 of 2");
    assert_eq!(n.scope.text, "1 of 2 you started");
    assert_eq!(
        titles(&n),
        ["Kit build coordinator", "collect: plant operation texts"]
    );
    let child = n.rows.get(1).map(|r| {
        (
            r.word.text.as_str(),
            r.plan.text.as_str(),
            r.step.text.as_str(),
            r.layer,
        )
    });
    assert_eq!(
        child,
        Some(("working", "1 of 3 steps", "Read the store", Layer(2)))
    );
    let top = n
        .rows
        .first()
        .map(|r| (r.word.text.as_str(), r.plan.mark, r.layer));
    assert_eq!(top, Some(("asks you", Basis::NotKnown, Layer(1))));
}

#[test]
fn a_session_stopped_with_no_report_leads_and_says_what_is_not_recorded() {
    let mut a = session(
        "a",
        "Harness architecture v2 design gaps",
        None,
        Some(Word::StoppedNoReport),
    );
    plan(
        &mut a,
        1,
        4,
        Some("Check what the reading sessions left and count tokens"),
    );
    let b = session(
        "b",
        "Session tool Rust migration orchestration",
        None,
        Some(Word::Working),
    );
    let n = now::now(&input(vec![b, a]), Layer(1));
    assert_eq!(
        n.needs_you.text,
        format!("Harness architecture v2 design gaps {PICTURE_STOPPED}.")
    );
    assert_eq!(
        n.needs_step.text,
        "\u{201c}Check what the reading sessions left and count tokens\u{201d}"
    );
    assert_eq!(n.needs_why.text, "Why it stopped is not recorded.");
    assert_eq!(n.needs_why.mark, Basis::NotKnown, "no record tells why");
    assert_eq!(
        n.needs_when.mark,
        Basis::NotKnown,
        "the data carries no last-record time"
    );
    assert_eq!(n.needs_more.text, "No other session needs you");
}

#[test]
fn asking_comes_before_stopped_and_the_others_are_counted() {
    let a = session("a", "Stopped one", None, Some(Word::StoppedNoReport));
    let b = session("b", "Asking one", None, Some(Word::AsksYou));
    let c = session("c", "Stopped two", None, Some(Word::StoppedNoReport));
    let n = now::now(&input(vec![a, b, c]), Layer(1));
    assert_eq!(n.needs_you.text, "Asking one is asking you a question.");
    assert_eq!(n.needs_more.text, "2 more need you");
}

#[test]
fn with_no_session_asking_it_says_so_in_the_pictures_words() {
    let n = now::now(
        &input(vec![session("a", "Busy", None, Some(Word::Working))]),
        Layer(1),
    );
    assert_eq!(n.needs_you.text, PICTURE_NONE);
    assert_eq!(n.needs_you.mark, Basis::WorkedOut);
    assert!(n.needs_you.topic().is_none());
}

#[test]
fn a_word_that_is_not_known_stops_the_no_one_asks_claim() {
    let mut unknown = session("b", "Unread", None, None);
    unknown.said.word = Known::not_known(Why::SourceAbsent {
        source: Source::AppRecords,
    });
    let n = now::now(
        &input(vec![
            session("a", "Busy", None, Some(Word::Working)),
            unknown,
        ]),
        Layer(1),
    );
    assert_eq!(n.needs_you.text, "Whether a session needs you: not known");
    assert_eq!(n.needs_you.mark, Basis::NotKnown);
    let row = n.rows.get(1).map(|r| (r.word.text.as_str(), r.word.mark));
    assert_eq!(row, Some(("Status: not known", Basis::NotKnown)));
}

#[test]
fn the_layer_shows_that_many_layers_of_the_tree_in_its_order() {
    let top = session("t", "Top", None, Some(Word::Working));
    let mid = session("m", "Middle", Some("t"), Some(Word::Working));
    let low = session("l", "Lowest", Some("m"), Some(Word::Working));
    let other = session("o", "Other top", None, Some(Word::Working));
    let data = input(vec![top, other, low, mid]);
    let at = |l: Layer| now::now(&data, l);
    assert_eq!(titles(&at(Layer(1))), ["Top", "Other top"]);
    assert_eq!(titles(&at(Layer(2))), ["Top", "Middle", "Other top"]);
    assert_eq!(
        titles(&at(Layer(3))),
        ["Top", "Middle", "Lowest", "Other top"]
    );
    assert_eq!(at(Layer(1)).layer.text, "Layer 1 of 3");
    assert_eq!(at(Layer::EVERY).layer.text, "Layer 3 of 3");
    assert_eq!(at(Layer(9)).layer.text, "Layer 3 of 3");
    assert_eq!(titles(&at(Layer::EVERY)), titles(&at(Layer(3))));
    let three = at(Layer(3));
    let places: Vec<&str> = three.rows.iter().map(|r| r.place.text.as_str()).collect();
    assert_eq!(places, ["Layer 1", "Layer 2", "Layer 3", "Layer 1"]);
}

#[test]
fn reported_and_finished_sessions_are_folded_and_nothing_else_is() {
    let top = session("t", "Top", None, Some(Word::Working));
    let mut kids = vec![
        session("a", "Reported one", Some("t"), Some(Word::Reported)),
        session("b", "Reported two", Some("t"), Some(Word::Reported)),
        session("c", "New one", Some("t"), Some(Word::NewReport)),
        session("d", "Done one", Some("t"), Some(Word::Finished)),
        session("e", "Asking one", Some("t"), Some(Word::AsksYou)),
        session("f", "Stopped one", Some("t"), Some(Word::StoppedNoReport)),
        session("g", "Busy one", Some("t"), Some(Word::Working)),
    ];
    kids.insert(0, top);
    let n = now::now(&input(kids), Layer(2));
    assert_eq!(
        titles(&n),
        ["Top", "New one", "Asking one", "Stopped one", "Busy one"]
    );
    let folds: Vec<&str> = n.folds.iter().map(|f| f.text.as_str()).collect();
    assert_eq!(folds, ["2 reports", "1 finished session"]);
    assert_eq!(n.shown.text, "5 sessions and 2 folds");
    let at_one = now::now(
        &input(vec![session("t", "Top", None, Some(Word::Reported))]),
        Layer(1),
    );
    assert!(at_one.rows.is_empty(), "a reported top session is folded");
    assert_eq!(
        at_one.folds.first().map(|f| f.text.as_str()),
        Some("1 report")
    );
}

#[test]
fn a_session_the_chain_of_starters_does_not_place_is_counted_and_not_drawn() {
    let top = session("t", "Top", None, Some(Word::Working));
    let lost = session("x", "Lost", Some("gone"), Some(Word::Working));
    let mut blank = session("y", "Blank", None, Some(Word::Working));
    blank.starter = Known::not_known(Why::NoStarterRecord);
    let n = now::now(&input(vec![top, lost, blank]), Layer::EVERY);
    assert_eq!(titles(&n), ["Top"]);
    let fold = n.folds.first();
    assert_eq!(
        fold.map(|f| (f.text.as_str(), f.mark)),
        Some((
            "2 sessions not in your trees: who started them is not known",
            Basis::NotKnown
        ))
    );
    assert_eq!(n.scope.text, "At least 1 of 3 you started");
    assert_eq!(n.scope.mark, Basis::NotKnown);
}

#[test]
fn a_plan_the_records_do_not_carry_is_not_known_never_a_count() {
    let mut s = session("a", "No app plan", None, Some(Word::Working));
    s.said.plan_bar = Known::not_known(Why::SourceAbsent {
        source: Source::AppTools,
    });
    let n = now::now(&input(vec![s]), Layer(1));
    let row = n
        .rows
        .first()
        .map(|r| (r.plan.text.as_str(), r.plan.mark, r.step.mark));
    assert_eq!(
        row,
        Some(("No plan record yet", Basis::NotKnown, Basis::NotKnown))
    );
    assert!(!n.rows.iter().any(|r| r.plan.text.contains(" of ")));
}

#[test]
fn nothing_read_leaves_every_statement_not_known_with_its_reason() {
    let n = now::now(&ScreensInput::default(), Layer(2));
    assert!(n.rows.is_empty() && n.folds.is_empty());
    for s in n.statements() {
        assert_eq!(s.mark, Basis::NotKnown, "{}", s.text);
        assert!(s.has_record(), "{}", s.text);
    }
}

#[test]
fn the_page_gets_the_statements_in_the_order_the_screen_draws_them() {
    let data = planted::now();
    let args = ScreenArgs {
        layer: Some(1),
        ..ScreenArgs::default()
    };
    let said = say("now", &data, &args).map(|(_, all)| all);
    let direct = now::now(&data, Layer(1));
    let want: Vec<String> = direct.statements().iter().map(|s| s.text.clone()).collect();
    assert_eq!(
        said.map(|all| all.into_iter().map(|s| s.text).collect::<Vec<_>>()),
        Some(want)
    );
    assert_eq!(direct.rows.len(), 1, "layer 1 draws only his own session");
    assert_eq!(CHILD, "p2");
}

#[test]
fn a_session_joined_into_another_is_listed_once_and_its_children_stay_in_the_tree() {
    let mut a = session(
        "aaaa1111",
        "Migration orchestration",
        None,
        Some(Word::Working),
    );
    plan(&mut a, 1, 6, Some("wait"));
    let mut b = session(
        "bbbb2222",
        "Migration orchestration",
        None,
        Some(Word::Working),
    );
    plan(&mut b, 4, 5, Some("land"));
    let kid = session("cccc3333", "a child", Some("aaaa1111"), Some(Word::Working));
    let mut data = input(vec![a, b, kid]);
    data.joined = vec![picture::layout::input::SessionFiles {
        id: "bbbb2222".to_owned(),
        files: vec!["aaaa1111".to_owned(), "bbbb2222".to_owned()],
    }];
    let n = now::now(&data, Layer(2));
    assert_eq!(titles(&n), ["Migration orchestration", "a child"]);
    let alone = now::now(&input(data.sessions), Layer(2));
    assert_eq!(
        titles(&alone).len(),
        3,
        "with no firstPage every session stands as its own"
    );
}

#[test]
fn the_data_s_first_page_files_are_read() -> Result<(), String> {
    let d: ScreensInput = serde_json::from_str(
        r#"{"sessions": [], "firstPage": [{"id": "b", "files": ["a", "b"]}, {"id": "c"}]}"#,
    )
    .map_err(|e| e.to_string())?;
    assert_eq!(d.joined.len(), 2);
    assert_eq!(d.owner_of("a"), "b");
    assert_eq!(d.owner_of("c"), "c");
    Ok(())
}

#[test]
fn the_away_line_is_not_known_only_when_the_stretch_is_and_not_because_one_entry_has_a_gap() {
    let mut data = planted::away();
    let n = now::now(&data, Layer(1));
    assert!(!n.away.text.contains("not known"), "{}", n.away.text);
    assert_ne!(n.away.mark, Basis::NotKnown);
    let head = picture::screens::head(&data);
    assert_ne!(head.away.mark, Basis::NotKnown);
    // a session whose word is not known gives an entry that rests on a gap: the count of entries is still worked out
    for s in &mut data.sessions {
        s.said.reports = Known::not_known(Why::NoRecord);
    }
    let head = picture::screens::head(&data);
    assert_ne!(head.away.mark, Basis::NotKnown);
    data.day.stretch = Known::not_known(Why::NoRecord);
    let n = now::now(&data, Layer(1));
    assert!(n.away.text.contains("not known"));
}
