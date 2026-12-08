//! The session nodes (draw.js "session nodes" and "what he can do with the opened session"): a card for an open or
//! picked session (state chip, title lines, step or report, helpers, failure badge), a pill for the rest (mark, tag,
//! fitted title, failure label), the rails' dot, the `s:` boxes, and beside an opened session its actions (`op:`)
//! and, in history, the start times of it and its ancestors (`tm:`).

use super::boxes::{self, FoldKind, WorkBox, box_level};
use super::draw::{Attr, DrawList, Seg, Tag, Val};
use super::hits::{Bounds, BoxKind, HitBox};
use super::input::{Level, SessionState};
use super::js;
use super::shapes::{TextSpec, colors, text as put_text, tri};
use super::text::{MeasureText, day_name, dur, fit, hm, tw, wrap};
use super::tree::{BOX_LINE, BOX_PAD, SessionNode, Tree};
use super::{Ctx, Out, Put};
use truth::said::{PlanBar, Word};
use truth::{Basis, Known, Rule, Starter, Statement, Status};

/// The session's state at the minute on show, if the day's state has one for it.
fn state_of<'a>(ctx: &Ctx<'a>, n: &SessionNode) -> Option<&'a SessionState> {
    n.x.and_then(|i| ctx.state.sessions.get(i))
}

/// The status of a drawn session with how it is known. A session the state does not carry is not known (`NotSent`),
/// never "ended" (R-090; the fallback of today's `map_or("ended", …)` is gone).
pub fn status_known(ctx: &Ctx<'_>, n: &SessionNode) -> Known<Status> {
    state_of(ctx, n).map_or_else(truth::not_sent, |s| s.status.clone())
}

/// The word of a known status; `None` when it is not known.
pub fn status_word(k: &Known<Status>) -> Option<Status> {
    match k {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Some(*value),
        Known::NotKnown { .. } => None,
    }
}

/// The status of a drawn session as a word, `None` when not known.
pub fn status_value(ctx: &Ctx<'_>, n: &SessionNode) -> Option<Status> {
    status_word(&status_known(ctx, n))
}

/// Whether a session is still going: working, waiting for him, or quiet. Not known is not going.
fn going(s: Option<Status>) -> bool {
    matches!(
        s,
        Some(Status::Working | Status::WaitsForYou | Status::Quiet)
    )
}

/// How a fact is known, in the words of the pop-up: the basis, with the rule or the reason (N18, I6).
pub fn how_known<T>(k: &Known<T>) -> String {
    match k {
        Known::Recorded { .. } => "recorded".to_string(),
        Known::WorkedOut { rule, .. } => format!("worked out: {}", rule.name()),
        Known::NotKnown { why } => format!("not known: {}", why_words(why)),
    }
}

fn why_words(why: &truth::Why) -> &'static str {
    match why {
        truth::Why::NoRecord => "no record",
        truth::Why::NoStarterRecord => "no record of who started it",
        truth::Why::StarterHasNoFile { .. } => "its starter has no file",
        truth::Why::RecordsDisagree { .. } => "the records disagree",
        truth::Why::NoRecordByThen { .. } => "no record by then",
        truth::Why::NotSent => "the data did not carry it",
        truth::Why::SourceAbsent { source } => source.words(),
    }
}

/// The dash of the mark under a worked-out word, and under a word that is not known.
const WORKED_OUT_DASH: &str = "4 3";
const NOT_KNOWN_DASH: &str = "2 4";

/// A text said from facts: its mark is the weakest of `under` (`DrawList::say`, SKILLS-RUN rule B4).
fn said(
    list: &mut DrawList,
    at: (f64, f64),
    t: &str,
    style: (f64, f64, &str),
    anchor: Option<&str>,
    under: &[Known<()>],
) {
    open_said(list, at, style, anchor);
    list.say(t, under);
    list.end();
}

/// Opens the `<text>` a said text is drawn in; the caller says the text and ends it.
fn open_said(list: &mut DrawList, at: (f64, f64), style: (f64, f64, &str), anchor: Option<&str>) {
    let mut attrs = vec![
        (Attr::X, Val::Num(js::r1(at.0))),
        (Attr::Y, Val::Num(js::r1(at.1))),
        (Attr::FontSize, Val::Num(style.0)),
        (Attr::FontWeight, Val::Num(style.1)),
        (Attr::Fill, Val::Str(style.2)),
    ];
    if let Some(a) = anchor.filter(|a| !a.is_empty()) {
        attrs.push((Attr::TextAnchor, Val::Str(a)));
    }
    list.open(Tag::Text, &attrs);
}

/// The mark under a word by its basis: a dashed underline for worked out, a dotted one for not known, none for recorded.
fn mark_under(list: &mut DrawList, x0: f64, x1: f64, y: f64, basis: Basis, color: &str) {
    let dash = match basis {
        Basis::Recorded => return,
        Basis::WorkedOut => WORKED_OUT_DASH,
        Basis::NotKnown => NOT_KNOWN_DASH,
    };
    let d = [Seg::M(js::r1(x0), js::r1(y)), Seg::H(js::r1(x1))];
    list.open(
        Tag::Path,
        &[
            (Attr::D, Val::Path(&d)),
            (Attr::Fill, Val::Str("none")),
            (Attr::Stroke, Val::Str(color)),
            (Attr::StrokeWidth, Val::Num(1.5)),
            (Attr::StrokeDasharray, Val::Str(dash)),
        ],
    );
    list.end();
}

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

/// The state of the session whose word a card shows: the box's holder when the card is a box, else the node's own.
fn word_state<'a>(
    ctx: &Ctx<'a>,
    n: &SessionNode,
    bx: Option<&WorkBox>,
) -> Option<&'a SessionState> {
    match bx {
        Some(b) => ctx
            .day
            .sessions
            .get(b.holder)
            .and_then(|h| ctx.state.sessions.iter().find(|s| s.id == h.id)),
        None => state_of(ctx, n),
    }
}

/// The status a card shows: the holder's when it is a box (N18), else the node's own.
fn card_known(ctx: &Ctx<'_>, n: &SessionNode, bx: Option<&WorkBox>) -> Known<Status> {
    bx.map_or_else(|| status_known(ctx, n), |b| b.status.clone())
}

/// The moment a session last did anything up to `now`: its last turn or helper that ended by then, else its start.
/// `None` when no time of it is known (R-090): no duration is made up from minute 0.
fn last_active(ctx: &Ctx<'_>, session: Option<&super::input::Session>) -> Option<f64> {
    let now = ctx.cfg.now;
    let s = session?;
    let ends = s
        .segs
        .iter()
        .map(|g| g[1])
        .chain(s.helpers.iter().map(|h| h.end))
        .filter(|e| *e <= now);
    s.times.start().into_iter().chain(ends).reduce(js::max)
}

/// The text of the state at the card's right edge: the status word, and the time it rests on where the data has one.
/// Never a time that is not in the data (today's `unwrap_or(now)` and `NaN` are gone).
fn status_text(
    ctx: &Ctx<'_>,
    n: &SessionNode,
    k: &Known<Status>,
    xs: Option<&SessionState>,
) -> String {
    let now = ctx.cfg.now;
    let session = ctx.day.sessions.get(n.session);
    let Some(st) = status_word(k) else {
        return "not known".to_string();
    };
    match st {
        Status::WaitsForYou => xs.and_then(|x| x.wait.as_ref()).map_or_else(
            || st.word().to_string(),
            |w| format!("{} · {}", st.word(), dur(now - w.from)),
        ),
        Status::Working => st.word().to_string(),
        Status::Quiet => last_active(ctx, session).map_or_else(
            || st.word().to_string(),
            |t| format!("{} {}", st.word(), dur(now - t)),
        ),
        Status::Finished | Status::Abandoned => {
            let at = xs
                .and_then(|x| x.since)
                .filter(|v| js::truthy(*v))
                .or_else(|| {
                    session
                        .and_then(|s| s.times.ended())
                        .filter(|v| js::truthy(*v))
                });
            at.map_or_else(
                || st.word().to_string(),
                |t| format!("{} {}", st.word(), hm(ctx.day, t)),
            )
        }
    }
}

/// The state text at the card's right edge, with its icon and the mark of how it is known.
fn card_status(
    ctx: &Ctx<'_>,
    n: &SessionNode,
    bx: Option<&WorkBox>,
    k: &Known<Status>,
    list: &mut DrawList,
) {
    let m = ctx.measure;
    let xs = word_state(ctx, n, bx);
    let t = status_text(ctx, n, k, xs);
    let st = status_word(k);
    let stx = n.w - 12.0;
    let (size, weight, color) = match st {
        Some(Status::WaitsForYou) => (14.0, 700.0, colors::WAIT),
        Some(Status::Working) => (13.5, 600.0, colors::WORK),
        Some(_) => (13.5, 400.0, colors::GREY),
        None => (13.5, 400.0, colors::FAINT),
    };
    let w = tw(m, &t, size, weight);
    let whose = bx
        .and_then(|b| ctx.day.sessions.get(b.holder))
        .map_or(n.id.as_str(), |h| h.id.as_str());
    open_said(list, (stx, 25.5), (size, weight, color), Some("end"));
    list.say_about(&t, &[], whose, k);
    list.end();
    mark_under(list, stx - w, stx, 29.0, k.basis(), color);
    match st {
        Some(Status::WaitsForYou) => {
            let px = js::r1(stx - w - 15.0);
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
        }
        Some(Status::Working) => circle(
            list,
            &[
                (Attr::Cx, Val::Num(js::r1(stx - w - 10.0))),
                (Attr::Cy, Val::Num(21.0)),
                (Attr::R, Val::Num(4.5)),
                (Attr::Fill, Val::Str(colors::WORK)),
            ],
        ),
        _ => {}
    }
}

/// The chevron of a box that holds more than one session: its own control, it opens the box in place and shows what
/// it started (I1). The body of the box opens that session's record.
fn chevron(list: &mut DrawList, n: &SessionNode, bx: &WorkBox, open: bool) {
    let ev = format!("open|{}", bx.id.0);
    let (x, y) = (n.w - 30.0, n.h - 30.0);
    list.open(
        Tag::G,
        &[(Attr::Class, Val::Str("ev")), (Attr::DataEv, Val::Str(&ev))],
    );
    list.open(Tag::Title, &[]);
    list.content(if open {
        "Close what it started"
    } else {
        "Open what it started"
    });
    list.end();
    rect(
        list,
        &[
            (Attr::X, Val::Num(js::r1(x))),
            (Attr::Y, Val::Num(js::r1(y))),
            (Attr::Width, Val::Num(22.0)),
            (Attr::Height, Val::Num(22.0)),
            (Attr::Rx, Val::Num(6.0)),
            (Attr::Fill, Val::Str("#fff")),
            (Attr::FillOpacity, Val::Num(0.0)),
            (Attr::Stroke, Val::Str("none")),
        ],
    );
    chevron_path(list, x, y, open);
    list.end();
}

/// The arrow of a box's chevron: pointing right, or down when the box is opened (the approved picture).
fn chevron_path(list: &mut DrawList, x: f64, y: f64, open: bool) {
    let d = if open {
        [
            Seg::M(js::r1(x + 5.0), js::r1(y + 8.0)),
            Seg::L(js::r1(x + 11.0), js::r1(y + 13.0)),
            Seg::L(js::r1(x + 17.0), js::r1(y + 8.0)),
        ]
    } else {
        [
            Seg::M(js::r1(x + 8.0), js::r1(y + 5.0)),
            Seg::L(js::r1(x + 13.0), js::r1(y + 11.0)),
            Seg::L(js::r1(x + 8.0), js::r1(y + 17.0)),
        ]
    };
    list.open(
        Tag::Path,
        &[
            (Attr::D, Val::Path(&d)),
            (Attr::Fill, Val::Str("none")),
            (Attr::Stroke, Val::Str(colors::INK)),
            (Attr::StrokeWidth, Val::Num(1.7)),
        ],
    );
    list.end();
}

/// The words of the note a box carries for the waits inside it, with their number: "1 waits inside", "3 wait inside".
/// The one place the note is worded, so the header and the boxes are counted from the same number (fp-N6).
#[must_use]
pub fn waits_inside_text(n: usize) -> String {
    if n == 1 {
        "1 waits inside".to_string()
    } else {
        format!("{n} wait inside")
    }
}

/// How many sessions a box accounts for to the header: its holder when the holder waits (the word on the box says so),
/// and the waits inside it (the note says how many). The header's count of what is on show is the sum of these over
/// the boxes on a level, so it can be traced to the boxes (fp-N6; Impeccable I2).
#[must_use]
pub fn waiting_on_box(bx: &WorkBox) -> usize {
    let own = matches!(
        &bx.status,
        Known::Recorded {
            value: Status::WaitsForYou,
            ..
        } | Known::WorkedOut {
            value: Status::WaitsForYou,
            ..
        }
    );
    usize::from(own).saturating_add(bx.waits_inside.len())
}

/// The notes of what is inside a box: "1 waits inside" and "work inside", both when both hold (I6). Each is counted
/// from the facts under it, so each is marked as worked out.
fn inside_notes(ctx: &Ctx<'_>, list: &mut DrawList, n: &SessionNode, bx: &WorkBox) {
    let counted = [Known::worked_out((), Rule::CountedFromFacts)];
    let mut x = 12.0;
    let y = n.h - 9.0;
    let waits = waits_inside_text(bx.waits_inside.len());
    let m_notes = [
        (!bx.waits_inside.is_empty(), waits.as_str(), colors::WAIT),
        (bx.works_inside, "work inside", colors::WORK),
    ];
    for (on, text, color) in m_notes {
        if !on {
            continue;
        }
        said(list, (x, y), text, (13.0, 600.0, color), None, &counted);
        let w = js::r1(tw(ctx.measure, text, 13.0, 600.0));
        mark_under(list, x, x + w, y + 3.5, Basis::WorkedOut, color);
        x += w + 12.0;
    }
}

/// The colours of a box of the first page (the approved picture's `page.html`): waiting is its one accent, amber; the
/// other words are marked by a small dot and a darker text of the same hue.
mod boxes_palette {
    pub const AMBER: &str = "#e07b00";
    pub const AMBER_BG: &str = "#fff6e8";
    pub const AMBER_INK: &str = "#9a3a06";
    pub const BLUE: &str = "#2f6bea";
    pub const BLUE_INK: &str = "#1848c4";
    pub const GREEN: &str = "#58b77b";
    pub const GREEN_INK: &str = "#17653a";
    pub const RED: &str = "#c22626";
    pub const RED_INK: &str = "#8a1c1c";
    pub const SLATE: &str = "#98a3b5";
    pub const SLATE_INK: &str = "#465166";
    pub const MUTE_INK: &str = "#4b5565";
    pub const RULE: &str = "#c5cbd6";
    pub const RULE_MUTE: &str = "#dde1e8";
    pub const OPEN_RULE: &str = "#3a4458";
}

/// Where a box's text starts, from its left edge, and the room kept at its right for the chevron.
const BOX_TEXT_X: f64 = 12.0;
const BOX_CHEVRON_ROOM: f64 = 34.0;
/// The failure mark of a box sits this far from its right edge, left of the chevron, and takes this much more room.
const FAIL_MARK_X: f64 = 62.0;
const FAIL_MARK_ROOM: f64 = 26.0;

/// The dot and the text colour of a box's word.
fn word_colors(st: Option<Status>) -> (&'static str, &'static str) {
    use boxes_palette as p;
    match st {
        Some(Status::WaitsForYou) => (p::AMBER, p::AMBER_INK),
        Some(Status::Working) => (p::BLUE, p::BLUE_INK),
        Some(Status::Quiet) => (p::SLATE, p::SLATE_INK),
        Some(Status::Finished) => (p::GREEN, p::GREEN_INK),
        Some(Status::Abandoned) => (p::RED, p::RED_INK),
        None => ("none", colors::GREY),
    }
}

/// The small second note after a box's word: what is inside it, else that it began before today. Never a count, a step
/// or a helper: the width of a box never follows them. A question not known is not a note at all (B6). A box's starter
/// is never a note: it has its own place, [`StarterTab`], so what is inside a box never hides who started it (fp-N1).
enum Note {
    WaitsInside(usize),
    WorkInside,
    Began(String),
}

/// What a box says of its starter where no line comes in to show it (R-001, R-090), on a tab on its top edge, the place
/// a line from its starter would come in: a starter recorded as a session not on the page at the minute, by that
/// session's name ("started by X, not on show": the box has no line, from him or from anyone), or a starter that is not
/// known. A starter a line shows (him, recorded; a session on show) has no tab; nor has a worked-out one, which
/// `lines::line_kind` draws as a take-over.
enum StarterTab {
    NotKnown,
    NotOnShow(String),
}

fn starter_tab(ctx: &Ctx<'_>, bx: &WorkBox) -> Option<StarterTab> {
    match &bx.starter {
        Known::NotKnown { .. } => Some(StarterTab::NotKnown),
        Known::Recorded {
            value: Starter::Session { id },
            ..
        } if !ctx
            .day
            .sessions
            .iter()
            .zip(boxes::on_show_set(
                &ctx.day.sessions,
                &ctx.state.sessions,
                ctx.cfg.now,
            ))
            .any(|(s, on)| on && s.id == *id) =>
        {
            Some(StarterTab::NotOnShow(starter_name(ctx, id)))
        }
        Known::Recorded { .. } | Known::WorkedOut { .. } => None,
    }
}

fn note_of(ctx: &Ctx<'_>, bx: &WorkBox) -> Option<Note> {
    if !bx.waits_inside.is_empty() {
        return Some(Note::WaitsInside(bx.waits_inside.len()));
    }
    if bx.works_inside {
        return Some(Note::WorkInside);
    }
    let start = ctx.day.sessions.get(bx.root)?.times.start()?;
    let today = boxes::day_start(ctx.cfg.now);
    if start >= today {
        return None;
    }
    let name = if start >= today - 1440.0 {
        "yesterday".to_string()
    } else {
        day_name(ctx.day, start)
    };
    Some(Note::Began(format!("began {name}")))
}

/// The name a starter not on show is said by: its tag where the day holds the session, else its id.
fn starter_name(ctx: &Ctx<'_>, id: &str) -> String {
    ctx.day
        .sessions
        .iter()
        .find(|s| s.id == id)
        .map(|s| {
            if layered(ctx) || ctx.cfg.titles {
                s.name.as_str()
            } else {
                s.tag.as_str()
            }
        })
        .filter(|t| !t.is_empty())
        .unwrap_or(id)
        .to_string()
}

/// The size and weight of a starter tab's words.
const TAB_FONT: (f64, f64) = (11.5, 400.0);
/// A starter tab's height, its top above the box's top edge, its padding each side and its left edge in the box.
const TAB_H: f64 = 16.0;
const TAB_TOP: f64 = -11.0;
const TAB_PAD: f64 = 7.0;
const TAB_X: f64 = 8.0;

/// What a tab says of a starter, in `room`: "started by <name>, not on show", the name cut to the room the words leave,
/// else "starter not on show" (the statement's record still names the session); "starter not known" for one not known.
/// The short forms are said whatever the room: the fact is never dropped (R-090).
fn tab_text(m: &dyn MeasureText, tab: &StarterTab, room: f64) -> String {
    let name = match tab {
        StarterTab::NotKnown => return "starter not known".to_string(),
        StarterTab::NotOnShow(name) => name,
    };
    let (head, tail) = ("started by ", ", not on show");
    let (size, weight) = TAB_FONT;
    let left = room - tw(m, head, size, weight) - tw(m, tail, size, weight);
    let named = format!("{head}{}{tail}", fit(m, name, size, weight, left));
    if tw(m, &named, size, weight) <= room {
        named
    } else {
        "starter not on show".to_string()
    }
}

/// The starter tab of a box (see [`StarterTab`]): a small label on its top edge, bordered as its fact is known (solid
/// for a record, dotted for not known, as the legend draws them), its words said about the box's root and resting on
/// the starter's record, so the page lists it with its mark (C-090).
fn box_starter_tab(ctx: &Ctx<'_>, n: &SessionNode, bx: &WorkBox, list: &mut DrawList) {
    use boxes_palette as p;
    let Some(tab) = starter_tab(ctx, bx) else {
        return;
    };
    let m = ctx.measure;
    let room = n.w - 2.0 * TAB_X - 2.0 * TAB_PAD;
    let text = tab_text(m, &tab, room);
    let w = tw(m, &text, TAB_FONT.0, TAB_FONT.1) + 2.0 * TAB_PAD;
    let dash = match tab {
        StarterTab::NotKnown => NOT_KNOWN_DASH,
        StarterTab::NotOnShow(_) => "none",
    };
    rect(
        list,
        &[
            (Attr::X, Val::Num(TAB_X)),
            (Attr::Y, Val::Num(TAB_TOP)),
            (Attr::Width, Val::Num(js::r1(w))),
            (Attr::Height, Val::Num(TAB_H)),
            (Attr::Rx, Val::Num(TAB_H / 2.0)),
            (Attr::Fill, Val::Str("#fff")),
            (Attr::Stroke, Val::Str(p::SLATE)),
            (Attr::StrokeWidth, Val::Num(1.0)),
            (Attr::StrokeDasharray, Val::Str(dash)),
        ],
    );
    let whose = ctx.day.sessions.get(bx.root).map_or("", |h| h.id.as_str());
    open_said(
        list,
        (TAB_X + TAB_PAD, TAB_TOP + TAB_H / 2.0 + 4.0),
        (TAB_FONT.0, TAB_FONT.1, p::MUTE_INK),
        None,
    );
    list.say_about(&text, &[], whose, &bx.starter);
    list.end();
}

/// A box of the first page or History, as the approved picture draws it: its name whole, then one line with a dot, the
/// holder's word, and one short note; the box's size is [`super::tree::size_box`]'s, from the name alone. `open` is
/// whether the box is opened (its chevron points down).
pub fn box_face(ctx: &Ctx<'_>, n: &SessionNode, bx: &WorkBox, open: bool, list: &mut DrawList) {
    use boxes_palette as p;
    if layered(ctx) {
        now_face(ctx, n, bx, open, list);
        return;
    }
    let st = status_word(&bx.status);
    let waiting = st == Some(Status::WaitsForYou);
    let muted = matches!(st, Some(Status::Finished | Status::Abandoned) | None);
    let (stroke, fill, sw) = if waiting {
        (p::AMBER, p::AMBER_BG, 2.0)
    } else if open {
        (p::OPEN_RULE, "#fff", 1.5)
    } else if muted {
        (p::RULE_MUTE, "#fbfbfc", 1.0)
    } else {
        (p::RULE, "#fff", 1.0)
    };
    rect(
        list,
        &[
            (Attr::Class, Val::Str("hit")),
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(n.w)),
            (Attr::Height, Val::Num(n.h)),
            (Attr::Rx, Val::Num(10.0)),
            (Attr::Fill, Val::Str(fill)),
            (Attr::Stroke, Val::Str(stroke)),
            (Attr::StrokeWidth, Val::Num(sw)),
        ],
    );
    let name_ink = if muted { p::MUTE_INK } else { colors::INK };
    let mut ty = 19.0;
    for l in &n.title_lines {
        label(list, (BOX_TEXT_X, ty), l, (15.5, 600.0, name_ink), None);
        ty += 19.0;
    }
    box_status_line(ctx, n, bx, st, n.h - 17.0, list);
    box_starter_tab(ctx, n, bx, list);
    if !n.unseen_fail_names.is_empty() {
        box_failure_mark(list, n);
    }
    if bx.members.len() > 1 {
        chevron(list, n, bx, open);
    } else {
        chevron_path(list, n.w - 30.0, n.h - 30.0, open);
    }
}

/// The failure mark of a box: one small red triangle on its foot line, left of the chevron, that opens what failed (the name above it is never covered). R-008: a failure of a
/// session on show keeps its mark; its words are in the pop-up and in what it opens.
fn box_failure_mark(list: &mut DrawList, n: &SessionNode) {
    open_failed(list, n);
    rect(
        list,
        &[
            (Attr::X, Val::Num(js::r1(n.w - FAIL_MARK_X))),
            (Attr::Y, Val::Num(js::r1(n.h - 34.0))),
            (Attr::Width, Val::Num(24.0)),
            (Attr::Height, Val::Num(22.0)),
            (Attr::Rx, Val::Num(5.0)),
            (Attr::Fill, Val::Str("#fff")),
            (Attr::FillOpacity, Val::Num(0.0)),
            (Attr::Stroke, Val::Str("none")),
        ],
    );
    tri(
        list,
        js::r1(n.w - FAIL_MARK_X + 11.0),
        js::r1(n.h - 22.5),
        5.5,
        colors::FAIL,
        None,
    );
    list.end();
}

/// The line at the foot of a box: the dot, the word and the note. The note is dropped when it does not fit beside the
/// chevron; what is inside the box is the one note kept at any width (R-008).
fn box_status_line(
    ctx: &Ctx<'_>,
    n: &SessionNode,
    bx: &WorkBox,
    st: Option<Status>,
    y: f64,
    list: &mut DrawList,
) {
    use boxes_palette as p;
    let m = ctx.measure;
    let (dot, ink) = word_colors(st);
    let weight = if st == Some(Status::WaitsForYou) {
        700.0
    } else {
        650.0
    };
    let (dot_x, word_x) = (BOX_TEXT_X + 6.0, BOX_TEXT_X + 17.0);
    let cy = y - 4.5;
    if st.is_some() {
        circle(
            list,
            &[
                (Attr::Cx, Val::Num(dot_x)),
                (Attr::Cy, Val::Num(cy)),
                (Attr::R, Val::Num(4.5)),
                (Attr::Fill, Val::Str(dot)),
            ],
        );
    } else {
        circle(
            list,
            &[
                (Attr::Cx, Val::Num(dot_x)),
                (Attr::Cy, Val::Num(cy)),
                (Attr::R, Val::Num(3.7)),
                (Attr::Fill, Val::Str("none")),
                (Attr::Stroke, Val::Str(p::SLATE)),
                (Attr::StrokeWidth, Val::Num(1.5)),
            ],
        );
    }
    let word = st.map_or("not known", Status::word);
    let whose = ctx
        .day
        .sessions
        .get(bx.holder)
        .map_or(n.id.as_str(), |h| h.id.as_str());
    open_said(list, (word_x, y), (13.5, weight, ink), None);
    list.say_about(word, &[], whose, &bx.status);
    list.end();
    let word_w = tw(m, word, 13.5, weight);
    if let Some(note) = note_of(ctx, bx) {
        let x = word_x + word_w + 14.0;
        let fail_room = if n.unseen_fail_names.is_empty() {
            0.0
        } else {
            FAIL_MARK_ROOM
        };
        let room = n.w - BOX_CHEVRON_ROOM - fail_room - x;
        box_note(ctx, (&note, x, y), room, list);
    }
}

/// The note after the word, with its separator, when it fits in `room` (what is inside a box is always drawn).
fn box_note(ctx: &Ctx<'_>, at: (&Note, f64, f64), room: f64, list: &mut DrawList) {
    use boxes_palette as p;
    let m = ctx.measure;
    let (note, x, y) = at;
    let waits;
    let (text, ink, inside) = match note {
        Note::WaitsInside(n) => {
            waits = waits_inside_text(*n);
            (waits.as_str(), p::AMBER_INK, true)
        }
        Note::WorkInside => ("work inside", p::BLUE_INK, true),
        Note::Began(t) => (t.as_str(), p::MUTE_INK, false),
    };
    if !inside && tw(m, text, 13.0, 400.0) > room {
        return;
    }
    label(list, (x - 9.0, y), "·", (13.0, 400.0, colors::FAINT), None);
    if inside {
        let counted = [Known::worked_out((), Rule::CountedFromFacts)];
        said(list, (x, y), text, (13.0, 600.0, ink), None, &counted);
        return;
    }
    label(list, (x, y), text, (13.0, 400.0, ink), None);
}

/// `cardHtml(n)`; `bx` is the box the card stands for, when it is one (its name is the root's, its word the holder's).
pub fn card(ctx: &Ctx<'_>, n: &SessionNode, bx: Option<&WorkBox>, list: &mut DrawList) {
    let m = ctx.measure;
    let known = card_known(ctx, n, bx);
    let st = status_word(&known);
    let waiting = st == Some(Status::WaitsForYou);
    let working = st == Some(Status::Working);
    let live = going(st);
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
    if !ctx.cfg.titles {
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
    }
    card_status(ctx, n, bx, &known, list);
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
    } else if !n.step_line.is_empty() || live {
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
    } else if live && js::truthy(n.hd) {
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
    if n.unseen_fail_names.is_empty()
        && let Some(b) = bx
    {
        inside_notes(ctx, list, n, b);
    }
    if let Some(b) = bx.filter(|b| b.members.len() > 1) {
        chevron(list, n, b, false);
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

/// The mark at the left of a pill: a triangle, a dot or the two bars of a wait. A dot or the bars state the status:
/// that statement is listed, about the session (C-090). A status that is not known gets no mark and no statement.
fn pill_mark(list: &mut DrawList, n: &SessionNode, k: &Known<Status>) {
    let st = status_word(k);
    if pill_status_mark(list, n, st) {
        let word = st.map_or("not known", Status::word);
        list.say_by_mark(Statement::new(word, Vec::new()).about(n.id.as_str(), k));
    }
}

/// Draws the pill's mark; whether the mark drawn stands for its status (not a failure's triangle, not nothing).
fn pill_status_mark(list: &mut DrawList, n: &SessionNode, st: Option<Status>) -> bool {
    let fails = !n.unseen_fail_names.is_empty();
    let past = !n.past_fail.is_empty();
    if fails {
        tri(list, 16.0, 13.0, 5.5, colors::FAIL, None);
        false
    } else if past {
        tri(list, 16.0, 13.0, 5.2, "#fff", Some(colors::FAIL));
        false
    } else if st == Some(Status::Working) {
        circle(
            list,
            &[
                (Attr::Cx, Val::Num(15.5)),
                (Attr::Cy, Val::Num(13.0)),
                (Attr::R, Val::Num(4.5)),
                (Attr::Fill, Val::Str(colors::WORK)),
            ],
        );
        true
    } else if st == Some(Status::WaitsForYou) {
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
        true
    } else if going(st) {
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
        true
    } else {
        false
    }
}

/// `pillHtml(n)`.
pub fn pill(ctx: &Ctx<'_>, n: &SessionNode, list: &mut DrawList) {
    let m = ctx.measure;
    let fails = !n.unseen_fail_names.is_empty();
    let past = !n.past_fail.is_empty();
    let known = status_known(ctx, n);
    let st = status_word(&known);
    let working = st == Some(Status::Working);
    let waiting = st == Some(Status::WaitsForYou);
    let stroke = if fails || past {
        colors::FAIL
    } else if working {
        colors::WORK
    } else if waiting {
        colors::WAIT
    } else if going(st) {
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
    pill_mark(list, n, &known);
    let tc = if going(st) { colors::INK } else { colors::GREY };
    let mut tx = 10.0 + n.mark;
    if ctx.cfg.titles {
        label(list, (tx, 17.8), &n.title_fit, (13.0, 600.0, tc), None);
    } else {
        label(list, (tx, 17.8), &n.tag, (13.0, 700.0, tc), None);
        tx += tw(m, &n.tag, 13.0, 700.0) + 7.0;
        label(
            list,
            (tx, 17.8),
            &n.title_fit,
            (13.0, 400.0, colors::GREY),
            None,
        );
    }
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

/// The rails' dot at the session's line, inside its node. A dot in a status's colour states the status: that statement
/// is listed, about the session (C-090).
fn rail_dot(out: &mut Out, n: &SessionNode, k: &Known<Status>, x: f64) {
    let st = status_word(k);
    let unseen = !n.unseen_fail_names.is_empty();
    if !unseen && going(st) {
        let word = st.map_or("not known", Status::word);
        out.list
            .say_by_mark(Statement::new(word, Vec::new()).about(n.id.as_str(), k));
    }
    let dc = if unseen {
        colors::FAIL
    } else if st == Some(Status::Working) {
        colors::WORK
    } else if st == Some(Status::WaitsForYou) {
        colors::WAIT
    } else if going(st) {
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

/// The pop-up of a node: its name, its word and how the word is known (I6, the rule behind "quiet"). A box that stands
/// for a line of work says whose record each part quotes: the name is the root's, the word is the holder's (N18).
pub fn quote_tip(ctx: &Ctx<'_>, n: &SessionNode, bx: Option<&WorkBox>) -> String {
    let known = card_known(ctx, n, bx);
    let word = status_word(&known).map_or("not known", Status::word);
    let how = how_known(&known);
    if layered(ctx) || ctx.cfg.titles {
        // titles, never codes (R-001 as changed): the pop-up names the session by its title alone
        let who = if ctx.cfg.titles { n.shown() } else { &n.name };
        return format!("{who} · {word}, {how}");
    }
    let holder = bx
        .and_then(|b| ctx.day.sessions.get(b.holder))
        .filter(|h| h.id != n.id);
    match holder {
        Some(h) => format!(
            "{} · {} · name from {}, word from {} ({}): {word}, {how}",
            n.tag, n.name, n.tag, h.tag, h.name
        ),
        None => format!("{} · {} · {word}, {how}", n.tag, n.name),
    }
}

/// Every shown session as a node, in `shown` order; sets `x0`.
pub fn draw_sessions(ctx: &Ctx<'_>, tree: &mut Tree, out: &mut Out) {
    let shown = tree.shown.clone();
    let level = box_level(&ctx.day.sessions, &ctx.state.sessions, &[]);
    for i in shown {
        let Some(n) = tree.all.get(i).cloned() else {
            continue;
        };
        let fold = n.work.as_ref().and_then(|w| {
            tree.levels
                .iter()
                .flat_map(|l| &l.folds)
                .find(|f| f.at == w.id)
        });
        let bx = n.work.as_ref().or_else(|| {
            level
                .boxes
                .iter()
                .find(|b| ctx.day.sessions.get(b.root).is_some_and(|s| s.id == n.id))
        });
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
            h: n.h
                + if n.card && unseen && n.work.is_none() {
                    14.0
                } else {
                    0.0
                },
            act: &fold.map_or_else(|| format!("s:{}", n.tag), |f| format!("fold:{}", f.at.0)),
            back: false,
            tip: &fold.map_or_else(|| format!("{}{earlier}", quote_tip(ctx, &n, bx)), fold_text),
        });
        if let Some(f) = fold {
            fold_face(n.w, n.h, f, &mut out.list);
        } else if let Some(w) = &n.work {
            let open = tree.opened.contains(&w.id);
            box_face(ctx, &n, w, open, &mut out.list);
        } else if n.card {
            card(ctx, &n, bx, &mut out.list);
        } else {
            pill(ctx, &n, &mut out.list);
        }
        if tree.rails {
            rail_dot(out, &n, &status_known(ctx, &n), x);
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
        // a session whose times are not known gets no time and no play-back from one (R-090)
        let Some(start) = n.start else { continue };
        let prefix = if start < tree.day0 {
            let name = day_name(ctx.day, start);
            format!("{} ", name.chars().take(3).collect::<String>())
        } else {
            String::new()
        };
        let lab = format!("{prefix}{}", hm(ctx.day, start));
        let w = tw(ctx.measure, &lab, 13.0, 400.0) + 8.0;
        let xr = if Some(i) == focus {
            -foc_w / 2.0 - 14.0 - ops_w - 12.0
        } else {
            -(if n.card { n.w } else { n.pill_w }) / 2.0 - 12.0
        };
        out.begin_put(&Put {
            key: &format!("tm:{}", n.id),
            kind: "time",
            x: xr - w,
            y: n.y + if n.card { 10.5 } else { 2.8 },
            w,
            h: 20.0,
            act: &format!("t:{start}"),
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

/// The box of the first page that holds a session (it is the box's root or a part inside it).
fn box_of_session(ctx: &Ctx<'_>, session: usize) -> Option<WorkBox> {
    box_level(&ctx.day.sessions, &ctx.state.sessions, &[])
        .boxes
        .into_iter()
        .find(|b| b.root == session || b.members.contains(&session))
}

/// Whether work is still going in a box: its holder is going, or a wait or work is inside it. Stop is offered for it
/// (R-008: what is folded into a box stays one opening away; fp-K9 found 28 misses of `op:stop` in C-021).
fn box_is_going(b: &WorkBox) -> bool {
    going(status_word(&b.status)) || b.works_inside || !b.waits_inside.is_empty()
}

/// Answer, Open in the app and Stop beside the opened session, and its times in history. History is a record (O1,
/// R-028): its status is the one at the History minute, and an answer or a stop would reach the session as it is now,
/// so History offers neither; Open in the app stays.
pub fn draw_focus_ops(ctx: &Ctx<'_>, tree: &Tree, out: &mut Out) {
    let Some(foc) = tree.focus.and_then(|i| tree.all.get(i)) else {
        return;
    };
    let now = !ctx.cfg.history;
    let foc_status = status_value(ctx, foc);
    let mut ops: Vec<(&str, &str, bool)> = Vec::new();
    if now && foc_status == Some(Status::WaitsForYou) {
        ops.push(("answer", "Answer", true));
    }
    ops.push(("app", "Open in the app", false));
    if now
        && (going(foc_status)
            || box_of_session(ctx, foc.session)
                .as_ref()
                .is_some_and(box_is_going))
    {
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

// ---- Now's layers (pictures 01, 12, 13; R-095; ts-S7) --------------------------------------------------------------

/// Whether the picture is Now's layered tree (`cfg.layer` on the first page of Now).
fn layered(ctx: &Ctx<'_>) -> bool {
    ctx.cfg.layer.is_some() && !ctx.cfg.history && ctx.cfg.level == Level::All
}

/// The room a box of Now's layers takes below the old face: its plan bar and its step line, always, so a plan that
/// comes or goes on a refresh moves nothing (R-041); and "Under it" on a box whose sessions are not on show.
const FACE_BAR: f64 = 34.0;
const FACE_UNDER: f64 = 70.0;
/// The order "Under it" counts words in (picture 12: "2 working · 1 new report · 2 earlier reports").
const UNDER_ORDER: [Word; 6] = [
    Word::Working,
    Word::AsksYou,
    Word::StoppedNoReport,
    Word::NewReport,
    Word::Reported,
    Word::Finished,
];

/// How much taller than its name makes it a box of Now's layers is ([`super::tree::size_box`]); 0 elsewhere. A box is
/// closed when none of what it started is on show (`kids` holds only the shown ones).
#[must_use]
pub fn face_extra(ctx: &Ctx<'_>, n: &SessionNode) -> f64 {
    let Some(bx) = n.work.as_ref().filter(|_| layered(ctx)) else {
        return 0.0;
    };
    FACE_BAR
        + if n.kids.is_empty() && bx.members.len() > 1 {
            FACE_UNDER
        } else {
            0.0
        }
}

/// The dot, the ink, and the box's border and fill for a word of the pictures.
fn now_colors(w: Option<Word>) -> (&'static str, &'static str, &'static str, &'static str) {
    use boxes_palette as p;
    match w {
        Some(Word::Working) => (p::GREEN, p::GREEN_INK, p::RULE, "#fff"),
        Some(Word::AsksYou) => (p::AMBER, p::AMBER_INK, p::AMBER, p::AMBER_BG),
        Some(Word::StoppedNoReport) => (p::RED, p::RED_INK, p::RED, "#fdeeee"),
        Some(Word::NewReport) => (p::BLUE, p::BLUE_INK, p::RULE, "#fff"),
        Some(Word::Reported | Word::Finished) => (p::SLATE, p::SLATE_INK, p::RULE_MUTE, "#fbfbfc"),
        None => ("none", colors::GREY, p::RULE, "#fff"),
    }
}

/// A box of Now as pictures 01, 12 and 13 draw it: its title (never a code), its word with how it is known and its
/// plan's steps done of all, the plan bar, the step in progress, and on a closed box what is under it. A holder whose
/// word is none of the pictures' keeps the reader's word on that line ([`box_status_line`]). The plan comes from the
/// holder's record; a plan not sent or not read is said as not known, never drawn as empty.
fn now_face(ctx: &Ctx<'_>, n: &SessionNode, bx: &WorkBox, open: bool, list: &mut DrawList) {
    use boxes_palette as p;
    let m = ctx.measure;
    let holder = ctx.day.sessions.get(bx.holder);
    let state = holder.and_then(|h| ctx.state.sessions.iter().find(|x| x.id == h.id));
    let word = holder.map_or_else(truth::not_sent, |h| boxes::now_word(h, state));
    let w = boxes::word_value(&word);
    let (dot, ink, stroke, fill) = now_colors(w);
    rect(
        list,
        &[
            (Attr::Class, Val::Str("hit")),
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(n.w)),
            (Attr::Height, Val::Num(n.h)),
            (Attr::Rx, Val::Num(10.0)),
            (Attr::Fill, Val::Str(fill)),
            (
                Attr::Stroke,
                Val::Str(if open { p::OPEN_RULE } else { stroke }),
            ),
            (
                Attr::StrokeWidth,
                Val::Num(if w == Some(Word::AsksYou) { 2.0 } else { 1.0 }),
            ),
        ],
    );
    let mut ty = 19.0;
    for l in &n.title_lines {
        label(list, (BOX_TEXT_X, ty), l, (15.5, 600.0, colors::INK), None);
        ty += 19.0;
    }
    let base = BOX_PAD + js::num(n.title_lines.len()) * BOX_LINE;
    let y = base - 17.0;
    let whose = holder.map_or(n.id.as_str(), |h| h.id.as_str());
    let plan = holder.map_or_else(truth::not_sent, |h| h.said.plan_bar.clone());
    let style = (13.5, 400.0, p::MUTE_INK);
    let word_x = BOX_TEXT_X + 17.0;
    if let Some(wv) = w {
        circle(
            list,
            &[
                (Attr::Cx, Val::Num(BOX_TEXT_X + 6.0)),
                (Attr::Cy, Val::Num(y - 4.5)),
                (Attr::R, Val::Num(4.5)),
                (Attr::Fill, Val::Str(dot)),
            ],
        );
        open_said(list, (word_x, y), (13.5, 650.0, ink), None);
        list.say_about(wv.word(), &[], whose, &word);
        list.end();
        if let Known::Recorded { value, .. } | Known::WorkedOut { value, .. } = &plan {
            // the steps done of all beside the word, shorter where the box is narrow; the bar below says it at any width
            let x = word_x + tw(m, wv.word(), 13.5, 650.0) + 14.0;
            let room = n.w - BOX_TEXT_X - x;
            let long = format!("{} of {} steps", value.done, value.total);
            let short = format!("{} of {}", value.done, value.total);
            let steps = [long, short]
                .into_iter()
                .find(|t| tw(m, t, 13.5, 400.0) <= room);
            if let Some(steps) = steps {
                label(list, (x - 9.0, y), "·", (13.0, 400.0, colors::FAINT), None);
                said(list, (x, y), &steps, style, None, &[plan.ground()]);
            }
        }
    } else {
        box_status_line(ctx, n, bx, status_word(&bx.status), y, list);
    }
    plan_bar(list, n.w, y + 10.0, &plan);
    // the box's last line sits beside the chevron and the failure mark: it ends before them (F6, 13 of 22 boxes)
    let under_shown = n.kids.is_empty() && bx.members.len() > 1;
    let fail_room = if n.unseen_fail_names.is_empty() {
        0.0
    } else {
        FAIL_MARK_ROOM
    };
    let last_room = n.w - BOX_TEXT_X - BOX_CHEVRON_ROOM - fail_room;
    let step_room = if under_shown {
        n.w - 2.0 * BOX_TEXT_X
    } else {
        last_room
    };
    let step = match &plan {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
            value.current.as_deref().map_or_else(
                || "no step in progress".to_owned(),
                |c| fit(m, c, 13.5, 400.0, step_room),
            )
        }
        Known::NotKnown { .. } => "its plan".to_owned(),
    };
    said(
        list,
        (BOX_TEXT_X, y + 34.0),
        &step,
        style,
        None,
        &[plan.ground()],
    );
    if under_shown {
        let under = under_it(ctx, bx);
        let counted = [Known::worked_out((), Rule::CountedFromFacts)];
        let lines = wrap(m, &under, 13.5, 400.0, last_room, 3.0);
        for (k, l) in lines.iter().enumerate() {
            let ly = base + FACE_BAR + 20.0 + js::num(k) * 19.0;
            said(list, (BOX_TEXT_X, ly), l, style, None, &counted);
        }
    }
    box_starter_tab(ctx, n, bx, list);
    if !n.unseen_fail_names.is_empty() {
        box_failure_mark(list, n);
    }
    chevron_path(list, n.w - 30.0, n.h - 30.0, open);
}

/// The plan bar: one segment a step (twelve or fewer), the done ones dark; past twelve one bar filled by the share done.
/// Nothing where the plan is not known or has no steps: the step line says so.
fn plan_bar(list: &mut DrawList, box_w: f64, y: f64, plan: &Known<PlanBar>) {
    let (Known::Recorded { value, .. } | Known::WorkedOut { value, .. }) = plan else {
        return;
    };
    if value.total == 0 {
        return;
    }
    let (done, total) = (
        f64::from(value.done.min(value.total)),
        f64::from(value.total),
    );
    let width = box_w - 2.0 * BOX_TEXT_X;
    let bar = |list: &mut DrawList, x: f64, w: f64, fill: &str| {
        rect(
            list,
            &[
                (Attr::X, Val::Num(js::r1(x))),
                (Attr::Y, Val::Num(js::r1(y))),
                (Attr::Width, Val::Num(js::r1(w.max(0.0)))),
                (Attr::Height, Val::Num(5.0)),
                (Attr::Rx, Val::Num(2.5)),
                (Attr::Fill, Val::Str(fill)),
            ],
        );
    };
    if value.total <= 12 {
        let gap = 4.0;
        let seg = (width - gap * (total - 1.0)) / total;
        for k in 0..value.total {
            let x = BOX_TEXT_X + f64::from(k) * (seg + gap);
            bar(
                list,
                x,
                seg,
                if f64::from(k) < done {
                    "#3a4458"
                } else {
                    "#e3e6eb"
                },
            );
        }
    } else {
        bar(list, BOX_TEXT_X, width, "#e3e6eb");
        bar(list, BOX_TEXT_X, width * done / total, "#3a4458");
    }
}

/// "Under it: 2 working · 1 new report · 2 earlier reports": the words of the sessions inside a box other than its root
/// and holder, counted (picture 12). A word not known is counted as not known, never as another word.
fn under_it(ctx: &Ctx<'_>, bx: &WorkBox) -> String {
    let mut counts: Vec<(Option<Word>, usize)> = Vec::new();
    for &s in bx
        .members
        .iter()
        .filter(|&&s| s != bx.root && s != bx.holder)
    {
        let Some(sess) = ctx.day.sessions.get(s) else {
            continue;
        };
        let state = ctx.state.sessions.iter().find(|x| x.id == sess.id);
        let w = boxes::word_value(&boxes::now_word(sess, state));
        match counts.iter_mut().find(|(k, _)| *k == w) {
            Some((_, c)) => *c = c.saturating_add(1),
            None => counts.push((w, 1)),
        }
    }
    let order = |w: &Option<Word>| {
        w.map_or(UNDER_ORDER.len(), |w| {
            UNDER_ORDER.iter().position(|x| *x == w).unwrap_or(0)
        })
    };
    counts.sort_by_key(|(w, _)| order(w));
    let parts: Vec<String> = counts
        .iter()
        .map(|(w, c)| {
            let s = if *c == 1 { "" } else { "s" };
            match w {
                Some(Word::Working) => format!("{c} working"),
                Some(Word::AsksYou) => format!("{c} asking you"),
                Some(Word::StoppedNoReport) => format!("{c} stopped with no report"),
                Some(Word::NewReport) => format!("{c} new report{s}"),
                Some(Word::Reported) => format!("{c} earlier report{s}"),
                Some(Word::Finished) => format!("{c} finished"),
                None => format!("{c} not known"),
            }
        })
        .collect();
    format!("Under it: {}", parts.join(" · "))
}

/// What a fold says (pictures 01 and 12).
fn fold_text(f: &boxes::Fold) -> String {
    let k = f.boxes.len();
    match f.kind {
        FoldKind::Continued => format!("{k} earlier, continued by these"),
        FoldKind::Finished => format!("{k} finished sessions"),
        FoldKind::Reports if f.new > 0 => format!("{k} reports · {} new", f.new),
        FoldKind::Reports => format!("{k} reports"),
    }
}

/// A fold's row, in the place of its last box: a dashed box with what it holds, counted, and the chevron that shows
/// every layer.
fn fold_face(w: f64, h: f64, f: &boxes::Fold, list: &mut DrawList) {
    use boxes_palette as p;
    rect(
        list,
        &[
            (Attr::Class, Val::Str("hit")),
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(w)),
            (Attr::Height, Val::Num(h)),
            (Attr::Rx, Val::Num(10.0)),
            (Attr::Fill, Val::Str("#f7f8fa")),
            (Attr::Stroke, Val::Str(p::RULE)),
            (Attr::StrokeWidth, Val::Num(1.0)),
            (Attr::StrokeDasharray, Val::Str(WORKED_OUT_DASH)),
        ],
    );
    let counted = [Known::worked_out((), Rule::CountedFromFacts)];
    said(
        list,
        (BOX_TEXT_X, 24.0),
        &fold_text(f),
        (14.0, 400.0, p::SLATE_INK),
        None,
        &counted,
    );
    chevron_path(list, w - 30.0, h - 30.0, false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::boxes::BoxId;
    use crate::layout::draw::Layer;
    use crate::layout::input::{Config, Day, FileFacts, Session, State};
    use crate::layout::text::ApproxMeasure;
    use truth::{Place, Starter, Why};

    fn session(id: &str, tag: &str, name: &str) -> Session {
        Session {
            id: id.to_string(),
            tag: tag.to_string(),
            name: name.to_string(),
            ..Session::default()
        }
    }

    fn node(id: &str) -> SessionNode {
        SessionNode {
            id: id.to_string(),
            tag: "AA".to_string(),
            name: "First name".to_string(),
            session: 0,
            x: Some(0),
            card: true,
            w: 232.0,
            h: 90.0,
            title_lines: vec!["First name".to_string()],
            ..SessionNode::default()
        }
    }

    fn work_box(status: Known<Status>) -> WorkBox {
        WorkBox {
            id: BoxId("r".to_string()),
            root: 0,
            members: vec![0, 1],
            holder: 1,
            handed: 1,
            helpers: 0,
            starter: Known::recorded(
                Starter::You,
                Place::SessionLine {
                    file: "a.jsonl".to_string(),
                    line: 1,
                },
            ),
            status,
            waits_inside: vec![1],
            works_inside: true,
        }
    }

    fn with_ctx<R>(state: &State, f: impl FnOnce(&Ctx<'_>) -> R) -> R {
        let day = Day {
            sessions: vec![
                session("r", "AA", "First name"),
                session("h", "BB", "Second"),
            ],
            ..Day::default()
        };
        let (cfg, files, measure) = (Config::default(), FileFacts::default(), ApproxMeasure);
        f(&Ctx {
            day: &day,
            state,
            cfg: &cfg,
            files: &files,
            measure: &measure,
        })
    }

    #[test]
    fn a_session_without_a_state_is_not_known_never_ended() {
        with_ctx(&State::default(), |ctx| {
            let n = node("r");
            assert_eq!(status_value(ctx, &n), None);
            let k = status_known(ctx, &n);
            assert_eq!(how_known(&k), "not known: the data did not carry it");
            assert!(quote_tip(ctx, &n, None).contains("not known"));
            assert!(!quote_tip(ctx, &n, None).contains("ended"));
        });
    }

    #[test]
    fn the_pop_up_of_a_box_names_whose_record_each_part_quotes() {
        with_ctx(&State::default(), |ctx| {
            let n = node("r");
            let bx = work_box(Known::worked_out(Status::Quiet, Rule::WorkUnderIt));
            let tip = quote_tip(ctx, &n, Some(&bx));
            assert!(tip.contains("name from AA"), "{tip}");
            assert!(tip.contains("word from BB (Second)"), "{tip}");
            assert!(tip.contains("quiet, worked out: work under it"), "{tip}");
        });
    }

    #[test]
    fn a_box_with_members_has_a_chevron_that_opens_it_in_place() -> Result<(), String> {
        with_ctx(&State::default(), |ctx| {
            let n = node("r");
            let bx = work_box(Known::not_known(Why::NoRecord));
            let mut list = DrawList::default();
            card(ctx, &n, Some(&bx), &mut list);
            let els = list.decode(Layer::Nodes).map_err(|e| format!("{e:?}"))?;
            let evs: Vec<String> = flatten(&els)
                .iter()
                .filter_map(|e| {
                    e.attrs.iter().find_map(|(k, v)| match (k.as_str(), v) {
                        ("data-ev", crate::layout::draw::Decoded::Str(s)) => Some(s.clone()),
                        _ => None,
                    })
                })
                .collect();
            assert_eq!(evs, vec!["open|r".to_string()]);
            Ok(())
        })
    }

    /// Every string attribute value and every text of what a box draws.
    fn drawn_strings(
        ctx: &Ctx<'_>,
        n: &SessionNode,
        bx: &WorkBox,
    ) -> Result<(Vec<String>, Vec<String>), String> {
        let mut list = DrawList::default();
        box_face(ctx, n, bx, false, &mut list);
        let els = list.decode(Layer::Nodes).map_err(|e| format!("{e:?}"))?;
        let all = flatten(&els);
        let attrs = all
            .iter()
            .flat_map(|e| e.attrs.iter())
            .filter_map(|(_, v)| match v {
                crate::layout::draw::Decoded::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect();
        let texts = all.iter().filter_map(|e| e.text.clone()).collect();
        Ok((attrs, texts))
    }

    #[test]
    fn a_waiting_box_is_amber_and_never_blue() -> Result<(), String> {
        with_ctx(&State::default(), |ctx| {
            let n = node("r");
            let bx = work_box(Known::worked_out(Status::WaitsForYou, Rule::AskedYou));
            let (attrs, _) = drawn_strings(ctx, &n, &bx)?;
            assert!(attrs.iter().any(|a| a == "#e07b00"), "{attrs:?}");
            assert!(attrs.iter().any(|a| a == "#fff6e8"), "{attrs:?}");
            assert!(!attrs.iter().any(|a| a == colors::WAIT), "{attrs:?}");
            Ok(())
        })
    }

    #[test]
    fn a_box_says_its_name_and_one_word_and_no_count_or_step() -> Result<(), String> {
        with_ctx(&State::default(), |ctx| {
            let mut n = node("r");
            n.hr = 3.0;
            n.hd = 2.0;
            n.step_line = "reading the plan".to_string();
            n.tag = "ZZ".to_string();
            let bx = work_box(Known::worked_out(Status::Quiet, Rule::WorkUnderIt));
            let (_, texts) = drawn_strings(ctx, &n, &bx)?;
            assert!(texts.iter().any(|t| t == "First name"), "{texts:?}");
            assert!(texts.iter().any(|t| t == "quiet"), "{texts:?}");
            let joined = texts.join(" | ");
            for gone in ["helper", "reading the plan", "ZZ", "“"] {
                assert!(!joined.contains(gone), "{gone} in {joined}");
            }
            Ok(())
        })
    }

    #[test]
    fn a_box_does_not_change_size_or_place_when_its_word_changes() -> Result<(), String> {
        with_ctx(&State::default(), |ctx| {
            let n = node("r");
            let a = work_box(Known::worked_out(Status::Quiet, Rule::WorkUnderIt));
            let b = work_box(Known::worked_out(Status::WaitsForYou, Rule::AskedYou));
            let rects = |bx: &WorkBox| -> Result<Vec<f64>, String> {
                let mut list = DrawList::default();
                box_face(ctx, &n, bx, false, &mut list);
                let els = list.decode(Layer::Nodes).map_err(|e| format!("{e:?}"))?;
                Ok(flatten(&els)
                    .iter()
                    .filter(|e| e.tag == "rect")
                    .flat_map(|e| e.attrs.iter())
                    .filter_map(|(k, v)| match (k.as_str(), v) {
                        ("width" | "height", crate::layout::draw::Decoded::Num(x)) => Some(*x),
                        _ => None,
                    })
                    .take(2)
                    .collect())
            };
            assert_eq!(rects(&a)?, rects(&b)?);
            Ok(())
        })
    }

    #[test]
    fn a_starter_not_known_carries_the_not_known_mark_and_a_known_one_none() -> Result<(), String> {
        with_ctx(&State::default(), |ctx| {
            let n = node("r");
            // a wait and work inside take the note after the word; the starter keeps its own tab (fp-N1)
            let mut bx = work_box(Known::worked_out(Status::Quiet, Rule::WorkUnderIt));
            bx.starter = Known::not_known(Why::NoStarterRecord);
            let (attrs, texts) = drawn_strings(ctx, &n, &bx)?;
            assert!(texts.iter().any(|t| t == "1 waits inside"), "{texts:?}");
            assert!(texts.iter().any(|t| t == "starter not known"), "{texts:?}");
            assert!(
                attrs.iter().any(|a| a.split(' ').any(|c| c == "nk")),
                "{attrs:?}"
            );
            bx.waits_inside.clear();
            bx.works_inside = false;
            let (_, texts) = drawn_strings(ctx, &n, &bx)?;
            assert!(texts.iter().any(|t| t == "starter not known"), "{texts:?}");
            bx.starter = Known::recorded(
                Starter::You,
                Place::SessionLine {
                    file: "a.jsonl".to_string(),
                    line: 1,
                },
            );
            let (_, texts) = drawn_strings(ctx, &n, &bx)?;
            assert!(!texts.iter().any(|t| t.contains("not known")), "{texts:?}");
            Ok(())
        })
    }

    #[test]
    fn a_starter_not_on_show_is_said_at_every_width_and_beside_a_wait_inside_and_one_on_show_is_not()
    -> Result<(), String> {
        with_ctx(&State::default(), |ctx| {
            let mut n = node("r");
            // a wait inside: the note after the word is "1 waits inside", and the starter is still said (fp-N1)
            let mut bx = work_box(Known::worked_out(Status::Quiet, Rule::WorkUnderIt));
            let by = |id: &str| {
                Known::recorded(
                    Starter::Session { id: id.to_string() },
                    Place::SessionLine {
                        file: "a.jsonl".to_string(),
                        line: 1,
                    },
                )
            };
            let said = |n: &SessionNode, bx: &WorkBox| -> Result<Vec<String>, String> {
                let (_, texts) = drawn_strings(ctx, n, bx)?;
                Ok(texts
                    .into_iter()
                    .filter(|t| t.contains("not on show"))
                    .collect())
            };
            // a starter the day does not hold: said by its id, cut to the room the words leave, the words whole
            bx.starter = by("0f3e9a2b-5c1d-4e7f-9a0b-1c2d3e4f5a6b");
            n.w = 400.0;
            let wide = said(&n, &bx)?;
            assert_eq!(wide.len(), 1, "{wide:?}");
            assert!(
                wide.iter()
                    .all(|t| t.starts_with("started by 0f3e9a2b") && t.ends_with(", not on show")),
                "{wide:?}"
            );
            // a box as wide as the first page's, and the narrowest card: the fact is said, never dropped
            for w in [240.0, 150.0] {
                n.w = w;
                assert_eq!(said(&n, &bx)?.len(), 1, "at {w} px");
            }
            let (_, texts) = drawn_strings(ctx, &n, &bx)?;
            assert!(texts.iter().any(|t| t == "1 waits inside"), "{texts:?}");
            // a starter on show (its own box, with the line to this one): no such note
            n.w = 400.0;
            bx.starter = by("h");
            assert!(said(&n, &bx)?.is_empty());
            Ok(())
        })
    }

    #[test]
    fn a_failure_of_a_box_keeps_its_mark_on_the_foot_line_not_over_the_name() -> Result<(), String>
    {
        with_ctx(&State::default(), |ctx| {
            let mut n = node("r");
            n.unseen_fail_names = vec!["Owner report".to_string()];
            n.fail_ids = vec!["h1".to_string()];
            let bx = work_box(Known::worked_out(Status::Quiet, Rule::WorkUnderIt));
            let (attrs, _) = drawn_strings(ctx, &n, &bx)?;
            assert!(attrs.iter().any(|a| a == "failed|AA|h1"), "{attrs:?}");
            let mut list = DrawList::default();
            box_face(ctx, &n, &bx, false, &mut list);
            let els = list.decode(Layer::Nodes).map_err(|e| format!("{e:?}"))?;
            let want = crate::layout::draw::Decoded::Str("failed|AA|h1".to_string());
            let marked: Vec<f64> = flatten(&els)
                .iter()
                .filter(|e| e.attrs.iter().any(|(_, v)| *v == want))
                .flat_map(|g| g.children.iter())
                .filter(|c| c.tag == "rect")
                .flat_map(|c| c.attrs.iter())
                .filter_map(|(k, v)| match (k.as_str(), v) {
                    ("y", crate::layout::draw::Decoded::Num(y)) => Some(*y),
                    _ => None,
                })
                .collect();
            assert!(!marked.is_empty());
            assert!(marked.iter().all(|y| *y >= n.h - 34.0), "{marked:?}");
            Ok(())
        })
    }

    #[test]
    fn a_status_not_known_is_said_as_not_known_never_as_an_empty_quote() -> Result<(), String> {
        with_ctx(&State::default(), |ctx| {
            let n = node("r");
            let bx = work_box(Known::not_known(Why::NoRecord));
            let (_, texts) = drawn_strings(ctx, &n, &bx)?;
            assert!(texts.iter().any(|t| t == "not known"), "{texts:?}");
            assert!(
                !texts.iter().any(|t| t.contains('“') || t.contains('”')),
                "{texts:?}"
            );
            Ok(())
        })
    }

    #[test]
    fn stop_is_offered_for_a_box_with_work_inside_though_its_holder_is_finished() {
        let mut b = work_box(Known::worked_out(Status::Finished, Rule::WorkUnderIt));
        b.waits_inside.clear();
        b.works_inside = false;
        assert!(!box_is_going(&b));
        b.works_inside = true;
        assert!(box_is_going(&b));
        b.works_inside = false;
        b.waits_inside = vec![1];
        assert!(box_is_going(&b));
    }

    /// A box of Now's layers whose holder's step in progress is `step`, drawn; the step line's right edge (its x and the
    /// measured width of what is drawn) and the box's width.
    fn now_step_edge(fails: bool, step: &str) -> Result<(f64, f64), String> {
        let mut holder = session("h", "BB", "Second");
        holder.said.plan_bar = Known::recorded(
            PlanBar {
                done: 2,
                total: 5,
                current: Some(step.to_string()),
            },
            Place::SessionLine {
                file: "h.jsonl".to_string(),
                line: 1,
            },
        );
        let day = Day {
            sessions: vec![session("r", "AA", "First name"), holder],
            ..Day::default()
        };
        let cfg = Config {
            layer: Some(1),
            level: Level::All,
            history: false,
            ..Config::default()
        };
        let (state, files, measure) = (State::default(), FileFacts::default(), ApproxMeasure);
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &measure,
        };
        let mut n = node("r");
        n.w = 240.0;
        n.h = BOX_PAD + BOX_LINE + FACE_BAR;
        if fails {
            n.unseen_fail_names = vec!["Owner report".to_string()];
            n.fail_ids = vec!["h1".to_string()];
        }
        let mut bx = work_box(Known::worked_out(Status::Quiet, Rule::WorkUnderIt));
        bx.members = vec![1];
        let mut list = DrawList::default();
        box_face(&ctx, &n, &bx, false, &mut list);
        let els = list.decode(Layer::Nodes).map_err(|e| format!("{e:?}"))?;
        let line = flatten(&els)
            .into_iter()
            .find(|e| e.text.as_deref().is_some_and(|t| t.starts_with("Wait for")))
            .ok_or("the step line is drawn")?;
        let x = line
            .attrs
            .iter()
            .find_map(|(k, v)| match (k.as_str(), v) {
                ("x", crate::layout::draw::Decoded::Num(x)) => Some(*x),
                _ => None,
            })
            .ok_or("the step line has its x")?;
        let text = line.text.clone().unwrap_or_default();
        Ok((x + tw(&measure, &text, 13.5, 400.0), n.w))
    }

    #[test]
    fn the_last_line_of_a_box_ends_before_its_failure_mark_and_its_chevron() -> Result<(), String> {
        let step =
            "Wait for the usage reset at 23:20 UTC, then start the next unit and list the rest.";
        // the failure mark's triangle starts 5.5 px right of where FAIL_MARK_X puts its rect, 11 px wide around its middle
        let (right, w) = now_step_edge(true, step)?;
        let mark_left = w - FAIL_MARK_X + 11.0 - 5.5;
        assert!(
            right < mark_left,
            "step text ends at {right}, the mark starts at {mark_left}"
        );
        // with no failure the chevron's arrow starts 8 px right of where it is put (n.w - 30)
        let (right, w) = now_step_edge(false, step)?;
        let chev_left = w - 30.0 + 8.0;
        assert!(
            right < chev_left,
            "step text ends at {right}, the chevron starts at {chev_left}"
        );
        Ok(())
    }

    fn flatten(els: &[crate::layout::draw::Element]) -> Vec<&crate::layout::draw::Element> {
        let mut out = Vec::new();
        for e in els {
            out.push(e);
            out.extend(flatten(&e.children));
        }
        out
    }
}
