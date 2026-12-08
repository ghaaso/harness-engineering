//! The server program: listens on 127.0.0.1 only and answers the page's requests as today's server does.
//!
//! - `GET /` and `GET /index.html`: the page (`<front>/index.html`, read fresh each time).
//! - `GET /data.json`: the latest page data; 503 until the first read step has finished.
//! - `POST /seen`: "Mark as seen" for one session or all ([`crate::seen`]); `/data.json` carries the marks.
//! - `GET /live`: server-sent events: `data {madeMs}`, `hook {t, ms, session, part, result}`, `receipt {id, session,
//!   state, at, reason?}` (what became of an answer or a stop, `answer.rs`), `tick` every 15 s.
//! - `GET /file`, `GET /fail`, `GET /open`, `POST /outbox`: the fences ([`Fences::handle`]).
//! - `GET /relay`, `POST /relay/report`: the live answer and stop for the sessions' mods ([`Relay`]), behind the same
//!   fence; its log is `<front>/live/relay.jsonl`, next to the outbox.
//! - `GET /settings`, `POST /settings`: the page's stored settings ([`settings`]), only when started by [`serve_window`].
//! - anything else: 404 `{"ok":false}`.
//!
//! Options (each also from today's variable where it had one): `--port <n>` (`PORT`, default 7419), `--repo <dir>`,
//! `--home <dir>` (`USERPROFILE`), `--logs <dir>` (`HOOK_LOGS`, default `<repo>/.claude/logs`), `--front <dir>` (the
//! page's folder), `--now <ms>` (`FIXED_NOW`: "now" starts there and runs on, for fixtures).

use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::answer::Relay;
use crate::error::ServeError;
use crate::guard::{self, CACHE_CONTROL, CONTENT_TYPE, Config, Fences, Reply, Request, VsCode};
use crate::http::{self, Incoming};
use crate::live::{self, Clock, Feed, HubMsg, ReadPlan, Shared, WatchPlan};
use crate::outbox::READ_AT_MOST;
use crate::settings;
use crate::tail::Tail;

/// The port in release use.
pub const PORT: u16 = 7419;
/// The ports the window program takes, in order, when [`PORT`] is held by another program (FM-33). The plug-in's relay
/// mod (`plugin/hooks/relay.mjs`, its `PORTS`) asks the same list in the same order, so it finds the port the program
/// really bound on any machine, with no file and no setting.
pub const PORTS: [u16; 10] = [7419, 7420, 7421, 7422, 7423, 7424, 7425, 7426, 7427, 7428];
/// The address listened on: this computer only.
pub const HOST: &str = "127.0.0.1";
/// A connection that sends nothing for this long is closed.
const IDLE: Duration = Duration::from_secs(30);
/// The content policy of the page (FM-20). The picture is Wasm: `'wasm-unsafe-eval'` lets the browser compile it and never
/// `'unsafe-eval'`, which would let text run as code. The page's own script is inline and its data comes from this server.
const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'";

/// Where the program looks and listens.
#[derive(Debug, Clone)]
pub struct Options {
    /// The port on 127.0.0.1.
    pub port: u16,
    /// The repository, in Windows form (`C:\...`).
    pub repo: String,
    /// The home folder.
    pub home: String,
    /// The hook logs.
    pub logs: PathBuf,
    /// The page's folder (`index.html`; the outbox lives in its `live` folder).
    pub front: PathBuf,
    /// A fixed "now" in epoch ms, which then runs on.
    pub now: Option<f64>,
}

/// The value after `--name`, else the variable's.
fn opt(
    argv: &[String],
    name: &str,
    var: &str,
    env: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    argv.iter()
        .position(|a| a == name)
        .and_then(|k| argv.get(k.saturating_add(1)).cloned())
        .or_else(|| env(var).filter(|v| !v.is_empty()))
}

/// The tool's own folder in this source tree: `round9/tool` (the page), and the repository five folders above it.
fn source_tool() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest.ancestors().nth(3).unwrap_or(manifest).join("tool")
}

/// Reads the options; `env` gives a variable's value (the process's in the program, a table in tests).
///
/// # Errors
/// `ServeError::Args` when an option's value is missing or not usable.
pub fn parse_options(
    argv: &[String],
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Options, ServeError> {
    parse_options_from(argv, env, &source_tool)
}

/// [`parse_options`] with another page folder when `--front` is not given (the window program: its own data folder).
///
/// # Errors
/// `ServeError::Args` when an option's value is missing or not usable.
pub fn parse_options_from(
    argv: &[String],
    env: &dyn Fn(&str) -> Option<String>,
    default_front: &dyn Fn() -> PathBuf,
) -> Result<Options, ServeError> {
    for (k, a) in argv.iter().enumerate() {
        let known = ["--port", "--repo", "--home", "--logs", "--front", "--now"];
        if a.starts_with("--")
            && (!known.contains(&a.as_str()) || argv.get(k.saturating_add(1)).is_none())
        {
            return Err(ServeError::Args(format!("{a} is unknown or has no value")));
        }
    }
    let cwd = std::env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .map_err(|e| ServeError::Args(format!("no current folder: {e}")))?;
    let port = match opt(argv, "--port", "PORT", env) {
        Some(p) => match p.trim().parse::<u16>() {
            Ok(0) | Err(_) if argv.iter().any(|a| a == "--port") => {
                return Err(ServeError::Args(format!("--port {p} is not a port")));
            }
            Ok(0) | Err(_) => PORT,
            Ok(n) => n,
        },
        None => PORT,
    };
    let front_raw = opt(argv, "--front", "", env).map_or_else(default_front, PathBuf::from);
    let front = PathBuf::from(guard::win_resolve(&cwd, &front_raw.to_string_lossy()));
    let repo = match opt(argv, "--repo", "", env) {
        Some(r) => guard::win_resolve(&cwd, &r),
        None => guard::win_resolve(&front.to_string_lossy(), "..\\..\\..\\..\\.."),
    };
    let home = guard::win_resolve(
        &cwd,
        &opt(argv, "--home", "USERPROFILE", env)
            .or_else(|| env("HOME"))
            .ok_or_else(|| ServeError::Args("no home folder (--home or USERPROFILE)".into()))?,
    );
    let logs = opt(argv, "--logs", "HOOK_LOGS", env).map_or_else(
        || Path::new(&repo).join(".claude").join("logs"),
        |l| PathBuf::from(guard::win_resolve(&cwd, &l)),
    );
    let now = match opt(argv, "--now", "FIXED_NOW", env) {
        Some(n) => Some(
            n.trim()
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite())
                .ok_or_else(|| ServeError::Args(format!("--now {n} is not a time in ms")))?,
        ),
        None => None,
    };
    Ok(Options {
        port,
        repo,
        home,
        logs,
        front,
        now,
    })
}

/// Today's `dash`: `:`, `\` and `/` become `-` (a project folder's name under `.claude/projects`).
pub fn dash(p: &str) -> String {
    p.replace([':', '\\', '/'], "-")
}

/// Every project folder of the store of sessions (`<home>/.claude/projects`, where Claude Code keeps them for any user)
/// as it is now, sorted: the program reads, watches and searches every project, not one repository's. Listed again at
/// each use, so a project folder made after the start is found.
pub fn session_folders(home: &str) -> Vec<PathBuf> {
    let store = Path::new(home).join(".claude").join("projects");
    let mut folders: Vec<PathBuf> = std::fs::read_dir(&store)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| e.path())
                .collect()
        })
        .unwrap_or_default();
    folders.sort();
    folders
}

/// The repository a folder belongs to: the nearest folder at or above it that holds `.git`; where that is a work
/// tree's file (`gitdir: <repository>/.git/worktrees/<name>`), the repository it names, so a session run in a work
/// tree counts for its repository. The folder itself when none holds `.git`.
#[must_use]
pub fn repository_of(start: &Path) -> PathBuf {
    let Some(top) = start.ancestors().find(|d| d.join(".git").exists()) else {
        return start.to_path_buf();
    };
    let named = std::fs::read_to_string(top.join(".git"))
        .ok()
        .and_then(|text| {
            let dir = text
                .trim()
                .strip_prefix("gitdir:")?
                .trim()
                .replace('\\', "/");
            let at = dir.find("/.git/worktrees/")?;
            dir.get(..at).map(PathBuf::from)
        });
    named.unwrap_or_else(|| top.to_path_buf())
}

/// Whether `<home>/.claude/projects` holds a sessions folder for this repository.
#[must_use]
pub fn has_sessions(repo: &Path, home: &str) -> bool {
    Path::new(home)
        .join(".claude")
        .join("projects")
        .join(dash(&repo.to_string_lossy()))
        .is_dir()
}

/// The repository whose sessions were written last, for a start outside any project: the Start menu starts the program
/// in its own folder, which holds no session, and the page then showed the Hooks box alone (the owner, 2026-12-03).
/// Session files are taken newest first; a file's own `cwd` names the folder its session ran in (the folder's name
/// under `projects` does not: `dash` loses the separators), and the answer is the first [`repository_of`] such a
/// folder that still exists and has a sessions folder. `None` where no session file leads to one.
#[must_use]
pub fn last_project(home: &str) -> Option<PathBuf> {
    let store = Path::new(home).join(".claude").join("projects");
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(&store)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|d| std::fs::read_dir(d.path()).ok())
        .flatten()
        .filter_map(Result::ok)
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|e| e == "jsonl"))
        .filter_map(|p| Some((p.metadata().ok()?.modified().ok()?, p)))
        .collect();
    files.sort_by_key(|f| std::cmp::Reverse(f.0));
    files
        .iter()
        .filter_map(|(_, file)| ran_in(file))
        .map(|folder| repository_of(&folder))
        .find(|repo| repo.is_dir() && has_sessions(repo, home))
}

/// The folder a session file says its session ran in: the first `cwd` among its first lines.
fn ran_in(file: &Path) -> Option<PathBuf> {
    use std::io::BufRead;
    let text = std::io::BufReader::new(std::fs::File::open(file).ok()?);
    text.lines()
        .take(60)
        .filter_map(Result::ok)
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(&line).ok())
        .find_map(|v| v.get("cwd").and_then(|c| c.as_str()).map(PathBuf::from))
}

/// Opens the listening socket on 127.0.0.1 (never another address).
///
/// # Errors
/// `ServeError::Bind` when the port is taken or not allowed.
pub fn bind(port: u16) -> Result<TcpListener, ServeError> {
    let addr = format!("{HOST}:{port}");
    TcpListener::bind(&addr).map_err(|source| ServeError::Bind { addr, source })
}

/// The page answered for `GET /`.
#[derive(Debug, Clone, Copy)]
pub enum Page<'a> {
    /// A file, read fresh for each request (today's server: `<front>/index.html`).
    File(&'a Path),
    /// Bytes built into the program (the window program: the page travels inside it).
    Built(&'static [u8]),
}

/// What every request thread shares.
struct Ctx {
    fences: Fences<VsCode>,
    page: PageSource,
    feed: Shared,
    hub: Sender<HubMsg>,
    clock: Clock,
    /// The file of the page's stored settings (the window program only).
    settings: Option<PathBuf>,
    /// The page folder: `wasm/` in it holds scripts built after the program (the plan view).
    front: PathBuf,
    /// The home folder: `/plan.json` reads its transcripts from every project folder of its store ([`session_folders`]).
    home: String,
}

/// [`Page`] as a request thread keeps it.
enum PageSource {
    File(PathBuf),
    Built(&'static [u8]),
}

impl PageSource {
    fn read(&self) -> std::io::Result<std::borrow::Cow<'static, [u8]>> {
        match self {
            Self::File(path) => std::fs::read(path).map(std::borrow::Cow::Owned),
            Self::Built(bytes) => Ok(std::borrow::Cow::Borrowed(bytes)),
        }
    }
}

/// The picture's Wasm module and the scripts that load it, built into the program (the page reads them from `/wasm/`).
const WASM_PICTURE_JS: &[u8] = include_bytes!("../../../app/src-tauri/front/wasm/picture.js");
const WASM_PICTURE: &[u8] = include_bytes!("../../../app/src-tauri/front/wasm/picture_bg.wasm");
const WASM_GLUE_JS: &[u8] = include_bytes!("../../../glue/js/glue.js");
/// The plan view's script (the glue's second half; the page loads it once, after glue.js).
const WASM_PLANVIEW_JS: &[u8] = include_bytes!("../../../glue/js/planview.js");
/// The two slots for later units (the connection line and the receipts); empty until their units fill them.
const WASM_CONNECTION_JS: &[u8] = include_bytes!("../../../glue/js/connection.js");
const WASM_RECEIPTS_JS: &[u8] = include_bytes!("../../../glue/js/receipts.js");
/// The screens' frame (ts-S6): the head, the footer of marks, the sheet of keys and the routing.
const WASM_SCREENS_JS: &[u8] = include_bytes!("../../../glue/js/screens.js");
/// One slot per screen (ts-S6): each screen's renderer, empty until its unit fills it (as the two slots above).
const SCREEN_SLOTS: [(&str, &[u8]); 11] = [
    (
        "screen-now.js",
        include_bytes!("../../../glue/js/screen-now.js"),
    ),
    (
        "screen-tree.js",
        include_bytes!("../../../glue/js/screen-tree.js"),
    ),
    (
        "screen-session.js",
        include_bytes!("../../../glue/js/screen-session.js"),
    ),
    (
        "screen-away.js",
        include_bytes!("../../../glue/js/screen-away.js"),
    ),
    (
        "screen-handover.js",
        include_bytes!("../../../glue/js/screen-handover.js"),
    ),
    (
        "screen-refused.js",
        include_bytes!("../../../glue/js/screen-refused.js"),
    ),
    (
        "screen-tokens.js",
        include_bytes!("../../../glue/js/screen-tokens.js"),
    ),
    (
        "screen-find.js",
        include_bytes!("../../../glue/js/screen-find.js"),
    ),
    (
        "screen-question.js",
        include_bytes!("../../../glue/js/screen-question.js"),
    ),
    (
        "screen-stop.js",
        include_bytes!("../../../glue/js/screen-stop.js"),
    ),
    (
        "screen-older.js",
        include_bytes!("../../../glue/js/screen-older.js"),
    ),
];

/// A script built into the program by its name under `/wasm/`.
fn built_script(name: &str) -> Option<&'static [u8]> {
    match name {
        "glue.js" => Some(WASM_GLUE_JS),
        "planview.js" => Some(WASM_PLANVIEW_JS),
        "connection.js" => Some(WASM_CONNECTION_JS),
        "receipts.js" => Some(WASM_RECEIPTS_JS),
        "screens.js" => Some(WASM_SCREENS_JS),
        _ => SCREEN_SLOTS
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, b)| *b),
    }
}

/// `GET /wasm/<name>`: the module and its scripts; any other script of the page (the plan view) is read from
/// `<front>/wasm/<name>` when the name is plain (letters, digits, `_`, `-`, `.`, no folder).
fn serve_wasm<W: std::io::Write>(stream: &mut W, ctx: &Ctx, name: &str) -> std::io::Result<()> {
    let plain = !name.is_empty()
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
    let kind = if name.ends_with(".wasm") {
        "application/wasm"
    } else if name.ends_with(".js") {
        "text/javascript; charset=utf-8"
    } else {
        ""
    };
    let body: Option<std::borrow::Cow<'_, [u8]>> = match name {
        _ if !plain || kind.is_empty() => None,
        "picture.js" => Some(std::borrow::Cow::Borrowed(WASM_PICTURE_JS)),
        "picture_bg.wasm" => Some(std::borrow::Cow::Borrowed(WASM_PICTURE)),
        _ => built_script(name).map_or_else(
            || {
                std::fs::read(ctx.front.join("wasm").join(name))
                    .ok()
                    .map(std::borrow::Cow::Owned)
            },
            |b| Some(std::borrow::Cow::Borrowed(b)),
        ),
    };
    match body {
        Some(b) => http::respond(
            stream,
            200,
            &[("content-type", kind), ("cache-control", CACHE_CONTROL)],
            &b,
            false,
        ),
        None => http::respond(stream, 404, &[("cache-control", CACHE_CONTROL)], b"", false),
    }
}

/// Starts the feed's threads (read step, watch, tail, hub) and answers requests on `listener` until it fails.
///
/// # Errors
/// `ServeError::Thread` when a worker cannot start.
pub fn serve(listener: &TcpListener, opts: &Options) -> Result<(), ServeError> {
    serve_page(listener, opts, Page::File(&opts.front.join("index.html")))
}

/// [`serve`] with the page given: a file, or bytes built into the program (the window program).
///
/// # Errors
/// `ServeError::Thread` when a worker cannot start.
pub fn serve_page(
    listener: &TcpListener,
    opts: &Options,
    page: Page<'_>,
) -> Result<(), ServeError> {
    let page = match page {
        Page::File(path) => PageSource::File(path.to_path_buf()),
        Page::Built(bytes) => PageSource::Built(bytes),
    };
    serve_with(listener, opts, page, None)
}

/// [`serve_page`] for the window program, which also answers `GET` and `POST /settings` from `settings_file`.
///
/// # Errors
/// `ServeError::Thread` when a worker cannot start.
pub fn serve_window(
    listener: &TcpListener,
    opts: &Options,
    page: Page<'_>,
    settings_file: &Path,
) -> Result<(), ServeError> {
    let page = match page {
        Page::File(path) => PageSource::File(path.to_path_buf()),
        Page::Built(bytes) => PageSource::Built(bytes),
    };
    serve_with(listener, opts, page, Some(settings_file.to_path_buf()))
}

fn serve_with(
    listener: &TcpListener,
    opts: &Options,
    page: PageSource,
    settings: Option<PathBuf>,
) -> Result<(), ServeError> {
    let clock = opts.now.map_or_else(Clock::system, Clock::fixed);
    let feed: Shared = Arc::new(Mutex::new(Feed::default()));
    let (hub_tx, hub_rx) = mpsc::channel();
    let (sig_tx, sig_rx) = mpsc::channel();
    let tail = Tail::start(&opts.logs);
    let port = listener.local_addr().map_or(opts.port, |a| a.port());
    live::log(&format!(
        "http://{HOST}:{port}  (watching {} project folders and {} hook logs in {})",
        session_folders(&opts.home).len(),
        tail.count(),
        opts.logs.display()
    ));
    live::spawn_hub(hub_rx, Arc::clone(&feed), clock)?;
    live::spawn_tail(tail, opts.logs.clone(), hub_tx.clone())?;
    let home = PathBuf::from(&opts.home);
    let plan = ReadPlan {
        home: home.clone(),
        repo: PathBuf::from(&opts.repo),
        logs: opts.logs.clone(),
        folders: Vec::new(),
        clock,
        gap_ms: live::GAP_MS,
        first_batch: live::FIRST_BATCH,
        cache_file: Some(reader::cache::cache_file_of(&home)),
    };
    live::spawn_reader(sig_rx, plan, Arc::clone(&feed), hub_tx.clone())?;
    live::spawn_watcher(WatchPlan::of_home(&home), sig_tx.clone())?;
    if sig_tx.send(()).is_err() {
        live::log("the read thread has stopped");
    }
    let config = Config {
        repo: PathBuf::from(&opts.repo),
        home,
        logs: opts.logs.clone(),
        folders: Vec::new(),
        outbox: opts.front.join("live").join("outbox.jsonl"),
    };
    let relay = Relay::new(
        clock,
        Some(opts.front.join("live").join("relay.jsonl")),
        Arc::clone(&feed),
    )
    .with_hub(hub_tx.clone());
    let ctx = Arc::new(Ctx {
        fences: Fences::new(config, VsCode).with_relay(Arc::new(relay)),
        page,
        feed,
        hub: hub_tx,
        clock,
        settings,
        front: opts.front.clone(),
        home: opts.home.clone(),
    });
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            continue;
        };
        let c = Arc::clone(&ctx);
        let started = std::thread::Builder::new()
            .name("request".into())
            .spawn(move || connection(stream, &c));
        if started.is_err() {
            live::log("cannot start a request thread; the request is dropped");
        }
    }
    Ok(())
}

fn connection(mut stream: TcpStream, ctx: &Ctx) {
    stream.set_read_timeout(Some(IDLE)).ok();
    stream.set_write_timeout(Some(IDLE)).ok();
    stream.set_nodelay(true).ok();
    let sent = match http::read_request(&mut stream, READ_AT_MOST) {
        Incoming::Closed => Ok(()),
        Incoming::TooLarge => http::respond(&mut stream, 431, &[], b"", false),
        Incoming::Bad => http::respond(&mut stream, 400, &[], b"", false),
        Incoming::Request(head, body) => route(&mut stream, ctx, &head, &body),
    };
    if sent.is_ok() {
        stream.shutdown(std::net::Shutdown::Write).ok();
    }
}

/// The most sessions `/plan.json` reads when the page names none.
const PLAN_AT_MOST: usize = 12;

/// `GET /plan.json?s=<id>,<id>...`: the plan view's data (`reader::plan::read_group`) of the sessions picked on the
/// picture, each named by the start of its transcript name; without `s`, of the latest transcripts (at most
/// [`PLAN_AT_MOST`]). The sessions are read from the folder that holds the first.
fn plan_json(stream: &mut TcpStream, ctx: &Ctx, query: &str) -> std::io::Result<()> {
    let named: Vec<String> = crate::js::query_get(query, "s")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .map(str::to_owned)
        .collect();
    match plan_of(&session_folders(&ctx.home), &named, ctx.clock.now_ms()) {
        Ok(text) => json(stream, 200, &text, false),
        Err(why) => json(
            stream,
            404,
            &serde_json::json!({ "ok": false, "reason": why }).to_string(),
            false,
        ),
    }
}

/// A transcript in a session folder: the folder's place in the list, its name without `.jsonl`, when last written (ms).
struct Transcript {
    folder: usize,
    name: String,
    written: f64,
}

fn transcripts(folders: &[PathBuf]) -> Vec<Transcript> {
    let mut found = Vec::new();
    for (folder, dir) in folders.iter().enumerate() {
        let Ok(list) = std::fs::read_dir(dir) else {
            continue;
        };
        for e in list.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("jsonl") {
                continue;
            }
            let Some(name) = p.file_stem().and_then(|x| x.to_str()) else {
                continue;
            };
            let written = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0.0, |d| d.as_secs_f64() * 1000.0);
            found.push(Transcript {
                folder,
                name: name.to_owned(),
                written,
            });
        }
    }
    found
}

/// The plan data of the sessions `named` (or the latest ones), as JSON text.
fn plan_of(folders: &[PathBuf], named: &[String], now: f64) -> Result<String, String> {
    let mut found = transcripts(folders);
    let pick: Vec<&Transcript> = if named.is_empty() {
        found.sort_by(|a, b| b.written.total_cmp(&a.written));
        let mut latest: Vec<&Transcript> = found.iter().take(PLAN_AT_MOST).collect();
        latest.reverse();
        latest
    } else {
        named
            .iter()
            .filter_map(|n| found.iter().find(|t| t.name.starts_with(n.as_str())))
            .collect()
    };
    let first = pick.first().ok_or("no session to read")?;
    let root = folders.get(first.folder).ok_or("no session folder")?;
    let group: Vec<Vec<&str>> = pick
        .iter()
        .filter(|t| t.folder == first.folder)
        .map(|t| vec![t.name.as_str()])
        .collect();
    let data = reader::plan::read_group(root, &group, "Sessions picked on the picture", now)
        .map_err(|e| e.to_string())?;
    serde_json::to_string(&data).map_err(|e| e.to_string())
}

fn json(stream: &mut TcpStream, status: u16, body: &str, head_only: bool) -> std::io::Result<()> {
    http::respond(
        stream,
        status,
        &[
            ("content-type", CONTENT_TYPE),
            ("cache-control", CACHE_CONTROL),
        ],
        body.as_bytes(),
        head_only,
    )
}

fn route(stream: &mut TcpStream, ctx: &Ctx, head: &http::Head, body: &[u8]) -> std::io::Result<()> {
    let host = head.header("host");
    if host.is_none() && head.version == "HTTP/1.1" {
        return http::respond(stream, 400, &[], b"", false);
    }
    let (path, query) = guard::split_target(&head.target);
    let req = Request {
        method: &head.method,
        path,
        query,
        host,
        origin: head.header("origin"),
        sec_fetch_site: head.header("sec-fetch-site"),
        content_type: head.header("content-type"),
        body,
    };
    let head_only = head.method == "HEAD";
    match ctx.fences.handle(&req) {
        Some(Reply::Answer { status, body, .. }) => return json(stream, status, &body, head_only),
        Some(Reply::CloseWithoutAnswer) => {
            return stream.shutdown(std::net::Shutdown::Both);
        }
        None => {}
    }
    match (head.method.as_str(), guard::pathname(path).as_str()) {
        ("GET", "/" | "/index.html") => match ctx.page.read() {
            Ok(page) => http::respond(
                stream,
                200,
                &[
                    ("content-type", "text/html; charset=utf-8"),
                    ("cache-control", CACHE_CONTROL),
                    ("content-security-policy", CONTENT_SECURITY_POLICY),
                ],
                &page,
                false,
            ),
            Err(_) => json(
                stream,
                404,
                "{\"ok\":false,\"reason\":\"index.html not there\"}",
                false,
            ),
        },
        ("GET", p) if p.starts_with("/wasm/") => {
            serve_wasm(stream, ctx, p.get(6..).unwrap_or_default())
        }
        ("GET", "/plan.json") => plan_json(stream, ctx, query),
        ("GET", "/data.json") => {
            let data = live::lock(&ctx.feed).data.clone();
            match data {
                Some(text) => {
                    // his marks of seen, from the program's own file (R-092)
                    let marks = crate::seen::load(&crate::seen::file_of(&ctx.front));
                    json(stream, 200, &crate::seen::apply(&text, &marks), false)
                }
                None => http::respond(stream, 503, &[("cache-control", CACHE_CONTROL)], b"", false),
            }
        }
        ("POST", "/seen") => {
            let (status, text) = seen_reply(ctx, &req);
            json(stream, status, &text, false)
        }
        ("GET", "/live") => stream_live(stream, ctx),
        ("GET", "/session-file") => {
            if !guard::same_site(req.host, req.origin, req.sec_fetch_site) {
                return json(stream, 403, "{\"ok\":false}", false);
            }
            let data = live::lock(&ctx.feed).data.clone();
            let (status, text) =
                crate::session_file::serve(data.as_ref().map(|d| d.as_str()), query);
            json(stream, status, &text, false)
        }
        ("GET" | "POST", "/settings") => {
            let (status, text) = settings_reply(ctx.settings.as_deref(), &req);
            json(stream, status, &text, false)
        }
        _ => json(stream, 404, "{\"ok\":false}", head_only),
    }
}

/// `GET` and `POST /settings`: 404 as before when the program keeps no settings file; the page only, as the fences.
fn settings_reply(file: Option<&Path>, req: &Request<'_>) -> (u16, String) {
    let refused = |status: u16| (status, "{\"ok\":false}".to_owned());
    let Some(file) = file else {
        return refused(404);
    };
    if !guard::same_site(req.host, req.origin, req.sec_fetch_site) {
        return refused(403);
    }
    if req.method == "GET" {
        return (200, settings::load(file));
    }
    match settings::save(file, req.body) {
        Ok(()) => (200, "{\"ok\":true}".to_owned()),
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => refused(400),
        Err(e) => {
            live::log(&format!("the settings could not be saved: {e}"));
            refused(500)
        }
    }
}

/// `POST /seen`: "Mark as seen" or "Mark all as seen" ([`crate::seen`]), the page only, as the fences.
fn seen_reply(ctx: &Ctx, req: &Request<'_>) -> (u16, String) {
    let refused = |status: u16| (status, "{\"ok\":false}".to_owned());
    if !guard::same_site(req.host, req.origin, req.sec_fetch_site) {
        return refused(403);
    }
    let Some(mark) = crate::seen::mark_of(req.body) else {
        return refused(400);
    };
    let at = ctx.clock.now_ms();
    match crate::seen::save(&crate::seen::file_of(&ctx.front), &mark, at) {
        Ok(()) => (200, serde_json::json!({ "ok": true, "at": at }).to_string()),
        Err(e) => {
            live::log(&format!("the mark of seen could not be kept: {e}"));
            refused(500)
        }
    }
}

/// `/live`: the head and a `tick` at once, then every event the hub sends until the page goes away.
fn stream_live(stream: &mut TcpStream, ctx: &Ctx) -> std::io::Result<()> {
    http::start_stream(stream)?;
    let first = live::sse("tick", &live::tick(&ctx.feed, &ctx.clock));
    http::chunk(stream, first.as_bytes())?;
    let (tx, rx) = mpsc::channel();
    if ctx.hub.send(HubMsg::Join(tx)).is_err() {
        return Ok(());
    }
    while let Ok(line) = rx.recv() {
        http::chunk(stream, line.as_bytes())?;
    }
    Ok(())
}

/// The program: options, the socket, then [`serve`].
///
/// # Errors
/// What [`parse_options`], [`bind`] or [`serve`] gave.
pub fn run(argv: &[String]) -> Result<(), ServeError> {
    let opts = parse_options(argv, &|k| std::env::var(k).ok())?;
    let listener = bind(opts.port)?;
    serve(&listener, &opts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env_of(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |k| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| (*v).to_string())
        }
    }

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn the_options_default_as_today() {
        let o = parse_options(&[], &env_of(&[("USERPROFILE", "C:\\Users\\U")]));
        assert!(
            o.as_ref()
                .is_ok_and(|o| o.port == PORT && o.home == "C:\\Users\\U" && o.now.is_none())
        );
        assert!(
            o.is_ok_and(|o| o.logs.ends_with(".claude\\logs") && o.front.ends_with("round9\\tool"))
        );
    }

    #[test]
    fn the_options_point_at_a_fixture() {
        let a = args(&[
            "--home",
            "C:/f/home",
            "--repo",
            "C:/f/repo",
            "--logs",
            "C:/f/repo/.claude/logs",
            "--now",
            "1795000000000",
            "--port",
            "7439",
        ]);
        let o = parse_options(&a, &env_of(&[]));
        assert!(o.is_ok_and(|o| o.repo == "C:\\f\\repo"
            && o.home == "C:\\f\\home"
            && o.logs == Path::new("C:\\f\\repo\\.claude\\logs")
            && o.port == 7439
            && o.now.is_some_and(|n| (n - 1.795e12).abs() < 1.0)));
    }

    #[test]
    fn a_bad_option_is_refused() {
        let env = env_of(&[("USERPROFILE", "C:\\U")]);
        assert!(parse_options(&args(&["--port", "x"]), &env).is_err());
        assert!(parse_options(&args(&["--now"]), &env).is_err());
        assert!(parse_options(&args(&["--wide", "1"]), &env).is_err());
        assert!(
            parse_options(&[], &env_of(&[("USERPROFILE", "C:\\U"), ("PORT", "x")]))
                .is_ok_and(|o| o.port == PORT)
        );
    }

    #[test]
    fn the_served_page_holds_the_screens_frame_and_one_slot_for_each_screen() -> Result<(), String>
    {
        let js = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../glue/js");
        let mut slots: Vec<String> = std::fs::read_dir(&js)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok().and_then(|e| e.file_name().into_string().ok()))
            .filter(|n| n.starts_with("screen-") && n.ends_with(".js"))
            .collect();
        slots.sort();
        assert_eq!(slots.len(), 11, "{slots:?}");
        for name in slots.iter().map(String::as_str).chain(["screens.js"]) {
            let on_disk = std::fs::read(js.join(name)).map_err(|e| e.to_string())?;
            assert_eq!(built_script(name), Some(on_disk.as_slice()), "{name}");
        }
        assert_eq!(built_script("screen-history.js"), None);
        Ok(())
    }

    #[test]
    fn the_project_folder_names_are_dashed_as_today() {
        assert_eq!(
            dash("C:\\Users\\someone\\code\\shop"),
            "C--Users-someone-code-shop"
        );
        assert_eq!(dash("C:/a/b"), "C--a-b");
    }
}
