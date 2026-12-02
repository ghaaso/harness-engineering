//! The repository the guard protects: its main checkout, which checkout of it holds a path (the JavaScript's
//! `mainOf`, `gitdirOf`, `checkoutAt` and `locate`), and what is protected in it (`manifests` and `headEvidence`),
//! each read once per process.

use super::place::real;
use super::{Checkout, EVIDENCE, Located, cut, git};
use crate::hooks::record_guard::Refusal;
use crate::shared::context::Context;
use crate::shared::{js, paths};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

/// The paths the two manifests list, in lower case.
#[derive(Debug, Default)]
pub(super) struct Manifests {
    /// `migration/source-manifest.json`.
    pub(super) src: HashSet<String>,
    /// `migration/clinic-manifest.json`.
    pub(super) clinic: HashSet<String>,
    /// Both, in order.
    pub(super) all: Vec<String>,
}

/// What `headEvidence` read for one checkout: the lower-case paths under `docs/program/evidence` its HEAD holds, or
/// the first line of the error.
type HeadRead = Result<Arc<HashSet<String>>, String>;

/// One repository as the guard sees it. The caches hold what the JavaScript keeps for the life of its process.
#[derive(Debug)]
pub(crate) struct Repo {
    /// The folder the hook belongs to (the JavaScript's `repo`), the working folder when a call names none.
    dir: PathBuf,
    /// The main checkout.
    main: PathBuf,
    /// `<main>/.git/worktrees`.
    worktrees: PathBuf,
    /// The manifests once read.
    manifests: Mutex<Option<Arc<Manifests>>>,
    /// `headEvidence` per checkout top.
    heads: Mutex<HashMap<PathBuf, HeadRead>>,
}

/// The parts of a path as compared: case folded on Windows, as Node's `path.relative` compares them there.
fn parts(p: &Path) -> Vec<String> {
    paths::normalize(p)
        .components()
        .map(|c| {
            let s = c.as_os_str().to_string_lossy();
            if cfg!(windows) {
                s.to_lowercase()
            } else {
                s.into_owned()
            }
        })
        .collect()
}

/// `relative(a, b) === ''`.
pub(crate) fn same(a: &Path, b: &Path) -> bool {
    parts(a) == parts(b)
}

/// The JavaScript's `inside(p, dir)`: `p` is `dir` or lies under it.
fn inside(p: &Path, dir: &Path) -> bool {
    parts(p).starts_with(&parts(dir))
}

/// `relative(d, abs)` with `/`, for a `d` that is `abs` or one of its parents.
fn rel_below(d: &Path, abs: &Path) -> String {
    abs.strip_prefix(d)
        .map(|below| {
            below
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/")
        })
        .unwrap_or_default()
}

/// A file read as `readFileSync(p, 'utf8')` reads it (bad UTF-8 replaced).
fn read_text(p: &Path) -> std::io::Result<String> {
    std::fs::read(p).map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// The JavaScript's `gitdirOf(d)`: the real folder a `.git` file's first `gitdir:` line names.
pub(crate) fn gitdir_of(d: &Path) -> Option<PathBuf> {
    let text = read_text(&d.join(".git")).ok()?;
    let target = text
        .split(['\n', '\r', '\u{2028}', '\u{2029}'])
        .find_map(gitdir_value)?;
    Some(real(&paths::resolve(d, &[&target])))
}

/// `/^gitdir:\s*(.+?)\s*$/` on one line: the value with JavaScript white space trimmed, or one white-space character
/// when the value is all white space.
fn gitdir_value(line: &str) -> Option<String> {
    let value = line.strip_prefix("gitdir:")?;
    if value.is_empty() {
        return None;
    }
    let trimmed = js::trim(value);
    if trimmed.is_empty() {
        return value.chars().last().map(String::from);
    }
    Some(trimmed.to_owned())
}

/// The JavaScript's `mainOf(top)`: the main checkout of the checkout at `top`.
fn main_of(top: &Path) -> PathBuf {
    let is_file = std::fs::metadata(top.join(".git")).is_ok_and(|m| m.is_file());
    if is_file && let Some(gd) = gitdir_of(top) {
        let common = match read_text(&gd.join("commondir")) {
            Ok(text) => real(&paths::resolve(&gd, &[js::trim(&text)])),
            Err(_) => paths::resolve(&gd, &["..", ".."]),
        };
        return common
            .parent()
            .map_or_else(|| common.clone(), Path::to_path_buf);
    }
    top.to_path_buf()
}

/// Node's message for a file that cannot be read.
pub(crate) fn read_message(e: &std::io::Error, p: &Path) -> String {
    match e.kind() {
        std::io::ErrorKind::NotFound => format!(
            "ENOENT: no such file or directory, open '{}'",
            p.to_string_lossy()
        ),
        _ => e.to_string(),
    }
}

/// `String(x && x.path).toLowerCase()`.
fn listed_path(x: &Value) -> String {
    let text = if !js::truthy(x) {
        js::to_string(x)
    } else {
        js::display(x.as_object().and_then(|o| o.get("path")))
    };
    text.to_lowercase()
}

/// Reads and checks the two manifests of the main checkout.
fn load_manifests(main: &Path) -> Result<Manifests, String> {
    let read = |f: &str| -> Result<Value, String> {
        let p = main.join("migration").join(f);
        let text = read_text(&p).map_err(|e| read_message(&e, &p))?;
        serde_json::from_str(&text).map_err(|e| e.to_string())
    };
    let m1 = read("source-manifest.json")?;
    let m2 = read("clinic-manifest.json")?;
    let none = || "a manifest holds no list of files".to_owned();
    let Value::Array(src) = m1 else {
        return Err(none());
    };
    let clinic = match &m2 {
        Value::Object(o) => o.get("files").and_then(Value::as_array),
        _ => None,
    };
    let Some(clinic) = clinic else {
        return Err(none());
    };
    let src: Vec<String> = src.iter().map(listed_path).collect();
    let clinic: Vec<String> = clinic.iter().map(listed_path).collect();
    let mut all = src.clone();
    all.extend(clinic.iter().cloned());
    Ok(Manifests {
        src: src.into_iter().collect(),
        clinic: clinic.into_iter().collect(),
        all,
    })
}

/// Reads what HEAD of the checkout at `top` holds under `docs/program/evidence`.
fn read_head(top: &Path) -> HeadRead {
    let tl = git::run(top, &["rev-parse", "--show-toplevel"])?;
    let tl = js::trim(&tl);
    if !same(&real(&paths::resolve(&paths::cwd(), &[tl])), top) {
        return Err(format!("git places it in the checkout {tl}"));
    }
    let out = match git::run(
        top,
        &["ls-tree", "-r", "-z", "--name-only", "HEAD", "--", EVIDENCE],
    ) {
        Ok(out) => out,
        Err(e) => {
            if git::run(top, &["rev-parse", "--verify", "-q", "HEAD"]).is_ok() {
                return Err(e);
            }
            // no commit yet: HEAD holds nothing
            String::new()
        }
    };
    Ok(Arc::new(
        out.split('\0')
            .filter(|x| !x.is_empty())
            .map(str::to_lowercase)
            .collect(),
    ))
}

impl Repo {
    /// The repository whose hooks folder is `<dir>/.claude/hooks`.
    pub(crate) fn at(dir: &Path) -> Self {
        let main = main_of(&real(dir));
        let worktrees = main.join(".git").join("worktrees");
        Self {
            dir: dir.to_path_buf(),
            main,
            worktrees,
            manifests: Mutex::new(None),
            heads: Mutex::new(HashMap::new()),
        }
    }

    /// The repository of the running program: its clone, as [`Context::from_env`] finds it. Kept for the life of
    /// the process, as the JavaScript keeps its own location and caches.
    pub(super) fn program() -> &'static Self {
        static PROGRAM: OnceLock<Repo> = OnceLock::new();
        PROGRAM.get_or_init(|| Self::at(&Context::from_env().clone))
    }

    /// The folder the hook belongs to.
    pub(super) fn dir(&self) -> &Path {
        &self.dir
    }

    /// The main checkout (the JavaScript's `main`).
    pub(crate) fn main(&self) -> &Path {
        &self.main
    }

    /// The JavaScript's `checkoutAt(d)`: the kind of checkout whose top is `d`, if any.
    fn checkout_at(&self, d: &Path) -> Option<Checkout> {
        let meta = std::fs::metadata(d.join(".git")).ok()?;
        if meta.is_dir() {
            return same(d, &self.main).then_some(Checkout::Main);
        }
        let gd = gitdir_of(d)?;
        (inside(&gd, &self.worktrees) && !same(&gd, &self.worktrees)).then_some(Checkout::Worktree)
    }

    /// The JavaScript's `locate(abs)`: which checkout of this repository holds `abs`. A folder under
    /// `.claude/worktrees/` counts as a worktree even when its `.git` file is missing or broken.
    pub(crate) fn locate(&self, abs: &Path) -> Option<Located> {
        let mut d = abs;
        for _ in 0..256 {
            if let Some(kind) = self.checkout_at(d) {
                let mut at = Located {
                    top: d.to_path_buf(),
                    rel: rel_below(d, abs),
                    kind,
                };
                while let Some((name, rest)) = worktree_folder(&at.rel) {
                    at.top = at.top.join(".claude").join("worktrees").join(&name);
                    at.rel = rest;
                    at.kind = Checkout::Worktree;
                }
                return Some(at);
            }
            d = d.parent()?;
        }
        None
    }

    /// The JavaScript's `readManifests(rel)`: the manifests, or the refusal that fails closed when they cannot be
    /// read.
    pub(super) fn manifests(&self, rel: &str) -> Result<Arc<Manifests>, Refusal> {
        let mut cache = self
            .manifests
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(m) = cache.as_ref() {
            return Ok(Arc::clone(m));
        }
        match load_manifests(&self.main) {
            Ok(m) => {
                let m = Arc::new(m);
                *cache = Some(Arc::clone(&m));
                Ok(m)
            }
            Err(e) => Err(Refusal {
                what: rel.to_owned(),
                why: format!(
                    "record guard (CLAUDE.md rule 1, fails closed): the manifests in {} cannot be read ({}), so whether \
                     {rel} is archived evidence cannot be told. No existing file in a checkout of this repository is \
                     changed until they read again (restore them from git); new files are allowed.",
                    self.main.join("migration").to_string_lossy(),
                    cut(&e, 120)
                ),
            }),
        }
    }

    /// The JavaScript's `headEvidence(top, rel)`: the lower-case files under `docs/program/evidence` the HEAD of the
    /// checkout at `top` holds, or the refusal that fails closed when that cannot be read.
    pub(super) fn head_evidence(
        &self,
        top: &Path,
        rel: &str,
    ) -> Result<Arc<HashSet<String>>, Refusal> {
        let read = {
            let mut cache = self.heads.lock().unwrap_or_else(PoisonError::into_inner);
            cache
                .entry(top.to_path_buf())
                .or_insert_with(|| {
                    read_head(top).map_err(|e| cut(e.split('\n').next().unwrap_or(""), 160))
                })
                .clone()
        };
        read.map_err(|e| Refusal {
            what: rel.to_owned(),
            why: format!(
                "record guard (CLAUDE.md rule 1, fails closed): what HEAD holds under {EVIDENCE}/ in {} cannot be read \
                 ({e}), so whether {rel} is archived evidence cannot be told. Files there are not changed until git \
                 reads again; new files are allowed.",
                top.to_string_lossy()
            ),
        })
    }
}

/// `/^\.claude\/worktrees\/([^/]+)(?:\/(.*))?$/i`: the worktree folder's name and the path below it.
fn worktree_folder(rel: &str) -> Option<(String, String)> {
    let mut it = rel.splitn(3, '/');
    let (a, b, rest) = (it.next()?, it.next()?, it.next()?);
    if !a.eq_ignore_ascii_case(".claude") || !b.eq_ignore_ascii_case("worktrees") {
        return None;
    }
    let (name, below) = rest.split_once('/').unwrap_or((rest, ""));
    if name.is_empty() {
        return None;
    }
    Some((name.to_owned(), below.to_owned()))
}
