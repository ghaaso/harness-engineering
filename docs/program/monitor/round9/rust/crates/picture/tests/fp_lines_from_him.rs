//! fp-N5 (PLAN.md step 3.9; R-001, R-090; his point 10, truth): a line from him ends only at a box whose start is
//! recorded as his, and no line from him runs between, under or along a box it does not end at, at both widths of the
//! first page (1870 px and 600 px), so no box can be read as on his line.
//!
//! The data plants the shape of his live top boxes of 2 Dec 20:55 (rust-handback/fp-F8d.md and its shots): two whose
//! starters are recorded but not on show (RMTA, started by e3838c4f; FPCA, by 42b26166), started first, and three he
//! started (MLMS, HERW, PRCH). The names are filler of the live names' lengths, never their words. A second day adds a
//! box whose starter is not known and five more of his, so his boxes wrap at 1870 px as well.
//!
//! The rule is measured on the drawn picture, never taken from the layout's own fields (FM-01): each line from him is
//! read from the `lines` buffer (its path and `data-from`/`data-to`), each box from the hit boxes. For every line from
//! him and every box it does not end at: no piece of the line comes within `CLEAR` of the box (grown upward by the
//! starter tab that sits on a box's top edge). A box with no line from him also must not overlap the triangle between
//! any piece and the line's arrow end (a box there stands between the line and where its arrow points, so it reads as
//! on his line). His own boxes are on his line; when they take more than one row a line into a lower row must pass the
//! rows above (every line ends in a box's top: the floors of `layout_lines`), so for them the rule is that no arrow
//! comes down under the body of a box above it (more than `CG` inside its sides), where it would read as started by
//! that box. On build the narrow page put RMTA and FPCA in the first row, his trunk down between them and his branch
//! under them with arrows into the rows below, the arrows under the middle of the boxes above: these tests fail there.

use picture::layout::draw::{Decoded, Layer};
use picture::layout::hits::BoxKind;
use picture::layout::input::{Config, Day, FileFacts, Level, Memory, SessionState, State};
use picture::layout::text::ApproxMeasure;
use picture::layout::{Ctx, Picture, layout_picture};
use serde_json::json;
use truth::{Known, Place, Rule, Starter, Status, Why};

type Res = Result<(), String>;
type Pt = (f64, f64);

/// The minute on show: day 0, 16:40.
const NOW: f64 = 1000.0;
/// The first page's widths: the wide screen, and the narrow one the boxes wrap in (R-009).
const WIDTHS: [f64; 2] = [1870.0, 600.0];
/// How near a line may come to a box it does not join (`lines.rs` keeps 3 px).
const CLEAR: f64 = 3.0;
/// The starter tab on a box's top edge (fp-N1) reaches this far above the box.
const TAB: f64 = 10.0;
/// Overlap below this is a shared edge, not a box standing inside the triangle.
const EDGE: f64 = 0.5;
/// The gap between two boxes side by side (`CG` of the tree): an arrow within this of a box's side comes past it.
const CG: f64 = 26.0;
/// The gap between two rows of cards (`CARD_GAP` of the tree): an arrow end further below a box is not under it.
const ROW_GAP: f64 = 26.0;

#[derive(Clone, Copy)]
enum By {
    You,
    /// A session recorded as the starter, found in no file of the day: not on show.
    Gone(&'static str),
    NotKnown,
}

/// Tag (the id is the tag in lower case), start minute, starter, status, length of the name.
type Row = (&'static str, f64, By, Status, usize);

/// His live top boxes of 20:55, in order of start.
const LIVE: &[Row] = &[
    ("RMTA", 100.0, By::Gone("e3838c4f"), Status::Finished, 41),
    ("FPCA", 200.0, By::Gone("42b26166"), Status::WaitsForYou, 46),
    ("MLMS", 300.0, By::You, Status::Quiet, 36),
    ("HERW", 310.0, By::You, Status::WaitsForYou, 33),
    ("PRCH", 900.0, By::You, Status::Finished, 19),
];

/// The live shape with a box whose starter is not known and five more of his, between them in order of start.
const MANY: &[Row] = &[
    ("RMTA", 100.0, By::Gone("e3838c4f"), Status::Finished, 41),
    ("UNKN", 150.0, By::NotKnown, Status::Quiet, 30),
    ("FPCA", 200.0, By::Gone("42b26166"), Status::WaitsForYou, 46),
    ("MLMS", 300.0, By::You, Status::Quiet, 36),
    ("HERW", 310.0, By::You, Status::WaitsForYou, 33),
    ("AAAA", 400.0, By::You, Status::Finished, 22),
    ("BBBB", 500.0, By::You, Status::Quiet, 40),
    ("CCCC", 600.0, By::You, Status::WaitsForYou, 28),
    ("DDDD", 700.0, By::You, Status::Finished, 35),
    ("EEEE", 800.0, By::You, Status::Quiet, 24),
    ("PRCH", 900.0, By::You, Status::Finished, 19),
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
        By::NotKnown => Known::not_known(Why::NoStarterRecord),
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

/// The first page of `rows` at `width` px.
fn first_page(rows: &[Row], width: f64) -> Result<Picture, String> {
    let (day, st, files) = (day(rows)?, state(rows), FileFacts::default());
    let cfg = Config {
        now: NOW,
        level: Level::All,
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

/// A line from him as drawn: the box it goes into, its route (the corners' control points are the route's corners),
/// and whether it is marked as drawn straight.
#[derive(Debug)]
struct Line {
    to: String,
    pts: Vec<Pt>,
    unrouted: bool,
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

fn lines_from_him(p: &Picture) -> Result<Vec<Line>, String> {
    let els = p.list.decode(Layer::Lines).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for e in els.iter().filter(|e| e.tag == "path") {
        if text_of(attr(&e.attrs, "data-from")) != "you" {
            continue;
        }
        let Some(Decoded::Path(cmds)) = attr(&e.attrs, "d") else {
            return Err("a line from him has no path".into());
        };
        out.push(Line {
            to: text_of(attr(&e.attrs, "data-to")),
            pts: route(cmds)?,
            unrouted: text_of(attr(&e.attrs, "class")).contains("unrouted"),
        });
    }
    Ok(out)
}

/// Whether the piece from `a` to `b` comes nearer than `CLEAR` to `r` (or to the starter tab on its top edge).
fn touches(a: Pt, b: Pt, r: &Rect) -> bool {
    let grown = Rect {
        key: r.key.clone(),
        l: r.l - CLEAR,
        t: r.t - TAB - CLEAR,
        r: r.r + CLEAR,
        b: r.b + CLEAR,
    };
    overlaps(&[a, b], &grown, 0.0)
}

/// Whether `r` overlaps the triangle `a b e` by more than a shared edge.
fn in_triangle(a: Pt, b: Pt, e: Pt, r: &Rect) -> bool {
    overlaps(&[a, b, e], r, EDGE)
}

/// Whether the convex shape with corners `shape` (a piece, or a triangle) and the box `r` overlap by more than `edge`
/// on every separating axis: the two box axes and the normals of the shape's sides.
fn overlaps(shape: &[Pt], r: &Rect, edge: f64) -> bool {
    let corners = [(r.l, r.t), (r.r, r.t), (r.r, r.b), (r.l, r.b)];
    let mut axes: Vec<Pt> = vec![(1.0, 0.0), (0.0, 1.0)];
    let next = shape.iter().cycle().skip(1);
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
        t1.min(r1) - t0.max(r0) > edge
    })
}

/// Every way the lines from him break the rule on `p`, and the boxes his lines end at.
fn faults(p: &Picture, his: &[&str]) -> Result<Vec<String>, String> {
    let boxes = rects(p);
    let lines = lines_from_him(p)?;
    let mut bad = Vec::new();
    let mut ends: Vec<String> = lines.iter().map(|l| l.to.clone()).collect();
    ends.sort();
    let mut want: Vec<String> = his.iter().map(|t| format!("s:{t}")).collect();
    want.sort();
    if ends != want {
        bad.push(format!(
            "lines from him end at {ends:?}, his boxes are {want:?}"
        ));
    }
    for l in &lines {
        if l.unrouted {
            bad.push(format!("the line to {} is drawn straight", l.to));
        }
        let Some(&end) = l.pts.last() else {
            bad.push(format!("the line to {} has no points", l.to));
            continue;
        };
        for r in boxes.iter().filter(|r| r.key != l.to) {
            let on_his_line = want.contains(&r.key);
            if on_his_line
                && end.0 > r.l + CG
                && end.0 < r.r - CG
                && end.1 >= r.b
                && end.1 - r.b <= ROW_GAP + 4.0
            {
                bad.push(format!(
                    "the arrow into {} at {end:?} comes down under the body of {}",
                    l.to, r.key
                ));
            }
            for w in l.pts.windows(2) {
                let &[a, b] = w else { continue };
                if touches(a, b, r) {
                    bad.push(format!(
                        "the line to {} touches {} at {a:?}-{b:?}",
                        l.to, r.key
                    ));
                    break;
                }
                if !on_his_line && in_triangle(a, b, end, r) {
                    bad.push(format!(
                        "{} stands between the line to {} ({a:?}-{b:?}) and its arrow end {end:?}",
                        r.key, l.to
                    ));
                    break;
                }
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

fn check(rows: &[Row]) -> Res {
    let his = his_tags(rows);
    let mut all = Vec::new();
    for w in WIDTHS {
        let p = first_page(rows, w)?;
        let boxes = rects(&p);
        for t in rows.iter().map(|r| r.0) {
            if !boxes.iter().any(|b| b.key == format!("s:{t}")) {
                all.push(format!("at {w} px: {t} is not drawn"));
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

#[test]
fn no_line_from_him_runs_by_a_box_it_does_not_end_at_on_his_live_shape() -> Res {
    check(LIVE)
}

#[test]
fn no_line_from_him_runs_by_a_box_it_does_not_end_at_when_his_boxes_wrap_at_both_widths() -> Res {
    check(MANY)
}

/// The test's own measure, on hand-made pictures of the two readings: the approved bus over one row holds; the build's
/// narrow page (a box under the branch, above the arrow end) is caught.
#[test]
fn the_measure_tells_the_two_readings_apart() {
    let other = Rect {
        key: "s:RMTA".into(),
        l: 0.0,
        t: 0.0,
        r: 240.0,
        b: 85.0,
    };
    // the bus over one row: him at 400, the bus at -34, the arrow into a box at 660 in the same row
    let bus = [
        (400.0, -54.0),
        (400.0, -34.0),
        (660.0, -34.0),
        (660.0, -2.0),
    ];
    let end = (660.0, -2.0);
    assert!(
        bus.windows(2).all(
            |w| !matches!(w, [a, b] if touches(*a, *b, &other) || in_triangle(*a, *b, end, &other))
        ),
        "the approved bus is taken as a fault"
    );
    // build at 600 px: the trunk beside the box, the branch under it, the arrow into the row below at its middle
    let build = [(253.0, -54.0), (253.0, 99.0), (120.0, 99.0), (120.0, 109.0)];
    let end = (120.0, 109.0);
    assert!(
        build
            .windows(2)
            .any(|w| matches!(w, [a, b] if in_triangle(*a, *b, end, &other))),
        "the box over the arrow end is not caught"
    );
}
