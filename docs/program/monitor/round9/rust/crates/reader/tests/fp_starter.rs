//! The starter rule against the first-page oracle (fp-R2; FIRST-PAGE-ORCH.md (a) point 2; R-031 as changed, R-090).
//!
//! The oracle is `migration/checks/first-page-oracle.mjs` run on the first-page fixture: the approved picture's own
//! `measure.mjs` and `build.mjs`, whose `facts.json` gives each session's starter as `starterOf` worked it out (kind,
//! how it is known, and whether both records name it). Expected values come from that JavaScript run on real files,
//! never from this code (FM-01). The folder is `FP_ORACLE`, else `C:/rust-work/fp-r2-oracle/out`; its `run.json` names
//! the fixture. Made with:
//! `node first-page-oracle.mjs --fixture C:/rust-work/fixtures/20261201T1802Z-fp --out C:/rust-work/fp-r2-oracle/out`.
//!
//! The sessions and their files are the oracle's (joining a session's second file is `snapshot.rs`'s, fp-R4); the app's
//! records are read here as `measure.mjs` reads them (lines 22 to 34; the reader's own read is `app_records.rs`, fp-R1).
//! What is judged is this unit's: the `derived-from` and first-message reads of `transcript.rs`, with their lines, and
//! `starter.rs`. The planted cases of `checks/truth.mjs` (parent not known, parent guessed) are made here in a temporary
//! folder and must give not known.

use reader::embedded::parts_index;
use reader::error::Diag;
use reader::model::Launch;
use reader::starter::{StarterInput, starter_of_sessions};
use reader::transcript::{Transcript, TranscriptCtx, read_transcript};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use truth::{Known, Place, Starter, Why};

type Res<T> = Result<T, String>;

fn json(path: &Path) -> Res<Value> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn short(id: &str) -> String {
    id.trim_start_matches("local_").chars().take(8).collect()
}

/// The session files of one folder and the reads made of them.
struct Folder {
    dir: PathBuf,
    /// Full id by short id.
    ids: HashMap<String, String>,
}

impl Folder {
    fn new(dir: PathBuf) -> Res<Self> {
        let mut ids = HashMap::new();
        for e in std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let name = e
                .map_err(|e| e.to_string())?
                .file_name()
                .to_string_lossy()
                .into_owned();
            if let Some(id) = name.strip_suffix(".jsonl") {
                ids.insert(short(id), id.to_string());
            }
        }
        Ok(Self { dir, ids })
    }

    fn path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.jsonl"))
    }

    fn has_file(&self, id: &str) -> bool {
        !id.is_empty() && self.path(id).is_file()
    }

    fn read(&self, id: &str) -> Res<Transcript> {
        let px = parts_index().map_err(|e| e.to_string())?;
        let mut d = Diag::default();
        Ok(read_transcript(
            &self.path(id),
            &TranscriptCtx::default(),
            &px,
            &mut d,
        ))
    }
}

/// The starter of a session of `files` (full ids) in `folder`, with the app's starter given; `session_of` gives the
/// session a file id belongs to.
fn starter(
    folder: &Folder,
    files: &[String],
    app: Option<(&str, &Place)>,
    session_of: &dyn Fn(&str) -> Option<String>,
) -> Res<Known<Starter>> {
    let mut launches: Vec<Launch> = Vec::new();
    let mut first = None;
    for id in files {
        let t = folder.read(id)?;
        launches.extend(t.launches);
        if first.is_none() {
            first = Some(t.first_message);
        }
    }
    let first = first.flatten();
    let typed = first.as_ref().and_then(|m| m.typed_place());
    Ok(starter_of_sessions(
        &StarterInput {
            files,
            launches: &launches,
            typed_by_you: typed,
            app_starter: app,
        },
        session_of,
    ))
}

/// The app's records under a profile, as `measure.mjs` walks them (three levels deep, `local_*.json`).
fn app_records(dir: &Path, depth: u32, out: &mut Vec<(String, Value)>) {
    let Ok(list) = std::fs::read_dir(dir) else {
        return;
    };
    for e in list.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if p.is_dir() {
            if depth < 3 {
                app_records(&p, depth.saturating_add(1), out);
            }
            continue;
        }
        if name.starts_with("local_")
            && Path::new(&name)
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("json"))
            && let Ok(v) = json(&p)
        {
            out.push((p.display().to_string().replace('\\', "/"), v));
        }
    }
}

/// The oracle's word for how a starter is known, its kind, the short id of the session that started it and whether
/// both records name it.
fn words(
    k: &Known<Starter>,
    session_of_file: &HashMap<String, String>,
) -> (String, String, String, bool) {
    match k {
        Known::Recorded { value, place } => {
            let both = matches!(place, Place::Both { .. });
            match value {
                Starter::You => ("recorded".into(), "you".into(), String::new(), both),
                Starter::Session { id } => (
                    "recorded".into(),
                    "session".into(),
                    session_of_file
                        .get(&short(id))
                        .cloned()
                        .unwrap_or_else(|| short(id)),
                    both,
                ),
            }
        }
        Known::WorkedOut { .. } => ("worked out".into(), String::new(), String::new(), false),
        Known::NotKnown { .. } => ("not known".into(), "unknown".into(), String::new(), false),
    }
}

/// The line a place names, when it is a line of a session file (the first of both places).
fn line_of(place: &Place) -> Option<(String, u64)> {
    match place {
        Place::SessionLine { file, line } => Some((file.clone(), *line)),
        Place::Both { first, .. } => line_of(first),
        _ => None,
    }
}

fn oracle_dir() -> PathBuf {
    std::env::var_os("FP_ORACLE").map_or_else(
        || PathBuf::from("C:/rust-work/fp-r2-oracle/out"),
        PathBuf::from,
    )
}

#[test]
fn every_starter_equals_the_oracle_on_the_fixture() -> Res<()> {
    let dir = oracle_dir();
    let run = json(&dir.join("run.json"))?;
    let facts = json(&dir.join("facts.json"))?;
    let fixture = PathBuf::from(text(&run, "fixture"));
    let home = fixture.join("home");
    let folder = Folder::new(
        home.join(".claude")
            .join("projects")
            .join(text(&run, "folder")),
    )?;
    let mut apps = Vec::new();
    app_records(
        &home
            .join("AppData")
            .join("Local")
            .join("Claude-Data")
            .join(text(&run, "profile"))
            .join("claude-code-sessions"),
        0,
        &mut apps,
    );
    // measure.mjs: by cliSessionId, then lastAssistantCliSessionId where no record has it; build.mjs by the app's id
    let mut by_cli: HashMap<String, usize> = HashMap::new();
    for (k, (_, a)) in apps.iter().enumerate() {
        if !text(a, "cliSessionId").is_empty() {
            by_cli.insert(text(a, "cliSessionId").to_string(), k);
        }
    }
    for (k, (_, a)) in apps.iter().enumerate() {
        let last = text(a, "lastAssistantCliSessionId");
        if !last.is_empty() {
            by_cli.entry(last.to_string()).or_insert(k);
        }
    }
    let by_local: HashMap<&str, &Value> = apps
        .iter()
        .map(|(_, a)| (text(a, "sessionId"), a))
        .collect();

    let sessions = facts
        .get("sessions")
        .and_then(Value::as_array)
        .ok_or("facts.json has no sessions")?;
    let mut session_of_file = HashMap::new();
    for s in sessions {
        for f in s
            .get("files")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            session_of_file.insert(
                f.as_str().unwrap_or("").to_string(),
                text(s, "id").to_string(),
            );
        }
    }
    let mut wrong = Vec::new();
    let mut kinds: HashMap<String, usize> = HashMap::new();
    for s in sessions {
        let files: Vec<String> = s
            .get("files")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|f| folder.ids.get(f.as_str().unwrap_or("")).cloned())
            .collect();
        let today = s.get("today").and_then(Value::as_bool).unwrap_or(false);
        // the app record of the session: its last file's (build.mjs `last.app`); a starter not of today, by cli only
        let app = files.last().and_then(|id| {
            if today {
                by_cli.get(id).and_then(|k| apps.get(*k))
            } else {
                apps.iter().find(|(_, a)| text(a, "cliSessionId") == id)
            }
        });
        let app_place;
        let app_starter = match app {
            Some((file, a)) => {
                let spawned = a.get("spawnedFrom").map_or("", |x| text(x, "sessionId"));
                let cli = by_local
                    .get(spawned)
                    .map_or("", |x| text(x, "cliSessionId"));
                app_place = Place::AppRecord {
                    file: file.clone(),
                    field: truth::AppField::SpawnedFrom,
                };
                (!cli.is_empty()).then_some((cli, &app_place))
            }
            None => None,
        };
        let session_of = |id: &str| {
            folder.has_file(id).then(|| {
                session_of_file
                    .get(&short(id))
                    .cloned()
                    .unwrap_or_else(|| short(id))
            })
        };
        let got = starter(&folder, &files, app_starter, &session_of)?;
        // a recorded starter rests on a line of its own files that holds the record
        if let Known::Recorded { place, value } = &got
            && let Some((file, line)) = line_of(place)
        {
            let body = std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?;
            let at = body
                .split('\n')
                .nth(usize::try_from(line.saturating_sub(1)).unwrap_or(usize::MAX))
                .unwrap_or("");
            let want = if matches!(value, Starter::You) {
                "\"user\""
            } else {
                "derived-from"
            };
            if !at.contains(want) {
                wrong.push(format!(
                    "{}: line {line} of {file} does not hold {want}",
                    text(s, "id")
                ));
            }
        }
        let (how, kind, by, both) = words(&got, &session_of_file);
        let o = s
            .get("starter")
            .ok_or("a session without a starter in facts.json")?;
        let o_both = text(o, "record").contains("the app's record of the session agrees");
        let want = (
            text(o, "how").to_string(),
            text(o, "kind").to_string(),
            text(o, "by").to_string(),
            o_both,
        );
        if (how.clone(), kind.clone(), by.clone(), both) != want {
            wrong.push(format!(
                "{}: got {:?}, oracle {:?}",
                text(s, "id"),
                (how, kind.clone(), by, both),
                want
            ));
        }
        let n = kinds.entry(kind).or_insert(0);
        *n = n.saturating_add(1);
    }
    assert!(
        wrong.is_empty(),
        "{} of {} starters differ from the oracle:\n{}",
        wrong.len(),
        sessions.len(),
        wrong.join("\n")
    );
    // the oracle on 1 Dec: 5 + 1 by him, 58 by a session; the skeleton (all not known) fails here
    assert!(
        kinds.get("you").is_some_and(|n| *n > 0) && kinds.get("session").is_some_and(|n| *n > 0),
        "{kinds:?}"
    );
    Ok(())
}

// ---- the planted cases of checks/truth.mjs, made here ------------------------------------------------------------

fn planted_id(h: &str) -> String {
    format!("{h}{h}{h}{h}-0000-4000-8000-0000000000{h}")
}

#[test]
fn the_planted_cases_give_not_known_and_the_records_give_their_starter() -> Res<()> {
    let dir = std::env::temp_dir().join(format!("fp-r2-planted-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let [y1, k1, h2, p2, ga, gb, g, x] =
        ["e1", "e2", "e3", "e4", "e5", "e6", "e7", "e9"].map(planted_id);
    let title = |sid: &str, t: &str| {
        format!(r#"{{"type":"custom-title","customTitle":"{t}","sessionId":"{sid}"}}"#)
    };
    let human = |sid: &str, t: &str| {
        format!(
            r#"{{"type":"user","timestamp":"{t}","sessionId":"{sid}","turnOrigin":"human","message":{{"role":"user","content":"go"}}}}"#
        )
    };
    let told = |sid: &str, t: &str| {
        format!(
            r#"{{"type":"user","timestamp":"{t}","sessionId":"{sid}","message":{{"role":"user","content":"you were started"}}}}"#
        )
    };
    let launched = |sid: &str, by: &str| {
        format!(
            r#"{{"type":"derived-from","sessionId":"{sid}","sessions":[{{"via":"launch","id":"{by}","started":"{sid}"}}]}}"#
        )
    };
    let start = |sid: &str, t: &str, job: &str| {
        format!(
            r#"{{"type":"assistant","timestamp":"{t}","sessionId":"{sid}","message":{{"id":"m-{sid}","role":"assistant","content":[{{"type":"tool_use","id":"tu-{sid}","name":"mcp__ccd_session__start_session","input":{{"title":"{job}"}}}}]}}}}
{{"type":"user","timestamp":"{t}","sessionId":"{sid}","message":{{"role":"user","content":[{{"type":"tool_result","tool_use_id":"tu-{sid}","content":"Started session local_x"}}]}}}}"#
        )
    };
    let t0 = "2026-12-01T13:00:00.000Z";
    let t1 = "2026-12-01T13:59:00.000Z";
    let t2 = "2026-12-01T13:59:30.000Z";
    let files = [
        (
            &y1,
            vec![title(&y1, "Planted: started by you"), human(&y1, t0)],
        ),
        (
            &k1,
            vec![
                title(&k1, "Planted: parent not known"),
                launched(&k1, &x),
                told(&k1, t0),
            ],
        ),
        (
            &p2,
            vec![
                title(&p2, "Planted: parent hidden"),
                launched(&p2, &h2),
                told(&p2, t0),
            ],
        ),
        (
            &h2,
            vec![
                title(&h2, "Planted: yesterday's starter"),
                human(&h2, "2026-11-30T13:00:00.000Z"),
            ],
        ),
        (
            &ga,
            vec![
                title(&ga, "Planted: twin starter one"),
                human(&ga, t0),
                start(&ga, t1, "Planted: twin job"),
            ],
        ),
        (
            &gb,
            vec![
                title(&gb, "Planted: twin starter two"),
                human(&gb, t0),
                start(&gb, t1, "Planted: twin job"),
            ],
        ),
        (&g, vec![title(&g, "Planted: twin job"), told(&g, t2)]),
    ];
    for (id, lines) in &files {
        std::fs::write(dir.join(format!("{id}.jsonl")), lines.join("\n"))
            .map_err(|e| e.to_string())?;
    }
    let folder = Folder::new(dir.clone())?;
    let own = |id: &str| folder.has_file(id).then(|| id.to_string());
    let of = |id: &String| starter(&folder, std::slice::from_ref(id), None, &own);
    let got = (of(&y1)?, of(&k1)?, of(&p2)?, of(&g)?);
    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = |id: &String| folder.path(id).display().to_string().replace('\\', "/");
    let line = |id: &String, n: u64| Place::SessionLine {
        file: file(id),
        line: n,
    };
    // parent not known: the launch record names an id found in no file
    assert_eq!(got.1, Known::not_known(Why::StarterHasNoFile { id: x }));
    // parent guessed: no launch record, two sessions started a session of its title within 60 s; nothing guesses
    assert_eq!(got.3, Known::not_known(Why::NoStarterRecord));
    // a starter not on show stays recorded, at its launch record
    assert_eq!(
        got.2,
        Known::recorded(Starter::Session { id: h2 }, line(&p2, 2))
    );
    assert_eq!(got.0, Known::recorded(Starter::You, line(&y1, 2)));
    Ok(())
}

/// A store with no app records at all (a terminal user's): each file is its own session, and every starter the
/// session files record is given. A launch line that lists two files of its starter (the shape of c5a27de9 and
/// 0a4f6d29 on 8 Dec, the current file first) is one starter, recorded once at that line (his finding tt2-0003).
#[test]
fn with_no_app_records_the_session_files_alone_give_every_recorded_starter() -> Res<()> {
    let dir = std::env::temp_dir().join(format!("fp-f1-no-app-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let [s1, s2, a, b, y, n] = ["a1", "a2", "a3", "a4", "a5", "a6"].map(planted_id);
    let title =
        |sid: &str| format!(r#"{{"type":"custom-title","customTitle":"t","sessionId":"{sid}"}}"#);
    let msg = |sid: &str, human: bool| {
        let origin = if human {
            r#""turnOrigin":"human","#
        } else {
            ""
        };
        format!(
            r#"{{"type":"user","timestamp":"2026-12-01T13:00:00.000Z","sessionId":"{sid}",{origin}"message":{{"role":"user","content":"go"}}}}"#
        )
    };
    let launched = |sid: &str, by: &[&String]| {
        let entries: Vec<String> = by
            .iter()
            .map(|b| format!(r#"{{"type":"session","via":"launch","id":"{b}","started":"{sid}"}}"#))
            .collect();
        format!(
            r#"{{"type":"derived-from","sessionId":"{sid}","sessions":[{}]}}"#,
            entries.join(",")
        )
    };
    let files = [
        (&s1, vec![title(&s1), msg(&s1, true)]),
        (&s2, vec![title(&s2), msg(&s2, false)]),
        (&a, vec![launched(&a, &[&s1]), title(&a), msg(&a, false)]),
        (
            &b,
            vec![launched(&b, &[&s2, &s1]), title(&b), msg(&b, false)],
        ),
        (&y, vec![title(&y), msg(&y, true)]),
        (&n, vec![title(&n), msg(&n, false)]),
    ];
    for (id, lines) in &files {
        std::fs::write(dir.join(format!("{id}.jsonl")), lines.join("\n"))
            .map_err(|e| e.to_string())?;
    }
    let folder = Folder::new(dir.clone())?;
    let own = |id: &str| folder.has_file(id).then(|| id.to_string());
    let of = |id: &String| starter(&folder, std::slice::from_ref(id), None, &own);
    let got = (of(&a)?, of(&b)?, of(&y)?, of(&n)?);
    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    let line = |id: &String, n: u64| Place::SessionLine {
        file: folder.path(id).display().to_string().replace('\\', "/"),
        line: n,
    };
    assert_eq!(
        got.0,
        Known::recorded(Starter::Session { id: s1.clone() }, line(&a, 1))
    );
    assert_eq!(
        got.1,
        Known::recorded(Starter::Session { id: s2 }, line(&b, 1))
    );
    assert_eq!(got.2, Known::recorded(Starter::You, line(&y, 2)));
    assert_eq!(got.3, Known::not_known(Why::NoStarterRecord));
    Ok(())
}
