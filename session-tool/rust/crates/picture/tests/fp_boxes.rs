//! Oracle test of unit fp-P1: `box_level` on the approved picture's facts gives the boxes of `first-page-poc/build.mjs`
//! section 5 (root, members, holder, hand-overs, helpers) with `draw.mjs`'s waits and work inside, at the top and one and
//! two levels down; the finished boxes fold as Impeccable I4 says; the waits inside are a path to every wait (I2); and
//! the planted cases of point 10 are never drawn as a line from him. The expected boxes were made by JavaScript on
//! `facts.json` (FM-01: expected values from JavaScript on real files, never from the new code) and pasted here.

use picture::layout::boxes::{
    BoxId, BoxLevel, LEVEL_LIMIT, TookOver, WorkBox, box_level, box_level_at, box_level_with,
};
use picture::layout::input::{Helper, Session, SessionState, Times};
use std::collections::BTreeSet;
use truth::{AppField, Known, Place, Rule, Starter, Status, Why};

type Row = (
    &'static str,
    f64,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    usize,
);

/// One expected box, by session ids.
struct Want {
    root: &'static str,
    members: &'static [&'static str],
    holder: &'static str,
    handed: u32,
    helpers: u32,
    waits_inside: &'static [&'static str],
    works_inside: bool,
}

/// The approved picture's facts (`first-page-poc/facts.json`, read 2026-12-01 20:02 local), one row a session:
/// id, start in minutes of 1 Dec local, starter ("you", a session id, or "" for not known), how the starter is known,
/// the session it took over from ("" for none), status word, how the status is known, helpers.
const FACTS: &[Row] = &[
    (
        "d8cadfaa", -294.0, "you", "recorded", "", "finished", "recorded", 5,
    ),
    (
        "75389c8e",
        -91.0,
        "you",
        "recorded",
        "",
        "waits for you",
        "worked out",
        8,
    ),
    (
        "dfb5b020",
        -89.0,
        "d6598278",
        "recorded",
        "d6598278",
        "finished",
        "worked out",
        1,
    ),
    (
        "948d4481", -53.0, "d8cadfaa", "recorded", "", "finished", "recorded", 9,
    ),
    (
        "12a7542f",
        -23.0,
        "dfb5b020",
        "recorded",
        "dfb5b020",
        "finished",
        "worked out",
        21,
    ),
    (
        "7ae00e7b",
        -10.0,
        "12a7542f",
        "recorded",
        "12a7542f",
        "finished",
        "worked out",
        6,
    ),
    (
        "b4e7d1cc",
        7.0,
        "7ae00e7b",
        "recorded",
        "7ae00e7b",
        "finished",
        "worked out",
        9,
    ),
    (
        "c78edf7a",
        -13.0,
        "you",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "7419dcf6",
        21.0,
        "b4e7d1cc",
        "recorded",
        "b4e7d1cc",
        "finished",
        "worked out",
        6,
    ),
    (
        "52497d79",
        23.0,
        "c78edf7a",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "c8f034ae",
        40.0,
        "52497d79",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "c067b694",
        64.0,
        "7419dcf6",
        "recorded",
        "7419dcf6",
        "finished",
        "worked out",
        7,
    ),
    (
        "2c8e90e4",
        72.0,
        "c8f034ae",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "e3513809",
        105.0,
        "c8f034ae",
        "recorded",
        "",
        "finished",
        "worked out",
        1,
    ),
    (
        "1b9ba975",
        125.0,
        "e3513809",
        "recorded",
        "e3513809",
        "finished",
        "worked out",
        0,
    ),
    (
        "ee9c7688",
        126.0,
        "c067b694",
        "recorded",
        "c067b694",
        "finished",
        "worked out",
        4,
    ),
    (
        "527a91ff",
        135.0,
        "e3513809",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "068d8da6",
        156.0,
        "ee9c7688",
        "recorded",
        "ee9c7688",
        "finished",
        "worked out",
        7,
    ),
    (
        "2f17c9e2",
        158.0,
        "e3513809",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "8bfe0c4d",
        169.0,
        "you",
        "recorded",
        "",
        "quiet",
        "worked out",
        0,
    ),
    (
        "29ad3aa8",
        223.0,
        "068d8da6",
        "recorded",
        "068d8da6",
        "finished",
        "worked out",
        8,
    ),
    (
        "8e44d724",
        225.0,
        "8bfe0c4d",
        "recorded",
        "",
        "finished",
        "worked out",
        8,
    ),
    (
        "026c0c8c",
        243.0,
        "29ad3aa8",
        "recorded",
        "29ad3aa8",
        "finished",
        "worked out",
        7,
    ),
    (
        "87b3053e",
        284.0,
        "026c0c8c",
        "recorded",
        "026c0c8c",
        "finished",
        "worked out",
        8,
    ),
    (
        "b3a9cfdd",
        271.0,
        "8bfe0c4d",
        "recorded",
        "8e44d724",
        "waits for you",
        "worked out",
        1,
    ),
    (
        "9f24adc9",
        350.0,
        "87b3053e",
        "recorded",
        "87b3053e",
        "finished",
        "worked out",
        10,
    ),
    (
        "470516f5",
        339.0,
        "b3a9cfdd",
        "recorded",
        "",
        "waits for you",
        "worked out",
        19,
    ),
    (
        "4630c627",
        375.0,
        "470516f5",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "89d4645c",
        793.0,
        "4630c627",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "adc047fe",
        792.0,
        "4630c627",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "fbc1b653",
        796.0,
        "4630c627",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "e3838c4f",
        380.0,
        "you",
        "recorded",
        "9f24adc9",
        "finished",
        "worked out",
        5,
    ),
    (
        "1e12e9ae",
        791.0,
        "e3838c4f",
        "recorded",
        "e3838c4f",
        "finished",
        "worked out",
        6,
    ),
    (
        "6e7ef9fd",
        792.0,
        "4630c627",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "386617a7",
        793.0,
        "4630c627",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "f49b8028",
        796.0,
        "4630c627",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "0d47fdb5",
        893.0,
        "1e12e9ae",
        "recorded",
        "1e12e9ae",
        "finished",
        "worked out",
        3,
    ),
    (
        "47fc0cb4",
        1085.0,
        "0d47fdb5",
        "recorded",
        "0d47fdb5",
        "quiet",
        "worked out",
        9,
    ),
    (
        "9f30feb8",
        1150.0,
        "470516f5",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "55c9453a",
        1150.0,
        "470516f5",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "d443f5ba",
        1150.0,
        "470516f5",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "9db13fb5",
        1167.0,
        "470516f5",
        "recorded",
        "9f30feb8",
        "quiet",
        "worked out",
        0,
    ),
    (
        "41e31c1b",
        1167.0,
        "470516f5",
        "recorded",
        "d443f5ba",
        "waits for you",
        "worked out",
        0,
    ),
    (
        "cc08e87a",
        1176.0,
        "470516f5",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
    (
        "b680340f",
        1177.0,
        "47fc0cb4",
        "recorded",
        "47fc0cb4",
        "quiet",
        "worked out",
        1,
    ),
    (
        "81fb06d2",
        1178.0,
        "47fc0cb4",
        "recorded",
        "",
        "working",
        "worked out",
        0,
    ),
    (
        "cccfb360",
        1189.0,
        "470516f5",
        "recorded",
        "cc08e87a",
        "working",
        "worked out",
        0,
    ),
    (
        "5715c00e",
        1176.0,
        "470516f5",
        "recorded",
        "",
        "working",
        "worked out",
        0,
    ),
    (
        "d71fc3ba",
        1200.0,
        "9db13fb5",
        "recorded",
        "",
        "working",
        "worked out",
        0,
    ),
    (
        "d6598278",
        -105.0,
        "you",
        "recorded",
        "",
        "finished",
        "worked out",
        0,
    ),
];

/// The boxes JavaScript gives on those facts (build.mjs section 5 and draw.mjs `boxOf` run by node on `facts.json`;
/// FM-01: expected values from JavaScript, never from the new code), at the top and one and two levels down.
const WANT: &[(&[&str], &[Want])] = &[
    (
        &[],
        &[
            Want {
                root: "d8cadfaa",
                members: &["d8cadfaa", "948d4481"],
                holder: "d8cadfaa",
                handed: 0,
                helpers: 14,
                waits_inside: &[],
                works_inside: false,
            },
            Want {
                root: "d6598278",
                members: &[
                    "d6598278", "dfb5b020", "12a7542f", "7ae00e7b", "b4e7d1cc", "7419dcf6",
                    "c067b694", "ee9c7688", "068d8da6", "29ad3aa8", "026c0c8c", "87b3053e",
                    "9f24adc9",
                ],
                holder: "9f24adc9",
                handed: 12,
                helpers: 94,
                waits_inside: &[],
                works_inside: false,
            },
            Want {
                root: "e3838c4f",
                members: &[
                    "e3838c4f", "1e12e9ae", "0d47fdb5", "47fc0cb4", "b680340f", "81fb06d2",
                ],
                holder: "b680340f",
                handed: 4,
                helpers: 24,
                waits_inside: &[],
                works_inside: true,
            },
            Want {
                root: "75389c8e",
                members: &["75389c8e"],
                holder: "75389c8e",
                handed: 0,
                helpers: 8,
                waits_inside: &[],
                works_inside: false,
            },
            Want {
                root: "c78edf7a",
                members: &[
                    "c78edf7a", "52497d79", "c8f034ae", "2c8e90e4", "e3513809", "1b9ba975",
                    "527a91ff", "2f17c9e2",
                ],
                holder: "c78edf7a",
                handed: 1,
                helpers: 1,
                waits_inside: &[],
                works_inside: false,
            },
            Want {
                root: "8bfe0c4d",
                members: &[
                    "8bfe0c4d", "8e44d724", "b3a9cfdd", "470516f5", "4630c627", "adc047fe",
                    "6e7ef9fd", "89d4645c", "386617a7", "fbc1b653", "f49b8028", "9f30feb8",
                    "55c9453a", "d443f5ba", "9db13fb5", "d71fc3ba", "41e31c1b", "cc08e87a",
                    "5715c00e", "cccfb360",
                ],
                holder: "8bfe0c4d",
                handed: 4,
                helpers: 28,
                waits_inside: &["b3a9cfdd", "470516f5", "41e31c1b"],
                works_inside: true,
            },
        ],
    ),
    (
        &["8bfe0c4d"],
        &[
            Want {
                root: "8e44d724",
                members: &["8e44d724"],
                holder: "8e44d724",
                handed: 0,
                helpers: 8,
                waits_inside: &[],
                works_inside: false,
            },
            Want {
                root: "b3a9cfdd",
                members: &[
                    "b3a9cfdd", "470516f5", "4630c627", "adc047fe", "6e7ef9fd", "89d4645c",
                    "386617a7", "fbc1b653", "f49b8028", "9f30feb8", "55c9453a", "d443f5ba",
                    "9db13fb5", "d71fc3ba", "41e31c1b", "cc08e87a", "5715c00e", "cccfb360",
                ],
                holder: "b3a9cfdd",
                handed: 3,
                helpers: 20,
                waits_inside: &["470516f5", "41e31c1b"],
                works_inside: true,
            },
        ],
    ),
    (
        &["e3838c4f"],
        &[Want {
            root: "1e12e9ae",
            members: &["1e12e9ae", "0d47fdb5", "47fc0cb4", "b680340f", "81fb06d2"],
            holder: "b680340f",
            handed: 3,
            helpers: 19,
            waits_inside: &[],
            works_inside: true,
        }],
    ),
    (
        &["d6598278"],
        &[Want {
            root: "dfb5b020",
            members: &[
                "dfb5b020", "12a7542f", "7ae00e7b", "b4e7d1cc", "7419dcf6", "c067b694", "ee9c7688",
                "068d8da6", "29ad3aa8", "026c0c8c", "87b3053e", "9f24adc9",
            ],
            holder: "9f24adc9",
            handed: 11,
            helpers: 94,
            waits_inside: &[],
            works_inside: false,
        }],
    ),
    (
        &["8bfe0c4d", "b3a9cfdd"],
        &[Want {
            root: "470516f5",
            members: &[
                "470516f5", "4630c627", "adc047fe", "6e7ef9fd", "89d4645c", "386617a7", "fbc1b653",
                "f49b8028", "9f30feb8", "55c9453a", "d443f5ba", "9db13fb5", "d71fc3ba", "41e31c1b",
                "cc08e87a", "5715c00e", "cccfb360",
            ],
            holder: "470516f5",
            handed: 3,
            helpers: 19,
            waits_inside: &["41e31c1b"],
            works_inside: true,
        }],
    ),
];

fn line(file: &str) -> Place {
    Place::SessionLine {
        file: format!("{file}.jsonl"),
        line: 1,
    }
}

fn word(w: &str) -> Result<Status, String> {
    match w {
        "working" => Ok(Status::Working),
        "waits for you" => Ok(Status::WaitsForYou),
        "quiet" => Ok(Status::Quiet),
        "finished" => Ok(Status::Finished),
        "abandoned" => Ok(Status::Abandoned),
        other => Err(format!("no status word {other:?}")),
    }
}

/// The rule each worked-out word rests on in these facts (the boxes read only the word and how it is known).
fn rule_of(s: Status) -> Rule {
    match s {
        Status::Working => Rule::InATurn,
        Status::WaitsForYou => Rule::AskedYou,
        Status::Quiet => Rule::WorkUnderIt,
        Status::Finished => Rule::SaidDone,
        Status::Abandoned => Rule::LeftUnfinished,
    }
}

fn session(id: &str, start: f64, helpers: usize) -> Session {
    Session {
        id: id.to_string(),
        times: Times::Dated { start, end: None },
        helpers: vec![Helper::default(); helpers],
        ..Session::default()
    }
}

fn state(id: &str, starter: Known<Starter>, status: Known<Status>) -> SessionState {
    SessionState {
        id: id.to_string(),
        starter,
        status,
        ..SessionState::default()
    }
}

type Day = (Vec<Session>, Vec<SessionState>, Vec<TookOver>);

/// The facts in the page's input shape: sessions, their state at 20:02, and the take-overs.
fn day() -> Result<Day, String> {
    let mut sessions = Vec::new();
    let mut states = Vec::new();
    let mut takes = Vec::new();
    for &(id, start, by, by_how, from, status, status_how, helpers) in FACTS {
        sessions.push(session(id, start, helpers));
        let starter = match (by, by_how) {
            ("you", "recorded") => Known::recorded(Starter::You, line(id)),
            ("", _) | (_, "not known") => Known::not_known(Why::NoStarterRecord),
            (by, "recorded") => Known::recorded(Starter::Session { id: by.to_string() }, line(id)),
            other => return Err(format!("starter {other:?} of {id}")),
        };
        let w = word(status)?;
        let status = match status_how {
            "recorded" => Known::recorded(
                w,
                Place::AppRecord {
                    file: format!("local_{id}.json"),
                    field: AppField::IsArchived,
                },
            ),
            "worked out" => Known::worked_out(w, rule_of(w)),
            _ => Known::not_known(Why::NoRecord),
        };
        states.push(state(id, starter, status));
        if !from.is_empty() {
            takes.push(TookOver {
                by: id.to_string(),
                from: from.to_string(),
                rule: Rule::NamesTheSessionItFollows,
            });
        }
    }
    Ok((sessions, states, takes))
}

fn ids(sessions: &[Session], at: &[usize]) -> Vec<String> {
    at.iter()
        .map(|&i| {
            sessions
                .get(i)
                .map_or_else(|| format!("#{i}"), |s| s.id.clone())
        })
        .collect()
}

fn id_of(sessions: &[Session], i: usize) -> String {
    ids(sessions, &[i]).concat()
}

fn path(steps: &[&str]) -> Vec<BoxId> {
    steps.iter().map(|s| BoxId((*s).to_string())).collect()
}

fn level(steps: &[&str]) -> Result<(Vec<Session>, BoxLevel), String> {
    let (sessions, states, takes) = day()?;
    let got = box_level_with(&sessions, &states, &takes, &path(steps));
    Ok((sessions, got))
}

/// A box as the oracle writes it, so a difference prints whole.
fn shown(sessions: &[Session], b: &WorkBox) -> String {
    format!(
        "root {} members {:?} holder {} handed {} helpers {} waits_inside {:?} works_inside {}",
        id_of(sessions, b.root),
        ids(sessions, &b.members),
        id_of(sessions, b.holder),
        b.handed,
        b.helpers,
        ids(sessions, &b.waits_inside),
        b.works_inside
    )
}

fn wanted(w: &Want) -> String {
    format!(
        "root {} members {:?} holder {} handed {} helpers {} waits_inside {:?} works_inside {}",
        w.root, w.members, w.holder, w.handed, w.helpers, w.waits_inside, w.works_inside
    )
}

mod box_level_on_the_approved_facts {
    use super::*;

    #[test]
    fn gives_the_boxes_javascript_gives_at_the_top_and_two_levels_down() -> Result<(), String> {
        for &(steps, want) in WANT {
            let (sessions, got) = level(steps)?;
            assert_eq!(got.path, path(steps), "path {steps:?}");
            let got: Vec<String> = got.boxes.iter().map(|b| shown(&sessions, b)).collect();
            let want: Vec<String> = want.iter().map(wanted).collect();
            assert_eq!(got, want, "boxes at {steps:?}");
        }
        Ok(())
    }

    #[test]
    fn folds_the_three_finished_boxes_of_the_first_page() -> Result<(), String> {
        // Impeccable I4: "Fold the three finished boxes into one "3 finished" at the end of the row".
        let (sessions, got) = level(&[])?;
        let folded: BTreeSet<String> = got
            .folded
            .iter()
            .filter_map(|&i| got.boxes.get(i))
            .map(|b| id_of(&sessions, b.root))
            .collect();
        let want: BTreeSet<String> = ["c78edf7a", "d6598278", "d8cadfaa"]
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        assert_eq!(folded, want);
        Ok(())
    }

    #[test]
    fn leaves_no_more_than_the_limit_once_folded() -> Result<(), String> {
        let (_, got) = level(&[])?;
        let on_show = got
            .boxes
            .len()
            .saturating_sub(got.folded.len())
            .saturating_add(1);
        assert!(on_show <= LEVEL_LIMIT, "{on_show} boxes on show");
        Ok(())
    }

    #[test]
    fn makes_the_first_page_a_path_to_every_wait() -> Result<(), String> {
        // Impeccable I2: the four sessions that wait are each named on the first page, by a box's own word or its
        // waits inside, so the count can be followed.
        let (sessions, got) = level(&[])?;
        let mut named: BTreeSet<String> = BTreeSet::new();
        for b in &got.boxes {
            if matches!(
                b.status,
                Known::WorkedOut {
                    value: Status::WaitsForYou,
                    ..
                }
            ) {
                named.insert(id_of(&sessions, b.holder));
            }
            named.extend(ids(&sessions, &b.waits_inside));
        }
        let waits: BTreeSet<String> = FACTS
            .iter()
            .filter(|r| r.5 == "waits for you")
            .map(|r| r.0.to_string())
            .collect();
        assert_eq!((named.len(), named), (4, waits));
        Ok(())
    }

    #[test]
    fn puts_every_session_in_exactly_one_box_of_the_first_page() -> Result<(), String> {
        let (sessions, got) = level(&[])?;
        let mut all: Vec<String> = got
            .boxes
            .iter()
            .flat_map(|b| ids(&sessions, &b.members))
            .collect();
        all.sort();
        let mut want: Vec<String> = FACTS.iter().map(|r| r.0.to_string()).collect();
        want.sort();
        assert_eq!(all, want);
        Ok(())
    }

    #[test]
    fn shows_every_session_as_a_box_one_opening_at_a_time() -> Result<(), String> {
        // R-008 as approved: the union of what is drawn over every box opened one level at a time is every session.
        let (sessions, states, takes) = day()?;
        let mut seen = BTreeSet::new();
        let mut open = vec![Vec::new()];
        while let Some(at) = open.pop() {
            let got = box_level_with(&sessions, &states, &takes, &at);
            for b in &got.boxes {
                seen.insert(id_of(&sessions, b.root));
                if b.members.len() > 1 {
                    let mut deeper = at.clone();
                    deeper.push(b.id.clone());
                    open.push(deeper);
                }
            }
        }
        assert_eq!(seen.len(), FACTS.len());
        Ok(())
    }

    #[test]
    fn without_take_overs_holds_each_job_at_its_root() -> Result<(), String> {
        let (sessions, states, _) = day()?;
        let got = box_level(&sessions, &states, &[]);
        assert!(
            got.boxes
                .iter()
                .all(|b| b.holder == b.root && b.handed == 0)
        );
        Ok(())
    }
}

/// The planted cases of point 10: what is not known is never drawn as a line from him or as a word.
mod planted {
    use super::*;

    fn you(id: &str) -> Known<Starter> {
        Known::recorded(Starter::You, line(id))
    }

    fn by(id: &str, starter: &str) -> Known<Starter> {
        Known::recorded(
            Starter::Session {
                id: starter.to_string(),
            },
            line(id),
        )
    }

    fn finished() -> Known<Status> {
        Known::worked_out(Status::Finished, Rule::SaidDone)
    }

    fn roots(sessions: &[Session], level: &BoxLevel) -> Vec<String> {
        level
            .boxes
            .iter()
            .map(|b| id_of(sessions, b.root))
            .collect()
    }

    fn timed(names: &[&str]) -> Vec<Session> {
        names
            .iter()
            .zip(1_u8..)
            .map(|(n, t)| session(n, f64::from(t), 0))
            .collect()
    }

    #[test]
    fn a_root_whose_starter_is_not_known_is_its_own_box_with_no_line_from_him() {
        let sessions = timed(&["a", "b"]);
        let states = vec![
            state("a", you("a"), finished()),
            state("b", Known::not_known(Why::NoStarterRecord), finished()),
        ];
        let got = box_level(&sessions, &states, &[]);
        let starters: Vec<Known<Starter>> = got.boxes.iter().map(|b| b.starter.clone()).collect();
        assert_eq!(
            starters,
            vec![you("a"), Known::not_known(Why::NoStarterRecord)]
        );
    }

    #[test]
    fn a_starter_not_on_show_stays_recorded_and_its_session_is_a_root() {
        let sessions = timed(&["a"]);
        let states = vec![state("a", by("a", "gone"), finished())];
        let got = box_level(&sessions, &states, &[]);
        let starters: Vec<Known<Starter>> = got.boxes.iter().map(|b| b.starter.clone()).collect();
        assert_eq!(starters, vec![by("a", "gone")]);
    }

    #[test]
    fn a_worked_out_starter_joins_no_box() {
        let sessions = timed(&["a", "b"]);
        let guess = Known::worked_out(
            Starter::Session {
                id: "a".to_string(),
            },
            Rule::CountedFromFacts,
        );
        let states = vec![
            state("a", you("a"), finished()),
            state("b", guess, finished()),
        ];
        let got = box_level(&sessions, &states, &[]);
        assert_eq!(roots(&sessions, &got), vec!["a", "b"]);
    }

    #[test]
    fn a_session_with_no_state_has_no_starter_and_no_word() {
        let sessions = timed(&["a"]);
        let got = box_level(&sessions, &[], &[]);
        let facts: Vec<(Known<Starter>, Known<Status>)> = got
            .boxes
            .iter()
            .map(|b| (b.starter.clone(), b.status.clone()))
            .collect();
        assert_eq!(facts, vec![(truth::not_sent(), truth::not_sent())]);
    }

    #[test]
    fn a_loop_of_starters_loses_no_session() {
        let sessions = timed(&["a", "b", "c"]);
        let states = vec![
            state("a", by("a", "c"), finished()),
            state("b", by("b", "a"), finished()),
            state("c", by("c", "b"), finished()),
        ];
        let got = box_level(&sessions, &states, &[]);
        let members: Vec<Vec<String>> = got
            .boxes
            .iter()
            .map(|b| ids(&sessions, &b.members))
            .collect();
        assert_eq!(members, vec![vec!["a", "b", "c"]]);
    }

    #[test]
    fn a_box_whose_status_is_not_known_never_folds() {
        let names = ["a", "b", "c", "d", "e", "f"];
        let sessions = timed(&names);
        let mut states: Vec<SessionState> =
            names.iter().map(|n| state(n, you(n), finished())).collect();
        if let Some(s) = states.get_mut(0) {
            s.status = Known::not_known(Why::NoRecord);
        }
        let folded = box_level(&sessions, &states, &[]).folded;
        assert_eq!(folded, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn a_finished_box_with_a_wait_inside_never_folds() {
        let names = ["a", "b", "c", "d", "e"];
        let mut sessions = timed(&names);
        sessions.push(session("w", 9.0, 0));
        let mut states: Vec<SessionState> =
            names.iter().map(|n| state(n, you(n), finished())).collect();
        states.push(state(
            "w",
            by("w", "a"),
            Known::worked_out(Status::WaitsForYou, Rule::AskedYou),
        ));
        let folded = box_level(&sessions, &states, &[]).folded;
        assert_eq!(folded, vec![1, 2, 3, 4]);
    }

    #[test]
    fn a_path_step_that_names_no_box_ends_the_path() {
        let sessions = timed(&["a", "b"]);
        let states = vec![
            state("a", you("a"), finished()),
            state("b", by("b", "a"), finished()),
        ];
        let got = box_level(&sessions, &states, &path(&["a", "nowhere", "b"]));
        assert_eq!(
            (got.path.clone(), roots(&sessions, &got)),
            (path(&["a"]), vec!["b".to_string()])
        );
    }

    #[test]
    fn at_a_minute_a_session_is_under_its_starter_that_ended_long_before_and_one_not_started_is_in_no_box()
     {
        // "y" ended the day before; "a" started today, recorded as started by "y"; "b" starts after the minute.
        // "y" is on the page because "a" is (the owner, 2026-12-03): "a" is in his box, not a top box of its own.
        let mut sessions = vec![
            session("y", -600.0, 0),
            session("a", 10.0, 0),
            session("b", 50.0, 0),
        ];
        if let Some(y) = sessions.first_mut() {
            y.times = Times::Dated {
                start: -600.0,
                end: Some(-500.0),
            };
        }
        let states = vec![
            state("y", you("y"), finished()),
            state("a", by("a", "y"), finished()),
            state("b", by("b", "a"), finished()),
        ];
        let got = box_level_at(&sessions, &states, &[], &[], 30.0);
        let shown: Vec<(String, Vec<String>, Known<Starter>)> = got
            .boxes
            .iter()
            .map(|b| {
                (
                    id_of(&sessions, b.root),
                    ids(&sessions, &b.members),
                    b.starter.clone(),
                )
            })
            .collect();
        assert_eq!(
            shown,
            vec![(
                "y".to_string(),
                vec!["y".to_string(), "a".to_string()],
                you("y")
            )]
        );
    }
}
