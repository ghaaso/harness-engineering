//! The plan gate's regular expressions, as hand matchers over `char`s (FM-26: no regex crate). Each function names
//! the JavaScript pattern it replaces; `\s` and `\S` are JavaScript's white space ([`js::is_space`]), `\d` and the
//! case-insensitive letters are ASCII only (JavaScript's `i` flag without `u` folds no other letter into ASCII).

use crate::shared::js;
use std::collections::HashSet;

fn space(c: Option<&char>) -> bool {
    c.is_some_and(|c| js::is_space(*c))
}

/// `.` without the `s` flag stops at these, and `^` and `$` with the `m` flag match next to them.
fn line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// The position after `word` when it starts at `i`, compared without ASCII case when `fold` is set.
fn word_at(cs: &[char], i: usize, word: &str, fold: bool) -> Option<usize> {
    let mut k = i;
    for w in word.chars() {
        let c = *cs.get(k)?;
        let same = if fold {
            c.is_ascii() && c.eq_ignore_ascii_case(&w)
        } else {
            c == w
        };
        if !same {
            return None;
        }
        k = k.saturating_add(1);
    }
    Some(k)
}

/// The position after a run of characters for which `keep` holds, starting at `i`.
fn run(cs: &[char], i: usize, keep: impl Fn(char) -> bool) -> usize {
    let mut k = i;
    while cs.get(k).is_some_and(|c| keep(*c)) {
        k = k.saturating_add(1);
    }
    k
}

fn collect(cs: &[char], from: usize, to: usize) -> String {
    cs.get(from..to)
        .map(|s| s.iter().collect())
        .unwrap_or_default()
}

/// `s.slice(0, units)`: the first `units` UTF-16 units; a pair cut in two leaves U+FFFD, as it is written out.
#[must_use]
pub fn cut(s: &str, units: usize) -> String {
    let mut v = js::utf16(s);
    v.truncate(units);
    String::from_utf16_lossy(&v)
}

/// `short(e)`: `String(e.message || e).replace(/\s+/g, ' ').slice(0, 120)`.
#[must_use]
pub fn short(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    let mut in_space = false;
    for c in message.chars() {
        if js::is_space(c) {
            if !in_space {
                out.push(' ');
            }
            in_space = true;
        } else {
            out.push(c);
            in_space = false;
        }
    }
    cut(&out, 120)
}

/// `normAgent`: `String(a).replace(/^agent-/, '')`.
#[must_use]
pub fn norm_agent(a: &str) -> String {
    a.strip_prefix("agent-").unwrap_or(a).to_owned()
}

/// `/^([a-z][a-z-]*)\s*:\s*(\S+)/i` on the trimmed description: the kind in lower case and the token as written.
#[must_use]
pub fn split_desc(desc: &str) -> Option<(String, String)> {
    let cs: Vec<char> = desc.chars().collect();
    if !cs.first().is_some_and(char::is_ascii_alphabetic) {
        return None;
    }
    let kind_end = run(&cs, 1, |c| c.is_ascii_alphabetic() || c == '-');
    let mut k = run(&cs, kind_end, js::is_space);
    if cs.get(k) != Some(&':') {
        return None;
    }
    k = run(&cs, k.saturating_add(1), js::is_space);
    let token_end = run(&cs, k, |c| !js::is_space(c));
    if token_end == k {
        return None;
    }
    Some((
        collect(&cs, 0, kind_end).to_ascii_lowercase(),
        collect(&cs, k, token_end),
    ))
}

/// `token.replace(/[,;:.)\]]+$/, '')`.
#[must_use]
pub fn trim_token(token: &str) -> &str {
    token.trim_end_matches([',', ';', ':', '.', ')', ']'])
}

/// `token.split(/[+,&/]/).filter(Boolean)`.
#[must_use]
pub fn parts(token: &str) -> Vec<String> {
    token
        .split(['+', ',', '&', '/'])
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect()
}

/// `family(m)` for a string `m`: `m.toLowerCase().trim()`, then the first of haiku, sonnet, opus, fable, mythos it
/// holds, else the text itself, else `None` (`null`) when empty.
#[must_use]
pub fn family(m: &str) -> Option<String> {
    let lower = m.to_lowercase();
    let s = js::trim(&lower);
    ["haiku", "sonnet", "opus", "fable", "mythos"]
        .into_iter()
        .find(|f| s.contains(f))
        .map(str::to_owned)
        .or_else(|| (!s.is_empty()).then(|| s.to_owned()))
}

/// `target(to)` for a string: trimmed, a trailing `" [ref]"` dropped (`/\s*\[[^\]]*\]$/`), `agent-` dropped, cut
/// to 120 units; `None` (`null`) when nothing is left.
#[must_use]
pub fn target(to: &str) -> Option<String> {
    let trimmed = js::trim(to);
    let cs: Vec<char> = trimmed.chars().collect();
    let mut keep = cs.len();
    if cs.last() == Some(&']') {
        let before = cs.len().saturating_sub(1);
        let head = cs.get(..before).unwrap_or(&[]);
        // The first `[` after the last `]` before the final one; then the white space before it.
        let from = head
            .iter()
            .rposition(|c| *c == ']')
            .map_or(0, |p| p.saturating_add(1));
        if let Some(open) = head
            .get(from..)
            .and_then(|rest| rest.iter().position(|c| *c == '['))
        {
            let open = from.saturating_add(open);
            let mut start = open;
            while start > 0 && space(cs.get(start.saturating_sub(1))) {
                start = start.saturating_sub(1);
            }
            keep = start;
        }
    }
    let s = norm_agent(&collect(&cs, 0, keep));
    (!s.is_empty()).then(|| cut(&s, 120))
}

fn id_char(c: Option<&char>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
}

/// The capture `([A-Za-z0-9_-]{6,})` at `k`, when there are at least six.
fn id_run(cs: &[char], k: usize) -> Option<String> {
    let end = run(cs, k, |c| id_char(Some(&c)));
    (end.saturating_sub(k) >= 6).then(|| collect(cs, k, end))
}

fn quote_at(cs: &[char], k: usize) -> usize {
    if matches!(cs.get(k), Some('"' | '\'')) {
        k.saturating_add(1)
    } else {
        k
    }
}

/// `/agent[_ ]?id["']?\s*[:=]\s*["']?([A-Za-z0-9_-]{6,})/i`: the first match's id.
#[must_use]
pub fn agent_id_in(text: &str) -> Option<String> {
    let cs: Vec<char> = text.chars().collect();
    (0..cs.len()).find_map(|i| {
        let mut k = word_at(&cs, i, "agent", true)?;
        if matches!(cs.get(k), Some('_' | ' ')) {
            k = k.saturating_add(1);
        }
        k = word_at(&cs, k, "id", true)?;
        k = run(&cs, quote_at(&cs, k), js::is_space);
        if !matches!(cs.get(k), Some(':' | '=')) {
            return None;
        }
        k = run(&cs, k.saturating_add(1), js::is_space);
        id_run(&cs, quote_at(&cs, k))
    })
}

/// `/(?:revived|resumed)AgentId\\?["']?\s*[:=]\s*\\?["']?([A-Za-z0-9_-]{6,})/`: the first match's id.
#[must_use]
pub fn revived_id_in(text: &str) -> Option<String> {
    let cs: Vec<char> = text.chars().collect();
    let slash = |k: usize| {
        if cs.get(k) == Some(&'\\') {
            k.saturating_add(1)
        } else {
            k
        }
    };
    (0..cs.len()).find_map(|i| {
        let k = word_at(&cs, i, "revived", false).or_else(|| word_at(&cs, i, "resumed", false))?;
        let mut k = word_at(&cs, k, "AgentId", false)?;
        k = run(&cs, quote_at(&cs, slash(k)), js::is_space);
        if !matches!(cs.get(k), Some(':' | '=')) {
            return None;
        }
        k = run(&cs, k.saturating_add(1), js::is_space);
        id_run(&cs, quote_at(&cs, slash(k)))
    })
}

/// `ID_FORMS`: `/^(S\d\.\d[a-z]?|W\d|OUT|CLAIM|CGATE|REDO|PLAN|CLOSE|PROBE|L1|FX-[A-Z0-9]+|0b)$/`.
#[must_use]
pub fn is_id_form(p: &str) -> bool {
    if matches!(
        p,
        "OUT" | "CLAIM" | "CGATE" | "REDO" | "PLAN" | "CLOSE" | "PROBE" | "L1" | "0b"
    ) {
        return true;
    }
    if let Some(rest) = p.strip_prefix("FX-") {
        return !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    }
    let cs: Vec<char> = p.chars().collect();
    match cs.as_slice() {
        ['W', d] => d.is_ascii_digit(),
        ['S', a, '.', b] => a.is_ascii_digit() && b.is_ascii_digit(),
        ['S', a, '.', b, l] => a.is_ascii_digit() && b.is_ascii_digit() && l.is_ascii_lowercase(),
        _ => false,
    }
}

/// `idsFromText`: the values of `/"id"\s*:\s*"([^"]{1,12})"/g` and the strings `/"([^"]+)"/g` inside each
/// `/"aliases"\s*:\s*\[([^\]]*)\]/g`; `None` when there are none.
#[must_use]
pub fn ids_from_text(text: &str) -> Option<HashSet<String>> {
    let cs: Vec<char> = text.chars().collect();
    let mut set = HashSet::new();
    let mut i = 0usize;
    while i < cs.len() {
        match id_value_at(&cs, i) {
            Some((value, end)) => {
                set.insert(value);
                i = end;
            }
            None => i = i.saturating_add(1),
        }
    }
    i = 0;
    while i < cs.len() {
        match alias_list_at(&cs, i) {
            Some((inner, end)) => {
                quoted_strings(&inner, &mut set);
                i = end;
            }
            None => i = i.saturating_add(1),
        }
    }
    (!set.is_empty()).then_some(set)
}

/// `"id"\s*:\s*"([^"]{1,12})"` at `i`: the value and the position after the match.
fn id_value_at(cs: &[char], i: usize) -> Option<(String, usize)> {
    let mut k = word_at(cs, i, "\"id\"", false)?;
    k = run(cs, k, js::is_space);
    if cs.get(k) != Some(&':') {
        return None;
    }
    k = run(cs, k.saturating_add(1), js::is_space);
    if cs.get(k) != Some(&'"') {
        return None;
    }
    let start = k.saturating_add(1);
    let end = run(cs, start, |c| c != '"');
    if cs.get(end) != Some(&'"') {
        return None;
    }
    let value = collect(cs, start, end);
    let units = js::len(&value);
    ((1..=12).contains(&units)).then(|| (value, end.saturating_add(1)))
}

/// `"aliases"\s*:\s*\[([^\]]*)\]` at `i`: the text between the brackets and the position after the match.
fn alias_list_at(cs: &[char], i: usize) -> Option<(Vec<char>, usize)> {
    let mut k = word_at(cs, i, "\"aliases\"", false)?;
    k = run(cs, k, js::is_space);
    if cs.get(k) != Some(&':') {
        return None;
    }
    k = run(cs, k.saturating_add(1), js::is_space);
    if cs.get(k) != Some(&'[') {
        return None;
    }
    let start = k.saturating_add(1);
    let end = run(cs, start, |c| c != ']');
    if cs.get(end) != Some(&']') {
        return None;
    }
    Some((cs.get(start..end)?.to_vec(), end.saturating_add(1)))
}

/// `/"([^"]+)"/g` over `cs`, each capture added to `set`.
fn quoted_strings(cs: &[char], set: &mut HashSet<String>) {
    let mut i = 0usize;
    while i < cs.len() {
        if cs.get(i) == Some(&'"') {
            let start = i.saturating_add(1);
            let end = run(cs, start, |c| c != '"');
            if end > start && cs.get(end) == Some(&'"') {
                set.insert(collect(cs, start, end));
                i = end.saturating_add(1);
                continue;
            }
        }
        i = i.saturating_add(1);
    }
}

/// One match of the width line pattern: the batch, the digits, the measurement text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WidthLine {
    /// `(\S+)`: the batch id as written.
    pub batch: String,
    /// `(\d+)`: the width as written.
    pub digits: String,
    /// `(.*\S)`: what the line names as its measurement.
    pub rest: String,
}

/// Every match of `/^[ \t>*-]*width\s+(\S+)\s+(\d+)\s*:\s*(.*\S)\s*$/gim` in `text`, in order. `\s` crosses line
/// ends, so a match may run over several lines, as in JavaScript.
#[must_use]
pub fn width_lines(text: &str) -> Vec<WidthLine> {
    let cs: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i <= cs.len() {
        let at_line_start = i == 0 || cs.get(i.saturating_sub(1)).is_some_and(|c| line_end(*c));
        if at_line_start && let Some((m, end)) = width_at(&cs, i) {
            out.push(m);
            i = end;
            continue;
        }
        i = i.saturating_add(1);
    }
    out
}

/// The width line pattern at the line start `i`: the match and the position after it.
fn width_at(cs: &[char], i: usize) -> Option<(WidthLine, usize)> {
    let mut k = run(cs, i, |c| matches!(c, ' ' | '\t' | '>' | '*' | '-'));
    k = word_at(cs, k, "width", true)?;
    let after_word = run(cs, k, js::is_space);
    if after_word == k {
        return None;
    }
    let batch_end = run(cs, after_word, |c| !js::is_space(c));
    if batch_end == after_word {
        return None;
    }
    let after_batch = run(cs, batch_end, js::is_space);
    if after_batch == batch_end {
        return None;
    }
    let digits_end = run(cs, after_batch, |c| c.is_ascii_digit());
    if digits_end == after_batch {
        return None;
    }
    k = run(cs, digits_end, js::is_space);
    if cs.get(k) != Some(&':') {
        return None;
    }
    let rest_start = run(cs, k.saturating_add(1), js::is_space);
    if rest_start >= cs.len() {
        return None;
    }
    // `(.*\S)`: up to the last non-space before the end of this line.
    let line_stop = run(cs, rest_start, |c| !line_end(c));
    let last = (rest_start..line_stop).rev().find(|p| !space(cs.get(*p)))?;
    let rest_end = last.saturating_add(1);
    // `\s*$`: the white space after it, given back to the last line end inside it (or the end of the text).
    let ws_end = run(cs, rest_end, js::is_space);
    let end = if ws_end >= cs.len() {
        cs.len()
    } else {
        (rest_end..ws_end)
            .rev()
            .find(|p| cs.get(*p).is_some_and(|c| line_end(*c)))
            .unwrap_or(rest_end)
    };
    Some((
        WidthLine {
            batch: collect(cs, after_word, batch_end),
            digits: collect(cs, after_batch, digits_end),
            rest: collect(cs, rest_start, rest_end),
        },
        end,
    ))
}
