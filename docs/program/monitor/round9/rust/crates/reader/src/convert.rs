//! The conversion: the read step's sessions to the page's data (port of `toToolData`).

use crate::embedded::Replay;
use crate::js::{self, MIN_MS, display, feq, num_or, r1, truthy};
use crate::model::{
    Away, Day, Event, Helper, HookLine, LastAsk, Owner, PlanItem, Session, SnapSession, Snapshot,
    ToolData, Waiting, Week,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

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
    last_act: f64,
    run_h: Vec<bool>,
    waits: Vec<Wait>,
    open_wait: bool,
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
    let last_act = js::max_of(
        std::iter::once(num_or(s.t1, 0.0)).chain(s.helpers.iter().map(|h| num_or(h.t1, 0.0))),
    );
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
    let open = open_wait || run_h.iter().any(|r| *r) || now - last_act < 30.0 * MIN_MS;
    Info {
        humans,
        last_act,
        run_h,
        waits,
        open_wait,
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
    let shown: Vec<(&SnapSession, &Info)> = snap
        .sessions
        .iter()
        .zip(infos.iter())
        .filter(|(_, i)| {
            i.last_act >= today_start || (i.open_wait && now - i.last_act < 24.0 * 3_600_000.0)
        })
        .collect();
    let shown_ids: HashSet<&str> = shown.iter().map(|(s, _)| s.id.as_str()).collect();
    let tags = make_tags(
        &shown.iter().map(|(s, _)| *s).collect::<Vec<_>>(),
        &replay.tags,
    );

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
                    js::max_of([i.last_act, last.0])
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
                parent: if !s.parent.is_empty() && shown_ids.contains(s.parent.as_str()) {
                    Some(s.parent.clone())
                } else {
                    None
                },
                model: model_of(&s.model),
                start: m(s.t0),
                end: if i.open { None } else { Some(m(i.last_act)) },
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
            }
        })
        .collect();
    js::sort_num(&mut sessions, |s| s.start);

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
            });
        }
    }
    events.sort_by(|a, b| js::cmp_num(a.t, b.t).then(js::cmp_num(a.ms, b.ms)));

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
        parts: replay.parts.clone(),
        sessions,
        events,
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
    }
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
