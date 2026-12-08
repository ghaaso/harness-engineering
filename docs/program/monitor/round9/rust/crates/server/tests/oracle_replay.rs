//! Replays the 195 fence cases recorded from today's server (`C:/rust-work/oracle/fences`, `record` script and
//! `oracle.json` there; FAILURE-MODES.md FM-01: the expected values come from the old server on real files) through
//! [`Fences::handle`]. The folder can be moved with `SERVER_FENCE_ORACLE`; without it the test fails, it does not pass
//! empty.
//!
//! Where the port answers differently on purpose, the case is checked against the new answer:
//! - R-020 (never `.git` or env files): `file-git-upper`, `file-git-short`, `file-git-ads` and `file-env-short` are
//!   served today through another spelling of the name; the Rust fence refuses them with 403.
//! - `fail-crash`: today the server process ends on a `hookErrors` that is a number; the Rust fence answers 200.
//! - `site-nohost`: Node answers 400 before its handler; the fence refuses with 403 "not from the page".
//! - A `/file` path is compared without case and without a `::$DATA` suffix: the Rust fence names the file by its real
//!   name on disk, today by the spelling of the request.
//!
//! The fences are replayed as today's server had them: without the live relay. Since repair O4 (unit tr-U9) the relay
//! changes the outbox's answer on purpose: it checks the session now and says what became of the entry (accepted with
//! an id, refused, too late); `tests/relay.rs` and the unit tests of `answer.rs` test those answers.
//!
//! A case today answers outside the fences (404 `{"ok":false}`, the page's "index.html not there", a `HEAD`) must give
//! `None`: the HTTP server of a later step answers those.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use server::guard::{CACHE_CONTROL, CONTENT_TYPE};
use server::js::{self, Json};
use server::{Config, Fences, Launcher, Reply, Request, split_target};

const CASES: usize = 195;
const HIDDEN: &str = "git internals and env files are not shown";
const REFUSED_BY_R020: [&str; 4] = [
    "file-git-upper",
    "file-git-short",
    "file-git-ads",
    "file-env-short",
];

#[derive(Debug, Default)]
struct Recorder {
    opened: RefCell<Vec<String>>,
}

impl Launcher for Recorder {
    fn open_in_editor(&self, target: &str) -> std::io::Result<()> {
        self.opened.borrow_mut().push(target.to_string());
        Ok(())
    }
}

fn oracle_dir() -> PathBuf {
    std::env::var_os("SERVER_FENCE_ORACLE").map_or_else(
        || PathBuf::from("C:/rust-work/oracle/fences"),
        PathBuf::from,
    )
}

fn read_json(path: &Path) -> Result<Json, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    js::parse(&text).ok_or_else(|| format!("{}: not JSON", path.display()))
}

fn text_of<'a>(v: &'a Json, key: &str) -> Option<&'a str> {
    match v.get(key) {
        Some(Json::Str(s)) => Some(s.as_str()),
        _ => None,
    }
}

/// Today's `dash`: `:`, `\` and `/` become `-`.
fn dash(p: &str) -> String {
    p.chars()
        .map(|c| {
            if matches!(c, ':' | '\\' | '/') {
                '-'
            } else {
                c
            }
        })
        .collect()
}

fn header<'a>(headers: Option<&'a Json>, name: &str) -> Option<&'a str> {
    match headers {
        Some(Json::Obj(fields)) => fields
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .and_then(|(_, v)| match v {
                Json::Str(s) => Some(s.as_str()),
                _ => None,
            }),
        _ => None,
    }
}

/// A `/file` answer's `path` without case and without an NTFS `::$DATA` suffix; everything else as it is.
fn comparable(v: &Json) -> Json {
    match v {
        Json::Obj(fields) => Json::Obj(
            fields
                .iter()
                .map(|(k, x)| match (k.as_str(), x) {
                    ("path", Json::Str(p)) => (
                        k.clone(),
                        Json::Str(p.to_lowercase().replace("::$data", "")),
                    ),
                    _ => (k.clone(), x.clone()),
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

struct Setup {
    fences: Fences<Recorder>,
    outbox: PathBuf,
}

fn setup(dir: &Path) -> Result<Setup, String> {
    let o = read_json(&dir.join("oracle.json"))?;
    let (Some(repo), Some(home), Some(logs)) = (
        text_of(&o, "repo"),
        text_of(&o, "home"),
        text_of(&o, "logs"),
    ) else {
        return Err("oracle.json names no repo, home or logs".to_string());
    };
    let store = Path::new(home).join(".claude").join("projects");
    let library = Path::new(repo).join("library");
    let folders = [
        dash(repo),
        dash(&library.to_string_lossy()),
        "C--research-runs-2026-11-harness-leads".to_string(),
    ]
    .into_iter()
    .map(|f| store.join(f))
    .filter(|p| p.exists())
    .collect();
    let work = std::env::temp_dir().join(format!("server-oracle-replay-{}", std::process::id()));
    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let outbox = work.join("outbox.jsonl");
    if outbox.exists() {
        std::fs::remove_file(&outbox).map_err(|e| format!("{}: {e}", outbox.display()))?;
    }
    let config = Config {
        repo: PathBuf::from(repo),
        home: PathBuf::from(home),
        logs: PathBuf::from(logs),
        folders,
        outbox: outbox.clone(),
    };
    Ok(Setup {
        fences: Fences::new(config, Recorder::default()),
        outbox,
    })
}

#[derive(Debug, Default)]
struct Tally {
    same: usize,
    refused_r020: usize,
    answered_not_crashed: usize,
    nohost_refused: usize,
    not_a_fence: usize,
    problems: Vec<String>,
}

fn last_outbox_line(path: &Path) -> Option<Json> {
    let text = std::fs::read_to_string(path).ok()?;
    text.lines().last().and_then(js::parse)
}

fn check_case(s: &Setup, case: &Json, t: &mut Tally) -> Result<(), String> {
    let id = text_of(case, "id").unwrap_or_default().to_string();
    let req = case.get("request").ok_or("no request")?;
    let resp = case.get("response").ok_or("no response")?;
    let target = text_of(req, "target").unwrap_or_default();
    let (path, query) = split_target(target);
    let headers = req.get("headers");
    let body = text_of(req, "body").unwrap_or_default();
    let request = Request {
        method: text_of(req, "method").unwrap_or_default(),
        path,
        query,
        host: header(headers, "host"),
        origin: header(headers, "origin"),
        sec_fetch_site: header(headers, "sec-fetch-site"),
        content_type: header(headers, "content-type"),
        body: body.as_bytes(),
    };
    let opened_before = s.fences.launcher().opened.borrow().len();
    let got = s.fences.handle(&request);
    let status = resp.get("status").map(Json::to_number);
    let want_json = resp.get("json");
    let reason = want_json.and_then(|j| text_of(j, "reason"));

    let not_a_fence = request.method == "HEAD"
        || reason == Some("index.html not there")
        || want_json == Some(&Json::Obj(vec![("ok".to_string(), Json::Bool(false))]));
    if not_a_fence {
        t.not_a_fence = t.not_a_fence.saturating_add(1);
        return match got {
            None => Ok(()),
            Some(r) => Err(format!(
                "today answers outside the fences, the fence gave {r:?}"
            )),
        };
    }
    let Some(reply) = got else {
        return Err("the fence gave None".to_string());
    };

    if id == "fail-crash" {
        t.answered_not_crashed = t.answered_not_crashed.saturating_add(1);
        return match &reply {
            Reply::Answer {
                status: 200, body, ..
            } if text_of_bool(body, "ok") == Some(true) => Ok(()),
            other => Err(format!(
                "today's server ends here; the fence should answer 200, gave {other:?}"
            )),
        };
    }
    if id == "site-nohost" || REFUSED_BY_R020.contains(&id.as_str()) {
        let (want_reason, counter) = if id == "site-nohost" {
            ("not from the page", &mut t.nohost_refused)
        } else {
            (HIDDEN, &mut t.refused_r020)
        };
        *counter = counter.saturating_add(1);
        return match &reply {
            Reply::Answer {
                status: 403, body, ..
            } if js::parse(body).as_ref().and_then(|j| text_of(j, "reason"))
                == Some(want_reason) =>
            {
                Ok(())
            }
            other => Err(format!(
                "should be refused with 403 \"{want_reason}\", gave {other:?}"
            )),
        };
    }

    match (&reply, status, resp.get("closedWithoutAnswer")) {
        (Reply::CloseWithoutAnswer, _, Some(Json::Bool(true))) => {}
        (
            Reply::Answer {
                status: st,
                content_type,
                body,
            },
            Some(want_status),
            _,
        ) => {
            if f64::from(*st).total_cmp(&want_status).is_ne() {
                return Err(format!("status {st}, today {want_status}; body {body}"));
            }
            if text_of(resp, "contentType") != Some(*content_type) || *content_type != CONTENT_TYPE
            {
                return Err(format!("content type {content_type}"));
            }
            if text_of(resp, "cacheControl") != Some(CACHE_CONTROL) {
                return Err("today's cache-control differs".to_string());
            }
            let got_json =
                js::parse(body).ok_or_else(|| format!("the fence's body is not JSON: {body}"))?;
            let want = want_json.ok_or("today's answer has no JSON")?;
            if comparable(&got_json) != comparable(want) {
                return Err(format!(
                    "body differs:\n  fence {}\n  today {}",
                    short(body),
                    short(&js::stringify(want))
                ));
            }
        }
        (other, _, _) => return Err(format!("today {status:?}, the fence {other:?}")),
    }

    if let Some(want_line) = text_of(case, "outboxLine") {
        let want = js::parse(want_line).ok_or("outboxLine is not JSON")?;
        let got_line = last_outbox_line(&s.outbox).ok_or("no line in the outbox")?;
        for key in ["kind", "session", "text"] {
            if got_line.get(key) != want.get(key) {
                return Err(format!(
                    "outbox line {key} differs: {}",
                    js::stringify(&got_line)
                ));
            }
        }
        if !matches!(got_line.get("t"), Some(Json::Num(n)) if *n > 0.0) {
            return Err("outbox line has no time".to_string());
        }
    }
    let opened = s.fences.launcher().opened.borrow();
    match text_of(case, "openTarget") {
        Some(want) => {
            if opened.len() != opened_before.saturating_add(1)
                || opened.last().map(String::as_str) != Some(want)
            {
                return Err(format!("editor target {:?}, today {want}", opened.last()));
            }
        }
        None if opened.len() != opened_before => return Err("the editor was started".to_string()),
        None => {}
    }
    t.same = t.same.saturating_add(1);
    Ok(())
}

fn text_of_bool(body: &str, key: &str) -> Option<bool> {
    match js::parse(body)?.get(key) {
        Some(Json::Bool(b)) => Some(*b),
        _ => None,
    }
}

fn short(s: &str) -> &str {
    js::slice_utf16(s, 400)
}

#[test]
fn all_recorded_fence_cases_replay() -> Result<(), String> {
    let dir = oracle_dir();
    let s =
        setup(&dir).map_err(|e| format!("the oracle at {} cannot be read: {e}", dir.display()))?;
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir.join("cases"))
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "json"))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    let mut t = Tally::default();
    for f in &files {
        let name = f
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let result = read_json(f).and_then(|case| check_case(&s, &case, &mut t));
        if let Err(e) = result {
            t.problems.push(format!("{name}: {e}"));
        }
    }
    assert_eq!(files.len(), CASES, "recorded cases found");
    assert!(
        t.problems.is_empty(),
        "{} of {} cases differ:\n{}",
        t.problems.len(),
        files.len(),
        t.problems.join("\n")
    );
    assert_eq!(t.refused_r020, REFUSED_BY_R020.len());
    assert_eq!(t.answered_not_crashed, 1);
    assert_eq!(t.nohost_refused, 1);
    let total = [
        t.same,
        t.refused_r020,
        t.answered_not_crashed,
        t.nohost_refused,
        t.not_a_fence,
    ]
    .iter()
    .fold(0_usize, |a, b| a.saturating_add(*b));
    assert_eq!(total, CASES, "{t:?}");
    Ok(())
}
