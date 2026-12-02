//! The window's build. The page the program serves is the committed glue page `front/index.html`, built into the
//! program by `include_bytes!`; the build reads it and never writes it (it writes no tracked file at all).
//!
//! The page's scripts under `/wasm/` are one folder, `front/wasm/`: the picture's wasm-bindgen pair (committed) and the
//! glue's two scripts, which have one source, `glue/js/`. The build copies those two into `front/wasm/` whenever they
//! differ, so the folder given out is whole and cannot drift from the source; `front/wasm/.gitignore` keeps the copies
//! out of the repository.
use std::io::Write;
use std::path::Path;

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
    check_page(&page)?;
    copy_glue(&source, &wasm)?;
    tauri_build::build();
    Ok(())
}
