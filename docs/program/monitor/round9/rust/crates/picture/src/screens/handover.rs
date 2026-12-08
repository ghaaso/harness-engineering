//! Hand over (picture 09; R-100): a checked list made from the records, with no model: what needs a person, reports not
//! picked up, what runs, his last word, tokens, the meter. Copy as text and Save as a file take the ticked rows only.
//!
//! Every row is a statement made from the records by a fixed sentence; nothing is written by a model. A fact the data
//! does not carry leaves out the sentence that needs it (a row never claims it) or, for a row that is only that fact,
//! says "not known" with the reason; such a row is not ticked at first.
//!
//! Order of the statements, which the page reads by place: the line that says how it was made; then four sections in this
//! order (needs a person, reported and not picked up, running, tokens), each a count whose first word is the number of
//! rows, then each row as two statements (its title, what it says).

use super::away::{day_clock, top_of};
use super::question::{clock, title, value};
use super::{Says, not_known};
use crate::layout::input::{ScreenSession, ScreensInput};
use truth::said::{Report, Word};
use truth::{Basis, Known, Rule, Statement};

/// One row of the list; he may untick it.
#[derive(Debug, Clone, PartialEq)]
pub struct HandoverRow {
    /// Whether it is ticked when the screen opens: every row that states something, none that is only "not known".
    pub ticked: bool,
    pub title: Statement,
    pub says: Statement,
}

/// One section: how many rows, and the rows.
#[derive(Debug, Clone, PartialEq)]
pub struct HandoverSection {
    /// "3 rows" or "None".
    pub count: Statement,
    pub rows: Vec<HandoverRow>,
}

/// What the screen says.
#[derive(Debug, Clone, PartialEq)]
pub struct Handover {
    /// "Put together from the records as read at 02:58".
    pub made: Statement,
    /// Sessions that need a person: asking him, or stopped with no report.
    pub needs: HandoverSection,
    /// Reports whose coordinator stopped after they came in.
    pub reported: HandoverSection,
    /// What runs, and his last word to it.
    pub running: HandoverSection,
    /// Tokens of the trees above against their caps, and the plan's meter.
    pub tokens: HandoverSection,
}

/// The hand-over list; no time of day is written (the page's time zone is not given).
#[must_use]
pub fn handover(input: &ScreensInput) -> Handover {
    handover_at(input, None)
}

/// The hand-over list, its times written in the page's time zone (`tz_minutes` east of UTC).
#[must_use]
pub fn handover_at(input: &ScreensInput, tz: Option<f64>) -> Handover {
    let made = match value("Put together from the records", &input.made) {
        Ok((ms, under)) => Statement::new(
            match tz {
                Some(tz) => format!(
                    "Put together from the records as read at {}",
                    clock(*ms, tz)
                ),
                None => "Put together from the records as read".to_owned(),
            },
            vec![under],
        ),
        Err(gap) => gap,
    };
    let tops: Vec<&ScreenSession> = input
        .sessions
        .iter()
        .filter(|s| top_of(input, s).id == s.id)
        .collect();
    let word = |s: &ScreenSession| match &s.said.word {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Some(*value),
        Known::NotKnown { .. } => None,
    };
    let needing: Vec<&ScreenSession> = tops
        .iter()
        .copied()
        .filter(|s| matches!(word(s), Some(Word::AsksYou | Word::StoppedNoReport)))
        .collect();
    let running: Vec<&ScreenSession> = tops
        .iter()
        .copied()
        .filter(|s| word(s) == Some(Word::Working))
        .collect();
    let stopped = |id: &str| {
        input
            .sessions
            .iter()
            .find(|o| o.id == id)
            .is_some_and(|o| word(o) == Some(Word::StoppedNoReport))
    };
    let waiting: Vec<&ScreenSession> = input
        .sessions
        .iter()
        .filter(|s| matches!(word(s), Some(Word::Reported | Word::NewReport)))
        .filter(|s| match &s.starter {
            Known::Recorded {
                value: truth::Starter::Session { id },
                ..
            }
            | Known::WorkedOut {
                value: truth::Starter::Session { id },
                ..
            } => stopped(id),
            _ => false,
        })
        .collect();
    let mut on_show: Vec<&ScreenSession> = needing.clone();
    on_show.extend(running.iter().copied());
    Handover {
        made,
        needs: section(
            "Needs a person",
            input,
            needing.iter().map(|s| needs_row(input, s, tz)).collect(),
        ),
        reported: section(
            "Reported and not picked up",
            input,
            waiting.iter().map(|s| reported_row(input, s, tz)).collect(),
        ),
        running: section("Running", input, running_rows(input, &running, tz)),
        tokens: section("Tokens", input, token_rows(input, &on_show, tz)),
    }
}

/// A section of `rows`; when nothing was read (the reading is not known) its count is not known, never "None".
fn section(what: &str, input: &ScreensInput, rows: Vec<HandoverRow>) -> HandoverSection {
    if let Known::NotKnown { why } = &input.made {
        return HandoverSection {
            count: not_known(what, why.clone()),
            rows,
        };
    }
    let n = rows.len();
    let text = match n {
        0 => "None".to_owned(),
        1 => "1 row".to_owned(),
        n => format!("{n} rows"),
    };
    HandoverSection {
        count: Statement::new(text, vec![Known::worked_out((), Rule::CountedFromFacts)]),
        rows,
    }
}

fn row(title: Statement, says: Statement) -> HandoverRow {
    HandoverRow {
        ticked: says.mark != Basis::NotKnown,
        title,
        says,
    }
}

fn quote(text: &str) -> String {
    format!("\u{201c}{text}\u{201d}")
}

fn at(ms: f64, tz: Option<f64>) -> Option<String> {
    tz.map(|tz| day_clock(ms, tz))
}

/// "Your last word to it, Mon 19:28: “…”", when his last word to the session is known.
fn last_word(s: &ScreenSession, tz: Option<f64>, under: &mut Vec<Known<()>>) -> Option<String> {
    let (q, ground) = value("His last word", &s.said.last_word).ok()?;
    under.push(ground);
    Some(match at(q.ms, tz) {
        Some(t) => format!("Your last word to it, {t}: {}", quote(&q.text)),
        None => format!("Your last word to it: {}", quote(&q.text)),
    })
}

fn needs_row(input: &ScreensInput, s: &ScreenSession, tz: Option<f64>) -> HandoverRow {
    let head = Statement::new(title(s), vec![input.made.ground()]);
    let mut under = vec![s.said.word.ground()];
    let mut text = if matches!(
        s.said.word.as_ref(),
        Known::Recorded {
            value: Word::AsksYou,
            ..
        } | Known::WorkedOut {
            value: Word::AsksYou,
            ..
        }
    ) {
        match value("Its question", &s.said.asks) {
            Ok((asks, ground)) => match asks.last() {
                Some(a) => {
                    under.push(ground);
                    format!("Asking you: {}", quote(&a.question))
                }
                None => "Asking you.".to_owned(),
            },
            Err(_) => "Asking you.".to_owned(),
        }
    } else {
        let step = match &s.said.plan_bar {
            Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
                value.current.as_ref().map(|c| {
                    under.push(s.said.plan_bar.ground());
                    c.clone()
                })
            }
            Known::NotKnown { .. } => None,
        };
        match step {
            Some(c) => format!(
                "Stopped without a report, on the step {}. Why is not recorded.",
                quote(&c)
            ),
            None => "Stopped without a report. Why is not recorded.".to_owned(),
        }
    };
    if let Some(w) = last_word(s, tz, &mut under) {
        text.push(' ');
        text.push_str(&w);
    }
    row(head, Statement::new(text, under))
}

fn last_report(s: &ScreenSession) -> Option<(Report, Known<()>)> {
    let (reports, ground) = value("Its reports", &s.said.reports).ok()?;
    reports.last().map(|r| (r.clone(), ground))
}

fn reported_row(input: &ScreensInput, s: &ScreenSession, tz: Option<f64>) -> HandoverRow {
    let head = Statement::new(title(s), vec![input.made.ground()]);
    let mut under = vec![s.said.word.ground()];
    let text = match last_report(s) {
        Some((r, ground)) => {
            under.push(ground);
            match at(r.ms, tz) {
                Some(t) => format!("Reported {t}: {}", quote(&r.text)),
                None => format!("Reported: {}", quote(&r.text)),
            }
        }
        None => "Reported.".to_owned(),
    };
    row(head, Statement::new(text, under))
}

fn running_rows(
    input: &ScreensInput,
    running: &[&ScreenSession],
    tz: Option<f64>,
) -> Vec<HandoverRow> {
    let mut rows: Vec<HandoverRow> = running
        .iter()
        .map(|s| {
            let head = Statement::new(title(s), vec![input.made.ground()]);
            let mut under = vec![s.said.word.ground()];
            let text = match &s.said.plan_bar {
                Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
                    under.push(s.said.plan_bar.ground());
                    match &value.current {
                        Some(c) => format!(
                            "Working, on step {} of {}: {}.",
                            value.done.saturating_add(1),
                            value.total,
                            quote(c)
                        ),
                        None => "Working; no step of its plan is in progress.".to_owned(),
                    }
                }
                Known::NotKnown { .. } => "Working; it has no plan in its records.".to_owned(),
            };
            row(head, Statement::new(text, under))
        })
        .collect();
    let latest = running
        .iter()
        .filter_map(|s| match &s.said.last_word {
            Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Some((*s, value)),
            Known::NotKnown { .. } => None,
        })
        .max_by(|a, b| a.1.ms.total_cmp(&b.1.ms));
    if let Some((s, q)) = latest {
        let when = tz.map_or_else(String::new, |tz| format!("{}: ", clock(q.ms, tz)));
        rows.push(row(
            Statement::new(
                format!("Your last word to {}", title(s)),
                vec![input.made.ground()],
            ),
            Statement::new(
                format!("{when}{}", quote(&q.text)),
                vec![s.said.last_word.ground()],
            ),
        ));
    }
    rows
}

/// "98.1 M" or "110 M".
fn mega(tokens: f64) -> String {
    let m = tokens / 1_000_000.0;
    if m.fract() == 0.0 {
        format!("{m:.0} M")
    } else {
        format!("{m:.1} M")
    }
}

fn token_rows(input: &ScreensInput, trees: &[&ScreenSession], tz: Option<f64>) -> Vec<HandoverRow> {
    let mut rows: Vec<HandoverRow> = trees
        .iter()
        .map(|s| {
            let started = match value("The sessions under it", &s.said.under) {
                Ok((u, _)) if u.sessions > 0 => format!(" and the {} it started", u.sessions),
                _ => String::new(),
            };
            let head = Statement::new(format!("{}{started}", title(s)), vec![input.made.ground()]);
            let says = match value("Tokens of the tree", &s.said.tree_tokens) {
                Err(gap) => gap,
                Ok((used, ground)) => {
                    let mut under = vec![ground];
                    let text = match value("Its cap", &s.said.cap) {
                        Ok((cap, cap_ground)) if cap.tokens > 0.0 => {
                            under.push(cap_ground);
                            under.push(Known::worked_out((), Rule::CountedFromFacts));
                            format!(
                                "{} of {}, {:.0} % of the cap.",
                                mega(*used),
                                mega(cap.tokens),
                                (*used / cap.tokens * 100.0).round()
                            )
                        }
                        _ => format!("{}; no cap in its records.", mega(*used)),
                    };
                    Statement::new(text, under)
                }
            };
            row(head, says)
        })
        .collect();
    rows.push(meter_row(input, tz));
    rows
}

fn meter_row(input: &ScreensInput, tz: Option<f64>) -> HandoverRow {
    let head = Statement::new("Your plan\u{2019}s meter", vec![input.made.ground()]);
    let says = match value("The plan\u{2019}s meter", &input.day.meter) {
        Err(gap) => gap,
        Ok((m, ground)) => {
            let windows: Vec<String> = m
                .windows
                .iter()
                .enumerate()
                .map(|(i, w)| {
                    let label = if i == 0 {
                        capital(&w.label)
                    } else {
                        w.label.clone()
                    };
                    format!("{label} {:.0} %", w.percent_used)
                })
                .collect();
            let read = tz.map_or_else(String::new, |tz| format!(" at {}", clock(m.read_ms, tz)));
            Statement::new(
                format!("{}, as read by a session{read}.", windows.join(", ")),
                vec![ground],
            )
        }
    };
    row(head, says)
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

impl Says for HandoverSection {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.count];
        for r in &self.rows {
            out.extend([&r.title, &r.says]);
        }
        out
    }
}

impl Says for Handover {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.made];
        for s in [&self.needs, &self.reported, &self.running, &self.tokens] {
            out.extend(s.statements());
        }
        out
    }
}
