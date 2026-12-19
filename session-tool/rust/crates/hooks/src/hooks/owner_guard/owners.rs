//! Who has what: `OWNERS.json` read as the JavaScript's `loadOwners` reads it, its path and ref patterns (`globRe`,
//! `pathRe`, `refRe`, matched here by a small hand matcher: FM-26, std only), `pathOwner`, `refName` and `checkRef`.

use crate::hooks::record_guard::Refusal;
use crate::shared::js;
use serde_json::Value;

/// What one character of a pattern's wildcard may be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    /// `.`: any character but a line terminator.
    Dot,
    /// `[^/]`: any character but `/`.
    NotSlash,
}

impl Class {
    fn holds(self, c: char) -> bool {
        match self {
            Self::Dot => !matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'),
            Self::NotSlash => c != '/',
        }
    }
}

/// One piece of a pattern as `globRe` writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Piece {
    /// A literal character, compared without letter case.
    Lit(char),
    /// `.*` or `[^/]*`.
    Many(Class),
    /// `.` or `[^/]`.
    One(Class),
}

/// The JavaScript's case folding of a regular expression with the `i` flag and no `u` flag (`Canonicalize`): the
/// upper case of a character when it is one character and does not take a non-ASCII character to ASCII.
fn fold(c: char) -> char {
    let mut up = c.to_uppercase();
    match (up.next(), up.next()) {
        (Some(u), None) if c.is_ascii() || !u.is_ascii() => u,
        _ => c,
    }
}

/// `globRe(pat, crossSlash)`: `**` any run, `*` a run within one path part (any run for a ref), `?` one character.
fn pieces(pat: &str, cross: bool) -> Vec<Piece> {
    let part = if cross { Class::Dot } else { Class::NotSlash };
    let mut out = Vec::new();
    let mut it = pat.chars().peekable();
    while let Some(c) = it.next() {
        out.push(match c {
            '*' if it.peek() == Some(&'*') => {
                it.next();
                Piece::Many(Class::Dot)
            }
            '*' => Piece::Many(part),
            '?' => Piece::One(part),
            _ => Piece::Lit(c),
        });
    }
    out
}

/// Whether `pieces` match the whole of `s`.
fn whole_match(pieces: &[Piece], s: &str) -> bool {
    let n = pieces.len();
    let mut on = vec![false; n.saturating_add(1)];
    let close = |on: &mut Vec<bool>| {
        for (k, p) in pieces.iter().enumerate() {
            if matches!(p, Piece::Many(_))
                && on.get(k).copied().unwrap_or(false)
                && let Some(next) = on.get_mut(k.saturating_add(1))
            {
                *next = true;
            }
        }
    };
    if let Some(first) = on.get_mut(0) {
        *first = true;
    }
    close(&mut on);
    for c in s.chars() {
        let mut next = vec![false; n.saturating_add(1)];
        for (k, p) in pieces.iter().enumerate() {
            if !on.get(k).copied().unwrap_or(false) {
                continue;
            }
            let (stay, step) = match *p {
                Piece::Lit(l) => (false, fold(l) == fold(c)),
                Piece::One(cl) => (false, cl.holds(c)),
                Piece::Many(cl) => (cl.holds(c), false),
            };
            if stay && let Some(x) = next.get_mut(k) {
                *x = true;
            }
            if step && let Some(x) = next.get_mut(k.saturating_add(1)) {
                *x = true;
            }
        }
        close(&mut next);
        on = next;
    }
    on.get(n).copied().unwrap_or(false)
}

/// A pattern of `OWNERS.json` as the regular expression the JavaScript makes of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Pattern {
    /// The pattern as written.
    pub pat: String,
    /// The alternatives of `^(?:...)$`.
    alts: Vec<Vec<Piece>>,
}

impl Pattern {
    /// `pathRe(pat)`: a pattern ending in `/**` also matches the folder itself.
    fn path(pat: String) -> Self {
        let mut alts = vec![pieces(&pat, false)];
        if let Some(dir) = pat.strip_suffix("/**") {
            alts.push(pieces(dir, false));
        }
        Self { pat, alts }
    }

    /// `refRe(pat)`.
    fn reference(pat: String) -> Self {
        let alts = vec![pieces(&pat, true)];
        Self { pat, alts }
    }

    /// `re.test(s)`.
    pub(super) fn test(&self, s: &str) -> bool {
        self.alts.iter().any(|a| whole_match(a, s))
    }
}

/// A path pattern with its fixed part (the text before its first `*`, `?` or `[`, trailing slashes cut).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PathPattern {
    /// The pattern.
    pub re: Pattern,
    /// Its fixed part.
    pub prefix: String,
}

/// Another person: their name, GitHub login and what they have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Person {
    /// `String(p.name || id)`.
    pub name: String,
    /// `String(p.github || '')`.
    pub github: String,
    /// Their path patterns.
    pub paths: Vec<PathPattern>,
    /// Their branch patterns.
    pub branches: Vec<Pattern>,
    /// Their tag patterns.
    pub tags: Vec<Pattern>,
}

/// `OWNERS.json` as the guard uses it (the JavaScript's `owners`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Owners {
    /// This PC's person's name.
    pub me_name: String,
    /// This PC's person's GitHub login.
    pub github: String,
    /// Everyone else.
    pub others: Vec<Person>,
    /// The shared branches (`main`).
    pub shared: Vec<Pattern>,
    /// This PC's person's branch form, `*` written `...` (`bilal/...`).
    pub own: String,
}

/// `LEAVE(p)`.
pub(super) fn leave(p: &Person) -> String {
    format!(
        "Nothing {0} has done is changed from this PC: leave it, and if it needs a change, tell the owner so {0} makes it.",
        p.name
    )
}

/// `o[key]` for a JSON object or array (the JavaScript's member lookup; `None` for `undefined`).
pub(super) fn member<'v>(o: &'v Value, key: &str) -> Option<&'v Value> {
    match o {
        Value::Object(m) => m.get(key),
        Value::Array(a) => key
            .parse::<usize>()
            .ok()
            .filter(|i| i.to_string() == key)
            .and_then(|i| a.get(i)),
        _ => None,
    }
}

/// `x.key` where reading a member of `null` throws a `TypeError`.
fn field<'v>(x: &'v Value, key: &str) -> Result<Option<&'v Value>, String> {
    if x.is_null() {
        return Err(format!(
            "TypeError: Cannot read properties of null (reading '{key}')"
        ));
    }
    Ok(member(x, key))
}

/// `(x || []).map((v) => String(v))`, written in the TypeError's words `expr` when `x` is no array.
fn strings(x: Option<&Value>, expr: &str) -> Result<Vec<String>, String> {
    match x {
        None => Ok(Vec::new()),
        Some(v) if !js::truthy(v) => Ok(Vec::new()),
        Some(Value::Array(a)) => Ok(a.iter().map(js::to_string).collect()),
        Some(_) => Err(format!("TypeError: {expr}.map is not a function")),
    }
}

/// `String(v || fallback)`.
fn or_text(v: Option<&Value>, fallback: &str) -> String {
    v.filter(|x| js::truthy(x))
        .map_or_else(|| fallback.to_owned(), js::to_string)
}

/// The fixed part of a path pattern.
fn prefix_of(pat: &str) -> String {
    let end = pat.find(['*', '?', '[']).unwrap_or(pat.len());
    pat.get(..end)
        .unwrap_or_default()
        .trim_end_matches('/')
        .to_owned()
}

/// The entries of `o.people` (an object's keys or an array's indices) with their values.
fn entries(people: &Value) -> Vec<(String, &Value)> {
    match people {
        Value::Object(m) => m.iter().map(|(k, v)| (k.clone(), v)).collect(),
        Value::Array(a) => a
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v))
            .collect(),
        _ => Vec::new(),
    }
}

/// The parsed `OWNERS.json`: `Ok(None)` when it names no `this_pc` among its people (the guard then fails open),
/// `Err` with the `TypeError` the JavaScript throws on a malformed field (a guard error: the call passes).
///
/// # Errors
/// The text of the `TypeError`.
pub(super) fn owners_of(o: &Value) -> Result<Option<Owners>, String> {
    let people = member(o, "people").filter(|p| p.is_object() || p.is_array());
    let me = member(o, "this_pc").and_then(Value::as_str);
    let (Some(people), Some(me)) = (people, me) else {
        return Ok(None);
    };
    let Some(me_p) = member(people, me).filter(|p| js::truthy(p)) else {
        return Ok(None);
    };
    let mut others = Vec::new();
    for (id, p) in entries(people) {
        if id == me {
            continue;
        }
        let name = or_text(field(p, "name")?, &id);
        let github = or_text(field(p, "github")?, "");
        let paths = strings(field(p, "paths")?, "(p.paths || [])")?
            .into_iter()
            .map(|x| PathPattern {
                prefix: prefix_of(&x),
                re: Pattern::path(x),
            })
            .collect();
        let branches = strings(field(p, "branches")?, "(p.branches || [])")?
            .into_iter()
            .map(Pattern::reference)
            .collect();
        let tags = strings(field(p, "tags")?, "(p.tags || [])")?
            .into_iter()
            .map(Pattern::reference)
            .collect();
        others.push(Person {
            name,
            github,
            paths,
            branches,
            tags,
        });
    }
    let shared_list = member(o, "shared")
        .filter(|s| js::truthy(s))
        .and_then(|s| member(s, "branches"));
    let shared = match shared_list.filter(|b| js::truthy(b)) {
        None => vec![Pattern::reference("main".to_owned())],
        Some(b) => strings(Some(b), "((o.shared && o.shared.branches) || ['main'])")?
            .into_iter()
            .map(Pattern::reference)
            .collect(),
    };
    let first = match member(me_p, "branches").filter(|b| js::truthy(b)) {
        Some(Value::Array(a)) => a.first().filter(|x| js::truthy(x)).map(js::to_string),
        Some(Value::String(s)) => js::utf16(s)
            .first()
            .map(|u| String::from_utf16_lossy(&[*u])),
        _ => None,
    };
    let own = collapse_stars(&first.unwrap_or_else(|| format!("{me}/*")));
    Ok(Some(Owners {
        me_name: or_text(member(me_p, "name"), me),
        github: or_text(member(me_p, "github"), ""),
        others,
        shared,
        own,
    }))
}

/// `.replace(/\*+/g, '...')`.
fn collapse_stars(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_run = false;
    for c in s.chars() {
        if c == '*' {
            if !in_run {
                out.push_str("...");
            }
            in_run = true;
        } else {
            out.push(c);
            in_run = false;
        }
    }
    out
}

impl Owners {
    /// `pathOwner(rel)`: the other person one of whose path patterns `rel` matches, with that pattern.
    pub(super) fn path_owner(&self, rel: &str) -> Option<(&Person, &str)> {
        if rel.is_empty() {
            return None;
        }
        self.others.iter().find_map(|p| {
            p.paths
                .iter()
                .find(|x| x.re.test(rel))
                .map(|x| (p, x.re.pat.as_str()))
        })
    }

    /// `checkRef(ref, what, push)`: the refusal when the ref is another person's, or (for a push) a shared branch.
    ///
    /// # Errors
    /// The refusal.
    pub(super) fn check_ref(&self, reference: &str, what: &str, push: bool) -> Result<(), Refusal> {
        let (tag, name) = ref_name(reference);
        if name.is_empty() {
            return Ok(());
        }
        let kind = if tag { "tag" } else { "branch" };
        for p in &self.others {
            let list = if tag { &p.tags } else { &p.branches };
            if let Some(x) = list.iter().find(|x| x.test(&name)) {
                return Err(Refusal {
                    what: reference.to_owned(),
                    why: format!(
                        "owner guard (r58-0005, rule c): {what} would change the {kind} {name}, which is {}'s \
                         (OWNERS.json: {kind}es \"{}\"). {}",
                        p.name,
                        x.pat,
                        leave(p)
                    ),
                });
            }
        }
        if push && !tag && self.shared.iter().any(|x| x.test(&name)) {
            return Err(Refusal {
                what: reference.to_owned(),
                why: format!(
                    "owner guard (r58-0005, rule d): {what} would push to {name} directly; {name} is shared and \
                     changes only by pull request, each person merging only their own (OWNERS.json \"shared\"). \
                     Push to a {} branch and open a pull request (gh pr create).",
                    self.own
                ),
            });
        }
        Ok(())
    }
}

/// `prefix` matched at the start of `s` without letter case (ASCII), and the rest.
fn strip_prefix_fold<'s>(s: &'s str, prefix: &str) -> Option<&'s str> {
    let head = s.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| s.get(prefix.len()..))
        .flatten()
}

/// `refName(s)`: whether the ref is a tag, and its short name. `refs/heads/x`, `refs/remotes/<remote>/x` and `x` are
/// the branch `x`.
fn ref_name(s: &str) -> (bool, String) {
    if let Some(t) = strip_prefix_fold(s, "refs/tags/") {
        return (true, t.to_owned());
    }
    // /^refs\/remotes\/[^/]+\/(.+)$/i: `.` takes no line terminator
    if let Some(r) = strip_prefix_fold(s, "refs/remotes/")
        && let Some(slash) = r.find('/').filter(|&k| k > 0)
        && let Some(name) = r.get(slash.saturating_add(1)..)
        && !name.is_empty()
        && !name.contains(['\n', '\r', '\u{2028}', '\u{2029}'])
    {
        return (false, name.to_owned());
    }
    let name = strip_prefix_fold(s, "refs/heads/").unwrap_or(s);
    (false, name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{Pattern, prefix_of, ref_name};

    #[test]
    fn patterns_match_as_the_javascript_regular_expressions() {
        let p = Pattern::path("work/**".to_owned());
        for s in ["work", "WORK/x.md", "work/a/b"] {
            assert!(p.test(s), "{s}");
        }
        for s in ["worker/x.md", "docs/work/x.md"] {
            assert!(!p.test(s), "{s}");
        }
        let one = Pattern::path("tools/*.sh".to_owned());
        assert!(one.test("tools/run_checks.sh"));
        assert!(!one.test("tools/a/b.sh"));
        let r = Pattern::reference("work/*".to_owned());
        assert!(r.test("work/2026/x"));
        assert!(!r.test("bilal/build"));
        assert_eq!(prefix_of("work/**"), "work");
        assert_eq!(
            ref_name("refs/remotes/origin/work/x"),
            (false, "work/x".to_owned())
        );
        assert_eq!(ref_name("refs/tags/v1"), (true, "v1".to_owned()));
    }
}
