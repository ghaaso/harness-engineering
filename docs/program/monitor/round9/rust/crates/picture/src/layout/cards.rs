//! The session nodes (draw.js "session nodes" and "what he can do with the opened session"): a card for an open or
//! picked session (state chip, title lines, step or report, helpers, failure badge), a pill for the rest (mark, tag,
//! fitted title, failure label), the rails' dot, the `s:` boxes, and beside an opened session its actions (`op:`)
//! and, in history, the start times of it and its ancestors (`tm:`).

use super::draw::{Attr, DrawList, Tag, Val};
use super::hits::{Bounds, BoxKind, HitBox};
use super::js;
use super::shapes::{TextSpec, colors, text as put_text, tri};
use super::text::{day_name, dur, hm, tw};
use super::tree::{SessionNode, Tree};
use super::{Ctx, Out, Put};

fn rect(list: &mut DrawList, attrs: &[(Attr, Val<'_>)]) {
    list.open(Tag::Rect, attrs);
    list.end();
}

fn circle(list: &mut DrawList, attrs: &[(Attr, Val<'_>)]) {
    list.open(Tag::Circle, attrs);
    list.end();
}

/// `text(x, y, t, size, weight, fill, anchor)`.
fn label(
    list: &mut DrawList,
    at: (f64, f64),
    t: &str,
    style: (f64, f64, &str),
    anchor: Option<&str>,
) {
    put_text(
        list,
        &TextSpec {
            x: at.0,
            y: at.1,
            text: t,
            size: style.0,
            weight: style.1,
            fill: style.2,
            anchor,
            halo: false,
        },
    );
}

/// The `<g class="ev" data-ev="failed|tag|ids">` that opens what failed; the caller writes the rest and ends it.
fn open_failed(list: &mut DrawList, n: &SessionNode) {
    let ev = format!("failed|{}|{}", n.tag, n.fail_ids.join(","));
    list.open(
        Tag::G,
        &[(Attr::Class, Val::Str("ev")), (Attr::DataEv, Val::Str(&ev))],
    );
    list.open(Tag::Title, &[]);
    list.content("Open what failed");
    list.end();
}

/// The state-dependent colours of a card: stroke, fill, stroke width, chip.
fn card_colors(waiting: bool, working: bool) -> (&'static str, &'static str, f64, &'static str) {
    if waiting {
        (colors::WAIT, colors::WAIT_BG, 3.0, colors::WAIT)
    } else if working {
        (colors::WORK, colors::WORK_BG, 2.2, colors::WORK)
    } else {
        ("#b5bdc8", "#fafbfc", 1.5, colors::QUIET)
    }
}

/// The state text at the card's right edge, with its mark.
fn card_status(ctx: &Ctx<'_>, n: &SessionNode, list: &mut DrawList) {
    let (m, now) = (ctx.measure, ctx.cfg.now);
    let waiting = n.state == "waiting";
    let working = n.state == "working";
    let xs = n.x.and_then(|i| ctx.state.sessions.get(i));
    let session = ctx.day.sessions.get(n.session);
    let stx = n.w - 12.0;
    if waiting {
        let from = xs
            .and_then(|x| x.wait.as_ref())
            .map_or(f64::NAN, |w| w.from);
        let wl = format!("waits for you · {}", dur(now - from));
        label(
            list,
            (stx, 25.5),
            &wl,
            (14.0, 700.0, colors::WAIT),
            Some("end"),
        );
        let px = js::r1(stx - tw(m, &wl, 14.0, 700.0) - 15.0);
        for x in [px, px + 6.4] {
            rect(
                list,
                &[
                    (Attr::X, Val::Num(x)),
                    (Attr::Y, Val::Num(14.0)),
                    (Attr::Width, Val::Num(3.6)),
                    (Attr::Height, Val::Num(12.0)),
                    (Attr::Fill, Val::Str(colors::WAIT)),
                ],
            );
        }
    } else if working {
        label(
            list,
            (stx, 25.5),
            "working",
            (13.5, 600.0, colors::WORK),
            Some("end"),
        );
        circle(
            list,
            &[
                (
                    Attr::Cx,
                    Val::Num(js::r1(stx - tw(m, "working", 13.5, 600.0) - 10.0)),
                ),
                (Attr::Cy, Val::Num(21.0)),
                (Attr::R, Val::Num(4.5)),
                (Attr::Fill, Val::Str(colors::WORK)),
            ],
        );
    } else if !n.open {
        let since = xs.and_then(|x| x.since).filter(|v| js::truthy(*v));
        let at = since
            .or_else(|| session.and_then(|s| s.end).filter(|v| js::truthy(*v)))
            .unwrap_or(now);
        let verb = if xs.is_some_and(|x| x.stopped) {
            "stopped"
        } else {
            "ended"
        };
        let t = format!("{verb} {}", hm(ctx.day, at));
        label(
            list,
            (stx, 25.5),
            &t,
            (13.5, 400.0, colors::GREY),
            Some("end"),
        );
    } else {
        let mut last = session.map_or(0.0, |s| s.start);
        if let Some(s) = session {
            for g in s.segs.iter().filter(|g| g[1] <= now) {
                last = js::max(last, g[1]);
            }
            for h in s.helpers.iter().filter(|h| h.end <= now) {
                last = js::max(last, h.end);
            }
        }
        let t = format!("quiet {}", dur(now - last));
        label(
            list,
            (stx, 25.5),
            &t,
            (13.5, 400.0, colors::GREY),
            Some("end"),
        );
    }
}

/// `cardHtml(n)`.
pub fn card(ctx: &Ctx<'_>, n: &SessionNode, list: &mut DrawList) {
    let m = ctx.measure;
    let waiting = n.state == "waiting";
    let working = n.state == "working";
    let (stroke, fill, sw, chip) = card_colors(waiting, working);
    rect(
        list,
        &[
            (Attr::Class, Val::Str("hit")),
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(n.w)),
            (Attr::Height, Val::Num(n.h)),
            (Attr::Rx, Val::Num(11.0)),
            (Attr::Fill, Val::Str(fill)),
            (Attr::Stroke, Val::Str(stroke)),
            (Attr::StrokeWidth, Val::Num(sw)),
        ],
    );
    let tg_w = tw(m, &n.tag, 13.5, 700.0) + 16.0;
    rect(
        list,
        &[
            (Attr::X, Val::Num(10.0)),
            (Attr::Y, Val::Num(9.0)),
            (Attr::Width, Val::Num(js::r1(tg_w))),
            (Attr::Height, Val::Num(23.0)),
            (Attr::Rx, Val::Num(6.0)),
            (Attr::Fill, Val::Str(chip)),
        ],
    );
    label(
        list,
        (10.0 + tg_w / 2.0, 25.5),
        &n.tag,
        (13.5, 700.0, "#fff"),
        Some("middle"),
    );
    card_status(ctx, n, list);
    let mut ty = 52.0;
    let title_fill = if working || waiting {
        colors::INK
    } else {
        colors::GREY
    };
    for l in &n.title_lines {
        label(list, (12.0, ty), l, (15.5, 600.0, title_fill), None);
        ty += 19.0;
    }
    if waiting {
        ty += 1.0;
        for l in &n.report_lines {
            label(list, (12.0, ty), l, (13.5, 400.0, colors::INK), None);
            ty += 17.0;
        }
    } else if !n.step_line.is_empty() || n.open {
        if !n.step_line.is_empty() {
            label(
                list,
                (12.0, ty - 1.0),
                &n.step_line,
                (13.5, 400.0, colors::GREY),
                None,
            );
        }
        ty += 19.0;
    }
    if js::truthy(n.hr) {
        let mut i = 0.0;
        while i < n.hr {
            circle(
                list,
                &[
                    (Attr::Cx, Val::Num(17.0 + i * 13.0)),
                    (Attr::Cy, Val::Num(ty - 5.0)),
                    (Attr::R, Val::Num(4.6)),
                    (Attr::Fill, Val::Str(colors::WORK)),
                ],
            );
            i += 1.0;
        }
        let noun = if js::feq(n.hr, 1.0) {
            "helper"
        } else {
            "helpers"
        };
        let t = format!("{} {noun}", n.hr);
        label(
            list,
            (17.0 + n.hr * 13.0 + 1.0, ty - 0.5),
            &t,
            (13.0, 400.0, colors::GREY),
            None,
        );
    } else if n.open && js::truthy(n.hd) {
        let noun = if js::feq(n.hd, 1.0) {
            "helper finished"
        } else {
            "helpers finished"
        };
        let t = format!("{} {noun}", n.hd);
        label(
            list,
            (12.0, ty - 0.5),
            &t,
            (13.0, 400.0, colors::FAINT),
            None,
        );
    }
    if !n.unseen_fail_names.is_empty() {
        let ft = format!("{} failed", n.unseen_fail_names.join(", "));
        let fw = js::r1(tw(m, &ft, 13.0, 700.0) + 34.0);
        let fy0 = n.h - 12.0;
        open_failed(list, n);
        rect(
            list,
            &[
                (Attr::X, Val::Num(12.0)),
                (Attr::Y, Val::Num(fy0)),
                (Attr::Width, Val::Num(fw)),
                (Attr::Height, Val::Num(24.0)),
                (Attr::Rx, Val::Num(12.0)),
                (Attr::Fill, Val::Str(colors::FAIL)),
                (Attr::Stroke, Val::Str(colors::FAIL)),
                (Attr::StrokeWidth, Val::Num(1.6)),
            ],
        );
        tri(list, 27.0, fy0 + 12.0, 5.5, "#fff", None);
        label(list, (38.0, fy0 + 16.6), &ft, (13.0, 700.0, "#fff"), None);
        list.end();
    }
}

/// The mark at the left of a pill: a triangle, a dot or the two bars of a wait.
fn pill_mark(list: &mut DrawList, n: &SessionNode) {
    let fails = !n.unseen_fail_names.is_empty();
    let past = !n.past_fail.is_empty();
    if fails {
        tri(list, 16.0, 13.0, 5.5, colors::FAIL, None);
    } else if past {
        tri(list, 16.0, 13.0, 5.2, "#fff", Some(colors::FAIL));
    } else if n.state == "working" {
        circle(
            list,
            &[
                (Attr::Cx, Val::Num(15.5)),
                (Attr::Cy, Val::Num(13.0)),
                (Attr::R, Val::Num(4.5)),
                (Attr::Fill, Val::Str(colors::WORK)),
            ],
        );
    } else if n.state == "waiting" {
        for x in [11.0, 17.0] {
            rect(
                list,
                &[
                    (Attr::X, Val::Num(x)),
                    (Attr::Y, Val::Num(7.5)),
                    (Attr::Width, Val::Num(3.4)),
                    (Attr::Height, Val::Num(11.0)),
                    (Attr::Fill, Val::Str(colors::WAIT)),
                ],
            );
        }
    } else if n.open {
        circle(
            list,
            &[
                (Attr::Cx, Val::Num(15.5)),
                (Attr::Cy, Val::Num(13.0)),
                (Attr::R, Val::Num(4.0)),
                (Attr::Fill, Val::Str("none")),
                (Attr::Stroke, Val::Str(colors::QUIET)),
                (Attr::StrokeWidth, Val::Num(1.6)),
            ],
        );
    }
}

/// `pillHtml(n)`.
pub fn pill(ctx: &Ctx<'_>, n: &SessionNode, list: &mut DrawList) {
    let m = ctx.measure;
    let fails = !n.unseen_fail_names.is_empty();
    let past = !n.past_fail.is_empty();
    let working = n.state == "working";
    let waiting = n.state == "waiting";
    let stroke = if fails || past {
        colors::FAIL
    } else if working {
        colors::WORK
    } else if waiting {
        colors::WAIT
    } else if n.open {
        "#b5bdc8"
    } else {
        "#d9dde3"
    };
    let fill = if working {
        colors::WORK_BG
    } else if waiting {
        colors::WAIT_BG
    } else {
        colors::SOFT
    };
    let strong = fails || past || working || waiting;
    rect(
        list,
        &[
            (Attr::Class, Val::Str("hit")),
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(js::r1(n.pill_w))),
            (Attr::Height, Val::Num(n.h)),
            (Attr::Rx, Val::Num(13.0)),
            (Attr::Fill, Val::Str(fill)),
            (Attr::Stroke, Val::Str(stroke)),
            (Attr::StrokeWidth, Val::Num(if strong { 1.6 } else { 1.0 })),
        ],
    );
    pill_mark(list, n);
    let tc = if n.open { colors::INK } else { colors::GREY };
    label(list, (10.0 + n.mark, 17.8), &n.tag, (13.0, 700.0, tc), None);
    label(
        list,
        (10.0 + n.mark + tw(m, &n.tag, 13.0, 700.0) + 7.0, 17.8),
        &n.title_fit,
        (13.0, 400.0, colors::GREY),
        None,
    );
    if fails {
        open_failed(list, n);
        rect(
            list,
            &[
                (Attr::X, Val::Num(js::r1(n.pill_w + 3.0))),
                (Attr::Y, Val::Num(2.0)),
                (Attr::Width, Val::Num(js::r1(n.badge_w))),
                (Attr::Height, Val::Num(22.0)),
                (Attr::Rx, Val::Num(5.0)),
                (Attr::Fill, Val::Str("#fff")),
                (Attr::FillOpacity, Val::Num(0.0)),
                (Attr::Stroke, Val::Str("none")),
            ],
        );
        let t = format!("{} failed", n.unseen_fail_names.join(", "));
        label(
            list,
            (n.pill_w + 7.0, 17.8),
            &t,
            (13.0, 600.0, colors::FAIL),
            None,
        );
        list.end();
    }
}

/// The rails' dot at the session's line, inside its node.
fn rail_dot(out: &mut Out, n: &SessionNode, x: f64) {
    let unseen = !n.unseen_fail_names.is_empty();
    let dc = if unseen {
        colors::FAIL
    } else if n.state == "working" {
        colors::WORK
    } else if n.state == "waiting" {
        colors::WAIT
    } else if n.open {
        "#fff"
    } else {
        "#aab2bd"
    };
    let edge = if dc == "#fff" { colors::QUIET } else { "#fff" };
    circle(
        &mut out.list,
        &[
            (Attr::Cx, Val::Num(js::r1(n.rx - x))),
            (Attr::Cy, Val::Num(n.dy)),
            (Attr::R, Val::Num(5.2)),
            (Attr::Fill, Val::Str(dc)),
            (Attr::Stroke, Val::Str(edge)),
            (Attr::StrokeWidth, Val::Num(1.6)),
        ],
    );
    out.bb.ext(n.rx - 7.0, n.y, n.rx + 7.0, n.y + n.h);
}

/// Every shown session as a node, in `shown` order; sets `x0`.
pub fn draw_sessions(ctx: &Ctx<'_>, tree: &mut Tree, out: &mut Out) {
    let shown = tree.shown.clone();
    for i in shown {
        let Some(n) = tree.all.get(i).cloned() else {
            continue;
        };
        let half = if n.card { n.w } else { n.pill_w };
        let x = n.cx - half / 2.0;
        let unseen = !n.unseen_fail_names.is_empty();
        let earlier = if n.past_fail.is_empty() {
            String::new()
        } else {
            format!(" · {} failed earlier", n.past_fail.join(", "))
        };
        out.begin_put(&Put {
            key: &format!("s:{}", n.id),
            kind: if n.card { "card" } else { "pill" },
            x,
            y: n.y,
            w: n.w,
            h: n.h + if n.card && unseen { 14.0 } else { 0.0 },
            act: &format!("s:{}", n.tag),
            back: false,
            tip: &format!("{} · {}{earlier}", n.tag, n.name),
        });
        if n.card {
            card(ctx, &n, &mut out.list);
        } else {
            pill(ctx, &n, &mut out.list);
        }
        if tree.rails {
            rail_dot(out, &n, x);
        }
        out.list.end();
        if let Some(t) = tree.all.get_mut(i) {
            t.x0 = x;
        }
        out.boxes.push(HitBox {
            kind: BoxKind::Session,
            id: n.id.clone(),
            tag: n.tag.clone(),
            tags: Vec::new(),
            at: Bounds {
                x0: js::r1(x),
                y0: n.y,
                x1: js::r1(x + half),
                y1: n.y + n.h,
            },
        });
    }
}

/// The times of the opened session and its ancestors, in history.
fn draw_times(ctx: &Ctx<'_>, tree: &Tree, foc_w: f64, ops_w: f64, out: &mut Out) {
    let focus = tree.focus;
    for i in tree.anc.iter().copied().chain(focus) {
        let Some(n) = tree.all.get(i) else { continue };
        let prefix = if n.start < tree.day0 {
            let name = day_name(ctx.day, n.start);
            format!("{} ", name.chars().take(3).collect::<String>())
        } else {
            String::new()
        };
        let lab = format!("{prefix}{}", hm(ctx.day, n.start));
        let w = tw(ctx.measure, &lab, 13.0, 400.0) + 8.0;
        let xr = if Some(i) == focus {
            -foc_w / 2.0 - 14.0 - ops_w - 12.0
        } else {
            -n.pill_w / 2.0 - 12.0
        };
        out.begin_put(&Put {
            key: &format!("tm:{}", n.id),
            kind: "time",
            x: xr - w,
            y: n.y + if n.card { 10.5 } else { 2.8 },
            w,
            h: 20.0,
            act: &format!("t:{}", n.start),
            back: false,
            tip: &format!("Play back from {lab}"),
        });
        rect(
            &mut out.list,
            &[
                (Attr::Class, Val::Str("hit")),
                (Attr::X, Val::Num(-4.0)),
                (Attr::Y, Val::Num(0.0)),
                (Attr::Width, Val::Num(js::r1(w + 8.0))),
                (Attr::Height, Val::Num(20.0)),
                (Attr::Rx, Val::Num(5.0)),
                (Attr::Fill, Val::Str("#fff")),
                (Attr::Stroke, Val::Str("#fff")),
            ],
        );
        label(
            &mut out.list,
            (w, 15.0),
            &lab,
            (13.0, 400.0, colors::GREY),
            Some("end"),
        );
        out.list.end();
    }
}

/// Answer, Open in the app and Stop beside the opened session, and its times in history.
pub fn draw_focus_ops(ctx: &Ctx<'_>, tree: &Tree, out: &mut Out) {
    let Some(foc) = tree.focus.and_then(|i| tree.all.get(i)) else {
        return;
    };
    let mut ops: Vec<(&str, &str, bool)> = Vec::new();
    if foc.state == "waiting" {
        ops.push(("answer", "Answer", true));
    }
    ops.push(("app", "Open in the app", false));
    if foc.open {
        ops.push(("stop", "Stop", false));
    }
    let mut oy = foc.y + 2.0;
    let mut ops_w = 0.0_f64;
    for (id, name, primary) in ops {
        let w = tw(ctx.measure, name, 13.5, 600.0) + 28.0;
        ops_w = js::max(ops_w, w);
        out.begin_put(&Put {
            key: &format!("op:{id}"),
            kind: "op",
            x: -foc.w / 2.0 - 14.0 - w,
            y: oy,
            w,
            h: 28.0,
            act: &format!("op:{id}:{}", foc.tag),
            back: false,
            tip: "",
        });
        rect(
            &mut out.list,
            &[
                (Attr::Class, Val::Str("hit")),
                (Attr::X, Val::Num(0.0)),
                (Attr::Y, Val::Num(0.0)),
                (Attr::Width, Val::Num(js::r1(w))),
                (Attr::Height, Val::Num(28.0)),
                (Attr::Rx, Val::Num(14.0)),
                (
                    Attr::Fill,
                    Val::Str(if primary { colors::WAIT } else { "#fff" }),
                ),
                (
                    Attr::Stroke,
                    Val::Str(if primary { colors::WAIT } else { "#b5bdc8" }),
                ),
                (Attr::StrokeWidth, Val::Num(1.5)),
            ],
        );
        let ink = if primary { "#fff" } else { colors::INK };
        label(
            &mut out.list,
            (w / 2.0, 18.8),
            name,
            (13.5, 600.0, ink),
            Some("middle"),
        );
        out.list.end();
        oy += 34.0;
    }
    if ctx.cfg.history {
        draw_times(ctx, tree, foc.w, ops_w, out);
    }
}
