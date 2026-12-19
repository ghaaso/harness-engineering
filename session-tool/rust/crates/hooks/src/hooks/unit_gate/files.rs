//! The files `unit-gate.mjs` reads: the run's rows, `kit.json`, `landings.jsonl`, the app's helper files (as
//! count-gate reads them), its own log and lock, and git (`execFileSync('git', ...)`, 10 s, output only).

use super::text::{self, from_u64, low, norm_agent, number};
use crate::shared::{input, js, paths};
use serde_json::Value;
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// A running helper writes at least every 10.8 min (count-gate.mjs, t8-0100).
pub const T_QUIET_MS: f64 = 10.8 * 60000.0;
/// A finished helper's transcript is written at most 0.1 s after its meta.
pub const REVIVED_MS: f64 = 100.0;
/// An admitted start shows its meta within 16.7 s.
pub const PENDING_MS: f64 = 16.7 * 1000.0;
/// A lock older than this is taken over.
const LOCK_STALE_MS: f64 = 2000.0;
/// How long a start waits for the lock.
const LOCK_WAIT_MS: u128 = 4000;
/// The copies folder when kit.json names none (RUST-PHASE-A.md, Common).
const DEFAULT_COPIES: &str = "C:/rust-work/units";

/// `ms` milliseconds of sleep (the hook's `Atomics.wait`).
pub fn sleep(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// `Date.now()` as a number.
pub fn now() -> f64 {
    from_u64(js::now_ms())
}

/// The text of a file with a leading byte-order mark taken off, or the error's message.
fn read_text(p: &Path) -> Result<String, String> {
    let b = std::fs::read(p).map_err(|e| e.to_string())?;
    let s = String::from_utf8_lossy(&b);
    Ok(s.strip_prefix('\u{FEFF}').unwrap_or(&s).to_owned())
}

/// `absOf(p, cwd)`: a `\\?\` or `//?/` start taken off, `/c/x` read as `c:/x`, then resolved against `cwd`.
pub fn abs_of(p: &str, cwd: &Path) -> PathBuf {
    let t = js::trim(p);
    let mut s = t
        .strip_prefix("\\\\?\\")
        .or_else(|| t.strip_prefix("//?/"))
        .unwrap_or(t)
        .to_owned();
    let mut cs = s.chars();
    if let (Some('/'), Some(d)) = (cs.next(), cs.next())
        && d.is_ascii_alphabetic()
    {
        let rest = s.get(2..).unwrap_or("");
        if rest.is_empty() {
            s = format!("{d}:/");
        } else if rest.starts_with('/')
            && !rest
                .chars()
                .any(|c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
        {
            s = format!("{d}:{rest}");
        }
    }
    paths::resolve(cwd, &[&s])
}

/// A path as the JavaScript's `low()` writes it.
pub fn low_path(p: &Path) -> String {
    low(&p.to_string_lossy())
}

/// `inside(abs, dir)`: `abs` is `dir` or lies under it (compared lower case, `/` between folders).
pub fn inside(abs: &Path, dir: &Path) -> bool {
    let a = low_path(abs);
    let d = low_path(dir);
    let d = d.trim_end_matches('/');
    a == d || a.strip_prefix(d).is_some_and(|r| r.starts_with('/'))
}

/// What `kit()` reads from `.harness/kit.json`.
pub struct Kit {
    /// The copies folder, absolute.
    pub copies: PathBuf,
    /// The landing branch.
    pub landing: String,
}

/// `kit()`: an unreadable file gives the defaults.
pub fn kit(root: &Path) -> Kit {
    let k = read_text(&root.join(".harness").join("kit.json"))
        .ok()
        .and_then(|t| input::parse_text(&t))
        .unwrap_or(Value::Null);
    let field = |name: &str| {
        k.get(name)
            .and_then(Value::as_str)
            .map(js::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    let base = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let raw = field("copies_dir").map_or_else(
        || DEFAULT_COPIES.to_owned(),
        |c| c.replace("{project}", &base),
    );
    Kit {
        copies: abs_of(&raw, root),
        landing: field("landing_branch").unwrap_or_else(|| "build".to_owned()),
    }
}

/// `rowOf(unit)`: `Ok(None)` when there is no row file; `Err` when it is there but cannot be read (one retry after
/// 60 ms: a write in progress).
pub fn row_of(plan_dir: &Path, unit: &str) -> Result<Option<Value>, String> {
    if !text::unit_ok(unit) {
        return Ok(None);
    }
    let p = plan_dir.join(format!("{unit}.json"));
    if !p.exists() {
        return Ok(None);
    }
    let read = || -> Result<Value, String> {
        let t = read_text(&p)?;
        input::parse_text(&t)
            .ok_or_else(|| format!("rust-plan/{unit}.json: Unexpected token in JSON"))
    };
    let r = match read() {
        Ok(r) => r,
        Err(_) => {
            sleep(60);
            read()?
        }
    };
    if !r.is_object() {
        return Err(format!("rust-plan/{unit}.json is not an object"));
    }
    Ok(Some(r))
}

/// `phaseB(r)`: `String(r && r.phase).toUpperCase() === 'B'`.
pub fn phase_b(r: Option<&Value>) -> bool {
    r.and_then(|r| r.get("phase"))
        .is_some_and(|p| js::to_string(p).to_uppercase() == "B")
}

/// `landed()`: the units of the lines kit-unit land wrote with exit 0 or 6, less those a failed re-check undid.
pub fn landed(path: &Path) -> Result<HashSet<String>, String> {
    let mut out = HashSet::new();
    let text = match std::fs::read(path) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    for l in text.split('\n') {
        if js::trim(l).is_empty() {
            continue;
        }
        let Some(o) = input::parse_text(l) else {
            continue;
        };
        let Some(unit) = o.get("unit").and_then(Value::as_str) else {
            continue;
        };
        let x = number(o.get("exit"));
        if is(x, 0.0) || is(x, 6.0) {
            out.insert(unit.to_owned());
        } else if is(x, 4.0) && o.get("undone") == Some(&Value::Bool(true)) {
            out.remove(unit);
        }
    }
    Ok(out)
}

/// `x === y` for numbers.
fn is(x: f64, y: f64) -> bool {
    x.partial_cmp(&y) == Some(std::cmp::Ordering::Equal)
}

/// `sessionDir(x)`: the folder of the session's helper files, from the input's `transcript_path`.
pub fn session_dir(j: &Value) -> Option<PathBuf> {
    let tp = j
        .get("transcript_path")
        .and_then(Value::as_str)
        .map(js::trim)
        .unwrap_or("");
    let lower = tp.to_ascii_lowercase();
    if tp.is_empty() || !lower.ends_with(".jsonl") {
        return None;
    }
    let p = Path::new(tp);
    let parent = p.parent().map(Path::to_path_buf).unwrap_or_default();
    let sep = |c: char| c == '/' || c == '\\';
    let (dir, file) = tp.rsplit_once(sep).unwrap_or(("", tp));
    let in_subagents = file.len() > 6
        && dir
            .rsplit_once(sep)
            .is_some_and(|(_, last)| last.eq_ignore_ascii_case("subagents"));
    if in_subagents {
        return Some(parent);
    }
    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = name.get(..name.len().saturating_sub(6)).unwrap_or("");
    Some(paths::normalize(&parent.join(stem).join("subagents")))
}

/// The meta of a helper: `JSON.parse` of `<d>/agent-<id>.meta.json`, tried twice 20 ms apart; `null` when it cannot
/// be read.
pub fn read_meta(d: &Path, id: &str) -> Value {
    let p = d.join(format!("agent-{id}.meta.json"));
    for k in 0..2 {
        if let Some(v) = std::fs::read(&p)
            .ok()
            .and_then(|b| input::parse_text(&String::from_utf8_lossy(&b)))
        {
            return v;
        }
        if k == 0 {
            sleep(20);
        }
    }
    Value::Null
}

/// `statSync(p).mtimeMs`, or `None`.
pub fn mtime(p: &Path) -> Option<f64> {
    let t = std::fs::metadata(p).and_then(|m| m.modified()).ok()?;
    let of = |d: Duration| from_u64(d.as_secs()).mul_add(1000.0, f64::from(d.subsec_nanos()) / 1e6);
    Some(match t.duration_since(UNIX_EPOCH) {
        Ok(d) => of(d),
        Err(e) => -of(e.duration()),
    })
}

/// `/^agent-([A-Za-z0-9_-]{1,80})\.meta\.json$/`: the id of a meta file's name.
fn meta_id(name: &str) -> Option<&str> {
    name.strip_prefix("agent-")
        .and_then(|r| r.strip_suffix(".meta.json"))
        .filter(|id| text::agent_id_ok(id))
}

/// A running helper.
pub struct Running {
    /// Its id.
    pub id: String,
    /// Its description.
    pub desc: String,
}

/// The times of a helper's two files.
struct Info {
    id: String,
    mm: f64,
    tm: Option<f64>,
}

impl Info {
    fn last(&self) -> f64 {
        self.mm.max(self.tm.unwrap_or(f64::NEG_INFINITY))
    }
}

/// `running(d, now)`: the helpers of the session folder that run, and the tool-use ids of the metas written lately.
pub fn running(d: &Path, now: f64) -> Result<(Vec<Running>, Vec<Value>), String> {
    let mut names: Vec<String> = match std::fs::read_dir(d) {
        Ok(rd) => rd
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e.to_string()),
    };
    names.sort();
    let mut info: Vec<Info> = Vec::new();
    for n in &names {
        let Some(id) = meta_id(n) else { continue };
        let Some(mm) = mtime(&d.join(n)) else {
            continue;
        };
        let tm = mtime(&d.join(format!("agent-{id}.jsonl")));
        info.push(Info {
            id: id.to_owned(),
            mm,
            tm,
        });
    }
    let find = |id: &str| info.iter().find(|i| i.id == id);
    let mut metas: Vec<(String, Value)> = Vec::new();
    let mut meta_of = |id: &str| -> Value {
        if let Some((_, m)) = metas.iter().find(|(k, _)| k == id) {
            return m.clone();
        }
        let m = read_meta(d, id);
        metas.push((id.to_owned(), m.clone()));
        m
    };
    let mut tree: Vec<(String, f64)> = Vec::new();
    for i in &info {
        if now - i.last() > T_QUIET_MS {
            continue;
        }
        let w = i.last();
        let mut cur = Some(i.id.clone());
        for _ in 0..12 {
            let Some(c) = cur.take().filter(|c| !c.is_empty() && find(c).is_some()) else {
                break;
            };
            match tree.iter_mut().find(|(k, _)| *k == c) {
                Some(t) if t.1 >= w => {}
                Some(t) => t.1 = w,
                None => tree.push((c.clone(), w)),
            }
            let m = meta_of(&c);
            cur = m
                .get("parentAgentId")
                .filter(|p| js::truthy(p))
                .filter(|_| js::truthy(&m))
                .map(|p| norm_agent(&js::to_string(p)));
        }
    }
    let mut out = Vec::new();
    for (id, w) in &tree {
        let Some(i) = find(id) else { continue };
        let m = meta_of(id);
        if now - *w > T_QUIET_MS {
            continue;
        }
        let revived = i.tm.is_some_and(|tm| tm > i.mm + REVIVED_MS);
        if js::truthy(&m) && m.get("finished") == Some(&Value::Bool(true)) && !revived {
            continue;
        }
        let desc = if js::truthy(&m) {
            text::str_or(m.get("description"))
        } else {
            String::new()
        };
        out.push(Running {
            id: id.clone(),
            desc,
        });
    }
    let mut tus: Vec<Value> = Vec::new();
    for n in &names {
        let Some(id) = meta_id(n) else { continue };
        let fresh = find(id).is_some_and(|i| now - i.last() <= PENDING_MS + 60000.0);
        if !fresh {
            continue;
        }
        let m = meta_of(id);
        if let Some(tu) = m
            .get("toolUseId")
            .filter(|t| js::truthy(t))
            .filter(|_| js::truthy(&m))
        {
            tus.push(tu.clone());
        }
    }
    Ok((out, tus))
}

/// `SameValueZero` of two JSON values as a `Set` compares them (objects and arrays are never the same).
pub fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (
                x.as_f64().unwrap_or(f64::NAN),
                y.as_f64().unwrap_or(f64::NAN),
            );
            is(x, y) || (x.is_nan() && y.is_nan())
        }
        (Value::Object(_) | Value::Array(_), _) | (_, Value::Object(_) | Value::Array(_)) => false,
        _ => a == b,
    }
}

/// Reads as much of `buf` as the file gives from `pos` (Node's `readSync`: a short read leaves zeros).
fn read_at(f: &mut File, pos: u64, buf: &mut [u8]) -> io::Result<()> {
    f.seek(SeekFrom::Start(pos))?;
    let mut filled = 0usize;
    while let Some(rest) = buf.get_mut(filled..) {
        if rest.is_empty() {
            break;
        }
        let n = f.read(rest)?;
        if n == 0 {
            break;
        }
        filled = filled.saturating_add(n);
    }
    Ok(())
}

/// `since(path, tMin, when)`: the end of a file back to the first line older than `t_min` (whole lines), read in
/// pieces of 1 MiB from the end. A missing file is `""`.
pub fn since(
    path: &Path,
    t_min: f64,
    when: &dyn Fn(&str) -> Option<f64>,
) -> Result<String, String> {
    const PIECE: u64 = 1 << 20;
    let mut f = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(String::new()),
        Err(e) => return Err(e.to_string()),
    };
    let mut pos = f.metadata().map_err(|e| e.to_string())?.len();
    let mut parts: Vec<Vec<u8>> = Vec::new();
    while pos > 0 {
        let n = PIECE.min(pos);
        pos = pos.saturating_sub(n);
        let mut b = vec![0u8; usize::try_from(n).unwrap_or(0)];
        read_at(&mut f, pos, &mut b).map_err(|e| e.to_string())?;
        let stop = b.iter().position(|&c| c == b'\n').and_then(|first| {
            let from = first.saturating_add(1);
            let to = b.len().min(first.saturating_add(4097));
            b.get(from..to)
                .filter(|s| !s.is_empty())
                .and_then(|s| when(&String::from_utf8_lossy(s)))
        });
        parts.push(b);
        if stop.is_some_and(|t| t < t_min) {
            break;
        }
    }
    let all: Vec<u8> = parts.into_iter().rev().flatten().collect();
    let s = String::from_utf8_lossy(&all).into_owned();
    if pos > 0 {
        let from = s.find('\n').map_or(0, |k| k.saturating_add(1));
        return Ok(s.get(from..).unwrap_or("").to_owned());
    }
    Ok(s)
}

/// `/^\{"t":(\d+)/` read as a number: the time of one of this gate's log lines.
pub fn log_time(s: &str) -> Option<f64> {
    let rest = s.strip_prefix(r#"{"t":"#)?;
    let n = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest.get(..n)
        .filter(|d| !d.is_empty())
        .and_then(|d| d.parse::<f64>().ok())
}

/// `logLines(text)`: the lines that are JSON objects (or arrays).
pub fn log_lines(text: &str) -> Vec<Value> {
    text.split('\n')
        .filter(|l| !js::trim(l).is_empty())
        .filter_map(input::parse_text)
        .filter(|o| o.is_object() || o.is_array())
        .collect()
}

/// `/"timestamp":"([^"]+)"/`, read by `Date.parse`.
fn timestamp(s: &str) -> Option<f64> {
    const KEY: &str = r#""timestamp":""#;
    let mut from = 0usize;
    while let Some(k) = s.get(from..).and_then(|r| r.find(KEY)) {
        let start = from.saturating_add(k).saturating_add(KEY.len());
        let rest = s.get(start..)?;
        let end = rest.find('"')?;
        if end > 0 {
            let t = js::date_parse(rest.get(..end)?)?;
            let x = from_u64(t.unsigned_abs());
            return Some(if t < 0 { -x } else { x });
        }
        from = start;
    }
    None
}

/// `refusedStarts(d, allows)`: the `tu` of the admissions whose result in the caller's transcript is an error.
pub fn refused_starts(d: &Path, allows: &[&Value]) -> Result<Vec<Value>, String> {
    let mut out: Vec<Value> = Vec::new();
    let mut by_file: Vec<(PathBuf, Vec<&Value>)> = Vec::new();
    for a in allows {
        let f = match a.get("by").filter(|b| js::truthy(b)) {
            Some(by) => paths::normalize(&d.join(format!("agent-{}.jsonl", js::to_string(by)))),
            None => {
                let sess = d.parent().unwrap_or(d);
                let name = sess
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                paths::normalize(&sess.parent().unwrap_or(sess).join(format!("{name}.jsonl")))
            }
        };
        match by_file.iter_mut().find(|(p, _)| *p == f) {
            Some((_, list)) => list.push(a),
            None => by_file.push((f, vec![a])),
        }
    }
    for (f, list) in &by_file {
        let t_min = list
            .iter()
            .map(|a| {
                let t = number(a.get("t"));
                if t.is_nan() || is(t, 0.0) { 0.0 } else { t }
            })
            .fold(f64::INFINITY, f64::min)
            - 1000.0;
        let text = since(f, t_min, &timestamp)?;
        for a in list {
            let tu = js::display(a.get("tu"));
            let key = format!("\"tool_use_id\":\"{tu}\"");
            let mut from = 0usize;
            while let Some(k) = text
                .get(from..)
                .and_then(|t| t.find(&key))
                .map(|k| k.saturating_add(from))
            {
                let head = text.get(..k).unwrap_or("");
                let ls = head.rfind('\n').map_or(0, |p| p.saturating_add(1));
                let le = text
                    .get(k..)
                    .and_then(|t| t.find('\n'))
                    .map_or(text.len(), |p| p.saturating_add(k));
                let line = text.get(ls..le).unwrap_or("");
                if line.contains("\"type\":\"tool_result\"") && line.contains("\"is_error\":true") {
                    out.push(a.get("tu").cloned().unwrap_or(Value::Null));
                    break;
                }
                from = k.saturating_add(1);
            }
        }
    }
    Ok(out)
}

/// True for the errors on which the JavaScript waits for the lock (`EEXIST`, and `EPERM`).
fn lock_busy(e: &io::Error) -> bool {
    match e.kind() {
        io::ErrorKind::AlreadyExists => true,
        io::ErrorKind::PermissionDenied => cfg!(windows) || e.raw_os_error() == Some(1),
        _ => false,
    }
}

/// `lock()`: makes the lock folder, taking over one older than 2 s; `false` after 4 s.
pub fn lock(logdir: &Path, lock: &Path) -> bool {
    std::fs::create_dir_all(logdir).unwrap_or_default();
    let t0 = Instant::now();
    loop {
        match std::fs::create_dir(lock) {
            Ok(()) => return true,
            Err(e) if !lock_busy(&e) => return false,
            Err(_) => {}
        }
        if let Some(m) = mtime(lock)
            && now() - m > LOCK_STALE_MS
        {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_millis());
            let gone = PathBuf::from(format!(
                "{}.stale.{}.{stamp}",
                lock.display(),
                std::process::id()
            ));
            if std::fs::rename(lock, &gone).is_ok() {
                std::fs::remove_dir_all(&gone).unwrap_or_default();
                continue;
            }
        }
        if t0.elapsed().as_millis() > LOCK_WAIT_MS {
            return false;
        }
        sleep(10);
    }
}

/// `unlock()`.
pub fn unlock(lock: &Path) {
    std::fs::remove_dir(lock).unwrap_or_default();
}

/// `gitTry(cwd, args)`: git's standard output, or `None` when it cannot start, fails or runs over 10 s.
pub fn git_try(cwd: &Path, args: &[&str]) -> Option<String> {
    let mut child = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut out = child.stdout.take();
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(o) = out.as_mut()
            && o.read_to_end(&mut buf).is_err()
        {
            buf.clear();
        }
        buf
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if start.elapsed() > Duration::from_secs(10) => {
                child.kill().unwrap_or_default();
                child.wait().map(|_| ()).unwrap_or_default();
                break None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(3)),
            Err(_) => break None,
        }
    };
    let buf = reader.join().unwrap_or_default();
    status
        .filter(std::process::ExitStatus::success)
        .map(|_| String::from_utf8_lossy(&buf).into_owned())
}
