//! The five screens of the approved drawing (`C:/planview-poc/v2/poc.html`, owner: r58-0039), laid out at 1870 by
//! 1050: the group of sessions (a DAG of boxes), one session's plan (parts on the written-order rail, the order worked
//! as arrows, going back as arcs under the boxes), one part (its steps, stubs for links to other parts), one step up
//! close (the part's steps down the left), and everything at once (every session's row of parts as the graph).

use super::PlanError;
use super::data::{Part, Plan, Session, Step, StepState};
use super::screen::{
    Anchor, Block, BlockKind, Cell, Crumb, Edge, Lines, ListEnd, Node, Pen, Rect, Screen, Seg,
    Target, View, WireKind, WireOpts, wires,
};
use super::shape::{
    self, ghosts, group_edges, kept_done, left_behind, mark, name, part_moves, step_moves,
    steps_of, summary,
};
use crate::layout::js::{max, min, num};

/// Where the reader is, resolved as the drawing resolves its address.
struct Here<'a> {
    view: View,
    whole: bool,
    s0: &'a Session,
    /// `partN` and `stepN` as resolved (0 when the session has no such part or step).
    part_n: u32,
    step_n: u32,
}

impl<'a> Here<'a> {
    /// The address's session (the first when none is named or it is not in the data), its part and its step: no step
    /// named means the part's first step, or step 1; no part named means the part of that step.
    fn resolve(plan: &'a Plan, at: &Target) -> Result<Self, PlanError> {
        let s0 = at
            .session
            .as_deref()
            .and_then(|sh| plan.sessions.iter().find(|s| s.short == sh))
            .or_else(|| plan.sessions.first())
            .ok_or_else(|| PlanError::Missing("session", "any".to_owned()))?;
        let mut part_n = at.part.unwrap_or(0);
        let mut step_n = at.step.unwrap_or(0);
        if step_n == 0 {
            step_n = if part_n > 0 {
                shape::part(s0, part_n)?.steps.first().copied().unwrap_or(0)
            } else {
                1
            };
        }
        if part_n == 0 {
            part_n = shape::part_of(s0, step_n).unwrap_or(0);
        }
        Ok(Self {
            view: at.view,
            whole: at.whole,
            s0,
            part_n,
            step_n,
        })
    }

    fn part(&self) -> Result<&'a Part, PlanError> {
        shape::part(self.s0, self.part_n)
    }

    fn step(&self) -> Result<&'a Step, PlanError> {
        shape::step(self.s0, self.step_n)
    }

    /// `here(w)`: this place, one level at a time or everything at once.
    fn here(&self, whole: bool) -> Target {
        let s = if self.view == View::Group {
            ""
        } else {
            self.s0.short.as_str()
        };
        let part = if matches!(self.view, View::Part | View::Step) {
            self.part_n
        } else {
            0
        };
        let step = if self.view == View::Step {
            self.step_n
        } else {
            0
        };
        Target::new(self.view, s, part, step, whole)
    }
}

/// One screen of the plan view for the place `at`.
///
/// # Errors
/// The place names a session, part or step the data does not have, or the data names a step it does not hold.
pub fn screen(plan: &Plan, at: &Target) -> Result<Screen, PlanError> {
    let here = Here::resolve(plan, at)?;
    let crumbs = crumbs(plan, &here)?;
    let up = if here.whole || crumbs.len() < 2 {
        None
    } else {
        crumbs.iter().rev().nth(1).map(|c| c.target.clone())
    };
    let (blocks, lines) = if here.whole {
        whole(plan, &here)?
    } else {
        match here.view {
            View::Group => group(plan)?,
            View::Session => session(here.s0)?,
            View::Part => part(here.s0, here.part()?)?,
            View::Step => step(here.s0, here.part()?, here.step()?)?,
        }
    };
    Ok(Screen {
        at: here.here(here.whole),
        crumbs,
        up,
        zoom: [here.here(false), here.here(true)],
        blocks,
        wires: lines.wires,
        labels: lines.labels,
    })
}

/// `crumbs(lv, s, P, p)`: the group, the session, the part, the step, down to where the reader is.
fn crumbs(plan: &Plan, h: &Here<'_>) -> Result<Vec<Crumb>, PlanError> {
    let s = h.s0;
    let mut c = vec![Crumb {
        label: plan.group.clone(),
        target: Target::new(View::Group, "", 0, 0, false),
    }];
    if h.view == View::Group {
        return Ok(c);
    }
    c.push(Crumb {
        label: name(&s.title),
        target: Target::new(View::Session, &s.short, 0, 0, false),
    });
    if h.view == View::Session {
        return Ok(c);
    }
    let p = h.part()?;
    c.push(Crumb {
        label: format!("Part {}", p.n),
        target: Target::new(View::Part, &s.short, p.n, 0, false),
    });
    if h.view == View::Part {
        return Ok(c);
    }
    let st = h.step()?;
    c.push(Crumb {
        label: format!("Step {}", st.n),
        target: Target::new(View::Step, &s.short, p.n, st.n, false),
    });
    Ok(c)
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect {
        x,
        y,
        w: Some(w),
        h: Some(h),
    }
}

fn node(id: u32, x: f64, y: f64, w: f64, h: f64) -> Node {
    Node {
        id: i64::from(id),
        x,
        y,
        w,
        h,
    }
}

type Laid = (Vec<Block>, Lines);

/// Level 1, `vGroup()`: the sessions left to right in the order they began, the links between them as a DAG (arcs
/// over the boxes where a link skips sessions), and a dashed stub under a box that started sessions outside the group.
/// Up to six sessions keep the drawing's spacing; more share the width.
fn group(plan: &Plan) -> Result<Laid, PlanError> {
    let ss = &plan.sessions;
    let count = num(ss.len());
    let (w, gp) = if count <= 6.0 {
        (258.0, (1822.0 - 6.0 * 258.0) / 5.0)
    } else {
        (((1822.0 - (count - 1.0) * 24.0) / count).floor(), 24.0)
    };
    let (y, h) = (294.0, 490.0);
    let nodes: Vec<Node> = (0_u32..)
        .zip(ss.iter())
        .map(|(i, _)| Node {
            id: i64::from(i),
            x: 24.0 + f64::from(i) * (w + gp),
            y,
            w,
            h,
        })
        .collect();
    let mut lines = wires(
        &nodes,
        &group_edges(plan),
        &WireOpts {
            rail: false,
            work_at: 0.09,
            ..WireOpts::DEFAULT
        },
    );
    let mut blocks = Vec::new();
    for ((i, s), n) in (0_u32..).zip(ss.iter()).zip(nodes.iter()) {
        blocks.push(Block {
            kind: session_box(i, s)?,
            rect: rect(n.x, y, w, h),
            target: Some(Target::new(View::Session, &s.short, 0, 0, false)),
            selected: false,
        });
        let out: Vec<String> = plan
            .structure
            .leaving
            .iter()
            .filter(|l| l.from == s.short)
            .map(|l| name(&l.title))
            .collect();
        if !out.is_empty() {
            let cx = n.x + w / 2.0;
            let pen = Pen {
                dash: Some([5.0, 4.0]),
                ..Pen::ARROW
            };
            lines.line(
                WireKind::Leaving,
                [cx, y + h, cx, y + h + 25.0],
                pen,
                Vec::new(),
            );
            blocks.push(Block {
                kind: BlockKind::Outside {
                    index: i,
                    titles: out,
                },
                rect: Rect {
                    x: n.x,
                    y: y + h + 27.0,
                    w: Some(w),
                    h: None,
                },
                target: None,
                selected: false,
            });
        }
    }
    Ok((blocks, lines))
}

/// The facts a session's box shows: its steps part by part, the step finished last, the one it is on or stopped on,
/// the first not reached.
fn session_box(index: u32, s: &Session) -> Result<BlockKind, PlanError> {
    let st = &s.plan.steps;
    let strip = s
        .shape
        .parts
        .iter()
        .map(|p| Ok(steps_of(s, p)?.iter().map(|x| mark(x.state)).collect()))
        .collect::<Result<Vec<Vec<_>>, PlanError>>()?;
    let finished_last = st
        .iter()
        .filter_map(|p| {
            p.done_at
                .filter(|&t| crate::layout::js::truthy(t))
                .map(|t| (t, p.n))
        })
        .max_by(|a, b| crate::layout::js::cmp_num(a.0, b.0).then(a.1.cmp(&b.1)))
        .map(|(_, n)| n);
    let current = st
        .iter()
        .rfind(|p| matches!(p.state, StepState::Now | StepState::Open))
        .map(|p| p.n);
    let mut nxt = st
        .iter()
        .filter(|p| matches!(p.state, StepState::Next | StepState::NotReached));
    let next = nxt.next().map(|p| p.n);
    let more_next = u32::try_from(nxt.count()).unwrap_or(u32::MAX);
    Ok(BlockKind::Session {
        index,
        live: s.live,
        strip,
        finished_last,
        current,
        next,
        more_next,
        left_behind: left_behind(s),
    })
}

/// Level 2, `vSession(s)`: the parts left to right in the order written, on the grey rail; the order worked between
/// them as arrows, arcs over for a jump ahead and under for going back.
fn session(s: &Session) -> Result<Laid, PlanError> {
    let parts = &s.shape.parts;
    let n = num(parts.len());
    let gp = if n > 5.0 { 33.0 } else { 60.0 };
    let w = min(340.0, ((1822.0 - (n - 1.0) * gp) / n).floor());
    let (y, h) = (262.0, 460.0);
    let x0 = 24.0 + (1822.0 - n * w - (n - 1.0) * gp) / 2.0;
    let nodes: Vec<Node> = (0_u32..)
        .zip(parts.iter())
        .map(|(i, p)| node(p.n, x0 + f64::from(i) * (w + gp), y, w, h))
        .collect();
    let lines = wires(
        &nodes,
        &part_moves(s),
        &WireOpts {
            work_at: 0.07,
            rail_at: 0.93,
            ..WireOpts::DEFAULT
        },
    );
    let blocks = parts
        .iter()
        .zip(nodes.iter())
        .map(|(p, nd)| {
            Ok(Block {
                kind: BlockKind::Part {
                    part: p.n,
                    summary: summary(s, p)?,
                    own: p.steps.clone(),
                    ghosts: ghosts(s, p),
                    kept_done: kept_done(s, p),
                },
                rect: rect(nd.x, y, w, h),
                target: Some(Target::new(View::Part, &s.short, p.n, 0, false)),
                selected: false,
            })
        })
        .collect::<Result<_, PlanError>>()?;
    Ok((blocks, lines))
}

/// Level 3, `vPart(s, P)`: the part's steps as written, on one row (two past five), between the pill of the list
/// written and the pill of how it ended; the order worked among them; a stub with its words for each link to a step of
/// another part; the steps carried in unfinished listed under the boxes.
fn part(s: &Session, p: &Part) -> Result<Laid, PlanError> {
    let st = steps_of(s, p)?;
    let n = num(st.len());
    let rows = if n > 5.0 { 2.0 } else { 1.0 };
    let per = (n / rows).ceil();
    let (pw, gp) = (156.0, 52.0);
    let w = min(
        470.0,
        ((1822.0 - 2.0 * pw - (per + 1.0) * gp) / per).floor(),
    );
    let h = if rows > 1.0 { 318.0 } else { 440.0 };
    let y = if rows > 1.0 { 222.0 } else { 268.0 };
    let rf = 0.88;
    let x0 = 24.0 + (1822.0 - 2.0 * pw - per * w - (per + 1.0) * gp) / 2.0;
    let nodes: Vec<Node> = (0_u32..)
        .zip(st.iter())
        .map(|(k, x)| {
            let k = f64::from(k);
            let r = (k / per).floor();
            let ci = k - r * per;
            node(x.n, x0 + pw + gp + ci * (w + gp), y + r * (h + 96.0), w, h)
        })
        .collect();
    let (Some(first), Some(last)) = (nodes.first().copied(), nodes.last().copied()) else {
        return Err(PlanError::Missing(
            "step",
            format!("any of part {} of {}", p.n, s.short),
        ));
    };
    let ph = 84.0;
    let pre = Node {
        id: -1,
        x: x0,
        y: first.y + first.h * rf - ph * rf,
        w: pw,
        h: ph,
    };
    let post = Node {
        id: -1,
        x: last.x + last.w + gp,
        y: last.y + last.h * rf - ph * rf,
        w: pw,
        h: ph,
    };
    let lines = wires(
        &nodes,
        &step_moves(s, p),
        &WireOpts {
            work_at: 0.1,
            rail_at: rf,
            pre: Some(pre),
            post: Some(post),
            ..WireOpts::DEFAULT
        },
    );
    let mut blocks = vec![Block {
        kind: BlockKind::ListWritten { part: p.n, t: p.t },
        rect: rect(pre.x, pre.y, pw, ph),
        target: None,
        selected: false,
    }];
    let next = usize::try_from(p.n).ok().and_then(|i| s.shape.parts.get(i));
    let end = match next {
        Some(nx) => ListEnd::Rewritten {
            part: nx.n,
            t: nx.t,
        },
        None if s.live => ListEnd::Still,
        None => ListEnd::Quiet { t: s.end },
    };
    blocks.push(Block {
        kind: BlockKind::ListEnded(end),
        rect: rect(post.x, post.y, pw, ph),
        target: None,
        selected: false,
    });
    for (x, nd) in st.iter().zip(nodes.iter()) {
        blocks.push(Block {
            kind: BlockKind::Step {
                step: x.n,
                mark: mark(x.state),
            },
            rect: rect(nd.x, nd.y, w, h),
            target: Some(Target::new(View::Step, &s.short, p.n, x.n, false)),
            selected: false,
        });
    }
    let gh = ghosts(s, p);
    if !gh.is_empty() {
        blocks.push(Block {
            kind: BlockKind::CarriedIn { steps: gh },
            rect: Rect {
                x: first.x,
                y: last.y + last.h + 22.0,
                w: None,
                h: None,
            },
            target: None,
            selected: false,
        });
    }
    Ok((blocks, lines))
}

/// Level 4, `vStep(s, P, p)`: the part's steps down the left as written, the reader's step marked; the order worked
/// as arrows on their right (a curve where it skips), stubs to the right for links to other parts.
fn step(s: &Session, p: &Part, on: &Step) -> Result<Laid, PlanError> {
    let st = steps_of(s, p)?;
    let n = num(st.len());
    let (bx, bw) = (24.0, 352.0);
    let gp = if n > 5.0 { 16.0 } else { 40.0 };
    let bh = min(104.0, ((720.0 - (n - 1.0) * gp) / n).floor());
    let by = 196.0;
    let nodes: Vec<Node> = (0_u32..)
        .zip(st.iter())
        .map(|(k, x)| node(x.n, bx, by + f64::from(k) * (bh + gp), bw, bh))
        .collect();
    let mut v = Lines::default();
    for pair in nodes.windows(2) {
        if let [a, b] = pair {
            v.line(
                WireKind::Rail,
                [bx + 30.0, a.y + bh, bx + 30.0, b.y],
                Pen::rail(5.0),
                Vec::new(),
            );
        }
    }
    let xr = bx + bw;
    let at = |id: i64| nodes.iter().position(|nd| nd.id == id);
    for e in step_moves(s, p) {
        let ia = at(e.a);
        let ib = at(e.b);
        let link = vec![(e.a, e.b)];
        match (ia.and_then(|i| nodes.get(i)), ib.and_then(|i| nodes.get(i))) {
            (Some(a), Some(c2)) => {
                if ia.and_then(|i| i.checked_add(1)) == ib {
                    if e.kind == WireKind::Together {
                        v.line(
                            WireKind::Together,
                            [xr - 73.0, a.y + bh, xr - 73.0, c2.y],
                            Pen::BARE,
                            link.clone(),
                        );
                        v.line(
                            WireKind::Together,
                            [xr - 67.0, a.y + bh, xr - 67.0, c2.y],
                            Pen::BARE,
                            link,
                        );
                    } else {
                        v.line(
                            e.kind,
                            [xr - 70.0, a.y + bh, xr - 70.0, c2.y - 3.0],
                            Pen::ARROW,
                            link,
                        );
                    }
                } else {
                    let segs = vec![
                        Seg::Move(xr, a.y + bh * 0.7),
                        Seg::Cubic([
                            xr + 70.0,
                            a.y + bh * 0.7,
                            xr + 70.0,
                            c2.y + bh * 0.3,
                            xr + 3.0,
                            c2.y + bh * 0.3,
                        ]),
                    ];
                    let kind = if ia > ib {
                        WireKind::Back
                    } else {
                        arc_kind(&e)
                    };
                    v.path(kind, segs, Pen::ARROW, link);
                }
            }
            (None, Some(c2)) => {
                v.line(
                    WireKind::StubIn,
                    [xr + 34.0, c2.y + 20.0, xr + 3.0, c2.y + 20.0],
                    Pen::ARROW,
                    link,
                );
                v.label(xr + 40.0, c2.y + 24.0, &e.in_label, Anchor::Start, 12.5);
            }
            (Some(a), None) => {
                v.line(
                    WireKind::StubOut,
                    [xr, a.y + bh - 20.0, xr + 31.0, a.y + bh - 20.0],
                    Pen::ARROW,
                    link,
                );
                v.label(
                    xr + 40.0,
                    a.y + bh - 16.0,
                    &e.out_label,
                    Anchor::Start,
                    12.5,
                );
            }
            (None, None) => {}
        }
    }
    let mut blocks: Vec<Block> = st
        .iter()
        .zip(nodes.iter())
        .map(|(x, nd)| Block {
            kind: BlockKind::StepRow {
                step: x.n,
                mark: mark(x.state),
            },
            rect: rect(bx, nd.y, bw, bh),
            target: Some(Target::new(View::Step, &s.short, p.n, x.n, false)),
            selected: x.n == on.n,
        })
        .collect();
    let bottom = nodes.last().map_or(f64::NEG_INFINITY, |l| l.y + bh + 30.0);
    blocks.push(Block {
        kind: BlockKind::StepShape { step: on.n },
        rect: Rect {
            x: 24.0,
            y: max(bottom, 860.0),
            w: Some(530.0),
            h: None,
        },
        target: None,
        selected: false,
    });
    Ok((blocks, v))
}

/// A move that skips steps forward is a jump; anything else keeps its kind.
fn arc_kind(e: &Edge) -> WireKind {
    if e.kind == WireKind::Worked {
        WireKind::Jump
    } else {
        e.kind
    }
}

/// Everything at once, `vWhole()`: one row per session in the order they began, its parts left to right with every
/// step a numbered square (steps carried in unfinished as faint copies), the order worked between parts, and the links
/// between sessions down the left; the reader's place outlined.
fn whole(plan: &Plan, h: &Here<'_>) -> Result<Laid, PlanError> {
    let (y0, lp) = (150.0, 132.0);
    let mut v = Lines::default();
    let mut blocks = Vec::new();
    let mut rows: Vec<Rect> = Vec::new();
    for (i, s) in (0_u32..).zip(plan.sessions.iter()) {
        let y = y0 + f64::from(i) * lp;
        let on = h.view != View::Group && std::ptr::eq(s, h.s0);
        let out = plan
            .structure
            .leaving
            .iter()
            .filter(|l| l.from == s.short)
            .count();
        let b = rect(96.0, y + 26.0, 232.0, 78.0);
        let (bxw, byh) = (b.x + 232.0, b.y + 78.0);
        rows.push(b);
        blocks.push(Block {
            kind: BlockKind::SessionRow {
                index: i,
                live: s.live,
            },
            rect: b,
            target: Some(Target::new(View::Session, &s.short, 0, 0, false)),
            selected: on && h.view == View::Session,
        });
        if out > 0 {
            let pen = Pen {
                dash: Some([4.0, 3.0]),
                ..Pen::ARROW
            };
            v.line(
                WireKind::Leaving,
                [bxw - 14.0, byh, bxw - 14.0, byh + 17.0],
                pen,
                Vec::new(),
            );
            v.label(
                bxw - 24.0,
                byh + 16.0,
                &format!("{out} started outside this group"),
                Anchor::End,
                12.0,
            );
        }
        let mut x = 360.0;
        let mut nodes = Vec::new();
        for p in &s.shape.parts {
            let gh = num(ghosts(s, p).len());
            let cnt = num(p.steps.len()) + gh;
            let w = max(188.0, cnt * 27.0 + if gh > 0.0 { 84.0 } else { 26.0 });
            nodes.push(node(p.n, x, y + 32.0, w, 66.0));
            x += w + 26.0;
        }
        if let Some(first) = nodes.first() {
            v.line(
                WireKind::Lead,
                [bxw, y + 65.0, first.x, y + 65.0],
                Pen::rail(3.0),
                Vec::new(),
            );
        }
        let small = wires(
            &nodes,
            &part_moves(s),
            &WireOpts {
                small: true,
                work_at: 0.2,
                rail_at: 0.5,
                ..WireOpts::DEFAULT
            },
        );
        v.wires.extend(small.wires);
        v.labels.extend(small.labels);
        for (p, nd) in s.shape.parts.iter().zip(nodes.iter()) {
            let mut cells: Vec<Cell> = steps_of(s, p)?
                .iter()
                .map(|x| Cell {
                    step: x.n,
                    mark: mark(x.state),
                    ghost: false,
                    marked: on && h.view == View::Step && x.n == h.step_n,
                })
                .collect();
            for g in ghosts(s, p) {
                let x = shape::step(s, g)?;
                cells.push(Cell {
                    step: x.n,
                    mark: mark(x.state),
                    ghost: true,
                    marked: false,
                });
            }
            blocks.push(Block {
                kind: BlockKind::PartRow {
                    part: p.n,
                    summary: summary(s, p)?,
                    cells,
                },
                rect: rect(nd.x, nd.y, nd.w, nd.h),
                target: Some(Target::new(View::Part, &s.short, p.n, 0, false)),
                selected: on && h.view == View::Part && p.n == h.part_n,
            });
        }
    }
    for l in &plan.structure.links {
        let (ia, ib) = (shape::place(plan, &l.from), shape::place(plan, &l.to));
        let row = |i: Option<usize>| i.and_then(|i| rows.get(i));
        let (Some(a), Some(c2)) = (
            row(shape::session_index(plan, &l.from)),
            row(shape::session_index(plan, &l.to)),
        ) else {
            continue;
        };
        let (ah, ch) = (a.h.unwrap_or(0.0), c2.h.unwrap_or(0.0));
        let files = l.files.is_some();
        let (kind, pen) = if files {
            (WireKind::FileNamed, Pen::FILE)
        } else {
            (WireKind::Started, Pen::ARROW)
        };
        let link = vec![(shape::place_id(plan, &l.from), shape::place_id(plan, &l.to))];
        if crate::layout::js::feq(ib, ia + 1.0) {
            let x = a.x + if files { 40.0 } else { 18.0 };
            v.line(kind, [x, a.y + ah, x, c2.y - 3.0], pen, link);
        } else {
            let bl = (22.0 + 17.0 * (ib - ia - 1.0)) * 1.33;
            let ya = a.y + ah * 0.65;
            let yb = c2.y + ch * (0.25 + 0.12 * (ib - ia - 1.0));
            let segs = vec![
                Seg::Move(a.x, ya),
                Seg::Cubic([a.x - bl, ya, a.x - bl, yb, a.x - 3.0, yb]),
            ];
            v.path(kind, segs, pen, link);
        }
    }
    Ok((blocks, v))
}
