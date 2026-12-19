//! The 16 cases of `.claude/hooks/unit-gate.test.mjs`. Each test builds the inputs `oracle-gen.mjs` built, in the
//! same order and on the same fixtures, and compares this program's exit codes and standard error with the
//! JavaScript hook's, recorded in `oracle.json` (never computed by the Rust). The fixture's folder is written `{fx}`.

use super::Gate;
use crate::shared::js;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

const ORACLE: &str = include_str!("oracle.json");
const SID: &str = "d6598278-1111-2222-3333-444455556666";
const OTHER: &str = "aaaabbbb-1111-2222-3333-444455556666";
const MIN: u64 = 60000;
static N: AtomicUsize = AtomicUsize::new(0);

fn oracle(path: &[&str]) -> Value {
    let all: Value = serde_json::from_str(ORACLE).unwrap_or(Value::Null);
    path.iter()
        .fold(all, |v, k| v.get(k).cloned().unwrap_or(Value::Null))
}

fn fwd(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

fn put(p: &Path, text: &str) {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).unwrap_or_default();
    }
    fs::write(p, text).unwrap_or_default();
}

fn add(p: &Path, text: &str) {
    let old = fs::read_to_string(p).unwrap_or_default();
    put(p, &format!("{old}{text}"));
}

fn rows() -> Vec<(&'static str, Value)> {
    vec![
        (
            "A-gate",
            json!({"unit":"A-gate","phase":"A","level":"A","kind":"build-invariant","model":"opus","needs":[],"expected_M":5,"limit_M":6.5,"calls":80,"skills":[]}),
        ),
        (
            "A-lanes",
            json!({"unit":"A-lanes","phase":"A","level":"A","kind":"build-invariant","model":"opus","needs":[],"expected_M":5,"limit_M":6.5,"calls":80,"skills":[]}),
        ),
        (
            "base",
            json!({"unit":"base","phase":"B","level":1,"kind":"run","model":"sonnet","needs":[],"expected_M":1,"limit_M":1.3,"calls":20,"skills":[]}),
        ),
        (
            "relay",
            json!({"unit":"relay","phase":"B","level":1,"kind":"build-invariant","model":"opus","needs":["base","probe"],"expected_M":5.2,"limit_M":6.8,"calls":80,"skills":["R","M"],"plan_rows":["1.3"],"files":["docs/program/monitor/round9/rust/"],"lane":"Rust L1"}),
        ),
        (
            "pic",
            json!({"unit":"pic","phase":"B","level":2,"kind":"build","model":"sonnet","needs":["A-lanes"],"expected_M":3,"limit_M":3.9,"calls":60,"skills":["R","N"]}),
        ),
    ]
}

/// One fixture, as the JavaScript test's `fixture()` makes it.
struct Fx {
    dir: PathBuf,
    r: PathBuf,
    b: PathBuf,
    units: PathBuf,
    proj: PathBuf,
    sub: PathBuf,
    seq: usize,
}

impl Fx {
    fn new(session: &str, plan: bool) -> Self {
        let n = N.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("unit-gate-rs-{}-{n}", std::process::id()));
        fs::remove_dir_all(&dir).unwrap_or_default();
        let r = dir.join("repo");
        fs::create_dir_all(r.join(".claude").join("hooks")).unwrap_or_default();
        let b = r.join("research-tree").join("build");
        fs::create_dir_all(b.join("rust-handback")).unwrap_or_default();
        if plan {
            for (u, row) in rows() {
                put(
                    &b.join("rust-plan").join(format!("{u}.json")),
                    &row.to_string(),
                );
            }
        }
        put(
            &b.join("RUST-TOP-STATE.md"),
            &format!(
                "# Top state\n\nSession {session}, kind orchestrate\n\n- Session 5fad4d6f at its window line\n"
            ),
        );
        let units = dir.join("rust-work").join("units");
        fs::create_dir_all(&units).unwrap_or_default();
        put(
            &r.join(".harness").join("kit.json"),
            &json!({"copies_dir": fwd(&units), "landing_branch": "build", "unit_prefix": "u/"})
                .to_string(),
        );
        let proj = dir.join("proj");
        let sub = proj.join(SID).join("subagents");
        fs::create_dir_all(&sub).unwrap_or_default();
        put(&proj.join(format!("{SID}.jsonl")), "{}\n");
        Self {
            dir,
            r,
            b,
            units,
            proj,
            sub,
            seq: 0,
        }
    }

    fn plain() -> Self {
        Self::new("d6598278", true)
    }

    fn log(&self) -> PathBuf {
        self.r.join(".claude").join("logs").join("unit-gate.jsonl")
    }

    fn run(&self, input: &Value, runs: &mut Vec<Value>) {
        let gate = Gate {
            root: self.r.clone(),
            cwd: self.r.clone(),
        };
        let (code, _, err) = gate.outcome(input.to_string().as_bytes()).parts();
        let d = fwd(&self.dir).to_lowercase();
        runs.push(json!([
            code,
            err.split(d.as_str()).collect::<Vec<_>>().join("{fx}")
        ]));
    }

    fn helper(&self, id: &str, desc: &str, finished: bool, parent: Option<&str>) {
        let now = js::now_ms();
        let mut meta = json!({"agentType":"general-purpose","description":desc,"toolUseId":format!("toolu_h_{id}"),
            "spawnDepth": if parent.is_some() { 2 } else { 1 }, "model":"opus"});
        if let Some(m) = meta.as_object_mut() {
            if let Some(p) = parent {
                m.insert("parentAgentId".to_owned(), json!(p));
            }
            if finished {
                m.insert("finished".to_owned(), json!(true));
            }
        }
        let mp = self.sub.join(format!("agent-{id}.meta.json"));
        let tp = self.sub.join(format!("agent-{id}.jsonl"));
        put(&mp, &meta.to_string());
        put(
            &tp,
            &format!("{}\n", json!({"agentId": id, "type": "user"})),
        );
        let t_t = now.saturating_sub(MIN / 5);
        let m_t = if finished {
            t_t
        } else {
            t_t.saturating_sub(60_000)
        };
        set_time(&tp, t_t);
        set_time(&mp, m_t);
    }

    fn land(&self, unit: &str, exit: u8, extra: &[(&str, Value)]) {
        let mut o = json!({"t": js::now_ms(), "unit": unit, "branch": format!("u/{unit}"), "kind": "land", "exit": exit, "undone": false});
        if let Some(m) = o.as_object_mut() {
            for (k, v) in extra {
                m.insert((*k).to_owned(), v.clone());
            }
        }
        add(
            &self.r.join(".harness").join("landings.jsonl"),
            &format!("{o}\n"),
        );
    }

    fn ready(&self) {
        self.land("base", 0, &[]);
        put(&self.b.join("rust-handback").join("probe.md"), "ready");
    }

    fn base(&self, extra: &[(&str, Value)]) -> Value {
        let mut o = json!({"session_id": SID, "transcript_path": self.proj.join(format!("{SID}.jsonl")).to_string_lossy(),
            "cwd": self.r.to_string_lossy(), "permission_mode": "default", "hook_event_name": "PreToolUse"});
        if let Some(m) = o.as_object_mut() {
            for (k, v) in extra {
                m.insert((*k).to_owned(), v.clone());
            }
        }
        o
    }

    fn start(&mut self, desc: &str, prompt: &str, model: &str, extra: &[(&str, Value)]) -> Value {
        self.seq = self.seq.saturating_add(1);
        let mut all = vec![
            ("tool_name", json!("Agent")),
            ("tool_use_id", json!(format!("toolu_t{}", self.seq))),
            (
                "tool_input",
                json!({"description": desc, "prompt": prompt, "subagent_type": "general-purpose", "model": model, "run_in_background": true}),
            ),
        ];
        all.extend(extra.iter().map(|(k, v)| (*k, v.clone())));
        self.base(&all)
    }

    fn relay_prompt(
        &self,
        copy: Option<&str>,
        skills: Option<&str>,
        limit: Option<&str>,
    ) -> String {
        let c = copy.map_or_else(|| fwd(&self.units.join("relay")), str::to_owned);
        format!(
            "Deliverable: {c}/ (unit relay)\n{}\n{}",
            skills.unwrap_or(
                "Skills: R, M (rust-best-practices; the Microsoft rust-guidelines excerpt)"
            ),
            limit.unwrap_or("token limit 6.8 M (expected 5.2 M, basis hc1-0110). Call budget 80.")
        )
    }

    fn relay(&mut self, model: &str) -> Value {
        let p = self.relay_prompt(None, None, None);
        self.start("build-invariant: Rust relay", &p, model, &[])
    }

    fn write(&mut self, agent: &str, path: &Path, tool: &str) -> Value {
        self.seq = self.seq.saturating_add(1);
        let p = path.to_string_lossy().into_owned();
        let ti = if tool == "Write" {
            json!({"file_path": p, "content": "x"})
        } else {
            json!({"file_path": p, "old_string": "a", "new_string": "b"})
        };
        self.base(&[
            (
                "transcript_path",
                json!(
                    self.sub
                        .join(format!("agent-{agent}.jsonl"))
                        .to_string_lossy()
                ),
            ),
            ("agent_id", json!(agent)),
            ("agent_type", json!("general-purpose")),
            ("tool_name", json!(tool)),
            ("tool_use_id", json!(format!("toolu_w{}", self.seq))),
            ("tool_input", ti),
        ])
    }

    fn sh(&mut self, command: &str, cwd: Option<&Path>, tool: &str) -> Value {
        self.seq = self.seq.saturating_add(1);
        let c = cwd.unwrap_or(&self.r).to_string_lossy().into_owned();
        self.base(&[
            ("cwd", json!(c)),
            ("tool_name", json!(tool)),
            ("tool_use_id", json!(format!("toolu_b{}", self.seq))),
            ("tool_input", json!({"command": command})),
        ])
    }

    fn send(&mut self, to: &str) -> Value {
        self.seq = self.seq.saturating_add(1);
        self.base(&[
            ("tool_name", json!("SendMessage")),
            ("tool_use_id", json!(format!("toolu_m{}", self.seq))),
            ("tool_input", json!({"to": to, "message": "fix it"})),
        ])
    }

    fn git_repo(&self, name: &str, branch: &str) -> PathBuf {
        let g = self.dir.join(name);
        fs::create_dir_all(&g).unwrap_or_default();
        let git = |args: &[&str]| {
            let ok = Command::new("git")
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "core.hooksPath=/dev/null",
                ])
                .args(args)
                .current_dir(&g)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|s| s.success());
            assert!(ok, "git {args:?}");
        };
        git(&["init", "-q", "-b", "main"]);
        put(&g.join("a"), "a");
        git(&["add", "a"]);
        git(&["commit", "-q", "-m", "a"]);
        if branch != "main" {
            git(&["checkout", "-q", "-b", branch]);
        }
        g
    }
}

impl Drop for Fx {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).unwrap_or_default();
    }
}

fn set_time(p: &Path, ms: u64) {
    if let Ok(f) = fs::File::options().write(true).open(p) {
        f.set_modified(
            SystemTime::UNIX_EPOCH
                .checked_add(Duration::from_millis(ms))
                .unwrap_or(SystemTime::UNIX_EPOCH),
        )
        .unwrap_or_default();
    }
}

fn check(name: &str, runs: &[Value]) {
    let want = oracle(&["tests", name]);
    assert_eq!(Value::Array(runs.to_vec()), want, "{name}");
}

#[test]
fn scope_named_session() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    let i = fx.relay("opus");
    fx.run(&i, &mut runs);
    let p = fx.relay_prompt(None, None, None);
    let i = fx.start(
        "build-invariant: Rust relay",
        &p,
        "opus",
        &[("session_id", json!(OTHER))],
    );
    fx.run(&i, &mut runs);
    let mut fy = Fx::new("d6598278", false);
    let i = fy.relay("opus");
    fy.run(&i, &mut runs);
    let mut fz = Fx::new("12345678", true);
    let i = fz.relay("opus");
    fz.run(&i, &mut runs);
    check("scope_named_session", &runs);
}

#[test]
fn scope_internal_error() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    fs::remove_file(fx.b.join("RUST-TOP-STATE.md")).unwrap_or_default();
    fs::create_dir_all(fx.b.join("RUST-TOP-STATE.md")).unwrap_or_default();
    let i = fx.relay("opus");
    fx.run(&i, &mut runs);
    check("scope_internal_error", &runs);
    let logged = fs::read_to_string(fx.log())
        .unwrap_or_default()
        .contains("\"ev\":\"error\"");
    assert_eq!(json!(logged), oracle(&["facts", "scope_internal_error"]));
}

#[test]
fn u1_kind_model() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    fx.ready();
    let i = fx.relay("opus");
    fx.run(&i, &mut runs);
    let mut fy = Fx::plain();
    fy.ready();
    let p = fy.relay_prompt(None, None, None);
    let i = fy.start("build: Rust relay", &p, "opus", &[]);
    fy.run(&i, &mut runs);
    let i = fy.relay("claude-sonnet-4-6");
    fy.run(&i, &mut runs);
    check("u1_kind_model", &runs);
}

#[test]
fn u1_needs() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    let i = fx.relay("opus");
    fx.run(&i, &mut runs);
    fx.land("base", 1, &[("undone", json!(true))]);
    put(
        &fx.b.join("rust-handback").join("base.md"),
        "a phase B unit must land, a hand-back is not enough",
    );
    put(&fx.b.join("rust-handback").join("probe.md"), "ready");
    let i = fx.relay("opus");
    fx.run(&i, &mut runs);
    fx.land("base", 0, &[]);
    let i = fx.relay("opus");
    fx.run(&i, &mut runs);
    let mut fy = Fx::plain();
    fy.ready();
    fy.land(
        "base",
        4,
        &[("kind", json!("recheck")), ("undone", json!(true))],
    );
    let i = fy.relay("opus");
    fy.run(&i, &mut runs);
    check("u1_needs", &runs);
}

#[test]
fn u1_second_helper() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    fx.ready();
    fx.helper("a111", "build-invariant: Rust relay", false, None);
    let i = fx.relay("opus");
    fx.run(&i, &mut runs);
    let mut fy = Fx::plain();
    fy.ready();
    fy.helper("a111", "build-invariant: Rust relay", true, None);
    let i = fy.relay("opus");
    fy.run(&i, &mut runs);
    let i = fy.relay("opus");
    fy.run(&i, &mut runs);
    check("u1_second_helper", &runs);
}

#[test]
fn u1_refused_admission() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    fx.ready();
    let first = fx.relay("opus");
    fx.run(&first, &mut runs);
    let stamp = i64::try_from(js::now_ms())
        .ok()
        .and_then(js::iso_string)
        .unwrap_or_default();
    let line = json!({"type": "user", "timestamp": stamp, "message": {"content": [{"type": "tool_result",
        "tool_use_id": first.get("tool_use_id").cloned().unwrap_or(Value::Null), "is_error": true, "content": "refused"}]}});
    add(&fx.proj.join(format!("{SID}.jsonl")), &format!("{line}\n"));
    let i = fx.relay("opus");
    fx.run(&i, &mut runs);
    check("u1_refused_admission", &runs);
}

#[test]
fn u1_prompt() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    fx.ready();
    let relay2 = fwd(&fx.units.join("relay2"));
    let drive = fwd(&fx.units.join("relay"));
    let git_bash = match drive.split_once(':') {
        Some((d, rest)) if d.len() == 1 => format!("/{}{rest}", d.to_lowercase()),
        _ => drive.clone(),
    };
    let prompts = [
        fx.relay_prompt(Some("C:/Users/User/Documents/projects/harness-engineering"), None, None),
        fx.relay_prompt(Some(&relay2), None, None),
        fx.relay_prompt(None, Some("Read rust-best-practices SKILL.md."), None),
        fx.relay_prompt(None, Some("Skills: R, M; also tauri-knowledge-patch"), None),
        fx.relay_prompt(None, None, Some("token limit 6.5 M")),
        fx.relay_prompt(
            Some(&git_bash),
            Some("Read docs/.../vendor/rust-best-practices/SKILL.md and vendor/ms-rust-guidelines/excerpt (rust-guidelines)."),
            None,
        ),
    ];
    for p in &prompts {
        let i = fx.start("build-invariant: Rust relay", p, "opus", &[]);
        fx.run(&i, &mut runs);
    }
    check("u1_prompt", &runs);
}

#[test]
fn u1_phase_a() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    let i = fx.start(
        "build-invariant: Rust A-gate",
        "Deliverable: .claude/hooks/unit-gate.mjs",
        "opus",
        &[],
    );
    fx.run(&i, &mut runs);
    let i = fx.start("build: Rust A-lanes", "Deliverable: x", "sonnet", &[]);
    fx.run(&i, &mut runs);
    let mut fy = Fx::plain();
    fy.land("base", 0, &[]);
    let p = format!(
        "Deliverable: {}\nSkills: R, N\ntoken limit 3.9 M",
        fwd(&fy.units.join("pic"))
    );
    let i = fy.start("build: Rust pic", &p, "sonnet", &[]);
    fy.run(&i, &mut runs);
    put(&fy.b.join("rust-handback").join("A-lanes.md"), "done");
    let i = fy.start("build: Rust pic", &p, "sonnet", &[]);
    fy.run(&i, &mut runs);
    check("u1_phase_a", &runs);
}

#[test]
fn u1_no_row() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    let i = fx.start("build: Rust ghost", "x", "sonnet", &[]);
    fx.run(&i, &mut runs);
    let i = fx.start(
        "refute: Rust level 1",
        "read docs/program/monitor/round9/rust/crates",
        "opus",
        &[],
    );
    fx.run(&i, &mut runs);
    check("u1_no_row", &runs);
}

#[test]
fn u2() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    let work = format!("work in {}\\src", fx.units.join("relay").to_string_lossy());
    let cases = [
        ("build: fix the relay", "Edit docs/program/monitor/round9/rust/crates/relay/src/lib.rs".to_owned()),
        ("fix it", work),
        ("build: x", "see C:\\x\\docs\\program\\monitor\\round9\\rust\\Cargo.toml".to_owned()),
        ("read: the relay", "Read docs/program/monitor/round9/rust/crates/relay/src/lib.rs".to_owned()),
        (
            "build: the lander",
            "Deliverable: research-tree/build/tools/lander.mjs (reads docs/program/monitor/round9/rust-notes)".to_owned(),
        ),
    ];
    for (d, p) in &cases {
        let i = fx.start(d, p, "sonnet", &[]);
        fx.run(&i, &mut runs);
    }
    check("u2", &runs);
}

#[test]
fn u3_copy() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    fx.helper("b222", "build-invariant: Rust relay", false, None);
    fx.helper("c333", "read: a part of relay", false, Some("b222"));
    let targets = [
        (
            "b222",
            fx.units.join("relay").join("src").join("lib.rs"),
            "Write",
        ),
        (
            "b222",
            fx.dir.join("rust-work").join("target-relay").join("x.txt"),
            "Write",
        ),
        ("b222", fx.units.join("_ready").join("relay"), "Write"),
        ("b222", fx.b.join("rust-handback").join("relay.md"), "Write"),
        (
            "b222",
            fx.r.join("docs/program/monitor/round9/rust/src/lib.rs"),
            "Edit",
        ),
        ("b222", fx.units.join("relay2").join("a.rs"), "Write"),
        ("b222", fx.b.join("rust-handback").join("pic.md"), "Write"),
        ("c333", fx.r.join("notes.md"), "Write"),
    ];
    for (a, p, t) in &targets {
        let p = PathBuf::from(p.to_string_lossy().replace('/', "\\"));
        let i = fx.write(a, &p, t);
        fx.run(&i, &mut runs);
    }
    fx.helper("d444", "build-invariant: Rust A-gate", false, None);
    let p = fx.r.join(".claude").join("hooks").join("unit-gate.mjs");
    let i = fx.write("d444", &p, "Write");
    fx.run(&i, &mut runs);
    fx.helper("e555", "read: something", false, None);
    let p = fx.r.join("notes.md");
    let i = fx.write("e555", &p, "Write");
    fx.run(&i, &mut runs);
    check("u3_copy", &runs);
}

#[test]
fn u3_start_lines() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    let i = fx.base(&[
        ("hook_event_name", json!("PostToolUse")),
        ("tool_name", json!("Agent")),
        ("tool_use_id", json!("toolu_s1")),
        (
            "tool_input",
            json!({"description": "build-invariant: Rust relay", "prompt": "x"}),
        ),
        (
            "tool_response",
            json!({"status": "async_launched", "agentId": "f666"}),
        ),
    ]);
    fx.run(&i, &mut runs);
    let p = fx.r.join("x.md");
    let i = fx.write("f666", &p, "Write");
    fx.run(&i, &mut runs);
    let p = fx.units.join("relay").join("x.md");
    let i = fx.write("f666", &p, "Write");
    fx.run(&i, &mut runs);
    check("u3_start_lines", &runs);
}

#[test]
fn u4() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    let l = fx.git_repo("landing", "build");
    let u = fx.git_repo("unit", "u/relay");
    let lf = fwd(&l);
    let ls = l.to_string_lossy().into_owned();
    let cases: Vec<(String, Option<&Path>, &str)> = vec![
        ("git commit -m x".to_owned(), Some(&l), "Bash"),
        (format!("cd \"{lf}\" && git merge u/relay"), None, "Bash"),
        (format!("git -C {lf} reset --hard HEAD~1"), None, "Bash"),
        (
            format!("Set-Location {ls}; git rebase main"),
            None,
            "PowerShell",
        ),
        (
            "git checkout build && git commit -m x".to_owned(),
            Some(&u),
            "Bash",
        ),
        ("git branch -f build HEAD".to_owned(), Some(&u), "Bash"),
        (
            "git update-ref refs/heads/build HEAD".to_owned(),
            Some(&u),
            "Bash",
        ),
        ("git push . HEAD:build".to_owned(), Some(&u), "Bash"),
        ("git checkout -B build".to_owned(), Some(&u), "Bash"),
        ("git commit -m x".to_owned(), Some(&u), "Bash"),
        (format!("cd {lf} && git merge --abort"), None, "Bash"),
        (
            "kit-unit land relay crates/relay/tests/a.rs".to_owned(),
            Some(&l),
            "Bash",
        ),
        (
            "git log --oneline -3 && git status".to_owned(),
            Some(&l),
            "Bash",
        ),
        ("git branch --list build".to_owned(), Some(&u), "Bash"),
        (
            "git checkout -b u/pic && git commit -m y".to_owned(),
            Some(&l),
            "Bash",
        ),
    ];
    for (c, cwd, tool) in &cases {
        let i = fx.sh(c, *cwd, tool);
        fx.run(&i, &mut runs);
    }
    let mut i = fx.sh("git commit -m x", Some(&l), "Bash");
    if let Some(m) = i.as_object_mut() {
        m.insert("session_id".to_owned(), json!(OTHER));
    }
    fx.run(&i, &mut runs);
    check("u4", &runs);
}

#[test]
fn u6() {
    let mut runs = Vec::new();
    let mut fx = Fx::plain();
    fx.helper("g777", "build: Rust pic", true, None);
    fx.helper("h888", "build: Rust relay", false, None);
    let i = fx.send("g777");
    fx.run(&i, &mut runs);
    let i = fx.start(
        "build: Rust pic",
        "x",
        "sonnet",
        &[("tool_input", json!({"description": "build: Rust pic", "prompt": "x", "resume": "g777", "model": "sonnet"}))],
    );
    fx.run(&i, &mut runs);
    for to in ["h888", "main"] {
        let i = fx.send(to);
        fx.run(&i, &mut runs);
    }
    check("u6", &runs);
}

#[test]
fn post_logs_start() {
    let mut runs = Vec::new();
    let fx = Fx::plain();
    let i = fx.base(&[
        ("hook_event_name", json!("PostToolUse")),
        ("tool_name", json!("Agent")),
        ("tool_use_id", json!("toolu_s2")),
        (
            "tool_input",
            json!({"description": "build: Rust pic", "prompt": "x"}),
        ),
        ("tool_response", json!({"agentId": "i999"})),
    ]);
    fx.run(&i, &mut runs);
    check("post_logs_start", &runs);
    let text = fs::read_to_string(fx.log()).unwrap_or_default();
    let line = text
        .lines()
        .find(|l| l.contains("\"ev\":\"start\""))
        .unwrap_or("");
    let keys = js::object_keys(line, &[]).unwrap_or_default();
    assert_eq!(
        keys,
        ["t", "ev", "sess", "by", "tu", "tool", "agent", "unit"]
    );
    let mut got: Value = serde_json::from_str(line).unwrap_or(Value::Null);
    if let Some(m) = got.as_object_mut() {
        m.insert("t".to_owned(), json!(0));
    }
    assert_eq!(got, oracle(&["facts", "post_logs_start"]));
}
