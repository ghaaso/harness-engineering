//! Inline code: the JavaScript's `checkCode`, `execCalls`, `splitArgs` and `evalArg`, with hand matchers for its
//! regular expressions `CALL_RE`, `EXEC_RE` and the assignments of `checkCode`.

use super::super::Call;
use super::super::protect::Mode;
use super::super::shell::judge::{self, Judge, World};
use super::super::shell::lexer::Shell;
use super::{Halt, Lang, Step, check, cut_utf16, dyn_refusal, word};
use crate::shared::js;
use std::collections::HashMap;
use std::path::Path;

/// The names a value is known by in the code read so far (the JavaScript's `consts`).
pub(super) type Consts = HashMap<String, String>;

/// The longest inline code read (`code.length > 200000` is passed over).
const LIMIT: usize = 200_000;

/// `\w` without the `u` flag.
const fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `(?<![\w$])` at `p`.
fn free_before(code: &[char], p: usize) -> bool {
    p.checked_sub(1)
        .and_then(|b| code.get(b))
        .is_none_or(|&c| !(is_word(c) || c == '$'))
}

/// Whether `code` holds `lit` at `p`; with `fold`, ASCII letters in either case (the `i` flag without `u`).
fn holds(code: &[char], p: usize, lit: &str, fold: bool) -> bool {
    let mut k = p;
    for l in lit.chars() {
        let Some(&c) = code.get(k) else { return false };
        let same = if fold {
            c.eq_ignore_ascii_case(&l)
        } else {
            c == l
        };
        if !same {
            return false;
        }
        k = k.saturating_add(1);
    }
    true
}

/// `\s*` from `p`: the first index after the white space.
fn spaces(code: &[char], p: usize) -> usize {
    let mut k = p;
    while code.get(k).is_some_and(|&c| js::is_space(c)) {
        k = k.saturating_add(1);
    }
    k
}

/// `lit\s*\(` at `p`: the index after the `(`.
fn call_at(code: &[char], p: usize, lit: &str, fold: bool) -> Option<usize> {
    if !holds(code, p, lit, fold) {
        return None;
    }
    let k = spaces(code, p.saturating_add(lit.chars().count()));
    (code.get(k) == Some(&'(')).then(|| k.saturating_add(1))
}

fn text(code: &[char], from: usize, to: usize) -> String {
    code.get(from..to)
        .map(|x| x.iter().collect())
        .unwrap_or_default()
}

/// The JavaScript's `splitArgs(code, k)` with `k` just after `(`: the text of each argument up to the matching `)`
/// (or the end of the code).
pub(super) fn split_args(code: &[char], from: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut q: Option<char> = None;
    let mut start = from;
    let mut k = from;
    while let Some(&ch) = code.get(k) {
        if let Some(open) = q {
            if ch == '\\' {
                k = k.saturating_add(1);
            } else if ch == open {
                q = None;
            }
            k = k.saturating_add(1);
            continue;
        }
        match ch {
            '\'' | '"' | '`' => q = Some(ch),
            '(' | '[' | '{' => depth = depth.saturating_add(1),
            ')' | ']' | '}' => {
                if depth == 0 {
                    out.push(text(code, start, k));
                    return out;
                }
                depth = depth.saturating_sub(1);
            }
            ',' if depth == 0 => {
                out.push(text(code, start, k));
                start = k.saturating_add(1);
            }
            _ => {}
        }
        k = k.saturating_add(1);
    }
    out.push(text(code, start, code.len()));
    out
}

/// `t.replace(/^[A-Za-z_]\w*\s*=(?!=)\s*/, '')`: a keyword argument's name taken off.
fn strip_keyword(t: &[char]) -> &[char] {
    if !t
        .first()
        .is_some_and(|&c| c.is_ascii_alphabetic() || c == '_')
    {
        return t;
    }
    let name_end = t.iter().position(|&c| !is_word(c)).unwrap_or(t.len());
    let eq = spaces(t, name_end);
    if t.get(eq) != Some(&'=') || t.get(eq.saturating_add(1)) == Some(&'=') {
        return t;
    }
    t.get(spaces(t, eq.saturating_add(1))..).unwrap_or_default()
}

/// `/^([rRbBuU]{0,2})(['"`])([\s\S]*)\2$/` with the body test and unescaping of `evalArg`.
fn literal(t: &[char], raw: bool) -> Option<String> {
    let n = t
        .iter()
        .take(2)
        .take_while(|c| "rRbBuU".contains(**c))
        .count();
    let q = *t.get(n).filter(|c| matches!(c, '\'' | '"' | '`'))?;
    let last = t.len().checked_sub(1)?;
    if last <= n || t.get(last) != Some(&q) {
        return None;
    }
    let body: String = t.get(n.saturating_add(1)..last)?.iter().collect();
    let barred = if q == '`' {
        body.contains("${")
    } else {
        body.contains('\0')
    };
    if barred {
        return None;
    }
    let prefix_raw = t
        .get(..n)
        .is_some_and(|p| p.iter().any(|c| *c == 'r' || *c == 'R'));
    if raw || prefix_raw {
        return Some(body);
    }
    // body.replace(/\\([\\'"`])/g, '$1')
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\'
            && let Some(&n) = chars
                .peek()
                .filter(|n| matches!(n, '\\' | '\'' | '"' | '`'))
        {
            out.push(n);
            chars.next();
            continue;
        }
        out.push(c);
    }
    Some(out)
}

/// `/^[A-Za-z_$][\w$]*$/`.
fn is_identifier(t: &[char]) -> bool {
    t.first()
        .is_some_and(|&c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && t.iter().all(|&c| is_word(c) || c == '$')
}

/// The prefixes of `path.join(...)`'s family, in the order the JavaScript's alternation tries them.
const JOIN_PREFIXES: [&str; 6] = [
    "path",
    "os.path",
    "posixpath",
    "ntpath",
    "[System.IO.Path]:",
    "[IO.Path]:",
];
/// `join|resolve|Path|Combine`.
const JOIN_NAMES: [&str; 4] = ["join", "resolve", "Path", "Combine"];

/// `/^(?:(?:path|os\.path|posixpath|ntpath|\[(?:System\.)?IO\.Path\]:)[.:]?)?(join|resolve|Path|Combine)\s*\(([\s\S]*)\)$/i`:
/// the text between the call's `(` and the `)` that ends `t`.
fn join_call(t: &[char]) -> Option<String> {
    let Some(&')') = t.last() else { return None };
    let close = t.len().saturating_sub(1);
    let mut starts: Vec<usize> = Vec::new();
    for pre in JOIN_PREFIXES {
        if holds(t, 0, pre, true) {
            let after = pre.chars().count();
            if t.get(after).is_some_and(|c| matches!(c, '.' | ':')) {
                starts.push(after.saturating_add(1));
            }
            starts.push(after);
        }
    }
    starts.push(0);
    for s in starts {
        for name in JOIN_NAMES {
            if let Some(open) = call_at(t, s, name, true)
                && open <= close
            {
                return Some(text(t, open, close));
            }
        }
    }
    None
}

/// The JavaScript's `evalArg(t, consts, raw, d)`: the value of a string literal, a known name, `__dirname`,
/// `process.cwd()` or a `join` of those, or `None`.
pub(super) fn eval_arg(t: Option<&str>, consts: &Consts, raw: bool, d: u32) -> Option<String> {
    let t = t?;
    if d > 4 {
        return None;
    }
    let all: Vec<char> = js::trim(t).chars().collect();
    let t = strip_keyword(&all);
    if let Some(v) = literal(t, raw) {
        return Some(v);
    }
    if is_identifier(t) {
        let name: String = t.iter().collect();
        if name == "__dirname" {
            return Some(".".to_owned());
        }
        return consts.get(&name).cloned();
    }
    if holds(t, 0, "process.cwd()", false) && t.len() == 13 {
        return Some(".".to_owned());
    }
    let body = join_call(t)?;
    let mut src: Vec<char> = body.chars().collect();
    src.push(')');
    let mut vals = Vec::new();
    for part in split_args(&src, 0) {
        vals.push(eval_arg(Some(&part), consts, raw, d.saturating_add(1))?);
    }
    Some(vals.join("/"))
}

/// One match of `EXEC_RE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Exec {
    /// Where the match starts.
    pub(super) start: usize,
    /// Just after its `(`.
    pub(super) end: usize,
    /// Its first group (`child_process.`, `cp.`) was there.
    pub(super) prefixed: bool,
    /// The function: `execSync`, `os.system`, `subprocess.run`, ...
    pub(super) name: &'static str,
}

/// `execSync|execFileSync|spawnSync|execFile|exec|spawn|os\.system|os\.popen|subprocess\.(?:run|call|check_call|check_output|Popen)|system`.
const EXEC_NAMES: [&str; 14] = [
    "execSync",
    "execFileSync",
    "spawnSync",
    "execFile",
    "exec",
    "spawn",
    "os.system",
    "os.popen",
    "subprocess.run",
    "subprocess.call",
    "subprocess.check_call",
    "subprocess.check_output",
    "subprocess.Popen",
    "system",
];

fn exec_name(code: &[char], p: usize) -> Option<(&'static str, usize)> {
    EXEC_NAMES
        .iter()
        .find_map(|n| call_at(code, p, n, false).map(|e| (*n, e)))
}

/// `(?:child_process['"]?\)?|\bcp|\bchildProcess)\s*\.\s*` at `p`: where the function's name may start, in the
/// order the expression tries them.
fn exec_prefixes(code: &[char], p: usize) -> Vec<usize> {
    let mut heads: Vec<usize> = Vec::new();
    if holds(code, p, "child_process", false) {
        let a = p.saturating_add(13);
        let quote = code.get(a).is_some_and(|c| matches!(c, '\'' | '"'));
        let b = if quote { a.saturating_add(1) } else { a };
        let paren = |k: usize| code.get(k) == Some(&')');
        if quote {
            if paren(b) {
                heads.push(b.saturating_add(1));
            }
            heads.push(b);
        }
        if paren(a) {
            heads.push(a.saturating_add(1));
        }
        heads.push(a);
    }
    // `\bcp`, `\bchildProcess`: the free start before them is a word boundary
    if holds(code, p, "cp", false) {
        heads.push(p.saturating_add(2));
    }
    if holds(code, p, "childProcess", false) {
        heads.push(p.saturating_add(12));
    }
    heads
        .into_iter()
        .filter_map(|h| {
            let dot = spaces(code, h);
            (code.get(dot) == Some(&'.')).then(|| spaces(code, dot.saturating_add(1)))
        })
        .collect()
}

/// The matches of `EXEC_RE` in `code`, each search starting where the last match ended.
pub(super) fn exec_matches(code: &[char]) -> Vec<Exec> {
    let mut out = Vec::new();
    let mut p = 0usize;
    while p < code.len() {
        if free_before(code, p) {
            let with_prefix = exec_prefixes(code, p)
                .into_iter()
                .find_map(|h| exec_name(code, h));
            let found = match with_prefix {
                Some((name, end)) => Some((name, end, true)),
                None => exec_name(code, p).map(|(name, end)| (name, end, false)),
            };
            if let Some((name, end, prefixed)) = found {
                out.push(Exec {
                    start: p,
                    end,
                    prefixed,
                    name,
                });
                p = end;
                continue;
            }
        }
        p = p.saturating_add(1);
    }
    out
}

/// What a file call of `CALL_RE` does to its arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Spec {
    /// The argument at each index, written in that mode.
    Args(&'static [(usize, Mode)]),
    /// `open`: the mode is read from the second argument.
    Open,
}

const OVER0: &[(usize, Mode)] = &[(0, Mode::Overwrite)];
const APP0: &[(usize, Mode)] = &[(0, Mode::Append)];
const DEL0: &[(usize, Mode)] = &[(0, Mode::Delete)];
const MOVE: &[(usize, Mode)] = &[(0, Mode::Delete), (1, Mode::Overwrite)];
const OVER1: &[(usize, Mode)] = &[(1, Mode::Overwrite)];

/// The file calls of `CALL_RE`'s first group in the order it tries them, with the JavaScript's `CALLS` entry.
const CALL_NAMES: [(&str, Spec); 36] = [
    ("os.remove", Spec::Args(DEL0)),
    ("os.unlink", Spec::Args(DEL0)),
    ("os.rmdir", Spec::Args(DEL0)),
    ("os.removedirs", Spec::Args(DEL0)),
    ("os.rename", Spec::Args(MOVE)),
    ("os.replace", Spec::Args(MOVE)),
    ("os.truncate", Spec::Args(OVER0)),
    ("shutil.rmtree", Spec::Args(DEL0)),
    ("shutil.move", Spec::Args(MOVE)),
    ("shutil.copy2", Spec::Args(OVER1)),
    ("shutil.copyfile", Spec::Args(OVER1)),
    ("shutil.copytree", Spec::Args(OVER1)),
    ("shutil.copy", Spec::Args(OVER1)),
    ("writeFileSync", Spec::Args(OVER0)),
    ("writeFile", Spec::Args(OVER0)),
    ("appendFileSync", Spec::Args(APP0)),
    ("appendFile", Spec::Args(APP0)),
    ("createWriteStream", Spec::Args(OVER0)),
    ("truncateSync", Spec::Args(OVER0)),
    ("truncate", Spec::Args(OVER0)),
    ("rmSync", Spec::Args(DEL0)),
    ("rmdirSync", Spec::Args(DEL0)),
    ("rmdir", Spec::Args(DEL0)),
    ("rm", Spec::Args(DEL0)),
    ("unlinkSync", Spec::Args(DEL0)),
    ("unlink", Spec::Args(DEL0)),
    ("renameSync", Spec::Args(MOVE)),
    ("rename", Spec::Args(MOVE)),
    ("copyFileSync", Spec::Args(OVER1)),
    ("copyFile", Spec::Args(OVER1)),
    ("cpSync", Spec::Args(OVER1)),
    ("cp", Spec::Args(OVER1)),
    ("symlinkSync", Spec::Args(OVER1)),
    ("symlink", Spec::Args(OVER1)),
    ("openSync", Spec::Open),
    ("open", Spec::Open),
];

/// The .NET calls of `CALL_RE`'s second group, after `::`.
const NET_NAMES: [(&str, &[(usize, Mode)]); 9] = [
    ("WriteAllText", OVER0),
    ("WriteAllLines", OVER0),
    ("WriteAllBytes", OVER0),
    ("AppendAllText", APP0),
    ("AppendAllLines", APP0),
    ("Delete", DEL0),
    ("Move", MOVE),
    ("Copy", OVER1),
    ("Replace", MOVE),
];

/// `write_text|write_bytes|unlink|rmdir|rename|replace` after `Path(...).`.
const PATH_METHODS: [&str; 6] = [
    "write_text",
    "write_bytes",
    "unlink",
    "rmdir",
    "rename",
    "replace",
];

/// One match of `CALL_RE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum FileCall {
    /// A call of the first or second group: its text as written (`m[1] || m[2]`), its entry and where its arguments
    /// start.
    Named {
        /// The name as written, `::` included.
        key: String,
        /// Its entry of `CALLS`.
        spec: Spec,
        /// Just after its `(`.
        end: usize,
    },
    /// `Path(...).method(`: the text inside `Path(...)`, the method in lower case and where its arguments start.
    Path {
        /// `m[3]`.
        inner: String,
        /// `m[4]`, lower case.
        method: String,
        /// Just after the method's `(`.
        end: usize,
    },
}

fn file_call_at(code: &[char], p: usize) -> Option<FileCall> {
    for (name, spec) in CALL_NAMES {
        if let Some(end) = call_at(code, p, name, true) {
            let key = text(code, p, p.saturating_add(name.chars().count()));
            return Some(FileCall::Named { key, spec, end });
        }
    }
    if holds(code, p, "::", false) {
        let at = p.saturating_add(2);
        for (name, args) in NET_NAMES {
            if let Some(end) = call_at(code, at, name, true) {
                let key = text(code, p, at.saturating_add(name.chars().count()));
                return Some(FileCall::Named {
                    key,
                    spec: Spec::Args(args),
                    end,
                });
            }
        }
    }
    if holds(code, p, "Path(", true) {
        let open = p.saturating_add(5);
        let rel = code
            .get(open..)?
            .iter()
            .position(|c| matches!(c, '(' | ')'))?;
        let close = open.saturating_add(rel);
        if code.get(close) != Some(&')') || code.get(close.saturating_add(1)) != Some(&'.') {
            return None;
        }
        let at = close.saturating_add(2);
        for m in PATH_METHODS {
            if let Some(end) = call_at(code, at, m, true) {
                return Some(FileCall::Path {
                    inner: text(code, open, close),
                    method: text(code, at, at.saturating_add(m.len())).to_ascii_lowercase(),
                    end,
                });
            }
        }
    }
    None
}

/// The matches of `CALL_RE` in `code`, each search starting where the last match ended.
pub(super) fn file_calls(code: &[char]) -> Vec<FileCall> {
    let mut out = Vec::new();
    let mut p = 0usize;
    while p < code.len() {
        if free_before(code, p)
            && let Some(m) = file_call_at(code, p)
        {
            p = match &m {
                FileCall::Named { end, .. } | FileCall::Path { end, .. } => *end,
            };
            out.push(m);
            continue;
        }
        p = p.saturating_add(1);
    }
    out
}

/// The identifier `[A-Za-z_]\w*` at `p` and the index after it.
fn ident_at(code: &[char], p: usize) -> Option<usize> {
    code.get(p)
        .filter(|c| c.is_ascii_alphabetic() || **c == '_')?;
    let rel = code
        .get(p..)?
        .iter()
        .position(|&c| !is_word(c))
        .unwrap_or_else(|| code.len().saturating_sub(p));
    Some(p.saturating_add(rel))
}

/// `([A-Za-z_][\w]*)\s*=(?!=)\s*([^;\n]+)` at `p`: the name, the value and the index after the value.
fn assignment_at(code: &[char], p: usize) -> Option<(String, String, usize)> {
    let name_end = ident_at(code, p)?;
    let eq = spaces(code, name_end);
    if code.get(eq) != Some(&'=') {
        return None;
    }
    let after = eq.saturating_add(1);
    if code.get(after) == Some(&'=') {
        return None;
    }
    // `\s*` gives back white space until `[^;\n]+` can take one character
    let mut v = spaces(code, after);
    loop {
        if code.get(v).is_some_and(|&c| c != ';' && c != '\n') {
            break;
        }
        if v <= after {
            return None;
        }
        v = v.saturating_sub(1);
    }
    let rel = code
        .get(v..)?
        .iter()
        .position(|&c| c == ';' || c == '\n')
        .unwrap_or_else(|| code.len().saturating_sub(v));
    let end = v.saturating_add(rel);
    Some((text(code, p, name_end), text(code, v, end), end))
}

/// The assignments of `checkCode`:
/// `/(?:\b(?:const|let|var)\s+|\$|(?:^|[;\n{])\s*)([A-Za-z_][\w]*)\s*=(?!=)\s*([^;\n]+)/g`, as (name, value).
pub(super) fn assignments(code: &[char]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut p = 0usize;
    while p < code.len() {
        let mut found: Option<(String, String, usize)> = None;
        let mut skip_to = p.saturating_add(1);
        // \b(?:const|let|var)\s+
        let boundary = p == 0 || code.get(p.saturating_sub(1)).is_some_and(|&c| !is_word(c));
        if boundary {
            for kw in ["const", "let", "var"] {
                if holds(code, p, kw, false) {
                    let s = p.saturating_add(kw.len());
                    let e = spaces(code, s);
                    if e > s {
                        found = assignment_at(code, e);
                    }
                    break;
                }
            }
        }
        // \$
        if found.is_none() && code.get(p) == Some(&'$') {
            found = assignment_at(code, p.saturating_add(1));
        }
        // (?:^|[;\n{])\s*
        if found.is_none() && p == 0 {
            found = assignment_at(code, spaces(code, 0));
        }
        if found.is_none() && code.get(p).is_some_and(|c| matches!(c, ';' | '\n' | '{')) {
            let e = spaces(code, p.saturating_add(1));
            found = assignment_at(code, e);
            // every start in the white space before `e` reaches `e` too, and fails there alike
            skip_to = skip_to.max(e);
        }
        match found {
            Some((name, value, end)) => {
                out.push((name, value));
                p = end;
            }
            None => p = skip_to,
        }
    }
    out
}

/// `value.replace(/[,)]\s*$/, '')`.
fn drop_close(value: &str) -> &str {
    let trimmed = value.trim_end_matches(js::is_space);
    trimmed.strip_suffix([',', ')']).unwrap_or(value)
}

/// `/^\s*\[([\s\S]*)\]\s*$/` and the values of its items: `None` when `t` is no list (the JavaScript's `null`),
/// `Some(None)` when an item has no value (its `undefined`).
fn list(t: Option<&str>, consts: &Consts, raw: bool) -> Option<Option<Vec<String>>> {
    let t = js::trim(t.unwrap_or_default());
    let inner = t.strip_prefix('[')?.strip_suffix(']')?;
    let mut src: Vec<char> = inner.chars().collect();
    src.push(')');
    let vals: Option<Vec<String>> = split_args(&src, 0)
        .iter()
        .filter(|x| !js::trim(x).is_empty())
        .map(|x| eval_arg(Some(x), consts, raw, 0))
        .collect();
    Some(vals)
}

/// `String(x || '').trim().slice(0, 60)`.
fn shown(x: Option<&String>) -> String {
    cut_utf16(js::trim(x.map(String::as_str).unwrap_or_default()), 60)
}

/// The JavaScript's `hitPath(p, mode, cwd, verb)`, asked of the guard's [`World`].
fn hit_path<W: World>(
    world: &mut W,
    call: &mut Call,
    p: &str,
    mode: Mode,
    cwd: &Path,
    verb: &str,
) -> Step<()> {
    check(world.hit(call, &word(p.to_owned()), mode, cwd, verb))
}

/// The JavaScript's `execCalls(code, cwd, lang)`: a command run from inline code is judged as a shell command; one
/// whose text cannot be read is refused when the command names the journal.
fn exec_calls<W: World>(
    world: &mut W,
    call: &mut Call,
    code: &[char],
    cwd: &Path,
    raw: bool,
) -> Step<()> {
    let consts = Consts::new();
    for m in exec_matches(code) {
        let before = m.start.checked_sub(1).and_then(|b| code.get(b));
        if ["exec", "spawn", "system"].contains(&m.name) && !m.prefixed && before == Some(&'.') {
            continue; // re.exec(...), not child_process
        }
        let argv = split_args(code, m.end);
        let first = argv.first().map(String::as_str);
        let words: Option<Vec<String>> = match list(first, &consts, raw) {
            Some(items) => items,
            None => eval_arg(first, &consts, raw, 0).and_then(|f| {
                let more = argv.get(1).filter(|a| {
                    ["execFileSync", "spawnSync", "execFile", "spawn"].contains(&m.name)
                        && !a.is_empty()
                        && !js::trim(a).starts_with('{')
                });
                match more {
                    Some(a) => list(Some(a), &consts, raw).flatten().map(|rest| {
                        let mut w = vec![f];
                        w.extend(rest);
                        w
                    }),
                    None => Some(vec![f]),
                }
            }),
        };
        let Some(words) = words else {
            if call.names_journal {
                return Err(Halt::Refuse(dyn_refusal(&format!(
                    "{}({}) in inline code",
                    m.name,
                    shown(argv.first())
                ))));
            }
            continue;
        };
        let line = match words.as_slice() {
            [one] => one.clone(),
            many => many
                .iter()
                .map(|x| ["'", &x.replace('\'', "'\\''"), "'"].concat())
                .collect::<Vec<_>>()
                .join(" "),
        };
        let mut judge = Judge {
            world: &mut *world,
            call: &mut *call,
        };
        if let Err(judge::Halt::Refuse(r)) = judge.judge_shell(&line, Shell::Sh, cwd, 1) {
            return Err(Halt::Refuse(r));
        }
    }
    Ok(())
}

/// The verb a refusal names for a file call of inline code.
fn verb_of(mode: Mode, key: &str) -> String {
    let what = match mode {
        Mode::Delete => "remove",
        Mode::Append => "append to",
        _ => "write",
    };
    format!(
        "{what} ({} in inline code)",
        key.strip_prefix("::").unwrap_or(key)
    )
}

/// The JavaScript's `checkCode(code, cwd, lang)`, each write asked of `world`.
pub(super) fn check_code<W: World>(
    world: &mut W,
    call: &mut Call,
    code: &str,
    cwd: &Path,
    lang: Lang,
) -> Step<()> {
    if code.is_empty() || js::len(code) > LIMIT {
        return Ok(());
    }
    let raw = lang == Lang::DotNet;
    let chars: Vec<char> = code.chars().collect();
    exec_calls(world, call, &chars, cwd, raw)?;
    let mut consts = Consts::new();
    for (name, value) in assignments(&chars) {
        if let Some(v) = eval_arg(Some(drop_close(&value)), &consts, raw, 0) {
            consts.insert(name, v);
        }
    }
    for m in file_calls(&chars) {
        match m {
            FileCall::Path { inner, method, end } => {
                let argv = split_args(&chars, end);
                let moves = method == "rename" || method == "replace";
                let mode = if moves || method == "unlink" || method == "rmdir" {
                    Mode::Delete
                } else {
                    Mode::Overwrite
                };
                if let Some(p) = eval_arg(Some(&inner), &consts, raw, 0) {
                    hit_path(
                        world,
                        call,
                        &p,
                        mode,
                        cwd,
                        &format!("{method} (inline code)"),
                    )?;
                }
                if moves
                    && let Some(a) = argv.first().filter(|a| !a.is_empty())
                    && let Some(q) = eval_arg(Some(a), &consts, raw, 0)
                {
                    let verb = format!("{method} onto (inline code)");
                    hit_path(world, call, &q, Mode::Overwrite, cwd, &verb)?;
                }
            }
            FileCall::Named { key, spec, end } => {
                let argv = split_args(&chars, end);
                let arg = |i: usize| argv.get(i).map(String::as_str);
                match spec {
                    Spec::Open => {
                        let Some(fl) = eval_arg(arg(1), &consts, raw, 0) else {
                            continue;
                        };
                        if !fl.contains(['w', 'a', 'x', '+']) {
                            continue;
                        }
                        match eval_arg(arg(0), &consts, raw, 0) {
                            Some(p) => {
                                let mode = if fl == "a" || fl == "ab" {
                                    Mode::Append
                                } else {
                                    Mode::Overwrite
                                };
                                hit_path(
                                    world,
                                    call,
                                    &p,
                                    mode,
                                    cwd,
                                    "open for writing (inline code)",
                                )?;
                            }
                            None if call.names_journal => {
                                return Err(Halt::Refuse(dyn_refusal(&format!(
                                    "open({}) in inline code",
                                    shown(argv.first())
                                ))));
                            }
                            None => {}
                        }
                    }
                    Spec::Args(list) => {
                        for &(idx, mode) in list {
                            match eval_arg(arg(idx), &consts, raw, 0) {
                                Some(p) => {
                                    hit_path(world, call, &p, mode, cwd, &verb_of(mode, &key))?
                                }
                                None if call.names_journal => {
                                    return Err(Halt::Refuse(dyn_refusal(&format!(
                                        "{}({}) in inline code",
                                        key.strip_prefix("::").unwrap_or(&key),
                                        shown(argv.get(idx))
                                    ))));
                                }
                                None => {}
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
