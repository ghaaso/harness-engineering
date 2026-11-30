//! The sessions of the day (draw.js "the sessions of the day", "the tree", "one session"): which sessions are drawn,
//! card or pill and their sizes, rows in start order, columns where a child that takes over keeps its parent's line,
//! the rails when the tree is wider than `maxW` (`rails`), the clock down the side with the owner's absences and the
//! folded quiet stretches (history), and the one-session view with its chain of ancestors and its children beside it.
//! Also the helpers of the opened session (`hs`), which levels 2 and 3 read.

pub mod rails;

use super::draw::{Attr, Tag, Val};
use super::error::LayoutError;
use super::input::Level;
use super::js;
use super::parts::{Gap, quiet_gaps};
use super::shapes::{TextSpec, colors, text as put_text};
use super::text::{day_name, dur, fit, hm, tw, wrap};
use super::{Ctx, Out, Put, uniq};
use std::collections::HashSet;

/// One session as the tree lays it out (`n` of draw.js). Indices point into `Tree::all`; `state` into `st.sessions`.
#[derive(Debug, Clone, Default)]
pub struct SessionNode {
    /// Index into `D.sessions`.
    pub session: usize,
    pub id: String,
    pub tag: String,
    pub name: String,
    pub start: f64,
    /// `working`, `waiting`, `quiet` or `ended`.
    pub state: String,
    pub open: bool,
    /// Index into `st.sessions`; `None` is `EMPTY`.
    pub x: Option<usize>,
    pub kids: Vec<usize>,
    pub parent: Option<usize>,
    pub unseen_fail_names: Vec<String>,
    pub fail_ids: Vec<String>,
    pub past_ids: Vec<String>,
    pub past_fail: Vec<String>,
    /// Opened together with others (`n.pick`).
    pub pick: bool,
    pub card: bool,
    pub w: f64,
    pub h: f64,
    pub title_lines: Vec<String>,
    pub report_lines: Vec<String>,
    pub step_line: String,
    pub title_fit: String,
    pub mark: f64,
    pub pill_w: f64,
    pub badge_w: f64,
    /// Helpers running, helpers finished.
    pub hr: f64,
    pub hd: f64,
    pub deep: bool,
    pub heir: Option<usize>,
    pub col: usize,
    pub y: f64,
    pub cx: f64,
    /// Rails: the line's x and the dot's height in the row.
    pub rx: f64,
    pub dy: f64,
    /// A child drawn beside the opened session.
    pub side: bool,
    /// The left edge the cards section drew it at.
    pub x0: f64,
    /// Each hook's worst result for this session, in the order draw.js set them (`n.hookRes`).
    pub hook_res: Vec<(String, String)>,
}

/// A folded quiet stretch and where its band sits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub gap: Gap,
    /// Still quiet at `now`.
    pub open: bool,
    pub y: f64,
}

/// One helper of the opened session as levels 2 and 3 place it (`q` of draw.js).
#[derive(Debug, Clone, Default)]
pub struct HelperSlot {
    /// Index into the opened session's `helpers`.
    pub helper: usize,
    pub run: bool,
    pub label: String,
    pub w: f64,
    pub hh: f64,
    pub x: f64,
    pub cx: f64,
    pub y: f64,
}

/// What the tree placed, for the sections after it.
#[derive(Debug, Clone, Default)]
pub struct Tree {
    /// The day's sessions in start order (`all`).
    pub all: Vec<SessionNode>,
    /// Indices into `all` of the sessions drawn, in draw order (`shown`).
    pub shown: Vec<usize>,
    /// The opened session (`foc`).
    pub focus: Option<usize>,
    /// The sessions opened together (`GRP`).
    pub group: Option<Vec<usize>>,
    /// The opened session's ancestors, oldest first (`foc.anc`).
    pub anc: Vec<usize>,
    /// The opened tag is not there at this minute (`{missing: true}`).
    pub missing: bool,
    pub day0: f64,
    pub rails: bool,
    pub tree_bottom: f64,
    pub tree_l: f64,
    pub tree_r: f64,
    pub x_you: f64,
    pub y_you: f64,
    pub y_bus: f64,
    pub bus_x: f64,
    pub box_x: f64,
    pub margin_x: f64,
    pub max_col: Option<usize>,
    pub bands: Vec<Band>,
}

/// Card width of a session that is not waiting, of a waiting one, and the pill's height (draw.js `CW`, `WW`, `PILL_H`).
const CW: f64 = 232.0;
const WW: f64 = 300.0;
const PILL_H: f64 = 26.0;
/// Height of a folded stretch's band.
pub const BAND_H: f64 = 28.0;

impl Tree {
    /// A node's number by a reader; `0` for an index that is not there (draw.js would read `undefined`).
    fn val(&self, i: usize, f: fn(&SessionNode) -> f64) -> f64 {
        self.all.get(i).map_or(0.0, f)
    }
}

/// The state of a session at `now` (`n.x`), if it has one.
fn state_of<'a>(ctx: &Ctx<'a>, n: &SessionNode) -> Option<&'a super::input::SessionState> {
    n.x.and_then(|i| ctx.state.sessions.get(i))
}

/// `hookName(id)`.
fn hook_name(ctx: &Ctx<'_>, id: &str) -> String {
    ctx.day
        .parts
        .get(id)
        .map_or_else(|| id.to_string(), |p| p.name.clone())
}

/// The sessions of the day, their parents and children, failures and the opened one(s) (draw.js up to `foc`).
pub fn select_sessions(ctx: &Ctx<'_>) -> Result<Tree, LayoutError> {
    let cfg = ctx.cfg;
    let day0 = (cfg.now / 1440.0).floor() * 1440.0;
    let mut list: Vec<(usize, &super::input::Session)> = ctx
        .day
        .sessions
        .iter()
        .enumerate()
        .filter(|(_, s)| s.start <= cfg.now && s.end.is_none_or(|e| e >= day0))
        .collect();
    list.sort_by(|a, b| js::cmp_num(a.1.start, b.1.start));
    let mut by_id: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for (k, (_, s)) in list.iter().enumerate() {
        by_id.insert(s.id.as_str(), k);
    }
    let mut all: Vec<SessionNode> = Vec::with_capacity(list.len());
    for (si, s) in &list {
        let x = ctx.state.sessions.iter().rposition(|t| t.id == s.id);
        let xs = x.and_then(|i| ctx.state.sessions.get(i));
        let state = xs.map_or("ended", |t| t.state.as_str());
        let failed: Vec<&super::input::Mark> = xs
            .map(|t| t.marks.iter().filter(|m| m.result == "failed").collect())
            .unwrap_or_default();
        let unseen = uniq(failed.iter().map(|m| hook_name(ctx, &m.part)).collect());
        let past_ids: Vec<String> = if cfg.history {
            cfg.failed_earlier
                .as_ref()
                .map(|f| f.get(&s.id).cloned().unwrap_or_default())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let past_fail = uniq(past_ids.iter().map(|p| hook_name(ctx, p)).collect())
            .into_iter()
            .filter(|n| !unseen.contains(n))
            .collect();
        all.push(SessionNode {
            session: *si,
            id: s.id.clone(),
            tag: s.tag.clone(),
            name: s.name.clone(),
            start: s.start,
            state: state.to_string(),
            open: state != "ended",
            x,
            parent: s.parent.as_deref().and_then(|p| by_id.get(p).copied()),
            fail_ids: uniq(failed.iter().map(|m| m.part.clone()).collect()),
            unseen_fail_names: unseen,
            past_ids,
            past_fail,
            ..SessionNode::default()
        });
    }
    let links: Vec<(usize, usize)> = all
        .iter()
        .enumerate()
        .filter_map(|(k, n)| n.parent.map(|p| (p, k)))
        .collect();
    for (p, k) in links {
        if let Some(n) = all.get_mut(p) {
            n.kids.push(k);
        }
    }
    let mut tree = Tree {
        all,
        day0,
        y_you: -78.0,
        y_bus: -34.0,
        ..Tree::default()
    };
    if cfg.level == Level::Session
        && let Some(asked) = cfg.group.as_ref().filter(|g| g.len() > 1)
    {
        let g: Vec<usize> = tree
            .all
            .iter()
            .enumerate()
            .filter(|(_, n)| asked.contains(&n.tag))
            .map(|(k, _)| k)
            .collect();
        if g.len() >= 2 {
            tree.group = Some(g);
        }
    }
    if matches!(cfg.level, Level::Session | Level::Files) && tree.group.is_none() {
        tree.focus = tree.all.iter().position(|n| n.tag == cfg.open);
        tree.missing = tree.focus.is_none();
    }
    Ok(tree)
}

/// `sizeCard(n)`.
pub fn size_card(ctx: &Ctx<'_>, n: &mut SessionNode) {
    let m = ctx.measure;
    let waiting = n.state == "waiting";
    n.card = true;
    n.w = if waiting { WW } else { CW };
    n.title_lines = wrap(m, &n.name, 15.5, 600.0, n.w - 24.0, 2.0);
    let mut h = 37.0 + js::num(n.title_lines.len()) * 19.0;
    let xs = state_of(ctx, n);
    if waiting {
        let report = xs
            .and_then(|x| x.wait.as_ref())
            .map_or("", |w| w.report.as_str());
        n.report_lines = wrap(m, &format!("“{report}”"), 13.5, 400.0, n.w - 24.0, 4.0);
        h += 3.0 + js::num(n.report_lines.len()) * 17.0;
    } else {
        let step = xs.map_or("", |x| x.step.as_str());
        n.step_line = if n.open && !step.is_empty() {
            fit(m, step, 13.5, 400.0, n.w - 24.0)
        } else {
            String::new()
        };
        if !n.step_line.is_empty() || n.open {
            h += 19.0;
        }
    }
    n.hr = xs.map_or(0.0, |x| js::num(x.helpers_running.len()));
    n.hd = xs.map_or(0.0, |x| x.helpers_done);
    if js::truthy(n.hr) || n.open {
        h += 19.0;
    }
    h += 9.0;
    if !n.unseen_fail_names.is_empty() {
        h += 9.0;
    }
    n.h = h;
}

/// `sizePill(n)`.
pub fn size_pill(ctx: &Ctx<'_>, n: &mut SessionNode) {
    let m = ctx.measure;
    n.card = false;
    n.h = PILL_H;
    n.title_fit = fit(m, &n.name, 13.0, 400.0, 122.0);
    n.mark = if !n.unseen_fail_names.is_empty() || !n.past_fail.is_empty() {
        17.0
    } else if n.open {
        15.0
    } else {
        0.0
    };
    n.pill_w =
        10.0 + n.mark + tw(m, &n.tag, 13.0, 700.0) + 7.0 + tw(m, &n.title_fit, 13.0, 400.0) + 11.0;
    n.badge_w = if n.unseen_fail_names.is_empty() {
        0.0
    } else {
        let t = format!("{} failed", n.unseen_fail_names.join(", "));
        7.0 + tw(m, &t, 13.0, 600.0)
    };
    n.w = n.pill_w + n.badge_w;
}

/// `layRows(rails)`: rows in start order, bands for the quiet stretches; sets `tree_bottom`.
pub fn lay_rows(tree: &mut Tree, gaps: &[Band], rails: bool) {
    const ROW: f64 = 29.0;
    const CARD_GAP: f64 = 26.0;
    let (mut row_y, mut row_t) = (0.0_f64, -1e9_f64);
    let mut row_ids: HashSet<usize> = HashSet::new();
    let (mut first, mut bottom, mut tb, mut min_y) = (true, 0.0_f64, 0.0_f64, 0.0_f64);
    let (mut gi, mut prev_card) = (0_usize, false);
    let mut bands: Vec<Band> = Vec::new();
    let shown = tree.shown.clone();
    for &ni in &shown {
        let Some(n) = tree.all.get(ni) else { continue };
        let (start, card, h, parent) = (n.start, n.card, n.h, n.parent);
        let unseen = !n.unseen_fail_names.is_empty();
        while let Some(g) = gaps.get(gi).filter(|g| g.gap.to <= start + 0.05) {
            if !first {
                bands.push(Band {
                    y: bottom + 12.0,
                    ..*g
                });
                min_y = bottom + 12.0 + BAND_H + 14.0;
            }
            gi = gi.saturating_add(1);
        }
        let same = !rails
            && !first
            && min_y <= row_y
            && (start - row_t) <= 3.0
            && !parent.is_some_and(|p| row_ids.contains(&p));
        let mut y = if first {
            0.0
        } else if same {
            row_y
        } else if rails {
            bottom + if card || prev_card { 12.0 } else { 5.0 }
        } else {
            row_y + ROW
        };
        if let (false, Some(pi)) = (rails, parent)
            && let Some(p) = tree.all.get(pi)
        {
            let gap = if p.card {
                CARD_GAP
            } else if p.heir == Some(ni) {
                5.0
            } else {
                12.0
            };
            y = js::max(y, p.y + p.h + gap);
            for &si in &p.kids {
                if si == ni {
                    break;
                }
                let (sc, sy, sh) = (
                    tree.all.get(si).is_some_and(|s| s.card),
                    tree.val(si, |s| s.y),
                    tree.val(si, |s| s.h),
                );
                if sc && !js::feq(y, sy) && y < sy + sh + CARD_GAP {
                    y = sy + sh + CARD_GAP;
                }
            }
        }
        y = js::max(y, min_y);
        if !same || !js::feq(y, row_y) {
            row_y = y;
            row_t = start;
            row_ids.clear();
        }
        row_ids.insert(ni);
        if let Some(n) = tree.all.get_mut(ni) {
            n.y = y;
        }
        tb = js::max(tb, y + h);
        bottom = js::max(bottom, y + h + if card && unseen { 14.0 } else { 0.0 });
        first = false;
        prev_card = card;
    }
    while let Some(g) = gaps.get(gi) {
        bands.push(Band {
            y: bottom + 12.0,
            ..*g
        });
        bottom += 12.0 + BAND_H;
        tb = bottom;
        gi = gi.saturating_add(1);
    }
    tree.bands = bands;
    tree.tree_bottom = tb;
}

/// `take(c, a, b)` of `layCols`.
fn take(occ: &mut Vec<Vec<(f64, f64)>>, c: usize, a: f64, b: f64) {
    while occ.len() <= c {
        occ.push(Vec::new());
    }
    if let Some(v) = occ.get_mut(c) {
        v.push((a, b));
    }
}

/// `isFree(c, a, b)` of `layCols`.
fn is_free(occ: &[Vec<(f64, f64)>], c: usize, a: f64, b: f64) -> bool {
    occ.get(c)
        .is_none_or(|v| !v.iter().any(|p| a < p.1 && b > p.0))
}

/// `place(n, col)` of `layCols`.
fn place(tree: &mut Tree, occ: &mut Vec<Vec<(f64, f64)>>, ni: usize, col: usize) {
    let Some(n) = tree.all.get_mut(ni) else {
        return;
    };
    n.col = col;
    let (y, h, deep, heir, kids) = (n.y, n.h, n.deep, n.heir, n.kids.clone());
    tree.max_col = Some(tree.max_col.map_or(col, |m| m.max(col)));
    take(occ, col, y - 8.0, if deep { 1e9 } else { y + h + 8.0 });
    if let Some(hi) = heir {
        take(occ, col, y, tree.val(hi, |s| s.y));
        place(tree, occ, hi, col);
    }
    for k in kids {
        if Some(k) == heir {
            continue;
        }
        let (ky, kh) = (tree.val(k, |s| s.y), tree.val(k, |s| s.h));
        let kdeep = tree.all.get(k).is_some_and(|s| s.deep);
        let b = if kdeep { 1e9 } else { ky + kh + 8.0 };
        let mut c = col.saturating_add(1);
        while !is_free(occ, c, ky - 22.0, b) {
            c = c.saturating_add(1);
        }
        place(tree, occ, k, c);
    }
}

/// `layCols()`: a column per line of the tree, the heir in its parent's column.
pub fn lay_cols(tree: &mut Tree) {
    let mut occ: Vec<Vec<(f64, f64)>> = Vec::new();
    tree.max_col = None;
    let roots: Vec<usize> = tree
        .shown
        .iter()
        .copied()
        .filter(|&i| tree.all.get(i).is_some_and(|n| n.parent.is_none()))
        .collect();
    for r in roots {
        let col = tree.max_col.map_or(0, |m| m.saturating_add(1));
        place(tree, &mut occ, r, col);
    }
}

/// `hasOpen(n)`: the session or any session it started is not ended.
fn has_open(all: &[SessionNode], i: usize, depth: usize) -> bool {
    all.get(i).is_some_and(|n| {
        n.open
            || (depth < all.len()
                && n.kids
                    .iter()
                    .any(|&k| has_open(all, k, depth.saturating_add(1))))
    })
}

/// The whole tree section: everything from the sessions of the day to the one-session view, with the clock nodes
/// (`tm:`, `aw:`, `band:`, `bandt:`) put into `out`.
pub fn lay_tree(ctx: &Ctx<'_>, out: &mut Out) -> Result<Tree, LayoutError> {
    let mut tree = select_sessions(ctx)?;
    if tree.missing {
        return Ok(Tree {
            missing: true,
            ..Tree::default()
        });
    }
    if tree.focus.is_some() {
        lay_focus(ctx, &mut tree);
        return Ok(tree);
    }
    lay_all(ctx, &mut tree, out);
    Ok(tree)
}

/// The tree of the day (draw.js `if (!foc)`): levels 0 and 1, and sessions opened together.
fn lay_all(ctx: &Ctx<'_>, tree: &mut Tree, out: &mut Out) {
    let cfg = ctx.cfg;
    let (hist, now) = (cfg.history, cfg.now);
    let max_w = cfg.max_w.filter(|w| js::truthy(*w)).unwrap_or(1e9);
    let count = tree.all.len();
    let open: Vec<bool> = (0..count).map(|i| has_open(&tree.all, i, 0)).collect();
    let is_open = |i: usize| open.get(i).copied().unwrap_or(false);
    let mut in_s = vec![false; count];
    let group = tree.group.clone();
    if let Some(g) = &group {
        for &gi in g {
            if let Some(n) = tree.all.get_mut(gi) {
                n.pick = true;
            }
            let mut q = Some(gi);
            let mut steps = 0_usize;
            while let Some(qi) = q {
                if let Some(f) = in_s.get_mut(qi) {
                    *f = true;
                }
                q = tree.all.get(qi).and_then(|n| n.parent);
                steps = steps.saturating_add(1);
                if steps > count {
                    break;
                }
            }
        }
    }
    let marked = |i: usize| in_s.get(i).copied().unwrap_or(false);
    let shown: Vec<usize> = (0..count)
        .filter(|&i| {
            if group.is_some() {
                marked(i)
            } else {
                hist || is_open(i)
            }
        })
        .collect();
    tree.shown.clone_from(&shown);
    for &i in &shown {
        let Some(mut n) = tree.all.get_mut(i).map(std::mem::take) else {
            continue;
        };
        if group.is_some() {
            n.kids.retain(|&k| marked(k));
        } else if !hist {
            n.kids.retain(|&k| is_open(k));
        }
        if if group.is_some() { n.pick } else { n.open } {
            size_card(ctx, &mut n);
        } else {
            size_pill(ctx, &mut n);
        }
        n.deep = n.open && n.card;
        n.heir = if n.deep { None } else { n.kids.last().copied() };
        if let Some(slot) = tree.all.get_mut(i) {
            *slot = n;
        }
    }
    let mut gaps: Vec<Band> = Vec::new();
    let first_start = shown.first().map(|&i| tree.val(i, |s| s.start));
    if let (true, None, Some(first_start)) = (hist, &group, first_start) {
        let q = quiet_gaps(ctx.day, 30.0);
        for g in q.gaps {
            if g.to > first_start && g.from < now {
                let to = js::min(g.to, now);
                if to - g.from >= 30.0 {
                    gaps.push(Band {
                        gap: Gap { from: g.from, to },
                        open: g.to > now,
                        y: 0.0,
                    });
                }
            }
        }
        if let Some(e) = q.end.filter(|e| *e < now - 30.0) {
            gaps.push(Band {
                gap: Gap { from: e, to: now },
                open: true,
                y: 0.0,
            });
        }
    }
    lay_rows(tree, &gaps, false);
    lay_cols(tree);
    let ncols = tree.max_col.map_or(0, |m| m.saturating_add(1));
    let mut cols: Vec<(f64, f64, f64)> = vec![(40.0, 40.0, 0.0); ncols];
    for &i in &shown {
        let Some(n) = tree.all.get(i) else { continue };
        if let Some(c) = cols.get_mut(n.col) {
            c.0 = js::max(c.0, if n.card { n.w / 2.0 } else { n.pill_w / 2.0 });
            c.1 = js::max(
                c.1,
                if n.card {
                    n.w / 2.0
                } else {
                    n.w - n.pill_w / 2.0
                },
            );
        }
    }
    const CG: f64 = 26.0;
    let mut xx = 0.0_f64;
    for c in &mut cols {
        c.2 = xx + c.0;
        xx += c.0 + c.1 + CG;
    }
    let tree_w = js::max(0.0, xx - CG);
    tree.rails = tree_w + if hist { 170.0 } else { 0.0 } > max_w;
    if tree.rails {
        rails::lay_rails(tree, &gaps, hist);
    } else {
        for &i in &shown {
            let x = tree
                .all
                .get(i)
                .and_then(|n| cols.get(n.col))
                .map_or(0.0, |c| c.2);
            if let Some(n) = tree.all.get_mut(i) {
                n.cx = x - tree_w / 2.0;
            }
        }
        tree.tree_l = -tree_w / 2.0;
        tree.tree_r = tree_w / 2.0;
        let roots: Vec<f64> = shown
            .iter()
            .filter_map(|&i| tree.all.get(i))
            .filter(|n| n.parent.is_none())
            .map(|n| n.cx)
            .collect();
        tree.x_you = if roots.is_empty() {
            0.0
        } else {
            (js::min_of(&roots) + js::max_of(&roots)) / 2.0
        };
    }
    if hist && !shown.is_empty() {
        draw_clock(ctx, tree, out);
    }
}

/// One `<rect>` of the nodes' html.
fn rect(out: &mut Out, attrs: &[(Attr, Val<'_>)]) {
    out.list.open(Tag::Rect, attrs);
    out.list.end();
}

/// `text(x, y, t, size, weight, fill, anchor)` into the open node.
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

/// The clock down the side in history: row times, absences, `now`, the folded stretches.
pub fn draw_clock(ctx: &Ctx<'_>, tree: &mut Tree, out: &mut Out) {
    let (m, day, now) = (ctx.measure, ctx.day, ctx.cfg.now);
    let margin_x = tree.tree_l - 14.0;
    tree.margin_x = margin_x;
    let shown = tree.shown.clone();
    let mut last_ly = -1e9_f64;
    for &i in &shown {
        let Some(n) = tree.all.get(i) else { continue };
        let ly = n.y + if n.card { 25.5 } else { 17.8 };
        if ly - last_ly < 15.0 {
            continue;
        }
        last_ly = ly;
        let lab = format!(
            "{}{}",
            if n.start < tree.day0 {
                format!(
                    "{} ",
                    day_name(day, n.start).chars().take(3).collect::<String>()
                )
            } else {
                String::new()
            },
            hm(day, n.start)
        );
        let w = tw(m, &lab, 13.0, 400.0) + 8.0;
        out.begin_put(&Put {
            key: &format!("tm:{}", n.id),
            kind: "time",
            x: margin_x - w,
            y: ly - 15.0,
            w,
            h: 20.0,
            act: &format!("t:{}", n.start),
            back: false,
            tip: &format!("Play back from {lab}"),
        });
        rect(
            out,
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
            out,
            (w, 15.0),
            &lab,
            (13.0, 400.0, colors::GREY),
            Some("end"),
        );
        out.list.end();
    }
    if tree.group.is_some() {
        return;
    }
    let first_start = shown.first().map_or(0.0, |&i| tree.val(i, |s| s.start));
    let mut pts: Vec<(f64, f64)> = shown
        .iter()
        .filter_map(|&i| tree.all.get(i))
        .map(|n| (n.start, n.y + if n.card { 20.0 } else { 13.0 }))
        .collect();
    for b in &tree.bands {
        pts.push((b.gap.from, b.y));
        pts.push((b.gap.to, b.y + BAND_H));
    }
    pts.push((now, tree.tree_bottom + 14.0));
    pts.sort_by(|a, b| js::cmp_num(a.0, b.0));
    let mut mx_run = -1e9_f64;
    for p in &mut pts {
        mx_run = js::max(mx_run, p.1);
        p.1 = mx_run;
    }
    let t_y = |t: f64| -> f64 {
        let first = pts.first().copied().unwrap_or((0.0, 0.0));
        if t <= first.0 {
            return first.1;
        }
        for pair in pts.windows(2) {
            if let [a, b] = pair
                && t <= b.0
            {
                return a.1 + (b.1 - a.1) * (t - a.0) / js::max(0.01, b.0 - a.0);
            }
        }
        pts.last().map_or(0.0, |p| p.1)
    };
    let (mut aw_b, ax) = (-1e9_f64, margin_x - 76.0);
    for a in &day.away {
        if a.back <= first_start || a.left >= now {
            continue;
        }
        let y0 = js::max(t_y(js::max(a.left, first_start)), aw_b + 8.0);
        let y1 = js::max(y0 + 30.0, t_y(js::min(a.back, now)));
        let hh = y1 - y0;
        aw_b = y1;
        out.begin_put(&Put {
            key: &format!("aw:{}", a.left),
            kind: "away",
            x: ax - 70.0,
            y: y0,
            w: 76.0,
            h: hh,
            act: "",
            back: false,
            tip: &format!(
                "You wrote nothing from {} to {}",
                hm(day, a.left),
                hm(day, a.back)
            ),
        });
        rect(
            out,
            &[
                (Attr::X, Val::Num(70.0)),
                (Attr::Y, Val::Num(0.0)),
                (Attr::Width, Val::Num(4.0)),
                (Attr::Height, Val::Num(js::r1(hh))),
                (Attr::Rx, Val::Num(2.0)),
                (Attr::Fill, Val::Str("#9db7f2")),
            ],
        );
        let blue = (12.5, 400.0, "#3b6fd4");
        label(
            out,
            (62.0, js::r1(hh / 2.0 - 2.0)),
            "you away",
            blue,
            Some("end"),
        );
        let spent = dur(js::min(a.back, now) - a.left);
        label(
            out,
            (62.0, js::r1(hh / 2.0 + 12.0)),
            &spent,
            blue,
            Some("end"),
        );
        out.list.end();
    }
    let nl = format!("now {}", hm(day, (now + 1e-6).floor()));
    let nlw = tw(m, &nl, 13.0, 700.0) + 8.0;
    out.begin_put(&Put {
        key: "tm:now",
        kind: "time",
        x: margin_x - nlw,
        y: tree.tree_bottom + 6.0,
        w: nlw,
        h: 20.0,
        act: "",
        back: false,
        tip: "",
    });
    label(
        out,
        (nlw, 15.0),
        &nl,
        (13.0, 700.0, colors::INK),
        Some("end"),
    );
    out.list.end();
    tree.tree_bottom += 28.0;
    let bx0 = margin_x - 150.0;
    for b in tree.bands.clone() {
        draw_band(ctx, tree, out, &b, bx0);
    }
}

/// One folded stretch: the hatched hit area (`band:`) and its label over it (`bandt:`).
fn draw_band(ctx: &Ctx<'_>, tree: &Tree, out: &mut Out, b: &Band, bx0: f64) {
    let (m, day) = (ctx.measure, ctx.day);
    let g = b.gap;
    let t1 = if b.open {
        format!("since {}", hm(day, g.from))
    } else {
        format!("{} to {}", hm(day, g.from), hm(day, g.to))
    };
    let t2 = format!("nothing ran for {}", dur(g.to - g.from));
    let waited: Vec<&str> = day
        .sessions
        .iter()
        .filter(|s| {
            s.waits
                .iter()
                .any(|w| w.0 <= g.from + 10.0 && w.1 >= g.to - 10.0)
        })
        .map(|s| s.tag.as_str())
        .collect();
    let w1 = tw(m, &t1, 13.0, 600.0);
    let w2 = tw(m, &t2, 13.0, 400.0);
    let wt = if waited.is_empty() {
        String::new()
    } else {
        format!("{} waited for you", waited.join(", "))
    };
    let ww = if wt.is_empty() {
        0.0
    } else {
        tw(m, &wt, 12.5, 600.0) + 34.0
    };
    let lw = 12.0 + w1 + 10.0 + w2 + 12.0;
    let tot = lw + if js::truthy(ww) { ww + 8.0 } else { 0.0 };
    let tx = if tree.rails {
        tree.tree_l
    } else {
        js::max(tree.tree_l, -tot / 2.0)
    };
    let right = if tree.rails { tree.bus_x } else { tree.tree_r };
    let bw = js::max(right - bx0, tx + tot + 8.0 - bx0);
    let (go, act) = (format!("Go to {}", hm(day, g.to)), format!("t:{}", g.to));
    out.begin_put(&Put {
        key: &format!("band:{}", g.from),
        kind: "band",
        x: bx0,
        y: b.y,
        w: bw,
        h: BAND_H,
        act: &act,
        back: true,
        tip: &go,
    });
    rect(
        out,
        &[
            (Attr::Class, Val::Str("hit")),
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(js::r1(bw))),
            (Attr::Height, Val::Num(BAND_H)),
            (Attr::Rx, Val::Num(5.0)),
            (Attr::Fill, Val::Str("url(#hatch)")),
            (Attr::Stroke, Val::Str("#e1e4e9")),
        ],
    );
    out.list.end();
    out.begin_put(&Put {
        key: &format!("bandt:{}", g.from),
        kind: "bandt",
        x: tx,
        y: b.y,
        w: tot,
        h: BAND_H,
        act: &act,
        back: false,
        tip: &go,
    });
    rect(
        out,
        &[
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(3.0)),
            (Attr::Width, Val::Num(js::r1(lw))),
            (Attr::Height, Val::Num(BAND_H - 6.0)),
            (Attr::Rx, Val::Num(4.0)),
            (Attr::Fill, Val::Str("#fff")),
        ],
    );
    label(out, (12.0, 18.5), &t1, (13.0, 600.0, colors::INK), None);
    label(
        out,
        (12.0 + w1 + 10.0, 18.5),
        &t2,
        (13.0, 400.0, colors::GREY),
        None,
    );
    if js::truthy(ww) {
        let px = lw + 8.0;
        rect(
            out,
            &[
                (Attr::X, Val::Num(js::r1(px))),
                (Attr::Y, Val::Num(4.0)),
                (Attr::Width, Val::Num(js::r1(ww))),
                (Attr::Height, Val::Num(20.0)),
                (Attr::Rx, Val::Num(10.0)),
                (Attr::Fill, Val::Str(colors::WAIT_BG)),
                (Attr::Stroke, Val::Str(colors::WAIT)),
                (Attr::StrokeWidth, Val::Num(1.3)),
            ],
        );
        for dx in [9.0, 14.5] {
            rect(
                out,
                &[
                    (Attr::X, Val::Num(js::r1(px + dx))),
                    (Attr::Y, Val::Num(9.0)),
                    (Attr::Width, Val::Num(3.0)),
                    (Attr::Height, Val::Num(10.0)),
                    (Attr::Fill, Val::Str(colors::WAIT)),
                ],
            );
        }
        label(
            out,
            (px + 24.0, 18.2),
            &wt,
            (12.5, 600.0, colors::WAIT),
            None,
        );
    }
    out.list.end();
}

/// One session opened: its ancestors above, itself, its children beside it.
pub fn lay_focus(ctx: &Ctx<'_>, tree: &mut Tree) {
    let Some(fi) = tree.focus else { return };
    let mut anc: Vec<usize> = Vec::new();
    let mut q = tree.all.get(fi).and_then(|n| n.parent);
    while let Some(qi) = q {
        if anc.contains(&qi) {
            break;
        }
        anc.insert(0, qi);
        q = tree.all.get(qi).and_then(|n| n.parent);
    }
    let mut fy = 0.0_f64;
    for &ai in &anc {
        if let Some(n) = tree.all.get_mut(ai) {
            size_pill(ctx, n);
            n.cx = 0.0;
            n.y = fy;
        }
        fy += PILL_H + 22.0;
    }
    let mut kids: Vec<usize> = Vec::new();
    let mut ky = 0.0_f64;
    let (mut fh, mut fw) = (0.0_f64, 0.0_f64);
    if let Some(f) = tree.all.get_mut(fi) {
        size_card(ctx, f);
        f.cx = 0.0;
        f.y = fy;
        ky = f.y + 8.0;
        (fh, fw) = (f.h, f.w);
        kids.clone_from(&f.kids);
    }
    for &k in &kids {
        if let Some(n) = tree.all.get_mut(k) {
            size_pill(ctx, n);
            n.side = true;
            n.cx = fw / 2.0 + 58.0 + n.pill_w / 2.0;
            n.y = ky;
        }
        ky += PILL_H + 9.0;
    }
    tree.shown = anc
        .iter()
        .copied()
        .chain([fi])
        .chain(kids.iter().copied())
        .collect();
    tree.tree_bottom = js::max(fy + fh, if kids.is_empty() { 0.0 } else { ky - 9.0 });
    tree.anc = anc;
}

/// `hs`: the opened session's helpers started by `now`, finished first, each by start.
#[must_use]
pub fn focus_helpers(ctx: &Ctx<'_>, tree: &Tree) -> Vec<HelperSlot> {
    let Some(f) = tree.focus.and_then(|i| tree.all.get(i)) else {
        return Vec::new();
    };
    let Some(s) = ctx.day.sessions.get(f.session) else {
        return Vec::new();
    };
    let mut hs: Vec<(usize, bool, f64)> = s
        .helpers
        .iter()
        .enumerate()
        .filter(|(_, h)| h.start <= ctx.cfg.now)
        .map(|(k, h)| (k, f.open && ctx.cfg.now <= h.end, h.start))
        .collect();
    hs.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| js::cmp_num(a.2, b.2)));
    hs.into_iter()
        .map(|(helper, run, _)| HelperSlot {
            helper,
            run,
            ..HelperSlot::default()
        })
        .collect()
}
