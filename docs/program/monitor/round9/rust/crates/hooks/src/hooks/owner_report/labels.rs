//! The labels the owner must not see (`build`, `findLabels`, `describe` of `owner-report.mjs`): record ids, unit
//! names, repository file paths, money and "in no paper". Each of the hook's expressions is a hand matcher here,
//! written from the expression and its backtracking so that it finds the same matches in the same order.

use super::page::{extname, file_name};
use super::scan::{
    add, all, at, at_is, before_is, boundary, chars, chars_at, is_word, lit, matches, opt_space,
    replace, run, text,
};
use crate::shared::js;
use std::path::Path;

/// Extensions of files the owner opens himself: such a path may be named (`OPEN_EXT`).
const OPEN_EXT: [&str; 11] = [
    ".drawio", ".pdf", ".png", ".svg", ".html", ".htm", ".pptx", ".docx", ".xlsx", ".jpg", ".jpeg",
];

/// The record kinds of `BARE`, in the order of its alternation (`RECORD_EXT`).
const RECORD_EXT: [&str; 7] = ["md", "mjs", "cjs", "jsonl", "json", "sh", "ps1"];

/// What one call is checked against, read from the repository at each call (`build()`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rules {
    /// Writer prefixes without a digit, from the journal's file names.
    pub writers: Vec<String>,
    /// Unit names, longest first.
    pub names: Vec<Vec<char>>,
    /// The repository's top-level entries.
    pub tops: Vec<Vec<char>>,
    /// The repository as a key: forward slashes, lower case, no trailing slash (`repoKey`).
    pub repo_key: String,
    /// The repository folder's name in lower case (`repoName`).
    pub repo_name: String,
}

impl Rules {
    /// The rules for the repository `repo`: its writers, unit names and top-level entries.
    #[must_use]
    pub fn read(repo: &Path) -> Self {
        let text = repo.to_string_lossy();
        Self {
            writers: writers(repo),
            names: unit_names(repo).iter().map(|n| chars(n)).collect(),
            tops: ls(repo)
                .into_iter()
                .map(|(n, _)| n)
                .filter(|n| n != ".git" && n != "." && n != "..")
                .map(|n| chars(&n))
                .collect(),
            repo_key: text
                .replace('\\', "/")
                .to_lowercase()
                .trim_end_matches('/')
                .to_owned(),
            repo_name: file_name(&text).to_lowercase(),
        }
    }
}

/// The kind of a directory entry, as `Dirent` tells it (a link is neither).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Dir,
    File,
    Other,
}

/// `ls`: a folder's entries with their kinds, nothing when it cannot be read.
fn ls(p: &Path) -> Vec<(String, Kind)> {
    let Ok(rd) = std::fs::read_dir(p) else {
        return Vec::new();
    };
    rd.filter_map(Result::ok)
        .map(|e| {
            let kind = match e.file_type() {
                Ok(t) if t.is_dir() => Kind::Dir,
                Ok(t) if t.is_file() => Kind::File,
                _ => Kind::Other,
            };
            (e.file_name().to_string_lossy().into_owned(), kind)
        })
        .collect()
}

/// Pushes `v` unless it is there already (a `Set` keeps the first place).
fn add_once(out: &mut Vec<String>, v: String) {
    if !out.contains(&v) {
        out.push(v);
    }
}

/// `writers()`: the `<prefix>` of every `library/journal/<day>/<prefix>.jsonl`, `<prefix>` being one to five letters
/// a to z.
fn writers(repo: &Path) -> Vec<String> {
    let journal = repo.join("library").join("journal");
    let mut out = Vec::new();
    for (day, kind) in ls(&journal) {
        if kind != Kind::Dir {
            continue;
        }
        for (name, _) in ls(&journal.join(&day)) {
            if let Some(w) = name.strip_suffix(".jsonl")
                && (1..=5).contains(&w.len())
                && w.bytes().all(|b| b.is_ascii_lowercase())
            {
                add_once(&mut out, w.to_owned());
            }
        }
    }
    out
}

/// `unitNames()`: unit folders, brief names, replay folders (and their names without `replay-`), the ids of
/// `plan.json`'s units and batches; kept when they hold a digit, dot or hyphen and a letter and are at most 40 UTF-16
/// units long; sorted longest first, ties in the order found.
fn unit_names(repo: &Path) -> Vec<String> {
    let b = repo.join("research-tree").join("build");
    let mut names = Vec::new();
    for (n, kind) in ls(&b.join("units")) {
        if kind == Kind::Dir {
            add_once(&mut names, n);
        }
    }
    for (n, kind) in ls(&b.join("briefs")) {
        if let Some(stem) = n.strip_suffix(".md").filter(|_| kind == Kind::File) {
            add_once(&mut names, stem.to_owned());
        }
    }
    for (n, kind) in ls(&b.join("replays")) {
        if kind != Kind::Dir {
            continue;
        }
        let short = n
            .strip_prefix("replay-")
            .filter(|r| !r.is_empty() && !r.contains(['\n', '\r', '\u{2028}', '\u{2029}']))
            .map(str::to_owned);
        add_once(&mut names, n);
        if let Some(r) = short {
            add_once(&mut names, r);
        }
    }
    plan_ids(&b.join("plan.json"), &mut names);
    let mut kept: Vec<String> = names
        .into_iter()
        .filter(|n| {
            n.chars()
                .any(|c| c.is_ascii_digit() || c == '.' || c == '-')
                && n.chars().any(|c| c.is_ascii_alphabetic())
                && js::len(n) <= 40
        })
        .collect();
    kept.sort_by_key(|n| std::cmp::Reverse(js::len(n)));
    kept
}

/// The ids of `plan.units` and `plan.batches`, as the JavaScript's `for (const u of plan.units || [])` reads them
/// inside its `try`: a missing or false list is empty, a string has no ids, any other value that is not a list throws
/// and ends the reading there.
fn plan_ids(path: &Path, names: &mut Vec<String>) {
    let Ok(bytes) = std::fs::read(path) else {
        return;
    };
    let Some(plan) = crate::shared::input::parse_text(&String::from_utf8_lossy(&bytes)) else {
        return;
    };
    if plan.is_null() {
        return;
    }
    for key in ["units", "batches"] {
        match plan.get(key) {
            Some(serde_json::Value::Array(items)) => {
                for u in items {
                    if let Some(id) = u.get("id").and_then(serde_json::Value::as_str) {
                        add_once(names, id.to_owned());
                    }
                }
            }
            Some(serde_json::Value::String(_)) | None => {}
            Some(v) if !js::truthy(v) => {}
            Some(_) => return,
        }
    }
}

/// The labels found in one text, each list without repeats in the order found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    /// Record ids.
    pub ids: Vec<String>,
    /// Unit names.
    pub units: Vec<String>,
    /// Repository file paths.
    pub paths: Vec<String>,
    /// Money.
    pub money: Vec<String>,
    /// "in no paper" and its forms.
    pub nopaper: Vec<String>,
}

/// `uniq`: the first of each value, in order.
fn uniq(v: Vec<String>) -> Vec<String> {
    let mut out = Vec::with_capacity(v.len());
    for x in v {
        add_once(&mut out, x);
    }
    out
}

impl Found {
    /// The five lists in the JavaScript's key order.
    fn lists(&self) -> [(&'static str, &Vec<String>); 5] {
        [
            ("ids", &self.ids),
            ("units", &self.units),
            ("paths", &self.paths),
            ("money", &self.money),
            ("nopaper", &self.nopaper),
        ]
    }

    /// `any(f)`: something was found.
    #[must_use]
    pub fn any(&self) -> bool {
        self.lists().iter().any(|(_, v)| !v.is_empty())
    }

    /// `merge(a, b)`: each list of `other` appended, repeats dropped.
    pub fn merge(&mut self, other: Self) {
        for (mine, theirs) in [
            (&mut self.ids, other.ids),
            (&mut self.units, other.units),
            (&mut self.paths, other.paths),
            (&mut self.money, other.money),
            (&mut self.nopaper, other.nopaper),
        ] {
            let mut all_of = std::mem::take(mine);
            all_of.extend(theirs);
            *mine = uniq(all_of);
        }
    }

    /// The object as `JSON.stringify` writes it.
    #[must_use]
    pub fn to_json(&self) -> String {
        let body: Vec<String> = self
            .lists()
            .iter()
            .map(|(k, v)| format!("{}:{}", js::quote(k), strings_json(v)))
            .collect();
        format!("{{{}}}", body.join(","))
    }

    /// `describe(f)`: the found labels in words for the refusal.
    #[must_use]
    pub fn describe(&self) -> String {
        let show = |a: &[String]| {
            let head = a.iter().take(6).cloned().collect::<Vec<_>>().join(", ");
            match a.len().checked_sub(6).filter(|n| *n > 0) {
                Some(more) => format!("{head} and {more} more"),
                None => head,
            }
        };
        let mut parts = Vec::new();
        if !self.ids.is_empty() {
            parts.push(format!("record ids ({})", show(&self.ids)));
        }
        if !self.units.is_empty() {
            parts.push(format!("unit names ({})", show(&self.units)));
        }
        if !self.paths.is_empty() {
            parts.push(format!("file paths ({})", show(&self.paths)));
        }
        if !self.money.is_empty() {
            parts.push(format!(
                "money ({}); report tokens, never money",
                show(&self.money)
            ));
        }
        if let Some(first) = self.nopaper.first() {
            parts.push(format!(
                "\"{first}\": say \"not in the papers read\" instead"
            ));
        }
        parts.join("; ")
    }
}

/// A list of strings as `JSON.stringify` writes it.
#[must_use]
pub fn strings_json(v: &[String]) -> String {
    let items: Vec<String> = v.iter().map(|s| js::quote(s)).collect();
    format!("[{}]", items.join(","))
}

/// How a text is read (`findLabels`'s `mode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Chat, the box, markdown, a page's visible text: everything is checked.
    Text,
    /// A page's scripts and data files: ids anywhere, unit names and paths inside string literals only, money and
    /// bare file names not checked.
    Data,
}

/// `URL_RE`: `\b(?:https?|file|ftp):\/\/[^\s"'<>]*`, case folded.
pub fn url(s: &[char], i: usize) -> Option<usize> {
    if !boundary(s, i) {
        return None;
    }
    let after = ["https", "http", "file", "ftp"]
        .iter()
        .find_map(|w| lit(s, i, w, true).and_then(|e| lit(s, e, "://", false)))?;
    Some(run(s, after, |c| {
        !js::is_space(c) && !matches!(c, '"' | '\'' | '<' | '>')
    }))
}

/// `ID`: `(?<![\w-])(?:(?=[a-z0-9]*\d)[a-z][a-z0-9]{0,4}|<writers>)-\d{4}(?![\w-])`.
fn id(s: &[char], i: usize, writers: &[String]) -> Option<usize> {
    if before_is(s, i, |c| is_word(c) || c == '-') {
        return None;
    }
    let e = run(s, i, |c| c.is_ascii_lowercase() || c.is_ascii_digit());
    let tok = s.get(i..e)?;
    let formed = (1..=5).contains(&tok.len())
        && tok.first().is_some_and(char::is_ascii_lowercase)
        && tok.iter().any(char::is_ascii_digit);
    let writer = writers.iter().any(|w| w.chars().eq(tok.iter().copied()));
    if !(formed || writer) || at(s, e) != Some('-') {
        return None;
    }
    let d = add(e, 1);
    let end = add(d, 4);
    (run(s, d, |c| c.is_ascii_digit()) >= end && !at_is(s, end, |c| is_word(c) || c == '-'))
        .then_some(end)
}

/// `UNIT`: `(?<![\w.-])(?:<names, longest first>|T\d+-[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)*)(?![\w-])`.
fn unit(s: &[char], i: usize, names: &[Vec<char>]) -> Option<usize> {
    if before_is(s, i, |c| is_word(c) || c == '.' || c == '-') {
        return None;
    }
    let free = |e: usize| !at_is(s, e, |c| is_word(c) || c == '-');
    if let Some(e) = names
        .iter()
        .find_map(|n| chars_at(s, i, n).filter(|e| free(*e)))
    {
        return Some(e);
    }
    let upper_or_digit = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit();
    let digits = lit(s, i, "T", false)?;
    let dash = run(s, digits, |c| c.is_ascii_digit());
    if dash == digits || at(s, dash) != Some('-') {
        return None;
    }
    let first = add(dash, 1);
    if !at_is(s, first, |c| c.is_ascii_uppercase()) {
        return None;
    }
    let mut e = run(s, add(first, 1), upper_or_digit);
    while at(s, e) == Some('-') {
        let f = run(s, add(e, 1), upper_or_digit);
        if f == add(e, 1) {
            break;
        }
        e = f;
    }
    free(e).then_some(e)
}

/// `/` or `\`.
fn is_sep(c: char) -> bool {
    c == '/' || c == '\\'
}

/// `REL`: `(?<![\w.\\/-])(?:[A-Z]{1,4}[\\/])?(?:<tops>)[\\/][^\s"'\x60*<>()\[\]{},;]*`.
fn rel(s: &[char], i: usize, tops: &[Vec<char>]) -> Option<usize> {
    if before_is(s, i, |c| is_word(c) || matches!(c, '.' | '\\' | '/' | '-')) {
        return None;
    }
    let top_at = |p: usize| {
        tops.iter().find_map(|t| {
            chars_at(s, p, t)
                .filter(|e| at_is(s, *e, is_sep))
                .map(|e| add(e, 1))
        })
    };
    let alias = run(s, i, |c| c.is_ascii_uppercase());
    let with_alias = (alias > i && alias <= add(i, 4) && at_is(s, alias, is_sep))
        .then(|| top_at(add(alias, 1)))
        .flatten();
    let after = with_alias.or_else(|| top_at(i))?;
    Some(run(s, after, |c| {
        !js::is_space(c)
            && !matches!(
                c,
                '"' | '\'' | '`' | '*' | '<' | '>' | '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';'
            )
    }))
}

/// `ABS`: `(?:\b[A-Za-z]:[\\/]|(?<![\w.])\/[a-zA-Z]\/(?=[A-Za-z]))[^\s"'\x60<>|*?()\[\]{},;]*`.
fn abs(s: &[char], i: usize) -> Option<usize> {
    let alpha = |c: char| c.is_ascii_alphabetic();
    let drive = boundary(s, i)
        && at_is(s, i, alpha)
        && at(s, add(i, 1)) == Some(':')
        && at_is(s, add(i, 2), is_sep);
    let git_bash = !before_is(s, i, |c| is_word(c) || c == '.')
        && at(s, i) == Some('/')
        && at_is(s, add(i, 1), alpha)
        && at(s, add(i, 2)) == Some('/')
        && at_is(s, add(i, 3), alpha);
    if !(drive || git_bash) {
        return None;
    }
    Some(run(s, add(i, 3), |c| {
        !js::is_space(c)
            && !matches!(
                c,
                '"' | '\''
                    | '`'
                    | '<'
                    | '>'
                    | '|'
                    | '*'
                    | '?'
                    | '('
                    | ')'
                    | '['
                    | ']'
                    | '{'
                    | '}'
                    | ','
                    | ';'
            )
    }))
}

/// `BARE`: `(?<![\w./\\-])[\w-]+(?:\.[\w-]+)*\.(?:md|mjs|cjs|jsonl|json|sh|ps1)(?!\w|\.\w)`. The segments are taken
/// whole (a shorter one would leave a `[\w-]` where a dot must follow); the group gives back segments from the last,
/// and the first extension that is a prefix of the next segment and passes the lookahead ends the match.
fn bare(s: &[char], i: usize) -> Option<usize> {
    if before_is(s, i, |c| is_word(c) || matches!(c, '.' | '/' | '\\' | '-')) {
        return None;
    }
    let seg = |c: char| is_word(c) || c == '-';
    let mut e = run(s, i, seg);
    if e == i {
        return None;
    }
    let mut ends = vec![e];
    while at(s, e) == Some('.') {
        let f = run(s, add(e, 1), seg);
        if f == add(e, 1) {
            break;
        }
        e = f;
        ends.push(e);
    }
    let usable = ends.len().saturating_sub(1);
    for end in ends.iter().take(usable).rev() {
        let p = add(*end, 1);
        for x in RECORD_EXT {
            if let Some(q) = lit(s, p, x, false) {
                let dotted_word = at(s, q) == Some('.') && at_is(s, add(q, 1), is_word);
                if !at_is(s, q, is_word) && !dotted_word {
                    return Some(q);
                }
            }
        }
    }
    None
}

/// The currency signs of `MONEY` (the second form takes no `$`).
const SIGNS: [char; 6] = ['$', '€', '£', '¥', '₹', '₨'];
/// The currency codes of `MONEY`.
const CODES: [&str; 5] = ["USD", "EUR", "GBP", "PKR", "INR"];
/// The currency words of `MONEY`, each `word?` as the greedy `?` tries it.
const WORDS: [&str; 8] = [
    "dollars", "dollar", "euros", "euro", "rupees", "rupee", "cents", "cent",
];

/// `MONEY`, case folded: `[$€£¥₹₨]\s?\d|\d\s?[€£¥₹₨]|\b(?:USD|EUR|GBP|PKR|INR)\s?\d|\d\s?(?:USD|…)\b|
/// \d\s?(?:dollars?|euros?|rupees?|cents?)\b`, the alternatives tried in that order.
fn money(s: &[char], i: usize) -> Option<usize> {
    let digit = |c: char| c.is_ascii_digit();
    if at_is(s, i, |c| SIGNS.contains(&c))
        && let Some(q) = opt_space(s, add(i, 1))
            .into_iter()
            .find(|q| at_is(s, *q, digit))
    {
        return Some(add(q, 1));
    }
    let after_digit = if at_is(s, i, digit) {
        opt_space(s, add(i, 1))
    } else {
        Vec::new()
    };
    if let Some(q) = after_digit
        .iter()
        .find(|q| at_is(s, **q, |c| c != '$' && SIGNS.contains(&c)))
    {
        return Some(add(*q, 1));
    }
    if boundary(s, i)
        && let Some(e) = CODES.iter().find_map(|c| {
            lit(s, i, c, true).and_then(|p| {
                opt_space(s, p)
                    .into_iter()
                    .find(|q| at_is(s, *q, digit))
                    .map(|q| add(q, 1))
            })
        })
    {
        return Some(e);
    }
    let word_after = |words: &[&str]| {
        after_digit.iter().find_map(|q| {
            words
                .iter()
                .find_map(|w| lit(s, *q, w, true).filter(|p| boundary(s, *p)))
        })
    };
    word_after(&CODES).or_else(|| word_after(&WORDS))
}

/// `\s+` from `p`: its end when there is at least one.
fn spaces(s: &[char], p: usize) -> Option<usize> {
    let e = run(s, p, js::is_space);
    (e > p).then_some(e)
}

/// `NOPAPER`, case folded: `\b(?:in|by|from)\s+no\s+(?:paper|study|source|publication)s?\b|
/// \bno\s+(?:paper|study|publication)s?\s+(?:has|have|shows?|covers?|reports?|exists?|describes?|measures?|found)\b`.
fn nopaper(s: &[char], i: usize) -> Option<usize> {
    if !boundary(s, i) {
        return None;
    }
    let plural = |u: usize| {
        if at_is(s, u, |c| c.eq_ignore_ascii_case(&'s')) {
            vec![add(u, 1), u]
        } else {
            vec![u]
        }
    };
    let first = ["in", "by", "from"].iter().find_map(|w| {
        let t = spaces(s, lit(s, i, w, true)?)?;
        let n = spaces(s, lit(s, t, "no", true)?)?;
        ["paper", "study", "source", "publication"]
            .iter()
            .find_map(|k| {
                let u = lit(s, n, k, true)?;
                plural(u).into_iter().find(|v| boundary(s, *v))
            })
    });
    if first.is_some() {
        return first;
    }
    let n = spaces(s, lit(s, i, "no", true)?)?;
    let verbs = [
        "has",
        "have",
        "shows",
        "show",
        "covers",
        "cover",
        "reports",
        "report",
        "exists",
        "exist",
        "describes",
        "describe",
        "measures",
        "measure",
        "found",
    ];
    ["paper", "study", "publication"].iter().find_map(|k| {
        let u = lit(s, n, k, true)?;
        plural(u).into_iter().find_map(|v| {
            let w = spaces(s, v)?;
            verbs
                .iter()
                .find_map(|x| lit(s, w, x, true).filter(|e| boundary(s, *e)))
        })
    })
}

/// A line terminator, which `.` does not match.
fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// The string literals of data mode: `"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|\x60(?:[^\x60\\]|\\.)*\x60`.
fn quoted(s: &[char], i: usize) -> Option<usize> {
    let q = at(s, i).filter(|c| matches!(c, '"' | '\'' | '`'))?;
    let mut p = add(i, 1);
    loop {
        let c = at(s, p)?;
        if c == q {
            return Some(add(p, 1));
        }
        if c == '\\' {
            if at(s, add(p, 1)).is_none_or(is_line_end) {
                return None;
            }
            p = add(p, 2);
        } else if c == '\n' && q != '`' {
            return None;
        } else {
            p = add(p, 1);
        }
    }
}

/// `inRepo(p)`: the path lies in the repository, by its key or by its folder's name.
fn in_repo(r: &Rules, p: &str) -> bool {
    let lower = p.replace('\\', "/").to_lowercase();
    let b: Vec<char> = lower.chars().collect();
    let git_bash = at(&b, 0) == Some('/')
        && at_is(&b, 1, |c| c.is_ascii_lowercase())
        && at(&b, 2) == Some('/');
    let q = match (git_bash, at(&b, 1)) {
        (true, Some(drive)) => format!("{drive}:/{}", text(&b, 3, b.len())),
        _ => lower,
    };
    let mut collapsed = String::with_capacity(q.len());
    for c in q.chars() {
        if !(c == '/' && collapsed.ends_with('/')) {
            collapsed.push(c);
        }
    }
    let key = &r.repo_key;
    let name = &r.repo_name;
    collapsed == *key
        || collapsed.starts_with(&format!("{key}/"))
        || collapsed.contains(&format!("/{name}/"))
        || collapsed.ends_with(&format!("/{name}"))
}

/// `p` without its trailing dots and colons (`p.replace(/[.:]+$/, '')`).
fn strip_end(p: &str) -> &str {
    p.trim_end_matches(['.', ':'])
}

/// `opens(p)`: a file the owner opens himself.
fn opens(p: &str) -> bool {
    OPEN_EXT.contains(&extname(strip_end(p)).to_lowercase().as_str())
}

/// `findLabels(R, s, mode)`.
#[must_use]
pub fn find_labels(r: &Rules, s: &str, mode: Mode) -> Found {
    if s.is_empty() {
        return Found::default();
    }
    let s = replace(&chars(s), url, |_| " ".to_owned());
    let ids = all(&s, |s, i| id(s, i, &r.writers));
    let strings: Vec<char> = match mode {
        Mode::Text => s.clone(),
        Mode::Data => {
            let lits: Vec<String> = matches(&s, quoted)
                .into_iter()
                .map(|(a, b)| text(&s, a, b))
                .collect();
            chars(&lits.join("\n"))
        }
    };
    let units = all(&strings, |s, i| unit(s, i, &r.names));
    let mut paths: Vec<String> = all(&strings, abs)
        .into_iter()
        .filter(|p| in_repo(r, p) && !opens(p))
        .collect();
    if !r.tops.is_empty() {
        paths.extend(
            all(&strings, |s, i| rel(s, i, &r.tops))
                .into_iter()
                .filter(|p| !opens(p)),
        );
    }
    let mut found = Found::default();
    if mode == Mode::Text {
        for p in all(&s, bare) {
            if !paths.iter().any(|q| q.contains(p.as_str())) {
                paths.push(p);
            }
        }
        found.money = uniq(all(&s, money));
        found.nopaper = uniq(all(&s, nopaper));
    }
    found.ids = uniq(ids);
    found.units = uniq(units);
    found.paths = uniq(paths.iter().map(|p| strip_end(p).to_owned()).collect());
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Rules {
        Rules {
            writers: vec!["bp".to_owned()],
            names: vec![chars("replay-L6"), chars("L6"), chars("L8")],
            tops: vec![chars("research-tree"), chars("library"), chars("CLAUDE.md")],
            repo_key: "c:/users/u/harness-engineering".to_owned(),
            repo_name: "harness-engineering".to_owned(),
        }
    }

    fn text_of(s: &str) -> Found {
        find_labels(&rules(), s, Mode::Text)
    }

    #[test]
    fn ids_of_every_form_and_of_a_writer_are_found() {
        let f = text_of("See x13-0117, d3c-0403, x120-0400, bp-0001 and ab-0001 or r57-00561.");
        assert_eq!(f.ids, ["x13-0117", "d3c-0403", "x120-0400", "bp-0001"]);
    }

    #[test]
    fn a_unit_name_is_found_only_as_a_whole_word() {
        let f = text_of("L8 runs; L6 waits; xL6 and L6-b and L6_x do not count; T8-CEIL-2 does.");
        assert_eq!(f.units, ["L8", "L6", "T8-CEIL-2"]);
    }

    #[test]
    fn a_top_session_unit_with_a_lower_case_tail_is_not_a_unit() {
        assert!(text_of("T8-Ceil").units.is_empty());
    }

    #[test]
    fn relative_alias_and_bare_paths_are_found_and_trimmed() {
        let f = text_of("Read H/research-tree/build/A.md: then CLAUDE.md. Also library/x.drawio.");
        assert_eq!(f.paths, ["H/research-tree/build/A.md", "CLAUDE.md"]);
    }

    #[test]
    fn an_absolute_path_counts_only_inside_the_repository() {
        let f = text_of(
            "C:\\Users\\u\\harness-engineering\\x.txt and C:/tmp/y.txt and /c/users/u/harness-engineering/t.mjs",
        );
        assert_eq!(
            f.paths,
            [
                "C:\\Users\\u\\harness-engineering\\x.txt",
                "/c/users/u/harness-engineering/t.mjs"
            ]
        );
    }

    #[test]
    fn urls_are_removed_before_the_search() {
        assert!(!text_of("https://x.org/library/INDEX.md and FILE://a/r57-0001").any());
    }

    #[test]
    fn a_bare_name_backs_off_to_an_earlier_extension() {
        assert_eq!(
            all(&chars("a.md.-x b.json-c x.md-y c.md.jsonx"), bare),
            ["a.md", "b.json", "x.md"]
        );
    }

    #[test]
    fn money_takes_signs_codes_and_words_but_not_tokens() {
        let f = text_of("It cost $ 12, 3€, usd5, 7 EUR, 2 dollars and 8.6 M tokens.");
        assert_eq!(f.money, ["$ 1", "3€", "usd5", "7 EUR", "2 dollars"]);
    }

    #[test]
    fn in_no_paper_and_its_forms_are_found() {
        let f =
            text_of("It is in no papers. By  no study. No publication has it. within no paper.");
        assert_eq!(
            f.nopaper,
            ["in no papers", "By  no study", "No publication has"]
        );
    }

    #[test]
    fn data_mode_reads_units_and_paths_inside_strings_only() {
        let f = find_labels(
            &rules(),
            "L6; x = \"L8 library/a.md\"; y = 'it\\'s'",
            Mode::Data,
        );
        assert_eq!(
            (f.units, f.paths),
            (vec!["L8".to_owned()], vec!["library/a.md".to_owned()])
        );
    }

    #[test]
    fn describe_names_the_first_six_and_counts_the_rest() {
        let f = Found {
            ids: (1..=8).map(|n| format!("r57-000{n}")).collect(),
            ..Found::default()
        };
        assert_eq!(
            f.describe(),
            "record ids (r57-0001, r57-0002, r57-0003, r57-0004, r57-0005, r57-0006 and 2 more)"
        );
    }
}
