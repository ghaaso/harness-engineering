//! What the stages read from git: commits, a file at a commit, and which lines a commit changed.

use crate::util::{Res, cmd};
use std::path::Path;

/// `git -C repo args`.
pub fn git(repo: &Path, args: &[&str]) -> Res<String> {
    cmd("git", args, Some(repo))
}

/// The text of `path` at `rev`, or `None` when it does not exist there.
pub fn show(repo: &Path, rev: &str, path: &str) -> Option<String> {
    git(repo, &["show", &format!("{rev}:{path}")]).ok()
}

/// Non-merge commits on `rev` that touch `path`, newest first: (id, subject).
pub fn commits(repo: &Path, rev: &str, path: &str) -> Res<Vec<(String, String)>> {
    let out = git(
        repo,
        &["log", "--no-merges", "--format=%H%x09%s", rev, "--", path],
    )?;
    Ok(out
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .collect())
}

/// Files changed between `a` and `b` under `path`.
pub fn changed(repo: &Path, a: &str, b: &str, path: &str) -> Res<Vec<String>> {
    Ok(git(repo, &["diff", "--name-only", a, b, "--", path])?
        .lines()
        .map(str::to_owned)
        .collect())
}

/// The 1-based line numbers a diff from `a` to `b` removes from `path` (old side) and adds (new side).
pub fn changed_lines(repo: &Path, a: &str, b: &str, path: &str) -> Res<(Vec<usize>, Vec<usize>)> {
    let out = git(repo, &["diff", "-U0", "--no-color", a, b, "--", path])?;
    let mut old = Vec::new();
    let mut new = Vec::new();
    for l in out.lines().filter(|l| l.starts_with("@@ ")) {
        let mut parts = l.split(' ');
        let o = parts.nth(1).unwrap_or_default();
        let n = parts.next().unwrap_or_default();
        push_range(o.trim_start_matches('-'), &mut old);
        push_range(n.trim_start_matches('+'), &mut new);
    }
    Ok((old, new))
}

/// `start,count` (count 1 when missing) as the lines it names.
fn push_range(spec: &str, out: &mut Vec<usize>) {
    let (s, c) = spec.split_once(',').unwrap_or((spec, "1"));
    let (Ok(s), Ok(c)) = (s.parse::<usize>(), c.parse::<usize>()) else {
        return;
    };
    out.extend(s..s.saturating_add(c));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hunk_range_names_its_lines() {
        let mut v = Vec::new();
        push_range("10,3", &mut v);
        push_range("20", &mut v);
        push_range("30,0", &mut v);
        assert_eq!(v, vec![10, 11, 12, 20]);
    }
}
