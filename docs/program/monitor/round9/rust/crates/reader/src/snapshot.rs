//! The read step: the stored sessions, their helpers, who started whom, the marks pinned where they happened
//! (port of the part of the read step that reaches the page's data).

use crate::app_records::{AppIndex, AppRecord};
use crate::cache::{self, Cache, Dec, Enc, Got, Mark as FileMark};
use crate::embedded::PartsIndex;
use crate::error::{Diag, ReadError};
use crate::hooks;
use crate::js::{self, display_or_empty, get, truthy};
use crate::lines::Nesting;
use crate::model::{
    FileFacts, FileSession, FirstPageInput, Known, Launch, LaunchVia, Mark, Scope, SnapHelper,
    SnapHooks, SnapSession, SnapWrote, Snapshot, Visit,
};
use crate::settings_hooks::{ProjectHooks, hook_name, part_of, project_hooks, within};
use crate::starter::{StarterInput, starter_of};
use crate::status::HelperSpan;
use crate::transcript::{
    AgentCall, Fold, FoldAt, RawVisit, Transcript, TranscriptCtx, word_before_colon,
};
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use truth::{AppField, Place, Starter, Why};

/// Where the read starts.
#[derive(Debug, Clone)]
pub struct Sources {
    /// `~/.claude/projects`: one folder per project, each holding the transcripts.
    pub store: PathBuf,
    /// The repository: its `.claude/logs` holds the hooks' logs.
    pub repo: PathBuf,
    /// The project folders to read, matched by name; empty reads every folder of `store` (the checks' reader).
    /// Today's server passes its three (the repository's, the library's, the research runs').
    pub only: Vec<PathBuf>,
}

/// True when `dir` is one of `only` by its folder name, or `only` is empty.
fn chosen(dir: &Path, only: &[PathBuf]) -> bool {
    only.is_empty()
        || only
            .iter()
            .any(|o| o.file_name().is_some() && o.file_name() == dir.file_name())
}

/// The hooks whose logs the read step looks at.
const HOOKS: [&str; 10] = [
    "library-start",
    "tier-hook",
    "record-guard",
    "plan-gate",
    "window-ceiling",
    "count-gate",
    "fanout-gate",
    "owner-report",
    "journal-watch",
    "creep-gate",
];

/// The place of the map each hook stands at.
const HOOK_STEP: [(&str, &str); 10] = [
    ("library-start", "C.0"),
    ("tier-hook", "C.1"),
    ("plan-gate", "C.1"),
    ("creep-gate", "C.1"),
    ("record-guard", "C.2"),
    ("window-ceiling", "E.2"),
    ("count-gate", "D.1"),
    ("fanout-gate", "E.3"),
    ("owner-report", "S3.3"),
    ("journal-watch", "B3.1"),
];

fn step_of(hook: &str, default: &str) -> String {
    HOOK_STEP
        .iter()
        .find(|(h, _)| *h == hook)
        .map_or(default, |(_, s)| s)
        .to_string()
}

struct Helper {
    id: String,
    kind: String,
    model: String,
    finished: bool,
    t: Transcript,
    /// The times of its dated messages and replies, as the first page reads them (`Pulse::stamps`).
    stamps: Vec<f64>,
    /// The id of the call that started it, as its meta file names it (empty when it names none).
    tool_use: String,
    /// The description its meta file holds (empty when none).
    meta_desc: String,
    /// The meta file's name.
    meta_name: String,
}

struct Full {
    id: String,
    folder: String,
    t: Transcript,
    helpers: Vec<Helper>,
    parent: String,
    hooks_on: Option<Vec<String>>,
    /// What its project sets up; `None` when its transcript records no folder.
    hooks: Option<ProjectHooks>,
    /// Its file as the first page reads it, from the same read of the file.
    pulse: Pulse,
}

/// A hook's log: its lines, and when the log starts (0 when empty).
struct HookLog {
    lines: Vec<Value>,
    installed: f64,
    /// The log's path as the reader shows it.
    file: String,
}

fn sorted_names(dir: &Path, keep: impl Fn(&str) -> bool) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| keep(n))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

fn short_of(v: Option<&Value>) -> String {
    js::slice16(&display_or_empty(v), 8)
}

/// What each session's project sets up, read once per project from where Claude Code reads it ([`project_hooks`]); the
/// config folder is the store's parent (`<config>/projects`). A session whose transcript records no folder has none
/// read: which hooks it has is not known.
fn read_project_hooks(sessions: &mut [Full], store: &Path) {
    let Some(config) = store.parent() else {
        return;
    };
    let mut by_project: HashMap<String, ProjectHooks> = HashMap::new();
    for s in sessions.iter_mut().filter(|s| !s.t.cwd.is_empty()) {
        let h = by_project
            .entry(crate::paths::path_key(&s.t.cwd))
            .or_insert_with(|| project_hooks(Path::new(&s.t.cwd), config))
            .clone();
        s.hooks_on = Some(h.names());
        s.hooks = Some(h);
    }
}

/// A session's hooks for the page: what its project sets up, and each hook record of its and its helpers' transcripts.
fn snap_hooks(s: &Full) -> SnapHooks {
    let fired = std::iter::once(&s.t)
        .chain(s.helpers.iter().map(|h| &h.t))
        .flat_map(|t| t.hooks_fired.iter())
        .map(|(t, event, command, result)| {
            let name = hook_name(command);
            (*t, part_of(&name), name, event.clone(), result.clone())
        })
        .collect();
    let h = s.hooks.clone().unwrap_or_default();
    SnapHooks {
        project: s.hooks.as_ref().map(|_| s.t.cwd.clone()),
        set: h.set,
        read: h.read,
        fired,
    }
}

/// One transcript file to read and how its calls are placed.
struct Job {
    path: PathBuf,
    ctx: TranscriptCtx,
}

/// A helper's files, listed before the reads: its meta file's name and content, its kind, its read.
struct HelperFiles {
    name: String,
    meta: Value,
    kind: String,
    job: usize,
}

/// A session's files, listed before the reads.
struct SessionFiles {
    id: String,
    folder_path: PathBuf,
    job: usize,
    helpers: Vec<HelperFiles>,
}

/// The most threads that read transcripts at once (each holds one file's text).
const MAX_READERS: usize = 8;

/// Lists a session's transcript and its helpers' transcripts as jobs, in the order the read step reads them.
fn list_session(path: &Path, id: &str, folder_path: &Path, jobs: &mut Vec<Job>) -> SessionFiles {
    let research = folder_path.to_string_lossy().contains("research-runs");
    let job = jobs.len();
    jobs.push(Job {
        path: path.to_path_buf(),
        ctx: TranscriptCtx {
            kind: None,
            research,
        },
    });
    let mut helpers = Vec::new();
    let sub = folder_path.join(id).join("subagents");
    for m in sorted_names(&sub, |n| n.ends_with(".meta.json")) {
        let meta: Value = std::fs::read(sub.join(&m))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(Value::Null);
        let desc = display_or_empty(get(&meta, "description").filter(|v| truthy(Some(v))));
        let kind = word_before_colon(&desc).unwrap_or("").to_string();
        let hctx = TranscriptCtx {
            kind: Some(if kind.is_empty() {
                "build".to_string()
            } else {
                kind.clone()
            }),
            research,
        };
        let jsonl = m.replacen(".meta.json", ".jsonl", 1);
        let hjob = jobs.len();
        jobs.push(Job {
            path: sub.join(jsonl),
            ctx: hctx,
        });
        helpers.push(HelperFiles {
            name: m,
            meta,
            kind,
            job: hjob,
        });
    }
    SessionFiles {
        id: id.to_string(),
        folder_path: folder_path.to_path_buf(),
        job,
        helpers,
    }
}

/// One job's read: the transcript, its notes, and the file as the first page reads it.
struct JobRead {
    t: Transcript,
    d: Diag,
    pulse: Pulse,
}

/// A session file at the cache's last read of it (`cache.rs`): its mark, how it was read, the fold of its whole lines,
/// the first page's reading of them (when the first page was read), and what was skipped in them.
#[derive(Clone)]
pub(crate) struct JobCache {
    mark: FileMark,
    ctx: TranscriptCtx,
    fold: Fold,
    pulse: Option<Pulse>,
    skipped: u64,
    notes: Vec<String>,
}

impl JobCache {
    fn diag(&self) -> Diag {
        Diag {
            skipped: self.skipped,
            notes: self.notes.clone(),
        }
    }

    pub(crate) fn put(&self, e: &mut Enc) {
        self.mark.put(e);
        e.opt_str(self.ctx.kind.as_deref());
        e.bool(self.ctx.research);
        self.fold.put(e);
        e.bool(self.pulse.is_some());
        if let Some(p) = &self.pulse {
            p.put(e);
        }
        e.u64(self.skipped);
        e.strs(&self.notes);
    }

    pub(crate) fn take(d: &mut Dec<'_>) -> Option<Self> {
        Some(Self {
            mark: FileMark::take(d)?,
            ctx: TranscriptCtx {
                kind: d.opt_str()?,
                research: d.bool()?,
            },
            fold: Fold::take(d)?,
            pulse: if d.bool()? {
                Some(Pulse::take(d)?)
            } else {
                None
            },
            skipped: d.u64()?,
            notes: d.strs()?,
        })
    }
}

/// What a read of a job's file does to its place in the cache.
enum Update {
    Keep,
    Replace(Box<JobCache>),
    Drop,
}

/// A job's read, what it does to the cache, and the bytes it parsed (and whether the file was read whole).
struct JobOut {
    read: JobRead,
    update: Update,
    bytes: u64,
    whole: bool,
}

/// Folds `bytes` of a file (whole lines, or last its unended line) into `fold` and, when the first page is read, into
/// `pulse`, from the lines already folded.
fn fold_into(
    fold: &mut Fold,
    pulse: &mut Option<Pulse>,
    bytes: &[u8],
    at: &FoldAt<'_>,
    reminder: Option<&Regex>,
    d: &mut Diag,
) {
    if bytes.is_empty() {
        return;
    }
    let text = String::from_utf8_lossy(bytes);
    match (pulse.as_mut(), reminder) {
        (Some(p), Some(rx)) => fold.lines(&text, at, d, &mut |line, o, nesting| {
            if nesting == Nesting::Within {
                p.read(o, line, rx);
            }
        }),
        _ => fold.lines(&text, at, d, &mut |_, _, _| {}),
    }
}

/// Reads one job's file once: the transcript and, when the first page is read (`reminder` given), its `Pulse` from
/// the same lines. The first page's port read lines with serde_json's own nesting limit, so a line read past it is not
/// shown to the `Pulse`. With the cache's entry for the file (`last`), only what was added since is parsed; `keep`
/// keeps the fold for the cache. The read is the same either way.
fn read_job(
    job: &Job,
    px: &PartsIndex,
    reminder: Option<&Regex>,
    last: Option<&JobCache>,
    keep: bool,
) -> JobOut {
    let last = last.filter(|c| c.ctx == job.ctx && c.pulse.is_some() == reminder.is_some());
    let file = shown_path(&job.path);
    let at = FoldAt {
        path: &job.path,
        file: &file,
        ctx: &job.ctx,
        px,
    };
    let none = |d: Diag| JobOut {
        read: JobRead {
            t: Fold::new(&job.ctx).into_transcript(),
            d,
            pulse: Pulse::default(),
        },
        update: Update::Drop,
        bytes: 0,
        whole: false,
    };
    let got = cache::read_since(&job.path, last.map(|c| &c.mark));
    let mark = got.mark(last.map(|c| &c.mark));
    let (mut entry, bytes, whole) = match (got, last) {
        (Got::Missing, _) => return none(Diag::default()),
        (Got::Failed(e), _) => {
            let mut d = Diag::default();
            d.note(format!("{}: not read: {e}", job.path.display()));
            return none(d);
        }
        (Got::Same, Some(c)) => {
            return JobOut {
                read: JobRead {
                    t: c.fold.finish(),
                    d: c.diag(),
                    pulse: c.pulse.clone().unwrap_or_default(),
                },
                update: Update::Keep,
                bytes: 0,
                whole: false,
            };
        }
        (Got::Added(b, _), Some(c)) => (c.clone(), b, false),
        (Got::Same | Got::Added(..), None) => return none(Diag::default()),
        (Got::Whole(b, _), _) => (
            JobCache {
                mark: FileMark::default(),
                ctx: job.ctx.clone(),
                fold: Fold::new(&job.ctx),
                pulse: reminder.map(|_| Pulse::default()),
                skipped: 0,
                notes: Vec::new(),
            },
            b,
            true,
        ),
    };
    let (done, rest) = bytes.split_at(cache::whole_lines(&bytes).min(bytes.len()));
    let mut d = entry.diag();
    if !keep {
        fold_into(
            &mut entry.fold,
            &mut entry.pulse,
            &bytes,
            &at,
            reminder,
            &mut d,
        );
        return JobOut {
            read: JobRead {
                t: entry.fold.into_transcript(),
                d,
                pulse: entry.pulse.unwrap_or_default(),
            },
            update: Update::Drop,
            bytes: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            whole,
        };
    }
    fold_into(
        &mut entry.fold,
        &mut entry.pulse,
        done,
        &at,
        reminder,
        &mut d,
    );
    entry.skipped = d.skipped;
    entry.notes.clone_from(&d.notes);
    if let Some(m) = mark {
        entry.mark = m;
    }
    let read = if rest.is_empty() {
        JobRead {
            t: entry.fold.finish(),
            d,
            pulse: entry.pulse.clone().unwrap_or_default(),
        }
    } else {
        let (mut fold, mut pulse) = (entry.fold.clone(), entry.pulse.clone());
        fold_into(&mut fold, &mut pulse, rest, &at, reminder, &mut d);
        JobRead {
            t: fold.into_transcript(),
            d,
            pulse: pulse.unwrap_or_default(),
        }
    };
    JobOut {
        read,
        update: Update::Replace(Box::new(entry)),
        bytes: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
        whole,
    }
}

/// Reads every job's file once, on up to `MAX_READERS` threads ([`par_map`]); each read keeps its own notes. With the
/// cache, each file's read goes on from the cache's last read of it, and the cache then holds this read's files only.
fn read_jobs(
    jobs: &[Job],
    px: &PartsIndex,
    reminder: Option<&Regex>,
    cache: Option<&mut Cache>,
    partial: bool,
) -> Vec<Option<JobRead>> {
    let Some(cache) = cache else {
        return par_map(jobs, |job| {
            Some(read_job(job, px, reminder, None, false).read)
        });
    };
    let outs = {
        let files = &cache.files;
        par_map(jobs, |job| {
            read_job(job, px, reminder, files.get(&job.path), true)
        })
    };
    let mut kept: HashMap<PathBuf, JobCache> = HashMap::new();
    let mut reads = Vec::new();
    for (job, out) in jobs.iter().zip(outs) {
        cache.stats.count(out.bytes, out.whole);
        match out.update {
            Update::Keep => {
                if let Some(c) = cache.files.remove(&job.path) {
                    kept.insert(job.path.clone(), c);
                }
            }
            Update::Replace(c) => {
                kept.insert(job.path.clone(), *c);
            }
            Update::Drop => {}
        }
        reads.push(Some(out.read));
    }
    if partial {
        // a read of part of the store keeps what the cache held of the files it did not read
        let read: HashSet<&PathBuf> = jobs.iter().map(|j| &j.path).collect();
        for (p, c) in cache.files.drain() {
            if !read.contains(&p) {
                kept.insert(p, c);
            }
        }
    }
    cache.files = kept;
    reads
}

/// A session from its reads, as the read step makes it; none only when its file was not read. A session whose
/// transcript holds no dated record is kept, its times not known (`NaN` on the page, never given a value), where today's
/// read step dropped it (R-090, C-090's H4). The notes of the files the read step uses join `diag` in its
/// order.
fn assemble_session(
    f: SessionFiles,
    reads: &mut [Option<JobRead>],
    diag: &mut Diag,
) -> Option<Full> {
    let JobRead { t, d, pulse } = reads.get_mut(f.job).and_then(Option::take)?;
    diag.absorb(d);
    let mut helpers = Vec::new();
    for hf in f.helpers {
        let Some(JobRead {
            t: h,
            d: hd,
            pulse: hp,
        }) = reads.get_mut(hf.job).and_then(Option::take)
        else {
            continue;
        };
        diag.absorb(hd);
        let model = if h.model.is_empty() {
            display_or_empty(get(&hf.meta, "model").filter(|v| truthy(Some(v))))
        } else {
            h.model.clone()
        };
        helpers.push(Helper {
            id: helper_id(&hf.name),
            kind: hf.kind,
            model,
            finished: truthy(get(&hf.meta, "finished")),
            t: h,
            stamps: hp.stamps,
            tool_use: display_or_empty(get(&hf.meta, "toolUseId").filter(|v| truthy(Some(v)))),
            meta_desc: display_or_empty(get(&hf.meta, "description").filter(|v| truthy(Some(v)))),
            meta_name: hf.name,
        });
    }
    js::sort_num(&mut helpers, |h| h.t.t0);
    Some(Full {
        id: f.id,
        folder: folder_name(&f.folder_path),
        hooks_on: None,
        hooks: None,
        t,
        helpers,
        parent: String::new(),
        pulse,
    })
}

/// Each session's parent: the session its own launch record names, when that session was read; otherwise none.
/// Nothing guesses a parent (R-090): a session with no launch record has none, whatever titles other sessions
/// started (today's read step took the last session that started one of the same title within 60 s).
fn find_parents(sessions: &mut [Full]) {
    let read: HashSet<String> = sessions.iter().map(|s| s.id.clone()).collect();
    for s in sessions.iter_mut() {
        s.parent = if read.contains(&s.t.launched_by) {
            s.t.launched_by.clone()
        } else {
            String::new()
        };
    }
}

// ---- One session per app record, its files joined (R-091) --------------------------------------------------------------

/// One session file as the join reads it.
#[derive(Debug, Clone, Copy)]
pub struct FileLink<'a> {
    /// The file's id: its name without `.jsonl`.
    pub id: &'a str,
    /// Its first dated record, epoch ms. The join does not read it: files are joined by records, not by how near in
    /// time they began (R-091, R-090).
    pub t0: f64,
    /// Its `derived-from` entries. An entry with no `started` names the file it was read in.
    pub launches: &'a [Launch],
    /// The app record of this file (its `cliSessionId`, or its `lastAssistantCliSessionId` where no record has the
    /// file as `cliSessionId`), as an index into the records given with it.
    pub app: Option<usize>,
}

/// One session: its files, the first and then each one that continues it.
#[derive(Debug, Clone, PartialEq)]
pub struct Joined {
    /// The session's id: the id of its last file, the one the app's record now names.
    pub id: String,
    /// Its file ids in order.
    pub files: Vec<String>,
    /// Its app record (its last file's), as an index into the records.
    pub app: Option<usize>,
    /// Where the join is recorded: the fork or clear records that tie each file to the one before it (two or more
    /// nested in file order as `Place::Both`), and the key of the app's record that names the last file. `None` for a
    /// session of one file.
    pub joined_by: Option<Place>,
}

/// True when a `derived-from` entry says this file continues another: a fork or a clear that started this file.
fn continues(l: &Launch, file: &str) -> bool {
    matches!(l.via, LaunchVia::Fork | LaunchVia::Clear)
        && (l.started.is_empty() || l.started == file)
}

/// The record's key that names `file`, as the app's record holds it.
fn app_place(rec: &AppRecord, file: &str) -> Place {
    Place::AppRecord {
        file: rec.file.clone(),
        field: if rec.cli == file {
            AppField::CliSessionId
        } else {
            AppField::LastAssistantCliSessionId
        },
    }
}

/// Each file's tie to the file before it in its session, by the records alone: its last fork or clear record names a
/// file that was read, is not itself, and has no app record of its own (a file with one is a session of its own). A
/// file that two files name so is tied to neither: the records do not say in which session it began (R-090).
fn ties<'a>(files: &[FileLink<'a>]) -> HashMap<&'a str, (&'a str, &'a Launch)> {
    let by_id: HashMap<&str, &FileLink<'a>> = files.iter().map(|f| (f.id, f)).collect();
    let mut back: HashMap<&'a str, (&'a str, &'a Launch)> = HashMap::new();
    let mut named: HashMap<&'a str, usize> = HashMap::new();
    for f in files {
        let Some(d) = f.launches.iter().rfind(|l| continues(l, f.id)) else {
            continue;
        };
        let Some(before) = by_id.get(d.id.as_str()) else {
            continue;
        };
        if before.id == f.id || before.app.is_some() {
            continue;
        }
        back.insert(f.id, (before.id, d));
        let n = named.entry(before.id).or_insert(0);
        *n = n.saturating_add(1);
    }
    back.retain(|_, (before, _)| named.get(before).copied() == Some(1));
    back
}

/// The sessions of `files`, in their order (R-091): a file the app's record names is one session with the earlier
/// files the same record lists (`priorCliSessionIds`: the app moved the session onto a new file) and every file before
/// it in its chain of ties ([`ties`]), the first file first; the joined session stands at the place of its last file.
/// No time is compared: a chain is as long as its records make it, and a pair the records do not tie stays two
/// (R-090). An earlier file two records list is joined to neither. Every other file is a session of its own.
pub fn join_files(files: &[FileLink<'_>], records: &[AppRecord]) -> Vec<Joined> {
    let back = ties(files);
    let present: HashSet<&str> = files.iter().map(|f| f.id).collect();
    // a file its record lists as an earlier one, while the record's current file was read too, stands for no session
    let earlier = |f: &FileLink<'_>, rec: &AppRecord| {
        rec.cli != f.id
            && present.contains(rec.cli.as_str())
            && rec.prior_cli.iter().any(|p| p == f.id)
    };
    let heads: Vec<(&FileLink<'_>, &AppRecord)> = files
        .iter()
        .filter_map(|f| f.app.and_then(|k| records.get(k)).map(|rec| (f, rec)))
        .filter(|&(f, rec)| !earlier(f, rec))
        .collect();
    let mut claims: HashMap<&str, usize> = HashMap::new();
    for (f, rec) in &heads {
        let listed: HashSet<&str> = rec.prior_cli.iter().map(String::as_str).collect();
        for p in listed {
            if p != f.id && present.contains(p) {
                let n = claims.entry(p).or_insert(0);
                *n = n.saturating_add(1);
            }
        }
    }
    let mut chain_of: HashMap<&str, (Vec<String>, Place)> = HashMap::new();
    for (f, rec) in heads {
        let priors: Vec<&str> = rec
            .prior_cli
            .iter()
            .map(String::as_str)
            .filter(|p| claims.get(p).copied() == Some(1))
            .collect();
        let mut ids: Vec<String> = vec![f.id.to_string()];
        let mut places: Vec<Place> = Vec::new();
        let mut seen: HashSet<&str> = HashSet::from([f.id]);
        let mut at = f.id;
        while let Some(&(before, d)) = back.get(at) {
            if !seen.insert(before) {
                break;
            }
            ids.push(before.to_string());
            places.push(d.place.clone());
            at = before;
        }
        ids.reverse();
        places.reverse();
        let mut earlier_ids: Vec<String> = Vec::new();
        for p in priors {
            if seen.insert(p) {
                earlier_ids.push(p.to_string());
            }
        }
        if !earlier_ids.is_empty() {
            places.insert(
                0,
                Place::AppRecord {
                    file: rec.file.clone(),
                    field: AppField::PriorCliSessionIds,
                },
            );
            earlier_ids.append(&mut ids);
            ids = earlier_ids;
        }
        let mut tied = places.into_iter();
        let Some(first) = tied.next() else {
            continue;
        };
        let records_place = tied.fold(first, |acc, p| Place::Both {
            first: Box::new(acc),
            second: Box::new(p),
        });
        let by = Place::Both {
            first: Box::new(records_place),
            second: Box::new(app_place(rec, f.id)),
        };
        chain_of.insert(f.id, (ids, by));
    }
    let joined_in: HashSet<&str> = chain_of
        .iter()
        .flat_map(|(last, (ids, _))| ids.iter().map(String::as_str).filter(move |id| id != last))
        .collect();
    files
        .iter()
        .filter(|f| !joined_in.contains(f.id))
        .map(|f| match chain_of.get(f.id) {
            Some((ids, by)) => Joined {
                id: f.id.to_string(),
                files: ids.clone(),
                app: f.app,
                joined_by: Some(by.clone()),
            },
            None => Joined {
                id: f.id.to_string(),
                files: vec![f.id.to_string()],
                app: f.app,
                joined_by: None,
            },
        })
        .collect()
}

fn read_hook_logs_of(repo: &Path, mut cache: Option<&mut Cache>) -> HashMap<&'static str, HookLog> {
    let mut scratch = Diag::default();
    let mut out = HashMap::new();
    for h in HOOKS {
        let path = repo.join(".claude").join("logs").join(format!("{h}.jsonl"));
        let lines = match cache.as_deref_mut() {
            Some(c) => cache::log_objects(c, &path, &mut scratch)
                .into_iter()
                .map(|(_, o)| o)
                .collect(),
            None => hooks::read_numbered(&path, &mut scratch),
        };
        let installed = if lines.is_empty() {
            0.0
        } else {
            js::min_of(lines.iter().map(|o| {
                let t = js::num(get(o, "t"));
                if js::num_truthy(t) { t } else { f64::INFINITY }
            }))
        };
        out.insert(
            h,
            HookLog {
                lines,
                installed,
                file: shown_path(&path),
            },
        );
    }
    out
}

/// What a hook log's line says a helper's call was called: the line's `desc`, where the line names the call by `tu`.
struct LogLabel {
    desc: String,
    file: String,
    line: u64,
}

/// The labels the hooks' logs give, by the id of the call (`tu`); where several lines name a call, the first line of the
/// first log of [`HOOKS`] that does.
fn log_labels(logs: &HashMap<&'static str, HookLog>) -> HashMap<String, LogLabel> {
    let mut out: HashMap<String, LogLabel> = HashMap::new();
    for h in HOOKS {
        let Some(log) = logs.get(h) else {
            continue;
        };
        for o in &log.lines {
            let tu = display_or_empty(get(o, "tu").filter(|v| truthy(Some(v))));
            let desc = display_or_empty(get(o, "desc").filter(|v| truthy(Some(v))));
            if tu.is_empty() || desc.is_empty() || out.contains_key(&tu) {
                continue;
            }
            out.insert(
                tu,
                LogLabel {
                    desc,
                    file: log.file.clone(),
                    line: get(o, hooks::LINE_KEY).and_then(Value::as_u64).unwrap_or(0),
                },
            );
        }
    }
    out
}

/// What a helper is called, by what says so: the description in the hook log's line for the call that started it
/// (recorded there), else the description the call itself gave in the transcript that made it (recorded at its line),
/// else the description of the helper's meta file. The call is the one the meta file names (`toolUseId`); a helper whose
/// meta file names none and holds no description is not known by any of them, and is never given a name.
fn label_of(
    h: &Helper,
    by_log: &HashMap<String, LogLabel>,
    calls: &HashMap<&str, &AgentCall>,
    now: f64,
) -> Known<String> {
    if let Some(l) = by_log.get(&h.tool_use) {
        return Known::recorded(
            l.desc.clone(),
            Place::HookLog {
                file: l.file.clone(),
                line: l.line,
            },
        );
    }
    if let Some(c) = calls
        .get(h.tool_use.as_str())
        .filter(|c| !c.description.is_empty())
    {
        return Known::recorded(c.description.clone(), c.place.clone());
    }
    if h.meta_desc.is_empty() {
        Known::not_known(Why::NoRecord)
    } else {
        Known::recorded(
            h.meta_desc.clone(),
            Place::Read {
                source: h.meta_name.clone(),
                at_ms: now,
            },
        )
    }
}

/// The files a session and its helpers wrote by a call, one entry to a path, the first written first.
fn merged_wrote(s: &Full) -> Vec<SnapWrote> {
    merged_by_path(s, |x| &x.wrote)
}

/// The files and folders a session and its helpers read by a call, one entry to a path, the first read first.
fn merged_read(s: &Full) -> Vec<SnapWrote> {
    merged_by_path(s, |x| &x.read)
}

/// The entries of one list of the session's and its helpers' transcripts, joined by path.
fn merged_by_path(
    s: &Full,
    list: impl Fn(&Transcript) -> &Vec<(String, f64, &'static str)>,
) -> Vec<SnapWrote> {
    let mut by_path: BTreeMap<&str, SnapWrote> = BTreeMap::new();
    for x in std::iter::once(&s.t).chain(s.helpers.iter().map(|h| &h.t)) {
        for (path, t, tool) in list(x) {
            let w = by_path.entry(path.as_str()).or_insert_with(|| SnapWrote {
                path: path.clone(),
                t0: *t,
                t1: *t,
                n: 0,
                tool: (*tool).to_string(),
            });
            w.n = w.n.saturating_add(1);
            if *t < w.t0 {
                w.t0 = *t;
                w.tool = (*tool).to_string();
            }
            w.t1 = js::max_of([w.t1, *t]);
        }
    }
    let mut out: Vec<SnapWrote> = by_path.into_values().collect();
    js::sort_num(&mut out, |w| w.t0);
    out
}

fn installed_of(logs: &HashMap<&'static str, HookLog>, hook: &str) -> f64 {
    logs.get(hook).map_or(0.0, |l| l.installed)
}

fn lines_of<'a>(logs: &'a HashMap<&'static str, HookLog>, hook: &str) -> &'a [Value] {
    logs.get(hook).map_or(&[][..], |l| l.lines.as_slice())
}

struct RawMark {
    t: f64,
    place: String,
    kind: &'static str,
    detail: String,
}

/// The marks of a session. The hook logs read are the repository's (`repo`): a hook of its logs is "not on" only for a
/// session of that repository that does not set it up, and an Agent call is "unchecked" only for a session whose
/// project sets the tier hook up; a session of another project gets neither (his finding tt2-0001).
fn marks_of(
    s: &Full,
    logs: &HashMap<&'static str, HookLog>,
    now: f64,
    repo: &Path,
) -> Vec<RawMark> {
    let sid = js::slice16(&s.id, 8);
    let mut m: Vec<RawMark> = Vec::new();
    for x in std::iter::once(&s.t).chain(s.helpers.iter().map(|h| &h.t)) {
        for (t, h) in &x.deny_t {
            m.push(RawMark {
                t: *t,
                place: step_of(h, "C.1"),
                kind: "refused",
                detail: h.clone(),
            });
        }
        for (t, h) in &x.hook_fail_t {
            m.push(RawMark {
                t: *t,
                place: step_of(h, "C.5"),
                kind: "hookfail",
                detail: h.clone(),
            });
        }
    }
    if let Some(on) = s.hooks_on.as_ref().filter(|_| within(&s.t.cwd, repo)) {
        for (h, place) in HOOK_STEP {
            let inst = installed_of(logs, h);
            if js::num_truthy(inst) && inst <= s.t.t1 && !on.iter().any(|x| x == h) {
                m.push(RawMark {
                    t: s.t.t0,
                    place: place.to_string(),
                    kind: "noton",
                    detail: h.to_string(),
                });
            }
        }
    }
    let ratio = |o: &Value| js::num(get(o, "ctx")) / js::num(get(o, "line"));
    let over: Vec<&Value> = lines_of(logs, "window-ceiling")
        .iter()
        .filter(|o| {
            short_of(get(o, "session")) == sid
                && !truthy(get(o, "agent"))
                && truthy(get(o, "ctx"))
                && truthy(get(o, "line"))
                && js::num(get(o, "ctx")) > js::num(get(o, "line"))
        })
        .collect();
    if let Some(first) = over.first() {
        let worst = over
            .iter()
            .fold(*first, |a, b| if ratio(b) > ratio(a) { b } else { a });
        m.push(RawMark {
            t: js::num(get(first, "t")),
            place: "E.2".to_string(),
            kind: "window",
            detail: format!(
                "{}/{}",
                js::num_str(js::num(get(worst, "ctx"))),
                js::num_str(js::num(get(worst, "line")))
            ),
        });
    }
    let tier = installed_of(logs, "tier-hook");
    let tier_on = s
        .hooks_on
        .as_ref()
        .is_some_and(|on| on.iter().any(|x| x == "tier-hook"));
    if js::num_truthy(tier) && tier_on {
        let mut exp: Vec<f64> =
            s.t.agents
                .iter()
                .chain(s.t.starts.iter().map(|a| &a.t))
                .copied()
                .chain(s.helpers.iter().flat_map(|h| h.t.agents.iter().copied()))
                .filter(|t| *t >= tier && *t < now - 60_000.0)
                .collect();
        js::sort_num(&mut exp, |t| *t);
        let mut seen: Vec<f64> = lines_of(logs, "tier-hook")
            .iter()
            .filter(|o| {
                short_of(get(o, "session")) == sid
                    && matches!(js::text(get(o, "what")), Some("helper" | "session"))
            })
            .map(|o| js::num(get(o, "t")))
            .collect();
        js::sort_num(&mut seen, |t| *t);
        let mut used = vec![false; seen.len()];
        for t in exp {
            let k = seen.iter().enumerate().position(|(j, x)| {
                !used.get(j).copied().unwrap_or(true) && *x >= t - 5000.0 && *x <= t + 120_000.0
            });
            match k {
                Some(k) => {
                    if let Some(u) = used.get_mut(k) {
                        *u = true;
                    }
                }
                None => m.push(RawMark {
                    t,
                    place: "C.1".to_string(),
                    kind: "unchecked",
                    detail: "tier-hook".to_string(),
                }),
            }
        }
    }
    js::sort_num(&mut m, |x| x.t);
    m
}

fn merged_uses(s: &Full) -> BTreeMap<String, [f64; 4]> {
    let mut out: BTreeMap<String, [f64; 4]> = BTreeMap::new();
    for x in std::iter::once(&s.t).chain(s.helpers.iter().map(|h| &h.t)) {
        for (id, u) in &x.uses {
            let a = out.entry(id.clone()).or_insert([0.0; 4]);
            let [r, w, n, first] = *u;
            let [ar, aw, an, afirst] = a;
            *ar += r;
            *aw += w;
            *an += n;
            if js::num_truthy(first) && (!js::num_truthy(*afirst) || first < *afirst) {
                *afirst = first;
            }
        }
    }
    out.retain(|_, a| {
        let [r, w, n, _] = *a;
        js::num_truthy(r + w + n)
    });
    out
}

fn segs_of(t: &Transcript) -> Vec<[f64; 2]> {
    let mut ts = t.calls.clone();
    js::sort_num(&mut ts, |x| *x);
    let mut segs: Vec<[f64; 2]> = Vec::new();
    for x in ts {
        match segs.last_mut() {
            Some(l) if x - l[1] < 20.0 * js::MIN_MS => l[1] = x,
            _ => segs.push([x, x]),
        }
    }
    if segs.is_empty() {
        segs.push([t.t0, t.t1]);
    }
    segs
}

fn visits_slim(v: &[RawVisit], base: f64, px: &PartsIndex) -> Vec<Visit> {
    let sec = |t: f64| {
        let s = js::round((t - base) / 1000.0);
        if s.is_finite() { s } else { 0.0 }
    };
    v.iter()
        .filter_map(|x| {
            let place = *px.place_index.get(&x.place)?;
            Some(Visit {
                sec: sec(x.t0),
                dur: js::round((x.t1 - x.t0) / 1000.0),
                place,
                ktokens: js::round(x.tokens / 1000.0),
                extra: serde_json::Number::from_f64(x.calls).map(Value::Number),
            })
        })
        .collect()
}

/// Reads every stored session and its helpers, without the app's records: no file is joined to another by the app's
/// record, and no starter rests on it. The first page's facts need [`read_snapshot_with`].
///
/// # Errors
/// `ReadError::Io` when the folder of the sessions cannot be listed.
pub fn read_snapshot(
    sources: &Sources,
    now_ms: f64,
    px: &PartsIndex,
    diag: &mut Diag,
) -> Result<Snapshot, ReadError> {
    read_all_files(sources, None, now_ms, px, diag, None, None)
}

/// Reads every stored session and its helpers, and what the first page reads: today's files joined into sessions by
/// [`join_files`] with the app's `records` (R-091), and the files a launch record or an app record may name as a
/// starter.
///
/// # Errors
/// `ReadError::Io` when the folder of the sessions cannot be listed.
pub fn read_snapshot_with(
    sources: &Sources,
    records: &[AppRecord],
    now_ms: f64,
    px: &PartsIndex,
    diag: &mut Diag,
) -> Result<Snapshot, ReadError> {
    read_all_files(sources, Some(records), now_ms, px, diag, None, None)
}

/// [`read_snapshot_with`], parsing only what changed in each file since `cache`'s last read (`cache.rs`): the same
/// result, the cache then holding this read.
///
/// # Errors
/// `ReadError::Io` when the folder of the sessions cannot be listed.
pub fn read_snapshot_cached(
    sources: &Sources,
    records: &[AppRecord],
    now_ms: f64,
    px: &PartsIndex,
    diag: &mut Diag,
    cache: &mut Cache,
) -> Result<Snapshot, ReadError> {
    read_all_files(sources, Some(records), now_ms, px, diag, Some(cache), None)
}

/// [`read_snapshot_with`] of the `newest` session files of the store only (all when `None` or when it covers them all),
/// with the cache when given: the first read after a start goes in batches of the newest files, each batch's data
/// coming at once. A session's file is newer by the latest change of it or of its helpers' files. `Snapshot::scope`
/// says how many files and project folders were read of how many; a read of all of them is the same as
/// [`read_snapshot_with`]'s. The cache keeps what it held of the files not read this time.
///
/// # Errors
/// `ReadError::Io` when the folder of the sessions cannot be listed.
pub fn read_snapshot_part(
    sources: &Sources,
    records: &[AppRecord],
    now_ms: f64,
    px: &PartsIndex,
    diag: &mut Diag,
    cache: Option<&mut Cache>,
    newest: Option<usize>,
) -> Result<Snapshot, ReadError> {
    read_all_files(sources, Some(records), now_ms, px, diag, cache, newest)
}

/// The session files to read when only the `newest` are wanted: the indices into `files` of the `newest` written
/// last; `None` (all of them) when `newest` is `None` or covers them all.
fn newest_of(
    dirs: &[PathBuf],
    files: &[(usize, String)],
    newest: Option<usize>,
) -> Option<HashSet<usize>> {
    let n = newest.filter(|n| *n < files.len())?;
    let mut by_time: Vec<(u128, usize)> = files
        .iter()
        .enumerate()
        .map(|(k, (d, f))| (dirs.get(*d).map_or(0, |dir| written(dir, f)), k))
        .collect();
    by_time.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    Some(by_time.into_iter().take(n).map(|(_, k)| k).collect())
}

/// When a session last wrote: the latest time of change of its own file `file` in `dir` and of its helpers' files, in
/// ns since 1970 (0 when none can be told).
fn written(dir: &Path, file: &str) -> u128 {
    let of = |m: std::fs::Metadata| {
        m.modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos())
    };
    let own = std::fs::metadata(dir.join(file)).map_or(0, of);
    let id = file.strip_suffix(".jsonl").unwrap_or(file);
    let helpers = std::fs::read_dir(dir.join(id).join("subagents"))
        .map(|rd| {
            rd.filter_map(Result::ok)
                .filter(|e| e.file_name().to_string_lossy().ends_with(".jsonl"))
                .filter_map(|e| e.metadata().ok())
                .map(of)
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(0);
    own.max(helpers)
}

/// The read; the first page's input is read only when the app's records are given (`Some`, which may be empty).
fn read_all_files(
    sources: &Sources,
    records: Option<&[AppRecord]>,
    now_ms: f64,
    px: &PartsIndex,
    diag: &mut Diag,
    mut cache: Option<&mut Cache>,
    newest: Option<usize>,
) -> Result<Snapshot, ReadError> {
    // copies of one app session's record are one record (R-091)
    let merged = records.map(crate::app_records::one_per_session);
    let records = merged.as_deref();
    let logs = read_hook_logs_of(&sources.repo, cache.as_deref_mut());
    let mut scope = Scope {
        whole: true,
        ..Scope::default()
    };
    // the first page's reading of each file needs the reminder pattern; without it the first page is read empty
    let reminder = Regex::new(REMINDER).ok();
    let pulse_rx = records.and(reminder.as_ref());
    let mut sessions: Vec<Full> = Vec::new();
    let mut paths: HashMap<(String, String), FilePaths> = HashMap::new();
    if sources.store.exists() {
        let folders = std::fs::read_dir(&sources.store).map_err(|source| ReadError::Io {
            path: sources.store.clone(),
            source,
        })?;
        let mut dirs: Vec<PathBuf> = folders
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| e.path())
            .filter(|p| chosen(p, &sources.only))
            .collect();
        dirs.sort();
        let files: Vec<(usize, String)> = dirs
            .iter()
            .enumerate()
            .flat_map(|(d, dir)| {
                sorted_names(dir, |n| n.ends_with(".jsonl"))
                    .into_iter()
                    .map(move |f| (d, f))
            })
            .collect();
        let picked = newest_of(&dirs, &files, newest);
        let read = |k: usize| picked.as_ref().is_none_or(|p| p.contains(&k));
        let mut jobs: Vec<Job> = Vec::new();
        let mut listed: Vec<SessionFiles> = Vec::new();
        for (k, (d, f)) in files.iter().enumerate() {
            let Some(dir) = dirs.get(*d).filter(|_| read(k)) else {
                continue;
            };
            let id = f.replacen(".jsonl", "", 1);
            listed.push(list_session(&dir.join(f), &id, dir, &mut jobs));
        }
        let unread: HashSet<usize> = files
            .iter()
            .enumerate()
            .filter(|(k, _)| !read(*k))
            .map(|(_, (d, _))| *d)
            .collect();
        scope = Scope {
            projects_read: count(dirs.len().saturating_sub(unread.len())),
            projects: count(dirs.len()),
            files_read: count(listed.len()),
            files: count(files.len()),
            whole: picked.is_none(),
            not_read: Vec::new(),
        };
        let mut reads = read_jobs(&jobs, px, pulse_rx, cache, picked.is_some());
        for f in &listed {
            paths.insert(
                (folder_name(&f.folder_path), f.id.clone()),
                FilePaths {
                    file: f.folder_path.join(format!("{}.jsonl", f.id)),
                },
            );
        }
        for f in listed {
            if let Some(s) = assemble_session(f, &mut reads, diag) {
                sessions.push(s);
            }
        }
    }
    // a session with no dated record has no place in time: it follows the dated ones, in the order its file was listed
    js::sort_num(&mut sessions, |s| dated(s.t.t0));
    find_parents(&mut sessions);
    read_project_hooks(&mut sessions, &sources.store);
    let first_page = records.map_or_else(FirstPageInput::default, |r| {
        if reminder.is_some() {
            first_page_input(&sessions, &paths, r, now_ms)
        } else {
            FirstPageInput {
                day0: js::page_start(now_ms),
                apps: r.to_vec(),
                ..FirstPageInput::default()
            }
        }
    });
    let base = js::min_of(
        sessions
            .iter()
            .map(|s| s.t.t0)
            .filter(|t| js::num_truthy(*t)),
    );
    let by_log = log_labels(&logs);
    let calls: HashMap<&str, &AgentCall> = sessions
        .iter()
        .flat_map(|s| std::iter::once(&s.t).chain(s.helpers.iter().map(|h| &h.t)))
        .flat_map(|t| t.agent_calls.iter())
        .filter(|c| !c.id.is_empty())
        .map(|c| (c.id.as_str(), c))
        .collect();
    let starters = starters_of(&sessions, records.unwrap_or(&[]));
    let slim = sessions
        .iter()
        .zip(starters)
        .map(|(s, starter)| {
            let marks = marks_of(s, &logs, now_ms, &sources.repo);
            let sec = |t: f64| {
                let v = js::round((t - base) / 1000.0);
                if v.is_finite() { v } else { 0.0 }
            };
            SnapSession {
                id: js::slice16(&s.id, 8),
                folder: s.folder.clone(),
                title: s.t.title.clone(),
                model: s.t.model.clone(),
                t0: dated(s.t.t0),
                t1: dated(s.t.t1),
                parent: js::slice16(&s.parent, 8),
                plan: s.t.plan.clone(),
                tokens: s.t.tokens,
                segs: segs_of(&s.t),
                steps: s.t.steps.clone(),
                wraps: s.t.wraps.clone(),
                said: s.t.said.clone(),
                ran: s.helpers.iter().fold(s.t.ran.clone(), |mut r, h| {
                    r.join(&h.t.ran);
                    r
                }),
                humans: s.t.humans.clone(),
                turn_open: s
                    .t
                    .last_stop
                    .as_deref()
                    .is_some_and(|l| !l.is_empty() && l != "end_turn"),
                uses: merged_uses(s),
                ev: visits_slim(&s.t.visits, base, px),
                marks: marks
                    .into_iter()
                    .filter_map(|m| {
                        let place = *px.place_index.get(&m.place)?;
                        Some(Mark {
                            sec: sec(m.t),
                            place,
                            kind: m.kind.to_string(),
                            detail: m.detail,
                        })
                    })
                    .collect(),
                wrote: merged_wrote(s),
                hooks: snap_hooks(s),
                read: merged_read(s),
                helpers: s
                    .helpers
                    .iter()
                    .map(|h| SnapHelper {
                        label: Some(label_of(h, &by_log, &calls, now_ms)),
                        id: js::slice16(&h.id, 6),
                        kind: h.kind.clone(),
                        model: h.model.replacen("claude-", "", 1),
                        finished: h.finished,
                        t0: h.t.t0,
                        t1: h.t.t1,
                        tokens: h.t.tokens,
                        ev: visits_slim(&h.t.visits, base, px),
                    })
                    .collect(),
                file: s.id.clone(),
                title_place: title_place(s, &paths),
                starter: Some(starter),
            }
        })
        .collect();
    Ok(Snapshot {
        made: now_ms,
        base,
        sessions: slim,
        first_page,
        scope,
    })
}

/// A count for the page's data.
fn count(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// A time as read, or `NaN` (not known) for a file with no dated record, whose time is read as 0.
fn dated(t: f64) -> f64 {
    if js::num_truthy(t) { t } else { f64::NAN }
}

// ---- Every session listed (ts-S4, R-101): who started each, and where its title is ----------------------------------

/// Who started each session read, in their order, by the starter rule (`starter::starter_of`) over its own file: its
/// launch records, its first message marked as typed by him, and the app's record of that file (`spawnedFrom`). Each
/// file is its own session here: the light list of every session joins no files (the first page joins today's, R-091).
fn starters_of(sessions: &[Full], records: &[AppRecord]) -> Vec<Known<Starter>> {
    let index = AppIndex::new(records);
    let read: HashSet<&str> = sessions.iter().map(|s| s.id.as_str()).collect();
    sessions
        .iter()
        .map(|s| {
            let files = [s.id.clone()];
            let app = index.by_cli.get(&s.id).and_then(|k| records.get(*k));
            let place = app.map(|a| Place::AppRecord {
                file: a.file.clone(),
                field: AppField::SpawnedFrom,
            });
            // the starter's current file, or where its record names none, the last earlier file it lists
            let spawned = app
                .and_then(|a| index.by_local.get(&a.spawned_from))
                .and_then(|k| records.get(*k))
                .and_then(|a| {
                    std::iter::once(&a.cli)
                        .chain(a.prior_cli.iter().rev())
                        .map(String::as_str)
                        .find(|cli| !cli.is_empty())
                });
            let input = StarterInput {
                files: &files,
                launches: &s.t.launches,
                typed_by_you: s.t.first_message.as_ref().and_then(|m| m.typed_place()),
                app_starter: spawned.zip(place.as_ref()),
            };
            starter_of(&input, &|id| read.contains(id))
        })
        .collect()
}

/// Where a session's title was read: the line of the last record that gave it (a title, else an agent name); `None`
/// when the read did not keep that line.
fn title_place(s: &Full, paths: &HashMap<(String, String), FilePaths>) -> Option<Place> {
    let p = &s.pulse;
    let line = if !p.title.is_empty() && p.title == s.t.title {
        p.title_line
    } else if !p.agent_name.is_empty() && p.agent_name == s.t.title {
        p.agent_line
    } else {
        0
    };
    let file = paths.get(&(s.folder.clone(), s.id.clone()))?;
    (line > 0).then(|| Place::SessionLine {
        file: shown_path(&file.file),
        line,
    })
}

// ---- What the first page reads of each file (R-090 to R-092; `first-page-poc/measure.mjs` `readSession`) ----------------

/// Where a session file is.
struct FilePaths {
    file: PathBuf,
}

/// A helper's id from its meta file's name.
fn helper_id(meta_name: &str) -> String {
    meta_name
        .replacen("agent-", "", 1)
        .replacen(".meta.json", "", 1)
}

/// A folder's own name.
fn folder_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A path as the reader shows it (forward slashes, no verbatim prefix), as `transcript.rs` writes it in a place.
fn shown_path(path: &Path) -> String {
    let s = path.display().to_string().replace('\\', "/");
    s.strip_prefix("//?/")
        .map_or_else(|| s.clone(), str::to_string)
}

/// When a file was last written (epoch ms), 0 when it cannot be told.
fn modified_ms(p: &Path) -> f64 {
    std::fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

/// How many UTF-16 units of the first message are kept (`measure.mjs`: `.slice(0, 14000)`).
const FIRST_TEXT_UNITS: usize = 14_000;
/// A silence inside a turn is counted when it is longer than a minute.
const SILENCE_MS: f64 = 60_000.0;
/// System reminders, removed from the first message's text.
const REMINDER: &str = r"(?s)<system-reminder>.*?</system-reminder>";

/// One file's records as the first page reads them.
#[derive(Debug, Clone, Default)]
struct Pulse {
    t0: f64,
    t1: f64,
    t1_line: u64,
    last_msg: f64,
    turn_open: bool,
    title: String,
    agent_name: String,
    /// The lines of the last title and agent-name records (0 when none).
    title_line: u64,
    agent_line: u64,
    first_text: Option<String>,
    humans: Vec<f64>,
    /// (time, the question asked, line) of the last closing report.
    wrap: Option<(f64, String, u64)>,
    /// The times of its dated messages and replies.
    stamps: Vec<f64>,
    /// (time, whether a turn opens): each message to it, and each reply that ends a turn, in the order read.
    edges: Vec<(f64, bool)>,
}

/// `textOf`: a message's text, its parts joined by a space.
fn text_of(c: Option<&Value>) -> String {
    match c {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .map(|x| match x {
                Value::String(s) => s.clone(),
                _ => match get(x, "text").filter(|v| truthy(Some(v))) {
                    Some(t) => js::display(Some(t)),
                    None => match get(x, "content").filter(|v| truthy(Some(v))) {
                        Some(inner) => text_of(Some(inner)),
                        None => String::new(),
                    },
                },
            })
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

impl Pulse {
    /// Reads one object of a file at its line, as `measure.mjs` `readSession` does. The objects come in the file's
    /// order from the transcript's one read of it (`read_job`), which counts the lines that are not JSON (FM-21).
    fn read(&mut self, o: &Value, line: u64, reminder: &Regex) {
        let t = js::ms_of(get(o, "timestamp"));
        let typ = js::text(get(o, "type")).unwrap_or("");
        if js::num_truthy(t) {
            if !js::num_truthy(self.t0) {
                self.t0 = t;
            }
            if t > self.t1 {
                self.t1 = t;
                self.t1_line = line;
            }
        }
        if typ == "custom-title" && truthy(get(o, "customTitle")) {
            self.title = js::display(get(o, "customTitle"));
            self.title_line = line;
        }
        if typ == "agent-name" && truthy(get(o, "agentName")) {
            self.agent_name = js::display(get(o, "agentName"));
            self.agent_line = line;
        }
        let message = get(o, "message").filter(|m| truthy(Some(m)));
        if typ == "user"
            && let Some(m) = message
        {
            let content = get(m, "content");
            let is_result = content.and_then(Value::as_array).is_some_and(|c| {
                c.iter()
                    .any(|x| js::text(get(x, "type")) == Some("tool_result"))
            });
            if !is_result && !truthy(get(o, "isMeta")) {
                let origin = get(o, "turnOrigin")
                    .filter(|v| truthy(Some(v)))
                    .or_else(|| get(o, "origin").filter(|v| truthy(Some(v))));
                if self.first_text.is_none() {
                    let text = text_of(content);
                    let clean = reminder.replace_all(&text, "");
                    self.first_text = Some(js::slice16(js::trim(&clean), FIRST_TEXT_UNITS));
                }
                if js::text(origin) == Some("human") {
                    self.humans.push(t);
                }
                self.last_msg = t;
                self.turn_open = true;
                self.edges.push((t, true));
            } else if is_result {
                self.last_msg = t;
                self.turn_open = true;
            }
        }
        if typ == "assistant"
            && let Some(m) = message
        {
            let ends = matches!(
                js::text(get(m, "stop_reason")),
                Some("end_turn" | "stop_sequence")
            );
            self.last_msg = t;
            self.turn_open = !ends;
            if ends {
                self.edges.push((t, false));
            }
            for c in get(m, "content")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                if js::text(get(c, "type")) == Some("tool_use")
                    && js::text(get(c, "name")).is_some_and(|n| n.ends_with("wrap_up"))
                {
                    let ask = get(c, "input")
                        .and_then(|i| get(i, "ask"))
                        .filter(|v| truthy(Some(v)));
                    self.wrap = Some((t, display_or_empty(ask), line));
                }
            }
        }
        if js::num_truthy(t) && (typ == "user" || typ == "assistant") {
            self.stamps.push(t);
        }
    }

    /// Writes it into the cache file (`cache.rs`).
    fn put(&self, e: &mut Enc) {
        e.f64(self.t0);
        e.f64(self.t1);
        e.u64(self.t1_line);
        e.f64(self.last_msg);
        e.bool(self.turn_open);
        e.str(&self.title);
        e.str(&self.agent_name);
        e.u64(self.title_line);
        e.u64(self.agent_line);
        e.opt_str(self.first_text.as_deref());
        e.f64s(&self.humans);
        e.bool(self.wrap.is_some());
        if let Some((t, ask, line)) = &self.wrap {
            e.f64(*t);
            e.str(ask);
            e.u64(*line);
        }
        e.f64s(&self.stamps);
        e.len(self.edges.len());
        for (t, opens) in &self.edges {
            e.f64(*t);
            e.bool(*opens);
        }
    }

    /// Reads back what [`Self::put`] wrote.
    fn take(d: &mut Dec<'_>) -> Option<Self> {
        Some(Self {
            t0: d.f64()?,
            t1: d.f64()?,
            t1_line: d.u64()?,
            last_msg: d.f64()?,
            turn_open: d.bool()?,
            title: d.str()?,
            agent_name: d.str()?,
            title_line: d.u64()?,
            agent_line: d.u64()?,
            first_text: d.opt_str()?,
            humans: d.f64s()?,
            wrap: if d.bool()? {
                Some((d.f64()?, d.str()?, d.u64()?))
            } else {
                None
            },
            stamps: d.f64s()?,
            edges: d.list(|d| Some((d.f64()?, d.bool()?)))?,
        })
    }

    /// The pauses between a turn's end and the next message to it, in ms (`measure.mjs` `pauses`, before rounding).
    fn pauses_ms(&self) -> Vec<f64> {
        self.edges
            .windows(2)
            .filter_map(|w| match w {
                [(a, false), (b, true)] => Some(b - a),
                _ => None,
            })
            .collect()
    }

    /// The silences over a minute inside its open turns, on the timeline of the file and its helpers (`measure.mjs`).
    fn silences_ms(&self, helper_stamps: &[f64]) -> Vec<f64> {
        let mut all: Vec<f64> = self.stamps.iter().chain(helper_stamps).copied().collect();
        js::sort_num(&mut all, |t| *t);
        let (mut next, mut open, mut prev) = (0usize, false, 0.0_f64);
        let mut out = Vec::new();
        for t in all {
            while let Some((at, opens)) = self.edges.get(next).copied().filter(|(at, _)| *at <= t) {
                if !open && opens {
                    prev = at;
                }
                open = opens;
                next = next.saturating_add(1);
            }
            if open && js::num_truthy(prev) && t > prev {
                let gap = t - prev;
                if gap > SILENCE_MS {
                    out.push(gap);
                }
            }
            prev = t;
        }
        out
    }
}

/// `f` over `items` on up to `MAX_READERS` threads with the stack deep lines need (`lines::STACK_BYTES`); each thread
/// takes the next item when it is done with one. The results are in the order of `items`; an item no thread finished
/// is done here, so every item has its result.
pub(crate) fn par_map<T: Sync, U: Send>(items: &[T], f: impl Fn(&T) -> U + Sync) -> Vec<U> {
    let workers = std::thread::available_parallelism()
        .map_or(1, std::num::NonZeroUsize::get)
        .clamp(1, MAX_READERS)
        .min(items.len().max(1));
    let next = AtomicUsize::new(0);
    let f = &f;
    let done: Vec<Vec<(usize, U)>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .filter_map(|_| {
                std::thread::Builder::new()
                    .stack_size(crate::lines::STACK_BYTES)
                    .spawn_scoped(scope, || {
                        let mut out = Vec::new();
                        loop {
                            let k = next.fetch_add(1, Ordering::Relaxed);
                            let Some(item) = items.get(k) else {
                                break;
                            };
                            out.push((k, f(item)));
                        }
                        out
                    })
                    .ok()
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    let mut slots: Vec<Option<U>> = Vec::new();
    slots.resize_with(items.len(), || None);
    for (k, u) in done.into_iter().flatten() {
        if let Some(slot) = slots.get_mut(k) {
            *slot = Some(u);
        }
    }
    slots
        .into_iter()
        .zip(items)
        .map(|(slot, item)| slot.unwrap_or_else(|| f(item)))
        .collect()
}

/// One file's facts for the first page; its helpers, silences and pauses only for a file of today.
fn file_facts(s: &Full, p: &FilePaths, today: bool) -> FileFacts {
    let pulse = &s.pulse;
    let file = shown_path(&p.file);
    let (pauses_ms, silences_ms, helpers) = if today {
        let mut stamps = Vec::new();
        let mut spans = Vec::new();
        for h in &s.helpers {
            stamps.extend_from_slice(&h.stamps);
            spans.push(HelperSpan {
                last_ms: h.t.t1,
                finished: h.finished,
            });
        }
        (pulse.pauses_ms(), pulse.silences_ms(&stamps), spans)
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };
    FileFacts {
        id: s.id.clone(),
        today,
        t0: pulse.t0,
        t1: pulse.t1,
        t1_place: (pulse.t1_line > 0).then(|| Place::SessionLine {
            file: file.clone(),
            line: pulse.t1_line,
        }),
        last_msg: pulse.last_msg,
        turn_open: pulse.turn_open,
        title: pulse.title.clone(),
        agent_name: pulse.agent_name.clone(),
        first_text: pulse.first_text.clone().unwrap_or_default(),
        typed_by_you: s
            .t
            .first_message
            .as_ref()
            .and_then(|m| m.typed_place())
            .cloned(),
        launches: s.t.launches.clone(),
        humans: pulse.humans.clone(),
        wrap: pulse
            .wrap
            .as_ref()
            .map(|(t, ask, line)| (*t, ask.clone(), Place::SessionLine { file, line: *line })),
        pauses_ms,
        silences_ms,
        helpers,
    }
}

/// What the first page reads: today's files (written and last dated since local midnight of `now_ms`, as `measure.mjs`
/// filters them) joined into sessions by [`join_files`] with the app's records, and every other file that a launch
/// record or an app record names, which may be a starter that is not of today.
fn first_page_input(
    sessions: &[Full],
    paths: &HashMap<(String, String), FilePaths>,
    records: &[AppRecord],
    now_ms: f64,
) -> FirstPageInput {
    let day0 = js::page_start(now_ms);
    let index = AppIndex::new(records);
    let today: HashSet<&str> = sessions
        .iter()
        .filter(|s| {
            paths
                .get(&(s.folder.clone(), s.id.clone()))
                .is_some_and(|p| s.t.t1 >= day0 && modified_ms(&p.file) >= day0)
        })
        .map(|s| s.id.as_str())
        .collect();
    // an earlier file of a session of today, as its app record lists it (`priorCliSessionIds`), is joined to it
    // whatever day it was last written: the session is one, its first file holds how it was started
    let earlier_of_today = |id: &str| {
        index
            .by_prior
            .get(id)
            .and_then(|k| records.get(*k))
            .is_some_and(|r| today.contains(r.cli.as_str()))
    };
    let mut named: HashSet<&str> = sessions
        .iter()
        .flat_map(|s| s.t.launches.iter())
        .filter(|l| l.via == LaunchVia::Launch)
        .map(|l| l.id.as_str())
        .collect();
    named.extend(
        records
            .iter()
            .filter_map(|r| index.by_local.get(&r.spawned_from))
            .filter_map(|k| records.get(*k))
            .map(|r| r.cli.as_str()),
    );
    named.extend(
        sessions
            .iter()
            .map(|s| s.id.as_str())
            .filter(|id| earlier_of_today(id)),
    );
    let chosen: Vec<(&Full, &FilePaths, bool)> = sessions
        .iter()
        .filter_map(|s| {
            let p = paths.get(&(s.folder.clone(), s.id.clone()))?;
            let of_today = today.contains(s.id.as_str());
            (of_today || named.contains(s.id.as_str())).then_some((s, p, of_today))
        })
        .collect();
    let files: Vec<FileFacts> = chosen
        .iter()
        .map(|(s, p, today)| file_facts(s, p, *today))
        .collect();
    let joined: Vec<FileSession> = {
        let at: HashMap<&str, usize> = files
            .iter()
            .enumerate()
            .map(|(k, f)| (f.id.as_str(), k))
            .collect();
        let links: Vec<FileLink<'_>> = files
            .iter()
            .filter(|f| f.today || earlier_of_today(&f.id))
            .map(|f| FileLink {
                id: &f.id,
                t0: f.t0,
                launches: &f.launches,
                app: index.by_cli.get(&f.id).copied(),
            })
            .collect();
        join_files(&links, records)
            .iter()
            .map(|j| FileSession {
                files: j
                    .files
                    .iter()
                    .filter_map(|id| at.get(id.as_str()).copied())
                    .collect(),
                app: j.app,
            })
            .collect()
    };
    FirstPageInput {
        day0,
        files,
        sessions: joined,
        apps: records.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcript::StartCall;

    const MIN: f64 = 60_000.0;
    const T0: f64 = 1_796_100_000_000.0;

    fn full(id: &str, title: &str, t0: f64, launched_by: &str, starts: Vec<StartCall>) -> Full {
        Full {
            id: id.to_string(),
            folder: String::new(),
            t: Transcript {
                t0,
                t1: t0 + MIN,
                title: title.to_string(),
                launched_by: launched_by.to_string(),
                starts,
                ..Transcript::default()
            },
            helpers: Vec::new(),
            parent: String::new(),
            hooks_on: None,
            hooks: None,
            pulse: Pulse::default(),
        }
    }

    fn started(title: &str, t: f64) -> Vec<StartCall> {
        vec![StartCall {
            t,
            title: title.to_string(),
            ok: true,
        }]
    }

    fn parent_of<'a>(sessions: &'a [Full], id: &str) -> Option<&'a str> {
        sessions
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.parent.as_str())
    }

    mod find_parents {
        use super::*;

        /// The planted "parent guessed" case of C-090: two sessions each started one with G's title within 60 s.
        fn twins() -> Vec<Full> {
            vec![
                full(
                    "ga",
                    "twin starter one",
                    T0,
                    "",
                    started("twin job", T0 + 34.0 * MIN),
                ),
                full(
                    "gb",
                    "twin starter two",
                    T0 + MIN,
                    "",
                    started("twin job", T0 + 34.2 * MIN),
                ),
                full("g", "twin job", T0 + 34.5 * MIN, "", Vec::new()),
            ]
        }

        #[test]
        fn a_session_with_no_launch_record_has_no_parent_whatever_was_started_with_its_title() {
            let mut s = twins();
            find_parents(&mut s);
            assert_eq!(parent_of(&s, "g"), Some(""));
        }

        #[test]
        fn the_session_its_launch_record_names_is_its_parent() {
            let mut s = twins();
            if let Some(g) = s.get_mut(2) {
                g.t.launched_by = "gb".to_string();
            }
            find_parents(&mut s);
            assert_eq!(parent_of(&s, "g"), Some("gb"));
        }

        #[test]
        fn a_launch_record_naming_a_session_not_read_gives_no_parent() {
            let mut s = twins();
            if let Some(g) = s.get_mut(2) {
                g.t.launched_by = "not-read".to_string();
            }
            find_parents(&mut s);
            assert_eq!(parent_of(&s, "g"), Some(""));
        }
    }

    mod join_files {
        use super::*;

        fn line(file: &str, line: u64) -> Place {
            Place::SessionLine {
                file: format!("{file}.jsonl"),
                line,
            }
        }

        fn launch(via: LaunchVia, id: &str, started: &str, at: u64) -> Launch {
            Launch {
                via,
                id: id.to_string(),
                started: started.to_string(),
                place: line(started, at),
            }
        }

        fn record(cli: &str, created_ms: f64) -> AppRecord {
            AppRecord {
                file: format!("sessions/local_{cli}.json"),
                local: format!("local_{cli}"),
                cli: cli.to_string(),
                created_ms,
                ..AppRecord::default()
            }
        }

        /// File `a` (no app record) and file `b`, forked from `a`, whose app record was made `created_after` after
        /// `a` began.
        fn fork(via: LaunchVia, created_after: f64) -> (Vec<Vec<Launch>>, Vec<AppRecord>) {
            (
                vec![Vec::new(), vec![launch(via, "a", "", 1)]],
                vec![record("b", T0 + created_after)],
            )
        }

        fn files(launches: &[Vec<Launch>], apps: [Option<usize>; 2]) -> Vec<FileLink<'_>> {
            ["a", "b"]
                .iter()
                .zip(launches)
                .zip(apps)
                .map(|((id, l), app)| FileLink {
                    id,
                    t0: T0,
                    launches: l,
                    app,
                })
                .collect()
        }

        fn ids(j: &[Joined]) -> Vec<Vec<String>> {
            j.iter().map(|s| s.files.clone()).collect()
        }

        fn one(files: &[&str]) -> Vec<String> {
            files.iter().map(ToString::to_string).collect()
        }

        #[test]
        fn a_fork_whose_app_record_began_with_the_first_file_is_one_session() {
            let (l, r) = fork(LaunchVia::Fork, 2.0 * MIN);
            let j = join_files(&files(&l, [None, Some(0)]), &r);
            assert_eq!(ids(&j), vec![one(&["a", "b"])]);
        }

        #[test]
        fn a_clear_joins_as_a_fork_does() {
            let (l, r) = fork(LaunchVia::Clear, 0.0);
            let j = join_files(&files(&l, [None, Some(0)]), &r);
            assert_eq!(ids(&j), vec![one(&["a", "b"])]);
        }

        #[test]
        fn the_joined_session_bears_the_last_files_id_and_app_record() {
            let (l, r) = fork(LaunchVia::Fork, 0.0);
            let j = join_files(&files(&l, [None, Some(0)]), &r);
            assert_eq!(
                j.first().map(|s| (s.id.as_str(), s.app)),
                Some(("b", Some(0)))
            );
        }

        #[test]
        fn the_join_names_the_fork_record_and_the_app_records_key() {
            let (l, r) = fork(LaunchVia::Fork, 0.0);
            let j = join_files(&files(&l, [None, Some(0)]), &r);
            let want = Place::Both {
                first: Box::new(line("", 1)),
                second: Box::new(Place::AppRecord {
                    file: "sessions/local_b.json".to_string(),
                    field: AppField::CliSessionId,
                }),
            };
            assert_eq!(j.first().and_then(|s| s.joined_by.clone()), Some(want));
        }

        #[test]
        fn a_first_file_with_its_own_app_record_stays_a_session() {
            let (l, mut r) = fork(LaunchVia::Fork, 0.0);
            r.push(record("a", T0));
            let j = join_files(&files(&l, [Some(1), Some(0)]), &r);
            assert_eq!(ids(&j), vec![one(&["a"]), one(&["b"])]);
        }

        #[test]
        fn an_app_record_made_long_after_the_first_file_began_still_joins_by_the_records() {
            let (l, r) = fork(LaunchVia::Fork, 30.0 * MIN);
            let j = join_files(&files(&l, [None, Some(0)]), &r);
            assert_eq!(ids(&j), vec![one(&["a", "b"])]);
        }

        /// Files `a`, `m` (forked from `a`, no app record) and `b` (forked from `a`, then `m`; its app record), as the
        /// live store holds such a session; `b`'s record lists both, the file it came from last.
        fn chain() -> (Vec<Vec<Launch>>, Vec<AppRecord>) {
            (
                vec![
                    Vec::new(),
                    vec![launch(LaunchVia::Fork, "a", "", 1)],
                    vec![
                        launch(LaunchVia::Fork, "a", "", 2),
                        launch(LaunchVia::Fork, "m", "", 2),
                    ],
                ],
                vec![record("b", T0)],
            )
        }

        fn three<'a>(launches: &'a [Vec<Launch>], ids: [&'a str; 3]) -> Vec<FileLink<'a>> {
            ids.iter()
                .zip(launches)
                .map(|(id, l)| FileLink {
                    id,
                    t0: T0,
                    launches: l,
                    app: (*id == "b").then_some(0),
                })
                .collect()
        }

        #[test]
        fn a_chain_of_forks_up_to_the_app_records_file_is_one_session_first_file_first() {
            let (l, r) = chain();
            let j = join_files(&three(&l, ["a", "m", "b"]), &r);
            assert_eq!(ids(&j), vec![one(&["a", "m", "b"])]);
        }

        #[test]
        fn a_chain_names_each_fork_record_in_file_order_and_the_app_records_key() {
            let (l, r) = chain();
            let j = join_files(&three(&l, ["a", "m", "b"]), &r);
            let want = Place::Both {
                first: Box::new(Place::Both {
                    first: Box::new(line("", 1)),
                    second: Box::new(line("", 2)),
                }),
                second: Box::new(Place::AppRecord {
                    file: "sessions/local_b.json".to_string(),
                    field: AppField::CliSessionId,
                }),
            };
            assert_eq!(j.first().and_then(|s| s.joined_by.clone()), Some(want));
        }

        #[test]
        fn a_file_two_files_continue_joins_neither() {
            let l = vec![
                Vec::new(),
                vec![launch(LaunchVia::Fork, "a", "", 1)],
                vec![launch(LaunchVia::Fork, "a", "", 1)],
            ];
            let r = vec![record("b", T0)];
            let j = join_files(&three(&l, ["a", "c", "b"]), &r);
            assert_eq!(ids(&j), vec![one(&["a"]), one(&["c"]), one(&["b"])]);
        }

        #[test]
        fn a_second_file_without_an_app_record_does_not_join() {
            let (l, r) = fork(LaunchVia::Fork, 0.0);
            let j = join_files(&files(&l, [None, None]), &r);
            assert_eq!(ids(&j), vec![one(&["a"]), one(&["b"])]);
        }

        #[test]
        fn a_launch_record_does_not_join() {
            let (l, r) = fork(LaunchVia::Launch, 0.0);
            let j = join_files(&files(&l, [None, Some(0)]), &r);
            assert_eq!(ids(&j), vec![one(&["a"]), one(&["b"])]);
        }

        #[test]
        fn a_compact_record_does_not_join() {
            let (l, r) = fork(LaunchVia::Compact, 0.0);
            let j = join_files(&files(&l, [None, Some(0)]), &r);
            assert_eq!(ids(&j), vec![one(&["a"]), one(&["b"])]);
        }

        #[test]
        fn a_fork_record_that_started_another_file_does_not_join() {
            let l = vec![Vec::new(), vec![launch(LaunchVia::Fork, "a", "c", 1)]];
            let r = vec![record("b", T0)];
            let j = join_files(&files(&l, [None, Some(0)]), &r);
            assert_eq!(ids(&j), vec![one(&["a"]), one(&["b"])]);
        }

        #[test]
        fn a_fork_from_a_file_not_read_does_not_join() {
            let l = vec![Vec::new(), vec![launch(LaunchVia::Fork, "x", "", 1)]];
            let r = vec![record("b", T0)];
            let j = join_files(&files(&l, [None, Some(0)]), &r);
            assert_eq!(ids(&j), vec![one(&["a"]), one(&["b"])]);
        }

        #[test]
        fn the_last_fork_record_of_the_file_is_the_one_read() {
            let l = vec![
                Vec::new(),
                vec![
                    launch(LaunchVia::Fork, "a", "", 1),
                    launch(LaunchVia::Fork, "x", "", 2),
                ],
            ];
            let r = vec![record("b", T0)];
            let j = join_files(&files(&l, [None, Some(0)]), &r);
            assert_eq!(ids(&j), vec![one(&["a"]), one(&["b"])]);
        }

        #[test]
        fn a_record_naming_the_file_by_its_last_assistant_id_is_named_so() {
            let (l, mut r) = fork(LaunchVia::Fork, 0.0);
            if let Some(x) = r.get_mut(0) {
                x.cli = "other".to_string();
                x.last_cli = "b".to_string();
            }
            let j = join_files(&files(&l, [None, Some(0)]), &r);
            let field = j.first().and_then(|s| match &s.joined_by {
                Some(Place::Both { second, .. }) => match second.as_ref() {
                    Place::AppRecord { field, .. } => Some(*field),
                    _ => None,
                },
                _ => None,
            });
            assert_eq!(field, Some(AppField::LastAssistantCliSessionId));
        }
    }
}
