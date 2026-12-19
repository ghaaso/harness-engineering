//! The gate's regular expressions, matched with std alone (FM-26). Each function names the expression it replaces and
//! keeps what decides its result: without the `u` flag JavaScript's `i` folds ASCII letters only, `\b`, `\w` and `\d`
//! are ASCII, and `\s` is [`js::is_space`]. Where an expression can backtrack, the comment says why the walk below
//! reaches the same answer.

use crate::shared::js;

/// The text as characters, for the walks below.
#[must_use]
pub fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

/// `\w` without the `u` flag.
#[must_use]
pub fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `[\\/]`.
fn is_slash(c: char) -> bool {
    c == '/' || c == '\\'
}

/// `[A-Za-z0-9_.-]`.
fn is_name(c: char) -> bool {
    is_word(c) || c == '.' || c == '-'
}

fn at(s: &[char], i: usize) -> Option<char> {
    s.get(i).copied()
}

/// `lit` at `i`, compared by `eq`.
fn lit_by(s: &[char], i: usize, lit: &str, eq: fn(char, char) -> bool) -> bool {
    let mut k = i;
    for l in lit.chars() {
        match at(s, k) {
            Some(c) if eq(c, l) => {}
            _ => return false,
        }
        k = k.saturating_add(1);
    }
    true
}

/// `lit` at `i`, ASCII letters in either case.
#[must_use]
pub fn lit_ci(s: &[char], i: usize, lit: &str) -> bool {
    lit_by(s, i, lit, |a, b| a.eq_ignore_ascii_case(&b))
}

/// `lit` at `i`, exactly.
#[must_use]
pub fn lit_cs(s: &[char], i: usize, lit: &str) -> bool {
    lit_by(s, i, lit, |a, b| a == b)
}

/// `\b` before a word character at `i`: the start of the text or a character that is not `\w`.
#[must_use]
pub fn word_start(s: &[char], i: usize) -> bool {
    i.checked_sub(1)
        .and_then(|p| at(s, p))
        .is_none_or(|c| !is_word(c))
}

/// `\b` after a word character ending at `e`.
#[must_use]
pub fn word_end(s: &[char], e: usize) -> bool {
    at(s, e).is_none_or(|c| !is_word(c))
}

/// A whole word `lit` (`\blit\b`, ASCII letters in either case) somewhere in the text.
fn has_word(s: &[char], lit: &str) -> bool {
    let n = lit.chars().count();
    (0..s.len()).any(|i| word_start(s, i) && lit_ci(s, i, lit) && word_end(s, i.saturating_add(n)))
}

/// `lit` anywhere, ASCII letters in either case.
fn has_ci(s: &[char], lit: &str) -> bool {
    (0..s.len()).any(|i| lit_ci(s, i, lit))
}

/// The end of the run of characters from `i` that `keep` accepts.
fn run_end(s: &[char], i: usize, keep: impl Fn(char) -> bool) -> usize {
    let mut k = i;
    while at(s, k).is_some_and(&keep) {
        k = k.saturating_add(1);
    }
    k
}

/// The start of a run of at least one slash that ends just before `end`.
fn back_slashes(s: &[char], end: usize) -> Option<usize> {
    let mut k = end;
    while let Some(p) = k.checked_sub(1).filter(|&p| at(s, p).is_some_and(is_slash)) {
        k = p;
    }
    (k < end).then_some(k)
}

/// The start of `lit` (ASCII letters in either case) when it ends just before `end`.
fn back_lit(s: &[char], end: usize, lit: &str) -> Option<usize> {
    let start = end.checked_sub(lit.chars().count())?;
    lit_ci(s, start, lit).then_some(start)
}

/// `HYP_IN_CMD_RE` (`/hypotheses[\\/]+[A-Za-z0-9_.-]*-HYPOTHESIS-[A-Za-z0-9_.-]*?\.md(?![\w.])/i`) somewhere in `s`,
/// the end of `s` counting as a place where `(?![\w.])` holds. After the slashes every character the expression can
/// take is a name character, so a match is a prefix of the run of name characters there; it may end at the run's end
/// or before a `-` (the only name character outside `[\w.]`), after `.md` and after one `-HYPOTHESIS-`.
#[must_use]
pub fn hyp_name_in(s: &[char]) -> bool {
    for i in 0..s.len() {
        if !lit_ci(s, i, "hypotheses") {
            continue;
        }
        let after = i.saturating_add(10);
        let p = run_end(s, after, is_slash);
        if p == after {
            continue;
        }
        let end = run_end(s, p, is_name);
        let Some(h) = (p..end).find(|&k| lit_ci(s, k, "-hypothesis-")) else {
            continue;
        };
        let first = h.saturating_add(15);
        if (first..=end).any(|e| {
            e.checked_sub(3).is_some_and(|d| lit_ci(s, d, ".md"))
                && (e == end || at(s, e) == Some('-'))
        }) {
            return true;
        }
    }
    false
}

/// `isHypothesisPath`: `HYP_PATH_RE`
/// (`/(?:^|[\\/])docs[\\/]+program[\\/]+hypotheses[\\/]+[^\\/]*-HYPOTHESIS-[^\\/]*\.md$/i`) on the path with `\`
/// turned into `/`. The name is the last segment; before it, from the end: slashes, `hypotheses`, slashes,
/// `program`, slashes, `docs`, then the start or a slash.
#[must_use]
pub fn is_hypothesis_path(p: &str) -> bool {
    let s = chars(&p.replace('\\', "/"));
    let n = s.len();
    let Some(md) = n.checked_sub(3).filter(|&d| lit_ci(&s, d, ".md")) else {
        return false;
    };
    let name = s
        .iter()
        .rposition(|&c| c == '/')
        .map_or(0, |k| k.saturating_add(1));
    if !(name..md).any(|k| lit_ci(&s, k, "-hypothesis-") && k.saturating_add(12) <= md) {
        return false;
    }
    let docs = back_slashes(&s, name)
        .and_then(|e| back_lit(&s, e, "hypotheses"))
        .and_then(|e| back_slashes(&s, e))
        .and_then(|e| back_lit(&s, e, "program"))
        .and_then(|e| back_slashes(&s, e))
        .and_then(|e| back_lit(&s, e, "docs"));
    docs.is_some_and(|d| d == 0 || d.checked_sub(1).and_then(|k| at(&s, k)) == Some('/'))
}

/// `\bsed\s+(?:[^|;&\n]*\s)?-i` (or `perl`), the `i` flag on: the word, white space, then a `-i` that follows white
/// space with no `|`, `;`, `&` or line feed between the first run of white space and it.
fn dash_i(s: &[char], word: &str) -> bool {
    let n = word.chars().count();
    (0..s.len()).any(|i| {
        if !(word_start(s, i) && lit_ci(s, i, word)) {
            return false;
        }
        let k = i.saturating_add(n);
        if !at(s, k).is_some_and(js::is_space) {
            return false;
        }
        let m = run_end(s, k, js::is_space);
        (m..s.len()).any(|j| {
            lit_ci(s, j, "-i")
                && j.checked_sub(1)
                    .and_then(|b| at(s, b))
                    .is_some_and(js::is_space)
                && (j == m
                    || s.get(m..j.saturating_sub(1)).is_some_and(|mid| {
                        !mid.iter().any(|c| matches!(c, '|' | ';' | '&' | '\n'))
                    }))
        })
    })
}

/// The write words of `shellWritesHypothesis` (`perl` true) and of check-got's `SHELL_WRITE_RE` (`perl` false, and
/// any `>` counts): `tee`, `sed -i`, `perl -i`, `writeFileSync`, `appendFileSync`, `copyFileSync`, `renameSync`,
/// `Set-Content`, `Add-Content`, `Out-File`, `Copy-Item`, `Move-Item`, and `cp` or `mv` as a command
/// (`(?:^|[\s;&|(])(?:cp|mv)\s`); ASCII letters in either case.
#[must_use]
pub fn write_word(s: &[char], perl: bool) -> bool {
    if !perl && s.contains(&'>') {
        return true;
    }
    if has_word(s, "tee") || dash_i(s, "sed") || (perl && dash_i(s, "perl")) {
        return true;
    }
    if [
        "writefilesync",
        "appendfilesync",
        "copyfilesync",
        "renamesync",
    ]
    .iter()
    .any(|w| has_ci(s, w))
    {
        return true;
    }
    if [
        "set-content",
        "add-content",
        "out-file",
        "copy-item",
        "move-item",
    ]
    .iter()
    .any(|w| has_word(s, w))
    {
        return true;
    }
    (0..s.len()).any(|i| {
        let lead = i
            .checked_sub(1)
            .and_then(|p| at(s, p))
            .is_none_or(|c| js::is_space(c) || matches!(c, ';' | '&' | '|' | '('));
        lead && (lit_ci(s, i, "cp") || lit_ci(s, i, "mv"))
            && at(s, i.saturating_add(2)).is_some_and(js::is_space)
    })
}

/// `shellWritesHypothesis(cmd)`: the command names a hypothesis (`HYP_IN_CMD_RE`) and either redirects into one
/// (`>>?\s*['"]?` and a run of characters outside `\s'"<>|;&` holding the name: every character of the name is in
/// that class, so the name lies inside the run) or holds a write word.
#[must_use]
pub fn shell_writes_hypothesis(cmd: &str) -> bool {
    let s = chars(cmd);
    if !hyp_name_in(&s) {
        return false;
    }
    let redirect = s.iter().enumerate().any(|(p, &c)| {
        if c != '>' {
            return false;
        }
        let mut q = run_end(&s, p.saturating_add(1), js::is_space);
        if matches!(at(&s, q), Some('\'' | '"')) {
            q = q.saturating_add(1);
        }
        let t = run_end(&s, q, |c| {
            !(js::is_space(c) || matches!(c, '\'' | '"' | '<' | '>' | '|' | ';' | '&'))
        });
        s.get(q..t).is_some_and(hyp_name_in)
    });
    redirect || write_word(&s, true)
}

/// `text.split(re)` where `re` is an alternation of the literal `seps`, tried in order at each place.
#[must_use]
pub fn split_on(text: &str, seps: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some(sep) = seps.iter().find(|sep| rest.starts_with(**sep)) {
            out.push(std::mem::take(&mut cur));
            rest = rest.get(sep.len()..).unwrap_or_default();
        } else {
            cur.push(c);
            rest = rest.get(c.len_utf8()..).unwrap_or_default();
        }
    }
    out.push(cur);
    out
}

/// `text.split(/\s+/)`: white space at either end gives an empty first or last word; the empty text is one empty
/// word.
#[must_use]
pub fn split_ws(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut space_from: Option<usize> = None;
    for (i, c) in text.char_indices() {
        if js::is_space(c) {
            space_from.get_or_insert(i);
        } else if let Some(from) = space_from.take() {
            out.push(text.get(start..from).unwrap_or_default());
            start = i;
        }
    }
    match space_from {
        Some(from) => {
            out.push(text.get(start..from).unwrap_or_default());
            out.push("");
        }
        None => out.push(text.get(start..).unwrap_or_default()),
    }
    out
}

/// Removes every match of `<lead>>\s*(?:&<digit>|/dev/null|$null)`, where `lead` is `\s2` and the tail `&1`,
/// `/dev/null` or `$null` with no white space before it (`two` true, catReads), or `\d?` (isPureRead).
fn strip_quiet(s: &[char], two: bool) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    while let Some(c) = at(s, i) {
        let gt = if two {
            (js::is_space(c) && at(s, i.saturating_add(1)) == Some('2'))
                .then(|| i.saturating_add(2))
                .filter(|&g| at(s, g) == Some('>'))
        } else if c.is_ascii_digit() && at(s, i.saturating_add(1)) == Some('>') {
            Some(i.saturating_add(1))
        } else {
            (c == '>').then_some(i)
        };
        let end = gt.and_then(|g| {
            let q = if two {
                g.saturating_add(1)
            } else {
                run_end(s, g.saturating_add(1), js::is_space)
            };
            let amp = if two {
                lit_cs(s, q, "&1")
            } else {
                at(s, q) == Some('&')
                    && at(s, q.saturating_add(1)).is_some_and(|d| d.is_ascii_digit())
            };
            if amp {
                Some(q.saturating_add(2))
            } else if lit_cs(s, q, "/dev/null") {
                Some(q.saturating_add(9))
            } else if lit_cs(s, q, "$null") {
                Some(q.saturating_add(5))
            } else {
                None
            }
        });
        if let Some(e) = end {
            i = e;
        } else {
            out.push(c);
            i = i.saturating_add(1);
        }
    }
    out
}

/// `catReads(cmd, which)`: some segment (split on `&&`, `||`, `;`, line feed), with `\s2>` quieting removed and
/// trimmed, holds no `|` or `>`, starts with `cat`, `get-content`, `gc` or `type`, has no `-TotalCount`, `-Head`,
/// `-Tail`, `-First` or `-Last`, and names the file (`(?:^|[\s'"\\/])<name>['"]?(?:\s|$)`, the `i` flag on).
#[must_use]
pub fn cat_reads(cmd: &str, name: &str) -> bool {
    let n = name.chars().count();
    split_on(cmd, &["&&", "||", ";", "\n"]).iter().any(|seg| {
        let stripped = strip_quiet(&chars(seg), true);
        let t = js::trim(&stripped);
        if t.contains(['|', '>']) {
            return false;
        }
        let first = split_ws(t)
            .first()
            .map(|w| w.to_lowercase())
            .unwrap_or_default();
        if !matches!(first.as_str(), "cat" | "get-content" | "gc" | "type") {
            return false;
        }
        let s = chars(t);
        let cut = (0..s.len()).any(|i| {
            at(&s, i) == Some('-')
                && ["totalcount", "head", "tail", "first", "last"]
                    .iter()
                    .any(|w| {
                        let b = i.saturating_add(1);
                        lit_ci(&s, b, w) && word_end(&s, b.saturating_add(w.len()))
                    })
        });
        if cut {
            return false;
        }
        (0..s.len()).any(|i| {
            let lead = i
                .checked_sub(1)
                .and_then(|p| at(&s, p))
                .is_none_or(|c| js::is_space(c) || matches!(c, '\'' | '"' | '\\' | '/'));
            if !(lead && lit_ci(&s, i, name)) {
                return false;
            }
            let mut e = i.saturating_add(n);
            if matches!(at(&s, e), Some('\'' | '"')) {
                e = e.saturating_add(1);
            }
            at(&s, e).is_none_or(js::is_space)
        })
    })
}

/// First words of a command segment that only read (`READ_WORDS`).
const READ_WORDS: [&str; 59] = [
    "cat",
    "ls",
    "dir",
    "grep",
    "egrep",
    "fgrep",
    "rg",
    "head",
    "tail",
    "wc",
    "find",
    "stat",
    "du",
    "file",
    "less",
    "more",
    "sort",
    "uniq",
    "cut",
    "tr",
    "cd",
    "pwd",
    "test",
    "[",
    "realpath",
    "readlink",
    "dirname",
    "basename",
    "md5sum",
    "sha256sum",
    "sha1sum",
    "diff",
    "cmp",
    "echo",
    "printf",
    "true",
    "type",
    "jq",
    "tree",
    "nl",
    "column",
    "get-content",
    "gc",
    "get-childitem",
    "gci",
    "select-string",
    "sls",
    "test-path",
    "get-item",
    "gi",
    "resolve-path",
    "measure-object",
    "select-object",
    "where-object",
    "sort-object",
    "format-table",
    "format-list",
    "out-string",
    "get-filehash",
];
/// `git` subcommands that only read (`GIT_READ`).
const GIT_READ: [&str; 9] = [
    "log",
    "status",
    "diff",
    "show",
    "ls-files",
    "grep",
    "blame",
    "rev-parse",
    "branch",
];

/// `/^[A-Za-z_][A-Za-z0-9_]*=/`: an assignment before a command.
fn is_assignment(w: &str) -> bool {
    let mut cs = w.chars();
    cs.next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && {
            let rest: String = cs.collect();
            let name_end = rest.find(|c: char| !is_word(c)).unwrap_or(rest.len());
            rest.get(name_end..).is_some_and(|r| r.starts_with('='))
        }
}

/// `isPureRead(cmd)`: no `$(` or backquote, no `>` once quieting redirections are removed, and every segment (split
/// on `&&`, `||`, `;`, `|`, line feed) starts with a reading word, or is `git` with a reading subcommand, and is not
/// `sed -i` or `find` with an action that writes or runs.
#[must_use]
pub fn is_pure_read(cmd: &str) -> bool {
    if cmd.contains("$(") || cmd.contains('`') {
        return false;
    }
    let stripped = strip_quiet(&chars(cmd), false);
    if stripped.contains('>') {
        return false;
    }
    for seg in split_on(&stripped, &["&&", "||", ";", "|", "\n"]) {
        let t = js::trim(&seg).trim_start_matches('(');
        let words: Vec<&str> = split_ws(t)
            .into_iter()
            .filter(|w| !is_assignment(w))
            .collect();
        let Some(first) = words.first().filter(|w| !w.is_empty()) else {
            continue;
        };
        let w = first.to_lowercase();
        if w == "git" {
            let rest = words.get(1..).unwrap_or_default();
            let sub = rest.iter().find(|x| !x.starts_with('-'));
            if !sub.is_some_and(|s| GIT_READ.contains(s)) {
                return false;
            }
            continue;
        }
        let sc = chars(&seg);
        let space_then = |lit: &str| {
            (0..sc.len()).any(|i| {
                at(&sc, i).is_some_and(js::is_space) && lit_cs(&sc, i.saturating_add(1), lit)
            })
        };
        if w == "sed" && space_then("-i") {
            return false;
        }
        if w == "find"
            && ["-delete", "-exec", "-ok", "-fprint"]
                .iter()
                .any(|l| space_then(l))
        {
            return false;
        }
        if !READ_WORDS.contains(&w.as_str()) {
            return false;
        }
    }
    true
}

/// The roots `ROOTS_RE` finds in `s`, lower case, in the order of their first match:
/// `(?:research-tree[\\/]+build|(?:[A-Za-z]:|\/[A-Za-z])?[\\/]+research-runs)[\\/]+(data2|model2)(?![A-Za-z0-9_])`
/// with `gi`. Every match ends at a `data2` or `model2` not followed by a word character, after slashes that follow
/// `research-tree<slashes>build` or `<slashes>research-runs` (the drive part is optional, so it decides nothing); two
/// matches cannot share characters, so `matchAll` finds every such end.
#[must_use]
pub fn roots(text: &str) -> Vec<&'static str> {
    let s = chars(text);
    let mut out: Vec<&'static str> = Vec::new();
    for i in 0..s.len() {
        for name in ["data2", "model2"] {
            if !(lit_ci(&s, i, name) && word_end(&s, i.saturating_add(name.len()))) {
                continue;
            }
            let Some(j) = back_slashes(&s, i) else {
                continue;
            };
            let tree = back_lit(&s, j, "build")
                .and_then(|b| back_slashes(&s, b))
                .and_then(|b| back_lit(&s, b, "research-tree"))
                .is_some();
            let runs = back_lit(&s, j, "research-runs")
                .and_then(|b| back_slashes(&s, b))
                .is_some();
            if (tree || runs) && !out.contains(&name) {
                out.push(name);
            }
        }
    }
    out
}

/// `RENTED_RE` (`/\b(?:ssh|scp|rsync) |runpodctl/`, case as written).
#[must_use]
pub fn rented(text: &str) -> bool {
    let s = chars(text);
    (0..s.len()).any(|i| {
        (word_start(&s, i) && ["ssh ", "scp ", "rsync "].iter().any(|w| lit_cs(&s, i, w)))
            || lit_cs(&s, i, "runpodctl")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hypothesis_paths() {
        assert!(is_hypothesis_path(
            "C:\\r\\docs\\program\\hypotheses\\DATA-HYPOTHESIS-1.md"
        ));
        assert!(is_hypothesis_path(
            "docs//program/hypotheses/x-hypothesis-.MD"
        ));
        assert!(!is_hypothesis_path(
            "xdocs/program/hypotheses/DATA-HYPOTHESIS-1.md"
        ));
        assert!(!is_hypothesis_path(
            "docs/program/hypotheses/DATA-HYPOTHESIS.md"
        ));
    }

    #[test]
    fn names_in_commands() {
        assert!(hyp_name_in(&chars("hypotheses/DATA-HYPOTHESIS-1.md")));
        assert!(hyp_name_in(&chars("hypotheses/DATA-HYPOTHESIS-1.md-x")));
        assert!(!hyp_name_in(&chars("hypotheses/DATA-HYPOTHESIS-1.md.bak")));
        assert!(!hyp_name_in(&chars("hypotheses/DATA-HYPOTHESIS-1.mdx")));
    }

    #[test]
    fn pure_reads() {
        assert!(is_pure_read("grep -n D1 x 2>/dev/null"));
        assert!(is_pure_read("( ls"));
        assert!(!is_pure_read("ls > y"));
        assert!(!is_pure_read("find . -exec rm {} ;"));
        assert!(is_pure_read("A=1 ls x"));
    }

    #[test]
    fn roots_in_order() {
        assert_eq!(
            roots("C:/research-runs/MODEL2 and research-tree\\build//data2"),
            vec!["model2", "data2"]
        );
        assert!(roots("research-tree/build/data22").is_empty());
        assert!(roots("research-runs/data2").is_empty());
    }
}
