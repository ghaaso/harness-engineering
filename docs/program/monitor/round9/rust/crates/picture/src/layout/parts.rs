//! The three top-level helpers of draw.js besides the layout: `partIsFile`, `partHasFile`, `quietGaps`.

use super::input::{Day, Part};
use super::js;

/// `partIsFile(p)`: a document, script, store or test part that is not `(git)`.
#[must_use]
pub fn part_is_file(p: Option<&Part>) -> bool {
    p.is_some_and(|p| {
        matches!(
            p.group.as_str(),
            "Documents" | "Scripts" | "Stores and settings" | "Tests and git"
        ) && p.file.as_deref() != Some("(git)")
    })
}

/// `partHasFile(p)`: a part with a real file (not a dummy), a file part or a hook.
#[must_use]
pub fn part_has_file(p: Option<&Part>) -> bool {
    p.is_some_and(|q| {
        q.file
            .as_deref()
            .is_some_and(|f| !f.is_empty() && f != "(git)")
            && !q.dummy
            && (part_is_file(p) || q.group == "Hooks")
    })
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
pub fn quiet_gaps(day: &Day, min: f64) -> QuietGaps {
    let mut iv: Vec<[f64; 2]> = Vec::new();
    for s in &day.sessions {
        iv.extend(s.segs.iter().copied());
        iv.extend(s.helpers.iter().map(|h| [h.start, h.end]));
    }
    iv.sort_by(|[a, _], [b, _]| js::cmp_num(*a, *b));
    let mut out = QuietGaps::default();
    for [from, to] in iv {
        if let Some(end) = out.end {
            if from - end >= min {
                out.gaps.push(Gap {
                    from: end,
                    to: from,
                });
            }
            out.end = Some(js::max(end, to));
        } else {
            out.end = Some(to);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::input::{Helper, Session};

    fn part(group: &str, file: Option<&str>, dummy: bool) -> Part {
        Part {
            name: "p".into(),
            group: group.into(),
            file: file.map(str::to_string),
            dummy,
        }
    }

    #[test]
    fn a_document_is_a_file_unless_it_is_git() {
        assert!(part_is_file(Some(&part("Documents", Some("a.md"), false))));
        assert!(part_is_file(Some(&part("Tests and git", None, false))));
        assert!(!part_is_file(Some(&part(
            "Tests and git",
            Some("(git)"),
            false
        ))));
        assert!(!part_is_file(Some(&part("Hooks", Some("h.mjs"), false))));
        assert!(!part_is_file(None));
    }

    #[test]
    fn a_hook_has_a_file_unless_dummy() {
        assert!(part_has_file(Some(&part("Hooks", Some("h.mjs"), false))));
        assert!(!part_has_file(Some(&part("Hooks", Some("h.mjs"), true))));
        assert!(!part_has_file(Some(&part("Hooks", Some(""), false))));
        assert!(!part_has_file(Some(&part("Documents", None, false))));
        assert!(!part_has_file(None));
    }

    #[test]
    fn quiet_gaps_find_the_stretches_and_the_end() {
        let session = Session {
            segs: vec![[10.0, 20.0], [100.0, 110.0]],
            helpers: vec![Helper {
                start: 15.0,
                end: 50.0,
                ..Helper::default()
            }],
            ..Session::default()
        };
        let day = Day {
            sessions: vec![session],
            ..Day::default()
        };
        let q = quiet_gaps(&day, 30.0);
        assert_eq!(
            q.gaps,
            vec![Gap {
                from: 50.0,
                to: 100.0
            }]
        );
        assert_eq!(q.end, Some(110.0));
        assert_eq!(quiet_gaps(&Day::default(), 30.0), QuietGaps::default());
    }
}
