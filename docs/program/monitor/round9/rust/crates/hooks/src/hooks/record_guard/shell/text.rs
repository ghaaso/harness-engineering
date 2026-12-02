//! The JavaScript's small text helpers of the shell family: `expand`, `base`, `operands`, `optionsOf`, `psParams`,
//! the option tests its regular expressions make, Node's `path.win32` `join`, `dirname` and `basename`, and
//! `Buffer.from(x, 'base64').toString('utf16le')`.

use super::super::protect::Word;
use super::lexer::{MARK, is_word_char};
use std::collections::HashMap;

/// The variables a command line has set so far: a value, or `None` when it was set to something not known.
pub type Vars = HashMap<String, Option<String>>;

/// What [`expand`] reads besides the command line's own variables.
pub trait Environ {
    /// `process.env[name]` (Windows: any letter case), or `None` when it is not set.
    fn var(&self, name: &str) -> Option<String>;
    /// `os.homedir()`.
    fn homedir(&self) -> String;
}

/// `process.env[name]` for a name the environment does not hold: `process.env` inherits from `Object.prototype`, so
/// these names give the text of its members.
fn prototype_member(name: &str) -> Option<String> {
    const FUNCTIONS: [&str; 10] = [
        "__defineGetter__",
        "__defineSetter__",
        "hasOwnProperty",
        "__lookupGetter__",
        "__lookupSetter__",
        "isPrototypeOf",
        "propertyIsEnumerable",
        "toString",
        "valueOf",
        "toLocaleString",
    ];
    if name == "constructor" {
        return Some("function Object() { [native code] }".to_owned());
    }
    if name == "__proto__" {
        return Some("[object Object]".to_owned());
    }
    FUNCTIONS
        .contains(&name)
        .then(|| ["function ", name, "() { [native code] }"].concat())
}

/// The JavaScript's `expand(x, vars, cwd)`: each `\u{1}NAME\u{1}` filled from the command line's variables, `PWD`,
/// `$null`, the environment; a name it cannot fill stays `$NAME` and makes the word dynamic.
pub fn expand(x: &Word, vars: &Vars, cwd: &str, env: &dyn Environ) -> Word {
    let mut dynamic = x.dynamic;
    let mut out = String::with_capacity(x.v.len());
    let mut rest = x.v.as_str();
    while let Some(start) = rest.find(MARK) {
        let after = rest.get(start.saturating_add(1)..).unwrap_or_default();
        let Some(end) = after.find(MARK) else { break };
        out.push_str(rest.get(..start).unwrap_or_default());
        let name = after.get(..end).unwrap_or_default();
        out.push_str(&fill(name, vars, cwd, env, &mut dynamic));
        rest = after.get(end.saturating_add(1)..).unwrap_or_default();
    }
    out.push_str(rest);
    Word {
        v: out,
        dynamic,
        glob: x.glob,
        quoted: x.quoted,
    }
}

fn fill(name: &str, vars: &Vars, cwd: &str, env: &dyn Environ, dynamic: &mut bool) -> String {
    let unknown = |dynamic: &mut bool| {
        *dynamic = true;
        ["$", name].concat()
    };
    if let Some(v) = vars.get(name) {
        return v.clone().unwrap_or_else(|| unknown(dynamic));
    }
    let low = name.to_lowercase();
    if low == "pwd" {
        return cwd.to_owned();
    }
    if low == "null" {
        return "$null".to_owned();
    }
    if low == "home" && env.var("HOME").is_none_or(|h| h.is_empty()) {
        return env
            .var("USERPROFILE")
            .filter(|h| !h.is_empty())
            .unwrap_or_else(|| env.homedir());
    }
    if let Some(v) = env.var(name).or_else(|| prototype_member(name)) {
        return v;
    }
    unknown(dynamic)
}

/// Node's `path.win32` separators.
const fn is_sep(c: char) -> bool {
    c == '/' || c == '\\'
}

/// The JavaScript's `base(s)`: the command's file name, lower case, without `.exe`, `.cmd`, `.bat` or `.com`.
pub fn base(s: &str) -> String {
    let b = basename(&s.replace('\\', "/")).to_lowercase();
    for ext in [".exe", ".cmd", ".bat", ".com"] {
        if let Some(stem) = b.strip_suffix(ext) {
            return stem.to_owned();
        }
    }
    b
}

/// Node's `path.win32.basename(p)`.
pub fn basename(p: &str) -> String {
    let c: Vec<char> = p.chars().collect();
    let mut start = 0usize;
    if c.len() >= 2 && c.first().is_some_and(char::is_ascii_alphabetic) && c.get(1) == Some(&':') {
        start = 2;
    }
    let mut end: Option<usize> = None;
    let mut i = c.len();
    while i > start {
        i = i.saturating_sub(1);
        let sep = c.get(i).is_some_and(|&x| is_sep(x));
        if sep {
            if end.is_some() {
                start = i.saturating_add(1);
                break;
            }
        } else if end.is_none() {
            end = Some(i.saturating_add(1));
        }
    }
    end.and_then(|e| c.get(start..e))
        .map(|x| x.iter().collect())
        .unwrap_or_default()
}

/// Where the root of a Windows path ends (Node's `rootEnd`), for `dirname`; `None` when it has none.
fn root_end(c: &[char]) -> Option<usize> {
    let len = c.len();
    let sep_at = |k: usize| c.get(k).is_some_and(|&x| is_sep(x));
    if sep_at(0) {
        if !sep_at(1) {
            return Some(1);
        }
        let run = |mut j: usize, want_sep: bool| {
            while j < len && sep_at(j) == want_sep {
                j = j.saturating_add(1);
            }
            j
        };
        let j = run(2, false);
        if j < len && j != 2 {
            let k = run(j, true);
            if k < len && k != j {
                let m = run(k, false);
                if m == len {
                    return Some(len);
                }
                if m != k {
                    return Some(m.saturating_add(1));
                }
            }
        }
        return Some(1);
    }
    if c.first().is_some_and(char::is_ascii_alphabetic) && c.get(1) == Some(&':') {
        return Some(if len > 2 && sep_at(2) { 3 } else { 2 });
    }
    None
}

/// Node's `path.win32.dirname(p)`.
pub fn dirname(p: &str) -> String {
    let c: Vec<char> = p.chars().collect();
    let len = c.len();
    if len == 0 {
        return ".".to_owned();
    }
    if len == 1 {
        return if c.first().is_some_and(|&x| is_sep(x)) {
            p.to_owned()
        } else {
            ".".to_owned()
        };
    }
    let root = root_end(&c);
    if root == Some(len) && c.first().is_some_and(|&x| is_sep(x)) {
        return p.to_owned(); // a UNC root alone
    }
    let offset = root.unwrap_or(0);
    let mut end: Option<usize> = None;
    let mut matched_slash = true;
    let mut i = len;
    while i > offset {
        i = i.saturating_sub(1);
        if c.get(i).is_some_and(|&x| is_sep(x)) {
            if !matched_slash {
                end = Some(i);
                break;
            }
        } else {
            matched_slash = false;
        }
    }
    let Some(end) = end.or(root) else {
        return ".".to_owned();
    };
    c.get(..end).map(|x| x.iter().collect()).unwrap_or_default()
}

/// Node's `path.win32.join(a, b)`: the two joined by `\` (an empty one left out) and normalised.
pub fn join(a: &str, b: &str) -> String {
    let joined = match (a.is_empty(), b.is_empty()) {
        (true, true) => return ".".to_owned(),
        (true, false) => b.to_owned(),
        (false, true) => a.to_owned(),
        (false, false) => [a, "\\", b].concat(),
    };
    normalize(&joined)
}

/// Node's `path.win32.normalize(p)` for drive, rooted, UNC and relative paths.
pub fn normalize(p: &str) -> String {
    let c: Vec<char> = p.chars().collect();
    if c.is_empty() {
        return ".".to_owned();
    }
    let sep_at = |k: usize| c.get(k).is_some_and(|&x| is_sep(x));
    let (device, absolute, rest_from): (String, bool, usize) = if sep_at(0) {
        match root_end(&c) {
            Some(r) if r > 1 && sep_at(1) => {
                let head: String = c.get(..r).map(|x| x.iter().collect()).unwrap_or_default();
                let unc: String = head.trim_end_matches(is_sep).replace('/', "\\");
                (unc, true, r)
            }
            _ => (String::new(), true, 1),
        }
    } else if c.first().is_some_and(char::is_ascii_alphabetic) && c.get(1) == Some(&':') {
        let d: String = c.get(..2).map(|x| x.iter().collect()).unwrap_or_default();
        (d, sep_at(2), if sep_at(2) { 3 } else { 2 })
    } else {
        (String::new(), false, 0)
    };
    let rest: String = c
        .get(rest_from..)
        .map(|x| x.iter().collect())
        .unwrap_or_default();
    let mut segs: Vec<&str> = Vec::new();
    for s in rest.split(is_sep) {
        match s {
            "" | "." => {}
            ".." => {
                if segs.last().is_some_and(|l| *l != "..") {
                    segs.pop();
                } else if !absolute {
                    segs.push("..");
                }
            }
            _ => segs.push(s),
        }
    }
    let mut tail = segs.join("\\");
    if tail.is_empty() && !absolute {
        tail.push('.');
    }
    if !tail.is_empty() && c.last().is_some_and(|&x| is_sep(x)) {
        tail.push('\\');
    }
    match (device.is_empty(), absolute) {
        (true, true) => ["\\", &tail].concat(),
        (true, false) => tail,
        (false, true) => [device.as_str(), "\\", &tail].concat(),
        (false, false) => [device, tail].concat(),
    }
}

/// The JavaScript's `operands(args, valued, mode)`: the words that are not options; an option in `valued` takes
/// the next word. In cmd, a switch `/x`, `/xy:value` is left out.
pub fn operands(args: &[Word], valued: &[&str], cmd: bool) -> Vec<Word> {
    let mut out = Vec::new();
    let mut end = false;
    let mut k = 0usize;
    while let Some(a) = args.get(k) {
        k = k.saturating_add(1);
        if cmd {
            if !is_cmd_switch(&a.v) {
                out.push(a.clone());
            }
            continue;
        }
        if end || !a.v.starts_with('-') || a.v == "-" {
            out.push(a.clone());
            continue;
        }
        if a.v == "--" {
            end = true;
            continue;
        }
        if valued.contains(&a.v.as_str()) {
            k = k.saturating_add(1);
        }
    }
    out
}

/// `/^\/[A-Za-z?-]{1,3}(:\S*)?$/`.
fn is_cmd_switch(v: &str) -> bool {
    let Some(rest) = v.strip_prefix('/') else {
        return false;
    };
    let run = rest
        .chars()
        .take_while(|c| c.is_ascii_alphabetic() || *c == '?' || *c == '-')
        .count();
    if !(1..=3).contains(&run) {
        return false;
    }
    // the run is ASCII, so its length in chars is its length in bytes
    let tail = rest.get(run..).unwrap_or_default();
    tail.is_empty()
        || tail
            .strip_prefix(':')
            .is_some_and(|t| !t.chars().any(crate::shared::js::is_space))
}

/// The JavaScript's `optionsOf(args)`: the options before `--`.
pub fn options_of(args: &[Word]) -> Vec<String> {
    args.iter()
        .take_while(|a| a.v != "--")
        .filter(|a| a.v.starts_with('-') && a.v != "-")
        .map(|a| a.v.clone())
        .collect()
}

/// `/^-[a-zA-Z]*<ch>/`: an option whose leading letters hold `ch`.
pub fn letters_hold(o: &str, ch: char) -> bool {
    o.strip_prefix('-').is_some_and(|r| {
        r.chars()
            .take_while(char::is_ascii_alphabetic)
            .any(|c| c == ch)
    })
}

/// `/^-[lnpa0-9]*i/`: perl's in-place option.
pub fn perl_in_place(o: &str) -> bool {
    o.strip_prefix('-').is_some_and(|r| {
        r.chars()
            .find(|c| !(matches!(c, 'l' | 'n' | 'p' | 'a') || c.is_ascii_digit()))
            == Some('i')
    })
}

/// `/^-[a-zA-Z]*i|^--in-place/`: sed's in-place option.
pub fn sed_in_place(o: &str) -> bool {
    letters_hold(o, 'i') || o.starts_with("--in-place")
}

/// The PowerShell parameters of a command: the words given to its path parameters, its positional words and its
/// switches (the JavaScript's `psParams`).
#[derive(Debug, Default)]
pub struct PsParams {
    named: Vec<(String, Word)>,
    /// The positional words.
    pub pos: Vec<Word>,
    sw: Vec<String>,
}

/// The common parameters every cmdlet takes, each with a value.
const COMMON: [&str; 18] = [
    "erroraction",
    "ea",
    "warningaction",
    "wa",
    "informationaction",
    "infa",
    "errorvariable",
    "ev",
    "warningvariable",
    "wv",
    "informationvariable",
    "iv",
    "outvariable",
    "ov",
    "outbuffer",
    "ob",
    "pipelinevariable",
    "pv",
];

/// The path parameters of most cmdlets.
pub const PATHS: [&str; 4] = ["path", "literalpath", "lp", "pspath"];

/// `/^-([A-Za-z][\w-]*)(?::(.*))?$/`: the parameter's name and the value after `:`.
fn ps_param(v: &str) -> Option<(String, Option<String>)> {
    let rest = v.strip_prefix('-')?;
    if !rest.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    // the name is ASCII, so its length in chars is its length in bytes
    let len = rest
        .chars()
        .take_while(|&c| is_word_char(c) || c == '-')
        .count();
    let name = rest.get(..len)?.to_owned();
    let after = rest.get(len..)?;
    if after.is_empty() {
        return Some((name, None));
    }
    let value = after.strip_prefix(':')?;
    if value.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
        return None;
    }
    Some((name, Some(value.to_owned())))
}

impl PsParams {
    /// Reads `args` with the path parameters `paths` and the other parameters with a value `values`.
    pub fn read(args: &[Word], paths: &[&str], values: &[&str]) -> Self {
        let mut out = Self::default();
        let all: Vec<&str> = paths
            .iter()
            .chain(values)
            .chain(COMMON.iter())
            .copied()
            .collect();
        let mut k = 0usize;
        while let Some(a) = args.get(k) {
            k = k.saturating_add(1);
            let parsed = if a.quoted { None } else { ps_param(&a.v) };
            let Some((raw, inline)) = parsed else {
                out.pos.push(a.clone());
                continue;
            };
            let name = raw.to_lowercase();
            let hits: Vec<&str> = all
                .iter()
                .copied()
                .filter(|p| p.starts_with(&name))
                .collect();
            let p = if all.contains(&name.as_str()) {
                Some(name.clone())
            } else if let [one] = hits.as_slice() {
                Some((*one).to_owned())
            } else {
                None
            };
            let Some(p) = p else {
                out.sw.push(name);
                continue;
            };
            let val = if let Some(v) = inline {
                Word { v, ..a.clone() }
            } else {
                let next = args.get(k).cloned();
                k = k.saturating_add(1);
                let Some(next) = next else { continue };
                next
            };
            if paths.contains(&p.as_str()) {
                out.named.push((p, val));
            }
        }
        out
    }

    /// The words given to the parameters `names`, in that order (the JavaScript's `pick`).
    pub fn pick(&self, names: &[&str]) -> Vec<Word> {
        names
            .iter()
            .flat_map(|n| {
                self.named
                    .iter()
                    .filter(move |(p, _)| p == n)
                    .map(|(_, w)| w.clone())
            })
            .collect()
    }

    /// Whether a switch of two letters or more starts `s` (the JavaScript's `has`).
    pub fn has(&self, s: &str) -> bool {
        self.sw
            .iter()
            .any(|x| x.len() >= 2 && s.starts_with(x.as_str()))
    }
}

/// `Buffer.from(b64, 'base64').toString('utf16le')`: characters outside the alphabet are passed over, `=` ends the
/// text, an odd last byte is dropped.
pub fn decode_utf16_base64(b64: &str) -> String {
    let mut bytes: Vec<u8> = Vec::new();
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    for c in b64.chars() {
        let v = match c {
            'A'..='Z' => u32::from(c).wrapping_sub(u32::from('A')),
            'a'..='z' => u32::from(c).wrapping_sub(u32::from('a')).wrapping_add(26),
            '0'..='9' => u32::from(c).wrapping_sub(u32::from('0')).wrapping_add(52),
            '+' | '-' => 62,
            '/' | '_' => 63,
            '=' => break,
            _ => continue,
        };
        acc = (acc.wrapping_shl(6) | v) & 0x00FF_FFFF;
        bits = bits.wrapping_add(6);
        if bits >= 8 {
            bits = bits.wrapping_sub(8);
            bytes.extend(u8::try_from(acc.wrapping_shr(bits) & 0xFF).ok());
        }
    }
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| u16::from_le_bytes(*p))
        .collect();
    String::from_utf16_lossy(&units)
}

/// `String(s).slice(0, n)`: the first `n` UTF-16 units.
pub fn cut_utf16(s: &str, n: usize) -> String {
    let u = crate::shared::js::utf16(s);
    String::from_utf16_lossy(u.get(..n).unwrap_or(&u))
}
