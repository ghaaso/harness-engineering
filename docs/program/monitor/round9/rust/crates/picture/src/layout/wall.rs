//! The hooks (draw.js "hooks" and "the hooks, drawn"): the five groups in order, each hook's rows of tags (failed,
//! refused, let through, failed earlier), its width kept from frame to frame (`cfg.mem`), the wrapping of the hooks into
//! rows no wider than `maxW - 32`, which session draws a line to which hook, the anchors of hooks and sessions, and the
//! wall drawn with its heading and captions (`keep`).

use super::draw::{Attr, Seg, Tag, Val};
use super::error::LayoutError;
use super::hits::{Bounds, BoxKind, HitBox, HookAnchor, SessAnchor};
use super::input::{Level, Memory};
use super::js;
use super::shapes::{TextSpec, check, colors, dia, tag_w, text as put_text, tri};
use super::text::tw;
use super::tree::Tree;
use super::{Ctx, Out, Put, uniq};

/// One group of hooks under a caption.
#[derive(Debug, Clone, Copy)]
pub struct HookGroup {
    pub cap: &'static str,
    pub hooks: &'static [&'static str],
}

/// `GROUPS` of draw.js.
pub const GROUPS: [HookGroup; 5] = [
    HookGroup {
        cap: "when a session starts",
        hooks: &["hook:library-start"],
    },
    HookGroup {
        cap: "the session\u{2019}s window",
        hooks: &["hook:window-ceiling"],
    },
    HookGroup {
        cap: "when a helper starts",
        hooks: &[
            "hook:tier-hook",
            "hook:plan-gate",
            "hook:count-gate",
            "hook:fanout-gate",
            "hook:creep-gate",
        ],
    },
    HookGroup {
        cap: "writes to the record",
        hooks: &["hook:record-guard", "hook:journal-watch"],
    },
    HookGroup {
        cap: "what reaches you",
        hooks: &["hook:owner-report"],
    },
];

/// A hook's result for a session, ranked `passed < refused < failed` (`rank`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HookResult {
    Passed,
    Refused,
    Failed,
}

/// The tags in each row of a hook.
#[derive(Debug, Clone, Default)]
pub struct GateRows {
    pub failed: Vec<String>,
    pub refused: Vec<String>,
    pub passed: Vec<String>,
    pub earlier: Vec<String>,
}

/// One hook on the wall (`gates[h]`).
#[derive(Debug, Clone, Default)]
pub struct Gate {
    pub id: String,
    pub name: String,
    /// Index into `GROUPS`.
    pub group: usize,
    pub rows: GateRows,
    pub fired: bool,
    pub worst: Option<HookResult>,
    pub w: f64,
    pub x: f64,
    pub y: f64,
    pub row: usize,
}

/// A run of one group's hooks in one row (`wsegs`).
#[derive(Debug, Clone, Copy, Default)]
pub struct WallSeg {
    pub group: usize,
    pub row: usize,
    pub x0: f64,
    pub x1: f64,
}

/// A line from a session to a hook that stays drawn (`n.hookLines`, `gates[h].inc`).
#[derive(Debug, Clone, Copy)]
pub struct HookLine {
    /// Index into `Tree::all`.
    pub session: usize,
    /// Index into `Wall::gates`.
    pub gate: usize,
    pub result: HookResult,
}

/// What the hooks section placed.
#[derive(Debug, Clone, Default)]
pub struct Wall {
    /// `HOOKS_ON`: levels 0 to 2.
    pub on: bool,
    /// `COMPACT`: level 0.
    pub compact: bool,
    pub gates: Vec<Gate>,
    pub segs: Vec<WallSeg>,
    /// In draw order of their sessions.
    pub lines: Vec<HookLine>,
    pub wall_w: f64,
    pub wall_bottom: f64,
    /// Where lines leave the tree (`yA`).
    pub y_a: f64,
    pub y_wall: f64,
    /// A hook's height (`GH`) and the pitch of wrapped rows (`WP`).
    pub gh: f64,
    pub wp: f64,
    pub n_rows: usize,
}

/// `rank`: `passed` 1, `refused` 2, `failed` 3; any other word has none.
fn rank(result: &str) -> Option<u8> {
    match result {
        "passed" => Some(1),
        "refused" => Some(2),
        "failed" => Some(3),
        _ => None,
    }
}

/// The result a rank word names.
fn result_of(result: &str) -> Option<HookResult> {
    match result {
        "passed" => Some(HookResult::Passed),
        "refused" => Some(HookResult::Refused),
        "failed" => Some(HookResult::Failed),
        _ => None,
    }
}

/// `hookName(id)`: the part's name, or the id.
fn hook_name(ctx: &Ctx<'_>, id: &str) -> String {
    ctx.day
        .parts
        .get(id)
        .map_or_else(|| id.to_string(), |p| p.name.clone())
}

/// One of the four rows of a hook (`ROWS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowKind {
    Failed,
    Refused,
    Passed,
    Earlier,
}

/// `ROWS`: the rows in order with the words written on them.
const ROWS: [(RowKind, &str); 4] = [
    (RowKind::Failed, "failed"),
    (RowKind::Refused, "refused"),
    (RowKind::Passed, "let through"),
    (RowKind::Earlier, "failed earlier"),
];

impl GateRows {
    fn of(&self, kind: RowKind) -> &[String] {
        match kind {
            RowKind::Failed => &self.failed,
            RowKind::Refused => &self.refused,
            RowKind::Passed => &self.passed,
            RowKind::Earlier => &self.earlier,
        }
    }
}

/// The gap after a hook inside its group (`GIN`); after a group's last hook it is `GOUT`.
const GIN: f64 = 12.0;

/// `m[h] = result`: keeps the place of a key that is already there.
fn set_result(m: &mut Vec<(String, String)>, h: &str, result: &str) {
    match m.iter_mut().find(|(k, _)| k == h) {
        Some(slot) => slot.1 = result.to_string(),
        None => m.push((h.to_string(), result.to_string())),
    }
}

/// Every hook's worst result per session, and the tags in each hook's rows.
fn collect_rows(ctx: &Ctx<'_>, tree: &mut Tree, gates: &mut [Gate]) {
    for x in &ctx.state.sessions {
        let node = tree.all.iter().position(|n| n.id == x.id);
        let skip = match tree.focus {
            Some(f) => tree.all.get(f).is_none_or(|n| n.id != x.id),
            None => {
                tree.group.is_some() && !node.and_then(|i| tree.all.get(i)).is_some_and(|n| n.pick)
            }
        };
        if skip {
            continue;
        }
        let mut m: Vec<(String, String)> = Vec::new();
        for h in ctx.cfg.hook_pass.get(&x.id).into_iter().flatten() {
            set_result(&mut m, h, "passed");
        }
        for k in &x.marks {
            let better = match m.iter().find(|(h, _)| *h == k.part) {
                None => true,
                Some((_, cur)) => {
                    matches!((rank(&k.result), rank(cur)), (Some(a), Some(b)) if a > b)
                }
            };
            if better {
                set_result(&mut m, &k.part, &k.result);
            }
        }
        for (h, res) in &m {
            let Some(gate) = gates.iter_mut().find(|g| g.id == *h) else {
                continue;
            };
            match result_of(res) {
                Some(HookResult::Passed) => gate.rows.passed.push(x.tag.clone()),
                Some(HookResult::Refused) => gate.rows.refused.push(x.tag.clone()),
                Some(HookResult::Failed) => gate.rows.failed.push(x.tag.clone()),
                None => {}
            }
        }
        if let Some(n) = node.and_then(|i| tree.all.get_mut(i)) {
            n.hook_res = m;
        }
    }
    if ctx.cfg.history {
        for n in &tree.all {
            let wanted = match tree.focus {
                Some(f) => tree.all.get(f).is_some_and(|o| o.id == n.id),
                None => tree.group.is_none() || n.pick,
            };
            if !wanted {
                continue;
            }
            for h in uniq(n.past_ids.clone()) {
                if let Some(g) = gates.iter_mut().find(|g| g.id == h)
                    && !g.rows.failed.contains(&n.tag)
                {
                    g.rows.earlier.push(n.tag.clone());
                }
            }
        }
    }
}

/// `keepW(g)`: the width kept in `mem` never shrinks.
fn keep_width(mem: &mut Memory, compact: bool, gate: &mut Gate) {
    let key = format!("{}{}", if compact { 'c' } else { 'w' }, gate.id);
    let kept = mem.widths.get(&key).copied().unwrap_or(0.0);
    gate.w = js::max(kept, gate.w);
    mem.widths.insert(key, gate.w);
}

/// The width of each hook and the height of them all (the most rows any has), kept in `mem`.
fn size_gates(ctx: &Ctx<'_>, mem: &mut Memory, wall: &mut Wall) {
    let m = ctx.measure;
    let compact = wall.compact;
    let mut max_rows = 1.0_f64;
    for g in &mut wall.gates {
        g.fired = ctx.cfg.fired.get(&g.id).copied().unwrap_or(false);
        g.worst = if !g.rows.failed.is_empty() {
            Some(HookResult::Failed)
        } else if !g.rows.refused.is_empty() {
            Some(HookResult::Refused)
        } else if !g.rows.passed.is_empty() {
            Some(HookResult::Passed)
        } else {
            None
        };
        if compact {
            let mark = if matches!(g.worst, Some(HookResult::Failed | HookResult::Refused)) {
                19.0
            } else {
                0.0
            };
            g.w = tw(m, &g.name, 14.5, 600.0) + 28.0 + mark;
            keep_width(mem, compact, g);
            continue;
        }
        let mut w = tw(m, &g.name, 15.5, 600.0) + 30.0;
        let mut rows = 0.0_f64;
        for (kind, word) in ROWS {
            let tags = g.rows.of(kind);
            if tags.is_empty() {
                continue;
            }
            rows += 1.0;
            let mut rw = 12.0 + 18.0 + tw(m, word, 13.0, 600.0) + 8.0;
            for t in tags {
                rw += tag_w(m, t) + 5.0;
            }
            w = js::max(w, rw + 7.0);
        }
        if !g.fired {
            w = js::max(w, tw(m, "not fired today", 13.0, 400.0) + 26.0);
        }
        g.w = js::max(w, 112.0);
        keep_width(mem, compact, g);
        max_rows = js::max(max_rows, rows);
    }
    if !compact {
        let kept = mem.rows.filter(|r| js::truthy(*r)).unwrap_or(1.0);
        max_rows = js::max(kept, max_rows);
        mem.rows = Some(max_rows);
        wall.gh = 31.0 + max_rows * 25.0 + 6.0;
    }
}

/// The hooks section up to the anchors: rows, widths (kept in `mem`), wrapping, hook lines, `anchors.hook` and
/// `anchors.sess`. Writes each session's `hook_res`.
pub fn lay_wall(
    ctx: &Ctx<'_>,
    tree: &mut Tree,
    mem: &mut Memory,
    out: &mut Out,
) -> Result<Wall, LayoutError> {
    let level = ctx.cfg.level;
    let on = matches!(level, Level::All | Level::Hooks | Level::Session);
    let mut wall = Wall {
        on,
        compact: level == Level::All,
        y_a: tree.tree_bottom + 8.0,
        y_wall: tree.tree_bottom + 92.0,
        gh: 36.0,
        n_rows: 1,
        ..Wall::default()
    };
    wall.wall_bottom = wall.y_wall;
    if on {
        for (gi, g) in GROUPS.iter().enumerate() {
            for h in g.hooks {
                wall.gates.push(Gate {
                    id: (*h).to_string(),
                    name: hook_name(ctx, h),
                    group: gi,
                    ..Gate::default()
                });
            }
        }
        collect_rows(ctx, tree, &mut wall.gates);
        size_gates(ctx, mem, &mut wall);
        let max_w = ctx.cfg.max_w.filter(|w| js::truthy(*w)).unwrap_or(1e9);
        wrap_rows(&mut wall, max_w - 32.0);
        hook_lines(ctx, tree, &mut wall);
        for g in &wall.gates {
            out.anchors.hook.push((
                g.id.clone(),
                HookAnchor {
                    x: js::r1(g.x + g.w / 2.0),
                    y: g.y,
                    x0: js::r1(g.x),
                    w: js::r1(g.w),
                    h: wall.gh,
                },
            ));
        }
    }
    session_anchors(tree, wall.y_a, out);
    Ok(wall)
}

/// Which session draws a line to which hook (`n.hookLines`), in the order of the sessions drawn.
fn hook_lines(ctx: &Ctx<'_>, tree: &Tree, wall: &mut Wall) {
    let level = ctx.cfg.level;
    let group_len = tree.group.as_ref().map_or(0, Vec::len);
    for &si in &tree.shown {
        let Some(n) = tree.all.get(si) else {
            continue;
        };
        if !n.card || !n.open {
            continue;
        }
        for (h, res) in &n.hook_res {
            let (Some(gate), Some(result)) =
                (wall.gates.iter().position(|g| g.id == *h), result_of(res))
            else {
                continue;
            };
            let draws = if result == HookResult::Failed {
                level != Level::All
            } else {
                matches!(level, Level::Session | Level::Files)
                    && (tree.focus == Some(si)
                        || (tree.group.is_some()
                            && n.pick
                            && (group_len == 2 || result == HookResult::Refused)))
            };
            if draws {
                wall.lines.push(HookLine {
                    session: si,
                    gate,
                    result,
                });
            }
        }
    }
}

/// `anchors.sess`: where a session's lines leave it.
fn session_anchors(tree: &Tree, y_a: f64, out: &mut Out) {
    for &si in &tree.shown {
        let Some(n) = tree.all.get(si) else {
            continue;
        };
        if !n.card {
            continue;
        }
        let anchor = if tree.rails {
            let my = n.y + js::min(n.h / 2.0, 26.0);
            SessAnchor {
                x: tree.bus_x,
                y: my,
                ya: y_a,
                pre: Some([[tree.box_x + n.w, my], [tree.bus_x, my]]),
                tag: n.tag.clone(),
            }
        } else {
            SessAnchor {
                x: js::r1(n.cx),
                y: n.y + n.h,
                ya: y_a,
                pre: None,
                tag: n.tag.clone(),
            }
        };
        out.anchors.sess.push((n.id.clone(), anchor));
    }
    js_key_order(&mut out.anchors.sess);
}

/// The array index a JavaScript object key is, if it is one (`"7"`, not `"07"`).
fn array_index(key: &str) -> Option<u32> {
    let n = key.parse::<u32>().ok()?;
    (n != u32::MAX && n.to_string() == key).then_some(n)
}

/// `Object.keys` order: keys that are array indexes first, ascending, then the others as they were set.
fn js_key_order<T>(entries: &mut [(String, T)]) {
    entries.sort_by_key(|(k, _)| array_index(k).map_or((1_u8, 0_u32), |n| (0, n)));
}

/// The hooks left to right, a new row when the next would pass `max_w` (`WALLMAX`); centres each row.
pub fn wrap_rows(wall: &mut Wall, max_w: f64) {
    let gout = if wall.compact { 22.0 } else { 30.0 };
    let (mut wxp, mut wrow, mut last_gap) = (0.0_f64, 0_usize, 0.0_f64);
    let mut rows_w: Vec<f64> = Vec::new();
    let mut at = 0_usize;
    wall.segs.clear();
    for (gi, g) in GROUPS.iter().enumerate() {
        let mut seg: Option<usize> = None;
        for i in 0..g.hooks.len() {
            let Some(gt) = wall.gates.get_mut(at) else {
                break;
            };
            at = at.saturating_add(1);
            if wxp > 0.0 && wxp + gt.w > max_w {
                rows_w.push(wxp - last_gap);
                wrow = wrow.saturating_add(1);
                wxp = 0.0;
                seg = None;
            }
            let si = *seg.get_or_insert_with(|| {
                wall.segs.push(WallSeg {
                    group: gi,
                    row: wrow,
                    x0: wxp,
                    x1: 0.0,
                });
                wall.segs.len().saturating_sub(1)
            });
            gt.x = wxp;
            gt.row = wrow;
            wxp += gt.w;
            if let Some(s) = wall.segs.get_mut(si) {
                s.x1 = wxp;
            }
            last_gap = if i.saturating_add(1) < g.hooks.len() {
                GIN
            } else {
                gout
            };
            wxp += last_gap;
        }
    }
    rows_w.push(wxp - last_gap);
    wall.n_rows = wrow.saturating_add(1);
    wall.wall_w = js::max_of(&rows_w);
    wall.wp = wall.gh + if wall.compact { 46.0 } else { 72.0 };
    let half = |row: usize| rows_w.get(row).copied().unwrap_or(0.0) / 2.0;
    for g in &mut wall.gates {
        g.x -= half(g.row);
        g.y = wall.y_wall + js::num(g.row) * wall.wp;
    }
    for s in &mut wall.segs {
        s.x0 -= half(s.row);
        s.x1 -= half(s.row);
    }
    wall.wall_bottom = wall.y_wall
        + js::num(wall.n_rows.saturating_sub(1)) * wall.wp
        + wall.gh
        + if wall.compact { 12.0 } else { 30.0 };
}

/// `text(...)` into the open node: `(x, y)`, `(size, weight, fill)`, the anchor.
fn label(out: &mut Out, at: (f64, f64), t: &str, style: (f64, f64, &str), anchor: Option<&str>) {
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
            halo: false,
        },
    );
}

/// The wall's frame, its heading and the group captions, with the areas a result label must keep clear (`keep`).
fn draw_frame(ctx: &Ctx<'_>, wall: &Wall, out: &mut Out) {
    let m = ctx.measure;
    let (wx0, wy0) = (-wall.wall_w / 2.0 - 16.0, wall.y_wall - 36.0);
    let below = js::num(wall.n_rows.saturating_sub(1)) * wall.wp + wall.gh;
    let (frame_h, node_h) = if wall.compact {
        (below + 24.0, 36.0 + below + 12.0)
    } else {
        (below + 44.0, 36.0 + below + 34.0)
    };
    out.begin_put(&Put {
        key: "wall",
        kind: "wall",
        x: wx0,
        y: wy0,
        w: wall.wall_w + 32.0,
        h: node_h,
        act: "",
        back: true,
        tip: "",
    });
    out.list.open(
        Tag::Rect,
        &[
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(24.0)),
            (Attr::Width, Val::Num(js::r1(wall.wall_w + 32.0))),
            (Attr::Height, Val::Num(frame_h)),
            (Attr::Rx, Val::Num(12.0)),
            (Attr::Fill, Val::Str(colors::SOFTER)),
            (Attr::Stroke, Val::Str("#e1e4e9")),
        ],
    );
    out.list.end();
    label(out, (0.0, 15.0), "Hooks", (14.5, 700.0, colors::GREY), None);
    out.keep.push(Bounds {
        x0: wx0,
        y0: wy0 + 2.0,
        x1: wx0 + tw(m, "Hooks", 14.5, 700.0),
        y1: wy0 + 19.0,
    });
    if !wall.compact {
        for s in &wall.segs {
            let Some(group) = GROUPS.get(s.group) else {
                continue;
            };
            let sy = js::num(s.row) * wall.wp;
            let cw = tw(m, group.cap, 13.0, 400.0) / 2.0;
            let cx = (s.x0 + s.x1) / 2.0;
            out.keep.push(Bounds {
                x0: cx - cw,
                y0: wy0 + sy + wall.gh + 46.0,
                x1: cx + cw,
                y1: wy0 + sy + wall.gh + 62.0,
            });
            label(
                out,
                (cx - wx0, sy + wall.gh + 58.0),
                group.cap,
                (13.0, 400.0, colors::GREY),
                Some("middle"),
            );
            if group.hooks.len() > 1 {
                let d = [
                    Seg::M(js::r1(s.x0 - wx0), sy + wall.gh + 42.0),
                    Seg::H(js::r1(s.x1 - wx0)),
                ];
                out.list.open(
                    Tag::Path,
                    &[
                        (Attr::D, Val::Path(&d)),
                        (Attr::Stroke, Val::Str("#cfd4db")),
                        (Attr::StrokeWidth, Val::Num(1.5)),
                    ],
                );
                out.list.end();
            }
        }
    }
    out.list.end();
}

/// The compact chip of a hook (level 0): its name with the mark of its worst result.
fn draw_chip(ctx: &Ctx<'_>, g: &Gate, out: &mut Out) {
    let failed = g.worst == Some(HookResult::Failed);
    let refused = g.worst == Some(HookResult::Refused);
    let mark = if failed || refused { 19.0 } else { 0.0 };
    let nx = (g.w - mark) / 2.0 + mark;
    let name_w = tw(ctx.measure, &g.name, 14.5, 600.0);
    if failed {
        tri(
            &mut out.list,
            nx - name_w / 2.0 - 11.0,
            18.0,
            5.5,
            colors::FAIL,
            None,
        );
    } else if refused {
        dia(
            &mut out.list,
            nx - name_w / 2.0 - 11.0,
            18.0,
            6.0,
            colors::REF,
        );
    }
    let fill = if g.fired { colors::INK } else { colors::FAINT };
    label(
        out,
        (nx, 23.0),
        &g.name,
        (14.5, 600.0, fill),
        Some("middle"),
    );
}

/// What a tag chip says on click: the kind of event it opens, none for a pass.
fn event_of(kind: RowKind) -> Option<&'static str> {
    match kind {
        RowKind::Passed => None,
        RowKind::Refused => Some("refused"),
        RowKind::Failed | RowKind::Earlier => Some("failed"),
    }
}

/// One tag chip of a row at `(x, ry, w)`, wrapped in its event group when it opens something.
fn draw_chip_tag(kind: RowKind, g: &Gate, t: &str, at: (f64, f64, f64), out: &mut Out) {
    let (x, ry, w) = at;
    let ev = event_of(kind);
    if let Some(ev) = ev {
        let data = format!("{ev}|{t}|{}", g.id);
        out.list.open(
            Tag::G,
            &[
                (Attr::Class, Val::Str("ev")),
                (Attr::DataEv, Val::Str(&data)),
            ],
        );
        out.list.open(Tag::Title, &[]);
        out.list.content(if ev == "refused" {
            "Open what was refused"
        } else {
            "Open what failed"
        });
        out.list.end();
    }
    let fill = match kind {
        RowKind::Failed => colors::FAIL,
        RowKind::Refused => colors::REF_BG,
        RowKind::Passed | RowKind::Earlier => "#fff",
    };
    let stroke = match kind {
        RowKind::Failed | RowKind::Earlier => colors::FAIL,
        RowKind::Refused => colors::REF,
        RowKind::Passed => colors::PASS,
    };
    out.list.open(
        Tag::Rect,
        &[
            (Attr::X, Val::Num(js::r1(x))),
            (Attr::Y, Val::Num(ry + 1.0)),
            (Attr::Width, Val::Num(js::r1(w))),
            (Attr::Height, Val::Num(20.0)),
            (Attr::Rx, Val::Num(5.0)),
            (Attr::Fill, Val::Str(fill)),
            (Attr::Stroke, Val::Str(stroke)),
            (Attr::StrokeWidth, Val::Num(1.3)),
        ],
    );
    out.list.end();
    let tag_fill = match kind {
        RowKind::Failed => "#fff",
        RowKind::Earlier => colors::FAIL,
        RowKind::Refused => "#8a5300",
        RowKind::Passed => "#0f6f49",
    };
    label(
        out,
        (x + w / 2.0, ry + 15.4),
        t,
        (12.5, 700.0, tag_fill),
        Some("middle"),
    );
    if ev.is_some() {
        out.list.end();
    }
}

/// One row of a hook (the mark, the word, one chip per tag) at height `ry`.
fn draw_row(ctx: &Ctx<'_>, g: &Gate, kind: RowKind, word: &str, ry: f64, out: &mut Out) {
    let m = ctx.measure;
    let (x0, cy) = (12.0_f64, ry + 11.0);
    match kind {
        RowKind::Failed => tri(&mut out.list, x0 + 6.0, cy, 5.5, colors::FAIL, None),
        RowKind::Earlier => tri(&mut out.list, x0 + 6.0, cy, 5.0, "#fff", Some(colors::FAIL)),
        RowKind::Refused => dia(&mut out.list, x0 + 6.0, cy, 6.0, colors::REF),
        RowKind::Passed => check(&mut out.list, x0, cy, colors::PASS),
    }
    let word_fill = match kind {
        RowKind::Refused => "#9a5d00",
        RowKind::Passed => "#3c7f66",
        RowKind::Failed | RowKind::Earlier => colors::FAIL,
    };
    label(
        out,
        (x0 + 18.0, ry + 15.6),
        word,
        (13.0, 600.0, word_fill),
        None,
    );
    let mut x = x0 + 18.0 + tw(m, word, 13.0, 600.0) + 8.0;
    for t in g.rows.of(kind) {
        let w = tag_w(m, t);
        draw_chip_tag(kind, g, t, (x, ry, w), out);
        x += w + 5.0;
    }
}

/// The inside of a hook at levels 1 and 2: its name, its state and a row for each kind of result it has.
fn draw_full(ctx: &Ctx<'_>, g: &Gate, out: &mut Out) {
    let fill = if g.fired { colors::INK } else { colors::FAINT };
    label(
        out,
        (g.w / 2.0, 23.0),
        &g.name,
        (15.5, 600.0, fill),
        Some("middle"),
    );
    let any = g.worst.is_some() || !g.rows.earlier.is_empty();
    if !g.fired {
        label(
            out,
            (g.w / 2.0, 47.0),
            "not fired today",
            (13.0, 400.0, colors::FAINT),
            Some("middle"),
        );
    } else if !any {
        label(
            out,
            (g.w / 2.0, 47.0),
            "quiet now",
            (13.0, 400.0, colors::GREY),
            Some("middle"),
        );
    }
    let mut ry = 33.0;
    for (kind, word) in ROWS {
        if g.rows.of(kind).is_empty() {
            continue;
        }
        draw_row(ctx, g, kind, word, ry, out);
        ry += 25.0;
    }
}

/// The wall and each hook drawn (`wall`, `h:` nodes), the heading and captions into `keep`, hooks into `boxes`.
pub fn draw_wall(ctx: &Ctx<'_>, wall: &Wall, out: &mut Out) {
    if !wall.on {
        return;
    }
    draw_frame(ctx, wall, out);
    for g in &wall.gates {
        let (stroke, width) = match g.worst {
            Some(HookResult::Failed) => (colors::FAIL, 3.0),
            Some(HookResult::Refused) => (colors::REF, 2.2),
            Some(HookResult::Passed) => (colors::PASS, 1.6),
            None => ("#c3c9d2", 1.6),
        };
        let cap = GROUPS.get(g.group).map_or("", |x| x.cap);
        let tip = format!(
            "{} \u{b7} {}{}",
            g.name,
            cap,
            if wall.compact {
                ""
            } else {
                " \u{b7} click opens it at the side"
            }
        );
        let act = if wall.compact {
            "hooks".to_string()
        } else {
            format!("h:{}", g.id)
        };
        out.begin_put(&Put {
            key: &format!("h:{}", g.id),
            kind: if wall.compact { "chip" } else { "gate" },
            x: g.x,
            y: g.y,
            w: g.w,
            h: wall.gh,
            act: &act,
            back: false,
            tip: &tip,
        });
        let mut attrs = vec![
            (Attr::Class, Val::Str("hit")),
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(js::r1(g.w))),
            (Attr::Height, Val::Num(wall.gh)),
            (Attr::Rx, Val::Num(9.0)),
            (
                Attr::Fill,
                Val::Str(if g.fired { "#fff" } else { colors::SOFTER }),
            ),
            (Attr::Stroke, Val::Str(stroke)),
            (Attr::StrokeWidth, Val::Num(width)),
        ];
        if !g.fired {
            attrs.push((Attr::StrokeDasharray, Val::Str("5 4")));
        }
        out.list.open(Tag::Rect, &attrs);
        out.list.end();
        if wall.compact {
            draw_chip(ctx, g, out);
        } else {
            draw_full(ctx, g, out);
        }
        out.list.end();
        let tags = uniq(
            [
                &g.rows.failed,
                &g.rows.refused,
                &g.rows.passed,
                &g.rows.earlier,
            ]
            .into_iter()
            .flatten()
            .cloned()
            .collect(),
        );
        out.boxes.push(HitBox {
            kind: BoxKind::Hook,
            id: g.id.clone(),
            tag: String::new(),
            tags,
            at: Bounds {
                x0: g.x,
                y0: g.y,
                x1: g.x + g.w,
                y1: g.y + wall.gh,
            },
        });
    }
}
