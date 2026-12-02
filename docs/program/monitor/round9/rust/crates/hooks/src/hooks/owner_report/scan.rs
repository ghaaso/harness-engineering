//! Small matchers over text as a slice of `char`s, keeping the meaning of JavaScript's regular expressions without
//! the `u` flag: `\w` is `[A-Za-z0-9_]`, `\d` is `[0-9]`, `\s` is JavaScript's white space ([`js::is_space`]), `\b`
//! sits between a `\w` and a non-`\w` character, and the `i` flag folds ASCII letters only (no other character folds
//! to an ASCII one without the `u` flag). A character outside the Basic Multilingual Plane is one `char` here and two
//! UTF-16 units in JavaScript; none of the classes the hook uses holds either unit, so every decision is the same.

use crate::shared::js;

/// `\w`.
pub fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The character at `i`, if any.
pub fn at(s: &[char], i: usize) -> Option<char> {
    s.get(i).copied()
}

/// The character before `i`, if any.
pub fn before(s: &[char], i: usize) -> Option<char> {
    i.checked_sub(1).and_then(|j| at(s, j))
}

/// True when the character at `i` satisfies `pred`.
pub fn at_is(s: &[char], i: usize, pred: impl Fn(char) -> bool) -> bool {
    at(s, i).is_some_and(pred)
}

/// True when the character before `i` satisfies `pred` (a negative lookbehind fails then).
pub fn before_is(s: &[char], i: usize, pred: impl Fn(char) -> bool) -> bool {
    before(s, i).is_some_and(pred)
}

/// `\b` at `i`.
pub fn boundary(s: &[char], i: usize) -> bool {
    before_is(s, i, is_word) != at_is(s, i, is_word)
}

/// `i + n`, held at `usize::MAX` (positions never come near it).
pub fn add(i: usize, n: usize) -> usize {
    i.saturating_add(n)
}

/// The end of the run of characters satisfying `pred` that starts at `i` (`i` when there is none).
pub fn run(s: &[char], i: usize, pred: impl Fn(char) -> bool) -> usize {
    let mut e = i;
    while at_is(s, e, &pred) {
        e = add(e, 1);
    }
    e
}

/// The end of `lit` when the text at `i` is `lit`; with `fold`, ASCII letters compare without case.
pub fn lit(s: &[char], i: usize, lit: &str, fold: bool) -> Option<usize> {
    let mut p = i;
    for want in lit.chars() {
        let got = at(s, p)?;
        let same = if fold {
            got.eq_ignore_ascii_case(&want)
        } else {
            got == want
        };
        if !same {
            return None;
        }
        p = add(p, 1);
    }
    Some(p)
}

/// The end of `word` when the text at `i` is exactly the characters of `word`.
pub fn chars_at(s: &[char], i: usize, word: &[char]) -> Option<usize> {
    let e = add(i, word.len());
    (s.get(i..e) == Some(word)).then_some(e)
}

/// The first position at or after `from` where `lit` starts, and its end.
pub fn find(s: &[char], from: usize, lit_text: &str, fold: bool) -> Option<(usize, usize)> {
    (from..s.len()).find_map(|j| lit(s, j, lit_text, fold).map(|e| (j, e)))
}

/// `\s?` after position `p`: the positions to go on from, in the order a greedy `?` tries them.
pub fn opt_space(s: &[char], p: usize) -> Vec<usize> {
    if at_is(s, p, js::is_space) {
        vec![add(p, 1), p]
    } else {
        vec![p]
    }
}

/// A global match: every match of `m` from the left, each search going on where the last match ended, one
/// character on where nothing matched (`String.prototype.matchAll` with a `g` expression). `m` gives the end of a
/// match starting at the position, never an empty one.
pub fn matches(s: &[char], m: impl Fn(&[char], usize) -> Option<usize>) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < s.len() {
        match m(s, i) {
            Some(e) if e > i => {
                out.push((i, e));
                i = e;
            }
            _ => i = add(i, 1),
        }
    }
    out
}

/// The text from `a` to `b`.
pub fn text(s: &[char], a: usize, b: usize) -> String {
    s.get(a..b).map(|x| x.iter().collect()).unwrap_or_default()
}

/// Every match of `m` as text.
pub fn all(s: &[char], m: impl Fn(&[char], usize) -> Option<usize>) -> Vec<String> {
    matches(s, m)
        .into_iter()
        .map(|(a, b)| text(s, a, b))
        .collect()
}

/// `s.replace(re, f)` for a global expression: each match replaced by what `f` makes of its text.
pub fn replace(
    s: &[char],
    m: impl Fn(&[char], usize) -> Option<usize>,
    mut f: impl FnMut(&[char]) -> String,
) -> Vec<char> {
    let mut out = Vec::with_capacity(s.len());
    let mut last = 0usize;
    for (a, b) in matches(s, m) {
        out.extend(s.get(last..a).unwrap_or_default());
        out.extend(f(s.get(a..b).unwrap_or_default()).chars());
        last = b;
    }
    out.extend(s.get(last..).unwrap_or_default());
    out
}

/// The text as `char`s.
pub fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_global_match_goes_on_after_each_match() {
        let s = chars("aXbXX");
        let found = matches(&s, |s, i| (at(s, i) == Some('X')).then(|| add(i, 1)));
        assert_eq!(found, vec![(1, 2), (3, 4), (4, 5)]);
    }

    #[test]
    fn a_boundary_lies_between_a_word_and_a_non_word_character() {
        let s = chars("a-b");
        let at_each: Vec<bool> = (0..=3).map(|i| boundary(&s, i)).collect();
        assert_eq!(at_each, vec![true, true, true, true]);
    }

    #[test]
    fn folding_compares_ascii_letters_only() {
        let s = chars("USD");
        assert_eq!(lit(&s, 0, "usd", true), Some(3));
    }

    #[test]
    fn replace_keeps_the_text_between_matches() {
        let s = chars("x1y22z");
        let out: String = replace(
            &s,
            |s, i| {
                let e = run(s, i, |c| c.is_ascii_digit());
                (e > i).then_some(e)
            },
            |_| "#".to_owned(),
        )
        .into_iter()
        .collect();
        assert_eq!(out, "x#y#z");
    }
}
