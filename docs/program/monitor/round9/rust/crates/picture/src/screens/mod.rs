//! The screens of 8 December (his "Yes, these" to the fourteen pictures, r58-1012; SRS.md R-092, R-095 to R-103): what
//! each screen says, as plain data.
//!
//! One module per screen. Each screen is a function of the page's data ([`ScreensInput`](crate::layout::input::ScreensInput)) and the screen's own
//! arguments, and returns a struct of [`Statement`]s: every statement carries how it is known (R-090), and its mark is the
//! weakest fact under it. A screen that has nothing to state from the data states "not known" with the reason, never a
//! value. The trees of Now (01, 12, 13) and of one coordinator (02) are drawn by the layout; their words come from here.
//! The page draws each screen from its statements ([`Says::statements`]).
//!
//! [`planted`] gives each screen data planted for its tests.

pub mod away;
pub mod find;
pub mod handover;
pub mod now;
pub mod older;
pub mod planted;
pub mod question;
pub mod refused;
pub mod session;
pub mod stop;
pub mod tokens;
pub mod tree;

use crate::layout::input::ScreensInput;
use truth::{Known, Statement, Why};

/// The screens by name, as the page routes to them and the address names them (R-093).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScreenName {
    /// 01, 10, 12, 13: what needs him and the trees on layers.
    Now,
    /// 02: one coordinator and the sessions under it.
    Tree,
    /// 05: one session, what it left.
    Session,
    /// 04: while you were away.
    Away,
    /// 09: hand over.
    Handover,
    /// 06: refused calls.
    Refused,
    /// 07: tokens.
    Tokens,
    /// 08: find a session.
    Find,
    /// 03: a waiting question.
    Question,
    /// 11: stopping a session.
    Stop,
    /// 14: older sessions.
    Older,
}

impl ScreenName {
    /// Every screen.
    pub const ALL: [Self; 11] = [
        Self::Now,
        Self::Tree,
        Self::Session,
        Self::Away,
        Self::Handover,
        Self::Refused,
        Self::Tokens,
        Self::Find,
        Self::Question,
        Self::Stop,
        Self::Older,
    ];

    /// The screen's name in the address and in the page's calls.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Now => "now",
            Self::Tree => "tree",
            Self::Session => "session",
            Self::Away => "away",
            Self::Handover => "handover",
            Self::Refused => "refused",
            Self::Tokens => "tokens",
            Self::Find => "find",
            Self::Question => "question",
            Self::Stop => "stop",
            Self::Older => "older",
        }
    }

    /// The screen a name names, if any.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }

    /// The screen one of the fourteen approved pictures shows (`"01"` to `"14"`), with the layer of Now it is drawn at:
    /// 12 is one layer, 13 every layer, 01 and 10 the second of three (the pictures' own "2 of 3"); 14 is Now with the
    /// older sessions open, whose list is the screen [`Self::Older`].
    #[must_use]
    pub fn of_picture(n: &str) -> Option<(Self, Option<Layer>)> {
        Some(match n {
            "01" | "10" => (Self::Now, Some(Layer(2))),
            "12" => (Self::Now, Some(Layer(1))),
            "13" => (Self::Now, Some(Layer::EVERY)),
            "02" => (Self::Tree, None),
            "03" => (Self::Question, None),
            "04" => (Self::Away, None),
            "05" => (Self::Session, None),
            "06" => (Self::Refused, None),
            "07" => (Self::Tokens, None),
            "08" => (Self::Find, None),
            "09" => (Self::Handover, None),
            "11" => (Self::Stop, None),
            "14" => (Self::Older, None),
            _ => return None,
        })
    }

    /// The screen and layer `name` names: a screen's name (`"away"`) or a picture's number (`"04"`).
    #[must_use]
    pub fn named(name: &str) -> Option<(Self, Option<Layer>)> {
        Self::from_name(name)
            .map(|s| (s, None))
            .or_else(|| Self::of_picture(name))
    }
}

/// What a screen says: every statement it makes, in the order the page draws them.
pub trait Says {
    /// Every statement of the screen.
    fn statements(&self) -> Vec<&Statement>;
}

/// A layer of Now: 1 is his own top sessions and what needs him; the last holds every session under them (R-095).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Layer(pub u32);

impl Layer {
    /// Every layer: Now draws its last layer, whatever the number of layers is.
    pub const EVERY: Self = Self(u32::MAX);
}

/// What the page asks of a screen besides its name (the JSON of `screen(name, args)`; every key may be left out).
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ScreenArgs {
    /// The time the screen is read at (epoch ms); the data's own reading when left out.
    pub now: Option<f64>,
    /// The page's time zone, in minutes east of UTC, for the times the screen writes.
    pub tz_minutes: Option<f64>,
    /// The layer of Now; the first when left out and the name gives none.
    pub layer: Option<u32>,
    /// The session of the screens of one session (tree, session, question, stop).
    pub session: Option<String>,
    /// The words find looks for.
    pub query: Option<String>,
}

/// Every statement the screen `name` makes on `input`, in the order the page draws them; `None` when no screen has the
/// name. The layer is the arguments' when given, else the picture's, else the first.
#[must_use]
pub fn say(
    name: &str,
    input: &ScreensInput,
    args: &ScreenArgs,
) -> Option<(ScreenName, Vec<Statement>)> {
    let (screen, layer) = ScreenName::named(name)?;
    let layer = args.layer.map(Layer).or(layer).unwrap_or(Layer(1));
    let session = args.session.as_deref().unwrap_or("");
    let says: Box<dyn Says> = match screen {
        ScreenName::Now => Box::new(now::now(input, layer)),
        ScreenName::Tree => Box::new(tree::tree_at(input, session, args.tz_minutes)),
        ScreenName::Session => Box::new(session::session_at(input, session, args.tz_minutes)),
        ScreenName::Away => Box::new(away::away_at(input, args.tz_minutes)),
        ScreenName::Handover => Box::new(handover::handover_at(input, args.tz_minutes)),
        ScreenName::Refused => Box::new(refused::refused_at(input, args.tz_minutes)),
        ScreenName::Tokens => Box::new(tokens::tokens_at(input, args.tz_minutes)),
        ScreenName::Find => Box::new(find::find(input, args.query.as_deref().unwrap_or(""))),
        ScreenName::Question => Box::new(question::question_at(input, session, args.tz_minutes)),
        ScreenName::Stop => Box::new(stop::stop(input, session)),
        ScreenName::Older => Box::new(older::older_at(input, args.tz_minutes)),
    };
    Some((screen, says.statements().into_iter().cloned().collect()))
}

/// The head of every screen (pictures 01 to 14): the count beside "While you were away". The head's other words are
/// the page's own buttons and the data's scope line; they state no fact of the sessions.
#[derive(Debug, Clone, PartialEq)]
pub struct Head {
    /// How many entries the stretch while he was away holds: the count of [`away::away`]'s entries, as known as the
    /// weakest of them; not known while the stretch is.
    pub away: Statement,
}

/// The head on `input`.
#[must_use]
pub fn head(input: &ScreensInput) -> Head {
    let a = away::away(input);
    let entries: Vec<&Statement> = a
        .trees
        .iter()
        .flat_map(|t| &t.entries)
        .flat_map(|e| [&e.when, &e.word, &e.title, &e.text])
        .collect();
    let away = if a.stretch.mark == truth::Basis::NotKnown {
        Statement::new("While you were away: not known", a.stretch.under.clone())
    } else {
        let mut under = a.stretch.under.clone();
        under.extend(entries.iter().flat_map(|s| s.under.iter().cloned()));
        Statement::new(a.entry_count().to_string(), under)
    };
    Head { away }
}

impl Says for Head {
    fn statements(&self) -> Vec<&Statement> {
        vec![&self.away]
    }
}

/// A session's own words: a recorded statement whose text stands in quotation marks, as the pictures write them
/// ("“quoted” a session's own words", the footer of marks).
#[must_use]
pub fn is_quote(s: &Statement) -> bool {
    let t = s.text.trim();
    s.mark == truth::Basis::Recorded
        && t.chars().count() >= 2
        && ((t.starts_with('\u{201c}') && t.ends_with('\u{201d}'))
            || (t.starts_with('"') && t.ends_with('"')))
}

/// The statement of a screen's slot when the data does not carry what it rests on: "<what>: not known", marked not
/// known, with the reason under it.
#[must_use]
pub fn not_known(what: &str, why: Why) -> Statement {
    Statement::new(
        format!("{what}: not known"),
        vec![Known::<()>::not_known(why)],
    )
}

/// The statement of a slot the data given to the page did not carry ([`Why::NotSent`]).
#[must_use]
pub fn not_sent(what: &str) -> Statement {
    not_known(what, Why::NotSent)
}

#[cfg(test)]
mod tests {
    use super::*;
    use truth::Basis;

    #[test]
    fn every_screen_name_reads_back() {
        for s in ScreenName::ALL {
            assert_eq!(ScreenName::from_name(s.name()), Some(s));
        }
        assert_eq!(ScreenName::from_name("history"), None);
    }

    #[test]
    fn every_picture_names_a_screen_and_nothing_else_does() {
        let named: Vec<(String, &str)> = (1..=14)
            .map(|n| format!("{n:02}"))
            .filter_map(|n| ScreenName::of_picture(&n).map(|(s, _)| (n, s.name())))
            .collect();
        assert_eq!(named.len(), 14, "{named:?}");
        for s in ScreenName::ALL {
            assert!(
                named.iter().any(|(_, n)| *n == s.name()),
                "{} has no picture",
                s.name()
            );
        }
        assert_eq!(
            ScreenName::of_picture("12"),
            Some((ScreenName::Now, Some(Layer(1))))
        );
        assert_eq!(
            ScreenName::of_picture("13"),
            Some((ScreenName::Now, Some(Layer::EVERY)))
        );
        assert_eq!(ScreenName::named("away"), Some((ScreenName::Away, None)));
        assert_eq!(ScreenName::named("15"), None);
        assert_eq!(
            ScreenName::named("Now"),
            None,
            "names are written as the address writes them"
        );
    }

    #[test]
    fn every_statement_of_every_empty_screen_and_of_the_head_has_its_mark_and_reason() {
        let empty = ScreensInput::default();
        let mut wrong = Vec::new();
        let names = ScreenName::ALL
            .iter()
            .map(|s| s.name().to_owned())
            .chain((1..=14).map(|n| format!("{n:02}")));
        for name in names {
            match say(&name, &empty, &ScreenArgs::default()) {
                None => wrong.push(format!("{name}: no screen")),
                Some((_, all)) if all.is_empty() => wrong.push(format!("{name}: says nothing")),
                Some((_, all)) => wrong.extend(
                    all.iter()
                        .filter(|s| s.mark != Basis::NotKnown || !s.has_record())
                        .map(|s| format!("{name}: {:?} {:?}", s.text, s.mark)),
                ),
            }
        }
        let h = head(&empty);
        wrong.extend(
            h.statements()
                .into_iter()
                .filter(|s| s.mark != Basis::NotKnown || !s.has_record())
                .map(|s| format!("head: {:?}", s.text)),
        );
        assert!(wrong.is_empty(), "{wrong:?}");
        assert_eq!(say("history", &empty, &ScreenArgs::default()), None);
    }

    #[test]
    fn the_page_arguments_read_with_any_key_left_out() -> Result<(), String> {
        let a: ScreenArgs = serde_json::from_str(r#"{"now": 1765000000000, "tzMinutes": 300}"#)
            .map_err(|e| e.to_string())?;
        assert_eq!(a.now, Some(1_765_000_000_000.0));
        assert_eq!(a.tz_minutes, Some(300.0));
        assert_eq!((a.layer, a.session, a.query), (None, None, None));
        let b: ScreenArgs =
            serde_json::from_str(r#"{"session": "p1", "layer": 3, "query": "lost"}"#)
                .map_err(|e| e.to_string())?;
        assert_eq!(
            (b.session.as_deref(), b.layer, b.query.as_deref()),
            (Some("p1"), Some(3), Some("lost"))
        );
        Ok(())
    }

    #[test]
    fn a_quote_is_a_recorded_text_in_quotation_marks() {
        let line = truth::Place::SessionLine {
            file: "a.jsonl".to_owned(),
            line: 2,
        };
        let rec = |t: &str| Statement::new(t, vec![Known::recorded((), line.clone())]);
        assert!(is_quote(&rec("\u{201c}Done, tests pass\u{201d}")));
        assert!(is_quote(&rec("\"Done\"")));
        assert!(!is_quote(&rec("Done")));
        assert!(!is_quote(&rec("\"")));
        assert!(!is_quote(&not_sent("\u{201c}x\u{201d}")));
    }

    #[test]
    fn a_slot_not_sent_is_marked_not_known_and_has_its_reason_under_it() {
        let s = not_sent("Tokens of the tree");
        assert_eq!(s.mark, Basis::NotKnown);
        assert!(s.has_record());
        assert_eq!(s.text, "Tokens of the tree: not known");
    }
}
