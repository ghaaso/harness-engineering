//! plan-gate: the port of `.claude/hooks/plan-gate.mjs`, run as `harness-hooks plan-gate` (unit
//! `l3-plan-gate`). Written from the JavaScript and its test file.
//! Oracle: `node crates/hooks/oracle/run.mjs plan-gate` (the hook's `plan-gate.test.mjs` run against this
//! program) and the recorded payloads of FM-01.hooks.
//!
//! Holds the build root to `research-tree/build/plan.json`. On PreToolUse of Agent, for a description
//! `"<kind>: <unit id> ..."` naming a planned unit, it refuses (exit 2, one line) when the kind or model differs from
//! the unit's row; something it needs is not done or still has a helper running; a helper for the same unit and role
//! runs; or its batch runs as many units as its width. A SendMessage that would resume an ended helper the gate
//! admitted is admitted like a start. PostToolUse, SubagentStart and SubagentStop only log
//! (`.claude/logs/plan-gate.jsonl`). Active only while plan.json exists. `--end <id> <why>` logs a dead helper.

mod json;
mod plan;
mod runs;
mod text;

#[cfg(test)]
mod tests;

use crate::shared::context::Context;
use crate::shared::js;
use crate::shared::outcome::Outcome;
use json::{J, Thrown};
use plan::{Pick, Plan, Root, Slot, put};
use runs::Run;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};

/// A log line's fields after `t`, in order, each value as JSON text.
type Fields = Vec<(String, String)>;

/// Sets `key` to the JSON text `json` (in place when it is there, as an object spread does).
fn field(fields: &mut Fields, key: &str, json: String) {
    match fields.iter_mut().find(|(k, _)| k == key) {
        Some(f) => f.1 = json,
        None => fields.push((key.to_owned(), json)),
    }
}

/// `JSON.stringify(s.slice(0, units))`.
fn cut_json(s: &str, units: usize) -> String {
    let mut v = js::utf16(s);
    v.truncate(units);
    js::quote_utf16(&v)
}

fn opt_str(s: Option<&str>) -> String {
    s.map_or_else(|| "null".to_owned(), js::quote)
}

/// The files the gate reads and writes, under the clone.
#[derive(Debug)]
struct Files {
    root: PathBuf,
    plan: PathBuf,
    state: PathBuf,
    logs: PathBuf,
    log: PathBuf,
    lock: PathBuf,
}

impl Files {
    fn new(root: &Path) -> Self {
        let build = root.join("research-tree").join("build");
        let logs = root.join(".claude").join("logs");
        Self {
            root: root.to_path_buf(),
            plan: build.join("plan.json"),
            state: build.join("STATE.md"),
            log: logs.join("plan-gate.jsonl"),
            lock: logs.join("plan-gate.lock"),
            logs,
        }
    }

    /// `refuse(o, text)`: the line `{ ev: 'deny', ...rec, ...o, why }` and exit 2 with the reason.
    fn refuse(&self, rec: &Fields, o: &Fields, why: String) -> Outcome {
        let mut f = vec![("ev".to_owned(), js::quote("deny"))];
        for (k, v) in rec.iter().chain(o) {
            field(&mut f, k, v.clone());
        }
        field(&mut f, "why", js::quote(&why));
        runs::log(&self.logs, &f);
        Outcome::Refuse(why)
    }
}

/// An exception the JavaScript does not catch: Node prints it and exits 1.
fn uncaught(e: &Thrown) -> Outcome {
    Outcome::Fail(format!("TypeError: {e}"))
}

/// The hook's work for one call: it reads its input, environment and clock itself, as the JavaScript hook does, and
/// gives the outcome `main` ends with.
#[must_use]
pub fn entry(ctx: &Context) -> Outcome {
    let files = Files::new(&ctx.clone);
    if ctx.args.first().is_some_and(|a| a == "--end") {
        return end(&files, ctx.args.get(1..).unwrap_or(&[]));
    }
    let mut bytes = Vec::new();
    if std::io::stdin().lock().read_to_end(&mut bytes).is_err() {
        return Outcome::Pass;
    }
    let Ok(j) = json::parse(&String::from_utf8_lossy(&bytes)) else {
        return Outcome::Pass;
    };
    if !matches!(j, J::Obj(_) | J::Arr(_)) || !files.plan.exists() {
        return Outcome::Pass;
    }
    let call = Call::new(&j);
    let ev = j.get("hook_event_name");
    if json::is(ev, "PostToolUse") {
        call.post(&files);
        return Outcome::Pass;
    }
    if json::is(ev, "SubagentStart") || json::is(ev, "SubagentStop") {
        let name = if json::is(ev, "SubagentStart") {
            "run"
        } else {
            "end"
        };
        call.subagent(&files, name);
        return Outcome::Pass;
    }
    if json::is(ev, "PreToolUse") && call.is_send {
        return send_gate(&call, &files);
    }
    if !json::is(ev, "PreToolUse") || !call.is_agent {
        return Outcome::Pass;
    }
    agent_start(&call, &files)
}

/// `--end <agent id or tool_use_id> <why>`: logs a helper as ended.
fn end(files: &Files, rest: &[String]) -> Outcome {
    let id = js::trim(rest.first().map_or("", String::as_str)).to_owned();
    let why_all = rest.get(1..).unwrap_or(&[]).join(" ");
    let why = js::trim(&why_all);
    if id.is_empty() || why.is_empty() {
        return Outcome::Fail(
            "usage: node .claude/hooks/plan-gate.mjs --end <agent id or tool_use_id> <why>"
                .to_owned(),
        );
    }
    let mut f = vec![("ev".to_owned(), js::quote("end"))];
    if id.starts_with("toolu_") {
        field(&mut f, "tu", js::quote(&id));
    } else {
        field(&mut f, "agent", js::quote(&text::norm_agent(&id)));
    }
    field(&mut f, "manual", "true".to_owned());
    field(&mut f, "why", cut_json(why, 200));
    match runs::append(&files.logs, &f) {
        Ok(()) => Outcome::Say(format!(
            "plan gate: {id} is logged as ended ({})\n",
            text::cut(why, 80)
        )),
        Err(e) => Outcome::Fail(format!(
            "plan gate: could not write {} ({})",
            files.log.display(),
            text::short(&e.to_string())
        )),
    }
}

/// What every branch reads from the call.
struct Call<'a> {
    j: &'a J,
    sess: Option<&'a str>,
    by: Option<String>,
    is_agent: bool,
    is_send: bool,
    ti: Option<&'a J>,
    tu: Option<&'a J>,
}

/// `normAgent(String(v))` for a true `v`, else `None`.
fn agent_text(v: Option<&J>) -> Option<String> {
    json::truthy(v).then(|| text::norm_agent(&json::text(v)))
}

impl<'a> Call<'a> {
    fn new(j: &'a J) -> Self {
        let tool_name = j.get("tool_name");
        let tool = if json::truthy(tool_name) {
            json::text(tool_name)
        } else {
            String::new()
        };
        Self {
            j,
            sess: j.get("session_id").and_then(J::as_str),
            by: agent_text(j.get("agent_id")),
            is_agent: tool == "Agent" || tool == "Task",
            is_send: tool == "SendMessage",
            ti: j
                .get("tool_input")
                .filter(|t| matches!(t, J::Obj(_) | J::Arr(_))),
            tu: json::or(j.get("tool_use_id"), None),
        }
    }

    fn sess_json(&self) -> String {
        self.sess
            .map_or_else(|| "null".to_owned(), |s| cut_json(s, 8))
    }

    /// `sess`, `by` and `tu`, the start of every record about this call.
    fn rec(&self) -> Fields {
        vec![
            ("sess".to_owned(), self.sess_json()),
            ("by".to_owned(), opt_str(self.by.as_deref())),
            (
                "tu".to_owned(),
                self.tu.map_or_else(|| "null".to_owned(), json::stringify),
            ),
        ]
    }

    /// A line `{ ev, sess, by, tu }`.
    fn head(&self, ev: &str) -> Fields {
        let mut f = vec![("ev".to_owned(), js::quote(ev))];
        f.extend(self.rec());
        f
    }

    /// `Object.keys(j)`.
    fn keys(&self) -> String {
        json::stringify_strs(&json::keys(self.j))
    }

    /// PostToolUse: the start of an Agent call, the resume of a SendMessage call; never blocks.
    fn post(&self, files: &Files) {
        let tr = self.j.get("tool_response");
        if self.is_agent {
            let mut f = self.head("start");
            field(&mut f, "agent", opt_str(agent_of(tr).as_deref()));
            let status = match tr {
                Some(t @ J::Obj(_)) => t.get("status").and_then(J::as_str),
                _ => None,
            };
            field(&mut f, "status", opt_str(status));
            let desc = json::nullish(json::get(self.ti, "description"), None);
            let desc = desc.map_or_else(String::new, |d| json::text(Some(d)));
            field(&mut f, "desc", cut_json(&desc, 48));
            field(&mut f, "keys", self.keys());
            let rkeys = match tr {
                Some(t @ J::Obj(_)) => json::stringify_strs(&json::keys(t)),
                other => js::quote(json::type_of(other)),
            };
            field(&mut f, "rkeys", rkeys);
            runs::log(&files.logs, &f);
        } else if self.is_send {
            let mut f = self.head("resume");
            field(&mut f, "to", opt_str(target(self.ti).as_deref()));
            field(&mut f, "agent", opt_str(revived_of(tr).as_deref()));
            let ok = match tr {
                Some(t @ J::Obj(_)) => matches!(t.get("success"), Some(J::Bool(true))).to_string(),
                _ => "null".to_owned(),
            };
            field(&mut f, "ok", ok);
            runs::log(&files.logs, &f);
        }
    }

    /// SubagentStart (a run) and SubagentStop (an end); never blocks.
    fn subagent(&self, files: &Files, ev: &str) {
        let mut f = vec![
            ("ev".to_owned(), js::quote(ev)),
            ("sess".to_owned(), self.sess_json()),
        ];
        let agent = agent_text(self.j.get("agent_id"));
        field(&mut f, "agent", opt_str(agent.as_deref()));
        let kind = json::nullish(self.j.get("agent_type"), None);
        field(
            &mut f,
            "type",
            kind.map_or_else(|| "null".to_owned(), json::stringify),
        );
        field(&mut f, "keys", self.keys());
        runs::log(&files.logs, &f);
    }
}

/// `JSON.stringify(tr ?? '')`, or `tr` itself when it is a string: the text the id patterns search.
fn response_text(tr: Option<&J>) -> String {
    match tr {
        Some(J::Str(s)) => s.clone(),
        None | Some(J::Null) => "\"\"".to_owned(),
        Some(other) => json::stringify(other),
    }
}

/// `agentOf(tr)`: `agentId` or `agent_id` of the result, else the first id the text names.
fn agent_of(tr: Option<&J>) -> Option<String> {
    if let Some(t @ (J::Obj(_) | J::Arr(_))) = tr {
        for k in ["agentId", "agent_id"] {
            if let Some(J::Str(s)) = t.get(k)
                && !s.is_empty()
            {
                return Some(text::norm_agent(s));
            }
        }
    }
    text::agent_id_in(&response_text(tr)).map(|a| text::norm_agent(&a))
}

/// `revivedOf(tr)`: the agent a SendMessage call revived, if any.
fn revived_of(tr: Option<&J>) -> Option<String> {
    if let Some(t @ J::Obj(_)) = tr {
        return ["revivedAgentId", "resumedAgentId"]
            .into_iter()
            .find_map(|k| t.get(k).and_then(J::as_str).filter(|s| !s.is_empty()))
            .map(text::norm_agent);
    }
    text::revived_id_in(&response_text(tr)).map(|a| text::norm_agent(&a))
}

/// `target(ti.to)`.
fn target(ti: Option<&J>) -> Option<String> {
    json::get(ti, "to")
        .and_then(J::as_str)
        .and_then(text::target)
}

/// The row being decided, with the texts its refusals use.
struct Gate<'p> {
    plan: &'p Plan,
    row: &'p J,
    what: String,
    says: String,
    root: Root,
    files: &'p Files,
}

/// One thing a start waits for that still has a helper running.
struct Busy {
    text: String,
    reference: String,
}

/// `${u.id}|${u.role}`.
fn unit_key(u: &J) -> String {
    format!("{}|{}", json::text(u.get("id")), json::text(u.get("role")))
}

/// A unit, or `the review of <unit>` for a review.
fn label(u: &J) -> String {
    if json::is(u.get("role"), "refute") {
        format!("the review of {}", json::text(u.get("id")))
    } else {
        json::text(u.get("id"))
    }
}

impl Gate<'_> {
    /// `done(u)`, memoised.
    fn done(&self, u: &J, memo: &mut HashMap<String, bool>) -> Result<bool, Thrown> {
        let k = unit_key(u);
        if let Some(d) = memo.get(&k) {
            return Ok(*d);
        }
        let d = match u.get("done").filter(|d| json::truthy(Some(d))) {
            Some(spec) => self.root.check(spec, u.get("id"))?,
            None => true,
        };
        memo.insert(k, d);
        Ok(d)
    }

    /// `notDone()`: every reason the start must wait by files and branches.
    fn not_done(&self) -> Result<Vec<String>, Thrown> {
        let row = self.row;
        let mut memo = HashMap::new();
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for d in json::items(row.get("deps"), "row.deps")? {
            let u = self.plan.unit_row(Some(&d)).ok_or_else(|| {
                Thrown(format!(
                    "dependency {} of {} is not in plan.json",
                    json::text(Some(&d)),
                    json::text(row.get("id"))
                ))
            })?;
            if !self.done(u, &mut memo)? && seen.insert(unit_key(u)) {
                out.push(format!(
                    "{} ({})",
                    json::text(u.get("id")),
                    plan::done_text(u)
                ));
            }
        }
        if let Some(n) = row.get("needs").filter(|n| json::truthy(Some(n)))
            && !self.root.check(n, row.get("id"))?
            && seen.insert("needs".to_owned())
        {
            let file = n.get("file").filter(|f| json::truthy(Some(f)));
            let shown = file.map_or_else(|| json::stringify(n), |f| json::text(Some(f)));
            out.push(format!(
                "{}'s builder result ({shown})",
                json::text(row.get("id"))
            ));
        }
        let batch = self.plan.batch_of(row.get("batch"))?;
        for b in json::items(batch.get("after"), "batchOf(row.batch).after")? {
            self.plan.batch_of(Some(&b))?;
            for u in &self.plan.units {
                if json::strict_eq(u.get("batch"), Some(&b))
                    && json::truthy(u.get("done"))
                    && !self.done(u, &mut memo)?
                    && seen.insert(unit_key(u))
                {
                    out.push(format!(
                        "{} of batch {} ({})",
                        label(u),
                        json::text(Some(&b)),
                        plan::done_text(u)
                    ));
                }
            }
        }
        Ok(out)
    }

    /// `stillRunning(runs)`: what it needs that still has a helper running.
    fn still_running(&self, list: &[Run]) -> Result<Vec<Busy>, Thrown> {
        let row = self.row;
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let mut add = |u: &J, label: String| {
            let k = unit_key(u);
            if seen.contains(&k) {
                return;
            }
            let Some(r) = list.iter().find(|x| {
                json::strict_eq(x.unit.as_ref(), u.get("id"))
                    && json::strict_eq(x.role.as_ref(), u.get("role"))
            }) else {
                return;
            };
            seen.insert(k);
            out.push(Busy {
                text: format!("{label} (a helper for it still runs: {})", runs::run_ref(r)),
                reference: runs::ref_of(r),
            });
        };
        for d in json::items(row.get("deps"), "row.deps")? {
            if let Some(u) = self.plan.unit_row(Some(&d)) {
                add(u, json::text(u.get("id")));
            }
        }
        if json::truthy(row.get("needs"))
            && let Some(u) = self.plan.unit_row(row.get("id"))
        {
            add(u, format!("{}'s builder", json::text(row.get("id"))));
        }
        let batch = self.plan.batch_of(row.get("batch"))?;
        for b in json::items(batch.get("after"), "batchOf(row.batch).after")? {
            for u in &self.plan.units {
                if json::strict_eq(u.get("batch"), Some(&b)) {
                    add(u, format!("{} of batch {}", label(u), json::text(Some(&b))));
                }
            }
        }
        Ok(out)
    }

    /// `waitText(list)`.
    fn wait_text(&self, list: &[String]) -> String {
        let mut shown = list.iter().take(3).cloned().collect::<Vec<_>>().join("; ");
        if list.len() > 3 {
            shown.push_str(&format!("; and {} more", list.len().saturating_sub(3)));
        }
        format!(
            "plan gate: {} (batch {}) waits for {shown}; {}. Retry after the next helper's finish notice, not by polling.",
            self.what,
            json::text(self.row.get("batch")),
            self.says
        )
    }

    /// `slotText(sl, resume)`.
    fn slot_text(&self, sl: &Slot<'_>, resume: bool) -> String {
        match sl {
            Slot::Same(r) => {
                let age = js::round((runs::now() - r.since) / 60000.0).max(0.0);
                let since = if r.again {
                    "running again since"
                } else {
                    "allowed"
                };
                let next = if resume {
                    "this one resumes"
                } else {
                    "a successor starts"
                };
                format!(
                    "a helper for {} is still running ({}, {since} {} min ago); one per unit and role, and {next} once it has ended (its finish notice). If it died without ending (an app restart): node .claude/hooks/plan-gate.mjs --end {} \"<why>\".",
                    self.what,
                    runs::run_ref(r),
                    js::number_to_string(age),
                    runs::ref_of(r)
                )
            }
            Slot::Full { b, w, busy } => {
                let units: Vec<String> = busy.iter().map(|r| json::text(r.unit.as_ref())).collect();
                let id = json::text(b.get("id"));
                let next = if resume {
                    "it resumes".to_owned()
                } else {
                    format!("{} starts", json::text(self.row.get("id")))
                };
                format!(
                    "batch {id} already runs {} of its width {} ({}; {}); {next} when one of them returns. A width changes only by a line \"width {id} <n>: <measurement>\" in research-tree/build/STATE.md.",
                    busy.len(),
                    js::number_to_string(w.n),
                    units.join(", "),
                    w.note
                )
            }
        }
    }
}

/// `(plan && plan.gate) || {}`, as the value, or `None` for `{}`.
fn gate_of(plan: Option<&Plan>) -> Option<&J> {
    plan.and_then(Plan::gate).filter(|g| json::truthy(Some(g)))
}

/// The log fields `unit` and `role` of a row.
fn unit_role(row: &J) -> Fields {
    let mut f = Fields::new();
    put(&mut f, "unit", row.get("id"));
    put(&mut f, "role", row.get("role"));
    f
}

/// The waits as a log field (at most 12).
fn waits_field(f: &mut Fields, list: &[String]) {
    let shown: Vec<String> = list.iter().take(12).cloned().collect();
    field(f, "waits", json::stringify_strs(&shown));
}

/// PreToolUse on Agent when plan.json cannot be read: a start naming a planned id is refused, others pass.
fn unreadable(files: &Files, rec: &Fields, parts: &[String], e: &Thrown) -> Outcome {
    let ids = std::fs::read(&files.plan)
        .ok()
        .and_then(|b| text::ids_from_text(&String::from_utf8_lossy(&b)));
    let named = parts.iter().find(|p| {
        ids.as_ref()
            .map_or_else(|| text::is_id_form(p), |s| s.contains(*p))
    });
    let Some(n) = named else {
        return Outcome::Pass;
    };
    files.refuse(
        rec,
        &vec![("unit".to_owned(), js::quote(n))],
        format!(
            "plan gate: research-tree/build/plan.json exists but cannot be read ({}), so the start of planned unit {n} waits until it is fixed; helpers naming no planned unit pass.",
            text::short(&e.0)
        ),
    )
}

/// PreToolUse on Agent: the start of a helper.
fn agent_start(call: &Call<'_>, files: &Files) -> Outcome {
    let desc = json::nullish(json::get(call.ti, "description"), None);
    let desc = desc.map_or_else(String::new, |d| json::text(Some(d)));
    let Some((kind, raw)) = text::split_desc(js::trim(&desc)) else {
        return Outcome::Pass;
    };
    let token = text::trim_token(&raw).to_owned();
    let parts = text::parts(&token);
    let model = json::get(call.ti, "model")
        .and_then(J::as_str)
        .and_then(text::family);
    let mut rec = call.rec();
    field(&mut rec, "kind", js::quote(&kind));
    field(&mut rec, "model", opt_str(model.as_deref()));
    field(&mut rec, "token", cut_json(&token, 40));

    let mut plan = match plan::read_plan(&files.plan) {
        Ok(p) => p,
        Err(e) => return unreadable(files, &rec, &parts, &e),
    };
    if let Err(e) = plan.index() {
        return uncaught(&e);
    }
    let plan = plan;
    let ids: Vec<J> = parts.iter().map(|p| plan.resolve(p)).collect();
    if !ids.iter().any(|p| plan.has(Some(p))) {
        let near = parts
            .iter()
            .find_map(|p| plan.lower(&p.to_lowercase()).map(|id| (p, id)));
        if let Some((p, id)) = near {
            let mut f = vec![("ev".to_owned(), js::quote("near"))];
            f.extend(rec.iter().cloned());
            let note = format!(
                "\"{p}\" differs in case from planned unit {}; left to the tier hook",
                json::text(id)
            );
            field(&mut f, "note", js::quote(&note));
            runs::log(&files.logs, &f);
        }
        return Outcome::Pass;
    }
    let row = match plan.pick_row(&kind, &token, parts.len(), &ids) {
        Ok(Pick::Row(r)) => r,
        Ok(Pick::Refuse(o, why)) => return files.refuse(&rec, &o, why),
        Err(e) => {
            let mut o = Fields::new();
            put(&mut o, "unit", ids.first());
            let why = format!(
                "plan gate: could not check the start of planned unit {} ({}); it waits until the gate or plan.json is fixed.",
                json::text(ids.first()),
                text::short(&e.0)
            );
            return files.refuse(&rec, &o, why);
        }
    };
    let says = format!(
        "the plan: \"{}: {} ...\" on {}, batch {}",
        json::text(row.get("kind")),
        json::text(row.get("id")),
        json::text(row.get("model")),
        json::text(row.get("batch"))
    );
    let what = match plan::what_of(row) {
        Ok(w) => w,
        Err(e) => return uncaught(&e),
    };
    let model_same = match &model {
        Some(m) => json::is(row.get("model"), m),
        None => matches!(row.get("model"), Some(J::Null)),
    };
    if !json::is(row.get("kind"), &kind) || !model_same {
        let why = format!(
            "plan gate: {what} is not started as {kind} on {}; {says}.",
            model.as_deref().unwrap_or("no model")
        );
        return files.refuse(&rec, &unit_role(row), why);
    }
    let root = Root {
        dir: files.root.clone(),
    };
    let gate = Gate {
        plan: &plan,
        row,
        what,
        says,
        root,
        files,
    };
    match gate.not_done() {
        Err(e) => {
            let why = format!(
                "plan gate: could not check what {} depends on ({}); it waits until that is fixed.",
                gate.what,
                text::short(&e.0)
            );
            return files.refuse(&rec, &unit_role(row), why);
        }
        Ok(waits) if !waits.is_empty() => {
            let mut o = unit_role(row);
            waits_field(&mut o, &waits);
            return files.refuse(&rec, &o, gate.wait_text(&waits));
        }
        Ok(_) => {}
    }
    let mut busy_waits: Option<Vec<String>> = None;
    let why = if runs::lock(&files.logs, &files.lock) {
        let decided = admit(&gate, &rec, &mut busy_waits);
        runs::unlock(&files.lock);
        decided.unwrap_or_else(|e| {
            Some(format!(
                "plan gate: could not count the running helpers for {} ({}); it waits until that is fixed.",
                gate.what,
                text::short(&e.0)
            ))
        })
    } else {
        Some(format!(
            "plan gate: the start of {} could not take the gate's lock (.claude/logs/plan-gate.lock) within {} s; retry after the next notice.",
            gate.what,
            runs::LOCK_WAIT_MS / 1000
        ))
    };
    let Some(why) = why else {
        return Outcome::Pass;
    };
    let mut o = unit_role(row);
    if let Some(w) = &busy_waits {
        waits_field(&mut o, w);
    }
    files.refuse(&rec, &o, why)
}

/// The helpers running now, from a fresh read of the log.
fn runs_now(files: &Files, plan: Option<&Plan>) -> Result<Vec<Run>, Thrown> {
    let s = runs::scan(&files.log)?;
    Ok(runs::running(runs::now(), &s, gate_of(plan)))
}

/// Under the lock: what it needs that still has a helper running, then the same unit, then the width; the allow
/// line when the start passes. `Ok(Some(why))` refuses.
fn admit(
    gate: &Gate<'_>,
    rec: &Fields,
    busy_waits: &mut Option<Vec<String>>,
) -> Result<Option<String>, Thrown> {
    let list = if gate.plan.counting() {
        runs_now(gate.files, Some(gate.plan))?
    } else {
        Vec::new()
    };
    let busy = gate.still_running(&list)?;
    if let Some(first) = busy.first() {
        let texts: Vec<String> = busy.iter().map(|b| b.text.clone()).collect();
        let why = format!(
            "{} If one died without ending (an app restart): node .claude/hooks/plan-gate.mjs --end {} \"<why>\".",
            gate.wait_text(&texts),
            first.reference
        );
        *busy_waits = Some(texts);
        return Ok(Some(why));
    }
    if let Some(sl) = plan::slots(gate.plan, &list, gate.row, &gate.files.state)? {
        return Ok(Some(format!("plan gate: {}", gate.slot_text(&sl, false))));
    }
    let mut f = vec![("ev".to_owned(), js::quote("allow"))];
    f.extend(rec.iter().cloned());
    put(&mut f, "unit", gate.row.get("id"));
    put(&mut f, "role", gate.row.get("role"));
    put(&mut f, "batch", gate.row.get("batch"));
    runs::append(&gate.files.logs, &f).map_err(|e| Thrown(e.to_string()))?;
    Ok(None)
}

/// PreToolUse on SendMessage to a helper the gate admitted: a message to a helper still running passes; to one
/// that has ended it resumes the helper, so it is admitted like a start.
fn send_gate(call: &Call<'_>, files: &Files) -> Outcome {
    let Some(to) = target(call.ti) else {
        return Outcome::Pass;
    };
    let Ok(s) = runs::scan(&files.log) else {
        return Outcome::Pass;
    };
    let own = runs::owners(&s);
    let Some(owner) = own.get(&json::str_key(&to)).copied() else {
        return Outcome::Pass;
    };
    let mut rec = call.rec();
    field(&mut rec, "to", cut_json(&to, 40));
    put(&mut rec, "unit", owner.get("unit"));
    put(&mut rec, "role", owner.get("role"));
    let unit = json::text(owner.get("unit"));
    let who = if json::is(owner.get("role"), "refute") {
        format!("agent {to} (the review of {unit})")
    } else {
        format!("agent {to} ({unit})")
    };
    let mut read = plan::read_plan(&files.plan);
    if let Ok(p) = &read
        && !p.counting()
    {
        return Outcome::Pass;
    }
    let text = if runs::lock(&files.logs, &files.lock) {
        let decided = resume(&mut read, owner, &to, &who, &rec, files);
        runs::unlock(&files.lock);
        decided.unwrap_or_else(|e| {
            Some(format!(
                "plan gate: could not check SendMessage to {who} ({}); it waits until the gate or plan.json is fixed.",
                text::short(&e.0)
            ))
        })
    } else {
        Some(format!(
            "plan gate: SendMessage to {who} could not take the gate's lock (.claude/logs/plan-gate.lock) within {} s; retry after the next notice.",
            runs::LOCK_WAIT_MS / 1000
        ))
    };
    match text {
        Some(t) => files.refuse(&rec, &Fields::new(), t),
        None => Outcome::Pass,
    }
}

/// Under the lock: a SendMessage that would resume an ended helper, refused while another helper for its unit and
/// role runs or its batch is full, else logged as an allow naming the agent. `Ok(Some(why))` refuses.
fn resume(
    read: &mut Result<Plan, Thrown>,
    owner: &J,
    to: &str,
    who: &str,
    rec: &Fields,
    files: &Files,
) -> Result<Option<String>, Thrown> {
    let list = runs_now(files, read.as_ref().ok())?;
    let to_value = J::Str(to.to_owned());
    if list
        .iter()
        .any(|r| json::strict_eq(r.agent.as_ref(), Some(&to_value)))
    {
        return Ok(None);
    }
    let plan = match read {
        Ok(p) => p,
        Err(e) => {
            return Ok(Some(format!(
                "plan gate: SendMessage to {who} would resume it, and research-tree/build/plan.json exists but cannot be read ({}); it waits until that is fixed.",
                text::short(&e.0)
            )));
        }
    };
    plan.index()?;
    let plan: &Plan = plan;
    let row = plan
        .rows(owner.get("unit"))
        .into_iter()
        .find(|u| json::strict_eq(u.get("role"), owner.get("role")))
        .ok_or_else(|| {
            Thrown(format!(
                "{} ({}) is not in plan.json",
                json::text(owner.get("unit")),
                json::text(owner.get("role"))
            ))
        })?;
    let what = plan::what_of(row)?;
    let root = Root {
        dir: files.root.clone(),
    };
    let gate = Gate {
        plan,
        row,
        what,
        says: String::new(),
        root,
        files,
    };
    if let Some(sl) = plan::slots(plan, &list, row, &files.state)? {
        return Ok(Some(format!(
            "plan gate: SendMessage to {who} would resume it, which counts as a start: {}",
            gate.slot_text(&sl, true)
        )));
    }
    let mut f = vec![
        ("ev".to_owned(), js::quote("allow")),
        ("cont".to_owned(), "true".to_owned()),
        ("agent".to_owned(), js::quote(to)),
    ];
    f.extend(rec.iter().cloned());
    put(&mut f, "unit", row.get("id"));
    put(&mut f, "role", row.get("role"));
    put(&mut f, "batch", row.get("batch"));
    runs::append(&files.logs, &f).map_err(|e| Thrown(e.to_string()))?;
    Ok(None)
}
