//! Now (pictures 01, 10, 12, 13; R-092, R-095): what needs him, then his trees one layer at a time, each session with
//! its title, status word, plan bar and current step; folds hold only sessions that reported and were seen, or were
//! continued.
//!
//! Every statement rests on the facts it reads (R-090): a session's word, its starter, its plan, its reports. A fact
//! the data does not carry makes the statement that needs it "not known" with that fact's reason; nothing is guessed.
//! The tree is built from the starters: a session is on a layer only when the chain of its starters reaches him.
//! A session whose chain does not is counted in the last fold, not placed.

use super::question::{title, value};
use super::{Layer, Says, not_known, not_sent};
use crate::layout::input::{ScreenSession, ScreensInput, SessionFiles};
use truth::said::Word;
use truth::{Known, Rule, Starter, Statement, Why};

const MIN_MS: f64 = 60_000.0;

/// The data with each session once: a session whose id is a file of another session (the reader joined them, R-091) is
/// that session's, not a session of its own (`boxes.rs` does the same). The data without `firstPage` is returned as it is.
fn once(input: &ScreensInput) -> ScreensInput {
    let owner = SessionFiles::owners(&input.joined);
    let mut one = input.clone();
    one.sessions
        .retain(|s| owner.get(s.id.as_str()).is_none_or(|o| *o == s.id));
    one
}

/// One session on Now.
#[derive(Debug, Clone, PartialEq)]
pub struct NowRow {
    /// The session's id (the page's key; never drawn).
    pub session: String,
    /// Its layer: 1 for his own top sessions.
    pub layer: Layer,
    pub title: Statement,
    /// Its status word (R-092); the statement is about the session's status, so it carries the session and the word.
    pub word: Statement,
    /// "3 of 6 steps", or that no plan record is there yet.
    pub plan: Statement,
    /// The step in progress.
    pub step: Statement,
    /// "Layer 2": the layer it stands on, which the narrow list indents by.
    pub place: Statement,
}

/// What Now says. The statements come in this order ([`Says::statements`]): `needs_you`, `needs_more`, `needs_when`,
/// `needs_step`, `needs_why`, `away`, `layer`, `scope`, `shown`, then five statements per row (title, word, plan, step,
/// place), then one per fold.
#[derive(Debug, Clone, PartialEq)]
pub struct Now {
    /// What needs him: the first session that asks him, else the first stopped with no report; or "No session is
    /// asking you a question". About the session's status when there is one.
    pub needs_you: Statement,
    /// How many more sessions need him ("2 more need you").
    pub needs_more: Statement,
    /// When it asked ("Asked 5 min before this was read"), or when it stopped.
    pub needs_when: Statement,
    /// The step it was on, in its own words.
    pub needs_step: Statement,
    /// What it asked, or why it stopped ("Why it stopped is not recorded.").
    pub needs_why: Statement,
    /// "While you were away" with its count.
    pub away: Statement,
    /// "Layer 1 of N".
    pub layer: Statement,
    /// How many of the sessions read he started.
    pub scope: Statement,
    /// "7 sessions and 2 folds": how the statements after it divide into rows and folds.
    pub shown: Statement,
    /// The sessions of the layers on show, in the tree's order.
    pub rows: Vec<NowRow>,
    /// The folds: "3 reports", "2 finished sessions", "4 sessions not in your trees".
    pub folds: Vec<Statement>,
}

/// A session of the data with its place in his trees.
struct Placed<'a> {
    session: &'a ScreenSession,
    depth: u32,
}

/// A session that needs him: the session, its word and what the word rests on.
type Needing<'a> = (&'a ScreenSession, Word, Known<()>);

fn started_by_you(s: &ScreenSession) -> bool {
    matches!(
        &s.starter,
        Known::Recorded {
            value: Starter::You,
            ..
        } | Known::WorkedOut {
            value: Starter::You,
            ..
        }
    )
}

/// The sessions whose starters lead to him, in the tree's order (a session, then the sessions it started in the data's
/// order), and the sessions that do not, each with the reason.
fn place(input: &ScreensInput) -> (Vec<Placed<'_>>, Vec<(&ScreenSession, Known<()>)>) {
    let sessions = &input.sessions;
    let owner = SessionFiles::owners(&input.joined);
    let own = |id: &str| {
        owner
            .get(id)
            .map_or_else(|| id.to_owned(), |o| (*o).to_owned())
    };
    let mut placed: Vec<Placed<'_>> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    let mut stack: Vec<(&ScreenSession, u32)> = sessions
        .iter()
        .filter(|s| started_by_you(s))
        .map(|s| (s, 1))
        .rev()
        .collect();
    while let Some((s, depth)) = stack.pop() {
        if seen.contains(&s.id.as_str()) {
            continue;
        }
        seen.push(&s.id);
        placed.push(Placed { session: s, depth });
        let started = |c: &&ScreenSession| match &c.starter {
            Known::Recorded {
                value: Starter::Session { id },
                ..
            }
            | Known::WorkedOut {
                value: Starter::Session { id },
                ..
            } => own(id) == s.id,
            _ => false,
        };
        let kids: Vec<&ScreenSession> = sessions.iter().filter(started).collect();
        let below = depth.saturating_add(1);
        stack.extend(kids.into_iter().rev().map(|k| (k, below)));
    }
    let loose = sessions
        .iter()
        .filter(|s| !seen.contains(&s.id.as_str()))
        .map(|s| {
            let why = match &s.starter {
                Known::NotKnown { why } => why.clone(),
                Known::Recorded {
                    value: Starter::Session { id },
                    ..
                }
                | Known::WorkedOut {
                    value: Starter::Session { id },
                    ..
                } if !sessions.iter().any(|o| o.id == own(id)) => {
                    Why::StarterHasNoFile { id: id.clone() }
                }
                _ => Why::NoRecord,
            };
            (s, Known::not_known(why))
        })
        .collect();
    (placed, loose)
}

/// The word of a session, with what it rests on, when it is known.
fn word_of(s: &ScreenSession) -> Option<(Word, Known<()>)> {
    match &s.said.word {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
            Some((*value, s.said.word.ground()))
        }
        Known::NotKnown { .. } => None,
    }
}

/// The word's text on a row: the pictures write "stopped, no report".
const fn row_word(w: Word) -> &'static str {
    match w {
        Word::StoppedNoReport => "stopped, no report",
        other => other.word(),
    }
}

/// The sessions that need him, asking first and then stopped, each in the data's order.
fn needing(input: &ScreensInput) -> Vec<Needing<'_>> {
    let with = |want: Word| {
        input.sessions.iter().filter_map(move |s| {
            word_of(s)
                .filter(|(w, _)| *w == want)
                .map(|(w, g)| (s, w, g))
        })
    };
    with(Word::AsksYou)
        .chain(with(Word::StoppedNoReport))
        .collect()
}

/// What Now says on `input` at `layer`.
#[must_use]
pub fn now(whole: &ScreensInput, layer: Layer) -> Now {
    let one = once(whole);
    let input = &one;
    if input.sessions.is_empty() {
        return Now {
            needs_you: not_sent("What needs you"),
            needs_more: not_sent("Others that need you"),
            needs_when: not_sent("When it asked or stopped"),
            needs_step: not_sent("The step it was on"),
            needs_why: not_sent("What it asked or why it stopped"),
            away: not_sent("While you were away"),
            layer: not_sent("Layer"),
            scope: not_sent("What this reading covers"),
            shown: not_sent("What is on show"),
            rows: Vec::new(),
            folds: Vec::new(),
        };
    }
    let (placed, loose) = place(input);
    let needs = needing(input);
    let words: Vec<Known<()>> = input
        .sessions
        .iter()
        .map(|s| s.said.word.ground())
        .collect();
    let counted = Known::worked_out((), Rule::CountedFromFacts);
    let needs_you = needs_you(input, &needs, &words);
    let (needs_when, needs_step, needs_why) = detail(input, &needs, &needs_you);
    let needs_more = {
        let more = needs.len().saturating_sub(1);
        let text = if more == 0 {
            "No other session needs you".to_owned()
        } else {
            format!("{more} more need you")
        };
        let mut under = words;
        under.push(counted.clone());
        Statement::new(text, under)
    };
    let top = placed.iter().map(|p| p.depth).max().unwrap_or(0);
    let at = if layer == Layer::EVERY {
        top
    } else {
        layer.0.clamp(1, top.max(1))
    };
    let rows = rows(&placed, at);
    let folds = folds(&placed, &loose, at);
    let shown = Statement::new(
        format!("{} sessions and {} folds", rows.len(), folds.len()),
        vec![counted.clone()],
    );
    Now {
        needs_you,
        needs_more,
        needs_when,
        needs_step,
        needs_why,
        away: away(whole),
        layer: layer_statement(&placed, &loose, at, top),
        scope: scope(input, &counted),
        shown,
        rows,
        folds,
    }
}

fn needs_you(input: &ScreensInput, needs: &[Needing<'_>], words: &[Known<()>]) -> Statement {
    if let Some((s, w, under)) = needs.first() {
        let (text, rule) = if *w == Word::AsksYou {
            (
                format!("{} is asking you a question.", title(s)),
                Rule::AskedYou,
            )
        } else {
            (
                format!("{} stopped without a report.", title(s)),
                Rule::EndedWithNoReport,
            )
        };
        return Statement::new(text, vec![under.clone(), Known::worked_out((), rule)])
            .about(s.id.clone(), &s.said.word);
    }
    if let Some(gap) = input.sessions.iter().find_map(|s| match &s.said.word {
        Known::NotKnown { why } => Some(why.clone()),
        _ => None,
    }) {
        return not_known("Whether a session needs you", gap);
    }
    let mut under = words.to_vec();
    under.push(Known::worked_out((), Rule::AskedYou));
    Statement::new("No session is asking you a question.", under)
}

/// When it asked or stopped, the step it was on, and what it asked or why it stopped. The data carries no time of a
/// session's last record, so when a session stopped is not known.
fn detail(
    input: &ScreensInput,
    needs: &[Needing<'_>],
    needs_you: &Statement,
) -> (Statement, Statement, Statement) {
    let Some((s, w, _)) = needs.first() else {
        let nothing = || Statement::new("Nothing waits for you", needs_you.under.clone());
        return (nothing(), nothing(), nothing());
    };
    let step = match value("The step it was on", &s.said.plan_bar) {
        Ok((p, plan)) => match &p.current {
            Some(c) => Statement::new(format!("\u{201c}{c}\u{201d}"), vec![plan]),
            None => Statement::new("No step is in progress", vec![plan]),
        },
        Err(gap) => gap,
    };
    if *w != Word::AsksYou {
        let why = Statement::new(
            "Why it stopped is not recorded.",
            vec![Known::not_known(Why::NoRecord)],
        );
        return (not_sent("When it stopped"), step, why);
    }
    let ask = value("The question", &s.said.asks).map(|(asks, a)| (asks.last(), a));
    let when = match (&ask, value("The reading", &input.made)) {
        (Ok((Some(a), asked)), Ok((made, made_under))) => {
            let min = ((*made - a.ms) / MIN_MS).floor().max(0.0);
            Statement::new(
                format!("Asked {min} min before this was read"),
                vec![
                    asked.clone(),
                    made_under,
                    Known::worked_out((), Rule::CountedFromFacts),
                ],
            )
        }
        _ => not_known("When it asked", Why::NoRecord),
    };
    let why = match ask {
        Ok((Some(a), asked)) => Statement::new(a.question.clone(), vec![asked]),
        Ok((None, asked)) => Statement::new("No question is recorded", vec![asked]),
        Err(gap) => gap,
    };
    (when, step, why)
}

fn away(input: &ScreensInput) -> Statement {
    let h = super::head(input).away;
    if h.mark == truth::Basis::NotKnown {
        Statement::new("While you were away: not known", h.under)
    } else {
        let noun = if h.text == "1" { "entry" } else { "entries" };
        Statement::new(
            format!("{} {noun} came in while you were away", h.text),
            h.under,
        )
    }
}

fn layer_statement(
    placed: &[Placed<'_>],
    loose: &[(&ScreenSession, Known<()>)],
    at: u32,
    top: u32,
) -> Statement {
    if placed.is_empty() {
        let why = loose
            .iter()
            .find_map(|(_, g)| match g {
                Known::NotKnown { why } => Some(why.clone()),
                _ => None,
            })
            .unwrap_or(Why::NoRecord);
        return not_known("Layer", why);
    }
    let mut under: Vec<Known<()>> = placed.iter().map(|p| p.session.starter.ground()).collect();
    under.push(Known::worked_out((), Rule::CountedFromFacts));
    Statement::new(format!("Layer {at} of {top}"), under)
}

fn scope(input: &ScreensInput, counted: &Known<()>) -> Statement {
    let mine = input.sessions.iter().filter(|s| started_by_you(s)).count();
    let all = input.sessions.len();
    let mut under: Vec<Known<()>> = input.sessions.iter().map(|s| s.starter.ground()).collect();
    under.push(counted.clone());
    let text = if under.iter().all(Known::is_known) {
        format!("{mine} of {all} you started")
    } else {
        format!("At least {mine} of {all} you started")
    };
    Statement::new(text, under)
}

fn rows(placed: &[Placed<'_>], at: u32) -> Vec<NowRow> {
    placed
        .iter()
        .filter(|p| p.depth <= at && !folded(p.session))
        .map(|p| row(p.session, p.depth))
        .collect()
}

/// A fold holds the sessions that reported (and were seen) and the finished ones; nothing that works, asks, stopped,
/// carries a new report or whose word is not known.
fn folded(s: &ScreenSession) -> bool {
    matches!(word_of(s), Some((Word::Reported | Word::Finished, _)))
}

fn row(s: &ScreenSession, depth: u32) -> NowRow {
    let word = match value("Status", &s.said.word) {
        Ok((w, under)) => Statement::new(row_word(*w), vec![under]),
        Err(gap) => gap,
    }
    .about(s.id.clone(), &s.said.word);
    let (plan, step) = match &s.said.plan_bar {
        Known::NotKnown { why } => (
            Statement::new("No plan record yet", vec![Known::not_known(why.clone())]),
            not_known("Step", why.clone()),
        ),
        bar => match value("Plan", bar) {
            Ok((p, under)) => (
                Statement::new(
                    format!("{} of {} steps", p.done, p.total),
                    vec![under.clone()],
                ),
                match &p.current {
                    Some(c) => Statement::new(c.clone(), vec![under]),
                    None => Statement::new("No step in progress", vec![under]),
                },
            ),
            Err(gap) => (gap.clone(), gap),
        },
    };
    NowRow {
        session: s.id.clone(),
        layer: Layer(depth),
        title: Statement::new(title(s), vec![s.starter.ground()]),
        word,
        plan,
        step,
        place: Statement::new(
            format!("Layer {depth}"),
            vec![
                s.starter.ground(),
                Known::worked_out((), Rule::CountedFromFacts),
            ],
        ),
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn folds(placed: &[Placed<'_>], loose: &[(&ScreenSession, Known<()>)], at: u32) -> Vec<Statement> {
    let of = |want: Word| -> Vec<Known<()>> {
        placed
            .iter()
            .filter(|p| p.depth <= at)
            .filter_map(|p| {
                word_of(p.session)
                    .filter(|(w, _)| *w == want)
                    .map(|(_, g)| g)
            })
            .collect()
    };
    let mut out = Vec::new();
    let reports = of(Word::Reported);
    if !reports.is_empty() {
        out.push(Statement::new(
            plural(reports.len(), "report", "reports"),
            reports,
        ));
    }
    let done = of(Word::Finished);
    if !done.is_empty() {
        out.push(Statement::new(
            plural(done.len(), "finished session", "finished sessions"),
            done,
        ));
    }
    if !loose.is_empty() {
        out.push(Statement::new(
            format!(
                "{} not in your trees: who started them is not known",
                plural(loose.len(), "session", "sessions")
            ),
            loose.iter().map(|(_, g)| g.clone()).collect(),
        ));
    }
    out
}

impl Says for Now {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![
            &self.needs_you,
            &self.needs_more,
            &self.needs_when,
            &self.needs_step,
            &self.needs_why,
            &self.away,
            &self.layer,
            &self.scope,
            &self.shown,
        ];
        for r in &self.rows {
            out.extend([&r.title, &r.word, &r.plan, &r.step, &r.place]);
        }
        out.extend(&self.folds);
        out
    }
}
