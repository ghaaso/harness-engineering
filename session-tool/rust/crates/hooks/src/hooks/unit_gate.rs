//! unit-gate: the port of `.claude/hooks/unit-gate.mjs`, run as `harness-hooks unit-gate` (unit `l3-port-unit-gate`;
//! owner ruling r58-0038). Written from the JavaScript and its test file; the unit tests' expected values are the
//! JavaScript hook's own outputs on the same inputs (`unit_gate/oracle-gen.mjs` prints them). Oracle: C-051 and
//! FM-01.hooks.
//!
//! Rules U1, U2, U3, U4 and U6 of `research-tree/build/RUST-RUN.md` section 4: what holds the Rust move's builders to
//! the plan's units and copies. Acts only while `research-tree/build/rust-plan/` exists, and only on the session that
//! `research-tree/build/RUST-TOP-STATE.md` names on its `Session <first 8 characters>` line (and on its helpers, whose
//! input carries the same `session_id`). Refused with one line on standard error and exit 2:
//!
//! - U1 (`PreToolUse` Agent, Task): a builder (`<kind>: Rust <unit>` with a row) whose kind or model differs from its
//!   row; a need not landed (`.harness/landings.jsonl`, or a hand-back for a piece that is not of phase B); a second
//!   helper for the unit; for a phase B row a prompt without its copy as `Deliverable:`, its skill files and no
//!   other, or its limit; a building `<kind>: Rust <unit>` with no row.
//! - U2 (same tools): a start that is not a builder, of a kind that may write, whose prompt names the Rust workspace
//!   or the copies folder.
//! - U3 (Write, Edit, `MultiEdit`, `NotebookEdit`) by a phase B builder or a helper below it: a path outside its copy,
//!   build folder, ready file and hand-back ([`shell`] is U4).
//! - U4 (Bash, `PowerShell`): git moving the landing branch other than through kit-unit land.
//! - U6 (`SendMessage`, Agent with `resume`): to a helper of this session that has finished.
//!
//! `PostToolUse` on Agent and Task logs the start's agent id with its unit (the map U3 falls back on). An internal
//! error lets the call through and is logged. Log: `<clone>/.claude/logs/unit-gate.jsonl`. Git is run as the
//! JavaScript runs it; node is not (FM-09). Known difference: where the JavaScript names a `JSON.parse` error (a row
//! that cannot be read), the text is not V8's.

mod files;
mod shell;
#[cfg(test)]
mod tests;
mod text;

use crate::shared::context::Context;
use crate::shared::input::{self, Input};
use crate::shared::js;
use crate::shared::log::{self, Record};
use crate::shared::outcome::Outcome;
use crate::shared::paths;
use files::{PENDING_MS, abs_of, inside, low_path, phase_b, row_of};
use serde_json::Value;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use text::{Builder, builder_of, cut, family, norm_agent, number, short, str_nullish, str_or};

/// The Rust workspace, relative to the root.
const RUST_WS: &str = "docs/program/monitor/round9/rust";
/// Kinds that do not write (tier-routes.json): a start of these may name the Rust folders without being a unit.
const READ_KINDS: [&str; 7] = [
    "locate", "extract", "read", "collect", "run", "analyse", "refute",
];
/// Kinds that build.
const BUILD_KINDS: [&str; 2] = ["build", "build-invariant"];
/// The file tools.
const WRITE_TOOLS: [&str; 4] = ["Write", "Edit", "MultiEdit", "NotebookEdit"];

/// The hook's work for one call: reads the call on standard input.
#[must_use]
pub fn entry(ctx: &Context) -> Outcome {
    let mut bytes = Vec::new();
    if std::io::stdin().lock().read_to_end(&mut bytes).is_err() {
        return Outcome::Pass;
    }
    Gate::from_ctx(ctx).outcome(&bytes)
}

/// What the gate reads besides its input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gate {
    /// The repository: the folder two above the JavaScript hook (the clone).
    root: PathBuf,
    /// The process's current folder (for a relative `cwd` in the input).
    cwd: PathBuf,
}

/// The fields of the input every log line carries (`rec`).
struct Call {
    sess: String,
    by: Option<String>,
    tu: Option<String>,
    tool: String,
}

impl Call {
    fn of(j: &Value) -> Self {
        let sess = j
            .get("session_id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let by = j
            .get("agent_id")
            .filter(|a| js::truthy(a))
            .map(|a| norm_agent(&js::to_string(a)));
        let tu = j
            .get("tool_use_id")
            .and_then(Value::as_str)
            .map(str::to_owned);
        Self {
            sess,
            by,
            tu,
            tool: str_or(j.get("tool_name")),
        }
    }

    /// `{ t: Date.now(), ev, ...rec }`.
    fn line(&self, ev: &str) -> Record {
        Record::new()
            .int("t", js::now_ms())
            .str("ev", ev)
            .cut("sess", &self.sess, 8)
            .opt_str("by", self.by.as_deref())
            .opt_str("tu", self.tu.as_deref())
            .str("tool", &self.tool)
    }
}

impl Gate {
    /// The gate of a running program: the root is the clone.
    #[must_use]
    pub fn from_ctx(ctx: &Context) -> Self {
        Self {
            root: ctx.clone.clone(),
            cwd: ctx.cwd.clone(),
        }
    }

    fn plan_dir(&self) -> PathBuf {
        self.root
            .join("research-tree")
            .join("build")
            .join("rust-plan")
    }

    fn handback(&self) -> PathBuf {
        self.root
            .join("research-tree")
            .join("build")
            .join("rust-handback")
    }

    fn logdir(&self) -> PathBuf {
        self.root.join(".claude").join("logs")
    }

    fn log_file(&self) -> PathBuf {
        self.logdir().join("unit-gate.jsonl")
    }

    /// `log(o)`: never fails.
    fn log(&self, r: &Record) {
        log::append(&self.logdir(), "unit-gate.jsonl", r);
    }

    /// `append(o)`: its error is the hook's.
    fn append(&self, r: &Record) -> Result<(), String> {
        let line = format!("{}\n", r.to_json());
        std::fs::create_dir_all(self.logdir())
            .and_then(|()| {
                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(self.log_file())
                    .and_then(|mut f| f.write_all(line.as_bytes()))
            })
            .map_err(|e| e.to_string())
    }

    /// `topSession()`: the first 8 characters RUST-TOP-STATE.md names, `None` without the file.
    fn top_session(&self) -> Result<Option<String>, String> {
        let p = self
            .root
            .join("research-tree")
            .join("build")
            .join("RUST-TOP-STATE.md");
        if !p.exists() {
            return Ok(None);
        }
        let b = std::fs::read(&p).map_err(|e| e.to_string())?;
        Ok(text::top_session(&String::from_utf8_lossy(&b)))
    }

    /// The folder relative paths of the call are read against: the input's `cwd`, else the root.
    fn call_cwd(&self, j: &Value) -> PathBuf {
        match j
            .get("cwd")
            .and_then(Value::as_str)
            .filter(|c| !c.is_empty())
        {
            Some(c) => paths::resolve(&self.cwd, &[c]),
            None => self.root.clone(),
        }
    }

    /// How the hook ends on the raw input.
    #[must_use]
    pub fn outcome(&self, bytes: &[u8]) -> Outcome {
        let raw = String::from_utf8_lossy(bytes);
        let Input::Json(j) = input::parse(bytes) else {
            return Outcome::Pass;
        };
        if !(j.is_object() || j.is_array()) || !self.plan_dir().exists() {
            return Outcome::Pass;
        }
        let call = Call::of(&j);
        let top = match self.top_session() {
            Ok(t) => t,
            Err(e) => {
                self.log(
                    &call
                        .line("error")
                        .str("why", &format!("RUST-TOP-STATE.md: {}", short(&e))),
                );
                return Outcome::Pass;
            }
        };
        if !top.is_some_and(|t| call.sess.starts_with(&t)) {
            return Outcome::Pass;
        }
        match self.decide(&j, &call, &raw) {
            Ok(None) => Outcome::Pass,
            Ok(Some(why)) => {
                self.log(&call.line("deny").str("why", &why));
                Outcome::Refuse(why)
            }
            Err(e) => {
                self.log(
                    &call
                        .line("error")
                        .str("why", &format!("internal: {}", short(&e))),
                );
                Outcome::Pass
            }
        }
    }

    /// The rules for one call: `Ok(Some(why))` refuses it, `Err` is the JavaScript's throw.
    fn decide(&self, j: &Value, call: &Call, raw: &str) -> Result<Option<String>, String> {
        let ev = str_or(j.get("hook_event_name"));
        let tool = call.tool.as_str();
        let empty = Value::Object(serde_json::Map::new());
        let ti = j
            .get("tool_input")
            .filter(|v| v.is_object() || v.is_array())
            .unwrap_or(&empty);
        let is_agent = tool == "Agent" || tool == "Task";
        if ev == "PostToolUse" && is_agent {
            let unit = builder_of(&str_or(ti.get("description"))).map(|b| b.unit);
            self.log(
                &call
                    .line("start")
                    .opt_str(
                        "agent",
                        text::agent_of(j.get("tool_response"), raw).as_deref(),
                    )
                    .opt_str("unit", unit.as_deref()),
            );
            return Ok(None);
        }
        if ev != "PreToolUse" {
            return Ok(None);
        }
        if is_agent {
            if let Some(r) = ti.get("resume").filter(|r| js::truthy(r))
                && let Some(why) = self.revive_gate(j, &js::to_string(r))
            {
                return Ok(Some(why));
            }
            return self.start_gate(j, ti, call);
        }
        if tool == "SendMessage" {
            let to = ti.get("to").and_then(Value::as_str).unwrap_or("");
            return Ok(self.revive_gate(j, to));
        }
        if WRITE_TOOLS.contains(&tool) {
            return self.write_gate(j, ti, call);
        }
        if tool == "Bash" || tool == "PowerShell" {
            let command = str_nullish(ti.get("command"));
            return Ok(shell::shell_gate(&self.root, self.call_cwd(j), &command));
        }
        Ok(None)
    }

    /// U1 and U2: a start.
    fn start_gate(&self, j: &Value, ti: &Value, call: &Call) -> Result<Option<String>, String> {
        let desc_all = str_nullish(ti.get("description"));
        let desc = js::trim(&desc_all);
        let prompt = str_nullish(ti.get("prompt"));
        let b = builder_of(desc);
        let mut row = None;
        if let Some(b) = &b {
            match row_of(&self.plan_dir(), &b.unit) {
                Ok(r) => row = r,
                Err(e) => {
                    return Ok(Some(format!(
                        "unit gate (U1): the row of {u} cannot be read ({}); its builder waits until research-tree/build/rust-plan/{u}.json is fixed.",
                        short(&e),
                        u = b.unit
                    )));
                }
            }
        }
        let (Some(b), Some(row)) = (b.as_ref(), row) else {
            return Ok(self.not_a_unit(desc, b.as_ref(), &prompt));
        };
        if let Some(why) = self.row_faults(b, &row, ti)? {
            return Ok(Some(why));
        }
        if phase_b(Some(&row))
            && let Some(p) = self.prompt_faults(&row, &b.unit, &prompt)
        {
            return Ok(Some(format!(
                "unit gate (U1): the builder of {}: {p}",
                b.unit
            )));
        }
        self.second_helper(j, call, &b.unit)
    }

    /// A start with no row: U1 for a building `<kind>: Rust <unit>`, else U2.
    fn not_a_unit(&self, desc: &str, b: Option<&Builder>, prompt: &str) -> Option<String> {
        let k = text::kind_of(desc);
        let d60 = cut(desc, 60);
        if let Some(b) = b
            && k.as_deref().is_some_and(|k| BUILD_KINDS.contains(&k))
        {
            return Some(format!(
                "unit gate (U1): \"{d60}\" names Rust unit {u}, which has no row research-tree/build/rust-plan/{u}.json; a builder is a planned unit (RUST-RUN.md section 4).",
                u = b.unit
            ));
        }
        if k.as_deref().is_some_and(|k| READ_KINDS.contains(&k)) {
            return None;
        }
        let copies = files::kit(&self.root).copies;
        let ws = paths::resolve(&self.root, &[RUST_WS]);
        let hit = if text::names(prompt, &ws.to_string_lossy())
            || text::names_relative(prompt, RUST_WS)
        {
            RUST_WS.to_owned()
        } else if text::names(prompt, &copies.to_string_lossy()) {
            low_path(&copies)
        } else {
            return None;
        };
        Some(format!(
            "unit gate (U2): \"{d60}\" is not a planned unit (no \"<kind>: Rust <unit>\" with a row in research-tree/build/rust-plan/) and its prompt names {hit}; building in the Rust folders happens only inside a unit (RUST-RUN.md section 4)."
        ))
    }

    /// U1's kind, model and needs.
    fn row_faults(&self, b: &Builder, row: &Value, ti: &Value) -> Result<Option<String>, String> {
        let unit = &b.unit;
        let rk = str_or(row.get("kind")).to_lowercase();
        let rm = family(row.get("model"));
        let m = family(ti.get("model"));
        if rk != b.kind || rm != m {
            return Ok(Some(format!(
                "unit gate (U1): the builder of {unit} is started as {} on {}; its row says {} on {} (research-tree/build/rust-plan/{unit}.json).",
                b.kind,
                m.as_deref().unwrap_or("no model"),
                if rk.is_empty() { "no kind" } else { &rk },
                rm.as_deref().unwrap_or("no model"),
            )));
        }
        let needs: Vec<String> = row
            .get("needs")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(js::to_string).collect())
            .unwrap_or_default();
        if needs.is_empty() {
            return Ok(None);
        }
        let landed = files::landed(&self.root.join(".harness").join("landings.jsonl"))?;
        let plan = self.plan_dir();
        let mut missing: Vec<&str> = Vec::new();
        for n in &needs {
            if landed.contains(n) {
                continue;
            }
            let nr = row_of(&plan, n).ok().flatten();
            if !phase_b(nr.as_ref())
                && text::unit_ok(n)
                && self.handback().join(format!("{n}.md")).exists()
            {
                continue;
            }
            missing.push(n);
        }
        if missing.is_empty() {
            return Ok(None);
        }
        let not_landing = missing
            .iter()
            .any(|n| row_of(&plan, n).map_or(true, |r| !phase_b(r.as_ref())));
        Ok(Some(format!(
            "unit gate (U1): the builder of {unit} waits: {} {} not landed (.harness/landings.jsonl{}).",
            missing.join(", "),
            if missing.len() > 1 { "have" } else { "has" },
            if not_landing {
                ", or a hand-back in research-tree/build/rust-handback/ for a piece that does not land"
            } else {
                ""
            }
        )))
    }

    /// `promptFaults(row, unit, prompt)`: U1's checks of a phase B builder's prompt.
    fn prompt_faults(&self, row: &Value, unit: &str, prompt: &str) -> Option<String> {
        let copy = files::kit(&self.root).copies.join(unit);
        let copy_text = copy.to_string_lossy();
        let lines = text::lines(prompt);
        let named_copy = lines.iter().any(|l| {
            text::deliverable_at(l)
                .and_then(|k| l.get(k..))
                .is_some_and(|from| text::names(from, &copy_text))
        });
        if !named_copy {
            return Some(format!(
                "its prompt has no \"Deliverable:\" line naming its copy {}/ (RUST-RUN.md section 4, U1).",
                low_path(&copy)
            ));
        }
        let mut want: Vec<String> = Vec::new();
        for s in row
            .get("skills")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let s = js::to_string(s).to_uppercase();
            if !want.contains(&s) {
                want.push(s);
            }
        }
        let mut named: Vec<String> = text::skills_by_name(prompt)
            .into_iter()
            .map(String::from)
            .collect();
        for l in &lines {
            for k in text::skills_of_line(l) {
                let k = String::from(k);
                if !named.contains(&k) {
                    named.push(k);
                }
            }
        }
        let missing: Vec<&str> = want
            .iter()
            .filter(|k| !named.contains(k))
            .map(String::as_str)
            .collect();
        let extra: Vec<&str> = named
            .iter()
            .filter(|k| !want.contains(k))
            .map(String::as_str)
            .collect();
        if !missing.is_empty() || !extra.is_empty() {
            return Some(format!(
                "its prompt must name its row's skill files {} and no other{}{} (by file name, or a line \"Skills: R, M\").",
                if want.is_empty() {
                    "(none)".to_owned()
                } else {
                    want.join(", ")
                },
                if missing.is_empty() {
                    String::new()
                } else {
                    format!("; missing {}", missing.join(", "))
                },
                if extra.is_empty() {
                    String::new()
                } else {
                    format!("; not its own: {}", extra.join(", "))
                },
            ));
        }
        let lim = number(row.get("limit_M"));
        if !lim.is_finite() || lim <= 0.0 {
            return Some(format!(
                "its row has no limit_M (research-tree/build/rust-plan/{unit}.json)."
            ));
        }
        let ok = lines.iter().any(|l| {
            text::says_limit(l)
                && text::m_numbers(l)
                    .into_iter()
                    .any(|x| (x - lim).abs() < 0.051)
        });
        if !ok {
            let n = js::number_to_string(lim);
            return Some(format!(
                "its prompt has no limit line with its row's limit {n} M (e.g. \"token limit {n} M\")."
            ));
        }
        None
    }

    /// No second helper for the unit: running helpers, and starts admitted here that have not shown yet. Under a
    /// lock, so two starts in one message cannot both pass.
    fn second_helper(&self, j: &Value, call: &Call, unit: &str) -> Result<Option<String>, String> {
        let Some(d) = files::session_dir(j) else {
            self.log(
                &call
                    .line("error")
                    .str("unit", unit)
                    .str("why", "no transcript_path: second-helper check skipped"),
            );
            return Ok(None);
        };
        let lock = self.logdir().join("unit-gate.lock");
        if !files::lock(&self.logdir(), &lock) {
            self.log(
                &call
                    .line("error")
                    .str("unit", unit)
                    .str("why", "lock not taken in time: second-helper check skipped"),
            );
            return Ok(None);
        }
        let r = self.second_helper_locked(&d, call, unit);
        files::unlock(&lock);
        r
    }

    fn second_helper_locked(
        &self,
        d: &Path,
        call: &Call,
        unit: &str,
    ) -> Result<Option<String>, String> {
        let now = files::now();
        let (run, tus) = files::running(d, now)?;
        if let Some(twin) = run
            .iter()
            .find(|r| builder_of(&r.desc).is_some_and(|x| x.unit == unit))
        {
            return Ok(Some(format!(
                "unit gate (U1): a helper for {unit} runs already ({}, \"{}\"); one helper a unit, a repair starts after it has finished.",
                twin.id,
                cut(&twin.desc, 50)
            )));
        }
        let sess8 = cut(&call.sess, 8);
        let text = files::since(&self.log_file(), now - PENDING_MS, &files::log_time)?;
        let lines = files::log_lines(&text);
        let recent: Vec<&Value> = lines
            .iter()
            .filter(|o| {
                let t = number(o.get("t"));
                let t = if t.is_nan() { 0.0 } else { t };
                o.get("ev").and_then(Value::as_str) == Some("allow")
                    && o.get("unit").and_then(Value::as_str) == Some(unit)
                    && o.get("sess").and_then(Value::as_str) == Some(sess8.as_str())
                    && now - t <= PENDING_MS
                    && o.get("tu").is_some_and(js::truthy)
                    && !tus
                        .iter()
                        .any(|x| o.get("tu").is_some_and(|tu| files::same(tu, x)))
            })
            .collect();
        let refused = if recent.is_empty() {
            Vec::new()
        } else {
            files::refused_starts(d, &recent)?
        };
        let pend = recent.iter().find(|o| {
            !refused
                .iter()
                .any(|x| o.get("tu").is_some_and(|tu| files::same(tu, x)))
        });
        if let Some(p) = pend {
            let ago = js::to_fixed((now - number(p.get("t"))) / 1000.0, 0);
            return Ok(Some(format!(
                "unit gate (U1): a helper for {unit} was admitted {ago} s ago ({}) and has not shown yet; one helper a unit. Retry after its finish notice.",
                js::display(p.get("tu"))
            )));
        }
        self.append(&call.line("allow").str("unit", unit))?;
        Ok(None)
    }

    /// U6: a finished helper is not revived.
    fn revive_gate(&self, j: &Value, to0: &str) -> Option<String> {
        let to = norm_agent(text::strip_label(to0));
        if !text::agent_id_ok(&to) {
            return None;
        }
        let d = files::session_dir(j)?;
        let meta = d.join(format!("agent-{to}.meta.json"));
        if !meta.exists() {
            return None;
        }
        let m = files::read_meta(&d, &to);
        if !js::truthy(&m) || m.get("finished") != Some(&Value::Bool(true)) {
            return None;
        }
        let mm = files::mtime(&meta);
        let tm = files::mtime(&d.join(format!("agent-{to}.jsonl")));
        if let (Some(tm), Some(mm)) = (tm, mm)
            && tm > mm + files::REVIVED_MS
        {
            return None;
        }
        Some(format!(
            "unit gate (U6): helper {to} (\"{}\") has finished; a finished helper is not revived, a repair is a fresh helper (RUST-RUN.md section 4).",
            cut(&str_or(m.get("description")), 50)
        ))
    }

    /// `unitOfAgent(d, agent)`: the phase B unit a helper works for, from its metas, else this gate's start lines.
    fn unit_of_agent(&self, d: Option<&Path>, agent: &str) -> Result<Option<String>, String> {
        let plan = self.plan_dir();
        let mut cur = Some(agent.to_owned());
        for _ in 0..12 {
            let Some(c) = cur.take().filter(|c| !c.is_empty()) else {
                break;
            };
            let m = d.map_or(Value::Null, |d| files::read_meta(d, &c));
            if !js::truthy(&m) {
                break;
            }
            if let Some(b) = builder_of(&str_or(m.get("description")))
                && let Some(r) = row_of(&plan, &b.unit)?
            {
                return Ok(phase_b(Some(&r)).then_some(b.unit));
            }
            cur = m
                .get("parentAgentId")
                .filter(|p| js::truthy(p))
                .map(|p| norm_agent(&js::to_string(p)));
        }
        let all = files::since(&self.log_file(), 0.0, &|_| None)?;
        let mut unit = None;
        for o in files::log_lines(&all) {
            if o.get("ev").and_then(Value::as_str) == Some("start")
                && o.get("agent").and_then(Value::as_str) == Some(agent)
                && let Some(u) = o.get("unit").filter(|u| js::truthy(u))
            {
                unit = Some(js::to_string(u));
            }
        }
        if let Some(u) = unit
            && row_of(&plan, &u)?.is_some_and(|r| phase_b(Some(&r)))
        {
            return Ok(Some(u));
        }
        Ok(None)
    }

    /// U3: a unit's helper writes only in its copy, build folder, ready file and hand-back.
    fn write_gate(&self, j: &Value, ti: &Value, call: &Call) -> Result<Option<String>, String> {
        let Some(by) = call.by.as_deref() else {
            return Ok(None);
        };
        let d = files::session_dir(j);
        let Some(unit) = self.unit_of_agent(d.as_deref(), by)? else {
            return Ok(None);
        };
        let p = ["file_path", "notebook_path"]
            .into_iter()
            .filter_map(|k| ti.get(k))
            .find(|v| js::truthy(v))
            .or_else(|| ti.get("path"));
        let Some(p) = p
            .and_then(Value::as_str)
            .filter(|p| !js::trim(p).is_empty())
        else {
            return Ok(None);
        };
        let abs = abs_of(p, &self.call_cwd(j));
        let copies = files::kit(&self.root).copies;
        let copy = copies.join(&unit);
        let build = copies
            .parent()
            .unwrap_or(&copies)
            .join(format!("target-{unit}"));
        let hb = self.handback().join(format!("{unit}.md"));
        let ready = copies.join("_ready").join(&unit);
        let a = low_path(&abs);
        if inside(&abs, &copy)
            || inside(&abs, &build)
            || a == low_path(&hb)
            || a == low_path(&ready)
        {
            return Ok(None);
        }
        Ok(Some(format!(
            "unit gate (U3): the helper of unit {unit} writes only in its copy {}/, its build folder {}/, its ready file {} and its hand-back {}; not {a}.",
            low_path(&copy),
            low_path(&build),
            low_path(&ready),
            low_path(&hb)
        )))
    }
}
