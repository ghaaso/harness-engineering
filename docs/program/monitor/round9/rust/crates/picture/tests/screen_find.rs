//! Find (picture 08; R-099): loose matching over title, first message and last report, why each hit matched, the scope
//! written, and a query that matches nothing says so.

use picture::layout::input::{ScreenSession, ScreensInput};
use picture::screens::planted::{self, CHILD, SESSION};
use picture::screens::{Says, find};
use truth::said::FindText;
use truth::{Basis, Known, Place, Starter, Why};

const GENETICS: &str = "lost genetcs texts";

fn at(n: u64) -> Place {
    Place::SessionLine {
        file: "s.jsonl".to_owned(),
        line: n,
    }
}

/// `n` sessions he started whose texts are `(title, first message, last report)`.
fn many(texts: &[(&str, &str, &str)]) -> ScreensInput {
    let mut input = planted::find();
    input.sessions.clear();
    let mut list = Vec::new();
    for (i, (t, f, l)) in texts.iter().enumerate() {
        let id = format!("s{i}");
        let mut s = ScreenSession::new(&id);
        s.name = (*t).to_owned();
        s.starter = Known::recorded(Starter::You, at(1));
        input.sessions.push(s);
        list.push(FindText {
            session: id,
            title: Known::recorded((*t).to_owned(), at(2)),
            first_message: Known::recorded((*f).to_owned(), at(3)),
            last_report: Known::recorded((*l).to_owned(), at(4)),
        });
    }
    input.day.find = Known::recorded(
        list,
        Place::Read {
            source: "the session store".to_owned(),
            at_ms: planted::MADE,
        },
    );
    input
}

#[test]
fn a_misspelt_query_finds_the_session_whose_first_message_says_it() {
    let f = find::find(&planted::find(), GENETICS);
    let ids: Vec<&str> = f.hits.iter().map(|h| h.session.as_str()).collect();
    assert_eq!(ids, [SESSION]);
    let got = f
        .hits
        .first()
        .map(|h| (h.title.text.as_str(), h.why.text.as_str(), h.why.mark));
    assert_eq!(
        got,
        Some((
            "Kit build coordinator",
            "“lost” in your first message to it · “genetics” in your first message to it (for “genetcs”) · “texts” in your first message to it",
            Basis::WorkedOut
        ))
    );
    assert_eq!(f.scope.text, "The 1 closest of 2 sessions");
    assert!(f.none.is_none());
}

#[test]
fn the_five_closest_come_in_order_of_their_weights_and_ties_keep_the_data_order() {
    let input = many(&[
        ("notes", "x", "lost genetics texts"),
        ("lost genetics texts", "y", "z"),
        ("q", "lost genetics", "texts"),
        ("lost genetics", "texts", "z"),
        ("lost genetics texts again", "q", "q"),
        ("lost texts", "q", "q"),
        ("unrelated", "q", "q"),
        ("lost genetics texts and more", "q", "q"),
    ]);
    let f = find::find(&input, "lost genetics texts");
    let ids: Vec<&str> = f.hits.iter().map(|h| h.session.as_str()).collect();
    assert_eq!(ids, ["s1", "s4", "s7", "s3", "s5"]);
    assert_eq!(
        f.scope.text,
        "The 5 closest of 7 that match, among 8 sessions"
    );
}

#[test]
fn a_query_that_matches_nothing_says_so() {
    let f = find::find(&many(&[("alpha", "beta", "gamma")]), "quartz zinc");
    assert!(f.hits.is_empty());
    let none = f.none.as_ref().map(|s| s.text.as_str());
    assert_eq!(
        none,
        Some(
            "No session matches “quartz zinc”: none has two of these words, or words close to them, in its title, first message or last report"
        )
    );
    assert_eq!(f.scope.text, "Of 1 session, none matches");
}

#[test]
fn one_typed_word_needs_one_match_and_two_need_two() {
    let input = many(&[("genetics", "q", "q")]);
    assert_eq!(find::find(&input, "genetics").hits.len(), 1);
    assert!(find::find(&input, "genetics zebra").hits.is_empty());
}

#[test]
fn a_text_that_is_not_known_is_not_searched_and_is_counted() {
    let mut input = many(&[("alpha beta", "q", "q"), ("gamma", "q", "q")]);
    if let Known::Recorded { value, .. } = &mut input.day.find {
        for t in value.iter_mut().skip(1) {
            t.title = Known::not_known(Why::NoRecord);
            t.first_message = Known::not_known(Why::NoRecord);
            t.last_report = Known::not_known(Why::NoRecord);
        }
    }
    let f = find::find(&input, "alpha beta");
    assert_eq!(f.hits.len(), 1);
    assert!(
        f.searched
            .text
            .contains("1 of 2 have no text that is known"),
        "{}",
        f.searched.text
    );
}

#[test]
fn a_hit_whose_title_is_not_known_shows_the_name_and_is_marked_not_known() {
    let mut input = many(&[("alpha beta", "q", "q")]);
    if let Known::Recorded { value, .. } = &mut input.day.find {
        for t in value.iter_mut() {
            t.title = Known::not_known(Why::NoRecord);
            t.first_message = Known::recorded("alpha beta".to_owned(), at(3));
        }
    }
    let f = find::find(&input, "alpha beta");
    let got = f
        .hits
        .first()
        .map(|h| (h.title.text.as_str(), h.title.mark));
    assert_eq!(got, Some(("alpha beta", Basis::NotKnown)));
}

#[test]
fn no_data_says_not_known_and_an_empty_query_asks_for_words() {
    let f = find::find(&ScreensInput::default(), GENETICS);
    assert_eq!(f.scope.mark, Basis::NotKnown);
    assert!(f.hits.is_empty());
    let g = find::find(&planted::find(), "  ");
    assert_eq!(
        g.scope.text,
        "Type what you remember of a session: 2 sessions to look through"
    );
    assert!(g.hits.is_empty() && g.none.is_none());
    assert!(g.statements().iter().all(|s| s.has_record()));
    let _ = CHILD;
}
