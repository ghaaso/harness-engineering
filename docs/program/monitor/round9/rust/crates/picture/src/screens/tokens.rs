//! Tokens (picture 07; R-098): per tree and per session against a cap where a record states one (quoted), else "No cap
//! in its records"; the 24-hour total; the plan's meter as the last reading a session made, with its time.
//!
//! A tree is a session he started (a known starter of "you") with the sessions it started. Its tokens are the reader's
//! count of it and everything under it, each message once. A cap is a statement only where a record states one: the
//! brief's or the session's own words, quoted. A source this machine does not have (no briefs, no desktop app) makes the
//! statement that needs it "not known" with that reason; nothing is guessed.

use super::question::{clock, title, value};
use super::{Says, not_known, not_sent};
use crate::layout::input::{ScreenSession, ScreensInput};
use truth::{Known, Rule, Source, Starter, Statement, Why};

/// One session under a tree's top session, against its own cap.
#[derive(Debug, Clone, PartialEq)]
pub struct TokenRow {
    pub title: Statement,
    /// Its tokens and those of the sessions under it.
    pub used: Statement,
    /// Its cap, quoted, or "No cap in its records".
    pub cap: Statement,
}

/// A top session with the sessions it started.
#[derive(Debug, Clone, PartialEq)]
pub struct TokenTree {
    pub title: Statement,
    pub used: Statement,
    pub cap: Statement,
    /// "5 sessions it started", with how full the fullest is where a cap says it.
    pub started: Statement,
    /// The sessions it started, the biggest first.
    pub children: Vec<TokenRow>,
}

/// One window of the plan's meter.
#[derive(Debug, Clone, PartialEq)]
pub struct MeterRow {
    pub label: Statement,
    pub percent: Statement,
    pub resets: Statement,
}

/// What the screen says.
#[derive(Debug, Clone, PartialEq)]
pub struct Tokens {
    /// "<title> and its sessions have used 89 % of their cap".
    pub headline: Statement,
    /// The tokens of the last 24 hours.
    pub total_24h: Statement,
    /// The plan's meter and when a session read it, or not known.
    pub meter: Statement,
    /// "3 windows", or not known.
    pub windows_head: Statement,
    pub windows: Vec<MeterRow>,
    /// Whether the tool can read the meter itself.
    pub meter_note: Statement,
    pub trees: Vec<TokenTree>,
}

/// Tokens in the pictures' words: "17.7 M", "52 k".
fn millions(tokens: f64) -> String {
    if tokens >= 100_000.0 {
        format!("{:.1} M", tokens / 1_000_000.0)
    } else {
        format!("{:.0} k", tokens / 1_000.0)
    }
}

/// The tokens screen.
#[must_use]
pub fn tokens(input: &ScreensInput) -> Tokens {
    tokens_at(input, None)
}

/// The tokens screen, the meter's time written in the page's time zone (`tz_minutes` east of UTC); without one no time of
/// day is made up.
#[must_use]
pub fn tokens_at(input: &ScreensInput, tz_minutes: Option<f64>) -> Tokens {
    let counted = Known::worked_out((), Rule::CountedFromFacts);
    let total_24h = match value("Tokens in the last 24 hours", &input.day.tokens_24h) {
        Ok((t, under)) => Statement::new(
            format!("{} tokens in the last 24 hours", millions(*t)),
            vec![under, counted.clone()],
        ),
        Err(gap) => gap,
    };
    let (meter, windows_head, windows, meter_note) = meter_of(input, tz_minutes, &counted);
    let mut trees: Vec<TokenTree> = input
        .sessions
        .iter()
        .filter(|s| {
            matches!(
                s.starter,
                Known::Recorded {
                    value: Starter::You,
                    ..
                } | Known::WorkedOut {
                    value: Starter::You,
                    ..
                }
            )
        })
        .map(|s| tree_of(input, s, &counted))
        .collect();
    trees.sort_by(|a, b| size(&b.used).total_cmp(&size(&a.used)));
    Tokens {
        headline: headline(input, &counted),
        total_24h,
        meter,
        windows_head,
        windows,
        meter_note,
        trees,
    }
}

/// How big a statement of tokens says it is, for the order: not known is last.
fn size(used: &Statement) -> f64 {
    let mut parts = used.text.split(' ');
    let n: f64 = parts.next().and_then(|n| n.parse().ok()).unwrap_or(-1.0);
    match parts.next() {
        Some("M") => n * 1_000_000.0,
        Some("k") => n * 1_000.0,
        _ => -1.0,
    }
}

/// A session's tokens with those of the sessions under it.
fn used_of(s: &ScreenSession, counted: &Known<()>) -> Statement {
    match value("Its tokens", &s.said.tree_tokens) {
        Ok((t, under)) => Statement::new(millions(*t), vec![under, counted.clone()]),
        Err(gap) => gap,
    }
}

/// The share of its cap a session has used, in percent, where its cap and its tokens are both known.
fn share(s: &ScreenSession) -> Option<f64> {
    let cap = match &s.said.cap {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } if value.tokens > 0.0 => {
            value.tokens
        }
        _ => return None,
    };
    let used = match &s.said.tree_tokens {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => *value,
        Known::NotKnown { .. } => return None,
    };
    Some((used / cap * 100.0).round())
}

/// Its cap and how much of it is used, in the words of the screen of one session, or "No cap in its records".
fn cap_of(s: &ScreenSession, counted: &Known<()>) -> Statement {
    match &s.said.cap {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } if value.tokens > 0.0 => {
            let mut under = vec![s.said.cap.ground()];
            let text = match share(s) {
                Some(pct) => {
                    under.extend([s.said.tree_tokens.ground(), counted.clone()]);
                    format!(
                        "{pct:.0} % of its {} cap, \u{201c}{}\u{201d}",
                        millions(value.tokens),
                        value.quote
                    )
                }
                None => format!(
                    "Cap {}, \u{201c}{}\u{201d}",
                    millions(value.tokens),
                    value.quote
                ),
            };
            Statement::new(text, under)
        }
        Known::Recorded { .. } | Known::WorkedOut { .. } => not_known("Its cap", Why::NoRecord),
        Known::NotKnown {
            why:
                why @ (Why::SourceAbsent {
                    source: Source::Briefs,
                }
                | Why::NoRecord),
        } => Statement::new("No cap in its records", vec![Known::not_known(why.clone())]),
        Known::NotKnown { why } => not_known("Its cap", why.clone()),
    }
}

fn tree_of(input: &ScreensInput, root: &ScreenSession, counted: &Known<()>) -> TokenTree {
    let mut kids: Vec<&ScreenSession> = input
        .sessions
        .iter()
        .filter(|k| {
            matches!(&k.starter, Known::Recorded { value: Starter::Session { id }, .. }
                | Known::WorkedOut { value: Starter::Session { id }, .. } if *id == root.id)
        })
        .collect();
    kids.sort_by(|a, b| size(&used_of(b, counted)).total_cmp(&size(&used_of(a, counted))));
    let read = input.made.ground();
    let fullest = kids.iter().filter_map(|k| share(k)).reduce(f64::max);
    let mut under = vec![read, counted.clone()];
    under.extend(kids.iter().map(|k| k.starter.ground()));
    let count = kids.len();
    let started = match (count, fullest) {
        (0, _) => Statement::new("It started no session", under),
        (n, None) => Statement::new(
            format!(
                "{n} {} it started",
                if n == 1 { "session" } else { "sessions" }
            ),
            under,
        ),
        (n, Some(pct)) => {
            under.extend(kids.iter().map(|k| k.said.cap.ground()));
            Statement::new(
                format!(
                    "{n} {} it started, the fullest is at {pct:.0} % of its cap",
                    if n == 1 { "session" } else { "sessions" }
                ),
                under,
            )
        }
    };
    TokenTree {
        title: Statement::new(title(root), vec![input.made.ground()]),
        used: used_of(root, counted),
        cap: cap_of(root, counted),
        started,
        children: kids
            .iter()
            .map(|k| TokenRow {
                title: Statement::new(title(k), vec![input.made.ground()]),
                used: used_of(k, counted),
                cap: cap_of(k, counted),
            })
            .collect(),
    }
}

/// "<top session> and its sessions have used 89 % of their cap": the top session that has used the most of its cap, or
/// that no record states a cap, or that the reason is not known.
fn headline(input: &ScreensInput, counted: &Known<()>) -> Statement {
    let top = input
        .sessions
        .iter()
        .filter(|s| {
            matches!(
                s.starter,
                Known::Recorded {
                    value: Starter::You,
                    ..
                } | Known::WorkedOut {
                    value: Starter::You,
                    ..
                }
            )
        })
        .filter_map(|s| share(s).map(|p| (p, s)))
        .fold(None::<(f64, &ScreenSession)>, |best, (p, s)| match best {
            Some((q, _)) if q >= p => best,
            _ => Some((p, s)),
        });
    if let Some((pct, s)) = top {
        return Statement::new(
            format!(
                "{} and its sessions have used {pct:.0} % of their cap",
                title(s)
            ),
            vec![
                s.said.cap.ground(),
                s.said.tree_tokens.ground(),
                counted.clone(),
            ],
        );
    }
    if input.sessions.is_empty() {
        return not_sent("Tokens against caps");
    }
    let stated = input
        .sessions
        .iter()
        .any(|s| matches!(s.said.cap, Known::Recorded { .. } | Known::WorkedOut { .. }));
    if stated {
        return not_known("Tokens against caps", Why::NoRecord);
    }
    let why = input
        .sessions
        .iter()
        .find_map(|s| match &s.said.cap {
            Known::NotKnown { why } => Some(why.clone()),
            Known::Recorded { .. } | Known::WorkedOut { .. } => None,
        })
        .unwrap_or(Why::NoRecord);
    match why {
        why @ (Why::SourceAbsent {
            source: Source::Briefs,
        }
        | Why::NoRecord) => Statement::new(
            "No session states a cap in its records",
            vec![Known::not_known(why)],
        ),
        other => not_known("Tokens against caps", other),
    }
}

/// The plan's meter: its head with the time it was read, the windows it read, and the note on reading it ourselves.
fn meter_of(
    input: &ScreensInput,
    tz: Option<f64>,
    counted: &Known<()>,
) -> (Statement, Statement, Vec<MeterRow>, Statement) {
    let note = not_known("Whether the tool can read the meter itself", Why::NoRecord);
    match value("Your plan's meter", &input.day.meter) {
        Err(gap) => {
            let why = match &input.day.meter {
                Known::NotKnown { why } => why.clone(),
                Known::Recorded { .. } | Known::WorkedOut { .. } => Why::NotSent,
            };
            (
                gap,
                not_known("Windows of the meter", why),
                Vec::new(),
                note,
            )
        }
        Ok((m, under)) => {
            let head = match tz {
                Some(z) => format!(
                    "Your plan's meter, read by a session at {}",
                    clock(m.read_ms, z)
                ),
                None => "Your plan's meter, read by a session".to_owned(),
            };
            let n = m.windows.len();
            let windows_head = if n == 0 {
                Statement::new("No window in the reading", vec![under.clone()])
            } else {
                Statement::new(
                    format!("{n} {}", if n == 1 { "window" } else { "windows" }),
                    vec![under.clone(), counted.clone()],
                )
            };
            let rows = m
                .windows
                .iter()
                .map(|w| MeterRow {
                    label: Statement::new(capital(&w.label), vec![under.clone()]),
                    percent: Statement::new(
                        format!("{:.0} %", w.percent_used),
                        vec![under.clone()],
                    ),
                    resets: if w.resets.trim().is_empty() {
                        not_known("When it resets", Why::NoRecord)
                    } else {
                        Statement::new(format!("resets {}", w.resets), vec![under.clone()])
                    },
                })
                .collect();
            (Statement::new(head, vec![under]), windows_head, rows, note)
        }
    }
}

/// The text with its first letter in capitals.
fn capital(text: &str) -> String {
    let mut c = text.chars();
    c.next()
        .map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

impl Says for Tokens {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![
            &self.headline,
            &self.total_24h,
            &self.meter,
            &self.windows_head,
        ];
        for w in &self.windows {
            out.extend([&w.label, &w.percent, &w.resets]);
        }
        out.push(&self.meter_note);
        for t in &self.trees {
            out.extend([&t.title, &t.used, &t.cap, &t.started]);
            for c in &t.children {
                out.extend([&c.title, &c.used, &c.cap]);
            }
        }
        out
    }
}
