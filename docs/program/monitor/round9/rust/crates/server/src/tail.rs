//! The tail of the hook logs (`<logs>/*.jsonl`), as today's server keeps it: each file's size is remembered; a file
//! that grew is read from the stored offset, only its new bytes; a shorter or re-created file is read again from its
//! first byte; a line is used only once its newline has arrived. Each new line a hook wrote becomes a `hook` event.
//! The tail owns its buffers and is looked at by one thread when the system reports a change of a log, and every
//! [`RESCAN_MS`] in any case: a report is only a hint, each look re-reads the file's size (FAILURE-MODES.md FM-10).

use std::collections::{BTreeSet, HashMap};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use crate::guard;
use crate::js::{self, Json};

/// How often every log is looked at again whether or not a change was reported, in milliseconds: the bound on a line
/// whose report the system dropped, and on a log folder made after the start.
pub const RESCAN_MS: u64 = 250;

/// How many first bytes of a log are kept to know it again. A log whose first bytes changed was replaced, whatever its
/// size and creation time say: Windows gives a file made again under a name removed moments before that name's old
/// creation time (name tunnelling), so a delete and re-create can look like growth.
const HEAD_BYTES: u64 = 64;

const LOG_EXT: &str = ".jsonl";
const TENTHS_OF_MINUTE_MS: f64 = 6000.0;

#[derive(Debug, Default)]
struct FileState {
    size: u64,
    created: Option<SystemTime>,
    modified: Option<SystemTime>,
    head: Vec<u8>,
    rest: Vec<u8>,
}

/// The read position of every hook log in one folder.
#[derive(Debug)]
pub struct Tail {
    dir: PathBuf,
    files: HashMap<String, FileState>,
    looks: Arc<AtomicU64>,
}

impl Tail {
    /// Starts at the end of every log present now: only lines written after the start are events.
    pub fn start(dir: &Path) -> Self {
        let mut files = HashMap::new();
        for name in list_logs(dir) {
            let path = dir.join(&name);
            if let Ok(meta) = std::fs::metadata(&path) {
                let head = std::fs::File::open(&path)
                    .ok()
                    .and_then(|mut f| read_at(&mut f, 0, HEAD_BYTES.min(meta.len())))
                    .unwrap_or_default();
                files.insert(
                    name,
                    FileState {
                        size: meta.len(),
                        created: meta.created().ok(),
                        modified: meta.modified().ok(),
                        head,
                        rest: Vec::new(),
                    },
                );
            }
        }
        Self {
            dir: dir.to_path_buf(),
            files,
            looks: Arc::default(),
        }
    }

    /// How many logs are followed.
    pub fn count(&self) -> usize {
        self.files.len()
    }

    /// A counter of the looks at a log ([`Tail::check`] calls), shared so a test can read it while the tail runs.
    pub fn looks(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.looks)
    }

    /// Looks at every log, listed now or seen before; the events of the new lines, in the order they were read.
    pub fn check_all(&mut self) -> Vec<Json> {
        let mut names: BTreeSet<String> = list_logs(&self.dir).into_iter().collect();
        names.extend(self.files.keys().cloned());
        names
            .into_iter()
            .flat_map(|name| self.check(&name))
            .collect()
    }

    /// The new lines of one log. A log that appeared after the start is read from its first byte; so is one that is
    /// shorter than the stored offset, has another creation time, or begins with other bytes than before. A look that
    /// finds size and times unchanged opens nothing.
    pub fn check(&mut self, name: &str) -> Vec<Json> {
        self.looks.fetch_add(1, Ordering::Relaxed);
        let path = self.dir.join(name);
        let Ok(meta) = std::fs::metadata(&path) else {
            return Vec::new();
        };
        let size = meta.len();
        let created = meta.created().ok();
        let modified = meta.modified().ok();
        let st = self
            .files
            .entry(name.to_string())
            .or_insert_with(|| FileState {
                created,
                ..FileState::default()
            });
        if size == st.size && created == st.created && modified == st.modified {
            return Vec::new();
        }
        let Ok(mut file) = std::fs::File::open(&path) else {
            return Vec::new();
        };
        let Some(head) = read_at(&mut file, 0, HEAD_BYTES.min(size)) else {
            return Vec::new();
        };
        let recreated = st.created.is_some() && created.is_some() && st.created != created;
        if size < st.size || recreated || !head.starts_with(&st.head) {
            st.size = 0;
            st.rest.clear();
        }
        st.created = created;
        st.modified = modified;
        st.head = head;
        if size == st.size {
            return Vec::new();
        }
        let Some(got) = read_at(&mut file, st.size, size.saturating_sub(st.size)) else {
            return Vec::new();
        };
        // the byte of the file where the kept half line (or else the bytes just read) starts
        let start = st.size.saturating_sub(to_u64(st.rest.len()));
        st.size = st
            .size
            .saturating_add(u64::try_from(got.len()).unwrap_or(u64::MAX));
        st.rest.extend_from_slice(&got);
        let complete = match st.rest.iter().rposition(|&b| b == b'\n') {
            Some(at) => {
                let tail = st.rest.split_off(at.saturating_add(1));
                std::mem::replace(&mut st.rest, tail)
            }
            None => return Vec::new(),
        };
        let hook = name.strip_suffix(LOG_EXT).unwrap_or(name);
        let mut next = start;
        let mut out = Vec::new();
        for l in complete.split(|&b| b == b'\n') {
            let off = next;
            next = next.saturating_add(to_u64(l.len())).saturating_add(1);
            if l.is_empty() {
                continue;
            }
            if let Some(e) = js::parse(&String::from_utf8_lossy(l))
                .and_then(|o| hook_event(hook, &o))
                .map(|e| with_place(e, hook, off))
            {
                out.push(e);
            }
        }
        out
    }
}

fn to_u64(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// A hook event with the line's identity added: `log` (the log's name without `.jsonl`) and `off` (the byte where the
/// line starts in it), the pair the reader gives the same line in the page's data (`reader::hooks::log_lines`). They
/// follow `t` and `ms`, so today's fields keep their order after them: `{t, ms, log, off, session, part, result}`.
fn with_place(e: Json, log: &str, off: u64) -> Json {
    match e {
        Json::Obj(fields) => {
            let (head, rest) = fields.split_at(fields.len().min(2));
            let place = [
                ("log".to_string(), Json::Str(log.to_string())),
                ("off".to_string(), Json::Num(js::count_to_number(off))),
            ];
            Json::Obj(
                head.iter()
                    .cloned()
                    .chain(place)
                    .chain(rest.iter().cloned())
                    .collect(),
            )
        }
        other => other,
    }
}

/// The names of the `.jsonl` files in the folder; none when it cannot be read.
fn list_logs(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(LOG_EXT))
                .collect()
        })
        .unwrap_or_default()
}

/// The name a hook log at `path` is followed by (its file name), when it is a `.jsonl` file.
pub fn log_name(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_string_lossy().into_owned();
    name.ends_with(LOG_EXT).then_some(name)
}

/// `len` bytes of the open file from `from`, or fewer when the file is shorter now; `None` when it cannot be read.
fn read_at(f: &mut std::fs::File, from: u64, len: u64) -> Option<Vec<u8>> {
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut buf = Vec::new();
    f.by_ref().take(len).read_to_end(&mut buf).ok()?;
    Some(buf)
}

/// The `hook` event of one log line, as today: `{t, ms, session, part, result}`; `None` for a line `hookLine` drops
/// or one without a time.
pub fn hook_event(hook: &str, o: &Json) -> Option<Json> {
    let h = guard::hook_line(hook, o)?;
    let t = o.get("t").filter(|v| v.truthy())?;
    let minutes =
        reader::js::round((t.to_number() - reader::js::base_ms()) / TENTHS_OF_MINUTE_MS) / 10.0;
    Some(Json::Obj(vec![
        ("t".to_string(), Json::Num(minutes)),
        ("ms".to_string(), t.clone()),
        ("session".to_string(), Json::Str(h.session)),
        (
            "part".to_string(),
            Json::Str(reader::settings_hooks::part_of(hook)),
        ),
        ("result".to_string(), Json::Str(h.result.to_string())),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("server-tail-{}-{name}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        std::fs::create_dir_all(&d).ok();
        d
    }

    fn append(path: &Path, text: &str) {
        let f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path);
        assert!(f.and_then(|mut f| f.write_all(text.as_bytes())).is_ok());
    }

    fn sessions(events: &[Json]) -> Vec<String> {
        events
            .iter()
            .filter_map(|e| e.get("session").map(Json::to_js_string))
            .collect()
    }

    const LINE_A: &str = "{\"t\":1795000000000,\"session\":\"aaaaaaaa-1\",\"decision\":\"deny\"}\n";
    const LINE_B: &str =
        "{\"t\":1795000060000,\"session\":\"bbbbbbbb-2\",\"decision\":\"allow\"}\n";

    #[test]
    fn tail_starts_at_the_end_and_reads_only_new_lines() {
        let d = folder("end");
        let log = d.join("tier-hook.jsonl");
        append(&log, LINE_A);
        let mut tail = Tail::start(&d);
        assert!(tail.check_all().is_empty());
        append(&log, LINE_B);
        let ev = tail.check_all();
        assert_eq!(sessions(&ev), ["bbbbbbbb"]);
        let e = ev.first().map(js::stringify).unwrap_or_default();
        assert!(
            e.contains("\"part\":\"hook:tier-hook\",\"result\":\"passed\""),
            "{e}"
        );
        assert!(tail.check_all().is_empty());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn tail_waits_for_the_newline_of_a_half_written_line() {
        let d = folder("half");
        let log = d.join("tier-hook.jsonl");
        append(&log, "");
        let mut tail = Tail::start(&d);
        let (front, back) = LINE_A.split_at(20);
        append(&log, front);
        assert!(tail.check_all().is_empty());
        append(&log, back);
        assert_eq!(sessions(&tail.check_all()), ["aaaaaaaa"]);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn tail_reads_a_truncated_log_from_its_first_byte() {
        let d = folder("trunc");
        let log = d.join("plan-gate.jsonl");
        append(&log, LINE_A);
        append(&log, LINE_B);
        let mut tail = Tail::start(&d);
        assert!(std::fs::write(&log, LINE_A).is_ok());
        let ev = tail.check_all();
        assert_eq!(sessions(&ev), ["aaaaaaaa"]);
        assert!(js::stringify(&Json::Arr(ev)).contains("\"result\":\"refused\""));
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn tail_reads_a_log_that_appeared_after_the_start_whole() {
        let d = folder("new");
        let mut tail = Tail::start(&d);
        assert_eq!(tail.count(), 0);
        append(&d.join("record-guard.jsonl"), &format!("{LINE_A}{LINE_B}"));
        assert_eq!(sessions(&tail.check_all()), ["aaaaaaaa", "bbbbbbbb"]);
        assert_eq!(tail.count(), 1);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn tail_skips_bad_lines_and_lines_without_session_or_time() {
        let d = folder("bad");
        let log = d.join("tier-hook.jsonl");
        append(&log, "");
        let mut tail = Tail::start(&d);
        append(
            &log,
            &format!("not json\r\n{{\"t\":5}}\n{{\"session\":\"cccccccc\"}}\n\n{LINE_B}"),
        );
        assert_eq!(sessions(&tail.check_all()), ["bbbbbbbb"]);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn tail_reads_appends_of_one_byte_each_once() {
        let d = folder("bytes");
        let log = d.join("tier-hook.jsonl");
        append(&log, "");
        let mut tail = Tail::start(&d);
        let mut ev = Vec::new();
        for c in format!("{LINE_A}{LINE_B}").chars() {
            append(&log, c.encode_utf8(&mut [0; 4]));
            ev.extend(tail.check_all());
        }
        assert_eq!(sessions(&ev), ["aaaaaaaa", "bbbbbbbb"]);
        std::fs::remove_dir_all(&d).ok();
    }

    /// A log replaced by a rename (written whole under another name, then moved over it) is read again from its first
    /// byte, even when the new file is longer and Windows gives it the old one's creation time (name tunnelling).
    #[test]
    fn tail_reads_a_log_replaced_by_rename_from_its_first_byte() {
        let d = folder("rename");
        let log = d.join("tier-hook.jsonl");
        append(&log, LINE_A);
        let mut tail = Tail::start(&d);
        let tmp = d.join("tier-hook.jsonl.tmp");
        append(&tmp, &format!("{LINE_B}{LINE_A}"));
        assert!(std::fs::rename(&tmp, &log).is_ok());
        assert_eq!(sessions(&tail.check_all()), ["bbbbbbbb", "aaaaaaaa"]);
        std::fs::remove_dir_all(&d).ok();
    }

    /// A log deleted, looked at while absent, and made again under its name is read from its first byte.
    #[test]
    fn tail_reads_a_deleted_and_recreated_log_from_its_first_byte() {
        let d = folder("recreate");
        let log = d.join("tier-hook.jsonl");
        append(&log, LINE_A);
        let mut tail = Tail::start(&d);
        assert!(std::fs::remove_file(&log).is_ok());
        assert!(tail.check_all().is_empty());
        append(&log, &format!("{LINE_B}{LINE_A}"));
        assert_eq!(sessions(&tail.check_all()), ["bbbbbbbb", "aaaaaaaa"]);
        std::fs::remove_dir_all(&d).ok();
    }

    /// The same, with no look between the delete and the new file (the change seen in one look).
    #[test]
    fn tail_reads_a_log_recreated_between_two_looks_from_its_first_byte() {
        let d = folder("recreate-unseen");
        let log = d.join("tier-hook.jsonl");
        append(&log, LINE_A);
        let mut tail = Tail::start(&d);
        assert!(std::fs::remove_file(&log).is_ok());
        append(&log, &format!("{LINE_B}{LINE_A}"));
        assert_eq!(sessions(&tail.check_all()), ["bbbbbbbb", "aaaaaaaa"]);
        std::fs::remove_dir_all(&d).ok();
    }

    /// A hook line is known by (log, offset) alike in the stream and in the page's data: the tail's event for a line and
    /// the reader's hook call for the same line carry the same log name and byte offset, with and without the reader's
    /// cache, past a line that is not JSON and a line half written when the tail first looked.
    #[test]
    fn a_hook_line_carries_its_log_and_offset() {
        let d = folder("place");
        let log = d.join("tier-hook.jsonl");
        append(&log, LINE_A);
        let mut tail = Tail::start(&d);
        append(&log, "not json\n");
        let (front, back) = LINE_B.split_at(20);
        append(&log, front);
        let mut stream = tail.check_all();
        append(&log, &format!("{back}{LINE_A}"));
        stream.extend(tail.check_all());
        let place = |e: &Json| {
            (
                e.get("log").map(Json::to_js_string),
                e.get("off").map(Json::to_number),
            )
        };
        let streamed: Vec<_> = stream.iter().map(place).collect();
        let len = |s: &str| js::count_to_number(to_u64(s.len()));
        let name = Some("tier-hook".to_string());
        let second = len(LINE_A) + 9.0;
        assert_eq!(
            streamed,
            [
                (name.clone(), Some(second)),
                (name, Some(second + len(LINE_B)))
            ]
        );
        let mut diag = reader::error::Diag::default();
        let mut cache = reader::cache::Cache::default();
        for read in [
            reader::hooks::read_hook_logs(&d, &mut diag),
            reader::hooks::read_hook_logs_with(&d, Some(&mut cache), &mut diag),
        ] {
            let read: Vec<_> = read
                .iter()
                .filter(|h| h.off > 0)
                .map(|h| (Some(h.log.clone()), Some(js::count_to_number(h.off))))
                .collect();
            assert_eq!(read, streamed);
        }
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn tail_event_time_is_in_tenths_of_a_minute_from_the_base() {
        let base = reader::js::base_ms();
        let o = Json::Obj(vec![
            ("t".to_string(), Json::Num(base + 90_000.0)),
            ("session".to_string(), Json::Str("dddddddd".to_string())),
            ("error".to_string(), Json::Str("x".to_string())),
        ]);
        let e = hook_event("plan-gate", &o)
            .map(|e| js::stringify(&e))
            .unwrap_or_default();
        assert!(e.starts_with("{\"t\":1.5,\"ms\":"), "{e}");
        assert!(e.ends_with("\"result\":\"failed\"}"), "{e}");
    }
}
