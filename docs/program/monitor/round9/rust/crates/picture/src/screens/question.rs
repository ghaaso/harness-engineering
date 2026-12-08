//! A waiting question (picture 03): the question in its own words, the report before it, the answers it offers, and the
//! state of his answer (saved, delivered, applied: only states that happened, step 1's U9).
//!
//! Every statement rests on the facts it reads: the session's status word (it asks only when the word says so), its
//! questions and reports as the reader sent them, the time of the reading. A fact that is not known makes the statement
//! that needs it "not known" with that fact's reason; nothing is guessed (R-090). The state of his answer is not a fact
//! of the data: the page shows it from what the server reports, so here it is not known.

use super::{Says, not_known, not_sent};
use crate::layout::input::{ScreenSession, ScreensInput};
use truth::said::{Ask, Report, Word};
use truth::{Known, Rule, Statement, Why};

/// What the screen says.
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    /// The session's id.
    pub session: String,
    /// "<title> is asking you a question".
    pub asking: Statement,
    /// When it was asked and how long it has waited.
    pub asked: Statement,
    /// The question in its own words.
    pub question: Statement,
    /// The report before it, quoted in full.
    pub report: Statement,
    /// How many answers it offers ("It offers 2 answers", "It offers no answer").
    pub offers: Statement,
    /// The answers it offers, in order.
    pub answers: Vec<Statement>,
    /// What has happened to his answer.
    pub state: Statement,
}

const MIN_MS: f64 = 60_000.0;

/// The value of a fact and what it rests on, or the statement "<what>: not known" with the fact's own reason.
pub(super) fn value<'a, T>(
    what: &str,
    fact: &'a Known<T>,
) -> Result<(&'a T, Known<()>), Statement> {
    match fact {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
            Ok((value, fact.ground()))
        }
        Known::NotKnown { why } => Err(not_known(what, why.clone())),
    }
}

/// The session's title: its name, else its id.
pub(super) fn title(s: &ScreenSession) -> &str {
    if s.name.trim().is_empty() {
        &s.id
    } else {
        &s.name
    }
}

/// `HH:MM` of `ms` in the page's time zone (minutes east of UTC).
pub(super) fn clock(ms: f64, tz_minutes: f64) -> String {
    let r = (ms / MIN_MS + tz_minutes).rem_euclid(1440.0);
    format!(
        "{:02}:{:02}",
        (r / 60.0).floor(),
        r.rem_euclid(60.0).floor()
    )
}

/// The question `session` asks.
#[must_use]
pub fn question(input: &ScreensInput, session: &str) -> Question {
    question_at(input, session, None)
}

/// The question `session` asks, its time written in the page's time zone (`tz_minutes` east of UTC); without one the
/// time of day is not known and only the wait is said.
#[must_use]
pub fn question_at(input: &ScreensInput, session: &str, tz_minutes: Option<f64>) -> Question {
    let state = not_sent("Your answer");
    let Some(s) = input.sessions.iter().find(|s| s.id == session) else {
        let none = |what: &str| not_known(what, Why::NoRecord);
        return Question {
            session: session.to_owned(),
            asking: none("Asking you"),
            asked: none("When it asked"),
            question: none("The question"),
            report: none("The report before it"),
            offers: none("The answers it offers"),
            answers: Vec::new(),
            state,
        };
    };
    let name = title(s);
    let (word, word_under) = match value("Asking you", &s.said.word) {
        Ok(w) => w,
        Err(gap) => return unknown(session, &gap, None, state),
    };
    if *word != Word::AsksYou {
        let said = |text: String| Statement::new(text, vec![word_under.clone()]);
        return Question {
            session: session.to_owned(),
            asking: said(format!("{name} is not asking you a question now")),
            asked: said("No question is waiting".to_owned()),
            question: said("No question is waiting".to_owned()),
            report: said("No question is waiting, so no report is quoted".to_owned()),
            offers: said("No question is waiting, so no answers are offered".to_owned()),
            answers: Vec::new(),
            state,
        };
    }
    let asking = Statement::new(
        format!("{name} is asking you a question"),
        vec![word_under, Known::worked_out((), Rule::AskedYou)],
    );
    let ask = match value("The question", &s.said.asks) {
        Ok((asks, under)) => asks.last().map(|a| (a, under)),
        Err(gap) => return unknown(session, &gap, Some(asking), state),
    };
    let Some((ask, asks_under)) = ask else {
        let gap = not_known("The question", Why::NoRecord);
        return unknown(session, &gap, Some(asking), state);
    };
    Question {
        session: session.to_owned(),
        asking,
        asked: asked(input, ask, &asks_under, tz_minutes),
        question: Statement::new(ask.question.clone(), vec![asks_under.clone()]),
        report: report_before(s, ask, &asks_under),
        offers: offers(ask, &asks_under),
        answers: ask
            .answers
            .iter()
            .map(|a| Statement::new(a.clone(), vec![asks_under.clone()]))
            .collect(),
        state,
    }
}

/// A screen with a gap: the statements that depend on the missing fact are "not known" for that fact's reason. When the
/// session is known to ask (`asking`), that is said and only the question's own words are the gap's statement.
fn unknown(
    session: &str,
    gap: &Statement,
    asking: Option<Statement>,
    state: Statement,
) -> Question {
    let same = |what: &str| Statement::new(format!("{what}: not known"), gap.under.clone());
    Question {
        session: session.to_owned(),
        question: if asking.is_some() {
            gap.clone()
        } else {
            same("The question")
        },
        asking: asking.unwrap_or_else(|| gap.clone()),
        asked: same("When it asked"),
        report: same("The report before it"),
        offers: same("The answers it offers"),
        answers: Vec::new(),
        state,
    }
}

/// "Asked 19:19, waiting 3 min": the time of day needs the page's time zone, the wait needs the time of the reading.
fn asked(
    input: &ScreensInput,
    ask: &Ask,
    asks_under: &Known<()>,
    tz_minutes: Option<f64>,
) -> Statement {
    let waited = value("The reading", &input.made).ok().map(|(made, under)| {
        let min = ((*made - ask.ms) / MIN_MS).floor().max(0.0);
        (min, under)
    });
    let counted = Known::worked_out((), Rule::CountedFromFacts);
    match (tz_minutes, waited) {
        (Some(tz), Some((min, made))) => Statement::new(
            format!("Asked {}, waiting {min} min", clock(ask.ms, tz)),
            vec![asks_under.clone(), made, counted],
        ),
        (Some(tz), None) => Statement::new(
            format!("Asked {}", clock(ask.ms, tz)),
            vec![asks_under.clone()],
        ),
        (None, Some((min, made))) => Statement::new(
            format!("Asked {min} min before this was read"),
            vec![asks_under.clone(), made, counted],
        ),
        (None, None) => not_sent("When it asked"),
    }
}

/// The last report written at or before the question, quoted in full.
fn report_before(s: &ScreenSession, ask: &Ask, asks_under: &Known<()>) -> Statement {
    let (reports, under) = match value("The report before it", &s.said.reports) {
        Ok(r) => r,
        Err(gap) => return gap,
    };
    let before: Option<&Report> = reports.iter().rev().find(|r| r.ms <= ask.ms);
    let under = vec![under, asks_under.clone()];
    match before {
        Some(r) => Statement::new(format!("\u{201c}{}\u{201d}", r.text), under),
        None => Statement::new("No report before the question", under),
    }
}

/// How many answers it offers, said so that "none" is a fact of the record and not a gap.
fn offers(ask: &Ask, asks_under: &Known<()>) -> Statement {
    let text = match ask.answers.len() {
        0 => "It offers no answer".to_owned(),
        1 => "It offers 1 answer".to_owned(),
        n => format!("It offers {n} answers"),
    };
    Statement::new(text, vec![asks_under.clone()])
}

impl Says for Question {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![
            &self.asking,
            &self.asked,
            &self.question,
            &self.report,
            &self.offers,
        ];
        out.extend(&self.answers);
        out.push(&self.state);
        out
    }
}
