//! The file-name pattern of `dest` (cp, mv and copy into a folder): the JavaScript builds
//! `new RegExp('^' + pat.replace(/[.+^$()|\\]/g, '\\$&').replace(/\*/g, '.*').replace(/\?/g, '.') + '$', 'i')` and
//! tests each name in the folder with it. This module builds the same regular expression's source and reads it as
//! JavaScript does without the `u` flag (Annex B): UTF-16 units, `.`, `.*`, escaped characters, character classes
//! with ranges, braced quantifiers, and the syntax errors (an open class, a range out of order, a quantifier with
//! nothing to repeat, `{n,m}` out of order), which make the JavaScript throw.

/// A source the JavaScript's `RegExp` refuses to compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyntaxError;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Atom {
    /// `.`: any unit but a line terminator.
    Any,
    /// One unit.
    Unit(u16),
    /// A character class: single units and ranges.
    Class(Vec<(u16, u16)>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Term {
    atom: Atom,
    min: u64,
    max: Option<u64>,
}

/// A compiled pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    terms: Vec<Term>,
}

// the UTF-16 units of the characters the source is read by
const DOT: u16 = 0x2E; // .
const STAR: u16 = 0x2A; // *
const BACKSLASH: u16 = 0x5C; // \
const OPEN: u16 = 0x5B; // [
const CLOSE: u16 = 0x5D; // ]
const BRACE: u16 = 0x7B; // {
const BRACE_END: u16 = 0x7D; // }
const COMMA: u16 = 0x2C; // ,
const DASH: u16 = 0x2D; // -

/// The regular expression's source between `^` and `$`, as UTF-16 units.
fn source(pat: &str) -> Vec<u16> {
    let mut out = String::with_capacity(pat.len().saturating_mul(2));
    for c in pat.chars() {
        match c {
            '.' | '+' | '^' | '$' | '(' | ')' | '|' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '*' => out.push_str(".*"),
            '?' => out.push('.'),
            _ => out.push(c),
        }
    }
    out.encode_utf16().collect()
}

/// A braced quantifier `{n}`, `{n,}` or `{n,m}` at `k`: its bounds and the index after it.
fn braced(s: &[u16], k: usize) -> Option<(u64, Option<u64>, usize)> {
    if s.get(k) != Some(&BRACE) {
        return None;
    }
    let digits = |from: usize| -> (Option<u64>, usize) {
        let mut j = from;
        let mut v: Option<u64> = None;
        while let Some(&u) = s.get(j) {
            let Some(d) = char::from_u32(u32::from(u)).and_then(|c| c.to_digit(10)) else {
                break;
            };
            v = Some(
                v.unwrap_or(0)
                    .saturating_mul(10)
                    .saturating_add(u64::from(d)),
            );
            j = j.saturating_add(1);
        }
        (v, j)
    };
    let (lo, j) = digits(k.saturating_add(1));
    let lo = lo?;
    match s.get(j) {
        Some(&BRACE_END) => Some((lo, Some(lo), j.saturating_add(1))),
        Some(&COMMA) => {
            let (hi, e) = digits(j.saturating_add(1));
            (s.get(e) == Some(&BRACE_END)).then_some((lo, hi, e.saturating_add(1)))
        }
        _ => None,
    }
}

/// One atom of a class at `k` (an escape gives the unit after `\`): the unit and the index after it.
fn class_atom(s: &[u16], k: usize) -> Result<(u16, usize), SyntaxError> {
    match s.get(k) {
        Some(&BACKSLASH) => s
            .get(k.saturating_add(1))
            .map(|&u| (u, k.saturating_add(2)))
            .ok_or(SyntaxError),
        Some(&u) => Ok((u, k.saturating_add(1))),
        None => Err(SyntaxError),
    }
}

/// A class after its `[` at `k`: its ranges and the index after its `]`.
fn class(s: &[u16], mut k: usize) -> Result<(Vec<(u16, u16)>, usize), SyntaxError> {
    let mut items = Vec::new();
    loop {
        match s.get(k) {
            None => return Err(SyntaxError),
            Some(&CLOSE) => return Ok((items, k.saturating_add(1))),
            Some(_) => {}
        }
        let (a, next) = class_atom(s, k)?;
        k = next;
        let dash = s.get(k) == Some(&DASH);
        let after = s.get(k.saturating_add(1));
        if dash && after.is_some() && after != Some(&CLOSE) {
            let (b, next) = class_atom(s, k.saturating_add(1))?;
            if a > b {
                return Err(SyntaxError);
            }
            items.push((a, b));
            k = next;
        } else {
            items.push((a, a));
        }
    }
}

impl Pattern {
    /// Compiles the pattern `pat` (a file-name glob) as the JavaScript's `RegExp` would.
    ///
    /// # Errors
    /// [`SyntaxError`] where the JavaScript's `new RegExp` throws.
    pub fn new(pat: &str) -> Result<Self, SyntaxError> {
        let s = source(pat);
        let mut terms: Vec<Term> = Vec::new();
        let mut k = 0usize;
        while let Some(&u) = s.get(k) {
            if braced(&s, k).is_some() {
                return Err(SyntaxError); // nothing to repeat
            }
            let (atom, next) = match u {
                DOT => (Atom::Any, k.saturating_add(1)),
                BACKSLASH => {
                    let (e, next) = class_atom(&s, k)?;
                    (Atom::Unit(e), next)
                }
                OPEN => {
                    let (items, next) = class(&s, k.saturating_add(1))?;
                    (Atom::Class(items), next)
                }
                _ => (Atom::Unit(u), k.saturating_add(1)),
            };
            k = next;
            let (min, max) = if s.get(k) == Some(&STAR) {
                k = k.saturating_add(1);
                (0, None)
            } else if let Some((lo, hi, next)) = braced(&s, k) {
                if hi.is_some_and(|h| h < lo) {
                    return Err(SyntaxError);
                }
                k = next;
                (lo, hi)
            } else {
                (1, Some(1))
            };
            terms.push(Term { atom, min, max });
        }
        Ok(Self { terms })
    }

    /// `re.test(name)`: whether the whole name matches, letter case aside.
    #[must_use]
    pub fn matches(&self, name: &str) -> bool {
        let units: Vec<u16> = name.encode_utf16().collect();
        let n = units.len();
        // reach[p]: the terms so far can end at unit p
        let mut reach = vec![false; n.saturating_add(1)];
        if let Some(r) = reach.first_mut() {
            *r = true;
        }
        for t in &self.terms {
            let mut next = vec![false; n.saturating_add(1)];
            for (p, _) in reach.iter().enumerate().filter(|(_, r)| **r) {
                let mut count: u64 = 0;
                let mut q = p;
                loop {
                    if count >= t.min
                        && t.max.is_none_or(|m| count <= m)
                        && let Some(x) = next.get_mut(q)
                    {
                        *x = true;
                    }
                    if t.max.is_some_and(|m| count >= m) {
                        break;
                    }
                    let Some(&u) = units.get(q) else { break };
                    if !t.atom.matches(u) {
                        break;
                    }
                    count = count.saturating_add(1);
                    q = q.saturating_add(1);
                }
            }
            reach = next;
        }
        reach.last().copied().unwrap_or(false)
    }
}

/// JavaScript's `Canonicalize` for a case-insensitive match without `u`: the unit upper-cased when that gives one
/// unit, except that a unit at or above 128 never becomes one below.
fn fold_case(u: u16) -> u16 {
    let Some(c) = char::from_u32(u32::from(u)) else {
        return u;
    };
    let mut up = c.to_uppercase();
    let (Some(one), None) = (up.next(), up.next()) else {
        return u;
    };
    let Ok(cu) = u16::try_from(u32::from(one)) else {
        return u;
    };
    if u >= 128 && cu < 128 { u } else { cu }
}

impl Atom {
    fn matches(&self, u: u16) -> bool {
        match self {
            Self::Any => !matches!(u, 0x0A | 0x0D | 0x2028 | 0x2029),
            Self::Unit(a) => fold_case(*a) == fold_case(u),
            Self::Class(items) => {
                let cu = fold_case(u);
                // a small range is read unit by unit, as the JavaScript's set; a large one through the units that
                // can share u's canonical form (u, that form, and its lower case)
                let lower = char::from_u32(u32::from(cu)).map(char::to_lowercase);
                let mut candidates: Vec<u16> = vec![u, cu];
                for c in lower.into_iter().flatten() {
                    candidates.extend(u16::try_from(u32::from(c)).ok());
                }
                items.iter().any(|&(lo, hi)| {
                    if hi.saturating_sub(lo) <= 1024 {
                        (lo..=hi).any(|x| fold_case(x) == cu)
                    } else {
                        candidates
                            .iter()
                            .any(|&x| lo <= x && x <= hi && fold_case(x) == cu)
                    }
                })
            }
        }
    }
}
