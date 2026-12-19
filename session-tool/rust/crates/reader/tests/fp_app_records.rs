//! fp-R1 oracle: the app records of the first-page fixture equal what `measure.mjs` reads from them (its lines 3 and
//! 22 to 34), record for record; a record that does not parse is counted; the folder is found per user (R-052, R-091).

use reader::app_records::{AppIndex, AppRecord, TurnSummary, read_records, record_folders};
use reader::error::Diag;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

type Res = Result<(), Box<dyn std::error::Error>>;

const FIXTURE: &str = "C:/rust-work/fixtures/20261201T1802Z-fp";

/// `measure.mjs`'s walk and field reading, run by node on the same folder.
const ORACLE_JS: &str = r#"
const { readFileSync, readdirSync } = require('node:fs'); const { join } = require('node:path');
const out = [];
(function walk(d, depth) { let L = []; try { L = readdirSync(d, { withFileTypes: true }); } catch { return; }
  for (const e of L) { const p = join(d, e.name);
    if (e.isDirectory()) { if (depth < 3) walk(p, depth + 1); continue; }
    if (!/^local_.*\.json$/.test(e.name)) continue;
    let o; try { o = JSON.parse(readFileSync(p, 'utf8')); } catch { continue; }
    out.push({ file: p.replace(/\\/g, '/'), local: o.sessionId || '', cli: o.cliSessionId || '', lastCli: o.lastAssistantCliSessionId || '',
      title: o.title || '', created: o.createdAt || 0, activity: o.lastActivityAt || 0, edge: o.lastTurnEdgeAt || 0,
      archived: !!o.isArchived, archAt: o.archiveSetAtMs || 0, spawnedFrom: (o.spawnedFrom && o.spawnedFrom.sessionId) || '',
      post: o.postTurnSummary ? { cat: o.postTurnSummary.status_category || '', detail: o.postTurnSummary.status_detail || '', needs: !!o.postTurnSummary.needs_action } : null });
  } })(process.argv[1], 0);
process.stdout.write(JSON.stringify(out));
"#;

fn fixture_app_root() -> PathBuf {
    Path::new(FIXTURE).join("home/AppData/Local")
}

fn oracle(folder: &Path) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let out = Command::new("node")
        .args(["-e", ORACLE_JS])
        .arg(folder)
        .output()?;
    assert!(
        out.status.success(),
        "oracle failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    match serde_json::from_slice(&out.stdout)? {
        Value::Array(list) => Ok(list),
        other => Err(format!("oracle did not print a list: {other}").into()),
    }
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("<missing>")
}

fn number(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(f64::NAN)
}

#[test]
fn the_fixture_records_equal_the_measure_list() -> Res {
    let roots = record_folders(&fixture_app_root());
    assert_eq!(roots.len(), 1, "one profile in the fixture: {roots:?}");
    let mut diag = Diag::default();
    let mut records = read_records(&roots, &mut diag);
    let first = roots.first().ok_or("no profile folder")?;
    let mut expected = oracle(first)?;
    assert!(!expected.is_empty(), "the oracle read no records");
    assert_eq!(records.len(), expected.len(), "number of records");
    assert_eq!(diag.skipped, 0, "{:?}", diag.notes);
    records.sort_by(|a, b| a.file.cmp(&b.file));
    expected.sort_by(|a, b| text(a, "file").cmp(text(b, "file")));
    for (r, e) in records.iter().zip(&expected) {
        assert_eq!(r.file, text(e, "file"));
        assert_eq!(r.local, text(e, "local"), "{}", r.file);
        assert_eq!(r.cli, text(e, "cli"), "{}", r.file);
        assert_eq!(r.last_cli, text(e, "lastCli"), "{}", r.file);
        assert_eq!(r.title, text(e, "title"), "{}", r.file);
        assert_eq!(r.spawned_from, text(e, "spawnedFrom"), "{}", r.file);
        assert_eq!(
            r.archived,
            e.get("archived").and_then(Value::as_bool).unwrap_or(false),
            "{}",
            r.file
        );
        for (got, key) in [
            (r.created_ms, "created"),
            (r.last_activity_ms, "activity"),
            (r.last_turn_edge_ms, "edge"),
            (r.archived_ms, "archAt"),
        ] {
            assert!((got - number(e, key)).abs() < 0.5, "{key} of {}", r.file);
        }
        let want = e.get("post").filter(|p| !p.is_null()).map(|p| TurnSummary {
            category: text(p, "cat").to_string(),
            detail: text(p, "detail").to_string(),
            needs_action: p.get("needs").and_then(Value::as_bool).unwrap_or(false),
        });
        assert_eq!(r.summary, want, "{}", r.file);
    }
    assert!(
        records.iter().any(|r| !r.spawned_from.is_empty()),
        "the fixture has spawned sessions"
    );
    assert!(
        records
            .iter()
            .any(|r| r.summary.as_ref().is_some_and(|s| s.needs_action))
    );
    Ok(())
}

#[test]
fn the_index_finds_records_by_both_ids() -> Res {
    let roots = record_folders(&fixture_app_root());
    let records = read_records(&roots, &mut Diag::default());
    let index = AppIndex::new(&records);
    assert!(!index.by_local.is_empty() && !index.by_cli.is_empty());
    for (local, at) in &index.by_local {
        assert_eq!(records.get(*at).map(|r| &r.local), Some(local));
    }
    for (cli, at) in &index.by_cli {
        let r = records.get(*at).ok_or("index points outside the list")?;
        assert!(&r.cli == cli || &r.last_cli == cli);
    }
    Ok(())
}

fn scratch(name: &str) -> Result<PathBuf, std::io::Error> {
    let dir = std::env::temp_dir().join(format!("fp-r1-{name}-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn a_record_that_does_not_parse_is_counted_not_dropped_silently() -> Res {
    let root = scratch("bad")?;
    let sessions = root.join("Claude-Data/some-other-profile/claude-code-sessions/a/b");
    std::fs::create_dir_all(&sessions)?;
    std::fs::write(
        sessions.join("local_good.json"),
        r#"{"sessionId":"local_1","cliSessionId":"c1"}"#,
    )?;
    std::fs::write(sessions.join("local_bad.json"), "{ not json")?;
    std::fs::write(sessions.join("local_array.json"), "[1]")?;
    std::fs::write(sessions.join("other.json"), "{ not read at all")?;
    let folders = record_folders(&root);
    assert_eq!(folders.len(), 1, "a profile of any name is found");
    let mut diag = Diag::default();
    let records: Vec<AppRecord> = read_records(&folders, &mut diag);
    assert_eq!(records.len(), 1);
    assert_eq!(records.first().map(|r| r.cli.as_str()), Some("c1"));
    assert_eq!(diag.skipped, 2, "{:?}", diag.notes);
    assert!(diag.notes.iter().any(|n| n.contains("local_bad.json")));
    std::fs::remove_dir_all(&root)?;
    Ok(())
}

#[test]
fn a_missing_app_folder_gives_no_folders() -> Res {
    let root = scratch("none")?;
    assert!(record_folders(&root).is_empty());
    std::fs::remove_dir_all(&root)?;
    Ok(())
}

#[test]
fn no_profile_name_is_in_the_code() {
    let source = include_str!("../src/app_records.rs");
    assert!(
        !source.contains("claude_pzs8"),
        "a profile name is in the source"
    );
}
