//! The file-name pattern of `dest` for a source with a pattern: the JavaScript builds
//! `new RegExp('^' + pat.replace(/[.+^$()|\\]/g, '\\$&').replace(/\*/g, '.*').replace(/\?/g, '.') + '$', 'i')`.
//! What is left of the regular expression language after that is read here as JavaScript reads it without the `u`
//! flag: UTF-16 units, `.`, `.*`, escaped characters, classes with ranges, braced quantifiers (a `{` that is none is
//! a character) and the errors that make the JavaScript throw (an open class, a range out of order, a quantifier
//! with nothing to repeat, `{n,m}` out of order). `shell` reads the same pattern for cp and mv; its reader is
//! private to it.

use std::collections::HashSet;

/// A source the JavaScript's `RegExp` refuses to compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SyntaxError;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Atom {
    /// `.`: any unit but a line terminator.
    Any,
    /// One unit.
    Unit(u16),
    /// A class: single units and ranges.
    Class(Vec<(u16, u16)>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Term {
    atom: Atom,
    min: u64,
    max: Option<u64>,
    /// A quantifier was read for it.
    quantified: bool,
}

/// A compiled pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Pattern {
    terms: Vec<Term>,
}

/// The regular expression's source the JavaScript builds from the pattern, as UTF-16 units.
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

fn unit(c: char) -> u16 {
    // the characters the reader looks for are ASCII
    u16::try_from(u32::from(c)).unwrap_or(u16::MAX)
}

/// `{n}`, `{n,}` or `{n,m}` at `k`: the bounds and the index after `}`.
fn braced(src: &[u16], k: usize) -> Option<(u64, Option<u64>, usize)> {
    let digits = |from: usize| -> (Option<u64>, usize) {
        let mut v: Option<u64> = None;
        let mut j = from;
        while let Some(d) = src
            .get(j)
            .and_then(|&u| char::from_u32(u32::from(u))?.to_digit(10))
        {
            v = Some(
                v.unwrap_or(0)
                    .saturating_mul(10)
                    .saturating_add(u64::from(d)),
            );
            j = j.saturating_add(1);
        }
        (v, j)
    };
    if src.get(k) != Some(&unit('{')) {
        return None;
    }
    let (min, j) = digits(k.saturating_add(1));
    let min = min?;
    match src.get(j) {
        Some(&u) if u == unit('}') => Some((min, Some(min), j.saturating_add(1))),
        Some(&u) if u == unit(',') => {
            let (max, e) = digits(j.saturating_add(1));
            (src.get(e) == Some(&unit('}'))).then(|| (min, max, e.saturating_add(1)))
        }
        _ => None,
    }
}

/// The unit at `k`, an escape taken as the character it escapes: the unit and the index after it.
fn class_unit(src: &[u16], k: usize) -> Option<(u16, usize)> {
    let &u = src.get(k)?;
    if u == unit('\\') {
        let &e = src.get(k.saturating_add(1))?;
        return Some((e, k.saturating_add(2)));
    }
    Some((u, k.saturating_add(1)))
}

impl Pattern {
    /// Compiles the pattern as the JavaScript does.
    ///
    /// # Errors
    /// Where the JavaScript's `RegExp` throws a `SyntaxError`.
    pub(super) fn new(pat: &str) -> Result<Self, SyntaxError> {
        let src = source(pat);
        let mut terms: Vec<Term> = Vec::new();
        let mut k = 0usize;
        while let Some(&u) = src.get(k) {
            if let Some((min, max, next)) = braced(&src, k) {
                // a quantifier: on the last atom, if it has none yet
                let last = terms.last_mut().filter(|t| !t.quantified);
                let Some(t) = last else {
                    return Err(SyntaxError);
                };
                if max.is_some_and(|m| m < min) {
                    return Err(SyntaxError);
                }
                t.min = min;
                t.max = max;
                t.quantified = true;
                k = next;
                continue;
            }
            let (atom, next) = if u == unit('\\') {
                let (e, n) = class_unit(&src, k).ok_or(SyntaxError)?;
                (Atom::Unit(e), n)
            } else if u == unit('.') {
                (Atom::Any, k.saturating_add(1))
            } else if u == unit('[') {
                let mut items: Vec<(u16, u16)> = Vec::new();
                let mut j = k.saturating_add(1);
                loop {
                    let &c = src.get(j).ok_or(SyntaxError)?;
                    if c == unit(']') {
                        j = j.saturating_add(1);
                        break;
                    }
                    let (lo, after) = class_unit(&src, j).ok_or(SyntaxError)?;
                    let dash = src.get(after) == Some(&unit('-'));
                    let end = src
                        .get(after.saturating_add(1))
                        .filter(|&&x| x != unit(']'));
                    if dash && end.is_some() {
                        let (hi, after_hi) =
                            class_unit(&src, after.saturating_add(1)).ok_or(SyntaxError)?;
                        if hi < lo {
                            return Err(SyntaxError);
                        }
                        items.push((lo, hi));
                        j = after_hi;
                    } else {
                        items.push((lo, lo));
                        j = after;
                    }
                }
                (Atom::Class(items), j)
            } else if u == unit('*') {
                // `.*`: the star repeats the `.` before it
                let t = terms.last_mut().filter(|t| !t.quantified);
                let Some(t) = t else { return Err(SyntaxError) };
                t.min = 0;
                t.max = None;
                t.quantified = true;
                k = k.saturating_add(1);
                continue;
            } else {
                (Atom::Unit(u), k.saturating_add(1))
            };
            terms.push(Term {
                atom,
                min: 1,
                max: Some(1),
                quantified: false,
            });
            k = next;
        }
        Ok(Self { terms })
    }

    /// Whether the whole name matches, letters compared without case.
    pub(super) fn matches(&self, name: &str) -> bool {
        let units: Vec<u16> = name.encode_utf16().collect();
        let mut failed: HashSet<(usize, usize)> = HashSet::new();
        self.from(0, &units, 0, &mut failed)
    }

    fn from(&self, i: usize, s: &[u16], pos: usize, failed: &mut HashSet<(usize, usize)>) -> bool {
        let Some(t) = self.terms.get(i) else {
            return pos == s.len();
        };
        if failed.contains(&(i, pos)) {
            return false;
        }
        // the longest run of this term first, as a greedy quantifier tries
        let mut run = 0usize;
        while t.max.is_none_or(|m| count(run) < m)
            && s.get(pos.saturating_add(run))
                .is_some_and(|&u| atom_matches(&t.atom, u))
        {
            run = run.saturating_add(1);
        }
        let next = i.saturating_add(1);
        loop {
            if count(run) >= t.min && self.from(next, s, pos.saturating_add(run), failed) {
                return true;
            }
            if run == 0 {
                break;
            }
            run = run.saturating_sub(1);
        }
        failed.insert((i, pos));
        false
    }
}

/// A count as the bounds' type.
fn count(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// The JavaScript's `Canonicalize` without the `u` flag: the upper case when it is one unit, unless that would map
/// a character outside ASCII to one inside it.
fn canonical(u: u16) -> u16 {
    let Some(c) = char::from_u32(u32::from(u)) else {
        return u;
    };
    let mut up = c.to_uppercase();
    let (Some(one), None) = (up.next(), up.next()) else {
        return u;
    };
    let Ok(v) = u16::try_from(u32::from(one)) else {
        return u;
    };
    if u >= 128 && v < 128 { u } else { v }
}

fn atom_matches(atom: &Atom, u: u16) -> bool {
    match atom {
        Atom::Any => ![0x0A, 0x0D, 0x2028, 0x2029].contains(&u),
        Atom::Unit(x) => canonical(*x) == canonical(u),
        Atom::Class(items) => {
            let cu = canonical(u);
            let lower = char::from_u32(u32::from(u))
                .and_then(|c| {
                    let mut l = c.to_lowercase();
                    match (l.next(), l.next()) {
                        (Some(one), None) => u16::try_from(u32::from(one)).ok(),
                        _ => None,
                    }
                })
                .unwrap_or(u);
            items.iter().any(|&(lo, hi)| {
                [u, cu, lower]
                    .iter()
                    .any(|&x| (lo..=hi).contains(&x) && canonical(x) == cu)
            })
        }
    }
}
