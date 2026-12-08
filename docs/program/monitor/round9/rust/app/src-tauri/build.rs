//! The window's build. The page the program serves is the committed glue page `front/index.html`, built into the
//! program by `include_bytes!`; the build reads it and never writes it (it writes no tracked file at all).
//!
//! The page's scripts under `/wasm/` are one folder, `front/wasm/`: the picture's wasm-bindgen pair (committed) and the
//! glue's two scripts, which have one source, `glue/js/`. The build copies those two into `front/wasm/` whenever they
//! differ, so the folder given out is whole and cannot drift from the source; `front/wasm/.gitignore` keeps the copies
//! out of the repository.
//!
//! The picture pair is checked for freshness (`stamp.rs`): `picture.stamp` holds a hash of each source the pair is
//! built from. A source that differs names itself in a warning, and stops a release build (the build that is given
//! out). After rebuilding the pair, `WASM_STAMP_WRITE=1 cargo build -p session-tool` writes the stamp afresh: the one
//! time the build writes a file, and only when asked.
//!
//! The target folder is `.cargo/config.toml`'s `target-dir` (this PC's default, left as it is: protected, FM-02).
//! Another machine sets `CARGO_TARGET_DIR` (or `--target-dir`), which Cargo reads before that line.
use std::io::Write;
use std::path::Path;

#[path = "stamp.rs"]
mod stamp;

/// The glue's scripts, in `glue/js/` (their one source) and copied into `front/wasm/`.
const GLUE_SCRIPTS: [&str; 2] = ["glue.js", "planview.js"];

/// What the served page must load: the glue, from the program's `/wasm/` route.
const GLUE_TAG: &str = "src=\"/wasm/glue.js\"";

/// The page must be the glue page (a page without the glue serves no plan view and no Wasm).
fn check_page(page: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(page).map_err(|e| format!("{}: {e}", page.display()))?;
    if text.contains(GLUE_TAG) {
        Ok(())
    } else {
        Err(format!(
            "{} does not load the glue ({GLUE_TAG}): the window must serve the glue page",
            page.display()
        ))
    }
}

/// Copies each glue script from `glue/js/` into `front/wasm/` when the copy is missing or differs.
fn copy_glue(source: &Path, wasm: &Path) -> Result<(), String> {
    for name in GLUE_SCRIPTS {
        let from = source.join(name);
        let to = wasm.join(name);
        let want = std::fs::read(&from).map_err(|e| format!("{}: {e}", from.display()))?;
        if std::fs::read(&to).ok().as_deref() != Some(want.as_slice()) {
            std::fs::write(&to, &want).map_err(|e| format!("{}: {e}", to.display()))?;
        }
    }
    Ok(())
}

/// Writes the stamp from the sources (when `WASM_STAMP_WRITE` is set), or checks the sources against it.
fn picture_stamp(root: &Path, stamp_file: &Path, release: bool) -> Result<(), String> {
    if std::env::var_os("WASM_STAMP_WRITE").is_some() {
        let files = stamp::collect(root, &stamp::SOURCES)?;
        return std::fs::write(stamp_file, stamp::render(&files))
            .map_err(|e| format!("{}: {e}", stamp_file.display()));
    }
    let text = std::fs::read_to_string(stamp_file).unwrap_or_default();
    match stamp::check(root, &stamp::SOURCES, &text) {
        Err(message) if release => Err(message),
        Err(message) => {
            let mut out = std::io::stdout().lock();
            writeln!(out, "cargo:warning={message}").map_err(|e| e.to_string())
        }
        Ok(()) => Ok(()),
    }
}

fn main() -> Result<(), String> {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").map_err(|e| e.to_string())?;
    let manifest = Path::new(&manifest);
    let page = manifest.join("front/index.html");
    let wasm = manifest.join("front/wasm");
    let source = manifest.join("../../glue/js");
    let mut out = std::io::stdout().lock();
    writeln!(out, "cargo:rerun-if-changed={}", page.display()).map_err(|e| e.to_string())?;
    for name in GLUE_SCRIPTS {
        for dir in [&source, &wasm] {
            writeln!(out, "cargo:rerun-if-changed={}", dir.join(name).display())
                .map_err(|e| e.to_string())?;
        }
    }
    let root = manifest.join("../..");
    let stamp_file = manifest.join("picture.stamp");
    writeln!(out, "cargo:rerun-if-changed={}", stamp_file.display()).map_err(|e| e.to_string())?;
    writeln!(out, "cargo:rerun-if-env-changed=WASM_STAMP_WRITE").map_err(|e| e.to_string())?;
    for source in stamp::SOURCES {
        writeln!(
            out,
            "cargo:rerun-if-changed={}",
            root.join(source).display()
        )
        .map_err(|e| e.to_string())?;
    }
    drop(out);
    let release = std::env::var("PROFILE").is_ok_and(|p| p == "release");
    picture_stamp(&root, &stamp_file, release)?;
    check_page(&page)?;
    copy_glue(&source, &wasm)?;
    tauri_build::build();
    Ok(())
}
