//! The conversion: the read step's sessions to the page's data (port of `toToolData`).

use crate::app_records::{AppIndex, AppRecord};
use crate::embedded::Replay;
use crate::js::{self, MIN_MS, display, feq, num_or, r1, truthy};
use crate::model::{
    Away, Day, Event, Failure, FileFacts, FirstPageFacts, FirstPageInput, Helper, HookFired,
    HookLine, LastAsk, Launch, Owner, PlanItem, Session, SessionHooks, SnapHooks, SnapSession,
    Snapshot, StatusTimes, Times, ToolData, Waiting, Week, Written,
};
use crate::model::{LaunchVia, PageAdded, SideChat};
use crate::refusals;
use crate::starter::{StarterInput, starter_of_sessions};
use crate::status::{self, Ask, StatusFacts, status_at};
use crate::takeover::{TakeOverInput, take_overs};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use truth::said::{DaySaid, FindText, OlderSession, Under};
use truth::{AppField, Known, Place, Rule, Source, Starter, Why, not_sent};

const DAY: f64 = 1440.0;
const BUCKET: f64 = 5.0;
const OPEN_PAD: f64 = 100_000.0;
/// Buckets in a day.
const PER_DAY: f64 = 288.0;

/// A wait for him, before it is shown.
struct Wait {
    from: f64,
    to: Option<f64>,
    report: String,
    ask_text: String,
}

struct Info {
    humans: Vec<f64>,
    /// The last activity (epoch ms), `None` when it is not known: the session's file holds no dated record
    /// (R-090; a time that is not known is not 0, so no rule below may read it as one).
    last_act: Option<f64>,
    run_h: Vec<bool>,
    waits: Vec<Wait>,
    turn_live: bool,
    open: bool,
}

/// `modelOf`: the first family name in the text, else the text without `claude-`.
fn model_of(m: &str) -> String {
    let best = ["opus", "sonnet", "haiku", "fable"]
        .iter()
        .filter_map(|w| m.find(w).map(|p| (p, *w)))
        .min_by_key(|(p, _)| *p);
    match best {
        Some((_, w)) => w.to_string(),
        None => m.strip_prefix("claude-").unwrap_or(m).to_string(),
    }
}

/// `firstSentence`: up to the first `.`, `!` or `?` followed by a space or the end; at most 300 units.
fn first_sentence(t: &str) -> String {
    let s = js::trim(t);
    let mut it = s.char_indices().peekable();
    let mut end = None;
    while let Some((i, c)) = it.next() {
        if matches!(c, '.' | '!' | '?') && it.peek().is_none_or(|(_, n)| js::is_ws(*n)) {
            end = Some(i.saturating_add(c.len_utf8()));
            break;
        }
    }
    js::slice16(end.and_then(|e| s.get(..e)).unwrap_or(s), 300)
}

/// `/[^.!?]*\?/.exec(text)`: the first question, from the last `.` or `!` before it.
fn first_question(text: &str) -> Option<String> {
    let mut start = 0usize;
    for (i, c) in text.char_indices() {
        let next = i.saturating_add(c.len_utf8());
        match c {
            '.' | '!' => start = next,
            '?' => return text.get(start..next).map(str::to_string),
            _ => {}
        }
    }
    None
}

/// The label of a title without its `word:` lead.
fn strip_label(t: &str) -> &str {
    let end = t
        .find(|c: char| !(c.is_ascii_alphabetic() || c == '-'))
        .unwrap_or(t.len());
    if end == 0 {
        return t;
    }
    let Some(rest) = t.get(end..).and_then(|r| r.strip_prefix(':')) else {
        return t;
    };
    let after = rest.trim_start_matches(js::is_ws);
    if after.len() == rest.len() || after.is_empty() {
        return t;
    }
    after
}

/// `makeTags`: the replay copy's tag when it has one, else the initials of the title, made unique.
fn make_tags(shown: &[&SnapSession], known: &BTreeMap<String, String>) -> HashMap<String, String> {
    let mut used: HashSet<String> = HashSet::new();
    let mut out: HashMap<String, String> = HashMap::new();
    for s in shown {
        if let Some(tag) = known.get(&s.id).filter(|t| !t.is_empty()) {
            out.insert(s.id.clone(), tag.clone());
            used.insert(tag.clone());
        }
    }
    for s in shown {
        if out.contains_key(&s.id) {
            continue;
        }
        let words: Vec<&str> = strip_label(&s.title)
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        let mut base: String = words
            .iter()
            .take(4)
            .filter_map(|w| w.chars().next())
            .collect::<String>()
            .to_uppercase();
        if js::utf16_len(&base) < 2 {
            let lead = format!("{}XX", words.first().copied().unwrap_or("S"));
            base = js::slice16(&lead, 2).to_uppercase();
        }
        let mut tag = base.clone();
        let mut n = 1u32;
        while used.contains(&tag) {
            n = n.saturating_add(1);
            tag = format!("{}{n}", js::slice16(&base, 3));
        }
        used.insert(tag.clone());
        out.insert(s.id.clone(), tag);
    }
    out
}

fn info_of(s: &SnapSession, asks: &BTreeMap<String, LastAsk>, now: f64, base: f64) -> Info {
    let mut humans = s.humans.clone();
    js::sort_num(&mut humans, |x| *x);
    // the snapshot gives a session with no dated record its times as NaN (not known)
    let last_act = s.t1.is_finite().then(|| {
        js::max_of(
            std::iter::once(num_or(s.t1, 0.0)).chain(s.helpers.iter().map(|h| num_or(h.t1, 0.0))),
        )
    });
    let run_h: Vec<bool> = s
        .helpers
        .iter()
        .map(|h| !h.finished && now - num_or(h.t1, 0.0) < 20.0 * MIN_MS)
        .collect();
    let a = asks.get(&s.id);
    let mut wraps = s.wraps.clone();
    js::sort_num(&mut wraps, |w| w.t);
    let mut waits: Vec<Wait> = Vec::new();
    for (k, w) in wraps.iter().enumerate() {
        let t = w.t;
        let mut own: Vec<f64> = Vec::new();
        let nh = humans
            .iter()
            .copied()
            .find(|x| *x > t)
            .filter(|x| js::num_truthy(*x));
        if let Some(next) = wraps.get(k.saturating_add(1)) {
            own.push(next.t);
        }
        let v =
            s.ev.iter()
                .map(|e| base + e.sec * 1000.0)
                .find(|x| *x > t + 15_000.0)
                .filter(|x| js::num_truthy(*x));
        if let Some(v) = v {
            own.push(v);
        }
        let sg = s
            .segs
            .iter()
            .map(|g| g[1])
            .find(|x| *x > t + 15_000.0)
            .filter(|x| js::num_truthy(*x));
        if let (Some(sg), None) = (sg, v) {
            own.push(sg);
        }
        if !own.is_empty() && nh.is_none_or(|nh| js::min_of(own.iter().copied()) < nh) {
            continue;
        }
        let la = if nh.is_none() {
            a.filter(|a| feq(a.wrap_t, t))
        } else {
            None
        };
        if !(w.ask || la.is_some_and(|la| la.ask || la.blocked)) {
            continue;
        }
        waits.push(Wait {
            from: t,
            to: nh,
            report: first_sentence(&w.text),
            ask_text: la.map(|a| a.ask_text.clone()).unwrap_or_default(),
        });
    }
    if let Some(q) = a.and_then(|a| a.question.as_ref())
        && !waits.last().is_some_and(|w| w.to.is_none())
    {
        waits.push(Wait {
            from: num_or(q.t, s.t1),
            to: None,
            report: q.text.clone(),
            ask_text: q.text.clone(),
        });
    }
    if waits.last().is_some_and(|w| w.to.is_none()) && run_h.iter().any(|r| *r) {
        waits.pop();
    }
    let open_wait = waits.last().is_some_and(|w| w.to.is_none());
    let turn_live = s.turn_open && now - num_or(s.t1, 0.0) < 10.0 * MIN_MS;
    let open =
        open_wait || run_h.iter().any(|r| *r) || last_act.is_some_and(|t| now - t < 30.0 * MIN_MS);
    Info {
        humans,
        last_act,
        run_h,
        waits,
        turn_live,
        open,
    }
}

/// Adds one to a bucket of the week strip.
fn add_bucket(days: &mut [Day], field: usize, g: f64, first_day: f64) {
    let day = (g / PER_DAY).floor();
    let d = day - first_day;
    let slot = g - day * PER_DAY;
    let (Some(d), Some(slot)) = (js::to_usize(d), js::to_usize(slot)) else {
        return;
    };
    if let Some(day) = days.get_mut(d) {
        let list = match field {
            0 => &mut day.sessions,
            1 => &mut day.helpers,
            _ => &mut day.trouble,
        };
        if let Some(c) = list.get_mut(slot) {
            *c = c.saturating_add(1);
        }
    }
}

/// Adds one to every bucket from `a` to `b` (epoch ms).
fn add_range(days: &mut [Day], field: usize, a: f64, b: f64, base_ms: f64, first_day: f64) {
    let ba = ((a - base_ms) / MIN_MS / BUCKET).floor();
    let bb = ((b - base_ms) / MIN_MS / BUCKET).floor();
    let mut g = ba;
    while g <= bb && bb - ba < 1.0e7 {
        add_bucket(days, field, g, first_day);
        g += 1.0;
    }
}

/// A session's hooks for the page: what its project sets up, and each hook its transcripts record firing, counted.
fn session_hooks(h: &SnapHooks, m: &dyn Fn(f64) -> f64) -> SessionHooks {
    let mut fired: Vec<HookFired> = Vec::new();
    for (t, part, name, event, result) in &h.fired {
        let at = m(*t);
        let f = match fired.iter().position(|f| f.part == *part) {
            Some(k) => fired.get_mut(k),
            None => {
                fired.push(HookFired {
                    part: part.clone(),
                    name: name.clone(),
                    event: event.clone(),
                    n: 0,
                    first: at,
                    last: at,
                    refused: 0,
                    failed: 0,
                });
                fired.last_mut()
            }
        };
        if let Some(f) = f {
            f.n = f.n.saturating_add(1);
            f.first = f.first.min(at);
            f.last = f.last.max(at);
            match result.as_str() {
                "refused" => f.refused = f.refused.saturating_add(1),
                "failed" => f.failed = f.failed.saturating_add(1),
                _ => {}
            }
        }
    }
    SessionHooks {
        project: h.project.clone(),
        set: h.set.clone(),
        fired,
        read: h.read.clone(),
    }
}

/// The parts list with a part for each hook a shown session sets up or fired that the list does not name: the page
/// names and opens a hook by its part (group `Hooks`, its file the script its command runs, when it names one).
fn with_hook_parts(parts: &[Value], sessions: &[Session]) -> Vec<Value> {
    let mut out = parts.to_vec();
    let mut have: HashSet<String> = parts
        .iter()
        .filter_map(|p| js::text(js::get(p, "id")).map(str::to_string))
        .collect();
    for s in sessions {
        let set = s
            .hooks
            .set
            .iter()
            .map(|h| (&h.part, &h.name, h.command.as_str()));
        let fired = s.hooks.fired.iter().map(|f| (&f.part, &f.name, ""));
        for (part, name, command) in set.chain(fired) {
            if have.insert(part.clone()) {
                out.push(serde_json::json!({
                    "id": part, "name": name, "group": "Hooks",
                    "file": crate::settings_hooks::script_of(command),
                }));
            }
        }
    }
    out
}

/// The page's data from the read step's sessions, the hook logs and the asks.
#[must_use]
pub fn to_tool_data(
    snap: &Snapshot,
    replay: &Replay,
    hooks: &[HookLine],
    asks: &BTreeMap<String, LastAsk>,
    now: f64,
    skipped: u64,
) -> ToolData {
    let part_ids: HashSet<&str> = replay
        .parts
        .iter()
        .filter_map(|p| js::text(js::get(p, "id")))
        .collect();
    let made = snap.made;
    let base_ms = js::base_ms();
    let m = |ms: f64| r1((ms - base_ms) / MIN_MS);
    let today_start = js::local_midnight(now);
    let replay_start = m(today_start);
    let replay_end = m(now);
    let far_end = r1(replay_end + OPEN_PAD);
    let sb = |sec: f64| snap.base + sec * 1000.0;

    let infos: Vec<Info> = snap
        .sessions
        .iter()
        .map(|s| info_of(s, asks, now, snap.base))
        .collect();
    let page = first_page(&snap.first_page, now);
    let fact_of = |id: &str| page.of_file.get(id).and_then(|k| page.facts.get(*k));
    let added_of = |id: &str| page.of_file.get(id).and_then(|k| page.added.get(*k));
    // on the page: active in the 24 hours before `now` (`js::page_start`); a session whose last activity is not known
    // is kept, nothing says it was not active then (R-090)
    let page_from = js::page_start(now);
    let mut on: Vec<bool> = infos
        .iter()
        .map(|i| i.last_act.is_none_or(|t| t >= page_from))
        .collect();
    // and every session a record says started one on the page, up to his own, however long ago it ended: a session is
    // shown under its starter, never as a top box of its own (the owner, 2026-12-03)
    loop {
        let wanted: HashSet<usize> = snap
            .sessions
            .iter()
            .zip(&on)
            .filter(|(_, o)| **o)
            .filter_map(|(s, _)| fact_of(&s.id))
            .filter_map(|f| match &f.starter {
                Known::Recorded {
                    value: Starter::Session { id },
                    ..
                } => page.facts.iter().position(|x| x.id == *id),
                _ => None,
            })
            .collect();
        let mut grew = false;
        for (s, o) in snap.sessions.iter().zip(on.iter_mut()) {
            if !*o
                && page
                    .of_file
                    .get(s.id.as_str())
                    .is_some_and(|k| wanted.contains(k))
            {
                *o = true;
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    // every session not drawn in full is in the light list: listed under a top session he started, or counted
    let older = older_list(&snap.sessions, &on);
    let shown: Vec<(&SnapSession, &Info)> = snap
        .sessions
        .iter()
        .zip(infos.iter())
        .zip(&on)
        .filter(|(_, o)| **o)
        .map(|(pair, _)| pair)
        .collect();
    let shown_ids: HashSet<&str> = shown.iter().map(|(s, _)| s.id.as_str()).collect();
    let tags = make_tags(
        &shown.iter().map(|(s, _)| *s).collect::<Vec<_>>(),
        &replay.tags,
    );

    // the desktop app's own tools (reports, plans) are in some session of the read, or in none
    let app_tools = snap
        .sessions
        .iter()
        .any(|s| !s.wraps.is_empty() || !s.plan.is_empty());
    // the words (R-092): his last message in each project, and the sessions a later one took over
    let mut project_human: HashMap<&str, f64> = HashMap::new();
    for s in &snap.sessions {
        let last = js::max_of(std::iter::once(0.0).chain(s.humans.iter().copied()));
        let e = project_human.entry(s.folder.as_str()).or_insert(0.0);
        *e = js::max_of([*e, last]);
    }
    let continued: HashSet<&str> = page
        .facts
        .iter()
        .filter_map(|f| f.takes.as_ref().map(|t| t.from.as_str()))
        .collect();
    // what each session spent and what a record caps it at (ts-S5): tokens counted once per message over the read
    let trees = refusals::tree_tokens(&snap.sessions);
    let briefs = snap.sessions.iter().any(refusals::states_a_cap);
    let word_of = |s: &SnapSession| {
        let facts = status::word_facts(
            s,
            project_human.get(s.folder.as_str()).copied().unwrap_or(0.0),
            continued.contains(s.id.as_str()),
        );
        fact_of(&s.id).map_or_else(not_sent, |f| status::word(&f.status, &facts, app_tools))
    };
    let mut sessions: Vec<Session> = shown
        .iter()
        .map(|(s, i)| {
            let mut segs: Vec<[f64; 2]> = s.segs.iter().map(|g| [m(g[0]), m(g[1])]).collect();
            if i.turn_live
                && let Some(l) = segs.last_mut()
            {
                l[1] = replay_end;
            }
            let waits = i
                .waits
                .iter()
                .map(|w| (m(w.from), w.to.map_or(far_end, m), w.report.clone()))
                .collect();
            let helpers: Vec<Helper> = s
                .helpers
                .iter()
                .enumerate()
                .map(|(k, h)| {
                    let kind = if h.kind.is_empty() {
                        "build".to_string()
                    } else {
                        h.kind.clone()
                    };
                    let part = format!("kind:{kind}");
                    Helper {
                        id: h.id.clone(),
                        model: model_of(&h.model),
                        start: m(h.t0),
                        end: if i.run_h.get(k).copied().unwrap_or(false) {
                            far_end
                        } else {
                            m(h.t1)
                        },
                        tokens: num_or(h.tokens, 0.0),
                        parts: if part_ids.contains(part.as_str()) {
                            vec![part]
                        } else {
                            Vec::new()
                        },
                        label: h.label.clone().unwrap_or_else(not_sent),
                        kind,
                    }
                })
                .collect();
            let tokens_total = num_or(s.tokens, 0.0)
                + s.helpers.iter().map(|h| num_or(h.tokens, 0.0)).sum::<f64>();
            let mut pts: Vec<(f64, f64)> = std::iter::once(&s.ev)
                .chain(s.helpers.iter().map(|h| &h.ev))
                .flatten()
                .map(|e| (sb(e.sec + e.dur), num_or(e.ktokens, 0.0) * 1000.0))
                .collect();
            js::sort_num(&mut pts, |p| p.0);
            let sum: f64 = pts.iter().map(|p| p.1).sum();
            let scale = if sum > 0.0 { tokens_total / sum } else { 0.0 };
            let mut tokens: Vec<[f64; 2]> = Vec::new();
            if tokens_total > 0.0
                && let Some(last) = pts.last()
            {
                let end_ms = if i.open {
                    now
                } else {
                    i.last_act.map_or(last.0, |t| js::max_of([t, last.0]))
                };
                let mut acc = 0.0;
                let mut k = 0usize;
                let mut tm = (m(s.t0) / 15.0).ceil() * 15.0;
                while base_ms + tm * MIN_MS <= end_ms {
                    while let Some(p) = pts.get(k).filter(|p| p.0 <= base_ms + tm * MIN_MS) {
                        acc += p.1;
                        k = k.saturating_add(1);
                    }
                    tokens.push([tm, js::round(acc * scale)]);
                    tm += 15.0;
                }
                tokens.push([m(end_ms), tokens_total]);
            }
            Session {
                id: s.id.clone(),
                tag: tags.get(&s.id).cloned().unwrap_or_default(),
                name: if s.title.is_empty() {
                    s.id.clone()
                } else {
                    s.title.clone()
                },
                // a session the first page does not hold (not of today) was given no starter or status
                starter: fact_of(&s.id).map_or_else(not_sent, |f| f.starter.clone()),
                status: fact_of(&s.id).map_or_else(not_sent, |f| f.status.clone()),
                model: model_of(&s.model),
                // a session with no dated record (the snapshot gives NaN) has no times: not known, never open and
                // never a time (R-090)
                times: match (s.t0.is_finite(), i.open, i.last_act) {
                    (true, true, _) => Times::Dated {
                        start: m(s.t0),
                        end: None,
                    },
                    (true, false, Some(t)) => Times::Dated {
                        start: m(s.t0),
                        end: Some(m(t)),
                    },
                    _ => Times::NotKnown(Why::NoRecord),
                },
                segs,
                waits,
                steps: s
                    .steps
                    .iter()
                    .map(|x| (m(x.0), x.1.clone().unwrap_or(Value::Null)))
                    .collect(),
                plan: s
                    .plan
                    .iter()
                    .map(|p| PlanItem {
                        text: p.c.clone(),
                        status: p.s.clone(),
                    })
                    .collect(),
                tokens,
                tokens_total,
                owner: i.humans.iter().map(|h| m(*h)).collect(),
                helpers,
                wrote: s
                    .wrote
                    .iter()
                    .map(|w| Written {
                        path: w.path.clone(),
                        start: m(w.t0),
                        end: m(w.t1),
                        n: w.n,
                        tool: w.tool.clone(),
                    })
                    .collect(),
                hooks: session_hooks(&s.hooks, &m),
                read: s
                    .read
                    .iter()
                    .map(|w| Written {
                        path: w.path.clone(),
                        start: m(w.t0),
                        end: m(w.t1),
                        n: w.n,
                        tool: w.tool.clone(),
                    })
                    .collect(),
                last_record: added_of(&s.id).map_or_else(not_sent, |a| a.last_record.clone()),
                side_chats: added_of(&s.id).map_or_else(not_sent, |a| a.side_chats.clone()),
                // the screens' facts the read fills; the rest are not sent (never a default posing as a fact)
                said: truth::said::SessionSaid {
                    word: word_of(s),
                    cap: refusals::cap_of(s, briefs),
                    tree_tokens: trees
                        .get(&s.id)
                        .cloned()
                        .unwrap_or_else(|| Known::not_known(Why::NoRecord)),
                    commits: refusals::commits_of(s),
                    checks: refusals::checks_of(s),
                    ..crate::said::session_said(s, app_tools)
                },
            }
        })
        .collect();
    sessions.sort_by(|a, b| a.times.cmp_start(&b.times));

    // events: hook calls, failures the read step reports, and the first use of each part
    let mut events: Vec<Event> = Vec::new();
    for h in hooks
        .iter()
        .filter(|h| shown_ids.contains(h.session.as_str()))
    {
        events.push(Event {
            t: m(h.ms),
            ms: h.ms,
            session: h.session.clone(),
            helper: None,
            part: h.part.clone(),
            result: h.result.clone(),
            kind: None,
            n: None,
            log: Some(h.log.clone()),
            off: Some(h.off),
        });
    }
    for (s, _) in &shown {
        for mk in &s.marks {
            if mk.kind == "refused" {
                continue;
            }
            let part = match mk.kind.as_str() {
                "window" => "hook:window-ceiling".to_string(),
                "unchecked" => "hook:tier-hook".to_string(),
                _ => format!("hook:{}", mk.detail),
            };
            if !part_ids.contains(part.as_str()) {
                continue;
            }
            let ms = sb(mk.sec);
            events.push(Event {
                t: m(ms),
                ms,
                session: s.id.clone(),
                helper: None,
                part,
                result: if mk.kind == "noton" {
                    "not-on"
                } else {
                    "failed"
                }
                .to_string(),
                kind: Some(mk.kind.clone()),
                n: None,
                log: None,
                off: None,
            });
        }
        for (pid, u) in &s.uses {
            let id = match pid.strip_prefix("agent:lean-") {
                Some(rest) => format!("kind:{rest}"),
                None => pid.clone(),
            };
            if id.starts_with("hook:") || !part_ids.contains(id.as_str()) {
                continue;
            }
            let n = u[0] + u[1] + u[2];
            if !js::num_truthy(n) || !js::num_truthy(u[3]) {
                continue;
            }
            events.push(Event {
                t: (m(u[3]) / BUCKET).floor() * BUCKET,
                ms: u[3],
                session: s.id.clone(),
                helper: None,
                part: id,
                result: "passed".to_string(),
                kind: None,
                n: Some(n),
                log: None,
                off: None,
            });
        }
    }
    events.sort_by(|a, b| js::cmp_num(a.t, b.t).then(js::cmp_num(a.ms, b.ms)));
    let failures = failures(
        hooks
            .iter()
            .filter(|h| shown_ids.contains(h.session.as_str()))
            .filter(|h| h.result == "failed")
            .map(|h| Seen {
                session: h.session.clone(),
                part: h.part.clone(),
                kind: "hook",
                ms: h.ms,
                from: FROM_LOG,
                line: Some((h.log.clone(), h.off)),
            })
            .chain(shown.iter().flat_map(|(s, _)| {
                s.marks.iter().filter_map(|mk| {
                    let (part, kind, from) = match mk.kind.as_str() {
                        "hookfail" => (format!("hook:{}", mk.detail), "hook", FROM_TRANSCRIPT),
                        "window" => ("hook:window-ceiling".to_string(), "window", FROM_WINDOW),
                        "unchecked" => ("hook:tier-hook".to_string(), "unchecked", FROM_UNCHECKED),
                        _ => return None,
                    };
                    Some(Seen {
                        session: s.id.clone(),
                        part,
                        kind,
                        ms: sb(mk.sec),
                        from,
                        line: None,
                    })
                })
            }))
            .collect(),
        m,
    );

    // owner: all his messages, and gaps of 45 minutes or more between two of them
    let mut all: Vec<f64> = snap
        .sessions
        .iter()
        .flat_map(|s| s.humans.iter().copied())
        .collect();
    js::sort_num(&mut all, |x| *x);
    all.dedup_by(|a, b| feq(*a, *b));
    let msgs: Vec<f64> = all.iter().map(|x| m(*x)).collect();
    let away: Vec<Away> = msgs
        .windows(2)
        .filter_map(|w| match w {
            [a, b] if b - a >= 45.0 => Some(Away {
                left: *a,
                back: *b,
                minutes: r1(b - a),
            }),
            _ => None,
        })
        .collect();

    // week: the seven days ending today, counts per five minutes
    let last_day = (replay_start / DAY).floor();
    let first_day = last_day - 6.0;
    let mut days: Vec<Day> = Vec::new();
    let mut d = first_day;
    while d <= last_day && days.len() < 7 {
        days.push(Day {
            day: d,
            label: js::day_label(base_ms + d * DAY * MIN_MS),
            sessions: vec![0; 288],
            helpers: vec![0; 288],
            trouble: vec![0; 288],
        });
        d += 1.0;
    }
    for s in &snap.sessions {
        let mut seen: BTreeSet<i64> = BTreeSet::new();
        for g in &s.segs {
            let mut b = ((g[0] - base_ms) / MIN_MS / BUCKET).floor();
            let end = ((g[1] - base_ms) / MIN_MS / BUCKET).floor();
            while b <= end && end - b < 1.0e7 {
                if let Some(i) = js::floor_i64(b) {
                    seen.insert(i);
                }
                b += 1.0;
            }
        }
        for b in seen {
            add_bucket(&mut days, 0, js::from_i64(b), first_day);
        }
        for h in &s.helpers {
            add_range(
                &mut days,
                1,
                h.t0,
                js::max_of([h.t0, h.t1]),
                base_ms,
                first_day,
            );
        }
    }
    let known: HashSet<&str> = snap.sessions.iter().map(|s| s.id.as_str()).collect();
    for h in hooks
        .iter()
        .filter(|h| h.result != "passed" && known.contains(h.session.as_str()))
    {
        add_range(&mut days, 2, h.ms, h.ms, base_ms, first_day);
    }

    // waiting: today's waits for him
    let mut waiting: Vec<Waiting> = Vec::new();
    for s in &sessions {
        let Some((_, i)) = shown.iter().find(|(x, _)| x.id == s.id) else {
            continue;
        };
        let plan_text = s
            .plan
            .last()
            .and_then(|p| p.text.as_ref())
            .filter(|v| truthy(Some(v)));
        let last_step = match plan_text {
            Some(v) => display(Some(v)),
            None => s
                .steps
                .last()
                .map_or_else(String::new, |(_, v)| display(Some(v))),
        };
        for w in &i.waits {
            let to = w.to.map_or(replay_end, m);
            let from = m(w.from);
            if to <= replay_start {
                continue;
            }
            let q = if w.ask_text.is_empty() {
                first_question(&w.report)
            } else {
                Some(w.ask_text.clone())
            };
            let dummy = q.as_ref().is_none_or(String::is_empty);
            waiting.push(Waiting {
                session: s.id.clone(),
                from,
                to,
                minutes: r1(to - from),
                report: w.report.clone(),
                question: match &q {
                    Some(q) if !dummy => js::trim(q).to_string(),
                    _ => format!("Shall I go on with \"{last_step}\"?"),
                },
                dummy,
            });
        }
    }
    js::sort_num(&mut waiting, |w| w.from);

    ToolData {
        generated: js::iso(made),
        time_unit: "minutes since Wed 18 Nov 2026 00:00 local time, one decimal".to_string(),
        base_ms,
        live: true,
        made_ms: made,
        replay_start,
        replay_end,
        parts: with_hook_parts(&replay.parts, &sessions),
        sessions,
        events,
        failures,
        owner: Owner {
            messages: msgs,
            away,
        },
        week: Week {
            start: first_day * DAY,
            bucket_minutes: BUCKET,
            days,
        },
        waiting,
        skipped,
        status_times: page.times,
        first_page: page.facts,
        next_deadline_ms: page.next_deadline,
        scope: snap.scope.clone(),
        said: DaySaid {
            stretch: away_stretch(&snap.sessions),
            refusals: refusals::refusals_of(&snap.sessions, &shown_ids, hooks, made),
            meter: refusals::meter_of(&snap.sessions, app_tools),
            tokens_24h: refusals::tokens_24h(&snap.sessions, made),
            older: older.list,
            older_not_known: older.not_known,
            find: find_texts(&snap.sessions, app_tools, made),
        },
    }
}

// ---- Every session listed, and the find text (ts-S4, R-101, R-099) ---------------------------------------------------

/// Whether the read step read any session from its file (a session made otherwise has no file id): without one, the
/// list and the find text have nothing to rest on and are not known.
fn any_file_read(sessions: &[SnapSession]) -> bool {
    sessions.iter().any(|s| !s.file.is_empty())
}

/// The older top sessions and the count of the sessions under no session he started.
struct OlderList {
    list: Known<Vec<OlderSession>>,
    not_known: Known<u64>,
}

/// The session that started `s`, as an index into `sessions`: the one its starter record names, when it was read.
fn starter_at(s: &SnapSession, at: &HashMap<&str, usize>) -> Option<usize> {
    match s.starter.as_ref()? {
        Known::Recorded {
            value: Starter::Session { id },
            ..
        }
        | Known::WorkedOut {
            value: Starter::Session { id },
            ..
        } => at.get(id.as_str()).copied(),
        _ => None,
    }
}

/// He started `s`, by its record.
fn started_by_you(s: &SnapSession) -> bool {
    matches!(
        s.starter,
        Some(
            Known::Recorded {
                value: Starter::You,
                ..
            } | Known::WorkedOut {
                value: Starter::You,
                ..
            }
        )
    )
}

/// The top of `k`'s tree, following starters up; `None` when the starters run in a loop (no record names a top).
fn top_of(k: usize, parent: &[Option<usize>]) -> Option<usize> {
    let mut seen: HashSet<usize> = HashSet::new();
    let mut at = k;
    while seen.insert(at) {
        match parent.get(at).copied().flatten() {
            Some(p) => at = p,
            None => return Some(at),
        }
    }
    None
}

/// The sessions under `k` (each once) and how many layers deep they go.
fn tree_under(k: usize, kids: &[Vec<usize>]) -> (Vec<usize>, u32) {
    let mut seen: HashSet<usize> = HashSet::from([k]);
    let mut under: Vec<usize> = Vec::new();
    let mut layer: Vec<usize> = vec![k];
    let mut layers = 0u32;
    loop {
        let next: Vec<usize> = layer
            .iter()
            .filter_map(|p| kids.get(*p))
            .flatten()
            .copied()
            .filter(|c| seen.insert(*c))
            .collect();
        if next.is_empty() {
            return (under, layers);
        }
        layers = layers.saturating_add(1);
        under.extend_from_slice(&next);
        layer = next;
    }
}

/// The light list of every session read (R-101): each top session he started that is not on Now (`on`), newest record
/// over its tree first, with the sessions under it; and how many sessions not on Now are under no session he started
/// (the top of their tree has a starter that is not known, or its tree has no dated record to place it by). Every
/// session read is so on Now, under a top session he started, or in the count. Not known when no session was read.
fn older_list(sessions: &[SnapSession], on: &[bool]) -> OlderList {
    if !any_file_read(sessions) {
        return OlderList {
            list: Known::not_known(Why::NoRecord),
            not_known: Known::not_known(Why::NoRecord),
        };
    }
    let at: HashMap<&str, usize> = sessions
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.file.is_empty())
        .map(|(k, s)| (s.file.as_str(), k))
        .collect();
    let parent: Vec<Option<usize>> = sessions.iter().map(|s| starter_at(s, &at)).collect();
    let mut kids: Vec<Vec<usize>> = vec![Vec::new(); sessions.len()];
    for (k, p) in parent.iter().enumerate() {
        if let Some(list) = p.and_then(|p| kids.get_mut(p)) {
            list.push(k);
        }
    }
    let is_on = |k: usize| on.get(k).copied().unwrap_or(false);
    let mut list: Vec<OlderSession> = Vec::new();
    let mut undated: HashSet<usize> = HashSet::new();
    for (k, s) in sessions.iter().enumerate() {
        if is_on(k) || !started_by_you(s) || parent.get(k).copied().flatten().is_some() {
            continue;
        }
        let (under, layers) = tree_under(k, &kids);
        let tree = || {
            std::iter::once(k)
                .chain(under.iter().copied())
                .filter_map(|m| sessions.get(m))
        };
        let first = tree()
            .map(|m| m.t0)
            .filter(|t| t.is_finite())
            .reduce(f64::min);
        let last = tree()
            .map(|m| m.t1)
            .filter(|t| t.is_finite())
            .reduce(f64::max);
        let (Some(first_ms), Some(last_ms)) = (first, last) else {
            undated.insert(k);
            continue;
        };
        list.push(OlderSession {
            id: s.id.clone(),
            title: s.title.clone(),
            first_ms,
            last_ms,
            starter: s
                .starter
                .clone()
                .unwrap_or_else(|| Known::not_known(Why::NoStarterRecord)),
            under: Known::worked_out(
                Under {
                    sessions: u32::try_from(under.len()).unwrap_or(u32::MAX),
                    layers,
                },
                Rule::CountedFromFacts,
            ),
        });
    }
    list.sort_by(|a, b| {
        b.last_ms
            .total_cmp(&a.last_ms)
            .then_with(|| a.id.cmp(&b.id))
    });
    let count = (0..sessions.len())
        .filter(|k| !is_on(*k))
        .filter(|k| {
            top_of(*k, &parent).is_none_or(|t| {
                undated.contains(&t) || !sessions.get(t).is_some_and(started_by_you)
            })
        })
        .count();
    OlderList {
        list: Known::worked_out(list, Rule::CountedFromFacts),
        not_known: Known::worked_out(
            u64::try_from(count).unwrap_or(u64::MAX),
            Rule::CountedFromFacts,
        ),
    }
}

/// How many characters of a first message find reads (the picture's `scan.mjs`).
const FIND_FIRST_UNITS: usize = 400;

/// The texts find searches, one entry per session read (R-099): its title, its first message cut to 400 characters
/// and its last report, each with the line it was read on. A report is not known for want of the desktop app's tools
/// when no session of the read used them. Not known when no session was read.
fn find_texts(sessions: &[SnapSession], app_tools: bool, made: f64) -> Known<Vec<FindText>> {
    if !any_file_read(sessions) {
        return Known::not_known(Why::NoRecord);
    }
    let no_report = || {
        if app_tools {
            Why::NoRecord
        } else {
            Why::SourceAbsent {
                source: Source::AppTools,
            }
        }
    };
    let read_at = || Place::Read {
        source: "the session files".to_string(),
        at_ms: made,
    };
    let texts = sessions
        .iter()
        .map(|s| FindText {
            session: s.id.clone(),
            title: if s.title.is_empty() {
                Known::not_known(Why::NoRecord)
            } else {
                Known::recorded(
                    s.title.clone(),
                    s.title_place.clone().unwrap_or_else(read_at),
                )
            },
            first_message: match s.said.first.as_ref() {
                Some(m) if !m.text.is_empty() => match &m.place {
                    Some(p) => Known::recorded(js::slice16(&m.text, FIND_FIRST_UNITS), p.clone()),
                    None => Known::not_known(Why::NoRecord),
                },
                _ => Known::not_known(Why::NoRecord),
            },
            last_report: s
                .wraps
                .iter()
                .filter(|w| w.place.is_some())
                .max_by(|a, b| a.t.total_cmp(&b.t))
                .and_then(|w| Some(Known::recorded(w.text.clone(), w.place.clone()?)))
                .unwrap_or_else(|| Known::not_known(no_report())),
        })
        .collect();
    Known::recorded(texts, read_at())
}

/// The stretch while he was away (R-096), in the project of his latest message: his messages and the reports of its
/// sessions (`status::stretch`).
fn away_stretch(sessions: &[SnapSession]) -> Known<truth::said::Stretch> {
    let latest = sessions
        .iter()
        .flat_map(|s| s.humans.iter().map(move |t| (*t, s.folder.as_str())))
        .max_by(|a, b| a.0.total_cmp(&b.0));
    let folder = latest.map(|(_, f)| f);
    let of_it = || {
        sessions
            .iter()
            .filter(|s| Some(s.folder.as_str()) == folder)
    };
    let msgs: Vec<f64> = of_it().flat_map(|s| s.humans.iter().copied()).collect();
    let reports: Vec<f64> = of_it().flat_map(|s| s.wraps.iter().map(|w| w.t)).collect();
    status::stretch(&msgs, &reports)
}

// ---- Failures: one rule, one count ------------------------------------------------------------------------------

/// How a failure is known: a hook-log line the one rule (`hooks::call_of`) calls failed.
const FROM_LOG: &str = "hook log";
/// The app's record of a hook error in the session's transcript (`stop_hook_summary`, `hookErrors`).
const FROM_TRANSCRIPT: &str = "transcript";
/// Worked out from the window-ceiling log: the window past its line.
const FROM_WINDOW: &str = "worked out: the window past its line (window-ceiling log)";
/// Worked out from the calls and the tier-hook log: an Agent call the tier hook has no line for.
const FROM_UNCHECKED: &str = "worked out: an Agent call with no tier-hook line";
/// Two records of different kinds this close (ms) for the same session and hook are one failure.
pub const SAME_FAILURE_MS: f64 = 60_000.0;

/// One record of a failure, before records of the same failure are joined.
struct Seen {
    session: String,
    part: String,
    kind: &'static str,
    ms: f64,
    from: &'static str,
    line: Option<(String, u64)>,
}

/// The failures of the records `seen`, each once: records are taken in time order for each session and hook, and a
/// record joins the first failure of the same session and hook that began at most [`SAME_FAILURE_MS`] before it and
/// holds no record of its kind; else it begins a failure. So a hook-log line and the transcript's hook error for the
/// same call are one failure, and two calls of a hook that failed twice in a minute, each in its log, are two. `m`
/// turns epoch ms to the page's minutes. First first.
fn failures(mut seen: Vec<Seen>, m: impl Fn(f64) -> f64) -> Vec<Failure> {
    seen.sort_by(|a, b| {
        (a.session.as_str(), a.part.as_str())
            .cmp(&(b.session.as_str(), b.part.as_str()))
            .then(js::cmp_num(a.ms, b.ms))
            .then(a.from.cmp(b.from))
    });
    let mut out: Vec<Failure> = Vec::new();
    let mut open_from = 0usize;
    for r in seen {
        let same_hook = |f: &Failure| f.session == r.session && f.part == r.part;
        if out.get(open_from).is_some_and(|f| !same_hook(f)) {
            open_from = out.len();
        }
        let join = out
            .iter_mut()
            .skip(open_from)
            .find(|f| r.ms - f.ms <= SAME_FAILURE_MS && !f.from.iter().any(|x| x == r.from));
        match join {
            Some(f) => {
                f.from.push(r.from.to_string());
                if f.log.is_none()
                    && let Some((log, off)) = r.line
                {
                    f.log = Some(log);
                    f.off = Some(off);
                }
            }
            None => {
                let (log, off) = r.line.map_or((None, None), |(l, o)| (Some(l), Some(o)));
                out.push(Failure {
                    id: format!("{}|{}|{}", r.session, r.part, js::num_str(r.ms)),
                    session: r.session,
                    part: r.part,
                    kind: r.kind.to_string(),
                    t: m(r.ms),
                    ms: r.ms,
                    from: vec![r.from.to_string()],
                    log,
                    off,
                });
            }
        }
    }
    out.sort_by(|a, b| js::cmp_num(a.ms, b.ms).then(a.id.cmp(&b.id)));
    out
}

/// How many failures of `list` had begun by the page's minute `minute`: the count the header shows at Now and a
/// History minute shows alike, since a failure is never dropped from the list once it happened.
#[must_use]
pub fn failures_by(list: &[Failure], minute: f64) -> usize {
    list.iter().filter(|f| f.t <= minute).count()
}

// ---- The first page (R-090 to R-092): one session per app record, who started it, who took over, its status ---------

/// The first page's sessions with how each fact is known, and the two times its status rules used.
#[derive(Debug, Clone, Default)]
pub struct FirstPage {
    pub facts: Vec<FirstPageFacts>,
    /// What the page adds of each session of `facts`, in the same order (ts-W4).
    pub added: Vec<PageAdded>,
    pub times: StatusTimes,
    /// The short id of every file of a session of the first page, to the session's index in `facts`.
    pub of_file: HashMap<String, usize>,
    /// The first time after `now` at which a status changes with no new record (`status::next_deadline`).
    pub next_deadline: Option<f64>,
}

/// One session of the first page while its facts are worked out.
struct Member {
    /// Its short id: its last file's, as today's data names sessions.
    id: String,
    /// Indices into `FirstPageInput::files`, the first file first.
    files: Vec<usize>,
    /// Its app record, as an index into `FirstPageInput::apps`.
    app: Option<usize>,
    /// A starter that is not of today, read from its own file (`build.mjs` `readHidden`).
    hidden: bool,
}

/// A session's or file's short id (`build.mjs` `short`).
fn short(id: &str) -> String {
    js::slice16(id.strip_prefix("local_").unwrap_or(id), 8)
}

/// The starter of member `m` (the rule is `starter::starter_of_sessions`); `session_of` names a file's session.
fn starter_of_member(
    input: &FirstPageInput,
    index: &AppIndex,
    m: &Member,
    session_of: &dyn Fn(&str) -> Option<String>,
) -> Known<Starter> {
    let files: Vec<&FileFacts> = m.files.iter().filter_map(|k| input.files.get(*k)).collect();
    let ids: Vec<String> = files.iter().map(|f| f.id.clone()).collect();
    let launches: Vec<Launch> = files
        .iter()
        .flat_map(|f| f.launches.iter().cloned())
        .collect();
    let app = m.app.and_then(|a| input.apps.get(a));
    let place = app.map(|a| Place::AppRecord {
        file: a.file.clone(),
        field: AppField::SpawnedFrom,
    });
    // the starter's current file, or where its record names none, the last earlier file it lists
    let spawned = app
        .and_then(|a| index.by_local.get(&a.spawned_from))
        .and_then(|k| input.apps.get(*k))
        .and_then(|a| {
            std::iter::once(&a.cli)
                .chain(a.prior_cli.iter().rev())
                .map(String::as_str)
                .find(|cli| !cli.is_empty())
        });
    let input = StarterInput {
        files: &ids,
        launches: &launches,
        typed_by_you: files.first().and_then(|f| f.typed_by_you.as_ref()),
        app_starter: spawned.zip(place.as_ref()),
    };
    starter_of_sessions(&input, session_of)
}

/// The facts the status rules read from the app's record and the closing report: the question asked, archived, said
/// done (`build.mjs` section 4). The app's summary keeps only whether it needs him (`TurnSummary::needs_action`), not
/// its words, so a question resting on it carries no words.
fn app_facts(
    facts: &mut StatusFacts,
    app: Option<&AppRecord>,
    wrap: Option<&(f64, String, Place)>,
    last_rec: f64,
) {
    let edge = app.map_or(0.0, |a| a.last_turn_edge_ms);
    let edge = if js::num_truthy(edge) { edge } else { last_rec };
    let summary = app.and_then(|a| a.summary.as_ref().map(|s| (a, s)));
    let category = summary.map_or("", |(_, s)| s.category.as_str());
    let at = |a: &AppRecord, field: AppField| Place::AppRecord {
        file: a.file.clone(),
        field,
    };
    let by_report = wrap.filter(|w| !w.1.is_empty()).map(|w| Ask {
        at_ms: w.0,
        words: w.1.clone(),
        place: w.2.clone(),
    });
    let by_summary = summary
        .filter(|(_, s)| category == "blocked" && s.needs_action)
        .map(|(a, _)| Ask {
            at_ms: edge,
            words: String::new(),
            place: at(a, AppField::PostTurnSummary),
        });
    let human = facts.last_human_ms;
    facts.ask = match (by_report, by_summary) {
        (Some(r), _) if human < r.at_ms => Some(r),
        (_, Some(s)) if human < s.at_ms => Some(s),
        (r, s) => r.or(s),
    };
    if let Some(a) = app {
        if a.archived {
            facts.archived = Some((a.archived_ms, at(a, AppField::IsArchived)));
        }
        if category == "completed" {
            facts.said_done = Some((edge, at(a, AppField::PostTurnSummary)));
        }
    }
}

/// What the status rules read of member `m` (`build.mjs` sections 1 and 4).
fn status_facts(input: &FirstPageInput, m: &Member) -> StatusFacts {
    let files: Vec<&FileFacts> = m.files.iter().filter_map(|k| input.files.get(*k)).collect();
    let app = m.app.and_then(|a| input.apps.get(a));
    let (Some(first), Some(last)) = (files.first().copied(), files.last().copied()) else {
        return StatusFacts {
            id: m.id.clone(),
            ..StatusFacts::default()
        };
    };
    let t1 = js::max_of(files.iter().map(|f| f.t1));
    let last_record = (js::num_truthy(t1))
        .then(|| {
            files
                .iter()
                .filter(|f| js::feq(f.t1, t1))
                .find_map(|f| f.t1_place.clone())
                .map(|p| (t1, p))
        })
        .flatten();
    if m.hidden {
        let mut facts = StatusFacts {
            id: m.id.clone(),
            start_ms: first.t0,
            last: last_record,
            ..StatusFacts::default()
        };
        app_facts(&mut facts, app, None, t1);
        return facts;
    }
    let created = app.map_or(0.0, |a| a.created_ms);
    let last_rec = if js::num_truthy(last.last_msg) {
        last.last_msg
    } else {
        last.t1
    };
    let mut facts = StatusFacts {
        id: m.id.clone(),
        start_ms: if js::num_truthy(created) {
            created
        } else {
            first.t0
        },
        turn_open: last.turn_open,
        last: last_record,
        last_human_ms: js::max_of(
            std::iter::once(0.0).chain(files.iter().flat_map(|f| f.humans.iter().copied())),
        ),
        helpers: files
            .iter()
            .flat_map(|f| f.helpers.iter().copied())
            .collect(),
        silences_ms: files
            .iter()
            .flat_map(|f| f.silences_ms.iter().copied())
            .collect(),
        pauses_ms: files
            .iter()
            .flat_map(|f| f.pauses_ms.iter().copied())
            .collect(),
        ..StatusFacts::default()
    };
    let wrap = last.wrap.as_ref().or(first.wrap.as_ref());
    app_facts(&mut facts, app, wrap, last_rec);
    facts
}

/// The first page from what the read step gave it: one session per app record, its files joined (R-091); who started
/// it, recorded or not known, a starter not of today read from its own file and kept (R-090); who took over, worked out
/// by the two named rules; its status now and over the day by the named rules (R-092). Nothing is guessed: a fact the
/// records do not give is not known.
#[must_use]
pub fn first_page(input: &FirstPageInput, now: f64) -> FirstPage {
    let files = &input.files;
    let index = AppIndex::new(&input.apps);
    // a starter not of today is matched to its app record by `cliSessionId` only, a later record winning (`appByCli`)
    let mut by_cli_only: HashMap<&str, usize> = HashMap::new();
    for (k, a) in input.apps.iter().enumerate() {
        if !a.cli.is_empty() {
            by_cli_only.insert(a.cli.as_str(), k);
        }
    }
    let by_file: HashMap<&str, usize> = files
        .iter()
        .enumerate()
        .map(|(k, f)| (f.id.as_str(), k))
        .collect();
    let by_short: HashMap<String, usize> = files
        .iter()
        .enumerate()
        .map(|(k, f)| (short(&f.id), k))
        .collect();
    let mut members: Vec<Member> = input
        .sessions
        .iter()
        .filter_map(|s| {
            let last = files.get(*s.files.last()?)?;
            Some(Member {
                id: short(&last.id),
                files: s.files.clone(),
                app: s.app,
                hidden: false,
            })
        })
        .collect();
    let mut member_of: HashMap<usize, usize> = HashMap::new();
    for (m, member) in members.iter().enumerate() {
        for f in &member.files {
            member_of.insert(*f, m);
        }
    }
    // starters; a recorded starter that is no session of today is read as one of its own and its starter worked out
    // in turn (`build.mjs` `sessionFor`)
    let mut starters: Vec<Known<Starter>> = Vec::new();
    let mut k = 0usize;
    while let Some(member) = members.get(k) {
        let member_id = |f: &usize| {
            member_of
                .get(f)
                .and_then(|m| members.get(*m))
                .map(|m| m.id.clone())
        };
        // a file of no session of the page that its app record lists as an earlier file is of the session the record
        // names now (`priorCliSessionIds`)
        let current = |id: &str| {
            index
                .by_prior
                .get(id)
                .and_then(|k| input.apps.get(*k))
                .and_then(|a| {
                    by_file
                        .get(a.cli.as_str())
                        .map(|f| member_id(f).unwrap_or_else(|| short(&a.cli)))
                })
        };
        let session_of = |id: &str| match by_file.get(id) {
            Some(f) => member_id(f)
                .or_else(|| current(id))
                .or_else(|| Some(short(id))),
            None => current(id),
        };
        let starter = starter_of_member(input, &index, member, &session_of);
        if let Known::Recorded {
            value: Starter::Session { id },
            ..
        } = &starter
            && let Some(f) = by_short.get(id).copied()
            && !member_of.contains_key(&f)
            && let Some(file) = files.get(f)
        {
            member_of.insert(f, members.len());
            members.push(Member {
                id: id.clone(),
                files: vec![f],
                app: by_cli_only.get(file.id.as_str()).copied(),
                hidden: true,
            });
        }
        starters.push(starter);
        k = k.saturating_add(1);
    }
    let at_id: HashMap<&str, usize> = members
        .iter()
        .enumerate()
        .map(|(k, m)| (m.id.as_str(), k))
        .collect();
    let mut facts: Vec<StatusFacts> = members.iter().map(|m| status_facts(input, m)).collect();
    // take-overs, over every session the rules may name, the starters not of today included
    let titles: Vec<String> = members
        .iter()
        .map(|m| {
            let first = m.files.first().and_then(|k| files.get(*k));
            let last = m.files.last().and_then(|k| files.get(*k));
            let candidates = if m.hidden {
                vec![last.map(|f| f.title.as_str())]
            } else {
                vec![
                    last.map(|f| f.title.as_str()),
                    last.map(|f| f.agent_name.as_str()),
                    first.map(|f| f.title.as_str()),
                ]
            };
            candidates
                .into_iter()
                .flatten()
                .find(|t| !t.is_empty())
                .unwrap_or_default()
                .to_string()
        })
        .collect();
    let inputs: Vec<TakeOverInput<'_>> = members
        .iter()
        .zip(&starters)
        .zip(&titles)
        .zip(&facts)
        .map(|(((m, starter), title), f)| TakeOverInput {
            id: &m.id,
            title,
            first_text: m
                .files
                .first()
                .and_then(|k| files.get(*k))
                .map_or("", |f| f.first_text.as_str()),
            start_ms: f.start_ms,
            starter,
        })
        .collect();
    let takes = take_overs(&inputs);
    drop(inputs);
    // links as indices: the starter and its children (recorded starters only), and the earliest session that took over
    for (k, starter) in starters.iter().enumerate() {
        if let Known::Recorded {
            value: Starter::Session { id },
            ..
        } = starter
            && let Some(p) = at_id.get(id.as_str()).copied()
        {
            if let Some(f) = facts.get_mut(k) {
                f.starter = Some(p);
            }
            if let Some(f) = facts.get_mut(p) {
                f.children.push(k);
            }
        }
    }
    let mut by_start: Vec<usize> = (0..members.len()).collect();
    js::sort_num(&mut by_start, |k| {
        facts.get(*k).map_or(f64::NAN, |f| f.start_ms)
    });
    for k in by_start {
        let from = takes
            .get(k)
            .and_then(Option::as_ref)
            .and_then(|t| at_id.get(t.from.as_str()).copied());
        if let Some(f) = from.and_then(|f| facts.get_mut(f))
            && f.taken_by.is_none()
        {
            f.taken_by = Some(k);
        }
    }
    // `now` is the time this read was made: the status now is the latest state of everything read, and only a time
    // before it is past (records written while the read ran never make it past)
    let times = status::times(&facts);
    let now_status = status_at(&facts, &times, now, now);
    let mut changes = status::changes(&facts, &times, now).into_iter();
    let next_deadline = status::next_deadline(&facts, &times, now);
    let out: Vec<FirstPageFacts> = members
        .iter()
        .zip(starters)
        .zip(takes)
        .zip(now_status)
        .map(|(((m, starter), takes), status)| FirstPageFacts {
            id: m.id.clone(),
            files: m
                .files
                .iter()
                .filter_map(|k| files.get(*k))
                .map(|f| short(&f.id))
                .collect(),
            starter,
            takes,
            status,
            changes: changes.next().unwrap_or_default(),
        })
        .collect();
    let added = page_added(input, &members, &member_of, &by_file, &facts);
    let of_file = member_of
        .iter()
        .filter_map(|(f, m)| files.get(*f).map(|f| (short(&f.id), *m)))
        .collect();
    FirstPage {
        facts: out,
        added,
        times,
        of_file,
        next_deadline,
    }
}

/// What the first page adds of each member, in its order (ts-W4): its last dated record with the line it was read on,
/// and its side chats. A member is a side chat of another when the last fork record of its first file (`derived-from`,
/// fork, naming its own file or none) names a file of that other member: the join left it a session of its own because
/// the file it forked from has an app record (`snapshot::join_files`). Whether a side chat is archived is its app
/// record's `isArchived`; with no app record of it that is not known, for want of the app's records when none was read.
fn page_added(
    input: &FirstPageInput,
    members: &[Member],
    member_of: &HashMap<usize, usize>,
    by_file: &HashMap<&str, usize>,
    facts: &[StatusFacts],
) -> Vec<PageAdded> {
    let mut sides: Vec<Vec<SideChat>> = vec![Vec::new(); members.len()];
    for (k, m) in members.iter().enumerate() {
        let Some(first) = m.files.first().and_then(|f| input.files.get(*f)) else {
            continue;
        };
        let Some(fork) = first
            .launches
            .iter()
            .rfind(|l| l.via == LaunchVia::Fork && (l.started.is_empty() || l.started == first.id))
        else {
            continue;
        };
        let Some(from) = by_file
            .get(fork.id.as_str())
            .and_then(|f| member_of.get(f))
            .copied()
            .filter(|p| *p != k)
        else {
            continue;
        };
        let archived = match m.app.and_then(|a| input.apps.get(a)) {
            Some(a) => Known::recorded(
                a.archived,
                Place::AppRecord {
                    file: a.file.clone(),
                    field: AppField::IsArchived,
                },
            ),
            None if input.apps.is_empty() => Known::not_known(Why::SourceAbsent {
                source: Source::AppRecords,
            }),
            None => Known::not_known(Why::NoRecord),
        };
        if let Some(list) = sides.get_mut(from) {
            list.push(SideChat {
                id: m.id.clone(),
                place: fork.place.clone(),
                archived,
            });
        }
    }
    sides
        .into_iter()
        .zip(facts)
        .map(|(list, f)| PageAdded {
            last_record: f.last.clone().map_or_else(
                || Known::not_known(Why::NoRecord),
                |(ms, place)| Known::recorded(ms, place),
            ),
            side_chats: Known::worked_out(list, Rule::CountedFromFacts),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_sentence_ends_at_a_stop_before_a_space() {
        assert_eq!(first_sentence("  Done. Next one."), "Done.");
        assert_eq!(first_sentence("v1.2 is out"), "v1.2 is out");
        assert_eq!(first_sentence(""), "");
    }

    #[test]
    fn the_first_question_starts_after_the_last_stop() {
        assert_eq!(
            first_question("Done. Shall I go on?").as_deref(),
            Some(" Shall I go on?")
        );
        assert_eq!(first_question("No question."), None);
    }

    #[test]
    fn a_model_name_is_its_family() {
        assert_eq!(model_of("claude-opus-4-5"), "opus");
        assert_eq!(model_of("claude-x"), "x");
        assert_eq!(model_of(""), "");
    }

    #[test]
    fn a_title_lead_is_dropped_from_the_tag() {
        assert_eq!(strip_label("build: Rust reader"), "Rust reader");
        assert_eq!(strip_label("no label"), "no label");
    }

    #[test]
    fn tags_are_unique() {
        let a = SnapSession {
            id: "a".to_string(),
            title: "Rust reader".to_string(),
            ..SnapSession::default()
        };
        let b = SnapSession {
            id: "b".to_string(),
            title: "Rust reader".to_string(),
            ..SnapSession::default()
        };
        let tags = make_tags(&[&a, &b], &BTreeMap::new());
        assert_eq!(tags.get("a").map(String::as_str), Some("RR"));
        assert_eq!(tags.get("b").map(String::as_str), Some("RR2"));
    }

    #[test]
    fn an_empty_read_gives_empty_data() {
        let snap = Snapshot {
            base: f64::INFINITY,
            ..Snapshot::default()
        };
        let replay = Replay {
            parts: Vec::new(),
            tags: BTreeMap::new(),
        };
        let d = to_tool_data(
            &snap,
            &replay,
            &[],
            &BTreeMap::new(),
            1_795_540_096_888.0,
            0,
        );
        assert!(d.sessions.is_empty() && d.waiting.is_empty());
        assert_eq!(d.week.days.len(), 7);
    }
}
