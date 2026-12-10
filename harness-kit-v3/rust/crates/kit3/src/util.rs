//! Small helpers every stage uses: running a command, files and JSON, numbers without lossy casts, a seeded random
//! order, a content hash of a folder, and new session ids.

use serde_json::Value;
use std::io::{Read as _, Write as _};
use std::path::Path;
use std::process::{Command, Stdio};

/// A stage's result: its text, or why it stopped.
pub type Res<T> = Result<T, String>;

/// Runs `prog args` (in `cwd` when given) and gives its standard output; a failure carries the first lines of its
/// standard error.
pub fn cmd(prog: &str, args: &[&str], cwd: Option<&Path>) -> Res<String> {
    let mut c = Command::new(prog);
    c.args(args).stdin(Stdio::null()).env("GIT_NO_LAZY_FETCH", "1");
    if let Some(d) = cwd {
        c.current_dir(d);
    }
    let o = c.output().map_err(|e| format!("{prog}: {e}"))?;
    if !o.status.success() {
        return Err(format!(
            "{prog} {}: {}",
            args.join(" "),
            first_lines(&String::from_utf8_lossy(&o.stderr), 8)
        ));
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

/// The first `n` lines of `s`.
pub fn first_lines(s: &str, n: usize) -> String {
    s.lines().take(n).collect::<Vec<_>>().join("\n")
}

/// The last `n` lines of `s`.
pub fn last_lines(s: &str, n: usize) -> String {
    let all: Vec<&str> = s.lines().collect();
    let from = all.len().saturating_sub(n);
    all.get(from..).unwrap_or_default().join("\n")
}

/// A file's text.
pub fn read(p: &Path) -> Res<String> {
    std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}

/// Writes `text` to `p`, making its folder.
pub fn write(p: &Path, text: &str) -> Res<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(p, text).map_err(|e| format!("{}: {e}", p.display()))
}

/// A JSON file.
pub fn read_json(p: &Path) -> Res<Value> {
    serde_json::from_str(&read(p)?).map_err(|e| format!("{}: {e}", p.display()))
}

/// Writes `v` as indented JSON.
pub fn write_json(p: &Path, v: &Value) -> Res<()> {
    let text = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    write(p, &format!("{text}\n"))
}

/// Appends `v` as one line to a JSON-lines file.
pub fn append_jsonl(p: &Path, v: &Value) -> Res<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
        .map_err(|e| format!("{}: {e}", p.display()))?;
    writeln!(f, "{v}").map_err(|e| format!("{}: {e}", p.display()))
}

/// The lines of a JSON-lines file that parse (none when the file is missing).
pub fn jsonl(p: &Path) -> Vec<Value> {
    std::fs::read_to_string(p)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// `x` as a float; counts and milliseconds here stay far below `u32::MAX`, larger values are capped there.
#[must_use]
pub fn f(x: u64) -> f64 {
    f64::from(u32::try_from(x).unwrap_or(u32::MAX))
}

/// Milliseconds since 1970.
#[must_use]
pub fn now() -> u64 {
    kit_core::js::now_ms()
}

/// `ms` as an ISO time (`toISOString`).
#[must_use]
pub fn iso(ms: u64) -> String {
    i64::try_from(ms)
        .ok()
        .and_then(kit_core::js::iso_string)
        .unwrap_or_default()
}

/// Seconds with one decimal, from milliseconds.
#[must_use]
pub fn secs(ms: u64) -> String {
    kit_core::js::to_fixed(f(ms) / 1000.0, 1)
}

/// A seeded random sequence (xorshift64*): enough to put a few items in a reproducible random order.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    /// A sequence from `seed` (any value; zero is moved off zero).
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    /// The next number.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x.wrapping_shr(12);
        x ^= x.wrapping_shl(25);
        x ^= x.wrapping_shr(27);
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A number in `0..n` (0 when `n` is 0).
    pub fn below(&mut self, n: usize) -> usize {
        let n64 = u64::try_from(n).unwrap_or(u64::MAX);
        let r = self.next_u64().checked_rem(n64).unwrap_or(0);
        usize::try_from(r).unwrap_or(0)
    }

    /// Fisher-Yates in place.
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        let mut i = v.len();
        while i > 1 {
            let j = self.below(i);
            i = i.saturating_sub(1);
            v.swap(i, j);
        }
    }
}

/// FNV-1a over bytes, continuing from `h`.
#[must_use]
pub fn fnv(mut h: u64, bytes: &[u8]) -> u64 {
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// The FNV start value.
pub const FNV0: u64 = 0xCBF2_9CE4_8422_2325;

/// A content hash of every file under `dir` (paths and bytes, in sorted order), as 16 hex digits, and the number of
/// files. Used to show that the fixed folder never changes.
pub fn tree_hash(dir: &Path) -> Res<(String, u64)> {
    let mut files = Vec::new();
    walk(dir, dir, &mut files)?;
    files.sort();
    let mut h = FNV0;
    for rel in &files {
        h = fnv(h, rel.as_bytes());
        h = fnv(h, &[0]);
        let bytes = std::fs::read(dir.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
        h = fnv(h, &bytes);
    }
    Ok((format!("{h:016x}"), u64::try_from(files.len()).unwrap_or(0)))
}

/// The files under `dir`, as paths relative to `root` with `/`.
fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) -> Res<()> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in rd {
        let entry = entry.map_err(|e| e.to_string())?;
        let ty = entry.file_type().map_err(|e| e.to_string())?;
        let p = entry.path();
        if ty.is_dir() {
            walk(root, &p, out)?;
        } else {
            let rel = p.strip_prefix(root).map_err(|e| e.to_string())?;
            out.push(kit_core::paths::slashes(rel));
        }
    }
    Ok(())
}

/// A new random session id (UUID version 4) from the system's random source.
pub fn uuid() -> Res<String> {
    let mut b = [0u8; 16];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut b))
        .map_err(|e| format!("/dev/urandom: {e}"))?;
    if let Some(x) = b.get_mut(6) {
        *x = (*x & 0x0f) | 0x40;
    }
    if let Some(x) = b.get_mut(8) {
        *x = (*x & 0x3f) | 0x80;
    }
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    let part = |a: usize, z: usize| hex.get(a..z).unwrap_or_default().to_owned();
    Ok(format!(
        "{}-{}-{}-{}-{}",
        part(0, 8),
        part(8, 12),
        part(12, 16),
        part(16, 20),
        part(20, 32)
    ))
}

/// The last fenced block tagged json in `answer`, parsed. A block ends at the first closing fence after which its
/// text parses, so a fence inside a string (a doc comment's code block) does not cut it short. The error is empty when
/// there is no such block, else the parse error.
pub fn last_json(answer: &str) -> Result<Value, String> {
    let mut last_err = String::new();
    for (open, _) in answer.rmatch_indices("```json") {
        let body = answer.get(open.saturating_add(7)..).unwrap_or_default();
        for (close, _) in body.match_indices("```") {
            match serde_json::from_str::<Value>(body.get(..close).unwrap_or_default().trim()) {
                Ok(v) => return Ok(v),
                Err(e) => last_err = e.to_string(),
            }
        }
    }
    Err(last_err)
}

/// The value after `--name` in `args`.
#[must_use]
pub fn opt<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == name {
            return it.next().map(String::as_str);
        }
    }
    None
}

/// The median, minimum and maximum of `xs` (milliseconds), as seconds text; dashes when empty.
#[must_use]
pub fn mmm(xs: &[u64]) -> (String, String, String) {
    let mut v = xs.to_vec();
    v.sort_unstable();
    let (Some(lo), Some(hi)) = (v.first(), v.last()) else {
        return ("–".into(), "–".into(), "–".into());
    };
    let mid = v.len().checked_div(2).unwrap_or(0);
    let med = if v.len().checked_rem(2) == Some(0) {
        let a = v.get(mid.saturating_sub(1)).copied().unwrap_or(0);
        let b = v.get(mid).copied().unwrap_or(0);
        a.saturating_add(b).checked_div(2).unwrap_or(0)
    } else {
        v.get(mid).copied().unwrap_or(0)
    };
    (secs(med), secs(*lo), secs(*hi))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seeded_order_repeats_and_covers_every_item() {
        let mut a = vec![1, 2, 3, 4, 5];
        let mut b = a.clone();
        Rng::new(7).shuffle(&mut a);
        Rng::new(7).shuffle(&mut b);
        assert_eq!(a, b);
        let mut s = a.clone();
        s.sort_unstable();
        assert_eq!(s, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn a_uuid_has_the_version_4_shape() {
        let u = uuid().unwrap_or_default();
        assert_eq!(u.len(), 36);
        assert_eq!(u.get(14..15), Some("4"));
    }

    #[test]
    fn the_median_of_an_even_count_is_the_mean_of_the_middle_two() {
        assert_eq!(mmm(&[1000, 3000, 2000, 4000]).0, "2.5");
        assert_eq!(mmm(&[]).0, "–");
    }
}
