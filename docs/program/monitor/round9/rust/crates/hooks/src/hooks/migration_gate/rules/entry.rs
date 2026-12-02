//! The hook's entry and command line (`.claude/hooks/migration-gate.mjs` lines 501 to 588): `--gate [--level n]`,
//! `--context`, and the hook on one call (SubagentStart and SessionStart give the context; PostToolUse counts cargo
//! errors; PreToolUse decides starts, file tools and shell calls, and gives the context at a migration caller's first
//! gated call). Every log line is written as the JavaScript writes it to `.claude/logs/migration-gate.jsonl` (R-036).

use super::super::{Decision, shell};
use super::{
    Caller, Gate, caller_of, context, file_decision, start_decision, str_nullish, str_or_empty,
    text,
};
use crate::shared::context::Context;
use crate::shared::input::{self, Input};
use crate::shared::js;
use crate::shared::log::{self, Record};
use crate::shared::outcome::Outcome;
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};

const LOG: &str = "migration-gate.jsonl";

/// `JSON.stringify(v)` (an object's keys as `serde_json` keeps them).
fn stringify(v: &Value) -> String {
    match v {
        Value::Null => "null".to_owned(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.as_f64().map_or_else(
            || n.to_string(),
            |x| {
                if x.is_finite() {
                    js::number_to_string(x)
                } else {
                    "null".to_owned()
                }
            },
        ),
        Value::String(s) => js::quote(s),
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(stringify).collect::<Vec<_>>().join(",")
        ),
        Value::Object(m) => format!(
            "{{{}}}",
            m.iter()
                .map(|(k, x)| format!("{}:{}", js::quote(k), stringify(x)))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

/// A caller's state (`stateOf`): its keys in the order of the file.
type State = Vec<(String, Value)>;

fn state_path(gate: &Gate, key: &str) -> PathBuf {
    gate.state_dir().join(format!("caller-{key}.json"))
}

/// The JavaScript's `stateOf(key)`.
fn state_of(gate: &Gate, key: &str) -> State {
    let body = context::read(&state_path(gate, key));
    let Some(Value::Object(m)) = input::parse_text(&body) else {
        return Vec::new();
    };
    js::object_keys(&body, &[])
        .unwrap_or_default()
        .into_iter()
        .filter_map(|k| m.get(&k).cloned().map(|v| (k, v)))
        .collect()
}

/// `{ ...st, key: value }`.
fn set(st: &mut State, key: &str, value: Value) {
    match st.iter_mut().find(|(k, _)| k == key) {
        Some(slot) => slot.1 = value,
        None => st.push((key.to_owned(), value)),
    }
}

fn get<'a>(st: &'a State, key: &str) -> Option<&'a Value> {
    st.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

/// Writes `text` to `p`, making its folder; errors are ignored (the JavaScript's `try { ... } catch {}`).
fn write_file(p: &Path, text: &str) {
    let dir = p.parent().map(Path::to_path_buf).unwrap_or_default();
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(p, text))
        .unwrap_or_default();
}

/// The JavaScript's `saveState(key, s)`.
fn save_state(gate: &Gate, key: &str, st: &State) {
    let body = st
        .iter()
        .map(|(k, v)| format!("{}:{}", js::quote(k), stringify(v)))
        .collect::<Vec<_>>()
        .join(",");
    write_file(&state_path(gate, key), &format!("{{{body}}}"));
}

/// The clock in milliseconds as a float, for `Date.now() - t`.
fn now_float() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

/// What a log line of one call starts with (`rec`).
struct Call<'a> {
    gate: &'a Gate,
    ev: String,
    tool: String,
    session: String,
    agent: Option<String>,
}

impl Call<'_> {
    /// `{ t: Date.now(), ...rec }`.
    fn rec(&self) -> Record {
        let r = Record::new()
            .int("t", js::now_ms())
            .str("ev", &self.ev)
            .str("tool", &self.tool)
            .cut("session", &self.session, 8);
        match &self.agent {
            Some(a) => r.cut("agent", a, 17),
            None => r.null("agent"),
        }
    }

    fn log(&self, r: &Record) {
        log::append(&self.gate.logs(), LOG, r);
    }

    /// `deny(why, rule)`.
    fn deny(&self, why: &str, rule: &str) -> Outcome {
        self.log(
            &self
                .rec()
                .str("decision", "deny")
                .str("rule", rule)
                .str("why", why),
        );
        Outcome::Refuse(format!("migration gate ({rule}): {why}"))
    }

    /// `say(event, extra)`.
    fn say(&self, event: &str, by: Option<&str>) -> Outcome {
        let out = Outcome::context(event, &context::block(&self.gate.root));
        let r = self.rec().str("decision", "allow").str("ctx", event);
        self.log(&match by {
            Some(b) => r.str("by", b),
            None => r,
        });
        out
    }
}

/// The hook's work for one call, or the command line: the outcome `main` ends with.
#[must_use]
pub fn run(ctx: &Context) -> Outcome {
    let gate = Gate::of(ctx);
    match ctx.args.first().map(String::as_str) {
        Some("--gate") => return gate_command(ctx, &gate),
        Some("--context") => return Outcome::Say(format!("{}\n", context::block(&gate.root))),
        _ => {}
    }
    let j = match input::read_stdin() {
        Input::Json(v) => v,
        Input::Unreadable => {
            log::append(
                &gate.logs(),
                LOG,
                &Record::new()
                    .int("t", js::now_ms())
                    .str("decision", "allow")
                    .str("why", "unreadable input"),
            );
            return Outcome::Pass;
        }
    };
    let call = Call {
        gate: &gate,
        ev: str_or_empty(j.get("hook_event_name")),
        tool: str_or_empty(j.get("tool_name")),
        session: str_or_empty(j.get("session_id")),
        agent: j
            .get("agent_id")
            .filter(|v| js::truthy(v))
            .map(js::to_string),
    };
    let mut related = false;
    match hook(&call, &j, &mut related) {
        Ok(o) => o,
        Err(e) => {
            let msg = text::cut16(&e, 160);
            if related && call.ev == "PreToolUse" {
                call.log(
                    &call
                        .rec()
                        .str("decision", "deny")
                        .str("why", &format!("error on a migration call: {msg}")),
                );
                Outcome::Refuse(format!(
                    "migration gate: an error on a migration call, refused (fails closed): {msg}"
                ))
            } else {
                call.log(
                    &call
                        .rec()
                        .str("decision", "allow")
                        .str("why", &format!("error: {msg}")),
                );
                Outcome::Pass
            }
        }
    }
}

/// `--gate [--level n]`: the floor gate on the staged migration files, for the pre-commit hook.
fn gate_command(ctx: &Context, gate: &Gate) -> Outcome {
    let level = ctx
        .args
        .iter()
        .position(|a| a == "--level")
        .and_then(|i| ctx.args.get(i.saturating_add(1)))
        .and_then(|v| {
            let t = js::trim(v);
            if t.is_empty() {
                None
            } else {
                t.parse::<f64>().ok()
            }
        })
        .and_then(|x| {
            [1u8, 2, 3]
                .into_iter()
                .find(|&l| (f64::from(l) - x).abs() < f64::EPSILON)
        });
    let (code, why) = shell::gate_at(&gate.root, &gate.cwd, level);
    log::append(
        &gate.logs(),
        LOG,
        &Record::new()
            .int("t", js::now_ms())
            .str("ev", "gate")
            .str("decision", if code == 0 { "allow" } else { "deny" })
            .str("why", &why)
            .str("cwd", &gate.cwd.to_string_lossy()),
    );
    if code != 0 {
        return Outcome::Fail(why);
    }
    let quiet = [
        "touches no",
        "not started",
        "not a git",
        "outside the gated",
    ]
    .iter()
    .any(|w| why.contains(w));
    if level.is_some() || !quiet {
        let mut err = std::io::stderr().lock();
        writeln!(err, "migration gate: {why}")
            .and_then(|()| err.flush())
            .unwrap_or_default();
    }
    Outcome::Pass
}

/// `Date.now() - t < 120000` for the pending starts of a session.
fn recent(v: &Value, now: f64) -> bool {
    v.as_f64().is_some_and(|t| now - t < 120_000.0)
}

/// The pending starts of a session that are still recent; `None` where the JavaScript's `filter` would throw.
fn pending_of(p: &Path, now: f64) -> Option<Vec<Value>> {
    match super::jread(p) {
        Some(Value::Array(a)) => Some(a.into_iter().filter(|v| recent(v, now)).collect()),
        Some(v) if js::truthy(&v) => None,
        _ => Some(Vec::new()),
    }
}

/// SubagentStart and SessionStart: the context for a migration caller (or a helper whose start was just let
/// through).
fn on_start(call: &Call<'_>, j: &Value, pending: &Path) -> Result<Outcome, String> {
    let gate = call.gate;
    let ev = call.ev.as_str();
    let caller = caller_of(gate, j);
    let mark = |c: &Caller| {
        let mut st = state_of(gate, &c.key);
        set(&mut st, "ctx", Value::String(ev.to_owned()));
        save_state(gate, &c.key, &st);
    };
    if caller.migration {
        mark(&caller);
        return Ok(call.say(ev, None));
    }
    if ev == "SubagentStart" && caller.prompt.is_empty() {
        let pend = pending_of(pending, now_float())
            .ok_or_else(|| "(jread(...) || []).filter is not a function".to_owned())?;
        if let Some((_, rest)) = pend.split_first() {
            write_file(pending, &stringify(&Value::Array(rest.to_vec())));
            mark(&caller);
            return Ok(call.say(ev, Some("pending start")));
        }
    }
    Ok(Outcome::Pass)
}

/// The JavaScript's `recordCargo(st, kind, errors)` (FM-06, r58-0044): one series per cargo kind in `st.cargoErr`
/// (kept when it is an object, else started afresh); a run with errors appends its count to its kind's series
/// (at most 5 kept), a clean run empties it. The old mixed series `st.cargo` is left as it is.
pub(super) fn record_cargo(st: &mut State, kind: &str, errors: u64) {
    let mut all = match get(st, "cargoErr") {
        Some(Value::Object(m)) => m.clone(),
        _ => serde_json::Map::new(),
    };
    let series = if errors > 0 {
        let mut s = match all.get(kind) {
            Some(Value::Array(a)) => a.clone(),
            _ => Vec::new(),
        };
        s.push(Value::from(errors));
        let keep = s.len().saturating_sub(5);
        s.split_off(keep)
    } else {
        Vec::new()
    };
    all.insert(kind.to_owned(), Value::Array(series));
    set(st, "cargoErr", Value::Object(all));
}

/// PostToolUse of a cargo run: its error count kept in the caller's state, an environment error noted.
fn on_cargo(call: &Call<'_>, j: &Value, sub: &str) -> Result<Outcome, String> {
    let gate = call.gate;
    let caller = caller_of(gate, j);
    let out = match j.get("tool_response") {
        Some(Value::String(s)) => s.clone(),
        Some(r @ Value::Object(_)) => ["stdout", "stderr", "output", "content"]
            .iter()
            .filter_map(|k| r.get(*k).and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    };
    let errors = text::error_count(&out);
    let mut st = state_of(gate, &caller.key);
    record_cargo(&mut st, sub, errors);
    save_state(gate, &caller.key, &st);
    let env = text::env_line(&out);
    if let Some(l) = &env {
        let r = Record::new()
            .int("t", js::now_ms())
            .cut("line", l, 200)
            .str("caller", &caller.key);
        write_file(&gate.state_dir().join("env.json"), &r.to_json());
    }
    call.log(
        &call
            .rec()
            .str("ev", "cargo")
            .str("sub", sub)
            .int("errors", errors)
            .bool("env", env.is_some())
            .str("caller", &caller.key),
    );
    Ok(Outcome::Pass)
}

/// PreToolUse of an Agent, Task or `start_session` call.
fn on_launch(
    call: &Call<'_>,
    ti: &Value,
    cwd: &str,
    pending: &Path,
    related: &mut bool,
) -> Outcome {
    let is_session = call.tool.ends_with("start_session");
    let label = str_nullish(
        ti.get("description")
            .filter(|v| !v.is_null())
            .or_else(|| ti.get("title")),
    );
    *related = super::is_migration_text(&format!("{label}\n{}", str_nullish(ti.get("prompt"))));
    if !*related {
        return Outcome::Pass;
    }
    if is_session
        && (ti.get("initiation").and_then(Value::as_str) == Some("offer")
            || ti.get("proposal_id").is_some_and(js::truthy))
    {
        call.log(
            &call
                .rec()
                .str("decision", "allow")
                .str("why", "a card, not a start"),
        );
        return Outcome::Pass;
    }
    if let Decision::Deny { rule, why } = start_decision(call.gate, ti, is_session, cwd) {
        return call.deny(&why, &rule);
    }
    if let Some(mut p) = pending_of(pending, now_float()) {
        p.push(Value::from(js::now_ms()));
        write_file(pending, &stringify(&Value::Array(p)));
    }
    call.log(
        &call
            .rec()
            .str("decision", "allow")
            .str("why", "migration start with its requirements named")
            .cut("desc", &label, 60),
    );
    Outcome::Pass
}

/// The hook on one call; `Err` is where the JavaScript throws into its `catch`.
fn hook(call: &Call<'_>, j: &Value, related: &mut bool) -> Result<Outcome, String> {
    let gate = call.gate;
    let ev = call.ev.as_str();
    let tool = call.tool.as_str();
    let ti = match j.get("tool_input") {
        Some(v @ (Value::Object(_) | Value::Array(_))) => v.clone(),
        _ => Value::Object(serde_json::Map::new()),
    };
    let cwd = match j.get("cwd") {
        Some(Value::String(s)) if !s.is_empty() => s.clone(),
        _ => gate.root.to_string_lossy().into_owned(),
    };
    let pending = gate
        .state_dir()
        .join(format!("pending-{}.json", text::cut16(&call.session, 8)));
    if ev == "SubagentStart" || ev == "SessionStart" {
        return on_start(call, j, &pending);
    }
    if ev == "PostToolUse" && (tool == "Bash" || tool == "PowerShell") {
        return match text::cargo_sub(&str_or_empty(ti.get("command"))) {
            Some(sub) => on_cargo(call, j, &sub),
            None => Ok(Outcome::Pass),
        };
    }
    if ev != "PreToolUse" {
        return Ok(Outcome::Pass);
    }
    if tool == "Agent" || tool == "Task" || tool.ends_with("start_session") {
        return Ok(on_launch(call, &ti, &cwd, &pending, related));
    }

    let file_tool = ["Write", "Edit", "MultiEdit", "NotebookEdit"].contains(&tool);
    let mut caller: Option<Caller> = None;
    let mut why: Option<(String, String)> = None;
    if file_tool {
        let p = ["file_path", "notebook_path"]
            .iter()
            .find_map(|k| ti.get(*k).filter(|v| js::truthy(v)))
            .map(js::to_string)
            .unwrap_or_default();
        if !p.is_empty() && super::classify(&gate.abs_of(&p, &cwd)).protected() {
            *related = true;
            let c = caller_of(gate, j);
            if let Decision::Deny { rule, why: w } = file_decision(gate, tool, &ti, &cwd, &c)? {
                why = Some((w, rule));
            }
            caller = Some(c);
        }
    } else if tool == "Bash" || tool == "PowerShell" {
        let cmd = str_or_empty(ti.get("command"));
        let c = caller_of(gate, j);
        let mut sc = shell::shell_caller(&gate.root, Some(&c));
        sc.agent = c.agent.is_some();
        sc.prompt.clone_from(&c.prompt);
        let v = shell::shell_decision_at(&gate.root, &cmd, Path::new(&cwd), &sc)?;
        *related = v.related;
        if let Some(w) = v.why {
            let rule = shell::rule_of(&w);
            why = Some((w, rule));
        }
        caller = Some(c);
    }
    if let Some((w, rule)) = why {
        return Ok(call.deny(&w, &rule));
    }
    if caller.is_none() && file_tool {
        caller = Some(caller_of(gate, j));
    }
    if let Some(c) = caller.filter(|c| c.migration) {
        let mut st = state_of(gate, &c.key);
        if !get(&st, "seen").is_some_and(js::truthy) {
            set(&mut st, "seen", Value::Bool(true));
            save_state(gate, &c.key, &st);
            let transcript = c.file.as_deref().map(context::read).unwrap_or_default();
            if transcript.contains("MIGRATION-GATE-CONTEXT") {
                let had = get(&st, "ctx")
                    .filter(|v| js::truthy(v))
                    .map_or_else(|| "unknown event".to_owned(), js::to_string);
                call.log(
                    &call
                        .rec()
                        .str("decision", "allow")
                        .str("ctx", &format!("already in the transcript ({had})")),
                );
                return Ok(Outcome::Pass);
            }
            return Ok(call.say("PreToolUse", Some("first gated call")));
        }
    }
    if *related {
        call.log(&call.rec().str("decision", "allow").str("why", "checked"));
    }
    Ok(Outcome::Pass)
}
