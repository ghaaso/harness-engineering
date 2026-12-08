//! Find (picture 08; R-099): each word he typed is matched to the closest word of a session's title, first message and
//! last report: the same word, a word that starts with it, one or two letters wrong. The five closest sessions are
//! listed with why each matched and the scope is written: how many sessions were searched and which were not.
//!
//! The texts are the data's `find` (the reader's, for every session of every project it read); a text that is not known
//! is not searched and the session is counted among those whose texts are not known. A title counts 3, his own first
//! message 2, a brief from another session 1.5 (a first message whose starter is not known counts 1.5), a last report
//! counts 1. A session is a hit when at least two of the words typed (one, when only one was typed) match something.
//! Hits of equal weight keep the data's order.

use super::question::value;
use super::{Says, not_known, not_sent};
use crate::layout::input::{ScreenSession, ScreensInput};
use crate::logic::find::{Field, Match, score, words};
use truth::said::FindText;
use truth::{Known, Rule, Starter, Statement, Why};

/// The most sessions listed.
pub const MAX_HITS: usize = 5;
const TITLE: f64 = 3.0;
const HIS_FIRST: f64 = 2.0;
const A_BRIEF: f64 = 1.5;
const LAST_REPORT: f64 = 1.0;

/// One hit.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    /// The session's id.
    pub session: String,
    /// Its title, about its starter so that the page can open the session from it.
    pub title: Statement,
    /// Its status word.
    pub word: Statement,
    /// Which words matched, in which text ("“genetics” for “genetcs” in its brief").
    pub why: Statement,
}

/// What the screen says.
#[derive(Debug, Clone, PartialEq)]
pub struct Find {
    /// The words typed.
    pub query: String,
    /// "The 5 closest of 229 sessions".
    pub scope: Statement,
    /// What was searched and what was not.
    pub searched: Statement,
    /// The hits, closest first.
    pub hits: Vec<Hit>,
    /// That nothing matched, when nothing did.
    pub none: Option<Statement>,
}

/// The texts of a session as the data holds them, with what each rests on.
struct Texts<'a> {
    title: Option<&'a String>,
    first: Option<&'a String>,
    last: Option<&'a String>,
}

fn text(k: &Known<String>) -> Option<&String> {
    match k {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Some(value),
        Known::NotKnown { .. } => None,
    }
}

fn texts_of(t: &FindText) -> Texts<'_> {
    Texts {
        title: text(&t.title),
        first: text(&t.first_message),
        last: text(&t.last_report),
    }
}

/// The hits for `query`.
#[must_use]
pub fn find(input: &ScreensInput, query: &str) -> Find {
    let (list, under) = match value("Sessions searched", &input.day.find) {
        Ok(v) => v,
        Err(gap) => {
            return Find {
                query: query.to_owned(),
                scope: gap,
                searched: not_sent("What was searched"),
                hits: Vec::new(),
                none: None,
            };
        }
    };
    let total = list.len();
    let blind = list
        .iter()
        .filter(|t| {
            let x = texts_of(t);
            x.title.is_none() && x.first.is_none() && x.last.is_none()
        })
        .count();
    let counted = Known::worked_out((), Rule::CountedFromFacts);
    let searched = searched(total, blind, &under, &counted);
    let tokens = words(query);
    if tokens.is_empty() {
        return Find {
            query: query.to_owned(),
            scope: Statement::new(
                format!(
                    "Type what you remember of a session: {} to look through",
                    sessions(total)
                ),
                vec![under, counted],
            ),
            searched,
            hits: Vec::new(),
            none: None,
        };
    }
    let need = tokens.len().min(2);
    let mut scored: Vec<(f64, usize, Vec<Match>)> = Vec::new();
    for (at, t) in list.iter().enumerate() {
        let x = texts_of(t);
        let session = input.sessions.iter().find(|s| s.id == t.session);
        let first_weight = match session.map(|s| &s.starter) {
            Some(
                Known::Recorded {
                    value: Starter::You,
                    ..
                }
                | Known::WorkedOut {
                    value: Starter::You,
                    ..
                },
            ) => HIS_FIRST,
            _ => A_BRIEF,
        };
        let fields = [
            Field {
                label: "title",
                weight: TITLE,
                text: x.title.map_or("", String::as_str),
            },
            Field {
                label: "first message",
                weight: first_weight,
                text: x.first.map_or("", String::as_str),
            },
            Field {
                label: "last report",
                weight: LAST_REPORT,
                text: x.last.map_or("", String::as_str),
            },
        ];
        let s = score(&tokens, &fields);
        if s.matches.len() >= need {
            scored.push((s.total, at, s.matches));
        }
    }
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let found = scored.len();
    let hits: Vec<Hit> = scored
        .into_iter()
        .take(MAX_HITS)
        .filter_map(|(_, at, m)| list.get(at).map(|t| hit(input, t, &m, &under)))
        .collect();
    let (scope, none) = if hits.is_empty() {
        (
            Statement::new(
                format!("Of {}, none matches", sessions(total)),
                vec![under.clone(), counted.clone()],
            ),
            Some(Statement::new(
                format!(
                    "No session matches “{}”: none has two of these words, or words close to them, in its title, first message or last report",
                    query.trim()
                ),
                vec![under, counted],
            )),
        )
    } else {
        let n = hits.len();
        let lead = if found > n {
            format!(
                "The {n} closest of {found} that match, among {}",
                sessions(total)
            )
        } else {
            format!("The {n} closest of {}", sessions(total))
        };
        (Statement::new(lead, vec![under, counted]), None)
    };
    Find {
        query: query.to_owned(),
        scope,
        searched,
        hits,
        none,
    }
}

fn sessions(n: usize) -> String {
    if n == 1 {
        "1 session".to_owned()
    } else {
        format!("{n} sessions")
    }
}

/// "Searched: titles, first messages, last reports. Close spellings count." and the sessions with no text known.
fn searched(total: usize, blind: usize, under: &Known<()>, counted: &Known<()>) -> Statement {
    let mut text =
        "Searched: titles, first messages, last reports. Close spellings count.".to_owned();
    if blind > 0 {
        text.push_str(&format!(
            " {} of {total} have no text that is known and are not searched.",
            blind
        ));
    }
    Statement::new(text, vec![under.clone(), counted.clone()])
}

fn word_of(s: Option<&ScreenSession>, id: &str) -> Statement {
    match s {
        Some(s) => match value("Status", &s.said.word) {
            Ok((w, under)) => Statement::new(w.word(), vec![under]),
            Err(gap) => gap,
        }
        .about(s.id.clone(), &s.said.word),
        None => not_known("Status", Why::NoRecord)
            .about(id.to_owned(), &truth::not_sent::<truth::said::Word>()),
    }
}

fn hit(input: &ScreensInput, t: &FindText, matches: &[Match], under: &Known<()>) -> Hit {
    let session = input.sessions.iter().find(|s| s.id == t.session);
    let starter = session.map_or_else(truth::not_sent, |s| s.starter.clone());
    let shown = text(&t.title)
        .filter(|s| !s.trim().is_empty())
        .cloned()
        .or_else(|| {
            session
                .map(|s| s.name.clone())
                .filter(|n| !n.trim().is_empty())
        })
        .unwrap_or_else(|| t.session.clone());
    let title = Statement::new(shown, vec![t.title.ground()]).about(t.session.clone(), &starter);
    let first_you = matches!(
        starter,
        Known::Recorded {
            value: Starter::You,
            ..
        } | Known::WorkedOut {
            value: Starter::You,
            ..
        }
    );
    let label = |field: usize| match field {
        0 => "its title",
        1 if first_you => "your first message to it",
        1 => "its brief",
        _ => "its last report",
    };
    let parts: Vec<String> = matches
        .iter()
        .filter_map(|m| {
            if m.field == 0 {
                (m.word != m.token).then(|| format!("“{}” for “{}”", m.word, m.token))
            } else if m.word == m.token {
                Some(format!("“{}” in {}", m.word, label(m.field)))
            } else {
                Some(format!(
                    "“{}” in {} (for “{}”)",
                    m.word,
                    label(m.field),
                    m.token
                ))
            }
        })
        .collect();
    let why = if parts.is_empty() {
        "every word you typed is in its title".to_owned()
    } else {
        parts.join(" · ")
    };
    let mut grounds = vec![Known::worked_out((), Rule::MatchedYourWords), under.clone()];
    for m in matches {
        grounds.push(match m.field {
            0 => t.title.ground(),
            1 => t.first_message.ground(),
            _ => t.last_report.ground(),
        });
    }
    Hit {
        session: t.session.clone(),
        title,
        word: word_of(session, &t.session),
        why: Statement::new(why, grounds),
    }
}

impl Says for Find {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.scope];
        for h in &self.hits {
            out.extend([&h.title, &h.word, &h.why]);
        }
        out.extend(&self.none);
        out.push(&self.searched);
        out
    }
}
