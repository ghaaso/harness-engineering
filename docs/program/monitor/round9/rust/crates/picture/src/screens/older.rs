//! Older sessions (picture 14; R-101): by the key O and a button, every older top session he started, newest record
//! first, the sessions under each, and the count whose starter is not known.
//!
//! The list is the data's `older` (the reader's light list of every session of the projects read); a session is a row
//! here only when its starter is known to be him. A session started by another session is under one of the rows, and one
//! whose starter is not known is only counted, never drawn as a top session (R-090). Every row is about its session's
//! starter, so the page can open the session from the statement of its title.

use super::question::value;
use super::{Says, not_known, not_sent};
use crate::layout::input::ScreensInput;
use crate::layout::js;
use crate::planview::draw::dm;
use truth::said::{OlderSession, Under};
use truth::{Known, Rule, Starter, Statement, Why};

const MIN_MS: f64 = 60_000.0;
const DAY_MIN: f64 = 1440.0;
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// One older top session.
#[derive(Debug, Clone, PartialEq)]
pub struct OlderRow {
    /// The session's id.
    pub session: String,
    pub title: Statement,
    /// "last record Sat 5 Dec".
    pub last_record: Statement,
    /// "8 sessions under it, 3 layers".
    pub under: Statement,
}

/// What the list says.
#[derive(Debug, Clone, PartialEq)]
pub struct Older {
    /// "26, newest record first".
    pub headline: Statement,
    pub rows: Vec<OlderRow>,
    /// "78 more sessions: who started them is not known".
    pub not_known: Statement,
}

/// The older sessions, their last records said as a number of days before the reading (no time zone is given).
#[must_use]
pub fn older(input: &ScreensInput) -> Older {
    older_at(input, None)
}

/// The older sessions, each last record dated in the page's time zone (`tz_minutes` east of UTC); without one the
/// date is not known and only the days before the reading are said.
#[must_use]
pub fn older_at(input: &ScreensInput, tz_minutes: Option<f64>) -> Older {
    let not_known = starter_not_known(input);
    let (list, list_under) = match value("Older sessions", &input.day.older) {
        Ok(l) => l,
        Err(gap) => {
            return Older {
                headline: gap,
                rows: Vec::new(),
                not_known,
            };
        }
    };
    let mut mine: Vec<(&OlderSession, Known<()>)> = list
        .iter()
        .filter_map(|o| match &o.starter {
            Known::Recorded {
                value: Starter::You,
                ..
            }
            | Known::WorkedOut {
                value: Starter::You,
                ..
            } => Some((o, o.starter.ground())),
            _ => None,
        })
        .collect();
    mine.sort_by(|a, b| b.0.last_ms.total_cmp(&a.0.last_ms));
    let mut under = vec![
        list_under.clone(),
        Known::worked_out((), Rule::CountedFromFacts),
    ];
    under.extend(mine.iter().map(|(_, g)| g.clone()));
    let headline = if mine.is_empty() {
        Statement::new("No older session started by you", under)
    } else {
        Statement::new(format!("{}, newest record first", mine.len()), under)
    };
    let rows = mine
        .iter()
        .map(|(o, starter)| row(input, o, starter, &list_under, tz_minutes))
        .collect();
    Older {
        headline,
        rows,
        not_known,
    }
}

/// One row: the title (about its session's starter), the date of its last record and what is under it.
fn row(
    input: &ScreensInput,
    o: &OlderSession,
    starter: &Known<()>,
    list_under: &Known<()>,
    tz_minutes: Option<f64>,
) -> OlderRow {
    let name = if o.title.trim().is_empty() {
        o.id.as_str()
    } else {
        o.title.as_str()
    };
    OlderRow {
        session: o.id.clone(),
        title: Statement::new(name, vec![starter.clone()]).about(o.id.clone(), &o.starter),
        last_record: last_record(input, o, list_under, tz_minutes),
        under: under_it(&o.under),
    }
}

/// "last record Sat 5 Dec" in the page's time zone, else "last record 5 days before this was read".
fn last_record(
    input: &ScreensInput,
    o: &OlderSession,
    list_under: &Known<()>,
    tz_minutes: Option<f64>,
) -> Statement {
    if !o.last_ms.is_finite() {
        return not_known("Its last record", Why::NoRecord);
    }
    if let Some(tz) = tz_minutes {
        let day = ((o.last_ms / MIN_MS + tz) / DAY_MIN).floor();
        let weekday = js::index((day + 4.0).rem_euclid(7.0))
            .and_then(|i| WEEKDAYS.get(i))
            .copied()
            .unwrap_or("");
        return Statement::new(
            format!("last record {weekday} {}", dm(o.last_ms, -tz)),
            vec![list_under.clone()],
        );
    }
    match value("The reading", &input.made) {
        Ok((made, made_under)) => {
            let days = ((*made - o.last_ms) / (MIN_MS * DAY_MIN)).floor().max(0.0);
            let unit = if days.total_cmp(&1.0).is_eq() {
                "day"
            } else {
                "days"
            };
            Statement::new(
                format!("last record {days} {unit} before this was read"),
                vec![
                    list_under.clone(),
                    made_under,
                    Known::worked_out((), Rule::CountedFromFacts),
                ],
            )
        }
        Err(_) => not_sent("Its last record"),
    }
}

/// "8 sessions under it, 3 layers", "no session under it".
fn under_it(under: &Known<Under>) -> Statement {
    match under {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
            let text = match (value.sessions, value.layers) {
                (0, _) => "no session under it".to_owned(),
                (1, 1) => "1 session under it, 1 layer".to_owned(),
                (1, l) => format!("1 session under it, {l} layers"),
                (n, 1) => format!("{n} sessions under it, 1 layer"),
                (n, l) => format!("{n} sessions under it, {l} layers"),
            };
            Statement::new(text, vec![under.ground()])
        }
        Known::NotKnown { why } => not_known("Sessions under it", why.clone()),
    }
}

/// "78 more sessions of this project: who started them is not known to this reading".
fn starter_not_known(input: &ScreensInput) -> Statement {
    match value(
        "Sessions whose starter is not known",
        &input.day.older_not_known,
    ) {
        Err(gap) => gap,
        Ok((0, under)) => Statement::new(
            "No session of this project has a starter that is not known",
            vec![under],
        ),
        Ok((1, under)) => Statement::new(
            "1 more session of this project: who started it is not known to this reading",
            vec![under],
        ),
        Ok((n, under)) => Statement::new(
            format!(
                "{n} more sessions of this project: who started them is not known to this reading"
            ),
            vec![under],
        ),
    }
}

impl Says for Older {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.headline];
        for r in &self.rows {
            out.extend([&r.title, &r.last_record, &r.under]);
        }
        out.push(&self.not_known);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screens::planted;
    use truth::{Basis, Place};

    const DAY_MS: f64 = 86_400_000.0;

    fn texts(o: &Older) -> Vec<String> {
        o.statements().iter().map(|s| s.text.clone()).collect()
    }

    fn at(id: &str) -> Place {
        Place::SessionLine {
            file: format!("{id}.jsonl"),
            line: 1,
        }
    }

    #[test]
    fn the_planted_older_session_is_a_row_with_its_date_and_what_is_under_it() {
        let o = older_at(&planted::older(), Some(0.0));
        assert_eq!(
            texts(&o),
            vec![
                "1, newest record first",
                "Read the library",
                "last record Mon 1 Dec",
                "2 sessions under it, 1 layer",
                "1 more session of this project: who started it is not known to this reading",
            ]
        );
        assert_eq!(o.rows.len(), 1);
        for s in o.statements() {
            assert_ne!(s.mark, Basis::NotKnown, "{s:?}");
            assert!(s.has_record(), "{s:?}");
        }
    }

    #[test]
    fn a_row_names_its_session_so_the_page_can_open_it() {
        let o = older_at(&planted::older(), Some(0.0));
        let about = o.rows.first().and_then(|r| r.title.topic());
        assert_eq!(about.map(truth::About::session), Some("o1"));
    }

    #[test]
    fn the_date_follows_the_page_time_zone() {
        // 05:46 UTC on Monday 1 December is the evening of Sunday at six hours west
        let o = older_at(&planted::older(), Some(-360.0));
        assert_eq!(
            o.rows.first().map(|r| r.last_record.text.as_str()),
            Some("last record Sun 30 Nov")
        );
    }

    #[test]
    fn without_a_time_zone_the_days_before_the_reading_are_said() {
        let o = older(&planted::older());
        assert_eq!(
            o.rows.first().map(|r| r.last_record.text.as_str()),
            Some("last record 5 days before this was read")
        );
    }

    #[test]
    fn rows_are_newest_record_first_and_only_those_he_started() -> Result<(), String> {
        let mut input = planted::older();
        let Known::Recorded { value, place } = input.day.older.clone() else {
            return Err("planted data holds a recorded list".to_owned());
        };
        let mut list = value;
        let one = |id: &str, days: f64, starter: Known<Starter>| OlderSession {
            id: id.to_owned(),
            title: format!("job {id}"),
            first_ms: planted::MADE - 9.0 * DAY_MS,
            last_ms: planted::MADE - days * DAY_MS,
            starter,
            under: truth::not_sent(),
        };
        list.push(one("o2", 2.0, Known::recorded(Starter::You, at("o2"))));
        list.push(one("o3", 8.0, Known::recorded(Starter::You, at("o3"))));
        let by_session = Starter::Session {
            id: "p1".to_owned(),
        };
        list.push(one("o4", 1.0, Known::recorded(by_session, at("o4"))));
        list.push(one("o5", 1.0, truth::not_sent()));
        input.day.older = Known::Recorded { value: list, place };
        let o = older(&input);
        let ids: Vec<&str> = o.rows.iter().map(|r| r.session.as_str()).collect();
        assert_eq!(ids, vec!["o2", "o1", "o3"]);
        assert_eq!(o.headline.text, "3, newest record first");
        let third = o.rows.get(2).map(|r| (r.under.mark, r.under.text.as_str()));
        assert_eq!(
            third,
            Some((Basis::NotKnown, "Sessions under it: not known"))
        );
        Ok(())
    }

    #[test]
    fn no_older_list_is_not_known_and_never_an_empty_list() {
        let o = older(&ScreensInput::default());
        assert!(o.rows.is_empty());
        assert_eq!(o.headline.text, "Older sessions: not known");
        assert_eq!(o.headline.mark, Basis::NotKnown);
        assert_eq!(
            o.not_known.text,
            "Sessions whose starter is not known: not known"
        );
        assert!(o.statements().iter().all(|s| s.has_record()));
    }

    #[test]
    fn an_empty_list_is_a_fact_and_a_zero_count_is_said() {
        let mut input = planted::older();
        input.day.older = Known::recorded(
            Vec::new(),
            Place::Read {
                source: "the session store".to_owned(),
                at_ms: planted::MADE,
            },
        );
        input.day.older_not_known = Known::worked_out(0, Rule::CountedFromFacts);
        let o = older(&input);
        assert_eq!(o.headline.text, "No older session started by you");
        assert_ne!(o.headline.mark, Basis::NotKnown);
        assert_eq!(
            o.not_known.text,
            "No session of this project has a starter that is not known"
        );
    }
}
