//! The live feed behind the page, as today's server keeps it: the read step (the reader, at most once per
//! [`GAP_MS`], after a change of the session files), the latest page data for `/data.json`, and the events of `/live`
//! (`data` after each read, `hook` for each new hook-log line, `tick` every [`TICK_MS`]). Each part runs on its own
//! thread; the stream's clients are owned by one hub thread and reached through a channel (FAILURE-MODES.md FM-06,
//! FM-14).

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::error::ServeError;
use crate::js::{self, Json};
use crate::tail::{RESCAN_MS, Tail};

/// At most one read step in this many milliseconds.
pub const GAP_MS: u64 = 30_000;
/// A `tick` event to every stream this often.
pub const TICK_MS: u64 = 15_000;
/// How often the session folders are looked at for a changed transcript (today's server is told by the system).
pub const WATCH_MS: u64 = 1_000;
/// How deep below a session folder transcripts are looked for (`<session>/subagents/<agent>.jsonl` is two).
const WATCH_DEPTH: u32 = 4;

/// Writes one line to the program's error stream; false when even that fails.
pub fn log(msg: &str) -> bool {
    writeln!(std::io::stderr().lock(), "live: {msg}").is_ok()
}

/// "Now" in epoch milliseconds: the system's, or a fixed moment that runs on from the start (a fixture's `now`).
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    fixed: Option<(f64, Instant)>,
}

impl Clock {
    /// The system's time.
    pub fn system() -> Self {
        Self { fixed: None }
    }

    /// Starts at `ms` and runs on.
    pub fn fixed(ms: f64) -> Self {
        Self {
            fixed: Some((ms, Instant::now())),
        }
    }

    /// Now, in whole milliseconds since 1970.
    pub fn now_ms(&self) -> f64 {
        match self.fixed {
            Some((ms, start)) => ms + millis(start.elapsed()),
            None => millis(
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default(),
            ),
        }
    }
}

fn millis(d: Duration) -> f64 {
    js::count_to_number(u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// What the requests read: the latest page data and the state the `tick` event tells.
#[derive(Debug, Default)]
pub struct Feed {
    /// The latest page data as JSON text; `None` until the first read has finished.
    pub data: Option<Arc<String>>,
    /// The `made` time of that data; 0 before the first read.
    pub made_ms: f64,
    /// True while a read step runs.
    pub reading: bool,
}

/// The feed, shared by the request threads and the read thread.
pub type Shared = Arc<Mutex<Feed>>;

/// The feed's lock; a thread that died holding it does not stop the others.
pub fn lock(feed: &Mutex<Feed>) -> MutexGuard<'_, Feed> {
    feed.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One server-sent event, as today writes it.
pub fn sse(event: &str, obj: &Json) -> String {
    format!("event: {event}\ndata: {}\n\n", js::stringify(obj))
}

/// The `tick` event's data: `{now, madeMs, reading}`.
pub fn tick(feed: &Mutex<Feed>, clock: &Clock) -> Json {
    let f = lock(feed);
    Json::Obj(vec![
        ("now".to_string(), Json::Num(clock.now_ms())),
        ("madeMs".to_string(), Json::Num(f.made_ms)),
        ("reading".to_string(), Json::Bool(f.reading)),
    ])
}

/// What the hub is told.
#[derive(Debug)]
pub enum HubMsg {
    /// A new `/live` client: the events go to this sender until it is dropped.
    Join(Sender<Arc<str>>),
    /// An event for every client: its name and data.
    Event(&'static str, Json),
}

/// Starts the hub: it owns the clients, sends each event to all of them, and a `tick` every [`TICK_MS`].
///
/// # Errors
/// `ServeError::Thread` when the thread cannot start.
pub fn spawn_hub(
    rx: Receiver<HubMsg>,
    feed: Shared,
    clock: Clock,
) -> Result<JoinHandle<()>, ServeError> {
    let every = Duration::from_millis(TICK_MS);
    spawn("hub", None, move || {
        let mut clients: Vec<Sender<Arc<str>>> = Vec::new();
        let mut next = Instant::now().checked_add(every);
        loop {
            let wait = next.map_or(every, |n| n.saturating_duration_since(Instant::now()));
            let line = match rx.recv_timeout(wait) {
                Ok(HubMsg::Join(tx)) => {
                    clients.push(tx);
                    continue;
                }
                Ok(HubMsg::Event(name, obj)) => sse(name, &obj),
                Err(RecvTimeoutError::Timeout) => {
                    next = Instant::now().checked_add(every);
                    sse("tick", &tick(&feed, &clock))
                }
                Err(RecvTimeoutError::Disconnected) => break,
            };
            let line: Arc<str> = Arc::from(line);
            clients.retain(|c| c.send(Arc::clone(&line)).is_ok());
        }
    })
}

/// Where and how the read step reads.
#[derive(Debug, Clone)]
pub struct ReadPlan {
    /// The home folder (its `.claude/projects`).
    pub home: PathBuf,
    /// The repository.
    pub repo: PathBuf,
    /// The hook logs.
    pub logs: PathBuf,
    /// The session folders read (today's three, those that exist); empty reads none, as today's server.
    pub folders: Vec<PathBuf>,
    /// The clock that gives the read its "now".
    pub clock: Clock,
}

/// A folder name Windows does not allow (`<` and `>`), so it names no folder of the store.
const NO_FOLDER: &str = "<none>";

/// The reader's folder list for the server's folders. The reader reads every folder for an empty list (the checks'
/// reader command); the server reads none when none of its folders exists, so it passes a name no folder has.
pub fn reader_folders(folders: &[PathBuf]) -> Vec<PathBuf> {
    if folders.is_empty() {
        vec![PathBuf::from(NO_FOLDER)]
    } else {
        folders.to_vec()
    }
}

/// Starts the read thread: it reads at once when told, but never sooner than [`GAP_MS`] after the last read; changes
/// told while it waits or reads are folded into the next read.
///
/// # Errors
/// `ServeError::Thread` when the thread cannot start.
pub fn spawn_reader(
    signal: Receiver<()>,
    plan: ReadPlan,
    feed: Shared,
    hub: Sender<HubMsg>,
) -> Result<JoinHandle<()>, ServeError> {
    let gap = Duration::from_millis(GAP_MS);
    spawn("read step", Some(reader::lines::STACK_BYTES), move || {
        let mut last: Option<Instant> = None;
        while signal.recv().is_ok() {
            if let Some(at) = last {
                let wait = gap.saturating_sub(at.elapsed());
                if !wait.is_zero() {
                    std::thread::sleep(wait);
                }
            }
            while signal.try_recv().is_ok() {}
            last = Some(Instant::now());
            read_once(&plan, &feed, &hub);
        }
    })
}

/// One read step: the reader as a library, the result kept as JSON text, a `data` event sent.
fn read_once(plan: &ReadPlan, feed: &Mutex<Feed>, hub: &Sender<HubMsg>) {
    lock(feed).reading = true;
    let t0 = Instant::now();
    let args = reader::Args {
        now: plan.clock.now_ms(),
        home: plan.home.clone(),
        repo: plan.repo.clone(),
        logs: plan.logs.clone(),
        folders: reader_folders(&plan.folders),
    };
    let outcome = std::panic::catch_unwind(|| {
        let mut diag = reader::error::Diag::default();
        let data = reader::read_all(&args, &mut diag);
        (data, diag.skipped)
    });
    let read_ms = millis(t0.elapsed());
    let made = match outcome {
        Ok((Ok(data), skipped)) => match serde_json::to_string(&data) {
            Ok(text) => {
                log(&format!(
                    "read step {read_ms} ms, {} KB, {skipped} lines skipped",
                    text.len().checked_div(1024).unwrap_or_default()
                ));
                let mut f = lock(feed);
                f.data = Some(Arc::new(text));
                f.made_ms = data.made_ms;
                Some(data.made_ms)
            }
            Err(e) => {
                log(&format!("conversion failed: {e}"));
                None
            }
        },
        Ok((Err(e), _)) => {
            log(&format!("the read step stopped: {e}"));
            None
        }
        Err(_) => {
            log("the read step stopped: the reader panicked");
            None
        }
    };
    lock(feed).reading = false;
    if let Some(ms) = made {
        let obj = Json::Obj(vec![("madeMs".to_string(), Json::Num(ms))]);
        if hub.send(HubMsg::Event("data", obj)).is_err() {
            log("the hub has stopped");
        }
    }
}

/// Starts the watch of the session folders: a changed, new or removed `.jsonl` below them tells the read thread.
///
/// # Errors
/// `ServeError::Thread` when the thread cannot start.
pub fn spawn_watcher(
    folders: Vec<PathBuf>,
    signal: Sender<()>,
) -> Result<JoinHandle<()>, ServeError> {
    spawn("watch", None, move || {
        let mut seen = scan(&folders);
        loop {
            std::thread::sleep(Duration::from_millis(WATCH_MS));
            let now = scan(&folders);
            if now != seen {
                seen = now;
                if signal.send(()).is_err() {
                    break;
                }
            }
        }
    })
}

type Seen = HashMap<PathBuf, (u64, Option<SystemTime>)>;

/// Every `.jsonl` below the folders with its size and time.
fn scan(folders: &[PathBuf]) -> Seen {
    let mut seen = HashMap::new();
    for f in folders {
        walk(f, WATCH_DEPTH, &mut seen);
    }
    seen
}

fn walk(dir: &Path, depth: u32, seen: &mut Seen) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.filter_map(Result::ok) {
        let Ok(meta) = e.metadata() else {
            continue;
        };
        let path = e.path();
        if meta.is_dir() {
            if let Some(d) = depth.checked_sub(1) {
                walk(&path, d, seen);
            }
        } else if path.extension().is_some_and(|x| x == "jsonl") {
            seen.insert(path, (meta.len(), meta.modified().ok()));
        }
    }
}

/// How often the logs already followed are looked at for new bytes. Today's server is told by the system within a few
/// milliseconds (C-041); a look at a known log is one `metadata` call, so a short wait costs little.
pub const TAIL_POLL_MS: u64 = 2;

/// The names of the `.jsonl` logs in `dir` now.
fn log_names(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(".jsonl"))
                .collect()
        })
        .unwrap_or_default()
}

/// Starts the tail of the hook logs in `dir`. A hook line goes out on this thread alone, never behind a read (FM-14):
/// every [`TAIL_POLL_MS`] the logs known are looked at; every [`RESCAN_MS`] the folder is listed again for new logs.
/// New lines go to the hub as `hook`.
///
/// # Errors
/// `ServeError::Thread` when the thread cannot start.
pub fn spawn_tail(
    mut tail: Tail,
    dir: PathBuf,
    hub: Sender<HubMsg>,
) -> Result<JoinHandle<()>, ServeError> {
    spawn("tail", None, move || {
        let mut names: Vec<String> = Vec::new();
        let mut listed: Option<Instant> = None;
        loop {
            let mut found =
                if listed.is_none_or(|at| at.elapsed() >= Duration::from_millis(RESCAN_MS)) {
                    listed = Some(Instant::now());
                    let events = tail.check_all();
                    names = log_names(&dir);
                    events
                } else {
                    Vec::new()
                };
            for name in &names {
                found.extend(tail.check(name));
            }
            for e in found {
                if hub.send(HubMsg::Event("hook", e)).is_err() {
                    return;
                }
            }
            std::thread::sleep(Duration::from_millis(TAIL_POLL_MS));
        }
    })
}

fn spawn<F>(what: &'static str, stack: Option<usize>, f: F) -> Result<JoinHandle<()>, ServeError>
where
    F: FnOnce() + Send + 'static,
{
    let b = std::thread::Builder::new().name(what.to_string());
    let b = match stack {
        Some(n) => b.stack_size(n),
        None => b,
    };
    b.spawn(f)
        .map_err(|source| ServeError::Thread { what, source })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_is_written_as_today() {
        let obj = Json::Obj(vec![("madeMs".to_string(), Json::Num(1_795_000_000_000.0))]);
        assert_eq!(
            sse("data", &obj),
            "event: data\ndata: {\"madeMs\":1795000000000}\n\n"
        );
    }

    /// A home whose store holds one other project's session, and a repository with no session folder of its own.
    fn other_project_home() -> PathBuf {
        let d = std::env::temp_dir().join(format!("server-folders-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let project = d
            .join("home")
            .join(".claude")
            .join("projects")
            .join("C--other-project");
        std::fs::create_dir_all(&project).ok();
        std::fs::create_dir_all(d.join("repo").join(".claude").join("logs")).ok();
        let line = "{\"type\":\"user\",\"sessionId\":\"s1\",\"uuid\":\"u1\",\"cwd\":\"C:\\\\other\\\\project\",\
                    \"timestamp\":\"2026-11-18T10:00:00.000Z\",\"message\":{\"role\":\"user\",\"content\":\"hello\"}}\n\
                    {\"type\":\"assistant\",\"sessionId\":\"s1\",\"uuid\":\"u2\",\"timestamp\":\"2026-11-18T10:01:00.000Z\",\
                    \"message\":{\"id\":\"m1\",\"role\":\"assistant\",\"content\":[{\"type\":\"tool_use\",\"id\":\"c1\",\
                    \"name\":\"Bash\",\"input\":{\"command\":\"ls\"}}],\"usage\":{\"input_tokens\":10,\"output_tokens\":5}}}\n";
        std::fs::write(project.join("s1.jsonl"), line).ok();
        d
    }

    fn sessions_read(d: &Path, folders: Vec<PathBuf>) -> Option<usize> {
        let args = reader::Args {
            now: 1_795_000_000_000.0,
            home: d.join("home"),
            repo: d.join("repo"),
            logs: d.join("repo").join(".claude").join("logs"),
            folders,
        };
        let mut diag = reader::error::Diag::default();
        reader::read_all(&args, &mut diag)
            .ok()
            .map(|data| data.sessions.len())
    }

    #[test]
    fn no_session_folder_reads_no_session() {
        let d = other_project_home();
        let repo = d.join("repo").to_string_lossy().into_owned();
        let home = d.join("home").to_string_lossy().into_owned();
        let folders = crate::app::session_folders(&repo, &home);
        assert!(folders.is_empty());
        assert_eq!(sessions_read(&d, Vec::new()), Some(1));
        assert_eq!(sessions_read(&d, reader_folders(&folders)), Some(0));
        let own = vec![PathBuf::from("C--other-project")];
        assert_eq!(reader_folders(&own), own);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn a_fixed_clock_starts_at_its_moment_and_runs_on() {
        let c = Clock::fixed(1000.0);
        let a = c.now_ms();
        assert!((1000.0..2000.0).contains(&a));
        assert!(Clock::system().now_ms() > 1.7e12);
    }

    #[test]
    fn the_first_tick_tells_no_data_yet() {
        let feed: Shared = Arc::default();
        let t = js::stringify(&tick(&feed, &Clock::fixed(5.0)));
        assert!(t.ends_with(",\"madeMs\":0,\"reading\":false}"), "{t}");
    }

    /// C-041 (a): a hook line reaches the hub's listener within a few milliseconds, not a poll interval.
    #[test]
    fn a_hook_line_reaches_the_hub_at_once() {
        let d = std::env::temp_dir().join(format!("server-tail-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        std::fs::create_dir_all(&d).ok();
        let log = d.join("tier.jsonl");
        std::fs::write(&log, "").ok();
        let (tx, rx) = std::sync::mpsc::channel();
        let started = spawn_tail(Tail::start(&d), d.clone(), tx);
        assert!(started.is_ok());
        let mut took = Vec::new();
        for k in 0..12 {
            std::thread::sleep(Duration::from_millis(37));
            let line = format!(
                "{{\"t\":{},\"session\":\"abcdef0123\",\"decision\":\"allow\"}}
",
                1_795_000_000_000_u64 + k
            );
            let at = Instant::now();
            let wrote = std::fs::OpenOptions::new()
                .append(true)
                .open(&log)
                .and_then(|mut f| f.write_all(line.as_bytes()));
            assert!(wrote.is_ok());
            let got = rx.recv_timeout(Duration::from_secs(2));
            assert!(matches!(got, Ok(HubMsg::Event("hook", _))), "{got:?}");
            took.push(at.elapsed());
        }
        took.sort();
        let median = took.get(took.len() / 2).copied().unwrap_or_default();
        assert!(median < Duration::from_millis(15), "median {median:?}");
        std::fs::remove_dir_all(&d).ok();
    }
}
