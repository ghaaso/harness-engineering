//! What he marked seen, in a file the program owns (R-092, R-096; FAILURE-MODES.md FM-23). A report stays new until he
//! marks it seen or writes again in the project; "Mark as seen" (one session) and "Mark all as seen" are kept here and
//! put into the page's data each time it is served, so a mark shows at once without a new read of the records.
//!
//! - `POST /seen` with `{"session": "<id>"}` or `{"all": true}`: the mark is the time of the request.
//! - The file: `{"all": <ms>, "sessions": {"<id>": <ms>}}`, written beside itself and renamed over it, with a short
//!   retry while another program holds it (FM-23). No file: no mark was made. A file that does not read: the marks are
//!   not known, and so is every new report (`reader::status::after_seen`), never shown as new or as seen.

use std::collections::BTreeMap;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use reader::model::{Known, Place};
use serde_json::{Map, Value};

/// The largest body read.
pub const MAX_BODY: usize = 4_096;
/// The most sessions kept; the oldest marks go first beyond it.
pub const MAX_SESSIONS: usize = 20_000;
/// How a mark's place names its source.
pub const SOURCE: &str = "the record of what you marked seen";
/// Windows errors that mean another program holds the file for a moment: access denied, sharing, lock (FM-23).
const HELD: [i32; 3] = [5, 32, 33];
/// Tries of a rename while the file is held, and the wait between them.
const TRIES: u32 = 5;
const WAIT: Duration = Duration::from_millis(40);

/// One writer at a time: a mark reads the file, adds to it and writes it back.
static WRITING: Mutex<()> = Mutex::new(());

/// The file of marks for a page folder: beside the outbox (`<front>/live/seen.json`).
#[must_use]
pub fn file_of(front: &Path) -> PathBuf {
    front.join("live").join("seen.json")
}

/// The marks he made.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Marks {
    /// "Mark all as seen", its last time (epoch ms).
    pub all: Option<f64>,
    /// "Mark as seen" per session id, its last time.
    pub sessions: BTreeMap<String, f64>,
}

impl Marks {
    /// The time of the latest mark that covers `id`, its own or "all".
    #[must_use]
    pub fn of(&self, id: &str) -> Option<f64> {
        let own = self.sessions.get(id).copied();
        match (own, self.all) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        }
    }

    fn to_value(&self) -> Value {
        let mut o = Map::new();
        if let Some(all) = self.all {
            o.insert("all".to_string(), Value::from(all));
        }
        o.insert(
            "sessions".to_string(),
            Value::Object(
                self.sessions
                    .iter()
                    .map(|(k, v)| (k.clone(), Value::from(*v)))
                    .collect(),
            ),
        );
        Value::Object(o)
    }
}

/// What the file says: no file (no mark made), the marks, or a file that does not read.
#[derive(Debug, Clone, PartialEq)]
pub enum Read {
    NoFile,
    Marks(Marks),
    Unreadable,
}

/// Reads the file of marks (the default share mode: a writer may hold it, FM-23).
#[must_use]
pub fn load(file: &Path) -> Read {
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => return Read::NoFile,
        Err(_) => return Read::Unreadable,
    };
    parse(&text).map_or(Read::Unreadable, Read::Marks)
}

fn finite(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite())
}

fn parse(text: &str) -> Option<Marks> {
    let v: Value = serde_json::from_str(text).ok()?;
    let o = v.as_object()?;
    let all = match o.get("all") {
        None | Some(Value::Null) => None,
        Some(x) => Some(finite(x)?),
    };
    let mut sessions = BTreeMap::new();
    if let Some(s) = o.get("sessions") {
        for (k, t) in s.as_object()? {
            sessions.insert(k.clone(), finite(t)?);
        }
    }
    Some(Marks { all, sessions })
}

/// What a body asks to mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mark {
    Session(String),
    All,
}

/// Reads a `POST /seen` body: `{"session": "<id>"}` (letters, digits and `-`) or `{"all": true}`.
#[must_use]
pub fn mark_of(body: &[u8]) -> Option<Mark> {
    if body.len() > MAX_BODY {
        return None;
    }
    let v: Value = serde_json::from_slice(body).ok()?;
    if v.get("all") == Some(&Value::Bool(true)) {
        return Some(Mark::All);
    }
    let id = v.get("session")?.as_str()?;
    (!id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .then(|| Mark::Session(id.to_string()))
}

/// Records `mark` at `now_ms`. A file that does not read is not overwritten: the marks in it would be lost.
///
/// # Errors
/// `InvalidData` when the file does not read; the file system's error when it cannot be written.
pub fn save(file: &Path, mark: &Mark, now_ms: f64) -> std::io::Result<()> {
    let _one = WRITING
        .lock()
        .map_err(|_| Error::other("a writer of the marks failed"))?;
    let mut marks = match load(file) {
        Read::NoFile => Marks::default(),
        Read::Marks(m) => m,
        Read::Unreadable => {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "the file of marks does not read",
            ));
        }
    };
    match mark {
        Mark::All => marks.all = Some(now_ms),
        Mark::Session(id) => {
            marks.sessions.insert(id.clone(), now_ms);
            while marks.sessions.len() > MAX_SESSIONS {
                let oldest = marks
                    .sessions
                    .iter()
                    .min_by(|a, b| a.1.total_cmp(b.1))
                    .map(|(k, _)| k.clone());
                match oldest {
                    Some(k) => marks.sessions.remove(&k),
                    None => break,
                };
            }
        }
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let fresh = file.with_extension("new");
    std::fs::write(&fresh, marks.to_value().to_string())?;
    rename_held(&fresh, file)
}

/// Renames `from` over `to`, again for a short while when another program holds `to` (FM-23).
fn rename_held(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut left = TRIES;
    loop {
        match std::fs::rename(from, to) {
            Err(e) if left > 1 && e.raw_os_error().is_some_and(|c| HELD.contains(&c)) => {
                left = left.saturating_sub(1);
                std::thread::sleep(WAIT);
            }
            r => return r,
        }
    }
}

/// The page's data with his marks put in (`reader::status::mark_session`): each session's `seen` and its `word`. With
/// no file the text is returned as it is; with a file that does not read, every session's `seen` is not known and so is
/// each new report. Text that is not the page's data is returned as it is.
#[must_use]
pub fn apply(data: &str, marks: &Read) -> String {
    if *marks == Read::NoFile {
        return data.to_string();
    }
    let Ok(mut v) = serde_json::from_str::<Value>(data) else {
        return data.to_string();
    };
    let Some(sessions) = v.get_mut("sessions").and_then(Value::as_array_mut) else {
        return data.to_string();
    };
    for s in sessions.iter_mut().filter_map(Value::as_object_mut) {
        let id = s.get("id").and_then(Value::as_str).unwrap_or_default();
        let seen = match marks {
            Read::NoFile => reader::model::not_sent(),
            Read::Unreadable => Known::not_known(reader::model::Why::SourceAbsent {
                source: reader::model::Source::SeenRecord,
            }),
            Read::Marks(m) => m.of(id).map_or_else(reader::model::not_sent, |t| {
                Known::recorded(
                    t,
                    Place::Read {
                        source: SOURCE.to_string(),
                        at_ms: t,
                    },
                )
            }),
        };
        reader::status::mark_session(s, &seen);
    }
    v.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("seen-test-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).ok();
        d
    }

    fn data() -> String {
        serde_json::json!({"sessions": [
            {"id": "aaaa1111", "name": "a",
             "word": {"how": "worked out", "value": "new report", "rule": "no message from you in the project since"},
             "reports": {"how": "recorded", "value": [{"ms": 100.0, "text": "done"}],
                         "place": {"kind": "session_line", "file": "a.jsonl", "line": 9}}},
            {"id": "bbbb2222", "name": "b",
             "word": {"how": "worked out", "value": "working", "rule": "in a turn"}}
        ]})
        .to_string()
    }

    fn word_of(text: &str, k: usize) -> Value {
        serde_json::from_str::<Value>(text)
            .ok()
            .and_then(|v| v.pointer(&format!("/sessions/{k}/word/value")).cloned())
            .unwrap_or(Value::Null)
    }

    #[test]
    fn a_mark_is_kept_in_the_file_and_ends_new() {
        let d = folder("mark");
        let f = file_of(&d);
        std::fs::remove_file(&f).ok();
        assert_eq!(load(&f), Read::NoFile);
        // no file: the data is served as it is
        assert_eq!(apply(&data(), &load(&f)), data());
        // a mark before the report leaves it new
        assert!(save(&f, &Mark::Session("aaaa1111".to_string()), 50.0).is_ok());
        assert_eq!(word_of(&apply(&data(), &load(&f)), 0), "new report");
        // a mark after it: reported; the other session keeps its word
        assert!(save(&f, &Mark::Session("aaaa1111".to_string()), 150.0).is_ok());
        let out = apply(&data(), &load(&f));
        assert_eq!(word_of(&out, 0), "reported");
        assert_eq!(word_of(&out, 1), "working");
        // mark all
        std::fs::remove_file(&f).ok();
        assert!(save(&f, &Mark::All, 120.0).is_ok());
        let marks = load(&f);
        assert!(matches!(&marks, Read::Marks(m) if m.of("bbbb2222") == Some(120.0)));
        assert_eq!(word_of(&apply(&data(), &marks), 0), "reported");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn a_file_that_does_not_read_gives_not_known_and_is_not_overwritten() {
        let d = folder("bad");
        let f = file_of(&d);
        std::fs::create_dir_all(f.parent().unwrap_or(&d)).ok();
        std::fs::write(&f, "not json").ok();
        let marks = load(&f);
        assert_eq!(marks, Read::Unreadable);
        let out: Value = serde_json::from_str(&apply(&data(), &marks)).unwrap_or(Value::Null);
        assert_eq!(
            out.pointer("/sessions/0/word/how"),
            Some(&Value::from("not known"))
        );
        assert_eq!(
            out.pointer("/sessions/0/seen/why/source"),
            Some(&Value::from("seen_record"))
        );
        // a word that is not "new report" is not touched
        assert_eq!(
            out.pointer("/sessions/1/word/value"),
            Some(&Value::from("working"))
        );
        assert!(save(&f, &Mark::All, 1.0).is_err());
        assert_eq!(
            std::fs::read_to_string(&f).ok().as_deref(),
            Some("not json")
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn a_body_names_one_session_or_all() {
        assert_eq!(
            mark_of(br#"{"session":"ab12-cd"}"#),
            Some(Mark::Session("ab12-cd".to_string()))
        );
        assert_eq!(mark_of(br#"{"all":true}"#), Some(Mark::All));
        assert_eq!(mark_of(br#"{"session":"../x"}"#), None);
        assert_eq!(mark_of(br#"{"all":1}"#), None);
        assert_eq!(mark_of(b"x"), None);
    }

    #[test]
    fn a_file_held_open_by_another_writer_still_reads() {
        let d = folder("held");
        let f = file_of(&d);
        std::fs::remove_file(&f).ok();
        assert!(save(&f, &Mark::All, 7.0).is_ok());
        let held = std::fs::OpenOptions::new().append(true).open(&f);
        assert!(held.is_ok());
        assert!(matches!(load(&f), Read::Marks(m) if m.all == Some(7.0)));
        drop(held);
        std::fs::remove_dir_all(&d).ok();
    }
}
