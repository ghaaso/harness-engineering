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
fn rails_lines(tree: &Tree, out: &mut Out) {
    let sh = shown(tree);
    let roots: Vec<&&SessionNode> = sh.iter().filter(|n| n.parent.is_none()).collect();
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
        }
    }
    for p in &sh {
        let py = p.y + p.dy;
        for (_, k) in kids_of(tree, p) {
            let ky2 = k.y + k.dy;
            if k.col == p.col {
                shapes::vline(
                    &mut out.list,
                    &[Seg::M(p.rx, py + 6.0), Seg::V(ky2 - 8.0)],
                    ARROW,
                );
            } else {
                shapes::vline(
                    &mut out.list,
                    &[
                        Seg::M(p.rx, py + 6.0),
                        Seg::V(ky2 - 22.0),
                        Seg::C(p.rx, ky2 - 9.0, k.rx, ky2 - 24.0, k.rx, ky2 - 8.0),
                    ],
                    ARROW,
                );
            }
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

/// The lines of the tree seen as a tree (no opened session, no rails).
fn plain_lines(tree: &Tree, wall: &Wall, out: &mut Out) {
    let sh = shown(tree);
    let roots: Vec<&&SessionNode> = sh.iter().filter(|n| n.parent.is_none()).collect();
    if !roots.is_empty() {
        let cxs: Vec<f64> = roots.iter().map(|n| n.cx).collect();
        let ux0 = js::min(tree.x_you, js::min_of(&cxs));
        let ux1 = js::max(tree.x_you, js::max_of(&cxs));
        shapes::vline(
            &mut out.list,
            &[
                Seg::M(tree.x_you, tree.y_you + 24.0),
                Seg::V(tree.y_bus),
                Seg::M(ux0, tree.y_bus),
                Seg::H(ux1),
            ],
            None,
        );
        for n in &roots {
            shapes::vline(
                &mut out.list,
                &[Seg::M(n.cx, tree.y_bus), Seg::V(n.y - 2.0)],
                ARROW,
            );
        }
    }
    for &pi in &tree.shown {
        let Some(p) = node(tree, pi) else {
            continue;
        };
        let heir = p.heir.and_then(|h| node(tree, h));
        let mut end_y = p.y + p.h;
        if let Some(h) = heir {
            end_y = js::max(end_y, h.y);
        }
        for (ki, k) in kids_of(tree, p) {
            if p.heir != Some(ki) {
                end_y = js::max(end_y, k.y - 10.0);
            }
        }
        if wall.lines.iter().any(|l| l.session == pi) {
            end_y = js::max(end_y, wall.y_a);
        }
        let to_heir = heir.is_some_and(|h| js::feq(end_y, h.y));
        if end_y > p.y + p.h {
            let stop = if to_heir { end_y - 2.0 } else { end_y };
            shapes::vline(
                &mut out.list,
                &[Seg::M(p.cx, p.y + p.h), Seg::V(stop)],
                if to_heir { ARROW } else { None },
            );
        }
        for (ki, k) in kids_of(tree, p) {
            if p.heir == Some(ki) {
                continue;
            }
            let ry = k.y - 10.0;
            let dir = if k.cx > p.cx { 1.0 } else { -1.0 };
            shapes::vline(
                &mut out.list,
                &[
                    Seg::M(p.cx, ry),
                    Seg::H(k.cx - 7.0 * dir),
                    Seg::Q(k.cx, ry, k.cx, ry + 5.0),
                    Seg::V(k.y - 2.0),
                ],
                ARROW,
            );
        }
    }
}

/// The chain down to the opened session and the pills of its children.
fn opened_lines(ctx: &Ctx<'_>, tree: &Tree, wall: &Wall, foc: &SessionNode, out: &mut Out) {
    let mut prev_b = tree.y_you + 24.0;
    let chain = tree
        .anc
        .iter()
        .filter_map(|&i| node(tree, i))
        .chain(std::iter::once(foc));
    for n in chain {
        shapes::vline(
            &mut out.list,
            &[Seg::M(0.0, prev_b), Seg::V(n.y - 2.0)],
            ARROW,
        );
        prev_b = n.y + n.h;
    }
    for (_, k) in kids_of(tree, foc) {
        let yy = k.y + PILL_H / 2.0;
        let x0 = foc.w / 2.0;
        let x1 = k.cx - k.pill_w / 2.0 - 2.0;
        let by = js::min(yy, foc.y + foc.h - 14.0);
        let mut d = vec![Seg::M(x0, by), Seg::H(x0 + 26.0)];
        if !js::feq(by, yy) {
            d.push(Seg::V(yy));
        }
        d.push(Seg::H(x1));
        shapes::vline(&mut out.list, &d, ARROW);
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
        None if tree.rails => rails_lines(tree, out),
        None => plain_lines(tree, wall, out),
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
        if !n.card || n.state != "waiting" {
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
