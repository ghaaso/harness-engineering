//! Test step 4's lane 2, the whole pipeline (sections 3 to 9 and 11), as a policy on the engine (`dispatch4::drive`):
//! loaders ahead while the plan is made (4-load-ahead), the top planner and the box planners at once, gate 1 in full
//! (the joins built against their users with the existing tests, doubtful joins probed small, acceptance checks
//! written from the request by a session that writes nothing else), rules, release, rules 10 to 14 on places, the
//! sorter as check work, the specialist, found work, registration, the landing line with gate 2 in batches, the
//! whole-check runners on snapshots of the line with their bound, lenses beside the work, the `last` joins, and the
//! hand-back (gate 3). Every state of the kit's line is a folder of its own (`line/v<n>`), written once by this
//! program's policy thread before any check reads it.

use crate::check::{clone_dir, remove};
use crate::check4::{Checked, Ctx, Seam};
use crate::config::Config;
use crate::dispatch4::{self, Ctl, Early, Free, Halt, Idle, IdleCandidates, Policy, Rates, SharedCap, SiteNow, Slot, Start, Work};
use crate::gosort::{self, safe};
use crate::lang4::Code;
use crate::ledger::{Ledger, State};
use crate::plan3::{self, JoinSpec, Plan, PlaceSpec};
use crate::session::{Mode, Opts, Out, Usage};
use crate::step2;
use crate::util::{Res, append_jsonl, cmd, last_json, now, read, uuid, write};
use crate::work4::{self, Applied, Found, Merged};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

// ---------------------------------------------------------------------------------------------------------------
// Sessions.
// ---------------------------------------------------------------------------------------------------------------

/// One message to a session.
#[derive(Debug, Clone)]
pub(crate) struct Ask {
    /// What the session is, in the records: planner, loader, worker, second, specialist, probe, acceptance, lens, merger.
    pub(crate) kind: &'static str,
    /// The config key of its model (`3-OD5` carried: the strongest model for planners, specialist, lens, probe,
    /// acceptance and merger; workers and loaders on `model`).
    pub(crate) model_key: &'static str,
    pub(crate) label: String,
    pub(crate) prompt: String,
    pub(crate) mode: Mode,
    pub(crate) cwd: PathBuf,
}

/// The kind of lane 1's long-lived session, the one session kind that writes and runs commands itself (in the stock
/// arm's sandbox).
pub(crate) const LANE1: &str = "lane 1";

/// The kind of the stock arm's one session (4-OD7): the CLI as shipped, its default model, writing in the user's code.
pub(crate) const STOCK: &str = "stock";

/// Who answers sessions: the CLI (`Live`), or a script in a self-test.
pub(crate) trait Asker: Send + Sync {
    fn ask(&self, a: &Ask, halt: &Halt) -> Res<Out>;
}

/// Real `claude -p` sessions under the run's one shared cap (4-cap-shared).
pub(crate) struct Live {
    pub(crate) cfg: Config,
    pub(crate) out: PathBuf,
    pub(crate) cap: SharedCap,
    pub(crate) lease_ms: u64,
    pub(crate) log: Mutex<()>,
    /// Lane 1's session (`4-lane1`): its time limit, its own build cache and its commands' environment.
    pub(crate) long_ms: u64,
    pub(crate) writer_cache: PathBuf,
    pub(crate) writer_env: Vec<(String, String)>,
}

impl Asker for Live {
    fn ask(&self, a: &Ask, halt: &Halt) -> Res<Out> {
        let stock = a.kind == STOCK;
        let model = if stock { String::new() } else { self.cfg.s(a.model_key)? };
        let stream = self.out.join(format!("streams/{}.stream", a.label));
        write(&self.out.join(format!("prompts/{}.md", a.label)), &a.prompt)?;
        let long = a.kind == LANE1 || stock;
        let deadline = now().saturating_add(if long { self.long_ms } else { self.lease_ms });
        let o = Opts { cwd: &a.cwd, prompt: &a.prompt, mode: a.mode.clone(), model: &model, tools: self.cfg.list("tools"), deadline, stream: &stream, stop_after_calls: None };
        let out = if stock {
            let args = crate::step4::writer_argv(&self.cfg, &a.mode, None, &crate::step4::stock_settings(&self.cfg, &self.writer_cache)?)?;
            dispatch4::run_prog_shared(&self.cfg.s("claude")?, &args, &o, &self.cap, halt)?
        } else if long {
            let settings = crate::step4::writer_settings(&self.cfg, &self.writer_cache, &self.writer_env)?;
            let args = crate::step4::writer_argv(&self.cfg, &a.mode, Some(&model), &settings)?;
            dispatch4::run_prog_shared(&self.cfg.s("claude")?, &args, &o, &self.cap, halt)?
        } else {
            dispatch4::run_shared(&self.cfg, &o, &self.cap, halt)?
        };
        if let Ok(_g) = self.log.lock() {
            append_jsonl(&self.out.join("calls.jsonl"), &json!({"kind": a.kind, "label": a.label, "model": model, "mode": format!("{:?}", a.mode), "cwd": a.cwd, "prompt_chars": a.prompt.len(), "out": out.json()}))?;
        }
        Ok(out)
    }
}

/// Scripted sessions (self-tests): the answer is the script's, the session id the one the mode names.
pub(crate) struct Script(pub(crate) Box<dyn Fn(&Ask) -> Out + Send + Sync>);

impl Asker for Script {
    fn ask(&self, a: &Ask, _halt: &Halt) -> Res<Out> {
        let mut o = (self.0)(a);
        if o.session_id.is_empty() {
            o.session_id = match &a.mode {
                Mode::New(id) | Mode::Fork(_, id) | Mode::Resume(id) => id.clone(),
            };
        }
        Ok(o)
    }
}

/// A check job: it runs in a check slot, in the folder the engine gives it (`id` names its own check folder).
type CheckFn = Box<dyn FnOnce(&Ctx, &str, &Halt) -> Res<Checked> + Send>;

// ---------------------------------------------------------------------------------------------------------------
// The run's settings and records.
// ---------------------------------------------------------------------------------------------------------------

/// The values a run is given, each from the config with its decision.
#[derive(Debug, Clone)]
pub(crate) struct Knobs {
    /// Worker attempts before the specialist (2-OD6, carried).
    pub(crate) k: usize,
    /// The specialist's attempts.
    pub(crate) ks: usize,
    /// Tries for a plan's joins to pass gate 1 (3-OD6, carried).
    pub(crate) kp: usize,
    /// A session's lease (the watchdog).
    pub(crate) lease_ms: u64,
    /// The planner's part of the map, in lines (3-OD4, carried).
    pub(crate) map_bound: usize,
    /// Rounds after a failed final whole check (3-rounds, carried).
    pub(crate) rounds: usize,
    /// The repository's stated conventions (files).
    pub(crate) conv: Vec<String>,
    /// A fixed bound of landings on the last checked snapshot (self-tests); `None`: 4-bound's rule.
    pub(crate) bound: Option<usize>,
    /// Sites loaded ahead while the plan is made (4-load-ahead).
    pub(crate) load_ahead: usize,
}

impl Knobs {
    /// From a step's config.
    pub(crate) fn of(cfg: &Config, sessions: usize) -> Res<Self> {
        let n = |k: &str, d: &str| -> Res<usize> { cfg.need(k, d).map(|x| usize::try_from(x).unwrap_or(usize::MAX)) };
        Ok(Self {
            k: n("attempts", "2-OD6")?,
            ks: n("specialist_attempts", "2-OD6")?,
            kp: n("planner_attempts", "3-OD6")?,
            lease_ms: cfg.need("watchdog_min", "2-OD11")?.saturating_mul(60_000),
            map_bound: n("map_bound", "3-OD4")?,
            rounds: n("rounds", "3-rounds")?,
            conv: cfg.list("conventions"),
            bound: None,
            load_ahead: sessions.saturating_sub(1),
        })
    }
}

/// What came back from a piece of work.
enum Done {
    Session(Res<Out>),
    Checked(Res<Checked>),
}

/// An attempt at a place.
#[derive(Debug, Clone, Default)]
struct Attempt {
    label: String,
    who: &'static str,
    how: &'static str,
    session: String,
    cwd: PathBuf,
    generation: u64,
    joins_version: u64,
    stop: Option<String>,
    problem: Option<String>,
    no_change: bool,
    texts: BTreeMap<String, String>,
    version: u64,
    feedback: String,
    entry: Value,
    reads: Vec<String>,
    check: Value,
    passed: bool,
    excess: bool,
    early_on: Option<String>,
    thrown: bool,
    usage: Usage,
    t0: u64,
    t1: u64,
    /// The first design (4-OD8): the texts of the changed files in the attempt's own folder before the change.
    base: BTreeMap<String, String>,
}

impl Attempt {
    fn json(&self) -> Value {
        json!({"label": self.label, "who": self.who, "how": self.how, "session": self.session, "generation": self.generation,
            "joins_version": self.joins_version, "stop": self.stop, "problem": self.problem, "no_change": self.no_change,
            "files": self.texts.keys().collect::<Vec<_>>(), "version": self.version, "feedback": self.feedback, "entry": self.entry,
            "reads": self.reads, "check": self.check, "passed": self.passed, "excess": self.excess, "early_on": self.early_on,
            "thrown": self.thrown, "usage": self.usage.json(), "tokens": self.usage.sum(), "t0": self.t0, "t1": self.t1,
            "ms": self.t1.saturating_sub(self.t0)})
    }
}

/// What a place does next in the session it holds.
#[derive(Debug, Clone)]
enum Cont {
    /// The failing check's few lines, back to the same session (rule 9).
    Feedback(String),
    /// The specialist, after the worker's attempts failed.
    Specialist,
}

/// A place's state in the run, beside the ledger's.
#[derive(Debug, Clone, Default)]
struct PlaceRt {
    attempts: Vec<Attempt>,
    worker_tries: usize,
    special_tries: usize,
    generation: u64,
    /// The session the next message goes to, and its folder.
    session: Option<(String, PathBuf)>,
    cont: Option<Cont>,
    /// What the next worker starts from (a stall's or a re-opening's account) and what it is told.
    account: String,
    note: String,
    /// It waits for a planner's answer.
    waits: bool,
    /// Work ids running for it.
    running: BTreeSet<String>,
    /// Rule 12: an attempt that passed the sorter but not its acceptance check, kept while the other runs.
    held: Option<usize>,
    /// 4-early: the place it started early on, and that place's expected item text (normalised).
    early: Option<(String, String)>,
    /// An early attempt's answer, held until the place before it lands.
    early_answer: Option<(usize, Out)>,
    landed_by: Option<(String, PathBuf)>,
    landed_at: u64,
    end: String,
}

/// A loaded site (part 3): one area, its stable folder, its loader.
#[derive(Debug, Clone, Default)]
struct Site {
    loader: Option<String>,
    /// The loader's work id and start, while it runs.
    loading: Option<(String, u64)>,
    sources: BTreeSet<String>,
    stale: bool,
    loads: usize,
    /// Workers forked from it now running (a site is loaded again only when none is).
    running: usize,
    ahead: bool,
}

/// A place that passed the sorter, waiting in the landing line.
#[derive(Debug, Clone)]
struct Passed {
    key: String,
    attempt: usize,
    /// The line's version the sorter checked it on.
    version: u64,
    texts: BTreeMap<String, String>,
    joins_version: u64,
    /// The first design (4-OD8): what the place's files were in the writer's own copy before the place; empty in
    /// lane 2, whose base is the line's version `version`.
    base: BTreeMap<String, String>,
}

/// An acceptance check (4-acceptance).
#[derive(Debug, Clone)]
struct AcceptTest {
    file: String,
    text: String,
    names: Vec<String>,
    places: Vec<String>,
}

/// A message waiting for a planner: a finding (its body is the finding), or a whole message (a box plan, a repair).
#[derive(Debug, Clone)]
struct Ask4 {
    who: String,
    fid: String,
    kind: String,
    repair: usize,
    body: String,
}

/// What a piece of work is, while it runs.
#[derive(Debug, Clone)]
enum Pending {
    Planner { who: String, kind: String, fid: String, repair: usize },
    Loader { area: String },
    Worker { key: String, attempt: usize },
    Sorter { key: String, attempt: usize },
    Accept { key: String, attempt: usize },
    Gate { stage: String, ids: Vec<String>, texts: BTreeMap<String, String>, gone: Vec<String>, version: u64, applied: Vec<Applied>, scratch: PathBuf },
    Probe { join: String, cwd: PathBuf },
    ProbeCheck { join: String },
    Acceptance,
    Landing { batch: Vec<Passed>, version: u64, escaping: Vec<(String, Vec<String>)> },
    Whole { version: u64 },
    Lens { box_id: String },
    Merger { passed: Box<Passed>, file: String },
    Baseline,
    FinalAccept,
    /// The first design's fresh reader (4-OD8): of the joins before release (D84), or of the whole change at the
    /// hand-back (its section 3).
    Reader { at_end: bool },
}

/// Where the run is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Plan,
    Boxes,
    Gate,
    Work,
    Final,
    Over,
}

/// The run's records, for its row.
#[derive(Debug, Default)]
struct Rec {
    planners: Vec<Value>,
    loaders: Vec<Value>,
    gates: Vec<Value>,
    probes: Vec<Value>,
    acceptance: Vec<Value>,
    landings: Vec<Value>,
    wholes: Vec<Value>,
    notices: Vec<Value>,
    found: Vec<Value>,
    lenses: Vec<Value>,
    merges: Vec<Value>,
    events: Vec<Value>,
    border_changes: Vec<Value>,
    readers: Vec<Value>,
    hand_back: Value,
}

/// The first design's writer (4-OD8, D85): one long-lived session over a run of nearby places, in its own copy of the
/// code, which holds the places it passed.
#[derive(Debug, Clone, Default)]
struct Writer {
    session: String,
    own: PathBuf,
    /// Its places not yet started, nearest first.
    queue: VecDeque<String>,
    /// The place it works now (until it passes, goes to the specialist, or leaves the loop).
    current: Option<String>,
    places: usize,
    /// It takes new places (false once it stalled, its window passed half, or a join changed under its copy).
    alive: bool,
    why_ended: String,
}

/// The first design's run state (4-OD8): its writers, its readers and the figures its rules use.
#[derive(Debug, Default)]
struct FirstRt {
    writers: BTreeMap<String, Writer>,
    /// The writer a place was given to.
    writer_of: BTreeMap<String, String>,
    /// Per place: its files in the writer's own copy before its first passed change (its landing's base).
    base: BTreeMap<String, BTreeMap<String, String>>,
    /// The joins reader (D84): 0 not yet, 1 wanted, 2 running, 3 done.
    reader: u8,
    /// The reader of the whole change at the hand-back: its findings once it answered.
    final_read: Option<Value>,
    final_running: bool,
    /// A new writer's time to its first answer, and a warm writer's time to its next place's answer (D89's rule).
    new_ms: Vec<u64>,
    warm_ms: Vec<u64>,
    /// When places passed their sorter (the landing backlog's size).
    pass_times: Vec<u64>,
    /// Times a new place was not opened because the landing backlog was above its size.
    held: u64,
}

// ---------------------------------------------------------------------------------------------------------------
// The pipeline.
// ---------------------------------------------------------------------------------------------------------------

/// Lane 2 for one run of one job.
pub(crate) struct Pipe {
    ctx: Arc<Ctx>,
    asker: Arc<dyn Asker>,
    kn: Knobs,
    request: String,
    run: PathBuf,
    out: PathBuf,
    sessions: usize,
    checks: usize,
    mail: Arc<Mutex<BTreeMap<String, Done>>>,
    pending: BTreeMap<String, Pending>,
    seq: u64,
    stage: Stage,
    plan: Plan,
    applied: BTreeMap<String, Applied>,
    rules_listed: BTreeSet<String>,
    released: bool,
    planners: BTreeMap<String, String>,
    top_asked: bool,
    /// Sessions in use: work id → session id.
    busy: BTreeMap<String, String>,
    findings: VecDeque<Ask4>,
    merges_q: Vec<(Passed, String, String)>,
    bisect_brief: String,
    finding_wait: BTreeMap<String, Vec<String>>,
    fseq: usize,
    version: u64,
    touched: BTreeSet<String>,
    landed_in: BTreeMap<u64, Vec<String>>,
    joins_in: BTreeMap<u64, Vec<String>>,
    ledger: Ledger,
    sites: BTreeMap<String, Site>,
    rt: BTreeMap<String, PlaceRt>,
    check_q: VecDeque<Work>,
    landing: Vec<Passed>,
    batches: VecDeque<Vec<Passed>>,
    landing_running: bool,
    gate_running: bool,
    gate_tries: BTreeMap<String, usize>,
    last_checked: u64,
    whole_ok: u64,
    whole_done: BTreeMap<u64, bool>,
    whole_running: BTreeSet<u64>,
    bisect: Option<(u64, u64)>,
    whole_ms: Vec<u64>,
    /// Figures from earlier jobs on this codebase (memory, part 1): the rates until the job measures its own.
    pub(crate) prior: crate::memory4::Figures,
    /// Memory and history shown to the top planner beside the map (part 1's model outlet).
    pub(crate) map_extra: String,
    /// The areas changed together in the repository's history (part 1's second source, for loading ahead).
    pub(crate) co: BTreeMap<String, BTreeMap<String, usize>>,
    /// The gate looks again after the top plan (rule 1, `4-lanes`): a plan in one area goes to lane 1.
    pub(crate) narrow: bool,
    /// The top plan, when the job was narrowed to lane 1.
    pub(crate) narrowed: Option<Value>,
    /// The first design's arm (4-OD8): its own unit, start, rules, landing and readers on v2's shared parts.
    first: bool,
    fd: FirstRt,
    landing_times: Vec<u64>,
    held_by_bound: u64,
    accept: Vec<AcceptTest>,
    acceptance_asked: bool,
    probes: BTreeMap<String, String>,
    early: Early,
    lensed: BTreeSet<String>,
    lens_running: BTreeSet<String>,
    load_ms: Vec<u64>,
    fork_ms: Vec<u64>,
    cold_ms: Vec<u64>,
    rounds_left: usize,
    final_v: Option<u64>,
    final_accept: Option<Value>,
    final_accept_running: bool,
    baseline_started: bool,
    loads_ahead: usize,
    rec: Rec,
    ended: Option<String>,
    t0: u64,
}

/// Normalised text of an item, to compare what a place started on with what landed (formatting set aside).
fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The result of a session, from its mailbox entry.
fn session_of(d: Option<Done>) -> Res<Out> {
    match d {
        Some(Done::Session(r)) => r,
        _ => Err("no session result in the mailbox".to_owned()),
    }
}

/// The result of a check, from its mailbox entry.
fn checked_of(d: Option<Done>) -> Res<Checked> {
    match d {
        Some(Done::Checked(r)) => r,
        _ => Err("no check result in the mailbox".to_owned()),
    }
}

/// `to` made again as a copy of `from`, its parent folder made first.
fn copy_fresh(from: &Path, to: &Path) -> Res<()> {
    remove(to)?;
    if let Some(p) = to.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    clone_dir(from, to)
}

/// A unified diff of `files` between folders `a` and `b` (a missing side is empty).
pub(crate) fn udiff(a: &Path, b: &Path, files: &[String]) -> String {
    let mut out = String::new();
    for f in files {
        let side = |r: &Path| if r.join(f).is_file() { r.join(f) } else { PathBuf::from("/dev/null") };
        if let Ok(o) = std::process::Command::new("git").args(["diff", "--no-index", "--no-color", "--"]).arg(side(a)).arg(side(b)).output() {
            let (pa, pb) = (format!("{}/", a.to_string_lossy()), format!("{}/", b.to_string_lossy()));
            out.push_str(&String::from_utf8_lossy(&o.stdout).replace(&pa, "").replace(&pb, ""));
        }
    }
    out
}

impl Pipe {
    /// A run of `ctx`'s job in `run`: the line starts as a copy of the fixed folder, the user's code (4-OD12) as a
    /// copy of the job's template with a small uncommitted change made by the program.
    #[allow(clippy::too_many_arguments)]
    /// A run whose line starts as a copy of `start` (the fixed folder; after a search, the winner's state).
    pub(crate) fn new(ctx: Arc<Ctx>, asker: Arc<dyn Asker>, kn: Knobs, request: &str, start: &Path, run: &Path, out: &Path, user_template: Option<&Path>, sessions: usize, checks: usize) -> Res<Self> {
        remove(run)?;
        std::fs::create_dir_all(run.join("line")).map_err(|e| e.to_string())?;
        clone_dir(start, &run.join("line/v0"))?;
        cmd("chmod", &["-R", "u+w", &run.join("line/v0").to_string_lossy()], None)?;
        if let Some(t) = user_template {
            clone_dir(t, &run.join("user"))?;
            cmd("chmod", &["-R", "u+w", &run.join("user").to_string_lossy()], None)?;
            write(&run.join("user/kit2-user-note.txt"), "The user's own uncommitted work, made by the program before the job (4-OD12).\n")?;
        }
        std::fs::create_dir_all(out.join("streams")).map_err(|e| e.to_string())?;
        let dispatcher = format!("pipe4-{}", uuid()?.get(..8).unwrap_or_default());
        let ledger = Ledger::open(&out.join("ledger.jsonl"), &dispatcher, 0)?;
        Ok(Self {
            ctx,
            asker,
            rounds_left: kn.rounds,
            kn,
            request: request.to_owned(),
            run: run.to_path_buf(),
            out: out.to_path_buf(),
            sessions,
            checks,
            mail: Arc::new(Mutex::new(BTreeMap::new())),
            pending: BTreeMap::new(),
            seq: 0,
            stage: Stage::Plan,
            plan: Plan::default(),
            applied: BTreeMap::new(),
            rules_listed: BTreeSet::new(),
            released: false,
            planners: BTreeMap::new(),
            top_asked: false,
            busy: BTreeMap::new(),
            findings: VecDeque::new(),
            merges_q: Vec::new(),
            bisect_brief: String::new(),
            finding_wait: BTreeMap::new(),
            fseq: 0,
            version: 0,
            touched: BTreeSet::new(),
            landed_in: BTreeMap::new(),
            joins_in: BTreeMap::new(),
            ledger,
            sites: BTreeMap::new(),
            rt: BTreeMap::new(),
            check_q: VecDeque::new(),
            landing: Vec::new(),
            batches: VecDeque::new(),
            landing_running: false,
            gate_running: false,
            gate_tries: BTreeMap::new(),
            last_checked: 0,
            whole_ok: 0,
            whole_done: BTreeMap::new(),
            whole_running: BTreeSet::new(),
            bisect: None,
            whole_ms: Vec::new(),
            prior: crate::memory4::Figures::default(),
            map_extra: String::new(),
            co: BTreeMap::new(),
            narrow: false,
            narrowed: None,
            first: false,
            fd: FirstRt::default(),
            landing_times: Vec::new(),
            held_by_bound: 0,
            accept: Vec::new(),
            acceptance_asked: false,
            probes: BTreeMap::new(),
            early: Early::default(),
            lensed: BTreeSet::new(),
            lens_running: BTreeSet::new(),
            load_ms: Vec::new(),
            fork_ms: Vec::new(),
            cold_ms: Vec::new(),
            final_v: None,
            final_accept: None,
            final_accept_running: false,
            baseline_started: false,
            loads_ahead: 0,
            rec: Rec::default(),
            ended: None,
            t0: now(),
        })
    }

    fn code(&self) -> &Code {
        &self.ctx.code
    }

    /// The first design's arm (4-OD8, D84 to D88): one planner without levels, no loading ahead, no probes or
    /// acceptance session (v2's), a fresh reader of the joins before release and of the whole change at the end,
    /// long-lived writers on own copies over runs of nearby places, landing in batches through one whole check.
    pub(crate) fn set_first(&mut self) {
        self.first = true;
        self.kn.load_ahead = 0;
        self.acceptance_asked = true;
        self.narrow = false;
    }

    fn vdir(&self, v: u64) -> PathBuf {
        self.run.join(format!("line/v{v}"))
    }

    fn line(&self) -> PathBuf {
        self.vdir(self.version)
    }

    fn next_id(&mut self, what: &str) -> String {
        self.seq = self.seq.saturating_add(1);
        format!("{what}-{}", self.seq)
    }

    fn event(&mut self, what: &str, v: Value) {
        let mut e = serde_json::Map::new();
        e.insert("t".to_owned(), json!(now()));
        e.insert("what".to_owned(), json!(what));
        e.insert("detail".to_owned(), v);
        self.rec.events.push(Value::Object(e));
    }

    fn stop(&mut self, why: String) {
        if self.ended.is_none() {
            self.event("stop", json!(why));
            self.ended = Some(why);
        }
        self.stage = Stage::Over;
    }

    fn spec(&self, key: &str) -> Option<PlaceSpec> {
        self.plan.places.iter().find(|p| p.key == key).cloned()
    }

    fn state(&self, key: &str) -> Option<State> {
        self.ledger.place(key).ok().map(|p| p.state)
    }

    fn box_of(&self, file: &str) -> Option<String> {
        let a = Code::area_of(file);
        self.plan.boxes.iter().find(|b| b.packages.iter().any(|p| *p == a || (p == "." && a.is_empty()))).map(|b| b.id.clone())
    }

    fn tag() -> String {
        uuid().ok().and_then(|u| u.get(..8).map(str::to_owned)).unwrap_or_default()
    }

    fn tidy_env(&self) -> Vec<(String, String)> {
        self.ctx.spec.env(&self.run.join("gocache-tidy"))
    }

    // --- starting work ------------------------------------------------------------------------------------------

    /// A session as work in a session slot; its answer goes to the mailbox.
    fn session_work(&mut self, ask: Ask, pending: Pending, place: &str, why: &str) -> Work {
        let id = self.next_id("s");
        let (Mode::New(s) | Mode::Fork(_, s) | Mode::Resume(s)) = &ask.mode;
        self.busy.insert(id.clone(), s.clone());
        let (asker, mail, wid) = (Arc::clone(&self.asker), Arc::clone(&self.mail), id.clone());
        self.pending.insert(id.clone(), pending);
        Work {
            id,
            slot: Slot::Session,
            why: why.to_owned(),
            place: place.to_owned(),
            job: Box::new(move |halt: &Halt| {
                let r = asker.ask(&ask, halt);
                let v = r.as_ref().map_or_else(|e| json!({"error": e}), |o| json!({"stopped": o.stopped, "tokens": o.usage().sum()}));
                if let Ok(mut m) = mail.lock() {
                    m.insert(wid, Done::Session(r));
                }
                v
            }),
        }
    }

    /// A check queued for a check slot; sorter, gate, landing and acceptance checks go before whole checks
    /// (4-check-pool).
    fn check_work(&mut self, pending: Pending, place: &str, why: &str, f: CheckFn) {
        let id = self.next_id("c");
        let w = self.make_check(&id, place, why, f);
        self.pending.insert(id, pending);
        self.check_q.push_back(w);
    }

    fn make_check(&self, id: &str, place: &str, why: &str, f: CheckFn) -> Work {
        let (ctx, mail, wid) = (Arc::clone(&self.ctx), Arc::clone(&self.mail), id.to_owned());
        Work {
            id: id.to_owned(),
            slot: Slot::Check,
            why: why.to_owned(),
            place: place.to_owned(),
            job: Box::new(move |halt: &Halt| {
                let r = f(&ctx, &wid, halt);
                let v = r.as_ref().map_or_else(|e| json!({"error": e}), |c| json!({"passed": c.run.passed, "stopped": c.stopped}));
                if let Ok(mut m) = mail.lock() {
                    m.insert(wid, Done::Checked(r));
                }
                v
            }),
        }
    }

    /// Seams for gate checks: every join in `root` (applied, or in `extra`) whose item stays, with its header there.
    fn seams(&self, root: &Path, extra: &[String]) -> Vec<Seam> {
        let mut out = Vec::new();
        for j in self.plan.joins.iter().filter(|j| self.applied.contains_key(&j.id) || extra.contains(&j.id)) {
            if j.word == "file" || j.action == "remove" || !self.code().is_code(&j.file) {
                continue;
            }
            let src = read(&root.join(&j.file)).unwrap_or_default();
            if let Some(i) = self.code().find(&src, &j.word, &j.qual) {
                out.push(Seam { file: j.file.clone(), key: self.code().key(&i), header: self.code().header(&src, &i) });
            }
        }
        out
    }

    /// The areas that use the names of `escaping` changes (gate 2's reach: "an escaping one also in every package the
    /// map says uses it").
    fn reach(&self, root: &Path, names: &[String]) -> Vec<String> {
        if names.is_empty() {
            return Vec::new();
        }
        let areas = self.code().areas(root);
        let mut out: BTreeSet<String> = BTreeSet::new();
        for n in names {
            for u in self.code().users(root, &areas, n, &BTreeSet::new()) {
                out.insert(Code::area_of(&u.file));
            }
        }
        out.into_iter().collect()
    }

    // --- the line -----------------------------------------------------------------------------------------------

    /// A new state of the line from `texts` and `gone` checked on version `base`: the newest state copied, each file
    /// written (merged three ways when the line moved on since `base`). `None` when a file no longer merges.
    fn commit_on(&mut self, base: u64, texts: &BTreeMap<String, String>, gone: &[String]) -> Res<Option<u64>> {
        let mut merged = BTreeMap::new();
        for (f, t) in texts {
            if base == self.version {
                merged.insert(f.clone(), t.clone());
                continue;
            }
            let (b, o) = (read(&self.vdir(base).join(f)).unwrap_or_default(), read(&self.line().join(f)).unwrap_or_default());
            match work4::merge3(&self.run.join("merge"), f, &b, &o, t)? {
                Merged::Clean(x) | Merged::Lists(x) | Merged::LastWriter(x) => {
                    merged.insert(f.clone(), x);
                }
                Merged::Conflict(_) => return Ok(None),
            }
        }
        let v = self.version.saturating_add(1);
        let to = self.vdir(v);
        remove(&to)?;
        clone_dir(&self.line(), &to)?;
        for (f, t) in &merged {
            write(&to.join(f), t)?;
            self.touched.insert(f.clone());
        }
        for f in gone {
            if to.join(f).is_file() {
                std::fs::remove_file(to.join(f)).map_err(|e| e.to_string())?;
            }
            self.touched.insert(f.clone());
        }
        self.version = v;
        Ok(Some(v))
    }

    /// Joins taken out of the line (a planner changed or dropped them), in one new state.
    fn commit_joins_out(&mut self, out_now: &[Applied]) -> Res<()> {
        let scratch = self.run.join("joins-out");
        remove(&scratch)?;
        clone_dir(&self.line(), &scratch)?;
        let env = self.tidy_env();
        let (code, spec, fix) = (&self.ctx.code, &self.ctx.spec, self.ctx.import_fix.clone());
        let tidy = |root: &Path, f: &str| work4::tidy(code, spec, fix.as_deref(), root, f, &env);
        let mut texts = BTreeMap::new();
        let mut gone = Vec::new();
        for a in out_now.iter().rev() {
            work4::take_join(code, &scratch, a, &tidy)?;
        }
        for a in out_now {
            match read(&scratch.join(&a.spec.file)) {
                Ok(t) => {
                    texts.insert(a.spec.file.clone(), t);
                }
                Err(_) => gone.push(a.spec.file.clone()),
            }
        }
        remove(&scratch)?;
        let v = self.version;
        if let Some(n) = self.commit_on(v, &texts, &gone)? {
            self.joins_in.insert(n, out_now.iter().map(|a| format!("out {}", a.spec.id)).collect());
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Planning, gate 1, rules and release.
// ---------------------------------------------------------------------------------------------------------------

impl Pipe {
    /// The planner folder brought to the line's newest state, only while no planner runs (its path stays the same,
    /// so a planner's cache holds).
    fn sync_planner_folder(&self) -> Res<()> {
        let dir = self.run.join("planner");
        if self.planners.values().any(|s| self.is_busy(s)) && dir.exists() {
            return Ok(());
        }
        remove(&dir)?;
        clone_dir(&self.line(), &dir)
    }

    fn planner_ask(&mut self, who: &str, kind: &str, fid: &str, body: &str, repair: usize) -> Res<Work> {
        self.sync_planner_folder()?;
        let mode = match self.planners.get(who) {
            Some(s) => Mode::Resume(s.clone()),
            None => Mode::New(uuid()?),
        };
        let label = format!("planner-{}-{}", safe(who), self.seq.saturating_add(1));
        let ask = Ask { kind: "planner", model_key: "planner_model", label, prompt: format!("Run {}.\n\n{body}", Self::tag()), mode, cwd: self.run.join("planner") };
        Ok(self.session_work(ask, Pending::Planner { who: who.to_owned(), kind: kind.to_owned(), fid: fid.to_owned(), repair }, who, kind))
    }

    /// The box's planner: its own when it has one, else the top planner.
    fn planner_of(&self, b: &str) -> String {
        if self.planners.contains_key(b) { b.to_owned() } else { "top".to_owned() }
    }

    fn planner_free(&self, who: &str) -> bool {
        self.planners.get(who).is_none_or(|s| !self.is_busy(s)) && !self.pending.values().any(|p| matches!(p, Pending::Planner { who: w, .. } if w == who))
    }

    /// A finding queued for the planner of box `b` (section 6: a finding that touches a join goes to the box's
    /// planner); `waiting` places go on once it is answered.
    fn find(&mut self, b: &str, text: String, waiting: Vec<String>) {
        let who = self.planner_of(b);
        self.fseq = self.fseq.saturating_add(1);
        let fid = format!("f{}", self.fseq);
        for k in &waiting {
            if let Some(r) = self.rt.get_mut(k) {
                r.waits = true;
            }
        }
        self.rec.found.push(json!({"finding": fid, "to": who, "t": now(), "waiting": waiting, "text": text}));
        self.finding_wait.insert(fid.clone(), waiting);
        self.findings.push_back(Ask4 { who, fid, kind: "finding".to_owned(), repair: 0, body: text });
    }

    /// A planner's answer: parsed and checked against the whole plan; an answer that does not fit the form goes back
    /// up to twice.
    fn on_planner(&mut self, who: &str, kind: &str, fid: &str, repair: usize, o: &Out, ctl: &mut Ctl) -> Res<()> {
        let stop = step2::stop_of(o);
        write(&self.out.join(format!("planners/{}-{}-{repair}.answer.md", safe(who), safe(fid))), &o.result_text)?;
        if !o.session_id.is_empty() {
            self.planners.insert(who.to_owned(), o.session_id.clone());
        }
        let (delta, mut problems) = match last_json(&o.result_text) {
            Ok(v) => self.code().parse_plan(&v),
            Err(e) => (Plan::default(), vec![if e.is_empty() { "no ```json block".to_owned() } else { format!("the json block does not parse: {e}") }]),
        };
        if stop.is_none() {
            let mut whole = self.plan.clone();
            plan3::merge(&mut whole, &delta);
            problems.extend(plan3::plan_problems(&whole));
            if who != "top" {
                problems.extend(delta.places.iter().filter(|p| p.box_id != who).map(|p| format!("place `{}` is not in your box `{who}`", p.key)));
            }
        }
        self.rec.planners.push(json!({"who": who, "kind": kind, "finding": fid, "repair": repair, "stage": format!("{:?}", self.stage),
            "session": o.session_id, "t_spawn": o.t_spawn, "t_result": o.t_result, "stop": stop, "usage": o.usage().json(), "problems": problems}));
        if let Some(s) = stop {
            self.stop(format!("stopped: a planner stopped ({s})"));
            return Ok(());
        }
        if !problems.is_empty() {
            if repair >= 2 {
                self.stop(format!("stopped: the planner's answer did not fit the form after two repairs ({kind})"));
                return Ok(());
            }
            let body = format!("Your answer could not be used:\n- {}\n\nGive the whole answer again, corrected, in the same form.\n\n{}", problems.join("\n- "), self.code().plan_form());
            self.findings.push_front(Ask4 { who: who.to_owned(), fid: fid.to_owned(), kind: kind.to_owned(), repair: repair.saturating_add(1), body });
            return Ok(());
        }
        if kind == "plan" {
            self.plan = delta;
            if self.first {
                // One planner without levels (4-OD8): no box is planned again by a planner of its own.
                for b in &mut self.plan.boxes {
                    b.large = false;
                }
                self.fd.reader = if self.plan.joins.is_empty() { 3 } else { 1 };
            }
            let large: Vec<_> = self.plan.boxes.iter().filter(|b| b.large).cloned().collect();
            let areas: BTreeSet<String> = self.plan.places.iter().map(|p| Code::area_of(&p.file)).chain(self.plan.joins.iter().map(|j| Code::area_of(&j.file))).collect();
            if self.narrow && large.is_empty() && areas.len() <= 1 {
                self.narrowed = Some(plan3::plan_json(&self.plan));
                self.stop(format!("narrowed to lane 1: the top plan's places and joins lie in {} area(s) (rule 1, the gate looked at again)", areas.len()));
                return Ok(());
            }
            self.stage = if large.is_empty() { Stage::Gate } else { Stage::Boxes };
            for b in large {
                let part = if self.ctx.spec.lang == crate::job4::Lang::Go {
                    plan3::map_text(&self.ctx.code.go, &self.line(), &self.request, self.kn.map_bound, Some(&b.packages))
                } else {
                    self.code().map_text(&self.line(), &self.request, self.kn.map_bound)
                };
                let body = work4::box_body(self.code(), &self.request, &plan3::plan_json(&self.plan), &b, &part);
                self.findings.push_back(Ask4 { who: b.id.clone(), fid: format!("box-{}", b.id), kind: "box plan".to_owned(), repair: 0, body });
            }
        } else {
            self.take_delta(who, fid, delta, ctl)?;
        }
        if self.stage == Stage::Boxes && !self.findings.iter().any(|f| f.kind == "box plan") && !self.pending.values().any(|p| matches!(p, Pending::Planner { kind, .. } if kind == "box plan")) {
            self.stage = Stage::Gate;
        }
        Ok(())
    }

    /// A planner's change merged. A box planner's border joins go up to the top planner. A changed or dropped join on
    /// the line comes out (the gate puts the new text in). After release, landed places built on a changed join are
    /// re-opened, and a change to a join that crosses a released border is counted.
    fn take_delta(&mut self, who: &str, fid: &str, mut d: Plan, ctl: &mut Ctl) -> Res<()> {
        if who != "top" {
            let base = self.plan.clone();
            let (inner, border): (Vec<JoinSpec>, Vec<JoinSpec>) = d.joins.drain(..).partition(|j| j.boxes.iter().all(|x| x == who) && !base.joins.iter().any(|o| o.id == j.id && o.border()));
            d.joins = inner;
            if !border.is_empty() {
                let ids: BTreeSet<String> = border.iter().map(|j| j.id.clone()).collect();
                let rules: Vec<_> = d.rules.iter().filter(|r| ids.contains(&r.join)).cloned().collect();
                d.rules.retain(|r| !ids.contains(&r.join));
                let up = plan3::plan_json(&Plan { joins: border, rules, ..Plan::default() });
                let text = format!("The planner of box `{who}` needs these joins at its border, which only you write (with the rules it wrote on them):\n```json\n{}\n```", serde_json::to_string_pretty(&up).unwrap_or_default());
                self.find("", text, Vec::new());
            }
        }
        let before = self.plan.clone();
        let (changed, dropped) = plan3::merge(&mut self.plan, &d);
        let mut out_now = Vec::new();
        for id in changed.iter().chain(dropped.iter()) {
            self.probes.remove(id);
            if let Some(a) = self.applied.remove(id) {
                out_now.push(a);
            }
        }
        if !out_now.is_empty() {
            self.commit_joins_out(&out_now)?;
        }
        if self.released {
            let t = now();
            for p in &d.places {
                if self.ledger.place(&p.key).is_err() {
                    self.ledger.add(&p.key, t)?;
                    self.rt.entry(p.key.clone()).or_default();
                }
            }
            for k in &d.drop_places {
                if self.state(k) == Some(State::Ready) || self.state(k) == Some(State::Claimed) {
                    let running: Vec<String> = self.rt.get(k).map(|r| r.running.iter().cloned().collect()).unwrap_or_default();
                    for id in running {
                        ctl.stop(&id);
                    }
                    let g = self.ledger.claim(k, "planner", self.kn.lease_ms, now())?;
                    self.ledger.leave(k, g, "dropped by the planner", now())?;
                    if let Some(r) = self.rt.get_mut(k) {
                        r.end = "dropped by the planner".to_owned();
                        r.cont = None;
                    }
                    self.landing.retain(|p| p.key != *k);
                }
            }
            for id in changed.iter().chain(dropped.iter()) {
                let old = before.joins.iter().find(|j| j.id == *id).cloned();
                let new = self.plan.joins.iter().find(|j| j.id == *id).cloned();
                let Some(spec) = new.clone().or_else(|| old.clone()) else { continue };
                let version = self.ledger.joins(&json!({"join": id, "why": fid}), now())?;
                let names: BTreeSet<String> = [Some(&spec), old.as_ref()].into_iter().flatten().map(|j| j.qual.rsplit('.').next().unwrap_or_default().to_owned()).filter(|n| !n.is_empty()).collect();
                let mut reopened = Vec::new();
                let landed: Vec<String> = self.ledger.places.iter().filter(|(_, p)| p.state == State::Landed).map(|(k, _)| k.clone()).collect();
                for key in landed {
                    let Some(p) = self.spec(&key) else { continue };
                    let text = read(&self.line().join(&p.file)).unwrap_or_default();
                    let body = if p.qual.is_empty() { text } else { self.code().find(&text, self.code().func(), &p.qual).map(|i| i.text(&text).to_owned()).unwrap_or_default() };
                    if p.source == format!("rule {id}") || names.iter().any(|n| self.code().uses(&body, n)) {
                        self.reopen(&key, &format!("This place was re-opened: join `{id}` changed after it landed ({fid}).\n\n"))?;
                        reopened.push(key);
                    }
                }
                // D84 (kept in v2): work on a place whose join changes is cancelled at once, not finished; a place
                // that passed and waits to land is still work.
                let mut cancelled = Vec::new();
                let in_work: Vec<String> = self.plan.places.iter().map(|p| p.key.clone()).filter(|k| self.state(k) == Some(State::Claimed) && !reopened.contains(k)).collect();
                for key in in_work {
                    let Some(p) = self.spec(&key) else { continue };
                    let text = read(&self.line().join(&p.file)).unwrap_or_default();
                    let body = if p.qual.is_empty() { text } else { self.code().find(&text, self.code().func(), &p.qual).map(|i| i.text(&text).to_owned()).unwrap_or_default() };
                    if p.source == format!("rule {id}") || names.iter().any(|n| self.code().uses(&body, n)) {
                        let running: Vec<String> = self.rt.get(&key).map(|r| r.running.iter().cloned().collect()).unwrap_or_default();
                        for w in running {
                            ctl.stop(&w);
                        }
                        self.landing.retain(|x| x.key != key);
                        for b in &mut self.batches {
                            b.retain(|x| x.key != key);
                        }
                        self.redo(&key, &format!("Join `{id}` changed while this place was worked ({fid}); the work was cancelled at once. Start from the place and the joins as they are now.\n\n"));
                        cancelled.push(key);
                    }
                }
                let boxes: BTreeSet<String> = spec.boxes.iter().chain(old.iter().flat_map(|o| o.boxes.iter())).cloned().collect();
                self.rec.border_changes.push(json!({"join": id, "t": now(), "finding": fid, "version": version, "boxes": boxes, "crosses_border": boxes.len() > 1,
                    "action": if new.is_none() { "dropped" } else if old.is_none() { "added" } else { "changed" }, "reopened": reopened, "cancelled": cancelled}));
            }
            if self.first && !(changed.is_empty() && dropped.is_empty()) {
                // A writer's own copy predates the change: it takes no new place; new writers start from the line.
                for w in self.fd.writers.values_mut().filter(|w| w.alive) {
                    w.alive = false;
                    w.queue.clear();
                    "a join changed under its copy".clone_into(&mut w.why_ended);
                }
            }
        }
        let answers: Vec<String> = d.decisions.iter().filter_map(|x| x.get("answer").and_then(Value::as_str)).map(|a| format!("- {a}")).collect();
        if let Some(waiting) = self.finding_wait.remove(fid) {
            for k in waiting {
                if let Some(r) = self.rt.get_mut(&k) {
                    r.waits = false;
                    r.note = if answers.is_empty() { "The planner changed the plan; the joins below are as they are now.\n\n".to_owned() } else { format!("The planner's answer:\n{}\n\n", answers.join("\n")) };
                }
            }
        }
        Ok(())
    }

    /// A landed place re-opened: back to the ready set, made again from a fresh site with `account`.
    fn reopen(&mut self, key: &str, account: &str) -> Res<()> {
        self.ledger.reopen(key, account.lines().next().unwrap_or_default(), now())?;
        self.first_back(key)?;
        if let Some(r) = self.rt.get_mut(key) {
            r.account = account.to_owned();
            r.worker_tries = 0;
            r.special_tries = 0;
            r.session = None;
            r.cont = None;
            r.held = None;
            r.end.clear();
        }
        if let Some(area) = self.spec(key).map(|p| Code::area_of(&p.file))
            && let Some(s) = self.sites.get_mut(&area)
        {
            s.stale = true;
        }
        self.event("reopen", json!({"place": key, "why": account.trim()}));
        Ok(())
    }

    /// The `first` (or `last`) joins not yet on the line, put into a copy of it and sent to gate 1's check: the
    /// seams built against their users, and the existing tests of every area that uses them (section 8). Gives
    /// false when there is nothing to check.
    fn gate_start(&mut self, stage: &str) -> Res<bool> {
        let ids: Vec<JoinSpec> = self.plan.joins.iter().filter(|j| j.stage == stage && !self.applied.contains_key(&j.id)).cloned().collect();
        if ids.is_empty() {
            return Ok(false);
        }
        let v = self.version;
        let scratch = self.run.join(format!("gate-{}", self.seq.saturating_add(1)));
        remove(&scratch)?;
        clone_dir(&self.vdir(v), &scratch)?;
        let env = self.tidy_env();
        let mut applied = Vec::new();
        let mut bad = Vec::new();
        {
            let (code, spec, fix) = (&self.ctx.code, &self.ctx.spec, self.ctx.import_fix.clone());
            let tidy = |root: &Path, f: &str| work4::tidy(code, spec, fix.as_deref(), root, f, &env);
            for j in &ids {
                match work4::put_join(code, &scratch, j, &tidy) {
                    Ok(a) => applied.push(a),
                    Err(e) => bad.push((j.clone(), e)),
                }
            }
        }
        if !bad.is_empty() {
            for (j, e) in bad {
                let b = if j.border() { String::new() } else { j.boxes.first().cloned().unwrap_or_default() };
                self.find(&b, format!("The program could not put join `{}` into the code: {e}. Write it again exactly.", j.id), Vec::new());
            }
            remove(&scratch)?;
            return Ok(false);
        }
        let files: BTreeSet<String> = ids.iter().map(|j| j.file.clone()).collect();
        let (mut texts, mut gone) = (BTreeMap::new(), Vec::new());
        for f in files {
            match read(&scratch.join(&f)) {
                Ok(t) => {
                    texts.insert(f, t);
                }
                Err(_) => gone.push(f),
            }
        }
        let names: Vec<String> = ids.iter().filter(|j| j.word != "file").map(|j| j.qual.rsplit('.').next().unwrap_or_default().to_owned()).collect();
        let reach = self.reach(&self.vdir(v), &names);
        let id_list: Vec<String> = ids.iter().map(|j| j.id.clone()).collect();
        let seams = self.seams(&scratch, &id_list);
        let (base, t2, g2) = (self.vdir(v), texts.clone(), gone.clone());
        self.check_work(
            Pending::Gate { stage: stage.to_owned(), ids: id_list, texts, gone, version: v, applied, scratch },
            "",
            &format!("gate 1 ({stage} joins)"),
            Box::new(move |ctx, id, halt| ctx.checks(&ctx.folder(id), &base, &t2, &g2, &reach, &seams, halt)),
        );
        self.gate_running = true;
        Ok(true)
    }

    /// Gate 1's result. Tests that fail only at the plan's own places are expected to fail until those places land
    /// (`4-gate1-tests`); any other failure goes back to the planners of the joins, `kp` times, then the run stops.
    #[allow(clippy::too_many_arguments)]
    fn on_gate(&mut self, stage: &str, ids: &[String], texts: &BTreeMap<String, String>, gone: &[String], version: u64, applied: Vec<Applied>, scratch: &Path, c: &Checked) -> Res<()> {
        self.gate_running = false;
        if let Some(t) = &c.timed_out {
            self.stop(format!("stopped: gate 1's check reached its limit ({t})"));
            return Ok(());
        }
        if c.stopped {
            return Ok(());
        }
        let last = c.run.steps.last().map(|s| s.name.clone()).unwrap_or_default();
        let traced = self.ctx.trace(scratch, &c.output);
        let places: BTreeSet<String> = self.plan.places.iter().map(|p| p.key.clone()).collect();
        let place_files: BTreeSet<String> = self.plan.places.iter().map(|p| p.file.clone()).collect();
        let expected = !c.run.passed
            && last.contains("test")
            && !traced.is_empty()
            && traced.iter().all(|(f, w, q)| places.contains(&PlaceSpec::key_of(f, if w == self.code().func() { q } else { "" })) || place_files.contains(f));
        self.rec.gates.push(json!({"stage": stage, "joins": ids, "version": version, "passed": c.run.passed, "expected_failures": expected, "traced": traced, "check": c.json(), "t": now()}));
        remove(scratch)?;
        if c.run.passed || expected {
            let fixed = c.texts.clone();
            let mut all = texts.clone();
            all.extend(fixed);
            match self.commit_on(version, &all, gone)? {
                Some(v) => {
                    self.joins_in.insert(v, ids.to_vec());
                    for a in applied {
                        self.applied.insert(a.spec.id.clone(), a);
                    }
                    self.ledger.joins(&json!({"applied": ids, "stage": stage, "line_version": v}), now())?;
                }
                None => return Ok(()),
            }
            if stage == "first" {
                if self.first && (self.fd.reader < 3 || !self.planners_quiet()) {
                    return Ok(());
                }
                self.list_rules();
                self.release()?;
            }
            return Ok(());
        }
        let n = self.gate_tries.entry(stage.to_owned()).or_insert(0);
        *n = n.saturating_add(1);
        if *n >= self.kn.kp {
            self.stop(format!("stopped: the plan did not build ({stage} joins, {} tries): {}", self.kn.kp, c.run.feedback()));
            return Ok(());
        }
        let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for j in self.plan.joins.iter().filter(|j| ids.contains(&j.id)) {
            let b = if j.border() { String::new() } else { j.boxes.first().cloned().unwrap_or_default() };
            by.entry(self.planner_of(&b)).or_default().push(j.id.clone());
        }
        for (who, js) in by {
            let b = if who == "top" { String::new() } else { who };
            self.find(&b, format!("The program put these joins into a copy of the code and built them against their users with the existing tests: {}. The check failed:\n{}\n\nChange the joins (or the plan) so that they build.", js.join(", "), c.run.feedback()), Vec::new());
        }
        Ok(())
    }

    /// Rules list their places (a program, section 4.1): every user of the rule's name in the rule's boxes becomes a
    /// place; a user outside every box, or a user that is not a function, is a found place touching a join.
    fn list_rules(&mut self) {
        let root = self.line();
        let areas = self.code().areas(&root);
        let rules: Vec<_> = self.plan.rules.iter().filter(|r| !self.rules_listed.contains(&format!("{}:{}", r.join, r.name))).cloned().collect();
        let mut outside: Vec<Found> = Vec::new();
        let skip: BTreeSet<(String, String)> = self.plan.joins.iter().map(|j| (j.file.clone(), format!("{} {}", j.word, j.qual))).collect();
        for r in &rules {
            self.rules_listed.insert(format!("{}:{}", r.join, r.name));
            for u in self.code().users(&root, &areas, &r.name, &skip) {
                let box_id = self.box_of(&u.file);
                if box_id.is_some() && !r.boxes.is_empty() && !box_id.as_ref().is_some_and(|b| r.boxes.contains(b)) {
                    continue;
                }
                let func = u.word == self.code().func();
                if !func || box_id.is_none() {
                    let src = read(&root.join(&u.file)).unwrap_or_default();
                    let text = self.code().find(&src, &u.word, &u.qual).map(|i| i.text(&src).to_owned()).unwrap_or_default();
                    outside.push(Found { file: u.file.clone(), word: u.word.clone(), qual: u.qual, text, why: format!("rule `{}` lists it as a user of `{}`", r.join, r.name), header: false });
                    continue;
                }
                let key = PlaceSpec::key_of(&u.file, &u.qual);
                if self.plan.places.iter().any(|p| p.key == key) {
                    continue;
                }
                self.plan.places.push(PlaceSpec { key, file: u.file.clone(), qual: u.qual, box_id: box_id.unwrap_or_default(), what: r.what.clone(), after: Vec::new(), source: format!("rule {}", r.join) });
            }
        }
        if !outside.is_empty() {
            let mut text = "Rules listed these users outside every box, or users that are not functions (a shared item). Each touches a join. Add boxes, joins or places, or refuse each.\n\n".to_owned();
            for f in &outside {
                text.push_str(&format!("- `{} {}` in {}: {}\n", f.word, f.qual, f.file, f.why));
            }
            self.find("", text, Vec::new());
        }
    }

    /// Release (`3-release`, carried as `4-release`): every box at once, once the `first` joins passed gate 1 and the
    /// rules listed their places; places the planner adds later join the ledger as they come.
    fn release(&mut self) -> Res<()> {
        let t = now();
        for p in self.plan.places.clone() {
            if self.ledger.place(&p.key).is_err() {
                self.ledger.add(&p.key, t)?;
                self.rt.entry(p.key.clone()).or_default();
            }
        }
        if !self.released {
            self.released = true;
            self.stage = Stage::Work;
            self.event("release", json!({"places": self.plan.places.len(), "boxes": self.plan.boxes.len(), "line_version": self.version}));
        }
        Ok(())
    }

    /// A place's box is open to work: its `first` joins are on the line and its doubtful joins passed their probes.
    fn box_open(&self, b: &str) -> bool {
        self.plan.joins.iter().filter(|j| j.boxes.iter().any(|x| x == b) && j.stage == "first").all(|j| self.applied.contains_key(&j.id) && (!j.doubtful || self.first || self.probes.get(&j.id).is_some_and(|s| s == "passed")))
    }

    /// The probe of doubtful join `j` (4-probe): the strongest model writes the smallest place built on it in a copy
    /// of the line, which the sorter checks.
    fn probe_work(&mut self, j: &JoinSpec) -> Res<Work> {
        let cwd = self.run.join(format!("probe-{}", safe(&j.id)));
        remove(&cwd)?;
        clone_dir(&self.line(), &cwd)?;
        let plan = Plan { joins: vec![j.clone()], ..Plan::default() };
        let md = work4::joins_md(&plan, &self.applied.keys().cloned().collect(), j.boxes.first().map_or("", String::as_str), self.code().ext());
        let body = format!(
            "Write the smallest change that uses this join as the plan means it to be used, in one of the files that will use it. {}\n\n{}",
            work4::checks_md(self.code(), &self.ctx.spec, &j.file),
            step2::FORM
        );
        self.probes.insert(j.id.clone(), "running".to_owned());
        let ask = Ask { kind: "probe", model_key: "probe_model", label: format!("probe-{}-{}", safe(&j.id), self.seq.saturating_add(1)), prompt: format!("Run {}.\n\n{}", Self::tag(), work4::probe_body(&md, &body)), mode: Mode::New(uuid()?), cwd: cwd.clone() };
        Ok(self.session_work(ask, Pending::Probe { join: j.id.clone(), cwd }, &j.id, "probe of a doubtful join"))
    }

    fn on_probe(&mut self, join: &str, cwd: &Path, o: &Out) -> Res<()> {
        let texts = step2::stop_of(o).map_or_else(
            || gosort::parse(&o.result_text).and_then(|a| work4::replaced(cwd, &a.edits, true)).map(|m| m.into_iter().map(|(f, (_, after))| (f, after)).collect::<BTreeMap<_, _>>()),
            Err,
        );
        self.rec.probes.push(json!({"join": join, "session": o.session_id, "usage": o.usage().json(), "answer": texts.as_ref().map_or_else(|e| json!({"error": e}), |t| json!(t.keys().collect::<Vec<_>>()))}));
        match texts {
            Ok(t) if !t.is_empty() => {
                let (base, seams) = (self.line(), self.seams(&self.line(), &[]));
                self.check_work(Pending::ProbeCheck { join: join.to_owned() }, join, "probe check", Box::new(move |ctx, id, halt| ctx.checks(&ctx.folder(id), &base, &t, &[], &[], &seams, halt)));
            }
            Ok(_) | Err(_) => self.probe_failed(join, "the probe gave no change that applies"),
        }
        remove(cwd)
    }

    fn probe_failed(&mut self, join: &str, why: &str) {
        self.probes.insert(join.to_owned(), "failed".to_owned());
        let j = self.plan.joins.iter().find(|j| j.id == join).cloned();
        let (b, second) = j.map_or_else(|| (String::new(), String::new()), |j| (if j.border() { String::new() } else { j.boxes.first().cloned().unwrap_or_default() }, j.second_route));
        self.find(&b, format!("Doubtful join `{join}` was probed small before anything was built on it, and the probe failed: {why}\nYour second route for it: {second}\nChange the join (or take the second route)."), Vec::new());
    }

    /// The acceptance session (4-acceptance): tests from the request, by a session that writes nothing else.
    fn acceptance_work(&mut self) -> Res<Work> {
        self.acceptance_asked = true;
        let places: String = self.plan.places.iter().map(|p| format!("- `{}`: {}\n", p.key, p.what)).collect();
        let body = work4::acceptance_body(self.code(), &self.request, &plan3::plan_json(&self.plan), &places);
        self.sync_planner_folder()?;
        let ask = Ask { kind: "acceptance", model_key: "acceptance_model", label: format!("acceptance-{}", self.seq.saturating_add(1)), prompt: format!("Run {}.\n\n{body}", Self::tag()), mode: Mode::New(uuid()?), cwd: self.run.join("planner") };
        Ok(self.session_work(ask, Pending::Acceptance, "", "acceptance checks"))
    }

    fn on_acceptance(&mut self, o: &Out) {
        let mut problems = Vec::new();
        if let Some(s) = step2::stop_of(o) {
            problems.push(s);
        }
        let v = last_json(&o.result_text).unwrap_or(Value::Null);
        let test_file = |f: &str| crate::job4::is_test_file(self.ctx.spec.lang, f) && !self.ctx.fixed.join(f).exists();
        for t in v.get("tests").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
            let s = |k: &str| t.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_owned();
            let list = |k: &str| t.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>()).unwrap_or_default();
            let (file, names) = (s("file"), list("names"));
            if !test_file(&file) || names.is_empty() || s("text").is_empty() {
                problems.push(format!("test `{file}` was set aside (not a new test file, or no names)"));
                continue;
            }
            self.accept.push(AcceptTest { file, text: s("text"), names, places: list("places") });
        }
        self.rec.acceptance.push(json!({"session": o.session_id, "usage": o.usage().json(), "tests": self.accept.iter().map(|a| json!({"file": a.file, "names": a.names, "places": a.places})).collect::<Vec<_>>(), "problems": problems}));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Places: rule 10, sites, attempts, the sorter, the specialist.
// ---------------------------------------------------------------------------------------------------------------

/// The mean of measured milliseconds, once there is one.
fn mean(xs: &[u64]) -> Option<u64> {
    xs.iter().sum::<u64>().checked_div(u64::try_from(xs.len()).unwrap_or(u64::MAX))
}

impl Pipe {
    fn is_busy(&self, s: &str) -> bool {
        self.busy.values().any(|x| x == s)
    }

    fn site_dir(&self, area: &str) -> PathBuf {
        self.run.join(format!("sites/{}", safe(if area.is_empty() { "root" } else { area })))
    }

    fn site_now(&self, area: &str) -> SiteNow {
        match self.sites.get(area) {
            Some(s) if s.loading.is_some() => SiteNow::Loading(now().saturating_sub(s.loading.as_ref().map_or(0, |l| l.1))),
            Some(s) if s.loader.is_some() && !s.stale => SiteNow::Fresh,
            Some(s) if s.loader.is_some() => SiteNow::Stale,
            _ => SiteNow::Unloaded,
        }
    }

    /// Rule 10's rates, measured on the job (`4-rule10`).
    fn rates(&self) -> Rates {
        Rates { load: mean(&self.load_ms).or(self.prior.load), fork: mean(&self.fork_ms).or(self.prior.fork), cold: mean(&self.cold_ms).or(self.prior.cold) }
    }

    /// A place is open while it is neither landed nor out of the loop.
    fn open(&self, key: &str) -> bool {
        !matches!(self.state(key), Some(State::Landed | State::Left)) && self.rt.get(key).is_none_or(|r| r.end.is_empty())
    }

    fn last_box(&self, b: &str) -> bool {
        self.plan.boxes.iter().any(|x| x.id == b && x.last)
    }

    /// Places ready to start, doubtful joins' places first (part 4a): in the ready set, not waiting, their box
    /// open, the places before them landed; a `last` box's places once every other place is done, one at a time.
    fn ready(&self) -> Vec<String> {
        if !self.released {
            return Vec::new();
        }
        let doubtful: BTreeSet<String> = self.plan.joins.iter().filter(|j| j.doubtful).map(|j| j.id.clone()).collect();
        let first: BTreeSet<String> = self.plan.places.iter().filter(|p| p.source.strip_prefix("rule ").is_some_and(|j| doubtful.contains(j))).map(|p| p.key.clone()).collect();
        let others_open = self.plan.places.iter().any(|p| !self.last_box(&p.box_id) && self.open(&p.key));
        let last_running = self.plan.places.iter().any(|p| self.last_box(&p.box_id) && self.state(&p.key) == Some(State::Claimed));
        plan3::order(&self.plan.places, &first)
            .into_iter()
            .filter(|k| {
                let (Some(p), Some(r)) = (self.spec(k), self.rt.get(k)) else { return false };
                self.state(k) == Some(State::Ready)
                    && !r.waits
                    && r.running.is_empty()
                    && r.cont.is_none()
                    && r.early_answer.is_none()
                    && self.box_open(&p.box_id)
                    && p.after.iter().all(|a| self.state(a) == Some(State::Landed))
                    && (!self.last_box(&p.box_id) || (!others_open && !last_running))
            })
            .collect()
    }

    /// The session a chain continues in (`3-chain`): the one that landed the place before; for a `last` box, the
    /// one that landed its latest place.
    fn chain_session(&self, spec: &PlaceSpec) -> Option<(String, PathBuf)> {
        let by = spec.after.iter().rev().find_map(|a| self.rt.get(a).and_then(|r| r.landed_by.clone()));
        let by = by.or_else(|| {
            if !self.last_box(&spec.box_id) {
                return None;
            }
            self.ledger.landed.iter().rev().find(|k| self.spec(k).is_some_and(|p| p.box_id == spec.box_id)).and_then(|k| self.rt.get(k).and_then(|r| r.landed_by.clone()))
        });
        by.filter(|(s, _)| !self.is_busy(s))
    }

    /// A loader for `area` (part 3): the site folder made again from the newest line, the site record read once.
    fn loader_work(&mut self, area: &str, ahead: bool) -> Res<Work> {
        let dir = self.site_dir(area);
        copy_fresh(&self.line(), &dir)?;
        let places: Vec<PlaceSpec> = self.plan.places.iter().filter(|p| Code::area_of(&p.file) == area && self.open(&p.key)).cloned().collect();
        let refs: Vec<&PlaceSpec> = places.iter().collect();
        let sample = places.first().map_or_else(|| format!("{area}/x.{}", self.code().ext()), |p| p.file.clone());
        let checks = work4::checks_md(self.code(), &self.ctx.spec, &sample);
        let (record, sources) = self.code().site_record(&dir, area, &refs, &self.kn.conv, &checks);
        let n = self.sites.get(area).map_or(0, |s| s.loads).saturating_add(1);
        let label = format!("loader-{}-{n}", safe(if area.is_empty() { "root" } else { area }));
        let ask = Ask { kind: "loader", model_key: "model", label, prompt: format!("Run {}.\n\n{}", Self::tag(), crate::prompts::loader(&record)), mode: Mode::New(uuid()?), cwd: dir };
        let w = self.session_work(ask, Pending::Loader { area: area.to_owned() }, area, if ahead { "loading ahead" } else { "loading" });
        let s = self.sites.entry(area.to_owned()).or_default();
        s.loading = Some((w.id.clone(), now()));
        s.loads = n;
        s.sources = sources;
        s.stale = false;
        s.ahead = ahead;
        Ok(w)
    }

    fn on_loader(&mut self, area: &str, label: &str, o: &Out) {
        let stop = step2::stop_of(o);
        let dir = self.site_dir(area);
        let reads: Vec<String> = step2::reads_of(&self.out.join(format!("streams/{label}.stream")), &dir).into_iter().map(|r| r.split(" (").next().unwrap_or_default().to_owned()).collect();
        let ms = o.t_result.unwrap_or(o.t_exit).saturating_sub(o.t_spawn);
        let s = self.sites.entry(area.to_owned()).or_default();
        s.loading = None;
        if stop.is_none() {
            s.loader = Some(o.session_id.clone());
            s.sources.extend(reads);
            self.load_ms.push(ms);
        }
        let ahead = s.ahead;
        self.rec.loaders.push(json!({"site": area, "label": label, "session": o.session_id, "ahead": ahead, "stop": stop, "ms": ms, "usage": o.usage().json()}));
    }

    /// A worker's message: the joins, the entries landed at its site, its place as its folder shows it, the checks,
    /// what it is told.
    fn worker_prompt(&self, spec: &PlaceSpec, cwd: &Path) -> String {
        let src = read(&cwd.join(&spec.file)).unwrap_or_default();
        let item = if spec.qual.is_empty() { None } else { self.code().find(&src, self.code().func(), &spec.qual) };
        let text = item.as_ref().map(|i| (i.line, i.text(&src)));
        let applied: BTreeSet<String> = self.applied.keys().cloned().collect();
        let joins = work4::joins_md(&self.plan, &applied, &spec.box_id, self.code().ext());
        let area = Code::area_of(&spec.file);
        let entries: Vec<(String, Value)> = self.ledger.landed_entries().into_iter().filter(|(k, _)| self.spec(k).is_some_and(|p| Code::area_of(&p.file) == area)).collect();
        let checks = work4::checks_md(self.code(), &self.ctx.spec, &spec.file);
        let r = self.rt.get(&spec.key).cloned().unwrap_or_default();
        work4::worker_body(self.code(), spec, text, &joins, &step2::entries_text(&entries), &checks, &format!("{}{}", r.account, r.note))
    }

    /// An attempt at `key` as work: claimed in the ledger (an attempt in excess shares the claim), recorded, sent.
    #[allow(clippy::too_many_arguments)]
    fn start_attempt(&mut self, key: &str, who: &'static str, how: &'static str, mode: Mode, cwd: PathBuf, prompt: String) -> Res<Work> {
        let n = self.rt.get(key).map_or(0, |r| r.attempts.len()).saturating_add(1);
        let label = format!("{who}-{}-{n}", safe(key));
        let excess = who == "second";
        let generation = if excess { self.rt.get(key).map_or(0, |r| r.generation) } else { self.ledger.claim(key, &label, self.kn.lease_ms, now())? };
        let session = match &mode {
            Mode::New(s) | Mode::Fork(_, s) | Mode::Resume(s) => s.clone(),
        };
        let model_key = if who == "worker" { "model" } else { "specialist_model" };
        let ask = Ask { kind: who, model_key, label: label.clone(), prompt, mode, cwd: cwd.clone() };
        let w = self.session_work(ask, Pending::Worker { key: key.to_owned(), attempt: n.saturating_sub(1) }, key, if excess { "a second attempt (rule 12)" } else { "a place" });
        let jv = self.ledger.joins_version;
        let r = self.rt.entry(key.to_owned()).or_default();
        r.generation = generation;
        r.running.insert(w.id.clone());
        r.note.clear();
        r.attempts.push(Attempt { label, who, how, session, cwd, generation, joins_version: jv, excess, t0: now(), ..Attempt::default() });
        Ok(w)
    }

    /// A ready place started by rule 10: along its chain; else a fork of its fresh site, a wait for a load under
    /// way, a load, or a cold worker, whichever finishes soonest by the measured rates.
    fn start_place(&mut self, key: &str) -> Res<Option<Work>> {
        let Some(spec) = self.spec(key) else { return Ok(None) };
        let area = Code::area_of(&spec.file);
        if let Some((s, cwd)) = self.chain_session(&spec) {
            let prompt = self.worker_prompt(&spec, &cwd);
            return self.start_attempt(key, "worker", "chain", Mode::Resume(s), cwd, prompt).map(Some);
        }
        match dispatch4::soonest(self.site_now(&area), &self.rates()) {
            Start::Fork => {
                let Some(loader) = self.sites.get(&area).and_then(|s| s.loader.clone()) else { return Ok(None) };
                let cwd = self.site_dir(&area);
                let prompt = format!("Run {}.\n\n{}", Self::tag(), self.worker_prompt(&spec, &cwd));
                let w = self.start_attempt(key, "worker", "fork", Mode::Fork(loader, uuid()?), cwd, prompt)?;
                if let Some(s) = self.sites.get_mut(&area) {
                    s.running = s.running.saturating_add(1);
                }
                Ok(Some(w))
            }
            Start::AwaitLoad => Ok(None),
            Start::Load if self.sites.get(&area).is_none_or(|s| s.running == 0 && s.loading.is_none()) => self.loader_work(&area, false).map(Some),
            Start::Load => Ok(None),
            Start::Cold => {
                let cwd = self.fresh_copy(&format!("cold/{}-{}", safe(key), self.seq.saturating_add(1)))?;
                let prompt = format!("Run {}.\n\n{}", Self::tag(), self.worker_prompt(&spec, &cwd));
                self.start_attempt(key, "worker", "cold", Mode::New(uuid()?), cwd, prompt).map(Some)
            }
        }
    }

    /// A copy of the newest line under the run folder, for a session that needs its own.
    fn fresh_copy(&self, rel: &str) -> Res<PathBuf> {
        let d = self.run.join(rel);
        copy_fresh(&self.line(), &d)?;
        Ok(d)
    }

    /// What a place does next in the session it holds: feedback (rule 9), or the specialist.
    fn start_cont(&mut self, key: &str) -> Res<Option<Work>> {
        let Some(r) = self.rt.get(key).cloned() else { return Ok(None) };
        let Some(c) = r.cont.clone() else { return Ok(None) };
        let Some(spec) = self.spec(key) else { return Ok(None) };
        let who = r.attempts.last().map_or("worker", |a| if a.who == "specialist" { "specialist" } else { "worker" });
        let w = match c {
            Cont::Feedback(text) => {
                let Some((s, cwd)) = r.session.clone() else {
                    if let Some(x) = self.rt.get_mut(key) {
                        x.cont = None;
                    }
                    return Ok(None);
                };
                if self.is_busy(&s) {
                    return Ok(None);
                }
                self.start_attempt(key, who, "feedback", Mode::Resume(s), cwd, format!("{text}{}", r.note))?
            }
            Cont::Specialist => {
                let rel = format!("special/{}-{}", safe(key), self.seq.saturating_add(1));
                let cwd = match self.fd.writer_of.get(key).and_then(|w| self.fd.writers.get(w)).filter(|_| self.first).map(|w| w.own.clone()) {
                    // The first design: one fresh, stronger session in its own copy (D87), made from the writer's.
                    Some(own) => {
                        let d = self.run.join(&rel);
                        copy_fresh(&own, &d)?;
                        d
                    }
                    None => self.fresh_copy(&rel)?,
                };
                let failed: String = r.attempts.iter().filter(|a| !a.thrown).map(|a| format!("- {}: {}\n", a.label, if a.feedback.is_empty() { a.problem.clone().unwrap_or_default() } else { a.feedback.clone() })).collect();
                let prompt = format!(
                    "Run {}.\n\nYou are a specialist for one place in this repository. A worker tried this place {} times and every attempt failed. Start from its attempts and the failing checks below; do not start blank.\n\n{failed}\n---\n\n{}",
                    Self::tag(),
                    r.worker_tries,
                    self.worker_prompt(&spec, &cwd)
                );
                self.start_attempt(key, "specialist", "specialist", Mode::New(uuid()?), cwd, prompt)?
            }
        };
        if let Some(x) = self.rt.get_mut(key) {
            x.cont = None;
        }
        Ok(Some(w))
    }

    /// A worker's (or specialist's) answer came back.
    fn on_worker(&mut self, key: &str, attempt: usize, o: Out, ctl: &mut Ctl) -> Res<()> {
        let Some(a) = self.rt.get_mut(key).and_then(|r| r.attempts.get_mut(attempt)) else { return Ok(()) };
        a.usage = o.usage();
        a.t1 = now();
        if !o.session_id.is_empty() {
            a.session.clone_from(&o.session_id);
        }
        let (how, ms, thrown, cwd, generation, early_on) = (a.how, a.t1.saturating_sub(a.t0), a.thrown, a.cwd.clone(), a.generation, a.early_on.clone());
        let area = self.spec(key).map(|p| Code::area_of(&p.file)).unwrap_or_default();
        if how == "fork"
            && let Some(s) = self.sites.get_mut(&area)
        {
            s.running = s.running.saturating_sub(1);
        }
        let stop = step2::stop_of(&o);
        if stop.is_none() {
            match how {
                "fork" => self.fork_ms.push(ms),
                "cold" => self.cold_ms.push(ms),
                NEW_WRITER => self.fd.new_ms.push(ms),
                NEXT_PLACE => self.fd.warm_ms.push(ms),
                _ => {}
            }
        }
        if self.first {
            self.writer_after(key, stop.as_deref(), &o);
        }
        if thrown {
            return Ok(());
        }
        if let Some(s) = stop {
            if let Some(a) = self.rt.get_mut(key).and_then(|r| r.attempts.get_mut(attempt)) {
                a.stop = Some(s.clone());
            }
            if s == dispatch4::STOPPED || self.rt.get(key).is_some_and(|r| !r.running.is_empty()) {
                return Ok(());
            }
            // A stall (2-OD11): fenced; the place goes back to the ready set with an account.
            let account = json!({"stop": s, "attempts": self.rt.get(key).map_or(0, |r| r.attempts.len())});
            if self.ledger.fence(key, generation, &s, &account, now()).is_ok()
                && let Some(r) = self.rt.get_mut(key)
            {
                r.session = None;
                r.cont = None;
                r.account = format!("The worker before you at this place stopped ({s}); its place came back to the ready set. Start from the place as it is now.\n\n");
            }
            return Ok(());
        }
        if let Some(r) = self.rt.get_mut(key) {
            r.session = Some((o.session_id.clone(), cwd));
        }
        if let Some(q) = early_on
            && self.state(&q) != Some(State::Landed)
        {
            if let Some(r) = self.rt.get_mut(key) {
                r.early_answer = Some((attempt, o));
            }
            return Ok(());
        }
        self.take_answer(key, attempt, &o, ctl)
    }

    /// An answer applied in the attempt's own folder and merged onto the newest line, then sent to the sorter.
    fn take_answer(&mut self, key: &str, attempt: usize, o: &Out, ctl: &mut Ctl) -> Res<()> {
        let (Some(spec), Some(a)) = (self.spec(key), self.rt.get(key).and_then(|r| r.attempts.get(attempt)).cloned()) else { return Ok(()) };
        let v = last_json(&o.result_text).ok();
        let no_change = v.as_ref().and_then(|v| v.get("no_change")).and_then(Value::as_str).map(str::to_owned);
        let parsed = if no_change.is_some() { Ok((Vec::new(), v.as_ref().and_then(|v| v.get("entry").cloned()))) } else { gosort::parse(&o.result_text).map(|x| (x.edits, x.entry)) };
        write(&self.out.join(format!("proposals/{}.md", a.label)), &o.result_text)?;
        let (edits, entry) = match parsed {
            Ok(x) => x,
            Err(e) => return self.failed(key, attempt, false, &e, ctl),
        };
        let area = Code::area_of(&spec.file);
        let (entry_v, _problems) = work4::check_entry(self.code(), &a.cwd, &area, entry.as_ref());
        let reads: Vec<String> = step2::reads_of(&self.out.join(format!("streams/{}.stream", a.label)), &a.cwd).into_iter().map(|r| r.split(" (").next().unwrap_or_default().to_owned()).collect();
        if self.ledger.reads(key, a.generation, &reads, now()).is_err() {
            return Ok(());
        }
        let texts = if no_change.is_some() {
            let path = if self.first { a.cwd.join(&spec.file) } else { self.line().join(&spec.file) };
            BTreeMap::from([(spec.file.clone(), read(&path).unwrap_or_default())])
        } else {
            match work4::apply(self.code(), &a.cwd, &spec, &edits) {
                Ok(p) => p.texts,
                Err(msg) if msg.contains("outside your place") => {
                    let found = work4::outside_items(self.code(), &a.cwd, &spec, &edits);
                    let mut text = format!("The worker at `{key}` needs shared items outside its place (a shared item is a join; only a planner adds one). Add each as a join, or refuse it and say how the place does without:\n\n");
                    for f in &found {
                        text.push_str(&format!("- `{} {}` in {}{}:\n```\n{}\n```\n", f.word, f.qual, f.file, if f.header { " (its header is new or changed)" } else { "" }, f.text.trim_end()));
                    }
                    self.find(&spec.box_id, text, vec![key.to_owned()]);
                    if let Some(r) = self.rt.get_mut(key) {
                        if let Some(x) = r.attempts.get_mut(attempt) {
                            x.problem = Some(msg.clone());
                        }
                        r.cont = Some(Cont::Feedback(format!("Your change was held: {msg}\nThe item went to the planner, who adds it as a join or refuses it. Propose your change again against the joins as they are now.\n\n")));
                    }
                    return Ok(());
                }
                Err(msg) => return self.failed(key, attempt, false, &msg, ctl),
            }
        };
        let v_now = self.version;
        if self.first {
            // The first design (4-OD8): the writer's own copy is the base; nothing is merged onto the line until it
            // lands (D88).
            let base: BTreeMap<String, String> = texts.keys().map(|f| (f.clone(), read(&a.cwd.join(f)).unwrap_or_default())).collect();
            if let Some(x) = self.rt.get_mut(key).and_then(|r| r.attempts.get_mut(attempt)) {
                x.texts.clone_from(&texts);
                x.version = v_now;
                x.no_change = no_change.is_some();
                x.entry = entry_v;
                x.reads = reads;
                x.base = base;
            }
            let (root, seams) = (a.cwd.clone(), self.seams(&a.cwd, &[]));
            self.check_work(Pending::Sorter { key: key.to_owned(), attempt }, key, "sorter", Box::new(move |ctx, id, halt| ctx.checks(&ctx.folder(id), &root, &texts, &[], &[], &seams, halt)));
            return Ok(());
        }
        let mut merged = BTreeMap::new();
        for (f, t) in &texts {
            if no_change.is_some() {
                merged.insert(f.clone(), t.clone());
                continue;
            }
            let (b, cur) = (read(&a.cwd.join(f)).unwrap_or_default(), read(&self.line().join(f)).unwrap_or_default());
            match work4::merge3(&self.run.join("merge"), f, &b, &cur, t)? {
                Merged::Clean(x) | Merged::Lists(x) | Merged::LastWriter(x) => {
                    merged.insert(f.clone(), x);
                }
                Merged::Conflict(_) => {
                    self.redo(key, &format!("The file {f} changed on the kit's line since your copy was made, and your change no longer merges. Start from the place as it is now.\n\n"));
                    return Ok(());
                }
            }
        }
        if let Some(x) = self.rt.get_mut(key).and_then(|r| r.attempts.get_mut(attempt)) {
            x.texts.clone_from(&merged);
            x.version = v_now;
            x.no_change = no_change.is_some();
            x.entry = entry_v;
            x.reads = reads;
        }
        let (base, seams) = (self.vdir(v_now), self.seams(&self.vdir(v_now), &[]));
        self.check_work(Pending::Sorter { key: key.to_owned(), attempt }, key, "sorter", Box::new(move |ctx, id, halt| ctx.checks(&ctx.folder(id), &base, &merged, &[], &[], &seams, halt)));
        Ok(())
    }

    /// The place made again from a fresh site: its claim fenced, its site stale.
    fn redo(&mut self, key: &str, why: &str) {
        if let Err(e) = self.first_back(key) {
            self.event("writer's copy not brought up", json!({"place": key, "error": e}));
        }
        let g = self.rt.get(key).map_or(0, |r| r.generation);
        if self.ledger.fence(key, g, "made again", &json!({"why": why}), now()).is_ok()
            && let Some(r) = self.rt.get_mut(key)
        {
            r.session = None;
            r.cont = None;
            r.account = why.to_owned();
        }
        if let Some(area) = self.spec(key).map(|p| Code::area_of(&p.file))
            && let Some(s) = self.sites.get_mut(&area)
        {
            s.stale = true;
        }
        self.event("made again", json!({"place": key, "why": why.trim()}));
    }

    fn on_sorter(&mut self, key: &str, attempt: usize, c: &Checked, ctl: &mut Ctl) -> Res<()> {
        if let Some(t) = &c.timed_out {
            self.stop(format!("stopped: a sorter check reached its limit ({t})"));
            return Ok(());
        }
        if c.stopped {
            return Ok(());
        }
        let Some(a) = self.rt.get_mut(key).and_then(|r| r.attempts.get_mut(attempt)) else { return Ok(()) };
        a.check = c.json();
        a.passed = c.run.passed;
        if c.run.passed {
            for (f, t) in &c.texts {
                a.texts.insert(f.clone(), t.clone());
            }
        }
        let (rec, g, thrown) = (a.json(), a.generation, a.thrown);
        if thrown || self.ledger.result(key, g, &rec, now()).is_err() {
            return Ok(());
        }
        if !c.run.passed {
            return self.failed(key, attempt, true, &c.run.feedback(), ctl);
        }
        let tied: Vec<(String, String, Vec<String>)> = self.accept.iter().filter(|t| t.places.iter().any(|p| p == key)).map(|t| (t.file.clone(), t.text.clone(), t.names.clone())).collect();
        if self.rt.get(key).is_some_and(|r| !r.running.is_empty()) && !tied.is_empty() {
            let (base, texts) = self.rt.get(key).and_then(|r| r.attempts.get(attempt)).map(|a| (self.vdir(a.version), a.texts.clone())).unwrap_or_default();
            self.check_work(Pending::Accept { key: key.to_owned(), attempt }, key, "acceptance (rule 12)", Box::new(move |ctx, id, halt| ctx.accept(&ctx.folder(id), &base, &texts, &tied, halt)));
            return Ok(());
        }
        self.passed(key, attempt, ctl)
    }

    /// Rule 12's selection: the first attempt to pass the sorter and its tied acceptance check is kept.
    fn on_accept(&mut self, key: &str, attempt: usize, c: &Checked, ctl: &mut Ctl) -> Res<()> {
        self.event("acceptance selects", json!({"place": key, "attempt": attempt, "passed": c.run.passed}));
        if c.run.passed || self.rt.get(key).is_none_or(|r| r.running.is_empty()) {
            return self.passed(key, attempt, ctl);
        }
        if let Some(r) = self.rt.get_mut(key) {
            r.held = Some(attempt);
        }
        Ok(())
    }

    /// A place passed the sorter: the other attempt is stopped, the landing line claims it, it waits for a batch.
    fn passed(&mut self, key: &str, attempt: usize, ctl: &mut Ctl) -> Res<()> {
        let Some(r) = self.rt.get(key).cloned() else { return Ok(()) };
        for id in &r.running {
            ctl.stop(id);
        }
        let Some(a) = r.attempts.get(attempt).cloned() else { return Ok(()) };
        if matches!(self.state(key), Some(State::Landed | State::Left) | None) {
            return Ok(());
        }
        let g = self.ledger.claim(key, "landing line", self.kn.lease_ms.max(crate::check4::CHECK_LIMIT_MS), now())?;
        if self.ledger.entry(key, g, &a.entry, now()).is_err() {
            return Ok(());
        }
        if let Some(x) = self.rt.get_mut(key) {
            x.generation = g;
            x.held = None;
            if let Some(s) = x.attempts.get(attempt).map(|a| (a.session.clone(), a.cwd.clone())) {
                x.session = Some(s);
            }
        }
        let base = if self.first { self.first_passed(key, &a)? } else { BTreeMap::new() };
        self.landing.push(Passed { key: key.to_owned(), attempt, version: a.version, texts: a.texts, joins_version: a.joins_version, base });
        Ok(())
    }

    /// An attempt failed (rule 9): the next goes back to the same session with the check's few lines, until the
    /// worker's attempts are spent; then the specialist; then the place leaves the loop and goes to its planner.
    fn failed(&mut self, key: &str, attempt: usize, applied: bool, feedback: &str, ctl: &mut Ctl) -> Res<()> {
        self.throw_early_on(key, ctl)?;
        let Some(r) = self.rt.get_mut(key) else { return Ok(()) };
        let who = r.attempts.get(attempt).map_or("worker", |a| a.who);
        if let Some(a) = r.attempts.get_mut(attempt) {
            a.feedback = feedback.to_owned();
            if !applied {
                a.problem = Some(feedback.to_owned());
            }
        }
        if !r.running.is_empty() {
            return Ok(());
        }
        if let Some(h) = r.held {
            return self.passed(key, h, ctl);
        }
        let text = step2::feedback(applied, feedback, "");
        let (k, ks) = (self.kn.k, self.kn.ks);
        if who == "specialist" {
            r.special_tries = r.special_tries.saturating_add(1);
            if r.special_tries < ks {
                r.cont = Some(Cont::Feedback(text));
                return Ok(());
            }
        } else {
            r.worker_tries = r.worker_tries.saturating_add(1);
            if r.worker_tries < k {
                r.cont = Some(Cont::Feedback(text));
                return Ok(());
            }
            if ks > 0 {
                r.session = None;
                r.cont = Some(Cont::Specialist);
                self.free_writer(key);
                return Ok(());
            }
        }
        let (g, wt, st) = (r.generation, r.worker_tries, r.special_tries);
        r.end = "left the loop".to_owned();
        r.cont = None;
        self.free_writer(key);
        if self.ledger.leave(key, g, "left the loop", now()).is_err() {
            let g2 = self.ledger.claim(key, "pipe4", self.kn.lease_ms, now())?;
            self.ledger.leave(key, g2, "left the loop", now())?;
        }
        let b = self.spec(key).map(|p| p.box_id).unwrap_or_default();
        self.find(&b, format!("Place `{key}` left the loop after {wt} worker and {st} specialist attempts. The last check:\n{feedback}\n\nChange the plan for it: a join, the place, or the places before it."), Vec::new());
        Ok(())
    }

    // --- early starts (4-early) ------------------------------------------------------------------------------------

    /// The expected text of place `key`'s item in `texts` (or the line), normalised.
    fn item_text(&self, key: &str, texts: Option<&BTreeMap<String, String>>) -> String {
        let Some(p) = self.spec(key) else { return String::new() };
        let src = texts.and_then(|t| t.get(&p.file).cloned()).unwrap_or_else(|| read(&self.line().join(&p.file)).unwrap_or_default());
        if p.qual.is_empty() {
            return norm(&src);
        }
        self.code().find(&src, self.code().func(), &p.qual).map(|i| norm(i.text(&src))).unwrap_or_default()
    }

    /// A dependent started on `q`'s passed change, in `q`'s session (one hand along the chain).
    fn early_work(&mut self, key: &str) -> Res<Option<Work>> {
        let (Some(spec), Some(q)) = (self.spec(key), self.spec(key).and_then(|p| p.after.first().cloned())) else { return Ok(None) };
        let Some(p) = self.landing.iter().chain(self.batches.iter().flatten()).find(|p| p.key == q).cloned() else { return Ok(None) };
        let Some((s, cwd)) = self.rt.get(&q).and_then(|r| r.session.clone()) else { return Ok(None) };
        if self.is_busy(&s) {
            return Ok(None);
        }
        let expected = self.item_text(&q, Some(&p.texts));
        let files: Vec<String> = p.texts.keys().cloned().collect();
        let tmp = self.run.join(format!("early/{}", safe(key)));
        remove(&tmp)?;
        for (f, t) in &p.texts {
            write(&tmp.join(f), t)?;
        }
        let diff = udiff(&cwd, &tmp, &files);
        remove(&tmp)?;
        let prompt = format!(
            "The place before yours, `{q}`, has a change that passed its checks and waits to land. Work as if it had landed:\n```diff\n{diff}```\n\n{}",
            self.worker_prompt(&spec, &cwd)
        );
        let w = self.start_attempt(key, "worker", "early", Mode::Resume(s), cwd, prompt)?;
        self.early.started = self.early.started.saturating_add(1);
        if let Some(r) = self.rt.get_mut(key) {
            r.early = Some((q.clone(), expected));
            if let Some(a) = r.attempts.last_mut() {
                a.early_on = Some(q);
            }
        }
        Ok(Some(w))
    }

    /// Early starts on `q` checked against what landed (or thrown away when `q` failed): a mismatch throws the
    /// dependent's attempt away.
    fn settle_early(&mut self, q: &str, landed: bool, ctl: &mut Ctl) -> Res<()> {
        let actual = if landed { self.item_text(q, None) } else { String::new() };
        let deps: Vec<(String, String)> = self.rt.iter().filter_map(|(k, r)| r.early.as_ref().filter(|(p, _)| p == q).map(|(_, e)| (k.clone(), e.clone()))).collect();
        for (k, expected) in deps {
            if landed && expected == actual {
                let held = self.rt.get_mut(&k).and_then(|r| {
                    r.early = None;
                    r.early_answer.take()
                });
                self.event("early start kept", json!({"place": k, "on": q}));
                if let Some((a, o)) = held {
                    self.take_answer(&k, a, &o, ctl)?;
                }
                continue;
            }
            self.early.thrown = self.early.thrown.saturating_add(1);
            let g = self.rt.get(&k).map_or(0, |r| r.generation);
            if let Some(r) = self.rt.get_mut(&k) {
                for id in &r.running {
                    ctl.stop(id);
                }
                for a in r.attempts.iter_mut().filter(|a| a.early_on.as_deref() == Some(q)) {
                    a.thrown = true;
                }
                r.early = None;
                r.early_answer = None;
                r.session = None;
                r.cont = None;
            }
            self.landing.retain(|p| p.key != k);
            for b in &mut self.batches {
                b.retain(|p| p.key != k);
            }
            let fenced = self.ledger.fence(&k, g, "early start thrown away", &json!({"on": q}), now()).is_ok();
            self.event("early start thrown away", json!({"place": k, "on": q, "landed": landed, "fenced": fenced}));
        }
        Ok(())
    }

    fn throw_early_on(&mut self, q: &str, ctl: &mut Ctl) -> Res<()> {
        if self.rt.values().any(|r| r.early.as_ref().is_some_and(|(p, _)| p == q)) { self.settle_early(q, false, ctl) } else { Ok(()) }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The landing line (part 8) and the whole-check runners (part 9).
// ---------------------------------------------------------------------------------------------------------------

impl Pipe {
    /// 4-bound: the landings expected during one whole check (the landing rate times the whole check's measured
    /// time), at least 1; before any figure exists, the number of check slots.
    fn bound(&self) -> usize {
        if let Some(b) = self.kn.bound {
            return b.max(1);
        }
        let (Some(w), Some(gap)) = (mean(&self.whole_ms).or(self.prior.whole), self.landing_gap().or(self.prior.gap)) else { return self.checks.max(1) };
        if gap == 0 {
            return self.checks.max(1);
        }
        usize::try_from(w.checked_div(gap).unwrap_or(1)).unwrap_or(usize::MAX).max(1)
    }

    /// The mean time between two landings of this run, once there are two.
    fn landing_gap(&self) -> Option<u64> {
        let (first, last) = (self.landing_times.first()?, self.landing_times.last()?);
        let n = u64::try_from(self.landing_times.len().saturating_sub(1)).ok().filter(|n| *n > 0)?;
        last.saturating_sub(*first).checked_div(n)
    }

    /// Landings stacked on the newest snapshot whose whole check finished.
    fn stacked(&self) -> usize {
        self.landed_in.range(self.last_checked.saturating_add(1)..).count()
    }

    /// The next batch (4-batch: every passed place waiting when a check slot frees; a split half first), merged
    /// three ways onto the line (4-conflict), checked by gate 2 sized to its reach.
    fn landing_work(&mut self) -> Res<Option<Work>> {
        if self.landing_running || (self.landing.is_empty() && self.batches.is_empty()) {
            return Ok(None);
        }
        if self.stacked() >= self.bound() {
            self.held_by_bound = self.held_by_bound.saturating_add(1);
            return Ok(None);
        }
        let batch = match self.batches.pop_front() {
            Some(b) => b,
            None => std::mem::take(&mut self.landing),
        };
        let line = self.line();
        let mut combined: BTreeMap<String, String> = BTreeMap::new();
        let mut keep = Vec::new();
        for p in batch {
            if !matches!(self.state(&p.key), Some(State::Claimed)) {
                continue;
            }
            let mut mine = BTreeMap::new();
            let mut conflict = None;
            for (f, t) in &p.texts {
                let base = p.base.get(f).cloned().unwrap_or_else(|| read(&self.vdir(p.version).join(f)).unwrap_or_default());
                let ours = combined.get(f).cloned().unwrap_or_else(|| read(&line.join(f)).unwrap_or_default());
                let m = work4::merge3(&self.run.join("merge"), f, &base, &ours, t)?;
                let class = match &m {
                    Merged::Clean(_) => "clean",
                    Merged::Lists(_) => "a list that combines",
                    Merged::LastWriter(_) => "last writer",
                    Merged::Conflict(_) => "true conflict",
                };
                if base != ours && base != *t {
                    self.rec.merges.push(json!({"place": p.key, "file": f, "class": class, "t": now()}));
                }
                match m {
                    Merged::Clean(x) | Merged::Lists(x) | Merged::LastWriter(x) => {
                        mine.insert(f.clone(), x);
                    }
                    Merged::Conflict(x) => conflict = Some((f.clone(), x)),
                }
            }
            match conflict {
                None => {
                    combined.extend(mine);
                    keep.push(p);
                }
                Some((f, m)) => {
                    // The first design: "a failed landing is refused and loses nothing" (D88): made again.
                    let small = self.first || self.spec(&p.key).is_some_and(|s| !s.qual.is_empty());
                    if small {
                        self.redo(&p.key, &format!("Your change met another place's change in {f} (a true conflict at landing); make it again from the place as it is now.\n\n"));
                    } else {
                        self.merges_q.push((p, f, m));
                    }
                }
            }
        }
        if keep.is_empty() {
            return Ok(None);
        }
        if self.first {
            // D88: the whole check on exactly the joined result is the landing check.
            let id = self.next_id("c");
            let cand = self.run.join(format!("landing/{id}"));
            copy_fresh(&line, &cand)?;
            for (f, t) in &combined {
                write(&cand.join(f), t)?;
            }
            let changed: Vec<String> = self.touched.iter().chain(combined.keys()).cloned().collect::<BTreeSet<_>>().into_iter().collect();
            let v = self.version;
            let w = self.make_check(&id, &keep.iter().map(|p| p.key.clone()).collect::<Vec<_>>().join(" "), "landing (the whole check)", Box::new(move |ctx, id, halt| {
                let mut c = ctx.whole(&ctx.folder(id), &cand, &changed, halt)?;
                c.texts = combined;
                remove(&cand)?;
                Ok(c)
            }));
            self.pending.insert(id, Pending::Landing { batch: keep, version: v, escaping: Vec::new() });
            self.landing_running = true;
            return Ok(Some(w));
        }
        let mut escaping = Vec::new();
        let mut names = Vec::new();
        for (f, after) in &combined {
            let before = read(&line.join(f)).unwrap_or_default();
            let e = if self.code().is_code(f) { self.code().escapes(f, &before, after) } else { vec![format!("{f} (not code)")] };
            if self.code().is_code(f) {
                // Each line names its item as `word qual` in backticks; users are found by the qual's last part, as at gate 1.
                names.extend(e.iter().filter_map(|x| x.split('`').nth(1)).filter_map(|k| k.split_once(' ')).filter_map(|(_, q)| q.rsplit('.').next()).map(str::to_owned));
            }
            escaping.push((f.clone(), e));
        }
        let reach = self.reach(&line, &names);
        let (v, seams) = (self.version, self.seams(&line, &[]));
        let base = self.vdir(v);
        let id = self.next_id("c");
        let w = self.make_check(&id, &keep.iter().map(|p| p.key.clone()).collect::<Vec<_>>().join(" "), "landing (gate 2)", Box::new(move |ctx, id, halt| ctx.checks(&ctx.folder(id), &base, &combined, &[], &reach, &seams, halt)));
        self.pending.insert(id, Pending::Landing { batch: keep, version: v, escaping });
        self.landing_running = true;
        Ok(Some(w))
    }

    fn on_landing(&mut self, batch: Vec<Passed>, version: u64, escaping: &[(String, Vec<String>)], c: &Checked, ctl: &mut Ctl) -> Res<()> {
        self.landing_running = false;
        if let Some(t) = &c.timed_out {
            self.stop(format!("stopped: a landing check reached its limit ({t})"));
            return Ok(());
        }
        let keys: Vec<String> = batch.iter().map(|p| p.key.clone()).collect();
        if c.stopped {
            self.batches.push_front(batch);
            return Ok(());
        }
        if !c.run.passed {
            self.rec.landings.push(json!({"t": now(), "base": version, "places": keys, "size": keys.len(), "passed": false, "check": c.json()}));
            if let [p] = batch.as_slice() {
                self.event("named at fault by its batch", json!({"place": p.key}));
                return self.failed(&p.key, p.attempt, true, &c.run.feedback(), ctl);
            }
            let mut a = batch;
            let b = a.split_off(a.len().div_ceil(2));
            self.event("batch split", json!({"halves": [a.iter().map(|p| p.key.clone()).collect::<Vec<_>>(), b.iter().map(|p| p.key.clone()).collect::<Vec<_>>()]}));
            self.batches.push_front(b);
            self.batches.push_front(a);
            return Ok(());
        }
        let Some(nv) = self.commit_on(version, &c.texts, &[])? else {
            self.batches.push_front(batch);
            return Ok(());
        };
        let line = self.line();
        let before_root = self.vdir(version);
        for p in &batch {
            self.land(p, nv)?;
        }
        self.landed_in.insert(nv, keys.clone());
        self.landing_times.push(now());
        self.rec.landings.push(json!({"t": now(), "base": version, "version": nv, "places": keys, "size": keys.len(), "passed": true, "escaping": escaping, "check": c.json()}));
        if self.first {
            // D88: the batch's check was the whole check, on exactly what landed. No registration or near-name finding
            // (v2's D98 and 4-near-name).
            self.whole_ms.push(c.run.t1.saturating_sub(c.run.t0));
            self.whole_done.insert(nv, true);
            self.whole_ok = self.whole_ok.max(nv);
            self.last_checked = self.last_checked.max(nv);
            return Ok(());
        }
        self.register(escaping, &keys);
        let mut near = Vec::new();
        for (f, after) in c.texts.iter().filter(|(f, _)| self.code().is_code(f)) {
            let before = read(&before_root.join(f)).unwrap_or_default();
            let area = Code::area_of(f);
            let known: BTreeSet<String> = self.code().files(&line, &area).iter().flat_map(|x| self.code().items(&read(&line.join(x)).unwrap_or_default()).into_iter().map(|i| i.name)).collect();
            for (new, old) in work4::near_names(self.code(), &before, after, &known) {
                near.push((self.box_of(f).unwrap_or_default(), f.clone(), new, old));
            }
        }
        for (b, f, new, old) in near {
            self.find(&b, format!("A new name `{new}` landed in {f}, within two letters of `{old}`, which exists already. Check that both are meant (4-near-name); this never stops the work."), Vec::new());
        }
        for k in &keys {
            self.settle_early(k, true, ctl)?;
        }
        Ok(())
    }

    /// One place landed under the four guards (part 8); a joins version that moved on is brought up first, since
    /// gate 2 just passed against the line with the current joins.
    fn land(&mut self, p: &Passed, nv: u64) -> Res<()> {
        let mut g = self.rt.get(&p.key).map_or(0, |r| r.generation);
        if !self.ledger.lease_valid(&p.key, g, now()) {
            g = self.ledger.claim(&p.key, "landing line", self.kn.lease_ms, now())?;
        }
        let output = format!("{}@v{nv}", p.key);
        let d = self.ledger.dispatcher.clone();
        if self.ledger.land(&p.key, g, &output, p.joins_version, &d, now()).is_err() {
            self.ledger.bring_up(&p.key, now())?;
            let jv = self.ledger.joins_version;
            self.ledger.land(&p.key, g, &output, jv, &d, now())?;
            self.event("brought up at landing", json!({"place": p.key, "from": p.joins_version, "to": jv}));
        }
        if let Some(r) = self.rt.get_mut(&p.key) {
            r.landed_at = nv;
            r.landed_by = r.attempts.get(p.attempt).map(|a| (a.session.clone(), a.cwd.clone()));
            r.end = "landed".to_owned();
            r.cont = None;
            r.account.clear();
        }
        Ok(())
    }

    /// Registration (section 6): a landed change that escapes its body makes every loaded site that read its file
    /// stale (loaded again before its next worker), and every place working from such a site is told.
    fn register(&mut self, escaping: &[(String, Vec<String>)], landed: &[String]) {
        for (f, names) in escaping.iter().filter(|(_, n)| !n.is_empty()) {
            for (area, s) in &mut self.sites {
                if s.sources.contains(f) && !s.stale {
                    s.stale = true;
                    self.rec.notices.push(json!({"file": f, "site": area, "what": "site stale", "names": names, "t": now()}));
                }
            }
            let told: Vec<String> = self
                .rt
                .iter()
                .filter(|(k, r)| !landed.contains(k) && !r.running.is_empty())
                .filter(|(k, _)| self.spec(k).is_some_and(|p| self.sites.get(&Code::area_of(&p.file)).is_some_and(|s| s.sources.contains(f))))
                .map(|(k, _)| k.clone())
                .collect();
            for k in told {
                if let Some(r) = self.rt.get_mut(&k) {
                    r.note.push_str(&format!("A change landed in {f} that reaches outside its body ({}); the file is as it is now on the kit's line.\n\n", names.join(", ")));
                }
                self.rec.notices.push(json!({"file": f, "place": k, "what": "told", "t": now()}));
            }
        }
    }

    /// A whole check of version `v` (rule 17), on its own folder; no start waits for it.
    fn whole_work(&mut self, v: u64) -> Work {
        let (snap, changed) = (self.vdir(v), self.touched.iter().cloned().collect::<Vec<_>>());
        let id = self.next_id("c");
        let w = self.make_check(&id, &format!("v{v}"), "whole check", Box::new(move |ctx, id, halt| ctx.whole(&ctx.folder(id), &snap, &changed, halt)));
        self.pending.insert(id, Pending::Whole { version: v });
        self.whole_running.insert(v);
        w
    }

    /// The version a whole check should take next: a step of a bisection, the final version, or the newest one.
    fn whole_next(&self) -> Option<u64> {
        let fresh = |v: u64| !self.whole_running.contains(&v) && !self.whole_done.contains_key(&v);
        if let Some((p, f)) = self.bisect {
            let mid = p.saturating_add(f.saturating_sub(p) / 2);
            if mid > p && mid < f && fresh(mid) {
                return Some(mid);
            }
            return None;
        }
        if let Some(fv) = self.final_v.filter(|v| fresh(*v)) {
            return Some(fv);
        }
        if self.first {
            // The first design checks the whole on every batch it lands (D88); nothing runs beside the work.
            return None;
        }
        let v = self.version;
        (v > 0 && v > self.last_checked && fresh(v) && self.whole_running.iter().all(|r| *r < v) && self.released).then_some(v)
    }

    /// A whole check's result. A failure traced to landed places re-opens them; an untraced one is bisected over
    /// the snapshots to the landing that brought it (`4-whole-split`).
    fn on_whole(&mut self, v: u64, c: &Checked) -> Res<()> {
        self.whole_running.remove(&v);
        if c.stopped {
            return Ok(());
        }
        if let Some(t) = &c.timed_out {
            self.stop(format!("stopped: a whole check reached its limit ({t})"));
            return Ok(());
        }
        self.whole_ms.push(c.run.t1.saturating_sub(c.run.t0));
        self.whole_done.insert(v, c.run.passed);
        self.last_checked = self.last_checked.max(v);
        let traced = self.ctx.trace(&self.vdir(v), &c.output);
        self.rec.wholes.push(json!({"version": v, "passed": c.run.passed, "final": self.final_v == Some(v), "bisect": self.bisect, "traced": traced, "set_aside": c.set_aside, "check": c.json(), "t": now()}));
        if c.run.passed {
            self.whole_ok = self.whole_ok.max(v);
            if let Some((p, f)) = self.bisect
                && v > p
                && v < f
            {
                self.bisect = Some((v, f));
            }
            return self.narrow();
        }
        let brief = c.run.feedback();
        if let Some((p, f)) = self.bisect {
            if v > p && v < f {
                self.bisect = Some((p, v));
                self.bisect_brief = brief;
            }
            return self.narrow();
        }
        let mut keys = Vec::new();
        for (file, word, qual) in &traced {
            for k in [PlaceSpec::key_of(file, if word == self.code().func() { qual } else { "" }), PlaceSpec::key_of(file, "")] {
                if self.state(&k) == Some(State::Landed) && self.rt.get(&k).is_some_and(|r| r.landed_at <= v) && !keys.contains(&k) {
                    keys.push(k);
                }
            }
        }
        if self.final_v == Some(v) {
            self.final_v = None;
            self.stage = Stage::Work;
            self.rounds_left = self.rounds_left.saturating_sub(1);
            if self.rounds_left == 0 {
                self.stop(format!("stopped: the final whole check failed after {} rounds: {brief}", self.kn.rounds));
                return Ok(());
            }
        }
        if keys.is_empty() {
            self.bisect = Some((self.whole_ok.min(v.saturating_sub(1)), v));
            self.bisect_brief = brief;
            return self.narrow();
        }
        for k in keys {
            self.reopen(&k, &format!("This place was re-opened: the whole check of the kit's line (version {v}) failed at it:\n{brief}\n\n"))?;
        }
        Ok(())
    }

    /// A bisection narrowed to one landing: its places are re-opened; a joins commit goes to the top planner.
    fn narrow(&mut self) -> Res<()> {
        let Some((mut p, mut f)) = self.bisect else { return Ok(()) };
        while f > p.saturating_add(1) {
            let mid = p.saturating_add(f.saturating_sub(p) / 2);
            match self.whole_done.get(&mid) {
                Some(true) => p = mid,
                Some(false) => f = mid,
                None => {
                    self.bisect = Some((p, f));
                    return Ok(());
                }
            }
        }
        self.bisect = None;
        let brief = std::mem::take(&mut self.bisect_brief);
        let places: Vec<String> = self.landed_in.get(&f).cloned().unwrap_or_default().into_iter().filter(|k| self.state(k) == Some(State::Landed)).collect();
        let joins = self.joins_in.get(&f).cloned().unwrap_or_default();
        self.event("whole check split", json!({"version": f, "places": places, "joins": joins}));
        for k in &places {
            self.reopen(k, &format!("This place was re-opened: the whole check of the kit's line fails from the version where it landed ({f}):\n{brief}\n\n"))?;
        }
        if !joins.is_empty() {
            self.find("", format!("The whole check of the kit's line fails from the version where the program put in joins {} (version {f}):\n{brief}\n\nChange the joins (or the plan) so that the whole check passes.", joins.join(", ")), Vec::new());
        }
        if self.landed_in.get(&f).is_none_or(Vec::is_empty) && joins.is_empty() {
            self.stop(format!("stopped: the whole check fails from version {f}, which holds no landing to re-open: {brief}"));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Idle slots (rule 11), lenses, the merger, the final check and the hand-back.
// ---------------------------------------------------------------------------------------------------------------

impl Pipe {
    fn open_specs(&self) -> Vec<PlaceSpec> {
        self.plan.places.iter().filter(|p| self.open(&p.key)).cloned().collect()
    }

    /// Rule 11's candidates, each in its order of preference.
    fn idle_candidates(&self) -> IdleCandidates {
        let open = self.open_specs();
        let weight: BTreeMap<String, u64> = open.iter().map(|p| (p.key.clone(), 1)).collect();
        let (longest, _) = plan3::longest_chain(&open, &weight);
        let inherited = |k: &str| open.iter().any(|p| p.after.iter().any(|a| a == k));
        let second = open
            .iter()
            .filter(|p| {
                let r = self.rt.get(&p.key);
                let running = r.map_or(0, |r| r.running.len());
                let tied = self.accept.iter().any(|t| t.places.contains(&p.key));
                let fresh = r.is_some_and(|r| !r.attempts.iter().any(|a| a.excess));
                fresh && dispatch4::excess_ok(longest.contains(&p.key) || inherited(&p.key), tied, true, running)
            })
            .map(|p| p.key.clone())
            .collect();
        let waiting: BTreeSet<String> = self.landing.iter().chain(self.batches.iter().flatten()).map(|p| p.key.clone()).collect();
        let early = if self.early.on() {
            open.iter()
                .filter(|p| p.after.len() == 1 && p.after.first().is_some_and(|q| waiting.contains(q)) && self.state(&p.key) == Some(State::Ready) && self.box_open(&p.box_id))
                .filter(|p| self.rt.get(&p.key).is_some_and(|r| r.running.is_empty() && !r.waits && r.early.is_none() && r.early_answer.is_none()))
                .map(|p| p.key.clone())
                .collect()
        } else {
            Vec::new()
        };
        let ready: BTreeSet<String> = self.ready().into_iter().collect();
        let mut load: Vec<String> = Vec::new();
        for p in open.iter().filter(|p| !ready.contains(&p.key) && self.state(&p.key) == Some(State::Ready)) {
            let a = Code::area_of(&p.file);
            if matches!(self.site_now(&a), SiteNow::Unloaded | SiteNow::Stale) && self.sites.get(&a).is_none_or(|s| s.running == 0) && !load.contains(&a) {
                load.push(a);
            }
        }
        IdleCandidates { second, early, load, lens: self.lens_candidates() }
    }

    /// Boxes whose places are all done with at least one landed, not yet looked at by a lens.
    fn lens_candidates(&self) -> Vec<String> {
        if self.first {
            return Vec::new();
        }
        self.plan
            .boxes
            .iter()
            .filter(|b| !self.lensed.contains(&b.id) && !self.lens_running.contains(&b.id))
            .filter(|b| {
                let mine: Vec<&PlaceSpec> = self.plan.places.iter().filter(|p| p.box_id == b.id).collect();
                !mine.is_empty() && mine.iter().all(|p| !self.open(&p.key)) && mine.iter().any(|p| self.state(&p.key) == Some(State::Landed))
            })
            .map(|b| b.id.clone())
            .collect()
    }

    /// A lens on box `b`'s landed work (part 10): one angle, coherence; never a gate.
    fn lens_work(&mut self, b: &str) -> Res<Work> {
        let cwd = self.fresh_copy(&format!("lens/{}", safe(b)))?;
        let mine: Vec<PlaceSpec> = self.plan.places.iter().filter(|p| p.box_id == b && self.state(&p.key) == Some(State::Landed)).cloned().collect();
        let files: Vec<String> = mine.iter().map(|p| p.file.clone()).collect::<BTreeSet<_>>().into_iter().collect();
        let diff = udiff(&self.ctx.fixed, &self.line(), &files);
        let places: String = mine.iter().map(|p| format!("- `{}`: {}\n", p.key, p.what)).collect();
        let body = work4::lens_body(&self.request, &self.kn.conv, &format!("box `{b}`"), &places, &diff);
        self.lens_running.insert(b.to_owned());
        let ask = Ask { kind: "lens", model_key: "lens_model", label: format!("lens-{}", safe(b)), prompt: format!("Run {}.\n\n{body}", Self::tag()), mode: Mode::New(uuid()?), cwd };
        Ok(self.session_work(ask, Pending::Lens { box_id: b.to_owned() }, b, "a lens"))
    }

    fn on_lens(&mut self, b: &str, o: &Out) {
        self.lens_running.remove(b);
        self.lensed.insert(b.to_owned());
        let v = last_json(&o.result_text).unwrap_or(Value::Null);
        let findings = v.get("findings").cloned().unwrap_or(Value::Null);
        let count = |sev: &str| findings.as_array().map_or(0, |a| a.iter().filter(|f| f.get("severity").and_then(Value::as_str) == Some(sev)).count());
        self.rec.lenses.push(json!({"box": b, "session": o.session_id, "stop": step2::stop_of(o), "usage": o.usage().json(), "defects": count("defect"), "quality": count("quality issue"), "observations": count("observation"), "findings": findings, "t": now()}));
    }

    /// The merger (rule 16): a true conflict on a large place goes to a neutral session on the strongest model.
    fn merger_work(&mut self, p: Passed, file: String, merged: &str) -> Res<Work> {
        let cwd = self.fresh_copy(&format!("merger/{}", safe(&p.key)))?;
        let body = work4::merger_body(&file, merged, "earlier landings", &format!("place `{}`", p.key));
        let ask = Ask { kind: "merger", model_key: "merger_model", label: format!("merger-{}-{}", safe(&p.key), self.seq.saturating_add(1)), prompt: format!("Run {}.\n\n{body}", Self::tag()), mode: Mode::New(uuid()?), cwd };
        let key = p.key.clone();
        Ok(self.session_work(ask, Pending::Merger { passed: Box::new(p), file }, &key, "a merger"))
    }

    fn on_merger(&mut self, mut p: Passed, file: &str, o: &Out) {
        let text = last_json(&o.result_text).ok().and_then(|v| v.get("text").and_then(Value::as_str).map(str::to_owned));
        self.rec.merges.push(json!({"place": p.key, "file": file, "class": "merger", "session": o.session_id, "usage": o.usage().json(), "answered": text.is_some()}));
        match text {
            Some(t) if step2::stop_of(o).is_none() => {
                p.texts.insert(file.to_owned(), t);
                p.version = self.version;
                self.landing.push(p);
            }
            _ => self.redo(&p.key, &format!("Your change to {file} met another change, and the merger could not combine them. Make it again from the file as it is now.\n\n")),
        }
    }

    /// Nothing of the work is left: every place landed or left the loop, nothing waits, nothing runs for a place.
    fn settled(&self) -> bool {
        self.released
            && self.plan.places.iter().all(|p| !self.open(&p.key) || self.ledger.place(&p.key).is_err())
            && self.rt.values().all(|r| r.running.is_empty() && r.cont.is_none() && !r.waits)
            && self.landing.is_empty()
            && self.batches.is_empty()
            && !self.landing_running
            && self.merges_q.is_empty()
            && self.findings.is_empty()
            && !self.pending.values().any(|p| matches!(p, Pending::Planner { .. } | Pending::Sorter { .. } | Pending::Accept { .. } | Pending::Merger { .. }))
            && !self.gate_running
    }

    fn planners_quiet(&self) -> bool {
        self.findings.is_empty() && !self.pending.values().any(|p| matches!(p, Pending::Planner { .. }))
    }

    /// Stage moves that need no slot.
    fn advance(&mut self) -> Res<()> {
        match self.stage {
            Stage::Gate if !self.gate_running && self.planners_quiet() => {
                if !self.gate_start("first")? && !self.gate_running && self.planners_quiet() {
                    if self.first && self.fd.reader < 3 {
                        return Ok(());
                    }
                    self.list_rules();
                    self.release()?;
                }
            }
            Stage::Work => {
                if !self.gate_running && self.planners_quiet() && self.plan.joins.iter().any(|j| j.stage == "first" && !self.applied.contains_key(&j.id)) {
                    self.gate_start("first")?;
                } else if self.settled() && self.bisect.is_none() {
                    if self.plan.joins.iter().any(|j| j.stage == "last" && !self.applied.contains_key(&j.id)) {
                        self.gate_start("last")?;
                    } else {
                        self.stage = Stage::Final;
                        self.final_v = Some(self.version);
                        self.event("final", json!({"version": self.version}));
                    }
                }
            }
            Stage::Final => {
                let Some(fv) = self.final_v else { return Ok(()) };
                if fv != self.version || !self.settled() {
                    self.final_v = None;
                    self.stage = Stage::Work;
                    return Ok(());
                }
                let lenses_done = if self.first { self.fd.final_read.is_some() } else { self.lens_candidates().is_empty() && self.lens_running.is_empty() };
                let accept_done = self.accept.is_empty() || self.final_accept.is_some();
                if self.whole_done.get(&fv) == Some(&true) && lenses_done && accept_done {
                    self.hand_back_now()?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Gate 3 (part 11, rule 18): the whole check passed on exactly the result; a marker left in the code fails it;
    /// what is done and not done is stated from the ledger's facts; the user's code changes in one step with the
    /// earlier state kept.
    fn hand_back_now(&mut self) -> Res<()> {
        let line = self.line();
        let files = work4::changed_files(&self.ctx.fixed, &line)?;
        let marks = work4::markers(&line, &files);
        let done: Vec<String> = self.plan.places.iter().filter(|p| self.state(&p.key) == Some(State::Landed)).map(|p| p.key.clone()).collect();
        let not_done: Vec<Value> = self.plan.places.iter().filter(|p| self.state(&p.key) != Some(State::Landed)).map(|p| json!({"place": p.key, "why": self.rt.get(&p.key).map(|r| r.end.clone())})).collect();
        let facts = json!({"version": self.version, "whole_check": "passed", "done": done, "not_done": not_done, "acceptance": self.final_accept, "reader": self.fd.final_read,
            "no_tests": self.ctx.spec.no_tests, "files": files, "kit_brings_only": if self.ctx.spec.no_tests { "syntax, format, build and the seams: this repository has no tests (A13)" } else { "" }});
        if !marks.is_empty() {
            self.rec.hand_back = json!({"handed_back": false, "why": "a marker is left in the result (4-marker)", "markers": marks, "facts": facts});
            self.stop(format!("stopped: the hand-back failed: a marker is left in the result ({})", marks.join("; ")));
            return Ok(());
        }
        let user = self.run.join("user");
        let v = if user.exists() { work4::hand_back(&line, &self.ctx.fixed, &user, &self.run.join("user-kept"), &self.run.join("user-next"), &files)? } else { json!({"handed_back": false, "why": "no user's code in this run"}) };
        let handed = v.get("handed_back").and_then(Value::as_bool) == Some(true);
        self.rec.hand_back = json!({"result": v, "facts": facts});
        if handed {
            self.event("handed back", json!({"files": files.len()}));
            self.ended = Some("done".to_owned());
            self.stage = Stage::Over;
        } else {
            self.stop(format!("stopped: the hand-back failed: {}", v.get("why").and_then(Value::as_str).unwrap_or_default()));
        }
        Ok(())
    }

    // --- the policy ---------------------------------------------------------------------------------------------

    /// One session to start, by priority: planners, the top plan, acceptance, probes, mergers, places that go on,
    /// ready places by rule 10, the final lenses, then rule 11's idle uses (or loading ahead while planning).
    fn next_session(&mut self, left: usize, in_use: usize) -> Res<Option<Work>> {
        if let Some(i) = self.findings.iter().position(|f| self.planner_free(&f.who))
            && let Some(f) = self.findings.remove(i)
        {
            let body = if f.kind == "finding" { work4::finding_body(self.code(), &f.fid, &f.body, &plan3::plan_json(&self.plan)) } else { f.body.clone() };
            return self.planner_ask(&f.who, &f.kind, &f.fid, &body, f.repair).map(Some);
        }
        if !self.top_asked {
            self.top_asked = true;
            let map = format!("{}\n\n{}", self.code().map_text(&self.line(), &self.request, self.kn.map_bound), self.map_extra);
            let mut body = work4::top_body(self.code(), &self.request, map.trim_end());
            if self.first {
                body.push_str(FIRST_PLANNER);
            }
            return self.planner_ask("top", "plan", "plan", &body, 0).map(Some);
        }
        if self.first && self.fd.reader == 1 {
            return self.reader_work(false).map(Some);
        }
        if self.released && !self.acceptance_asked {
            return self.acceptance_work().map(Some);
        }
        if let Some(j) = self.plan.joins.iter().find(|j| !self.first && j.doubtful && self.applied.contains_key(&j.id) && !self.probes.contains_key(&j.id)).cloned() {
            return self.probe_work(&j).map(Some);
        }
        if let Some((p, f, m)) = self.merges_q.pop() {
            return self.merger_work(p, f, &m).map(Some);
        }
        if self.stage == Stage::Over {
            return Ok(None);
        }
        let conts: Vec<String> = self.rt.iter().filter(|(_, r)| r.cont.is_some() && !r.waits && r.running.is_empty()).map(|(k, _)| k.clone()).collect();
        for k in conts {
            if let Some(w) = self.start_cont(&k)? {
                return Ok(Some(w));
            }
        }
        let ready = self.ready();
        if self.first {
            if let Some(w) = self.first_next(&ready)? {
                return Ok(Some(w));
            }
            if self.stage == Stage::Final && self.fd.final_read.is_none() && !self.fd.final_running && self.final_v.is_some_and(|v| self.whole_done.get(&v) == Some(&true)) {
                return self.reader_work(true).map(Some);
            }
            return Ok(None);
        }
        for k in &ready {
            if let Some(w) = self.start_place(k)? {
                return Ok(Some(w));
            }
        }
        if self.stage == Stage::Final {
            if let Some(b) = self.lens_candidates().first().cloned() {
                return self.lens_work(&b).map(Some);
            }
            return Ok(None);
        }
        if matches!(self.stage, Stage::Plan | Stage::Boxes | Stage::Gate) {
            if self.loads_ahead < self.kn.load_ahead && left > 1 {
                let words = plan3::request_words(&self.request);
                let mut scored: Vec<(usize, String)> = self
                    .code()
                    .areas(&self.line())
                    .into_iter()
                    .filter(|a| !self.sites.contains_key(a))
                    .map(|a| {
                        let names = format!("{a} {}", self.code().files(&self.line(), &a).join(" ")).to_lowercase();
                        (words.iter().filter(|w| names.contains(w.as_str())).count(), a)
                    })
                    .filter(|(n, _)| *n > 0)
                    .collect();
                scored.sort_by(|x, y| y.0.cmp(&x.0).then_with(|| x.1.cmp(&y.1)));
                // The history of joint change is the second source (part 1): once no area shares a word with the
                // request, the area most often changed together with one already loaded.
                let pick = scored.first().map(|x| x.1.clone()).or_else(|| {
                    let mut by: Vec<(usize, String)> =
                        self.sites.keys().flat_map(|s| crate::memory4::partners(&self.co, s)).filter(|(b, _)| !self.sites.contains_key(b)).map(|(b, n)| (n, b)).collect();
                    by.sort_by(|x, y| y.0.cmp(&x.0).then_with(|| x.1.cmp(&y.1)));
                    by.first().map(|x| x.1.clone())
                });
                if let Some(a) = pick {
                    self.loads_ahead = self.loads_ahead.saturating_add(1);
                    return self.loader_work(&a, true).map(Some);
                }
            }
            return Ok(None);
        }
        let open = self.open_specs();
        let weight: BTreeMap<String, u64> = open.iter().map(|p| (p.key.clone(), 1)).collect();
        let (_, longest) = plan3::longest_chain(&open, &weight);
        let width = dispatch4::aim(u64::try_from(open.len()).unwrap_or(u64::MAX), longest);
        for pick in dispatch4::idle(left, ready.len(), in_use, width, &self.idle_candidates()) {
            let w = match pick {
                Idle::Second(k) => {
                    let Some(spec) = self.spec(&k) else { continue };
                    let cwd = self.fresh_copy(&format!("second/{}-{}", safe(&k), self.seq.saturating_add(1)))?;
                    let prompt = format!("Run {}.\n\nAnother attempt at this place is under way; yours is made apart on purpose, by another model. {}", Self::tag(), self.worker_prompt(&spec, &cwd));
                    Some(self.start_attempt(&k, "second", "cold", Mode::New(uuid()?), cwd, prompt)?)
                }
                Idle::Early(k) => self.early_work(&k)?,
                Idle::Load(a) => Some(self.loader_work(&a, true)?),
                Idle::Lens(b) => Some(self.lens_work(&b)?),
            };
            if w.is_some() {
                return Ok(w);
            }
        }
        Ok(None)
    }

    /// One check to start, by priority: queued checks (sorter, gate, acceptance, probe), the next landing, the
    /// baseline ahead, the final acceptance facts, then a whole check.
    fn next_check(&mut self) -> Res<Option<Work>> {
        if let Some(w) = self.check_q.pop_front() {
            return Ok(Some(w));
        }
        if self.stage == Stage::Over {
            return Ok(None);
        }
        if let Some(w) = self.landing_work()? {
            return Ok(Some(w));
        }
        if !self.baseline_started && self.ctx.spec.lang == crate::job4::Lang::Go {
            self.baseline_started = true;
            let id = self.next_id("c");
            let w = self.make_check(&id, "", "baseline ahead", Box::new(|ctx, _id, halt| {
                let t0 = now();
                let made = ctx.baselines_ahead(halt)?;
                Ok(Checked { run: crate::check::Run { clone_ms: 0, steps: Vec::new(), passed: true, t0, t1: now() }, texts: BTreeMap::new(), fixed: Vec::new(), output: made.join("\n"), timed_out: None, stopped: halt.is_set(), set_aside: Vec::new() })
            }));
            self.pending.insert(id, Pending::Baseline);
            return Ok(Some(w));
        }
        if let Some(fv) = self.final_v
            && self.stage == Stage::Final
            && !self.accept.is_empty()
            && self.final_accept.is_none()
            && !self.final_accept_running
        {
            self.final_accept_running = true;
            let (base, tests) = (self.vdir(fv), self.accept.iter().map(|t| (t.file.clone(), t.text.clone(), t.names.clone())).collect::<Vec<_>>());
            let id = self.next_id("c");
            let w = self.make_check(&id, "", "acceptance facts", Box::new(move |ctx, id, halt| ctx.accept(&ctx.folder(id), &base, &BTreeMap::new(), &tests, halt)));
            self.pending.insert(id, Pending::FinalAccept);
            return Ok(Some(w));
        }
        if let Some(v) = self.whole_next() {
            return Ok(Some(self.whole_work(v)));
        }
        Ok(None)
    }

    fn next_inner(&mut self, free: &Free, ctl: &mut Ctl) -> Res<()> {
        self.advance()?;
        let (mut s, mut c) = (free.sessions, free.checks);
        let mut started = false;
        while s > 0 && self.stage != Stage::Over {
            let in_use = self.sessions.saturating_sub(s);
            match self.next_session(s, in_use)? {
                Some(w) => {
                    ctl.start(w);
                    s = s.saturating_sub(1);
                    started = true;
                }
                None => break,
            }
        }
        while c > 0 && self.stage != Stage::Over {
            match self.next_check()? {
                Some(w) => {
                    ctl.start(w);
                    c = c.saturating_sub(1);
                    started = true;
                }
                None => break,
            }
        }
        if !started && free.running.is_empty() && self.stage != Stage::Over {
            let open: Vec<String> = self.open_specs().into_iter().map(|p| p.key).collect();
            self.stop(format!("stopped: nothing runs and nothing can start ({:?}; open places: {})", self.stage, open.join(", ")));
        }
        Ok(())
    }

    fn on_done(&mut self, id: &str, p: Pending, d: Option<Done>, ctl: &mut Ctl) -> Res<()> {
        self.busy.remove(id);
        for r in self.rt.values_mut() {
            r.running.remove(id);
        }
        let session = |d: Option<Done>| -> Res<Out> { session_of(d) };
        match p {
            Pending::Planner { who, kind, fid, repair } => {
                let o = session(d)?;
                self.on_planner(&who, &kind, &fid, repair, &o, ctl)
            }
            Pending::Loader { area } => {
                let label = format!("loader-{}-{}", safe(if area.is_empty() { "root" } else { &area }), self.sites.get(&area).map_or(0, |s| s.loads));
                match session(d) {
                    Ok(o) => self.on_loader(&area, &label, &o),
                    Err(e) => {
                        if let Some(s) = self.sites.get_mut(&area) {
                            s.loading = None;
                        }
                        self.rec.loaders.push(json!({"site": area, "error": e}));
                    }
                }
                Ok(())
            }
            Pending::Worker { key, attempt } => {
                let o = session(d).unwrap_or_else(|e| Out { stopped: Some(e), ..Out::default() });
                self.on_worker(&key, attempt, o, ctl)
            }
            Pending::Sorter { key, attempt } => self.on_sorter(&key, attempt, &checked_of(d)?, ctl),
            Pending::Accept { key, attempt } => self.on_accept(&key, attempt, &checked_of(d)?, ctl),
            Pending::Gate { stage, ids, texts, gone, version, applied, scratch } => self.on_gate(&stage, &ids, &texts, &gone, version, applied, &scratch, &checked_of(d)?),
            Pending::Probe { join, cwd } => self.on_probe(&join, &cwd, &session(d)?),
            Pending::ProbeCheck { join } => {
                let c = checked_of(d)?;
                if c.run.passed {
                    self.probes.insert(join.clone(), "passed".to_owned());
                } else if !c.stopped {
                    self.probe_failed(&join, &c.run.feedback());
                }
                if let Some(x) = self.rec.probes.iter_mut().rev().find(|x| x.get("join").and_then(Value::as_str) == Some(&join)) {
                    x["check"] = c.json();
                }
                Ok(())
            }
            Pending::Acceptance => {
                self.on_acceptance(&session(d)?);
                Ok(())
            }
            Pending::Landing { batch, version, escaping } => self.on_landing(batch, version, &escaping, &checked_of(d)?, ctl),
            Pending::Whole { version } => self.on_whole(version, &checked_of(d)?),
            Pending::Lens { box_id } => {
                let o = session(d).unwrap_or_else(|e| Out { stopped: Some(e), ..Out::default() });
                self.on_lens(&box_id, &o);
                Ok(())
            }
            Pending::Merger { passed, file } => {
                let o = session(d).unwrap_or_else(|e| Out { stopped: Some(e), ..Out::default() });
                self.on_merger(*passed, &file, &o);
                Ok(())
            }
            Pending::Baseline => {
                let c = checked_of(d);
                self.event("baseline ahead", json!({"modules": c.as_ref().map_or_else(|e| json!({"error": e}), |c| json!(c.output))}));
                Ok(())
            }
            Pending::Reader { at_end } => {
                let o = session(d).unwrap_or_else(|e| Out { stopped: Some(e), ..Out::default() });
                self.on_reader(at_end, &o);
                Ok(())
            }
            Pending::FinalAccept => {
                self.final_accept_running = false;
                let c = checked_of(d)?;
                self.final_accept = Some(json!({"passed": c.run.passed, "tests": self.accept.iter().map(|t| json!({"file": t.file, "names": t.names})).collect::<Vec<_>>(), "check": c.json()}));
                Ok(())
            }
        }
    }

    /// The run's row: what happened, by the ledger and the records, and the timeline of every piece of work.
    fn row(&self, timeline: &[Value]) -> Value {
        let places: Vec<Value> = self
            .plan
            .places
            .iter()
            .map(|p| {
                let r = self.rt.get(&p.key).cloned().unwrap_or_default();
                json!({"key": p.key, "box": p.box_id, "source": p.source, "after": p.after, "state": self.state(&p.key).map(|s| format!("{s:?}")), "end": r.end,
                    "landed_at": r.landed_at, "attempts": r.attempts.iter().map(Attempt::json).collect::<Vec<_>>()})
            })
            .collect();
        let tokens: u64 = self.rt.values().flat_map(|r| r.attempts.iter()).map(|a| a.usage.sum()).sum::<u64>().saturating_add(
            [&self.rec.planners, &self.rec.loaders, &self.rec.probes, &self.rec.acceptance, &self.rec.lenses, &self.rec.merges, &self.rec.readers]
                .iter()
                .flat_map(|v| v.iter())
                .map(|x| step2::usage_json(x.get("usage").unwrap_or(&Value::Null)).sum())
                .sum::<u64>(),
        );
        let (sw, sb, ss) = dispatch4::widths(timeline, "session");
        let (cw, cb, cs) = dispatch4::widths(timeline, "check");
        json!({"ended": self.ended, "t0": self.t0, "t1": now(), "ms": now().saturating_sub(self.t0), "line_version": self.version,
            "places": places, "landed": self.plan.places.iter().filter(|p| self.state(&p.key) == Some(State::Landed)).count(), "planned": self.plan.places.len(),
            "plan": plan3::plan_json(&self.plan), "applied_joins": self.applied.keys().collect::<Vec<_>>(), "tokens": tokens,
            "planners": self.rec.planners, "loaders": self.rec.loaders, "gates": self.rec.gates, "probes": self.rec.probes, "acceptance": self.rec.acceptance,
            "landings": self.rec.landings, "wholes": self.rec.wholes, "notices": self.rec.notices, "found": self.rec.found, "lenses": self.rec.lenses,
            "merges": self.rec.merges, "border_changes": self.rec.border_changes, "events": self.rec.events, "hand_back": self.rec.hand_back,
            "early": {"started": self.early.started, "thrown": self.early.thrown, "on": self.early.on()}, "held_by_bound": self.held_by_bound,
            "design": if self.first { "first" } else { "v2" }, "readers": self.rec.readers, "first": self.first_json(),
            "rates_ms": {"load": mean(&self.load_ms), "fork": mean(&self.fork_ms), "cold": mean(&self.cold_ms), "whole": mean(&self.whole_ms)},
            "slots": {"sessions": self.sessions, "checks": self.checks, "session_widest": sw, "session_busy_ms": sb, "session_span_ms": ss, "check_widest": cw, "check_busy_ms": cb, "check_span_ms": cs},
            "timeline": timeline})
    }

    /// Runs the pipeline on the engine to its end; gives the row (also kept as `row.json` in the output folder).
    /// What this run leaves to memory (part 1): its figures per kind of work; the joins that held and the checks tied
    /// to places that passed, only when it ended with its whole check passed.
    pub(crate) fn memory_out(&self) -> (crate::memory4::Figures, Vec<String>, Vec<String>) {
        let f = crate::memory4::Figures { load: mean(&self.load_ms), fork: mean(&self.fork_ms), cold: mean(&self.cold_ms), whole: mean(&self.whole_ms), gap: self.landing_gap() };
        if self.ended.as_deref() != Some("done") {
            return (f, Vec::new(), Vec::new());
        }
        let joins = self
            .plan
            .joins
            .iter()
            .filter(|j| j.word != "file")
            .map(|j| format!("`{}`: {} `{} {}`: {}", j.file, j.action, j.word, j.qual, j.text.lines().next().unwrap_or_default()))
            .collect();
        let passed = self.final_accept.as_ref().and_then(|v| v.get("passed")) == Some(&Value::Bool(true));
        let checks = if passed { self.accept.iter().map(|t| format!("`{}` ({}) tied to {}", t.file, t.names.join(", "), t.places.join(", "))).collect() } else { Vec::new() };
        (f, joins, checks)
    }

    pub(crate) fn go(&mut self) -> Res<Value> {
        let (s, c) = (self.sessions, self.checks);
        let timeline = dispatch4::drive(self, s, c)?;
        let row = self.row(&timeline);
        crate::util::write_json(&self.out.join("row.json"), &row)?;
        Ok(row)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The first design's arm (4-OD8): writers over runs of nearby places on own copies (D85, D86), its dispatcher's
// rule (D89), the landing backlog that slows new starts (D88), and its two fresh readers (D84; its section 3).
// ---------------------------------------------------------------------------------------------------------------

/// What the first design's planner is told (4-OD8: one planner without levels).
const FIRST_PLANNER: &str = "\n\nIn this run you are the only planner: no box gets a planner of its own, so name every place of every \
                             box yourself. The field `large` has no effect here.\n";

/// What a first-design writer is told at its start (D85, D86).
const FIRST_WRITER: &str = "You are a writer. You take a run of nearby places, one after another, in your own copy of the \
                            repository (this folder). Each place comes in its own message, written as for a worker of one \
                            place: propose its change in the form it gives; a program applies it to your copy and checks \
                            it, and sends a failure back to you. A place that passed stays in your copy, so your later \
                            places see it. Other writers work in their own copies; their changes join yours when they land.";

/// How a writer's attempt started: its first place, or its next place along its run.
const NEW_WRITER: &str = "new writer";
const NEXT_PLACE: &str = "next place";

/// Where a taker's places come from (D85): an area's ready places no writer holds, or a live writer's unstarted ones.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum RunFrom {
    Area(String),
    Writer(String),
}

impl Pipe {
    /// The landing backlog's size (D88, D89: "open no new place while the landing backlog is above its size"): the
    /// passes expected during one whole check (its measured time over the measured gap between passes), at least 1;
    /// before both figures exist, the number of session slots.
    fn first_bound(&self) -> usize {
        if let Some(b) = self.kn.bound {
            return b.max(1);
        }
        let t = &self.fd.pass_times;
        let n = u64::try_from(t.len().saturating_sub(1)).unwrap_or(0);
        let gap = t.last().zip(t.first()).and_then(|(l, f)| l.saturating_sub(*f).checked_div(n));
        match (mean(&self.whole_ms), gap) {
            (Some(w), Some(g)) if g > 0 => usize::try_from(w.checked_div(g).unwrap_or(1)).unwrap_or(usize::MAX).max(1),
            _ => self.sessions.max(1),
        }
    }

    /// D89: a new writer only where the run's expected work exceeds a writer's start, by the job's own figures (a
    /// warm writer's time per place; the extra a new writer pays); before both exist, it starts.
    fn worth_a_writer(&self, n: usize) -> bool {
        match (mean(&self.fd.new_ms), mean(&self.fd.warm_ms)) {
            (Some(new), Some(warm)) => u64::try_from(n).unwrap_or(u64::MAX).saturating_mul(warm) > new.saturating_sub(warm),
            _ => true,
        }
    }

    /// The longest remaining run for a taker (D85): an area's unassigned ready places (all of them), or the later half,
    /// rounded up, of a live writer's unstarted places (never a place in work); `except` is the taker itself. Ties go
    /// to an unassigned area.
    fn longest_run(&self, runs: &BTreeMap<String, Vec<String>>, except: Option<&str>) -> Option<(usize, RunFrom)> {
        let mut c: Vec<(usize, RunFrom)> = runs.iter().filter(|(_, v)| !v.is_empty()).map(|(a, v)| (v.len(), RunFrom::Area(a.clone()))).collect();
        c.extend(self.fd.writers.iter().filter(|(id, w)| w.alive && Some(id.as_str()) != except && !w.queue.is_empty()).map(|(id, w)| (w.queue.len().div_ceil(2), RunFrom::Writer(id.clone()))));
        c.sort_by(|x, y| y.0.cmp(&x.0).then_with(|| x.1.cmp(&y.1)));
        c.into_iter().next()
    }

    fn take_run(&mut self, runs: &mut BTreeMap<String, Vec<String>>, from: &RunFrom) -> Vec<String> {
        match from {
            RunFrom::Area(a) => runs.remove(a).unwrap_or_default(),
            RunFrom::Writer(w) => self.fd.writers.get_mut(w).map(|x| x.queue.split_off(x.queue.len() / 2).into_iter().collect()).unwrap_or_default(),
        }
    }

    /// One place to start, by D89's rule on D85's unit: an idle writer goes on along its run (or takes unstarted places
    /// from the longest remaining run); else a new writer starts on the place with the longest run behind it. No new
    /// place opens while the landing backlog is above its size.
    fn first_next(&mut self, ready: &[String]) -> Res<Option<Work>> {
        if ready.is_empty() {
            return Ok(None);
        }
        let waiting = self.landing.len().saturating_add(self.batches.iter().map(Vec::len).sum::<usize>());
        if waiting > self.first_bound() {
            self.fd.held = self.fd.held.saturating_add(1);
            return Ok(None);
        }
        let is_ready: BTreeSet<&str> = ready.iter().map(String::as_str).collect();
        for w in self.fd.writers.values_mut() {
            w.queue.retain(|k| is_ready.contains(k.as_str()));
        }
        // A ready place no live writer holds goes to the live writer of a place before it (a chain stays in one hand);
        // the rest form the unassigned runs, by area, in the plan's order.
        let queued: BTreeSet<String> = self.fd.writers.values().filter(|w| w.alive).flat_map(|w| w.queue.iter().cloned()).collect();
        let mut runs: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for k in ready.iter().filter(|k| !queued.contains(*k)) {
            let Some(p) = self.spec(k) else { continue };
            let by = p.after.iter().rev().find_map(|a| self.fd.writer_of.get(a)).filter(|w| self.fd.writers.get(*w).is_some_and(|x| x.alive)).cloned();
            match by.and_then(|w| self.fd.writers.get_mut(&w)) {
                Some(x) => x.queue.push_back(k.clone()),
                None => runs.entry(Code::area_of(&p.file)).or_default().push(k.clone()),
            }
        }
        let idle: Vec<String> = self.fd.writers.iter().filter(|(_, w)| w.alive && w.current.is_none() && !self.is_busy(&w.session)).map(|(id, _)| id.clone()).collect();
        for wid in idle {
            if self.fd.writers.get(&wid).is_some_and(|w| w.queue.is_empty())
                && let Some((_, from)) = self.longest_run(&runs, Some(&wid))
            {
                let taken = self.take_run(&mut runs, &from);
                if !taken.is_empty() {
                    self.event("a writer takes a run", json!({"writer": wid, "from": format!("{from:?}"), "places": taken}));
                }
                if let Some(w) = self.fd.writers.get_mut(&wid) {
                    w.queue.extend(taken);
                }
            }
            if let Some(k) = self.fd.writers.get_mut(&wid).and_then(|w| w.queue.pop_front()) {
                return self.writer_place(&wid, &k, false).map(Some);
            }
        }
        let Some((n, from)) = self.longest_run(&runs, None) else { return Ok(None) };
        let working = self.fd.writers.values().any(|w| w.alive && (w.current.is_some() || !w.queue.is_empty()));
        if working && !self.worth_a_writer(n) {
            return Ok(None);
        }
        let taken = self.take_run(&mut runs, &from);
        let Some((k, rest)) = taken.split_first() else { return Ok(None) };
        let wid = format!("w{}", self.fd.writers.len().saturating_add(1));
        let own = self.run.join(format!("writers/{wid}"));
        copy_fresh(&self.line(), &own)?;
        self.fd.writers.insert(wid.clone(), Writer { session: uuid()?, own, queue: rest.iter().cloned().collect(), alive: true, ..Writer::default() });
        self.event("a new writer", json!({"writer": wid, "from": format!("{from:?}"), "places": taken}));
        self.writer_place(&wid, k, true).map(Some)
    }

    /// A place started by writer `wid`: its first (a new session handed its part of the joins and the exact locations
    /// from the map, D86), or its next along the run (the same session, resumed).
    fn writer_place(&mut self, wid: &str, key: &str, new: bool) -> Res<Work> {
        let Some(w) = self.fd.writers.get(wid).cloned() else { return Err(format!("no writer {wid}")) };
        let Some(spec) = self.spec(key) else { return Err(format!("no place {key}")) };
        let body = self.worker_prompt(&spec, &w.own);
        let prompt = if new {
            let area = Code::area_of(&spec.file);
            let mine: Vec<PlaceSpec> = std::iter::once(spec.clone()).chain(w.queue.iter().filter_map(|k| self.spec(k)).filter(|p| Code::area_of(&p.file) == area)).collect();
            let refs: Vec<&PlaceSpec> = mine.iter().collect();
            let checks = work4::checks_md(self.code(), &self.ctx.spec, &spec.file);
            let (record, _) = self.code().site_record(&w.own, &area, &refs, &self.kn.conv, &checks);
            format!("Run {}.\n\n{FIRST_WRITER}\n\n## Your area, from the map (locations made by a program)\n\n{record}\n\n---\n\n{body}", Self::tag())
        } else {
            format!("Your next place in this run.\n\n{body}")
        };
        let mode = if new { Mode::New(w.session.clone()) } else { Mode::Resume(w.session.clone()) };
        let work = self.start_attempt(key, "worker", if new { NEW_WRITER } else { NEXT_PLACE }, mode, w.own, prompt)?;
        self.fd.writer_of.insert(key.to_owned(), wid.to_owned());
        if let Some(x) = self.fd.writers.get_mut(wid) {
            x.current = Some(key.to_owned());
            x.places = x.places.saturating_add(1);
        }
        Ok(work)
    }

    /// The writer of `key` is free for its next place.
    fn free_writer(&mut self, key: &str) {
        if let Some(w) = self.fd.writer_of.get(key).and_then(|w| self.fd.writers.get_mut(w))
            && w.current.as_deref() == Some(key)
        {
            w.current = None;
        }
    }

    /// After a writer's answer: a stall ends it (2-OD11); a window past half ends its run (D85: "a run's length is
    /// bounded because a window fills and its turns slow"; the window as the platform reports it).
    fn writer_after(&mut self, key: &str, stop: Option<&str>, o: &Out) {
        let Some(w) = self.fd.writer_of.get(key).and_then(|w| self.fd.writers.get_mut(w)) else { return };
        if !o.session_id.is_empty() && w.session != o.session_id {
            return;
        }
        match stop {
            Some(s) if s != dispatch4::STOPPED => {
                w.alive = false;
                w.queue.clear();
                w.current = None;
                w.why_ended = format!("stalled ({s})");
            }
            Some(_) => {}
            None => {
                let ctx = o.last().map_or(0, |u| u.input.saturating_add(u.cache_read).saturating_add(u.cache_write));
                let window = o.result.get("modelUsage").and_then(Value::as_object).map_or(0, |m| m.values().filter_map(|x| x.get("contextWindow").and_then(Value::as_u64)).max().unwrap_or(0));
                if window > 0 && ctx.saturating_mul(2) > window {
                    w.alive = false;
                    w.queue.clear();
                    w.why_ended = format!("its window passed half ({ctx} of {window} tokens)");
                }
            }
        }
    }

    /// A place passed its sorter (D87): its landing's base is its files in the writer's copy before its first passed
    /// change; the change stays in the writer's copy (a specialist's is merged into it); the writer is free.
    fn first_passed(&mut self, key: &str, a: &Attempt) -> Res<BTreeMap<String, String>> {
        let mut base = self.fd.base.get(key).cloned().unwrap_or_default();
        for (f, t) in &a.base {
            base.entry(f.clone()).or_insert_with(|| t.clone());
        }
        self.fd.base.insert(key.to_owned(), base.clone());
        self.fd.pass_times.push(now());
        let own = self.fd.writer_of.get(key).and_then(|w| self.fd.writers.get(w)).map(|w| w.own.clone());
        if let Some(own) = own {
            for (f, t) in &a.texts {
                if a.cwd == own {
                    write(&own.join(f), t)?;
                    continue;
                }
                let (b, cur) = (a.base.get(f).cloned().unwrap_or_default(), read(&own.join(f)).unwrap_or_default());
                if let Merged::Clean(x) | Merged::Lists(x) | Merged::LastWriter(x) = work4::merge3(&self.run.join("merge"), f, &b, &cur, t)? {
                    write(&own.join(f), &x)?;
                }
            }
        }
        self.free_writer(key);
        Ok(base)
    }

    /// A place made again or re-opened goes back to its writer (D88: "the piece at fault, back to its writer"), with
    /// its files in the writer's copy as the line holds them now.
    fn first_back(&mut self, key: &str) -> Res<()> {
        if !self.first {
            return Ok(());
        }
        self.fd.base.remove(key);
        self.free_writer(key);
        let Some(wid) = self.fd.writer_of.get(key).cloned() else { return Ok(()) };
        let Some(own) = self.fd.writers.get(&wid).filter(|w| w.alive).map(|w| w.own.clone()) else { return Ok(()) };
        let mut files: BTreeSet<String> = self.rt.get(key).map(|r| r.attempts.iter().flat_map(|a| a.texts.keys().cloned()).collect()).unwrap_or_default();
        if let Some(p) = self.spec(key) {
            files.insert(p.file);
        }
        let line = self.line();
        for f in &files {
            match read(&line.join(f)) {
                Ok(t) => write(&own.join(f), &t)?,
                Err(_) if own.join(f).is_file() => std::fs::remove_file(own.join(f)).map_err(|e| e.to_string())?,
                Err(_) => {}
            }
        }
        if let Some(w) = self.fd.writers.get_mut(&wid)
            && !w.queue.iter().any(|k| k == key)
        {
            w.queue.push_front(key.to_owned());
        }
        Ok(())
    }

    /// A fresh reader (4-OD8, on the strongest model): of the joins before release (D84: "one fresh session that did
    /// not write them reads them against the request"), or of the whole change at the hand-back (the first design's
    /// section 3: "one fresh reader that wrote nothing reads the joined change against the request").
    fn reader_work(&mut self, at_end: bool) -> Res<Work> {
        let which = if at_end { "end" } else { "joins" };
        let cwd = self.fresh_copy(&format!("reader/{which}"))?;
        let body = if at_end {
            let files = work4::changed_files(&self.ctx.fixed, &self.line())?;
            let places: String = self.plan.places.iter().map(|p| format!("- `{}` ({}): {}\n", p.key, self.state(&p.key).map(|s| format!("{s:?}")).unwrap_or_default(), p.what)).collect();
            let what = format!("## The places\n\n{places}\n## The change\n\n```diff\n{}```\n", udiff(&self.ctx.fixed, &self.line(), &files));
            work4::reader_body(&self.request, &self.kn.conv, "the whole change as it goes back to the user (the kit's line against the folder before the work)", &what)
        } else {
            let joins = plan3::plan_json(&Plan { joins: self.plan.joins.clone(), ..Plan::default() });
            let what = format!("## The joins, as written\n\n```json\n{}\n```\n", serde_json::to_string_pretty(&joins).unwrap_or_default());
            work4::reader_body(&self.request, &self.kn.conv, "the joins: the shared decisions one planner wrote for this job, before any place is written (every place inherits them)", &what)
        };
        if at_end {
            self.fd.final_running = true;
        } else {
            self.fd.reader = 2;
        }
        let ask = Ask { kind: "reader", model_key: "lens_model", label: format!("reader-{which}"), prompt: format!("Run {}.\n\n{body}", Self::tag()), mode: Mode::New(uuid()?), cwd };
        Ok(self.session_work(ask, Pending::Reader { at_end }, "", if at_end { "the reader of the whole change" } else { "the reader of the joins" }))
    }

    /// A reader's answer: the joins reader's defects go to the planner once, before release (the planner decides
    /// content); the final reader's findings are stated in the hand-back and gate nothing.
    fn on_reader(&mut self, at_end: bool, o: &Out) {
        let findings = last_json(&o.result_text).ok().and_then(|v| v.get("findings").cloned()).unwrap_or(Value::Null);
        let defects: Vec<Value> = findings.as_array().map(|a| a.iter().filter(|f| f.get("severity").and_then(Value::as_str) == Some("defect")).cloned().collect()).unwrap_or_default();
        self.rec.readers.push(json!({"at_end": at_end, "session": o.session_id, "stop": step2::stop_of(o), "usage": o.usage().json(), "defects": defects.len(), "findings": findings, "t": now()}));
        if at_end {
            self.fd.final_running = false;
            self.fd.final_read = Some(findings);
            return;
        }
        self.fd.reader = 3;
        if !defects.is_empty() {
            self.find(
                "",
                format!(
                    "A fresh reader, who did not write the joins, read them against the request before any place is written (D84). Its defects:\n```json\n{}\n```\nChange the joins where it is right; keep them where it is not, and say why.",
                    serde_json::to_string_pretty(&defects).unwrap_or_default()
                ),
                Vec::new(),
            );
        }
    }

    fn first_json(&self) -> Value {
        if !self.first {
            return Value::Null;
        }
        let writers: Vec<Value> = self.fd.writers.iter().map(|(id, w)| json!({"id": id, "session": w.session, "places": w.places, "alive": w.alive, "why_ended": w.why_ended})).collect();
        json!({"writers": writers, "writer_of": self.fd.writer_of, "held_by_backlog": self.fd.held, "bound": self.first_bound(),
            "new_ms": mean(&self.fd.new_ms), "warm_ms": mean(&self.fd.warm_ms), "joins_reader": self.fd.reader, "final_read": self.fd.final_read})
    }
}

impl Policy for Pipe {
    fn next(&mut self, free: &Free, ctl: &mut Ctl) {
        if let Err(e) = self.next_inner(free, ctl) {
            self.stop(format!("stopped: {e}"));
        }
    }

    fn done(&mut self, id: &str, _result: Value, ctl: &mut Ctl) {
        let d = self.mail.lock().ok().and_then(|mut m| m.remove(id));
        let Some(p) = self.pending.remove(id) else { return };
        if let Err(e) = self.on_done(id, p, d, ctl) {
            self.stop(format!("stopped: {e}"));
        }
    }

    fn over(&self) -> bool {
        self.stage == Stage::Over
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The self-test (4-S4): the pipeline on a made-up Go module, with scripted sessions and real checks.
// ---------------------------------------------------------------------------------------------------------------

/// The made-up module: `b` uses `a.F`; `c`'s test pins `a.G`'s value, which no check of `a` sees.
pub(crate) const SAMPLE: [(&str, &str); 5] = [
    ("go.mod", "module kit2sample\n\ngo 1.21\n"),
    ("a/a.go", "package a\n\n// F adds one.\nfunc F(x int) int {\n\treturn x + 1\n}\n\n// G gives two.\nfunc G() int {\n\treturn 2\n}\n"),
    ("b/b.go", "package b\n\nimport \"kit2sample/a\"\n\n// H uses F.\nfunc H() int {\n\treturn a.F(1)\n}\n"),
    ("c/c.go", "package c\n"),
    ("c/c_test.go", "package c\n\nimport (\n\t\"testing\"\n\n\t\"kit2sample/a\"\n)\n\nfunc TestG(t *testing.T) {\n\tif a.G() != 2 {\n\t\tt.Fatal(\"G changed\")\n\t}\n}\n"),
];

const SAMPLE_PLAN: &str = r#"{"boxes": [{"id": "b1", "packages": ["a"], "what": "package a of the sample", "large": false, "last": false}],
 "joins": [{"id": "j1", "file": "a/a.go", "item": "const Kit2Step", "action": "add", "text": "const Kit2Step = 1", "stage": "first", "boxes": ["b1"], "check": "stays 1", "doubtful": true, "second_route": "write the number where it is used"}],
 "rules": [],
 "places": [{"box": "b1", "file": "a/a.go", "item": "func F", "what": "as the request says", "after": []}, {"box": "b1", "file": "a/a.go", "item": "func G", "what": "as the request says", "after": []}],
 "drop_joins": [], "drop_places": [], "decisions": [], "notes": ""}"#;

const SAMPLE_ACCEPT: &str = r#"{"tests": [{"file": "a/kit2_accept_1_test.go", "text": "package a\n\nimport \"testing\"\n\nfunc TestKit2Accept1(t *testing.T) {\n\tif G() != 2 {\n\t\tt.Fatal(\"G\")\n\t}\n}\n", "names": ["TestKit2Accept1"], "places": ["a/a.go#G"], "why": "G keeps giving two"}]}"#;

/// A worker's scripted answer.
fn edits_answer(edits: &[(&str, &str, &str)]) -> Out {
    let e: Vec<Value> = edits.iter().map(|(f, o, n)| json!({"file": f, "old": o, "new": n})).collect();
    step2::said(&format!("```json\n{}\n```", json!({"edits": e, "entry": {"decided": [], "found": [], "half_done": []}})))
}

/// The pipeline's self-test: a batch of two places fails gate 2 and is split to name the one at fault; a whole check
/// fails on a landing no check of its package sees, is bisected over the snapshots, and re-opens its place; the
/// bound holds landings while places still start; the hand-back keeps the earlier state, and fails on a marker.
/// A made-up Go job for a self-test, under `root`: `files` written as its fixed folder, the config's first Go job's
/// settings, a build cache made by `go vet` (and `go test`, which must pass, when `tests_pass`).
pub(crate) fn sample_ctx(cfg: &Config, root: &Path, files: &[(&str, &str)], tests_pass: bool) -> Res<Arc<Ctx>> {
    remove(root)?;
    let fixed = root.join("fixed");
    for (f, t) in files {
        write(&fixed.join(f), t)?;
    }
    let mut spec = crate::job4::Spec::all(cfg)?.into_iter().find(|s| s.lang == crate::job4::Lang::Go).ok_or("no Go job in the config")?;
    spec.id = "selftest".to_owned();
    spec.repo.clone_from(&fixed);
    spec.no_tests = false;
    let gocache = root.join("gocache");
    let env = spec.env(&gocache);
    for argv in [vec!["go", "vet", "./..."], vec!["go", "test", "-count=1", "./..."]] {
        let (p, rest) = argv.split_first().ok_or("empty command")?;
        let o = std::process::Command::new(p).args(rest).current_dir(&fixed).env_clear().envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str()))).output().map_err(|e| e.to_string())?;
        if !o.status.success() && (tests_pass || *p != "go" || rest.first() != Some(&"test")) {
            return Err(format!("the sample module does not pass `{}`: {}", argv.join(" "), String::from_utf8_lossy(&o.stderr)));
        }
    }
    Ok(Arc::new(Ctx::new(spec, fixed, gocache, vec![String::new()], root.join("job"), &root.join("checks"), cfg.s("import_fix").ok())?))
}

pub(crate) fn selftest(cfg: &Config, scratch: &Path) -> Res<(String, bool)> {
    let root = scratch.join("pipe");
    let ctx = sample_ctx(cfg, &root, &SAMPLE, true)?;
    let fixed = ctx.fixed.clone();
    let fkey = safe(&PlaceSpec::key_of("a/a.go", "F"));
    let counts: Arc<Mutex<BTreeMap<String, usize>>> = Arc::new(Mutex::new(BTreeMap::new()));
    let c2 = Arc::clone(&counts);
    let script = Script(Box::new(move |a: &Ask| {
        let n = |k: &str| {
            c2.lock().map_or(0, |mut m| {
                let e = m.entry(k.to_owned()).or_insert(0);
                *e = e.saturating_add(1);
                *e
            })
        };
        match a.kind {
            "planner" if n("planner") == 1 => step2::said(&format!("```json\n{SAMPLE_PLAN}\n```")),
            "planner" => step2::said("```json\n{\"boxes\": [], \"joins\": [], \"rules\": [], \"places\": [], \"drop_joins\": [], \"drop_places\": [], \"decisions\": [{\"finding\": \"\", \"answer\": \"no change\"}], \"notes\": \"\"}\n```"),
            "loader" => step2::said("loaded"),
            "probe" => edits_answer(&[("a/a.go", "\treturn 2\n", "\treturn 2 * Kit2Step\n")]),
            "acceptance" => step2::said(&format!("```json\n{SAMPLE_ACCEPT}\n```")),
            "lens" => step2::said("```json\n{\"findings\": []}\n```"),
            _ if a.label.contains(&fkey) => {
                let now = read(&a.cwd.join("a/a.go")).unwrap_or_default();
                if n("F") == 1 {
                    edits_answer(&[("a/a.go", "func F(x int) int {\n\treturn x + 1\n}", "func F(x, y int) int {\n\treturn x + y\n}")])
                } else if now.contains("func F(x, y int) int {\n\treturn x + y\n}") {
                    edits_answer(&[("a/a.go", "func F(x, y int) int {\n\treturn x + y\n}", "func F(x int) int {\n\treturn 1 + x\n}")])
                } else {
                    edits_answer(&[("a/a.go", "\treturn x + 1\n", "\treturn 1 + x\n")])
                }
            }
            _ if read(&a.cwd.join("a/a.go")).unwrap_or_default().contains("\treturn 3\n") => edits_answer(&[("a/a.go", "\treturn 3\n", "\treturn 1 + 1\n")]),
            _ => edits_answer(&[("a/a.go", "\treturn 2\n", "\treturn 3\n")]),
        }
    }));
    let kn = Knobs { k: 3, ks: 1, kp: 2, lease_ms: 120_000, map_bound: 100, rounds: 2, conv: Vec::new(), bound: None, load_ahead: 0 };
    let request = "Make G give three, and let F take a second number to add.";
    let mut p = Pipe::new(Arc::clone(&ctx), Arc::new(script), kn, request, &fixed, &root.join("run"), &root.join("out"), Some(&fixed), 3, 1)?;
    let row = p.go()?;
    let mut lines: Vec<String> = Vec::new();
    let mut ok = true;
    let mut note = |cond: bool, what: String| {
        ok = ok && cond;
        lines.push(format!("- {}: {what}", if cond { "held" } else { "DID NOT HOLD" }));
    };
    let ev = |what: &str| p.rec.events.iter().filter(|e| e.get("what").and_then(Value::as_str) == Some(what)).cloned().collect::<Vec<_>>();
    let (fk, gk) = (PlaceSpec::key_of("a/a.go", "F"), PlaceSpec::key_of("a/a.go", "G"));
    note(p.ended.as_deref() == Some("done"), format!("the run ended `{}` after {} versions of the line", p.ended.clone().unwrap_or_default(), p.version));
    note(p.probes.get("j1").is_some_and(|s| s == "passed"), "doubtful join `j1` was probed small and passed before any place was worked".to_owned());
    let split = ev("batch split");
    let named = ev("named at fault by its batch");
    note(!split.is_empty() && named.iter().any(|e| e.pointer("/detail/place").and_then(Value::as_str) == Some(&fk)), format!("a batch of two failed gate 2 (F's new header breaks package b), was split ({}), and named F ({})", split.len(), named.len()));
    let reopened = ev("reopen");
    let failed_whole = p.rec.wholes.iter().filter(|w| w.get("passed") == Some(&Value::Bool(false))).count();
    note(failed_whole > 0 && reopened.iter().any(|e| e.pointer("/detail/place").and_then(Value::as_str) == Some(&gk)), format!("a whole check failed ({failed_whole} failing snapshot(s); c's test pins G), was split to G's landing, and G was re-opened"));
    let line_a = read(&p.line().join("a/a.go")).unwrap_or_default();
    note(p.state(&fk) == Some(State::Landed) && p.state(&gk) == Some(State::Landed) && line_a.contains("return 1 + x") && line_a.contains("return 1 + 1"), "F and G landed in the end, as their second answers".to_owned());
    note(p.final_accept.as_ref().and_then(|v| v.get("passed")) == Some(&Value::Bool(true)), "the acceptance check written before the work passed on the result (a fact at the hand-back, never a gate)".to_owned());
    note(p.lensed.contains("b1"), "a lens read box b1's landed work".to_owned());
    let user = root.join("run/user");
    let kept = root.join("run/user-kept");
    note(
        read(&user.join("a/a.go")).ok() == Some(line_a.clone()) && read(&kept.join("a/a.go")).ok() == read(&fixed.join("a/a.go")).ok() && user.join("kit2-user-note.txt").is_file(),
        "the hand-back changed the user's code in one step, kept the earlier state, and kept the user's own uncommitted file".to_owned(),
    );
    // The bound: one landing stacked on the last checked snapshot holds a waiting landing; a ready place still starts.
    p.stage = Stage::Work;
    p.ended = None;
    p.kn.bound = Some(1);
    let v = p.version;
    p.last_checked = v;
    p.landed_in.insert(v.saturating_add(1), vec!["(a landing)".to_owned()]);
    for q in ["K", "W"] {
        let k = PlaceSpec::key_of("a/a.go", q);
        p.plan.places.push(PlaceSpec { key: k.clone(), file: "a/a.go".to_owned(), qual: q.to_owned(), box_id: "b1".to_owned(), what: String::new(), after: Vec::new(), source: "self-test".to_owned() });
        p.ledger.add(&k, now())?;
        p.rt.entry(k).or_default();
    }
    let kk = PlaceSpec::key_of("a/a.go", "K");
    p.ledger.claim(&kk, "landing line", 60_000, now())?;
    p.landing.push(Passed { key: kk, attempt: 0, version: v, texts: BTreeMap::new(), joins_version: p.ledger.joins_version, base: BTreeMap::new() });
    let before = p.held_by_bound;
    let mut ctl = Ctl::default();
    p.next(&Free { sessions: 2, checks: 2, running: Vec::new() }, &mut ctl);
    let started = ctl.started();
    let landing = started.iter().any(|s| s.2.starts_with("landing"));
    let place = started.iter().any(|s| s.1 == Slot::Session && (s.3 == PlaceSpec::key_of("a/a.go", "W") || s.2 == "loading"));
    note(!landing && place && p.held_by_bound > before, format!("the bound held the waiting landing while place W still started ({})", started.iter().map(|s| format!("{} `{}`", s.2, s.3)).collect::<Vec<_>>().join(", ")));
    // The marker.
    let before_user = read(&user.join("a/a.go")).unwrap_or_default();
    let marked = BTreeMap::from([("a/a.go".to_owned(), format!("{line_a}\n// {} decide the name\n", work4::MARKER))]);
    let v = p.version;
    p.commit_on(v, &marked, &[])?;
    p.hand_back_now()?;
    note(
        p.rec.hand_back.get("handed_back") == Some(&Value::Bool(false)) && p.rec.hand_back.get("markers").and_then(Value::as_array).is_some_and(|m| !m.is_empty()) && read(&user.join("a/a.go")).unwrap_or_default() == before_user,
        format!("the hand-back failed on a marker and left the user's code as it was ({})", p.rec.hand_back.get("markers").cloned().unwrap_or(Value::Null)),
    );
    let mut md = String::from("# Step 4: self-test of the pipeline (4-S4)\n\nMade by `kit2 step4 selftest pipeline`: lane 2 on a made-up Go module (package `b` uses `a.F`; a test in package `c` pins `a.G`), with scripted sessions and real checks (gofmt, the import fix, go vet, go test), 3 session slots and 1 check slot.\n\n");
    md.push_str(&lines.join("\n"));
    md.push_str(&format!(
        "\n\nThe run: {} landings ({} passed), {} whole checks ({} failed), {} merges recorded, held by the bound {} times, early starts {}/{} thrown, {} ms.\n",
        p.rec.landings.len(),
        p.rec.landings.iter().filter(|l| l.get("passed") == Some(&Value::Bool(true))).count(),
        p.rec.wholes.len(),
        failed_whole,
        p.rec.merges.len(),
        row.get("held_by_bound").cloned().unwrap_or(Value::Null),
        p.early.thrown,
        p.early.started,
        row.get("ms").cloned().unwrap_or(Value::Null)
    ));
    md.push_str("\nEvents, in order:\n\n");
    for e in &p.rec.events {
        md.push_str(&format!("- {} {}\n", e.get("what").and_then(Value::as_str).unwrap_or_default(), e.get("detail").map(Value::to_string).unwrap_or_default().chars().take(200).collect::<String>()));
    }
    Ok((md, ok))
}
