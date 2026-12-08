//! What a session said, for the screens (ts-S2, R-095, R-096): its reports, the questions it put to him with the answers
//! it offered, his first and last words, and the plan's bar (the app's plan, else a terminal user's task list). Each
//! field is read from the transcript's own lines; a source that is not on this machine reads as not known, with the
//! reason, never as an empty fact.

use crate::js;
use crate::model::{PlanEntry, SaidFacts, SnapSession, Wrap};
use truth::said::{Ask, AskFrom, PlanBar, Quote, Report, SessionSaid};
use truth::{Known, Place, Source, Why};

/// The fields ts-S2 fills for one session. `app_tools` tells whether any session of the read used the desktop app's
/// own tools (reports, plans): without them the absence of a report is the absence of a source, not of a report.
#[must_use]
pub fn session_said(s: &SnapSession, app_tools: bool) -> SessionSaid {
    let missing = || {
        if app_tools {
            Why::NoRecord
        } else {
            Why::SourceAbsent {
                source: Source::AppTools,
            }
        }
    };
    SessionSaid {
        reports: reports(&s.wraps).unwrap_or_else(|| Known::not_known(missing())),
        asks: asks(&s.wraps, &s.said).unwrap_or_else(|| Known::not_known(missing())),
        first_message: quoted(s.said.first.as_ref()).map_or_else(
            || Known::not_known(Why::NoRecord),
            |(_, text, place)| Known::recorded(text, place),
        ),
        last_word: quoted(s.said.last_human.as_ref()).map_or_else(
            || Known::not_known(Why::NoRecord),
            |(ms, text, place)| Known::recorded(Quote { ms, text }, place),
        ),
        plan_bar: plan_bar(s).unwrap_or_else(|| Known::not_known(missing())),
        ..SessionSaid::default()
    }
}

/// A message's time, words and place; none when it has no words or no place.
fn quoted(m: Option<&crate::model::Said>) -> Option<(f64, String, Place)> {
    let m = m.filter(|m| !m.text.is_empty())?;
    Some((m.t, m.text.clone(), m.place.clone()?))
}

fn sorted(wraps: &[Wrap]) -> Vec<&Wrap> {
    let mut v: Vec<&Wrap> = wraps.iter().collect();
    v.sort_by(|a, b| a.t.total_cmp(&b.t));
    v
}

fn reports(wraps: &[Wrap]) -> Option<Known<Vec<Report>>> {
    let w = sorted(wraps);
    let place = w.last()?.place.clone()?;
    Some(Known::recorded(
        w.iter()
            .map(|w| Report {
                ms: w.t,
                text: w.text.clone(),
            })
            .collect(),
        place,
    ))
}

fn asks(wraps: &[Wrap], said: &SaidFacts) -> Option<Known<Vec<Ask>>> {
    let mut all: Vec<(Ask, Option<Place>)> = Vec::new();
    for w in sorted(wraps).into_iter().filter(|w| !w.ask_text.is_empty()) {
        all.push((
            Ask {
                ms: w.t,
                question: w.ask_text.clone(),
                answers: w.actions.clone(),
                from: AskFrom::Report,
            },
            w.place.clone(),
        ));
    }
    for c in &said.cards {
        all.push((
            Ask {
                ms: c.t,
                question: c.question.clone(),
                answers: c.options.clone(),
                from: AskFrom::Card,
            },
            c.place.clone(),
        ));
    }
    all.sort_by(|a, b| a.0.ms.total_cmp(&b.0.ms));
    let place = all.last()?.1.clone()?;
    Some(Known::recorded(
        all.into_iter().map(|(a, _)| a).collect(),
        place,
    ))
}

fn bar_of(items: &[PlanEntry]) -> PlanBar {
    let status = |p: &PlanEntry| js::text(p.s.as_ref()).unwrap_or("").to_string();
    let done = items.iter().filter(|p| status(p) == "completed").count();
    PlanBar {
        done: u32::try_from(done).unwrap_or(u32::MAX),
        total: u32::try_from(items.len()).unwrap_or(u32::MAX),
        current: items
            .iter()
            .find(|p| status(p) == "in_progress")
            .and_then(|p| js::text(p.c.as_ref()))
            .map(str::to_string),
    }
}

fn plan_bar(s: &SnapSession) -> Option<Known<PlanBar>> {
    if !s.plan.is_empty() {
        return Some(Known::recorded(bar_of(&s.plan), s.said.plan_place.clone()?));
    }
    if !s.said.todos.is_empty() {
        return Some(Known::recorded(
            bar_of(&s.said.todos),
            s.said.todos_place.clone()?,
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Card, Said};
    use serde_json::json;
    use truth::Basis;

    fn at(line: u64) -> Option<Place> {
        Some(Place::SessionLine {
            file: "a.jsonl".to_string(),
            line,
        })
    }

    fn entry(text: &str, status: &str) -> PlanEntry {
        PlanEntry {
            c: Some(json!(text)),
            s: Some(json!(status)),
        }
    }

    fn reported() -> SnapSession {
        SnapSession {
            wraps: vec![
                Wrap {
                    t: 20.0,
                    text: "Second.".to_string(),
                    ask: true,
                    ask_text: "Start P0?".to_string(),
                    actions: vec!["Yes, start P0".to_string(), "Not yet".to_string()],
                    place: at(9),
                },
                Wrap {
                    t: 10.0,
                    text: "First.".to_string(),
                    place: at(4),
                    ..Wrap::default()
                },
            ],
            said: SaidFacts {
                cards: vec![Card {
                    t: 15.0,
                    question: "Which?".to_string(),
                    options: vec!["A".to_string(), "B".to_string()],
                    place: at(6),
                }],
                ..SaidFacts::default()
            },
            ..SnapSession::default()
        }
    }

    #[test]
    fn a_report_with_actions_gives_the_report_the_ask_and_the_offered_answers() {
        let s = session_said(&reported(), true);
        let texts: Vec<String> = match &s.reports {
            Known::Recorded { value, place }
                if *place == at(9).unwrap_or_else(|| place.clone()) =>
            {
                value.iter().map(|r| r.text.clone()).collect()
            }
            _ => Vec::new(),
        };
        assert_eq!(texts, vec!["First.", "Second."]);
        let asks: Vec<(String, Vec<String>, AskFrom)> = match &s.asks {
            Known::Recorded { value, .. } => value
                .iter()
                .map(|a| (a.question.clone(), a.answers.clone(), a.from))
                .collect(),
            _ => Vec::new(),
        };
        assert_eq!(
            asks,
            vec![
                (
                    "Which?".to_string(),
                    vec!["A".to_string(), "B".to_string()],
                    AskFrom::Card
                ),
                (
                    "Start P0?".to_string(),
                    vec!["Yes, start P0".to_string(), "Not yet".to_string()],
                    AskFrom::Report
                ),
            ]
        );
    }

    #[test]
    fn a_task_list_is_the_plan_bar_when_the_app_has_no_plan() {
        let mut s = SnapSession::default();
        s.said.todos = vec![
            entry("a", "completed"),
            entry("b", "in_progress"),
            entry("c", "pending"),
        ];
        s.said.todos_place = at(3);
        let bar = session_said(&s, false).plan_bar;
        assert!(matches!(
            &bar,
            Known::Recorded { value, .. }
                if value.done == 1 && value.total == 3 && value.current.as_deref() == Some("b")
        ));
        // the app's plan outranks a task list
        s.plan = vec![entry("x", "completed"), entry("y", "completed")];
        s.said.plan_place = at(8);
        let bar = session_said(&s, true).plan_bar;
        assert!(matches!(
            &bar,
            Known::Recorded { value, place }
                if value.done == 2 && value.total == 2 && value.current.is_none()
                    && *place == Place::SessionLine { file: "a.jsonl".to_string(), line: 8 }
        ));
    }

    #[test]
    fn with_no_app_tools_and_no_words_every_field_reads_not_known_with_its_reason() {
        let s = session_said(&SnapSession::default(), false);
        for (name, basis) in s.bases() {
            if ["reports", "asks", "planBar", "firstMessage", "lastWord"].contains(&name) {
                assert_eq!(basis, Basis::NotKnown, "{name}");
            }
        }
        assert!(matches!(
            s.reports,
            Known::NotKnown {
                why: Why::SourceAbsent {
                    source: Source::AppTools
                }
            }
        ));
        assert!(matches!(
            s.first_message,
            Known::NotKnown { why: Why::NoRecord }
        ));
        // app tools are on this machine, this session just has no report
        let s = session_said(&SnapSession::default(), true);
        assert!(matches!(s.reports, Known::NotKnown { why: Why::NoRecord }));
    }

    #[test]
    fn his_words_are_quoted_with_their_time() {
        let mut s = SnapSession::default();
        s.said.last_human = Some(Said {
            t: 5.0,
            text: "Go on".to_string(),
            place: at(2),
        });
        assert!(matches!(
            session_said(&s, false).last_word,
            Known::Recorded { value, .. } if value.text == "Go on" && value.ms.to_bits() == 5.0f64.to_bits()
        ));
    }
}
