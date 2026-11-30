//! The facts the screens are made of, ported from the approved drawing's page script (`C:/planview-poc/v2/poc.html`,
//! owner: r58-0039): a step's mark, what a folded part says about its steps, the steps a list carried in, the order
//! worked between parts and between steps, and the links of the group.

use super::PlanError;
use super::data::{Carried, Part, Plan, Session, Step, StepState};
use super::screen::{Edge, Mark, Pen, Summary, WireKind};

/// `cl()`: a step's mark (next and not reached are one mark).
#[must_use]
pub const fn mark(state: StepState) -> Mark {
    match state {
        StepState::Done => Mark::Done,
        StepState::DoneOnly => Mark::DoneOnly,
        StepState::Now => Mark::Now,
        StepState::Open => Mark::Open,
        StepState::Dropped => Mark::Dropped,
        StepState::NotReached | StepState::Next => Mark::Pending,
    }
}

/// Step `n` of a session (`s.plan.steps[n - 1]`).
///
/// # Errors
/// No step `n`.
pub fn step(s: &Session, n: u32) -> Result<&Step, PlanError> {
    usize::try_from(n)
        .ok()
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| s.plan.steps.get(i))
        .ok_or_else(|| PlanError::Missing("step", format!("{n} of {}", s.short)))
}

/// Part `n` of a session (`s.struct.parts[n - 1]`).
///
/// # Errors
/// No part `n`.
pub fn part(s: &Session, n: u32) -> Result<&Part, PlanError> {
    usize::try_from(n)
        .ok()
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| s.shape.parts.get(i))
        .ok_or_else(|| PlanError::Missing("part", format!("{n} of {}", s.short)))
}

/// `stepsOf(s, P)`: the steps a part added, in written order.
///
/// # Errors
/// The part names a step the plan does not have.
pub fn steps_of<'a>(s: &'a Session, p: &Part) -> Result<Vec<&'a Step>, PlanError> {
    p.steps.iter().map(|&n| step(s, n)).collect()
}

/// `struct.stepPart`: the part that added step `n`.
#[must_use]
pub fn part_of(s: &Session, n: u32) -> Option<u32> {
    s.shape
        .parts
        .iter()
        .find(|p| p.steps.contains(&n))
        .map(|p| p.n)
}

/// How many steps of each mark.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// Done.
    pub done: u32,
    /// Ticked done without a start.
    pub done_only: u32,
    /// In progress now.
    pub now: u32,
    /// Left in progress.
    pub open: u32,
    /// Dropped.
    pub dropped: u32,
    /// Not reached or next.
    pub pending: u32,
}

/// `tally(steps)`.
#[must_use]
pub fn tally(steps: &[&Step]) -> Tally {
    let mut c = Tally::default();
    for p in steps {
        let slot = match mark(p.state) {
            Mark::Done => &mut c.done,
            Mark::DoneOnly => &mut c.done_only,
            Mark::Now => &mut c.now,
            Mark::Open => &mut c.open,
            Mark::Dropped => &mut c.dropped,
            Mark::Pending => &mut c.pending,
        };
        *slot = slot.saturating_add(1);
    }
    c
}

/// `partState(s, P)`: in progress if any step is; done only if every step is done or ticked done.
///
/// # Errors
/// The part names a step the plan does not have.
pub fn summary(s: &Session, p: &Part) -> Result<Summary, PlanError> {
    let st = steps_of(s, p)?;
    let c = tally(&st);
    let n = u32::try_from(st.len()).unwrap_or(u32::MAX);
    Ok(if c.now > 0 {
        Summary::Now
    } else if c.open > 0 {
        Summary::Open
    } else if c.done.saturating_add(c.done_only) == n {
        if c.done > 0 {
            Summary::Done
        } else {
            Summary::DoneOnly
        }
    } else if c.pending == n {
        Summary::Pending
    } else if c.dropped == n {
        Summary::Dropped
    } else {
        Summary::Mixed
    })
}

/// `ghosts(s, P)`: steps of other parts that this part's list carried in unfinished.
#[must_use]
pub fn ghosts(s: &Session, p: &Part) -> Vec<u32> {
    carried_into(s, p, true)
}

/// `keptDone(s, P)`: steps of other parts that this part's list kept, already done when it was written.
#[must_use]
pub fn kept_done(s: &Session, p: &Part) -> Vec<u32> {
    carried_into(s, p, false)
}

fn carried_into(s: &Session, p: &Part, unfinished: bool) -> Vec<u32> {
    s.shape
        .carried
        .iter()
        .filter(|c: &&Carried| {
            let u = c.into_unfinished.contains(&p.n);
            if unfinished {
                u
            } else {
                c.into.contains(&p.n) && !u
            }
        })
        .map(|c| c.step)
        .collect()
}

/// `unfinished(s)`: steps left in progress, not reached or dropped.
#[must_use]
pub fn unfinished(s: &Session) -> usize {
    s.plan
        .steps
        .iter()
        .filter(|p| {
            matches!(
                p.state,
                StepState::Open | StepState::NotReached | StepState::Dropped
            )
        })
        .count()
}

/// `leftBehind(s)`: quiet, with steps unfinished, and work after the plan was last touched.
#[must_use]
pub fn left_behind(s: &Session) -> bool {
    let a = s.after_plan;
    !s.live && unfinished(s) > 0 && a.helpers + a.sessions + a.writes > 0.0
}

/// `partMoves(s)`: the order worked, between parts; `on to` a part not seen before, `back to` one seen.
#[must_use]
pub fn part_moves(s: &Session) -> Vec<Edge> {
    let mut out = Vec::new();
    let mut seen: Vec<u32> = Vec::new();
    let mut prev: Option<u32> = None;
    for e in &s.shape.seq {
        let k = part_of(s, e.n);
        if let (Some(a), Some(b)) = (prev, k)
            && a != b
        {
            let back = seen.contains(&b);
            let mut edge = Edge::plain(
                i64::from(a),
                i64::from(b),
                if back {
                    WireKind::Back
                } else {
                    WireKind::Worked
                },
            );
            edge.label = Some(format!(
                "{} {}",
                if back { "back to step" } else { "on to step" },
                e.n
            ));
            out.push(edge);
        }
        if let Some(b) = k {
            seen.push(b);
        }
        prev = k;
    }
    out
}

/// `stepMoves(s, P)`: the moves of the order worked that touch a part's steps, with the words of their stubs.
#[must_use]
pub fn step_moves(s: &Session, p: &Part) -> Vec<Edge> {
    let par = |a: u32, b: u32| {
        s.shape
            .parallel
            .iter()
            .any(|q| *q == [a, b] || *q == [b, a])
    };
    let part_words =
        |n: u32| part_of(s, n).map_or_else(|| "undefined".to_owned(), |k| k.to_string());
    s.shape
        .edges
        .iter()
        .filter(|e| p.steps.contains(&e.a) || p.steps.contains(&e.b))
        .map(|e| {
            let kind = if par(e.a, e.b) {
                WireKind::Together
            } else if e.back {
                WireKind::Back
            } else {
                WireKind::Worked
            };
            let mut edge = Edge::plain(i64::from(e.a), i64::from(e.b), kind);
            edge.label = e.back.then(|| "went back".to_owned());
            edge.in_label = format!(
                "{}{} (part {})",
                if e.back {
                    "back from step "
                } else {
                    "from step "
                },
                e.a,
                part_words(e.a)
            );
            edge.out_label = format!(
                "{}{} (part {})",
                if e.back { "back to step " } else { "to step " },
                e.b,
                part_words(e.b)
            );
            edge
        })
        .collect()
}

/// `sidx(short)`: a session's place in the group.
#[must_use]
pub fn session_index(plan: &Plan, short: &str) -> Option<usize> {
    plan.sessions.iter().position(|s| s.short == short)
}

/// A session's place as the drawing numbers it: `-1` when it is not in the group.
#[must_use]
pub fn place(plan: &Plan, short: &str) -> f64 {
    session_index(plan, short).map_or(-1.0, crate::layout::js::num)
}

/// The id the line engine knows a session by: its place, `-1` when not in the group.
#[must_use]
pub fn place_id(plan: &Plan, short: &str) -> i64 {
    session_index(plan, short)
        .and_then(|i| i64::try_from(i).ok())
        .unwrap_or(-1)
}

/// `fileLabel(files)`: the first two file names and how many more.
#[must_use]
pub fn file_label(files: &[String]) -> String {
    let shown: Vec<&str> = files.iter().take(2).map(String::as_str).collect();
    let more = files.len().saturating_sub(2);
    if more > 0 {
        format!("{} +{more} more", shown.join(", "))
    } else {
        shown.join(", ")
    }
}

/// `groupEdges()`: the links of the group for the line engine; a file link is dashed grey and, when it skips
/// sessions, lifted and shifted so links from one session or into one do not lie on each other.
#[must_use]
pub fn group_edges(plan: &Plan) -> Vec<Edge> {
    let mut src_n: Vec<(i64, f64)> = Vec::new();
    let mut dst_n: Vec<(i64, f64)> = Vec::new();
    plan.structure
        .links
        .iter()
        .map(|l| {
            let ia = place(plan, &l.from);
            let ib = place(plan, &l.to);
            let (a, b) = (place_id(plan, &l.from), place_id(plan, &l.to));
            let Some(files) = &l.files else {
                return Edge::plain(a, b, WireKind::Started);
            };
            let mut e = Edge::plain(a, b, WireKind::FileNamed);
            e.pen = Pen::FILE;
            e.f = Some(0.2);
            e.label = Some(file_label(files));
            if ib - ia > 1.0 {
                e.lift = (ib - ia - 2.0) * 18.0 + (ia % 2.0) * 8.0;
                e.dx1 = -bump(&mut src_n, a) * 12.0 + 12.0;
                e.dx2 = bump(&mut dst_n, b) * 12.0 - 12.0;
            }
            e
        })
        .collect()
}

/// `(counts[id] = (counts[id] || 0) + 1)`.
fn bump(list: &mut Vec<(i64, f64)>, id: i64) -> f64 {
    if let Some((_, c)) = list.iter_mut().find(|(k, _)| *k == id) {
        *c += 1.0;
        *c
    } else {
        list.push((id, 1.0));
        1.0
    }
}

/// `name(title)`: the title without its `kind: ` and with a capital first letter.
#[must_use]
pub fn name(title: &str) -> String {
    let rest = title_kind(title).map_or(title, |(_, rest)| rest);
    let mut chars = rest.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// `/^([a-z-]+): /`: a title's kind and the words after it.
#[must_use]
pub fn title_kind(title: &str) -> Option<(&str, &str)> {
    let end = title.find(|c: char| !(c.is_ascii_lowercase() || c == '-'))?;
    let (kind, rest) = title.split_at(end);
    let rest = rest.strip_prefix(": ")?;
    (!kind.is_empty()).then_some((kind, rest))
}
