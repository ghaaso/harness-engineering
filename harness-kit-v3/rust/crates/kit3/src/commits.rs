//! S1, the commit finder: kit v1 commits where a shared definition changed (a signature, a type's definition, a
//! constant; or one that is new) and two or more existing functions of the same crate were changed to use it. The
//! user's decision: the join is the commit's change at the shared definitions, the places are its changes at the
//! callers. [`analyse`] is also what S2 builds the site from.

use crate::git;
use crate::rs::{Item, Kind, Scanner, squash, uncommented};
use crate::util::{Res, opt};
use std::collections::BTreeSet;
use std::path::Path;

/// A shared definition the commit changed or added.
#[derive(Debug, Clone)]
pub struct Join {
    /// File, from the repository root.
    pub file: String,
    /// What it is.
    pub kind: Kind,
    /// `Owner::name` or `name`.
    pub qual: String,
    /// The names a place would use to reach it: its own, plus identifiers new in its text (added fields, variants,
    /// parameters).
    pub names: BTreeSet<String>,
    /// It did not exist in the parent.
    pub new: bool,
    /// 1-based line at the commit.
    pub line: usize,
}

/// An existing function whose body the commit changed to use a join.
#[derive(Debug, Clone)]
pub struct Place {
    /// File, from the repository root.
    pub file: String,
    /// `Owner::name` or `name`.
    pub qual: String,
    /// Inline module path.
    pub module: String,
    /// 1-based line at the commit.
    pub line: usize,
    /// The join names its changed lines use.
    pub mentions: BTreeSet<String>,
}

/// The joins and places of one crate in one commit.
#[derive(Debug, Clone, Default)]
pub struct Site {
    /// Shared definitions.
    pub joins: Vec<Join>,
    /// Places that use them.
    pub places: Vec<Place>,
    /// Changed items that are neither (removed items, items the scanner could not cut).
    pub notes: Vec<String>,
}

/// A function whose body changed: its file, the item in the parent and at the commit, both texts, and the changed
/// lines (old side, new side).
type FnChange = (String, Item, Item, String, String, Vec<usize>, Vec<usize>);

/// The identity of an item across two versions of a file.
fn key(i: &Item) -> (Kind, Option<String>, String, String) {
    (i.kind, i.owner.clone(), i.module.clone(), i.name.clone())
}

/// Lines `a..=z` overlap `lines`.
fn touches(lines: &[usize], a: usize, z: usize) -> bool {
    lines.iter().any(|l| (a..=z).contains(l))
}

/// The text of lines `wanted` (1-based) of `src` that fall in `a..=z`.
fn lines_in(src: &str, wanted: &[usize], a: usize, z: usize) -> String {
    src.lines()
        .enumerate()
        .filter(|(i, _)| {
            let n = i.saturating_add(1);
            (a..=z).contains(&n) && wanted.contains(&n)
        })
        .map(|(_, l)| l)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The joins and places of the `.rs` files under `crate_dir` changed from `parent` to `commit`.
pub fn analyse(sc: &Scanner, repo: &Path, parent: &str, commit: &str, crate_dir: &str) -> Res<Site> {
    let mut site = Site::default();
    let mut fn_changes: Vec<FnChange> = Vec::new();
    for file in git::changed(repo, parent, commit, crate_dir)?
        .into_iter()
        .filter(|f| f.ends_with(".rs"))
    {
        let p = git::show(repo, parent, &file).unwrap_or_default();
        let c = git::show(repo, commit, &file).unwrap_or_default();
        let (old, new) = git::changed_lines(repo, parent, commit, &file)?;
        let ip = sc.items(&p);
        let ic = sc.items(&c);
        for it in &ic {
            if !touches(&new, it.line, it.last_line) || matches!(it.kind, Kind::Impl | Kind::Mod) {
                continue;
            }
            if !it.balanced {
                site.notes.push(format!(
                    "{file}:{} `{}` changed but the scanner could not cut it cleanly",
                    it.line,
                    it.qual()
                ));
                continue;
            }
            let before = ip.iter().find(|x| key(x) == key(it));
            let same = |a: &str, b: &str| squash(&uncommented(a)) == squash(&uncommented(b));
            let head_changed = before.is_some_and(|b| !same(b.signature(&p), it.signature(&c)));
            let is_join = match (it.kind, before) {
                (_, None) => true,
                (Kind::Fn, Some(_)) => head_changed,
                (_, Some(b)) => !same(b.text(&p), it.text(&c)),
            };
            if is_join {
                let mut names: BTreeSet<String> = BTreeSet::new();
                names.insert(it.name.clone());
                let was: BTreeSet<String> = before
                    .map(|b| sc.idents(b.signature(&p)).into_iter().collect())
                    .unwrap_or_default();
                if before.is_some() {
                    names.extend(
                        sc.idents(it.signature(&c))
                            .into_iter()
                            .filter(|n| !was.contains(n)),
                    );
                }
                site.joins.push(Join {
                    file: file.clone(),
                    kind: it.kind,
                    qual: it.qual(),
                    names,
                    new: before.is_none(),
                    line: it.line,
                });
            }
            if it.kind == Kind::Fn
                && let Some(b) = before
                && !same(b.body_of(&p), it.body_of(&c))
            {
                fn_changes.push((
                    file.clone(),
                    b.clone(),
                    it.clone(),
                    p.clone(),
                    c.clone(),
                    old.clone(),
                    new.clone(),
                ));
            }
        }
        for it in ip.iter().filter(|x| touches(&old, x.line, x.last_line)) {
            if !matches!(it.kind, Kind::Impl | Kind::Mod) && !ic.iter().any(|x| key(x) == key(it)) {
                site.notes.push(format!("{file}:{} `{}` removed", it.line, it.qual()));
            }
        }
    }
    let join_names: BTreeSet<String> = site.joins.iter().flat_map(|j| j.names.iter().cloned()).collect();
    for (file, b, it, p, c, old, new) in fn_changes {
        let changed = format!(
            "{}\n{}",
            lines_in(&c, &new, it.line, it.last_line),
            lines_in(&p, &old, b.line, b.last_line)
        );
        let mentions: BTreeSet<String> = sc
            .idents(&changed)
            .into_iter()
            .filter(|n| join_names.contains(n) && *n != it.name)
            .collect();
        if mentions.is_empty() {
            site.notes.push(format!(
                "{file}:{} `{}` changed without using a join",
                it.line,
                it.qual()
            ));
            continue;
        }
        site.places.push(Place {
            file,
            qual: it.qual(),
            module: it.module.clone(),
            line: it.line,
            mentions,
        });
    }
    Ok(site)
}

/// The crate folder of a file under `<root>/crates/<crate>/`.
fn crate_of(file: &str, root: &str) -> Option<String> {
    file.strip_prefix(root)?
        .trim_start_matches('/')
        .split('/')
        .next()
        .map(str::to_owned)
}

/// `kit2 commits [--repo <dir>] [--rev <rev>] [--crates <dir>]`: the table of candidate commits.
pub fn main(args: &[String]) -> Res<String> {
    let repo = Path::new(opt(args, "--repo").unwrap_or("."));
    let rev = opt(args, "--rev").unwrap_or("HEAD");
    let root = opt(args, "--crates").unwrap_or("harness-kit/rust/crates");
    let sc = Scanner::new()?;
    let mut out = String::from(
        "# S1: kit v1 commits where a shared definition changed and existing functions were changed to use it\n\n\
         Join: a function whose signature changed, or a type, constant or function whose definition changed or is new.\n\
         Place: an existing function of the same crate whose body changed and whose changed lines use a join's name.\n\
         A candidate needs at least one join and two places in one crate. Suitability (checks pass at the commit and fail\n\
         with the place set back) is decided in S2.\n\n\
         | commit | subject | crate | joins | places | candidate |\n|---|---|---|---|---|---|\n",
    );
    let mut notes = String::new();
    for (c, subject) in git::commits(repo, rev, root)? {
        let parent = format!("{c}^");
        let crates: BTreeSet<String> = git::changed(repo, &parent, &c, root)?
            .iter()
            .filter_map(|f| crate_of(f, root))
            .collect();
        for cr in crates {
            let site = analyse(&sc, repo, &parent, &c, &format!("{root}/{cr}"))?;
            if site.joins.is_empty() && site.places.is_empty() {
                continue;
            }
            let joins: Vec<String> = site
                .joins
                .iter()
                .map(|j| format!("{} `{}`{}", j.kind.word(), j.qual, if j.new { " (new)" } else { "" }))
                .collect();
            let places: Vec<String> = site.places.iter().map(|p| format!("`{}`", p.qual)).collect();
            out.push_str(&format!(
                "| {} | {} | {cr} | {} | {}: {} | {} |\n",
                c.get(..8).unwrap_or_default(),
                subject.replace('|', "/"),
                joins.join(", "),
                site.places.len(),
                places.join(", "),
                if site.places.len() >= 2 { "yes" } else { "no" }
            ));
            for n in &site.notes {
                notes.push_str(&format!("- {} {cr}: {n}\n", c.get(..8).unwrap_or_default()));
            }
        }
    }
    if !notes.is_empty() {
        out.push_str("\nChanged items that are neither a join nor a place:\n\n");
        out.push_str(&notes);
    }
    Ok(out)
}
