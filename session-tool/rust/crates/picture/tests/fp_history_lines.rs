//! fp-N7 (PLAN.md step 4.5; R-001, R-090; his point 10, truth): in History (one column of boxes down the clock) no line
//! runs under, along or drops from a box it does not start from, at both widths (1870 px and 600 px), so no box can be
//! read as the starter of the box under it.
//!
//! The data plants the shape of his live History of 2 Dec 22:00 (the design gate's verdict NO; rust-handback/fp-F8e.md
//! and its shots): two boxes whose starters are recorded but not on show (RMTA, started by e3838c4f; FPCA, by 42b26166),
//! started first, then four he started, one above another: MLMS and HERW close in time, a folded quiet stretch, PRCH and
//! FREE close in time. The names are filler of the live names' lengths, never their words.
//!
//! The rule is measured on the drawn picture, never taken from the layout's own fields (FM-01): each line is read from
//! the `lines` buffer (its path, `data-from`, `data-to`), each box from the hit boxes. For every line and every box it
//! does not join: no piece of the line comes within `CLEAR` of the box (grown upward by the starter tab), no piece lies
//! in the band `UNDER` under the box's bottom edge, and the line's arrow (the marker `ar`, 14 px long and wide, its tip
//! 2.1 px past the line) lies in neither. Every arrow comes from its own line: it ends on the top of the box the line
//! names and points down into it. On build each line from him came down a rail at the right, ran about 12 px under the
//! box above its box and dropped its arrow from that box's bottom centre: these tests fail there.

use picture::layout::draw::{Decoded, Layer};
use picture::layout::hits::BoxKind;
use picture::layout::input::{Config, Day, FileFacts, Level, Memory, SessionState, State};
use picture::layout::text::ApproxMeasure;
use picture::layout::{Ctx, Picture, layout_picture};
use serde_json::json;
use truth::{Known, Place, Rule, Starter, Status};

type Res = Result<(), String>;
type Pt = (f64, f64);

/// The minute on show: day 0, 16:40.
const NOW: f64 = 1000.0;
/// History's widths: the wide screen and the narrow one.
const WIDTHS: [f64; 2] = [1870.0, 600.0];
/// How near a line may come to a box it does not join (`lines.rs` keeps 3 px).
const CLEAR: f64 = 3.0;
/// The starter tab on a box's top edge (fp-N1) reaches this far above the box.
const TAB: f64 = 10.0;
/// The band under a box's bottom edge that a line it does not start from keeps out of: the gate read a line 12 px under
/// a box as started by it.
const UNDER: f64 = 16.0;
/// The arrow: 14 px long and 14 px wide (7 strokes of 2 px), its tip 2.1 px past the line's end.
const ARROW_LEN: f64 = 14.0;
const ARROW_HALF: f64 = 7.0;
const ARROW_PAST: f64 = 2.1;

#[derive(Clone, Copy)]
enum By {
    You,
    /// A session recorded as the starter, found in no file of the day: not on show.
    Gone(&'static str),
}

/// Tag (the id is the tag in lower case), start minute, starter, status, length of the name.
type Row = (&'static str, f64, By, Status, usize);

/// His live History of 22:00, in order of start.
const LIVE: &[Row] = &[
    ("RMTA", 100.0, By::Gone("e3838c4f"), Status::Finished, 41),
    ("FPCA", 200.0, By::Gone("42b26166"), Status::WaitsForYou, 46),
    ("MLMS", 300.0, By::You, Status::Quiet, 36),
    ("HERW", 315.0, By::You, Status::WaitsForYou, 33),
    ("PRCH", 900.0, By::You, Status::Finished, 19),
    ("FREE", 930.0, By::You, Status::Working, 14),
];

fn id(tag: &str) -> String {
    tag.to_lowercase()
}

/// Filler of `len` characters: "session TAG" and then words of x.
fn name(tag: &str, len: usize) -> String {
    let mut s = format!("session {tag}");
    while s.len() < len {
        s.push_str(if s.len() % 6 == 0 { " " } else { "x" });
    }
    s
}

fn starter(tag: &str, by: By) -> Known<Starter> {
    let place = Place::SessionLine {
        file: format!("{}.jsonl", id(tag)),
        line: 1,
    };
    match by {
        By::You => Known::recorded(Starter::You, place),
        By::Gone(s) => Known::recorded(Starter::Session { id: s.to_string() }, place),
    }
}

fn rule(s: Status) -> Rule {
    match s {
        Status::Working => Rule::InATurn,
        Status::WaitsForYou => Rule::AskedYou,
        Status::Quiet => Rule::WorkUnderIt,
        Status::Finished => Rule::SaidDone,
        Status::Abandoned => Rule::LeftUnfinished,
    }
}

fn day(rows: &[Row]) -> Result<Day, String> {
    let sessions: Vec<serde_json::Value> = rows
        .iter()
        .map(|&(tag, start, _, _, len)| {
            json!({ "id": id(tag), "tag": tag, "name": name(tag, len), "start": start, "end": null,
                    "segs": [[start, start + 30.0]], "helpers": [], "waits": [] })
        })
        .collect();
    let names: Vec<String> = (0..7).map(|d| format!("Day {d}")).collect();
    serde_json::from_value(json!({
        "wkDay": 1440.0, "dayNames": names, "sessions": sessions, "parts": {}, "away": [],
    }))
    .map_err(|e| format!("the day does not load: {e}"))
}

fn state(rows: &[Row]) -> State {
    let sessions = rows
        .iter()
        .map(|&(tag, _, by, w, _)| SessionState {
            id: id(tag),
            tag: tag.to_string(),
            state: "quiet".to_string(),
            status: Known::worked_out(w, rule(w)),
            starter: starter(tag, by),
            ..SessionState::default()
        })
        .collect();
    State {
        clock: "16:40".into(),
        day: "Day 0".into(),
        sessions,
        ..State::default()
    }
}

/// History of `rows` at `width` px.
fn history(rows: &[Row], width: f64) -> Result<Picture, String> {
    let (day, st, files) = (day(rows)?, state(rows), FileFacts::default());
    let cfg = Config {
        now: NOW,
        level: Level::All,
        history: true,
        max_w: Some(width),
        ..Config::default()
    };
    let ctx = Ctx {
        day: &day,
        state: &st,
        cfg: &cfg,
        files: &files,
        measure: &ApproxMeasure,
    };
    let p = layout_picture(&ctx, &mut Memory::default()).map_err(|e| format!("{e:?}"))?;
    if p.missing {
        return Err("the picture is missing".into());
    }
    Ok(p)
}

/// A box as drawn: its key (`s:<tag>` or `h:<id>`) and edges.
#[derive(Debug, Clone)]
struct Rect {
    key: String,
    l: f64,
    t: f64,
    r: f64,
    b: f64,
}

fn rects(p: &Picture) -> Vec<Rect> {
    p.boxes
        .iter()
        .map(|b| Rect {
            key: match b.kind {
                BoxKind::Session => format!("s:{}", b.tag),
                BoxKind::Hook => format!("h:{}", b.id),
            },
            l: b.at.x0,
            t: b.at.y0,
            r: b.at.x1,
            b: b.at.y1,
        })
        .collect()
}

/// A line as drawn: the boxes it joins and its route (the corners' control points are the route's corners).
#[derive(Debug)]
struct Line {
    from: String,
    to: String,
    pts: Vec<Pt>,
}

fn attr<'a>(attrs: &'a [(String, Decoded)], name: &str) -> Option<&'a Decoded> {
    attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v)
}

fn text_of(d: Option<&Decoded>) -> String {
    match d {
        Some(Decoded::Str(s)) => s.clone(),
        _ => String::new(),
    }
}

fn route(cmds: &[(char, Vec<f64>)]) -> Result<Vec<Pt>, String> {
    let mut pts: Vec<Pt> = Vec::new();
    for (c, a) in cmds {
        let last = pts.last().copied();
        match (c, a.as_slice(), last) {
            ('M' | 'L' | 'Q' | 'C', _, _) if a.len() % 2 == 0 => {
                pts.extend(a.chunks(2).filter_map(|p| match p {
                    [x, y] => Some((*x, *y)),
                    _ => None,
                }));
            }
            ('H', [x], Some((_, y))) => pts.push((*x, y)),
            ('V', [y], Some((x, _))) => pts.push((x, *y)),
            _ => return Err(format!("a line's path holds {c} {a:?}")),
        }
    }
    Ok(pts)
}

fn lines(p: &Picture) -> Result<Vec<Line>, String> {
    let els = p.list.decode(Layer::Lines).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for e in els.iter().filter(|e| e.tag == "path") {
        let from = text_of(attr(&e.attrs, "data-from"));
        if from.is_empty() {
            continue;
        }
        let Some(Decoded::Path(cmds)) = attr(&e.attrs, "d") else {
            return Err(format!("the line from {from} has no path"));
        };
        out.push(Line {
            from,
            to: text_of(attr(&e.attrs, "data-to")),
            pts: route(cmds)?,
        });
    }
    Ok(out)
}

/// Whether the convex shape with corners `shape` (a piece, or the arrow) and the box `r` overlap by more than a touch,
/// on every separating axis: the two box axes and the normals of the shape's sides.
fn overlaps(shape: &[Pt], r: &Rect) -> bool {
    let corners = [(r.l, r.t), (r.r, r.t), (r.r, r.b), (r.l, r.b)];
    let mut axes: Vec<Pt> = vec![(1.0, 0.0), (0.0, 1.0)];
    // each corner with the next one round the shape
    let mut next = shape.iter().cycle();
    next.next();
    for (p, q) in shape.iter().zip(next) {
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let len = dx.hypot(dy);
        if len > 1e-9 {
            axes.push((-dy / len, dx / len));
        }
    }
    axes.iter().all(|&(ux, uy)| {
        let proj = |pts: &[Pt]| {
            pts.iter()
                .map(|p| p.0 * ux + p.1 * uy)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                    (lo.min(v), hi.max(v))
                })
        };
        let (t0, t1) = proj(shape);
        let (r0, r1) = proj(&corners);
        t1.min(r1) - t0.max(r0) > 1e-6
    })
}

/// The box grown by `CLEAR` (and the starter tab on its top), and the band `UNDER` under its bottom edge.
fn keep_out(r: &Rect) -> [Rect; 2] {
    [
        Rect {
            key: r.key.clone(),
            l: r.l - CLEAR,
            t: r.t - TAB - CLEAR,
            r: r.r + CLEAR,
            b: r.b + CLEAR,
        },
        Rect {
            key: r.key.clone(),
            l: r.l - CLEAR,
            t: r.b,
            r: r.r + CLEAR,
            b: r.b + UNDER,
        },
    ]
}

/// The arrow of a line whose last piece runs from `a` to `end`: its tip and its two back corners.
fn arrow(a: Pt, end: Pt) -> Option<[Pt; 3]> {
    let (dx, dy) = (end.0 - a.0, end.1 - a.1);
    let len = dx.hypot(dy);
    if len < 1e-9 {
        return None;
    }
    let (ux, uy) = (dx / len, dy / len);
    let tip = (end.0 + ux * ARROW_PAST, end.1 + uy * ARROW_PAST);
    let back = (tip.0 - ux * ARROW_LEN, tip.1 - uy * ARROW_LEN);
    Some([
        tip,
        (back.0 - uy * ARROW_HALF, back.1 + ux * ARROW_HALF),
        (back.0 + uy * ARROW_HALF, back.1 - ux * ARROW_HALF),
    ])
}

/// Whether a piece or the arrow of a line comes into `r` or the band under it.
fn hits(shape: &[Pt], r: &Rect) -> bool {
    let [body, band] = keep_out(r);
    overlaps(shape, &body) || overlaps(shape, &band)
}

/// Every way the lines break the rule on `p`.
fn faults(p: &Picture, his: &[&str]) -> Result<Vec<String>, String> {
    let boxes = rects(p);
    let all = lines(p)?;
    let mut bad = Vec::new();
    let mut ends: Vec<String> = all
        .iter()
        .filter(|l| l.from == "you")
        .map(|l| l.to.clone())
        .collect();
    ends.sort();
    let mut want: Vec<String> = his.iter().map(|t| format!("s:{t}")).collect();
    want.sort();
    if ends != want {
        bad.push(format!(
            "lines from him end at {ends:?}, his boxes are {want:?}"
        ));
    }
    for l in &all {
        let who = format!("the line {} to {}", l.from, l.to);
        let (Some(&end), Some(&before)) = (l.pts.last(), l.pts.iter().rev().nth(1)) else {
            bad.push(format!("{who} has no pieces"));
            continue;
        };
        // its arrow comes from its own line: it ends on the top of its own box and points down into it
        match boxes.iter().find(|r| r.key == l.to) {
            None => bad.push(format!("{who} names no box")),
            Some(r) => {
                let on_top = end.0 >= r.l && end.0 <= r.r && (end.1 - (r.t - 2.0)).abs() <= 1.5;
                if !on_top || before.1 >= end.1 || (before.0 - end.0).abs() > 0.5 {
                    bad.push(format!(
                        "the arrow of {who} at {end:?} (from {before:?}) does not come down into its top"
                    ));
                }
            }
        }
        let head = arrow(before, end);
        for r in boxes.iter().filter(|r| r.key != l.to && r.key != l.from) {
            if let Some(w) = l.pts.windows(2).find(|w| hits(w, r)) {
                bad.push(format!("{who} runs within or under {} at {w:?}", r.key));
            }
            if head.is_some_and(|h| hits(&h, r)) {
                bad.push(format!(
                    "the arrow of {who} at {end:?} lies within or under {}",
                    r.key
                ));
            }
        }
    }
    Ok(bad)
}

fn his_tags(rows: &[Row]) -> Vec<&'static str> {
    rows.iter()
        .filter(|r| matches!(r.2, By::You))
        .map(|r| r.0)
        .collect()
}

#[test]
fn in_history_no_line_runs_under_along_or_drops_from_a_box_it_does_not_start_from() -> Res {
    let his = his_tags(LIVE);
    let mut all = Vec::new();
    for w in WIDTHS {
        let p = history(LIVE, w)?;
        let boxes = rects(&p);
        let mine: Vec<&Rect> = LIVE
            .iter()
            .filter_map(|r| boxes.iter().find(|b| b.key == format!("s:{}", r.0)))
            .collect();
        if mine.len() != LIVE.len() {
            all.push(format!(
                "at {w} px: {} of {} boxes drawn",
                mine.len(),
                LIVE.len()
            ));
        }
        // the approved History: one column of boxes, one under another in order of start
        for pair in mine.windows(2) {
            if let [a, b] = pair
                && (b.t < a.b || (a.l - b.l).abs() > 0.5)
            {
                all.push(format!(
                    "at {w} px: {} does not stand under {} in one column",
                    b.key, a.key
                ));
            }
        }
        all.extend(
            faults(&p, &his)?
                .into_iter()
                .map(|f| format!("at {w} px: {f}")),
        );
    }
    if all.is_empty() {
        Ok(())
    } else {
        Err(all.join("\n"))
    }
}

/// The test's own measure on hand-made shapes: the build's feed (12 px under the box above, the arrow from its bottom
/// centre) is caught; a feed from a trunk 26 px right of the column, 23 px under the box above and into the top of the
/// box below 14 px inside its right edge, is not.
#[test]
fn the_measure_tells_the_two_readings_apart() {
    let above = Rect {
        key: "s:MLMS".into(),
        l: 0.0,
        t: 0.0,
        r: 240.0,
        b: 75.0,
    };
    let caught = |pts: &[Pt]| {
        let end = pts.last().copied().unwrap_or_default();
        let before = pts.iter().rev().nth(1).copied().unwrap_or_default();
        pts.windows(2).any(|w| hits(w, &above))
            || arrow(before, end).is_some_and(|h| hits(&h, &above))
    };
    // build: the box below at 101, the rail at 253, the feed at 87, the arrow down at the middle
    let build = [(253.0, -40.0), (253.0, 87.0), (120.0, 87.0), (120.0, 99.0)];
    assert!(caught(&build), "the build's feed is not caught");
    // the rule: the box below at 111 (36 px gap), the trunk at 266, the feed at 98, the arrow at 226
    let rule = [(266.0, -40.0), (266.0, 98.0), (226.0, 98.0), (226.0, 109.0)];
    assert!(!caught(&rule), "a feed from the trunk is taken as a fault");
}
