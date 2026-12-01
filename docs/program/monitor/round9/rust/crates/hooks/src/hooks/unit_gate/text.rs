//! The text matching of `unit-gate.mjs`, with std alone. Each function names the JavaScript it stands for; where the
//! JavaScript uses a regular expression the matcher follows its search order and its backtracking, so a text is
//! matched where the regex matches it and nowhere else. JavaScript's `\w` and `\b` are ASCII here as there (no `u`
//! flag), `\s` is [`js::is_space`], and the `i` flag folds ASCII letters only.

use crate::shared::js;
use serde_json::Value;

/// JavaScript's `\w`: `[A-Za-z0-9_]`.
pub fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// A line terminator, which `.` does not match.
fn is_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// `low(s)`: every `\` made `/`, then lower case.
pub fn low(s: &str) -> String {
    s.replace('\\', "/").to_lowercase()
}

/// `s.slice(0, n)` in UTF-16 units (a cut surrogate pair ends as U+FFFD, as Node writes a lone surrogate).
pub fn cut(s: &str, n: usize) -> String {
    let mut u = js::utf16(s);
    u.truncate(n);
    String::from_utf16_lossy(&u)
}

/// `short(e)`: the message with each run of white space made one space, cut at 160 units.
pub fn short(msg: &str) -> String {
    let mut out = String::new();
    let mut space = false;
    for c in msg.chars() {
        if js::is_space(c) {
            if !space {
                out.push(' ');
            }
            space = true;
        } else {
            out.push(c);
            space = false;
        }
    }
    cut(&out, 160)
}

/// `normAgent(a)`: trimmed, a leading `agent-` taken off.
pub fn norm_agent(a: &str) -> String {
    let t = js::trim(a);
    t.strip_prefix("agent-").unwrap_or(t).to_owned()
}

/// `String(v || '')`: a value JavaScript finds false is `""`.
pub fn str_or(v: Option<&Value>) -> String {
    v.filter(|x| js::truthy(x))
        .map(js::to_string)
        .unwrap_or_default()
}

/// `String(v ?? '')`: only a missing value or `null` is `""`.
pub fn str_nullish(v: Option<&Value>) -> String {
    v.filter(|x| !x.is_null())
        .map(js::to_string)
        .unwrap_or_default()
}

/// ASCII case-insensitive `starts_with`.
fn starts_ci(s: &str, pat: &str) -> bool {
    s.get(..pat.len())
        .is_some_and(|h| h.eq_ignore_ascii_case(pat))
}

/// The byte length of the run of leading characters that satisfy `f`.
fn run_len(s: &str, f: impl Fn(char) -> bool) -> usize {
    s.find(|c: char| !f(c)).unwrap_or(s.len())
}

/// `s` without leading JavaScript white space.
fn skip_space(s: &str) -> &str {
    s.trim_start_matches(js::is_space)
}

/// `/^Session\s+([0-9a-f]{8})\b/im` on the text of RUST-TOP-STATE.md (a byte-order mark taken off), the capture in
/// lower case.
pub fn top_session(text: &str) -> Option<String> {
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let mut starts = vec![0usize];
    for (i, c) in text.char_indices() {
        if is_terminator(c) {
            starts.push(i.saturating_add(c.len_utf8()));
        }
    }
    starts
        .into_iter()
        .find_map(|s| session_at(text.get(s..).unwrap_or("")))
        .map(|id| id.to_ascii_lowercase())
}

/// The id of a `Session <8 hex>` at the start of `rest`.
fn session_at(rest: &str) -> Option<&str> {
    if !starts_ci(rest, "session") {
        return None;
    }
    let after = rest.get(7..)?;
    let id_on = skip_space(after);
    if id_on.len() == after.len() {
        return None;
    }
    let id = id_on.get(..8)?;
    if !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match id_on.get(8..)?.chars().next() {
        Some(c) if is_word(c) => None,
        _ => Some(id),
    }
}

/// `/^\s*([a-z][a-z-]*)\s*:/i`: the kind before the colon, and the text after the colon.
fn kind_and_rest(desc: &str) -> Option<(&str, &str)> {
    let s = skip_space(desc);
    if !s.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let n = run_len(s, |c| c.is_ascii_alphabetic() || c == '-');
    let kind = s.get(..n)?;
    let rest = skip_space(s.get(n..)?).strip_prefix(':')?;
    Some((kind, rest))
}

/// The kind of a description (`/^\s*([a-z][a-z-]*)\s*:/i`), in lower case.
pub fn kind_of(desc: &str) -> Option<String> {
    kind_and_rest(desc).map(|(k, _)| k.to_ascii_lowercase())
}

/// A builder's description `<kind>: Rust <unit>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Builder {
    /// The kind, lower case.
    pub kind: String,
    /// The unit, trailing dots taken off.
    pub unit: String,
}

/// A character of a unit name: `[A-Za-z0-9._-]`.
fn unit_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')
}

/// `builderOf(desc)`: `/^\s*([a-z][a-z-]*)\s*:\s*rust\s+([A-Za-z0-9._-]+)/i`.
pub fn builder_of(desc: &str) -> Option<Builder> {
    let (kind, rest) = kind_and_rest(desc)?;
    let rest = skip_space(rest);
    if !starts_ci(rest, "rust") {
        return None;
    }
    let after = rest.get(4..)?;
    let unit_on = skip_space(after);
    if unit_on.len() == after.len() {
        return None;
    }
    let n = run_len(unit_on, unit_char);
    if n == 0 {
        return None;
    }
    let unit = unit_on.get(..n)?.trim_end_matches('.');
    Some(Builder {
        kind: kind.to_ascii_lowercase(),
        unit: unit.to_owned(),
    })
}

/// `UNIT_RE`: `/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/`.
pub fn unit_ok(unit: &str) -> bool {
    unit.starts_with(|c: char| c.is_ascii_alphanumeric())
        && unit.len() <= 64
        && unit.chars().all(unit_char)
}

/// `family(m)`: the model family named in a string, else the string (lower case, trimmed), else `None`.
pub fn family(m: Option<&Value>) -> Option<String> {
    let s = m
        .and_then(Value::as_str)
        .map(|s| js::trim(&s.to_lowercase()).to_owned())
        .unwrap_or_default();
    ["haiku", "sonnet", "opus", "fable", "mythos"]
        .into_iter()
        .find(|f| s.contains(f))
        .map(str::to_owned)
        .or_else(|| (!s.is_empty()).then_some(s))
}

/// `text.split(/\r?\n/)`.
pub fn lines(text: &str) -> Vec<&str> {
    let parts: Vec<&str> = text.split('\n').collect();
    let last = parts.len().saturating_sub(1);
    parts
        .into_iter()
        .enumerate()
        .map(|(i, l)| {
            if i < last {
                l.strip_suffix('\r').unwrap_or(l)
            } else {
                l
            }
        })
        .collect()
}

/// The spellings of a folder a prompt may use: `c:/x/y` and `/c/x/y` (lower case, `/` between folders).
fn spellings(abs: &str) -> Vec<String> {
    let a = low(abs).trim_end_matches('/').to_owned();
    let mut out = vec![a.clone()];
    let mut cs = a.chars();
    if let (Some(d), Some(':'), Some('/')) = (cs.next(), cs.next(), cs.next())
        && d.is_ascii_lowercase()
        && !a.get(2..).unwrap_or("").chars().any(is_terminator)
    {
        out.push(format!("/{d}{}", a.get(2..).unwrap_or("")));
    }
    out
}

/// True when `t` holds `s` followed by its end or a character that cannot be in a name (`[a-z0-9._-]`).
fn holds_name(t: &str, s: &str) -> bool {
    let mut from = 0usize;
    while let Some(k) = t.get(from..).and_then(|r| r.find(s)) {
        let at = from.saturating_add(k);
        let end = at.saturating_add(s.len());
        match t.get(end..).and_then(|r| r.chars().next()) {
            Some(c)
                if c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-') => {
            }
            _ => return true,
        }
        from = at.saturating_add(s.chars().next().map_or(1, char::len_utf8));
    }
    false
}

/// `names(text, abs)`: does the text name the folder?
pub fn names(text: &str, abs: &str) -> bool {
    let t = low(text);
    spellings(abs).iter().any(|s| holds_name(&t, s))
}

/// `namesRelative(text)`: does the text name `docs/program/monitor/round9/rust` (either slash)?
pub fn names_relative(text: &str, ws: &str) -> bool {
    holds_name(&low(text), ws)
}

/// `l.search(/deliverable\s*:/i)`: where the first `deliverable:` starts.
pub fn deliverable_at(l: &str) -> Option<usize> {
    let lower = l.to_ascii_lowercase();
    let mut from = 0usize;
    while let Some(k) = lower.get(from..).and_then(|r| r.find("deliverable")) {
        let at = from.saturating_add(k);
        let after = lower.get(at.saturating_add(11)..).unwrap_or("");
        if skip_space(after).starts_with(':') {
            return Some(at);
        }
        from = at.saturating_add(1);
    }
    None
}

/// The skill letters a prompt names by file name, in the order of `SKILL` (R, M, P, C, S, W, N).
pub fn skills_by_name(prompt: &str) -> Vec<char> {
    let p = prompt.to_ascii_lowercase();
    let commands = {
        let mut hit = false;
        let mut from = 0usize;
        while let Some(k) = p.get(from..).and_then(|r| r.find("tauri-commands")) {
            let end = from.saturating_add(k).saturating_add(14);
            if !p.get(end..).unwrap_or("").starts_with('-') {
                hit = true;
                break;
            }
            from = end;
        }
        hit
    };
    let table: [(char, bool); 7] = [
        ('R', p.contains("rust-best-practices")),
        (
            'M',
            p.contains("rust-guidelines") || p.contains("pragmatic rust"),
        ),
        ('P', p.contains("tauri-knowledge-patch")),
        ('C', commands),
        ('S', p.contains("tauri-security-capabilities-authoring")),
        ('W', p.contains("tauri-bundling-windows-signing")),
        ('N', p.contains("wasm-note")),
    ];
    table
        .into_iter()
        .filter_map(|(k, hit)| hit.then_some(k))
        .collect()
}

/// `/^\W*skills?(?:\s+files?)?\s*:\s*(.*)$/i` on one line: the capture.
pub fn skills_line(l: &str) -> Option<&str> {
    let start = l.find(is_word).unwrap_or(l.len());
    let s = l.get(start..)?;
    if !starts_ci(s, "skill") {
        return None;
    }
    let after_skill = s.get(5..)?;
    let mut plural = Vec::new();
    if after_skill.starts_with(['s', 'S']) {
        plural.push(after_skill.get(1..)?);
    }
    plural.push(after_skill);
    for p1 in plural {
        let mut group = Vec::new();
        let sp = skip_space(p1);
        if sp.len() < p1.len() && starts_ci(sp, "file") {
            let f = sp.get(4..)?;
            group.push(if f.starts_with(['s', 'S']) {
                f.get(1..)?
            } else {
                f
            });
        }
        group.push(p1);
        for p2 in group {
            if let Some(rest) = skip_space(p2).strip_prefix(':') {
                let cap = skip_space(rest);
                if !cap.chars().any(is_terminator) {
                    return Some(cap);
                }
            }
        }
    }
    None
}

/// `list.replace(/\(.*?\)/g, ' ')`.
fn drop_parens(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(open) = rest.find('(') {
        let Some(close) = rest.get(open..).and_then(|r| r.find(')')) else {
            break;
        };
        out.push_str(rest.get(..open).unwrap_or(""));
        out.push(' ');
        rest = rest
            .get(open.saturating_add(close).saturating_add(1)..)
            .unwrap_or("");
    }
    out.push_str(rest);
    out
}

/// `/^\s*(?:none|-)?\s*\.?\s*$/i`: a list that names nothing.
fn names_nothing(list: &str) -> bool {
    let mut s = skip_space(list);
    if starts_ci(s, "none") {
        s = s.get(4..).unwrap_or("");
    } else if let Some(r) = s.strip_prefix('-') {
        s = r;
    }
    s = skip_space(s);
    s = s.strip_prefix('.').unwrap_or(s);
    skip_space(s).is_empty()
}

/// `list.split(/[\s,;/]+|\band\b/)`.
fn split_list(list: &str) -> Vec<&str> {
    let chars: Vec<(usize, char)> = list.char_indices().collect();
    let at = |i: usize| chars.get(i).map(|&(_, c)| c);
    let byte = |i: usize| chars.get(i).map_or(list.len(), |&(b, _)| b);
    let sep = |c: char| js::is_space(c) || matches!(c, ',' | ';' | '/');
    let mut out = Vec::new();
    let mut piece = 0usize;
    let mut q = 0usize;
    while q < chars.len() {
        let end = if at(q).is_some_and(sep) {
            let mut e = q;
            while at(e).is_some_and(sep) {
                e = e.saturating_add(1);
            }
            Some(e)
        } else if list.get(byte(q)..).is_some_and(|r| r.starts_with("and"))
            && (q == 0 || !at(q.saturating_sub(1)).is_some_and(is_word))
            && !at(q.saturating_add(3)).is_some_and(is_word)
        {
            Some(q.saturating_add(3))
        } else {
            None
        };
        match end {
            Some(e) => {
                out.push(list.get(byte(piece)..byte(q)).unwrap_or(""));
                piece = e;
                q = e;
            }
            None => q = q.saturating_add(1),
        }
    }
    out.push(list.get(byte(piece)..).unwrap_or(""));
    out
}

/// The skill letters a `Skills:` line names (`/^[A-Z]$/` after one trailing `.` is taken off), or none.
pub fn skills_of_line(l: &str) -> Vec<char> {
    let Some(cap) = skills_line(l) else {
        return Vec::new();
    };
    let list = drop_parens(cap);
    if names_nothing(&list) {
        return Vec::new();
    }
    split_list(&list)
        .into_iter()
        .filter_map(|x| {
            let x = x.strip_suffix('.').unwrap_or(x);
            let mut cs = x.chars();
            match (cs.next(), cs.next()) {
                (Some(c), None) if c.is_ascii_uppercase() => Some(c),
                _ => None,
            }
        })
        .collect()
}

/// `/limit/i.test(l)`.
pub fn says_limit(l: &str) -> bool {
    l.to_ascii_lowercase().contains("limit")
}

/// The numbers of `l.matchAll(/(\d+(?:\.\d+)?)\s*M\b/g)`.
pub fn m_numbers(l: &str) -> Vec<f64> {
    let digits = |s: &str| run_len(s, |c| c.is_ascii_digit());
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < l.len() {
        let rest = l.get(i..).unwrap_or("");
        let step = rest.chars().next().map_or(1, char::len_utf8);
        let d = digits(rest);
        let found = (d > 0)
            .then(|| {
                let mut end = d;
                if let Some(f) = rest.get(end..).and_then(|r| r.strip_prefix('.')) {
                    let fd = digits(f);
                    if fd > 0 {
                        end = end.saturating_add(1).saturating_add(fd);
                    }
                }
                let num = rest.get(..end)?;
                let after = rest.get(end..)?;
                let on_m = skip_space(after).strip_prefix('M')?;
                if on_m.starts_with(is_word) {
                    return None;
                }
                let used = rest.len().saturating_sub(on_m.len());
                Some((num.parse::<f64>().ok()?, used))
            })
            .flatten();
        match found {
            Some((x, used)) => {
                out.push(x);
                i = i.saturating_add(used);
            }
            None => i = i.saturating_add(step),
        }
    }
    out
}

/// `to.replace(/\s*\[[^\]]*\]$/, '')`: a trailing `[...]` label, and the white space before it, taken off.
pub fn strip_label(to: &str) -> &str {
    let Some(body) = to.strip_suffix(']') else {
        return to;
    };
    let from = body.rfind(']').map_or(0, |k| k.saturating_add(1));
    let Some(open) = body.get(from..).and_then(|r| r.find('[')) else {
        return to;
    };
    to.get(..from.saturating_add(open))
        .unwrap_or("")
        .trim_end_matches(js::is_space)
}

/// `/^[A-Za-z0-9_-]{1,80}$/`.
pub fn agent_id_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 80
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// `/agent[_ ]?id["']?\s*[:=]\s*["']?([A-Za-z0-9_-]{6,})/i`: the first capture.
pub fn agent_in(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let id_char = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let mut from = 0usize;
    while let Some(k) = lower.get(from..).and_then(|r| r.find("agent")) {
        let at = from.saturating_add(k);
        from = at.saturating_add(1);
        let mut s = text.get(at.saturating_add(5)..).unwrap_or("");
        s = s.strip_prefix(['_', ' ']).unwrap_or(s);
        if !starts_ci(s, "id") {
            continue;
        }
        s = s.get(2..).unwrap_or("");
        s = s.strip_prefix(['"', '\'']).unwrap_or(s);
        let Some(r) = skip_space(s).strip_prefix([':', '=']) else {
            continue;
        };
        let r = skip_space(r);
        let r = r.strip_prefix(['"', '\'']).unwrap_or(r);
        let n = run_len(r, id_char);
        if n >= 6 {
            return r.get(..n).map(str::to_owned);
        }
    }
    None
}

/// `Number(v)` for a JSON value (`undefined` for a missing one).
pub fn number(v: Option<&Value>) -> f64 {
    match v {
        None | Some(Value::Object(_)) => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => str_number(s),
        Some(a @ Value::Array(_)) => str_number(&js::to_string(a)),
    }
}

/// `Number(s)` for a string: JavaScript's StringNumericLiteral.
fn str_number(s: &str) -> f64 {
    let t = js::trim(s);
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (prefix, radix) in [("0x", 16u32), ("0o", 8), ("0b", 2)] {
        if let Some(ds) = t
            .get(..2)
            .filter(|p| p.eq_ignore_ascii_case(prefix))
            .and_then(|_| t.get(2..))
        {
            if ds.is_empty() {
                return f64::NAN;
            }
            let mut x = 0.0f64;
            for c in ds.chars() {
                match c.to_digit(radix) {
                    Some(d) => x = x.mul_add(f64::from(radix), f64::from(d)),
                    None => return f64::NAN,
                }
            }
            return x;
        }
    }
    if decimal_literal(t) {
        t.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// `[+-]? (digits [. digits?] | . digits) ([eE] [+-]? digits)?`.
fn decimal_literal(t: &str) -> bool {
    let s = t.strip_prefix(['+', '-']).unwrap_or(t);
    let int = run_len(s, |c| c.is_ascii_digit());
    let mut rest = s.get(int..).unwrap_or("");
    let mut frac = 0usize;
    if let Some(r) = rest.strip_prefix('.') {
        frac = run_len(r, |c| c.is_ascii_digit());
        rest = r.get(frac..).unwrap_or("");
    }
    if int == 0 && frac == 0 {
        return false;
    }
    if let Some(r) = rest.strip_prefix(['e', 'E']) {
        let r = r.strip_prefix(['+', '-']).unwrap_or(r);
        let e = run_len(r, |c| c.is_ascii_digit());
        return e > 0 && e == r.len();
    }
    rest.is_empty()
}

/// `n` as a JavaScript number (exact up to 2^53, rounded above as `Number` rounds).
pub fn from_u64(n: u64) -> f64 {
    let hi = u32::try_from(n.checked_shr(32).unwrap_or(0)).unwrap_or(u32::MAX);
    let lo = u32::try_from(n & 0xFFFF_FFFF).unwrap_or(u32::MAX);
    f64::from(hi).mul_add(4_294_967_296.0, f64::from(lo))
}

/// `JSON.stringify(v)`, object keys in the order of the raw input text (`raw`, reached through `path`) where that
/// can be found, else in JavaScript's own order of the parsed keys (array-index keys first, rising).
pub fn stringify(v: &Value, raw: &str, path: Option<&[String]>) -> String {
    match v {
        Value::Null => "null".to_owned(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n
            .as_f64()
            .filter(|x| x.is_finite())
            .map_or_else(|| "null".to_owned(), js::number_to_string),
        Value::String(s) => js::quote(s),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(|i| stringify(i, raw, None)).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Object(map) => {
            let order = path.and_then(|p| {
                let keys: Vec<&str> = p.iter().map(String::as_str).collect();
                js::object_keys(raw, &keys)
            });
            let keys = order.unwrap_or_else(|| {
                let mut idx: Vec<String> = map.keys().filter(|k| is_index(k)).cloned().collect();
                idx.sort_by_key(|k| k.parse::<u64>().unwrap_or(0));
                idx.extend(map.keys().filter(|k| !is_index(k)).cloned());
                idx
            });
            let parts: Vec<String> = keys
                .iter()
                .filter_map(|k| {
                    let child = map.get(k)?;
                    let sub = path.map(|p| {
                        let mut q = p.to_vec();
                        q.push(k.clone());
                        q
                    });
                    Some(format!(
                        "{}:{}",
                        js::quote(k),
                        stringify(child, raw, sub.as_deref())
                    ))
                })
                .collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}

/// A key JavaScript orders as an array index.
fn is_index(key: &str) -> bool {
    (key == "0"
        || (!key.starts_with('0') && !key.is_empty() && key.bytes().all(|b| b.is_ascii_digit())))
        && key.parse::<u64>().is_ok_and(|n| n < 4_294_967_295)
}

/// `agentOf(tr)`: the helper's id in a start's tool response.
pub fn agent_of(tr: Option<&Value>, raw: &str) -> Option<String> {
    if let Some(o) = tr.filter(|t| t.is_object() || t.is_array()) {
        for k in ["agentId", "agent_id"] {
            if let Some(s) = o.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()) {
                return Some(norm_agent(s));
            }
        }
    }
    let text = match tr {
        Some(Value::String(s)) => s.clone(),
        None | Some(Value::Null) => "\"\"".to_owned(),
        Some(v) => stringify(v, raw, Some(&["tool_response".to_owned()])),
    };
    agent_in(&text).map(|a| norm_agent(&a))
}

/// `\bgit\b` somewhere in the text.
pub fn says_git(text: &str) -> bool {
    let mut from = 0usize;
    while let Some(k) = text.get(from..).and_then(|r| r.find("git")) {
        let at = from.saturating_add(k);
        let before = text.get(..at).and_then(|h| h.chars().next_back());
        let after = text
            .get(at.saturating_add(3)..)
            .and_then(|r| r.chars().next());
        if !before.is_some_and(is_word) && !after.is_some_and(is_word) {
            return true;
        }
        from = at.saturating_add(1);
    }
    false
}
