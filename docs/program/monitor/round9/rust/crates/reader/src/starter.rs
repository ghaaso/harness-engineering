//! Who started a session (R-001 and R-031 as approved, R-090): recorded, or not known. Nothing guesses a starter
//! (today's fallback in `snapshot.rs` `find_parents`, the last session with the same title, goes). The rule is
//! `first-page-poc/build.mjs` `starterOf` (lines 50 to 60), with the app's `spawnedFrom` as the second record
//! (FIRST-PAGE-ORCH.md (a) point 2: "recorded from the launch record in the session's own file, or from the app's
//! record"):
//! - a launch record in its own files names a session that has a file: recorded, at the launch record; when the app's
//!   record names the same session, recorded at both places (`Place::Both`);
//! - the launch record and the app's record name different sessions, or two launch records of its files name
//!   different sessions: not known, both places named (`Why::RecordsDisagree`); an app record that names a file no
//!   read found (its session not known) cannot be compared, and the launch record stands alone, as `starterOf` keeps it;
//! - a launch record names a session found in no file: not known (`Why::StarterHasNoFile`), even when its first
//!   message is marked as typed by him (a launch record says another session started it);
//! - no launch record, and the app's record names a session that has a file: recorded, at the app's record; when its
//!   first message is also marked as typed by him, the two records disagree: not known;
//! - no launch record, no app record of a starter, and the first message is marked as typed by him: `Starter::You`,
//!   recorded at that message;
//! - anything else: not known (`Why::NoStarterRecord`).
//!
//! Records are compared by the session they name ([`starter_of_sessions`]): two files of one session are one starter.
//! The entries of one launch line are one record: a line that lists several files of its starter (the current file
//! first, as the app writes it when the starter moved onto a new file) names one starter, never two that disagree. A
//! later launch line that names a file or session of the starter the first line names is a record of that starter,
//! its other entries more files of it (on 8 Dec a session's line 1 named its starter's first file, and a line written
//! after the starter moved onto a second file named both); only a line that shares nothing with them disagrees.
//!
//! A launch record that names the session itself (one of its own files) names no starter and is passed over, as
//! `starterOf` passes it over (`x !== s`).
//!
//! A starter that is not on show stays recorded; whether it is on show is the picture's business, never the reader's.

use crate::model::{Launch, LaunchVia};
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
    /// A `spawnedFrom` whose app record is not found cannot be compared and is given as `None`, as `starterOf` gives it.
    pub app_starter: Option<(&'a str, &'a Place)>,
}

impl StarterInput<'_> {
    /// Whether `id` is one of the session's own files.
    fn owns(&self, id: &str) -> bool {
        self.files.iter().any(|f| f == id)
    }

    /// The launch records of its own files that name another session, in the order read.
    fn launch_records(&self) -> impl Iterator<Item = &Launch> {
        self.launches
            .iter()
            .filter(|l| l.via == LaunchVia::Launch && self.owns(&l.started) && !self.owns(&l.id))
    }
}

/// The file of its starter that a session's app record names, as [`StarterInput::app_starter`] takes it: of the
/// starter's record, its current file (`cliSessionId`) and its earlier files (`priorCliSessionIds`, newest first), the
/// first that `read` says was read; where none was, the current file, else the last earlier file it lists. A starter the
/// app moved onto a file that was not read (written later, or in a folder not read) is still the session of its earlier
/// file, and the app's record of it still names that session (on 7 Dec the app moved `efa8f11d` from e3838c4f onto a
/// new file; a reading of 1 Dec holds only e3838c4f).
#[must_use]
pub fn app_starter_file<'a>(
    current: &'a str,
    earlier: &'a [String],
    read: &dyn Fn(&str) -> bool,
) -> Option<&'a str> {
    let files = || {
        std::iter::once(current)
            .chain(earlier.iter().rev().map(String::as_str))
            .filter(|f| !f.is_empty())
    };
    files().find(|f| read(f)).or_else(|| files().next())
}

/// Both places, when two records agree.
fn both(first: &Place, second: &Place) -> Place {
    Place::Both {
        first: Box::new(first.clone()),
        second: Box::new(second.clone()),
    }
}

/// Two records that name different starters: not known, both places named.
fn disagree<T>(first: &Place, second: &Place) -> Known<T> {
    Known::not_known(Why::RecordsDisagree {
        first: first.clone(),
        second: second.clone(),
    })
}

/// A session named by a record, as the session its file belongs to; not known when no file has that id.
fn named(id: &str, session: Option<String>, place: Place) -> Known<Starter> {
    match session {
        Some(id) => Known::recorded(Starter::Session { id }, place),
        None => Known::not_known(Why::StarterHasNoFile { id: id.to_string() }),
    }
}

/// The starter of one session, each file id its own session. `has_file` says whether a session id has a file among
/// those read. Where a session has several files, use [`starter_of_sessions`].
pub fn starter_of(input: &StarterInput<'_>, has_file: &dyn Fn(&str) -> bool) -> Known<Starter> {
    starter_of_sessions(input, &|id| {
        (!id.is_empty() && has_file(id)).then(|| id.to_string())
    })
}

/// The starter of one session. `session_of` gives the id of the session a file id belongs to (one session per app
/// record, its files joined: R-091), or `None` when no file read has that id. Records are compared by the session
/// they name, not by file id: on 1 Dec the launch records of one session named both files of its starter (`b9f8b72e`
/// and `c78edf7a`, one session), which is one starter, not two that disagree.
pub fn starter_of_sessions(
    input: &StarterInput<'_>,
    session_of: &dyn Fn(&str) -> Option<String>,
) -> Known<Starter> {
    let launches: Vec<(&Launch, Option<String>)> = input
        .launch_records()
        .map(|l| (l, session_of(&l.id)))
        .collect();
    if let Some((first, _)) = launches.first() {
        // the first launch line: its entries are one record of one starter; a later line that names a file or session
        // of that starter names the starter too, and its other entries are more files of it (the app writes a second
        // launch line listing both files of a starter it moved onto a new file)
        let (mut line, mut rest): (Vec<_>, Vec<_>) =
            launches.iter().partition(|(l, _)| l.place == first.place);
        let shared = |line: &[&(&Launch, Option<String>)], id: &str, s: Option<&String>| {
            line.iter()
                .any(|(l, ls)| l.id == id || (s.is_some() && ls.as_ref() == s))
        };
        while let Some(place) = rest
            .iter()
            .find(|(l, s)| shared(&line, &l.id, s.as_ref()))
            .map(|(l, _)| l.place.clone())
        {
            let (same, other): (Vec<_>, Vec<_>) =
                rest.into_iter().partition(|(l, _)| l.place == place);
            line.extend(same);
            rest = other;
        }
        if let Some((other, _)) = rest.first() {
            return disagree(&first.place, &other.place);
        }
        let names = |id: &str, s: Option<&String>| shared(&line, id, s);
        let (id, session) = line
            .iter()
            .find(|(_, s)| s.is_some())
            .map_or((first.id.as_str(), None), |(l, s)| {
                (l.id.as_str(), s.clone())
            });
        return match input.app_starter {
            Some((app_id, app_place)) => {
                let app_session = session_of(app_id);
                if names(app_id, app_session.as_ref()) {
                    match app_session {
                        Some(s) => named(app_id, Some(s), both(&first.place, app_place)),
                        None => named(id, session, both(&first.place, app_place)),
                    }
                } else if app_session.is_none() {
                    // the app's record names a file that was not read: whose file it is is not known, so it cannot be
                    // compared, and the launch record stands alone, as `starterOf` keeps it
                    named(id, session, first.place.clone())
                } else {
                    disagree(&first.place, app_place)
                }
            }
            None => named(id, session, first.place.clone()),
        };
    }
    match (
        input.app_starter.filter(|(id, _)| !input.owns(id)),
        input.typed_by_you,
    ) {
        (Some((_, app_place)), Some(typed)) => disagree(app_place, typed),
        (Some((app_id, app_place)), None) => named(app_id, session_of(app_id), app_place.clone()),
        (None, Some(typed)) => Known::recorded(Starter::You, typed.clone()),
        (None, None) => Known::not_known(Why::NoStarterRecord),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(file: &str, line: u64) -> Place {
        Place::SessionLine {
            file: file.to_string(),
            line,
        }
    }

    fn launch(id: &str, started: &str, line: u64) -> Launch {
        Launch {
            via: LaunchVia::Launch,
            id: id.to_string(),
            started: started.to_string(),
            place: at("b.jsonl", line),
        }
    }

    fn app_place() -> Place {
        Place::AppRecord {
            file: "local_b.json".to_string(),
            field: truth::AppField::SpawnedFrom,
        }
    }

    fn files() -> Vec<String> {
        vec!["B".to_string()]
    }

    fn has(id: &str) -> bool {
        matches!(id, "A" | "B" | "C")
    }

    fn of(
        launches: &[Launch],
        typed: Option<&Place>,
        app: Option<(&str, &Place)>,
    ) -> Known<Starter> {
        let f = files();
        starter_of(
            &StarterInput {
                files: &f,
                launches,
                typed_by_you: typed,
                app_starter: app,
            },
            &has,
        )
    }

    fn session(id: &str) -> Starter {
        Starter::Session { id: id.to_string() }
    }

    #[test]
    fn a_launch_record_is_recorded_where_it_was_read() {
        assert_eq!(
            of(&[launch("A", "B", 2)], None, None),
            Known::recorded(session("A"), at("b.jsonl", 2))
        );
    }

    #[test]
    fn the_app_record_agreeing_names_both_places() {
        let ap = app_place();
        assert_eq!(
            of(&[launch("A", "B", 2)], None, Some(("A", &ap))),
            Known::recorded(session("A"), both(&at("b.jsonl", 2), &ap))
        );
    }

    #[test]
    fn records_that_disagree_give_not_known_with_both_places() {
        let ap = app_place();
        assert_eq!(
            of(&[launch("A", "B", 2)], None, Some(("C", &ap))),
            disagree(&at("b.jsonl", 2), &ap)
        );
        assert_eq!(
            of(&[launch("A", "B", 2), launch("C", "B", 4)], None, None),
            disagree(&at("b.jsonl", 2), &at("b.jsonl", 4))
        );
        let typed = at("b.jsonl", 1);
        assert_eq!(
            of(&[], Some(&typed), Some(("A", &ap))),
            disagree(&ap, &typed)
        );
    }

    #[test]
    fn the_app_starters_file_is_one_that_was_read() {
        let earlier = vec!["E1".to_string(), "E2".to_string()];
        let read = |ids: &'static [&'static str]| move |id: &str| ids.contains(&id);
        assert_eq!(
            app_starter_file("N", &earlier, &read(&["N", "E1"])),
            Some("N")
        );
        assert_eq!(app_starter_file("N", &earlier, &read(&["E1"])), Some("E1"));
        assert_eq!(
            app_starter_file("N", &earlier, &read(&["E1", "E2"])),
            Some("E2")
        );
        assert_eq!(app_starter_file("N", &earlier, &read(&[])), Some("N"));
        assert_eq!(app_starter_file("", &earlier, &read(&[])), Some("E2"));
        assert_eq!(app_starter_file("", &[], &read(&[])), None);
    }

    #[test]
    fn an_app_record_naming_a_file_not_read_leaves_the_launch_record_alone() {
        // the app's record names the starter's newer file Z, which no read found: it cannot be compared
        let ap = app_place();
        assert_eq!(
            of(&[launch("A", "B", 2)], None, Some(("Z", &ap))),
            Known::recorded(session("A"), at("b.jsonl", 2))
        );
        // one that names a file read and another session still disagrees
        assert_eq!(
            of(&[launch("A", "B", 2)], None, Some(("C", &ap))),
            disagree(&at("b.jsonl", 2), &ap)
        );
    }

    #[test]
    fn a_starter_with_no_file_is_not_known_even_when_typed_by_him() {
        let typed = at("b.jsonl", 1);
        let want = Known::not_known(Why::StarterHasNoFile {
            id: "X".to_string(),
        });
        assert_eq!(of(&[launch("X", "B", 2)], None, None), want);
        assert_eq!(of(&[launch("X", "B", 2)], Some(&typed), None), want);
    }

    #[test]
    fn typed_by_him_with_no_launch_record_is_you() {
        let typed = at("b.jsonl", 1);
        assert_eq!(
            of(&[], Some(&typed), None),
            Known::recorded(Starter::You, typed.clone())
        );
        // a launch record of another file, or naming the session itself, is no launch record of this one
        assert_eq!(
            of(
                &[launch("A", "Z", 2), launch("B", "B", 3)],
                Some(&typed),
                None
            ),
            Known::recorded(Starter::You, typed)
        );
    }

    #[test]
    fn the_app_record_alone_is_recorded_there() {
        let ap = app_place();
        assert_eq!(
            of(&[], None, Some(("A", &ap))),
            Known::recorded(session("A"), ap.clone())
        );
        assert_eq!(
            of(&[], None, Some(("X", &ap))),
            Known::not_known(Why::StarterHasNoFile {
                id: "X".to_string()
            })
        );
    }

    #[test]
    fn records_naming_two_files_of_one_session_name_one_starter() {
        let f = files();
        let launches = [launch("A1", "B", 2), launch("A2", "B", 3)];
        let ap = app_place();
        let session_of = |id: &str| matches!(id, "A1" | "A2").then(|| "A2".to_string());
        let input = StarterInput {
            files: &f,
            launches: &launches,
            typed_by_you: None,
            app_starter: Some(("A2", &ap)),
        };
        assert_eq!(
            starter_of_sessions(&input, &session_of),
            Known::recorded(session("A2"), both(&at("b.jsonl", 2), &ap))
        );
        // each file its own session: the same records disagree
        assert_eq!(
            starter_of(&input, &|id| id.starts_with('A')),
            disagree(&at("b.jsonl", 2), &at("b.jsonl", 3))
        );
    }

    #[test]
    fn a_later_launch_line_listing_the_starters_two_files_agrees_with_the_first() {
        // line 1 names the starter's first file A1; line 9, written after the app moved the starter onto A2, names
        // A1 and A2; the app's record names A2; each file its own session (no app record joins them)
        let f = files();
        let launches = [
            launch("A1", "B", 1),
            launch("A1", "B", 9),
            launch("A2", "B", 9),
        ];
        let ap = app_place();
        let input = StarterInput {
            files: &f,
            launches: &launches,
            typed_by_you: None,
            app_starter: Some(("A2", &ap)),
        };
        let own = |id: &str| matches!(id, "A1" | "A2").then(|| id.to_string());
        assert_eq!(
            starter_of_sessions(&input, &own),
            Known::recorded(session("A2"), both(&at("b.jsonl", 1), &ap))
        );
        // no app record: the first line's starter
        let alone = StarterInput {
            app_starter: None,
            ..input
        };
        assert_eq!(
            starter_of_sessions(&alone, &own),
            Known::recorded(session("A1"), at("b.jsonl", 1))
        );
        // a later line that shares nothing with the first still disagrees
        let apart = [
            launch("A1", "B", 1),
            launch("C", "B", 9),
            launch("A2", "B", 9),
        ];
        assert_eq!(
            starter_of_sessions(
                &StarterInput {
                    launches: &apart,
                    ..alone
                },
                &|id: &str| matches!(id, "A1" | "A2" | "C").then(|| id.to_string())
            ),
            disagree(&at("b.jsonl", 1), &at("b.jsonl", 9))
        );
    }

    #[test]
    fn no_record_is_not_known_and_nothing_is_guessed() {
        let fork = Launch {
            via: LaunchVia::Fork,
            ..launch("A", "B", 2)
        };
        assert_eq!(
            of(&[fork], None, None),
            Known::not_known(Why::NoStarterRecord)
        );
        assert_eq!(of(&[], None, None), Known::not_known(Why::NoStarterRecord));
    }
}
