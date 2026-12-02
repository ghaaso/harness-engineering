//! Which Bash or PowerShell command may run above the hard line. The JavaScript hook decides it with regular
//! expressions; here each is a small matcher over characters (level 3 keeps to std and serde, FM-26), and each
//! function names the pattern it decides. JavaScript's meanings hold throughout: `\s` is [`js::is_space`], `.` is any
//! character but a line terminator, `\b`, `\w` and `\d` are ASCII (no `u` flag), `$` is the end of the text (no `m`
//! flag) and the `i` flag folds ASCII letters only.

use crate::shared::js;
use serde_json::Value;

/// A finder of a here-document or here-string: its start and end.
type Finder = fn(&[char]) -> Option<(usize, usize)>;

/// A matcher at a position: the end of its match there, or `None`.
type At = fn(&[char], usize) -> Option<usize>;

/// `\w`.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// A line terminator: what `.` does not match.
pub(super) fn is_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// JavaScript's `\b` (without the `u` flag) at position `i` of `c`.
pub(super) fn boundary(c: &[char], i: usize) -> bool {
    let before = i
        .checked_sub(1)
        .and_then(|k| c.get(k))
        .is_some_and(|ch| is_word(*ch));
    let after = c.get(i).is_some_and(|ch| is_word(*ch));
    before != after
}

/// `lit` (lower-case ASCII) at position `i` of `c`, ASCII letters in either case.
pub(super) fn ci_at(c: &[char], i: usize, lit: &str) -> bool {
    lit.chars().enumerate().all(|(k, l)| {
        i.checked_add(k)
            .and_then(|p| c.get(p))
            .is_some_and(|ch| ch.to_ascii_lowercase() == l)
    })
}

/// `lit` at position `i` of `c`, exactly.
fn at(c: &[char], i: usize, lit: &[char]) -> bool {
    i.checked_add(lit.len())
        .and_then(|e| c.get(i..e))
        .is_some_and(|s| s == lit)
}

/// `lit` at position `i` of `c`, exactly: the end of the match. A `/` of `lit` stands for `[\\/]` when `either` is set.
fn lit_at(c: &[char], i: usize, lit: &str, either: bool) -> Option<usize> {
    let mut p = i;
    for l in lit.chars() {
        let ch = *c.get(p)?;
        let same = ch == l || (either && l == '/' && ch == '\\');
        if !same {
            return None;
        }
        p = p.checked_add(1)?;
    }
    Some(p)
}

/// The end of the run of white space from `i`.
pub(super) fn skip_space(c: &[char], mut i: usize) -> usize {
    while c.get(i).is_some_and(|ch| js::is_space(*ch)) {
        i = i.saturating_add(1);
    }
    i
}

/// The end of the run of characters that are not white space from `i` (`\S*`).
fn skip_word(c: &[char], mut i: usize) -> usize {
    while c.get(i).is_some_and(|ch| !js::is_space(*ch)) {
        i = i.saturating_add(1);
    }
    i
}

/// `\s+` at `i`: its end. Used only where the pattern goes on with a character that is not white space, so the
/// longest run is the only one that can match.
fn spaces(c: &[char], i: usize) -> Option<usize> {
    let e = skip_space(c, i);
    (e > i).then_some(e)
}

/// `.*$` from `i`: no line terminator from there to the end.
fn dots_to_end(c: &[char], i: usize) -> bool {
    c.get(i..)
        .is_some_and(|r| !r.iter().any(|ch| is_terminator(*ch)))
}

/// `\s.*$` at `i`.
fn space_then_dots(c: &[char], i: usize) -> bool {
    c.get(i).is_some_and(|ch| js::is_space(*ch)) && dots_to_end(c, i.saturating_add(1))
}

/// `(\s.*)?$` at `i`.
fn tail(c: &[char], i: usize) -> bool {
    i == c.len() || space_then_dots(c, i)
}

/// `git(\s+-c\s+\S+)*\s+` from `i`: where the verb starts. Each `\s+` is followed by a character that is not white
/// space and each `\S+` by white space, so there is one way to match.
fn git_verb(c: &[char], i: usize) -> Option<usize> {
    let mut p = spaces(c, lit_at(c, i, "git", false)?)?;
    while at(c, p, &['-', 'c']) {
        let Some(v) = spaces(c, p.saturating_add(2)) else {
            break;
        };
        let e = skip_word(c, v);
        if e == v {
            break;
        }
        let Some(n) = spaces(c, e) else {
            break;
        };
        p = n;
    }
    Some(p)
}

/// `git(\s+-c\s+\S+)*\s+commit\b` anywhere in `c`.
fn has_git_commit(c: &[char]) -> bool {
    (0..c.len()).any(|i| {
        git_verb(c, i)
            .and_then(|p| lit_at(c, p, "commit", false))
            .is_some_and(|e| boundary(c, e))
    })
}

/// `^node\s+("?)(\S*[\\/])?<file>\1`, `<file>` with each `/` standing for `[\\/]`: the end of each way it matches.
fn node_file(c: &[char], file: &str) -> Vec<usize> {
    let mut ends = Vec::new();
    let Some(s) = lit_at(c, 0, "node", false).and_then(|e| spaces(c, e)) else {
        return ends;
    };
    let forms: &[bool] = if c.get(s) == Some(&'"') {
        &[true, false]
    } else {
        &[false]
    };
    for quoted in forms {
        let start = if *quoted { s.saturating_add(1) } else { s };
        for k in start..=skip_word(c, start) {
            let after_dir = k == start
                || k.checked_sub(1)
                    .and_then(|b| c.get(b))
                    .is_some_and(|ch| *ch == '/' || *ch == '\\');
            let Some(e) = lit_at(c, k, file, true).filter(|_| after_dir) else {
                continue;
            };
            if !*quoted {
                ends.push(e);
            } else if c.get(e) == Some(&'"') {
                ends.push(e.saturating_add(1));
            }
        }
    }
    ends
}

/// `^cd(\s+.*)?$`.
fn cd_ok(c: &[char]) -> bool {
    lit_at(c, 0, "cd", false)
        .is_some_and(|e| e == c.len() || spaces(c, e).is_some_and(|s| dots_to_end(c, s)))
}

/// `^git(\s+-c\s+\S+)*\s+(status|add|commit|rev-parse|log)(\s.*)?$`.
fn git_ok(c: &[char]) -> bool {
    git_verb(c, 0).is_some_and(|p| {
        ["status", "add", "commit", "rev-parse", "log"]
            .iter()
            .any(|v| lit_at(c, p, v, false).is_some_and(|e| tail(c, e)))
    })
}

/// `^node\s+("?)(\S*[\\/])?tools[\\/]journal\.mjs\1(\s.*)?$`.
fn journal_ok(c: &[char]) -> bool {
    node_file(c, "tools/journal.mjs")
        .into_iter()
        .any(|e| tail(c, e))
}

/// `^date(\s.*)?$`.
fn date_ok(c: &[char]) -> bool {
    lit_at(c, 0, "date", false).is_some_and(|e| tail(c, e))
}

/// `^node\s+("?)(\S*[\\/])?\.claude[\\/]hooks[\\/]window-ceiling\.mjs\1\s+(--test-off|--show\s.*)$`.
fn ceiling_ok(c: &[char]) -> bool {
    node_file(c, ".claude/hooks/window-ceiling.mjs")
        .into_iter()
        .filter_map(|e| spaces(c, e))
        .any(|p| {
            lit_at(c, p, "--test-off", false) == Some(c.len())
                || lit_at(c, p, "--show", false).is_some_and(|s| space_then_dots(c, s))
        })
}

/// `^(head|tail)(\s+-\S+)*$`.
fn pager_ok(c: &[char]) -> bool {
    let Some(mut p) = lit_at(c, 0, "head", false).or_else(|| lit_at(c, 0, "tail", false)) else {
        return false;
    };
    while p < c.len() {
        let Some(d) = spaces(c, p).filter(|d| c.get(*d) == Some(&'-')) else {
            return false;
        };
        let e = skip_word(c, d.saturating_add(1));
        if e == d.saturating_add(1) {
            return false;
        }
        p = e;
    }
    true
}

/// `SEG_OK`: a segment of a command that may run above the line.
fn segment_ok(c: &[char]) -> bool {
    cd_ok(c) || git_ok(c) || journal_ok(c) || date_ok(c) || ceiling_ok(c) || pager_ok(c)
}

/// `\s\d?>&\d` at `i`.
fn dup_at(c: &[char], i: usize) -> Option<usize> {
    if !c.get(i).is_some_and(|ch| js::is_space(*ch)) {
        return None;
    }
    let mut p = i.saturating_add(1);
    if c.get(p).is_some_and(char::is_ascii_digit) {
        p = p.saturating_add(1);
    }
    let end = p.saturating_add(3);
    (at(c, p, &['>', '&']) && c.get(p.saturating_add(2)).is_some_and(char::is_ascii_digit))
        .then_some(end)
}

/// `\s\d?>\s*(\/dev\/null|\$null|nul)\b`, case-insensitive, at `i`.
fn null_out_at(c: &[char], i: usize) -> Option<usize> {
    if !c.get(i).is_some_and(|ch| js::is_space(*ch)) {
        return None;
    }
    let mut p = i.saturating_add(1);
    if c.get(p).is_some_and(char::is_ascii_digit) {
        p = p.saturating_add(1);
    }
    if c.get(p) != Some(&'>') {
        return None;
    }
    let q = skip_space(c, p.saturating_add(1));
    ["/dev/null", "$null", "nul"]
        .iter()
        .filter(|w| ci_at(c, q, w))
        .map(|w| q.saturating_add(w.len()))
        .find(|e| boundary(c, *e))
}

/// `c.replace(/<pattern>/g, ' ')` for a pattern that never matches the empty text.
fn replace_all(c: &[char], m: At) -> Vec<char> {
    let mut out = Vec::with_capacity(c.len());
    let mut i = 0;
    while let Some(ch) = c.get(i) {
        if let Some(e) = m(c, i).filter(|e| *e > i) {
            out.push(' ');
            i = e;
        } else {
            out.push(*ch);
            i = i.saturating_add(1);
        }
    }
    out
}

/// `\S+$` after optional white space from `b`.
fn last_word(c: &[char], b: usize) -> bool {
    let k = skip_space(c, b);
    k < c.len() && skip_word(c, k) == c.len()
}

/// Where the first match of `\s+<<-?\s*\S+$` starts (it always runs to the end).
fn doc_tail_start(c: &[char]) -> Option<usize> {
    (0..c.len()).find(|p| {
        let a = skip_space(c, *p);
        let b = a.saturating_add(2);
        a > *p
            && at(c, a, &['<', '<'])
            && (last_word(c, b) || (c.get(b) == Some(&'-') && last_word(c, b.saturating_add(1))))
    })
}

/// `\b(stop|checkpoint|hand[- ]?over|LIMIT|wrap up)\b`, case-insensitive, anywhere in `text`.
pub(super) fn has_stop_word(text: &str) -> bool {
    let c: Vec<char> = text.chars().collect();
    (0..c.len()).any(|p| {
        if !boundary(&c, p) {
            return false;
        }
        let mut ends: Vec<usize> = ["stop", "checkpoint", "limit", "wrap up"]
            .iter()
            .filter(|w| ci_at(&c, p, w))
            .map(|w| p.saturating_add(w.len()))
            .collect();
        if ci_at(&c, p, "hand") {
            let h = p.saturating_add(4);
            if ci_at(&c, h, "over") {
                ends.push(h.saturating_add(4));
            }
            let joined = c.get(h).is_some_and(|ch| *ch == '-' || *ch == ' ');
            if joined && ci_at(&c, h.saturating_add(1), "over") {
                ends.push(h.saturating_add(5));
            }
        }
        ends.into_iter().any(|e| boundary(&c, e))
    })
}

/// The here-document pattern `<<-?\s*(['"]?)(\w+)\1[^\n]*\n[\s\S]*?\n\s*\2\s*(\n|$)` at `i`: the end of the match.
fn heredoc_at(c: &[char], i: usize) -> Option<usize> {
    let mut p = i.checked_add(2)?;
    if c.get(p) == Some(&'-') {
        p = p.saturating_add(1);
    }
    p = skip_space(c, p);
    let quote = c.get(p).copied().filter(|q| *q == '\'' || *q == '"');
    if quote.is_some() {
        p = p.saturating_add(1);
    }
    let ws = p;
    let mut we = p;
    while c.get(we).is_some_and(|ch| is_word(*ch)) {
        we = we.saturating_add(1);
    }
    if we == ws {
        return None;
    }
    let newline = c
        .get(we..)?
        .iter()
        .position(|ch| *ch == '\n')
        .and_then(|k| we.checked_add(k))?;
    let shortest = if quote.is_some() {
        we
    } else {
        ws.saturating_add(1)
    };
    let mut wend = we;
    while wend >= shortest {
        if quote.is_none_or(|q| c.get(wend) == Some(&q)) {
            let word = c.get(ws..wend)?;
            let mut k = newline.saturating_add(1);
            while k < c.len() {
                if c.get(k) == Some(&'\n') {
                    let q = skip_space(c, k.saturating_add(1));
                    if at(c, q, word) {
                        let a = q.saturating_add(word.len());
                        let e = skip_space(c, a);
                        if e == c.len() {
                            return Some(e);
                        }
                        if let Some(nl) = (a..e).rev().find(|x| c.get(*x) == Some(&'\n')) {
                            return Some(nl.saturating_add(1));
                        }
                    }
                }
                k = k.saturating_add(1);
            }
        }
        wend = wend.saturating_sub(1);
        if wend == 0 {
            break;
        }
    }
    None
}

/// The first here-document of `c`: start and end.
fn find_heredoc(c: &[char]) -> Option<(usize, usize)> {
    (0..c.len())
        .filter(|i| at(c, *i, &['<', '<']))
        .find_map(|i| heredoc_at(c, i).map(|e| (i, e)))
}

/// The first PowerShell here-string `@'\r?\n[\s\S]*?\r?\n'@` of `c`: start and end.
fn find_herestring(c: &[char]) -> Option<(usize, usize)> {
    for i in 0..c.len() {
        if !at(c, i, &['@', '\'']) {
            continue;
        }
        let mut p = i.saturating_add(2);
        if c.get(p) == Some(&'\r') {
            p = p.saturating_add(1);
        }
        if c.get(p) != Some(&'\n') {
            continue;
        }
        p = p.saturating_add(1);
        for k in p..c.len() {
            if at(c, k, &['\r', '\n', '\'', '@']) {
                return Some((i, k.saturating_add(4)));
            }
            if at(c, k, &['\n', '\'', '@']) {
                return Some((i, k.saturating_add(3)));
            }
        }
    }
    None
}

/// `c.split(/&&|\|\||;|\||\n/)`.
fn split_segments(c: &str) -> Vec<String> {
    let mut segs = Vec::new();
    let mut cur = String::new();
    let mut it = c.chars().peekable();
    while let Some(ch) = it.next() {
        match ch {
            '&' if it.peek() == Some(&'&') => {
                it.next();
                segs.push(std::mem::take(&mut cur));
            }
            '|' => {
                it.next_if_eq(&'|');
                segs.push(std::mem::take(&mut cur));
            }
            ';' | '\n' => segs.push(std::mem::take(&mut cur)),
            _ => cur.push(ch),
        }
    }
    segs.push(cur);
    segs
}

/// A segment trimmed of a closing here-document mark and of a trailing `<<WORD`, as the hook tests it.
fn segment_core(sg: &str) -> Vec<char> {
    let x: Vec<char> = sg.strip_suffix(" HEREDOC").unwrap_or(sg).chars().collect();
    let cut = doc_tail_start(&x).unwrap_or(x.len());
    let x: String = x.get(..cut).unwrap_or_default().iter().collect();
    js::trim(&x).chars().collect()
}

/// A command that may run above the line: git status, add, commit, rev-parse or log; cd; date; the journal tool;
/// `head`/`tail` behind a pipe; ending a live check. A here-document or here-string only as a commit's message.
#[must_use]
pub(super) fn command_ok(cmd: Option<&Value>) -> bool {
    let text = cmd
        .filter(|v| js::truthy(v))
        .map(js::to_string)
        .unwrap_or_default();
    let mut c: Vec<char> = text.chars().collect();
    let finders: [Finder; 2] = [find_heredoc, find_herestring];
    for find in finders {
        while let Some((s, e)) = find(&c) {
            let before = c.get(..s).unwrap_or_default();
            let line_start = before
                .iter()
                .rposition(|ch| *ch == '\n')
                .map_or(0, |k| k.saturating_add(1));
            if !has_git_commit(c.get(line_start..s).unwrap_or_default()) {
                return false;
            }
            let mut next: Vec<char> = c.get(..s).unwrap_or_default().to_vec();
            next.extend(" HEREDOC\n".chars());
            next.extend_from_slice(c.get(e..).unwrap_or_default());
            c = next;
        }
    }
    let dollar_paren = (0..c.len()).any(|i| at(&c, i, &['$', '(']));
    if dollar_paren || c.contains(&'`') {
        return false;
    }
    let c: String = replace_all(&replace_all(&c, dup_at), null_out_at)
        .iter()
        .collect();
    if c.contains('>') {
        return false;
    }
    let plain: Vec<char> = c.replace(" HEREDOC", "").chars().collect();
    let lone_lt = plain
        .iter()
        .enumerate()
        .any(|(i, ch)| *ch == '<' && plain.get(i.saturating_add(1)) != Some(&'<'));
    if lone_lt {
        return false;
    }
    let segs: Vec<String> = split_segments(&c)
        .iter()
        .map(|s| js::trim(s).to_owned())
        .filter(|s| !s.is_empty())
        .collect();
    !segs.is_empty() && segs.iter().all(|sg| segment_ok(&segment_core(sg)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(cmd: &str) -> bool {
        command_ok(Some(&Value::String(cmd.to_owned())))
    }

    fn chars(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    #[test]
    fn git_journal_clock_and_a_commit_message_pass() {
        for c in [
            "git status",
            "git -c core.longpaths=true commit -F - <<'EOF'\nhand-over; it's done > here\n\nx\nEOF",
            "node tools/journal.mjs add --dry-run 2>&1",
            "git log --oneline -3 | head -3",
            "date -u",
            "git commit -m @'\nhand-over\n'@",
            "node \"C:/x/.claude/hooks/window-ceiling.mjs\" --show \"C:/x/y.jsonl\"",
            "cd /x && git add a && git commit -F msg.txt",
            "git status >/dev/null 2>&1",
            "git status > $NULL",
            "node \"C:\\x\\tools\\journal.mjs\" add",
            "node .claude/hooks/window-ceiling.mjs --test-off",
            "git rev-parse HEAD | tail -n -1",
        ] {
            assert!(ok(c), "{c}");
        }
    }

    #[test]
    fn other_commands_and_redirections_are_refused() {
        for c in [
            "npm test",
            "git status; rm -rf x",
            "git commit -m \"$(cat x)\"",
            "cat foo > x",
            "cat <<'EOF' > x\nx\nEOF",
            "git log | head file.txt",
            "git push",
            "node .claude/hooks/window-ceiling.mjs --test x 0.9 600",
            "",
            "git status > nullx",
            "git status < x",
            "node \"tools/journal.mjs add",
            "node xtools/journal.mjs add",
            "gitstatus",
            "git -c status",
            "dated",
        ] {
            assert!(!ok(c), "{c}");
        }
    }

    #[test]
    fn a_heredoc_needs_a_line_before_its_end_word() {
        // JavaScript's pattern wants "\n" after the header line and again before the end word.
        assert!(!ok("git commit -F - <<EOF\nEOF"));
        assert!(ok("git commit -F - <<EOF\nx\nEOF"));
    }

    #[test]
    fn cd_takes_white_space_runs_but_not_a_lone_terminator_after_text() {
        assert!(cd_ok(&chars("cd\r\r")));
        assert!(!cd_ok(&chars("cd x\r")));
    }

    #[test]
    fn a_trailing_heredoc_mark_is_cut_from_a_segment() {
        assert_eq!(
            segment_core("git commit -F - <<- EOF"),
            chars("git commit -F -")
        );
    }

    #[test]
    fn stop_words_need_word_edges() {
        assert!(has_stop_word("please Hand Over now"));
        assert!(has_stop_word("LIMIT reached"));
        assert!(has_stop_word("hand-over"));
        assert!(!has_stop_word("stopwatch"));
        assert!(!has_stop_word("handsover"));
    }
}
