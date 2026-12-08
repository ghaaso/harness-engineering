//! ts-S4, every session listed and the find text (R-101, R-099, R-090): the page's 24-hour cut holds for the sessions
//! drawn in full, and a light list covers every session of the projects read.
//!
//! 1. A session he started 6 days ago is listed among the older sessions with its last record over its tree, the
//!    session under it counted; a session no record says who started is in the not-known count; every session read is
//!    on Now, under a listed session or in that count.
//! 2. The find text of every session read: its title, its first message cut to 400 characters, its last report.
//! 3. A second start (the cache saved and loaded) parses only the file changed between the runs and gives the same list.
//! 4. Each source removed: no store gives both not known; no desktop app tools gives the last report not known for want
//!    of them, the list unchanged. The fixture holds no hook logs, no app records and no briefs: the list rests on none.
//!
//! The store is made here, under the system's temp folder, in the layout Claude Code keeps for any user.

use reader::cache::{Cache, cache_file_of};
use reader::error::Diag;
use reader::{Args, read_all, read_all_cached};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use truth::said::{DaySaid, FindText, OlderSession, Under};
use truth::{Known, Source, Starter, Why};

type Res<T> = Result<T, String>;

/// 2026-12-08T12:00:00Z.
const NOW: f64 = 1_796_731_200_000.0;
const A: &str = "aaaaaaaa-1111-4111-8111-111111111111";
const B: &str = "bbbbbbbb-2222-4222-8222-222222222222";
const C: &str = "cccccccc-3333-4333-8333-333333333333";
const D: &str = "dddddddd-4444-4444-8444-444444444444";

fn io(e: &std::io::Error) -> String {
    e.to_string()
}

fn typed(sid: &str, t: &str, text: &str) -> Value {
    json!({"type": "user", "turnOrigin": "human", "sessionId": sid, "timestamp": t,
        "message": {"role": "user", "content": text}})
}

fn brief(sid: &str, t: &str, text: &str) -> Value {
    json!({"type": "user", "sessionId": sid, "timestamp": t, "message": {"role": "user", "content": text}})
}

fn reply(t: &str, id: &str, report: Option<&str>) -> Value {
    let mut content = vec![json!({"type": "text", "text": "Done."})];
    if let Some(r) = report {
        content.push(
            json!({"type": "tool_use", "id": format!("wr_{id}"), "name": "mcp__s__wrap_up",
            "input": {"recap": r}}),
        );
    }
    json!({"type": "assistant", "timestamp": t, "message": {"id": id, "model": "claude-opus-5-5",
        "stop_reason": "end_turn", "usage": {"input_tokens": 10, "output_tokens": 5}, "content": content}})
}

fn title(sid: &str, t: &str) -> Value {
    json!({"type": "custom-title", "customTitle": t, "sessionId": sid})
}

fn jsonl(lines: &[Value]) -> String {
    lines.iter().map(|v| format!("{v}\n")).collect()
}

/// A made-up home: A he started 6 days ago and B it launched, C he started today, D 5 days ago with no record of who
/// started it. With `reports`, A and C end with a closing report of the desktop app's tool.
struct Store {
    root: PathBuf,
    args: Args,
    home: PathBuf,
    c: PathBuf,
}

impl Store {
    fn new(name: &str, reports: bool) -> Res<Self> {
        let root = std::env::temp_dir().join(format!("ts-s4-{name}-{}", std::process::id()));
        if root.exists() {
            std::fs::remove_dir_all(&root).map_err(|e| io(&e))?;
        }
        let home = root.join("home");
        let project = home.join(".claude").join("projects").join("C--w");
        std::fs::create_dir_all(&project).map_err(|e| io(&e))?;
        let report = |r: &'static str| reports.then_some(r);
        let file = |id: &str| project.join(format!("{id}.jsonl"));
        let write = |p: &Path, text: &str| std::fs::write(p, text).map_err(|e| io(&e));
        write(
            &file(A),
            &jsonl(&[
                title(A, "genetics reading"),
                typed(A, "2026-12-02T09:00:00.000Z", "read the genetics texts"),
                reply(
                    "2026-12-02T09:30:00.000Z",
                    "a1",
                    report("Read three texts."),
                ),
            ]),
        )?;
        let launch = json!({"type": "derived-from", "sessionId": B,
            "sessions": [{"via": "launch", "id": A, "started": B}]});
        write(
            &file(B),
            &jsonl(&[
                launch,
                brief(B, "2026-12-02T09:10:00.000Z", "collect: the texts"),
                reply("2026-12-02T09:40:00.000Z", "b1", None),
            ]),
        )?;
        let c = file(C);
        write(
            &c,
            &jsonl(&[
                title(C, "today work"),
                typed(C, "2026-12-08T11:00:00.000Z", "go on"),
                reply("2026-12-08T11:05:00.000Z", "c1", report("Went on.")),
            ]),
        )?;
        write(
            &file(D),
            &jsonl(&[
                brief(D, "2026-12-03T08:00:00.000Z", &"w".repeat(1_000)),
                reply("2026-12-03T08:20:00.000Z", "d1", None),
            ]),
        )?;
        let repo = root.join("repo");
        let args = Args {
            now: NOW,
            home: home.clone(),
            logs: repo.join(".claude").join("logs"),
            repo,
            folders: Vec::new(),
        };
        Ok(Self {
            root,
            args,
            home,
            c,
        })
    }

    fn remove(self) -> Res<()> {
        std::fs::remove_dir_all(&self.root).map_err(|e| io(&e))
    }
}

fn day_of(json: &str) -> Res<DaySaid> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

fn fresh(args: &Args) -> Res<String> {
    let data = read_all(args, &mut Diag::default()).map_err(|e| e.to_string())?;
    serde_json::to_string(&data).map_err(|e| e.to_string())
}

fn older(day: &DaySaid) -> Res<Vec<OlderSession>> {
    match &day.older {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Ok(value.clone()),
        Known::NotKnown { why } => Err(format!("older not known: {why:?}")),
    }
}

fn find(day: &DaySaid) -> Res<Vec<FindText>> {
    match &day.find {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Ok(value.clone()),
        Known::NotKnown { why } => Err(format!("find not known: {why:?}")),
    }
}

fn value<T: Clone>(k: &Known<T>) -> Option<T> {
    match k {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Some(value.clone()),
        Known::NotKnown { .. } => None,
    }
}

fn ms(iso: &str) -> Res<f64> {
    let t = reader::js::parse_time(iso);
    if t.is_finite() {
        Ok(t)
    } else {
        Err(format!("not a time: {iso}"))
    }
}

#[test]
fn a_session_he_started_six_days_ago_is_listed_with_its_last_record_and_every_session_is_reached()
-> Res<()> {
    let s = Store::new("older", true)?;
    let json = fresh(&s.args)?;
    let day = day_of(&json)?;
    let list = older(&day)?;
    let ids: Vec<&str> = list.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(ids, vec!["aaaaaaaa"], "the older top sessions: {list:?}");
    let a = list.first().ok_or("no older session")?;
    assert_eq!(a.title, "genetics reading");
    assert_eq!(a.first_ms.to_bits(), ms("2026-12-02T09:00:00Z")?.to_bits());
    // its last record over its tree: B's, which it launched
    assert_eq!(a.last_ms.to_bits(), ms("2026-12-02T09:40:00Z")?.to_bits());
    assert_eq!(value(&a.starter), Some(Starter::You));
    assert_eq!(
        value(&a.under),
        Some(Under {
            sessions: 1,
            layers: 1
        })
    );
    assert_eq!(
        value(&day.older_not_known),
        Some(1),
        "D: no record says who started it"
    );
    // every session read: C on Now, A listed, B under A, D counted
    let data: Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let on_now: Vec<&str> = data
        .get("sessions")
        .and_then(Value::as_array)
        .ok_or("no sessions")?
        .iter()
        .filter_map(|x| x.get("id").and_then(Value::as_str))
        .collect();
    assert_eq!(on_now, vec!["cccccccc"]);
    s.remove()
}

#[test]
fn every_session_read_has_its_find_text() -> Res<()> {
    let s = Store::new("find", true)?;
    let day = day_of(&fresh(&s.args)?)?;
    let texts = find(&day)?;
    let mut ids: Vec<&str> = texts.iter().map(|f| f.session.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(ids, vec!["aaaaaaaa", "bbbbbbbb", "cccccccc", "dddddddd"]);
    let of = |id: &str| texts.iter().find(|f| f.session == id).cloned();
    let a = of("aaaaaaaa").ok_or("no A")?;
    assert_eq!(value(&a.title).as_deref(), Some("genetics reading"));
    assert_eq!(
        value(&a.first_message).as_deref(),
        Some("read the genetics texts")
    );
    assert_eq!(value(&a.last_report).as_deref(), Some("Read three texts."));
    // the first message is cut to 400 characters; a session with no title and no report says so
    let d = of("dddddddd").ok_or("no D")?;
    assert_eq!(
        value(&d.first_message).map(|t| t.chars().count()),
        Some(400)
    );
    assert!(matches!(d.title, Known::NotKnown { why: Why::NoRecord }));
    assert!(matches!(
        d.last_report,
        Known::NotKnown { why: Why::NoRecord }
    ));
    s.remove()
}

#[test]
fn a_second_start_parses_only_the_changed_file_and_gives_the_same_list() -> Res<()> {
    let s = Store::new("start", true)?;
    let file = cache_file_of(&s.home);
    let mut cache = Cache::default();
    read_all_cached(&s.args, &mut cache, &mut Diag::default()).map_err(|e| e.to_string())?;
    cache.save(&file).map_err(|e| e.to_string())?;
    drop(cache);
    let mut text = std::fs::read_to_string(&s.c).map_err(|e| io(&e))?;
    text.push_str(&jsonl(&[typed(
        C,
        "2026-12-08T11:30:00.000Z",
        "and the rest",
    )]));
    std::fs::write(&s.c, text).map_err(|e| io(&e))?;
    let mut d = Diag::default();
    let mut cache = Cache::load(&file, &mut d);
    let got = read_all_cached(&s.args, &mut cache, &mut d).map_err(|e| e.to_string())?;
    assert_eq!(cache.stats().files_parsed, 1, "only C changed");
    let got = day_of(&serde_json::to_string(&got).map_err(|e| e.to_string())?)?;
    let want = day_of(&fresh(&s.args)?)?;
    assert_eq!(got.older, want.older);
    assert_eq!(got.older_not_known, want.older_not_known);
    assert_eq!(got.find, want.find);
    assert_eq!(older(&got)?.len(), 1);
    s.remove()
}

#[test]
fn with_each_source_removed_what_rests_on_it_is_not_known() -> Res<()> {
    // no store: nothing is listed, and that is not known, never an empty list
    let s = Store::new("nostore", true)?;
    std::fs::remove_dir_all(s.home.join(".claude")).map_err(|e| io(&e))?;
    let day = day_of(&fresh(&s.args)?)?;
    assert!(
        matches!(day.older, Known::NotKnown { .. }),
        "{:?}",
        day.older
    );
    assert!(matches!(day.find, Known::NotKnown { .. }), "{:?}", day.find);
    assert!(matches!(day.older_not_known, Known::NotKnown { .. }));
    s.remove()?;
    // no desktop app tools in any session: the last report is not known for want of them; the list stands
    let s = Store::new("notools", false)?;
    let day = day_of(&fresh(&s.args)?)?;
    assert_eq!(older(&day)?.len(), 1);
    let a = find(&day)?
        .into_iter()
        .find(|f| f.session == "aaaaaaaa")
        .ok_or("no A")?;
    assert!(matches!(
        a.last_report,
        Known::NotKnown {
            why: Why::SourceAbsent {
                source: Source::AppTools
            }
        }
    ));
    assert_eq!(
        value(&a.first_message).as_deref(),
        Some("read the genetics texts")
    );
    s.remove()
}
