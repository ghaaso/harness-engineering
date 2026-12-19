//! The 20 cases of `.claude/hooks/hypothesis-gate.test.mjs`, and three ledgers of `tools/check-got.mjs`. Each test
//! builds the inputs `oracle-gen.mjs` built, in the same order, and compares this program's exit codes and standard
//! error with the JavaScript hook's, recorded in `oracle.json` (never computed by the Rust).

use super::Gate;
use super::got::Got;
use super::ledger;
use super::pass::sha256_hex;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, UNIX_EPOCH};

const ORACLE: &str = include_str!("oracle.json");
const SESS: &str = "abcd1234-0000-0000-0000-000000000000";
const NEURAL: &str = "docs/program/learning/MECHANISMS-NEURAL.md";
const DATA: &str = "docs/program/learning/MECHANISMS-DATA.md";
const PRE: &str = "## The graph of decisions\nD1 then D2.\n";
const POST: &str = "## Consistency across the decisions\nAll agree.\n";
const HEAD: &str = "Not reached by a graph of thoughts: a test fixture.\n";
static N: AtomicUsize = AtomicUsize::new(0);

fn oracle(path: &[&str]) -> Value {
    let all: Value = serde_json::from_str(ORACLE).unwrap_or(Value::Null);
    path.iter()
        .fold(all, |v, k| v.get(k).cloned().unwrap_or(Value::Null))
}

fn put(p: &Path, text: &str) {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).unwrap_or_default();
    }
    fs::write(p, text).unwrap_or_default();
}

fn set_time(p: &Path, secs: u64) {
    if let Ok(f) = fs::File::options().write(true).open(p) {
        f.set_modified(
            UNIX_EPOCH
                .checked_add(Duration::from_secs(secs))
                .unwrap_or(UNIX_EPOCH),
        )
        .unwrap_or_default();
    }
}

/// One fixture: a root as `setup()` makes it, and the runs made on it.
struct Fx {
    root: PathBuf,
    tp: PathBuf,
    runs: Vec<Value>,
}

impl Fx {
    fn new() -> Self {
        let n = N.fetch_add(1, Ordering::SeqCst);
        let root =
            std::env::temp_dir().join(format!("hypothesis-gate-rs-{}-{n}", std::process::id()));
        fs::remove_dir_all(&root).unwrap_or_default();
        for d in [
            "docs/program/learning",
            "docs/program/hypotheses",
            "library/journal/2026-11-25",
            "records",
        ] {
            fs::create_dir_all(root.join(d)).unwrap_or_default();
        }
        fs::create_dir_all(root.join("projects").join(SESS).join("subagents")).unwrap_or_default();
        put(
            &root.join(NEURAL),
            "# Neural\n## 9. Message passing\n**9.5 Can.** text\n## 11. Over-squashing\n**11.2 Cannot.** text\n",
        );
        put(
            &root.join(DATA),
            "# Data\n## 4. Structure\n**4.3 Relational.** text\n## 6. Leakage\n**6.1 Time.** text\n",
        );
        put(&root.join("records").join("r.md"), "a record\n");
        put(
            &root.join("library/journal/2026-11-25/r58.jsonl"),
            "{\"id\":\"r58-0100\",\"kind\":\"ruling\",\"status\":\"owner\",\"claim\":\"passed\"}\n{\"id\":\"r58-0101\",\"kind\":\"fact\",\"status\":\"measured\",\"claim\":\"not a ruling\"}\n",
        );
        let tp = root.join("projects").join(format!("{SESS}.jsonl"));
        Self {
            root,
            tp,
            runs: Vec::new(),
        }
    }

    fn gate(&self) -> Gate {
        Gate {
            root: self.root.clone(),
            cwd: self.root.clone(),
            got: Got {
                loaded: Ok(()),
                projects: self.root.join("projects"),
            },
        }
    }

    fn record(&mut self, bytes: &[u8]) {
        let (code, _, err) = self.gate().outcome(bytes).parts();
        self.runs.push(json!([code, err]));
    }

    fn run_with(&mut self, tool: &str, input: Value, extra: &[(&str, Value)]) {
        let mut j = json!({
            "session_id": SESS,
            "transcript_path": self.tp.display().to_string(),
            "hook_event_name": "PreToolUse",
            "tool_name": tool,
            "tool_input": null,
        });
        if let Some(m) = j.as_object_mut() {
            m.insert("tool_input".to_owned(), input);
            for (k, v) in extra {
                m.insert((*k).to_owned(), v.clone());
            }
        }
        self.record(j.to_string().as_bytes());
    }

    fn run(&mut self, tool: &str, input: Value) {
        self.run_with(tool, input, &[]);
    }

    fn hyp(&self, name: &str) -> PathBuf {
        self.root
            .join("docs")
            .join("program")
            .join("hypotheses")
            .join(name)
    }

    fn hyp1(&self) -> String {
        self.hyp("DATA-HYPOTHESIS-1.md").display().to_string()
    }

    fn write_doc(&mut self, content: &str) {
        let p = self.hyp1();
        self.run("Write", json!({"file_path": p, "content": content}));
    }

    fn pass(&self, name: &str, ruling: &str, text: &str) {
        let p = self.hyp(name);
        put(&p, text);
        let sha = sha256_hex(&fs::read(&p).unwrap_or_default());
        put(
            &self.hyp(&format!("{name}.pass.json")),
            &json!({"ruling": ruling, "sha256": sha, "words": "passed"}).to_string(),
        );
    }

    fn check(&self, name: &str) {
        assert_eq!(
            Value::Array(self.runs.clone()),
            oracle(&["tests", name]),
            "{name}"
        );
    }
}

fn block(id: &str, over: &[(&str, Option<&str>)]) -> String {
    let labels = [
        ("Depends on", "the demands"),
        ("Alternatives", "A; B"),
        ("Ruled out", "B by D 6.1"),
        ("Choice", "A"),
        ("Why", "because N 9.5"),
        ("Rests on", "N 9.5; D 4.3; record: records/r.md"),
        ("Refuted if", "a count shows X"),
    ];
    let lines: Vec<String> = labels
        .iter()
        .filter_map(|(k, v)| {
            let v = over.iter().find(|o| o.0 == *k).map_or(Some(*v), |o| o.1);
            v.map(|v| format!("**{k}.** {v}"))
        })
        .collect();
    format!("### {id}. A decision\n{}\n", lines.join("\n"))
}

fn doc_with(blocks: &[String], pre: &str, post: &str, head: &str, tail: &str) -> String {
    format!(
        "# Data hypothesis\n{head}{pre}{}{post}{tail}",
        blocks.join("\n")
    )
}

fn doc_of(blocks: &[String]) -> String {
    doc_with(blocks, PRE, POST, HEAD, "")
}

fn doc() -> String {
    doc_of(&[block("D1", &[]), block("D2", &[])])
}

fn asst(blocks: Value) -> Value {
    let mut v = json!({"parentUuid": "p", "type": "assistant", "message": {"id": "m", "role": "assistant", "content": null}});
    if let Some(c) = v.pointer_mut("/message/content") {
        *c = blocks;
    }
    v
}

fn user(results: Value) -> Value {
    let mut v =
        json!({"parentUuid": "p", "type": "user", "message": {"role": "user", "content": null}});
    if let Some(c) = v.pointer_mut("/message/content") {
        *c = results;
    }
    v
}

fn compact() -> Value {
    json!({"parentUuid": null, "type": "system", "subtype": "compact_boundary", "content": "Conversation compacted"})
}

/// `readCalls(root, { offset, via, out })`, with `err` marking each result failed.
fn read_calls(root: &Path, offset: bool, bash: bool, out: &str, err: bool) -> Vec<Value> {
    let mut lines = Vec::new();
    for (i, f) in [NEURAL, DATA].iter().enumerate() {
        let id = format!("toolu_r{i}");
        let abs = root.join(f).display().to_string().replace('/', "\\");
        let (name, input) = if bash {
            (
                "Bash",
                json!({"command": format!("cd {} && cat {f}", root.display())}),
            )
        } else if offset {
            ("Read", json!({"file_path": abs, "offset": 1, "limit": 50}))
        } else {
            ("Read", json!({"file_path": abs}))
        };
        let mut res = json!({"type": "tool_result", "tool_use_id": id, "content": out});
        if err && let Some(m) = res.as_object_mut() {
            m.insert("is_error".to_owned(), Value::Bool(true));
        }
        lines.push(asst(
            json!([{"type": "tool_use", "id": id, "name": name, "input": input}]),
        ));
        lines.push(user(json!([res])));
    }
    lines
}

fn reads(root: &Path) -> Vec<Value> {
    read_calls(root, false, false, "text", false)
}

fn write_t(p: &Path, objs: &[Value]) {
    let lines: Vec<String> = objs.iter().map(Value::to_string).collect();
    put(p, &format!("{}\n", lines.join("\n")));
}

#[test]
fn t01_write_with_no_reads_is_refused() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &[asst(json!([{"type": "text", "text": "hi"}]))]);
    fx.write_doc(&doc());
    fx.check("t01");
}

#[test]
fn t02_write_after_full_reads_passes() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &reads(&fx.root));
    fx.write_doc(&doc());
    fx.check("t02");
}

#[test]
fn t03_a_read_with_offset_is_not_full() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &read_calls(&fx.root, true, false, "text", false));
    fx.write_doc(&doc());
    fx.check("t03");
}

#[test]
fn t04_a_failed_read_does_not_count() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &read_calls(&fx.root, false, false, "text", true));
    fx.write_doc(&doc());
    fx.check("t04");
}

#[test]
fn t05_cat_counts_a_preview_does_not() {
    let mut a = Fx::new();
    write_t(&a.tp, &read_calls(&a.root, false, true, "text", false));
    a.write_doc(&doc());
    let mut b = Fx::new();
    let out = "<persisted-output>\nOutput too large (44KB).";
    write_t(&b.tp, &read_calls(&b.root, false, true, out, false));
    b.write_doc(&doc());
    a.runs.append(&mut b.runs);
    a.check("t05");
}

#[test]
fn t06_reads_before_a_compaction_do_not_count() {
    let mut a = Fx::new();
    let mut t = reads(&a.root);
    t.push(compact());
    t.push(asst(json!([{"type": "text", "text": "resumed"}])));
    write_t(&a.tp, &t);
    a.write_doc(&doc());
    let mut b = Fx::new();
    let mut t = vec![compact()];
    t.extend(reads(&b.root));
    t.push(compact());
    t.extend(reads(&b.root));
    write_t(&b.tp, &t);
    b.write_doc(&doc());
    a.runs.append(&mut b.runs);
    a.check("t06");
}

#[test]
fn t07_a_helper_is_judged_by_its_own_transcript() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &reads(&fx.root));
    let own = fx
        .root
        .join("projects")
        .join(SESS)
        .join("subagents")
        .join("agent-a1b2.jsonl");
    write_t(&own, &[asst(json!([{"type": "text", "text": "x"}]))]);
    let p = fx.hyp1();
    let extra = [("agent_id", json!("a1b2"))];
    fx.run_with("Write", json!({"file_path": p, "content": doc()}), &extra);
    write_t(&own, &reads(&fx.root));
    write_t(&fx.tp, &[]);
    fx.run_with("Write", json!({"file_path": p, "content": doc()}), &extra);
    fx.check("t07");
}

#[test]
fn t08_shell_writes_need_the_reads_reading_does_not() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &[]);
    for c in [
        "cat > docs/program/hypotheses/DATA-HYPOTHESIS-1.md <<EOF\nx\nEOF",
        "echo x >> docs/program/hypotheses/MODEL-HYPOTHESIS-a.md",
        "sed -i 's/a/b/' docs/program/hypotheses/DATA-HYPOTHESIS-1.md",
        "node -e \"fs.writeFileSync('docs/program/hypotheses/DATA-HYPOTHESIS-1.md','x')\"",
    ] {
        fx.run("Bash", json!({"command": c}));
    }
    fx.run(
        "PowerShell",
        json!({"command": "Set-Content docs\\program\\hypotheses\\DATA-HYPOTHESIS-1.md x"}),
    );
    for c in [
        "cat docs/program/hypotheses/DATA-HYPOTHESIS-1.md",
        "grep -n D1 docs/program/hypotheses/DATA-HYPOTHESIS-1.md 2>/dev/null",
        "node tools/check-hypothesis.mjs docs/program/hypotheses/DATA-HYPOTHESIS-1.md",
    ] {
        fx.run("Bash", json!({"command": c}));
    }
    fx.check("t08");
}

#[test]
fn t09_form_faults_are_named() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &reads(&fx.root));
    let reordered = block("M1", &[])
        .replacen("**Choice.** A\n", "", 1)
        .replacen("**Alternatives.**", "**Choice.** A\n**Alternatives.**", 1);
    let cases = [
        doc_of(&[block("D1", &[("Ruled out", None)])]),
        doc_of(&[block("D1", &[("Why", Some(""))])]),
        doc_of(&[block("D1", &[("Rests on", Some("my own feeling"))])]),
        doc_of(&[block("D1", &[("Why", Some("see N 9.9"))])]),
        doc_of(&[block("D1", &[("Why", Some("see D 12"))])]),
        doc_of(&[block(
            "D1",
            &[("Rests on", Some("record: records/none.md"))],
        )]),
        doc_of(&[]),
        doc_with(&[block("M1", &[])], "", POST, HEAD, ""),
        doc_with(&[block("M1", &[])], PRE, "", HEAD, ""),
        doc_of(&[reordered]),
    ];
    for text in &cases {
        fx.write_doc(text);
    }
    fx.write_doc(&doc_of(&[
        block("M1", &[("Rests on", Some("assumption"))]),
        block("M2", &[("Rests on", Some("count first: files per commit"))]),
    ]));
    fx.check("t09");
}

#[test]
fn t10_an_edit_is_judged_on_the_reads_only() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &reads(&fx.root));
    let p = fx.hyp1();
    fx.run(
        "Edit",
        json!({"file_path": p, "old_string": "a", "new_string": "**Why.**"}),
    );
    write_t(&fx.tp, &[]);
    fx.run(
        "Edit",
        json!({"file_path": p, "old_string": "a", "new_string": "b"}),
    );
    fx.check("t10");
}

#[test]
fn t11_the_form_check_as_the_command_line_gives_it() {
    let fx = Fx::new();
    let good = super::form::check(&doc(), &fx.root);
    let bad_doc = doc_with(
        &[block("D1", &[("Choice", None), ("Why", Some("N 3.3"))])],
        "",
        POST,
        HEAD,
        "",
    );
    let bad = super::form::check(&bad_doc, &fx.root);
    let as_cli = |f: &[String]| {
        if f.is_empty() {
            json!([0, "ok\n"])
        } else {
            json!([1, format!("{}\n", f.join("\n"))])
        }
    };
    assert_eq!(as_cli(&good), oracle(&["cli", "good"]));
    assert_eq!(as_cli(&bad), oracle(&["cli", "bad"]));
}

#[test]
fn t12_steps_need_the_data_pass_model_and_rented_need_both() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &[]);
    let w2 = |fx: &mut Fx, p: String| fx.run("Write", json!({"file_path": p, "content": "x"}));
    let data2 = fx
        .root
        .join("research-tree/build/data2/build.py")
        .display()
        .to_string();
    w2(&mut fx, data2.clone());
    fx.run(
        "Bash",
        json!({"command": "python C:\\research-runs\\data2\\make.py"}),
    );
    fx.pass("DATA-HYPOTHESIS-1.md", "r58-0100", &doc());
    w2(&mut fx, data2);
    fx.run(
        "Bash",
        json!({"command": "docker run -v c:/Research-Runs/data2:/w img"}),
    );
    w2(&mut fx, "C:/research-runs/model2/train.py".to_owned());
    fx.run("Bash", json!({"command": "ssh root@1.2.3.4 nvidia-smi"}));
    fx.run("Bash", json!({"command": "runpodctl create pod"}));
    fx.pass(
        "MODEL-HYPOTHESIS-1.md",
        "r58-0100",
        &doc_of(&[block("M1", &[])]),
    );
    w2(&mut fx, "C:/research-runs/model2/train.py".to_owned());
    fx.run("Bash", json!({"command": "rsync -a x host:/y"}));
    fx.check("t12");
}

#[test]
fn t13_a_pass_goes_stale_and_needs_an_owner_ruling() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &[]);
    fx.pass("DATA-HYPOTHESIS-1.md", "r58-0100", &doc());
    let a = fx
        .root
        .join("research-tree/build/data2/a.py")
        .display()
        .to_string();
    let step = |fx: &mut Fx| fx.run("Write", json!({"file_path": a, "content": "x"}));
    step(&mut fx);
    let mut text = fs::read_to_string(fx.hyp("DATA-HYPOTHESIS-1.md")).unwrap_or_default();
    text.push_str("\none more line\n");
    put(&fx.hyp("DATA-HYPOTHESIS-1.md"), &text);
    step(&mut fx);
    fx.pass("DATA-HYPOTHESIS-1.md", "r58-0101", &doc());
    step(&mut fx);
    fx.pass(
        "DATA-HYPOTHESIS-1.md",
        "r58-0100",
        &doc_of(&[block("D1", &[("Why", Some("N 7.7"))])]),
    );
    step(&mut fx);
    fx.check("t13");
}

#[test]
fn t14_helpers_and_sessions_naming_a_root_are_steps() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &[]);
    fx.run(
        "Agent",
        json!({"description": "x", "prompt": "build: write research-tree/build/data2/ingest.py"}),
    );
    fx.run(
        "mcp__ccd_session__start_session",
        json!({"title": "t", "message": "train under C:\\research-runs\\model2"}),
    );
    fx.run(
        "Agent",
        json!({"description": "x", "prompt": "read: summarise docs/program/learning"}),
    );
    fx.check("t14");
}

#[test]
fn t15_reading_the_new_work_is_never_refused() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &[]);
    for c in [
        "ls research-tree/build/data2",
        "cat C:/research-runs/model2/log.txt | tail -5",
        "grep -rn \"ssh \" research-tree/build/model2",
        "git log -- research-tree/build/data2",
        "Get-ChildItem C:\\research-runs\\data2",
    ] {
        fx.run("Bash", json!({"command": c}));
    }
    fx.check("t15");
}

#[test]
fn t16_the_running_improvement_round_is_untouched() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &[]);
    let p = fx
        .root
        .join("research-tree/build/improve/code/U2/trainlib.py")
        .display()
        .to_string();
    fx.run("Write", json!({"file_path": p, "content": "x"}));
    fx.run(
        "Edit",
        json!({"file_path": "C:/Users/User/Documents/projects/card-run-2026-11/run.sh", "old_string": "a", "new_string": "b"}),
    );
    for c in [
        "docker run --gpus all --network none -v C:/Users/User/Documents/projects/card-run-2026-11:/w img python /w/train.py",
        "cd research-tree/build/improve && node code/T3/run.mjs > units/T3/out.txt",
        "docker ps",
        "nvidia-smi",
    ] {
        fx.run("Bash", json!({"command": c}));
    }
    fx.run(
        "Agent",
        json!({"description": "u", "prompt": "run: unit U5 under research-tree/build/improve/units/U5"}),
    );
    fx.run("Glob", json!({"pattern": "**/*"}));
    fx.check("t16");
}

#[test]
fn t17_an_internal_error_passes_unless_it_names_the_new_work() {
    let mut fx = Fx::new();
    fx.record(b"{not json \"ls\"");
    fx.record(b"{not json \"python research-tree/build/model2/train.py\"");
    let want = oracle(&["tests", "t17"]);
    // The exit codes are the JavaScript's; the refusal names the parse error in serde_json's words, not V8's.
    let codes = |v: &[Value]| -> Vec<Value> {
        v.iter()
            .map(|r| r.get(0).cloned().unwrap_or(Value::Null))
            .collect()
    };
    assert_eq!(
        codes(&fx.runs),
        codes(want.as_array().map_or(&[], Vec::as_slice))
    );
    let err = fx
        .runs
        .get(1)
        .and_then(|r| r.get(1))
        .and_then(Value::as_str)
        .unwrap_or_default();
    assert!(
        err.starts_with("hypothesis gate: internal error ("),
        "{err}"
    );
}

#[test]
fn t18_a_hypothesis_needs_one_of_the_two_lines() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &reads(&fx.root));
    let base = [block("D1", &[]), block("D2", &[])];
    fx.write_doc(&doc_with(&base, PRE, POST, "", ""));
    fx.write_doc(&doc_with(
        &base,
        PRE,
        POST,
        "Not reached by a graph of thoughts:\n",
        "",
    ));
    fx.write_doc(&doc_with(
        &base,
        PRE,
        POST,
        "Not reached by a graph of thoughts: one session merged drafts.\n",
        "",
    ));
    let late = format!(
        "{}Not reached by a graph of thoughts: x.\n",
        "\n".repeat(45)
    );
    fx.write_doc(&doc_with(&base, PRE, POST, &late, ""));
    fx.check("t18");
}

/// `searchFolder(root)` of the JavaScript test, with fixed file times.
fn search_folder(root: &Path) -> PathBuf {
    let dir = root.join("search-x");
    put(&dir.join("GRAPH-PLAN.md"), "# Plan\n");
    put(&dir.join("thoughts").join("a1.md"), "a thought\n");
    put(
        &dir.join("thoughts.jsonl"),
        "{\"t\":\"thought\",\"id\":\"a1\",\"op\":\"generate\",\"part\":\"a\",\"parents\":[],\"by\":\"top session\",\"file\":\"thoughts/a1.md\",\"at\":\"2099-01-01T00:00:00Z\"}\n",
    );
    set_time(&dir.join("GRAPH-PLAN.md"), 1_577_836_800);
    set_time(&dir.join("thoughts").join("a1.md"), 1_609_459_200);
    dir
}

#[test]
fn t19_search_folder_and_its_ledger() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &reads(&fx.root));
    let dir = search_folder(&fx.root);
    let l = oracle(&["ledgers", "small"])
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let mine = ledger::ledger(&dir, &fx.root, &fx.root.join("projects"));
    assert_eq!(mine.as_deref(), Ok(l.as_str()));
    let base = [block("D1", &[]), block("D2", &[])];
    let with_sec = |body: &str, head: &str| {
        doc_with(
            &base,
            PRE,
            POST,
            head,
            &format!("\n## What was actually done\n{body}\n## After\nx\n"),
        )
    };
    fx.write_doc(&with_sec(&l.replace('\n', "  \r\n"), "Search: search-x\n"));
    fx.write_doc(&with_sec(
        &l.replacen("### Part `a`", "### Part `a` (two rounds)", 1),
        "Search: search-x\n",
    ));
    fx.write_doc(&with_sec("Every minimum is met.", "Search: search-x\n"));
    fx.write_doc(&doc_with(&base, PRE, POST, "Search: search-x\n", ""));
    fx.write_doc(&with_sec(&l, "Search: search-none\n"));
    fx.check("t19");
}

#[test]
fn t20_an_edit_is_judged_on_the_text_it_would_leave() {
    let mut fx = Fx::new();
    write_t(&fx.tp, &reads(&fx.root));
    put(&fx.hyp("DATA-HYPOTHESIS-1.md"), &doc());
    let p = fx.hyp1();
    fx.run(
        "Edit",
        json!({"file_path": p, "old_string": "All agree.", "new_string": "All agree, checked."}),
    );
    fx.run(
        "Edit",
        json!({"file_path": p, "old_string": "Not reached by a graph of thoughts: a test fixture.\n", "new_string": ""}),
    );
    fx.run(
        "MultiEdit",
        json!({"file_path": p, "edits": [{"old_string": "Not reached by a graph of thoughts: a test fixture.", "new_string": "Search: search-none"}]}),
    );
    fx.check("t20");
}

/// A graph folder with the oracle's records, its thought files and fixed times.
fn graph(root: &Path, name: &str, lines_key: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = root.join(name);
    put(&dir.join("GRAPH-PLAN.md"), "# Plan\n");
    put(
        &dir.join("thoughts.jsonl"),
        oracle(&["ledgers", lines_key]).as_str().unwrap_or_default(),
    );
    set_time(&dir.join("GRAPH-PLAN.md"), 1_577_836_800);
    for (f, body) in files {
        let p = dir.join("thoughts").join(f);
        put(&p, body);
        set_time(&p, 1_609_459_200);
    }
    dir
}

#[test]
fn ledgers_of_a_full_graph_and_a_faulty_one() {
    let fx = Fx::new();
    let ids = ["a1", "a2", "a3", "b1", "b2", "b3", "g1", "g2", "g3", "f1"];
    let bodies: Vec<(String, String)> = ids
        .iter()
        .map(|id| (format!("{id}.md"), format!("thought {id}\n")))
        .collect();
    let files: Vec<(&str, &str)> = bodies
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let dir = graph(&fx.root, "full", "fullLines", &files);
    let fwd = dir.display().to_string().replace('\\', "/");
    let back = dir.display().to_string();
    let tool = |id: &str, name: &str, input: Value| {
        vec![
            asst(json!([{"type": "tool_use", "id": id, "name": name, "input": input}])),
            user(json!([{"type": "tool_result", "tool_use_id": id, "content": "ok"}])),
        ]
    };
    let subs = fx.root.join("projects").join(SESS).join("subagents");
    write_t(
        &subs.join("agent-w1.jsonl"),
        &tool(
            "t1",
            "Write",
            json!({"file_path": format!("{fwd}/thoughts/a1.md"), "content": "x"}),
        ),
    );
    write_t(
        &subs.join("agent-w2.jsonl"),
        &tool(
            "t2",
            "Read",
            json!({"file_path": format!("{fwd}/thoughts/a3.md")}),
        ),
    );
    write_t(
        &fx.root.join("projects/sess-b/subagents/agent-w3.jsonl"),
        &tool(
            "t3",
            "Bash",
            json!({"command": format!("cat > {back}\\thoughts\\b1.md <<EOF")}),
        ),
    );
    let projects = fx.root.join("projects");
    let full = ledger::ledger(&dir, &fx.root, &projects);
    assert_eq!(
        full.as_deref(),
        Ok(oracle(&["ledgers", "full"]).as_str().unwrap_or_default())
    );
    let fdir = graph(
        &fx.root,
        "faulty",
        "faultyLines",
        &[("x1.md", ""), ("x2.md", "y\n")],
    );
    let faulty = ledger::ledger(&fdir, &fx.root, &projects);
    assert_eq!(
        faulty.as_deref(),
        Ok(oracle(&["ledgers", "faulty"]).as_str().unwrap_or_default())
    );
}
