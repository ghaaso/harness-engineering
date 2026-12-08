//! One session opened at level 2 (draw.js "its helpers, and the parts they touch"): the bundle from the session to the
//! "when a helper starts" hooks, the helpers in one row (finished, then running) or two, older finished ones folded
//! into `+n earlier`, the parts their helpers touch in rows no wider than the hooks ordered by the helpers above them,
//! the curves between them, and the labels `Helpers of …` and `Parts they touch`.

use super::draw::{Attr, Layer, Seg, Tag, Val};
use super::input::Helper;
use super::js;
use super::shapes::{TextSpec, colors, icon, text as put_text};
use super::text::{fit, tw};
use super::tree::{HelperSlot, Tree};
use super::wall::Wall;
use super::{Ctx, Out, Put};

/// Height of a running helper and the gap between helpers (`HH`, `HG`).
const HH: f64 = 48.0;
const HG: f64 = 10.0;

/// A part some helper of the opened session touched (`e` of draw.js).
#[derive(Debug, Clone, Default)]
pub struct PartSlot {
    pub id: String,
    pub name: String,
    pub group: String,
    pub file: Option<String>,
    /// Indices into the helper slots that touched it, and the ones its lines come from (`src`).
    pub from: Vec<usize>,
    pub src: Vec<usize>,
    pub run: bool,
    /// Mean centre of `src` (`bary`).
    pub bary: f64,
    pub w: f64,
    pub x: f64,
    pub cx: f64,
    pub y: f64,
}

/// The `+n earlier` chip (`moreQ`), before the offset `h_off` is added to its `x`.
#[derive(Debug, Clone, Default)]
pub struct More {
    pub label: String,
    pub w: f64,
    pub x: f64,
}

/// What `lay_helpers` decided besides the helpers' own places.
#[derive(Debug, Clone, Default)]
pub struct HelperLayout {
    /// The helpers' group was found on the wall; otherwise nothing is drawn (draw.js would stop).
    pub found: bool,
    /// Where the bundle from the session meets the hooks (`gcx`, `yTop`) and where lines to helpers leave (`hx0`).
    pub gcx: f64,
    pub y_top: f64,
    pub hx0: f64,
    /// The top of the helpers' row (`yH`) and the extra height of a second row (`HROW`).
    pub y_h: f64,
    pub hrow: f64,
    pub two: bool,
    pub h_off: f64,
    pub h_w: f64,
    pub run_cap_x: f64,
    pub more: Option<More>,
}

/// The helpers of the opened session.
fn session_helpers<'a>(ctx: &Ctx<'a>, tree: &Tree) -> &'a [Helper] {
    tree.focus
        .and_then(|i| tree.all.get(i))
        .and_then(|n| ctx.day.sessions.get(n.session))
        .map_or(&[][..], |s| s.helpers.as_slice())
}

/// The helper behind a slot.
fn helper_of<'a>(helpers: &'a [Helper], q: &HelperSlot) -> Option<&'a Helper> {
    helpers.get(q.helper)
}

/// Drops the oldest finished helpers while they do not fit in `budget`, counting them in `more`.
fn fold_done(done: &mut Vec<HelperSlot>, done_w: &mut f64, budget: f64, more: &mut usize) {
    while done.len() > 1 && *done_w > budget {
        if let Some(first) = done.first() {
            *done_w -= first.w + HG;
        }
        done.remove(0);
        *more = more.saturating_add(1);
    }
}

/// Places the helpers (`hs` comes from `tree::focus_helpers`): the older finished ones that do not fit are dropped from
/// `hs` and counted in the layout's `more`.
pub fn lay_helpers(
    ctx: &Ctx<'_>,
    tree: &Tree,
    wall: &Wall,
    hs: &mut Vec<HelperSlot>,
) -> HelperLayout {
    let mut lay = HelperLayout::default();
    let Some(sg) = wall.segs.iter().find(|s| s.group == 2) else {
        return lay;
    };
    lay.found = true;
    let m = ctx.measure;
    let helpers = session_helpers(ctx, tree);
    let wall_w = wall.wall_w;
    lay.gcx = js::r1((sg.x0 + sg.x1) / 2.0);
    lay.y_top = wall.y_wall + js::num(sg.row) * wall.wp - 12.0;
    lay.hx0 = if sg.row.saturating_add(1) == wall.n_rows {
        lay.gcx
    } else {
        0.0
    };
    let y_h = wall.wall_bottom + 54.0;
    lay.y_h = y_h;
    let (mut done, mut run): (Vec<HelperSlot>, Vec<HelperSlot>) =
        hs.drain(..).partition(|q| !q.run);
    let cap_d = if done.is_empty() {
        0.0
    } else {
        tw(m, "finished", 13.0, 400.0) + 10.0
    };
    let cap_r = if run.is_empty() {
        0.0
    } else {
        tw(m, "running now", 13.0, 600.0) + 10.0
    };
    for q in &mut done {
        let h = helper_of(helpers, q);
        q.label = format!(
            "{} \u{b7} {}",
            h.map_or("", |h| h.kind.as_str()),
            h.map_or("", |h| h.model.as_str())
        );
        q.w = tw(m, &q.label, 13.0, 400.0) + 22.0;
        q.hh = 28.0;
    }
    for q in &mut run {
        let h = helper_of(helpers, q);
        q.w = js::max(
            tw(m, h.map_or("", |h| h.kind.as_str()), 15.5, 600.0),
            tw(m, h.map_or("", |h| h.model.as_str()), 13.5, 400.0),
        ) + 36.0;
        q.hh = HH;
    }
    let run_w = run.iter().fold(cap_r, |a, q| a + q.w + HG);
    let mut done_w = done.iter().fold(0.0, |a, q| a + q.w + HG);
    let mut budget = js::max(
        if wall_w < 700.0 { 150.0 } else { 320.0 },
        wall_w - run_w - cap_d - 110.0,
    );
    let mut more = 0_usize;
    fold_done(&mut done, &mut done_w, budget, &mut more);
    // one row when it fits under the hooks; else the finished ones above the running ones
    let two = !done.is_empty()
        && !run.is_empty()
        && cap_d + done_w + 20.0 + run_w > js::max(wall_w, 420.0);
    if two {
        budget = js::max(150.0, wall_w - cap_d - 110.0);
        done_w = done.iter().fold(0.0, |a, q| a + q.w + HG);
        fold_done(&mut done, &mut done_w, budget, &mut more);
    }
    lay.two = two;
    let mut hx = cap_d;
    if more > 0 {
        let label = format!("+{more} earlier");
        let w = tw(m, &label, 13.0, 600.0) + 22.0;
        lay.more = Some(More { label, w, x: hx });
        hx += w + HG;
    }
    for q in &mut done {
        q.x = hx;
        hx += q.w + HG;
    }
    let d_w = js::max(0.0, hx - HG);
    if two {
        hx = 0.0;
    } else if !done.is_empty() && !run.is_empty() {
        hx += 20.0;
    }
    lay.run_cap_x = hx;
    hx += cap_r;
    for q in &mut run {
        q.x = hx;
        hx += q.w + HG;
    }
    let h_w = js::max(js::max(if two { d_w } else { 0.0 }, hx - HG), 0.0);
    let mut h_off = js::max(
        -wall_w / 2.0,
        js::min(wall_w / 2.0 - h_w, lay.hx0 - h_w / 2.0),
    );
    if h_w > wall_w {
        h_off = -h_w / 2.0;
    }
    lay.h_w = h_w;
    lay.h_off = h_off;
    lay.hrow = if two { 40.0 } else { 0.0 };
    hs.extend(done);
    hs.extend(run);
    for q in hs.iter_mut() {
        q.x += h_off;
        q.cx = q.x + q.w / 2.0;
        q.y = y_h
            + if q.run { lay.hrow } else { 0.0 }
            + if two && !q.run {
                0.0
            } else {
                (HH - q.hh) / 2.0
            };
    }
    lay
}

/// The parts the placed helpers touch, in rows, ordered running first then by `bary`.
#[must_use]
pub fn lay_parts(
    ctx: &Ctx<'_>,
    tree: &Tree,
    wall: &Wall,
    hs: &[HelperSlot],
    lay: &HelperLayout,
) -> Vec<PartSlot> {
    let m = ctx.measure;
    let helpers = session_helpers(ctx, tree);
    let mut plist: Vec<PartSlot> = Vec::new();
    for (qi, q) in hs.iter().enumerate() {
        let Some(h) = helper_of(helpers, q) else {
            continue;
        };
        for p in &h.parts {
            if p.starts_with("kind:") {
                continue;
            }
            let at = match plist.iter().position(|e| &e.id == p) {
                Some(at) => at,
                None => {
                    let known = ctx.day.parts.get(p);
                    plist.push(PartSlot {
                        id: p.clone(),
                        name: known.map_or_else(|| p.clone(), |k| k.name.clone()),
                        group: known.map_or_else(String::new, |k| k.group.clone()),
                        file: known.and_then(|k| k.file.clone()),
                        ..PartSlot::default()
                    });
                    plist.len().saturating_sub(1)
                }
            };
            if let Some(e) = plist.get_mut(at) {
                e.from.push(qi);
                if q.run {
                    e.run = true;
                }
            }
        }
    }
    for e in &mut plist {
        e.src = if e.run {
            e.from
                .iter()
                .copied()
                .filter(|&i| hs.get(i).is_some_and(|q| q.run))
                .collect()
        } else {
            e.from.clone()
        };
        let sum: f64 = e.src.iter().filter_map(|&i| hs.get(i)).map(|q| q.cx).sum();
        e.bary = sum / js::num(e.src.len());
        e.w = tw(m, &e.name, 14.0, if e.run { 600.0 } else { 400.0 }) + 44.0;
    }
    plist.sort_by(|a, b| a.run.cmp(&b.run).then_with(|| js::cmp_num(a.bary, b.bary)));
    // the parts in rows no wider than the hooks
    let wall_w = wall.wall_w;
    let y_p = lay.y_h + lay.hrow + HH + 66.0;
    let pmid = lay.h_off + lay.h_w / 2.0;
    let p_max = js::max(wall_w, 420.0);
    let mut rows: Vec<(Vec<usize>, f64)> = Vec::new();
    let mut cur: Vec<usize> = Vec::new();
    let mut pxw = 0.0_f64;
    for (i, e) in plist.iter().enumerate() {
        if !cur.is_empty() && pxw + e.w > p_max {
            rows.push((std::mem::take(&mut cur), pxw - 10.0));
            pxw = 0.0;
        }
        cur.push(i);
        pxw += e.w + 10.0;
    }
    rows.push((cur, pxw - 10.0));
    for (ri, (row, row_w)) in rows.iter().enumerate() {
        let mut px0 = js::max(
            -wall_w / 2.0,
            js::min(wall_w / 2.0 - row_w, pmid - row_w / 2.0),
        );
        if *row_w > wall_w {
            px0 = -row_w / 2.0;
        }
        for &i in row {
            if let Some(e) = plist.get_mut(i) {
                e.x = px0;
                e.cx = px0 + e.w / 2.0;
                e.y = y_p + js::num(ri) * 44.0;
                px0 += e.w + 10.0;
            }
        }
    }
    plist
}

/// A stroked, unfilled curve written to the `lines` buffer (`L.push('<path ...')`).
fn push_curve(out: &mut Out, d: &[Seg], stroke: &str, width: f64, opacity: Option<f64>) {
    let before = out.list.layer;
    out.list.set_layer(Layer::Lines);
    let mut attrs = vec![
        (Attr::D, Val::Path(d)),
        (Attr::Fill, Val::Str("none")),
        (Attr::Stroke, Val::Str(stroke)),
        (Attr::StrokeWidth, Val::Num(width)),
    ];
    if let Some(o) = opacity {
        attrs.push((Attr::Opacity, Val::Num(o)));
    }
    out.list.open(Tag::Path, &attrs);
    out.list.end();
    out.list.set_layer(before);
}

/// Writes one `<text>` into the open node.
fn put_t(
    out: &mut Out,
    at: (f64, f64),
    t: &str,
    style: (f64, f64, &str),
    anchor: Option<&str>,
    halo: bool,
) {
    put_text(
        &mut out.list,
        &TextSpec {
            x: at.0,
            y: at.1,
            text: t,
            size: style.0,
            weight: style.1,
            fill: style.2,
            anchor,
            halo,
        },
    );
}

/// A rounded rectangle at the node's origin.
fn rect(out: &mut Out, size: (f64, f64), rx: f64, fill: &str, stroke: (&str, Option<f64>)) {
    let mut attrs = vec![
        (Attr::X, Val::Num(0.0)),
        (Attr::Y, Val::Num(0.0)),
        (Attr::Width, Val::Num(js::r1(size.0))),
        (Attr::Height, Val::Num(size.1)),
        (Attr::Rx, Val::Num(rx)),
        (Attr::Fill, Val::Str(fill)),
        (Attr::Stroke, Val::Str(stroke.0)),
    ];
    if let Some(sw) = stroke.1 {
        attrs.push((Attr::StrokeWidth, Val::Num(sw)));
    }
    out.list.open(Tag::Rect, &attrs);
    out.list.end();
}

/// A keyed node without action or tip.
fn put_plain(out: &mut Out, key: &str, kind: &str, at: (f64, f64), size: (f64, f64)) {
    out.begin_put(&Put {
        key,
        kind,
        x: at.0,
        y: at.1,
        w: size.0,
        h: size.1,
        act: "",
        back: false,
        tip: "",
    });
}

/// The whole level-2 one-session block: lines, `hp:` nodes, `hp:more`, `lab:helpers`, `lab:parts`, `p:` nodes.
pub fn draw_helpers(
    ctx: &Ctx<'_>,
    tree: &Tree,
    wall: &Wall,
    hs: &[HelperSlot],
    lay: &HelperLayout,
    parts: &[PartSlot],
    out: &mut Out,
) {
    if !lay.found {
        return;
    }
    let helpers = session_helpers(ctx, tree);
    let tag = tree
        .focus
        .and_then(|i| tree.all.get(i))
        .map_or("", |n| n.shown());
    let my2 = (wall.y_a + lay.y_top) / 2.0;
    if !hs.is_empty() {
        let d = [
            Seg::M(0.0, wall.y_a),
            Seg::C(0.0, my2 + 24.0, lay.gcx, my2 - 24.0, lay.gcx, lay.y_top),
        ];
        push_curve(out, &d, colors::WORK, 5.0, Some(0.4));
    }
    for q in hs {
        let my3 = (wall.wall_bottom + q.y) / 2.0 + 4.0;
        let cx = js::r1(q.cx);
        let d = [
            Seg::M(lay.hx0, wall.wall_bottom + 2.0),
            Seg::C(lay.hx0, my3 + 14.0, cx, my3 - 14.0, cx, q.y),
        ];
        let (col, w) = if q.run {
            (colors::WORK, 2.6)
        } else {
            ("#c3c9d2", 1.3)
        };
        push_curve(out, &d, col, w, None);
    }
    for e in parts {
        for q in e.src.iter().filter_map(|&i| hs.get(i)) {
            let y0 = q.y + q.hh;
            let my4 = (y0 + e.y) / 2.0;
            let qx = js::r1(q.cx);
            let ex = js::r1(e.cx);
            let d = [
                Seg::M(qx, y0),
                Seg::C(qx, my4 + 12.0, ex, my4 - 12.0, ex, e.y),
            ];
            let (col, w) = if q.run {
                ("#6f7d8f", 1.7)
            } else {
                ("#cdd2d9", 1.1)
            };
            push_curve(out, &d, col, w, None);
        }
    }
    for q in hs {
        draw_helper(helper_of(helpers, q), q, out);
    }
    if let Some(mq) = &lay.more {
        let y = lay.y_h + if lay.two { 0.0 } else { (HH - 28.0) / 2.0 };
        put_plain(out, "hp:more", "hdone", (mq.x + lay.h_off, y), (mq.w, 28.0));
        out.list.open(
            Tag::Rect,
            &[
                (Attr::X, Val::Num(0.0)),
                (Attr::Y, Val::Num(0.0)),
                (Attr::Width, Val::Num(js::r1(mq.w))),
                (Attr::Height, Val::Num(28.0)),
                (Attr::Rx, Val::Num(14.0)),
                (Attr::Fill, Val::Str("#fff")),
                (Attr::Stroke, Val::Str("#c3c9d2")),
                (Attr::StrokeDasharray, Val::Str("4 3")),
            ],
        );
        out.list.end();
        let at = (mq.w / 2.0, 18.6);
        put_t(
            out,
            at,
            &mq.label,
            (13.0, 600.0, colors::GREY),
            Some("middle"),
            false,
        );
        out.list.end();
    }
    let title = fit(
        ctx.measure,
        &format!("Helpers of {tag}"),
        14.5,
        700.0,
        TITLE_W,
    );
    draw_labels(&title, hs, lay, parts, wall, out);
    for e in parts {
        draw_part(e, out);
    }
}

/// One helper's node (`hp:`).
fn draw_helper(h: Option<&Helper>, q: &HelperSlot, out: &mut Out) {
    let kind = h.map_or("", |h| h.kind.as_str());
    let model = h.map_or("", |h| h.model.as_str());
    let id = h.map_or("", |h| h.id.as_str());
    let node = if q.run { "hrun" } else { "hdone" };
    put_plain(out, &format!("hp:{id}"), node, (q.x, q.y), (q.w, q.hh));
    let mid = q.w / 2.0;
    if q.run {
        rect(
            out,
            (q.w, q.hh),
            24.0,
            colors::WORK_BG,
            (colors::WORK, Some(2.2)),
        );
        let ink = (15.5, 600.0, colors::INK);
        put_t(out, (mid, 21.5), kind, ink, Some("middle"), false);
        let grey = (13.5, 400.0, colors::GREY);
        put_t(out, (mid, 39.0), model, grey, Some("middle"), false);
    } else {
        rect(out, (q.w, q.hh), 14.0, colors::SOFT, ("#d9dde3", None));
        let grey = (13.0, 400.0, colors::GREY);
        put_t(out, (mid, 18.6), &q.label, grey, Some("middle"), false);
    }
    out.list.end();
}

/// The most width the title of the helpers' label has before it is cut, in px.
const TITLE_W: f64 = 260.0;

/// `lab:helpers` and `lab:parts`.
fn draw_labels(
    title: &str,
    hs: &[HelperSlot],
    lay: &HelperLayout,
    parts: &[PartSlot],
    wall: &Wall,
    out: &mut Out,
) {
    let lab_x = -wall.wall_w / 2.0 - 16.0;
    let head = (14.5, 700.0, colors::GREY);
    if hs.is_empty() {
        let at = (lab_x, lay.y_h - 26.0);
        put_plain(out, "lab:helpers", "lab", at, (260.0, 20.0));
        put_t(out, (0.0, 14.0), title, head, None, false);
        let faint = (13.5, 400.0, colors::FAINT);
        put_t(out, (0.0, 44.0), "none started yet", faint, None, false);
        out.list.end();
    } else {
        let at = (lab_x, lay.y_h - 26.0);
        put_plain(out, "lab:helpers", "lab", at, (200.0, 20.0));
        put_t(out, (0.0, 14.0), title, head, None, true);
        if hs.iter().any(|q| !q.run) {
            let y = 26.0 + if lay.two { 18.5 } else { HH / 2.0 + 4.5 };
            let faint = (13.0, 400.0, colors::FAINT);
            put_t(out, (lay.h_off - lab_x, y), "finished", faint, None, false);
        }
        if hs.iter().any(|q| q.run) {
            let y = 26.0 + lay.hrow + HH / 2.0 + 4.5;
            let work = (13.0, 600.0, colors::WORK);
            let x = lay.h_off + lay.run_cap_x - lab_x;
            put_t(out, (x, y), "running now", work, None, false);
        }
        out.list.end();
        out.bb.ext(
            js::min(lab_x, lay.h_off),
            lay.y_h - 26.0,
            lay.h_off + lay.h_w,
            lay.y_h + lay.hrow + HH,
        );
    }
    if let Some(first) = parts.first() {
        let at = (js::min(lab_x, first.x), first.y - 30.0);
        put_plain(out, "lab:parts", "lab", at, (160.0, 20.0));
        put_t(out, (0.0, 14.0), "Parts they touch", head, None, true);
        out.list.end();
    }
}

/// One part node.
fn draw_part(e: &PartSlot, out: &mut Out) {
    let label = match e.file.as_deref() {
        Some(f) if !f.is_empty() => f,
        _ => e.name.as_str(),
    };
    out.begin_put(&Put {
        key: &format!("p:{}", e.id),
        kind: "part",
        x: e.x,
        y: e.y,
        w: e.w,
        h: 34.0,
        act: &format!("p:{}", e.id),
        back: false,
        tip: &format!("{label} \u{b7} click opens it at the side"),
    });
    let (stroke, sw) = if e.run {
        ("#6f7d8f", 1.8)
    } else {
        ("#d3d8df", 1.2)
    };
    out.list.open(
        Tag::Rect,
        &[
            (Attr::Class, Val::Str("hit")),
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(js::r1(e.w))),
            (Attr::Height, Val::Num(34.0)),
            (Attr::Rx, Val::Num(7.0)),
            (Attr::Fill, Val::Str("#fff")),
            (Attr::Stroke, Val::Str(stroke)),
            (Attr::StrokeWidth, Val::Num(sw)),
        ],
    );
    out.list.end();
    let icon_col = if e.run { colors::GREY } else { colors::FAINT };
    icon(&mut out.list, &e.group, 11.0, 9.0, icon_col);
    let (weight, fill) = if e.run {
        (600.0, colors::INK)
    } else {
        (400.0, colors::FAINT)
    };
    put_t(
        out,
        (32.0, 22.5),
        &e.name,
        (14.0, weight, fill),
        None,
        false,
    );
    out.list.end();
}
