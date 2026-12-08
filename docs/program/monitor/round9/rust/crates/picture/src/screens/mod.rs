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
}

/// What a screen says: every statement it makes, in the order the page draws them.
pub trait Says {
    /// Every statement of the screen.
    fn statements(&self) -> Vec<&Statement>;
}

/// A layer of Now: 1 is his own top sessions and what needs him; the last holds every session under them (R-095).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Layer(pub u32);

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
    fn a_slot_not_sent_is_marked_not_known_and_has_its_reason_under_it() {
        let s = not_sent("Tokens of the tree");
        assert_eq!(s.mark, Basis::NotKnown);
        assert!(s.has_record());
        assert_eq!(s.text, "Tokens of the tree: not known");
    }
}
