//! The fences of the session tool's server, ported from today's `tool/server` script (step 1.3 of the Rust migration): `GET /file`
//! (one file's text for the side panel), `GET /fail` (what a hook failed on or refused for a session), `GET /open`
//! (VS Code on a file) and `POST /outbox` (`outbox.rs`). Framework-neutral: a [`Request`] in, a [`Reply`] out; `None`
//! from [`Fences::handle`] means the route is not a fence and the HTTP server answers it as today. With a relay attached
//! ([`Fences::with_relay`], `answer.rs`) two more routes pass the same fence: `GET /relay` (a session's mod takes what
//! the page queued for it) and `POST /relay/report` (the mod says what each call gave); without one they stay 404.
//!
//! Where the port answers differently from today's server, on purpose (each case is in the oracle replay): a path that
//! reaches `.git` or an env file by another spelling (`.GIT`, an 8.3 name such as `GIT~1`, an NTFS stream suffix) is
//! refused, because the check reads the real names; a request without a Host header is refused here (Node answers 400
//! before its handler); a transcript whose `hookErrors` is a number no longer ends the server; `/open` starts `Code.exe`
//! itself, never through a shell, and says so when VS Code cannot be started.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

use crate::answer::Relay;
use crate::js::{self, Json};
use crate::outbox;

/// Bytes of a file sent at most; the page says when a file is longer.
pub const MAX_FILE: u64 = 300_000;
/// The content type of every fence reply.
pub const CONTENT_TYPE: &str = "application/json";
/// The `cache-control` header every fence reply carries.
pub const CACHE_CONTROL: &str = "no-store";

const BINARY_PROBE: usize = 8000;
const LIST_MAX: usize = 300;
const ITEMS_MAX: usize = 80;
const FIELDS_MAX: usize = 700;
const TRANSCRIPT_TEXT_MAX: usize = 3000;

/// The extension of a hook's script as the app names it in a transcript's hook errors: text to match, not a program
/// this crate runs.
const HOOK_SCRIPT_EXT: &str = "mjs";

const OUTSIDE: &str = "it is outside the repository";
const NO_FILE: &str = "there is no such file";
const HIDDEN: &str = "git internals and env files are not shown";
const NOT_FROM_PAGE: &str = "not from the page";

/// One request, as much of it as the fences read.
#[derive(Debug, Clone, Copy, Default)]
pub struct Request<'a> {
    /// `GET`, `POST`, ...
    pub method: &'a str,
    /// The request target's path, before `?` (see [`split_target`]).
    pub path: &'a str,
    /// The raw query, after `?`, without a fragment.
    pub query: &'a str,
    /// The `Host` header.
    pub host: Option<&'a str>,
    /// The `Origin` header.
    pub origin: Option<&'a str>,
    /// The `Sec-Fetch-Site` header.
    pub sec_fetch_site: Option<&'a str>,
    /// The `Content-Type` header: carried, not checked (today's server does not check it either).
    pub content_type: Option<&'a str>,
    /// The body (`POST /outbox`): at most [`outbox::READ_AT_MOST`] bytes need reading.
    pub body: &'a [u8],
}

/// What the HTTP server sends back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    /// A status and a body; send it with `content-type` and `cache-control: no-store` ([`CACHE_CONTROL`]).
    Answer {
        /// HTTP status.
        status: u16,
        /// Always [`CONTENT_TYPE`].
        content_type: &'static str,
        /// The JSON text.
        body: String,
    },
    /// Close the connection without an answer (an outbox body over the limit, as today).
    CloseWithoutAnswer,
}

pub(crate) fn answer(status: u16, fields: Vec<(&str, Json)>) -> Reply {
    let obj = Json::Obj(
        fields
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    );
    Reply::Answer {
        status,
        content_type: CONTENT_TYPE,
        body: js::stringify(&obj),
    }
}

pub(crate) fn refuse(status: u16, reason: &str) -> Reply {
    answer(
        status,
        vec![
            ("ok", Json::Bool(false)),
            ("reason", Json::Str(reason.to_string())),
        ],
    )
}

/// Where the fences look.
#[derive(Debug, Clone)]
pub struct Config {
    /// The repository: `/file` reads only inside it, `/open` inside it or the home folder.
    pub repo: PathBuf,
    /// The home folder (`os.homedir()` today).
    pub home: PathBuf,
    /// The hook logs (`HOOK_LOGS`, else `<repo>/.claude/logs`).
    pub logs: PathBuf,
    /// The session folders that exist under `<home>/.claude/projects` (today's `FOLDERS`).
    pub folders: Vec<PathBuf>,
    /// `tool/live/outbox.jsonl`.
    pub outbox: PathBuf,
}

/// Opens a file in the editor; [`VsCode`] in the program, a recorder in tests.
pub trait Launcher {
    /// Opens `target` (`<path>` or `<path>:<line>`).
    fn open_in_editor(&self, target: &str) -> std::io::Result<()>;
}

/// Starts VS Code's `Code.exe` directly with `-g <target>`: no shell, so no character of a path can start anything else.
#[derive(Debug, Clone, Copy, Default)]
pub struct VsCode;

impl Launcher for VsCode {
    fn open_in_editor(&self, target: &str) -> std::io::Result<()> {
        let exe = code_exe().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, "Code.exe was not found")
        })?;
        let mut child = Command::new(exe)
            .arg("-g")
            .arg(target)
            .env_remove("ELECTRON_RUN_AS_NODE")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        std::thread::spawn(move || child.wait().is_ok());
        Ok(())
    }
}

/// `code` on the PATH is `bin\code.cmd` beside `..\Code.exe`; else the two usual install folders.
fn code_exe() -> Option<PathBuf> {
    let on_path = std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths).find_map(|dir| {
            if !dir.join("code.cmd").is_file() {
                return None;
            }
            let exe = dir.parent()?.join("Code.exe");
            exe.is_file().then_some(exe)
        })
    });
    on_path.or_else(|| {
        [
            ("LOCALAPPDATA", r"Programs\Microsoft VS Code\Code.exe"),
            ("ProgramFiles", r"Microsoft VS Code\Code.exe"),
        ]
        .into_iter()
        .filter_map(|(var, rel)| std::env::var_os(var).map(|base| PathBuf::from(base).join(rel)))
        .find(|exe| exe.is_file())
    })
}

#[derive(Debug, Clone)]
struct HookError {
    ms: f64,
    text: String,
}

#[derive(Debug)]
struct Transcript {
    size: u64,
    modified: Option<SystemTime>,
    errors: Vec<HookError>,
}

#[derive(Debug, Clone, Copy)]
enum Route<'r> {
    File,
    Fail,
    Open,
    Outbox,
    RelayTake(&'r Relay),
    RelayReport(&'r Relay),
}

/// The four fences, with what they need to know.
#[derive(Debug)]
pub struct Fences<L> {
    repo: String,
    repo_real: String,
    home: String,
    logs: PathBuf,
    folders: Vec<PathBuf>,
    outbox: PathBuf,
    launcher: L,
    transcripts: Mutex<HashMap<PathBuf, Transcript>>,
    relay: Option<Arc<Relay>>,
}

impl<L: Launcher> Fences<L> {
    /// The repository's real path is read once here, as today's server reads it at start.
    pub fn new(config: Config, launcher: L) -> Self {
        let repo = absolute(&config.repo);
        let repo_real =
            std::fs::canonicalize(&repo).map_or_else(|_| repo.clone(), |p| plain_path(&p));
        Self {
            home: absolute(&config.home),
            repo,
            repo_real,
            logs: config.logs,
            folders: config.folders,
            outbox: config.outbox,
            launcher,
            transcripts: Mutex::new(HashMap::new()),
            relay: None,
        }
    }

    /// The fences with the live relay: each entry the outbox writes is also queued for its session's mod.
    #[must_use]
    pub fn with_relay(mut self, relay: Arc<Relay>) -> Self {
        self.relay = Some(relay);
        self
    }

    /// The launcher given at start.
    pub fn launcher(&self) -> &L {
        &self.launcher
    }

    /// The reply of a fence, or `None` when the request is for no fence (the HTTP server answers it as today:
    /// the page, `/data.json`, `/live`, else 404 `{"ok":false}`).
    pub fn handle(&self, req: &Request<'_>) -> Option<Reply> {
        let relay = self.relay.as_deref();
        let route = match (req.method, pathname(req.path).as_str(), relay) {
            ("GET", "/file", _) => Route::File,
            ("GET", "/fail", _) => Route::Fail,
            ("GET", "/open", _) => Route::Open,
            ("POST", "/outbox", _) => Route::Outbox,
            ("GET", "/relay", Some(r)) => Route::RelayTake(r),
            ("POST", "/relay/report", Some(r)) => Route::RelayReport(r),
            _ => return None,
        };
        if !same_site(req.host, req.origin, req.sec_fetch_site) {
            return Some(refuse(403, NOT_FROM_PAGE));
        }
        Some(match route {
            Route::File => self.file(req.query),
            Route::Fail => self.fail(req.query),
            Route::Open => self.open(req.query),
            Route::Outbox => match relay {
                Some(r) => outbox::queue_then(&self.outbox, req.body, |e| {
                    r.accept(e);
                }),
                None => outbox::queue(&self.outbox, req.body),
            },
            Route::RelayTake(r) => r.take_reply(req.query),
            Route::RelayReport(r) => r.report_reply(req.body),
        })
    }

    // ---- GET /file: one file's text, read-only, inside the repository by its real path -----------------------------

    fn file(&self, query: &str) -> Reply {
        let raw = js::query_get(query, "path").unwrap_or_default();
        if raw.is_empty() || raw.contains(['\0', '\r', '\n']) {
            return refuse(400, "no usable path");
        }
        let p = win_resolve(&self.repo, &raw);
        if !inside_lexical(&self.repo, &p) {
            return refuse(403, OUTSIDE);
        }
        if never_found(&p) {
            return refuse(404, NO_FILE);
        }
        let Ok(real) = std::fs::canonicalize(&p) else {
            return refuse(404, NO_FILE);
        };
        let Ok(meta) = std::fs::metadata(&real) else {
            return refuse(404, NO_FILE);
        };
        let Some(segs) = segments_under(&self.repo_real, &plain_path(&real)) else {
            return refuse(403, OUTSIDE);
        };
        if segs.iter().any(|s| s.eq_ignore_ascii_case(".git"))
            || segs.last().is_some_and(|s| is_env_name(s))
        {
            return refuse(403, HIDDEN);
        }
        if meta.is_dir() {
            return answer(
                200,
                vec![
                    ("ok", Json::Bool(true)),
                    ("dir", Json::Bool(true)),
                    ("names", Json::Arr(list_names(&real))),
                ],
            );
        }
        if !meta.is_file() {
            return refuse(404, NO_FILE);
        }
        let size = meta.len();
        let shown = size.min(MAX_FILE);
        let Some(buf) = read_prefix(&real, shown) else {
            return refuse(500, "it could not be read");
        };
        if buf.iter().take(BINARY_PROBE).any(|&b| b == 0) {
            return answer(
                200,
                vec![
                    ("ok", Json::Bool(false)),
                    ("reason", Json::Str("it is not a text file".into())),
                ],
            );
        }
        answer(
            200,
            vec![
                ("ok", Json::Bool(true)),
                ("path", Json::Str(segs.join("/"))),
                ("size", Json::Num(js::count_to_number(size))),
                ("shown", Json::Num(js::count_to_number(shown))),
                (
                    "text",
                    Json::Str(String::from_utf8_lossy(&buf).into_owned()),
                ),
            ],
        )
    }

    // ---- GET /open: VS Code on a file inside the repository or the home folder ---------------------------------------

    fn open(&self, query: &str) -> Reply {
        let raw = js::query_get(query, "path").unwrap_or_default();
        if raw.is_empty() || raw.contains(['"', '%', '\r', '\n', '\0', '`']) {
            return refuse(400, "no usable path");
        }
        let p = win_resolve(&self.repo, &raw);
        if !inside_lexical(&self.repo, &p) && !inside_lexical(&self.home, &p) {
            return refuse(403, "outside the repository and the home folder");
        }
        if never_found(&p) || !Path::new(&p).exists() {
            return refuse(404, "no such file");
        }
        let line = js::query_get(query, "line").map_or(0.0, |l| js::string_to_number(&l));
        let target = if line > 0.0 {
            format!("{p}:{}", js::number_to_string(line))
        } else {
            p
        };
        match self.launcher.open_in_editor(&target) {
            Ok(()) => answer(200, vec![("ok", Json::Bool(true))]),
            Err(_) => refuse(500, "VS Code could not be started"),
        }
    }

    // ---- GET /fail: what a hook failed on or refused, from its log and the session's transcript ---------------------

    fn fail(&self, query: &str) -> Reply {
        let sid = js::query_get(query, "session").unwrap_or_default();
        let part = js::query_get(query, "part").unwrap_or_default();
        let want = if js::query_get(query, "result").as_deref() == Some("refused") {
            "refused"
        } else {
            "failed"
        };
        let name = match part.strip_prefix("hook:") {
            Some(n) if is_session_id(&sid) && is_hook_name(n) => n,
            _ => return refuse(400, "need session (8 hex digits) and part (hook:name)"),
        };
        let mut items = self.log_items(name, &sid, want);
        if want == "failed" {
            items.extend(self.transcript_items(name, &sid));
        }
        items.sort_by(|a, b| sort_key(&a.ms).total_cmp(&sort_key(&b.ms)));
        let keep = items.split_off(items.len().saturating_sub(ITEMS_MAX));
        answer(
            200,
            vec![
                ("ok", Json::Bool(true)),
                (
                    "items",
                    Json::Arr(keep.into_iter().map(Item::into_json).collect()),
                ),
            ],
        )
    }

    fn log_items(&self, name: &str, sid: &str, want: &str) -> Vec<Item> {
        let text = std::fs::read(self.logs.join(format!("{name}.jsonl")))
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        let mut items = Vec::new();
        let mut first: Option<(usize, Json)> = None;
        let mut worst: Option<(usize, Json)> = None;
        for (n, line) in text.split('\n').enumerate() {
            if line.is_empty() || !line.contains(sid) {
                continue;
            }
            let Some(o) = js::parse(line) else { continue };
            let Some(h) = hook_line(name, &o) else {
                continue;
            };
            if h.session != sid || !field_truthy(&o, "t") {
                continue;
            }
            if want == "failed" && name == "window-ceiling" && past_line(&o) {
                if first.is_none() {
                    first = Some((n, o.clone()));
                }
                if worst.as_ref().is_none_or(|(_, w)| ratio(&o) > ratio(w)) {
                    worst = Some((n, o.clone()));
                }
            }
            if h.result == want {
                items.push(log_item(&o));
            }
        }
        if let Some((_, f)) = &first {
            items.push(Item::log(
                field(f, "t"),
                format!("First past the line. {}", window_text(f)),
            ));
        }
        if let Some((wn, w)) = &worst
            && first.as_ref().is_none_or(|(fnum, _)| fnum != wn)
        {
            items.push(Item::log(
                field(w, "t"),
                format!("Furthest past the line. {}", window_text(w)),
            ));
        }
        items
    }

    fn transcript_items(&self, name: &str, sid: &str) -> Vec<Item> {
        let needle = format!("hooks/{name}.{HOOK_SCRIPT_EXT}");
        let mut items = Vec::new();
        for dir in &self.folders {
            let Some(file) = first_transcript(dir, sid) else {
                continue;
            };
            for e in self.hook_errors(&file) {
                if e.text.replace('\\', "/").contains(&needle) {
                    let text = js::trim(strip_bracket_prefix(&e.text));
                    items.push(Item {
                        ms: Json::Num(e.ms),
                        src: "transcript",
                        text: js::slice_utf16(text, TRANSCRIPT_TEXT_MAX).to_string(),
                        fields: None,
                    });
                }
            }
        }
        items
    }

    /// The hook errors the app recorded in one transcript, read again only when its size or time changed.
    fn hook_errors(&self, file: &Path) -> Vec<HookError> {
        let Ok(meta) = std::fs::metadata(file) else {
            return Vec::new();
        };
        let (size, modified) = (meta.len(), meta.modified().ok());
        if let Some(t) = self
            .transcripts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(file)
            && t.size == size
            && t.modified == modified
        {
            return t.errors.clone();
        }
        let Ok(bytes) = std::fs::read(file) else {
            return Vec::new();
        };
        let errors = scan_hook_errors(&String::from_utf8_lossy(&bytes));
        self.transcripts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(
                file.to_path_buf(),
                Transcript {
                    size,
                    modified,
                    errors: errors.clone(),
                },
            );
        errors
    }
}

// ---- the site: the page only ---------------------------------------------------------------------------------------

/// Today's `sameSite`: the host is this machine by name (DNS rebinding is refused), and neither `Sec-Fetch-Site` nor
/// `Origin` names another site.
pub fn same_site(host: Option<&str>, origin: Option<&str>, sec_fetch_site: Option<&str>) -> bool {
    let host = host.unwrap_or_default();
    if !host_is_local(host) {
        return false;
    }
    if sec_fetch_site.is_some_and(|sf| !sf.is_empty() && sf != "same-origin" && sf != "none") {
        return false;
    }
    !origin.is_some_and(|o| !o.is_empty() && o.strip_prefix("http://") != Some(host))
}

fn host_is_local(h: &str) -> bool {
    let rest = ["localhost", "127.0.0.1", "[::1]"]
        .iter()
        .find_map(|name| h.strip_prefix(name));
    match rest {
        Some("") => true,
        Some(r) => r
            .strip_prefix(':')
            .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())),
        None => false,
    }
}

// ---- the request target --------------------------------------------------------------------------------------------

/// A request target split into its path and raw query; a fragment is dropped.
pub fn split_target(target: &str) -> (&str, &str) {
    let no_fragment = target.split_once('#').map_or(target, |(a, _)| a);
    no_fragment.split_once('?').unwrap_or((no_fragment, ""))
}

/// `new URL(path, 'http://localhost').pathname` as far as routing needs it: an origin or `//host` in front is dropped,
/// `\` counts as `/`, and `.`, `..` and their `%2e` spellings are resolved. Other characters are left as they are.
pub fn pathname(path: &str) -> String {
    let path = strip_origin(path);
    let body = path.strip_prefix(['/', '\\']).unwrap_or(path);
    let parts: Vec<&str> = body.split(['/', '\\']).collect();
    let last = parts.len().saturating_sub(1);
    let mut segs: Vec<&str> = Vec::new();
    for (i, s) in parts.iter().enumerate() {
        let dots = dot_segment(s);
        if dots == 2 {
            segs.pop();
        }
        if dots == 0 {
            segs.push(s);
        } else if i == last {
            segs.push("");
        }
    }
    format!("/{}", segs.join("/"))
}

fn dot_segment(s: &str) -> u8 {
    match s.to_ascii_lowercase().as_str() {
        "." | "%2e" => 1,
        ".." | ".%2e" | "%2e." | "%2e%2e" => 2,
        _ => 0,
    }
}

fn strip_origin(path: &str) -> &str {
    let after_scheme = ["http:", "https:"].iter().find_map(|s| {
        path.get(..s.len())
            .filter(|h| h.eq_ignore_ascii_case(s))
            .and_then(|_| path.get(s.len()..))
    });
    let rest = after_scheme.unwrap_or(path);
    if !rest
        .get(..2)
        .is_some_and(|h| h.chars().all(|c| c == '/' || c == '\\'))
    {
        return rest;
    }
    let authority = rest.get(2..).unwrap_or_default();
    authority
        .find(['/', '\\'])
        .and_then(|i| authority.get(i..))
        .unwrap_or("/")
}

// ---- paths: Node's path.win32, then the real path ------------------------------------------------------------------

fn is_sep(b: u8) -> bool {
    b == b'/' || b == b'\\'
}

struct Root<'a> {
    device: String,
    tail: &'a str,
    absolute: bool,
}

/// The device (`C:`, `\\server\share`, `\\?`, `\\.`), the rest, and whether the path is absolute, as Node reads them.
fn parse_root(p: &str) -> Root<'_> {
    let b = p.as_bytes();
    let at = |i: usize| b.get(i).copied();
    let sep_at = |i: usize| at(i).is_some_and(is_sep);
    let plain = |absolute: bool, from: usize| Root {
        device: String::new(),
        tail: p.get(from..).unwrap_or_default(),
        absolute,
    };
    if b.len() == 1 {
        return if sep_at(0) {
            plain(true, 1)
        } else {
            plain(false, 0)
        };
    }
    if sep_at(0) {
        if !sep_at(1) {
            return plain(true, 1);
        }
        let rest = p.get(2..).unwrap_or_default();
        if let Some(fe) = rest.find(['/', '\\'])
            && fe > 0
        {
            let first = rest.get(..fe).unwrap_or_default();
            let after = rest
                .get(fe..)
                .unwrap_or_default()
                .trim_start_matches(['/', '\\']);
            if !after.is_empty() {
                if first == "." || first == "?" {
                    return Root {
                        device: format!(r"\\{first}"),
                        tail: p.get(4..).unwrap_or_default(),
                        absolute: true,
                    };
                }
                let end = after.find(['/', '\\']).unwrap_or(after.len());
                let (second, tail) = after.split_at_checked(end).unwrap_or((after, ""));
                return Root {
                    device: format!(r"\\{first}\{second}"),
                    tail,
                    absolute: true,
                };
            }
        }
        return plain(true, 0);
    }
    if at(0).is_some_and(|c| c.is_ascii_alphabetic()) && at(1) == Some(b':') {
        let device = p.get(..2).unwrap_or_default().to_string();
        return if sep_at(2) {
            Root {
                device,
                tail: p.get(3..).unwrap_or_default(),
                absolute: true,
            }
        } else {
            Root {
                device,
                tail: p.get(2..).unwrap_or_default(),
                absolute: false,
            }
        };
    }
    plain(false, 0)
}

fn normalize_segments(tail: &str) -> String {
    let mut segs: Vec<&str> = Vec::new();
    for s in tail.split(['/', '\\']) {
        match s {
            "" | "." => {}
            ".." => {
                segs.pop();
            }
            _ => segs.push(s),
        }
    }
    segs.join("\\")
}

/// `path.win32.resolve(base, raw)` for an absolute `base`. A drive-relative path on another drive (`D:x`) is taken
/// from that drive's root, where Node may take that drive's current folder: outside the repository either way.
pub fn win_resolve(base: &str, raw: &str) -> String {
    let r = parse_root(raw);
    let mut device = r.device;
    let mut tail = format!("{}\\", r.tail);
    let mut absolute = r.absolute;
    if !(absolute && !device.is_empty()) {
        let b = parse_root(base);
        if device.is_empty()
            || b.device.is_empty()
            || device.to_lowercase() == b.device.to_lowercase()
        {
            if device.is_empty() {
                device = b.device;
            }
            if !absolute {
                tail = format!("{}\\{tail}", b.tail);
                absolute = b.absolute;
            }
        } else {
            absolute = true;
        }
    }
    let norm = normalize_segments(&tail);
    if absolute {
        format!("{device}\\{norm}")
    } else if device.is_empty() && norm.is_empty() {
        ".".to_string()
    } else {
        format!("{device}{norm}")
    }
}

fn absolute(p: &Path) -> String {
    win_resolve(&p.to_string_lossy(), ".")
}

/// Today's `inside(base, p)`: `path.relative(base, p)` is empty, or neither starts with `..` nor is absolute.
fn inside_lexical(base: &str, p: &str) -> bool {
    let (b, q) = (base.to_lowercase(), p.to_lowercase());
    if q == b {
        return true;
    }
    let Some(rest) = q.strip_prefix(b.as_str()) else {
        return false;
    };
    let rest = if b.ends_with('\\') {
        rest
    } else {
        match rest.strip_prefix('\\') {
            Some(r) => r,
            None => return false,
        }
    };
    !rest.starts_with("..") && !win_is_absolute(rest)
}

fn win_is_absolute(p: &str) -> bool {
    let b = p.as_bytes();
    b.first().copied().is_some_and(is_sep)
        || (b.first().is_some_and(u8::is_ascii_alphabetic)
            && b.get(1) == Some(&b':')
            && b.get(2).copied().is_some_and(is_sep))
}

/// A resolved path today's server never finds: a segment ending in a dot or a space (Node reads paths by their long
/// form, where Windows keeps those characters), or a Windows device name such as `NUL` (never opened here). The
/// first segment (the drive or server) is not a name.
fn never_found(p: &str) -> bool {
    p.split(['\\', '/'])
        .enumerate()
        .any(|(i, s)| i > 0 && (s.ends_with(['.', ' ']) || is_device_name(s)))
}

fn is_device_name(seg: &str) -> bool {
    let stem = seg
        .split(['.', ':'])
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ');
    let up = stem.to_ascii_uppercase();
    matches!(
        up.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|d| {
        up.strip_prefix(d).is_some_and(|n| {
            matches!(
                n,
                "0" | "1"
                    | "2"
                    | "3"
                    | "4"
                    | "5"
                    | "6"
                    | "7"
                    | "8"
                    | "9"
                    | "\u{b9}"
                    | "\u{b2}"
                    | "\u{b3}"
            )
        })
    })
}

fn is_env_name(seg: &str) -> bool {
    seg.get(..4).is_some_and(|h| h.eq_ignore_ascii_case(".env"))
}

/// A path as text without the verbatim prefix `canonicalize` adds (`\\?\C:\`, `\\?\UNC\`).
fn plain_path(p: &Path) -> String {
    let s = p.to_string_lossy();
    if let Some(r) = s.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{r}")
    } else if let Some(r) = s.strip_prefix(r"\\?\") {
        r.to_string()
    } else {
        s.into_owned()
    }
}

/// The segments of `p` below `base`, compared name by name without case; `None` when `p` is not below `base`.
fn segments_under(base: &str, p: &str) -> Option<Vec<String>> {
    let parts = |s: &str| {
        s.split(['\\', '/'])
            .filter(|c| !c.is_empty())
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let (b, q) = (parts(base), parts(p));
    let (head, tail) = q.split_at_checked(b.len())?;
    head.iter()
        .zip(&b)
        .all(|(x, y)| x.to_lowercase() == y.to_lowercase())
        .then(|| tail.to_vec())
}

fn list_names(dir: &Path) -> Vec<Json> {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .take(LIST_MAX)
                .map(|e| Json::Str(e.file_name().to_string_lossy().into_owned()))
                .collect()
        })
        .unwrap_or_default()
}

/// The first `n` bytes, zero-filled past the end if the file shrank (as today's buffer is).
fn read_prefix(path: &Path, n: u64) -> Option<Vec<u8>> {
    let len = usize::try_from(n).ok()?;
    let mut buf = Vec::with_capacity(len);
    std::fs::File::open(path)
        .and_then(|f| f.take(n).read_to_end(&mut buf))
        .ok()?;
    buf.resize(len, 0);
    Some(buf)
}

// ---- /fail: the hook logs and transcripts --------------------------------------------------------------------------

/// One hook-log line as today's `hookLine` reads it: the session's first 8 characters and passed, refused or failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookLine {
    /// The first 8 characters of `session` (or `sess`).
    pub session: String,
    /// `passed`, `refused` or `failed`.
    pub result: &'static str,
}

/// `hookLine(name, o)`; `None` for a line without a session or a window-ceiling test marker.
pub fn hook_line(name: &str, o: &Json) -> Option<HookLine> {
    let who = [o.get("session"), o.get("sess")]
        .into_iter()
        .flatten()
        .find(|v| v.truthy())
        .map(Json::to_js_string)
        .unwrap_or_default();
    let session = js::slice_utf16(&who, 8).to_string();
    if session.is_empty() {
        return None;
    }
    let decision = o.get("decision");
    if name == "window-ceiling" && field_truthy(o, "ev") && decision.is_none() {
        return None;
    }
    let d = decision
        .or_else(|| o.get("ev"))
        .map_or_else(|| "undefined".to_string(), Json::to_js_string);
    let result = if matches!(
        d.as_str(),
        "deny" | "refuse" | "refused" | "block" | "blocked"
    ) {
        "refused"
    } else if matches!(d.as_str(), "error" | "fail" | "failed" | "crash")
        || field_truthy(o, "error")
    {
        "failed"
    } else {
        "passed"
    };
    Some(HookLine { session, result })
}

fn is_session_id(s: &str) -> bool {
    s.len() == 8 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_hook_name(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b == b'-' || b.is_ascii_lowercase())
}

fn field(o: &Json, key: &str) -> Json {
    o.get(key).cloned().unwrap_or(Json::Null)
}

fn field_truthy(o: &Json, key: &str) -> bool {
    o.get(key).is_some_and(Json::truthy)
}

fn past_line(o: &Json) -> bool {
    match (o.get("ctx"), o.get("line")) {
        (Some(c), Some(l)) => {
            !field_truthy(o, "agent") && c.truthy() && l.truthy() && js::js_greater(c, l)
        }
        _ => false,
    }
}

fn ratio(o: &Json) -> f64 {
    let n = |k: &str| o.get(k).map_or(f64::NAN, Json::to_number);
    n("ctx") / n("line")
}

fn window_text(o: &Json) -> String {
    let loc = |k: &str| o.get(k).map(Json::to_locale_string).unwrap_or_default();
    let tool = o
        .get("tool")
        .filter(|t| t.truthy())
        .map(|t| format!(" (at a {} call)", t.to_js_string()))
        .unwrap_or_default();
    format!(
        "The window was at {} tokens, past its line of {}{tool}.",
        loc("ctx"),
        loc("line")
    )
}

fn log_item(o: &Json) -> Item {
    const DROP: [&str; 7] = ["t", "session", "sess", "decision", "ev", "why", "error"];
    let why = [o.get("why"), o.get("error")]
        .into_iter()
        .flatten()
        .find(|v| v.truthy())
        .map(Json::to_js_string)
        .unwrap_or_default();
    let rest = match o {
        Json::Obj(fields) => Json::Obj(
            fields
                .iter()
                .filter(|(k, _)| !DROP.contains(&k.as_str()))
                .cloned()
                .collect(),
        ),
        _ => Json::Obj(Vec::new()),
    };
    Item {
        ms: field(o, "t"),
        src: "log",
        text: why,
        fields: Some(js::slice_utf16(&js::stringify(&rest), FIELDS_MAX).to_string()),
    }
}

/// The order `a.ms - b.ms` gives; a value that is not a number goes last.
fn sort_key(ms: &Json) -> f64 {
    let n = ms.to_number();
    if n.is_nan() { f64::INFINITY } else { n + 0.0 }
}

fn first_transcript(dir: &Path, sid: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|n| n.starts_with(sid) && n.ends_with(".jsonl"))
        .map(|n| dir.join(n))
}

fn scan_hook_errors(text: &str) -> Vec<HookError> {
    let mut errors = Vec::new();
    for line in text.split('\n') {
        if !line.contains("stop_hook_summary") {
            continue;
        }
        let Some(o) = js::parse(line) else { continue };
        if !matches!(o.get("subtype"), Some(Json::Str(s)) if s == "stop_hook_summary") {
            continue;
        }
        let parsed = o
            .get("timestamp")
            .map_or(f64::NAN, |t| js::date_parse(&t.to_js_string()));
        let ms = if parsed.is_nan() { 0.0 } else { parsed + 0.0 };
        match o.get("hookErrors") {
            Some(Json::Arr(list)) => errors.extend(list.iter().map(|e| HookError {
                ms,
                text: e.to_js_string(),
            })),
            Some(Json::Str(s)) => errors.extend(s.chars().map(|c| HookError {
                ms,
                text: c.to_string(),
            })),
            _ => {}
        }
    }
    errors
}

/// `text.replace(/^\[[^\]]*\]:\s*/, '')`.
fn strip_bracket_prefix(s: &str) -> &str {
    let Some(after_open) = s.strip_prefix('[') else {
        return s;
    };
    let Some(close) = after_open.find(']') else {
        return s;
    };
    match after_open.get(close..).and_then(|r| r.strip_prefix("]:")) {
        Some(rest) => rest.trim_start_matches(js::is_js_space),
        None => s,
    }
}

struct Item {
    ms: Json,
    src: &'static str,
    text: String,
    fields: Option<String>,
}

impl Item {
    fn log(ms: Json, text: String) -> Self {
        Self {
            ms,
            src: "log",
            text,
            fields: None,
        }
    }

    fn into_json(self) -> Json {
        let mut f = vec![
            ("ms".to_string(), self.ms),
            ("src".to_string(), Json::Str(self.src.to_string())),
            ("text".to_string(), Json::Str(self.text)),
        ];
        if let Some(x) = self.fields {
            f.push(("fields".to_string(), Json::Str(x)));
        }
        Json::Obj(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pathname_matches_node_url() {
        let cases = [
            ("/file", "/file"),
            ("/./file", "/file"),
            ("/a/../file", "/file"),
            ("/%2e%2e/file", "/file"),
            ("/%2E./file", "/file"),
            ("//file", "/"),
            ("http://127.0.0.1:7429/file", "/file"),
            (r"\file", "/file"),
            ("/file/", "/file/"),
            ("/FILE", "/FILE"),
            ("/%66ile", "/%66ile"),
            ("/a/b/..", "/a/"),
            ("/a/.", "/a/"),
            ("/..", "/"),
            (r"/sub\..\file", "/file"),
        ];
        for (input, node) in cases {
            assert_eq!(pathname(input), node, "{input}");
        }
    }

    #[test]
    fn same_site_matches_today() {
        let cases = [
            (Some("127.0.0.1:7429"), None, None, true),
            (Some("localhost"), None, None, true),
            (Some("[::1]:1"), None, None, true),
            (Some("LOCALHOST"), None, None, false),
            (Some("localhost.evil.com"), None, None, false),
            (Some("127.0.0.1:"), None, None, false),
            (None, None, None, false),
            (
                Some("127.0.0.1:7429"),
                Some("http://127.0.0.1:7429"),
                None,
                true,
            ),
            (
                Some("127.0.0.1:7429"),
                Some("http://localhost:7429"),
                None,
                false,
            ),
            (Some("127.0.0.1:7429"), Some("null"), None, false),
            (Some("127.0.0.1:7429"), Some(""), None, true),
            (Some("127.0.0.1:7429"), None, Some("same-site"), false),
            (Some("127.0.0.1:7429"), None, Some("none"), true),
            (Some("127.0.0.1:7429"), None, Some("same-origin"), true),
            (Some("127.0.0.1:7429"), None, Some(""), true),
        ];
        for (host, origin, sfs, want) in cases {
            assert_eq!(
                same_site(host, origin, sfs),
                want,
                "{host:?} {origin:?} {sfs:?}"
            );
        }
    }

    /// Expected values printed by Node v24 `path.win32.resolve(base, raw)`, `base` as below.
    #[test]
    fn win_resolve_matches_node() {
        let base = r"C:\rust-work\repo";
        let cases = [
            ("a.md", r"C:\rust-work\repo\a.md"),
            ("sub/b.txt", r"C:\rust-work\repo\sub\b.txt"),
            (r"..\x", r"C:\rust-work\x"),
            ("C:/Windows", r"C:\Windows"),
            ("C:x", r"C:\rust-work\repo\x"),
            ("c:x", r"c:\rust-work\repo\x"),
            (r"\rooted", r"C:\rooted"),
            ("/rooted", r"C:\rooted"),
            (r"\\server\share\f", r"\\server\share\f"),
            ("//server/share/f", r"\\server\share\f"),
            (r"\\?\C:\x", r"\\?\C:\x"),
            (r"\\.\NUL", r"\\.\NUL"),
            ("a/./b/../c", r"C:\rust-work\repo\a\c"),
            ("", r"C:\rust-work\repo"),
            (".", r"C:\rust-work\repo"),
            (r"a\", r"C:\rust-work\repo\a"),
            (r"sub\..\..\..", r"C:\"),
            (r"C:\rust-work\repo\a.md", r"C:\rust-work\repo\a.md"),
            (r"\\server", r"C:\server"),
            (r"\\server\", r"C:\server"),
            ("a b.md", r"C:\rust-work\repo\a b.md"),
            ("\u{e9}.md", "C:\\rust-work\\repo\\\u{e9}.md"),
            (r"D:\x\..\y", r"D:\y"),
            ("a/b/", r"C:\rust-work\repo\a\b"),
        ];
        for (raw, node) in cases {
            assert_eq!(win_resolve(base, raw), node, "{raw}");
        }
    }

    /// Expected values printed by Node v24 with today's `inside(base, p)` over `path.win32.relative`.
    #[test]
    fn inside_lexical_matches_node() {
        let base = r"C:\rust-work\repo";
        let cases = [
            (r"C:\rust-work\repo", true),
            (r"C:\rust-work\repo\a", true),
            (r"c:\RUST-WORK\REPO\a", true),
            (r"C:\rust-work\repo2\a", false),
            (r"C:\rust-work", false),
            (r"D:\rust-work\repo\a", false),
            (r"C:\rust-work\repo\..foo", false),
            (r"\\server\share", false),
            (r"C:\rust-work\repo\sub\x.txt", true),
        ];
        for (p, node) in cases {
            assert_eq!(inside_lexical(base, p), node, "{p}");
        }
    }

    #[test]
    fn never_found_takes_trailing_dots_spaces_and_devices() {
        let cases = [
            (r"C:\r\a.md", false),
            (r"C:\r\a.md.", true),
            (r"C:\r\a.md ", true),
            (r"C:\r\.git.\config", true),
            (r"C:\r\NUL", true),
            (r"C:\r\nul.txt", true),
            (r"C:\r\con.md", true),
            (r"C:\r\COM1", true),
            (r"C:\r\lpt9.x", true),
            (r"C:\r\COM10", false),
            (r"C:\r\CONIN$", true),
            (r"C:\r\sub\aux", true),
            (r"C:\r\console", false),
            (r"C:\r\nul:stream", true),
            (r"C:\r\..foo", false),
            (r"C:\r\dir with space\b.md", false),
        ];
        for (p, want) in cases {
            assert_eq!(never_found(p), want, "{p}");
        }
    }

    /// Expected values printed by Node v24 with today's `hookLine` from `tool/live/convert`.
    #[test]
    fn hook_line_matches_today() {
        let cases = [
            (
                "x",
                r#"{"session":"abcdef0123","decision":"deny"}"#,
                Some(("abcdef01", "refused")),
            ),
            (
                "x",
                r#"{"sess":"abcdef01","ev":"error"}"#,
                Some(("abcdef01", "failed")),
            ),
            (
                "x",
                r#"{"session":"","sess":"12345678","decision":"block"}"#,
                Some(("12345678", "refused")),
            ),
            ("x", r#"{"session":"abc"}"#, Some(("abc", "passed"))),
            ("x", r#"{"decision":"deny"}"#, None),
            (
                "x",
                r#"{"session":"abcdef01","error":"boom"}"#,
                Some(("abcdef01", "failed")),
            ),
            (
                "window-ceiling",
                r#"{"session":"abcdef01","ev":"tick"}"#,
                None,
            ),
            (
                "window-ceiling",
                r#"{"session":"abcdef01","ev":"tick","decision":"refused"}"#,
                Some(("abcdef01", "refused")),
            ),
            (
                "x",
                r#"{"session":12345678901,"decision":"crash"}"#,
                Some(("12345678", "failed")),
            ),
            (
                "x",
                r#"{"session":"abcdef01","decision":"allow","ev":"fail"}"#,
                Some(("abcdef01", "passed")),
            ),
        ];
        for (name, line, node) in cases {
            let got = js::parse(line).and_then(|o| hook_line(name, &o));
            let want = node.map(|(s, r)| HookLine {
                session: s.to_string(),
                result: r,
            });
            assert_eq!(got, want, "{name} {line}");
        }
    }

    /// Expected values printed by Node v24 with `s.replace(/^\[[^\]]*\]:\s*/, '')`.
    #[test]
    fn strip_bracket_prefix_matches_the_regex() {
        let cases = [
            ("[hook x]: boom", "boom"),
            ("[a]:   spaced", "spaced"),
            ("[a] no colon", "[a] no colon"),
            ("no bracket", "no bracket"),
            ("[unclosed: x", "[unclosed: x"),
            ("[]:x", "x"),
            ("[a]b]: c", "[a]b]: c"),
            ("[a]:\u{a0}nbsp", "nbsp"),
        ];
        for (s, node) in cases {
            assert_eq!(strip_bracket_prefix(s), node, "{s}");
        }
    }

    #[test]
    fn split_target_drops_the_fragment() {
        assert_eq!(split_target("/file?path=a.md#x"), ("/file", "path=a.md"));
        assert_eq!(split_target("/file#x?y"), ("/file", ""));
        assert_eq!(split_target("/file"), ("/file", ""));
    }
}
