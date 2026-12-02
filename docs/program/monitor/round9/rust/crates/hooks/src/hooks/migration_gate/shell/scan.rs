//! The regular expressions of the shell rules, written as plain matchers over characters (FM-26: no regex crate).
//! Each function names the JavaScript pattern it stands for and keeps its leftmost-first, greedy behaviour; `\w`,
//! `\d` and `\b` are ASCII as in JavaScript, `\s` is JavaScript's white space ([`js::is_space`]).

use crate::shared::js;

/// The text as characters (the patterns' classes are ASCII, so a character is as good as a UTF-16 unit here).
pub(super) fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

/// The character at `i`, if any.
pub(super) fn at(c: &[char], i: usize) -> Option<char> {
    c.get(i).copied()
}

/// `i + n` without overflow.
pub(super) fn add(i: usize, n: usize) -> usize {
    i.saturating_add(n)
}

/// The characters `a..b` as text (empty when out of range).
pub(super) fn text(c: &[char], a: usize, b: usize) -> String {
    c.get(a..b).map(|r| r.iter().collect()).unwrap_or_default()
}

/// `\w`.
pub(super) fn is_word(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

/// JavaScript's `\s`.
pub(super) fn is_space(ch: char) -> bool {
    js::is_space(ch)
}

/// A line terminator (what `.` does not match and `^`/`$` with the `m` flag stop at).
pub(super) fn is_line_term(ch: char) -> bool {
    matches!(ch, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn word_at(c: &[char], i: usize) -> bool {
    at(c, i).is_some_and(is_word)
}

/// No word character just before `i` (the left `\b` before a word).
pub(super) fn left_edge(c: &[char], i: usize) -> bool {
    i.checked_sub(1).is_none_or(|p| !word_at(c, p))
}

/// `s` starts at `i`.
pub(super) fn starts(c: &[char], i: usize, s: &str) -> bool {
    let p = chars(s);
    c.get(i..).is_some_and(|r| r.starts_with(&p))
}

/// `s` (lower case ASCII) starts at `i`, ASCII letters compared without case (the `i` flag without `u`).
pub(super) fn starts_ci(c: &[char], i: usize, s: &str) -> bool {
    let p = chars(s);
    c.get(i..).is_some_and(|r| {
        r.len() >= p.len() && r.iter().zip(&p).all(|(a, b)| a.to_ascii_lowercase() == *b)
    })
}

/// `s` starts at `i` and is followed by `\b` (its last character is a word character).
pub(super) fn word_here(c: &[char], i: usize, s: &str) -> bool {
    starts(c, i, s) && !word_at(c, add(i, s.chars().count()))
}

/// The end of the run from `i` of characters for which `f` holds.
pub(super) fn run(c: &[char], i: usize, f: impl Fn(char) -> bool) -> usize {
    let mut j = i;
    while at(c, j).is_some_and(&f) {
        j = add(j, 1);
    }
    j
}

/// The JavaScript's `low`: backslashes to slashes, lower case.
pub(super) fn low(s: &str) -> String {
    s.replace('\\', "/").to_lowercase()
}

/// `\bWORD\b` for a word of word characters: a maximal word run equal to `w`.
pub(super) fn has_word(s: &str, w: &str) -> bool {
    word_runs(&chars(s))
        .iter()
        .any(|&(a, b)| text(&chars(s), a, b) == w)
}

/// The maximal runs of word characters, as `(start, end)`.
pub(super) fn word_runs(c: &[char]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if word_at(c, i) {
            let e = run(c, i, is_word);
            out.push((i, e));
            i = e;
        } else {
            i = add(i, 1);
        }
    }
    out
}

/// The white-space separated tokens from `i` on, as `(start, end)`.
pub(super) fn tokens_from(c: &[char], i: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut j = i;
    loop {
        j = run(c, j, is_space);
        if j >= c.len() {
            return out;
        }
        let e = run(c, j, |ch| !is_space(ch));
        out.push((j, e));
        j = e;
    }
}

/// `s.split(/\r?\n|;|&&|\|\||\|/)`.
pub(super) fn segments(s: &str) -> Vec<String> {
    let c = chars(s);
    let mut out = Vec::new();
    let (mut from, mut i) = (0, 0);
    while i < c.len() {
        let sep = if starts(&c, i, "\r\n") || starts(&c, i, "&&") || starts(&c, i, "||") {
            2
        } else if matches!(at(&c, i), Some('\n' | ';' | '|')) {
            1
        } else {
            0
        };
        if sep == 0 {
            i = add(i, 1);
        } else {
            out.push(text(&c, from, i));
            i = add(i, sep);
            from = i;
        }
    }
    out.push(text(&c, from, c.len()));
    out
}

/// JavaScript's `s.trim().split(/\s+/)`: `[""]` for blank text.
pub(super) fn split_ws(s: &str) -> Vec<String> {
    let c = chars(s);
    let t = tokens_from(&c, 0);
    if t.is_empty() {
        return vec![String::new()];
    }
    t.iter().map(|&(a, b)| text(&c, a, b)).collect()
}

/// The JavaScript's `quoteless`: `s.replace(/"(?:[^"\\]|\\.)*"|'[^']*'/g, '""')`.
pub(super) fn quoteless(s: &str) -> String {
    let c = chars(s);
    let mut out = String::new();
    let mut i = 0;
    while let Some(ch) = at(&c, i) {
        let end = match ch {
            '"' => {
                let mut j = add(i, 1);
                loop {
                    match at(&c, j) {
                        Some('"') => break Some(add(j, 1)),
                        Some('\\') if at(&c, add(j, 1)).is_some_and(|n| !is_line_term(n)) => {
                            j = add(j, 2)
                        }
                        Some('\\') | None => break None,
                        Some(_) => j = add(j, 1),
                    }
                }
            }
            '\'' => {
                let j = run(&c, add(i, 1), |x| x != '\'');
                (j < c.len()).then(|| add(j, 1))
            }
            _ => None,
        };
        match end {
            Some(e) => {
                out.push_str("\"\"");
                i = e;
            }
            None => {
                out.push(ch);
                i = add(i, 1);
            }
        }
    }
    out
}

/// `(?:^|\s)(?:ALTS)(?=\s|$)`: some white-space separated token for which `f` holds.
pub(super) fn any_token(s: &str, f: impl Fn(&str) -> bool) -> bool {
    split_ws(s).iter().any(|t| !t.is_empty() && f(t))
}

/// `-[a-zA-Z]*X[a-zA-Z]*` for the letter `x`.
pub(super) fn dash_letters_with(t: &str, x: char) -> bool {
    t.strip_prefix('-')
        .is_some_and(|r| r.chars().all(|ch| ch.is_ascii_alphabetic()) && r.contains(x))
}

/// `s.replace(/\s-m\s*""|\s-F\s*\S+/g, ' ')`.
pub(super) fn strip_messages(s: &str) -> String {
    let c = chars(s);
    let mut out = String::new();
    let mut i = 0;
    while let Some(ch) = at(&c, i) {
        let mut end = None;
        if is_space(ch) {
            if starts(&c, add(i, 1), "-m") {
                let j = run(&c, add(i, 3), is_space);
                if starts(&c, j, "\"\"") {
                    end = Some(add(j, 2));
                }
            }
            if end.is_none() && starts(&c, add(i, 1), "-F") {
                let j = run(&c, add(i, 3), is_space);
                let e = run(&c, j, |x| !is_space(x));
                if e > j {
                    end = Some(e);
                }
            }
        }
        match end {
            Some(e) => {
                out.push(' ');
                i = e;
            }
            None => {
                out.push(ch);
                i = add(i, 1);
            }
        }
    }
    out
}

/// `/^\w+=/`.
pub(super) fn is_assignment(w: &str) -> bool {
    let c = chars(w);
    let e = run(&c, 0, is_word);
    e > 0 && at(&c, e) == Some('=')
}

/// `/\s-[a-z]*i/` (with `digits`, `/\s-[a-z0-9]*i/`).
pub(super) fn has_i_flag(s: &str, digits: bool) -> bool {
    let c = chars(s);
    (0..c.len()).any(|p| {
        at(&c, p).is_some_and(is_space) && at(&c, add(p, 1)) == Some('-') && {
            let from = add(p, 2);
            let e = run(&c, from, |ch| {
                ch.is_ascii_lowercase() || (digits && ch.is_ascii_digit())
            });
            c.get(from..e).is_some_and(|r| r.contains(&'i'))
        }
    })
}

// ---- namedIn's three name patterns: (?<![\w.-])((?:[\w.:~$-]*\/)*)NAME -------------------------------------------

fn in_prefix(ch: char) -> bool {
    is_word(ch) || matches!(ch, '.' | ':' | '~' | '$' | '-' | '/')
}

/// Every match of `(?<![\w.-])((?:[\w.:~$-]*\/)*)NAME` in `matchAll` order, as `(prefix, name)`, where `ends[q]` is
/// the end of NAME when it matches at `q`. The prefix is greedy: of the names a start can reach, the last one.
pub(super) fn prefixed(c: &[char], ends: &[Option<usize>]) -> Vec<(String, String)> {
    let n = c.len();
    let end_at = |q: usize| ends.get(q).copied().flatten();
    // lastq[i]: the last q after a '/' at or after i, in i's run, where NAME matches.
    let mut lastq: Vec<Option<usize>> = vec![None; add(n, 1)];
    for i in (0..n).rev() {
        if !at(c, i).is_some_and(in_prefix) {
            continue;
        }
        let next = add(i, 1);
        let later = if at(c, next).is_some_and(in_prefix) {
            lastq.get(next).copied().flatten()
        } else {
            None
        };
        let here = (at(c, i) == Some('/') && end_at(next).is_some()).then_some(next);
        if let Some(slot) = lastq.get_mut(i) {
            *slot = later.or(here);
        }
    }
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < n {
        let next = (pos..n).find_map(|s| {
            let free = s
                .checked_sub(1)
                .and_then(|p| at(c, p))
                .is_none_or(|ch| !(is_word(ch) || ch == '.' || ch == '-'));
            let q = lastq
                .get(s)
                .copied()
                .flatten()
                .or_else(|| end_at(s).map(|_| s));
            q.filter(|_| free)
                .and_then(|q| end_at(q).map(|e| (s, q, e)))
        });
        let Some((s, q, e)) = next else { break };
        out.push((text(c, s, q), text(c, q, e)));
        pos = e;
    }
    out
}

/// `ends` for `(srs|checks|failure-modes|skills)\.md\b`.
pub(super) fn md_ends(c: &[char]) -> Vec<Option<usize>> {
    (0..=c.len())
        .map(|q| {
            ["srs.md", "checks.md", "failure-modes.md", "skills.md"]
                .iter()
                .find(|nm| word_here(c, q, nm))
                .map(|nm| add(q, nm.len()))
        })
        .collect()
}

/// `ends` for `baseline\.json\b`.
pub(super) fn baseline_ends(c: &[char]) -> Vec<Option<usize>> {
    (0..=c.len())
        .map(|q| word_here(c, q, "baseline.json").then(|| add(q, 13)))
        .collect()
}

/// `ends` for `[\w.-]+\.mjs\b` (the greedy `[\w.-]+` takes the last `.mjs` of its run).
pub(super) fn mjs_ends(c: &[char]) -> Vec<Option<usize>> {
    let n = c.len();
    let cls = |ch: char| is_word(ch) || ch == '.' || ch == '-';
    // mk[i]: the last k >= i in i's [\w.-] run with `.mjs\b` at k.
    let mut mk: Vec<Option<usize>> = vec![None; add(n, 1)];
    for i in (0..n).rev() {
        if !at(c, i).is_some_and(cls) {
            continue;
        }
        let later = mk.get(add(i, 1)).copied().flatten();
        let here = word_here(c, i, ".mjs").then_some(i);
        if let Some(slot) = mk.get_mut(i) {
            *slot = later.or(here);
        }
    }
    (0..=n)
        .map(|q| {
            if !at(c, q).is_some_and(cls) {
                return None;
            }
            mk.get(add(q, 1)).copied().flatten().map(|k| add(k, 4))
        })
        .collect()
}

/// The first match of `\.claude\/hooks\/[\w.-]*|\.claude\/settings(?:\.local)?\.json|tools\/git-hooks\/[\w.-]*|
/// tools\/check-commit\.mjs|\.claude\/logs\/migration-gate[\w./-]*`.
pub(super) fn harness_name(c: &[char]) -> Option<String> {
    let tail = |ch: char| is_word(ch) || ch == '.' || ch == '-';
    for i in 0..c.len() {
        if starts(c, i, ".claude/hooks/") {
            return Some(text(c, i, run(c, add(i, 14), tail)));
        }
        if starts(c, i, ".claude/settings") {
            let j = add(i, 16);
            if starts(c, j, ".local.json") {
                return Some(text(c, i, add(j, 11)));
            }
            if starts(c, j, ".json") {
                return Some(text(c, i, add(j, 5)));
            }
        }
        if starts(c, i, "tools/git-hooks/") {
            return Some(text(c, i, run(c, add(i, 16), tail)));
        }
        if starts(c, i, "tools/check-commit.mjs") {
            return Some(text(c, i, add(i, 22)));
        }
        if starts(c, i, ".claude/logs/migration-gate") {
            return Some(text(c, i, run(c, add(i, 27), |ch| tail(ch) || ch == '/')));
        }
    }
    None
}

// ---- FM05 and CARGO -------------------------------------------------------------------------------------------------

/// `\bcargo\s+(?:\+\S+\s+)?(SUBS)\b`, case-insensitive (on text already lower-cased in ASCII).
pub(super) fn cargo_sub(c: &[char], subs: &[&str]) -> bool {
    cargo_word(c, subs).is_some()
}

/// The group of `\bcargo\s+(?:\+\S+\s+)?(SUBS)\b` in its first match: the leftmost place, and there the first of
/// `subs` that matches (on text already lower-cased in ASCII).
pub(super) fn cargo_word<'a>(c: &[char], subs: &[&'a str]) -> Option<&'a str> {
    (0..c.len()).find_map(|i| {
        if !(starts(c, i, "cargo") && left_edge(c, i)) {
            return None;
        }
        let j = add(i, 5);
        let p = run(c, j, is_space);
        if p == j {
            return None;
        }
        let p = if at(c, p) == Some('+') {
            let e = run(c, add(p, 1), |ch| !is_space(ch));
            let q = run(c, e, is_space);
            if e == add(p, 1) || q == e {
                return None;
            }
            q
        } else {
            p
        };
        subs.iter().find(|s| word_here(c, p, s)).copied()
    })
}

/// A white-space character at or after `from`, before the first of `\n ; & |` (a `\n` itself counts as the space),
/// followed by what `f` accepts: `[^\n;&|]*\sX`.
fn tail_has(c: &[char], from: usize, f: impl Fn(usize) -> bool) -> bool {
    let mut k = from;
    while let Some(ch) = at(c, k) {
        if is_space(ch) && f(add(k, 1)) {
            return true;
        }
        if matches!(ch, '\n' | ';' | '&' | '|') {
            return false;
        }
        k = add(k, 1);
    }
    false
}

fn fm05_sub(c: &[char], a: usize) -> bool {
    if word_here(c, a, "stash") || word_here(c, a, "clean") {
        return true;
    }
    if word_here(c, a, "reset") {
        return tail_has(c, add(a, 5), |p| word_here(c, p, "--hard"));
    }
    if word_here(c, a, "checkout") {
        return tail_has(c, add(a, 8), |p| {
            starts(c, p, "--") && at(c, add(p, 2)).is_none_or(is_space)
        });
    }
    if word_here(c, a, "restore") {
        return tail_has(c, add(a, 7), |p| {
            at(c, p) == Some('.') && at(c, add(p, 1)).is_none_or(|ch| is_space(ch) || ch == '/')
        });
    }
    false
}

/// The JavaScript's `FM05` pattern (case-insensitive).
pub(super) fn fm05(cmd: &str) -> bool {
    let c: Vec<char> = cmd.chars().map(|ch| ch.to_ascii_lowercase()).collect();
    cargo_sub(&c, &["clean"]) || (0..c.len()).any(|i| fm05_git_at(&c, i))
}

fn fm05_git_at(c: &[char], i: usize) -> bool {
    if !(starts(c, i, "git") && left_edge(c, i) && at(c, add(i, 3)).is_some_and(is_space)) {
        return false;
    }
    let toks = tokens_from(c, add(i, 3));
    let mut reach = vec![false; add(toks.len(), 2)];
    if let Some(r) = reach.get_mut(0) {
        *r = true;
    }
    for (t, &(a, b)) in toks.iter().enumerate() {
        if !reach.get(t).copied().unwrap_or(false) {
            continue;
        }
        if fm05_sub(c, a) {
            return true;
        }
        let tok = text(c, a, b);
        let two =
            matches!(tok.as_str(), "-c" | "--git-dir" | "--work-tree") && add(t, 1) < toks.len();
        let one = matches!(tok.as_str(), "--no-pager" | "-p" | "--paginate")
            || tok
                .strip_prefix("--git-dir=")
                .is_some_and(|r| !r.is_empty())
            || tok
                .strip_prefix("--work-tree=")
                .is_some_and(|r| !r.is_empty());
        for (ok, step) in [(two, 2), (one, 1)] {
            if ok && let Some(r) = reach.get_mut(add(t, step)) {
                *r = true;
            }
        }
    }
    false
}

/// What `/\bgit\b((?:\s+(?:-[cC]\s+\S+|--[\w-]+(?:=\S+)?|-[a-zA-Z]))*)\s+(SUBS)\b(.*)$/` captures: the global
/// options, the subcommand and the rest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct GitCall {
    /// The options between `git` and the subcommand (`m[1]`).
    pub glob: String,
    /// The subcommand (`m[2]`).
    pub sub: String,
    /// The rest of the text (`m[3]`).
    pub rest: String,
}

fn long_option(t: &str) -> bool {
    let Some(r) = t.strip_prefix("--") else {
        return false;
    };
    let (name, value) = match r.split_once('=') {
        Some((n, v)) => (n, Some(v)),
        None => (r, None),
    };
    !name.is_empty()
        && name.chars().all(|ch| is_word(ch) || ch == '-')
        && value.is_none_or(|v| !v.is_empty())
}

/// The first `git` call of `c` (one segment) whose subcommand is one of `subs`, as the regex's first path finds it.
pub(super) fn git_call(c: &[char], subs: &[&str]) -> Option<GitCall> {
    for i in 0..c.len() {
        let g = add(i, 3);
        if !(starts(c, i, "git") && left_edge(c, i) && at(c, g).is_some_and(is_space)) {
            continue;
        }
        let toks = tokens_from(c, g);
        // res[t]: the token the subcommand is found at, trying `-c X` first, then one-token options, then t itself.
        let mut res: Vec<Option<(usize, usize)>> = vec![None; add(toks.len(), 2)];
        for t in (0..toks.len()).rev() {
            let Some(&(a, b)) = toks.get(t) else { continue };
            let tok = text(c, a, b);
            let two = (tok == "-c" || tok == "-C") && add(t, 1) < toks.len();
            let one = long_option(&tok)
                || (tok.chars().count() == 2
                    && tok.starts_with('-')
                    && tok.chars().nth(1).is_some_and(|x| x.is_ascii_alphabetic()));
            let found = two
                .then(|| res.get(add(t, 2)).copied().flatten())
                .flatten()
                .or_else(|| one.then(|| res.get(add(t, 1)).copied().flatten()).flatten())
                .or_else(|| {
                    subs.iter().find(|s| word_here(c, a, s)).and_then(|s| {
                        let e = add(a, s.len());
                        c.get(e..)
                            .is_some_and(|r| !r.iter().any(|&x| is_line_term(x)))
                            .then_some((t, e))
                    })
                });
            if let Some(slot) = res.get_mut(t) {
                *slot = found;
            }
        }
        if let Some((t, e)) = res.first().copied().flatten() {
            let glob_end = t
                .checked_sub(1)
                .and_then(|p| toks.get(p))
                .map_or(g, |&(_, b)| b);
            let a = toks.get(t).map_or(e, |&(a, _)| a);
            return Some(GitCall {
                glob: text(c, g, glob_end),
                sub: text(c, a, e),
                rest: text(c, e, c.len()),
            });
        }
    }
    None
}

/// `X\s+["']?([^"'\s]+)` after a match of the head at `p` ending at `h`: the captured path, if any.
fn quoted_path(c: &[char], h: usize) -> Option<String> {
    let p = run(c, h, is_space);
    if p == h {
        return None;
    }
    let from = if matches!(at(c, p), Some('"' | '\'')) {
        add(p, 1)
    } else {
        p
    };
    let e = run(c, from, |ch| !(is_space(ch) || ch == '"' || ch == '\''));
    (e > from).then(|| text(c, from, e))
}

/// The JavaScript's `glob.match(/-C\s+["']?([^"'\s]+)/)`: the folder a `git -C` names.
pub(super) fn dash_c_dir(glob: &str) -> Option<String> {
    let c = chars(glob);
    (0..c.len())
        .filter(|&i| starts(&c, i, "-C"))
        .find_map(|i| quoted_path(&c, add(i, 2)))
}

/// `/^(?:cd|pushd|set-location|sl)\s+(?:-\w+\s+)?["']?([^"'\s]+)/i`: the folder a `cd` segment moves to.
pub(super) fn cd_target(seg: &str) -> Option<String> {
    let c = chars(seg);
    let head = ["cd", "pushd", "set-location", "sl"]
        .iter()
        .find(|h| starts_ci(&c, 0, h))?;
    let h = head.len();
    let p = run(&c, h, is_space);
    if p == h {
        return None;
    }
    if at(&c, p) == Some('-') {
        let w = run(&c, add(p, 1), is_word);
        if w > add(p, 1)
            && let Some(found) = quoted_path(&c, w)
        {
            return Some(found);
        }
    }
    quoted_path(&c, h)
}

// ---- owner records ------------------------------------------------------------------------------------------------

/// The ids of `OWNER_LINE` (`line`: `/^[\s>*#/-]*owner:\s*(r57-\d{4})\b/gim`) or `OWNER_CMD`
/// (`/(?:^|[\s"'#(])owner:\s*(r57-\d{4})\b/gim`), lower case.
pub(super) fn owner_ids(s: &str, line: bool) -> Vec<String> {
    let c = chars(s);
    let mut out: Vec<String> = Vec::new();
    for p in (0..c.len()).filter(|&p| starts_ci(&c, p, "owner:")) {
        let placed = if line {
            let mut k = p;
            loop {
                let Some(prev) = k.checked_sub(1) else {
                    break true;
                };
                let ch = at(&c, prev).unwrap_or('x');
                if is_line_term(ch) {
                    break true;
                }
                if !(is_space(ch) || matches!(ch, '>' | '*' | '#' | '/' | '-')) {
                    break false;
                }
                k = prev;
            }
        } else {
            p.checked_sub(1)
                .and_then(|q| at(&c, q))
                .is_none_or(|ch| is_space(ch) || matches!(ch, '"' | '\'' | '#' | '('))
        };
        if !placed {
            continue;
        }
        let q = run(&c, add(p, 6), is_space);
        let d = add(q, 4);
        let digits = run(&c, d, |ch| ch.is_ascii_digit());
        if starts_ci(&c, q, "r57-") && digits >= add(d, 4) && !word_at(&c, add(d, 4)) {
            let id = text(&c, q, add(d, 4)).to_ascii_lowercase();
            if !out.contains(&id) {
                out.push(id);
            }
        }
    }
    out
}

/// `new RegExp('"id"\\s*:\\s*"' + id + '"').test(line)`.
pub(super) fn names_id(line: &str, id: &str) -> bool {
    let c = chars(line);
    (0..c.len()).filter(|&p| starts(&c, p, "\"id\"")).any(|p| {
        let k = run(&c, add(p, 4), is_space);
        at(&c, k) == Some(':') && starts(&c, run(&c, add(k, 1), is_space), &format!("\"{id}\""))
    })
}

/// `/\|\s*calls\s+\d+\s*\|\s*tokens\s+[\d.]+\s*[MK]/i`: the checks builder's tokens line.
pub(super) fn has_tokens_line(s: &str) -> bool {
    let c = chars(s);
    let sp = |c: &[char], i: usize| run(c, i, is_space);
    (0..c.len()).filter(|&i| at(&c, i) == Some('|')).any(|i| {
        let a = sp(&c, add(i, 1));
        if !starts_ci(&c, a, "calls") {
            return false;
        }
        let b = sp(&c, add(a, 5));
        let d = run(&c, b, |ch| ch.is_ascii_digit());
        if b == add(a, 5) || d == b {
            return false;
        }
        let e = sp(&c, d);
        if at(&c, e) != Some('|') {
            return false;
        }
        let f = sp(&c, add(e, 1));
        if !starts_ci(&c, f, "tokens") {
            return false;
        }
        let g = sp(&c, add(f, 6));
        let h = run(&c, g, |ch| ch.is_ascii_digit() || ch == '.');
        if g == add(f, 6) || h == g {
            return false;
        }
        matches!(at(&c, sp(&c, h)), Some('m' | 'M' | 'k' | 'K'))
    })
}
