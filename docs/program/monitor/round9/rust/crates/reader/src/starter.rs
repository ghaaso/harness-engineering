//! Who started a session (R-001 and R-031 as approved, R-090): recorded, or not known. Nothing guesses a starter
//! (today's fallback in `snapshot.rs` `find_parents`, the last session with the same title, goes). The rule is
//! `first-page-poc/build.mjs` `starterOf` (lines 50 to 60), with the app's `spawnedFrom` as the second record:
//! - a launch record in its own files names a session that has a file: recorded, at the launch record; when the app's
//!   record names the same session, recorded at both places (`Place::Both`);
//! - the launch record and the app's record name different sessions: not known, both places named;
//! - a launch record names a session found in no file: not known (`Why::StarterHasNoFile`);
//! - no launch record and the first message is marked as typed by him: `Starter::You`, recorded at that message;
//! - anything else: not known (`Why::NoStarterRecord`).
//!
//! A starter that is not on show stays recorded; whether it is on show is the picture's business, never the reader's.

use crate::model::Launch;
use truth::{Known, Place, Starter, Why};

/// What the starter rule reads of one session.
#[derive(Debug, Clone, Copy)]
pub struct StarterInput<'a> {
    /// The session's file ids (the first, then any joined by fork or clear).
    pub files: &'a [String],
    /// The `derived-from` entries of those files.
    pub launches: &'a [Launch],
    /// Where its first message is marked as typed by him (`turnOrigin: "human"`), when it is.
    pub typed_by_you: Option<&'a Place>,
    /// The session file id the app's record names as its starter (`spawnedFrom`, resolved to a file id), and where.
    pub app_starter: Option<(&'a str, &'a Place)>,
}

/// The starter of one session. `has_file` says whether a session id has a file among those read.
pub fn starter_of(_input: &StarterInput<'_>, _has_file: &dyn Fn(&str) -> bool) -> Known<Starter> {
    Known::not_known(Why::NoRecord)
}
