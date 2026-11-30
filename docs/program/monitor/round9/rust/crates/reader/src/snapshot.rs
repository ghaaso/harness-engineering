//! The read step: the stored sessions, their helpers, who started whom, the marks pinned where they happened
//! (port of the part of the read step that reaches the page's data).

use crate::embedded::PartsIndex;
use crate::error::{Diag, ReadError};
use crate::js::{self, display_or_empty, get, truthy};
use crate::lines::read_jsonl;
use crate::model::{Mark, SnapHelper, SnapSession, Snapshot, Visit};
use crate::transcript::{RawVisit, Transcript, TranscriptCtx, read_transcript, word_before_colon};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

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
const HOOKS: [&str; 9] = [
    "library-start",
    "tier-hook",
    "record-guard",
    "plan-gate",
    "window-ceiling",
    "count-gate",
    "fanout-gate",
    "owner-report",
    "journal-watch",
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
}

struct Full {
    id: String,
    folder: String,
    t: Transcript,
    helpers: Vec<Helper>,
    parent: String,
    hooks_on: Option<Vec<String>>,
}

/// A hook's log: its lines, and when the log starts (0 when empty).
struct HookLog {
    lines: Vec<Value>,
    installed: f64,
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

fn hooks_in_settings(px: &PartsIndex, cwd: &str) -> Option<Vec<String>> {
    if cwd.is_empty() {
        return None;
    }
    let text = std::fs::read(Path::new(cwd).join(".claude").join("settings.json")).ok()?;
    let text = String::from_utf8_lossy(&text);
    let mut out: Vec<String> = Vec::new();
    for c in px.rx.hook.captures_iter(&text) {
        if let Some(m) = c.get(1)
            && !out.iter().any(|x| x == m.as_str())
        {
            out.push(m.as_str().to_string());
        }
    }
    Some(out)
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

/// Reads every job's transcript, on up to `MAX_READERS` threads; each read keeps its own notes. A job a thread
/// did not finish is read again here, so every job has its read.
fn read_jobs(jobs: &[Job], px: &PartsIndex) -> Vec<Option<(Transcript, Diag)>> {
    let workers = std::thread::available_parallelism()
        .map_or(1, std::num::NonZeroUsize::get)
        .clamp(1, MAX_READERS);
    let next = AtomicUsize::new(0);
    let done: Vec<Vec<(usize, Transcript, Diag)>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                std::thread::Builder::new()
                    .stack_size(crate::lines::STACK_BYTES)
                    .spawn_scoped(scope, || {
                        let mut out = Vec::new();
                        loop {
                            let k = next.fetch_add(1, Ordering::Relaxed);
                            let Some(job) = jobs.get(k) else {
                                break;
                            };
                            let mut d = Diag::default();
                            let t = read_transcript(&job.path, &job.ctx, px, &mut d);
                            out.push((k, t, d));
                        }
                        out
                    })
            })
            .collect();
        handles
            .into_iter()
            .filter_map(Result::ok)
            .filter_map(|h| h.join().ok())
            .collect()
    });
    let mut reads: Vec<Option<(Transcript, Diag)>> = Vec::new();
    reads.resize_with(jobs.len(), || None);
    for (k, t, d) in done.into_iter().flatten() {
        if let Some(slot) = reads.get_mut(k) {
            *slot = Some((t, d));
        }
    }
    for (slot, job) in reads.iter_mut().zip(jobs) {
        if slot.is_none() {
            let mut d = Diag::default();
            let t = read_transcript(&job.path, &job.ctx, px, &mut d);
            *slot = Some((t, d));
        }
    }
    reads
}

/// A session from its reads, as the read step makes it; none when its transcript holds no time. The notes of
/// the files the read step uses join `diag` in its order.
fn assemble_session(
    f: SessionFiles,
    reads: &mut [Option<(Transcript, Diag)>],
    px: &PartsIndex,
    diag: &mut Diag,
) -> Option<Full> {
    let (t, d) = reads.get_mut(f.job).and_then(Option::take)?;
    diag.absorb(d);
    if !js::num_truthy(t.t0) {
        return None;
    }
    let mut helpers = Vec::new();
    for hf in f.helpers {
        let Some((h, hd)) = reads.get_mut(hf.job).and_then(Option::take) else {
            continue;
        };
        diag.absorb(hd);
        let model = if h.model.is_empty() {
            display_or_empty(get(&hf.meta, "model").filter(|v| truthy(Some(v))))
        } else {
            h.model.clone()
        };
        helpers.push(Helper {
            id: hf
                .name
                .replacen("agent-", "", 1)
                .replacen(".meta.json", "", 1),
            kind: hf.kind,
            model,
            finished: truthy(get(&hf.meta, "finished")),
            t: h,
        });
    }
    js::sort_num(&mut helpers, |h| h.t.t0);
    Some(Full {
        id: f.id,
        folder: f
            .folder_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        hooks_on: hooks_in_settings(px, &t.cwd),
        t,
        helpers,
        parent: String::new(),
    })
}

fn find_parents(sessions: &mut [Full]) {
    let parents: Vec<String> = sessions
        .iter()
        .map(|s| {
            if !s.t.launched_by.is_empty() && sessions.iter().any(|p| p.id == s.t.launched_by) {
                return s.t.launched_by.clone();
            }
            sessions
                .iter()
                .rfind(|p| {
                    p.id != s.id
                        && p.t.starts.iter().any(|x| {
                            x.ok && !x.title.is_empty()
                                && x.title == s.t.title
                                && x.t <= s.t.t0 + 60_000.0
                        })
                })
                .map_or_else(String::new, |p| p.id.clone())
        })
        .collect();
    for (s, p) in sessions.iter_mut().zip(parents) {
        s.parent = p;
    }
}

fn read_hook_logs_of(repo: &Path) -> HashMap<&'static str, HookLog> {
    let mut scratch = Diag::default();
    let mut out = HashMap::new();
    for h in HOOKS {
        let lines = read_jsonl(
            &repo.join(".claude").join("logs").join(format!("{h}.jsonl")),
            &mut scratch,
        );
        let installed = if lines.is_empty() {
            0.0
        } else {
            js::min_of(lines.iter().map(|o| {
                let t = js::num(get(o, "t"));
                if js::num_truthy(t) { t } else { f64::INFINITY }
            }))
        };
        out.insert(h, HookLog { lines, installed });
    }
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

fn marks_of(s: &Full, logs: &HashMap<&'static str, HookLog>, now: f64) -> Vec<RawMark> {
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
    if let Some(on) = &s.hooks_on {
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
        .is_none_or(|on| on.iter().any(|x| x == "tier-hook"));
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

/// Reads every stored session and its helpers.
///
/// # Errors
/// `ReadError::Io` when the folder of the sessions cannot be listed.
pub fn read_snapshot(
    sources: &Sources,
    now_ms: f64,
    px: &PartsIndex,
    diag: &mut Diag,
) -> Result<Snapshot, ReadError> {
    let logs = read_hook_logs_of(&sources.repo);
    let mut sessions: Vec<Full> = Vec::new();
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
        let mut jobs: Vec<Job> = Vec::new();
        let mut listed: Vec<SessionFiles> = Vec::new();
        for dir in dirs {
            for f in sorted_names(&dir, |n| n.ends_with(".jsonl")) {
                let id = f.replacen(".jsonl", "", 1);
                listed.push(list_session(&dir.join(&f), &id, &dir, &mut jobs));
            }
        }
        let mut reads = read_jobs(&jobs, px);
        for f in listed {
            if let Some(s) = assemble_session(f, &mut reads, px, diag) {
                sessions.push(s);
            }
        }
    }
    js::sort_num(&mut sessions, |s| s.t.t0);
    find_parents(&mut sessions);
    let base = js::min_of(sessions.iter().map(|s| s.t.t0));
    let slim = sessions
        .iter()
        .map(|s| {
            let marks = marks_of(s, &logs, now_ms);
            let sec = |t: f64| {
                let v = js::round((t - base) / 1000.0);
                if v.is_finite() { v } else { 0.0 }
            };
            SnapSession {
                id: js::slice16(&s.id, 8),
                folder: s.folder.clone(),
                title: s.t.title.clone(),
                model: s.t.model.clone(),
                t0: s.t.t0,
                t1: s.t.t1,
                parent: js::slice16(&s.parent, 8),
                plan: s.t.plan.clone(),
                tokens: s.t.tokens,
                segs: segs_of(&s.t),
                steps: s.t.steps.clone(),
                wraps: s.t.wraps.clone(),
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
                helpers: s
                    .helpers
                    .iter()
                    .map(|h| SnapHelper {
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
            }
        })
        .collect();
    Ok(Snapshot {
        made: now_ms,
        base,
        sessions: slim,
    })
}
