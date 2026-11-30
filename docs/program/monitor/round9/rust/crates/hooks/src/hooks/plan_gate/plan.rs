//! `research-tree/build/plan.json` as the gate reads it: its index (`index`), the row a start names (`pick_row`),
//! what it must wait for by files and branches (`not_done`) and by helpers still running (`still_running`), and the
//! slot checks (`slots`, `width_of`).

use super::json::{self, J, Thrown};
use super::runs::{self, Run};
use super::text;
use crate::shared::paths;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The plan and its index.
#[derive(Debug)]
pub struct Plan {
    /// The whole plan.
    pub doc: J,
    /// `plan.units`.
    pub units: Vec<J>,
    /// `plan.batches`.
    pub batches: Vec<J>,
    by_id: HashMap<String, Vec<usize>>,
    alias: HashMap<String, Option<J>>,
    lower: HashMap<String, Option<J>>,
}

/// `readPlan()`: the plan with one retry after 60 ms (a write in progress); a leading byte-order mark dropped.
///
/// # Errors
/// Why it cannot be read: a read or parse error, or no `units` or `batches` list.
pub fn read_plan(file: &Path) -> Result<Plan, Thrown> {
    let read = || -> Result<J, Thrown> {
        let bytes = std::fs::read(file).map_err(|e| Thrown(e.to_string()))?;
        let text = String::from_utf8_lossy(&bytes);
        json::parse(text.strip_prefix('\u{FEFF}').unwrap_or(&text))
    };
    let doc = match read() {
        Ok(d) => d,
        Err(_) => {
            std::thread::sleep(Duration::from_millis(60));
            read()?
        }
    };
    let (Some(J::Arr(units)), Some(J::Arr(batches))) = (doc.get("units"), doc.get("batches"))
    else {
        return Err(Thrown("no \"units\" or \"batches\" list".to_owned()));
    };
    let (units, batches) = (units.clone(), batches.clone());
    Ok(Plan {
        doc,
        units,
        batches,
        by_id: HashMap::new(),
        alias: HashMap::new(),
        lower: HashMap::new(),
    })
}

/// What a planned start resolves to.
#[derive(Debug)]
pub enum Pick<'p> {
    /// The row it starts.
    Row(&'p J),
    /// A refusal: the log fields and the reason.
    Refuse(Vec<(String, String)>, String),
}

/// A log field holding a value; `None` (`undefined`) is left out, as `JSON.stringify` leaves it out.
pub fn put(fields: &mut Vec<(String, String)>, key: &str, v: Option<&J>) {
    if let Some(v) = v {
        let json = json::stringify(v);
        match fields.iter_mut().find(|(k, _)| k == key) {
            Some(f) => f.1 = json,
            None => fields.push((key.to_owned(), json)),
        }
    }
}

impl Plan {
    /// `index()`.
    ///
    /// # Errors
    /// A unit that is `null`, or aliases that are not iterable.
    pub fn index(&mut self) -> Result<(), Thrown> {
        for (n, u) in self.units.iter().enumerate() {
            let id = json::prop(Some(u), "id")?;
            if let Some(k) = json::key(id) {
                self.by_id.entry(k).or_default().push(n);
            }
            let aliases = json::items(u.get("aliases"), "u.aliases")?;
            for a in &aliases {
                if let Some(k) = json::key(Some(a)) {
                    self.alias.insert(k, id.cloned());
                }
            }
            self.lower
                .insert(json::text(id).to_lowercase(), id.cloned());
            for a in &aliases {
                self.lower
                    .insert(json::text(Some(a)).to_lowercase(), id.cloned());
            }
        }
        Ok(())
    }

    /// `plan.gate`.
    #[must_use]
    pub fn gate(&self) -> Option<&J> {
        self.doc.get("gate")
    }

    /// `counting()`: false only when `plan.gate.count_running === false`.
    #[must_use]
    pub fn counting(&self) -> bool {
        let gate = self.gate().filter(|g| json::truthy(Some(g)));
        !matches!(json::get(gate, "count_running"), Some(J::Bool(false)))
    }

    /// `alias.get(p) || p`.
    #[must_use]
    pub fn resolve(&self, p: &str) -> J {
        match self.alias.get(&json::str_key(p)) {
            Some(Some(v)) if json::truthy(Some(v)) => v.clone(),
            _ => J::Str(p.to_owned()),
        }
    }

    /// `byId.has(id)`.
    #[must_use]
    pub fn has(&self, id: Option<&J>) -> bool {
        json::key(id).is_some_and(|k| self.by_id.contains_key(&k))
    }

    /// `byId.get(id) || []`.
    #[must_use]
    pub fn rows(&self, id: Option<&J>) -> Vec<&J> {
        json::key(id)
            .and_then(|k| self.by_id.get(&k))
            .map(|ns| ns.iter().filter_map(|n| self.units.get(*n)).collect())
            .unwrap_or_default()
    }

    /// `lower.has(p)` and `lower.get(p)`.
    #[must_use]
    pub fn lower(&self, p: &str) -> Option<Option<&J>> {
        self.lower.get(p).map(Option::as_ref)
    }

    /// `unitRow(id)`: the row of `id` that is not a review.
    #[must_use]
    pub fn unit_row(&self, id: Option<&J>) -> Option<&J> {
        self.rows(id)
            .into_iter()
            .find(|u| !json::is(u.get("role"), "refute"))
    }

    /// `batchOf(id)`.
    ///
    /// # Errors
    /// A `null` batch, or no batch with that id.
    pub fn batch_of(&self, id: Option<&J>) -> Result<&J, Thrown> {
        for b in &self.batches {
            if json::strict_eq(json::prop(Some(b), "id")?, id) {
                return Ok(b);
            }
        }
        Err(Thrown(format!(
            "batch {} is not in plan.json",
            json::text(id)
        )))
    }

    /// `pickRow()`.
    ///
    /// # Errors
    /// What the JavaScript throws inside its `try` (a `null` unit, `covers` that cannot be joined).
    pub fn pick_row(
        &self,
        kind: &str,
        token: &str,
        parts_len: usize,
        ids: &[J],
    ) -> Result<Pick<'_>, Thrown> {
        if parts_len > 1 {
            if kind == "refute" {
                let distinct = distinct_count(ids);
                for u in &self.units {
                    if !json::is(json::prop(Some(u), "role")?, "refute") {
                        continue;
                    }
                    if let Some(J::Arr(covers)) = u.get("covers")
                        && covers.len() == distinct
                        && ids.iter().all(|p| includes(covers, Some(p)))
                    {
                        return Ok(Pick::Row(u));
                    }
                }
            }
            let mut reviews = Vec::new();
            for u in &self.units {
                let covers = json::prop(Some(u), "role")
                    .map(|r| json::is(r, "refute"))?
                    .then(|| u.get("covers"))
                    .flatten();
                if json::truthy(covers) {
                    reviews.push(format!(
                        "\"refute: {}\" covers {}",
                        json::text(u.get("id")),
                        json::join(covers, ", ", "u.covers")?
                    ));
                }
            }
            let mut fields = Vec::new();
            put(&mut fields, "unit", ids.iter().find(|p| self.has(Some(p))));
            let named: Vec<String> = ids.iter().map(|p| json::text(Some(p))).collect();
            let plan_review = if reviews.is_empty() {
                String::new()
            } else {
                format!(" The plan's combined review: {}.", reviews.join("; "))
            };
            return Ok(Pick::Refuse(
                fields,
                format!(
                    "plan gate: a helper starts one planned unit; \"{token}\" names {}.{plan_review}",
                    named.join(", ")
                ),
            ));
        }
        let id = ids.first();
        let rows = self.rows(id);
        if kind == "refute" {
            if let Some(r) = rows.iter().find(|u| json::is(u.get("role"), "refute")) {
                return Ok(Pick::Row(r));
            }
            let mut covering = None;
            for u in &self.units {
                if json::is(json::prop(Some(u), "role")?, "refute")
                    && covers_include(json::or(u.get("covers"), None), id)?
                {
                    covering = Some(u);
                    break;
                }
            }
            let mut fields = Vec::new();
            put(&mut fields, "unit", id);
            put(&mut fields, "role", Some(&J::Str("refute".to_owned())));
            let idt = json::text(id);
            let why = match covering {
                Some(c) => format!(
                    "plan gate: {idt} has no review of its own; it is reviewed in \"refute: {} ...\" (covers {}), batch {}.",
                    json::text(c.get("id")),
                    json::join(c.get("covers"), ", ", "c.covers")?,
                    json::text(c.get("batch"))
                ),
                None => {
                    let plan_row = self.unit_row(id).map_or_else(String::new, |u| {
                        format!(
                            "; the plan: \"{}: {idt} ...\" on {}, batch {}",
                            json::text(u.get("kind")),
                            json::text(u.get("model")),
                            json::text(u.get("batch"))
                        )
                    });
                    format!("plan gate: {idt} has no refuter in the plan{plan_row}.")
                }
            };
            return Ok(Pick::Refuse(fields, why));
        }
        match self.unit_row(id) {
            Some(r) => Ok(Pick::Row(r)),
            None => {
                let mut fields = Vec::new();
                put(&mut fields, "unit", id);
                let idt = json::text(id);
                Ok(Pick::Refuse(
                    fields,
                    format!("plan gate: {idt} is planned only as a review: \"refute: {idt} ...\"."),
                ))
            }
        }
    }
}

/// `new Set(ids).size`.
fn distinct_count(ids: &[J]) -> usize {
    let mut seen = HashSet::new();
    let mut objects = 0usize;
    for p in ids {
        match json::key(Some(p)) {
            Some(k) => {
                seen.insert(k);
            }
            None => objects = objects.saturating_add(1),
        }
    }
    seen.len().saturating_add(objects)
}

/// `list.includes(v)` (`SameValueZero`).
fn includes(list: &[J], v: Option<&J>) -> bool {
    json::key(v).is_some_and(|k| list.iter().any(|x| json::key(Some(x)).as_ref() == Some(&k)))
}

/// `(u.covers || []).includes(id)`: an array's items, a string's text (`String.prototype.includes`), and a
/// `TypeError` for any other true value.
fn covers_include(covers: Option<&J>, id: Option<&J>) -> Result<bool, Thrown> {
    match covers {
        None => Ok(false),
        Some(J::Arr(list)) => Ok(includes(list, id)),
        Some(J::Str(s)) => Ok(s.contains(&json::text(id))),
        Some(_) => Err(Thrown(
            "(u.covers || []).includes is not a function".to_owned(),
        )),
    }
}

/// `whatOf(r)`.
///
/// # Errors
/// `covers` that is true but not an array (`join is not a function`).
pub fn what_of(r: &J) -> Result<String, Thrown> {
    if json::is(r.get("role"), "refute") {
        let covers = r.get("covers");
        let named = if json::truthy(covers) {
            json::join(covers, "+", "r.covers")?
        } else {
            json::text(r.get("id"))
        };
        Ok(format!("the review of {named}"))
    } else {
        Ok(json::text(r.get("id")))
    }
}

/// `doneText(u)`.
#[must_use]
pub fn done_text(u: &J) -> String {
    let done = u.get("done").filter(|d| json::truthy(Some(d)));
    let merged = json::get(done, "merged");
    if json::truthy(merged) {
        return format!(
            "not landed: {} is not merged into build",
            json::text(merged)
        );
    }
    let file = json::get(done, "file");
    if json::truthy(file) {
        return format!("no {}", json::text(file));
    }
    "not done".to_owned()
}

/// Where the gate reads and runs.
#[derive(Debug, Clone)]
pub struct Root {
    /// The clone.
    pub dir: PathBuf,
}

impl Root {
    /// `check(spec, id)`: a file in the clone or in the unit's worktree, or a branch merged into `build`.
    ///
    /// # Errors
    /// A `git` that cannot be run or ends otherwise, or a done form the gate does not know.
    pub fn check(&self, spec: &J, id: Option<&J>) -> Result<bool, Thrown> {
        if let Some(file) = spec.get("file").and_then(J::as_str) {
            if paths::resolve(&self.dir, &[file]).exists() {
                return Ok(true);
            }
            let Some(id) = id.and_then(J::as_str) else {
                return Err(Thrown(format!(
                    "The \"paths[3]\" argument must be of type string. Received {}",
                    json::text(id)
                )));
            };
            return Ok(paths::resolve(&self.dir, &[".claude", "worktrees", id, file]).exists());
        }
        if let Some(branch) = spec.get("merged").and_then(J::as_str) {
            return self.merged(branch);
        }
        Err(Thrown(format!(
            "unknown done form {}",
            text::cut(&json::stringify(spec), 60)
        )))
    }

    /// `git merge-base --is-ancestor refs/heads/<branch> refs/heads/build`, given 15 s.
    fn merged(&self, branch: &str) -> Result<bool, Thrown> {
        let r = git(&self.dir, branch)?;
        if r.code == Some(0) {
            return Ok(true);
        }
        let lower = r.stderr.to_ascii_lowercase();
        if r.code == Some(1)
            || lower.contains("not a valid object name")
            || lower.contains("not a valid commit name")
        {
            return Ok(false);
        }
        Err(Thrown(format!(
            "git merge-base exit {}: {}",
            r.code.map_or_else(|| "null".to_owned(), |c| c.to_string()),
            text::cut(crate::shared::js::trim(&r.stderr), 100)
        )))
    }
}

/// What a `git` run gave.
struct Ran {
    code: Option<i32>,
    stderr: String,
}

/// Runs `git -C <dir> merge-base --is-ancestor refs/heads/<branch> refs/heads/build` with no window, killing it
/// after 15 s (Node's `spawnSync` with `timeout: 15000` then reports an error).
fn git(dir: &Path, branch: &str) -> Result<Ran, Thrown> {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(dir)
        .args(["merge-base", "--is-ancestor"])
        .arg(format!("refs/heads/{branch}"))
        .arg("refs/heads/build")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    no_window(&mut cmd);
    let mut child = cmd
        .spawn()
        .map_err(|e| Thrown(format!("git: spawnSync git {e}")))?;
    let mut pipe = child.stderr.take();
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(p) = pipe.as_mut() {
            p.read_to_end(&mut buf).unwrap_or_default();
        }
        String::from_utf8_lossy(&buf).into_owned()
    });
    let t0 = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if t0.elapsed() < Duration::from_secs(15) => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(None) => {
                child.kill().unwrap_or_default();
                child.wait().map(|_| ()).unwrap_or_default();
                return Err(Thrown("git: spawnSync git ETIMEDOUT".to_owned()));
            }
            Err(e) => return Err(Thrown(format!("git: {e}"))),
        }
    };
    let stderr = reader.join().unwrap_or_default();
    Ok(Ran {
        code: status.code(),
        stderr,
    })
}

#[cfg(windows)]
fn no_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn no_window(_cmd: &mut Command) {}

/// `widthOf(b)`: the batch's width and where it comes from.
#[derive(Debug, Clone)]
pub struct Width {
    /// The width.
    pub n: f64,
    /// Where it comes from, for the refusal.
    pub note: String,
}

/// `widthOf(b)`, `state` being the text of `STATE.md` (empty when it cannot be read).
#[must_use]
pub fn width_of(b: &J, state: &str) -> Width {
    let max = json::number(json::nullish(b.get("max"), b.get("width")));
    let mut n = json::number(b.get("width"));
    let mut note = format!("plan.json width {}", json::text(b.get("width")));
    let id = b.get("id");
    for m in text::width_lines(state) {
        if !json::is(id, &m.batch) {
            continue;
        }
        let k = json::string_to_number(&m.digits);
        if k >= 1.0
            && k <= max
            && m.rest.chars().any(|c| c.is_ascii_digit())
            && crate::shared::js::len(&m.rest) >= 12
        {
            n = k;
            note = format!(
                "STATE.md: width {} {}: {}",
                json::text(id),
                crate::shared::js::number_to_string(k),
                text::cut(&m.rest, 60)
            );
        } else {
            note.push_str(&format!(
                "; a STATE.md width line was ignored (1 to {}, naming its measurement)",
                crate::shared::js::number_to_string(max)
            ));
        }
    }
    Width { n, note }
}

/// A slot that is not free.
#[derive(Debug)]
pub enum Slot<'a> {
    /// A helper for the same unit and role runs.
    Same(&'a Run),
    /// The batch runs as many units as its width.
    Full {
        /// The batch.
        b: &'a J,
        /// Its width.
        w: Width,
        /// The units it runs.
        busy: Vec<&'a Run>,
    },
}

/// `slots(runs, r)`.
///
/// # Errors
/// The row's batch is not in the plan, or a batch is `null`.
pub fn slots<'a>(
    plan: &'a Plan,
    runs: &'a [Run],
    r: &J,
    state_file: &Path,
) -> Result<Option<Slot<'a>>, Thrown> {
    let same = runs.iter().find(|x| {
        json::strict_eq(x.unit.as_ref(), r.get("id"))
            && json::strict_eq(x.role.as_ref(), r.get("role"))
    });
    if let Some(s) = same {
        return Ok(Some(Slot::Same(s)));
    }
    if !json::is(r.get("role"), "unit") {
        return Ok(None);
    }
    let b = plan.batch_of(r.get("batch"))?;
    let state = std::fs::read(state_file)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default();
    let w = width_of(b, &state);
    let busy: Vec<&Run> = runs
        .iter()
        .filter(|x| {
            json::is(x.role.as_ref(), "unit") && json::strict_eq(x.batch.as_ref(), b.get("id"))
        })
        .collect();
    Ok((runs::count(busy.len()) >= w.n).then_some(Slot::Full { b, w, busy }))
}
