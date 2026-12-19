//! The tail of the hook logs (`<logs>/*.jsonl`), as today's server keeps it: each file's size is remembered; a file
//! that grew is read from the stored offset, only its new bytes; a shorter or re-created file is read again from its
//! first byte; a line is used only once its newline has arrived. Each new line a hook wrote becomes a `hook` event.
//! The tail owns its buffers and is polled by one thread every [`RESCAN_MS`] (FAILURE-MODES.md FM-10).

use std::collections::{BTreeSet, HashMap};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::guard;
use crate::js::{self, Json};

/// How often every log is looked at again, in milliseconds.
pub const RESCAN_MS: u64 = 100;

const LOG_EXT: &str = ".jsonl";
const TENTHS_OF_MINUTE_MS: f64 = 6000.0;

#[derive(Debug, Default)]
struct FileState {
    size: u64,
    created: Option<SystemTime>,
    rest: Vec<u8>,
}

/// The read position of every hook log in one folder.
#[derive(Debug)]
pub struct Tail {
    dir: PathBuf,
    files: HashMap<String, FileState>,
}

impl Tail {
    /// Starts at the end of every log present now: only lines written after the start are events.
    pub fn start(dir: &Path) -> Self {
        let mut files = HashMap::new();
        for name in list_logs(dir) {
            if let Ok(meta) = std::fs::metadata(dir.join(&name)) {
                files.insert(
                    name,
                    FileState {
                        size: meta.len(),
                        created: meta.created().ok(),
                        rest: Vec::new(),
                    },
                );
            }
        }
        Self {
            dir: dir.to_path_buf(),
            files,
        }
    }

    /// How many logs are followed.
    pub fn count(&self) -> usize {
        self.files.len()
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

    /// The new lines of one log. A log that appeared after the start is read from its first byte.
    pub fn check(&mut self, name: &str) -> Vec<Json> {
        let path = self.dir.join(name);
        let Ok(meta) = std::fs::metadata(&path) else {
            return Vec::new();
        };
        let size = meta.len();
        let created = meta.created().ok();
        let st = self
            .files
            .entry(name.to_string())
            .or_insert_with(|| FileState {
                size: 0,
                created,
                rest: Vec::new(),
            });
        let replaced = st.created.is_some() && created.is_some() && st.created != created;
        if size < st.size || replaced {
            st.size = 0;
            st.rest.clear();
            st.created = created;
        }
        if size == st.size {
            return Vec::new();
        }
        let Some(got) = read_range(&path, st.size, size.saturating_sub(st.size)) else {
            return Vec::new();
        };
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
        complete
            .split(|&b| b == b'\n')
            .filter(|l| !l.is_empty())
            .filter_map(|l| js::parse(&String::from_utf8_lossy(l)))
            .filter_map(|o| hook_event(hook, &o))
            .collect()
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

/// `len` bytes from `from`, or fewer when the file is shorter now; `None` when it cannot be opened or read.
fn read_range(path: &Path, from: u64, len: u64) -> Option<Vec<u8>> {
    let mut f = std::fs::File::open(path).ok()?;
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut buf = Vec::new();
    f.take(len).read_to_end(&mut buf).ok()?;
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
        ("part".to_string(), Json::Str(format!("hook:{hook}"))),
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
