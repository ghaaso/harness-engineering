//! The gate's log as events (`scan`), which allow admitted each agent (`owners`), the helpers running now
//! (`running`), the log line writer, and the lock (a folder made with `mkdir`, broken when older than 5 s).

use super::json::{self, J, Thrown};
use crate::shared::js;
use crate::shared::log::Record;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

/// A check holds the lock well under a second; an older lock is a crashed check.
const LOCK_STALE: Duration = Duration::from_millis(5000);
/// How long a check waits for the lock.
pub const LOCK_WAIT_MS: u64 = 8000;

/// `Date.now()` as a number.
#[must_use]
pub fn now() -> f64 {
    let ms = js::now_ms();
    let high = u32::try_from(ms >> 32).unwrap_or(u32::MAX);
    let low = u32::try_from(ms & 0xFFFF_FFFF).unwrap_or(0);
    f64::from(high).mul_add(4_294_967_296.0, f64::from(low))
}

/// A count as a number.
#[must_use]
pub fn count(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::INFINITY, f64::from)
}

/// `append(o)`: the line `{ t: Date.now(), ...o }` added to `<dir>/plan-gate.jsonl`, making `dir` first.
///
/// # Errors
/// The file system's error, which `log` ignores and the JavaScript's other callers turn into a refusal or exit 1.
pub fn append(dir: &Path, fields: &[(String, String)]) -> std::io::Result<()> {
    let mut rec = Record::new().int("t", js::now_ms());
    for (k, v) in fields {
        rec.set(k, v.clone());
    }
    let line = format!("{}\n", rec.to_json());
    std::fs::create_dir_all(dir)?;
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("plan-gate.jsonl"))?
        .write_all(line.as_bytes())
}

/// `log(o)`: [`append`], every error ignored.
pub fn log(dir: &Path, fields: &[(String, String)]) {
    append(dir, fields).unwrap_or_default();
}

/// The log's events.
#[derive(Debug, Default)]
pub struct Scan {
    /// The allow lines with a `tu`, in order.
    pub allows: Vec<J>,
    starts: HashMap<String, J>,
    resumes: HashMap<String, J>,
    end_t: HashMap<String, f64>,
    end_tus: HashSet<String>,
    /// Each agent's latest run or resume, in the order agents were first seen (a JavaScript `Map`).
    again: Vec<(J, f64)>,
    again_at: HashMap<String, usize>,
}

/// `later(m, k, t)` for a map held as a `HashMap`.
fn later(m: &mut HashMap<String, f64>, k: String, t: f64) {
    let e = m.entry(k).or_insert(f64::NEG_INFINITY);
    if *e < t {
        *e = t;
    }
}

impl Scan {
    fn again(&mut self, agent: &J, t: f64) {
        let Some(k) = json::key(Some(agent)) else {
            return;
        };
        match self.again_at.get(&k).and_then(|i| self.again.get_mut(*i)) {
            Some(entry) => {
                if entry.1 < t {
                    entry.1 = t;
                }
            }
            None => {
                self.again_at.insert(k, self.again.len());
                self.again.push((agent.clone(), t));
            }
        }
    }

    fn add(&mut self, o: J) {
        let t = json::number_or_zero(o.get("t"));
        let ev = o.get("ev");
        let agent = o.get("agent").filter(|a| json::truthy(Some(a)));
        let tu = o.get("tu").filter(|a| json::truthy(Some(a)));
        if json::is(ev, "end") {
            if let Some(k) = agent.and_then(|a| json::key(Some(a))) {
                later(&mut self.end_t, k, t);
            }
            if let Some(k) = tu.and_then(|a| json::key(Some(a))) {
                self.end_tus.insert(k);
            }
        } else if json::is(ev, "allow") && tu.is_some() {
            self.allows.push(o);
        } else if json::is(ev, "start") && tu.is_some() {
            if let Some(k) = tu.and_then(|a| json::key(Some(a))) {
                self.starts.insert(k, o);
            }
        } else if json::is(ev, "resume") || json::is(ev, "run") {
            if let Some(a) = agent {
                let a = a.clone();
                self.again(&a, t);
            }
            if json::is(ev, "resume")
                && let Some(k) = tu.and_then(|a| json::key(Some(a)))
            {
                self.resumes.insert(k, o);
            }
        }
    }

    fn start_of(&self, tu: Option<&J>) -> Option<&J> {
        json::key(tu).and_then(|k| self.starts.get(&k))
    }

    fn resume_of(&self, tu: Option<&J>) -> Option<&J> {
        json::key(tu).and_then(|k| self.resumes.get(&k))
    }

    /// `(s.endT.get(agent) ?? -Infinity) >= since`.
    fn ended(&self, agent: Option<&J>, since: f64) -> bool {
        json::key(agent)
            .and_then(|k| self.end_t.get(&k))
            .is_some_and(|t| *t >= since)
    }
}

/// `scan()`: the log read line by line; a line that is not a JSON object is skipped.
///
/// # Errors
/// A read error other than a missing file.
pub fn scan(log_file: &Path) -> Result<Scan, Thrown> {
    let text = match std::fs::read(log_file) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(Thrown(e.to_string())),
    };
    let mut s = Scan::default();
    for line in text.split('\n') {
        if js::trim(line).is_empty() {
            continue;
        }
        if let Ok(o @ J::Obj(_)) = json::parse(line) {
            s.add(o);
        }
    }
    Ok(s)
}

/// `owners(s)`: the allow that admitted each agent, by the agent's `Map` key.
#[must_use]
pub fn owners(s: &Scan) -> HashMap<String, &J> {
    let mut m = HashMap::new();
    for a in &s.allows {
        let tu = a.get("tu");
        let agent = if json::truthy(a.get("cont")) {
            json::or(json::get(s.resume_of(tu), "agent"), a.get("agent"))
        } else {
            json::get(s.start_of(tu), "agent")
        };
        if json::truthy(agent)
            && let Some(k) = json::key(agent)
        {
            m.insert(k, a);
        }
    }
    m
}

/// A helper running now, with the unit, role and batch of the allow that admitted it.
#[derive(Debug, Clone)]
pub struct Run {
    /// The allow's unit.
    pub unit: Option<J>,
    /// The allow's role.
    pub role: Option<J>,
    /// The allow's batch.
    pub batch: Option<J>,
    /// The allow's `tool_use_id`.
    pub tu: Option<J>,
    /// Admitted as a continuation (SendMessage).
    pub cont: bool,
    /// When it was admitted, or ran again.
    pub since: f64,
    /// Its agent id, `None` for `null`.
    pub agent: Option<J>,
    /// Its call has not returned yet.
    pub pending: bool,
    /// It runs again after an end (a run or resume logged later).
    pub again: bool,
}

/// `running(now, s)`: the helpers running at `now`; `gate` is `(plan && plan.gate) || {}`.
#[must_use]
pub fn running(now: f64, s: &Scan, gate: Option<&J>) -> Vec<Run> {
    let pending_s = match gate {
        Some(g @ J::Obj(_)) => json::nullish(g.get("pending_s"), None),
        _ => None,
    };
    let pending_ms = 1000.0 * pending_s.map_or(60.0, |p| json::number(Some(p)));
    let mut out: Vec<Run> = Vec::new();
    for a in &s.allows {
        let tu = a.get("tu");
        if json::key(tu).is_some_and(|k| s.end_tus.contains(&k)) {
            continue;
        }
        let t = json::number_or_zero(a.get("t"));
        let cont = json::truthy(a.get("cont"));
        let back = if cont {
            s.resume_of(tu)
        } else {
            s.start_of(tu)
        };
        let base = Run {
            unit: a.get("unit").cloned(),
            role: a.get("role").cloned(),
            batch: a.get("batch").cloned(),
            tu: tu.cloned(),
            cont,
            since: t,
            agent: None,
            pending: false,
            again: false,
        };
        let Some(back) = back else {
            if now - t < pending_ms {
                out.push(Run {
                    agent: a.get("agent").filter(|x| json::truthy(Some(x))).cloned(),
                    pending: true,
                    ..base
                });
            }
            continue;
        };
        let done = if cont {
            !json::truthy(back.get("agent"))
        } else {
            json::truthy(back.get("status")) && !json::is(back.get("status"), "async_launched")
        };
        if done {
            continue;
        }
        let agent = back.get("agent").filter(|x| json::truthy(Some(x)));
        if agent.is_some() && s.ended(agent, t) {
            continue;
        }
        out.push(Run {
            agent: agent.cloned(),
            ..base
        });
    }
    let own = owners(s);
    for (agent, at) in &s.again {
        let Some(a) = json::key(Some(agent)).and_then(|k| own.get(&k)) else {
            continue;
        };
        if s.ended(Some(agent), *at)
            || out
                .iter()
                .any(|r| json::strict_eq(r.agent.as_ref().or(Some(&J::Null)), Some(agent)))
        {
            continue;
        }
        out.push(Run {
            unit: a.get("unit").cloned(),
            role: a.get("role").cloned(),
            batch: a.get("batch").cloned(),
            tu: a.get("tu").cloned(),
            cont: false,
            agent: Some(agent.clone()),
            since: *at,
            pending: false,
            again: true,
        });
    }
    out
}

/// `runRef(r)`.
#[must_use]
pub fn run_ref(r: &Run) -> String {
    if r.pending {
        return format!(
            "its {} call has not returned",
            if r.cont { "SendMessage" } else { "Agent" }
        );
    }
    match &r.agent {
        Some(a) => format!("agent {}", json::text(Some(a))),
        None => format!("call {}", json::text(r.tu.as_ref())),
    }
}

/// `r.agent || r.tu`, as text.
#[must_use]
pub fn ref_of(r: &Run) -> String {
    json::text(r.agent.as_ref().or(r.tu.as_ref()))
}

/// `lock()`: true once the lock folder is made; a lock older than 5 s is renamed away and removed; false after 8 s
/// or on an error other than the folder existing.
#[must_use]
pub fn lock(logs: &Path, lock_dir: &Path) -> bool {
    std::fs::create_dir_all(logs).unwrap_or_default();
    let t0 = Instant::now();
    loop {
        match std::fs::create_dir(lock_dir) {
            Ok(()) => return true,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => return false,
        }
        let stale = std::fs::metadata(lock_dir)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| SystemTime::now().duration_since(m).ok())
            .is_some_and(|age| age > LOCK_STALE);
        if stale {
            let gone = lock_dir.with_file_name(format!(
                "plan-gate.lock.stale.{}.{}",
                std::process::id(),
                js::now_ms()
            ));
            // Only one waiter wins the rename.
            if std::fs::rename(lock_dir, &gone).is_ok() {
                std::fs::remove_dir_all(&gone).unwrap_or_default();
                continue;
            }
        }
        if t0.elapsed() > Duration::from_millis(LOCK_WAIT_MS) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

/// `unlock()`.
pub fn unlock(lock_dir: &Path) {
    std::fs::remove_dir(lock_dir).unwrap_or_default();
}
