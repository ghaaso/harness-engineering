//! The link lines of level 3 (draw.js "The lines: the links with the most mentions first"): tracks in the gaps beside
//! the columns of files and under a row of folders, 5 px from a file or a folder's border and 7 px from the next track;
//! as many lines as there are tracks (`LMAX`), the most-mentioned links first; each leaves the picked file at its own
//! height, runs on its own track and enters its file from the side, so none crosses a file or another line. Lines go to
//! the `over` buffer; corners are rounded by `rpath`.

use super::draw::{Attr, Layer, Seg, Tag, Val};
use super::files::{Extra, FilePos, Files};
use super::js;
use super::shapes::colors;
use super::{Ctx, Out};
use std::cmp::Ordering;

/// The folder's left padding, right padding and the gap between folders (as the files section lays them out).
const PADL: f64 = 20.0;
const PADR: f64 = 10.0;
const PG: f64 = 14.0;
/// The gap between two columns of files (`LGAP`).
const LGAP: f64 = PADR + PG + PADL;
/// How far a line's end stays from a file (`G`).
const G: f64 = 4.0;

/// The x offsets of the tracks inside the gap between two columns (`TR`); its length is `LMAX`.
#[must_use]
pub fn tracks() -> Vec<f64> {
    let zones = [
        (5.0, PADR - 5.0),
        (PADR + 5.0, PADR + PG - 5.0),
        (PADR + PG + 5.0, LGAP - 5.0),
    ];
    let mut tr = Vec::new();
    for (from, to) in zones {
        let mut g = from;
        while g <= to {
            tr.push(g);
            g += 7.0;
        }
    }
    tr
}

/// How a line reaches its file: in the same folder, under the row to a farther column, or to the next column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    SameColumn,
    UnderRow,
    NextColumn,
}

impl Route {
    /// The `type` of draw.js (0, 1, 2).
    fn rank(self) -> f64 {
        match self {
            Self::SameColumn => 0.0,
            Self::UnderRow => 1.0,
            Self::NextColumn => 2.0,
        }
    }
}

/// One link that gets a line (`c` of draw.js).
#[derive(Debug, Clone)]
pub struct Candidate {
    pub id: String,
    /// Mentions both ways (`n`).
    pub n: f64,
    /// The picked file names it (an arrow toward it) or it names the picked file (dashed, toward the picked file).
    pub out: bool,
    pub route: Route,
    pub up: bool,
    /// Rank among its side's ups or downs (`k`), exit height (`ey`), lane height (`ly`), track x at its file (`tx`).
    pub k: usize,
    pub ey: f64,
    pub ly: f64,
    pub tx: f64,
}

/// `rpath(points)`: a polyline with corners rounded to at most 6 px.
#[must_use]
pub fn rpath(points: &[[f64; 2]]) -> Vec<Seg> {
    let mut d = Vec::new();
    let Some(first) = points.first() else {
        return d;
    };
    d.push(Seg::M(js::r1(first[0]), js::r1(first[1])));
    for (i, b) in points.iter().enumerate().filter(|(i, _)| *i > 0) {
        let a = points.get(i.saturating_sub(1)).unwrap_or(b);
        let c = points.get(i.saturating_add(1));
        let l1 = (b[0] - a[0]).abs() + (b[1] - a[1]).abs();
        let l2 = c.map_or(0.0, |c| (c[0] - b[0]).abs() + (c[1] - b[1]).abs());
        let r = js::min(js::min(6.0, l1 / 2.0), l2 / 2.0);
        let Some(c) = c.filter(|_| r >= 0.5) else {
            d.push(Seg::L(js::r1(b[0]), js::r1(b[1])));
            continue;
        };
        d.push(Seg::L(
            js::r1(b[0] + (a[0] - b[0]) / l1 * r),
            js::r1(b[1] + (a[1] - b[1]) / l1 * r),
        ));
        d.push(Seg::Q(
            js::r1(b[0]),
            js::r1(b[1]),
            js::r1(b[0] + (c[0] - b[0]) / l2 * r),
            js::r1(b[1] + (c[1] - b[1]) / l2 * r),
        ));
    }
    d
}

/// A candidate with the place of its file and the distances the sorting reads.
struct Cand<'a> {
    c: Candidate,
    b: &'a FilePos,
    dx: f64,
    dy: f64,
}

/// `inner(a, b)`: the nearer routes first, then by distance (the order of the exits and of the tracks).
fn inner(a: &Cand<'_>, b: &Cand<'_>) -> Ordering {
    js::cmp_num(a.c.route.rank(), b.c.route.rank()).then_with(|| match a.c.route {
        Route::SameColumn => js::cmp_num(a.dy, b.dy),
        Route::UnderRow => js::cmp_num(b.dx, a.dx).then_with(|| js::cmp_num(b.b.my, a.b.my)),
        Route::NextColumn => js::cmp_num(b.dy, a.dy),
    })
}

/// `TR[i]`, `NaN` when there is no such track (`undefined` in draw.js).
fn track(tr: &[f64], i: Option<usize>) -> f64 {
    i.and_then(|i| tr.get(i)).copied().unwrap_or(f64::NAN)
}

/// One line to the `over` buffer.
fn push_line(out: &mut Out, d: &[Seg], is_out: bool) {
    let before = out.list.layer;
    out.list.set_layer(Layer::Over);
    let mut attrs = vec![(Attr::D, Val::Path(d)), (Attr::Fill, Val::Str("none"))];
    if is_out {
        attrs.push((Attr::Stroke, Val::Str(colors::INK)));
        attrs.push((Attr::StrokeWidth, Val::Num(1.6)));
        attrs.push((Attr::Opacity, Val::Num(0.9)));
        attrs.push((Attr::MarkerEnd, Val::Str("url(#arl)")));
    } else {
        attrs.push((Attr::Stroke, Val::Str("#6b7788")));
        attrs.push((Attr::StrokeWidth, Val::Num(1.5)));
        attrs.push((Attr::StrokeDasharray, Val::Str("6 4")));
        attrs.push((Attr::MarkerEnd, Val::Str("url(#ar)")));
    }
    out.list.open(Tag::Path, &attrs);
    out.list.end();
    out.list.set_layer(before);
}

/// Routes and draws the lines; returns `(lines drawn, links marked)` (`nLines`, `nMarked`).
pub fn draw_tracks(ctx: &Ctx<'_>, files: &Files, out: &mut Out) -> (f64, f64) {
    let sel = ctx.cfg.sel.as_str();
    let place = |id: &str| files.pos.iter().find(|(k, _)| k == id).map(|(_, p)| p);
    let Some(a) = (!sel.is_empty()).then(|| place(sel)).flatten() else {
        return (0.0, 0.0);
    };
    let tr = tracks();
    let lmax = tr.len();
    let row_of = |p: &FilePos| files.folders.get(p.folder).map_or(0, |f| f.row);
    let ci_of = |p: &FilePos| files.folders.get(p.folder).map_or(0, |f| f.ci);
    let mut n_marked = 0.0;
    let mut cands: Vec<Cand<'_>> = Vec::new();
    let named = files.lout.iter().map(|(k, _)| k.as_str());
    let naming = files
        .lin
        .iter()
        .map(|(k, _)| k.as_str())
        .filter(|k| !files.lout.iter().any(|(o, _)| o == k));
    for p in named.chain(naming) {
        let Some(b) = place(p) else {
            continue;
        };
        if p == sel {
            continue;
        }
        n_marked += 1.0;
        let extra = files
            .files
            .iter()
            .find(|e| e.id == p)
            .is_some_and(|e| e.extra != Extra::No);
        if extra || row_of(b) != row_of(a) {
            continue;
        }
        let lo = files.lout.iter().find(|(k, _)| k == p).map(|(_, l)| l.1);
        let li = files.lin.iter().find(|(k, _)| k == p).map(|(_, l)| l.1);
        cands.push(Cand {
            c: Candidate {
                id: p.to_string(),
                n: lo.unwrap_or(0.0) + li.unwrap_or(0.0),
                out: lo.is_some(),
                route: Route::SameColumn,
                up: false,
                k: 0,
                ey: 0.0,
                ly: f64::NAN,
                tx: f64::NAN,
            },
            b,
            dx: 0.0,
            dy: 0.0,
        });
    }
    cands.sort_by(|x, y| js::cmp_num(y.c.n, x.c.n).then_with(|| js::cmp_str_lt(&x.c.id, &y.c.id)));
    cands.truncate(lmax);
    let n_lines = js::num(cands.len());
    for sd in [1.0_f64, -1.0] {
        let mut ls: Vec<Cand<'_>> = Vec::new();
        let rest = std::mem::take(&mut cands);
        for c in rest {
            let side = if c.b.folder == a.folder || c.b.x > a.x {
                1.0
            } else {
                -1.0
            };
            if js::feq(side, sd) {
                ls.push(c);
            } else {
                cands.push(c);
            }
        }
        if ls.is_empty() {
            continue;
        }
        for c in &mut ls {
            c.c.route = if c.b.folder == a.folder {
                Route::SameColumn
            } else if ci_of(c.b).abs_diff(ci_of(a)) == 1 {
                Route::NextColumn
            } else {
                Route::UnderRow
            };
            c.c.up = c.c.route != Route::UnderRow && c.b.my < a.my;
            c.dx = (c.b.x - a.x).abs();
            c.dy = (c.b.my - a.my).abs();
        }
        let mut ups: Vec<usize> = (0..ls.len())
            .filter(|&i| ls.get(i).is_some_and(|c| c.c.up))
            .collect();
        let mut downs: Vec<usize> = (0..ls.len())
            .filter(|&i| ls.get(i).is_some_and(|c| !c.c.up))
            .collect();
        let by_inner = |x: &usize, y: &usize| match (ls.get(*x), ls.get(*y)) {
            (Some(p), Some(q)) => inner(p, q),
            _ => Ordering::Equal,
        };
        ups.sort_by(by_inner);
        downs.sort_by(by_inner);
        for (k, &i) in ups.iter().enumerate() {
            if let Some(c) = ls.get_mut(i) {
                c.c.k = k;
            }
        }
        for (k, &i) in downs.iter().enumerate() {
            if let Some(c) = ls.get_mut(i) {
                c.c.k = k;
            }
        }
        let order: Vec<usize> = ups.iter().chain(downs.iter().rev()).copied().collect();
        let mid = (js::num(order.len()) - 1.0) / 2.0;
        for (i, &ci) in order.iter().enumerate() {
            if let Some(c) = ls.get_mut(ci) {
                c.c.ey = a.my + (js::num(i) - mid) * 8.0;
            }
        }
        let lanes: Vec<usize> = downs
            .iter()
            .copied()
            .filter(|&i| ls.get(i).is_some_and(|c| c.c.route == Route::UnderRow))
            .collect();
        for (i, &li) in lanes.iter().enumerate() {
            let Some(c) = ls.get(li) else {
                continue;
            };
            let (ca, cb) = (ci_of(a), ci_of(c.b));
            let (lo, hi) = (ca.min(cb), ca.max(cb));
            let mut bot = 0.0;
            for f in &files.folders {
                if f.row == row_of(a) && f.ci > lo && f.ci < hi {
                    bot = js::max(bot, f.y + f.h);
                }
            }
            let ly = bot + 8.0 + 7.0 * js::num(lanes.len().saturating_sub(1).saturating_sub(i));
            if let Some(c) = ls.get_mut(li) {
                c.c.ly = ly;
            }
        }
        let mut by_my = lanes;
        by_my.sort_by(|x, y| match (ls.get(*x), ls.get(*y)) {
            (Some(p), Some(q)) => js::cmp_num(q.b.my, p.b.my),
            _ => Ordering::Equal,
        });
        let mut seen: Vec<(usize, usize)> = Vec::new();
        for &li in &by_my {
            let Some(folder) = ls.get(li).map(|c| c.b.folder) else {
                continue;
            };
            let name = files.folders.get(folder).map_or("", |f| f.name.as_str());
            let same = |fi: usize| files.folders.get(fi).is_some_and(|f| f.name == name);
            let j = match seen.iter_mut().find(|(fi, _)| same(*fi)) {
                Some(e) => {
                    e.1 = e.1.saturating_add(1);
                    e.1
                }
                None => {
                    seen.push((folder, 0));
                    0
                }
            };
            if let Some(c) = ls.get_mut(li) {
                c.c.tx = if sd > 0.0 {
                    let rev = lmax.checked_sub(1).and_then(|m| m.checked_sub(j));
                    c.b.x - LGAP + track(&tr, rev)
                } else {
                    c.b.x + c.b.w + track(&tr, Some(j))
                };
            }
        }
        for c in &ls {
            let b = c.b;
            let rev_k = lmax.checked_sub(1).and_then(|m| m.checked_sub(c.c.k));
            let ax = if sd > 0.0 { a.x + a.w + G } else { a.x - G };
            let cx = if sd > 0.0 {
                a.x + a.w + track(&tr, Some(c.c.k))
            } else {
                a.x - LGAP + track(&tr, rev_k)
            };
            let bx = if c.c.route == Route::SameColumn || sd <= 0.0 {
                b.x + b.w + G
            } else {
                b.x - G
            };
            let mut pts: Vec<[f64; 2]> = vec![[ax, c.c.ey], [cx, c.c.ey]];
            if c.c.route == Route::UnderRow {
                pts.push([cx, c.c.ly]);
                pts.push([c.c.tx, c.c.ly]);
                pts.push([c.c.tx, b.my]);
            } else {
                pts.push([cx, b.my]);
            }
            pts.push([bx, b.my]);
            for q in &pts {
                out.bb.ext(q[0] - 3.0, q[1] - 3.0, q[0] + 3.0, q[1] + 3.0);
            }
            if c.c.out {
                push_line(out, &rpath(&pts), true);
            } else {
                pts.reverse();
                push_line(out, &rpath(&pts), false);
            }
        }
    }
    (n_lines, n_marked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_tracks_in_the_gap() {
        assert_eq!(tracks(), vec![5.0, 15.0, 29.0, 36.0]);
    }

    #[test]
    fn rpath_rounds_corners_to_six() {
        let d = rpath(&[[0.0, 0.0], [20.0, 0.0], [20.0, 20.0]]);
        assert_eq!(
            d,
            vec![
                Seg::M(0.0, 0.0),
                Seg::L(14.0, 0.0),
                Seg::Q(20.0, 0.0, 20.0, 6.0),
                Seg::L(20.0, 20.0),
            ]
        );
    }

    #[test]
    fn rpath_of_nothing_is_empty() {
        assert!(rpath(&[]).is_empty());
    }
}
