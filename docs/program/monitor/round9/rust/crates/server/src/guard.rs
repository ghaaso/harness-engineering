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
//! before its handler); a transcript whose `hookErrors` is a number no longer ends the server; `/open` starts the `code`
//! first on the PATH as today, but with the target as one argument the standard library quotes (no command line of its
//! own), and says so when VS Code cannot be started.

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
    /// The session folders searched; empty searches every project folder of `<home>/.claude/projects` as it is at
    /// each request (`app::session_folders`), those made after the start included.
    pub folders: Vec<PathBuf>,
    /// `tool/live/outbox.jsonl`.
    pub outbox: PathBuf,
}

/// Opens a file in the editor; [`VsCode`] in the program, a recorder in tests.
pub trait Launcher {
    /// Opens `target` (`<path>` or `<path>:<line>`).
    fn open_in_editor(&self, target: &str) -> std::io::Result<()>;
}

/// Starts the `code` found first on the PATH with `-g` and `<target>`, as today's `code -g "<target>"` does, without
/// a command line of its own: the target is one argument. When that `code` is a `.cmd` (VS Code's `bin\code.cmd`, or a
/// shim put first on the PATH) the standard library starts it through `cmd.exe` and quotes the target itself (it refuses
/// an argument it cannot quote safely), so `&`, `|` and `;` in a name stay in the name; `"`, `%`, `` ` ``, CR, LF and NUL
/// never reach here ([`Fences::handle`] refuses them on `/open`). With no `code` on the PATH, `Code.exe` from its two
/// usual install folders.
#[derive(Debug, Clone, Copy, Default)]
pub struct VsCode;

impl Launcher for VsCode {
    fn open_in_editor(&self, target: &str) -> std::io::Result<()> {
        let path = std::env::var_os("PATH");
        let pathext = std::env::var_os("PATHEXT");
        let program = code_on_path(path.as_deref(), pathext.as_deref())
            .or_else(installed_code_exe)
            .ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::NotFound, "VS Code was not found")
            })?;
        let mut child = start_code(&program, target, None)?;
        std::thread::spawn(move || child.wait().is_ok());
        Ok(())
    }
}

/// The kinds of file `Command` can start: programs, and batch files through `cmd.exe`.
const STARTABLE: [&str; 4] = [".com", ".exe", ".bat", ".cmd"];

/// The `code` a shell would start: the first folder of `path` holding `code` with an extension of `pathext`, tried in
/// `pathext`'s order (`.COM;.EXE;.BAT;.CMD` when it is not set), only the kinds in [`STARTABLE`]. The current folder is
/// not searched (a file dropped in it cannot be started this way).
fn code_on_path(
    path: Option<&std::ffi::OsStr>,
    pathext: Option<&std::ffi::OsStr>,
) -> Option<PathBuf> {
    let listed: Vec<String> = pathext
        .map(|p| {
            p.to_string_lossy()
                .split(';')
                .map(|e| e.trim().to_ascii_lowercase())
                .filter(|e| STARTABLE.contains(&e.as_str()))
                .collect()
        })
        .unwrap_or_default();
    let exts = if listed.is_empty() {
        STARTABLE.iter().map(|e| (*e).to_string()).collect()
    } else {
        listed
    };
    std::env::split_paths(path?)
        .filter(|dir| !dir.as_os_str().is_empty())
        .find_map(|dir| {
            exts.iter()
                .map(|e| dir.join(format!("code{e}")))
                .find(|f| f.is_file())
        })
}

/// `Code.exe` in the per-user or the machine-wide install folder.
fn installed_code_exe() -> Option<PathBuf> {
    [
        ("LOCALAPPDATA", r"Programs\Microsoft VS Code\Code.exe"),
        ("ProgramFiles", r"Microsoft VS Code\Code.exe"),
    ]
    .into_iter()
    .filter_map(|(var, rel)| std::env::var_os(var).map(|base| PathBuf::from(base).join(rel)))
    .find(|exe| exe.is_file())
}

/// Starts `program -g <target>` with no window and no inherited input or output; `dir` is the child's folder (tests).
fn start_code(
    program: &Path,
    target: &str,
    dir: Option<&Path>,
) -> std::io::Result<std::process::Child> {
    let mut cmd = Command::new(program);
    cmd.arg("-g")
        .arg(target)
        .env_remove("ELECTRON_RUN_AS_NODE")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    no_window(&mut cmd);
    cmd.spawn()
}

#[cfg(windows)]
fn no_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn no_window(_cmd: &mut Command) {}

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

    /// The fences with the live relay: an entry that fits its session now is written to the outbox and queued for the
    /// session's mod, and the reply says what the relay did with it; one that does not fit is refused unwritten.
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
                Some(r) => outbox::queue_then(
                    &self.outbox,
                    req.body,
                    |e| r.check(e),
                    |e| r.accept(e).receipt(),
                ),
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
        let mut items = Vec::new();
        let every;
        let folders = if self.folders.is_empty() {
            every = crate::app::session_folders(&self.home);
            &every
        } else {
            &self.folders
        };
        for dir in folders {
            let Some(file) = first_transcript(dir, sid) else {
                continue;
            };
            for e in self.hook_errors(&file) {
                if names_hook(&e.text, name) {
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

/// `path.posix.resolve(base, raw)` for an absolute `base`, for a program that runs on macOS or Linux. A backslash in
/// `raw` is a separator too: the callers write their relative steps the Windows way.
fn posix_resolve(base: &str, raw: &str) -> String {
    let raw = raw.replace('\\', "/");
    let whole = if raw.starts_with('/') {
        raw
    } else {
        format!("{base}/{raw}")
    };
    let mut segs: Vec<&str> = Vec::new();
    for s in whole.split('/') {
        match s {
            "" | "." => {}
            ".." => {
                segs.pop();
            }
            other => segs.push(other),
        }
    }
    format!("/{}", segs.join("/"))
}

/// `path.win32.resolve(base, raw)` for an absolute `base`. A drive-relative path on another drive (`D:x`) is taken
/// from that drive's root, where Node may take that drive's current folder: outside the repository either way.
pub fn win_resolve(base: &str, raw: &str) -> String {
    // on macOS and Linux the paths are the system's own (the owner, 2026-12-03: a Mac build)
    if !cfg!(windows) {
        return posix_resolve(base, raw);
    }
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

/// `hookLine(name, o)` by the reader's one rule for passed, refused and failed (`reader::hooks::call_of`), so the
/// `/fail` answer, the live stream and the page's data never disagree on what failed; `None` for a line without a
/// session or a window-ceiling test marker.
pub fn hook_line(name: &str, o: &Json) -> Option<HookLine> {
    let (session, result) = reader::hooks::call_of(name, &value_of(o))?;
    Some(HookLine { session, result })
}

/// The server's JSON value as the reader's (`serde_json`): the same keys in the same order, a number that is not
/// finite as `null` (as `JSON.stringify` writes it).
fn value_of(o: &Json) -> serde_json::Value {
    use serde_json::Value;
    match o {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::Bool(*b),
        Json::Num(n) => serde_json::Number::from_f64(*n).map_or(Value::Null, Value::Number),
        Json::Str(s) => Value::String(s.clone()),
        Json::Arr(a) => Value::Array(a.iter().map(value_of).collect()),
        Json::Obj(fields) => Value::Object(
            fields
                .iter()
                .map(|(k, v)| (k.clone(), value_of(v)))
                .collect(),
        ),
    }
}

fn is_session_id(s: &str) -> bool {
    s.len() == 8 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `s` is a hook's name as the page knows it (`reader::settings_hooks::part_of` after `hook:`): lower case
/// letters, digits, `-`, `_` and `.`, not starting with `.`, whatever the script's type (`lint` of `lint.sh`, `guard`
/// of `node guard.js`). It holds no separator, so `<logs>/<name>.jsonl` stays in the log folder.
fn is_hook_name(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('.')
        && s.chars()
            .all(|c| matches!(c, '-' | '_' | '.') || (c.is_alphanumeric() && !c.is_uppercase()))
}

/// Whether a hook error the app recorded (`[<command>]: <text>`) is the hook named `name`: the command in brackets
/// names it as the reader names a hook set up in settings (`reader::settings_hooks::hook_name`), whatever its script's
/// type; else the text names a file `<name>.<any extension>` in some folder.
fn names_hook(text: &str, name: &str) -> bool {
    let part = format!("hook:{name}");
    let by_command = text
        .strip_prefix('[')
        .and_then(|rest| rest.find("]:").and_then(|end| rest.get(..end)))
        .is_some_and(|command| {
            reader::settings_hooks::part_of(&reader::settings_hooks::hook_name(command)) == part
        });
    by_command || text.replace('\\', "/").contains(&format!("/{name}."))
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

    /// ts-S21: a hook is named as the settings name it, whatever its script's type; nothing with a separator passes.
    #[test]
    fn a_hook_of_any_script_type_is_named_and_found_in_its_errors() {
        for ok in ["format_check", "lint", "plan-gate", "v2.check"] {
            assert!(is_hook_name(ok), "{ok}");
        }
        for bad in ["", ".hidden", "a/b", "a\\b", "Lint", "x y"] {
            assert!(!is_hook_name(bad), "{bad}");
        }
        assert!(names_hook(
            "[python3 tools/format_check.py]: boom",
            "format_check"
        ));
        assert!(names_hook("[bash ./lint.sh]: exit 1", "lint"));
        assert!(names_hook(
            "[node \"C:\\x\\hooks\\plan-gate.mjs\"]: no plan",
            "plan-gate"
        ));
        assert!(names_hook("error in C:/x/hooks/plan-gate.mjs", "plan-gate"));
        assert!(!names_hook("[bash ./lint.sh]: exit 1", "plan-gate"));
        assert!(!names_hook("[node x/hooks/plan-gate.mjs]: no", "gate"));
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

    /// A fresh, empty folder under the temp folder for one test.
    fn fresh_dir(name: &str) -> std::io::Result<PathBuf> {
        let d = std::env::temp_dir().join(format!("guard-{name}-{}", std::process::id()));
        if d.exists() {
            std::fs::remove_dir_all(&d)?;
        }
        std::fs::create_dir_all(&d)?;
        Ok(d)
    }

    /// C-046 f: the `code` first on the PATH is the one started, even a lone `code.cmd` with no `Code.exe` beside it,
    /// before VS Code's own `bin\code.cmd` later on the PATH; extensions in PATHEXT's order, only startable kinds.
    #[test]
    fn code_on_path_takes_the_first_code() -> std::io::Result<()> {
        let d = fresh_dir("path")?;
        let (shim, vscode_bin, empty) = (
            d.join("shim"),
            d.join("VS Code").join("bin"),
            d.join("empty"),
        );
        for f in [&shim, &vscode_bin, &empty] {
            std::fs::create_dir_all(f)?;
        }
        std::fs::write(shim.join("code.cmd"), "@echo off\r\n")?;
        std::fs::write(shim.join("code.js"), "")?;
        std::fs::write(vscode_bin.join("code.cmd"), "@echo off\r\n")?;
        std::fs::write(d.join("VS Code").join("Code.exe"), "")?;
        let path = std::env::join_paths([&empty, &shim, &vscode_bin])
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        let ext = std::ffi::OsStr::new(".JS;.COM;.EXE;.BAT;.CMD");
        assert_eq!(
            code_on_path(Some(&path), Some(ext)),
            Some(shim.join("code.cmd"))
        );
        assert_eq!(code_on_path(Some(&path), None), Some(shim.join("code.cmd")));
        let later = std::env::join_paths([&empty, &vscode_bin])
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        assert_eq!(
            code_on_path(Some(&later), Some(ext)),
            Some(vscode_bin.join("code.cmd"))
        );
        let none =
            std::env::join_paths([&empty]).map_err(|e| std::io::Error::other(e.to_string()))?;
        assert_eq!(code_on_path(Some(&none), Some(ext)), None);
        assert_eq!(code_on_path(None, Some(ext)), None);
        std::fs::remove_dir_all(&d)
    }

    /// C-046 f end to end: a recording `code.cmd` started for a file named with `&`, `|` and `;` is called once with
    /// exactly `-g` and the quoted path and line, and no second command runs.
    #[cfg(windows)]
    #[test]
    fn start_code_keeps_odd_names_harmless() -> std::io::Result<()> {
        let d = fresh_dir("shim")?;
        let log = d.join("calls.txt");
        let shim = d.join("code.cmd");
        std::fs::write(
            &shim,
            format!("@echo off\r\necho %*>>\"{}\"\r\n", log.display()),
        )?;
        for name in ["f & mkdir chkpwnd & x;y.txt", "g | mkdir chkpwnd2 ; z.txt"] {
            let target = format!("{}:3", d.join(name).display());
            let status = start_code(&shim, &target, Some(&d))?.wait()?;
            assert!(status.success(), "{name}: {status}");
            let calls = std::fs::read_to_string(&log)?;
            let last = calls.lines().last().unwrap_or_default();
            assert_eq!(last, format!("-g \"{target}\""), "{name}");
            std::fs::remove_file(&log)?;
        }
        assert!(!d.join("chkpwnd").exists() && !d.join("chkpwnd2").exists());
        std::fs::remove_dir_all(&d)
    }
}
