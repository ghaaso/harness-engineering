//! U4: the landing line moves only through kit-unit land (`shellGate` of `unit-gate.mjs`). The command is cut into
//! segments and each is matched as the JavaScript's regexes match it, with std alone: [`cd_target`] for
//! `/^(?:cd|pushd|set-location|sl)\s+(?:-\w+\s+)?["']?([^"'\s]+)/i` and [`git_call`] for
//! `/\bgit\b((?:\s+(?:-[cC]\s+\S+|--[\w-]+(?:=\S+)?|-[a-zA-Z]))*)\s+([a-z][a-z-]*)\b(.*)$/`, whose backtracking over
//! the options is followed exactly (a table from the right: where each position's options can end).

use super::files::{abs_of, git_try, kit};
use super::text::{is_word, low};
use crate::shared::js;
use std::path::{Path, PathBuf};

/// `text.split(/\r?\n|;|&&|\|\||\|/)`.
fn segments(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut piece = 0usize;
    let mut i = 0usize;
    let b = text.as_bytes();
    while i < b.len() {
        let two = b.get(i..i.saturating_add(2));
        let n = match b.get(i) {
            Some(b'\r') if two == Some(b"\r\n") => 2,
            Some(b'\n' | b';') => 1,
            Some(b'&') if two == Some(b"&&") => 2,
            Some(b'|') if two == Some(b"||") => 2,
            Some(b'|') => 1,
            _ => 0,
        };
        if n == 0 {
            i = i.saturating_add(1);
        } else {
            out.push(text.get(piece..i).unwrap_or(""));
            i = i.saturating_add(n);
            piece = i;
        }
    }
    out.push(text.get(piece..).unwrap_or(""));
    out
}

/// A quote of the shell (`["']`).
fn quote(c: char) -> bool {
    c == '"' || c == '\''
}

/// `[^"'\s]+` from the start of `s`: its length in bytes.
fn bare_len(s: &str) -> usize {
    s.find(|c: char| quote(c) || js::is_space(c))
        .unwrap_or(s.len())
}

/// `["']?([^"'\s]+)` at the start of `s`.
fn bare_word(s: &str) -> Option<&str> {
    let s = s.strip_prefix(quote).unwrap_or(s);
    let n = bare_len(s);
    (n > 0).then(|| s.get(..n)).flatten()
}

/// `/^(?:cd|pushd|set-location|sl)\s+(?:-\w+\s+)?["']?([^"'\s]+)/i`: the folder a segment changes to.
fn cd_target(seg: &str) -> Option<&str> {
    let lower = seg.to_ascii_lowercase();
    let word = ["cd", "pushd", "set-location", "sl"]
        .into_iter()
        .find(|w| lower.starts_with(w))?;
    let after = seg.get(word.len()..)?;
    let rest = after.trim_start_matches(js::is_space);
    if rest.len() == after.len() {
        return None;
    }
    if let Some(opt) = rest.strip_prefix('-') {
        let w = opt.find(|c: char| !is_word(c)).unwrap_or(opt.len());
        let tail = opt.get(w..).unwrap_or("");
        let on = tail.trim_start_matches(js::is_space);
        if w > 0
            && on.len() < tail.len()
            && let Some(x) = bare_word(on)
        {
            return Some(x);
        }
    }
    bare_word(rest)
}

/// `/-C\s+["']?([^"'\s]+)/` in a call's git options: the folder `-C` names.
fn dash_c(gopts: &str) -> Option<&str> {
    let mut from = 0usize;
    while let Some(k) = gopts.get(from..).and_then(|r| r.find("-C")) {
        let at = from.saturating_add(k).saturating_add(2);
        let after = gopts.get(at..).unwrap_or("");
        let on = after.trim_start_matches(js::is_space);
        if on.len() < after.len()
            && let Some(x) = bare_word(on)
        {
            return Some(x);
        }
        from = at.saturating_sub(1);
    }
    None
}

/// One git call of a segment: its options, its subcommand and the text after it.
struct GitCall {
    gopts: String,
    sub: String,
    rest: String,
}

/// The positions where one option group `\s+(?:-[cC]\s+\S+|--[\w-]+(?:=\S+)?|-[a-zA-Z])` starting at `pos` can end,
/// in the order the regex tries them.
fn group_ends(c: &[char], pos: usize) -> Vec<usize> {
    let at = |i: usize| c.get(i).copied();
    let run = |from: usize, f: &dyn Fn(char) -> bool| {
        let mut e = from;
        while at(e).is_some_and(f) {
            e = e.saturating_add(1);
        }
        e
    };
    let mut out = Vec::new();
    let p = run(pos, &js::is_space);
    if p == pos || at(p) != Some('-') {
        return out;
    }
    let p1 = p.saturating_add(1);
    let p2 = p.saturating_add(2);
    // -[cC]\s+\S+
    if matches!(at(p1), Some('c' | 'C')) {
        let q = run(p2, &js::is_space);
        if q > p2 {
            let e = run(q, &|ch| !js::is_space(ch));
            let mut k = e;
            while k > q {
                out.push(k);
                k = k.saturating_sub(1);
            }
        }
    }
    // --[\w-]+(?:=\S+)?
    if at(p1) == Some('-') {
        let e = run(p2, &|ch| is_word(ch) || ch == '-');
        let mut l = e;
        while l > p2 {
            if l == e && at(l) == Some('=') {
                let v = l.saturating_add(1);
                let f = run(v, &|ch| !js::is_space(ch));
                let mut k = f;
                while k > v {
                    out.push(k);
                    k = k.saturating_sub(1);
                }
            }
            out.push(l);
            l = l.saturating_sub(1);
        }
    }
    // -[a-zA-Z]
    if at(p1).is_some_and(|ch| ch.is_ascii_alphabetic()) {
        out.push(p2);
    }
    out
}

/// `\s+([a-z][a-z-]*)\b(.*)$` at `pos`: the subcommand's start and end.
fn tail(c: &[char], pos: usize) -> Option<(usize, usize)> {
    let at = |i: usize| c.get(i).copied();
    let mut q = pos;
    while at(q).is_some_and(js::is_space) {
        q = q.saturating_add(1);
    }
    if q == pos || !at(q).is_some_and(|ch| ch.is_ascii_lowercase()) {
        return None;
    }
    let mut r = q.saturating_add(1);
    while at(r).is_some_and(|ch| ch.is_ascii_lowercase() || ch == '-') {
        r = r.saturating_add(1);
    }
    if c.get(r..)
        .unwrap_or(&[])
        .iter()
        .any(|&ch| matches!(ch, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
    {
        return None;
    }
    let mut e = r;
    while e > q {
        let before = at(e.saturating_sub(1)).is_some_and(is_word);
        let after = at(e).is_some_and(is_word);
        if before != after {
            return Some((q, e));
        }
        e = e.saturating_sub(1);
    }
    None
}

/// The git call of a segment, as the regex finds it (leftmost `git`, options greedy with backtracking).
fn git_call(seg: &str) -> Option<GitCall> {
    let c: Vec<char> = seg.chars().collect();
    let n = c.len();
    // ends[pos]: where (tail start, sub start, sub end) lies when the options' star is entered at pos.
    let mut ends: Vec<Option<(usize, usize, usize)>> = vec![None; n.saturating_add(1)];
    let mut pos = n;
    loop {
        let mut found = None;
        for e in group_ends(&c, pos) {
            if let Some(r) = ends.get(e).copied().flatten() {
                found = Some(r);
                break;
            }
        }
        let found = found.or_else(|| tail(&c, pos).map(|(s, e)| (pos, s, e)));
        if let Some(slot) = ends.get_mut(pos) {
            *slot = found;
        }
        if pos == 0 {
            break;
        }
        pos = pos.saturating_sub(1);
    }
    let text = |a: usize, b: usize| c.get(a..b).unwrap_or(&[]).iter().collect::<String>();
    let mut k = 0usize;
    while k.saturating_add(3) <= n {
        let is_git = c.get(k..k.saturating_add(3)) == Some(&['g', 'i', 't'][..]);
        let open = k == 0 || !c.get(k.saturating_sub(1)).copied().is_some_and(is_word);
        let after = k.saturating_add(3);
        let close = !c.get(after).copied().is_some_and(is_word);
        if is_git
            && open
            && close
            && let Some((t, s, e)) = ends.get(after).copied().flatten()
        {
            return Some(GitCall {
                gopts: text(after, t),
                sub: text(s, e),
                rest: text(e, n),
            });
        }
        k = k.saturating_add(1);
    }
    None
}

/// The flags of `git checkout` and `git switch` that make a branch.
const CREATE: [&str; 5] = ["-b", "-c", "--create", "--force-create", "--orphan"];
/// The flags of `git branch` that move, copy or delete one.
const MOVING: [&str; 8] = [
    "-f", "--force", "-m", "-c", "-d", "--delete", "--move", "--copy",
];
/// The flags of `git branch` that only list.
const LISTING: [&str; 12] = [
    "-l",
    "--list",
    "-a",
    "--all",
    "-r",
    "--remotes",
    "--contains",
    "--merged",
    "--no-merged",
    "--show-current",
    "-v",
    "-vv",
];

/// The git subcommands that move the branch a checkout is on.
const MOVES: [&str; 8] = [
    "commit",
    "merge",
    "reset",
    "rebase",
    "cherry-pick",
    "revert",
    "pull",
    "am",
];

/// `shellGate()`: `Some(why)` when the command moves the landing branch other than through kit-unit land.
pub fn shell_gate(root: &Path, cwd0: PathBuf, command: &str) -> Option<String> {
    if !super::text::says_git(command) {
        return None;
    }
    let landing = kit(root).landing;
    let l = landing.to_lowercase();
    let ref_l = format!("refs/heads/{l}");
    let mut cwd = cwd0;
    let mut assumed: Vec<(String, String)> = Vec::new();
    let top_at = |gopts: &str, c: &Path| -> String {
        let dir = dash_c(gopts).map_or_else(|| c.to_path_buf(), |g| abs_of(g, c));
        git_try(&dir, &["rev-parse", "--show-toplevel"])
            .map(|t| js::trim(&t).to_owned())
            .unwrap_or_default()
    };
    let refuse = |what: String| {
        format!(
            "unit gate (U4): {what}; the landing branch {landing} moves only through kit-unit land (RUST-RUN.md section 4)."
        )
    };
    let assume = |assumed: &mut Vec<(String, String)>, t: &str, name: &str| {
        let key = low(t);
        match assumed.iter_mut().find(|(k, _)| *k == key) {
            Some(slot) => slot.1 = name.to_owned(),
            None => assumed.push((key, name.to_owned())),
        }
    };
    let text = command.replace('\\', "/");
    for seg0 in segments(&text) {
        let seg = js::trim(seg0);
        if let Some(dir) = cd_target(seg) {
            cwd = abs_of(dir, &cwd);
            continue;
        }
        let Some(call) = git_call(seg) else { continue };
        let sub = call.sub.as_str();
        let words: Vec<String> = call
            .rest
            .replace(['"', '\''], " ")
            .split(js::is_space)
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect();
        let lw: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
        let non_opt: Vec<&String> = lw.iter().filter(|w| !w.starts_with('-')).collect();
        let has = |set: &[&str]| lw.iter().any(|w| set.contains(&w.as_str()));
        match sub {
            "checkout" | "switch" => {
                let fi = lw.iter().position(|w| CREATE.contains(&w.as_str()));
                let forced = words
                    .iter()
                    .any(|w| w == "-B" || w == "-C" || w == "--force-create");
                if let Some(fi) = fi {
                    let name = lw.get(fi.saturating_add(1)).cloned().unwrap_or_default();
                    if forced && name == l {
                        let flag = words.get(fi).cloned().unwrap_or_default();
                        return Some(refuse(format!(
                            "git {sub} {flag} {landing} resets the landing branch"
                        )));
                    }
                    let t = top_at(&call.gopts, &cwd);
                    if !t.is_empty() {
                        assume(&mut assumed, &t, &name);
                    }
                } else if !lw.iter().any(|w| w == "--") && non_opt.len() == 1 {
                    let t = top_at(&call.gopts, &cwd);
                    if !t.is_empty()
                        && let Some(name) = non_opt.first()
                    {
                        assume(&mut assumed, &t, name);
                    }
                }
            }
            "branch" => {
                let moving = has(&MOVING);
                let listing = has(&LISTING) && !moving;
                if non_opt.iter().any(|w| **w == l)
                    && !listing
                    && (moving || non_opt.first().is_some_and(|w| **w == l))
                {
                    let all = super::text::cut(&words.join(" "), 60);
                    return Some(refuse(format!(
                        "git branch {all} changes the landing branch"
                    )));
                }
            }
            "update-ref" => {
                if non_opt.iter().any(|w| **w == ref_l || **w == l) {
                    return Some(refuse(format!("git update-ref moves {landing}")));
                }
            }
            "push" | "fetch" => {
                let into = non_opt.iter().any(|w| {
                    w.rfind(':')
                        .and_then(|k| w.get(k.saturating_add(1)..))
                        .is_some_and(|dst| dst == l || dst == ref_l)
                });
                if into {
                    return Some(refuse(format!("git {sub} into {landing}")));
                }
            }
            _ if MOVES.contains(&sub) => {
                if lw.iter().any(|w| w == "--abort" || w == "--quit") {
                    continue;
                }
                let t = top_at(&call.gopts, &cwd);
                if t.is_empty() {
                    continue;
                }
                let key = low(&t);
                let branch = assumed.iter().find(|(k, _)| *k == key).map_or_else(
                    || {
                        git_try(Path::new(&t), &["symbolic-ref", "--short", "-q", "HEAD"])
                            .map(|b| js::trim(&b).to_lowercase())
                            .unwrap_or_default()
                    },
                    |(_, b)| b.clone(),
                );
                if branch == l {
                    return Some(refuse(format!("git {sub} in {key}, which is on {landing}")));
                }
            }
            _ => {}
        }
    }
    None
}
