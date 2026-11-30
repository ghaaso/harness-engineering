//! The JavaScript's `psCommand(name, args, ctx, cwd, prev)` with `psParams`, and `dest(srcs, d, cwd, verb)`, which
//! git's `mv` uses too.
//!
//! `shell`'s own `dest` is private to that unit.

use super::super::Call;
use super::super::protect::{Mode, Word};
use super::glob::Pattern;
use super::{Halt, Step, canonical, hit, hit_path, join};
use std::path::Path;

/// The common parameters every cmdlet takes, each with a value.
const COMMON: [&str; 18] = [
    "erroraction",
    "ea",
    "warningaction",
    "wa",
    "informationaction",
    "infa",
    "errorvariable",
    "ev",
    "warningvariable",
    "wv",
    "informationvariable",
    "iv",
    "outvariable",
    "ov",
    "outbuffer",
    "ob",
    "pipelinevariable",
    "pv",
];

/// The path parameters of most cmdlets.
const PATHS: [&str; 4] = ["path", "literalpath", "lp", "pspath"];

/// The deleting cmdlets and their aliases.
const PS_DELETE: [&str; 7] = ["remove-item", "ri", "rm", "rmdir", "del", "erase", "rd"];

/// The PowerShell parameters of a command (the JavaScript's `psParams`): the words given to its path parameters, its
/// positional words and its switches.
#[derive(Debug, Default)]
pub(super) struct PsParams {
    named: Vec<(String, Word)>,
    /// The positional words.
    pub(super) pos: Vec<Word>,
    sw: Vec<String>,
}

/// `/^-([A-Za-z][\w-]*)(?::(.*))?$/`: the parameter's name and the value after `:`.
fn ps_param(v: &str) -> Option<(String, Option<String>)> {
    let rest = v.strip_prefix('-')?;
    if !rest.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    // the name is ASCII, so its length in chars is its length in bytes
    let len = rest
        .chars()
        .take_while(|&c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        .count();
    let name = rest.get(..len)?.to_owned();
    let after = rest.get(len..)?;
    if after.is_empty() {
        return Some((name, None));
    }
    let value = after.strip_prefix(':')?;
    // `.` stops at a line terminator, and `$` needs the end of the text
    if value.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
        return None;
    }
    Some((name, Some(value.to_owned())))
}

impl PsParams {
    /// Reads `args` with the path parameters `paths` and the other parameters with a value `values`.
    pub(super) fn read(args: &[Word], paths: &[&str], values: &[&str]) -> Self {
        let mut out = Self::default();
        let all: Vec<&str> = paths
            .iter()
            .chain(values)
            .chain(COMMON.iter())
            .copied()
            .collect();
        let mut k = 0usize;
        while let Some(a) = args.get(k) {
            k = k.saturating_add(1);
            let parsed = if a.quoted { None } else { ps_param(&a.v) };
            let Some((raw, inline)) = parsed else {
                out.pos.push(a.clone());
                continue;
            };
            let name = raw.to_lowercase();
            let mut hits = all.iter().copied().filter(|p| p.starts_with(&name));
            let p = if all.contains(&name.as_str()) {
                Some(name.clone())
            } else {
                match (hits.next(), hits.next()) {
                    (Some(one), None) => Some(one.to_owned()),
                    _ => None,
                }
            };
            let Some(p) = p else {
                if !out.sw.contains(&name) {
                    out.sw.push(name);
                }
                continue;
            };
            let val = if let Some(v) = inline {
                Word { v, ..a.clone() }
            } else {
                let next = args.get(k).cloned();
                k = k.saturating_add(1);
                let Some(next) = next else { continue };
                next
            };
            if paths.contains(&p.as_str()) {
                out.named.push((p, val));
            }
        }
        out
    }

    /// The words given to the parameters `names`, in that order (the JavaScript's `pick`).
    pub(super) fn pick(&self, names: &[&str]) -> Vec<Word> {
        names
            .iter()
            .flat_map(|n| {
                self.named
                    .iter()
                    .filter(move |(p, _)| p == n)
                    .map(|(_, w)| w.clone())
            })
            .collect()
    }

    /// Whether a switch of two letters or more starts `s` (the JavaScript's `has`).
    pub(super) fn has(&self, s: &str) -> bool {
        self.sw
            .iter()
            .any(|x| x.chars().count() >= 2 && s.starts_with(x.as_str()))
    }
}

/// The JavaScript's `psCommand`. The items a deleting cmdlet takes from the pipeline come as positional words
/// (`shell` gives them).
pub(super) fn ps_command(call: &mut Call, name: &str, args: &[Word], cwd: &Path) -> Step<()> {
    let verb = name;
    if PS_DELETE.contains(&name) {
        let p = PsParams::read(
            args,
            &PATHS,
            &["filter", "include", "exclude", "credential", "stream"],
        );
        if p.has("whatif") {
            return Ok(());
        }
        let mut ts = p.pick(&PATHS);
        ts.extend(p.pos.iter().cloned());
        for t in &ts {
            hit(call, t, Mode::Delete, cwd, verb)?;
        }
        return Ok(());
    }
    match name {
        "set-content" | "sc" | "add-content" | "ac" | "clear-content" | "clc" => {
            let p = PsParams::read(
                args,
                &PATHS,
                &[
                    "value",
                    "encoding",
                    "stream",
                    "filter",
                    "include",
                    "exclude",
                    "credential",
                    "delimiter",
                ],
            );
            if p.has("whatif") {
                return Ok(());
            }
            let app = name == "add-content" || name == "ac";
            write_to(call, &p, &PATHS, app, cwd)
        }
        "out-file" | "tee-object" | "tee" => {
            let names = ["filepath", "literalpath", "lp", "path"];
            let p = PsParams::read(
                args,
                &names,
                &["encoding", "width", "inputobject", "variable"],
            );
            let app = p.has("append");
            write_to(call, &p, &names, app, cwd)
        }
        "copy-item" | "cpi" | "cp" | "copy" | "move-item" | "mi" | "mv" | "move" => {
            copy_or_move(call, name, args, cwd)
        }
        "rename-item" | "rni" | "ren" => rename(call, args, cwd),
        "new-item" | "ni" => new_item(call, args, cwd),
        "git" => super::git::git_cmd(call, args, cwd),
        _ => Ok(()),
    }
}

/// The targets of Set-Content, Add-Content, Out-File and the like: the path parameters, else the first positional
/// word.
fn write_to(call: &mut Call, p: &PsParams, names: &[&str], app: bool, cwd: &Path) -> Step<()> {
    let mut ts = p.pick(names);
    if ts.is_empty() {
        ts.extend(p.pos.first().cloned());
    }
    let (mode, verb) = if app {
        (Mode::Append, "append to")
    } else {
        (Mode::Overwrite, "overwrite")
    };
    for t in &ts {
        hit(call, t, mode, cwd, verb)?;
    }
    Ok(())
}

fn copy_or_move(call: &mut Call, name: &str, args: &[Word], cwd: &Path) -> Step<()> {
    let names = ["path", "literalpath", "lp", "pspath", "destination"];
    let p = PsParams::read(
        args,
        &names,
        &[
            "filter",
            "include",
            "exclude",
            "credential",
            "fromsession",
            "tosession",
        ],
    );
    if p.has("whatif") {
        return Ok(());
    }
    let mut q = p.pos.iter().cloned();
    let picked = p.pick(&PATHS);
    let srcs: Vec<Word> = if picked.is_empty() {
        q.next().into_iter().collect()
    } else {
        picked
    };
    let d = p
        .pick(&["destination"])
        .into_iter()
        .next()
        .or_else(|| q.next());
    let moving = ["move-item", "mi", "mv", "move"].contains(&name);
    if moving {
        for s in &srcs {
            hit(call, s, Mode::Delete, cwd, "move")?;
        }
    }
    if let Some(d) = d.filter(|_| !srcs.is_empty()) {
        dest(
            call,
            &srcs,
            &d,
            cwd,
            if moving { "move onto" } else { "overwrite" },
        )?;
    }
    Ok(())
}

fn rename(call: &mut Call, args: &[Word], cwd: &Path) -> Step<()> {
    let p = PsParams::read(
        args,
        &["path", "literalpath", "lp", "pspath", "newname"],
        &["credential"],
    );
    if p.has("whatif") {
        return Ok(());
    }
    let mut q = p.pos.iter().cloned();
    let s = p.pick(&PATHS).into_iter().next().or_else(|| q.next());
    let nn = p.pick(&["newname"]).into_iter().next().or_else(|| q.next());
    let Some(s) = s else { return Ok(()) };
    hit(call, &s, Mode::Delete, cwd, "rename")?;
    if let Some(nn) = nn.filter(|_| !s.dynamic)
        && let Some(s_abs) = canonical(&s.v, cwd)?
    {
        let dir = s_abs.parent().unwrap_or(&s_abs).to_string_lossy();
        hit_path(
            call,
            &join(&dir, &nn.v),
            Mode::Overwrite,
            cwd,
            "rename onto",
        )?;
    }
    Ok(())
}

fn new_item(call: &mut Call, args: &[Word], cwd: &Path) -> Step<()> {
    let p = PsParams::read(
        args,
        &["path", "name"],
        &["itemtype", "type", "value", "target", "credential"],
    );
    if p.has("whatif") {
        return Ok(());
    }
    let (md, vb) = if p.has("force") {
        (Mode::Overwrite, "overwrite (New-Item -Force)")
    } else {
        (Mode::Touch, "make (New-Item)")
    };
    let mut q = p.pos.iter().cloned();
    let at = p.pick(&["path"]).into_iter().next().or_else(|| q.next());
    let nm = p.pick(&["name"]).into_iter().next();
    match (at, nm) {
        (Some(at), Some(nm)) if !at.dynamic => {
            // `join(canonical(...), name)`: a null path makes the JavaScript throw a TypeError
            let base = canonical(&at.v, cwd)?.ok_or(Halt::Fault)?;
            hit_path(call, &join(&base.to_string_lossy(), &nm.v), md, cwd, vb)
        }
        (Some(at), _) => hit(call, &at, md, cwd, vb),
        (None, Some(nm)) => hit(call, &nm, md, cwd, vb),
        (None, None) => Ok(()),
    }
}

/// The JavaScript's `lastIndexOf(c, from)` on characters.
fn last_index_of(s: &[char], c: char, from: usize) -> Option<usize> {
    let end = from.saturating_add(1).min(s.len());
    s.get(..end).and_then(|t| t.iter().rposition(|&x| x == c))
}

/// The JavaScript's `dest(srcs, d, cwd, verb)`: copy and move destinations; into a folder each source keeps its
/// name.
pub(super) fn dest(call: &mut Call, srcs: &[Word], d: &Word, cwd: &Path, verb: &str) -> Step<()> {
    if d.dynamic {
        return Ok(());
    }
    let Some(d_abs) = canonical(&d.v, cwd)? else {
        return Ok(());
    };
    let is_dir = std::fs::metadata(&d_abs).is_ok_and(|m| m.is_dir());
    if !is_dir && !d.v.ends_with(['/', '\\']) {
        return hit(call, d, Mode::Overwrite, cwd, verb);
    }
    // a folder named with a trailing slash that does not exist yet (mkdir -p x && cp f x/) is judged as the folder
    // it will be
    let d_str = d_abs.to_string_lossy().into_owned();
    for s in srcs {
        if s.dynamic {
            continue;
        }
        if s.glob {
            dest_glob(call, s, &d_str, cwd, verb)?;
            continue;
        }
        let Some(s_abs) = canonical(&s.v, cwd)? else {
            continue;
        };
        let name = s_abs
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        hit_path(call, &join(&d_str, &name), Mode::Overwrite, cwd, verb)?;
    }
    Ok(())
}

/// A source with a pattern: each name in its folder the pattern matches (at most 500).
fn dest_glob(call: &mut Call, s: &Word, d_str: &str, cwd: &Path, verb: &str) -> Step<()> {
    let chars: Vec<char> = s.v.chars().collect();
    let k = chars
        .iter()
        .position(|c| matches!(c, '*' | '?' | '[' | '{'))
        .unwrap_or(0);
    let cut = last_index_of(&chars, '/', k).max(last_index_of(&chars, '\\', k));
    let (dir_part, pat): (String, String) = match cut {
        Some(c) => (
            chars
                .get(..=c)
                .map(|x| x.iter().collect())
                .unwrap_or_default(),
            chars
                .get(c.saturating_add(1)..)
                .map(|x| x.iter().collect())
                .unwrap_or_default(),
        ),
        None => (".".to_owned(), s.v.clone()),
    };
    let dir = canonical(&dir_part, cwd)?;
    if pat.contains(['/', '\\']) {
        return Ok(());
    }
    let re = Pattern::new(&pat).map_err(|_| Halt::Fault)?;
    let names: Vec<String> = dir
        .and_then(|d| std::fs::read_dir(d).ok())
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    for x in names.iter().filter(|x| re.matches(x)).take(500) {
        hit_path(call, &join(d_str, x), Mode::Overwrite, cwd, verb)?;
    }
    Ok(())
}
