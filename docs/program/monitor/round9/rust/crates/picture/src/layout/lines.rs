//! The lines (draw.js "you, and the lines of the tree", "lines to the hooks that stay drawn", "the waiting line"):
//! the owner's node, the bus and the lines from parent to child (tree, rails or the opened session's chain), the
//! coloured lines from a session to its hooks with their end marks, and the dashed line from a waiting session back to
//! the owner with its label. Everything goes to the `lines` buffer except the `you` node.

use super::draw::{Attr, Layer, Seg, Tag, Val};
use super::input::Level;
use super::js;
use super::shapes::{self, TextSpec, colors};
use super::text::tw;
use super::tree::{SessionNode, Tree};
use super::wall::{Gate, HookResult, Wall};
use super::{Ctx, Out, Put};
use truth::{Known, Starter, Statement, Status};

/// The height of a session's pill at level 2 (draw.js `PILL_H`).
const PILL_H: f64 = 26.0;
/// The arrow marker of the tree's lines.
const ARROW: Option<&str> = Some("ar");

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

/// The dash of a took-over line (`.ln.wo` of the approved picture).
const TOOK_OVER_DASH: &str = "6 5";

/// The starter of a drawn session, with how it is known; `None` when the day's state has no entry for it.
fn starter_of<'a>(ctx: &Ctx<'a>, n: &SessionNode) -> Option<&'a Known<Starter>> {
    n.x.and_then(|i| ctx.state.sessions.get(i))
        .map(|s| &s.starter)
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
/// known or for a starter that is another session (the child's tree parent is never taken as the starter).
pub fn line_kind(ctx: &Ctx<'_>, parent: &SessionNode, child: &SessionNode) -> Option<LineKind> {
    match starter_of(ctx, child)? {
        Known::Recorded {
            value: Starter::Session { id },
            ..
        } if *id == parent.id => Some(LineKind::Started),
        Known::WorkedOut {
            value: Starter::Session { id },
            ..
        } if *id == parent.id => Some(LineKind::TookOver),
        _ => None,
    }
}

/// A tree line of the given kind: solid through `vline`, dashed for a took-over.
fn kind_line(out: &mut Out, d: &[Seg], kind: LineKind) {
    match kind {
        LineKind::Started => shapes::vline(&mut out.list, d, ARROW),
        LineKind::TookOver => push_path(
            out,
            d,
            colors::LINE,
            2.0,
            Some(TOOK_OVER_DASH),
            Some("url(#ar)"),
        ),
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
    let by = from.map_or("you", |p| p.tag.as_str());
    let text = match kind {
        LineKind::Started => format!("{} started by {by}", child.tag),
        LineKind::TookOver => format!("{} took over from {by}", child.tag),
    };
    out.list
        .say_by_mark(Statement::new(text, Vec::new()).about(child.id.as_str(), k));
}

/// A stroked, unfilled path written straight to the `lines` buffer (`L.push('<path ...')`).
fn push_path(
    out: &mut Out,
    d: &[Seg],
    stroke: &str,
    width: f64,
    dash: Option<&str>,
    marker: Option<&str>,
) {
    let before = out.list.layer;
    out.list.set_layer(Layer::Lines);
    let mut attrs = vec![
        (Attr::D, Val::Path(d)),
        (Attr::Fill, Val::Str("none")),
        (Attr::Stroke, Val::Str(stroke)),
        (Attr::StrokeWidth, Val::Num(width)),
    ];
    if let Some(a) = dash {
        attrs.push((Attr::StrokeDasharray, Val::Str(a)));
    }
    if let Some(m) = marker {
        attrs.push((Attr::MarkerEnd, Val::Str(m)));
    }
    out.list.open(Tag::Path, &attrs);
    out.list.end();
    out.list.set_layer(before);
}

/// The lines of the tree seen as rails (no opened session).
fn rails_lines(ctx: &Ctx<'_>, tree: &Tree, out: &mut Out) {
    let sh = shown(tree);
    let roots: Vec<&&SessionNode> = sh.iter().filter(|n| started_by_you(ctx, n)).collect();
    if !roots.is_empty() {
        let rxs: Vec<f64> = roots.iter().map(|n| n.rx).collect();
        shapes::vline(
            &mut out.list,
            &[
                Seg::M(tree.x_you, tree.y_you + 24.0),
                Seg::V(tree.y_bus),
                Seg::M(js::min(tree.x_you, js::min_of(&rxs)), tree.y_bus),
                Seg::H(tree.x_you),
            ],
            None,
        );
        for n in &roots {
            shapes::vline(
                &mut out.list,
                &[Seg::M(n.rx, tree.y_bus), Seg::V(n.y + n.dy - 8.0)],
                ARROW,
            );
            say_line(ctx, out, None, n, LineKind::Started);
        }
    }
    for p in &sh {
        let py = p.y + p.dy;
        for (_, k) in kids_of(tree, p) {
            let Some(kind) = line_kind(ctx, p, k) else {
                continue;
            };
            let ky2 = k.y + k.dy;
            if k.col == p.col {
                kind_line(out, &[Seg::M(p.rx, py + 6.0), Seg::V(ky2 - 8.0)], kind);
            } else {
                kind_line(
                    out,
                    &[
                        Seg::M(p.rx, py + 6.0),
                        Seg::V(ky2 - 22.0),
                        Seg::C(p.rx, ky2 - 9.0, k.rx, ky2 - 24.0, k.rx, ky2 - 8.0),
                    ],
                    kind,
                );
            }
            say_line(ctx, out, Some(*p), k, kind);
        }
        push_path(
            out,
            &[Seg::M(p.rx + 7.0, py), Seg::H(tree.box_x - 3.0)],
            "#cfd4db",
            1.2,
            Some("2 3"),
            None,
        );
    }
}

/// How far left of the leftmost box the trunk runs that carries the bus down to the roots of wrapped rows.
const TRUNK_GAP: f64 = 14.0;

/// The bus from him to the roots he started. Roots in the first row hang straight from the bus. Roots that wrapped
/// into later rows are reached by a trunk down the left of the tree and a branch in the gap above their row, so no
/// line crosses the boxes of an earlier row.
fn root_lines(tree: &Tree, all_shown: &[&SessionNode], roots: &[&&SessionNode], out: &mut Out) {
    if roots.is_empty() {
        return;
    }
    let first_y = all_shown
        .iter()
        .filter(|n| n.parent.is_none())
        .map(|n| n.y)
        .fold(f64::INFINITY, f64::min);
    let (top, later): (Vec<&&&SessionNode>, Vec<&&&SessionNode>) =
        roots.iter().partition(|n| n.y <= first_y + 0.5);
    let trunk_x = tree.tree_l - TRUNK_GAP;
    let mut xs: Vec<f64> = top.iter().map(|n| n.cx).collect();
    xs.push(tree.x_you);
    if !later.is_empty() {
        xs.push(trunk_x);
    }
    shapes::vline(
        &mut out.list,
        &[
            Seg::M(tree.x_you, tree.y_you + 24.0),
            Seg::V(tree.y_bus),
            Seg::M(js::min_of(&xs), tree.y_bus),
            Seg::H(js::max_of(&xs)),
        ],
        None,
    );
    for n in &top {
        shapes::vline(
            &mut out.list,
            &[Seg::M(n.cx, tree.y_bus), Seg::V(n.y - 2.0)],
            ARROW,
        );
    }
    let Some(last_ry) = later.iter().map(|n| n.y - 10.0).reduce(js::max) else {
        return;
    };
    shapes::vline(
        &mut out.list,
        &[Seg::M(trunk_x, tree.y_bus), Seg::V(last_ry)],
        None,
    );
    for n in &later {
        let ry = n.y - 10.0;
        shapes::vline(
            &mut out.list,
            &[
                Seg::M(trunk_x, ry),
                Seg::H(n.cx - 7.0),
                Seg::Q(n.cx, ry, n.cx, ry + 5.0),
                Seg::V(n.y - 2.0),
            ],
            ARROW,
        );
    }
    out.bb.ext(trunk_x, tree.y_bus, trunk_x, last_ry);
}

/// The lines of the tree seen as a tree (no opened session, no rails).
fn plain_lines(ctx: &Ctx<'_>, tree: &Tree, wall: &Wall, out: &mut Out) {
    let sh = shown(tree);
    let roots: Vec<&&SessionNode> = sh.iter().filter(|n| started_by_you(ctx, n)).collect();
    root_lines(tree, &sh, &roots, out);
    for n in &roots {
        say_line(ctx, out, None, n, LineKind::Started);
    }
    for &pi in &tree.shown {
        let Some(p) = node(tree, pi) else {
            continue;
        };
        let heir = p
            .heir
            .and_then(|h| node(tree, h))
            .filter(|h| line_kind(ctx, p, h).is_some());
        let mut end_y = p.y + p.h;
        if let Some(h) = heir {
            end_y = js::max(end_y, h.y);
        }
        for (ki, k) in kids_of(tree, p) {
            if p.heir != Some(ki) && line_kind(ctx, p, k).is_some() {
                end_y = js::max(end_y, k.y - 10.0);
            }
        }
        if wall.lines.iter().any(|l| l.session == pi) {
            end_y = js::max(end_y, wall.y_a);
        }
        let to_heir = heir.is_some_and(|h| js::feq(end_y, h.y));
        // The stem down to a recorded child's branch is that branch's own first leg: one path, not two, so the line
        // of a starter is not drawn twice (R-007 a). A dashed child, a heir or a wall line below keeps its own stem.
        let carrier = if to_heir || end_y <= p.y + p.h {
            None
        } else {
            kids_of(tree, p)
                .find(|(ki, k)| {
                    p.heir != Some(*ki)
                        && js::feq(k.y - 10.0, end_y)
                        && line_kind(ctx, p, k) == Some(LineKind::Started)
                })
                .map(|(ki, _)| ki)
        };
        if end_y > p.y + p.h && carrier.is_none() {
            let stop = if to_heir { end_y - 2.0 } else { end_y };
            let d = [Seg::M(p.cx, p.y + p.h), Seg::V(stop)];
            match heir
                .and_then(|h| line_kind(ctx, p, h).map(|kind| (h, kind)))
                .filter(|_| to_heir)
            {
                Some((h, kind)) => {
                    kind_line(out, &d, kind);
                    say_line(ctx, out, Some(p), h, kind);
                }
                None => shapes::vline(&mut out.list, &d, None),
            }
        }
        for (ki, k) in kids_of(tree, p) {
            if p.heir == Some(ki) {
                continue;
            }
            let Some(kind) = line_kind(ctx, p, k) else {
                continue;
            };
            let ry = k.y - 10.0;
            let dir = if k.cx > p.cx { 1.0 } else { -1.0 };
            let first_leg: &[Seg] = if carrier == Some(ki) {
                &[Seg::M(p.cx, p.y + p.h), Seg::V(ry)]
            } else {
                &[Seg::M(p.cx, ry)]
            };
            let mut d = first_leg.to_vec();
            d.extend([
                Seg::H(k.cx - 7.0 * dir),
                Seg::Q(k.cx, ry, k.cx, ry + 5.0),
                Seg::V(k.y - 2.0),
            ]);
            kind_line(out, &d, kind);
            say_line(ctx, out, Some(p), k, kind);
        }
    }
}

/// The chain down to the opened session and the pills of its children.
fn opened_lines(ctx: &Ctx<'_>, tree: &Tree, wall: &Wall, foc: &SessionNode, out: &mut Out) {
    let mut prev_b = tree.y_you + 24.0;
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
            kind_line(out, &[Seg::M(0.0, prev_b), Seg::V(n.y - 2.0)], kind);
            say_line(ctx, out, prev, n, kind);
        }
        prev_b = n.y + n.h;
        prev = Some(n);
    }
    for (_, k) in kids_of(tree, foc) {
        let Some(kind) = line_kind(ctx, foc, k) else {
            continue;
        };
        let yy = k.y + js::min(k.h, 2.0 * PILL_H) / 2.0;
        let x0 = foc.w / 2.0;
        let x1 = k.cx - k.w / 2.0 - 2.0;
        let by = js::min(yy, foc.y + foc.h - 14.0);
        let mut d = vec![Seg::M(x0, by), Seg::H(x0 + 26.0)];
        if !js::feq(by, yy) {
            d.push(Seg::V(yy));
        }
        d.push(Seg::H(x1));
        kind_line(out, &d, kind);
        say_line(ctx, out, Some(foc), k, kind);
    }
    if wall.on || ctx.cfg.level == Level::Files {
        shapes::vline(
            &mut out.list,
            &[Seg::M(0.0, foc.y + foc.h), Seg::V(wall.y_a)],
            None,
        );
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

/// The bus, the tree's lines and the `you` node.
pub fn draw_tree_lines(ctx: &Ctx<'_>, tree: &Tree, wall: &Wall, out: &mut Out) {
    match tree.focus.and_then(|f| node(tree, f)) {
        None if tree.rails => rails_lines(ctx, tree, out),
        None => plain_lines(ctx, tree, wall, out),
        Some(foc) => opened_lines(ctx, tree, wall, foc, out),
    }
    draw_you(tree, out);
}

/// The lines to the hooks, passed first and failed last so failures lie on top.
pub fn draw_hook_lines(ctx: &Ctx<'_>, tree: &Tree, wall: &Wall, out: &mut Out) {
    if !(wall.on && ctx.cfg.level != Level::All) {
        return;
    }
    let mut hl: Vec<(&SessionNode, &Gate, HookResult)> = Vec::new();
    for &si in &tree.shown {
        for l in wall.lines.iter().filter(|l| l.session == si) {
            if let (Some(n), Some(g)) = (node(tree, si), wall.gates.get(l.gate)) {
                hl.push((n, g, l.result));
            }
        }
    }
    hl.sort_by_key(|&(_, _, r)| r);
    for (n, g, result) in hl {
        let gx = js::r1(g.x + g.w / 2.0);
        let x0 = if tree.rails { tree.bus_x } else { n.cx };
        let gy = g.y;
        let my = (wall.y_a + gy) / 2.0;
        let elbow = out
            .anchors
            .sess
            .iter()
            .find(|(id, _)| *id == n.id)
            .and_then(|(_, a)| a.pre.map(|p| (a.y, p)))
            .filter(|_| tree.rails);
        let (col, sw) = match result {
            HookResult::Failed => (colors::FAIL, 3.2),
            HookResult::Refused => (colors::REF, 2.4),
            HookResult::Passed => (colors::PASS, 1.8),
        };
        let mut d = Vec::new();
        match elbow {
            Some((ay, pre)) => {
                d.push(Seg::M(pre[0][0], ay));
                d.push(Seg::H(tree.bus_x));
                d.push(Seg::V(wall.y_a));
            }
            None => d.push(Seg::M(x0, wall.y_a)),
        }
        d.push(Seg::C(x0, my + 22.0, gx, my - 22.0, gx, gy - 3.0));
        push_path(out, &d, col, sw, None, None);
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

/// The waiting lines back to the owner and `… wait(s) for your answer`.
pub fn draw_waiting(ctx: &Ctx<'_>, tree: &Tree, out: &mut Out) {
    let mut tags: Vec<&str> = Vec::new();
    let (x_you, y_you) = (tree.x_you, tree.y_you);
    for n in shown(tree) {
        if !n.card || super::cards::status_value(ctx, n) != Some(Status::WaitsForYou) {
            continue;
        }
        let (d, right) = if tree.rails {
            let wy = n.y + 14.0;
            let wbx = tree.bus_x + 14.0;
            (
                vec![
                    Seg::M(tree.box_x + n.w + 2.0, wy),
                    Seg::H(wbx - 12.0),
                    Seg::Q(wbx, wy, wbx, wy - 12.0),
                    Seg::V(y_you + 14.0),
                    Seg::Q(wbx, y_you, wbx - 14.0, y_you),
                    Seg::H(x_you + 30.0),
                ],
                wbx + 6.0,
            )
        } else {
            let wx = n.cx + n.w / 2.0 - 44.0;
            (
                vec![
                    Seg::M(wx, n.y - 2.0),
                    Seg::V(y_you + 14.0),
                    Seg::Q(wx, y_you, wx - 14.0, y_you),
                    Seg::H(x_you + 30.0),
                ],
                wx + 6.0,
            )
        };
        push_path(out, &d, colors::WAIT, 2.6, Some("7 5"), Some("url(#arw)"));
        let text = format!("{} waits for your answer", n.tag);
        out.list.say_by_mark(
            Statement::new(text, Vec::new())
                .about(n.id.as_str(), &super::cards::status_known(ctx, n)),
        );
        tags.push(n.tag.as_str());
        out.bb.ext(x_you, y_you - 26.0, right, n.y);
    }
    if tags.is_empty() {
        return;
    }
    let names = if tags.len() > 3 {
        let head: Vec<&str> = tags.iter().take(3).copied().collect();
        format!(
            "{} and {} more",
            head.join(", "),
            tags.len().saturating_sub(3)
        )
    } else {
        tags.join(", ")
    };
    let tail = if tags.len() > 1 {
        " wait for your answer"
    } else {
        " waits for your answer"
    };
    let label = format!("{names}{tail}");
    let before = out.list.layer;
    out.list.set_layer(Layer::Lines);
    shapes::text(
        &mut out.list,
        &TextSpec {
            x: x_you + 46.0,
            y: y_you - 9.0,
            text: &label,
            size: 14.0,
            weight: 600.0,
            fill: colors::WAIT,
            anchor: None,
            halo: false,
        },
    );
    out.list.set_layer(before);
    out.bb.ext(
        x_you,
        y_you - 26.0,
        x_you + 46.0 + tw(ctx.measure, &label, 14.0, 600.0),
        y_you,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::draw::Layer;
    use crate::layout::input::{Config, Day, FileFacts, SessionState, State};
    use crate::layout::text::ApproxMeasure;
    use truth::{Place, Rule, Why};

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

    /// A parent `p` he started, with the children `a` (recorded), `b` (took over), `c` (not known) and `d` (another
    /// session's starter).
    fn fixture() -> (Day, State, Tree) {
        let state = State {
            sessions: vec![
                sess("p", recorded(Starter::You)),
                sess(
                    "a",
                    recorded(Starter::Session {
                        id: "p".to_string(),
                    }),
                ),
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
                sess(
                    "d",
                    recorded(Starter::Session {
                        id: "zzz".to_string(),
                    }),
                ),
            ],
            ..State::default()
        };
        let mut p = node("p", 0, 400.0, 100.0);
        p.kids = vec![1, 2, 3, 4];
        let kids = [
            node("a", 1, 100.0, 300.0),
            node("b", 2, 300.0, 300.0),
            node("c", 3, 500.0, 300.0),
            node("d", 4, 700.0, 300.0),
        ];
        let mut all = vec![p];
        all.extend(kids);
        let tree = Tree {
            shown: (0..all.len()).collect(),
            all,
            x_you: 400.0,
            y_you: 20.0,
            y_bus: 70.0,
            ..Tree::default()
        };
        (Day::default(), state, tree)
    }

    #[test]
    fn a_line_comes_only_from_a_record() {
        let (day, state, tree) = fixture();
        let (cfg, files, measure) = (Config::default(), FileFacts::default(), ApproxMeasure);
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &measure,
        };
        let [p, rest @ ..] = tree.all.as_slice() else {
            return;
        };
        assert!(started_by_you(&ctx, p));
        let kinds: Vec<Option<LineKind>> = rest.iter().map(|k| line_kind(&ctx, p, k)).collect();
        assert_eq!(
            kinds,
            vec![
                Some(LineKind::Started),
                Some(LineKind::TookOver),
                None,
                None
            ]
        );
        assert!(rest.iter().all(|k| !started_by_you(&ctx, k)));
    }

    #[test]
    fn a_session_the_state_does_not_carry_has_no_line() {
        let (day, mut state, tree) = fixture();
        state.sessions.clear();
        let (cfg, files, measure) = (Config::default(), FileFacts::default(), ApproxMeasure);
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &measure,
        };
        let [p, a, ..] = tree.all.as_slice() else {
            return;
        };
        assert!(!started_by_you(&ctx, p));
        assert_eq!(line_kind(&ctx, p, a), None);
    }

    #[test]
    fn the_drawn_tree_has_one_solid_one_dashed_and_no_line_for_the_rest() -> Result<(), String> {
        let (day, state, tree) = fixture();
        let (cfg, files, measure) = (Config::default(), FileFacts::default(), ApproxMeasure);
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &measure,
        };
        let mut out = Out::default();
        plain_lines(&ctx, &tree, &Wall::default(), &mut out);
        let els = out
            .list
            .decode(Layer::Lines)
            .map_err(|e| format!("{e:?}"))?;
        let paths: Vec<_> = els.iter().filter(|e| e.tag == "path").collect();
        let dashed = paths
            .iter()
            .filter(|e| e.attrs.iter().any(|(k, _)| k == "stroke-dasharray"))
            .count();
        // The bus, its arrow to `p`, the stem under `p` drawn as `a`'s first leg (one solid path), then `b` dashed
        // from the stem's foot.
        assert_eq!(dashed, 1, "one took-over line");
        assert_eq!(
            paths.len(),
            4,
            "bus, you to p, the stem with a, b: nothing for c and d"
        );
        Ok(())
    }

    #[test]
    fn every_line_drawn_is_listed_about_its_child_and_no_line_gives_a_guess() {
        let (day, state, tree) = fixture();
        let (cfg, files, measure) = (Config::default(), FileFacts::default(), ApproxMeasure);
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &measure,
        };
        let mut out = Out::default();
        plain_lines(&ctx, &tree, &Wall::default(), &mut out);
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
    fn a_waiting_line_needs_the_status_waits_for_you() {
        let (day, mut state, tree) = fixture();
        if let Some(s) = state.sessions.get_mut(1) {
            s.status = recorded(Status::WaitsForYou);
        }
        let (cfg, files, measure) = (Config::default(), FileFacts::default(), ApproxMeasure);
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &measure,
        };
        let mut out = Out::default();
        draw_waiting(&ctx, &tree, &mut out);
        assert!(!out.list.lines.is_empty());
        let mut quiet = Out::default();
        let mut state2 = state.clone();
        if let Some(s) = state2.sessions.get_mut(1) {
            s.status = Known::not_known(Why::NoRecord);
        }
        let ctx2 = Ctx {
            state: &state2,
            ..ctx
        };
        draw_waiting(&ctx2, &tree, &mut quiet);
        assert!(quiet.list.lines.is_empty());
    }

    #[test]
    fn roots_in_a_later_row_hang_from_a_trunk_not_across_the_first_row() -> Result<(), String> {
        let state = State {
            sessions: ["a", "b", "c"]
                .iter()
                .map(|id| sess(id, recorded(Starter::You)))
                .collect(),
            ..State::default()
        };
        let all = vec![
            node("a", 0, -100.0, 100.0),
            node("b", 1, 100.0, 100.0),
            node("c", 2, 0.0, 300.0),
        ];
        let tree = Tree {
            shown: vec![0, 1, 2],
            all,
            x_you: 0.0,
            y_you: 20.0,
            y_bus: 70.0,
            tree_l: -220.0,
            ..Tree::default()
        };
        let (day, cfg, files, measure) = (
            Day::default(),
            Config::default(),
            FileFacts::default(),
            ApproxMeasure,
        );
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &measure,
        };
        let mut out = Out::default();
        plain_lines(&ctx, &tree, &Wall::default(), &mut out);
        let els = out
            .list
            .decode(Layer::Lines)
            .map_err(|e| format!("{e:?}"))?;
        let paths = els.iter().filter(|e| e.tag == "path").count();
        // The bus, two drops from it, the trunk and the one branch to the later row.
        assert_eq!(paths, 5);
        let straight_to_c = els.iter().any(|e| {
            e.attrs.iter().any(|(k, v)| {
                k == "d"
                    && matches!(v, crate::layout::draw::Decoded::Path(s)
                        if s.first().is_some_and(|(_, a)| a.first() == Some(&0.0) && a.get(1) == Some(&70.0))
                            && s.get(1).is_some_and(|(c, a)| *c == 'V' && a.first() == Some(&298.0)))
            })
        });
        assert!(
            !straight_to_c,
            "no drop from the bus straight through row one"
        );
        Ok(())
    }
}
