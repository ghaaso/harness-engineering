//! The jump list (`app.js`: `jumpItems`, `sessionUsing`, `jumpGo`): `/` and a name goes to a session, a hook or a file
//! (R-016). At most 9 items: the sessions started by now that match, then the parts with a file that match, in the data's
//! order (the parts' order of `D.parts`, not sorted). A file goes to the session using it: the open one first, then the
//! newest.
//!
//! Unit `l2-logic-jump` (needs `l2-logic-calls`, `l2-logic-views`); oracle `oracle/jump.json`.

use serde::Serialize;

use crate::layout::input::{Part, Session};
use crate::logic::calls::Calls;
use crate::logic::views::{Effect, Pick, View};

/// The most items the list shows.
pub const MAX_ITEMS: usize = 9;
/// How long a hook he jumped to is ringed.
pub const FLASH_MS: f64 = 2800.0;

/// One item of the list (`{ k, id, a, b, c }`: kind, id, name, second line, "session", "hook" or "file").
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JumpItem {
    pub k: String,
    pub id: String,
    pub a: String,
    pub b: String,
    pub c: String,
}

/// `jumpItems(q)`: `parts` in the data's order, each with whether it has a file (`partHasFile`).
#[must_use]
pub fn jump_items(
    q: &str,
    sessions: &[Session],
    parts: &[(String, Part, bool)],
    m: f64,
) -> Vec<JumpItem> {
    let q = q.trim().to_lowercase();
    let mut out: Vec<JumpItem> = Vec::new();
    for s in sessions {
        // a session whose start is not known is listed: no time says it starts after `m` (R-090)
        if s.times.start().is_none_or(|t| t <= m + 0.01)
            && (q.is_empty() || format!("{} {}", s.tag, s.name).to_lowercase().contains(&q))
        {
            out.push(JumpItem {
                k: "s".to_owned(),
                id: s.tag.clone(),
                a: s.tag.clone(),
                b: s.name.clone(),
                c: "session".to_owned(),
            });
        }
    }
    for (id, p, has_file) in parts {
        if !has_file || q.is_empty() {
            continue;
        }
        let file = p.file.clone().unwrap_or_default();
        if format!("{} {}", p.name, file).to_lowercase().contains(&q) {
            let c = if p.group == "Hooks" { "hook" } else { "file" };
            out.push(JumpItem {
                k: "p".to_owned(),
                id: id.clone(),
                a: p.name.clone(),
                b: file,
                c: c.to_owned(),
            });
        }
    }
    out.truncate(MAX_ITEMS);
    out
}

/// `sessionUsing(pid)`: the tag of a session that read or wrote the part (`rw_has(session id, part)`), used it by `m`, or
/// has a helper started by `m` on it; the open session first, then the newest. `None` when none has.
#[must_use]
pub fn session_using(
    pid: &str,
    sessions: &[Session],
    calls: &Calls,
    rw_has: &dyn Fn(&str, &str) -> bool,
    open: &str,
    m: f64,
) -> Option<String> {
    let mut c: Vec<&Session> = sessions
        .iter()
        .filter(|s| s.times.start().is_none_or(|t| t <= m))
        .collect();
    // the newest first; a session whose start is not known after every dated one
    c.sort_by(|a, b| {
        let (ao, bo) = (a.tag == open, b.tag == open);
        bo.cmp(&ao)
            .then_with(|| match (a.times.start(), b.times.start()) {
                (Some(x), Some(y)) => y.partial_cmp(&x).unwrap_or(std::cmp::Ordering::Equal),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            })
    });
    c.into_iter()
        .find(|s| {
            rw_has(&s.id, pid)
                || calls
                    .file_by
                    .get(&s.id)
                    .is_some_and(|v| v.iter().any(|q| q.part == pid && q.t <= m))
                || s.helpers
                    .iter()
                    .any(|h| h.start <= m && h.parts.iter().any(|p| p == pid))
        })
        .map(|s| s.tag.clone())
}

/// The four characters HTML needs changed (`esc` of `app.js`).
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            other => out.push(other),
        }
    }
    out
}

/// `jumpGo(it)`: a session opens; a hook shows on Hooks with a ring; a file opens in Its files of the session using it,
/// picked, or a notice says no session has used it so far today.
pub fn jump_go(
    view: &mut View,
    item: &JumpItem,
    using: Option<&str>,
    sessions: &[Session],
    m: f64,
) -> Vec<Effect> {
    if item.k == "s" {
        return view.set_level(2, Pick::One(&item.id), sessions, m);
    }
    if item.c == "hook" {
        let mut fx = view.set_level(1, Pick::Nobody, sessions, m);
        fx.push(Effect::Flash(item.id.clone()));
        return fx;
    }
    match using.filter(|t| !t.is_empty()) {
        None => vec![Effect::Toast(format!(
            "No session has used <b>{}</b> so far today",
            esc(&item.a)
        ))],
        Some(tag) => {
            let mut fx = view.set_level(3, Pick::One(tag), sessions, m);
            view.sel.clone_from(&item.id);
            fx.push(Effect::Redraw { jump: false });
            fx
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::input::{Helper, Times};
    use crate::logic::calls::tests::fixture;
    use crate::logic::testing::{oracle, same};
    use serde_json::{Value, json};

    const ORACLE: &str = include_str!("oracle/jump.json");

    fn s(v: Option<&Value>) -> String {
        v.and_then(Value::as_str).unwrap_or_default().to_owned()
    }

    fn helpers(v: Option<&Value>) -> Vec<Helper> {
        v.and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|h| Helper {
                        start: h.get("start").and_then(Value::as_f64).unwrap_or_default(),
                        parts: h
                            .get("parts")
                            .and_then(Value::as_array)
                            .map(|p| {
                                p.iter()
                                    .filter_map(Value::as_str)
                                    .map(str::to_owned)
                                    .collect()
                            })
                            .unwrap_or_default(),
                        ..Helper::default()
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn items_and_sessions_using_match() -> Result<(), String> {
        let o = oracle(ORACLE)?;
        let (_, calls, _) = fixture(10.0)?;
        let sessions: Vec<Session> = o
            .get("sessions")
            .and_then(Value::as_array)
            .ok_or("no sessions")?
            .iter()
            .map(|x| Session {
                id: s(x.get("id")),
                tag: s(x.get("tag")),
                name: s(x.get("name")),
                times: Times::read::<()>(
                    x.get("start").and_then(Value::as_f64),
                    x.get("end").and_then(Value::as_f64),
                    None,
                ),
                helpers: helpers(x.get("helpers")),
                ..Session::default()
            })
            .collect();
        let parts: Vec<(String, Part, bool)> = o
            .get("parts")
            .and_then(Value::as_array)
            .ok_or("no parts")?
            .iter()
            .map(|p| {
                let file = s(p.get("file"));
                let part = Part {
                    name: s(p.get("name")),
                    group: s(p.get("group")),
                    file: (!file.is_empty()).then_some(file),
                    dummy: false,
                };
                (
                    s(p.get("id")),
                    part,
                    p.get("has_file")
                        .and_then(Value::as_bool)
                        .unwrap_or_default(),
                )
            })
            .collect();
        let rw = o.get("rw").cloned().unwrap_or_default();
        let rw_has = |sid: &str, pid: &str| {
            rw.get(sid)
                .and_then(|r| r.get(pid))
                .is_some_and(|v| !v.is_null())
        };
        for c in o.get("items").and_then(Value::as_array).ok_or("no items")? {
            let m = c.get("m").and_then(Value::as_f64).unwrap_or_default();
            let q = s(c.get("q"));
            same(
                &format!("jumpItems {q:?} {m}"),
                &json!(jump_items(&q, &sessions, &parts, m)),
                c.get("items"),
            )?;
        }
        for c in o.get("using").and_then(Value::as_array).ok_or("no using")? {
            let m = c.get("m").and_then(Value::as_f64).unwrap_or_default();
            let (pid, open) = (s(c.get("pid")), s(c.get("open")));
            let got = session_using(&pid, &sessions, &calls, &rw_has, &open, m).unwrap_or_default();
            same(
                &format!("sessionUsing {pid} {open} {m}"),
                &json!(got),
                c.get("tag"),
            )?;
        }
        Ok(())
    }
}
