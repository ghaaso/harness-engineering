//! The live answer and stop (step 1.3 of the migration, R-025): the relay between the page's outbox and the sessions.
//!
//! The page posts an answer, a prompt, a stop or an undo of a stop to `POST /outbox` as today. With a [`Relay`] attached
//! to the fences the relay first checks the entry against the session as the latest read found it (O1): an answer only
//! to a session that waits for him now (and, when the page names the wait it answers, to that wait), a stop only to a
//! session that is going now; an entry that does not fit is refused with 409 and is neither written nor queued. An
//! entry that fits is written to `outbox.jsonl` as today and queued here. The plug-in's mod in each Claude Code session
//! (`plugin/hooks/relay.mjs`) asks `GET /relay?session=<its id>` every 2 s, takes what is queued for its session and
//! acts on it: an answer or a prompt becomes the owner's own message (`$.prompt.submit({ text, asUser: true })`), a stop
//! aborts the running turn (`$.turn.abort({ turnId })` with the id the turn's `turn.start` carried, as the probe of
//! 2026-11-30 found). The mod says what each call gave on `POST /relay/report`. Every queue, refusal, hand-out, expiry
//! and report is one line of `relay.jsonl` next to the outbox, stamped `t` by this program's clock: the delays R-025
//! asks for are read there. The mod sends no times of its own (C-047 a allows it no clock reading), so a report needs
//! only `session` and `step`.
//!
//! What became of each item goes back to the page (O4, R-026): the reply to the post says accepted (with the item's id),
//! undone, too late or refused, and each later step is a `receipt` event on `/live`, `{id, session, state, at,
//! reason?}`: `delivered` when the session's mod took it, `applied` when the mod's call did it (`submit-resolved`,
//! `abort-returned`), `too-late` when a stop met no running turn (`stop-idle`), `failed` when the call did not work or
//! no session took the item in time. Nothing is told that did not happen.
//!
//! What the queue keeps true:
//! - Only the page puts anything in. The relay is fed from `POST /outbox` after its body checks and the same-site
//!   fence; a relayed text becomes the owner's message in a session, so no other route writes it.
//! - An item is handed out once (an answer given twice would start two turns), and only to the session it names. The
//!   page names a session by the first [`KEY_CHARS`] characters of its id, the mod by the whole id; both are cut to
//!   that key.
//! - A stop is held for [`STOP_HOLD_MS`], the time the page offers Undo; an undo in that time takes it back, so Undo
//!   is real. While a stop is held, nothing queued after it for that session is handed out: an answer sent after a
//!   stop never reaches the session before the stop. An undo after the stop was handed out is told too late.
//! - An item not taken within [`EXPIRE_MS`] is dropped, and the drop is logged and told as failed: no mod asked for it,
//!   and an answer or a stop that lands minutes late would land in another turn than the one it was meant for.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::guard::{Reply, answer, refuse};
use crate::js::{self, Json};
use crate::live::{self, Clock, HubMsg, Shared};
use crate::outbox::{self, Entry, Receipt};
use reader::model::Status;

/// A stop waits this long before it is handed out: the page shows Undo for 8000 ms after the outbox answered
/// (`toast(..., 8000)` in `tool/src/app.js`), and the undo's own request needs a moment to arrive.
pub const STOP_HOLD_MS: f64 = 8_500.0;

/// An item no mod took in this time is dropped: the mod asks every 2 s ([`POLL_MS`]) and the probe measured hand-outs
/// 247 to 629 ms after the queue, so an item left after 30 asks has no session taking it.
pub const EXPIRE_MS: f64 = 60_000.0;

/// How often the plug-in's mod asks (`EVERY_MS` in `plugin/hooks/relay.mjs`).
pub const POLL_MS: f64 = 2_000.0;

/// The page names a session by this many characters of its id (`short` in today's `snapshot` script).
pub const KEY_CHARS: usize = 8;

/// The largest report body taken, in UTF-16 code units, as the outbox's limit.
const REPORT_LIMIT_UTF16: usize = outbox::LIMIT_UTF16;

/// Two wait starts closer than this (a page minute) are the same wait: both are the same number sent through JSON.
const SAME_WAIT: f64 = 1e-6;

const NEED_SESSION: &str = "need ?session=<the session's id>";
const NEED_REPORT: &str = "need {session, step}";

const NOT_READ: &str = "the sessions are not read yet";
const NOT_IN_READ: &str = "the session is not in the latest reading";
const NOT_WAITING: &str = "it does not wait for you now";
const WAIT_OVER: &str = "the wait this answer was for is over";
const NOT_GOING: &str = "it is not going now";
const SHORT_ID: &str = "the session id is shorter than its key";
const NOT_A_KIND: &str = "not a kind the relay carries";
const NO_TEXT: &str = "a message without text";
const NONE_HELD: &str = "no stop is held for this session";
const STOP_GONE: &str = "the stop had already gone to the session";
const EXPIRED: &str = "no session took it within 60 s";
const IDLE: &str = "no turn was running when the stop came";
const UNKNOWN_ITEM: &str = "the session's relay did not know the item";

/// What an item asks of the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// The owner's message: the page's `answer`.
    Answer,
    /// The owner's message: the page's `prompt`.
    Prompt,
    /// End the running turn.
    Stop,
}

impl Act {
    fn name(self) -> &'static str {
        match self {
            Self::Answer => "answer",
            Self::Prompt => "prompt",
            Self::Stop => "stop",
        }
    }
}

/// One queued item.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// `r<n>`, unique while the program runs.
    pub id: String,
    /// What it asks.
    pub act: Act,
    /// The session's key ([`KEY_CHARS`] characters).
    pub key: String,
    /// The message (empty for a stop).
    pub text: String,
    /// When the page queued it, epoch ms.
    pub queued_ms: f64,
}

/// What became of an entry the outbox handed over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Accepted {
    /// Queued under this id.
    Queued(String),
    /// An undo took back the held stop with this id.
    Undone(String),
    /// An undo came after the stop with this id was handed out to the session.
    TooLate(String),
    /// An undo found no stop of the session, held or handed out.
    NothingToUndo,
    /// Not queued: the entry cannot be carried (an answer without text, a session id too short to name one session).
    Refused(&'static str),
    /// Not queued: the entry does not fit the session as the latest read found it (it does not wait, or is not going).
    NotNow(&'static str),
}

impl Accepted {
    /// What the page is told.
    pub fn receipt(&self) -> Receipt {
        let (status, id, state, reason) = match self {
            Self::Queued(id) => (200, Some(id.clone()), "accepted", None),
            Self::Undone(id) => (200, Some(id.clone()), "undone", None),
            Self::TooLate(id) => (409, Some(id.clone()), "too-late", Some(STOP_GONE)),
            Self::NothingToUndo => (409, None, "refused", Some(NONE_HELD)),
            Self::Refused(why) => (400, None, "refused", Some(*why)),
            Self::NotNow(why) => (409, None, "refused", Some(*why)),
        };
        Receipt {
            status,
            id,
            state,
            reason: reason.map(str::to_owned),
        }
    }

    /// The relay log's `type` for it, and its reason.
    fn logged(&self) -> (&'static str, Option<&'static str>) {
        match self {
            Self::Queued(_) => ("queued", None),
            Self::Undone(_) => ("undone", None),
            Self::TooLate(_) => ("undo-too-late", None),
            Self::NothingToUndo => ("refused", Some(NONE_HELD)),
            Self::Refused(why) | Self::NotNow(why) => ("refused", Some(*why)),
        }
    }
}

#[derive(Debug, Default)]
struct State {
    next: u64,
    items: Vec<Item>,
    /// The id of the last stop handed out, by session key: an undo after it is told too late.
    gone: HashMap<String, String>,
}

/// The queue between the outbox and the sessions' mods. Shared by every request thread.
#[derive(Debug)]
pub struct Relay {
    clock: Clock,
    log: Option<PathBuf>,
    /// The feed whose latest read says how each session is now.
    sessions: Shared,
    /// The hub of `/live`, for the `receipt` events; none in a relay without a stream.
    hub: Option<Sender<HubMsg>>,
    state: Mutex<State>,
}

/// The session's key: the first [`KEY_CHARS`] characters of the trimmed id, folded to lower case; `None` when the id is
/// shorter (it could name more than one session).
pub fn session_key(id: &str) -> Option<String> {
    let key: String = id.trim().chars().take(KEY_CHARS).collect();
    (key.chars().count() == KEY_CHARS).then(|| key.to_lowercase())
}

/// Whether a session with this status is going (working, waiting for him, or quiet in a turn not ended): a stop has a
/// turn to end, as the picture offers Stop.
fn going(status: Option<Status>) -> bool {
    matches!(
        status,
        Some(Status::Working | Status::WaitsForYou | Status::Quiet)
    )
}

impl Relay {
    /// A relay that logs to `log` (`relay.jsonl` next to the outbox), or nowhere, and checks each entry against the
    /// sessions of `sessions`' latest read.
    pub fn new(clock: Clock, log: Option<PathBuf>, sessions: Shared) -> Self {
        Self {
            clock,
            log,
            sessions,
            hub: None,
            state: Mutex::new(State::default()),
        }
    }

    /// The relay with the hub of `/live`: what becomes of each item after the reply is sent there as a `receipt`.
    #[must_use]
    pub fn with_hub(mut self, hub: Sender<HubMsg>) -> Self {
        self.hub = Some(hub);
        self
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the entry can be carried and fits the session now; the refusal when not (logged), before anything is
    /// written. [`Relay::accept`] checks again.
    pub fn check(&self, entry: Entry<'_>) -> Option<Receipt> {
        let now = self.clock.now_ms();
        let refused = self.refusal(entry)?;
        self.log_outcome(entry, &refused, now);
        Some(refused.receipt())
    }

    /// The refusal of an entry, or `None` when it may be queued.
    fn refusal(&self, entry: Entry<'_>) -> Option<Accepted> {
        let Some(key) = session_key(entry.session) else {
            return Some(Accepted::Refused(SHORT_ID));
        };
        let act = match entry.kind {
            "answer" => Act::Answer,
            "prompt" => Act::Prompt,
            "stop" => Act::Stop,
            "undo-stop" => return None,
            _ => return Some(Accepted::Refused(NOT_A_KIND)),
        };
        if act != Act::Stop && entry.text.trim().is_empty() {
            return Some(Accepted::Refused(NO_TEXT));
        }
        if act == Act::Prompt {
            return None;
        }
        let feed = live::lock(&self.sessions);
        if feed.data.is_none() {
            return Some(Accepted::NotNow(NOT_READ));
        }
        let Some(now) = feed.sessions.get(&key).copied() else {
            return Some(Accepted::NotNow(NOT_IN_READ));
        };
        drop(feed);
        match act {
            Act::Answer if now.status != Some(Status::WaitsForYou) => {
                Some(Accepted::NotNow(NOT_WAITING))
            }
            Act::Answer => match (entry.wait, now.wait_from) {
                (Some(asked), Some(open)) if (asked - open).abs() < SAME_WAIT => None,
                (Some(_), _) => Some(Accepted::NotNow(WAIT_OVER)),
                (None, _) => None,
            },
            Act::Stop if !going(now.status) => Some(Accepted::NotNow(NOT_GOING)),
            Act::Stop | Act::Prompt => None,
        }
    }

    /// Takes an entry the outbox wrote ([`outbox::queue_then`]).
    pub fn accept(&self, entry: Entry<'_>) -> Accepted {
        self.accept_at(entry, self.clock.now_ms())
    }

    /// [`Relay::accept`] at a given time.
    pub fn accept_at(&self, entry: Entry<'_>, now: f64) -> Accepted {
        let outcome = self.accept_inner(entry, now);
        self.log_outcome(entry, &outcome, now);
        outcome
    }

    fn log_outcome(&self, entry: Entry<'_>, outcome: &Accepted, now: f64) {
        let id = match outcome {
            Accepted::Queued(id) | Accepted::Undone(id) | Accepted::TooLate(id) => {
                Json::Str(id.clone())
            }
            Accepted::NothingToUndo | Accepted::Refused(_) | Accepted::NotNow(_) => Json::Null,
        };
        let (what, why) = outcome.logged();
        let mut fields = vec![
            ("type", Json::Str(what.to_string())),
            ("kind", Json::Str(entry.kind.to_string())),
            ("session", Json::Str(entry.session.to_string())),
            ("id", id),
        ];
        if let Some(why) = why {
            fields.push(("reason", Json::Str(why.to_string())));
        }
        self.write(now, fields);
    }

    fn accept_inner(&self, entry: Entry<'_>, now: f64) -> Accepted {
        if let Some(refused) = self.refusal(entry) {
            return refused;
        }
        let Some(key) = session_key(entry.session) else {
            return Accepted::Refused(SHORT_ID);
        };
        let act = match entry.kind {
            "answer" => Act::Answer,
            "prompt" => Act::Prompt,
            "stop" => Act::Stop,
            "undo-stop" => return self.undo(&key, now),
            _ => return Accepted::Refused(NOT_A_KIND),
        };
        let mut st = self.lock();
        st.next = st.next.saturating_add(1);
        let id = format!("r{}", st.next);
        st.items.push(Item {
            id: id.clone(),
            act,
            key,
            text: if act == Act::Stop {
                String::new()
            } else {
                entry.text.to_string()
            },
            queued_ms: now,
        });
        Accepted::Queued(id)
    }

    /// Takes back the session's latest stop that is still held; else says too late when one was handed out.
    fn undo(&self, key: &str, now: f64) -> Accepted {
        let mut st = self.lock();
        let held = st
            .items
            .iter()
            .rposition(|i| i.key == key && i.act == Act::Stop && now - i.queued_ms < STOP_HOLD_MS);
        match held {
            Some(k) => Accepted::Undone(st.items.remove(k).id),
            None => st
                .gone
                .get(key)
                .map_or(Accepted::NothingToUndo, |id| Accepted::TooLate(id.clone())),
        }
    }

    /// The items the session with this whole id may have now, in the order they were queued; each is given out once.
    pub fn take(&self, session: &str) -> Vec<Item> {
        self.take_at(session, self.clock.now_ms())
    }

    /// [`Relay::take`] at a given time.
    pub fn take_at(&self, session: &str, now: f64) -> Vec<Item> {
        let Some(key) = session_key(session) else {
            return Vec::new();
        };
        let (out, expired) = {
            let mut st = self.lock();
            let (expired, kept): (Vec<Item>, Vec<Item>) = std::mem::take(&mut st.items)
                .into_iter()
                .partition(|i| now - i.queued_ms >= EXPIRE_MS);
            let mut out = Vec::new();
            let mut blocked = false;
            for item in kept {
                let mine = item.key == key;
                let held = item.act == Act::Stop && now - item.queued_ms < STOP_HOLD_MS;
                if mine && held {
                    blocked = true;
                }
                if mine && !blocked {
                    out.push(item);
                } else {
                    st.items.push(item);
                }
            }
            for item in out.iter().filter(|i| i.act == Act::Stop) {
                st.gone.insert(item.key.clone(), item.id.clone());
            }
            (out, expired)
        };
        for item in &expired {
            self.write(now, item_fields("expired", item, now));
            self.tell(&item.id, &item.key, "failed", Some(EXPIRED), now);
        }
        for item in &out {
            let mut fields = item_fields("delivered", item, now);
            fields.push(("to", Json::Str(session.to_string())));
            self.write(now, fields);
            self.tell(&item.id, &item.key, "delivered", None, now);
        }
        out
    }

    /// `GET /relay?session=<id>`: `{"ok":true,"items":[{"id","kind","text"?}]}`.
    pub fn take_reply(&self, query: &str) -> Reply {
        let session = js::query_get(query, "session").unwrap_or_default();
        if session_key(&session).is_none() {
            return refuse(400, NEED_SESSION);
        }
        let items = self
            .take(&session)
            .into_iter()
            .map(|i| {
                let mut f = vec![
                    ("id".to_string(), Json::Str(i.id)),
                    ("kind".to_string(), Json::Str(i.act.name().to_string())),
                ];
                if i.act != Act::Stop {
                    f.push(("text".to_string(), Json::Str(i.text)));
                }
                Json::Obj(f)
            })
            .collect();
        answer(
            200,
            vec![("ok", Json::Bool(true)), ("items", Json::Arr(items))],
        )
    }

    /// `POST /relay/report`: one object with a string `session` and `step`, written to the log as it came; a report on
    /// an item (`item`) that tells what its call did is sent on as that item's `receipt`.
    pub fn report_reply(&self, body: &[u8]) -> Reply {
        let text = String::from_utf8_lossy(body);
        if js::utf16_len(&text) > REPORT_LIMIT_UTF16 {
            return refuse(413, "the report is too long");
        }
        let Some(Json::Obj(fields)) = js::parse(&text) else {
            return refuse(400, NEED_REPORT);
        };
        let str_of = |k: &str| {
            fields.iter().find_map(|(n, v)| match v {
                Json::Str(s) if n == k => Some(s.clone()),
                _ => None,
            })
        };
        let (Some(session), Some(step)) = (str_of("session"), str_of("step")) else {
            return refuse(400, NEED_REPORT);
        };
        let item = str_of("item");
        let reason = str_of("reason");
        let kept = fields
            .iter()
            .any(|(n, v)| n == "kept" && matches!(v, Json::Bool(true)));
        let now = self.clock.now_ms();
        let mut line = vec![("type".to_string(), Json::Str("report".to_string()))];
        line.extend(fields.into_iter().filter(|(n, _)| n != "t" && n != "type"));
        self.write_obj(now, line);
        if let (Some(item), Some(key), Some((state, why))) =
            (item, session_key(&session), step_state(&step, kept))
        {
            let why = why.map(str::to_owned).or(reason);
            self.tell(&item, &key, state, why.as_deref(), now);
        }
        answer(200, vec![("ok", Json::Bool(true))])
    }

    /// A `receipt` event on `/live`: `{id, session, state, at, reason?}`.
    fn tell(&self, id: &str, key: &str, state: &str, reason: Option<&str>, now: f64) {
        let Some(hub) = &self.hub else {
            return;
        };
        let mut obj = vec![
            ("id".to_string(), Json::Str(id.to_string())),
            ("session".to_string(), Json::Str(key.to_string())),
            ("state".to_string(), Json::Str(state.to_string())),
            ("at".to_string(), Json::Num(now)),
        ];
        if let Some(why) = reason {
            obj.push(("reason".to_string(), Json::Str(why.to_string())));
        }
        if hub.send(HubMsg::Event("receipt", Json::Obj(obj))).is_err() {
            live::log("the hub has stopped; a receipt was not sent");
        }
    }

    fn write(&self, now: f64, fields: Vec<(&str, Json)>) {
        self.write_obj(
            now,
            fields
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        );
    }

    /// One line `{"t", ...}` in the log; a failed write is said on the error stream and does not stop the relay.
    fn write_obj(&self, now: f64, fields: Vec<(String, Json)>) {
        let Some(path) = self.log.as_deref() else {
            return;
        };
        let mut all = vec![("t".to_string(), Json::Num(now))];
        all.extend(fields);
        if let Err(e) = outbox::append_line(path, &js::stringify(&Json::Obj(all))) {
            live::log(&format!(
                "the relay log {} could not be written: {e}",
                path.display()
            ));
        }
    }
}

/// The state a mod's step tells about its item, with a reason of its own, or `None` for a step that changes nothing the
/// page shows (`submit-called`: the item was already delivered; a refused submit that the mod keeps and sends again).
fn step_state(step: &str, kept: bool) -> Option<(&'static str, Option<&'static str>)> {
    match step {
        "submit-resolved" | "abort-returned" => Some(("applied", None)),
        "submit-dropped" | "submit-rejected" if kept => None,
        "submit-dropped" | "submit-rejected" | "abort-threw" => Some(("failed", None)),
        "stop-idle" => Some(("too-late", Some(IDLE))),
        "unknown-item" => Some(("failed", Some(UNKNOWN_ITEM))),
        _ => None,
    }
}

fn item_fields(what: &str, item: &Item, now: f64) -> Vec<(&'static str, Json)> {
    vec![
        ("type", Json::Str(what.to_string())),
        ("id", Json::Str(item.id.clone())),
        ("kind", Json::Str(item.act.name().to_string())),
        ("session", Json::Str(item.key.clone())),
        ("waitedMs", Json::Num(now - item.queued_ms)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = "9c62e3ac-b773-4608-8e32-efcfe82f67b0";
    const OTHER: &str = "a29d8b54-0000-4000-8000-000000000000";
    const T0: f64 = 1_796_000_000_000.0;

    /// A read in which 9c62e3ac waits for him (its wait from minute 600), a29d8b54 works and f1f1f1f1 is finished.
    fn read_feed() -> Shared {
        let feed: Shared = std::sync::Arc::default();
        {
            let mut f = live::lock(&feed);
            f.data = Some(std::sync::Arc::new("{}".to_string()));
            for (key, status, wait_from) in [
                ("9c62e3ac", Status::WaitsForYou, Some(600.0)),
                ("a29d8b54", Status::Working, None),
                ("f1f1f1f1", Status::Finished, Some(500.0)),
            ] {
                f.sessions.insert(
                    key.to_string(),
                    live::SessionNow {
                        status: Some(status),
                        wait_from,
                    },
                );
            }
        }
        feed
    }

    fn relay() -> Relay {
        Relay::new(Clock::fixed(T0), None, read_feed())
    }

    fn entry<'a>(kind: &'a str, session: &'a str, text: &'a str) -> Entry<'a> {
        Entry {
            kind,
            session,
            text,
            wait: None,
        }
    }

    fn acts(items: &[Item]) -> Vec<(Act, String)> {
        items.iter().map(|i| (i.act, i.text.clone())).collect()
    }

    #[test]
    fn an_answer_named_by_the_short_id_reaches_the_whole_id_once() {
        let r = relay();
        r.accept_at(entry("answer", "9c62e3ac", "Go on"), T0);
        let first = r.take_at(FULL, T0 + 300.0);
        let second = r.take_at(FULL, T0 + 2_300.0);
        assert_eq!(acts(&first), vec![(Act::Answer, "Go on".to_string())]);
        assert!(second.is_empty());
    }

    #[test]
    fn another_session_gets_nothing() {
        let r = relay();
        r.accept_at(entry("answer", "9c62e3ac", "Go on"), T0);
        assert!(r.take_at(OTHER, T0 + 300.0).is_empty());
        assert_eq!(r.take_at(FULL, T0 + 600.0).len(), 1);
    }

    #[test]
    fn a_stop_is_held_for_the_undo_time() {
        let r = relay();
        r.accept_at(entry("stop", "9c62e3ac", ""), T0);
        assert!(r.take_at(FULL, T0 + STOP_HOLD_MS - 1.0).is_empty());
        let later = r.take_at(FULL, T0 + STOP_HOLD_MS);
        assert_eq!(acts(&later), vec![(Act::Stop, String::new())]);
    }

    #[test]
    fn an_undo_in_time_takes_the_stop_back() {
        let r = relay();
        r.accept_at(entry("stop", "9c62e3ac", ""), T0);
        let undo = r.accept_at(entry("undo-stop", "9c62e3ac", ""), T0 + 7_900.0);
        assert!(matches!(undo, Accepted::Undone(_)));
        assert!(r.take_at(FULL, T0 + 20_000.0).is_empty());
    }

    #[test]
    fn an_undo_after_the_stop_left_says_so() {
        let r = relay();
        r.accept_at(entry("stop", "9c62e3ac", ""), T0);
        assert_eq!(r.take_at(FULL, T0 + 9_000.0).len(), 1);
        let undo = r.accept_at(entry("undo-stop", "9c62e3ac", ""), T0 + 9_100.0);
        assert_eq!(undo, Accepted::TooLate("r1".to_string()));
        assert_eq!(undo.receipt().state, "too-late");
        let none = r.accept_at(entry("undo-stop", "a29d8b54", ""), T0 + 9_200.0);
        assert_eq!(none, Accepted::NothingToUndo);
    }

    #[test]
    fn an_answer_after_a_stop_waits_behind_it() {
        let r = relay();
        r.accept_at(entry("stop", "9c62e3ac", ""), T0);
        r.accept_at(entry("answer", "9c62e3ac", "Do it this way"), T0 + 1_000.0);
        assert!(r.take_at(FULL, T0 + 2_000.0).is_empty());
        let both = r.take_at(FULL, T0 + STOP_HOLD_MS + 100.0);
        assert_eq!(
            acts(&both),
            vec![
                (Act::Stop, String::new()),
                (Act::Answer, "Do it this way".to_string())
            ]
        );
    }

    #[test]
    fn a_held_stop_does_not_hold_another_session() {
        let r = relay();
        r.accept_at(entry("stop", "a29d8b54", ""), T0);
        r.accept_at(entry("answer", "9c62e3ac", "Go on"), T0 + 10.0);
        assert_eq!(r.take_at(FULL, T0 + 500.0).len(), 1);
    }

    #[test]
    fn an_item_nobody_took_expires() {
        let r = relay();
        r.accept_at(entry("answer", "9c62e3ac", "Go on"), T0);
        assert!(r.take_at(FULL, T0 + EXPIRE_MS).is_empty());
    }

    #[test]
    fn a_short_or_empty_id_names_no_session() {
        let r = relay();
        let short = r.accept_at(entry("answer", "9c62", "Go on"), T0);
        assert!(matches!(short, Accepted::Refused(_)));
        assert!(r.take_at("9c62", T0).is_empty());
        assert!(r.take_at("", T0).is_empty());
    }

    #[test]
    fn an_answer_without_text_is_not_relayed() {
        let r = relay();
        let blank = r.accept_at(entry("answer", "9c62e3ac", "  "), T0);
        assert!(matches!(blank, Accepted::Refused(_)));
        assert!(r.take_at(FULL, T0 + 300.0).is_empty());
    }

    #[test]
    fn the_key_folds_case_and_ignores_the_rest_of_the_id() {
        assert_eq!(session_key("9C62E3AC-B773"), session_key("9c62e3ac"));
        assert_eq!(session_key("  9c62e3ac "), Some("9c62e3ac".to_string()));
        assert_eq!(session_key("9c62e3a"), None);
    }

    #[test]
    fn the_hand_out_reply_carries_text_only_for_messages() {
        let r = relay();
        r.accept_at(
            entry("prompt", "9c62e3ac", "Show me first"),
            r.clock.now_ms() - EXPIRE_MS / 2.0,
        );
        r.accept_at(
            entry("stop", "9c62e3ac", ""),
            r.clock.now_ms() - STOP_HOLD_MS - 1.0,
        );
        let reply = r.take_reply(&format!("session={FULL}"));
        let want = r#"{"ok":true,"items":[{"id":"r1","kind":"prompt","text":"Show me first"},{"id":"r2","kind":"stop"}]}"#;
        assert_eq!(
            reply,
            Reply::Answer {
                status: 200,
                content_type: crate::guard::CONTENT_TYPE,
                body: want.to_string(),
            }
        );
    }

    #[test]
    fn a_report_needs_a_session_and_a_step() {
        let r = relay();
        let status = |b: &str| match r.report_reply(b.as_bytes()) {
            Reply::Answer { status, .. } => status,
            Reply::CloseWithoutAnswer => 0,
        };
        assert_eq!(
            status(r#"{"session":"9c62e3ac","step":"submit-called"}"#),
            200
        );
        assert_eq!(status(r#"{"session":"9c62e3ac"}"#), 400);
        assert_eq!(status("[]"), 400);
        assert_eq!(
            status(&" ".repeat(REPORT_LIMIT_UTF16.saturating_add(1))),
            413
        );
    }

    #[test]
    fn an_answer_to_a_session_that_does_not_wait_now_is_not_queued() {
        let r = relay();
        let working = r.accept_at(entry("answer", "a29d8b54", "Go on"), T0);
        assert_eq!(working, Accepted::NotNow(NOT_WAITING));
        assert_eq!(working.receipt().status, 409);
        assert_eq!(
            r.accept_at(entry("answer", "b0b0b0b0", "Go on"), T0),
            Accepted::NotNow(NOT_IN_READ)
        );
        assert!(r.take_at(OTHER, T0 + 300.0).is_empty());
    }

    #[test]
    fn an_answer_names_the_open_wait_or_none() {
        let r = relay();
        let old = Entry {
            wait: Some(500.0),
            ..entry("answer", "9c62e3ac", "Go on")
        };
        assert_eq!(r.accept_at(old, T0), Accepted::NotNow(WAIT_OVER));
        let open = Entry {
            wait: Some(600.0),
            ..entry("answer", "9c62e3ac", "Go on")
        };
        assert!(matches!(r.accept_at(open, T0), Accepted::Queued(_)));
        assert_eq!(r.take_at(FULL, T0 + 300.0).len(), 1);
    }

    #[test]
    fn a_stop_for_a_session_that_is_not_going_is_not_queued() {
        let r = relay();
        assert_eq!(
            r.accept_at(entry("stop", "f1f1f1f1", ""), T0),
            Accepted::NotNow(NOT_GOING)
        );
        assert!(matches!(
            r.accept_at(entry("stop", "a29d8b54", ""), T0),
            Accepted::Queued(_)
        ));
    }

    #[test]
    fn nothing_is_queued_before_the_first_read() {
        let r = Relay::new(Clock::fixed(T0), None, Shared::default());
        assert_eq!(
            r.accept_at(entry("answer", "9c62e3ac", "Go on"), T0),
            Accepted::NotNow(NOT_READ)
        );
        assert!(r.check(entry("stop", "9c62e3ac", "")).is_some());
        assert!(r.take_at(FULL, T0 + STOP_HOLD_MS).is_empty());
    }

    /// The receipts on the hub, as `(id, state, reason)`.
    fn receipts(rx: &std::sync::mpsc::Receiver<HubMsg>) -> Vec<(String, String, String)> {
        let field = |o: &Json, k: &str| match o.get(k) {
            Some(Json::Str(s)) => s.clone(),
            _ => String::new(),
        };
        rx.try_iter()
            .filter_map(|m| match m {
                HubMsg::Event("receipt", o) => {
                    Some((field(&o, "id"), field(&o, "state"), field(&o, "reason")))
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_report_of_submit_resolved_reaches_the_hub_as_applied() {
        let (tx, rx) = std::sync::mpsc::channel();
        let r = relay().with_hub(tx);
        r.accept_at(entry("answer", "9c62e3ac", "Go on"), r.clock.now_ms());
        assert_eq!(r.take(FULL).len(), 1);
        let called = format!(r#"{{"session":"{FULL}","item":"r1","step":"submit-called"}}"#);
        let resolved = format!(r#"{{"session":"{FULL}","item":"r1","step":"submit-resolved"}}"#);
        r.report_reply(called.as_bytes());
        r.report_reply(resolved.as_bytes());
        assert_eq!(
            receipts(&rx),
            [
                ("r1".to_string(), "delivered".to_string(), String::new()),
                ("r1".to_string(), "applied".to_string(), String::new())
            ]
        );
    }

    #[test]
    fn a_failed_call_an_idle_stop_and_an_expiry_reach_the_hub_and_a_kept_refusal_does_not() {
        let (tx, rx) = std::sync::mpsc::channel();
        let r = relay().with_hub(tx);
        let report = |item: &str, rest: &str| {
            let body = format!(r#"{{"session":"{FULL}","item":"{item}",{rest}}}"#);
            r.report_reply(body.as_bytes());
        };
        report(
            "r1",
            r#""step":"submit-dropped","reason":"was removed from the queue before it ran","kept":true"#,
        );
        report("r2", r#""step":"submit-rejected","reason":"no session""#);
        report("r3", r#""step":"stop-idle""#);
        r.accept_at(entry("prompt", "a29d8b54", "Show me"), T0 - EXPIRE_MS);
        r.take_at(FULL, T0);
        assert_eq!(
            receipts(&rx),
            [
                (
                    "r2".to_string(),
                    "failed".to_string(),
                    "no session".to_string()
                ),
                ("r3".to_string(), "too-late".to_string(), IDLE.to_string()),
                ("r1".to_string(), "failed".to_string(), EXPIRED.to_string()),
            ]
        );
    }

    #[test]
    fn the_receipt_of_each_outcome_says_only_what_happened() {
        let states: Vec<(u16, &str, bool)> = [
            Accepted::Queued("r1".to_string()),
            Accepted::Undone("r1".to_string()),
            Accepted::TooLate("r1".to_string()),
            Accepted::NothingToUndo,
            Accepted::Refused(NO_TEXT),
            Accepted::NotNow(NOT_WAITING),
        ]
        .iter()
        .map(|a| {
            let rc = a.receipt();
            (rc.status, rc.state, rc.id.is_some())
        })
        .collect();
        assert_eq!(
            states,
            [
                (200, "accepted", true),
                (200, "undone", true),
                (409, "too-late", true),
                (409, "refused", false),
                (400, "refused", false),
                (409, "refused", false),
            ]
        );
    }
}
