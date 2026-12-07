//! The freshness stamp of the Wasm pair (`stamp.rs`, used by `build.rs`): a changed source names itself, an unchanged
//! one passes, a new or removed source is seen, and a stamp written from the sources passes.

#[path = "../stamp.rs"]
mod stamp;

use std::path::{Path, PathBuf};

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("stamp-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    std::fs::create_dir_all(d.join("crates/picture/src")).ok();
    std::fs::create_dir_all(d.join("glue")).ok();
    std::fs::write(d.join("crates/picture/src/a.rs"), "fn a() {}\n").ok();
    std::fs::write(d.join("crates/picture/src/b.rs"), "fn b() {}\n").ok();
    std::fs::write(d.join("glue/Cargo.toml"), "[package]\n").ok();
    d
}

const SOURCES: [&str; 2] = ["crates/picture/src", "glue/Cargo.toml"];

fn stamp_of(root: &Path) -> String {
    stamp::collect(root, &SOURCES)
        .map(|f| stamp::render(&f))
        .unwrap_or_default()
}

#[test]
fn unchanged_sources_pass() {
    let d = folder("same");
    let text = stamp_of(&d);
    assert!(
        text.lines().count() == 3,
        "the stamp lists three files: {text}"
    );
    assert_eq!(stamp::check(&d, &SOURCES, &text), Ok(()));
}

#[test]
fn a_changed_source_fails_and_names_the_file() {
    let d = folder("changed");
    let text = stamp_of(&d);
    std::fs::write(d.join("crates/picture/src/a.rs"), "fn a() { 1; }\n").ok();
    let got = stamp::check(&d, &SOURCES, &text);
    assert!(got.is_err(), "a changed source must fail");
    let message = got.err().unwrap_or_default();
    assert!(message.contains("crates/picture/src/a.rs"), "{message}");
    assert!(
        !message.contains("b.rs"),
        "an unchanged file is not named: {message}"
    );
    assert!(
        message.contains("WASM_STAMP_WRITE=1"),
        "the refusal names the way out: {message}"
    );
}

#[test]
fn a_new_and_a_removed_source_are_named() {
    let d = folder("added");
    let text = stamp_of(&d);
    std::fs::write(d.join("crates/picture/src/c.rs"), "fn c() {}\n").ok();
    std::fs::remove_file(d.join("crates/picture/src/b.rs")).ok();
    let message = stamp::check(&d, &SOURCES, &text).err().unwrap_or_default();
    assert!(message.contains("crates/picture/src/c.rs"), "{message}");
    assert!(message.contains("crates/picture/src/b.rs"), "{message}");
}

#[test]
fn line_endings_do_not_change_the_hash() {
    let d = folder("eol");
    let text = stamp_of(&d);
    std::fs::write(d.join("crates/picture/src/a.rs"), "fn a() {}\r\n").ok();
    assert_eq!(stamp::check(&d, &SOURCES, &text), Ok(()));
}

#[test]
fn no_stamp_means_every_source_is_named() {
    let d = folder("none");
    let message = stamp::check(&d, &SOURCES, "").err().unwrap_or_default();
    assert!(
        message.contains("glue/Cargo.toml") && message.contains("a.rs"),
        "{message}"
    );
}

#[test]
fn the_committed_stamp_matches_the_committed_sources() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(manifest.join("picture.stamp")).unwrap_or_default();
    let root = manifest.join("../..");
    assert_eq!(stamp::check(&root, &stamp::SOURCES, &text), Ok(()));
}
