//! The live feed behind the page, as today's server keeps it: the read step (the reader, at most once per
//! [`GAP_MS`], after a change of the session files or the app's records, and at the next status deadline), the latest
//! page data for `/data.json` with each session's status now for the relay's checks, and the events of `/live` (`data`
//! after each read, `hook` for each new hook-log line, `receipt` for what became of an answer or a stop the page sent,
//! `tick` every [`TICK_MS`]). Each part runs on its own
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
/// How deep below a watched folder files are looked for: from the store, `<project>/<session>/subagents/<agent>.jsonl`
/// is four folders down; an app record is at most three below its record folder.
const WATCH_DEPTH: u32 = 5;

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
    /// Each session of that data as it is now, by its key (`answer::session_key` of its id): what the relay checks an
    /// answer or a stop against. Empty before the first read.
    pub sessions: HashMap<String, SessionNow>,
    /// The bytes of session files, hook logs and transcripts' ends the reads since the start parsed (`reader::cache`):
    /// with the cache kept between starts, a start on an unchanged store parses none.
    pub parsed: u64,
}

/// A session as the latest read found it: what an answer or a stop from the page must fit.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SessionNow {
    /// Its status word now; `None` when the read does not know it.
    pub status: Option<reader::model::Status>,
    /// The start of its latest wait for him (the page's minute, `waits[k][0]`); `None` when it has none.
    pub wait_from: Option<f64>,
}

/// The sessions of a read by key; of two sessions whose ids share a key, the first is kept (the page names a session by
/// that key alone, so the relay could not tell them apart either).
pub fn sessions_now(sessions: &[reader::model::Session]) -> HashMap<String, SessionNow> {
    let mut out = HashMap::new();
    for s in sessions {
        let Some(key) = crate::answer::session_key(&s.id) else {
            continue;
        };
        let status = match &s.status {
            reader::model::Known::Recorded { value, .. }
            | reader::model::Known::WorkedOut { value, .. } => Some(*value),
            reader::model::Known::NotKnown { .. } => None,
        };
        let wait_from = s.waits.iter().map(|w| w.0).max_by(|a, b| a.total_cmp(b));
        out.entry(key).or_insert(SessionNow { status, wait_from });
    }
    out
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
    /// The project folders read, by name; empty reads every project folder of the store as it is at each read, those
    /// made after the start included.
    pub folders: Vec<PathBuf>,
    /// The clock that gives the read its "now".
    pub clock: Clock,
    /// At most one read in this many milliseconds ([`GAP_MS`] in the program).
    pub gap_ms: u64,
    /// The first read after the start reads this many of the newest session files, then twice as many each time,
    /// sending the data after each batch, until every file is read ([`FIRST_BATCH`] in the program).
    pub first_batch: usize,
    /// Where the read cache is kept between starts (`reader::cache::cache_file_of` the home folder); `None` keeps it
    /// only while the program runs.
    pub cache_file: Option<PathBuf>,
}

/// The first batch of the first read: the newest this many session files.
pub const FIRST_BATCH: usize = 64;
/// The read cache is written to its file after a whole read at most this often.
pub const SAVE_MS: u64 = 300_000;
/// The longest wait for a status deadline; a later one is waited for again from there.
const LONGEST_WAIT_MS: f64 = 3_600_000.0;

/// What one read step gave the read thread.
#[derive(Debug, Clone, Copy)]
struct ReadOut {
    /// Every session file of the store was read.
    whole: bool,
    /// The next status deadline (epoch ms on the plan's clock).
    next_deadline: Option<f64>,
}

/// Starts the read thread: it reads at once when told, and at the next status deadline (a time at which a status word
/// changes with nothing written), but never sooner than the plan's gap after the last read; changes told while it
/// waits or reads are folded into the next read. It keeps the read cache (`reader::cache`): each read parses only what
/// was added since the last, and the cache is loaded from its file at the start and written back after whole reads, so
/// a start parses in full only the files changed since the last run. The first read goes newest session files first,
/// in batches, with the data sent after each batch; its `scope` says how much is read until it is whole.
///
/// # Errors
/// `ServeError::Thread` when the thread cannot start.
pub fn spawn_reader(
    signal: Receiver<()>,
    plan: ReadPlan,
    feed: Shared,
    hub: Sender<HubMsg>,
) -> Result<JoinHandle<()>, ServeError> {
    let gap = Duration::from_millis(plan.gap_ms);
    spawn("read step", Some(reader::lines::STACK_BYTES), move || {
        let mut cache = load_cache(plan.cache_file.as_deref());
        let mut saved: Option<Instant> = None;
        let mut last: Option<Instant> = None;
        let mut deadline: Option<f64> = None;
        let mut first = true;
        loop {
            let told = match deadline {
                Some(at) => {
                    let wait = wait_for(at - plan.clock.now_ms());
                    match signal.recv_timeout(wait) {
                        Ok(()) => true,
                        Err(RecvTimeoutError::Timeout) => plan.clock.now_ms() >= at,
                        Err(RecvTimeoutError::Disconnected) => break,
                    }
                }
                None => signal.recv().is_ok(),
            };
            if deadline.is_none() && !told {
                break;
            }
            if !told {
                continue;
            }
            if let Some(at) = last {
                let wait = gap.saturating_sub(at.elapsed());
                if !wait.is_zero() {
                    std::thread::sleep(wait);
                }
            }
            while signal.try_recv().is_ok() {}
            last = Some(Instant::now());
            let out = if first {
                first = false;
                read_in_batches(&plan, &feed, &hub, &mut cache)
            } else {
                read_once(&plan, &feed, &hub, &mut cache, None)
            };
            deadline = out.and_then(|o| o.next_deadline);
            if out.is_some_and(|o| o.whole)
                && saved.is_none_or(|s| s.elapsed().as_millis() >= u128::from(SAVE_MS))
            {
                save_cache(&cache, plan.cache_file.as_deref());
                saved = Some(Instant::now());
            }
        }
    })
}

/// How long to wait for a deadline `ms` milliseconds ahead: none when it has passed, at most [`LONGEST_WAIT_MS`].
fn wait_for(ms: f64) -> Duration {
    Duration::try_from_secs_f64(ms.clamp(0.0, LONGEST_WAIT_MS) / 1000.0).unwrap_or(Duration::ZERO)
}

/// The cache kept by the last run, or an empty one (a cache of another build, or none, is not used: the read is whole).
fn load_cache(file: Option<&Path>) -> reader::cache::Cache {
    let Some(file) = file else {
        return reader::cache::Cache::default();
    };
    let mut diag = reader::error::Diag::default();
    let cache = reader::cache::Cache::load(file, &mut diag);
    for n in &diag.notes {
        log(n);
    }
    cache
}

fn save_cache(cache: &reader::cache::Cache, file: Option<&Path>) {
    if let Some(file) = file
        && let Err(e) = cache.save(file)
    {
        log(&format!("the read cache was not kept: {e}"));
    }
}

/// The first read: the newest [`ReadPlan::first_batch`] session files, then twice as many each time until every file
/// is read, each batch's data sent at once. With the cache each file is parsed once over the batches.
fn read_in_batches(
    plan: &ReadPlan,
    feed: &Mutex<Feed>,
    hub: &Sender<HubMsg>,
    cache: &mut reader::cache::Cache,
) -> Option<ReadOut> {
    let mut newest = plan.first_batch.max(1);
    loop {
        let out = read_once(plan, feed, hub, cache, Some(newest))?;
        if out.whole {
            return Some(out);
        }
        newest = newest.saturating_mul(2);
    }
}

/// One read step: the reader as a library with the cache (the newest `newest` session files only, or all), the result
/// kept as JSON text, a `data` event sent. `None` when the read failed (the cache is then let go: a reader that
/// stopped half way may have left it part done).
fn read_once(
    plan: &ReadPlan,
    feed: &Mutex<Feed>,
    hub: &Sender<HubMsg>,
    cache: &mut reader::cache::Cache,
    newest: Option<usize>,
) -> Option<ReadOut> {
    lock(feed).reading = true;
    let t0 = Instant::now();
    let args = reader::Args {
        now: plan.clock.now_ms(),
        home: plan.home.clone(),
        repo: plan.repo.clone(),
        logs: plan.logs.clone(),
        folders: plan.folders.clone(),
    };
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut diag = reader::error::Diag::default();
        let data = reader::read_newest_cached(&args, cache, newest, &mut diag);
        let parsed = cache.stats().bytes_parsed.saturating_add(cache.ask_bytes());
        (data, diag.skipped, parsed)
    }));
    let read_ms = millis(t0.elapsed());
    let made = match outcome {
        Ok((Ok(data), skipped, parsed)) => match serde_json::to_string(&data) {
            Ok(text) => {
                let s = &data.scope;
                log(&format!(
                    "read step {read_ms} ms, {} KB, {skipped} lines skipped, {} of {} session files, {parsed} bytes parsed",
                    text.len().checked_div(1024).unwrap_or_default(),
                    s.files_read,
                    s.files
                ));
                let now = sessions_now(&data.sessions);
                let mut f = lock(feed);
                f.data = Some(Arc::new(text));
                f.made_ms = data.made_ms;
                f.sessions = now;
                f.parsed = f.parsed.saturating_add(parsed);
                Some((
                    data.made_ms,
                    ReadOut {
                        whole: s.whole,
                        next_deadline: data.next_deadline_ms,
                    },
                ))
            }
            Err(e) => {
                log(&format!("conversion failed: {e}"));
                None
            }
        },
        Ok((Err(e), _, _)) => {
            log(&format!("the read step stopped: {e}"));
            None
        }
        Err(_) => {
            log("the read step stopped: the reader panicked");
            *cache = reader::cache::Cache::default();
            None
        }
    };
    lock(feed).reading = false;
    let (ms, out) = made?;
    let obj = Json::Obj(vec![("madeMs".to_string(), Json::Num(ms))]);
    if hub.send(HubMsg::Event("data", obj)).is_err() {
        log("the hub has stopped");
    }
    Some(out)
}

/// What the watch looks at: the store of sessions (`reader::store_of`, every project folder in it, those made
/// after the start included) and the desktop app's record folders, both found the way Claude Code and the app place them
/// for any user. The roots are listed again at each walk, so a record folder made after the start is watched.
#[derive(Debug, Clone)]
pub struct WatchPlan {
    /// The store of sessions.
    pub store: PathBuf,
    /// The user's local application data (`reader::app_data_of`): the app's records are under it.
    pub app_data: PathBuf,
}

impl WatchPlan {
    /// The plan for the user whose home folder is `home`.
    pub fn of_home(home: &Path) -> Self {
        Self {
            store: reader::store_of(home),
            app_data: reader::app_data_of(home),
        }
    }

    /// The folders watched now: the store and every record folder that exists.
    fn roots(&self) -> Vec<PathBuf> {
        std::iter::once(self.store.clone())
            .chain(reader::app_records::record_folders(&self.app_data))
            .collect()
    }
}

/// Whether a changed file is one a read reads: a session or helper transcript (`.jsonl`), a helper's meta file or an
/// app record (`.json`).
fn read_by_the_reader(p: &Path) -> bool {
    p.extension().is_some_and(|x| x == "jsonl" || x == "json")
}

/// Starts the watch of the store and the app's records: a changed, new or removed transcript, helper meta file or app
/// record below them tells the read thread (an archive flag set in the app alone included). The system reports such a
/// change at once (the watch is made before this returns); every [`WALK_MS`] the folders are walked too, for a report
/// the system dropped, and a folder not watched yet (the store or a record folder made after the start) is watched.
///
/// # Errors
/// `ServeError::Thread` when the thread cannot start.
pub fn spawn_watcher(plan: WatchPlan, signal: Sender<()>) -> Result<JoinHandle<()>, ServeError> {
    let (tx, rx) = mpsc::channel();
    let mut watch = FolderWatch::new(&tx);
    watch.arm(&plan.roots());
    let every = Duration::from_millis(WALK_MS);
    spawn("watch", None, move || {
        let mut seen = scan(&plan.roots());
        loop {
            let changed = match rx.recv_timeout(every) {
                Ok(()) => {
                    while rx.try_recv().is_ok() {}
                    true
                }
                Err(RecvTimeoutError::Timeout) => {
                    let roots = plan.roots();
                    watch.arm(&roots);
                    let now = scan(&roots);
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

/// The system's change reports for the watched folders, each watched with everything below it.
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
                            ev.need_rescan() || ev.paths.iter().any(|p| read_by_the_reader(p))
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

/// Every file a read reads below the folders, with its size and time.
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
        } else if read_by_the_reader(&path) {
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

    /// "Now" of the tests' reads: 18 November 2026, about 11:06 UTC.
    const NOW: f64 = 1_795_000_000_000.0;

    /// A session of two lines dated that morning (a message from him and a call), written to `<project>/<sid>.jsonl`.
    fn write_session(project: &Path, sid: &str) {
        std::fs::create_dir_all(project).ok();
        let a = serde_json::json!({"type": "user", "sessionId": sid, "cwd": "/srv/work", "timestamp":
            "2026-11-18T10:00:00.000Z", "message": {"role": "user", "content": "hello"}});
        let b = serde_json::json!({"type": "assistant", "sessionId": sid, "timestamp": "2026-11-18T10:01:00.000Z",
            "message": {"id": format!("m-{sid}"), "role": "assistant", "content": [{"type": "tool_use",
            "id": format!("c-{sid}"), "name": "Bash", "input": {"command": "ls"}}],
            "usage": {"input_tokens": 10, "output_tokens": 5}}});
        std::fs::write(project.join(format!("{sid}.jsonl")), format!("{a}\n{b}\n")).ok();
    }

    /// The read plan of a made-up home, as the program makes it, with a short gap between reads and no cache file.
    fn plan_of(home: &Path, gap_ms: u64, first_batch: usize) -> ReadPlan {
        let repo = home.join("work").join("repo");
        ReadPlan {
            home: home.to_path_buf(),
            logs: repo.join(".claude").join("logs"),
            repo,
            folders: Vec::new(),
            clock: Clock::fixed(NOW),
            gap_ms,
            first_batch,
            cache_file: None,
        }
    }

    /// Waits up to `wait` for the next `data` event.
    fn next_data(rx: &Receiver<HubMsg>, wait: Duration) -> bool {
        let Some(end) = Instant::now().checked_add(wait) else {
            return false;
        };
        loop {
            match rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
                Ok(HubMsg::Event("data", _)) => return true,
                Ok(_) => {}
                Err(_) => return false,
            }
        }
    }

    /// The ids of the sessions in the feed's latest data, sorted.
    fn feed_sessions(feed: &Shared) -> Vec<String> {
        let text = lock(feed).data.clone();
        let data: serde_json::Value = text
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        let mut ids: Vec<String> = data
            .get("sessions")
            .and_then(|s| s.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|s| s.get("id").and_then(|i| i.as_str()).map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        ids.sort();
        ids
    }

    /// A read thread and a watch on a made-up home, told to read once at the start, as the program starts them.
    fn start(plan: ReadPlan) -> (Shared, Receiver<HubMsg>) {
        let feed: Shared = Arc::default();
        let (hub_tx, hub_rx) = mpsc::channel();
        let (sig_tx, sig_rx) = mpsc::channel();
        let watch = WatchPlan::of_home(&plan.home);
        assert!(spawn_reader(sig_rx, plan, Arc::clone(&feed), hub_tx).is_ok());
        assert!(spawn_watcher(watch, sig_tx.clone()).is_ok());
        assert!(sig_tx.send(()).is_ok());
        (feed, hub_rx)
    }

    /// Three projects whose names have nothing to do with the repository: the program's folders are all three, and its
    /// read holds the sessions of all three.
    #[test]
    fn session_folders_with_three_unrelated_projects_reads_all_three() {
        let d = fresh("three");
        let home = d.join("someone");
        let store = home.join(".claude").join("projects");
        for (project, sid) in [
            ("-home-sam-shop", "a1a1a1a1-1"),
            ("D--clients-api", "b2b2b2b2-2"),
            ("C--notes", "c3c3c3c3-3"),
        ] {
            write_session(&store.join(project), sid);
        }
        let mut folders = crate::app::session_folders(&home.to_string_lossy());
        folders.sort();
        assert_eq!(
            folders,
            [
                store.join("-home-sam-shop"),
                store.join("C--notes"),
                store.join("D--clients-api")
            ]
        );
        let (feed, rx) = start(plan_of(&home, 100, FIRST_BATCH));
        assert!(next_data(&rx, Duration::from_secs(5)), "no data");
        assert_eq!(feed_sessions(&feed), ["a1a1a1a1", "b2b2b2b2", "c3c3c3c3"]);
        std::fs::remove_dir_all(&d).ok();
    }

    /// A project folder made after the start is watched and read: its session is in the data within 3 s.
    #[test]
    fn a_project_folder_created_after_start_is_read() {
        let d = fresh("later");
        let home = d.join("home");
        let store = home.join(".claude").join("projects");
        std::fs::create_dir_all(&store).ok();
        let (feed, rx) = start(plan_of(&home, 100, FIRST_BATCH));
        assert!(next_data(&rx, Duration::from_secs(5)), "no first data");
        assert!(feed_sessions(&feed).is_empty());
        write_session(&store.join("C--new-project"), "d4d4d4d4-4");
        let at = Instant::now();
        let mut ids = Vec::new();
        while at.elapsed() < Duration::from_secs(3) && ids.is_empty() {
            if next_data(&rx, Duration::from_secs(3).saturating_sub(at.elapsed())) {
                ids = feed_sessions(&feed);
            }
        }
        assert_eq!(ids, ["d4d4d4d4"], "after {:?}", at.elapsed());
        std::fs::remove_dir_all(&d).ok();
    }

    /// The desktop app's record of a session changed alone (archived in the app, no transcript written) starts a read.
    #[test]
    fn an_archive_only_record_change_triggers_a_read() {
        let d = fresh("archive");
        let home = d.join("home");
        write_session(
            &home.join(".claude").join("projects").join("C--p"),
            "e5e5e5e5-5",
        );
        let records = reader::app_data_of(&home)
            .join("Claude-Data")
            .join("profile-1")
            .join("claude-code-sessions")
            .join("org")
            .join("account");
        std::fs::create_dir_all(&records).ok();
        let record = records.join("local_1.json");
        let body = |archived: bool| {
            serde_json::json!({"sessionId": "local_1", "cliSessionId": "e5e5e5e5-5", "isArchived": archived})
                .to_string()
        };
        std::fs::write(&record, body(false)).ok();
        let (_feed, rx) = start(plan_of(&home, 100, FIRST_BATCH));
        assert!(next_data(&rx, Duration::from_secs(5)), "no first data");
        std::thread::sleep(Duration::from_millis(200));
        while rx.try_recv().is_ok() {}
        std::fs::write(&record, body(true)).ok();
        assert!(
            next_data(&rx, Duration::from_secs(3)),
            "no read after the record changed"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    /// The first read goes in batches of the newest files: five sessions with a first batch of two give three data
    /// events (two, four, then all five files), the last whole.
    #[test]
    fn the_first_read_sends_data_after_each_batch_until_whole() {
        let d = fresh("batches");
        let home = d.join("home");
        let store = home.join(".claude").join("projects");
        for k in 0..5 {
            write_session(
                &store.join(format!("C--p{k}")),
                &format!("f{k}f{k}f{k}f{k}-{k}"),
            );
        }
        let (feed, rx) = start(plan_of(&home, 10_000, 2));
        let mut events = 0_u32;
        while next_data(&rx, Duration::from_secs(5)) {
            events = events.saturating_add(1);
            if events == 3 {
                break;
            }
        }
        assert_eq!(events, 3);
        let text = lock(&feed).data.clone().unwrap_or_default();
        assert!(
            text.contains("\"filesRead\":5,\"files\":5,\"whole\":true"),
            "{text}"
        );
        assert_eq!(feed_sessions(&feed).len(), 5);
        std::fs::remove_dir_all(&d).ok();
    }

    /// The feed's data once a read has covered the whole store (`scope.whole`), waited for up to 10 s.
    fn whole_data(feed: &Shared, rx: &Receiver<HubMsg>) -> Option<serde_json::Value> {
        let at = Instant::now();
        while at.elapsed() < Duration::from_secs(10) {
            if !next_data(rx, Duration::from_secs(10).saturating_sub(at.elapsed())) {
                return None;
            }
            let text = lock(feed).data.clone()?;
            let data: serde_json::Value = serde_json::from_str(&text).ok()?;
            if data.pointer("/scope/whole") == Some(&serde_json::Value::Bool(true)) {
                return Some(data);
            }
        }
        None
    }

    /// The data without what tells when it was made (the two starts' clocks run on from their own start).
    /// Also without each reader's read place stamped with that same moment (`Place::Read { at_ms: made }`, the time of
    /// this start's own read, as `madeMs` is); a read place of any other time stays.
    fn without_times(mut data: serde_json::Value) -> serde_json::Value {
        let made = data.get("madeMs").and_then(serde_json::Value::as_f64);
        if let Some(o) = data.as_object_mut() {
            o.remove("madeMs");
            o.remove("generated");
        }
        if let Some(made) = made {
            drop_read_times(&mut data, made);
        }
        data
    }

    fn drop_read_times(v: &mut serde_json::Value, made: f64) {
        match v {
            serde_json::Value::Object(o) => {
                let read_now = o.get("kind").and_then(serde_json::Value::as_str) == Some("read")
                    && o.get("at_ms").and_then(serde_json::Value::as_f64) == Some(made);
                if read_now {
                    o.remove("at_ms");
                }
                o.values_mut().for_each(|x| drop_read_times(x, made));
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(|x| drop_read_times(x, made)),
            _ => {}
        }
    }

    /// A second start on an unchanged store, the read cache kept in its file by the first, parses no byte of a
    /// transcript or hook log again (counted by the feed) and gives the first start's data.
    #[test]
    fn a_second_start_on_an_unchanged_store_parses_no_transcript_again() {
        let d = fresh("restart");
        let home = d.join("home");
        let store = home.join(".claude").join("projects");
        for k in 0..5 {
            write_session(
                &store.join(format!("C--r{k}")),
                &format!("a{k}a{k}a{k}a{k}-{k}"),
            );
        }
        let file = d.join("cache").join(reader::cache::CACHE_FILE);
        let plan = || ReadPlan {
            cache_file: Some(file.clone()),
            ..plan_of(&home, 10_000, 2)
        };
        let (feed, rx) = start(plan());
        let first = whole_data(&feed, &rx);
        assert!(first.is_some(), "no whole data at the first start");
        let at = Instant::now();
        while !file.exists() && at.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(file.exists(), "the cache was not kept in its file");
        assert!(lock(&feed).parsed > 0, "the first start parses the store");
        let (feed, rx) = start(plan());
        let second = whole_data(&feed, &rx);
        assert!(second.is_some(), "no whole data at the second start");
        assert_eq!(
            lock(&feed).parsed,
            0,
            "bytes parsed again at the second start"
        );
        assert_eq!(second.map(without_times), first.map(without_times));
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
        let project = d.join(".claude").join("projects").join("C--some-project");
        let helpers = project.join("s1").join("subagents");
        std::fs::create_dir_all(&helpers).ok();
        let transcript = helpers.join("agent-1.jsonl");
        append(&transcript, "{}\n");
        let (tx, rx) = std::sync::mpsc::channel();
        assert!(spawn_watcher(WatchPlan::of_home(&d), tx).is_ok());
        std::thread::sleep(Duration::from_millis(50));
        while rx.try_recv().is_ok() {}
        let at = append(&transcript, "{}\n");
        let got = rx.recv_timeout(Duration::from_millis(100));
        assert!(got.is_ok(), "no signal {:?} after the append", at.elapsed());
        std::fs::remove_dir_all(&d).ok();
    }
}
