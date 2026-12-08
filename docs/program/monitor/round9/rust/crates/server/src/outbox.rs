//! `POST /outbox`: an answer, a stop, an undo of a stop or a prompt for a session, queued as one JSON line in
//! `tool/live/outbox.jsonl` for the app to pick up. The checks and the line are today's; what differs: a write that
//! another program blocks for a moment (Windows errors 5, 32 and 33) is tried again, and a write that still fails is
//! answered with 500 and its cause, where today's server ends. With a relay attached to the fences ([`queue_then`],
//! `answer.rs`) an entry is first put to the relay's check (does the session wait, or run, now?); an entry it refuses is
//! not written, and the reply says refused with the reason. An entry written is handed to the relay, and the reply
//! says what the relay did with it ([`Receipt`]: accepted under an id, undone, too late, refused), never more. Without a
//! relay the reply stays today's.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::guard::{Reply, answer, refuse};
use crate::js::{self, Json};

/// The largest body accepted, in UTF-16 code units (today's `body.length > 65536`); a longer body closes the
/// connection without an answer.
pub const LIMIT_UTF16: usize = 65_536;

/// Bytes of a body the HTTP server needs to read at most: three times [`LIMIT_UTF16`] plus one. A UTF-8 character
/// takes at most three bytes per UTF-16 unit, so a body that reaches this many bytes is over the limit whatever it holds.
pub const READ_AT_MOST: usize = 196_609;

const KINDS: [&str; 4] = ["answer", "stop", "undo-stop", "prompt"];
const NEED: &str = "need {kind: answer|stop|undo-stop|prompt, session, text}";

/// Windows errors that mean another program has the file for a moment: access denied, sharing and lock violation.
const HELD_ERRORS: [i32; 3] = [5, 32, 33];
const ATTEMPTS: u32 = 5;
const RETRY_GAP: Duration = Duration::from_millis(40);

/// One entry the page queued, after the body's checks: `kind` is one of answer, stop, undo-stop and prompt; `text` is
/// empty when the body had none.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entry<'a> {
    /// answer, stop, undo-stop or prompt.
    pub kind: &'a str,
    /// The session as the page names it.
    pub session: &'a str,
    /// The answer's or prompt's text.
    pub text: &'a str,
    /// The start of the wait an answer was written for (the page's minute of `wait.from`), when the body gave one.
    pub wait: Option<f64>,
}

/// What the page is told became of its entry: the HTTP status, the relay's id for it (none when it was not queued), its
/// state and, when it was not taken as asked, why. The reply is `{ok, queued, id?, state, reason?}`; `ok` and `queued`
/// are true only for a 2xx status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    /// 200 when taken; 400 for an entry the relay cannot carry; 409 for one that does not fit the session now.
    pub status: u16,
    /// The relay's id of the item (`r<n>`), or of the stop an undo was about.
    pub id: Option<String>,
    /// `saved`, `accepted`, `undone`, `too-late` or `refused`.
    pub state: &'static str,
    /// Why it was not taken as asked.
    pub reason: Option<String>,
}

impl Receipt {
    /// The reply to the page.
    pub fn reply(&self) -> Reply {
        let taken = (200..300).contains(&self.status);
        let mut fields = vec![("ok", Json::Bool(taken)), ("queued", Json::Bool(taken))];
        if let Some(id) = &self.id {
            fields.push(("id", Json::Str(id.clone())));
        }
        fields.push(("state", Json::Str(self.state.to_string())));
        if let Some(why) = &self.reason {
            fields.push(("reason", Json::Str(why.clone())));
        }
        answer(self.status, fields)
    }
}

/// Today's outbox handler: the body's checks, then one appended line `{"t","kind","session","text"}` and
/// `{"ok":true,"queued":true}`.
pub fn queue(outbox: &Path, body: &[u8]) -> Reply {
    let parsed = match parse(body) {
        Ok(p) => p,
        Err(reply) => return reply,
    };
    match write(outbox, parsed.entry()) {
        Ok(()) => answer(
            200,
            vec![("ok", Json::Bool(true)), ("queued", Json::Bool(true))],
        ),
        Err(reply) => reply,
    }
}

/// [`queue`] with a relay: after the body's checks `check` may refuse the entry (it is then not written, and the
/// reply is that refusal); else the line is written and `then` is given the entry and says what became of it. Never
/// called for a refused body; `then` never for a failed write.
pub fn queue_then(
    outbox: &Path,
    body: &[u8],
    check: impl FnOnce(Entry<'_>) -> Option<Receipt>,
    then: impl FnOnce(Entry<'_>) -> Receipt,
) -> Reply {
    let parsed = match parse(body) {
        Ok(p) => p,
        Err(reply) => return reply,
    };
    let entry = parsed.entry();
    if let Some(refused) = check(entry) {
        return refused.reply();
    }
    match write(outbox, entry) {
        Ok(()) => then(entry).reply(),
        Err(reply) => reply,
    }
}

/// A body that passed the checks, owned.
struct Parsed {
    kind: &'static str,
    session: String,
    text: String,
    wait: Option<f64>,
}

impl Parsed {
    fn entry(&self) -> Entry<'_> {
        Entry {
            kind: self.kind,
            session: &self.session,
            text: &self.text,
            wait: self.wait,
        }
    }
}

/// The body's checks, as today's: the entry, or the reply that refuses the body. A `wait` that is not a number is left
/// out (today's server read no such field).
fn parse(body: &[u8]) -> Result<Parsed, Reply> {
    let text = String::from_utf8_lossy(body);
    if js::utf16_len(&text) > LIMIT_UTF16 {
        return Err(Reply::CloseWithoutAnswer);
    }
    let Some(j) = js::parse(&text) else {
        return Err(refuse(400, "not JSON"));
    };
    let (Some(Json::Str(kind)), Some(Json::Str(session))) = (j.get("kind"), j.get("session"))
    else {
        return Err(refuse(400, NEED));
    };
    let Some(kind) = KINDS.into_iter().find(|k| *k == kind.as_str()) else {
        return Err(refuse(400, NEED));
    };
    let said = match j.get("text") {
        None => String::new(),
        Some(Json::Str(s)) => s.clone(),
        Some(_) => return Err(refuse(400, NEED)),
    };
    let wait = match j.get("wait") {
        Some(Json::Num(n)) if n.is_finite() => Some(*n),
        _ => None,
    };
    Ok(Parsed {
        kind,
        session: session.clone(),
        text: said,
        wait,
    })
}

/// Appends the entry's line `{"t","kind","session","text"}`; the reply for a write that failed.
fn write(outbox: &Path, entry: Entry<'_>) -> Result<(), Reply> {
    let line = js::stringify(&Json::Obj(vec![
        ("t".to_string(), Json::Num(now_ms())),
        ("kind".to_string(), Json::Str(entry.kind.to_string())),
        ("session".to_string(), Json::Str(entry.session.to_string())),
        ("text".to_string(), Json::Str(entry.text.to_string())),
    ]));
    append_line(outbox, &line)
        .map_err(|e| refuse(500, &format!("the outbox could not be written: {e}")))
}

/// `Date.now()`.
fn now_ms() -> f64 {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    js::count_to_number(u64::try_from(ms).unwrap_or(u64::MAX))
}

/// Appends `line` and a newline in one write, with the default share mode (FM-23); a write another program blocks is
/// tried again a few times.
pub(crate) fn append_line(path: &Path, line: &str) -> std::io::Result<()> {
    let mut bytes = Vec::with_capacity(line.len().saturating_add(1));
    bytes.extend_from_slice(line.as_bytes());
    bytes.push(b'\n');
    let mut last_held: Option<std::io::Error> = None;
    for _ in 0..ATTEMPTS {
        match OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .and_then(|mut f| f.write_all(&bytes))
        {
            Ok(()) => return Ok(()),
            Err(e) if e.raw_os_error().is_some_and(|c| HELD_ERRORS.contains(&c)) => {
                last_held = Some(e);
                std::thread::sleep(RETRY_GAP);
            }
            Err(e) => return Err(e),
        }
    }
    Err(last_held
        .unwrap_or_else(|| std::io::Error::other("the outbox stayed held by another program")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_outbox(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("server-outbox-unit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok();
        let file = dir.join(name);
        std::fs::remove_file(&file).ok();
        file
    }

    fn status(r: &Reply) -> Option<u16> {
        match r {
            Reply::Answer { status, .. } => Some(*status),
            Reply::CloseWithoutAnswer => None,
        }
    }

    #[test]
    fn a_good_body_is_queued_as_one_line() {
        let file = temp_outbox("good.jsonl");
        let r = queue(
            &file,
            br#"{"kind":"answer","session":"s1","text":"Go on","x":1}"#,
        );
        assert_eq!(status(&r), Some(200));
        let written = std::fs::read_to_string(&file).unwrap_or_default();
        let parsed = written.strip_suffix('\n').and_then(js::parse);
        let fields: Vec<String> = match parsed {
            Some(Json::Obj(f)) => f.into_iter().map(|(k, _)| k).collect(),
            _ => Vec::new(),
        };
        assert_eq!(fields, ["t", "kind", "session", "text"]);
    }

    #[test]
    fn the_limit_is_in_utf16_units() {
        let file = temp_outbox("limit.jsonl");
        let at_limit = vec![b' '; LIMIT_UTF16];
        assert_eq!(status(&queue(&file, &at_limit)), Some(400));
        let over = vec![b' '; LIMIT_UTF16.saturating_add(1)];
        assert_eq!(queue(&file, &over), Reply::CloseWithoutAnswer);
        let euro = "\u{20ac}".repeat(LIMIT_UTF16);
        assert_eq!(status(&queue(&file, euro.as_bytes())), Some(400));
    }

    #[test]
    fn bodies_today_refuses_are_refused() {
        let file = temp_outbox("refused.jsonl");
        for body in [
            "",
            "null",
            "[]",
            "\"answer\"",
            r#"{"kind":"go","session":"s"}"#,
            r#"{"kind":"stop"}"#,
            r#"{"kind":"stop","session":5}"#,
            r#"{"kind":"stop","session":"s","text":null}"#,
            "\u{feff}{\"kind\":\"stop\",\"session\":\"s\"}",
        ] {
            assert_eq!(status(&queue(&file, body.as_bytes())), Some(400), "{body}");
        }
        assert!(!file.exists());
    }
}
