//! floor-gate: the port of `.claude/hooks/floor-gate.mjs`, run as `harness-hooks floor-gate` (unit
//! `l3-port-floor-gate`; rule U5 of `research-tree/build/RUST-RUN.md` section 4, owner r58-0038). Written from the
//! JavaScript and its test file; the unit tests' expected values are the JavaScript hook's own outputs on the same
//! inputs (`floor_gate/oracle-gen.mjs` prints them). Oracle: C-051 and FM-01.hooks.
//!
//! A Stop hook: the top session cannot end a turn while a Rust unit is ready and a slot is free. It acts only while
//! `research-tree/build/rust-plan/` exists, and only on the session `RUST-TOP-STATE.md` names on its
//! `Session <first 8 characters>` line; every other session and event passes untouched.
//!
//! A unit is ready when its row exists and it has neither landed (its last `land` or `recheck` line in
//! `.harness/landings.jsonl` has exit 0 or 6 and is not undone) nor handed back (`rust-handback/<unit>.md`); every
//! need is landed or handed back; no helper for it has started (no line of this session for it in
//! `.claude/logs/unit-gate.jsonl` that is not a refusal, no helper meta file of this session described
//! `<kind>: Rust ... <unit>`); and no `Hold <unit or all>: <reason with a number>` line holds it. A slot is free when
//! the helpers running and pending are under the count gate's limit and the unit's lane is under its smallest
//! declared width. The count is the count gate's own `--status` text, made in this program by
//! [`super::count_gate::entry`] (no node is started, FM-09) and read as the JavaScript reads it. When the clone has no
//! `.claude/hooks/count-gate.mjs` the count ends as the JavaScript's spawn does: an error, logged, and the stop passes.
//!
//! Then the stop is blocked (`{"decision":"block","reason":...}` on standard output, exit 0), at most 8 times in a
//! row (`.claude/logs/floor-gate/count-<session>.json`); the 9th is let through and logged. Log:
//! `.claude/logs/floor-gate/log.jsonl`. Input that is not JSON, and an internal error, let the stop through.
//! Known differences, in the log only: error texts are Rust's and `serde_json`'s, not Node's and V8's.

mod text;

#[cfg(test)]
mod tests;

use crate::hooks::count_gate;
use crate::shared::context::Context;
use crate::shared::input::{self, Input};
use crate::shared::js;
use crate::shared::log::Record;
use crate::shared::outcome::Outcome;
use crate::shared::paths;
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};

/// RUST-RUN.md section 4, U5: "at most 8 in a row".
const MAX_BLOCKS: f64 = 8.0;

/// The hook's work for one call: reads the call on standard input.
#[must_use]
pub fn entry(ctx: &Context) -> Outcome {
    let mut bytes = Vec::new();
    if std::io::stdin().lock().read_to_end(&mut bytes).is_err() {
        return Outcome::Pass;
    }
    Gate::from_ctx(ctx).outcome(&bytes, js::now_ms())
}

/// What the gate reads and writes besides its input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gate {
    /// The clone: `root` of the JavaScript (the folder above `.claude/hooks`).
    root: PathBuf,
    /// The current folder, given to the count gate.
    cwd: PathBuf,
}

/// One row of `rust-plan/`.
#[derive(Debug, Clone)]
struct Row {
    unit: String,
    needs: Vec<String>,
    lane: Option<String>,
}

/// A ready unit and its lane's text (`Rust L1 1 of 2`).
#[derive(Debug, Clone)]
struct Ready {
    unit: String,
    lane_text: Option<String>,
}

/// `decide()`'s answer.
#[derive(Debug, Clone)]
struct Decision {
    ready: Vec<Ready>,
    why: &'static str,
    running: Option<f64>,
    limit: Option<f64>,
}

impl Decision {
    const fn none(why: &'static str) -> Self {
        Self {
            ready: Vec::new(),
            why,
            running: None,
            limit: None,
        }
    }
}

/// The count gate's `--status`, as the JavaScript reads it.
#[derive(Debug, Clone)]
struct Count {
    /// `(id, description)` of each running helper.
    running: Vec<(String, String)>,
    pending: f64,
    limit: f64,
    /// `(pattern, n)` of each width declaration.
    widths: Vec<(String, f64)>,
    bad: bool,
}

/// `short(e)`: white-space runs made one space, the first 160 UTF-16 units.
fn short(msg: &str) -> Vec<u16> {
    let mut u = js::utf16(&text::collapse(msg));
    u.truncate(160);
    u
}

/// A read error as Node words it where the code is known (`ENOENT: no such file or directory, open '<path>'`).
fn io_msg(e: &std::io::Error, call: &str, path: &Path) -> String {
    let p = path.display();
    match e.kind() {
        std::io::ErrorKind::NotFound => format!("ENOENT: no such file or directory, {call} '{p}'"),
        _ => format!("{e}, {call} '{p}'"),
    }
}

/// A file's text as `readFileSync(p, 'utf8')` gives it (invalid UTF-8 replaced).
fn read_text(p: &Path) -> Result<String, std::io::Error> {
    std::fs::read(p).map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// A file's text, empty when it does not exist (`catch (e) { if (e.code !== 'ENOENT') throw e; }`).
fn read_optional(p: &Path) -> Result<String, String> {
    match read_text(p) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(io_msg(&e, "open", p)),
    }
}

/// A count as a JSON number.
fn nf(n: usize) -> f64 {
    u32::try_from(n).map_or_else(|_| f64::from(u32::MAX), f64::from)
}

/// `a >= b` for numbers (false when either is NaN).
fn at_least(a: f64, b: f64) -> bool {
    matches!(a.partial_cmp(&b), Some(Ordering::Greater | Ordering::Equal))
}

/// A JSON number equal to `x` (`o.exit === x`).
fn number_is(v: Option<&Value>, x: f64) -> bool {
    v.and_then(Value::as_f64)
        .is_some_and(|n| n.partial_cmp(&x) == Some(Ordering::Equal))
}

/// A number as `JSON.stringify` writes it (`null` when not finite or absent).
fn num_json(x: Option<f64>) -> String {
    match x {
        Some(x) if x.is_finite() => js::number_to_string(x),
        _ => "null".to_owned(),
    }
}

/// `dirname(p)`: the parent, `.` for a bare name, the path itself at a root.
fn dirname(p: &Path) -> PathBuf {
    match p.parent() {
        Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
        Some(_) => PathBuf::from("."),
        None => p.to_path_buf(),
    }
}

/// `sessionDir(j)`: the folder of the session's helpers, from `transcript_path` as count-gate.mjs finds it.
fn session_dir(j: &Value) -> Option<PathBuf> {
    let tp = js::trim(j.get("transcript_path").and_then(Value::as_str)?);
    let cut = tp.len().checked_sub(6)?;
    if !tp
        .get(cut..)
        .is_some_and(|e| e.eq_ignore_ascii_case(".jsonl"))
    {
        return None;
    }
    let sep = tp.rfind(['\\', '/']);
    let name = sep.map_or(Some(tp), |s| tp.get(s.saturating_add(1)..))?;
    // `/[\\/]subagents[\\/][^\\/]+\.jsonl$/i`
    let in_subagents = sep.is_some_and(|s| {
        let dir = tp.get(..s).unwrap_or_default();
        let head = dir.len().checked_sub(9);
        name.len() > 6
            && head
                .and_then(|h| dir.get(h..))
                .is_some_and(|d| d.eq_ignore_ascii_case("subagents"))
            && head
                .and_then(|h| dir.get(..h))
                .is_some_and(|d| d.ends_with(['\\', '/']))
    });
    let path = Path::new(tp);
    if in_subagents {
        return Some(dirname(path));
    }
    let stem = name.get(..name.len().saturating_sub(6)).unwrap_or_default();
    Some(dirname(path).join(stem).join("subagents"))
}

/// `/^agent-[A-Za-z0-9_-]{1,80}\.meta\.json$/`.
fn is_meta_name(n: &str) -> bool {
    n.strip_prefix("agent-")
        .and_then(|r| r.strip_suffix(".meta.json"))
        .is_some_and(|id| {
            (1..=80).contains(&id.len())
                && id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        })
}

impl Gate {
    /// The gate of a running program: the clone the program serves.
    #[must_use]
    pub fn from_ctx(ctx: &Context) -> Self {
        Self::new(ctx.clone.clone(), ctx.cwd.clone())
    }

    /// The gate on a clone `root`, the current folder `cwd`.
    #[must_use]
    pub const fn new(root: PathBuf, cwd: PathBuf) -> Self {
        Self { root, cwd }
    }

    fn build(&self) -> PathBuf {
        self.root.join("research-tree").join("build")
    }

    fn plan(&self) -> PathBuf {
        self.build().join("rust-plan")
    }

    fn state(&self) -> PathBuf {
        self.build().join("RUST-TOP-STATE.md")
    }

    fn handback(&self) -> PathBuf {
        self.build().join("rust-handback")
    }

    fn logdir(&self) -> PathBuf {
        self.root.join(".claude").join("logs").join("floor-gate")
    }

    /// A log line's first fields: `{ t: Date.now(), sess, ev }`.
    fn line(now: u64, sess: &str, ev: &str) -> Record {
        Record::new().int("t", now).str("sess", sess).str("ev", ev)
    }

    /// Appends a log line; errors ignored.
    fn log(&self, rec: &Record) {
        crate::shared::log::append(&self.logdir(), "log.jsonl", rec);
    }

    fn count_file(&self, sess: &str) -> PathBuf {
        let clean: String = sess
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        self.logdir().join(format!("count-{clean}.json"))
    }

    /// `readCount()`: `Number(JSON.parse(file).n) || 0`.
    fn read_count(&self, sess: &str) -> f64 {
        let n = read_text(&self.count_file(sess))
            .ok()
            .and_then(|t| input::parse_text(&t))
            .filter(|v| !v.is_null())
            .map_or(0.0, |v| text::to_number(v.get("n")));
        if n.is_nan() || n.partial_cmp(&0.0) == Some(Ordering::Equal) {
            0.0
        } else {
            n
        }
    }

    /// `writeCount(n)`: `{"n":n,"t":now}`, errors ignored.
    fn write_count(&self, sess: &str, n: f64, now: u64) {
        let body = Record::new().num("n", n).int("t", now).to_json();
        let written = std::fs::create_dir_all(self.logdir())
            .and_then(|()| std::fs::write(self.count_file(sess), body));
        written.unwrap_or_default();
    }

    /// How the hook ends on the raw input, at time `now` (ms).
    #[must_use]
    pub fn outcome(&self, bytes: &[u8], now: u64) -> Outcome {
        let Input::Json(j) = input::parse(bytes) else {
            return Outcome::Pass;
        };
        if j.get("hook_event_name").and_then(Value::as_str) != Some("Stop") {
            return Outcome::Pass;
        }
        let sess = j
            .get("session_id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !self.plan().exists() {
            return Outcome::Pass;
        }
        let top = match read_text(&self.state()) {
            Ok(t) => text::session_of(&t),
            Err(e) => {
                let mut why = js::utf16("state file: ");
                why.extend(short(&io_msg(&e, "open", &self.state())));
                self.log(&Self::line(now, sess, "error").raw("why", js::quote_utf16(&why)));
                return Outcome::Pass;
            }
        };
        let Some(top) = top else {
            return Outcome::Pass;
        };
        if !sess.to_lowercase().starts_with(&top) {
            return Outcome::Pass;
        }
        match self.decide(&j, sess, now) {
            Ok(r) => self.end(&j, sess, &r, now),
            Err(e) => {
                self.log(&Self::line(now, sess, "error").raw("why", js::quote_utf16(&short(&e))));
                Outcome::Pass
            }
        }
    }

    /// The main's `try` after `decide()`: let through, give up after 8, or block.
    fn end(&self, j: &Value, sess: &str, r: &Decision, now: u64) -> Outcome {
        if r.ready.is_empty() {
            self.write_count(sess, 0.0, now);
            self.log(
                &Self::line(now, sess, "allow")
                    .str("why", r.why)
                    .raw("running", num_json(r.running))
                    .raw("limit", num_json(r.limit)),
            );
            return Outcome::Pass;
        }
        let units: Vec<&str> = r.ready.iter().map(|u| u.unit.as_str()).collect();
        let quoted: Vec<String> = units.iter().map(|u| js::quote(u)).collect();
        let ready_json = format!("[{}]", quoted.join(","));
        let prev = if j.get("stop_hook_active") == Some(&Value::Bool(true)) {
            self.read_count(sess)
        } else {
            0.0
        };
        if at_least(prev, MAX_BLOCKS) {
            self.write_count(sess, 0.0, now);
            self.log(
                &Self::line(now, sess, "gave-up")
                    .num("blocks", prev)
                    .raw("ready", ready_json)
                    .raw("running", num_json(r.running))
                    .raw("limit", num_json(r.limit)),
            );
            return Outcome::Pass;
        }
        let n = prev + 1.0;
        self.write_count(sess, n, now);
        let mut lanes: Vec<&str> = Vec::new();
        for l in r.ready.iter().filter_map(|u| u.lane_text.as_deref()) {
            if !l.is_empty() && !lanes.contains(&l) {
                lanes.push(l);
            }
        }
        let shown = |x: Option<f64>| x.map_or_else(|| "null".to_owned(), js::number_to_string);
        let lanes_text = if lanes.is_empty() {
            String::new()
        } else {
            format!("; {}", lanes.join("; "))
        };
        let reason = format!(
            "floor (RUST-RUN.md section 4, U5): {} unit{} ready with a free slot: {} (helpers running {} of {}{}). \
             Start them, or write \"Hold <unit or all>: <reason with a number>\" in RUST-TOP-STATE.md. Block {} of {} in a row.",
            r.ready.len(),
            if r.ready.len() > 1 { "s" } else { "" },
            units.join(", "),
            shown(r.running),
            shown(r.limit),
            lanes_text,
            js::number_to_string(n),
            js::number_to_string(MAX_BLOCKS)
        );
        self.log(
            &Self::line(now, sess, "block")
                .num("n", n)
                .raw("ready", ready_json)
                .raw("running", num_json(r.running))
                .raw("limit", num_json(r.limit)),
        );
        Outcome::Say(format!(
            "{{\"decision\":\"block\",\"reason\":{}}}\n",
            js::quote(&reason)
        ))
    }

    /// `decide()`.
    fn decide(&self, j: &Value, sess: &str, now: u64) -> Result<Decision, String> {
        let rows = self.read_rows(sess, now)?;
        if rows.is_empty() {
            return Ok(Decision::none("no rows"));
        }
        let landed = self.read_landed()?;
        let done = |u: &str| landed.contains(u) || self.handed_back(u);
        let units: Vec<&str> = rows.iter().map(|r| r.unit.as_str()).collect();
        let started = self.started_units(j, sess, &units)?;
        let holds = self.read_holds();
        let cand: Vec<&Row> = rows
            .iter()
            .filter(|r| {
                !done(&r.unit)
                    && !started.contains(r.unit.as_str())
                    && !holds.contains(&r.unit)
                    && !holds.contains("all")
                    && r.needs.iter().all(|n| done(n))
            })
            .collect();
        if cand.is_empty() {
            return Ok(Decision::none(if holds.contains("all") {
                "hold all"
            } else {
                "no unit ready"
            }));
        }
        let c = self.count_now(j, sess)?;
        let total = nf(c.running.len()) + c.pending;
        if c.bad {
            return Ok(Decision {
                ready: Vec::new(),
                why: "a WIDTHS.md line does not parse: the count gate refuses every start",
                running: Some(total),
                limit: Some(c.limit),
            });
        }
        if at_least(total, c.limit) {
            return Ok(Decision {
                ready: Vec::new(),
                why: "no free slot",
                running: Some(total),
                limit: Some(c.limit),
            });
        }
        // `new Map(rows.map((r) => [r.unit, r.lane]))`: first place, last value.
        let mut lane_of: Vec<(&str, Option<&str>)> = Vec::new();
        for r in &rows {
            match lane_of.iter_mut().find(|(u, _)| *u == r.unit) {
                Some(e) => e.1 = r.lane.as_deref(),
                None => lane_of.push((&r.unit, r.lane.as_deref())),
            }
        }
        let mut ready = Vec::new();
        for r in cand {
            let Some(lane) = r.lane.as_deref() else {
                ready.push(Ready {
                    unit: r.unit.clone(),
                    lane_text: None,
                });
                continue;
            };
            let lane_n = text::norm(lane);
            let ws: Vec<&(String, f64)> = c
                .widths
                .iter()
                .filter(|w| text::names_lane(&w.0, &lane_n))
                .collect();
            if ws.is_empty() {
                ready.push(Ready {
                    unit: r.unit.clone(),
                    lane_text: None,
                });
                continue;
            }
            let width = ws.iter().map(|w| w.1).fold(f64::INFINITY, f64::min);
            let in_lane = c
                .running
                .iter()
                .filter(|h| {
                    ws.iter().any(|w| text::glob(&w.0, &text::norm(&h.1)))
                        || text::unit_of_desc(&h.1, lane_of.iter().map(|e| e.0)).is_some_and(|u| {
                            let l = lane_of.iter().find(|e| e.0 == u).and_then(|e| e.1);
                            text::norm(l.unwrap_or_default()) == lane_n
                        })
                })
                .count();
            if nf(in_lane).partial_cmp(&width) == Some(Ordering::Less) {
                ready.push(Ready {
                    unit: r.unit.clone(),
                    lane_text: Some(format!(
                        "{lane} {in_lane} of {}",
                        js::number_to_string(width)
                    )),
                });
            }
        }
        let why = if ready.is_empty() {
            "lanes full"
        } else {
            "ready"
        };
        Ok(Decision {
            ready,
            why,
            running: Some(total),
            limit: Some(c.limit),
        })
    }

    /// `existsSync(join(HANDBACK, `${u}.md`))`.
    fn handed_back(&self, u: &str) -> bool {
        let joined = format!(
            "{}{}{u}.md",
            self.handback().display(),
            std::path::MAIN_SEPARATOR
        );
        paths::normalize(Path::new(&joined)).exists()
    }

    /// `readRows()`: every `*.json` of `rust-plan/` (any case), in the order the folder lists them.
    fn read_rows(&self, sess: &str, now: u64) -> Result<Vec<Row>, String> {
        let plan = self.plan();
        let rd = std::fs::read_dir(&plan).map_err(|e| io_msg(&e, "scandir", &plan))?;
        let mut names: Vec<String> = rd
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        // Node's readdir is sorted by bytes outside Windows; on Windows both list the folder's own order.
        if !cfg!(windows) {
            names.sort();
        }
        let mut out = Vec::new();
        for f in names {
            let is_json = f
                .len()
                .checked_sub(5)
                .and_then(|k| f.get(k..))
                .is_some_and(|e| e.eq_ignore_ascii_case(".json"));
            if !is_json {
                continue;
            }
            let p = plan.join(&f);
            let parsed = read_text(&p)
                .map_err(|e| io_msg(&e, "read", &p))
                .and_then(|t| {
                    input::parse_text(&t).ok_or_else(|| {
                        serde_json::from_str::<Value>(&t).err().map_or_else(
                            || "Unexpected end of JSON input".to_owned(),
                            |e| e.to_string(),
                        )
                    })
                });
            let o = match parsed {
                Ok(o) => o,
                Err(e) => {
                    self.log(
                        &Self::line(now, sess, "bad-row")
                            .str("file", &f)
                            .raw("why", js::quote_utf16(&short(&e))),
                    );
                    continue;
                }
            };
            if !o.is_object() && !o.is_array() {
                continue;
            }
            let base = f.strip_suffix(".json").unwrap_or(&f);
            let unit = o
                .get("unit")
                .filter(|v| js::truthy(v))
                .map_or_else(|| base.to_owned(), js::to_string);
            let unit = js::trim(&unit).to_owned();
            if unit.is_empty() {
                continue;
            }
            let needs = match o.get("needs") {
                Some(Value::Array(a)) => a
                    .iter()
                    .map(|n| js::trim(&js::to_string(n)).to_owned())
                    .filter(|n| !n.is_empty())
                    .collect(),
                _ => Vec::new(),
            };
            let lane = o
                .get("lane")
                .and_then(Value::as_str)
                .map(js::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_owned);
            out.push(Row { unit, needs, lane });
        }
        Ok(out)
    }

    /// `readLanded()`: units whose last `land` or `recheck` line has exit 0 or 6 and is not undone.
    fn read_landed(&self) -> Result<HashSet<String>, String> {
        let text = read_optional(&self.root.join(".harness").join("landings.jsonl"))?;
        let mut last: Vec<(String, Value)> = Vec::new();
        for l in text.split('\n') {
            if js::trim(l).is_empty() {
                continue;
            }
            let Some(o) = input::parse_text(l) else {
                continue;
            };
            let Some(unit) = o.get("unit").and_then(Value::as_str).map(str::to_owned) else {
                continue;
            };
            if let Some(k) = o.get("kind")
                && k.as_str() != Some("land")
                && k.as_str() != Some("recheck")
            {
                continue;
            }
            match last.iter_mut().find(|e| e.0 == unit) {
                Some(e) => e.1 = o,
                None => last.push((unit, o)),
            }
        }
        Ok(last
            .into_iter()
            .filter(|(_, o)| {
                (number_is(o.get("exit"), 0.0) || number_is(o.get("exit"), 6.0))
                    && o.get("undone") != Some(&Value::Bool(true))
            })
            .map(|(u, _)| u)
            .collect())
    }

    /// `startedUnits(units)`: the unit gate's log lines of this session that are not refusals, and this session's
    /// helpers described `<kind>: Rust ... <unit>`.
    fn started_units(
        &self,
        j: &Value,
        sess: &str,
        units: &[&str],
    ) -> Result<HashSet<String>, String> {
        let mut out = HashSet::new();
        let nullish = |v: Option<&Value>| v.is_none_or(Value::is_null);
        let log = read_optional(
            &self
                .root
                .join(".claude")
                .join("logs")
                .join("unit-gate.jsonl"),
        )?;
        for l in log.split('\n') {
            if js::trim(l).is_empty() {
                continue;
            }
            let Some(o) = input::parse_text(l) else {
                continue;
            };
            let Some(unit) = o.get("unit").and_then(Value::as_str) else {
                continue;
            };
            if !units.contains(&unit) {
                continue;
            }
            let s = if nullish(o.get("sess")) {
                o.get("session")
            } else {
                o.get("sess")
            };
            if let Some(s) = s.and_then(Value::as_str)
                && !s.is_empty()
                && !(s.starts_with(sess) || sess.starts_with(s))
            {
                continue;
            }
            let ev = [o.get("ev"), o.get("decision")]
                .into_iter()
                .find(|v| !nullish(*v))
                .flatten()
                .map(js::to_string)
                .unwrap_or_default()
                .to_ascii_lowercase();
            if ev.contains("deny") || ev.contains("refus") || ev.contains("block") {
                continue;
            }
            out.insert(unit.to_owned());
        }
        let Some(d) = session_dir(j) else {
            return Ok(out);
        };
        let names: Vec<String> = match std::fs::read_dir(&d) {
            Ok(rd) => rd
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(io_msg(&e, "scandir", &d)),
        };
        for n in names {
            if !is_meta_name(&n) {
                continue;
            }
            let Some(m) = read_text(&d.join(&n))
                .ok()
                .and_then(|t| input::parse_text(&t))
            else {
                continue;
            };
            let desc = m
                .get("description")
                .filter(|v| js::truthy(v))
                .map(js::to_string)
                .unwrap_or_default();
            if let Some(u) = text::unit_of_desc(&desc, units.iter().copied()) {
                out.insert(u.to_owned());
            }
        }
        Ok(out)
    }

    /// `readHolds()`: the units (or `all`) held by `Hold <units>: <reason with a number>` lines.
    fn read_holds(&self) -> HashSet<String> {
        let mut out = HashSet::new();
        let Ok(text) = read_text(&self.state()) else {
            return out;
        };
        for line in text.split('\n') {
            let line = line.strip_suffix('\r').unwrap_or(line);
            for u in text::hold_words(line).unwrap_or_default() {
                out.insert(if u.to_lowercase() == "all" {
                    "all".to_owned()
                } else {
                    u
                });
            }
        }
        out
    }

    /// `spawnSync(node, [COUNT_GATE, '--status', arg])`: exit code, standard output, standard error. The count gate
    /// runs in this program; without its JavaScript file in the clone the run fails as node's does.
    fn status(&self, arg: &str) -> (u8, String, String) {
        let file = self
            .root
            .join(".claude")
            .join("hooks")
            .join("count-gate.mjs");
        if !file.is_file() {
            return (
                1,
                String::new(),
                format!("Error: Cannot find module '{}'\n", file.display()),
            );
        }
        let ctx = Context {
            args: vec!["--status".to_owned(), arg.to_owned()],
            clone: self.root.clone(),
            cwd: self.cwd.clone(),
            kit: None,
        };
        count_gate::entry(&ctx).parts()
    }

    /// `countNow()`: the count gate's `--status` for this session (by id, else by folder; before the session's
    /// first helper, an empty folder of this hook's own), read line by line.
    fn count_now(&self, j: &Value, sess: &str) -> Result<Count, String> {
        let (code, out, err) = match session_dir(j).filter(|d| d.exists()) {
            Some(d) => {
                let first = self.status(sess);
                if first.0 == 0 {
                    first
                } else {
                    self.status(&dirname(&d).to_string_lossy())
                }
            }
            None => {
                let empty = self.logdir().join("empty");
                let sub = empty.join("subagents");
                std::fs::create_dir_all(&sub).map_err(|e| io_msg(&e, "mkdir", &sub))?;
                self.status(&empty.to_string_lossy())
            }
        };
        if code != 0 {
            return Err(format!(
                "count gate --status exited {code}: {}",
                String::from_utf16_lossy(&short(&err))
            ));
        }
        let lines: Vec<&str> = out
            .split('\n')
            .map(|l| l.strip_suffix('\r').unwrap_or(l))
            .collect();
        let (first, rest) = lines.split_first().map_or(("", &[][..]), |(f, r)| (*f, r));
        let Some((running_n, pending, limit)) = text::status_head(first) else {
            let mut head = js::utf16(first);
            head.truncate(100);
            return Err(format!(
                "count gate --status: unreadable first line: {}",
                String::from_utf16_lossy(&head)
            ));
        };
        let mut c = Count {
            running: Vec::new(),
            pending,
            limit,
            widths: Vec::new(),
            bad: false,
        };
        for l in rest {
            if let Some(h) = text::running_line(l) {
                c.running.push(h);
            } else if let Some(w) = text::width_line(l) {
                c.widths.push(w);
            } else if l.starts_with("  BAD ") {
                c.bad = true;
            }
        }
        if nf(c.running.len()).partial_cmp(&running_n) != Some(Ordering::Equal) {
            return Err(format!(
                "count gate --status: {} running but {} lines",
                js::number_to_string(running_n),
                c.running.len()
            ));
        }
        Ok(c)
    }
}
