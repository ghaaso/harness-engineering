//! Unit cases of the rule family's matchers; each expected value is what the JavaScript hook's own pattern gives on
//! the same input (the hook's test file, run by the oracle, is the judge of the whole program).

use super::super::shell;
use super::text;
use super::{classify, plan_steps};
use std::path::Path;

#[test]
fn migration_text_is_read_as_the_javascript_reads_it() {
    assert!(text::is_migration_text(
        "see docs/program/monitor/round9/rust/x"
    ));
    assert!(text::is_migration_text("ROUND9\\\\Migration/SRS.md"));
    assert!(!text::is_migration_text("round9/rust-x"));
    assert!(text::is_migration_text("work in C:/rust-work/units"));
    assert!(!text::is_migration_text("xC:/rust-work"));
    assert!(text::is_migration_text("step 3.1 of the Rust move"));
    assert!(!text::is_migration_text("step 3.7 of the Rust move"));
    assert!(!text::is_migration_text("step 3.1 of the rusty move"));
}

#[test]
fn kinds_and_steps() {
    assert_eq!(text::kind_of("  Build-Invariant : x"), "build-invariant");
    assert_eq!(text::kind_of("build x: y"), "");
    assert_eq!(text::step_of("a Step  1.3, b").as_deref(), Some("1.3"));
    assert_eq!(text::step_of("step 1.31"), None);
}

#[test]
fn md_paths_back_off_to_the_last_md() {
    assert_eq!(
        text::md_paths("read a/briefs/X.md, then b.md.txt and c.md-d.md"),
        vec!["a/briefs/X.md", "b.md", "c.md-d.md"]
    );
    assert!(text::is_brief_path("x/briefs/a.md"));
    assert!(text::is_brief_path("x/MY-BRIEF-2.md"));
    assert!(!text::is_brief_path("docs/PLAN.md"));
}

#[test]
fn cargo_errors_are_counted_per_line() {
    let out = "error[E0308]: a\n  src/a.rs:1:2: error: b\nwarning: c\nerror[E12]: d\nerror: e";
    assert_eq!(text::error_count(out), 3);
    assert_eq!(
        text::cargo_sub("x && cargo +nightly Clippy -p a").as_deref(),
        Some("clippy")
    );
    assert_eq!(text::cargo_sub("cargo tests"), None);
    assert_eq!(
        text::env_line("ok\nLINK : fatal error LNK1104: cannot open\nnext").as_deref(),
        Some("LINK : fatal error LNK1104: cannot open")
    );
    assert_eq!(text::env_line("os error 52"), None);
}

#[test]
fn check_ids_keep_their_order() {
    assert_eq!(
        text::check_ids(
            "C-001, xC-002, C-0033, FM-05.refuse FM-06.Loop FM-07.class",
            true,
            true
        ),
        vec!["C-001", "FM-05.refuse", "FM-07.class"]
    );
    assert!(text::has_tokens_line("| calls 40 | tokens 3.10 M |"));
    assert!(!text::has_tokens_line("| calls 40 | tokens M |"));
}

#[test]
fn paths_are_classed() {
    let c = classify(Path::new(
        "C:\\X\\docs\\program\\monitor\\round9\\migration\\SRS.md",
    ));
    assert_eq!(c.floor.as_deref(), Some("srs.md"));
    assert_eq!(c.top, "c:/x");
    let c = classify(Path::new(
        "c:/x/docs/program/monitor/round9/migration/checks/run.mjs",
    ));
    assert_eq!(c.check_code.as_deref(), Some("checks/run.mjs"));
    let c = classify(Path::new(
        "c:/x/docs/program/monitor/round9/migration/checks/runs/a.mjs",
    ));
    assert!(!c.protected());
    let c = classify(Path::new(
        "c:/x/docs/program/monitor/round9/rust/crates/a/src/lib.rs",
    ));
    assert_eq!(c.rs.as_deref(), Some("crates/a/src/lib.rs"));
    assert!(classify(Path::new("c:/x/.claude/settings.json")).harness);
}

#[test]
fn plan_rows_give_kinds_and_skills() {
    let kinds: Vec<String> = ["build", "build-invariant", "run"]
        .map(str::to_owned)
        .to_vec();
    let rows = plan_steps(
        "| 1.3 | fences | `x` | build-invariant, Opus (or build) | R, M (N later) | y |\n| 9 | no |",
        &kinds,
    );
    assert_eq!(rows.len(), 1);
    let r = rows.first().cloned().unwrap_or_default();
    assert_eq!(r.id, "1.3");
    assert_eq!(r.kinds, vec!["build-invariant"]);
    assert_eq!(r.skills, vec!['R', 'M']);
}

#[test]
fn one_line_cuts_in_utf16_units() {
    assert_eq!(text::one_line("  a \n\t b  ", 10), "a b");
    assert_eq!(text::one_line("abcdef", 4), "abc…");
}

/// The caller's state after the cargo runs `runs` (kind, error count), as the hook's PostToolUse records them.
fn after_runs(runs: &[(&str, u64)]) -> serde_json::Value {
    let mut st = Vec::new();
    for (kind, errors) in runs {
        super::entry::record_cargo(&mut st, kind, *errors);
    }
    serde_json::Value::Object(st.into_iter().collect())
}

/// The FM-06 refusal of `cmd` after `runs`, as the hook's PreToolUse decides it.
fn fm06_after(runs: &[(&str, u64)], cmd: &str) -> Option<String> {
    shell::fm06_refusal(cmd, &shell::cargo_err_of(&after_runs(runs)))
}

#[test]
fn fm06_passes_as_the_node_tests_pass() {
    // the cases of `.claude/hooks/migration-gate.test.mjs` (r58-0044) that must pass
    assert_eq!(
        fm06_after(&[("build", 0), ("build", 0), ("build", 6)], "cargo build"),
        None
    );
    let f2 = [("clippy", 3), ("test", 5), ("clippy", 2)];
    assert_eq!(fm06_after(&f2, "cargo clippy -- -D warnings"), None);
    assert_eq!(fm06_after(&f2, "cargo test"), None);
    assert_eq!(
        fm06_after(&[("build", 3), ("build", 2)], "cargo build"),
        None
    );
    let reset = [("build", 4), ("build", 6), ("build", 6), ("build", 0)];
    assert_eq!(fm06_after(&reset, "cargo build"), None);
    // another kind's series does not count
    assert_eq!(
        fm06_after(&[("test", 5), ("test", 5), ("test", 5)], "cargo build"),
        None
    );
}

#[test]
fn fm06_refuses_as_the_node_tests_refuse() {
    let why = |runs: &[(&str, u64)], cmd: &str| fm06_after(runs, cmd).unwrap_or_default();
    assert_eq!(
        why(&[("test", 5), ("test", 5), ("test", 5)], "cargo test"),
        "FM-06: the last cargo test runs left 5, 5, 5 errors, two runs in a row without fewer; stop and report, a restart from the brief with the error added beats more repair."
    );
    assert!(
        why(&[("build", 4), ("build", 6), ("build", 6)], "cargo build")
            .contains("build runs left 4, 6, 6")
    );
    assert!(why(&[("check", 3), ("check", 3), ("check", 4)], "cargo check").starts_with("FM-06"));
    // a clean run of another kind between them does not reset this kind
    let mixed = [
        ("test", 5),
        ("check", 0),
        ("test", 5),
        ("clippy", 1),
        ("test", 7),
    ];
    assert!(why(&mixed, "cargo test").contains("test runs left 5, 5, 7"));
}

#[test]
fn fm06_series_keep_five_and_reset() {
    let runs: Vec<(&str, u64)> = (1..=7).map(|n| ("check", n)).collect();
    let st = after_runs(&runs);
    assert_eq!(
        st.get("cargoErr").and_then(|a| a.get("check")),
        Some(&serde_json::json!([3, 4, 5, 6, 7]))
    );
    let st = after_runs(&[("check", 2), ("build", 1), ("check", 0)]);
    assert_eq!(
        st.get("cargoErr"),
        Some(&serde_json::json!({ "check": [], "build": [1] }))
    );
    assert_eq!(st.get("cargo"), None);
}
