//! S3, the session driver and the token reader.
//!
//! A session is `claude -p --output-format stream-json --verbose` started in its own process group with a cleared
//! environment (only what the CLI needs to start and sign in, plus `DISABLE_AUTOUPDATER=1` and
//! `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`, the CLI's own switches for updates and auto-memory), personal settings left
//! out (`--setting-sources`), no MCP server (`--strict-mcp-config`), and read-only tools only. Every streamed line is
//! saved with the time it arrived. The run's watchdog and the set's token cap each end the whole process tree.
//!
//! Tokens are read per message id (the last usage of an id counts, as kit v1's `kit_core::tokens` reads them), with
//! input, cache write, cache read and output kept apart. A cap counts their sum (OD13).

use crate::config::Config;
use crate::util::{Res, now};
use serde_json::{Value, json};
use std::io::{BufRead as _, BufReader, Write as _};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// The four token counts of one API call or a sum of calls.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Usage {
    /// Fresh input.
    pub input: u64,
    /// Input written to the cache.
    pub cache_write: u64,
    /// Input read from the cache.
    pub cache_read: u64,
    /// Output.
    pub output: u64,
}

impl Usage {
    /// From a `usage` object.
    #[must_use]
    pub fn of(u: &Value) -> Self {
        let g = |k: &str| u.get(k).and_then(Value::as_u64).unwrap_or(0);
        Self {
            input: g("input_tokens"),
            cache_write: g("cache_creation_input_tokens"),
            cache_read: g("cache_read_input_tokens"),
            output: g("output_tokens"),
        }
    }

    /// All four, as a cap counts them.
    #[must_use]
    pub const fn sum(&self) -> u64 {
        self.input
            .saturating_add(self.cache_write)
            .saturating_add(self.cache_read)
            .saturating_add(self.output)
    }

    /// The prompt's whole size: input + cache write + cache read.
    #[must_use]
    pub const fn prompt(&self) -> u64 {
        self.input
            .saturating_add(self.cache_write)
            .saturating_add(self.cache_read)
    }

    /// `self + o`.
    #[must_use]
    pub const fn plus(&self, o: &Self) -> Self {
        Self {
            input: self.input.saturating_add(o.input),
            cache_write: self.cache_write.saturating_add(o.cache_write),
            cache_read: self.cache_read.saturating_add(o.cache_read),
            output: self.output.saturating_add(o.output),
        }
    }

    /// As JSON.
    #[must_use]
    pub fn json(&self) -> Value {
        json!({"input": self.input, "cache_write": self.cache_write, "cache_read": self.cache_read, "output": self.output, "sum": self.sum()})
    }
}

/// How a session starts.
#[derive(Debug, Clone)]
pub enum Mode {
    /// A new session with this id.
    New(String),
    /// The next message of an existing session.
    Resume(String),
    /// A copy of an existing session (`--resume <from> --fork-session`) under a new id.
    Fork(String, String),
}

/// The token cap of a set: what it allows and what is spent.
#[derive(Debug, Clone, Copy)]
pub struct Cap {
    /// The limit (sum of the four counts).
    pub limit: u64,
    /// Spent so far in the set.
    pub spent: u64,
}

/// One API call of a session: its message id, when it was first seen, its usage.
#[derive(Debug, Clone)]
pub struct Call {
    /// Message id.
    pub id: String,
    /// Milliseconds since 1970 when its first line arrived.
    pub t: u64,
    /// Its usage (the last seen).
    pub usage: Usage,
}

/// What a session invocation produced.
#[derive(Debug, Clone, Default)]
pub struct Out {
    /// The session id the CLI reports.
    pub session_id: String,
    /// Spawned.
    pub t_spawn: u64,
    /// The first streamed line arrived.
    pub t_first_line: Option<u64>,
    /// The `result` line arrived (the answer is complete).
    pub t_result: Option<u64>,
    /// The process ended.
    pub t_exit: u64,
    /// The final answer's text.
    pub result_text: String,
    /// The `result` line as sent.
    pub result: Value,
    /// The `system`/`init` line as sent.
    pub init: Value,
    /// API calls in order.
    pub calls: Vec<Call>,
    /// Tool uses by name, in order.
    pub tools: Vec<String>,
    /// `watchdog` or `token cap` when the driver ended it.
    pub stopped: Option<String>,
    /// The exit code, when it exited.
    pub exit_code: Option<i32>,
    /// Lines that are neither the start, the answer nor ordinary turns (retries, errors, notices).
    pub events: Vec<Value>,
}

impl Out {
    /// All calls summed.
    #[must_use]
    pub fn usage(&self) -> Usage {
        self.calls.iter().fold(Usage::default(), |a, c| a.plus(&c.usage))
    }

    /// The first call's usage.
    #[must_use]
    pub fn first(&self) -> Option<Usage> {
        self.calls.first().map(|c| c.usage)
    }

    /// The last call's usage.
    #[must_use]
    pub fn last(&self) -> Option<Usage> {
        self.calls.last().map(|c| c.usage)
    }

    /// The last API response's time (the last cache hit on this session's window).
    #[must_use]
    pub fn last_hit(&self) -> Option<u64> {
        self.calls.last().map(|c| c.t)
    }

    /// The record kept per invocation.
    #[must_use]
    pub fn json(&self) -> Value {
        json!({
            "session_id": self.session_id, "t_spawn": self.t_spawn, "t_first_line": self.t_first_line,
            "t_result": self.t_result, "t_exit": self.t_exit, "stopped": self.stopped, "exit_code": self.exit_code,
            "usage": self.usage().json(), "first_call": self.first().map(|u| u.json()),
            "calls": self.calls.iter().map(|c| json!({"id": c.id, "t": c.t, "usage": c.usage.json()})).collect::<Vec<_>>(),
            "tools": self.tools, "events": self.events,
            "result": {"subtype": self.result.get("subtype"), "is_error": self.result.get("is_error"),
                       "duration_ms": self.result.get("duration_ms"), "duration_api_ms": self.result.get("duration_api_ms"),
                       "num_turns": self.result.get("num_turns"), "total_cost_usd": self.result.get("total_cost_usd")},
        })
    }
}

/// One invocation's settings.
#[derive(Debug, Clone)]
pub struct Opts<'a> {
    /// The folder the session runs in.
    pub cwd: &'a Path,
    /// The message, sent on standard input.
    pub prompt: &'a str,
    /// New, next message, or copy.
    pub mode: Mode,
    /// The model.
    pub model: &'a str,
    /// The tools it may use.
    pub tools: Vec<String>,
    /// Ended at this time (milliseconds since 1970).
    pub deadline: u64,
    /// Where the timed stream is saved (`<ms>\t<line>`).
    pub stream: &'a Path,
    /// The probe's stop test: end the session once this many API calls have been seen.
    pub stop_after_calls: Option<usize>,
}

/// The argument list for `o` (the prompt goes on standard input).
#[must_use]
pub fn argv(cfg: &Config, o: &Opts) -> Vec<String> {
    let mut a: Vec<String> = [
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
        "--model",
        o.model,
        "--strict-mcp-config",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    a.push("--setting-sources".to_owned());
    a.push(cfg.s("setting_sources").unwrap_or_else(|_| "project,local".to_owned()));
    a.push("--tools".to_owned());
    a.push(o.tools.join(","));
    a.push("--allowed-tools".to_owned());
    a.push(o.tools.join(","));
    let off = cfg.list("disallowed_tools");
    if !off.is_empty() {
        a.push("--disallowed-tools".to_owned());
        a.push(off.join(","));
    }
    match &o.mode {
        Mode::New(id) => a.extend(["--session-id".to_owned(), id.clone()]),
        Mode::Resume(id) => a.extend(["--resume".to_owned(), id.clone()]),
        Mode::Fork(from, id) => a.extend([
            "--resume".to_owned(),
            from.clone(),
            "--fork-session".to_owned(),
            "--session-id".to_owned(),
            id.clone(),
        ]),
    }
    a
}

/// The environment a session gets: only what the CLI needs to start and sign in.
pub(crate) fn env() -> Vec<(String, String)> {
    let mut e: Vec<(String, String)> = ["HOME", "USER", "LOGNAME", "PATH", "TMPDIR", "LANG", "SHELL"]
        .iter()
        .filter_map(|k| std::env::var(k).ok().map(|v| ((*k).to_owned(), v)))
        .collect();
    e.push(("DISABLE_AUTOUPDATER".to_owned(), "1".to_owned()));
    // OD7: auto-memory is personal and is left out. S4 found its instructions in the window without this switch.
    e.push(("CLAUDE_CODE_DISABLE_AUTO_MEMORY".to_owned(), "1".to_owned()));
    e
}

/// Runs one invocation to its end, the watchdog, or the cap. The cap's `spent` grows by what this invocation used.
pub fn run(cfg: &Config, o: &Opts, cap: &mut Cap) -> Res<Out> {
    let prog = cfg.s("claude")?;
    run_prog(&prog, &argv(cfg, o), o, cap)
}

/// [`run`] with the program given (tests pass a stand-in).
pub fn run_prog(prog: &str, args: &[String], o: &Opts, cap: &mut Cap) -> Res<Out> {
    if let Some(d) = o.stream.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let mut saved = std::fs::File::create(o.stream).map_err(|e| format!("{}: {e}", o.stream.display()))?;
    let err_file = std::fs::File::create(o.stream.with_extension("err")).map_err(|e| e.to_string())?;
    let mut c = Command::new(prog);
    c.args(args)
        .current_dir(o.cwd)
        .env_clear()
        .envs(env())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::from(err_file));
    kit_queue::sys::prepare(&mut c);
    let mut out = Out {
        t_spawn: now(),
        ..Out::default()
    };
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
    let start_spent = cap.spent;
    loop {
        match rx.recv_timeout(Duration::from_millis(250)) {
            Ok((t, line)) => {
                writeln!(saved, "{t}\t{line}").map_err(|e| e.to_string())?;
                out.t_first_line.get_or_insert(t);
                if let Ok(v) = serde_json::from_str::<Value>(&line) {
                    take(&mut out, t, &v);
                }
                cap.spent = start_spent.saturating_add(out.usage().sum());
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        let why = if now() > o.deadline {
            Some("watchdog")
        } else if o.stop_after_calls.is_some_and(|n| out.calls.len() >= n) {
            Some("stopped from outside")
        } else if cap.spent > cap.limit {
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

/// Takes one streamed line into `out`.
pub(crate) fn take(out: &mut Out, t: u64, v: &Value) {
    let ty = v.get("type").and_then(Value::as_str).unwrap_or_default();
    let sub = v.get("subtype").and_then(Value::as_str).unwrap_or_default();
    if let Some(sid) = v.get("session_id").and_then(Value::as_str)
        && out.session_id.is_empty()
    {
        out.session_id = sid.to_owned();
    }
    match (ty, sub) {
        ("system", "init") => out.init = v.clone(),
        ("assistant", _) => {
            let m = v.get("message").cloned().unwrap_or_default();
            let id = m.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
            if let Some(u) = m.get("usage").filter(|u| u.is_object()).map(Usage::of)
                && !id.is_empty()
            {
                match out.calls.iter_mut().find(|c| c.id == id) {
                    Some(c) => c.usage = u,
                    None => out.calls.push(Call { id, t, usage: u }),
                }
            }
            for block in m.get("content").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
                if block.get("type").and_then(Value::as_str) == Some("tool_use") {
                    out.tools.push(block.get("name").and_then(Value::as_str).unwrap_or_default().to_owned());
                }
            }
        }
        ("result", _) => {
            out.t_result = Some(t);
            out.result_text = v.get("result").and_then(Value::as_str).unwrap_or_default().to_owned();
            out.result = v.clone();
        }
        ("user", _) | ("stream_event", _) => {}
        _ => out.events.push(json!({"t": t, "line": v})),
    }
}

/// The transcript file of session `id` started in folder `cwd`.
#[must_use]
pub fn transcript_path(cwd: &Path, id: &str) -> std::path::PathBuf {
    let enc: String = cwd
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let home = std::env::var("HOME").unwrap_or_default();
    Path::new(&home)
        .join(".claude/projects")
        .join(enc)
        .join(format!("{id}.jsonl"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stand-in for the CLI: a shell script that prints `lines`, sleeping `pause` seconds after each.
    fn fake(dir: &Path, lines: &[String], pause: &str) -> Res<String> {
        let mut s = String::from("#!/bin/sh\ncat > /dev/null\n");
        for l in lines {
            s.push_str(&format!("printf '%s\\n' '{}'\nsleep {pause}\n", l.replace('\'', "'\\''")));
        }
        let p = dir.join("fake-claude.sh");
        crate::util::write(&p, &s)?;
        crate::util::cmd("chmod", &["+x", &p.to_string_lossy()], None)?;
        Ok(p.to_string_lossy().into_owned())
    }

    fn lines() -> Vec<String> {
        vec![
            r#"{"type":"system","subtype":"init","session_id":"s1","tools":["Read"]}"#.to_owned(),
            r#"{"type":"assistant","session_id":"s1","message":{"id":"m1","content":[{"type":"tool_use","name":"Read"}],"usage":{"input_tokens":3,"cache_creation_input_tokens":100,"cache_read_input_tokens":20000,"output_tokens":5}}}"#.to_owned(),
            r#"{"type":"assistant","session_id":"s1","message":{"id":"m1","content":[],"usage":{"input_tokens":3,"cache_creation_input_tokens":100,"cache_read_input_tokens":20000,"output_tokens":50}}}"#.to_owned(),
            r#"{"type":"system","subtype":"api_retry","session_id":"s1"}"#.to_owned(),
            r#"{"type":"assistant","session_id":"s1","message":{"id":"m2","content":[],"usage":{"input_tokens":1,"cache_creation_input_tokens":0,"cache_read_input_tokens":20100,"output_tokens":7}}}"#.to_owned(),
            r#"{"type":"result","subtype":"success","session_id":"s1","result":"done","is_error":false}"#.to_owned(),
        ]
    }

    fn opts<'a>(dir: &'a Path, stream: &'a Path, deadline: u64) -> Opts<'a> {
        Opts {
            cwd: dir,
            prompt: "hi",
            mode: Mode::New("s1".into()),
            model: "m",
            tools: vec!["Read".into()],
            deadline,
            stream,
            stop_after_calls: None,
        }
    }

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("kit2-session-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap_or_default();
        d
    }

    #[test]
    fn a_stream_gives_calls_per_message_id_tools_events_and_the_answer() -> Res<()> {
        let d = tmp("ok");
        let prog = fake(&d, &lines(), "0")?;
        let stream = d.join("s.stream");
        let mut cap = Cap { limit: 1_000_000, spent: 10 };
        let out = run_prog(&prog, &[], &opts(&d, &stream, now().saturating_add(20_000)), &mut cap)?;
        std::fs::remove_dir_all(&d).unwrap_or_default();
        assert_eq!(out.session_id, "s1");
        assert_eq!(out.calls.len(), 2);
        assert_eq!(out.first().map(|u| u.output), Some(50));
        assert_eq!(out.usage().cache_read, 40_100);
        assert_eq!(out.tools, vec!["Read"]);
        assert_eq!(out.events.len(), 1);
        assert_eq!(out.result_text, "done");
        assert_eq!(cap.spent, 10 + 20_153 + 20_108);
        assert!(out.stopped.is_none() && out.t_result.is_some());
        Ok(())
    }

    #[test]
    fn the_cap_ends_the_session() -> Res<()> {
        let d = tmp("cap");
        let prog = fake(&d, &lines(), "1")?;
        let stream = d.join("s.stream");
        let mut cap = Cap { limit: 30_000, spent: 0 };
        let out = run_prog(&prog, &[], &opts(&d, &stream, now().saturating_add(20_000)), &mut cap)?;
        std::fs::remove_dir_all(&d).unwrap_or_default();
        assert_eq!(out.stopped.as_deref(), Some("token cap"));
        assert!(out.t_result.is_none());
        Ok(())
    }

    #[test]
    fn the_watchdog_ends_the_session() -> Res<()> {
        let d = tmp("dog");
        let prog = fake(&d, &lines(), "3")?;
        let stream = d.join("s.stream");
        let mut cap = Cap { limit: 1_000_000, spent: 0 };
        let t = now();
        let out = run_prog(&prog, &[], &opts(&d, &stream, t.saturating_add(1_500)), &mut cap)?;
        std::fs::remove_dir_all(&d).unwrap_or_default();
        assert_eq!(out.stopped.as_deref(), Some("watchdog"));
        assert!(out.t_exit.saturating_sub(t) < 3_000);
        Ok(())
    }
}
