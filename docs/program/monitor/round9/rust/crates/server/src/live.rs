//! The live feed behind the page, as today's server keeps it: the read step (the reader, at most once per
//! [`GAP_MS`], after a change of the session files), the latest page data for `/data.json`, and the events of `/live`
//! (`data` after each read, `hook` for each new hook-log line, `tick` every [`TICK_MS`]). Each part runs on its own
//! thread; the stream's clients are owned by one hub thread and reached through a channel (FAILURE-MODES.md FM-06,
//! FM-14).

use std::collections::{BTreeSet, HashMap};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use notify::{RecommendedWatcher, RecursiveMode, Watcher};

use crate::error::ServeError;
use crate::js::{self, Json};
use crate::tail::{self, RESCAN_MS, Tail};

/// At most one read step in this many milliseconds.
pub const GAP_MS: u64 = 30_000;
/// A `tick` event to every stream this often.
pub const TICK_MS: u64 = 15_000;
/// How often the session folders are walked for a changed transcript the system did not report. A report tells the
/// read thread at once; the walk only catches a report the system dropped (FAILURE-MODES.md FM-10), so it is rare.
pub const WALK_MS: u64 = 10_000;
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

/// Starts the watch of the session folders: a changed, new or removed `.jsonl` below them tells the read thread. The
/// system reports such a change at once (the watch is made before this returns); every [`WALK_MS`] the folders are
/// walked too, for a report the system dropped, and a folder not watched yet (made after the start) is watched.
///
/// # Errors
/// `ServeError::Thread` when the thread cannot start.
pub fn spawn_watcher(
    folders: Vec<PathBuf>,
    signal: Sender<()>,
) -> Result<JoinHandle<()>, ServeError> {
    let (tx, rx) = mpsc::channel();
    let mut watch = FolderWatch::new(&tx);
    watch.arm(&folders);
    let every = Duration::from_millis(WALK_MS);
    spawn("watch", None, move || {
        let mut seen = scan(&folders);
        loop {
            let changed = match rx.recv_timeout(every) {
                Ok(()) => {
                    while rx.try_recv().is_ok() {}
                    true
                }
                Err(RecvTimeoutError::Timeout) => {
                    watch.arm(&folders);
                    let now = scan(&folders);
                    let changed = now != seen;
                    seen = now;
                    changed
                }
                Err(RecvTimeoutError::Disconnected) => break,
            };
            if changed && signal.send(()).is_err() {
                break;
            }
        }
    })
}

/// The system's change reports for the session folders, each watched with everything below it.
struct FolderWatch {
    tx: Sender<()>,
    watcher: Option<RecommendedWatcher>,
    armed: Vec<PathBuf>,
}

impl FolderWatch {
    fn new(tx: &Sender<()>) -> Self {
        Self {
            tx: tx.clone(),
            watcher: None,
            armed: Vec::new(),
        }
    }

    /// Watches every folder that exists and is not watched yet. A watched folder that is gone is let go (the system
    /// ends its watch), so it is watched again when it comes back.
    fn arm(&mut self, folders: &[PathBuf]) {
        if self.watcher.is_none() {
            let tx = self.tx.clone();
            self.watcher =
                notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
                    let wanted = match res {
                        Ok(ev) => {
                            ev.need_rescan()
                                || ev
                                    .paths
                                    .iter()
                                    .any(|p| p.extension().is_some_and(|x| x == "jsonl"))
                        }
                        Err(_) => true,
                    };
                    if wanted {
                        tx.send(()).ok();
                    }
                })
                .ok();
            self.armed.clear();
        }
        let Some(w) = self.watcher.as_mut() else {
            return;
        };
        self.armed.retain(|f| {
            let there = f.is_dir();
            if !there {
                w.unwatch(f).ok();
            }
            there
        });
        for f in folders {
            if !self.armed.contains(f) && w.watch(f, RecursiveMode::Recursive).is_ok() {
                self.armed.push(f.clone());
            }
        }
    }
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

/// What the change reports of the logs folder tell the tail thread.
#[derive(Debug)]
enum Hint {
    /// This log was reported changed.
    Log(String),
    /// The watch failed or lost reports: look at every log and watch again.
    Lost,
}

/// Watches the logs folder (not below it) and turns the system's reports into hints; `None` when it cannot be watched
/// now (for one, while it does not exist).
fn watch_logs(dir: &Path, hints: &Sender<Hint>) -> Option<RecommendedWatcher> {
    let tx = hints.clone();
    let mut w = notify::recommended_watcher(move |res: notify::Result<notify::Event>| match res {
        Ok(ev) if !ev.need_rescan() => {
            for name in ev.paths.iter().filter_map(|p| tail::log_name(p)) {
                tx.send(Hint::Log(name)).ok();
            }
        }
        Ok(_) | Err(_) => {
            tx.send(Hint::Lost).ok();
        }
    })
    .ok()?;
    w.watch(dir, RecursiveMode::NonRecursive).ok()?;
    Some(w)
}

/// Whether the tail uses the system's change reports. `Dropped` stands for a system that drops every report: only
/// the look every [`RESCAN_MS`] finds the lines (FM-10's dropped events).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reports {
    Used,
    #[cfg(test)]
    Dropped,
}

/// Starts the tail of the hook logs in `dir`. A hook line goes out on this thread alone, never behind a read (FM-14).
/// The system's change reports are hints: a reported log is looked at at once, from its stored offset; every
/// [`RESCAN_MS`] every log is looked at in any case and the folder listed again, for a report the system dropped or a
/// folder made after the start (FM-10). At rest nothing else is looked at. New lines go to the hub as `hook`.
///
/// # Errors
/// `ServeError::Thread` when the thread cannot start.
pub fn spawn_tail(
    tail: Tail,
    dir: PathBuf,
    hub: Sender<HubMsg>,
) -> Result<JoinHandle<()>, ServeError> {
    follow(tail, dir, hub, Reports::Used)
}

fn follow(
    mut tail: Tail,
    dir: PathBuf,
    hub: Sender<HubMsg>,
    reports: Reports,
) -> Result<JoinHandle<()>, ServeError> {
    let (tx, rx) = mpsc::channel();
    let mut watch = (reports == Reports::Used)
        .then(|| watch_logs(&dir, &tx))
        .flatten();
    let every = Duration::from_millis(RESCAN_MS);
    spawn("tail", None, move || {
        let mut next = Instant::now().checked_add(every);
        loop {
            let wait = next.map_or(every, |n| n.saturating_duration_since(Instant::now()));
            let found: Vec<Json> = match rx.recv_timeout(wait) {
                Ok(first) => {
                    let mut names = BTreeSet::new();
                    for hint in std::iter::once(first).chain(rx.try_iter()) {
                        match hint {
                            Hint::Log(name) => {
                                names.insert(name);
                            }
                            Hint::Lost => {
                                watch = None;
                                next = Some(Instant::now());
                            }
                        }
                    }
                    names.iter().flat_map(|n| tail.check(n)).collect()
                }
                Err(RecvTimeoutError::Timeout) => {
                    next = Instant::now().checked_add(every);
                    if reports == Reports::Used {
                        if !dir.is_dir() {
                            watch = None;
                        } else if watch.is_none() {
                            watch = watch_logs(&dir, &tx);
                        }
                    }
                    tail.check_all()
                }
                Err(RecvTimeoutError::Disconnected) => return,
            };
            for e in found {
                if hub.send(HubMsg::Event("hook", e)).is_err() {
                    return;
                }
            }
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

    fn fresh(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("server-live-{}-{name}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        std::fs::create_dir_all(&d).ok();
        d
    }

    fn append(path: &Path, text: &str) -> Instant {
        let at = Instant::now();
        let wrote = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .and_then(|mut f| f.write_all(text.as_bytes()));
        assert!(wrote.is_ok(), "{wrote:?}");
        at
    }

    fn hook_line(k: u64) -> String {
        format!(
            "{{\"t\":{},\"session\":\"abcdef0123\",\"decision\":\"allow\"}}\n",
            1_795_000_000_000_u64.saturating_add(k)
        )
    }

    /// The standing "rest" test: with nothing written, the tail looks at each log at most once per [`RESCAN_MS`].
    #[test]
    fn an_idle_tail_does_not_poll_each_log() {
        let d = fresh("idle");
        for n in ["tier-hook", "plan-gate", "fanout-gate"] {
            append(&d.join(format!("{n}.jsonl")), "");
        }
        let tail = Tail::start(&d);
        let looks = tail.looks();
        let (tx, _rx) = std::sync::mpsc::channel();
        assert!(spawn_tail(tail, d.clone(), tx).is_ok());
        let before = looks.load(std::sync::atomic::Ordering::Relaxed);
        std::thread::sleep(Duration::from_secs(1));
        let calls = looks
            .load(std::sync::atomic::Ordering::Relaxed)
            .saturating_sub(before);
        let most = (1000 / RESCAN_MS).saturating_mul(3);
        assert!(
            calls <= most,
            "{calls} looks in 1 s at rest, at most {most}"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    /// C-041 (a): every one of 12 hook lines reaches the hub within 20 ms of its append, and none twice.
    #[test]
    fn a_hook_line_arrives_within_20_ms() {
        let d = fresh("twenty");
        let log = d.join("tier-hook.jsonl");
        append(&log, "");
        let (tx, rx) = std::sync::mpsc::channel();
        assert!(spawn_tail(Tail::start(&d), d.clone(), tx).is_ok());
        let mut worst = Duration::ZERO;
        for k in 0..12 {
            std::thread::sleep(Duration::from_millis(37));
            let at = append(&log, &hook_line(k));
            let got = rx.recv_timeout(Duration::from_secs(2));
            worst = worst.max(at.elapsed());
            assert!(matches!(got, Ok(HubMsg::Event("hook", _))), "{got:?}");
        }
        let again = rx.recv_timeout(Duration::from_millis(RESCAN_MS.saturating_mul(2)));
        assert!(again.is_err(), "a line came twice: {again:?}");
        assert!(worst <= Duration::from_millis(20), "worst {worst:?}");
        std::fs::remove_dir_all(&d).ok();
    }

    fn sessions_within(rx: &Receiver<HubMsg>, wait: Duration) -> Vec<String> {
        let mut got = Vec::new();
        while let Ok(HubMsg::Event(_, e)) = rx.recv_timeout(wait) {
            got.extend(e.get("session").map(Json::to_js_string));
        }
        got
    }

    const LINE_A: &str = "{\"t\":1795000000000,\"session\":\"aaaaaaaa-1\",\"decision\":\"deny\"}\n";
    const LINE_B: &str =
        "{\"t\":1795000060000,\"session\":\"bbbbbbbb-2\",\"decision\":\"allow\"}\n";

    /// FM-10, events dropped on purpose: with no report used, the look every [`RESCAN_MS`] alone brings every line of a
    /// half-written pair and of a log made after the start, each once.
    #[test]
    fn tail_finds_every_line_once_when_every_report_is_dropped() {
        let d = fresh("dropped");
        let log = d.join("tier-hook.jsonl");
        append(&log, "");
        let (tx, rx) = std::sync::mpsc::channel();
        assert!(follow(Tail::start(&d), d.clone(), tx, Reports::Dropped).is_ok());
        let (front, back) = LINE_A.split_at(20);
        append(&log, front);
        std::thread::sleep(Duration::from_millis(RESCAN_MS.saturating_add(50)));
        append(&log, &format!("{back}{LINE_B}"));
        append(&d.join("plan-gate.jsonl"), LINE_A);
        let wait = Duration::from_millis(RESCAN_MS.saturating_mul(3));
        let mut got = sessions_within(&rx, wait);
        got.sort();
        assert_eq!(got, ["aaaaaaaa", "aaaaaaaa", "bbbbbbbb"]);
        std::fs::remove_dir_all(&d).ok();
    }

    /// FM-10 through the reports: a log deleted and made again under its name, with a longer text, is read whole and
    /// no line comes twice.
    #[test]
    fn tail_follows_a_deleted_and_recreated_log_through_the_reports() {
        let d = fresh("recreate");
        let log = d.join("tier-hook.jsonl");
        append(&log, "");
        let (tx, rx) = std::sync::mpsc::channel();
        assert!(spawn_tail(Tail::start(&d), d.clone(), tx).is_ok());
        append(&log, LINE_A);
        let first = sessions_within(&rx, Duration::from_millis(100));
        assert!(std::fs::remove_file(&log).is_ok());
        append(&log, &format!("{LINE_B}{LINE_A}"));
        let wait = Duration::from_millis(RESCAN_MS.saturating_mul(3));
        let all: Vec<String> = first
            .into_iter()
            .chain(sessions_within(&rx, wait))
            .collect();
        assert_eq!(all, ["aaaaaaaa", "bbbbbbbb", "aaaaaaaa"]);
        std::fs::remove_dir_all(&d).ok();
    }

    /// C-042: a line appended to a helper's transcript two folders below a session folder tells the read thread
    /// within 100 ms.
    #[test]
    fn a_transcript_append_signals_the_reader_within_100_ms() {
        let d = fresh("watch");
        let project = d.join("C--some-project");
        let helpers = project.join("s1").join("subagents");
        std::fs::create_dir_all(&helpers).ok();
        let transcript = helpers.join("agent-1.jsonl");
        append(&transcript, "{}\n");
        let (tx, rx) = std::sync::mpsc::channel();
        assert!(spawn_watcher(vec![project], tx).is_ok());
        std::thread::sleep(Duration::from_millis(50));
        while rx.try_recv().is_ok() {}
        let at = append(&transcript, "{}\n");
        let got = rx.recv_timeout(Duration::from_millis(100));
        assert!(got.is_ok(), "no signal {:?} after the append", at.elapsed());
        std::fs::remove_dir_all(&d).ok();
    }
}
