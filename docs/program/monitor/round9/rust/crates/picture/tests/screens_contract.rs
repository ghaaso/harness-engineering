//! The screens' data contract (ts-S0; R-090, R-103): today's data reads with every screens' fact not known, each screen
//! accepts its planted data, and every statement of every screen carries its mark and the facts under it.

use picture::layout::input::ScreensInput;
use picture::screens::{
    Layer, Says, ScreenName, away, find, handover, now, older, planted, question, refused, session,
    stop, tokens, tree,
};
use truth::{Basis, Statement, weakest};

/// A page's data as today's reader writes it: none of the screens' fields.
const TODAYS_DATA: &str = r#"{
  "generated": "2026-12-08T02:58:38.000Z", "timeUnit": "minutes", "baseMs": 1764000000000, "live": true,
  "madeMs": 1765000000000, "replayStart": 0, "replayEnd": 10, "parts": [],
  "sessions": [{"id": "a1", "tag": "KB", "name": "Kit build", "starter": {"how": "not known", "why": {"kind": "no_record"}},
    "status": {"how": "worked out", "value": "working", "rule": "in a turn"}, "model": "opus", "start": 1, "end": null,
    "segs": [], "waits": [], "steps": [], "plan": [], "tokens": [], "tokensTotal": 0, "owner": [], "helpers": [],
    "wrote": []}],
  "events": [], "failures": [], "owner": {"messages": [], "away": []},
  "week": {"start": 0, "bucketMinutes": 5, "days": []}, "waiting": [], "skipped": 0, "firstPage": [],
  "statusTimes": {"inTurn": {"minutes": 16, "samples": 3}, "pickedUp": {"minutes": 50, "samples": 3}},
  "scope": {"projectsRead": 1, "projects": 1, "filesRead": 1, "files": 1, "whole": true, "notRead": []}
}"#;

/// Every screen on `input`, as the statements it makes, with the screen's name.
fn every_screen(name: ScreenName, input: &ScreensInput) -> Vec<Statement> {
    let id = planted::SESSION;
    let says: Box<dyn Says> = match name {
        ScreenName::Now => Box::new(now::now(input, Layer(1))),
        ScreenName::Tree => Box::new(tree::tree(input, id)),
        ScreenName::Session => Box::new(session::session(input, id)),
        ScreenName::Away => Box::new(away::away(input)),
        ScreenName::Handover => Box::new(handover::handover(input)),
        ScreenName::Refused => Box::new(refused::refused(input)),
        ScreenName::Tokens => Box::new(tokens::tokens(input)),
        ScreenName::Find => Box::new(find::find(input, "lost genetcs texts")),
        ScreenName::Question => Box::new(question::question(input, id)),
        ScreenName::Stop => Box::new(stop::stop(input, id)),
        ScreenName::Older => Box::new(older::older(input)),
    };
    says.statements().into_iter().cloned().collect()
}

/// The planted data of each screen.
fn planted_for(name: ScreenName) -> ScreensInput {
    match name {
        ScreenName::Now => planted::now(),
        ScreenName::Tree => planted::tree(),
        ScreenName::Session => planted::session(),
        ScreenName::Away => planted::away(),
        ScreenName::Handover => planted::handover(),
        ScreenName::Refused => planted::refused(),
        ScreenName::Tokens => planted::tokens(),
        ScreenName::Find => planted::find(),
        ScreenName::Question => planted::question(),
        ScreenName::Stop => planted::stop(),
        ScreenName::Older => planted::older(),
    }
}

#[test]
fn todays_data_reads_with_every_screens_fact_not_known() {
    let input: Result<ScreensInput, _> = serde_json::from_str(TODAYS_DATA);
    let known: Vec<String> = input.as_ref().map_or_else(
        |e| vec![format!("does not read: {e}")],
        |i| {
            let mut out: Vec<String> = i
                .day
                .bases()
                .iter()
                .filter(|(_, b)| *b != Basis::NotKnown)
                .map(|(n, _)| format!("day: {n}"))
                .collect();
            for s in &i.sessions {
                out.extend(
                    s.said
                        .bases()
                        .iter()
                        .filter(|(_, b)| *b != Basis::NotKnown)
                        .map(|(n, _)| format!("{}: {n}", s.id)),
                );
            }
            out
        },
    );
    assert!(known.is_empty(), "{known:?}");
}

#[test]
fn todays_data_keeps_what_it_does_carry() {
    let input: Result<ScreensInput, _> = serde_json::from_str(TODAYS_DATA);
    let got = input.as_ref().ok().map(|i| {
        (
            i.made.basis(),
            i.sessions.len(),
            i.sessions
                .first()
                .map(|s| (s.name.clone(), s.starter.basis())),
        )
    });
    assert_eq!(
        got,
        Some((
            Basis::Recorded,
            1,
            Some(("Kit build".to_owned(), Basis::NotKnown))
        ))
    );
}

#[test]
fn every_statement_of_every_screen_with_no_data_is_marked_not_known_with_its_reason() {
    let empty = ScreensInput::default();
    let mut wrong = Vec::new();
    for name in ScreenName::ALL {
        let all = every_screen(name, &empty);
        if all.is_empty() {
            wrong.push(format!("{}: says nothing", name.name()));
        }
        for s in all {
            if s.mark != Basis::NotKnown || !s.has_record() {
                wrong.push(format!("{}: {:?} {:?}", name.name(), s.text, s.mark));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn every_statement_of_every_screen_on_its_planted_data_carries_the_weakest_mark_under_it() {
    let mut wrong = Vec::new();
    for name in ScreenName::ALL {
        for s in every_screen(name, &planted_for(name)) {
            if !s.has_record() || s.mark != weakest(&s.under) {
                wrong.push(format!("{}: {:?} {:?}", name.name(), s.text, s.mark));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn each_screens_planted_data_plants_a_fact() {
    let empty: Vec<&str> = ScreenName::ALL
        .into_iter()
        .filter(|n| {
            planted_for(*n).day == ScreensInput::default().day && {
                let p = planted_for(*n);
                p.sessions
                    .iter()
                    .all(|s| s.said == truth::said::SessionSaid::default())
            }
        })
        .map(ScreenName::name)
        .collect();
    assert!(empty.is_empty(), "{empty:?}");
}
