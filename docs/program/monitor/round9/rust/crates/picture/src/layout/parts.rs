//! The three top-level helpers of draw.js besides the layout: `partIsFile`, `partHasFile`, `quietGaps`.

use super::input::{Day, Part};

/// `partIsFile(p)`: a document, script, store or test part that is not `(git)`.
#[must_use]
pub fn part_is_file(_p: Option<&Part>) -> bool {
    false
}

/// `partHasFile(p)`: a part with a real file (not a dummy), a file part or a hook.
#[must_use]
pub fn part_has_file(_p: Option<&Part>) -> bool {
    false
}

/// One folded stretch in which nothing ran.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gap {
    pub from: f64,
    pub to: f64,
}

/// `quietGaps(D, MIN)` and the `D._quietEnd` it leaves: stretches of `min` minutes or more in which no session was in a
/// turn and no helper ran, and the end of the last activity (`None` when there was none). Pure: the caller keeps it if
/// it wants a cache (draw.js caches it on `D`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuietGaps {
    pub gaps: Vec<Gap>,
    pub end: Option<f64>,
}

/// `quietGaps(D, MIN)`.
#[must_use]
pub fn quiet_gaps(_day: &Day, _min: f64) -> QuietGaps {
    QuietGaps::default()
}
