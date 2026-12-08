//! While you were away (picture 04; R-096): the stretch between his last two messages in the project, or from his last
//! to now; per tree, newest first, what stopped and what reported (each report quoted); the refusals in the stretch;
//! Mark all as seen.
//!
//! A report stays new until he marks it seen (picture 04, which he approved with "Yes, these"); R-092's other end, a
//! later message from him, does not end it here. A report is on the screen when it was written at or after the
//! stretch's start and his mark of seen, if any, is older than it. Every statement rests on the facts it reads and
//! carries the weakest of them (R-090); a source the data does not carry makes the statement that needs it not known.
//!
//! Order of the statements, which the page reads by place: the stretch; then for each tree its title, its state, a count
//! whose first word is the number of entries, and each entry as four statements (when, word, title, text); then the
//! refusals of the stretch.

use super::question::{clock, title, value};
use super::{Says, not_known, not_sent};
use crate::layout::input::{ScreenSession, ScreensInput};
use std::collections::BTreeSet;
use truth::said::{Refusal, StretchEnd, Word};
use truth::{Known, Rule, Starter, Statement, Why};

const MIN_MS: f64 = 60_000.0;
const DAY_MS: f64 = 86_400_000.0;
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// One entry of a tree: what a session did in the stretch.
#[derive(Debug, Clone, PartialEq)]
pub struct AwayEntry {
    /// "Mon 23:22", or not known where no record dates it.
    pub when: Statement,
    /// "reported" or "stopped".
    pub word: Statement,
    /// The session's title.
    pub title: Statement,
    /// The report quoted, or what it was on when it stopped.
    pub text: Statement,
}

/// One tree in the stretch.
#[derive(Debug, Clone, PartialEq)]
pub struct AwayTree {
    /// The top session's id.
    pub session: String,
    pub title: Statement,
    /// The top session's state word now.
    pub state: Statement,
    /// "3 entries".
    pub count: Statement,
    /// What each session of it did in the stretch, newest first.
    pub entries: Vec<AwayEntry>,
}

/// What the screen says.
#[derive(Debug, Clone, PartialEq)]
pub struct Away {
    /// "Mon 19:28 to 02:52 \u{b7} 7 h 24 min with no message from you in this project".
    pub stretch: Statement,
    /// The trees with something in the stretch, newest first.
    pub trees: Vec<AwayTree>,
    /// The refusals in the stretch and what followed.
    pub refusals: Statement,
}

impl Away {
    /// How many entries the trees hold.
    #[must_use]
    pub fn entry_count(&self) -> usize {
        self.trees.iter().map(|t| t.entries.len()).sum()
    }
}

/// The stretch while he was away; no time of day is written (the page's time zone is not given).
#[must_use]
pub fn away(input: &ScreensInput) -> Away {
    away_at(input, None)
}

/// The stretch while he was away, its times written in the page's time zone (`tz_minutes` east of UTC); without one
/// only durations are said and no time of day is made up.
#[must_use]
pub fn away_at(input: &ScreensInput, tz_minutes: Option<f64>) -> Away {
    let (span, span_under) = match value("While you were away", &input.day.stretch) {
        Ok((s, under)) => (*s, under),
        Err(gap) => {
            let under = gap.under.clone();
            return Away {
                stretch: gap,
                trees: Vec::new(),
                refusals: Statement::new("Refused calls while you were away: not known", under),
            };
        }
    };
    let open = matches!(span.to, StretchEnd::Now);
    let to_ms = match span.to {
        StretchEnd::Message { ms } => Some(ms),
        StretchEnd::Now => value("The reading", &input.made).ok().map(|(m, _)| *m),
    };
    let mut under = vec![span_under.clone()];
    if open {
        under.push(input.made.ground());
    }
    let win = Window {
        from: span.from_ms,
        to: to_ms,
    };
    Away {
        stretch: Statement::new(stretch_words(&win, open, tz_minutes), under),
        trees: trees(input, &win, &span_under, tz_minutes),
        refusals: refusals(input, &win, &span_under),
    }
}

/// The stretch as the screen bounds it.
struct Window {
    from: f64,
    /// Where it ends; `None` when it is open and the reading's time is not known.
    to: Option<f64>,
}

impl Window {
    fn holds(&self, ms: f64) -> bool {
        ms >= self.from && self.to.is_none_or(|to| ms <= to)
    }
}

/// `Mon 23:22` of `ms` in the page's time zone (minutes east of UTC).
pub(super) fn day_clock(ms: f64, tz_minutes: f64) -> String {
    let day = ((ms + tz_minutes * MIN_MS) / DAY_MS).floor();
    let weekday = (day + 4.0).rem_euclid(7.0);
    let name = WEEKDAYS
        .iter()
        .zip(0_u8..)
        .find(|(_, i)| (f64::from(*i) - weekday).abs() < 0.5)
        .map_or("", |(n, _)| *n);
    format!("{name} {}", clock(ms, tz_minutes))
}

/// "7 h 24 min" or "24 min".
pub(super) fn duration(minutes: f64) -> String {
    let total = minutes.max(0.0).floor();
    let hours = (total / 60.0).floor();
    let rest = total - hours * 60.0;
    if hours > 0.0 {
        format!("{hours} h {rest} min")
    } else {
        format!("{rest} min")
    }
}

fn stretch_words(win: &Window, open: bool, tz: Option<f64>) -> String {
    let tail = win.to.map_or_else(
        || "No message from you in this project since".to_owned(),
        |t| {
            format!(
                "{} with no message from you in this project",
                duration((t - win.from) / MIN_MS)
            )
        },
    );
    let Some(tz) = tz else { return tail };
    let end = match (open, win.to) {
        (true, _) => "now".to_owned(),
        (false, Some(t)) if t - win.from >= DAY_MS => day_clock(t, tz),
        (false, Some(t)) => clock(t, tz),
        (false, None) => "his next message".to_owned(),
    };
    format!("{} to {end} \u{b7} {tail}", day_clock(win.from, tz))
}

/// A session's top: the session whose starter is he, or the session itself where who started it is not known.
pub(super) fn top_of<'a>(input: &'a ScreensInput, s: &'a ScreenSession) -> &'a ScreenSession {
    let mut at = s;
    let mut seen = BTreeSet::new();
    while seen.insert(at.id.as_str()) {
        let (Known::Recorded { value, .. } | Known::WorkedOut { value, .. }) = &at.starter else {
            break;
        };
        let Starter::Session { id } = value else {
            break;
        };
        match input.sessions.iter().find(|o| o.id == *id) {
            Some(up) => at = up,
            None => break,
        }
    }
    at
}

/// Whether a report written at `ms` is still new: he has not marked it seen.
fn is_new(s: &ScreenSession, ms: f64) -> bool {
    match &s.said.seen {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => ms > *value,
        Known::NotKnown { .. } => true,
    }
}

/// One entry and when it happened, for the order.
struct Dated {
    at: Option<f64>,
    entry: AwayEntry,
}

fn when_of(input: &ScreensInput, ms: f64, tz: Option<f64>, under: &Known<()>) -> Statement {
    let counted = Known::worked_out((), Rule::CountedFromFacts);
    match (tz, value("The reading", &input.made).ok()) {
        (Some(tz), _) => Statement::new(day_clock(ms, tz), vec![under.clone()]),
        (None, Some((made, made_under))) => Statement::new(
            format!("{} before this was read", duration((*made - ms) / MIN_MS)),
            vec![under.clone(), made_under, counted],
        ),
        (None, None) => not_sent("When it reported"),
    }
}

fn entries_of(
    input: &ScreensInput,
    s: &ScreenSession,
    win: &Window,
    span: &Known<()>,
    tz: Option<f64>,
) -> Vec<Dated> {
    let read = input.made.ground();
    let mut out = Vec::new();
    if let Ok((reports, under)) = value("Its reports", &s.said.reports) {
        for r in reports
            .iter()
            .filter(|r| r.ms >= win.from && is_new(s, r.ms))
        {
            out.push(Dated {
                at: Some(r.ms),
                entry: AwayEntry {
                    when: when_of(input, r.ms, tz, &under),
                    word: Statement::new("reported", vec![under.clone(), span.clone()]),
                    title: Statement::new(title(s), vec![read.clone()]),
                    text: Statement::new(
                        format!("\u{201c}{}\u{201d}", r.text),
                        vec![under.clone()],
                    ),
                },
            });
        }
    }
    if let Ok((Word::StoppedNoReport, word_under)) = value("Its state", &s.said.word) {
        let step = match &s.said.plan_bar {
            Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => value
                .current
                .as_ref()
                .map(|c| (c.clone(), s.said.plan_bar.ground())),
            Known::NotKnown { .. } => None,
        };
        let mut under = vec![word_under.clone()];
        let text = match step {
            Some((c, ground)) => {
                under.push(ground);
                format!("It was on the step \u{201c}{c}\u{201d}. Why it stopped is not recorded.")
            }
            None => "Why it stopped is not recorded.".to_owned(),
        };
        out.push(Dated {
            at: None,
            entry: AwayEntry {
                when: not_known("When it stopped", Why::NoRecord),
                word: Statement::new("stopped", vec![word_under]),
                title: Statement::new(title(s), vec![read]),
                text: Statement::new(text, under),
            },
        });
    }
    out
}

fn trees(input: &ScreensInput, win: &Window, span: &Known<()>, tz: Option<f64>) -> Vec<AwayTree> {
    let mut groups: Vec<(&ScreenSession, Vec<Dated>)> = Vec::new();
    for s in &input.sessions {
        let items = entries_of(input, s, win, span, tz);
        if items.is_empty() {
            continue;
        }
        let top = top_of(input, s);
        match groups.iter_mut().find(|(t, _)| t.id == top.id) {
            Some((_, all)) => all.extend(items),
            None => groups.push((top, items)),
        }
    }
    let key = |d: &Dated| d.at.unwrap_or(f64::INFINITY);
    let newest = |items: &[Dated]| items.iter().map(key).fold(f64::NEG_INFINITY, f64::max);
    groups.sort_by(|a, b| newest(&b.1).total_cmp(&newest(&a.1)));
    groups
        .into_iter()
        .map(|(top, mut items)| {
            items.sort_by(|a, b| key(b).total_cmp(&key(a)));
            let n = items.len();
            let state = match &top.said.word {
                Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
                    Statement::new(value.word(), vec![top.said.word.ground()])
                }
                Known::NotKnown { why } => not_known("State", why.clone()),
            }
            .about(&top.id, &top.said.word);
            let count = if n == 1 {
                "1 entry".to_owned()
            } else {
                format!("{n} entries")
            };
            AwayTree {
                session: top.id.clone(),
                title: Statement::new(title(top), vec![input.made.ground()]),
                state,
                count: Statement::new(count, vec![Known::worked_out((), Rule::CountedFromFacts)]),
                entries: items.into_iter().map(|d| d.entry).collect(),
            }
        })
        .collect()
}

fn refusals(input: &ScreensInput, win: &Window, span: &Known<()>) -> Statement {
    let (all, under) = match value("Refused calls while you were away", &input.day.refusals) {
        Ok(r) => r,
        Err(gap) => return gap,
    };
    let inside: Vec<&Refusal> = all.iter().filter(|r| win.holds(r.ms)).collect();
    let under = vec![
        under,
        span.clone(),
        Known::worked_out((), Rule::CountedFromFacts),
    ];
    let n = inside.len();
    if n == 0 {
        return Statement::new("None while you were away", under);
    }
    let followed = inside
        .iter()
        .filter(|r| !matches!(r.next, Known::NotKnown { .. }))
        .count();
    let tail = match (followed == n, n) {
        (true, 1) => ", passed on the next try".to_owned(),
        (true, _) => ", each passed on the next try".to_owned(),
        (false, _) => format!(
            ", {followed} followed by an allowed call, {} not known to have been",
            n.saturating_sub(followed)
        ),
    };
    Statement::new(format!("{n} while you were away{tail}"), under)
}

impl Says for Away {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.stretch];
        for t in &self.trees {
            out.extend([&t.title, &t.state, &t.count]);
            for e in &t.entries {
                out.extend([&e.when, &e.word, &e.title, &e.text]);
            }
        }
        out.push(&self.refusals);
        out
    }
}
