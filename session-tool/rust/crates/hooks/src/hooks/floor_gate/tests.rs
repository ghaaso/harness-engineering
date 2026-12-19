//! The 22 cases of `.claude/hooks/floor-gate.test.mjs`. `oracle.json` holds each case as steps (the fixture, the
//! helpers, the stops) and, for each stop, what the JavaScript hook did: exit code, standard output and the log
//! lines it appended (`oracle-gen.mjs` wrote them; never computed by the Rust). Each test builds the same fixture,
//! runs this program's gate on the same input and compares.

use super::Gate;
use serde_json::{Map, Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

const ORACLE: &str = include_str!("oracle.json");
static N: AtomicUsize = AtomicUsize::new(0);

fn put(p: &Path, text: &str) {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).unwrap_or_default();
    }
    fs::write(p, text).unwrap_or_default();
}

fn lines(items: &[Value]) -> String {
    items.iter().map(|l| format!("{l}\n")).collect()
}

fn list(v: &Value, key: &str) -> Vec<Value> {
    v.get(key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// One fixture as the test file's `fixture()` makes it.
struct Fx {
    repo: PathBuf,
    proj: PathBuf,
}

impl Fx {
    fn new(spec: &Value) -> Self {
        let n = N.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("floor-gate-rs-{}-{n}", std::process::id()));
        fs::remove_dir_all(&dir).unwrap_or_default();
        let repo = dir.join("repo");
        let hooks = repo.join(".claude").join("hooks");
        fs::create_dir_all(&hooks).unwrap_or_default();
        put(&hooks.join("floor-gate.mjs"), "// the JavaScript hook\n");
        if spec.get("countGate") == Some(&Value::Bool(true)) {
            put(&hooks.join("count-gate.mjs"), "// the JavaScript hook\n");
        }
        let b = repo.join("research-tree").join("build");
        fs::create_dir_all(b.join("rust-handback")).unwrap_or_default();
        if spec.get("plan") == Some(&Value::Bool(true)) {
            fs::create_dir_all(b.join("rust-plan")).unwrap_or_default();
            for r in list(spec, "rows") {
                let unit = r.get("unit").and_then(Value::as_str).unwrap_or_default();
                put(
                    &b.join("rust-plan").join(format!("{unit}.json")),
                    &r.to_string(),
                );
            }
        }
        let text = |k: &str| {
            spec.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        put(&b.join("RUST-TOP-STATE.md"), &text("state"));
        put(&b.join("WIDTHS.md"), &text("widths"));
        for h in list(spec, "handbacks") {
            let h = h.as_str().unwrap_or_default();
            put(&b.join("rust-handback").join(format!("{h}.md")), "done\n");
        }
        put(
            &repo.join(".harness").join("landings.jsonl"),
            &lines(&list(spec, "landings")),
        );
        let log = list(spec, "unitLog");
        if !log.is_empty() {
            put(
                &repo.join(".claude").join("logs").join("unit-gate.jsonl"),
                &lines(&log),
            );
        }
        let mangled: String = repo
            .to_string_lossy()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let proj = dir
            .join("home")
            .join(".claude")
            .join("projects")
            .join(mangled);
        fs::create_dir_all(&proj).unwrap_or_default();
        Self { repo, proj }
    }

    fn helper(&self, h: &Value) {
        let n = N.fetch_add(1, Ordering::SeqCst);
        let sid = h.get("sid").and_then(Value::as_str).unwrap_or_default();
        let d = self.proj.join(sid).join("subagents");
        let id = format!("a{n:016x}");
        put(
            &d.join(format!("agent-{id}.jsonl")),
            "{\"type\":\"user\"}\n",
        );
        let finished = h.get("finished") == Some(&Value::Bool(true));
        let mut meta = json!({ "description": h.get("desc"), "toolUseId": format!("toolu_{id}"), "spawnDepth": 1 });
        if finished && let Some(m) = meta.as_object_mut() {
            m.insert("finished".to_owned(), Value::Bool(true));
        }
        put(&d.join(format!("agent-{id}.meta.json")), &meta.to_string());
        if finished
            && let Ok(f) = fs::File::options()
                .write(true)
                .open(d.join(format!("agent-{id}.jsonl")))
        {
            let t = SystemTime::now()
                .checked_sub(Duration::from_secs(60))
                .unwrap_or(SystemTime::UNIX_EPOCH);
            f.set_modified(t).unwrap_or_default();
        }
    }

    fn log_len(&self) -> usize {
        self.log_lines().len()
    }

    fn log_lines(&self) -> Vec<Value> {
        let p = self
            .repo
            .join(".claude")
            .join("logs")
            .join("floor-gate")
            .join("log.jsonl");
        fs::read_to_string(p)
            .unwrap_or_default()
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect()
    }

    /// One run: exit code, standard output, the log lines appended (without `t`; an error line without `why`).
    fn run(&self, input: &[u8]) -> Value {
        let before = self.log_len();
        let gate = Gate::new(self.repo.clone(), self.repo.clone());
        let (code, out, _) = gate.outcome(input, 1_700_000_000_000).parts();
        let log: Vec<Value> = self
            .log_lines()
            .into_iter()
            .enumerate()
            .filter(|(i, _)| *i >= before)
            .map(|(_, mut l)| {
                if let Some(o) = l.as_object_mut() {
                    o.remove("t");
                    if o.get("ev").and_then(Value::as_str) == Some("error") {
                        o.remove("why");
                    }
                }
                l
            })
            .collect();
        json!({ "code": code, "out": out, "log": log })
    }

    fn stop(&self, s: &Value) -> Value {
        let sid = s.get("sid").and_then(Value::as_str).unwrap_or_default();
        let mut input = Map::new();
        input.insert("session_id".to_owned(), json!(sid));
        input.insert(
            "transcript_path".to_owned(),
            json!(self.proj.join(format!("{sid}.jsonl")).to_string_lossy()),
        );
        input.insert("cwd".to_owned(), json!(self.repo.to_string_lossy()));
        input.insert("hook_event_name".to_owned(), json!("Stop"));
        input.insert(
            "stop_hook_active".to_owned(),
            s.get("active").cloned().unwrap_or(Value::Bool(false)),
        );
        self.run(Value::Object(input).to_string().as_bytes())
    }
}

/// Walks one case of `oracle.json`, comparing every run with the JavaScript's.
fn case(name: &str) {
    let all: Value = serde_json::from_str(ORACLE).unwrap_or(Value::Null);
    let steps = all
        .get("cases")
        .and_then(|c| c.get(name))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    assert!(!steps.is_empty(), "no case {name} in oracle.json");
    let mut fx: Option<Fx> = None;
    let mut runs = 0usize;
    for (k, step) in steps.iter().enumerate() {
        if let Some(spec) = step.get("fixture") {
            fx = Some(Fx::new(spec));
            continue;
        }
        assert!(fx.is_some(), "{name}: step {k} before a fixture");
        let Some(f) = fx.as_ref() else {
            return;
        };
        if let Some(h) = step.get("helper") {
            f.helper(h);
            continue;
        }
        let raw = step.get("raw").and_then(Value::as_str);
        assert!(
            step.get("stop").is_some() || raw.is_some(),
            "{name}: step {k} unknown"
        );
        let got = step
            .get("stop")
            .map_or_else(|| f.run(raw.unwrap_or_default().as_bytes()), |s| f.stop(s));
        assert_eq!(
            got,
            step.get("expect").cloned().unwrap_or_default(),
            "{name}: step {k}"
        );
        runs = runs.saturating_add(1);
    }
    assert!(runs > 0, "{name}: no runs");
}

#[test]
fn t01_scope_top_blocked() {
    case("t01_scope_top_blocked");
}
#[test]
fn t02_scope_other_session() {
    case("t02_scope_other_session");
}
#[test]
fn t03_scope_no_plan() {
    case("t03_scope_no_plan");
}
#[test]
fn t04_scope_no_session_line() {
    case("t04_scope_no_session_line");
}
#[test]
fn t05_needs_landed() {
    case("t05_needs_landed");
}
#[test]
fn t06_needs_undone() {
    case("t06_needs_undone");
}
#[test]
fn t07_needs_failed_and_exit_6() {
    case("t07_needs_failed_and_exit_6");
}
#[test]
fn t08_needs_handed_back() {
    case("t08_needs_handed_back");
}
#[test]
fn t09_started_unit_log() {
    case("t09_started_unit_log");
}
#[test]
fn t10_started_other_session() {
    case("t10_started_other_session");
}
#[test]
fn t11_started_helper() {
    case("t11_started_helper");
}
#[test]
fn t12_done() {
    case("t12_done");
}
#[test]
fn t13_hold_number() {
    case("t13_hold_number");
}
#[test]
fn t14_hold_all_and_other() {
    case("t14_hold_all_and_other");
}
#[test]
fn t15_slot_limit() {
    case("t15_slot_limit");
}
#[test]
fn t16_lane_at_width() {
    case("t16_lane_at_width");
}
#[test]
fn t17_lane_by_row() {
    case("t17_lane_by_row");
}
#[test]
fn t18_bad_widths() {
    case("t18_bad_widths");
}
#[test]
fn t19_eight_blocks() {
    case("t19_eight_blocks");
}
#[test]
fn t20_new_chain() {
    case("t20_new_chain");
}
#[test]
fn t21_count_gate_missing() {
    case("t21_count_gate_missing");
}
#[test]
fn t22_unreadable_and_other_events() {
    case("t22_unreadable_and_other_events");
}

/// The patterns on the cases their regular expressions decide at the edges (expected values from Node's regex).
#[test]
fn patterns_at_their_edges() {
    use super::text;
    assert_eq!(
        text::session_of("x\r\nsession ABCDEF12 y").as_deref(),
        Some("abcdef12")
    );
    assert_eq!(text::session_of("Session abcdef123"), None);
    assert_eq!(text::rust_tail("a: Rust\tx y"), Some("x y"));
    assert_eq!(text::rust_tail("a: rustx"), None);
    assert_eq!(text::rust_tail("a: rust x\nb"), None);
    assert_eq!(text::hold_words("Hold : 5"), None);
    assert_eq!(text::hold_words("Hold  : 5"), Some(Vec::new()));
    assert_eq!(text::hold_words("-Hold a: 5"), None);
    assert_eq!(
        text::hold_words("* Hold a,b c: 5"),
        Some(vec!["a".to_owned(), "b".to_owned(), "c".to_owned()])
    );
    assert!(text::names_lane("build-invariant: rust l1*", "rust l1"));
    assert!(!text::names_lane("build-invariant: rust l10*", "rust l1"));
    assert_eq!(
        text::width_line("  width \"a\" b\" 3 (WIDTHS.md line 7)"),
        Some(("a\" b".to_owned(), 3.0))
    );
    assert_eq!(
        text::status_head(
            "count gate: session s: 2 helpers running, 1 pending, 0 x; limit 9; limit 20 (c)"
        ),
        Some((2.0, 1.0, 20.0))
    );
}
