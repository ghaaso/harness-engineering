//! The first page's boxes (R-001 and R-008 as approved; his point 4, layers). One box per session he started, or whose
//! starter is not known, holding everything that came of it; opening a box shows what that session started itself,
//! each again as one box, one level at a time, with a path back (N11). Rules from `first-page-poc/build.mjs` section
//! 5: a box's members are its root and every session started under it (recorded starters only); its holder is the last
//! session its job was handed to inside the box; finished boxes beyond the first level's limit fold into one "n
//! finished" box (Impeccable I4).
//!
//! The truth rule lives here: a box is under him with a line only where its root's starter is
//! `Known::Recorded { value: Starter::You, .. }`; a box whose starter is not known is drawn as not known, never as a
//! line from him (R-090).

use super::input::{Session, SessionState};
use truth::{Known, Starter, Status};

/// A box's id: its root session's id. Kept across a refresh, a view change and a restart (R-013, R-041 as approved).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BoxId(pub String);

/// One box: a line of work.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkBox {
    pub id: BoxId,
    /// Its root session (index into the day's sessions).
    pub root: usize,
    /// Every session inside it, the root first, then in order of start (indices into the day's sessions).
    pub members: Vec<usize>,
    /// The session holding its job now: the root, or the last one the job was handed to inside the box (N18: the box
    /// carries the root's name and the holder's word).
    pub holder: usize,
    /// How many hand-overs inside the box.
    pub handed: u32,
    /// How many helpers its sessions started.
    pub helpers: u32,
    /// The root's starter: `Starter::You` recorded, or not known.
    pub starter: Known<Starter>,
    /// The holder's status.
    pub status: Known<Status>,
    /// Sessions inside it that wait for him (each worked out), so the count is a path to them (Impeccable I2).
    pub waits_inside: Vec<usize>,
    /// Whether work still runs inside it.
    pub works_inside: bool,
}

/// One level of the first page: the boxes on show and the path back to the top.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BoxLevel {
    /// The opened boxes, from the top: empty on the first page.
    pub path: Vec<BoxId>,
    pub boxes: Vec<WorkBox>,
    /// Finished boxes folded into one "n finished" box (indices into `boxes`).
    pub folded: Vec<usize>,
}

/// The boxes of the level reached by opening `path` from the top, from the day's sessions and their state at the
/// minute on show.
pub fn box_level(_sessions: &[Session], _states: &[SessionState], _path: &[BoxId]) -> BoxLevel {
    BoxLevel::default()
}
