//! Several sessions opened together at level 2 (draw.js "several sessions opened together"): one sentence on how they
//! relate (who started whom, hooks two or more called, parts shared), each one's helpers in a row with older ones
//! folded, and the parts their helpers touch drawn once with the tags of the sessions that touch them.

use super::draw::{Attr, Tag, Val};
use super::js;
use super::shapes::{TextSpec, colors, icon, tag_w, text as put_text};
use super::text::{MeasureText, fit, tw, wrap};
use super::tree::{SessionNode, Tree};
use super::wall::Wall;
use super::{Ctx, Out, Put, uniq};
use std::cmp::Ordering;
use truth::{Known, Starter, Statement};

/// A part touched by the helpers of one or more of the sessions (`gpm[p]`).
#[derive(Debug, Clone, Default)]
pub struct SharedPart {
    pub id: String,
    pub name: String,
    pub group: String,
    pub file: Option<String>,
    /// The codes of the sessions that touch it: the keys.
    pub tags: Vec<String>,
    /// The words that name those sessions, one for each code.
    pub shown: Vec<String>,
    pub run: bool,
}

/// The most width one session's name has on a part's chip before it is cut, in px.
const CHIP_W: f64 = 130.0;

impl SharedPart {
    /// What each chip of the part says, cut to the chip's width.
    fn chips(&self, m: &dyn MeasureText) -> Vec<String> {
        self.shown
            .iter()
            .map(|s| fit(m, s, 12.5, 700.0, CHIP_W))
            .collect()
    }
}

/// One helper of a session in its row (`q` of draw.js).
#[derive(Debug, Clone)]
struct Chip {
    run: bool,
    label: String,
    w: f64,
}

/// One session's row of helpers (`grows`): the node and its chips, oldest finished first, running last.
#[derive(Debug, Clone)]
struct Row {
    node: usize,
    chips: Vec<Chip>,
}

/// The sessions' helpers and the parts they touch, in the order draw.js meets them.
fn collect(ctx: &Ctx<'_>, tree: &Tree) -> (Vec<SharedPart>, Vec<Row>) {
    let mut parts: Vec<SharedPart> = Vec::new();
    let mut rows: Vec<Row> = Vec::new();
    let now = ctx.cfg.now;
    for &ni in tree.group.as_deref().unwrap_or(&[]) {
        let Some(n) = tree.all.get(ni) else { continue };
        let helpers = ctx
            .day
            .sessions
            .get(n.session)
            .map_or(&[][..], |s| s.helpers.as_slice());
        let mut a: Vec<(&super::input::Helper, bool)> = helpers
            .iter()
            .filter(|h| h.start <= now)
            .map(|h| (h, n.open && now <= h.end))
            .collect();
        a.sort_by(|p, q| {
            p.1.cmp(&q.1)
                .then_with(|| js::cmp_num(p.0.start, q.0.start))
        });
        for (h, run) in &a {
            for pid in &h.parts {
                if pid.starts_with("kind:") {
                    continue;
                }
                let at = match parts.iter().position(|e| &e.id == pid) {
                    Some(at) => at,
                    None => {
                        let known = ctx.day.parts.get(pid);
                        parts.push(SharedPart {
                            id: pid.clone(),
                            name: known.map_or_else(|| pid.clone(), |p| p.name.clone()),
                            group: known.map_or_else(String::new, |p| p.group.clone()),
                            file: known.and_then(|p| p.file.clone()),
                            ..SharedPart::default()
                        });
                        parts.len().saturating_sub(1)
                    }
                };
                if let Some(e) = parts.get_mut(at) {
                    if !e.tags.contains(&n.tag) {
                        e.tags.push(n.tag.clone());
                        e.shown.push(n.shown().to_string());
                    }
                    if *run {
                        e.run = true;
                    }
                }
            }
        }
        let chips = a
            .iter()
            .map(|(h, run)| Chip {
                run: *run,
                label: format!("{} \u{b7} {}", h.kind, h.model),
                w: 0.0,
            })
            .collect();
        rows.push(Row { node: ni, chips });
    }
    (parts, rows)
}

/// A session's starter as the state gives it, with how it is known; not known when the data gave it no state.
fn starter_of(ctx: &Ctx<'_>, n: &SessionNode) -> Known<Starter> {
    n.x.and_then(|i| ctx.state.sessions.get(i))
        .map_or_else(truth::not_sent, |x| x.starter.clone())
}

/// How a starter is said (R-090, BUILD-AUDIT.md B1): him only where a record says so; a session by its tag when it is
/// on show, else by its id and "not on show"; a worked-out starter with its rule; else "starter not known".
fn starter_words(tree: &Tree, k: &Known<Starter>) -> String {
    let who = |s: &Starter| match s {
        Starter::You => "you".to_string(),
        Starter::Session { id } => tree.all.iter().find(|n| n.id == *id).map_or_else(
            || format!("{}, not on show", id.chars().take(8).collect::<String>()),
            |n| n.shown().to_string(),
        ),
    };
    match k {
        Known::Recorded { value, .. } => format!("started by {}", who(value)),
        Known::WorkedOut { value, rule } => {
            format!("started by {} (worked out: {})", who(value), rule.name())
        }
        Known::NotKnown { .. } => "starter not known".to_string(),
    }
}

/// Each session opened together with its starter as known and the words that say it: id, tag, starter, words.
fn group_starters(ctx: &Ctx<'_>, tree: &Tree) -> Vec<(String, String, Known<Starter>, String)> {
    tree.group
        .iter()
        .flatten()
        .filter_map(|&i| tree.all.get(i))
        .map(|n| {
            let k = starter_of(ctx, n);
            let words = starter_words(tree, &k);
            (n.id.clone(), n.shown().to_string(), k, words)
        })
        .collect()
}

/// Who started them, when none of them started another: one phrase when every starter is said alike ("both started by
/// you" only where every record says so; "starters not known" where none is known), else each session's own.
fn starters_said(ctx: &Ctx<'_>, tree: &Tree, both: bool) -> String {
    let said = group_starters(ctx, tree);
    let first = said.first().map(|s| (&s.2, s.3.as_str()));
    let alike = said
        .iter()
        .all(|s| Some(s.3.as_str()) == first.map(|f| f.1));
    match first {
        Some((k, words)) if alike && k.is_known() => {
            format!("{} {words}", if both { "both" } else { "all" })
        }
        Some(_) if alike => "starters not known".to_string(),
        _ => said
            .iter()
            .map(|(_, tag, _, words)| format!("{tag} {words}"))
            .collect::<Vec<_>>()
            .join("; "),
    }
}

/// The sentence `relText`.
#[must_use]
pub fn relation(ctx: &Ctx<'_>, tree: &Tree, wall: &Wall, parts: &[SharedPart]) -> String {
    let grp: Vec<usize> = tree.group.clone().unwrap_or_default();
    let tags: Vec<&str> = grp
        .iter()
        .filter_map(|&i| tree.all.get(i))
        .map(SessionNode::shown)
        .collect();
    let n_sh = parts.iter().filter(|e| e.tags.len() > 1).count();
    let both = grp.len() == 2;
    let sh_h: Vec<String> = wall
        .gates
        .iter()
        .filter(|g| {
            let all: Vec<String> = [
                &g.rows.failed,
                &g.rows.refused,
                &g.rows.passed,
                &g.rows.earlier,
            ]
            .into_iter()
            .flatten()
            .cloned()
            .collect();
            uniq(all).len() > 1
        })
        .map(|g| g.name.clone())
        .collect();
    let mut stt: Vec<String> = Vec::new();
    for &ni in &grp {
        let Some(n) = tree.all.get(ni) else { continue };
        let mut q = n.parent;
        let mut dir = true;
        let mut steps = 0_usize;
        while let Some(qi) = q {
            let Some(qn) = tree.all.get(qi) else { break };
            if qn.pick {
                stt.push(if dir {
                    format!("{} started {}", qn.shown(), n.shown())
                } else {
                    format!("{} comes from {}", n.shown(), qn.shown())
                });
                break;
            }
            q = qn.parent;
            dir = false;
            steps = steps.saturating_add(1);
            if steps > tree.all.len() {
                break;
            }
        }
    }
    let who = if stt.is_empty() {
        starters_said(ctx, tree, both)
    } else {
        let head = stt.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
        if stt.len() > 3 {
            format!("{head} and {} more", stt.len().saturating_sub(3))
        } else {
            head
        }
    };
    let who_called = if sh_h.is_empty() {
        "no hook in common now".to_string()
    } else {
        format!(
            "{}{}",
            if both {
                "both called "
            } else {
                "two or more called "
            },
            sh_h.join(", ")
        )
    };
    let shared = if n_sh == 0 {
        "no part in common".to_string()
    } else {
        format!(
            "{n_sh}{} shared",
            if n_sh == 1 { " part" } else { " parts" }
        )
    };
    let head = if both {
        tags.join(" and ")
    } else {
        format!("{} sessions", grp.len())
    };
    format!("{head}: {who} \u{b7} {who_called} \u{b7} {shared}")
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

/// The comparator of draw.js's sort of the shared parts: more sessions first, then by the first session's place, then
/// by name; it never says equal.
fn part_order(a: &SharedPart, b: &SharedPart, gtags: &[&str]) -> Ordering {
    let place = |p: &SharedPart| {
        p.tags
            .first()
            .and_then(|t| gtags.iter().position(|g| g == t))
            .map_or(-1.0, js::num)
    };
    js::cmp_num(js::num(b.tags.len()), js::num(a.tags.len()))
        .then_with(|| js::cmp_num(place(a), place(b)))
        .then_with(|| js::cmp_str_lt(&a.name, &b.name))
}

/// A stable binary-insertion sort: the comparator may be inconsistent for equal names (as the JavaScript one is), which
/// `slice::sort_by` does not allow.
fn insertion_sort(items: Vec<SharedPart>, gtags: &[&str]) -> Vec<SharedPart> {
    let mut sorted: Vec<SharedPart> = Vec::with_capacity(items.len());
    for pivot in items {
        let (mut left, mut right) = (0_usize, sorted.len());
        while left < right {
            let mid = left.saturating_add(right.saturating_sub(left) / 2);
            let before = sorted
                .get(mid)
                .is_some_and(|m| part_order(&pivot, m, gtags) == Ordering::Less);
            if before {
                right = mid;
            } else {
                left = mid.saturating_add(1);
            }
        }
        sorted.insert(left, pivot);
    }
    sorted
}

/// A helper's chip: a rounded box, a dot when it runs, its label.
fn draw_chip(out: &mut Out, q: &Chip, x: f64) {
    let (fill, stroke, sw) = if q.run {
        (colors::WORK_BG, colors::WORK, 2.0)
    } else {
        (colors::SOFT, "#d9dde3", 1.0)
    };
    out.list.open(
        Tag::Rect,
        &[
            (Attr::X, Val::Num(js::r1(x))),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(js::r1(q.w))),
            (Attr::Height, Val::Num(28.0)),
            (Attr::Rx, Val::Num(14.0)),
            (Attr::Fill, Val::Str(fill)),
            (Attr::Stroke, Val::Str(stroke)),
            (Attr::StrokeWidth, Val::Num(sw)),
        ],
    );
    out.list.end();
    if q.run {
        out.list.open(
            Tag::Circle,
            &[
                (Attr::Cx, Val::Num(js::r1(x + 14.0))),
                (Attr::Cy, Val::Num(14.0)),
                (Attr::R, Val::Num(4.2)),
                (Attr::Fill, Val::Str(colors::WORK)),
            ],
        );
        out.list.end();
    }
    let (dx, weight, fill) = if q.run {
        (24.0, 600.0, colors::INK)
    } else {
        (11.0, 400.0, colors::GREY)
    };
    put_t(
        out,
        (x + dx, 18.6),
        &q.label,
        (13.0, weight, fill),
        None,
        false,
    );
}

/// The most width a session's name has on the head of its row of helpers before it is cut, in px.
const ROW_CHIP_W: f64 = 130.0;

/// One session's row of helpers as a `hg:` node; `g` is the block's left edge, this row's top and the block's width.
fn draw_row(ctx: &Ctx<'_>, tree: &Tree, row: &mut Row, g: (f64, f64, f64), out: &mut Out) {
    let (g_x, gy, g_w) = g;
    let m = ctx.measure;
    let Some(n) = tree.all.get(row.node) else {
        return;
    };
    let chip = fit(m, n.shown(), 13.0, 700.0, ROW_CHIP_W);
    let cw = tw(m, &chip, 13.0, 700.0) + 16.0;
    let mut x = cw + 12.0;
    let mut tot = 0.0_f64;
    for q in &mut row.chips {
        q.w = tw(m, &q.label, 13.0, if q.run { 600.0 } else { 400.0 })
            + 22.0
            + if q.run { 14.0 } else { 0.0 };
        tot += q.w + 8.0;
    }
    let mut more = 0_usize;
    while row.chips.len() > 1 && row.chips.first().is_some_and(|c| !c.run) && x + tot + 90.0 > g_w {
        let first = row.chips.remove(0);
        tot -= first.w + 8.0;
        more = more.saturating_add(1);
    }
    let more_label = format!("+{more} earlier");
    let more_w = tw(m, &more_label, 13.0, 600.0) + 20.0;
    let mut end = x;
    if more > 0 {
        end += more_w + 8.0;
    }
    for q in &row.chips {
        end += q.w + 8.0;
    }
    let folded = if more > 0 {
        format!(" ({more} earlier ones folded)")
    } else {
        String::new()
    };
    out.begin_put(&Put {
        key: &format!("hg:{}", n.id),
        kind: "hrow",
        x: g_x,
        y: gy,
        w: js::max(end, 160.0),
        h: 28.0,
        act: "",
        back: false,
        tip: &format!("Helpers {} has started{folded}", n.shown()),
    });
    let fill = match n.state.as_str() {
        "waiting" => colors::WAIT,
        "working" => colors::WORK,
        _ => colors::QUIET,
    };
    out.list.open(
        Tag::Rect,
        &[
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(2.0)),
            (Attr::Width, Val::Num(js::r1(cw))),
            (Attr::Height, Val::Num(24.0)),
            (Attr::Rx, Val::Num(6.0)),
            (Attr::Fill, Val::Str(fill)),
        ],
    );
    out.list.end();
    put_t(
        out,
        (cw / 2.0, 18.6),
        &chip,
        (13.0, 700.0, "#fff"),
        Some("middle"),
        false,
    );
    if row.chips.is_empty() {
        put_t(
            out,
            (x, 19.0),
            "no helper started",
            (13.0, 400.0, colors::FAINT),
            None,
            false,
        );
    }
    if more > 0 {
        out.list.open(
            Tag::Rect,
            &[
                (Attr::X, Val::Num(js::r1(x))),
                (Attr::Y, Val::Num(0.0)),
                (Attr::Width, Val::Num(js::r1(more_w))),
                (Attr::Height, Val::Num(28.0)),
                (Attr::Rx, Val::Num(14.0)),
                (Attr::Fill, Val::Str("#fff")),
                (Attr::Stroke, Val::Str("#c3c9d2")),
                (Attr::StrokeDasharray, Val::Str("4 3")),
            ],
        );
        out.list.end();
        put_t(
            out,
            (x + more_w / 2.0, 18.6),
            &more_label,
            (13.0, 600.0, colors::GREY),
            Some("middle"),
            false,
        );
        x += more_w + 8.0;
    }
    for q in &row.chips {
        draw_chip(out, q, x);
        x += q.w + 8.0;
    }
    out.list.end();
}

/// A shared part drawn once with the tags of the sessions that touch it; `at` is the block's left edge, the row's top
/// and the place along the row.
fn draw_part(ctx: &Ctx<'_>, e: &SharedPart, at: (f64, f64, f64), out: &mut Out) {
    let m = ctx.measure;
    let sh = e.tags.len() > 1;
    let nw = tw(m, &e.name, 14.0, if sh { 600.0 } else { 400.0 });
    let chips = e.chips(m);
    let w = 32.0 + nw + 8.0 + chips.iter().map(|t| tag_w(m, t) + 4.0).sum::<f64>() + 6.0;
    let (g_x, gy, gpx) = at;
    let label = match e.file.as_deref() {
        Some(f) if !f.is_empty() => f,
        _ => e.name.as_str(),
    };
    out.begin_put(&Put {
        key: &format!("p:{}", e.id),
        kind: "part",
        x: g_x + gpx,
        y: gy,
        w,
        h: 34.0,
        act: &format!("p:{}", e.id),
        back: false,
        tip: &format!(
            "{label} \u{b7} touched by helpers of {} \u{b7} click opens it at the side",
            e.shown.join(", ")
        ),
    });
    out.list.open(
        Tag::Rect,
        &[
            (Attr::Class, Val::Str("hit")),
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(js::r1(w))),
            (Attr::Height, Val::Num(34.0)),
            (Attr::Rx, Val::Num(7.0)),
            (Attr::Fill, Val::Str("#fff")),
            (
                Attr::Stroke,
                Val::Str(if sh { "#3d4a5c" } else { "#d3d8df" }),
            ),
            (Attr::StrokeWidth, Val::Num(if sh { 1.9 } else { 1.2 })),
        ],
    );
    out.list.end();
    icon(
        &mut out.list,
        &e.group,
        11.0,
        9.0,
        if sh { colors::GREY } else { colors::FAINT },
    );
    let (weight, fill) = if sh {
        (600.0, colors::INK)
    } else {
        (400.0, colors::GREY)
    };
    put_t(
        out,
        (32.0, 22.5),
        &e.name,
        (14.0, weight, fill),
        None,
        false,
    );
    let mut tx = 32.0 + nw + 8.0;
    for t in &chips {
        let w1 = tag_w(m, t);
        out.list.open(
            Tag::Rect,
            &[
                (Attr::X, Val::Num(js::r1(tx))),
                (Attr::Y, Val::Num(7.0)),
                (Attr::Width, Val::Num(js::r1(w1))),
                (Attr::Height, Val::Num(20.0)),
                (Attr::Rx, Val::Num(5.0)),
                (Attr::Fill, Val::Str(if sh { "#eef2f8" } else { "#fff" })),
                (Attr::Stroke, Val::Str("#8a95a3")),
                (Attr::StrokeWidth, Val::Num(1.2)),
            ],
        );
        out.list.end();
        put_t(
            out,
            (tx + w1 / 2.0, 21.4),
            t,
            (12.5, 700.0, colors::INK),
            Some("middle"),
            false,
        );
        tx += w1 + 4.0;
    }
    out.list.end();
}

/// A keyed `lab` node; the caller writes its texts and ends it.
fn begin_lab(out: &mut Out, key: &str, at: (f64, f64), size: (f64, f64)) {
    out.begin_put(&Put {
        key,
        kind: "lab",
        x: at.0,
        y: at.1,
        w: size.0,
        h: size.1,
        act: "",
        back: false,
        tip: "",
    });
}

/// The whole block: `lab:rel`, `lab:helpers`, `hg:` rows, `lab:parts`, `p:` nodes. Returns `relText`.
pub fn draw_group(ctx: &Ctx<'_>, tree: &Tree, wall: &Wall, out: &mut Out) -> String {
    let Some(group) = tree.group.as_deref() else {
        return String::new();
    };
    let m = ctx.measure;
    let g_x = -wall.wall_w / 2.0 - 16.0;
    let g_w = js::max(wall.wall_w + 32.0, 460.0);
    let mut gy = wall.wall_bottom + 26.0;
    let (parts, mut rows) = collect(ctx, tree);
    let rel = relation(ctx, tree, wall, &parts);
    // the sentence states each one's starter: each statement carries its record or says it is not known (R-090)
    for (id, tag, k, words) in group_starters(ctx, tree) {
        out.list
            .say_by_mark(Statement::new(format!("{tag} {words}"), Vec::new()).about(id, &k));
    }
    let lines = wrap(m, &rel, 15.0, 600.0, g_w, 3.0);
    let n_lines = js::num(lines.len());
    begin_lab(out, "lab:rel", (g_x, gy), (g_w, n_lines * 21.0));
    for (i, l) in lines.iter().enumerate() {
        let at = (0.0, 15.0 + js::num(i) * 21.0);
        put_t(out, at, l, (15.0, 600.0, colors::INK), None, true);
    }
    out.list.end();
    gy += n_lines * 21.0 + 16.0;
    begin_lab(out, "lab:helpers", (g_x, gy), (200.0, 20.0));
    put_t(
        out,
        (0.0, 14.0),
        "Helpers",
        (14.5, 700.0, colors::GREY),
        None,
        false,
    );
    out.list.end();
    gy += 26.0;
    for row in &mut rows {
        draw_row(ctx, tree, row, (g_x, gy, g_w), out);
        gy += 36.0;
    }
    gy += 12.0;
    let pl0 = "Parts their helpers touch";
    let has = !parts.is_empty();
    begin_lab(
        out,
        "lab:parts",
        (g_x, gy),
        (460.0, if has { 20.0 } else { 46.0 }),
    );
    put_t(
        out,
        (0.0, 14.0),
        pl0,
        (14.5, 700.0, colors::GREY),
        None,
        true,
    );
    if has {
        put_t(
            out,
            (tw(m, pl0, 14.5, 700.0) + 14.0, 14.0),
            "each drawn once, with the sessions that touch it",
            (13.0, 400.0, colors::FAINT),
            None,
            false,
        );
    } else {
        put_t(
            out,
            (0.0, 40.0),
            "none yet",
            (13.5, 400.0, colors::FAINT),
            None,
            false,
        );
    }
    out.list.end();
    gy += 28.0;
    let gtags: Vec<&str> = group
        .iter()
        .filter_map(|&i| tree.all.get(i))
        .map(|n| n.tag.as_str())
        .collect();
    let mut gpx = 0.0_f64;
    for e in &insertion_sort(parts, &gtags) {
        let sh = e.tags.len() > 1;
        let nw = tw(m, &e.name, 14.0, if sh { 600.0 } else { 400.0 });
        let w = 32.0 + nw + 8.0 + e.chips(m).iter().map(|t| tag_w(m, t) + 4.0).sum::<f64>() + 6.0;
        if gpx > 0.0 && gpx + w > g_w {
            gpx = 0.0;
            gy += 42.0;
        }
        draw_part(ctx, e, (g_x, gy, gpx), out);
        gpx += w + 10.0;
    }
    rel
}
