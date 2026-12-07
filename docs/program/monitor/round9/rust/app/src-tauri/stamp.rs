//! The freshness stamp of the committed Wasm pair (`front/wasm/picture.js`, `picture_bg.wasm`). The pair is the
//! wasm-bindgen output of the `glue` crate and its two dependencies; nothing rebuilds it with `cargo build`, so a
//! change to those sources leaves it stale without a sign. The stamp (`picture.stamp`, next to this file) lists each
//! source file with a hash taken when the pair was built; the build compares the sources with it and names every file
//! that differs. This file is shared by `build.rs` (`#[path]`) and by `tests/stamp.rs`, so it has no dependency.
use std::collections::BTreeMap;
use std::path::Path;

/// The sources the pair is built from, relative to the workspace root (a folder is read whole, a file alone).
pub const SOURCES: [&str; 4] = [
    "crates/picture/src",
    "crates/truth/src",
    "glue/src",
    "glue/Cargo.toml",
];

/// The command lines that rebuild the pair and renew the stamp, named in the refusal.
pub const REBUILD: &str = "cargo build -p glue --release --target wasm32-unknown-unknown; \
wasm-bindgen target/wasm32-unknown-unknown/release/glue.wasm --out-dir app/src-tauri/front/wasm --out-name picture \
--target web --no-typescript --remove-name-section; then WASM_STAMP_WRITE=1 cargo build -p session-tool";

/// FNV-1a (64 bit) of `bytes` with carriage returns left out, so a checkout with other line endings hashes the same.
/// A change detector, not a security hash.
#[must_use]
pub fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes.iter().filter(|b| **b != b'\r') {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn walk(root: &Path, rel: &str, out: &mut BTreeMap<String, u64>) -> Result<(), String> {
    let path = root.join(rel);
    if path.is_dir() {
        let entries = std::fs::read_dir(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", path.display()))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            walk(root, &format!("{rel}/{name}"), out)?;
        }
    } else {
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        out.insert(rel.to_string(), hash_bytes(&bytes));
    }
    Ok(())
}

/// The hash of every file under `sources` (paths relative to `root`, written with `/`).
///
/// # Errors
/// A source that cannot be read.
pub fn collect(root: &Path, sources: &[&str]) -> Result<BTreeMap<String, u64>, String> {
    let mut out = BTreeMap::new();
    for rel in sources {
        walk(root, rel, &mut out)?;
    }
    Ok(out)
}

/// The stamp's text: one line per file, `<16 hex digits> <path>`.
#[must_use]
pub fn render(files: &BTreeMap<String, u64>) -> String {
    files
        .iter()
        .map(|(path, h)| format!("{h:016x} {path}\n"))
        .collect()
}

/// The files a stamp's text lists (a line that does not read is left out, so the file shows as changed).
#[must_use]
pub fn parse(text: &str) -> BTreeMap<String, u64> {
    text.lines()
        .filter_map(|line| {
            let (hex, path) = line.split_once(' ')?;
            Some((path.to_string(), u64::from_str_radix(hex, 16).ok()?))
        })
        .collect()
}

/// The files whose hash differs from the stamp, or that are new or gone, in path order.
#[must_use]
pub fn stale(stamped: &BTreeMap<String, u64>, now: &BTreeMap<String, u64>) -> Vec<String> {
    let mut names: Vec<String> = now
        .iter()
        .filter(|(path, h)| stamped.get(*path) != Some(*h))
        .map(|(path, _)| path.clone())
        .collect();
    names.extend(
        stamped
            .keys()
            .filter(|path| !now.contains_key(*path))
            .cloned(),
    );
    names.sort();
    names
}

/// Compares the sources under `root` with the stamp's text.
///
/// # Errors
/// An unreadable source, or the list of files that differ from the stamp with the rebuild commands.
pub fn check(root: &Path, sources: &[&str], stamp_text: &str) -> Result<(), String> {
    let names = stale(&parse(stamp_text), &collect(root, sources)?);
    if names.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "the Wasm pair front/wasm/picture.js and picture_bg.wasm is older than its sources; changed since it was \
             built: {}. Rebuild it: {REBUILD}",
            names.join(", ")
        ))
    }
}
