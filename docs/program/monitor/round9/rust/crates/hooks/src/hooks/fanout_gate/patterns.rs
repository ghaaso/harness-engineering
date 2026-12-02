//! The hook's regular expressions as small std matchers (FM-26: no `regex` crate at level 3), each matching what the
//! JavaScript one matches: `\d` as `[0-9]`, `\b` as the ASCII word boundary, `\s` as JavaScript's white space
//! ([`js::is_space`]), the `i` flag as JavaScript folds without the `u` flag (no non-ASCII letter folds onto an ASCII
//! one), the leftmost match first, and where a pattern can go back (an optional group, a lazy run), the order in which
//! the JavaScript engine tries its choices. Each matcher names the pattern it replaces.

use crate::shared::js;

/// The patterns of the hook. They need no compiling; the type keeps the call sites as the regular expressions had them.
#[derive(Debug, Clone, Copy, Default)]
pub struct Patterns;

/// Text as characters, indexed by position.
type Text = [char];

/// `\w` without the `u` flag.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The character at `i` is a word character.
fn word_at(t: &Text, i: usize) -> bool {
    t.get(i).is_some_and(|&c| is_word(c))
}

/// `\b` at position `i`.
fn boundary(t: &Text, i: usize) -> bool {
    let before = i.checked_sub(1).is_some_and(|j| word_at(t, j));
    before != word_at(t, i)
}

/// The character at `i` is JavaScript white space.
fn space_at(t: &Text, i: usize) -> bool {
    t.get(i).is_some_and(|&c| js::is_space(c))
}

/// One position on.
fn next(i: usize) -> usize {
    i.saturating_add(1)
}

/// `\s*` from `i`: the first position that is not white space.
fn spaces(t: &Text, i: usize) -> usize {
    let mut k = i;
    while space_at(t, k) {
        k = next(k);
    }
    k
}

/// `\s+` from `i`: its end, when there is at least one white space character.
fn spaces1(t: &Text, i: usize) -> Option<usize> {
    let k = spaces(t, i);
    (k > i).then_some(k)
}

/// `[0-9]*` from `i`: its end.
fn digits(t: &Text, i: usize) -> usize {
    let mut k = i;
    while t.get(k).is_some_and(char::is_ascii_digit) {
        k = next(k);
    }
    k
}

/// The `i` flag's canonical form of a character without the `u` flag (ECMA-262 Canonicalize): the character's upper
/// case when that is one character, unless it would map a non-ASCII character onto an ASCII one. A character beyond
/// U+FFFF is two UTF-16 units to JavaScript, which no case mapping changes.
fn canon(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_uppercase();
    }
    if u32::from(c) > 0xFFFF {
        return c;
    }
    let mut up = c.to_uppercase();
    match (up.next(), up.next()) {
        (Some(u), None) if !u.is_ascii() => u,
        _ => c,
    }
}

/// The literal `word` at `i` (folded when `fold`, as with the `i` flag): its end.
fn lit(t: &Text, i: usize, word: &str, fold: bool) -> Option<usize> {
    let mut k = i;
    for c in word.chars() {
        let x = *t.get(k)?;
        let same = if fold { canon(x) == canon(c) } else { x == c };
        if !same {
            return None;
        }
        k = next(k);
    }
    Some(k)
}

/// `\d+(?:\.\d+)?` at `i`: its end. Going back into it never helps what follows it in these patterns (a digit or a
/// dot would follow), so the greedy end is the only one.
fn decimal(t: &Text, i: usize) -> Option<usize> {
    let e = digits(t, i);
    if e == i {
        return None;
    }
    if t.get(e) == Some(&'.') {
        let f = digits(t, next(e));
        if f > next(e) {
            return Some(f);
        }
    }
    Some(e)
}

/// The characters from `a` to `b` as text.
fn text(t: &Text, a: usize, b: usize) -> String {
    t.get(a..b).map_or_else(String::new, |s| s.iter().collect())
}

/// `[KMB]` with the `i` flag at `i`: the unit's value.
fn unit_at(t: &Text, i: usize) -> Option<f64> {
    match t.get(i)? {
        'K' | 'k' => Some(1e3),
        'M' | 'm' => Some(1e6),
        'B' | 'b' => Some(1e9),
        _ => None,
    }
}

/// `NUM` = `(\d+(?:\.\d+)?)\s*([KMB])\b` with the `i` flag at `i`: `+m[1] * UNIT[m[2].toUpperCase()]`.
fn amount_at(t: &Text, i: usize) -> Option<f64> {
    let e = decimal(t, i)?;
    let u = spaces(t, e);
    let value = unit_at(t, u)?;
    // The unit is a word character, so `\b` after it means no word character follows.
    if word_at(t, next(u)) {
        return None;
    }
    Some(number(&text(t, i, e)) * value)
}

/// `\s*[:=]?\s*` from `i` (greedy; going back into it never lets the next token, which is not white space, start
/// elsewhere).
fn separator(t: &Text, i: usize) -> usize {
    let k = spaces(t, i);
    let k = if matches!(t.get(k), Some(':' | '=')) {
        next(k)
    } else {
        k
    };
    spaces(t, k)
}

/// `(?:\s+(?:<one of words>))?` then `\s*[:=]?\s*`, then `(?:<one of leads>)?` (a lead with `true` needs `\s+` after
/// it, with `false` takes `\s*`), then `NUM`, at `k`, trying each optional group taken before skipped, as the engine
/// does.
fn after_word(t: &Text, k: usize, words: &[&str], leads: &[(&str, bool)]) -> Option<f64> {
    let rest = |k: usize| {
        let k = separator(t, k);
        let taken = leads.iter().find_map(|&(lead, need_space)| {
            let e = lit(t, k, lead, true)?;
            if need_space {
                spaces1(t, e)
            } else {
                Some(spaces(t, e))
            }
        });
        taken
            .and_then(|e| amount_at(t, e))
            .or_else(|| amount_at(t, k))
    };
    let taken = spaces1(t, k).and_then(|s| words.iter().find_map(|w| lit(t, s, w, true)));
    taken.and_then(rest).or_else(|| rest(k))
}

/// The first match of `\b<word>...` (see [`after_word`]) in `t`, leftmost first.
fn first_amount(t: &Text, word: &str, words: &[&str], leads: &[(&str, bool)]) -> Option<f64> {
    (0..t.len()).find_map(|i| {
        if !boundary(t, i) {
            return None;
        }
        let k = lit(t, i, word, true)?;
        after_word(t, k, words, leads)
    })
}

impl Patterns {
    /// `LIMIT_RE` = `\blimit(?:\s+(?:is|of|at))?\s*[:=]?\s*(?:about\s+)?` `NUM` (`i`): the limit in tokens.
    #[must_use]
    pub fn limit(self, line: &str) -> Option<f64> {
        let t: Vec<char> = line.chars().collect();
        first_amount(&t, "limit", &["is", "of", "at"], &[("about", true)])
    }

    /// `EXPECTED_RE` = `\bexpected(?:\s+(?:is|of))?\s*[:=]?\s*(?:about\s+|around\s+|~\s*)?` `NUM` (`i`): the expected
    /// figure in tokens.
    #[must_use]
    pub fn expected(self, line: &str) -> Option<f64> {
        let t: Vec<char> = line.chars().collect();
        first_amount(
            &t,
            "expected",
            &["is", "of"],
            &[("about", true), ("around", true), ("~", false)],
        )
    }

    /// `ID_RE` = `/\b([a-z][a-z0-9]*-\d{4})\b/g`: every record id on the line, in order (repeats kept).
    #[must_use]
    pub fn ids(self, line: &str) -> Vec<String> {
        let t: Vec<char> = line.chars().collect();
        let at = |i: usize| {
            if !boundary(&t, i) || !t.get(i).is_some_and(char::is_ascii_lowercase) {
                return None;
            }
            let mut k = next(i);
            while t
                .get(k)
                .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            {
                k = next(k);
            }
            if t.get(k) != Some(&'-') {
                return None;
            }
            let d = next(k);
            let e = digits(&t, d);
            // `\d{4}\b`: exactly four digits, then no word character.
            (e.checked_sub(d) == Some(4) && !word_at(&t, e)).then_some(e)
        };
        let mut out = Vec::new();
        let mut i = 0;
        while i < t.len() {
            match at(i) {
                Some(e) => {
                    out.push(text(&t, i, e));
                    i = e;
                }
                None => i = next(i),
            }
        }
        out
    }

    /// `/[A-Za-z0-9_.:\/\\-]+\.md\b/g`: every path ending in `.md` in the prompt, in order. In one run of the class
    /// the greedy `+` gives back characters until `.md\b` follows, so a run holds at most one match: from its start
    /// to the end of its last `.md` that is followed by no word character (a later start in the run has no other).
    #[must_use]
    pub fn md_paths(self, prompt: &str) -> Vec<String> {
        let t: Vec<char> = prompt.chars().collect();
        let in_class = |i: usize| {
            t.get(i).is_some_and(|&c| {
                c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':' | '/' | '\\' | '-')
            })
        };
        let mut out = Vec::new();
        let mut i = 0;
        while i < t.len() {
            if !in_class(i) {
                i = next(i);
                continue;
            }
            let mut end = i;
            while in_class(end) {
                end = next(end);
            }
            // `.md` at `p`, with at least one character of the class before it (`+`), the last one first.
            let hit = (next(i)..end)
                .rev()
                .find(|&p| lit(&t, p, ".md", false).is_some_and(|e| !word_at(&t, e)));
            if let Some(p) = hit {
                out.push(text(&t, i, p.saturating_add(3)));
            }
            i = end;
        }
        out
    }

    /// `/(^|[\\/])briefs[\\/]/`: a path with a folder named `briefs`.
    #[must_use]
    pub fn briefs(self, s: &str) -> bool {
        let slash = |c: char| c == '/' || c == '\\';
        let after = |rest: &str| rest.starts_with(slash);
        s.strip_prefix("briefs").is_some_and(after)
            || s.match_indices("briefs").any(|(at, _)| {
                at.checked_sub(1)
                    .and_then(|b| s.get(b..at))
                    .is_some_and(|c| c.starts_with(slash))
                    && s.get(at.saturating_add(6)..).is_some_and(after)
            })
    }

    /// `/^[A-Za-z]:/`: a path starting with a drive letter.
    #[must_use]
    pub fn drive(self, s: &str) -> bool {
        let mut cs = s.chars();
        cs.next().is_some_and(|c| c.is_ascii_alphabetic()) && cs.next() == Some(':')
    }

    /// `l.replace(/^[\s>*_-]+/, '')`: the line without the marks it starts with.
    #[must_use]
    pub fn strip_lead(self, l: &str) -> &str {
        l.trim_start_matches(|c: char| js::is_space(c) || matches!(c, '>' | '*' | '_' | '-'))
    }

    /// `/^cap\b/i`: a line starting with `cap`.
    #[must_use]
    pub fn cap_line(self, s: &str) -> bool {
        let t: Vec<char> = s.chars().take(4).collect();
        lit(&t, 0, "cap", true).is_some_and(|e| !word_at(&t, e))
    }

    /// `/(\d+(?:\.\d+)?)\s*([KMB])\s+tokens\b/i`: the first `<n> M tokens`, in tokens.
    #[must_use]
    pub fn cap_num(self, s: &str) -> Option<f64> {
        let t: Vec<char> = s.chars().collect();
        (0..t.len()).find_map(|i| {
            let e = decimal(&t, i)?;
            let u = spaces(&t, e);
            let value = unit_at(&t, u)?;
            let k = spaces1(&t, next(u))?;
            let end = lit(&t, k, "tokens", true)?;
            (!word_at(&t, end)).then(|| number(&text(&t, i, e)) * value)
        })
    }

    /// `/^meter (?:stop )?line\b[^\n%]*?(\d+(?:\.\d+)?)\s*%/i`: the meter line's percent.
    #[must_use]
    pub fn meter(self, s: &str) -> Option<f64> {
        metre(s, "meter ")
    }

    /// `/^fable meter (?:stop )?line\b[^\n%]*?(\d+(?:\.\d+)?)\s*%/i`: the Fable meter line's percent.
    #[must_use]
    pub fn fable(self, s: &str) -> Option<f64> {
        metre(s, "fable meter ")
    }

    /// `/\bsession\s+([0-9a-f]{8})\b/gi`: every session the text names, lower case, in order (repeats kept).
    #[must_use]
    pub fn sessions(self, body: &str) -> Vec<String> {
        let t: Vec<char> = body.chars().collect();
        let at = |i: usize| {
            if !boundary(&t, i) {
                return None;
            }
            let k = lit(&t, i, "session", true)?;
            let h = spaces1(&t, k)?;
            let mut e = h;
            while e.checked_sub(h).is_some_and(|n| n < 8)
                && t.get(e).is_some_and(char::is_ascii_hexdigit)
            {
                e = next(e);
            }
            (e.checked_sub(h) == Some(8) && !word_at(&t, e)).then_some((h, e))
        };
        let mut out = Vec::new();
        let mut i = 0;
        while i < t.len() {
            match at(i) {
                Some((h, e)) => {
                    out.push(text(&t, h, e).to_ascii_lowercase());
                    i = e;
                }
                None => i = next(i),
            }
        }
        out
    }

    /// `new RegExp('\\bsession\\s+' + sess8 + '\\b', 'i').test(text)`. The JavaScript puts the session's first eight
    /// characters into the pattern as they are; this takes them as text, which differs only for a session id holding
    /// a character special in a pattern (session ids are UUIDs).
    #[must_use]
    pub fn names_session(self, body: &str, sess8: &str) -> bool {
        let t: Vec<char> = body.chars().collect();
        (0..t.len()).any(|i| {
            boundary(&t, i)
                && lit(&t, i, "session", true)
                    .and_then(|k| spaces1(&t, k))
                    .and_then(|h| lit(&t, h, sess8, true))
                    .is_some_and(|e| boundary(&t, e))
        })
    }

    /// `/^\{"id":"([^"]+)","kind":"[^"]*"(?:,"status":"([^"]*)")?/`: a journal line's id and its status (empty when
    /// it has none, as `m[2] || ''`).
    #[must_use]
    pub fn journal(self, l: &str) -> Option<(String, String)> {
        let rest = l.strip_prefix("{\"id\":\"")?;
        let q = rest.find('"').filter(|&q| q > 0)?;
        let id = rest.get(..q)?;
        let rest = rest.get(q..)?.strip_prefix("\",\"kind\":\"")?;
        let q = rest.find('"')?;
        let rest = rest.get(q..)?;
        let status = rest
            .strip_prefix("\",\"status\":\"")
            .and_then(|r| r.find('"').and_then(|q| r.get(..q)))
            .unwrap_or("");
        Some((id.to_owned(), status.to_owned()))
    }
}

/// The meter patterns after their lead (`meter ` or `fable meter `): `(?:stop )?line\b`, then the lazy `[^\n%]*?`
/// tried one character longer at a time until `(\d+(?:\.\d+)?)\s*%` follows.
fn metre(s: &str, lead: &str) -> Option<f64> {
    let t: Vec<char> = s.chars().collect();
    let k = lit(&t, 0, lead, true)?;
    let line = |k: usize| lit(&t, k, "line", true).filter(|&e| !word_at(&t, e));
    let mut q = lit(&t, k, "stop ", true)
        .and_then(line)
        .or_else(|| line(k))?;
    loop {
        if let Some(e) = decimal(&t, q)
            && t.get(spaces(&t, e)) == Some(&'%')
        {
            return Some(number(&text(&t, q, e)));
        }
        match t.get(q) {
            Some(&c) if c != '\n' && c != '%' => q = next(q),
            _ => return None,
        }
    }
}

/// `+text` for the digits a pattern matched.
#[must_use]
pub fn number(text: &str) -> f64 {
    text.parse::<f64>().unwrap_or(f64::NAN)
}

/// The lines of `text` as `text.split(/\r?\n/)` gives them.
#[must_use]
pub fn split_lines(text: &str) -> Vec<&str> {
    let pieces: Vec<&str> = text.split('\n').collect();
    let last = pieces.len().saturating_sub(1);
    pieces
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            if i < last {
                p.strip_suffix('\r').unwrap_or(p)
            } else {
                p
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: Patterns = Patterns;

    #[test]
    fn the_limit_line_of_the_method_is_read() {
        let line = "Your token limit is 12 M (expected about 8 M, basis r57-0165).";
        assert_eq!(P.limit(line), Some(12e6));
        assert_eq!(P.expected(line), Some(8e6));
        assert_eq!(P.ids(line), vec!["r57-0165".to_owned()]);
    }

    #[test]
    fn limit_forms_and_their_backtracking() {
        assert_eq!(P.limit("limit: about 1.5 k"), Some(1.5e3));
        assert_eq!(P.limit("LIMIT OF=2B"), Some(2e9));
        assert_eq!(P.limit("limit is5M"), Some(5e6));
        assert_eq!(P.limit("limit island 5M"), None);
        assert_eq!(P.limit("nolimit 5 M"), None);
        assert_eq!(P.limit("limits 5 M"), None);
        assert_eq!(P.limit("limit 5 Mx, limit 6 M"), Some(6e6));
        assert_eq!(P.limit("limit 1.5.3 M"), None);
        assert_eq!(P.limit("limit 3.M"), None);
        assert_eq!(P.expected("expected ~ 4 m"), Some(4e6));
        assert_eq!(P.expected("Expected around 4M"), Some(4e6));
        assert_eq!(P.expected("expected at 4M"), None);
    }

    #[test]
    fn no_non_ascii_letter_folds_onto_an_ascii_one() {
        assert_eq!(P.limit("limit 3 \u{212A}"), None);
        assert_eq!(P.limit("limit 3 Kx"), None);
        assert_eq!(P.limit("\u{17F}limit 3 K"), Some(3e3));
        assert!(P.sessions("\u{17F}ession 12345678").is_empty());
        assert!(P.names_session("SESSION \u{C9}bcdef12", "\u{E9}bcdef12"));
    }

    #[test]
    fn ids_are_lower_case_words_with_four_digits() {
        assert_eq!(
            P.ids("r57-0165, R57-0001, x-12345, a1-2345-6789, b_c-0001, hc1-0110."),
            vec![
                "r57-0165".to_owned(),
                "a1-2345".to_owned(),
                "hc1-0110".to_owned()
            ]
        );
    }

    #[test]
    fn md_paths_take_the_last_md_of_a_run() {
        assert_eq!(
            P.md_paths("see a/briefs/x.md.md, b.mdx c.md.txt .md (d/e.md)"),
            vec![
                "a/briefs/x.md.md".to_owned(),
                "c.md".to_owned(),
                "d/e.md".to_owned()
            ]
        );
        assert!(P.briefs("briefs/x.md") && P.briefs("a\\briefs/x.md"));
        assert!(!P.briefs("mybriefs/x.md") && !P.briefs("a/briefs.md"));
        assert!(P.drive("C:x") && !P.drive("1:x"));
    }

    #[test]
    fn state_lines() {
        assert_eq!(P.strip_lead(" > **-_Cap"), "Cap");
        assert!(P.cap_line("Cap: 40 M tokens") && P.cap_line("cap") && !P.cap_line("capital"));
        assert_eq!(P.cap_num("Cap 1.5.3 M tokens"), Some(5.3e6));
        assert_eq!(P.cap_num("Cap 2x M tokens, 40 M  Tokens!"), Some(40e6));
        assert_eq!(P.cap_num("cap 3 Mtokens"), None);
    }

    #[test]
    fn a_meter_line_takes_the_first_number_before_a_percent() {
        assert_eq!(P.meter("meter line 12 and 86 % (r57-0037)"), Some(86.0));
        assert_eq!(P.meter("Meter Stop Line: 90.5%"), Some(90.5));
        assert_eq!(P.meter("meter lines 90 %"), None);
        assert_eq!(P.meter("meter line 50 % then 60 %"), Some(50.0));
        assert_eq!(P.meter("meter line % 60 %"), None);
        assert_eq!(P.fable("Fable meter line 70 %"), Some(70.0));
        assert_eq!(P.meter("fable meter line 70 %"), None);
    }

    #[test]
    fn sessions_and_the_session_named() {
        assert_eq!(
            P.sessions(
                "Session ABCDEF12 and session abcdef123, xsession 11111111, session\t0000aaaa."
            ),
            vec!["abcdef12".to_owned(), "0000aaaa".to_owned()]
        );
        assert!(P.names_session("Session 12A7542F here", "12a7542f"));
        assert!(!P.names_session("session 12a7542fx", "12a7542f"));
    }

    #[test]
    fn journal_lines() {
        assert_eq!(
            P.journal(r#"{"id":"r1-0001","kind":"fact","status":"measured","x":1}"#),
            Some(("r1-0001".to_owned(), "measured".to_owned()))
        );
        assert_eq!(
            P.journal(r#"{"id":"r1-0002","kind":"","text":"a"}"#),
            Some(("r1-0002".to_owned(), String::new()))
        );
        assert_eq!(P.journal(r#"{"id":"","kind":"x"}"#), None);
    }

    #[test]
    fn split_lines_keeps_a_last_carriage_return() {
        assert_eq!(split_lines("a\r\nb\r"), vec!["a", "b\r"]);
    }
}
