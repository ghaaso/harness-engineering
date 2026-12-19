//! What a helper start is and what it names, read as `creep-gate.mjs` reads it: its kind, whether it is a review,
//! a repair round, whether its findings are breaking, the piece of work its prompt names, the deliverable a message
//! states and the owner's record a prompt names.
//!
//! Level 3 takes std, serde, serde_json and thiserror only (FAILURE-MODES.md FM-26), so every pattern of the hook is
//! matched here by hand. JavaScript patterns without the `u` flag are ASCII in `\b`, `\d`, `[a-z]` and in what `i`
//! folds; `\s` is JavaScript's white space. The matchers keep that: letters are compared with
//! `eq_ignore_ascii_case`, boundaries with [`is_word`] (ASCII word characters), white space with `js::is_space`.

use crate::shared::context::Kit;
use crate::shared::guard;
use crate::shared::js;
use crate::shared::paths;
use std::path::{Path, PathBuf};

/// Kinds of job that build or fetch: a description of one of these kinds is not a review whatever words it holds.
const NOT_REVIEW: [&str; 6] = [
    "build",
    "build-invariant",
    "locate",
    "extract",
    "collect",
    "orchestrate",
];

/// `WORDS` spelled out: every word its alternatives match, each between ASCII word boundaries, in any ASCII case.
const REVIEW_WORDS: [&str; 32] = [
    "review",
    "reviews",
    "reviewed",
    "reviewing",
    "reviewer",
    "reviewers",
    "critique",
    "critiques",
    "audit",
    "audits",
    "audited",
    "auditing",
    "verify",
    "verifies",
    "verified",
    "verifying",
    "verification",
    "check",
    "checks",
    "checked",
    "checking",
    "checker",
    "adversarial",
    "lens",
    "lenses",
    "refute",
    "refutes",
    "refuted",
    "refuting",
    "refutation",
    "blind-check",
    "blind check",
];

/// The hook's patterns. They are matched by hand (no `regex` at level 3, FM-26), so there is nothing to compile.
#[derive(Debug, Clone, Copy, Default)]
pub struct Patterns;

impl Patterns {
    /// The patterns.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// `isReview(d, p)`: kind refute (in the description or "kind refute" in the prompt), or a review word in a
    /// description whose kind does not build or fetch.
    #[must_use]
    pub fn is_review(&self, desc: &str, prompt: &str) -> bool {
        let k = kind_of(desc);
        if k == "refute" || kind_refute(prompt) {
            return true;
        }
        !NOT_REVIEW.contains(&k.as_str()) && any_word(desc, &REVIEW_WORDS)
    }

    /// `FOLD.test(text)`: `/\b(fold|fix(?:ing)?\s+(?:the\s+)?findings|address(?:ing)?\s+(?:the\s+)?findings)\b/i`.
    #[must_use]
    pub fn is_fold(&self, text: &str) -> bool {
        word_starts(text).any(|at| {
            text.get(at..).is_some_and(|rest| {
                strip_ascii_ci(rest, "fold").is_some_and(ends_word)
                    || findings_after(rest, "fix")
                    || findings_after(rest, "address")
            })
        })
    }

    /// `/\b(fix|repair)\s+round\b/i.test(desc)`.
    #[must_use]
    pub fn is_fix_round(&self, desc: &str) -> bool {
        word_starts(desc).any(|at| {
            desc.get(at..).is_some_and(|rest| {
                ["fix", "repair"].iter().any(|verb| {
                    strip_ascii_ci(rest, verb)
                        .and_then(spaces1)
                        .and_then(|r| strip_ascii_ci(r, "round"))
                        .is_some_and(ends_word)
                })
            })
        })
    }

    /// Every repository path in `text`, in order (`text.matchAll(PATH_RE)`, with
    /// `` PATH_RE = /[A-Za-z0-9_.:-]+(?:[\\/][A-Za-z0-9_.-]+)+\.[A-Za-z0-9]{1,6}\b/g ``).
    pub fn paths_in<'t>(&self, text: &'t str) -> impl Iterator<Item = &'t str> {
        PathMatches { text, at: 0 }
    }

    /// The agent id and the file's kind (`meta.json` or `jsonl`) of a file in a session's `subagents` folder:
    /// `/^agent-(.+)\.(meta\.json|jsonl)$/`, where `.` is any character but a line end.
    #[must_use]
    pub fn agent_file<'n>(&self, name: &'n str) -> Option<(&'n str, &'n str)> {
        let rest = name.strip_prefix("agent-")?;
        let (id, kind) = match rest.strip_suffix(".meta.json") {
            Some(id) => (id, "meta.json"),
            None => (rest.strip_suffix(".jsonl")?, "jsonl"),
        };
        let line_end = |c: char| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}');
        (!id.is_empty() && !id.contains(line_end)).then_some((id, kind))
    }
}

/// `/\bkind\s+refute\b/i.test(prompt)`.
fn kind_refute(prompt: &str) -> bool {
    word_starts(prompt).any(|at| {
        prompt
            .get(at..)
            .and_then(|rest| strip_ascii_ci(rest, "kind"))
            .and_then(spaces1)
            .and_then(|r| strip_ascii_ci(r, "refute"))
            .is_some_and(ends_word)
    })
}

/// `verb(?:ing)?\s+(?:the\s+)?findings\b` at the start of `rest` (a word start), in any ASCII case.
fn findings_after(rest: &str, verb: &str) -> bool {
    let Some(after) = strip_ascii_ci(rest, verb) else {
        return false;
    };
    [strip_ascii_ci(after, "ing"), Some(after)]
        .into_iter()
        .flatten()
        .filter_map(spaces1)
        .any(|r| {
            let with_the = strip_ascii_ci(r, "the")
                .and_then(spaces1)
                .and_then(|t| strip_ascii_ci(t, "findings"))
                .is_some_and(ends_word);
            with_the || strip_ascii_ci(r, "findings").is_some_and(ends_word)
        })
}

/// One or more white-space characters (JavaScript's `\s+`) taken off the front of `text`; `None` when there is none.
fn spaces1(text: &str) -> Option<&str> {
    let rest = text.trim_start_matches(js::is_space);
    (rest.len() < text.len()).then_some(rest)
}

/// The byte offsets of `text` where an ASCII `\b` opens a word: a word character with none before it.
fn word_starts(text: &str) -> impl Iterator<Item = usize> + '_ {
    let mut before_is_word = false;
    text.char_indices().filter_map(move |(at, c)| {
        let opens = is_word(c) && !before_is_word;
        before_is_word = is_word(c);
        opens.then_some(at)
    })
}

/// An ASCII `\b` after a word that ends in a word character: `rest` (the text after it) does not go on with one.
fn ends_word(rest: &str) -> bool {
    !rest.chars().next().is_some_and(is_word)
}

/// One of `words` stands in `text` between ASCII word boundaries, in any ASCII case (every word starts and ends with
/// a letter).
fn any_word(text: &str, words: &[&str]) -> bool {
    word_starts(text).any(|at| {
        text.get(at..).is_some_and(|rest| {
            words
                .iter()
                .any(|w| strip_ascii_ci(rest, w).is_some_and(ends_word))
        })
    })
}

/// `[A-Za-z0-9_.:-]`: what a path's first part is made of.
fn in_head(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b':' | b'-')
}

/// `[A-Za-z0-9_.-]`: what each later part is made of.
fn in_part(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-')
}

/// The end of the run of bytes that `keep` takes, from `from`.
fn run_end(bytes: &[u8], from: usize, keep: fn(u8) -> bool) -> usize {
    let n = bytes
        .get(from..)
        .map_or(0, |r| r.iter().take_while(|&&b| keep(b)).count());
    from.saturating_add(n)
}

/// The end of `\.[A-Za-z0-9]{1,6}\b` with its dot at `dot`, if it matches there.
fn ext_end(bytes: &[u8], dot: usize) -> Option<usize> {
    if bytes.get(dot) != Some(&b'.') {
        return None;
    }
    let from = dot.saturating_add(1);
    let end = run_end(bytes, from, |b| b.is_ascii_alphanumeric());
    let n = end.saturating_sub(from);
    ((1..=6).contains(&n) && bytes.get(end) != Some(&b'_')).then_some(end)
}

/// The end of a `PATH_RE` match that starts at `start`, with the regex's backtracking order: the first part takes its
/// whole run (a separator must follow it); the parts `[\\/][A-Za-z0-9_.-]+` are taken as many as there are, then the
/// last part that can end in `.ext` does, at its longest such prefix (all classes are ASCII, so byte offsets are
/// JavaScript's positions).
fn path_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut at = run_end(bytes, start, in_head);
    if at == start {
        return None;
    }
    let mut parts: Vec<(usize, usize)> = Vec::new();
    while bytes.get(at).is_some_and(|&b| b == b'/' || b == b'\\') {
        let from = at.saturating_add(1);
        let end = run_end(bytes, from, in_part);
        if end == from {
            break;
        }
        parts.push((from, end));
        at = end;
    }
    // A part's `+` keeps at least one byte before the dot, and its whole run is followed by a separator or by
    // something that is not a dot, so the dot lies strictly inside the run.
    parts.iter().rev().find_map(|&(from, end)| {
        (from.saturating_add(1)..end)
            .rev()
            .find_map(|dot| ext_end(bytes, dot))
    })
}

/// The matches of `PATH_RE` in a text, left to right, each search starting where the last match ended.
struct PathMatches<'t> {
    /// The text searched.
    text: &'t str,
    /// Where the next search starts (`lastIndex`).
    at: usize,
}

impl<'t> Iterator for PathMatches<'t> {
    type Item = &'t str;

    fn next(&mut self) -> Option<&'t str> {
        let bytes = self.text.as_bytes();
        let mut i = self.at;
        while i < bytes.len() {
            if !bytes.get(i).copied().is_some_and(in_head) {
                i = i.saturating_add(1);
                continue;
            }
            if let Some(end) = path_end(bytes, i) {
                self.at = end;
                return self.text.get(i..end);
            }
            // Every start inside the same run of the first part's bytes reaches the same separator and fails the
            // same way.
            i = run_end(bytes, i, in_head);
        }
        self.at = bytes.len();
        None
    }
}

/// A word character of an ASCII `\b`.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `kindOf(d)`: the kind named before a colon at the start of a description, in lower case; empty for none.
#[must_use]
pub fn kind_of(desc: &str) -> String {
    let rest = desc.trim_start_matches(js::is_space);
    if !rest.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return String::new();
    }
    let end = rest
        .find(|c: char| !(c.is_ascii_alphabetic() || c == '-'))
        .unwrap_or(rest.len());
    let (name, after) = rest.split_at_checked(end).unwrap_or((rest, ""));
    if after.trim_start_matches(js::is_space).starts_with(':') {
        name.to_ascii_lowercase()
    } else {
        String::new()
    }
}

/// `/(?<!non-)(?<!non )\bbreaking\b/i.test(prompt)`: the findings are said to be breaking.
#[must_use]
pub fn breaking(prompt: &str) -> bool {
    let low = prompt.to_ascii_lowercase();
    low.match_indices("breaking").any(|(at, word)| {
        let before = low.get(..at).unwrap_or("");
        let after = low.get(at.saturating_add(word.len())..).unwrap_or("");
        !before.chars().next_back().is_some_and(is_word)
            && !after.chars().next().is_some_and(is_word)
            && !before.ends_with("non-")
            && !before.ends_with("non ")
    })
}

/// `REVIEW_NAME.test(path)`: a path that says refute, review, critique, audit, verdict or findings.
#[must_use]
pub fn is_review_name(path: &str) -> bool {
    let low = path.to_ascii_lowercase();
    [
        "refute", "review", "critique", "audit", "verdict", "findings",
    ]
    .iter()
    .any(|w| low.contains(w))
}

/// The byte offsets where a line starts for JavaScript's multi-line `^`: 0 and after each `\n`, `\r`, U+2028 and
/// U+2029.
fn line_starts(text: &str) -> impl Iterator<Item = usize> + '_ {
    std::iter::once(0).chain(
        text.char_indices()
            .filter(|&(_, c)| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
            .map(|(i, c)| i.saturating_add(c.len_utf8())),
    )
}

/// `text` without its first `word.len()` bytes when they are `word` in any ASCII case.
fn strip_ascii_ci<'t>(text: &'t str, word: &str) -> Option<&'t str> {
    let head = text.get(..word.len())?;
    if head.eq_ignore_ascii_case(word) {
        text.get(word.len()..)
    } else {
        None
    }
}

/// The path of `` /^[\s>*#-]*deliverable\s*:\s*`?([^\s`'",;]+)/im `` in `text`, from its first match.
#[must_use]
pub fn deliverable_of(text: &str) -> Option<&str> {
    line_starts(text).find_map(|at| {
        let rest = text
            .get(at..)?
            .trim_start_matches(|c: char| js::is_space(c) || matches!(c, '>' | '*' | '#' | '-'));
        let rest = strip_ascii_ci(rest, "deliverable")?;
        let rest = rest.trim_start_matches(js::is_space).strip_prefix(':')?;
        let rest = rest.trim_start_matches(js::is_space);
        let rest = rest.strip_prefix('`').unwrap_or(rest);
        let end = rest
            .find(|c: char| js::is_space(c) || matches!(c, '`' | '\'' | '"' | ',' | ';'))
            .unwrap_or(rest.len());
        rest.get(..end).filter(|p| !p.is_empty())
    })
}

/// The record id of `/^\s*owner:\s*(r57-\d{4})\b/m` in a prompt, from its first match.
#[must_use]
pub fn owner_id(prompt: &str) -> Option<&str> {
    line_starts(prompt).find_map(|at| {
        let rest = prompt
            .get(at..)?
            .trim_start_matches(js::is_space)
            .strip_prefix("owner:")?
            .trim_start_matches(js::is_space);
        let id = rest.get(..8)?;
        let digits = id.strip_prefix("r57-")?;
        let next = rest.get(8..)?.chars().next();
        (digits.bytes().all(|b| b.is_ascii_digit()) && !next.is_some_and(is_word)).then_some(id)
    })
}

/// Where paths are read from: the root (the project in kit mode, else `CREEP_GATE_ROOT` or the clone) and kit mode.
#[derive(Debug)]
pub struct Place<'k> {
    /// `ROOT`.
    pub root: PathBuf,
    /// `ROOTS`: the root (and in kit mode its real path) with forward slashes, in lower case, with a final `/`.
    roots: Vec<String>,
    /// Kit mode's folders, with `--harness-kit`.
    pub kit: Option<&'k Kit>,
}

impl<'k> Place<'k> {
    /// The place for a root and kit mode.
    #[must_use]
    pub fn new(root: PathBuf, kit: Option<&'k Kit>) -> Self {
        let mut all = vec![root.clone()];
        if kit.is_some() {
            all.push(guard::real_of(&root));
        }
        let roots = all
            .iter()
            .map(|r| format!("{}/", paths::slashes(r).to_lowercase()))
            .collect();
        Self { root, roots, kit }
    }

    /// `norm(p)`: forward slashes, lower case, the root taken off the front, a leading `./` dropped.
    #[must_use]
    pub fn norm(&self, p: &str) -> String {
        let mut s = p.replace('\\', "/").to_lowercase();
        let hit = if self.kit.is_some() {
            self.roots.iter().find(|r| s.starts_with(r.as_str()))
        } else {
            self.roots.first().filter(|r| s.starts_with(r.as_str()))
        };
        if let Some(r) = hit {
            s = s.get(r.len()..).unwrap_or("").to_owned();
        } else if self.kit.is_some() && (s.starts_with('/') || is_drive_path(&s)) {
            // An absolute path through another link to the project.
            if let Some(rel) = paths::under(Path::new(p), &self.root) {
                s = rel.to_lowercase();
            }
        }
        match s.strip_prefix("./") {
            Some(rest) => rest.to_owned(),
            None => s,
        }
    }

    /// `isBrief(p)`: a path in a `brief/` or `briefs/` folder, or a file whose name holds `brief` and ends `.md`.
    #[must_use]
    pub fn is_brief(&self, p: &str) -> bool {
        let n = self.norm(p);
        let in_folder = ["brief/", "briefs/"]
            .iter()
            .any(|f| n.starts_with(f) || n.contains(&format!("/{f}")));
        let named = n.strip_suffix(".md").is_some_and(|stem| {
            let name = stem.rsplit('/').next().unwrap_or(stem);
            name.contains("brief")
        });
        in_folder || named
    }

    /// `isContext(p)`: a record-book file, or `CLAUDE.md`, `AGENTS.md`, `START-HERE.md`, `INDEX.md` anywhere.
    #[must_use]
    pub fn is_context(&self, p: &str) -> bool {
        let n = self.norm(p);
        n.starts_with("library/")
            || ["claude.md", "agents.md", "start-here.md", "index.md"]
                .iter()
                .any(|f| n == *f || n.ends_with(&format!("/{f}")))
    }

    /// `targetOf(prompt)`: the first path in the prompt that is not a brief or a context file, else the first such
    /// path in a brief the prompt names; `None` when there is none.
    #[must_use]
    pub fn target_of(&self, rx: &Patterns, prompt: &str) -> Option<String> {
        let ps: Vec<&str> = rx
            .paths_in(prompt)
            .filter(|p| !self.is_context(p))
            .collect();
        if let Some(t) = ps.iter().find(|p| !self.is_brief(p)) {
            return Some(self.norm(t));
        }
        for b in ps.iter().filter(|p| self.is_brief(p)) {
            for f in self.brief_files(b) {
                let text = read_text(&f);
                let found = rx
                    .paths_in(&text)
                    .find(|p| !self.is_brief(p) && !self.is_context(p));
                if let Some(bt) = found {
                    return Some(self.norm(bt));
                }
            }
        }
        None
    }

    /// The files a brief named in a prompt may be.
    fn brief_files(&self, b: &str) -> Vec<PathBuf> {
        if is_drive_path(b) {
            return vec![PathBuf::from(b)];
        }
        match self.kit {
            Some(k) => {
                let name = Path::new(b)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                vec![
                    paths::resolve(&self.root, &[b]),
                    paths::resolve(&k.state, &[b]),
                    paths::resolve(&k.briefs, &[&name]),
                ]
            }
            None => vec![
                paths::resolve(&self.root, &[b]),
                paths::resolve(&self.root, &["research-tree", "build", b]),
            ],
        }
    }
}

/// A path that starts with a drive letter and a colon (`/^[A-Za-z]:/`).
fn is_drive_path(s: &str) -> bool {
    let mut b = s.bytes();
    b.next().is_some_and(|c| c.is_ascii_alphabetic()) && b.next() == Some(b':')
}

/// `readFileSync(p, 'utf8')` in a `try`: the text, or empty when it cannot be read.
#[must_use]
pub fn read_text(p: &Path) -> String {
    std::fs::read(p)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    // The expected values below were printed by node 24 running the hook's own patterns on the same texts.

    fn paths(text: &str) -> Vec<&str> {
        Patterns::new().paths_in(text).collect()
    }

    #[test]
    fn paths_are_found_as_path_re_finds_them() {
        assert_eq!(
            paths("see C:\\Users\\x\\a.md and docs/b/c.tar.gz."),
            ["C:\\Users\\x\\a.md", "docs/b/c.tar.gz"]
        );
        assert_eq!(paths("a/b.md.x/c.txt"), ["a/b.md.x/c.txt"]);
        assert_eq!(paths("x/y.toolongext z/w.abcdef"), ["z/w.abcdef"]);
        assert_eq!(paths("p/q.md_ r/s.md-t"), ["r/s.md"]);
        assert_eq!(paths("a:b/c/d.e/f"), ["a:b/c/d.e"]);
        assert_eq!(paths("..\\..\\x.rs"), ["..\\..\\x.rs"]);
        assert_eq!(paths("a/b.c.d/e"), ["a/b.c.d"]);
        assert_eq!(paths("x/y.12345678 x/y.1a"), ["x/y.1a"]);
        assert_eq!(
            paths("foo/bar.md/baz qux:/a/b.c"),
            ["foo/bar.md", "qux:/a/b.c"]
        );
        assert_eq!(paths("C:/x/y.z\u{2028}k/l.m"), ["C:/x/y.z", "k/l.m"]);
        assert_eq!(paths("w/x.y_z/q.rs"), ["w/x.y_z/q.rs"]);
        assert_eq!(paths("-:./..md"), ["-:./..md"]);
    }

    #[test]
    fn no_path_is_found_where_path_re_finds_none() {
        for text in ["\u{FC}n\u{EF}/x.md \u{E9}/\u{F6}.js", "a/.b", "a//b.md", ""] {
            assert!(paths(text).is_empty(), "{text:?}");
        }
    }

    #[test]
    fn review_words_match_as_words_does() {
        let r = Patterns::new();
        for (desc, want) in [
            ("analyse: CHECK it", true),
            ("rechecked", false),
            ("checker_x", false),
            ("blind check", true),
            ("blind-check", true),
            ("Reviewers.", true),
            ("audits-2", true),
            ("verification", true),
            ("verifyx", false),
            ("lenses", true),
            ("refutation", true),
            ("critique", true),
            ("x_review", false),
            ("review\u{E9}", true),
        ] {
            assert_eq!(r.is_review(desc, ""), want, "{desc:?}");
        }
    }

    #[test]
    fn fold_fix_round_and_kind_refute_match_as_the_hook_does() {
        let r = Patterns::new();
        for (text, want) in [
            ("fold", true),
            ("unfold", false),
            ("Fixing  the\tfindings", true),
            ("fix thefindings", false),
            ("fix findings_", false),
            ("address the findings", true),
            ("addressing findings now", true),
            ("folded", false),
            ("fix\u{A0}the findings", true),
            ("fix the the findings", false),
        ] {
            assert_eq!(r.is_fold(text), want, "{text:?}");
        }
        for (text, want) in [
            ("fix round", true),
            ("Repair\u{3000}ROUND", true),
            ("fixround", false),
            ("fix rounds", false),
            ("xfix round", false),
        ] {
            assert_eq!(r.is_fix_round(text), want, "{text:?}");
        }
        for (text, want) in [
            ("kind refute", true),
            ("KIND\t refute.", true),
            ("kindrefute", false),
            ("kind refuted", false),
            ("akind refute", false),
        ] {
            assert_eq!(r.is_review("analyse: x", text), want, "{text:?}");
        }
    }

    #[test]
    fn agent_files_are_named_as_the_hook_reads_them() {
        let r = Patterns::new();
        assert_eq!(r.agent_file("agent-a1.jsonl"), Some(("a1", "jsonl")));
        assert_eq!(
            r.agent_file("agent-a.b.meta.json"),
            Some(("a.b", "meta.json"))
        );
        assert_eq!(
            r.agent_file("agent-x.meta.jsonl"),
            Some(("x.meta", "jsonl"))
        );
        for name in [
            "agent-.jsonl",
            "agent-x\ny.jsonl",
            "agent-x.JSONL",
            "xagent-a.jsonl",
        ] {
            assert_eq!(r.agent_file(name), None, "{name:?}");
        }
    }

    #[test]
    fn kind_is_read_before_the_colon_in_ascii_only() {
        assert_eq!(kind_of("  Build-Invariant : x"), "build-invariant");
        assert_eq!(kind_of("\u{FEFF}refute: x"), "refute");
        assert_eq!(kind_of("\u{85}refute: x"), "");
        assert_eq!(kind_of("no colon here"), "");
    }

    #[test]
    fn review_words_fold_only_ascii_letters() {
        let r = Patterns::new();
        assert!(r.is_review("analyse: CHECK the page", ""));
        // The Kelvin sign and the long s fold to k and s in Unicode, not in a JavaScript pattern without `u`.
        assert!(!r.is_review("analyse: chec\u{212A} the page", ""));
        assert!(!r.is_review("analyse: lense\u{17F}", ""));
        assert!(!r.is_review("build: check the page", ""));
        assert!(r.is_review("build: x", "kind  refute"));
    }

    #[test]
    fn breaking_is_not_counted_after_non() {
        assert!(breaking("Fold the breaking findings"));
        assert!(!breaking("Fold the non-breaking findings"));
        assert!(!breaking("Fold the NON BREAKING findings"));
        assert!(!breaking("unbreaking"));
        assert!(breaking("non-breaking, and one breaking"));
    }

    #[test]
    fn deliverable_line_is_found_at_any_line_start() {
        assert_eq!(
            deliverable_of("Build it.\r> **Deliverable:** x"),
            Some("**")
        );
        assert_eq!(
            deliverable_of("Build it.\u{2028}- Deliverable : `docs/x/page.html`, then"),
            Some("docs/x/page.html")
        );
        assert_eq!(deliverable_of("say deliverable: x"), None);
        assert_eq!(deliverable_of("deliverable: ``x"), None);
    }

    #[test]
    fn owner_record_id_needs_four_digits_and_a_boundary() {
        assert_eq!(owner_id("x\n  owner: r57-0071\nmore"), Some("r57-0071"));
        assert_eq!(owner_id("owner: r57-00712"), None);
        assert_eq!(owner_id("Owner: r57-0071"), None);
    }

    #[test]
    fn a_brief_is_a_briefs_folder_or_a_brief_markdown_file() {
        let p = Place::new(paths::cwd().join("root"), None);
        assert!(p.is_brief("research-tree/build/briefs/X.md"));
        assert!(p.is_brief("docs/MY-BRIEF-2.md"));
        assert!(!p.is_brief("docs/brief-notes/x.md"));
        assert!(p.is_context("library/INDEX.md"));
        assert!(p.is_context("x/CLAUDE.md"));
    }
}
