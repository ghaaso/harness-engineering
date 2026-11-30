//! The regular expressions of the rule family as plain matchers over characters (FM-26: std only). Each keeps its
//! JavaScript pattern's leftmost-first, greedy result; the pattern is quoted above its matcher. Positions are indices
//! into a `[char]`; JavaScript's `\s` is [`js::is_space`] (every white space is one UTF-16 unit, so a `char` index
//! walks it as JavaScript does), `\w` and `\b` are ASCII, and `/i` folds ASCII letters only (no `u` flag).

use crate::shared::js;

/// `\w`.
pub(super) fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// A JavaScript line terminator (what `.` does not match and `^` with `m` follows).
pub(super) fn is_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// The characters of a text.
pub(super) fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

/// The text of `c[from..to]`.
pub(super) fn text(c: &[char], from: usize, to: usize) -> String {
    c.get(from..to)
        .map(|s| s.iter().collect())
        .unwrap_or_default()
}

/// `i + n`, saturating.
pub(super) fn add(i: usize, n: usize) -> usize {
    i.saturating_add(n)
}

/// `\b` before position `i` where `c[i]` is a word character: the character before is not one.
pub(super) fn boundary_before(c: &[char], i: usize) -> bool {
    i.checked_sub(1)
        .and_then(|j| c.get(j))
        .is_none_or(|&p| !is_word(p))
}

/// `\b` after a word character ending at `i`: `c[i]` is not one (or the text ends).
pub(super) fn boundary_at(c: &[char], i: usize) -> bool {
    c.get(i).is_none_or(|&x| !is_word(x))
}

/// `lit` at `c[i..]`; `ci` folds ASCII case.
pub(super) fn starts(c: &[char], i: usize, lit: &str, ci: bool) -> bool {
    let Some(rest) = c.get(i..) else {
        return false;
    };
    let mut it = rest.iter();
    lit.chars().all(|l| {
        it.next().is_some_and(|&x| {
            if ci {
                x.eq_ignore_ascii_case(&l)
            } else {
                x == l
            }
        })
    })
}

/// The position after `lit` at `c[i..]`, if it is there.
pub(super) fn after(c: &[char], i: usize, lit: &str, ci: bool) -> Option<usize> {
    starts(c, i, lit, ci).then(|| add(i, lit.chars().count()))
}

/// The first position at or after `i` whose character is not `f`.
pub(super) fn skip(c: &[char], i: usize, f: impl Fn(char) -> bool) -> usize {
    let mut j = i;
    while c.get(j).is_some_and(|&x| f(x)) {
        j = add(j, 1);
    }
    j
}

/// The positions `^` matches with the `m` flag: 0 and every position after a line terminator.
pub(super) fn line_start(c: &[char], i: usize) -> bool {
    i == 0
        || i.checked_sub(1)
            .and_then(|j| c.get(j))
            .is_some_and(|&p| is_terminator(p))
}

/// The first position at or after `from` where `lit` starts.
pub(super) fn find(c: &[char], from: usize, lit: &str) -> Option<usize> {
    (from..c.len()).find(|&i| starts(c, i, lit, false))
}

/// `s.replace(/\s+/g, ' ')`.
pub(super) fn squeeze(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_space = false;
    for ch in s.chars() {
        if js::is_space(ch) {
            if !in_space {
                out.push(' ');
            }
            in_space = true;
        } else {
            out.push(ch);
            in_space = false;
        }
    }
    out
}

/// `s.slice(0, n)` in UTF-16 units (a cut pair becomes U+FFFD, as Node writes a lone surrogate).
pub(super) fn cut16(s: &str, n: usize) -> String {
    let mut u = js::utf16(s);
    u.truncate(n);
    String::from_utf16_lossy(&u)
}

/// The JavaScript's `oneLine(s, n)`: white space runs as one space, trimmed, cut to `n` units with `…`.
pub(super) fn one_line(s: &str, n: usize) -> String {
    let t = squeeze(s);
    let t = js::trim(&t);
    if js::len(t) > n {
        format!("{}…", cut16(t, n.saturating_sub(1)))
    } else {
        t.to_owned()
    }
}

/// The JavaScript's `low(s)`: backslashes as slashes, lower case.
pub(super) fn low(s: &str) -> String {
    s.replace('\\', "/").to_lowercase()
}

/// `s.trimStart()`.
pub(super) fn trim_start(s: &str) -> &str {
    s.trim_start_matches(js::is_space)
}

/// `/round9[\\/]+(?:rust|migration)(?![\w-])/i`, `/\bC:[\\/]+rust-work\b/i`, and `/\bstep\s+[0-3]\.[0-6]\b/i`
/// with `/\b(?:rust|migration)\b/i`: the JavaScript's `isMigrationText`.
pub(super) fn is_migration_text(s: &str) -> bool {
    let c = chars(s);
    let slash = |x: char| x == '\\' || x == '/';
    let round9 = (0..c.len()).any(|i| {
        after(&c, i, "round9", true).is_some_and(|j| {
            let k = skip(&c, j, slash);
            k > j
                && ["rust", "migration"].iter().any(|w| {
                    after(&c, k, w, true)
                        .is_some_and(|e| c.get(e).is_none_or(|&x| !is_word(x) && x != '-'))
                })
        })
    });
    if round9 {
        return true;
    }
    let work = (0..c.len()).any(|i| {
        boundary_before(&c, i)
            && after(&c, i, "c:", true).is_some_and(|j| {
                let k = skip(&c, j, slash);
                k > j && after(&c, k, "rust-work", true).is_some_and(|e| boundary_at(&c, e))
            })
    });
    if work {
        return true;
    }
    let step = (0..c.len()).any(|i| {
        step_at(&c, i)
            .is_some_and(|(d1, d2, _)| ('0'..='3').contains(&d1) && ('0'..='6').contains(&d2))
    });
    step && (0..c.len()).any(|i| {
        boundary_before(&c, i)
            && ["rust", "migration"]
                .iter()
                .any(|w| after(&c, i, w, true).is_some_and(|e| boundary_at(&c, e)))
    })
}

/// `\bstep\s+(\d)\.(\d)\b` (`/i`) at position `i`: the two digits and the end.
fn step_at(c: &[char], i: usize) -> Option<(char, char, usize)> {
    if !boundary_before(c, i) {
        return None;
    }
    let j = after(c, i, "step", true)?;
    let k = skip(c, j, js::is_space);
    if k == j {
        return None;
    }
    let d1 = c.get(k).copied().filter(char::is_ascii_digit)?;
    let k = after(c, add(k, 1), ".", false)?;
    let d2 = c.get(k).copied().filter(char::is_ascii_digit)?;
    let e = add(k, 1);
    boundary_at(c, e).then_some((d1, d2, e))
}

/// `s.match(/\bstep\s+(\d\.\d)\b/i)[1]`: the first step a text names.
pub(super) fn step_of(s: &str) -> Option<String> {
    let c = chars(s);
    (0..c.len()).find_map(|i| step_at(&c, i).map(|(a, b, _)| format!("{a}.{b}")))
}

/// `/^\s*([a-z][a-z-]*)\s*:/i`, lower case: the JavaScript's `kindOf`.
pub(super) fn kind_of(s: &str) -> String {
    let c = chars(s);
    let i = skip(&c, 0, js::is_space);
    if !c.get(i).is_some_and(char::is_ascii_alphabetic) {
        return String::new();
    }
    let e = skip(&c, i, |x| x.is_ascii_alphabetic() || x == '-');
    let k = skip(&c, e, js::is_space);
    if c.get(k) == Some(&':') {
        text(&c, i, e).to_ascii_lowercase()
    } else {
        String::new()
    }
}

/// `/\bNAME\b/i` for a name that starts and ends with word characters (`SRS.md`).
pub(super) fn has_word(s: &str, name: &str) -> bool {
    let c = chars(s);
    (0..c.len()).any(|i| {
        boundary_before(&c, i) && after(&c, i, name, true).is_some_and(|e| boundary_at(&c, e))
    })
}

/// `lit` anywhere, ASCII case folded (a `/lit/i` without special characters).
pub(super) fn has_ci(s: &str, lit: &str) -> bool {
    let c = chars(s);
    (0..c.len()).any(|i| starts(&c, i, lit, true))
}

/// `/round9[\\/]+rust\b|rust-work/i`: a start pointed at the Rust workspace.
pub(super) fn names_workspace(s: &str) -> bool {
    let c = chars(s);
    has_ci(s, "rust-work")
        || (0..c.len()).any(|i| {
            after(&c, i, "round9", true).is_some_and(|j| {
                let k = skip(&c, j, |x| x == '\\' || x == '/');
                k > j && after(&c, k, "rust", true).is_some_and(|e| boundary_at(&c, e))
            })
        })
}

/// `[...s.matchAll(/[A-Za-z0-9_.:~\\/-]+\.md\b/g)]`: the paths ending in `.md` a text names, in order.
pub(super) fn md_paths(s: &str) -> Vec<String> {
    let c = chars(s);
    let in_class = |x: char| x.is_ascii_alphanumeric() || "_.:~\\/-".contains(x);
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < c.len() {
        if !c.get(pos).is_some_and(|&x| in_class(x)) {
            pos = add(pos, 1);
            continue;
        }
        let e = skip(&c, pos, in_class);
        // The greedy run backs off to its last `.md` that has a character before it and no word character after.
        let end = (add(pos, 1)..e)
            .rev()
            .find(|&i| starts(&c, i, ".md", false) && add(i, 3) <= e && boundary_at(&c, add(i, 3)))
            .map(|i| add(i, 3));
        match end {
            Some(end) => {
                out.push(text(&c, pos, end));
                pos = end;
            }
            None => pos = e,
        }
    }
    out
}

/// `/[\\/]briefs?[\\/]|brief[^\\/]*\.md$/i` on a path that ends in `.md`: a brief.
pub(super) fn is_brief_path(p: &str) -> bool {
    let l = p.to_ascii_lowercase().replace('\\', "/");
    if l.contains("/brief/") || l.contains("/briefs/") {
        return true;
    }
    let name = l.rsplit('/').next().unwrap_or_default();
    name.strip_suffix(".md")
        .is_some_and(|stem| stem.contains("brief"))
}

/// `/\|\s*calls\s+\d+\s*\|\s*tokens\s+[\d.]+\s*[MK]/i`: the checks builder's tokens line (`checksDone`).
pub(super) fn has_tokens_line(s: &str) -> bool {
    let c = chars(s);
    let digits = |x: char| x.is_ascii_digit();
    (0..c.len()).any(|i| {
        let line = || -> Option<()> {
            let j = after(&c, i, "|", false)?;
            let j = after(&c, skip(&c, j, js::is_space), "calls", true)?;
            let k = skip(&c, j, js::is_space);
            if k == j {
                return None;
            }
            let d = skip(&c, k, digits);
            if d == k {
                return None;
            }
            let j = after(&c, skip(&c, d, js::is_space), "|", false)?;
            let j = after(&c, skip(&c, j, js::is_space), "tokens", true)?;
            let k = skip(&c, j, js::is_space);
            if k == j {
                return None;
            }
            let d = skip(&c, k, |x| x.is_ascii_digit() || x == '.');
            if d == k {
                return None;
            }
            let m = skip(&c, d, js::is_space);
            c.get(m)
                .is_some_and(|x| matches!(x, 'M' | 'm' | 'K' | 'k'))
                .then_some(())
        };
        line().is_some()
    })
}

/// The check ids of a text in order: `\bC-\d{3}\b` (with `c`) and `\bFM-\d{2}\.[a-z][a-z0-9]*\b` (with `fm`).
pub(super) fn check_ids(s: &str, c_ids: bool, fm_ids: bool) -> Vec<String> {
    let c = chars(s);
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let end = boundary_before(&c, i)
            .then(|| {
                let cid = || {
                    let j = after(&c, i, "C-", false)?;
                    let e = skip(&c, j, |x| x.is_ascii_digit());
                    (e.checked_sub(j) == Some(3) && boundary_at(&c, e)).then_some(e)
                };
                let fid = || {
                    let j = after(&c, i, "FM-", false)?;
                    let d = skip(&c, j, |x| x.is_ascii_digit());
                    if d.checked_sub(j) != Some(2) {
                        return None;
                    }
                    let k = after(&c, d, ".", false)?;
                    if !c.get(k).is_some_and(char::is_ascii_lowercase) {
                        return None;
                    }
                    let e = skip(&c, add(k, 1), |x| {
                        x.is_ascii_lowercase() || x.is_ascii_digit()
                    });
                    boundary_at(&c, e).then_some(e)
                };
                (if c_ids { cid() } else { None }).or_else(|| if fm_ids { fid() } else { None })
            })
            .flatten();
        match end {
            Some(e) => {
                out.push(text(&c, i, e));
                i = e;
            }
            None => i = add(i, 1),
        }
    }
    out
}

/// `/\bcargo\s+(?:\+\S+\s+)?(check|build|clippy|test)\b/i`: the cargo subcommand a command runs, lower case.
pub(super) fn cargo_sub(s: &str) -> Option<String> {
    let c = chars(s);
    (0..c.len()).find_map(|i| {
        if !boundary_before(&c, i) {
            return None;
        }
        let j = after(&c, i, "cargo", true)?;
        let mut k = skip(&c, j, js::is_space);
        if k == j {
            return None;
        }
        if c.get(k) == Some(&'+') {
            let n = skip(&c, add(k, 1), |x| !js::is_space(x));
            let w = skip(&c, n, js::is_space);
            if n == add(k, 1) || w == n {
                return None;
            }
            k = w;
        }
        ["check", "build", "clippy", "test"]
            .iter()
            .find(|w| after(&c, k, w, true).is_some_and(|e| boundary_at(&c, e)))
            .map(|w| (*w).to_owned())
    })
}

/// `(out.match(/^\s*(?:\S+:\d+:\d+:\s+)?error(?:\[E\d{4}\])?:/gm) || []).length`: the error lines of cargo output.
pub(super) fn error_count(s: &str) -> u64 {
    let c = chars(s);
    let mut n: u64 = 0;
    let mut i = 0;
    while i < c.len() {
        if line_start(&c, i)
            && let Some(e) = error_at(&c, i)
        {
            n = n.saturating_add(1);
            i = e;
            continue;
        }
        i = add(i, 1);
    }
    n
}

/// One match of the error pattern at `i` (a line start): its end.
fn error_at(c: &[char], i: usize) -> Option<usize> {
    let s = skip(c, i, js::is_space);
    let tail = |k: usize| -> Option<usize> {
        let k = after(c, k, "error", false)?;
        let k = match after(c, k, "[E", false) {
            Some(d) => {
                let e = skip(c, d, |x| x.is_ascii_digit());
                match (e.checked_sub(d), after(c, e, "]", false)) {
                    (Some(4), Some(close)) => close,
                    _ => k,
                }
            }
            None => k,
        };
        after(c, k, ":", false)
    };
    // The optional `\S+:\d+:\d+:\s+`: the whole run of non-space ends in `:digits:digits:` and white space follows.
    let run = skip(c, s, |x| !js::is_space(x));
    let prefix = || -> Option<usize> {
        let last = run.checked_sub(1)?;
        if c.get(last) != Some(&':') {
            return None;
        }
        let d2 = back_digits(c, last)?;
        let colon = d2.checked_sub(1)?;
        if c.get(colon) != Some(&':') {
            return None;
        }
        let d1 = back_digits(c, colon)?;
        let colon = d1.checked_sub(1)?;
        if c.get(colon) != Some(&':') || colon <= s {
            return None;
        }
        let w = skip(c, run, js::is_space);
        (w > run).then_some(w)
    };
    prefix().and_then(tail).or_else(|| tail(s))
}

/// The start of the run of digits that ends just before `end` (at least one).
fn back_digits(c: &[char], end: usize) -> Option<usize> {
    let mut k = end;
    while let Some(p) = k.checked_sub(1)
        && c.get(p).is_some_and(char::is_ascii_digit)
    {
        k = p;
    }
    (k < end).then_some(k)
}

/// `out.match(/.*(?:LNK\d{4}|linker .link\.exe. not found|os error (?:5|32)\b|failed to link or copy|Access is denied).*/i)[0]`:
/// the first line that shows an environment error, whole.
pub(super) fn env_line(s: &str) -> Option<String> {
    s.split(is_terminator)
        .find(|l| {
            let c = chars(l);
            (0..c.len()).any(|i| env_at(&c, i))
        })
        .map(str::to_owned)
}

/// One of the environment error phrases at `i`.
fn env_at(c: &[char], i: usize) -> bool {
    let lnk = after(c, i, "LNK", true).is_some_and(|j| {
        let e = skip(c, j, |x| x.is_ascii_digit());
        e.checked_sub(j).is_some_and(|n| n >= 4)
    });
    let one = |k: usize| c.get(k).is_some_and(|&x| u32::from(x) < 0x1_0000);
    let linker = after(c, i, "linker ", true)
        .filter(|&j| one(j))
        .and_then(|j| after(c, add(j, 1), "link.exe", true))
        .filter(|&j| one(j))
        .and_then(|j| after(c, add(j, 1), " not found", true))
        .is_some();
    let os = after(c, i, "os error ", true).is_some_and(|j| {
        ["5", "32"]
            .iter()
            .any(|n| after(c, j, n, false).is_some_and(|e| boundary_at(c, e)))
    });
    lnk || linker
        || os
        || starts(c, i, "failed to link or copy", true)
        || starts(c, i, "Access is denied", true)
}
