//! The lines (draw.js "you, and the lines of the tree", "lines to the hooks that stay drawn"): the owner's node, the
//! line from a starter to each session it started (from him, from a parent box, or down the opened session's chain),
//! and the coloured lines from a session to its hooks with their end marks. Everything goes to the `lines` buffer
//! except the `you` node.
//!
//! What is drawn (R-007 as changed, R-001, B5, his point 10): a line only for "started" (recorded, solid), "took over"
//! (worked out, dashed) and a hook's result. The dashed line from a waiting box back to him is gone: a waiting box shows
//! the accent. Every line is one path from the box it leaves to the box it goes into, and carries both boxes' page keys
//! (`data-from`, `data-to`: `you`, `s:<tag>`, `h:<id>`), so the page reads its ends and never works them out (C-092).
//! No line crosses a box it does not join: each is routed through the gaps between the boxes by the orthogonal
//! connector router of diagram editors (libavoid; Wybrow, Marriott and Stuckey 2009): the designed shape first where it
//! is clear; else the cheapest route on the orthogonal visibility grid (the level and upright lines through every box's
//! edges grown by a margin and through the line's two ends; a piece of the grid is open where it keeps clear of every
//! box), by Dijkstra with a cost per bend, then each inner piece centred in its channel. The grid holds a route whenever
//! one exists. Where none exists (an end boxed in) the line is drawn straight and marked `unrouted`: a recorded line is
//! never dropped. Same input, same route.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use super::draw::{Attr, Layer, Seg, Tag, Val};
use super::input::Level;
use super::js;
use super::shapes::{self, TextSpec, colors};
use super::tree::{SessionNode, Tree, UNDER};
use super::wall::{Gate, HookResult, Wall};
use super::{Ctx, Out, Put};
use truth::{Known, Starter, Statement};

/// The height of a session's pill at level 2 (draw.js `PILL_H`).
const PILL_H: f64 = 26.0;
/// The arrow marker of the tree's lines.
const ARROW: &str = "url(#ar)";
/// The dash of a took-over line (`.ln.wo` of the approved picture).
const TOOK_OVER_DASH: &str = "6 5";
/// His node's page key.
const YOU: &str = "you";
/// How far a line keeps from a box it does not join.
const CLEAR: f64 = 3.0;
/// How far outside a box's edges the router's grid lines run: just past `CLEAR`, so a piece along one keeps clear.
const PAD: f64 = CLEAR + 0.5;
/// How far a centred piece keeps from the box beside it (half the gap between two cards); a narrower channel is halved.
const GUTTER: f64 = 13.0;
/// The mark (`class`) of a line drawn straight because no clear route exists.
const UNROUTED: &str = "unrouted";
/// The radius of a line's corners. A corner's curve lies inside the corner, at most a quarter of this from its legs, so a
/// route clear by `CLEAR` stays clear when drawn.
const CORNER: f64 = 6.0;
/// What one bend costs, in pixels of length, when two clear routes are compared.
const BEND: f64 = 40.0;
/// A line into a box comes down from this far above the box's top.
const APPROACH: f64 = 10.0;
/// The middle of the tightest gap between two rows (pills, 12 px): the approach and the gap row used where `APPROACH` and
/// `GUTTER` would run too near the row above.
const TIGHT: f64 = 6.0;

/// How far inside the edge that faces his trunk a line from the trunk comes down into a box: past the box's rounded
/// corner and the arrow's half width, and well short of the middle of the box above.
const LAND: f64 = 14.0;
/// The middle of the gap between two rows of cards (`CARD_GAP` of the tree, 26 px): where a line from the trunk turns
/// toward the box below.
const GAP_ROW: f64 = 13.0;

/// A point of a route.
type Pt = (f64, f64);

fn node(tree: &Tree, i: usize) -> Option<&SessionNode> {
    tree.all.get(i)
}

/// The sessions drawn, in draw order.
fn shown(tree: &Tree) -> Vec<&SessionNode> {
    tree.shown.iter().filter_map(|&i| node(tree, i)).collect()
}

/// The children of a session with their indices.
fn kids_of<'a>(
    tree: &'a Tree,
    p: &'a SessionNode,
) -> impl Iterator<Item = (usize, &'a SessionNode)> {
    p.kids
        .iter()
        .filter_map(move |&ki| node(tree, ki).map(|k| (ki, k)))
}

/// How a parent's line to a child is drawn: only a record gives one (R-007 as approved, R-090).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    /// Recorded: the child's starter is the parent. A solid line.
    Started,
    /// Worked out: the child took the parent's job over. A dashed line; the rule is given on demand.
    TookOver,
}

/// The starter of a drawn session, with how it is known; `None` when the data has none for it. A session, not a file
/// (R-091, as the tree places it, `boxes.rs`): where the node stands for a box, its starter is the box's, read from the
/// session's latest file with a state (`WorkBox::starter`), so a session the reader joined over two files has one
/// starter whichever file the node stands at; else the node's own file's state.
fn starter_of<'s>(ctx: &Ctx<'s>, n: &'s SessionNode) -> Option<&'s Known<Starter>> {
    match &n.work {
        Some(w) => Some(&w.starter),
        None => {
            n.x.and_then(|i| ctx.state.sessions.get(i))
                .map(|s| &s.starter)
        }
    }
}

/// Whether a starter's record (a file's id) names `p`'s session: `p`'s own file, or any file the reader joined into
/// the same session (`Session::joined`, R-091). A file joined to nothing names only itself; a join is never guessed.
fn names_session(ctx: &Ctx<'_>, id: &str, p: &SessionNode) -> bool {
    if id == p.id {
        return true;
    }
    let Some(key) = ctx
        .day
        .sessions
        .get(p.session)
        .filter(|s| s.id == p.id)
        .and_then(|s| s.joined.as_deref())
    else {
        return false;
    };
    ctx.day
        .sessions
        .iter()
        .any(|s| s.id == id && s.joined.as_deref() == Some(key))
}

/// Whether he started `n`, recorded: the only way a line comes from him. A starter that is not known gets none.
pub fn started_by_you(ctx: &Ctx<'_>, n: &SessionNode) -> bool {
    matches!(
        starter_of(ctx, n),
        Some(Known::Recorded {
            value: Starter::You,
            ..
        })
    )
}

/// The line from `parent` to `child`: solid for a recorded starter, dashed for a took-over, none for anything not
/// known or for a starter that is another session (the child's tree parent is never taken as the starter). The record
/// is compared by session, not by file: a child whose record names the current file of a session that rolled onto a
/// new file gets its line from that session's box (ts-F5's B1).
pub fn line_kind(ctx: &Ctx<'_>, parent: &SessionNode, child: &SessionNode) -> Option<LineKind> {
    match starter_of(ctx, child)? {
        Known::Recorded {
            value: Starter::Session { id },
            ..
        } if names_session(ctx, id, parent) => Some(LineKind::Started),
        Known::WorkedOut {
            value: Starter::Session { id },
            ..
        } if names_session(ctx, id, parent) => Some(LineKind::TookOver),
        _ => None,
    }
}

/// Lists what a line to `child` says about its starter (C-090): "started by you" (no `from`), "started by A1" or "took
/// over from A1", about `child`, resting on its starter's record. Only a drawn line is stated; a starter that is not
/// known gets no line, so no statement gives it a value.
fn say_line(
    ctx: &Ctx<'_>,
    out: &mut Out,
    from: Option<&SessionNode>,
    child: &SessionNode,
    kind: LineKind,
) {
    let Some(k) = starter_of(ctx, child) else {
        return;
    };
    let by = from.map_or("you", SessionNode::shown);
    let text = match kind {
        LineKind::Started => format!("{} started by {by}", child.shown()),
        LineKind::TookOver => format!("{} took over from {by}", child.shown()),
    };
    out.list
        .say_by_mark(Statement::new(text, Vec::new()).about(child.id.as_str(), k));
}

/// A session box's page key: the act the page reads first (`data-a`).
fn session_key(n: &SessionNode) -> String {
    format!("s:{}", n.tag)
}

/// A box on the picture as the lines see it: its page key and its edges.
#[derive(Debug, Clone, PartialEq)]
struct Obstacle {
    key: String,
    l: f64,
    t: f64,
    r: f64,
    b: f64,
}

impl Obstacle {
    /// Whether the straight piece from `a` to `b` comes nearer than `CLEAR` to this box: the piece's bounds against the
    /// box grown by `CLEAR`. Exact for the level and upright pieces routes are made of; on the safe side for the short
    /// slanted pieces of a sampled curve.
    fn near(&self, a: Pt, b: Pt) -> bool {
        js::min(a.0, b.0) < self.r + CLEAR
            && js::max(a.0, b.0) > self.l - CLEAR
            && js::min(a.1, b.1) < self.b + CLEAR
            && js::max(a.1, b.1) > self.t - CLEAR
    }
}

/// A session's box as `cards::draw_sessions` puts it: a card `w` wide (a pill `pill_w`), centred on `cx`, with the strip
/// for failures not yet seen under a card.
fn session_box(n: &SessionNode) -> Obstacle {
    let w = if n.card || n.pill_w <= 0.0 {
        n.w
    } else {
        n.pill_w
    };
    let strip = if n.card && !n.unseen_fail_names.is_empty() {
        14.0
    } else {
        0.0
    };
    Obstacle {
        key: session_key(n),
        l: n.cx - w / 2.0,
        t: n.y,
        r: n.cx + w / 2.0,
        b: n.y + n.h + strip,
    }
}

/// Every box a line may meet, as drawn: the shown sessions, him, and the hooks (each hook where the wall is drawn as
/// hooks; the block on the first page, where the hooks are one block and are given no place of their own).
fn obstacles(tree: &Tree, wall: &Wall) -> Vec<Obstacle> {
    let mut obs: Vec<Obstacle> = shown(tree).into_iter().map(session_box).collect();
    obs.push(Obstacle {
        key: YOU.to_string(),
        l: tree.x_you - 80.0,
        t: tree.y_you - 26.0,
        r: tree.x_you + 30.0,
        b: tree.y_you + 26.0,
    });
    if wall.on && !wall.compact {
        obs.extend(wall.gates.iter().map(|g| Obstacle {
            key: format!("h:{}", g.id),
            l: g.x,
            t: g.y,
            r: g.x + g.w,
            b: g.y + wall.gh,
        }));
    } else if let Some(b) = &wall.block {
        obs.push(Obstacle {
            key: "hooks".to_string(),
            l: b.x,
            t: b.y,
            r: b.x + b.w,
            b: b.y + b.h,
        });
    }
    obs
}

/// A way a line moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    Down,
    Up,
    Left,
    Right,
}

impl Dir {
    const ALL: [Self; 4] = [Self::Down, Self::Up, Self::Left, Self::Right];

    /// Its place in the search's tables.
    const fn code(self) -> usize {
        match self {
            Self::Down => 0,
            Self::Up => 1,
            Self::Left => 2,
            Self::Right => 3,
        }
    }

    /// The way straight back.
    const fn back(self) -> Self {
        match self {
            Self::Down => Self::Up,
            Self::Up => Self::Down,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    /// The way a level or upright piece runs from `a` to `b`; `None` for a point or a slant.
    fn of(a: Pt, b: Pt) -> Option<Self> {
        if js::feq(a.0, b.0) && b.1 > a.1 {
            Some(Self::Down)
        } else if js::feq(a.0, b.0) && b.1 < a.1 {
            Some(Self::Up)
        } else if js::feq(a.1, b.1) && b.0 > a.0 {
            Some(Self::Right)
        } else if js::feq(a.1, b.1) && b.0 < a.0 {
            Some(Self::Left)
        } else {
            None
        }
    }
}

/// Where a routed line arrives.
#[derive(Debug, Clone, Copy)]
enum Arrive {
    /// At this point, moving this way (into the box just past it).
    At(Pt, Dir),
    /// Anywhere on this row (the top of the hooks' wall), coming down onto it.
    Row(f64),
}

impl Arrive {
    /// The way the line moves on its last piece.
    const fn into(self) -> Dir {
        match self {
            Self::At(_, d) => d,
            Self::Row(_) => Dir::Down,
        }
    }
}

/// How a line is routed: from `start`, leaving it `leave`, into `arrive`; `plain` holds the designed shapes in the order
/// preferred, `rows` the rows the router may also run along (the bus under him, the approach rows above a box).
struct Way {
    start: Pt,
    leave: Dir,
    arrive: Arrive,
    plain: Vec<Vec<Pt>>,
    rows: Vec<f64>,
}

/// The designed shapes of a line from `s` down into `t`: down, across on one of `rows` (those between the two, in the
/// order given), down; one straight piece where the two are in line.
fn down_plain(s: Pt, t: Pt, rows: &[f64]) -> Vec<Vec<Pt>> {
    rows.iter()
        .filter(|&&ry| ry >= s.1 && ry <= t.1)
        .map(|&ry| tidy(&[s, (s.0, ry), (t.0, ry), t]))
        .collect()
}

/// The way of a line from `s` (the bottom of a box, or him) down into the top of a box at `t`.
fn down_way(s: Pt, t: Pt, rows: Vec<f64>) -> Way {
    Way {
        start: s,
        leave: Dir::Down,
        arrive: Arrive::At(t, Dir::Down),
        plain: down_plain(s, t, &rows),
        rows,
    }
}

/// The way of a line from him down his trunk (from `s`, under him) into the top of `n`, which hangs beside the trunk
/// ([`Tree::trunk`]): down the trunk to the middle of the gap above `n`, across to `LAND` inside the edge of `n` that
/// faces the trunk, and down into its top. Every turn stays in the trunk's channel or that gap, so the line never comes
/// down under the body of the box above `n` (his point 10: an arrow out of the middle of a box's underside reads as
/// started by that box).
fn trunk_way(s: Pt, n: &SessionNode) -> Way {
    let b = session_box(n);
    let x = if n.cx < s.0 { b.r - LAND } else { b.l + LAND };
    down_way(s, (x, n.y - 2.0), vec![n.y - GAP_ROW, n.y - APPROACH])
}

/// A routed line: its points, and whether it keeps clear of every box it does not join (`false`: drawn straight because
/// no clear route exists).
#[derive(Debug, Clone)]
struct Route {
    pts: Vec<Pt>,
    clear: bool,
}

/// A coordinate list of the grid: finite, sorted, each value once.
fn axis(mut v: Vec<f64>) -> Vec<f64> {
    v.retain(|c| c.is_finite());
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| js::feq(*a, *b));
    v
}

/// The index range of the sorted `v` that lies strictly between `a` and `b`.
fn inside(v: &[f64], a: f64, b: f64) -> std::ops::Range<usize> {
    v.partition_point(|&c| c <= a)..v.partition_point(|&c| c < b)
}

/// Whether the grid piece from (`ix`, `iy`) to its next point (level: (`ix` + 1, `iy`); else (`ix`, `iy` + 1)) lies on
/// the ray that leaves `p` going `d`.
fn on_ray(level: bool, ix: usize, iy: usize, p: (usize, usize), d: Dir) -> bool {
    match (level, d) {
        (true, Dir::Right) => iy == p.1 && ix >= p.0,
        (true, Dir::Left) => iy == p.1 && ix < p.0,
        (false, Dir::Down) => ix == p.0 && iy >= p.1,
        (false, Dir::Up) => ix == p.0 && iy < p.1,
        _ => false,
    }
}

/// A point of the grid with the way the route moved to reach it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cell {
    ix: usize,
    iy: usize,
    d: Dir,
}

/// A cell waiting in the search: the cheapest comes out first, ties by the cell, so the same input gives the same route.
#[derive(Debug, Clone, Copy)]
struct Open {
    cost: f64,
    cell: Cell,
}

impl Open {
    const fn key(&self) -> (usize, usize, usize) {
        (self.cell.iy, self.cell.ix, self.cell.d.code())
    }
}

impl Ord for Open {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| other.key().cmp(&self.key()))
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Open {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Open {}

/// The orthogonal visibility grid of one route (Wybrow, Marriott and Stuckey 2009, as libavoid builds it): the level and
/// upright lines through every box's edges grown by `PAD`, the way's rows and the route's two ends. A piece between two
/// neighbouring grid points is shut where it comes nearer than `CLEAR` to a box; the box the route leaves is excused on
/// the ray from its start the way it leaves, the box it goes into on the ray into its end.
struct Grid {
    xs: Vec<f64>,
    ys: Vec<f64>,
    /// At `iy * xs.len() + ix`: the piece from (ix, iy) to (ix + 1, iy) is shut.
    shut_h: Vec<bool>,
    /// At `iy * xs.len() + ix`: the piece from (ix, iy) to (ix, iy + 1) is shut.
    shut_v: Vec<bool>,
}

impl Grid {
    /// The open grid of a route from `way.start` to `end` (`end.0` not a number when the line arrives on a row).
    fn new(obs: &[Obstacle], way: &Way, end: Pt) -> Self {
        let mut xs = vec![way.start.0, end.0];
        let mut ys = vec![way.start.1, end.1];
        ys.extend(&way.rows);
        for o in obs {
            xs.extend([o.l - PAD, o.r + PAD]);
            ys.extend([o.t - PAD, o.b + PAD]);
        }
        let (xs, ys) = (axis(xs), axis(ys));
        let n = xs.len().saturating_mul(ys.len());
        Self {
            xs,
            ys,
            shut_h: vec![false; n],
            shut_v: vec![false; n],
        }
    }

    /// The index of `c` in the coordinate list `v`.
    fn at(v: &[f64], c: f64) -> Option<usize> {
        v.iter().position(|&q| js::feq(q, c))
    }

    fn slot(&self, ix: usize, iy: usize) -> Option<usize> {
        iy.checked_mul(self.xs.len())?.checked_add(ix)
    }

    fn state(&self, c: Cell) -> Option<usize> {
        self.slot(c.ix, c.iy)?
            .checked_mul(4)?
            .checked_add(c.d.code())
    }

    fn pt(&self, ix: usize, iy: usize) -> Option<Pt> {
        Some((*self.xs.get(ix)?, *self.ys.get(iy)?))
    }

    /// Shuts every piece that comes nearer than `CLEAR` to `o` (the piece's bounds against the box grown by `CLEAR`, as
    /// `Obstacle::near`), except the pieces `spare` names.
    fn shut(&mut self, o: &Obstacle, spare: impl Fn(bool, usize, usize) -> bool) {
        let cols = inside(&self.xs, o.l - CLEAR, o.r + CLEAR);
        let rows = inside(&self.ys, o.t - CLEAR, o.b + CLEAR);
        let last_x = self.xs.len().saturating_sub(1);
        let last_y = self.ys.len().saturating_sub(1);
        for iy in rows.clone() {
            for ix in cols.start.saturating_sub(1)..cols.end.min(last_x) {
                let k = self.slot(ix, iy).filter(|_| !spare(true, ix, iy));
                if let Some(f) = k.and_then(|k| self.shut_h.get_mut(k)) {
                    *f = true;
                }
            }
        }
        for ix in cols {
            for iy in rows.start.saturating_sub(1)..rows.end.min(last_y) {
                let k = self.slot(ix, iy).filter(|_| !spare(false, ix, iy));
                if let Some(f) = k.and_then(|k| self.shut_v.get_mut(k)) {
                    *f = true;
                }
            }
        }
    }

    /// The cell one step from `c` going `d`, where the piece between is open.
    fn next(&self, c: Cell, d: Dir) -> Option<Cell> {
        let (ix, iy) = (c.ix, c.iy);
        let (jx, jy, level, k) = match d {
            Dir::Down => (ix, iy.checked_add(1)?, false, self.slot(ix, iy)?),
            Dir::Up => {
                let jy = iy.checked_sub(1)?;
                (ix, jy, false, self.slot(ix, jy)?)
            }
            Dir::Right => (ix.checked_add(1)?, iy, true, self.slot(ix, iy)?),
            Dir::Left => {
                let jx = ix.checked_sub(1)?;
                (jx, iy, true, self.slot(jx, iy)?)
            }
        };
        self.pt(jx, jy)?;
        let shut = if level {
            self.shut_h.get(k)?
        } else {
            self.shut_v.get(k)?
        };
        (!shut).then_some(Cell { ix: jx, iy: jy, d })
    }

    /// The cheapest route over open pieces from `from` to a cell `goal` accepts (Dijkstra): its length plus `BEND` for
    /// each turn; a route never turns straight back.
    fn shortest(&self, from: Cell, goal: impl Fn(Cell) -> bool) -> Option<Vec<Pt>> {
        let n = self.shut_h.len().checked_mul(4)?;
        let mut dist = vec![f64::INFINITY; n];
        let mut prev: Vec<Option<Cell>> = vec![None; n];
        *dist.get_mut(self.state(from)?)? = 0.0;
        let mut open = BinaryHeap::from([Open {
            cost: 0.0,
            cell: from,
        }]);
        while let Some(Open { cost, cell }) = open.pop() {
            if dist.get(self.state(cell)?).is_some_and(|&d| cost > d) {
                continue;
            }
            if goal(cell) {
                return self.trace(&prev, cell);
            }
            let here = self.pt(cell.ix, cell.iy)?;
            for d in Dir::ALL.into_iter().filter(|&d| d != cell.d.back()) {
                let Some(next) = self.next(cell, d) else {
                    continue;
                };
                let turn = if d == cell.d { 0.0 } else { BEND };
                let c = cost + span(here, self.pt(next.ix, next.iy)?) + turn;
                let j = self.state(next)?;
                if dist.get(j).is_some_and(|&old| c < old) {
                    if let Some(x) = dist.get_mut(j) {
                        *x = c;
                    }
                    if let Some(x) = prev.get_mut(j) {
                        *x = Some(cell);
                    }
                    open.push(Open {
                        cost: c,
                        cell: next,
                    });
                }
            }
        }
        None
    }

    /// The points of the route that ends at `end`, back along `prev` to the start.
    fn trace(&self, prev: &[Option<Cell>], end: Cell) -> Option<Vec<Pt>> {
        let mut pts = vec![self.pt(end.ix, end.iy)?];
        let mut cur = end;
        while let Some(p) = prev.get(self.state(cur)?).copied().flatten() {
            pts.push(self.pt(p.ix, p.iy)?);
            cur = p;
        }
        pts.reverse();
        Some(tidy(&pts))
    }
}

/// The router of one picture: its boxes.
struct Router {
    obs: Vec<Obstacle>,
}

impl Router {
    fn new(tree: &Tree, wall: &Wall) -> Self {
        Self {
            obs: obstacles(tree, wall),
        }
    }

    /// Whether the points keep clear of every box but the two they join (the hook's curve).
    fn clear(&self, pts: &[Pt], ends: [&str; 2]) -> bool {
        self.obs
            .iter()
            .filter(|o| !ends.contains(&o.key.as_str()))
            .all(|o| {
                pts.windows(2)
                    .all(|w| !matches!(w, [a, b] if o.near(*a, *b)))
            })
    }

    /// The rule a route keeps: it comes onto a row going down, and every piece keeps clear of every box; the box it
    /// leaves is excused only on a first piece that leaves it the way it leaves, the box it goes into only on a last
    /// piece that comes into it the way it arrives.
    fn holds(&self, pts: &[Pt], way: &Way, ends: [&str; 2]) -> bool {
        let [from, to] = ends;
        let into = way.arrive.into();
        let last = pts.len().saturating_sub(2);
        let lands = matches!(pts, [.., a, b] if Dir::of(*a, *b) == Some(into));
        if pts.len() < 2 || matches!(way.arrive, Arrive::Row(_)) && !lands {
            return false;
        }
        pts.windows(2).enumerate().all(|(i, w)| {
            let [a, b] = w else {
                return true;
            };
            let d = Dir::of(*a, *b);
            let leaves = i == 0 && d == Some(way.leave);
            let enters = i == last && d == Some(into);
            self.obs
                .iter()
                .all(|o| leaves && o.key == from || enters && o.key == to || !o.near(*a, *b))
        })
    }

    /// The same boxes with the band `UNDER` under each box the line does not join added to the box: a line that runs
    /// there, or turns there into the box below, reads as started by the box above it (his point 10, R-090).
    fn banded(&self, ends: [&str; 2]) -> Self {
        let obs = self
            .obs
            .iter()
            .map(|o| {
                let b = if ends.contains(&o.key.as_str()) {
                    o.b
                } else {
                    o.b + UNDER
                };
                Obstacle { b, ..o.clone() }
            })
            .collect();
        Self { obs }
    }

    /// The first designed shape that holds; else the cheapest route on the grid that holds, centred.
    fn found(&self, way: &Way, ends: [&str; 2]) -> Option<Vec<Pt>> {
        if let Some(p) = way.plain.iter().find(|p| self.holds(p, way, ends)) {
            return Some(p.clone());
        }
        self.search(way, ends)
            .filter(|p| self.holds(p, way, ends))
            .map(|p| self.centre(p, way, ends))
    }

    /// The route of one line joining `ends`: a route that keeps out of the band under every box it does not join
    /// ([`Router::banded`]) when one exists, else one that keeps clear of the boxes themselves (each: the first designed
    /// shape that holds, else the cheapest route on the grid, centred); else (no route exists) the straight line from
    /// its start to its end, marked not clear. The layout gives every line from his trunk the room for the first
    /// (`FEED_GAP` of the tree).
    fn route(&self, way: &Way, ends: [&str; 2]) -> Route {
        if let Some(pts) = self
            .banded(ends)
            .found(way, ends)
            .or_else(|| self.found(way, ends))
        {
            return Route { pts, clear: true };
        }
        let end = match way.arrive {
            Arrive::At(t, _) => t,
            Arrive::Row(y) => (way.start.0, y),
        };
        Route {
            pts: vec![way.start, end],
            clear: false,
        }
    }

    /// The cheapest route on the grid of `way`; `None` when no route exists.
    fn search(&self, way: &Way, ends: [&str; 2]) -> Option<Vec<Pt>> {
        let [from, to] = ends;
        let into = way.arrive.into();
        let (end, row) = match way.arrive {
            Arrive::At(t, _) => (t, false),
            Arrive::Row(y) => ((f64::NAN, y), true),
        };
        let mut g = Grid::new(&self.obs, way, end);
        let s = (Grid::at(&g.xs, way.start.0)?, Grid::at(&g.ys, way.start.1)?);
        let gy = Grid::at(&g.ys, end.1)?;
        let gx = if row {
            None
        } else {
            Some(Grid::at(&g.xs, end.0)?)
        };
        for o in &self.obs {
            let (leaves, enters) = (o.key == from, o.key == to);
            g.shut(o, |level, ix, iy| {
                leaves && on_ray(level, ix, iy, s, way.leave)
                    || enters && gx.is_some_and(|gx| on_ray(level, ix, iy, (gx, gy), into.back()))
            });
        }
        let start = Cell {
            ix: s.0,
            iy: s.1,
            d: way.leave,
        };
        let mut pts = g.shortest(start, |c| {
            c.iy == gy && c.d == into && gx.is_none_or(|gx| c.ix == gx)
        })?;
        if let Some(p) = pts.first_mut() {
            *p = way.start;
        }
        if let (false, Some(p)) = (row, pts.last_mut()) {
            *p = end;
        }
        Some(pts)
    }

    /// Moves each inner piece of a route (not the first or the last, which hold its ends) off the box it runs beside: to
    /// `GUTTER` from it, or to the middle of a channel narrower than two gutters, where the route still holds (the
    /// centring step of libavoid's nudging).
    fn centre(&self, mut pts: Vec<Pt>, way: &Way, ends: [&str; 2]) -> Vec<Pt> {
        for k in 1..pts.len().saturating_sub(2) {
            let (Some(&a), Some(&b)) = (pts.get(k), pts.get(k.saturating_add(1))) else {
                continue;
            };
            let upright = js::feq(a.0, b.0);
            let (at, lo_span, hi_span) = if upright {
                (a.0, js::min(a.1, b.1), js::max(a.1, b.1))
            } else {
                (a.1, js::min(a.0, b.0), js::max(a.0, b.0))
            };
            let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
            for o in &self.obs {
                let (along_lo, along_hi, side_lo, side_hi) = if upright {
                    (o.t, o.b, o.l, o.r)
                } else {
                    (o.l, o.r, o.t, o.b)
                };
                if along_lo - CLEAR >= hi_span || along_hi + CLEAR <= lo_span {
                    continue;
                }
                if side_hi <= at {
                    lo = js::max(lo, side_hi);
                } else if side_lo >= at {
                    hi = js::min(hi, side_lo);
                }
            }
            let want = if hi - lo <= 2.0 * GUTTER {
                (lo + hi) / 2.0
            } else if at - lo < GUTTER {
                lo + GUTTER
            } else if hi - at < GUTTER {
                hi - GUTTER
            } else {
                at
            };
            if js::feq(want, at) || !want.is_finite() {
                continue;
            }
            let mut moved = pts.clone();
            for p in moved.iter_mut().skip(k).take(2) {
                if upright {
                    p.0 = want;
                } else {
                    p.1 = want;
                }
            }
            if self.holds(&moved, way, ends) {
                pts = moved;
            }
        }
        tidy(&pts)
    }
}

fn same(a: Pt, b: Pt) -> bool {
    js::feq(a.0, b.0) && js::feq(a.1, b.1)
}

/// Drops repeated points and the middle one of three on one level or upright line.
fn tidy(pts: &[Pt]) -> Vec<Pt> {
    let mut out: Vec<Pt> = Vec::with_capacity(pts.len());
    for &p in pts {
        if out.last().is_some_and(|&q| same(p, q)) {
            continue;
        }
        let straight = matches!(out.as_slice(), [.., a, b]
            if (js::feq(a.0, b.0) && js::feq(b.0, p.0)) || (js::feq(a.1, b.1) && js::feq(b.1, p.1)));
        if straight {
            out.pop();
        }
        out.push(p);
    }
    out
}

/// The length of a level or upright piece.
fn span(a: Pt, b: Pt) -> f64 {
    (b.0 - a.0).abs() + (b.1 - a.1).abs()
}

/// The point `r` along the piece from `from` towards `to`.
fn toward(from: Pt, to: Pt, r: f64) -> Pt {
    let len = span(from, to);
    if len <= 0.0 {
        return from;
    }
    (
        from.0 + (to.0 - from.0) * r / len,
        from.1 + (to.1 - from.1) * r / len,
    )
}

/// The command that draws a straight piece from `from` to `to`.
fn step(from: Pt, to: Pt) -> Seg {
    if js::feq(from.1, to.1) {
        Seg::H(to.0)
    } else if js::feq(from.0, to.0) {
        Seg::V(to.1)
    } else {
        Seg::L(to.0, to.1)
    }
}

/// A route drawn with rounded corners (`CORNER`).
fn rounded(pts: &[Pt]) -> Vec<Seg> {
    let Some(&first) = pts.first() else {
        return Vec::new();
    };
    let mut d = vec![Seg::M(first.0, first.1)];
    let mut cur = first;
    for w in pts.windows(3) {
        let &[a, c, b] = w else {
            continue;
        };
        let r = js::min(CORNER, js::min(span(a, c), span(c, b)) / 2.0);
        let (before, after) = (toward(c, a, r), toward(c, b, r));
        d.push(step(cur, before));
        d.push(Seg::Q(c.0, c.1, after.0, after.1));
        cur = after;
    }
    if let (true, Some(&last)) = (pts.len() > 1, pts.last()) {
        d.push(step(cur, last));
    }
    d
}

/// The point at `t` on a cubic curve.
fn bezier(p0: Pt, c1: Pt, c2: Pt, p3: Pt, t: f64) -> Pt {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    (
        a * p0.0 + b * c1.0 + c * c2.0 + d * p3.0,
        a * p0.1 + b * c1.1 + c * c2.1 + d * p3.1,
    )
}

/// How a line looks.
#[derive(Debug, Clone, Copy)]
struct Pen {
    stroke: &'static str,
    width: f64,
    dash: Option<&'static str>,
    arrow: bool,
}

/// A starter's line: solid for a recorded start, dashed for a took-over, both with the arrow.
const fn pen(kind: LineKind) -> Pen {
    Pen {
        stroke: colors::LINE,
        width: 2.0,
        dash: match kind {
            LineKind::Started => None,
            LineKind::TookOver => Some(TOOK_OVER_DASH),
        },
        arrow: true,
    }
}

/// One line into the `lines` buffer: its path, its look, the page keys of the two boxes it joins, and the mark
/// `unrouted` when it is drawn straight because no clear route exists (`clear` false).
fn put_line(out: &mut Out, d: &[Seg], pen: Pen, ends: [&str; 2], clear: bool) {
    let before = out.list.layer;
    out.list.set_layer(Layer::Lines);
    let [from, to] = ends;
    let mut attrs = vec![
        (Attr::D, Val::Path(d)),
        (Attr::Fill, Val::Str("none")),
        (Attr::Stroke, Val::Str(pen.stroke)),
        (Attr::StrokeWidth, Val::Num(pen.width)),
    ];
    if let Some(a) = pen.dash {
        attrs.push((Attr::StrokeDasharray, Val::Str(a)));
    }
    if pen.arrow {
        attrs.push((Attr::MarkerEnd, Val::Str(ARROW)));
    }
    if !clear {
        attrs.push((Attr::Class, Val::Str(UNROUTED)));
    }
    attrs.push((Attr::DataFrom, Val::Str(from)));
    attrs.push((Attr::DataTo, Val::Str(to)));
    out.list.open(Tag::Path, &attrs);
    out.list.end();
    out.list.set_layer(before);
}

/// Grows the picture's bounds by a route (an outer gutter lies beside every box).
fn grow(out: &mut Out, pts: &[Pt]) {
    for p in pts {
        out.bb.ext(p.0, p.1, p.0, p.1);
    }
}

/// A starter's line: who it comes from (`None` is him), the session it goes into, and how the start is known.
struct Tie<'n> {
    from: Option<&'n SessionNode>,
    child: &'n SessionNode,
    kind: LineKind,
}

/// Routes and draws one starter's line, and lists what it says. A recorded line is always drawn: with no clear route it
/// is drawn straight and marked.
fn starter_line(ctx: &Ctx<'_>, out: &mut Out, router: &Router, tie: &Tie<'_>, way: &Way) {
    let from = tie.from.map_or_else(|| YOU.to_string(), session_key);
    let to = session_key(tie.child);
    let ends = [from.as_str(), to.as_str()];
    let route = router.route(way, ends);
    put_line(out, &rounded(&route.pts), pen(tie.kind), ends, route.clear);
    grow(out, &route.pts);
    say_line(ctx, out, tie.from, tie.child, tie.kind);
}

/// The lines of the tree (no opened session): from him to each box he started (down the bus into its top, or down his
/// trunk into its top near the trunk when his boxes hang on both sides of it or stand in History's column), and from
/// each box to each shown box it started or that took over from it.
fn plain_lines(ctx: &Ctx<'_>, tree: &Tree, router: &Router, out: &mut Out) {
    let you = (tree.x_you, tree.y_you + 24.0);
    for n in shown(tree).into_iter().filter(|n| started_by_you(ctx, n)) {
        let tie = Tie {
            from: None,
            child: n,
            kind: LineKind::Started,
        };
        let way = match tree.trunk {
            Some(t) => trunk_way((t, you.1), n),
            None => {
                let rows = vec![tree.y_bus, n.y - APPROACH, n.y - TIGHT];
                down_way(you, (n.cx, n.y - 2.0), rows)
            }
        };
        starter_line(ctx, out, router, &tie, &way);
    }
    for p in shown(tree) {
        for (_, k) in kids_of(tree, p) {
            let Some(kind) = line_kind(ctx, p, k) else {
                continue;
            };
            let tie = Tie {
                from: Some(p),
                child: k,
                kind,
            };
            let rows = vec![k.y - APPROACH, k.y - TIGHT];
            let way = down_way((p.cx, p.y + p.h), (k.cx, k.y - 2.0), rows);
            starter_line(ctx, out, router, &tie, &way);
        }
    }
}

/// The chain down to the opened session and the lines to the pills of its children.
fn opened_lines(ctx: &Ctx<'_>, tree: &Tree, router: &Router, foc: &SessionNode, out: &mut Out) {
    let mut start = (tree.x_you, tree.y_you + 24.0);
    let mut prev: Option<&SessionNode> = None;
    let chain = tree
        .anc
        .iter()
        .filter_map(|&i| node(tree, i))
        .chain(std::iter::once(foc));
    for n in chain {
        let kind = match prev {
            None => started_by_you(ctx, n).then_some(LineKind::Started),
            Some(p) => line_kind(ctx, p, n),
        };
        if let Some(kind) = kind {
            let tie = Tie {
                from: prev,
                child: n,
                kind,
            };
            let rows = vec![n.y - APPROACH, n.y - TIGHT];
            let way = down_way(start, (n.cx, n.y - 2.0), rows);
            starter_line(ctx, out, router, &tie, &way);
        }
        start = (n.cx, n.y + n.h);
        prev = Some(n);
    }
    for (_, k) in kids_of(tree, foc) {
        let Some(kind) = line_kind(ctx, foc, k) else {
            continue;
        };
        let yy = k.y + js::min(k.h, 2.0 * PILL_H) / 2.0;
        let x0 = foc.cx + foc.w / 2.0;
        let x1 = k.cx - k.w / 2.0 - 2.0;
        let by = js::min(yy, foc.y + foc.h - 14.0);
        let tie = Tie {
            from: Some(foc),
            child: k,
            kind,
        };
        let way = Way {
            start: (x0, by),
            leave: Dir::Right,
            arrive: Arrive::At((x1, yy), Dir::Right),
            plain: vec![tidy(&[
                (x0, by),
                (x0 + 26.0, by),
                (x0 + 26.0, yy),
                (x1, yy),
            ])],
            rows: Vec::new(),
        };
        starter_line(ctx, out, router, &tie, &way);
    }
}

/// The `you` node: the owner's figure and its name.
fn draw_you(tree: &Tree, out: &mut Out) {
    out.begin_put(&Put {
        key: "you",
        kind: "you",
        x: tree.x_you - 80.0,
        y: tree.y_you - 26.0,
        w: 110.0,
        h: 52.0,
        act: "",
        back: false,
        tip: "",
    });
    let list = &mut out.list;
    list.open(
        Tag::Circle,
        &[
            (Attr::Cx, Val::Num(80.0)),
            (Attr::Cy, Val::Num(26.0)),
            (Attr::R, Val::Num(24.0)),
            (Attr::Fill, Val::Str(colors::INK)),
        ],
    );
    list.end();
    list.open(
        Tag::Circle,
        &[
            (Attr::Cx, Val::Num(80.0)),
            (Attr::Cy, Val::Num(19.0)),
            (Attr::R, Val::Num(7.2)),
            (Attr::Fill, Val::Str("#fff")),
        ],
    );
    list.end();
    let shoulders = [
        Seg::M(67.5, 40.0),
        Seg::RelA(12.5, 11.5, 0.0, 0.0, 1.0, 25.0, 0.0),
        Seg::RelZ,
    ];
    list.open(
        Tag::Path,
        &[
            (Attr::D, Val::Path(&shoulders)),
            (Attr::Fill, Val::Str("#fff")),
        ],
    );
    list.end();
    shapes::text(
        list,
        &TextSpec {
            x: 45.0,
            y: 32.5,
            text: "You",
            size: 19.0,
            weight: 700.0,
            fill: colors::INK,
            anchor: Some("end"),
            halo: false,
        },
    );
    list.end();
}

/// The tree's lines and the `you` node. (Since fp-K1 the tree is never drawn as rails.)
pub fn draw_tree_lines(ctx: &Ctx<'_>, tree: &Tree, wall: &Wall, out: &mut Out) {
    let router = Router::new(tree, wall);
    match tree.focus.and_then(|f| node(tree, f)) {
        None => plain_lines(ctx, tree, &router, out),
        Some(foc) => opened_lines(ctx, tree, &router, foc, out),
    }
    draw_you(tree, out);
}

/// The whole hook line from its stem (which ends on the top of the wall, `y_a`): today's curve onto the hook where it is
/// clear, else a routed line; with the points it passes and whether all of it is clear. `None` only for an empty stem.
fn hook_path(
    router: &Router,
    stem: &Route,
    gate: Pt,
    y_a: f64,
    ends: [&str; 2],
) -> Option<(Vec<Seg>, Vec<Pt>, bool)> {
    let &start = stem.pts.last()?;
    let my = (y_a + gate.1) / 2.0;
    let end = (gate.0, gate.1 - 3.0);
    let (c1, c2) = ((start.0, my + 22.0), (gate.0, my - 22.0));
    let curve: Vec<Pt> = (0..=16_usize)
        .map(|i| bezier(start, c1, c2, end, js::num(i) / 16.0))
        .collect();
    if router.clear(&curve, ends) {
        let mut d = rounded(&stem.pts);
        d.push(Seg::C(c1.0, c1.1, c2.0, c2.1, end.0, end.1));
        let mut pts = stem.pts.clone();
        pts.extend(curve);
        return Some((d, pts, stem.clear));
    }
    let rest = router.route(&down_way(start, end, vec![gate.1 - APPROACH]), ends);
    let mut pts = stem.pts.clone();
    pts.extend_from_slice(rest.pts.get(1..).unwrap_or_default());
    let pts = tidy(&pts);
    Some((rounded(&pts), pts, stem.clear && rest.clear))
}

/// The lines to the hooks, passed first and failed last so failures lie on top. Each runs from the bottom of its
/// session's box (the stem routed round the boxes below, shared by the session's lines) to its hook, in the result's
/// colour, and names both; the stem is no longer a grey line of its own, which read as "started" (B5).
pub fn draw_hook_lines(ctx: &Ctx<'_>, tree: &Tree, wall: &Wall, out: &mut Out) {
    if !(wall.on && ctx.cfg.level != Level::All) {
        return;
    }
    let router = Router::new(tree, wall);
    let mut hl: Vec<(&SessionNode, &Gate, HookResult)> = Vec::new();
    for &si in &tree.shown {
        for l in wall.lines.iter().filter(|l| l.session == si) {
            if let (Some(n), Some(g)) = (node(tree, si), wall.gates.get(l.gate)) {
                hl.push((n, g, l.result));
            }
        }
    }
    hl.sort_by_key(|&(_, _, r)| r);
    let mut stems: Vec<(String, Route)> = Vec::new();
    for (n, g, result) in hl {
        let gx = js::r1(g.x + g.w / 2.0);
        let gy = g.y;
        let (from, to) = (session_key(n), format!("h:{}", g.id));
        let ends = [from.as_str(), to.as_str()];
        let stem = match stems.iter().find(|(k, _)| *k == from) {
            Some((_, s)) => s.clone(),
            None => {
                let s0 = (n.cx, n.y + n.h);
                let way = Way {
                    start: s0,
                    leave: Dir::Down,
                    arrive: Arrive::Row(wall.y_a),
                    plain: vec![tidy(&[s0, (s0.0, wall.y_a)])],
                    rows: Vec::new(),
                };
                let s = router.route(&way, ends);
                stems.push((from.clone(), s.clone()));
                s
            }
        };
        let Some((d, pts, clear)) = hook_path(&router, &stem, (gx, gy), wall.y_a, ends) else {
            continue;
        };
        let (col, sw) = match result {
            HookResult::Failed => (colors::FAIL, 3.2),
            HookResult::Refused => (colors::REF, 2.4),
            HookResult::Passed => (colors::PASS, 1.8),
        };
        let look = Pen {
            stroke: col,
            width: sw,
            dash: None,
            arrow: false,
        };
        put_line(out, &d, look, ends, clear);
        grow(out, &pts);
        let before = out.list.layer;
        out.list.set_layer(Layer::Lines);
        match result {
            HookResult::Failed => {
                shapes::tri(&mut out.list, gx, gy - 7.0, 6.0, colors::FAIL, None);
            }
            HookResult::Refused => shapes::dia(&mut out.list, gx, gy - 7.0, 6.0, colors::REF),
            HookResult::Passed => {
                out.list.open(
                    Tag::Circle,
                    &[
                        (Attr::Cx, Val::Num(gx)),
                        (Attr::Cy, Val::Num(gy - 5.0)),
                        (Attr::R, Val::Num(3.8)),
                        (Attr::Fill, Val::Str(colors::PASS)),
                    ],
                );
                out.list.end();
            }
        }
        out.list.set_layer(before);
    }
}

/// A wait is not a line (R-007 as changed, B5: the dashed line from a waiting box back to him ran through other boxes,
/// crossed his name and read as a took-over). A waiting box shows the one accent (`cards`) and the header its count, so
/// the lines draw nothing for it and list nothing; the frame's order in `layout_picture_with` still calls this step.
pub fn draw_waiting(_ctx: &Ctx<'_>, _tree: &Tree, _out: &mut Out) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::draw::{Decoded, Element, Layer};
    use crate::layout::input::{Config, Day, FileFacts, SessionState, State};
    use crate::layout::text::ApproxMeasure;
    use crate::layout::wall::{Gate, HookLine, HookResult, Wall};
    use truth::{Place, Rule, Status, Why};

    type P = (f64, f64);

    fn recorded<T>(value: T) -> Known<T> {
        Known::recorded(
            value,
            Place::SessionLine {
                file: "a.jsonl".to_string(),
                line: 1,
            },
        )
    }

    fn node(id: &str, x: usize, cx: f64, y: f64) -> SessionNode {
        SessionNode {
            id: id.to_string(),
            tag: id.to_uppercase(),
            x: Some(x),
            card: true,
            w: 232.0,
            h: 80.0,
            cx,
            y,
            ..SessionNode::default()
        }
    }

    fn sess(id: &str, starter: Known<Starter>) -> SessionState {
        SessionState {
            id: id.to_string(),
            starter,
            ..SessionState::default()
        }
    }

    fn you() -> Known<Starter> {
        recorded(Starter::You)
    }

    fn by(id: &str) -> Known<Starter> {
        recorded(Starter::Session { id: id.to_string() })
    }

    /// Runs `f` with a context on `state` at `level`.
    fn with_ctx<R>(state: &State, level: Level, f: impl FnOnce(&Ctx<'_>) -> R) -> R {
        let (day, files, measure) = (Day::default(), FileFacts::default(), ApproxMeasure);
        let cfg = Config {
            level,
            ..Config::default()
        };
        let ctx = Ctx {
            day: &day,
            state,
            cfg: &cfg,
            files: &files,
            measure: &measure,
        };
        f(&ctx)
    }

    /// A parent `p` he started, with the children `a` (recorded), `b` (took over), `c` (not known) and `d` (another
    /// session's starter).
    fn fixture() -> (State, Tree) {
        let state = State {
            sessions: vec![
                sess("p", you()),
                sess("a", by("p")),
                sess(
                    "b",
                    Known::worked_out(
                        Starter::Session {
                            id: "p".to_string(),
                        },
                        Rule::NamesTheSessionItFollows,
                    ),
                ),
                sess("c", Known::not_known(Why::NoStarterRecord)),
                sess("d", by("zzz")),
            ],
            ..State::default()
        };
        let mut p = node("p", 0, 400.0, 100.0);
        p.kids = vec![1, 2, 3, 4];
        let mut all = vec![p];
        all.extend([
            node("a", 1, 100.0, 300.0),
            node("b", 2, 300.0, 300.0),
            node("c", 3, 500.0, 300.0),
            node("d", 4, 700.0, 300.0),
        ]);
        let tree = Tree {
            shown: (0..all.len()).collect(),
            all,
            x_you: 400.0,
            y_you: 20.0,
            y_bus: 70.0,
            ..Tree::default()
        };
        (state, tree)
    }

    /// A picture from boxes `(id, centre x, top, starter, waits for him)`: cards 232 x 80 in rows 26 apart, him at 0.
    fn shape(bs: &[(&str, f64, f64, Known<Starter>, bool)]) -> (State, Tree) {
        let mut sessions = Vec::new();
        let mut all: Vec<SessionNode> = Vec::new();
        for (i, (id, cx, y, starter, waits)) in bs.iter().enumerate() {
            let mut s = sess(id, starter.clone());
            if *waits {
                s.status = recorded(Status::WaitsForYou);
            }
            sessions.push(s);
            all.push(node(id, i, *cx, *y));
        }
        for (i, (_, _, _, starter, _)) in bs.iter().enumerate() {
            let Known::Recorded {
                value: Starter::Session { id },
                ..
            } = starter
            else {
                continue;
            };
            let Some(pi) = bs.iter().position(|b| b.0 == id.as_str()) else {
                continue;
            };
            if let Some(p) = all.get_mut(pi) {
                p.kids.push(i);
            }
            if let Some(k) = all.get_mut(i) {
                k.parent = Some(pi);
            }
        }
        let tree_l = all
            .iter()
            .map(|n| n.cx - n.w / 2.0)
            .fold(f64::INFINITY, f64::min);
        let tree_bottom = all
            .iter()
            .map(|n| n.y + n.h)
            .fold(f64::NEG_INFINITY, f64::max);
        let tree = Tree {
            shown: (0..all.len()).collect(),
            all,
            x_you: 0.0,
            y_you: 20.0,
            y_bus: 70.0,
            tree_l,
            tree_bottom,
            ..Tree::default()
        };
        (
            State {
                sessions,
                ..State::default()
            },
            tree,
        )
    }

    /// B5's first page: RMTA, FPCA, TTSF and CPFT wait for him, TTSF under RMTA and CPFT under FPCA.
    fn first_page() -> (State, Tree) {
        shape(&[
            ("rmta", -258.0, 100.0, you(), true),
            ("fpca", 0.0, 100.0, you(), true),
            ("mmsa", 258.0, 100.0, you(), false),
            ("ttsf", -258.0, 206.0, you(), true),
            ("cpft", 0.0, 206.0, you(), true),
        ])
    }

    /// B5's Hooks: TTSF's call refused by the Tier hook, ISFT right under TTSF.
    fn hooks_shape() -> (State, Tree, Wall) {
        let (state, tree) = shape(&[
            ("ttsf", 0.0, 100.0, you(), false),
            ("isft", 0.0, 206.0, you(), false),
        ]);
        let wall = Wall {
            on: true,
            gates: vec![Gate {
                id: "tier".to_string(),
                x: -40.0,
                y: 378.0,
                w: 80.0,
                ..Gate::default()
            }],
            lines: vec![HookLine {
                session: 0,
                gate: 0,
                result: HookResult::Refused,
            }],
            y_a: tree.tree_bottom + 8.0,
            y_wall: 378.0,
            gh: 36.0,
            ..Wall::default()
        };
        (state, tree, wall)
    }

    /// A session two rows under the box that started it, with a box he started in the row between.
    fn two_rows_down() -> (State, Tree) {
        shape(&[
            ("p", -258.0, 100.0, you(), false),
            ("b", -258.0, 206.0, you(), false),
            ("k", -258.0, 312.0, by("p"), false),
        ])
    }

    /// The lines of one picture, as `layout_picture_with` draws them.
    fn draw(state: &State, tree: &Tree, wall: &Wall, level: Level) -> Out {
        with_ctx(state, level, |ctx| {
            let mut out = Out::default();
            draw_tree_lines(ctx, tree, wall, &mut out);
            draw_hook_lines(ctx, tree, wall, &mut out);
            draw_waiting(ctx, tree, &mut out);
            out
        })
    }

    /// One drawn line: the ends it names, whether it is dashed, and its pieces (curves sampled).
    struct Drawn {
        from: Option<String>,
        to: Option<String>,
        dashed: bool,
        segs: Vec<(P, P)>,
    }

    fn str_attr<'e>(e: &'e Element, name: &str) -> Option<&'e str> {
        e.attrs
            .iter()
            .find(|(k, _)| k == name)
            .and_then(|(_, v)| match v {
                Decoded::Str(s) => Some(s.as_str()),
                _ => None,
            })
    }

    fn cubic(p: [P; 4], t: f64) -> P {
        let [a, b, c, d] = p;
        let u = 1.0 - t;
        let (wa, wb, wc, wd) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        (
            wa * a.0 + wb * b.0 + wc * c.0 + wd * d.0,
            wa * a.1 + wb * b.1 + wc * c.1 + wd * d.1,
        )
    }

    fn segments(d: &[(char, Vec<f64>)]) -> Vec<(P, P)> {
        let mut out = Vec::new();
        let mut cur: P = (0.0, 0.0);
        for (c, a) in d {
            let next: Vec<P> = match (*c, a.as_slice()) {
                ('M', &[x, y]) => {
                    cur = (x, y);
                    Vec::new()
                }
                ('L', &[x, y]) => vec![(x, y)],
                ('H', &[x]) => vec![(x, cur.1)],
                ('V', &[y]) => vec![(cur.0, y)],
                ('Q', &[qx, qy, x, y]) => (1..=8_u8)
                    .map(|i| {
                        let t = f64::from(i) / 8.0;
                        let u = 1.0 - t;
                        (
                            u * u * cur.0 + 2.0 * u * t * qx + t * t * x,
                            u * u * cur.1 + 2.0 * u * t * qy + t * t * y,
                        )
                    })
                    .collect(),
                ('C', &[ax, ay, bx, b_y, x, y]) => (1..=16_u8)
                    .map(|i| cubic([cur, (ax, ay), (bx, b_y), (x, y)], f64::from(i) / 16.0))
                    .collect(),
                _ => Vec::new(),
            };
            for p in next {
                out.push((cur, p));
                cur = p;
            }
        }
        out
    }

    /// The stroked lines of the lines buffer (end marks are filled and are not lines).
    fn drawn(out: &Out) -> Result<Vec<Drawn>, String> {
        let els = out
            .list
            .decode(Layer::Lines)
            .map_err(|e| format!("{e:?}"))?;
        Ok(els
            .iter()
            .filter(|e| e.tag == "path" && str_attr(e, "fill") == Some("none"))
            .map(|e| Drawn {
                from: str_attr(e, "data-from").map(str::to_string),
                to: str_attr(e, "data-to").map(str::to_string),
                dashed: e.attrs.iter().any(|(k, _)| k == "stroke-dasharray"),
                segs: e
                    .attrs
                    .iter()
                    .find_map(|(k, v)| match v {
                        Decoded::Path(p) if k == "d" => Some(segments(p)),
                        _ => None,
                    })
                    .unwrap_or_default(),
            })
            .collect())
    }

    /// The boxes of a picture by their page keys: the sessions, him, the hooks drawn.
    fn rects(tree: &Tree, wall: &Wall) -> Vec<(String, [f64; 4])> {
        let mut r: Vec<(String, [f64; 4])> = tree
            .all
            .iter()
            .map(|n| {
                (
                    format!("s:{}", n.tag),
                    [n.cx - n.w / 2.0, n.y, n.cx + n.w / 2.0, n.y + n.h],
                )
            })
            .collect();
        r.push((
            "you".to_string(),
            [
                tree.x_you - 80.0,
                tree.y_you - 26.0,
                tree.x_you + 30.0,
                tree.y_you + 26.0,
            ],
        ));
        if wall.on {
            r.extend(
                wall.gates
                    .iter()
                    .map(|g| (format!("h:{}", g.id), [g.x, g.y, g.x + g.w, g.y + wall.gh])),
            );
        }
        r
    }

    /// Whether the piece passes through the inside of the box (a touch of its edge is not a crossing).
    fn crosses((a, b): (P, P), r: [f64; 4]) -> bool {
        let [l, t, rr, bb] = r;
        let (l, t, rr, bb) = (l + 1.0, t + 1.0, rr - 1.0, bb - 1.0);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        for (p, q) in [
            (-dx, a.0 - l),
            (dx, rr - a.0),
            (-dy, a.1 - t),
            (dy, bb - a.1),
        ] {
            if p.abs() < 1e-9 {
                if q < 0.0 {
                    return false;
                }
            } else if p < 0.0 {
                lo = lo.max(q / p);
            } else {
                hi = hi.min(q / p);
            }
        }
        lo < hi
    }

    fn gap(p: P, r: [f64; 4]) -> f64 {
        let [l, t, rr, bb] = r;
        let dx = (l - p.0).max(0.0).max(p.0 - rr);
        let dy = (t - p.1).max(0.0).max(p.1 - bb);
        dx.hypot(dy)
    }

    /// What breaks the lines rule on one picture: a line through a box it does not join, an end that names no box, or
    /// an end more than 3.5 px from the box it names (an arrow stops 2 px above a box, a hook line 3 px above its hook).
    fn faults(out: &Out, tree: &Tree, wall: &Wall) -> Result<Vec<String>, String> {
        let rs = rects(tree, wall);
        let mut bad = Vec::new();
        for (i, l) in drawn(out)?.iter().enumerate() {
            let who = format!(
                "line {i} ({} to {})",
                l.from.as_deref().unwrap_or("?"),
                l.to.as_deref().unwrap_or("?")
            );
            for (k, r) in &rs {
                if [l.from.as_deref(), l.to.as_deref()].contains(&Some(k.as_str())) {
                    continue;
                }
                if l.segs.iter().any(|s| crosses(*s, *r)) {
                    bad.push(format!("{who} crosses {k}"));
                }
            }
            let (Some(a), Some(z)) = (l.segs.first().map(|s| s.0), l.segs.last().map(|s| s.1))
            else {
                bad.push(format!("{who} is empty"));
                continue;
            };
            for (end, at) in [(&l.from, a), (&l.to, z)] {
                match end.as_deref().and_then(|k| rs.iter().find(|(q, _)| q == k)) {
                    None => bad.push(format!("{who} names no box at {at:?}")),
                    Some((k, r)) if gap(at, *r) > 3.5 => {
                        bad.push(format!("{who} ends {:.1} px from {k}", gap(at, *r)));
                    }
                    Some(_) => {}
                }
            }
        }
        Ok(bad)
    }

    #[test]
    fn a_line_comes_only_from_a_record() {
        let (state, tree) = fixture();
        with_ctx(&state, Level::All, |ctx| {
            let [p, rest @ ..] = tree.all.as_slice() else {
                return;
            };
            assert!(started_by_you(ctx, p));
            let kinds: Vec<Option<LineKind>> = rest.iter().map(|k| line_kind(ctx, p, k)).collect();
            assert_eq!(
                kinds,
                vec![
                    Some(LineKind::Started),
                    Some(LineKind::TookOver),
                    None,
                    None
                ]
            );
            assert!(rest.iter().all(|k| !started_by_you(ctx, k)));
        });
    }

    #[test]
    fn a_session_the_state_does_not_carry_has_no_line() {
        let (mut state, tree) = fixture();
        state.sessions.clear();
        with_ctx(&state, Level::All, |ctx| {
            let [p, a, ..] = tree.all.as_slice() else {
                return;
            };
            assert!(!started_by_you(ctx, p));
            assert_eq!(line_kind(ctx, p, a), None);
        });
    }

    #[test]
    fn the_drawn_tree_has_one_solid_one_dashed_and_no_line_for_the_rest() -> Result<(), String> {
        let (state, tree) = fixture();
        let lines = drawn(&draw(&state, &tree, &Wall::default(), Level::All))?;
        let dashed = lines.iter().filter(|l| l.dashed).count();
        // him to p, p to a (solid), p to b (dashed): nothing for c (not known) or d (its starter not on show).
        assert_eq!((lines.len(), dashed), (3, 1));
        Ok(())
    }

    #[test]
    fn every_line_drawn_is_listed_about_its_child_and_no_line_gives_a_guess() {
        let (state, tree) = fixture();
        let out = draw(&state, &tree, &Wall::default(), Level::All);
        let said: Vec<_> = out
            .list
            .statements()
            .iter()
            .map(|s| {
                let a = s.topic();
                (
                    a.map(truth::About::session),
                    a.map(truth::About::fact),
                    a.and_then(truth::About::value),
                    s.mark,
                )
            })
            .collect();
        let (st, rec, wo) = (
            truth::Fact::Starter,
            truth::Basis::Recorded,
            truth::Basis::WorkedOut,
        );
        assert_eq!(
            said,
            vec![
                (Some("p"), Some(st), Some("you"), rec),
                (Some("a"), Some(st), Some("p"), rec),
                (Some("b"), Some(st), Some("p"), wo),
            ],
            "p from him, a started by p, b took over from p; nothing about c (not known) or d (not on show)"
        );
    }

    #[test]
    fn b5_no_line_crosses_a_box_it_does_not_join_on_the_first_page() -> Result<(), String> {
        let (state, tree) = first_page();
        let out = draw(&state, &tree, &Wall::default(), Level::All);
        assert_eq!(faults(&out, &tree, &Wall::default())?, Vec::<String>::new());
        Ok(())
    }

    #[test]
    fn b5_no_line_goes_back_to_him_from_a_waiting_box() -> Result<(), String> {
        let (state, tree) = first_page();
        let out = draw(&state, &tree, &Wall::default(), Level::All);
        let him = [-80.0, -6.0, 30.0, 46.0];
        let back = drawn(&out)?
            .iter()
            .filter(|l| l.dashed || l.segs.last().is_some_and(|s| gap(s.1, him) <= 3.5))
            .count();
        assert_eq!(back, 0, "no dashed line, and no line ends on him");
        Ok(())
    }

    #[test]
    fn b5_a_hook_line_goes_round_the_box_under_its_session() -> Result<(), String> {
        let (state, tree, wall) = hooks_shape();
        let out = draw(&state, &tree, &wall, Level::Hooks);
        assert_eq!(faults(&out, &tree, &wall)?, Vec::<String>::new());
        Ok(())
    }

    #[test]
    fn a_hook_line_runs_from_its_session_to_its_hook() -> Result<(), String> {
        let (state, tree, wall) = hooks_shape();
        let out = draw(&state, &tree, &wall, Level::Hooks);
        let into_tier: Vec<Option<String>> = drawn(&out)?
            .into_iter()
            .filter(|l| l.to.as_deref() == Some("h:tier"))
            .map(|l| l.from)
            .collect();
        assert_eq!(into_tier, vec![Some("s:TTSF".to_string())]);
        Ok(())
    }

    #[test]
    fn a_line_to_a_session_two_rows_down_goes_round_the_row_between() -> Result<(), String> {
        let (state, tree) = two_rows_down();
        let out = draw(&state, &tree, &Wall::default(), Level::All);
        assert_eq!(faults(&out, &tree, &Wall::default())?, Vec::<String>::new());
        Ok(())
    }

    #[test]
    fn every_line_names_the_two_boxes_it_joins() -> Result<(), String> {
        let (state, tree) = first_page();
        let lines = drawn(&draw(&state, &tree, &Wall::default(), Level::All))?;
        let named = lines
            .iter()
            .filter(|l| l.from.is_some() && l.to.is_some() && l.from != l.to)
            .count();
        assert_eq!(
            (named, lines.len()),
            (5, 5),
            "one line from him into each of the five boxes, each naming both ends"
        );
        Ok(())
    }

    #[test]
    fn roots_in_a_later_row_go_round_the_first_row() -> Result<(), String> {
        let (state, tree) = shape(&[
            ("a", -100.0, 100.0, you(), false),
            ("b", 100.0, 100.0, you(), false),
            ("c", 0.0, 300.0, you(), false),
        ]);
        let out = draw(&state, &tree, &Wall::default(), Level::All);
        assert_eq!(faults(&out, &tree, &Wall::default())?, Vec::<String>::new());
        Ok(())
    }

    /// The lines of a picture that carry the mark `unrouted`.
    fn unrouted(out: &Out) -> Result<usize, String> {
        let els = out
            .list
            .decode(Layer::Lines)
            .map_err(|e| format!("{e:?}"))?;
        Ok(els
            .iter()
            .filter(|e| str_attr(e, "class") == Some(UNROUTED))
            .count())
    }

    #[test]
    fn a_line_to_a_box_above_its_start_goes_down_round_and_into_its_top() -> Result<(), String> {
        let (state, tree) = shape(&[
            ("p", 0.0, 206.0, you(), false),
            ("k", 258.0, 100.0, by("p"), false),
        ]);
        let out = draw(&state, &tree, &Wall::default(), Level::All);
        let bad = faults(&out, &tree, &Wall::default())?;
        assert_eq!((bad, unrouted(&out)?), (Vec::<String>::new(), 0));
        Ok(())
    }

    #[test]
    fn a_line_whose_end_is_boxed_in_is_drawn_straight_and_marked_never_dropped()
    -> Result<(), String> {
        // W sits 3 px above A's top, so nothing can come down into A clear of W; W's starter is not on show.
        let (state, mut tree) = shape(&[
            ("w", 0.0, 17.0, by("zzz"), false),
            ("a", 0.0, 100.0, you(), false),
        ]);
        tree.y_you = -200.0;
        let lines = drawn(&draw(&state, &tree, &Wall::default(), Level::All))?;
        let into_a: Vec<(Option<String>, Option<String>)> = lines
            .iter()
            .map(|l| (l.from.clone(), l.to.clone()))
            .collect();
        assert_eq!(
            into_a,
            vec![(Some("you".to_string()), Some("s:A".to_string()))]
        );
        Ok(())
    }

    #[test]
    fn a_boxed_in_line_carries_the_mark_unrouted() -> Result<(), String> {
        let (state, mut tree) = shape(&[
            ("w", 0.0, 17.0, by("zzz"), false),
            ("a", 0.0, 100.0, you(), false),
        ]);
        tree.y_you = -200.0;
        assert_eq!(
            unrouted(&draw(&state, &tree, &Wall::default(), Level::All))?,
            1
        );
        Ok(())
    }

    /// The first page: the hooks are one block below him and above the box he started, and the hooks themselves have no
    /// place (all at 0, 0, no width), as `lay_wall` leaves them there.
    fn first_page_with_block() -> (State, Tree, Wall) {
        let (state, mut tree) = shape(&[("a", 0.0, 100.0, you(), false)]);
        tree.y_you = -78.0;
        let wall = Wall {
            on: true,
            compact: true,
            gates: vec![Gate {
                id: "tier".to_string(),
                ..Gate::default()
            }],
            block: Some(crate::layout::wall::Block {
                x: -60.0,
                y: 10.0,
                w: 120.0,
                h: 40.0,
                title: String::new(),
                age_text: String::new(),
                refused: 0,
                failed: 0,
                read: Known::not_known(Why::NoRecord),
                age: None,
                stale: None,
                age_under: Vec::new(),
                tags: Vec::new(),
            }),
            gh: 84.0,
            ..Wall::default()
        };
        (state, tree, wall)
    }

    #[test]
    fn on_the_first_page_a_line_goes_round_the_hooks_block() -> Result<(), String> {
        let (state, tree, wall) = first_page_with_block();
        let out = draw(&state, &tree, &wall, Level::All);
        let block = [-60.0, 10.0, 60.0, 50.0];
        let through = drawn(&out)?
            .iter()
            .filter(|l| l.segs.iter().any(|s| crosses(*s, block)))
            .count();
        assert_eq!((through, unrouted(&out)?), (0, 0));
        Ok(())
    }

    #[test]
    fn the_same_picture_gives_the_same_routes() -> Result<(), String> {
        let (state, tree) = first_page();
        let once = draw(&state, &tree, &Wall::default(), Level::All);
        let again = draw(&state, &tree, &Wall::default(), Level::All);
        let decode = |o: &Out| o.list.decode(Layer::Lines).map_err(|e| format!("{e:?}"));
        assert_eq!(decode(&once)?, decode(&again)?);
        Ok(())
    }
}
