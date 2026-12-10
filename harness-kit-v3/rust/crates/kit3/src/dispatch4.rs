//! Test step 4's dispatcher (design part 5, "Ledger and dispatcher": a program outside the sessions that holds the
//! state of the work, uses every free slot, moves ownership and watches for stalls; rules 10–14).
//!
//! The engine: `p` session slots and a pool of check slots (`4-check-pool`); one event loop owns all state, and each
//! session or heavy command runs in its own thread and reports on one channel. A running piece of work has a stop flag
//! (rule 12: "the first to pass is kept and the others are stopped"). Every session of a run spends from one token
//! cap, shared live (`4-cap-shared`). The rule functions (10, 11, 12 and the early-start switch) are pure, so the
//! self-test can hold them to the design's words.

use crate::config::Config;
use crate::session::{self, Opts, Out};
use crate::util::{Res, now, write};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader, Write as _};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

// ---------------------------------------------------------------------------------------------------------------
// The shared cap, the stop flag, and a session run under both.
// ---------------------------------------------------------------------------------------------------------------

/// One token cap for every session of a run, spent live from each stream (`4-cap-shared`). Hard: a session is ended at
/// the first line that takes the run past it, so the overshoot is at most one API call per running session.
#[derive(Debug, Clone)]
pub(crate) struct SharedCap {
    pub(crate) limit: u64,
    spent: Arc<AtomicU64>,
}

impl SharedCap {
    pub(crate) fn new(limit: u64, spent: u64) -> Self {
        Self { limit, spent: Arc::new(AtomicU64::new(spent)) }
    }

    pub(crate) fn spent(&self) -> u64 {
        self.spent.load(Ordering::SeqCst)
    }

    pub(crate) fn over(&self) -> bool {
        self.spent() > self.limit
    }

    fn add(&self, n: u64) {
        if self.spent.try_update(Ordering::SeqCst, Ordering::SeqCst, |s| Some(s.saturating_add(n))).is_err() {}
    }
}

/// A running piece of work's stop flag, set by the dispatcher.
#[derive(Debug, Clone, Default)]
pub(crate) struct Halt(Arc<AtomicBool>);

impl Halt {
    pub(crate) fn set(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub(crate) fn is_set(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Why a session was ended from outside: the dispatcher stopped it.
pub(crate) const STOPPED: &str = "stopped by the dispatcher";

/// A session as [`session::run`], under the shared cap and the stop flag.
pub(crate) fn run_shared(cfg: &Config, o: &Opts, cap: &SharedCap, halt: &Halt) -> Res<Out> {
    let prog = cfg.s("claude")?;
    run_prog_shared(&prog, &session::argv(cfg, o), o, cap, halt)
}

/// [`run_shared`] with the program given (tests pass a stand-in). The same loop as [`session::run_prog`], with the
/// cap shared and the stop flag read at every turn of the loop.
pub(crate) fn run_prog_shared(prog: &str, args: &[String], o: &Opts, cap: &SharedCap, halt: &Halt) -> Res<Out> {
    let t = now();
    if cap.over() || halt.is_set() {
        let why = if halt.is_set() { STOPPED } else { "token cap" };
        return Ok(Out { t_spawn: t, t_exit: t, stopped: Some(why.to_owned()), ..Out::default() });
    }
    if let Some(d) = o.stream.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let mut saved = std::fs::File::create(o.stream).map_err(|e| format!("{}: {e}", o.stream.display()))?;
    let err_file = std::fs::File::create(o.stream.with_extension("err")).map_err(|e| e.to_string())?;
    let mut c = Command::new(prog);
    c.args(args)
        .current_dir(o.cwd)
        .env_clear()
        .envs(session::env())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::from(err_file));
    kit_queue::sys::prepare(&mut c);
    let mut out = Out { t_spawn: now(), ..Out::default() };
    let mut child = c.spawn().map_err(|e| format!("{prog}: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(o.prompt.as_bytes()).map_err(|e| e.to_string())?;
    }
    let stdout = child.stdout.take().ok_or("no standard output")?;
    let (tx, rx) = mpsc::channel::<(u64, String)>();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send((now(), line)).is_err() {
                break;
            }
        }
    });
    let mut counted = 0u64;
    loop {
        match rx.recv_timeout(Duration::from_millis(250)) {
            Ok((t, line)) => {
                writeln!(saved, "{t}\t{line}").map_err(|e| e.to_string())?;
                out.t_first_line.get_or_insert(t);
                if let Ok(v) = serde_json::from_str::<Value>(&line) {
                    session::take(&mut out, t, &v);
                }
                let used = out.usage().sum();
                cap.add(used.saturating_sub(counted));
                counted = counted.max(used);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        let why = if now() > o.deadline {
            Some("watchdog")
        } else if o.stop_after_calls.is_some_and(|n| out.calls.len() >= n) {
            Some("stopped from outside")
        } else if halt.is_set() {
            Some(STOPPED)
        } else if cap.over() {
            Some("token cap")
        } else {
            None
        };
        if let Some(w) = why {
            kit_queue::sys::kill_tree(&mut child);
            out.stopped = Some(w.to_owned());
            break;
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    reader.join().map_err(|_| "the stream reader stopped".to_owned())?;
    out.exit_code = status.code();
    out.t_exit = now();
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------
// The engine.
// ---------------------------------------------------------------------------------------------------------------

/// Which kind of slot a piece of work takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slot {
    /// A model session.
    Session,
    /// A heavy command (a check).
    Check,
}

impl Slot {
    const fn name(self) -> &'static str {
        match self {
            Self::Session => "session",
            Self::Check => "check",
        }
    }
}

/// What a piece of work does, in its own thread; it reads its stop flag and gives a result.
pub(crate) type Job = Box<dyn FnOnce(&Halt) -> Value + Send>;

/// A piece of work to start.
pub(crate) struct Work {
    /// Unique within the run.
    pub(crate) id: String,
    pub(crate) slot: Slot,
    /// Why it started: a ready place, or one of rule 11's idle uses, or planning, checking, landing.
    pub(crate) why: String,
    /// The place (or box, or site) it is for; may be empty.
    pub(crate) place: String,
    pub(crate) job: Job,
}

/// What the policy asks of the engine: work to start, running work to stop.
#[derive(Default)]
pub(crate) struct Ctl {
    starts: Vec<Work>,
    stops: Vec<String>,
}

impl Ctl {
    pub(crate) fn start(&mut self, w: Work) {
        self.starts.push(w);
    }

    pub(crate) fn stop(&mut self, id: &str) {
        self.stops.push(id.to_owned());
    }

    /// What was asked to start so far: (id, slot, why, place). For self-tests of a policy.
    pub(crate) fn started(&self) -> Vec<(String, Slot, String, String)> {
        self.starts.iter().map(|w| (w.id.clone(), w.slot, w.why.clone(), w.place.clone())).collect()
    }
}

/// What the policy sees when it is asked for work.
#[derive(Debug, Clone, Default)]
pub(crate) struct Free {
    pub(crate) sessions: usize,
    pub(crate) checks: usize,
    /// Running work: (id, slot, why, place).
    pub(crate) running: Vec<(String, Slot, String, String)>,
}

/// The state of the work: it decides what starts (rules 10–14) and takes every result.
pub(crate) trait Policy {
    /// Asked after every event, again and again until it starts nothing more.
    fn next(&mut self, free: &Free, ctl: &mut Ctl);
    /// A piece of work ended with `result`.
    fn done(&mut self, id: &str, result: Value, ctl: &mut Ctl);
    /// The run is over: running work is stopped and its results still reach [`Policy::done`].
    fn over(&self) -> bool;
}

struct Running {
    slot: Slot,
    why: String,
    place: String,
    t0: u64,
    halt: Halt,
    handle: std::thread::JoinHandle<()>,
}

fn free_of(running: &BTreeMap<String, Running>, sessions: usize, checks: usize) -> Free {
    let used = |s: Slot| running.values().filter(|r| r.slot == s).count();
    Free {
        sessions: sessions.saturating_sub(used(Slot::Session)),
        checks: checks.saturating_sub(used(Slot::Check)),
        running: running.iter().map(|(id, r)| (id.clone(), r.slot, r.why.clone(), r.place.clone())).collect(),
    }
}

fn apply(ctl: Ctl, running: &mut BTreeMap<String, Running>, sessions: usize, checks: usize, tx: &mpsc::Sender<(String, Value)>) -> Res<()> {
    for id in &ctl.stops {
        if let Some(r) = running.get(id) {
            r.halt.set();
        }
    }
    for w in ctl.starts {
        let free = free_of(running, sessions, checks);
        let room = match w.slot {
            Slot::Session => free.sessions,
            Slot::Check => free.checks,
        };
        if room == 0 {
            return Err(format!("the policy started `{}` with no free {} slot", w.id, w.slot.name()));
        }
        if running.contains_key(&w.id) {
            return Err(format!("the policy started `{}` twice", w.id));
        }
        let halt = Halt::default();
        let (h, tx, id, job) = (halt.clone(), tx.clone(), w.id.clone(), w.job);
        let handle = std::thread::spawn(move || {
            let v = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&h)))
                .unwrap_or_else(|_| json!({"error": "the work's thread stopped (a panic)"}));
            if tx.send((id, v)).is_err() {}
        });
        running.insert(w.id, Running { slot: w.slot, why: w.why, place: w.place, t0: now(), halt, handle });
    }
    Ok(())
}

fn row(id: &str, r: Running, v: &Value) -> Res<Value> {
    let stopped = r.halt.is_set();
    r.handle.join().map_err(|_| format!("the thread of `{id}` could not be joined"))?;
    let t1 = now();
    Ok(json!({"id": id, "slot": r.slot.name(), "why": r.why, "place": r.place, "t_start": r.t0, "t_end": t1,
        "ms": t1.saturating_sub(r.t0), "stopped": stopped, "error": v.get("error")}))
}

/// Runs `policy` on `sessions` session slots and `checks` check slots until it is over; gives one row per piece of
/// work, in the order they ended (the timeline). A policy that starts nothing while nothing runs, and is not over, is
/// stuck: an error, never a silent end.
pub(crate) fn drive(policy: &mut dyn Policy, sessions: usize, checks: usize) -> Res<Vec<Value>> {
    let (tx, rx) = mpsc::channel::<(String, Value)>();
    let mut running: BTreeMap<String, Running> = BTreeMap::new();
    let mut rows = Vec::new();
    loop {
        loop {
            let mut ctl = Ctl::default();
            policy.next(&free_of(&running, sessions, checks), &mut ctl);
            let started = !ctl.starts.is_empty();
            apply(ctl, &mut running, sessions, checks, &tx)?;
            if !started {
                break;
            }
        }
        if running.is_empty() {
            if policy.over() {
                return Ok(rows);
            }
            return Err("the dispatcher is stuck: nothing runs and the policy starts nothing".to_owned());
        }
        let (id, v) = rx.recv().map_err(|e| e.to_string())?;
        if let Some(r) = running.remove(&id) {
            rows.push(row(&id, r, &v)?);
        }
        let mut ctl = Ctl::default();
        policy.done(&id, v, &mut ctl);
        apply(ctl, &mut running, sessions, checks, &tx)?;
        if policy.over() {
            for r in running.values() {
                r.halt.set();
            }
            while !running.is_empty() {
                let (id, v) = rx.recv().map_err(|e| e.to_string())?;
                if let Some(r) = running.remove(&id) {
                    rows.push(row(&id, r, &v)?);
                }
                policy.done(&id, v, &mut Ctl::default());
            }
            return Ok(rows);
        }
    }
}

/// The widest moment and the busy time of `slot` in a timeline: (most at once, busy milliseconds, span milliseconds).
pub(crate) fn widths(rows: &[Value], slot: &str) -> (u64, u64, u64) {
    let mut ev: Vec<(u64, i8)> = Vec::new();
    let (mut busy, mut t0, mut t1) = (0u64, u64::MAX, 0u64);
    for r in rows.iter().filter(|r| r.get("slot").and_then(Value::as_str) == Some(slot)) {
        let (Some(s), Some(e)) = (r.get("t_start").and_then(Value::as_u64), r.get("t_end").and_then(Value::as_u64)) else { continue };
        ev.push((s, 1));
        ev.push((e, -1));
        busy = busy.saturating_add(e.saturating_sub(s));
        t0 = t0.min(s);
        t1 = t1.max(e);
    }
    ev.sort_by_key(|&(t, d)| (t, d));
    let (mut now_w, mut most) = (0u64, 0u64);
    for (_, d) in ev {
        now_w = if d > 0 { now_w.saturating_add(1) } else { now_w.saturating_sub(1) };
        most = most.max(now_w);
    }
    (most, busy, t1.saturating_sub(t0.min(t1)))
}

// ---------------------------------------------------------------------------------------------------------------
// The rules, as pure functions.
// ---------------------------------------------------------------------------------------------------------------

/// A site's state, for rule 10.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SiteNow {
    /// Loaded, and nothing it read has changed since.
    Fresh,
    /// Its loader is running, for this many milliseconds so far.
    Loading(u64),
    /// Loaded, but something it read changed since (rule 2: load again after landings).
    Stale,
    /// Never loaded.
    Unloaded,
}

/// How a ready place starts (rule 10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Start {
    /// A worker copied from the site's loaded prefix.
    Fork,
    /// Wait for the site's loader under way, then fork.
    AwaitLoad,
    /// Load the site (again), then fork.
    Load,
    /// A worker with no loaded prefix, which reads for itself.
    Cold,
}

/// Rates measured on the job (or kept by memory from earlier jobs), in milliseconds: a load, a forked worker's
/// attempt, a cold worker's attempt.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Rates {
    pub(crate) load: Option<u64>,
    pub(crate) fork: Option<u64>,
    pub(crate) cold: Option<u64>,
}

/// Rule 10, "a ready place goes where it finishes soonest, counting what must still be read". The site's way is
/// costed from the rates (a fresh fork: one attempt; a load under way: what is left of a load, then a fork; a stale or
/// unloaded site: a load, then a fork) and set against a cold start. While a way's rate is not known, the site's way
/// is kept, in the order step 1 measured (`4-rule10`).
pub(crate) fn soonest(site: SiteNow, r: &Rates) -> Start {
    let (way, cost) = match site {
        SiteNow::Fresh => (Start::Fork, r.fork),
        SiteNow::Loading(spent) => (Start::AwaitLoad, r.load.map(|l| l.saturating_sub(spent)).zip(r.fork).map(|(a, b)| a.saturating_add(b))),
        SiteNow::Stale | SiteNow::Unloaded => (Start::Load, r.load.zip(r.fork).map(|(a, b)| a.saturating_add(b))),
    };
    match (cost, r.cold) {
        (Some(c), Some(cold)) if cold < c => Start::Cold,
        _ => way,
    }
}

/// Rule 11's idle uses, in the design's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Idle {
    /// A second attempt on a place of the longest remaining chain.
    Second(String),
    /// A dependent started on its expected result.
    Early(String),
    /// Loading a site ahead.
    Load(String),
    /// A lens.
    Lens(String),
}

/// Candidates for rule 11, each list in its own order of preference.
#[derive(Debug, Clone, Default)]
pub(crate) struct IdleCandidates {
    pub(crate) second: Vec<String>,
    pub(crate) early: Vec<String>,
    pub(crate) load: Vec<String>,
    pub(crate) lens: Vec<String>,
}

/// The width to aim for: the job's work over its longest chain, from the places known (rule 11), at least 1.
pub(crate) fn aim(work: u64, longest: u64) -> usize {
    let w = work.div_ceil(longest.max(1)).max(1);
    usize::try_from(w).unwrap_or(usize::MAX)
}

/// Rule 11, "idle slots go to second attempts on the longest chain, then early starts, then loading, then lenses".
/// "Nothing in excess may take a slot that ready work could use": idle uses take only the slots left after the ready
/// places, and only while the work in use stays under the width to aim for (`4-rule11`).
pub(crate) fn idle(free: usize, ready: usize, in_use: usize, width: usize, c: &IdleCandidates) -> Vec<Idle> {
    let left = free.saturating_sub(ready);
    let room = width.saturating_sub(in_use.saturating_add(ready.min(free)));
    let n = left.min(room);
    c.second
        .iter()
        .map(|x| Idle::Second(x.clone()))
        .chain(c.early.iter().map(|x| Idle::Early(x.clone())))
        .chain(c.load.iter().map(|x| Idle::Load(x.clone())))
        .chain(c.lens.iter().map(|x| Idle::Lens(x.clone())))
        .take(n)
        .collect()
}

/// Rule 12, attempts in excess: "only when three things hold together: the step is inherited by others or lies on the
/// longest remaining chain; a check that runs is its selector, made before the attempts and from the target; slots
/// are idle". Never a third (`4-rule12`: one attempt in excess per place).
pub(crate) const fn excess_ok(inherited_or_longest: bool, selector_runs: bool, slots_idle: bool, attempts_running: usize) -> bool {
    inherited_or_longest && selector_runs && slots_idle && attempts_running == 1
}

/// Early starts on an expected result: "switched off by its own measured discard share" (`4-early`: off once more
/// than half of at least 4 were thrown away).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Early {
    pub(crate) started: u64,
    pub(crate) thrown: u64,
}

impl Early {
    pub(crate) const fn on(&self) -> bool {
        self.started < 4 || self.thrown.saturating_mul(2) <= self.started
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The self-test (4-S3): the engine and the rules on fake work.
// ---------------------------------------------------------------------------------------------------------------

/// Waits `ms`, reading the stop flag; false when stopped.
pub(crate) fn nap(ms: u64, halt: &Halt) -> bool {
    let t = now();
    while now().saturating_sub(t) < ms {
        if halt.is_set() {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

/// Fake work of `ms` that says whether it ran to the end.
fn fake(ms: u64, tag: &str) -> Job {
    let tag = tag.to_owned();
    Box::new(move |h: &Halt| {
        let whole = nap(ms, h);
        json!({"tag": tag, "whole": whole})
    })
}

/// Scenario: ready places on fewer slots than places; ready work only.
struct Wide {
    ready: Vec<String>,
    left: usize,
}

impl Policy for Wide {
    fn next(&mut self, free: &Free, ctl: &mut Ctl) {
        for _ in 0..free.sessions {
            let Some(p) = self.ready.pop() else { break };
            ctl.start(Work { id: p.clone(), slot: Slot::Session, why: "ready".into(), place: p.clone(), job: fake(80, &p) });
        }
    }

    fn done(&mut self, _id: &str, _v: Value, _ctl: &mut Ctl) {
        self.left = self.left.saturating_sub(1);
    }

    fn over(&self) -> bool {
        self.left == 0
    }
}

/// Scenario: rule 11 on ready places and candidates of every idle kind; the start order is kept.
struct IdleOrder {
    ready: Vec<String>,
    cands: IdleCandidates,
    width: usize,
    order: Vec<String>,
    left: usize,
    asked: bool,
}

impl IdleOrder {
    fn new(ready: Vec<String>, cands: IdleCandidates, width: usize) -> Self {
        Self { ready, cands, width, order: Vec::new(), left: 0, asked: false }
    }
}

impl Policy for IdleOrder {
    fn next(&mut self, free: &Free, ctl: &mut Ctl) {
        if self.asked {
            return;
        }
        self.asked = true;
        let ready = std::mem::take(&mut self.ready);
        let uses = idle(free.sessions, ready.len(), free.running.len(), self.width, &self.cands);
        for p in ready.iter().take(free.sessions) {
            self.order.push(format!("ready {p}"));
            ctl.start(Work { id: p.clone(), slot: Slot::Session, why: "ready".into(), place: p.clone(), job: fake(40, p) });
        }
        for u in uses {
            let (why, x) = match u {
                Idle::Second(x) => ("second attempt", x),
                Idle::Early(x) => ("early start", x),
                Idle::Load(x) => ("loading ahead", x),
                Idle::Lens(x) => ("lens", x),
            };
            self.order.push(format!("{why} {x}"));
            ctl.start(Work { id: format!("{why}:{x}"), slot: Slot::Session, why: why.into(), place: x.clone(), job: fake(40, &x) });
        }
        self.left = self.order.len();
    }

    fn done(&mut self, _id: &str, _v: Value, _ctl: &mut Ctl) {
        self.left = self.left.saturating_sub(1);
    }

    fn over(&self) -> bool {
        self.asked && self.left == 0
    }
}

/// Scenario: rule 12 on a place on the longest chain with a selector; the slow first attempt is stopped when the
/// second passes.
#[derive(Default)]
struct Excess {
    started: bool,
    kept: Option<String>,
    stopped_whole: Option<bool>,
    ends: usize,
}

impl Policy for Excess {
    fn next(&mut self, free: &Free, ctl: &mut Ctl) {
        if self.started {
            return;
        }
        self.started = true;
        ctl.start(Work { id: "x:a1".into(), slot: Slot::Session, why: "ready".into(), place: "x".into(), job: fake(3_000, "a1") });
        if excess_ok(true, true, free.sessions > 1, 1) {
            ctl.start(Work { id: "x:a2".into(), slot: Slot::Session, why: "second attempt".into(), place: "x".into(), job: fake(60, "a2") });
        }
    }

    fn done(&mut self, id: &str, v: Value, ctl: &mut Ctl) {
        self.ends = self.ends.saturating_add(1);
        if self.kept.is_none() && v.get("whole").and_then(Value::as_bool) == Some(true) {
            self.kept = Some(id.to_owned());
            for other in ["x:a1", "x:a2"].into_iter().filter(|o| *o != id) {
                ctl.stop(other);
            }
        } else if self.kept.is_some() {
            self.stopped_whole = v.get("whole").and_then(Value::as_bool);
        }
    }

    fn over(&self) -> bool {
        self.ends >= 2
    }
}

/// Scenario: a chain a → b; b starts early on a's proposal while a is checked; a lands `landed`; b is kept when that
/// equals what it started on, else thrown away and started again on the landed text.
struct Chain {
    landed: String,
    early: Early,
    b_basis: Vec<String>,
    b_kept: Option<String>,
    phase: u8,
}

impl Chain {
    fn new(landed: &str) -> Self {
        Self { landed: landed.to_owned(), early: Early::default(), b_basis: Vec::new(), b_kept: None, phase: 0 }
    }
}

impl Policy for Chain {
    fn next(&mut self, free: &Free, ctl: &mut Ctl) {
        if self.phase == 0 && free.checks > 0 {
            self.phase = 1;
            let landed = self.landed.clone();
            ctl.start(Work {
                id: "a:check".into(),
                slot: Slot::Check,
                why: "sorter".into(),
                place: "a".into(),
                job: Box::new(move |h: &Halt| {
                    nap(150, h);
                    json!({"landed": landed})
                }),
            });
            if self.early.on() && free.sessions > 0 {
                self.early.started = self.early.started.saturating_add(1);
                self.b_basis.push("v1".into());
                ctl.start(Work { id: "b:early".into(), slot: Slot::Session, why: "early start".into(), place: "b".into(), job: fake(40, "v1") });
            }
        }
    }

    fn done(&mut self, id: &str, v: Value, ctl: &mut Ctl) {
        if id == "a:check" {
            let landed = v.get("landed").and_then(Value::as_str).unwrap_or_default().to_owned();
            if self.b_basis.last().map(String::as_str) != Some(landed.as_str()) {
                self.early.thrown = self.early.thrown.saturating_add(1);
                self.b_kept = None;
                ctl.stop("b:early");
                self.b_basis.push(landed.clone());
                ctl.start(Work { id: "b:again".into(), slot: Slot::Session, why: "ready".into(), place: "b".into(), job: fake(40, &landed) });
            }
            self.phase = 2;
        } else if v.get("whole").and_then(Value::as_bool) == Some(true) {
            let tag = v.get("tag").and_then(Value::as_str).map(str::to_owned);
            if tag.as_deref() == self.b_basis.last().map(String::as_str) {
                self.b_kept = tag;
            }
        }
    }

    fn over(&self) -> bool {
        self.phase == 2 && self.b_kept.is_some()
    }
}

/// One line of the self-test: what was checked and whether it held.
fn line(md: &mut String, ok: &mut bool, what: &str, held: bool) {
    md.push_str(&format!("- [{}] {what}\n", if held { "x" } else { " " }));
    *ok &= held;
}

/// The cap shared by two sessions at once, with a stand-in program: each says 100 tokens, then 100 more after a pause;
/// under a cap of 250 the run is ended by the cap, not run to the end.
fn shared_cap_case(dir: &Path) -> Res<(Vec<Option<String>>, u64)> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let usage = |id: &str, n: u64| {
        format!(
            "{{\"type\":\"assistant\",\"message\":{{\"id\":\"{id}\",\"usage\":{{\"input_tokens\":{n},\"cache_creation_input_tokens\":0,\
             \"cache_read_input_tokens\":0,\"output_tokens\":0}},\"content\":[]}}}}"
        )
    };
    let script = format!(
        "#!/bin/sh\ncat > /dev/null\nprintf '%s\\n' '{}'\nsleep 0.6\nprintf '%s\\n' '{}'\nsleep 0.6\nprintf '%s\\n' '{{\"type\":\"result\",\"result\":\"ok\"}}'\n",
        usage("m1", 100),
        usage("m2", 100)
    );
    let prog = dir.join("fake-claude.sh");
    write(&prog, &script)?;
    crate::util::cmd("chmod", &["+x", &prog.to_string_lossy()], None)?;
    let cap = SharedCap::new(250, 0);
    let prog = prog.to_string_lossy().into_owned();
    let stopped: Vec<Option<String>> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..2)
            .map(|i| {
                let (cap, prog) = (cap.clone(), prog.clone());
                s.spawn(move || {
                    let stream = dir.join(format!("s{i}.stream"));
                    let o = Opts {
                        cwd: dir,
                        prompt: "x",
                        mode: session::Mode::New(format!("t{i}")),
                        model: "m",
                        tools: Vec::new(),
                        deadline: now().saturating_add(20_000),
                        stream: &stream,
                        stop_after_calls: None,
                    };
                    run_prog_shared(&prog, &[], &o, &cap, &Halt::default()).map_or_else(Some, |o| o.stopped)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap_or_else(|_| Some("thread stopped".to_owned()))).collect()
    });
    Ok((stopped, cap.spent()))
}

/// `kit2 step4 selftest dispatch`: the engine and rules 10–12 and the early-start switch, on fake work. Gives the
/// report and whether every line held.
pub(crate) fn selftest(scratch: &Path) -> Res<(String, bool)> {
    let mut md = String::from(
        "# Step 4 self-test: the dispatcher (4-S3)\n\nMade by `kit2 step4 selftest dispatch`, on fake work (no model session, no check).\n\n",
    );
    let mut ok = true;

    md.push_str("## Width used\n\n");
    let rows = drive(&mut Wide { ready: (1..=6).map(|i| format!("p{i}")).collect(), left: 6 }, 4, 1)?;
    let (most, busy, span) = widths(&rows, "session");
    line(&mut md, &mut ok, &format!("6 ready places on 4 session slots: at most 4 at once (seen {most}), all 6 ended ({})", rows.len()), most == 4 && rows.len() == 6);
    line(&mut md, &mut ok, &format!("the slots were used: busy {busy} ms over a span of {span} ms (more than 2 slots' worth on average)"), busy > span.saturating_mul(2));

    md.push_str("\n## Rule 11: idle slots, in order\n\n");
    let cands = IdleCandidates { second: vec!["s1".into()], early: vec!["e1".into()], load: vec!["l1".into()], lens: vec!["n1".into()] };
    let mut p = IdleOrder::new(vec!["r1".into()], cands.clone(), 10);
    drive(&mut p, 5, 1)?;
    let want = ["ready r1", "second attempt s1", "early start e1", "loading ahead l1", "lens n1"];
    line(&mut md, &mut ok, &format!("1 ready place, 5 free slots: {}", p.order.join(", ")), p.order == want);
    let mut p = IdleOrder::new((1..=5).map(|i| format!("r{i}")).collect(), cands.clone(), 10);
    drive(&mut p, 5, 1)?;
    line(&mut md, &mut ok, "5 ready places, 5 free slots: no idle use takes a slot ready work could use", p.order.iter().all(|o| o.starts_with("ready")) && p.order.len() == 5);
    let mut p = IdleOrder::new(vec!["r1".into()], cands, 3);
    drive(&mut p, 5, 1)?;
    line(&mut md, &mut ok, &format!("width to aim for 3: only 2 idle uses beside the ready place ({})", p.order.join(", ")), p.order.len() == 3);
    line(&mut md, &mut ok, &format!("the width to aim for: work 600 over a longest chain of 250 is {}", aim(600, 250)), aim(600, 250) == 3 && aim(0, 0) == 1);

    md.push_str("\n## Rule 12: attempts in excess, the slower one stopped\n\n");
    let mut p = Excess::default();
    let rows = drive(&mut p, 4, 1)?;
    let a1_ms = rows
        .iter()
        .find(|r| r.get("id").and_then(Value::as_str) == Some("x:a1"))
        .and_then(|r| r.get("ms"))
        .and_then(Value::as_u64)
        .unwrap_or(u64::MAX);
    line(&mut md, &mut ok, &format!("the second attempt passed first and is kept ({:?})", p.kept), p.kept.as_deref() == Some("x:a2"));
    line(&mut md, &mut ok, &format!("the first attempt was stopped, not run to its end ({a1_ms} ms of 3000; ran whole: {:?})", p.stopped_whole), a1_ms < 1_500 && p.stopped_whole == Some(false));
    line(
        &mut md,
        &mut ok,
        "no attempt in excess off the longest chain, without a selector, without idle slots, or as a third",
        !excess_ok(false, true, true, 1) && !excess_ok(true, false, true, 1) && !excess_ok(true, true, false, 1) && !excess_ok(true, true, true, 2),
    );

    md.push_str("\n## Early starts\n\n");
    let mut p = Chain::new("v2");
    drive(&mut p, 2, 1)?;
    line(
        &mut md,
        &mut ok,
        &format!("b started on a's proposal v1; a landed v2: b thrown away and made again on v2 (bases {:?}, thrown {})", p.b_basis, p.early.thrown),
        p.b_basis == ["v1", "v2"] && p.early.thrown == 1 && p.b_kept.as_deref() == Some("v2"),
    );
    let mut p = Chain::new("v1");
    drive(&mut p, 2, 1)?;
    line(&mut md, &mut ok, &format!("a landed as proposed: b kept (thrown {})", p.early.thrown), p.early.thrown == 0 && p.b_kept.as_deref() == Some("v1"));
    line(
        &mut md,
        &mut ok,
        "switched off by its discard share: off at 3 thrown of 4, still on at 2 of 4 and at 3 of 3",
        !Early { started: 4, thrown: 3 }.on() && Early { started: 4, thrown: 2 }.on() && Early { started: 3, thrown: 3 }.on(),
    );

    md.push_str("\n## Rule 10: where a ready place goes\n\n");
    let none = Rates::default();
    let r = Rates { load: Some(30_000), fork: Some(20_000), cold: Some(24_000) };
    let cases = [
        (soonest(SiteNow::Fresh, &none), Start::Fork, "no rates yet, fresh site: fork"),
        (soonest(SiteNow::Loading(1_000), &none), Start::AwaitLoad, "no rates yet, load under way: wait for it"),
        (soonest(SiteNow::Unloaded, &none), Start::Load, "no rates yet, nothing loaded: load first"),
        (soonest(SiteNow::Fresh, &r), Start::Fork, "fork 20 s against cold 24 s: fork"),
        (soonest(SiteNow::Loading(25_000), &r), Start::Cold, "5 s of load left, then a 20 s fork, against cold 24 s: cold"),
        (soonest(SiteNow::Loading(28_000), &r), Start::AwaitLoad, "2 s of load left, then a 20 s fork, against cold 24 s: wait"),
        (soonest(SiteNow::Stale, &r), Start::Cold, "a load of 30 s, then a 20 s fork, against cold 24 s: cold"),
    ];
    for (got, want, what) in cases {
        line(&mut md, &mut ok, &format!("{what} ({got:?})"), got == want);
    }

    md.push_str("\n## The cap, shared live by sessions at once\n\n");
    let (stopped, spent) = shared_cap_case(&scratch.join("dispatch-cap"))?;
    let by_cap = stopped.iter().filter(|s| s.as_deref() == Some("token cap")).count();
    line(
        &mut md,
        &mut ok,
        &format!("two sessions of 200 tokens each under one cap of 250: {by_cap} ended by the cap, {spent} tokens counted"),
        by_cap >= 1 && spent <= 400,
    );
    let never_stream = scratch.join("never.stream");
    let o = Opts { cwd: scratch, prompt: "x", mode: session::Mode::New("t".into()), model: "m", tools: Vec::new(), deadline: now(), stream: &never_stream, stop_after_calls: None };
    let never = run_prog_shared("/nonexistent", &[], &o, &SharedCap::new(10, 11), &Halt::default())?;
    line(&mut md, &mut ok, "a cap already spent starts no session", never.stopped.as_deref() == Some("token cap") && never.exit_code.is_none());

    md.push_str(&format!("\n{}\n", if ok { "Every line held." } else { "Not every line held." }));
    Ok((md, ok))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rules_read_as_the_design_writes_them() {
        assert_eq!(soonest(SiteNow::Fresh, &Rates::default()), Start::Fork);
        assert_eq!(soonest(SiteNow::Stale, &Rates { load: Some(30), fork: Some(20), cold: Some(24) }), Start::Cold);
        assert_eq!(soonest(SiteNow::Stale, &Rates { load: Some(3), fork: Some(20), cold: Some(24) }), Start::Load);
        let c = IdleCandidates { second: vec!["s".into()], early: vec!["e".into()], load: vec!["l".into()], lens: vec!["n".into()] };
        assert_eq!(idle(3, 1, 0, 10, &c), vec![Idle::Second("s".into()), Idle::Early("e".into())]);
        assert!(idle(3, 3, 0, 10, &c).is_empty());
        assert!(excess_ok(true, true, true, 1) && !excess_ok(true, true, true, 2));
        assert!(!Early { started: 5, thrown: 3 }.on());
    }

    #[test]
    fn the_engine_keeps_to_its_slots_and_stops_what_it_is_told() -> Res<()> {
        let rows = drive(&mut Wide { ready: (1..=5).map(|i| format!("p{i}")).collect(), left: 5 }, 2, 1)?;
        assert_eq!(widths(&rows, "session").0, 2);
        let mut p = Excess::default();
        drive(&mut p, 2, 1)?;
        assert_eq!(p.kept.as_deref(), Some("x:a2"));
        assert_eq!(p.stopped_whole, Some(false));
        Ok(())
    }
}
