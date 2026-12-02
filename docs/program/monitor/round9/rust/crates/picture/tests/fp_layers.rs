//! fp-K1's oracle (PLAN.md step 8.8; his points 2, 4 and 10; BUILD-AUDIT.md B1 and B2; R-001, R-008, R-041, R-090).
//! The first page is laid out from the layer model, never from a `parent` field (the reader no longer sends one): one
//! box per session he started (recorded), or whose starter is not known or not on show; what a session started is
//! inside its box, one level at a time; a line from him only where a record says he started the session; the sentence
//! on several sessions says each starter as it is known; and a box does not move when a status word changes.
//!
//! The data plants the shapes of BUILD-AUDIT.md B2 (`shots/first-1870.png` and the records named there): DCLT, TMBP and
//! ISFT started by MMSA, CPFT by DCLT, TTSF and TST3 by HER2, FPB3 by FPCA; MMSA, HER2 and GULF started by him; FPCA by
//! a session not on show; RMTA's starter not known. Every expected value is that record, never the new code's output
//! (FM-01). On build (the old tree keyed by the retired `parent`) every session is a top box, the relation says "both
//! started by you", and a status word moves the boxes: the tests of the first part fail there.

use picture::layout::draw::{Decoded, Layer};
use picture::layout::hits::{Bounds, BoxKind};
use picture::layout::input::{Config, Day, FileFacts, Level, Memory, SessionState, State};
use picture::layout::text::ApproxMeasure;
use picture::layout::{Ctx, Picture, layout_picture};
use serde_json::json;
use truth::{Known, Place, Rule, Starter, Status, Why};

type Res = Result<(), String>;

/// The minute on show: day 0, 16:40.
const NOW: f64 = 1000.0;

/// A session not on show that started FPCA (BUILD-AUDIT.md B1: "FPCA was started by session 42b26166").
const GONE: &str = "42b26166";

/// How a planted session's starter is known.
#[derive(Clone, Copy)]
enum By {
    You,
    Session(&'static str),
    NotKnown,
}

/// One planted session: tag (its id is the tag in lower case), start minute, starter, status word.
type Planted = (&'static str, f64, By, Status);

const SESSIONS: &[Planted] = &[
    ("RMTA", 100.0, By::NotKnown, Status::Quiet),
    ("FPCA", 200.0, By::Session(GONE), Status::WaitsForYou),
    ("MMSA", 300.0, By::You, Status::Working),
    ("HER2", 400.0, By::You, Status::WaitsForYou),
    ("DCLT", 450.0, By::Session("mmsa"), Status::Quiet),
    ("TMBP", 500.0, By::Session("mmsa"), Status::Quiet),
    ("ISFT", 550.0, By::Session("mmsa"), Status::Quiet),
    ("CPFT", 600.0, By::Session("dclt"), Status::WaitsForYou),
    ("TTSF", 650.0, By::Session("her2"), Status::WaitsForYou),
    ("TST3", 700.0, By::Session("her2"), Status::Working),
    ("FPB3", 750.0, By::Session("fpca"), Status::Quiet),
    ("GULF", 800.0, By::You, Status::Quiet),
];

/// The boxes of the first page, by the records: him-started, starter not known, starter not on show.
const TOP: &[&str] = &["RMTA", "FPCA", "MMSA", "HER2", "GULF"];

fn id(tag: &str) -> String {
    tag.to_lowercase()
}

fn place(tag: &str) -> Place {
    Place::SessionLine {
        file: format!("{}.jsonl", id(tag)),
        line: 1,
    }
}

fn starter(tag: &str, by: By) -> Known<Starter> {
    match by {
        By::You => Known::recorded(Starter::You, place(tag)),
        By::Session(s) => Known::recorded(Starter::Session { id: s.to_string() }, place(tag)),
        By::NotKnown => Known::not_known(Why::NoStarterRecord),
    }
}

fn rule(s: Status) -> Rule {
    match s {
        Status::Working => Rule::InATurn,
        Status::WaitsForYou => Rule::AskedYou,
        Status::Quiet => Rule::JustStopped,
        Status::Finished => Rule::SaidDone,
        Status::Abandoned => Rule::LeftUnfinished,
    }
}

/// Today's page word for a status (the old `state`, which the old tree filtered on): every planted session is open.
fn page_word(s: Status) -> &'static str {
    match s {
        Status::Working => "working",
        Status::WaitsForYou => "waiting",
        Status::Quiet => "quiet",
        Status::Finished | Status::Abandoned => "ended",
    }
}

/// The day as the glue hands it to the layout: the sessions as the Rust reader writes them, with no `parent`.
fn day() -> Result<Day, String> {
    let sessions: Vec<serde_json::Value> = SESSIONS
        .iter()
        .map(|(tag, start, _, _)| {
            json!({ "id": id(tag), "tag": tag, "name": format!("session {tag}"), "start": start, "end": null,
                    "segs": [[start, start + 30.0]], "helpers": [], "waits": [] })
        })
        .collect();
    let names: Vec<String> = (0..7).map(|d| format!("Day {d}")).collect();
    serde_json::from_value(json!({
        "wkDay": 1440.0, "dayNames": names, "sessions": sessions, "parts": {}, "away": [],
    }))
    .map_err(|e| format!("the day does not load: {e}"))
}

/// The state at `NOW`, each session's status word replaced where `words` names its tag.
fn state(words: &[(&str, Status)]) -> State {
    let sessions = SESSIONS
        .iter()
        .map(|&(tag, _, by, planted)| {
            let w = words
                .iter()
                .find(|(t, _)| *t == tag)
                .map_or(planted, |(_, w)| *w);
            SessionState {
                id: id(tag),
                tag: tag.to_string(),
                state: page_word(w).to_string(),
                status: Known::worked_out(w, rule(w)),
                starter: starter(tag, by),
                ..SessionState::default()
            }
        })
        .collect();
    State {
        clock: "16:40".into(),
        day: "Day 0".into(),
        sessions,
        ..State::default()
    }
}

fn config(level: Level, group: Option<&[&str]>, max_w: f64) -> Config {
    Config {
        now: NOW,
        level,
        group: group.map(|g| g.iter().map(|t| (*t).to_string()).collect()),
        max_w: Some(max_w),
        ..Config::default()
    }
}

fn picture(day: &Day, st: &State, cfg: &Config) -> Result<Picture, String> {
    let files = FileFacts::default();
    let ctx = Ctx {
        day,
        state: st,
        cfg,
        files: &files,
        measure: &ApproxMeasure,
    };
    let p = layout_picture(&ctx, &mut Memory::default()).map_err(|e| format!("{e:?}"))?;
    if p.missing {
        return Err("the picture is missing".into());
    }
    Ok(p)
}

/// The first page at 1870 px with the planted words, and with `words` changed.
fn first_page(words: &[(&str, Status)]) -> Result<Picture, String> {
    picture(&day()?, &state(words), &config(Level::All, None, 1870.0))
}

/// The session boxes drawn, by tag, in draw order.
fn drawn(p: &Picture) -> Vec<(String, Bounds)> {
    p.boxes
        .iter()
        .filter(|b| b.kind == BoxKind::Session)
        .map(|b| (b.tag.clone(), b.at))
        .collect()
}

fn tags(p: &Picture) -> Vec<String> {
    let mut t: Vec<String> = drawn(p).into_iter().map(|(t, _)| t).collect();
    t.sort();
    t
}

fn sorted(t: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = t.iter().map(|s| (*s).to_string()).collect();
    v.sort();
    v
}

/// The last point of every line of the lines layer.
fn line_ends(p: &Picture) -> Result<Vec<(f64, f64)>, String> {
    let mut ends = Vec::new();
    for e in p.list.decode(Layer::Lines).map_err(|e| format!("{e:?}"))? {
        let Some(Decoded::Path(segs)) = e.attrs.iter().find(|(k, _)| k == "d").map(|(_, v)| v)
        else {
            continue;
        };
        let mut at = (f64::NAN, f64::NAN);
        for (c, args) in segs {
            match (c, args.as_slice()) {
                ('H', [.., x]) => at.0 = *x,
                ('V', [.., y]) => at.1 = *y,
                (_, [.., x, y]) => at = (*x, *y),
                _ => {}
            }
        }
        ends.push(at);
    }
    Ok(ends)
}

/// How many lines end on the top of box `b` (the tree draws a line into a box down to 2 px above its top).
fn lines_into(ends: &[(f64, f64)], b: &Bounds) -> usize {
    ends.iter()
        .filter(|(x, y)| *x >= b.x0 - 0.5 && *x <= b.x1 + 0.5 && (*y - (b.y0 - 2.0)).abs() <= 3.0)
        .count()
}

/// The session that a record says started `tag`, when it is planted (on show).
fn recorded_starter(tag: &str) -> Option<&'static str> {
    SESSIONS
        .iter()
        .find(|s| s.0 == tag)
        .and_then(|s| match s.2 {
            By::Session(by) => SESSIONS.iter().find(|o| id(o.0) == by).map(|o| o.0),
            By::You | By::NotKnown => None,
        })
}

mod first_page {
    use super::*;

    #[test]
    fn draws_one_box_per_session_he_started_or_whose_starter_is_not_known_or_not_on_show() -> Res {
        let p = first_page(&[])?;
        assert_eq!(tags(&p), sorted(TOP), "the boxes of the first page");
        Ok(())
    }

    #[test]
    fn leaves_every_other_session_inside_the_box_of_the_session_that_started_it() -> Res {
        let p = first_page(&[])?;
        let on_page = tags(&p);
        for (tag, ..) in SESSIONS {
            let mut at = *tag;
            let mut steps = 0_usize;
            while !on_page.iter().any(|t| t == at) {
                at = recorded_starter(at)
                    .ok_or_else(|| format!("{tag} is neither drawn nor inside a drawn box"))?;
                steps = steps.saturating_add(1);
                assert!(steps <= SESSIONS.len(), "a loop of starters at {tag}");
            }
        }
        Ok(())
    }

    #[test]
    fn draws_a_line_from_him_only_to_a_box_he_is_recorded_to_have_started() -> Res {
        let p = first_page(&[])?;
        let ends = line_ends(&p)?;
        for (tag, b) in drawn(&p) {
            let want = usize::from(matches!(tag.as_str(), "MMSA" | "HER2" | "GULF"));
            assert_eq!(lines_into(&ends, &b), want, "lines into {tag}");
        }
        Ok(())
    }

    #[test]
    fn keeps_the_boxes_in_order_of_their_roots_start() -> Res {
        let p = picture(&day()?, &state(&[]), &config(Level::All, None, 4000.0))?;
        let mut by_x = drawn(&p);
        by_x.sort_by(|a, b| a.1.x0.total_cmp(&b.1.x0));
        let order: Vec<&str> = by_x.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(order, TOP, "left to right in one row");
        Ok(())
    }

    #[test]
    fn moves_no_box_when_status_words_change() -> Res {
        let before = first_page(&[])?;
        let after = first_page(&[
            ("HER2", Status::Quiet),
            ("MMSA", Status::Finished),
            ("RMTA", Status::Abandoned),
            ("GULF", Status::WaitsForYou),
            ("FPCA", Status::Working),
        ])?;
        assert_eq!(drawn(&before), drawn(&after), "each box where it was");
        Ok(())
    }
}

mod several_sessions {
    use super::*;

    fn relation(group: &[&str]) -> Result<String, String> {
        let p = picture(
            &day()?,
            &state(&[]),
            &config(Level::Session, Some(group), 1870.0),
        )?;
        Ok(p.header.rel)
    }

    #[test]
    fn never_says_he_started_two_sessions_no_record_says_he_started() -> Res {
        let rel = relation(&["RMTA", "FPCA"])?;
        assert!(!rel.contains("by you"), "{rel}");
        assert!(rel.contains("RMTA starter not known"), "{rel}");
        assert!(
            rel.contains(&format!("FPCA started by {GONE}, not on show")),
            "{rel}"
        );
        Ok(())
    }

    #[test]
    fn says_he_started_both_where_both_records_say_so() -> Res {
        let rel = relation(&["MMSA", "HER2"])?;
        assert!(rel.contains("both started by you"), "{rel}");
        Ok(())
    }

    #[test]
    fn says_which_one_started_the_other_by_the_record() -> Res {
        let rel = relation(&["MMSA", "DCLT"])?;
        assert!(rel.contains("MMSA started DCLT"), "{rel}");
        Ok(())
    }
}

/// The boxes opened in place (the contract of `tree/mod.rs` for fp-K2, fp-K7 and fp-K8): each opened box's level hangs
/// under it, one level at a time, and every box carries the sessions that came of its root.
mod opened {
    use super::*;
    use picture::layout::Out;
    use picture::layout::boxes::BoxId;
    use picture::layout::tree::{SessionNode, Tree, lay_tree_opened};

    /// The tree of the first page with the boxes of `path` opened, and the day it was laid out from.
    fn tree(path: &[&str]) -> Result<(Tree, Day), String> {
        let d = day()?;
        let st = state(&[]);
        let cfg = config(Level::All, None, 1870.0);
        let files = FileFacts::default();
        let ctx = Ctx {
            day: &d,
            state: &st,
            cfg: &cfg,
            files: &files,
            measure: &ApproxMeasure,
        };
        let ids: Vec<BoxId> = path.iter().map(|t| BoxId(id(t))).collect();
        let t = lay_tree_opened(&ctx, &mut Out::default(), &ids).map_err(|e| format!("{e:?}"))?;
        Ok((t, d))
    }

    fn node<'a>(t: &'a Tree, tag: &str) -> Result<&'a SessionNode, String> {
        t.all
            .iter()
            .find(|n| n.tag == tag)
            .ok_or_else(|| format!("no node {tag}"))
    }

    fn shown(t: &Tree) -> Vec<String> {
        let mut v: Vec<String> = t
            .shown
            .iter()
            .filter_map(|&i| t.all.get(i))
            .map(|n| n.tag.clone())
            .collect();
        v.sort();
        v
    }

    fn with(more: &[&str]) -> Vec<String> {
        let all: Vec<&str> = TOP.iter().chain(more).copied().collect();
        sorted(&all)
    }

    /// Each of `kids` is shown under `parent`: its node's parent is `parent`'s, and its box stands below `parent`'s.
    fn hang_under(t: &Tree, parent: &str, kids: &[&str]) -> Res {
        let p = node(t, parent)?;
        let at = t.all.iter().position(|n| n.tag == parent);
        for kid in kids {
            let k = node(t, kid)?;
            assert_eq!(k.parent, at, "{kid} hangs from {parent}");
            assert!(
                k.y >= p.y + p.h,
                "{kid} (top {}) below {parent} (bottom {})",
                k.y,
                p.y + p.h
            );
        }
        Ok(())
    }

    #[test]
    fn each_box_holds_every_session_that_came_of_its_root() -> Res {
        let (t, d) = tree(&[])?;
        let wanted: &[(&str, &[&str])] = &[
            ("RMTA", &["RMTA"]),
            ("FPCA", &["FPCA", "FPB3"]),
            ("MMSA", &["MMSA", "DCLT", "TMBP", "ISFT", "CPFT"]),
            ("HER2", &["HER2", "TTSF", "TST3"]),
            ("GULF", &["GULF"]),
        ];
        for (root, members) in wanted {
            let b = node(&t, root)?
                .work
                .as_ref()
                .ok_or_else(|| format!("{root} has no box"))?;
            let mut got: Vec<String> = b
                .members
                .iter()
                .filter_map(|&i| d.sessions.get(i))
                .map(|s| s.tag.clone())
                .collect();
            got.sort();
            assert_eq!(got, sorted(members), "the box of {root}");
        }
        Ok(())
    }

    #[test]
    fn a_box_at_the_top_keeps_its_starter_as_the_record_gives_it() -> Res {
        let (t, _) = tree(&[])?;
        for (tag, by) in [
            ("RMTA", By::NotKnown),
            ("FPCA", By::Session(GONE)),
            ("MMSA", By::You),
        ] {
            let b = node(&t, tag)?
                .work
                .as_ref()
                .ok_or_else(|| format!("{tag} has no box"))?;
            assert_eq!(b.starter, starter(tag, by), "the starter of {tag}");
            assert_eq!(node(&t, tag)?.parent, None, "{tag} is at the top");
        }
        Ok(())
    }

    #[test]
    fn opening_a_box_shows_what_its_root_started_under_it_and_nothing_deeper() -> Res {
        let (t, _) = tree(&["MMSA"])?;
        assert_eq!(shown(&t), with(&["DCLT", "TMBP", "ISFT"]));
        hang_under(&t, "MMSA", &["DCLT", "TMBP", "ISFT"])?;
        assert_eq!(t.opened, vec![BoxId(id("MMSA"))]);
        Ok(())
    }

    #[test]
    fn opening_one_level_more_shows_the_next_level_under_its_box() -> Res {
        let (t, _) = tree(&["MMSA", "DCLT"])?;
        assert_eq!(shown(&t), with(&["DCLT", "TMBP", "ISFT", "CPFT"]));
        hang_under(&t, "DCLT", &["CPFT"])?;
        Ok(())
    }

    #[test]
    fn the_other_boxes_open_to_what_their_roots_started() -> Res {
        let (t, _) = tree(&["HER2"])?;
        assert_eq!(shown(&t), with(&["TTSF", "TST3"]));
        hang_under(&t, "HER2", &["TTSF", "TST3"])?;
        let (t, _) = tree(&["FPCA"])?;
        assert_eq!(shown(&t), with(&["FPB3"]));
        hang_under(&t, "FPCA", &["FPB3"])
    }

    #[test]
    fn a_step_that_names_no_box_at_its_level_opens_nothing() -> Res {
        let (t, _) = tree(&["DCLT"])?;
        assert_eq!(shown(&t), sorted(TOP));
        assert!(t.opened.is_empty(), "opened {:?}", t.opened);
        Ok(())
    }
}
