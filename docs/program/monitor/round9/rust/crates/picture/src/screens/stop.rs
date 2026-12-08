//! Stopping a session (picture 11; R-102): the dialog names what stops (the turn and its step), the helpers still
//! running, and what stays (the sessions it started that work); it shows only states that happened.
//!
//! The state of the stop is not a fact of the data: the page shows it from what the server reports, so here it is not
//! known. A session that does not work has no turn to stop, and the dialog says so.

use super::question::{title, value};
use super::{Says, not_known, not_sent};
use crate::layout::input::{ScreenSession, ScreensInput};
use truth::said::Word;
use truth::{Known, Rule, Starter, Statement, Why};

/// What the dialog says.
#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    /// The session's id.
    pub session: String,
    /// What stops: its turn and the step in progress.
    pub stops: Statement,
    /// Its helpers still running, or "It has no helper running".
    pub helpers: Statement,
    /// What stays: the sessions it started that work.
    pub stays: Vec<Statement>,
    /// What has happened to the stop.
    pub state: Statement,
}

/// One session that works under another: the session and the facts that say so.
type Running<'a> = (&'a ScreenSession, Vec<Known<()>>);

/// Whether `other` works and was started by `session`: yes or no with the facts that say so, or the fact that is
/// missing when it cannot be told.
fn runs_under(other: &ScreenSession, session: &str) -> Result<(bool, Vec<Known<()>>), Known<()>> {
    let mut under = Vec::new();
    let mine = match &other.starter {
        Known::NotKnown { why } => {
            // started by whom is not known: it matters only if it could be working
            return match &other.said.word {
                Known::Recorded { value, .. } | Known::WorkedOut { value, .. }
                    if *value != Word::Working =>
                {
                    Ok((false, vec![other.said.word.ground()]))
                }
                _ => Err(Known::not_known(why.clone())),
            };
        }
        starter @ (Known::Recorded { value, .. } | Known::WorkedOut { value, .. }) => {
            under.push(starter.ground());
            matches!(value, Starter::Session { id } if id == session)
        }
    };
    if !mine {
        return Ok((false, under));
    }
    match &other.said.word {
        word @ (Known::Recorded { value, .. } | Known::WorkedOut { value, .. }) => {
            under.push(word.ground());
            Ok((*value == Word::Working, under))
        }
        Known::NotKnown { why } => Err(Known::not_known(why.clone())),
    }
}

/// The helpers of `session` that work, and the facts that leave it open whether others do.
fn helpers_of<'a>(input: &'a ScreensInput, session: &str) -> (Vec<Running<'a>>, Vec<Known<()>>) {
    let mut running = Vec::new();
    let mut open = Vec::new();
    for other in input.sessions.iter().filter(|o| o.id != session) {
        match runs_under(other, session) {
            Ok((true, under)) => running.push((other, under)),
            Ok((false, _)) => {}
            Err(gap) => open.push(gap),
        }
    }
    (running, open)
}

/// The stop dialog of `session`.
#[must_use]
pub fn stop(input: &ScreensInput, session: &str) -> Stop {
    let state = not_sent("The stop");
    let Some(s) = input.sessions.iter().find(|s| s.id == session) else {
        return Stop {
            session: session.to_owned(),
            stops: not_known("What stops", Why::NoRecord),
            helpers: not_known("Helpers running", Why::NoRecord),
            stays: Vec::new(),
            state,
        };
    };
    let name = title(s);
    let stops = match value("What stops", &s.said.word) {
        Err(gap) => gap,
        Ok((Word::Working, under)) => working(s, name, under),
        Ok((_, under)) => Statement::new(
            format!("{name} is not in a turn now: there is no turn to stop"),
            vec![under],
        ),
    };
    let (running, open) = helpers_of(input, session);
    let helpers = helper_count(&running, &open);
    let stays = running
        .iter()
        .map(|(h, under)| {
            let mut all = under.clone();
            all.push(Known::worked_out((), Rule::CountedFromFacts));
            Statement::new(
                format!("{} keeps working: it is a session of its own", title(h)),
                all,
            )
        })
        .collect();
    Stop {
        session: session.to_owned(),
        stops,
        helpers,
        stays,
        state,
    }
}

/// "<title> is working on step 1 of 5, “…”": the step only when the plan is known.
fn working(s: &ScreenSession, name: &str, word: Known<()>) -> Statement {
    match value("The plan", &s.said.plan_bar) {
        Ok((bar, plan)) => {
            let step = match &bar.current {
                Some(text) => format!(
                    "{name} is working on step {} of {}, \u{201c}{text}\u{201d}",
                    f64::from(bar.done) + 1.0,
                    bar.total
                ),
                None => format!("{name} is working; no step of its plan is in progress"),
            };
            Statement::new(step, vec![word, plan])
        }
        Err(_) => Statement::new(format!("{name} is working"), vec![word]),
    }
}

/// "It has no helper running" or how many it has; the sessions whose start or state is not known leave it open.
fn helper_count(running: &[Running<'_>], open: &[Known<()>]) -> Statement {
    let mut text = match running.len() {
        0 => "It has no helper running".to_owned(),
        1 => "It has 1 helper running".to_owned(),
        n => format!("It has {n} helpers running"),
    };
    let mut under: Vec<Known<()>> = running.iter().flat_map(|(_, u)| u.clone()).collect();
    under.push(Known::worked_out((), Rule::CountedFromFacts));
    if !open.is_empty() {
        text.push_str(&format!(
            " that are known; {} sessions whose start or state is not known may add to it",
            open.len()
        ));
        under.extend(open.iter().cloned());
    }
    Statement::new(text, under)
}

impl Says for Stop {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.stops, &self.helpers];
        out.extend(&self.stays);
        out.push(&self.state);
        out
    }
}
