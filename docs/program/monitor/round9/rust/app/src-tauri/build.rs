//! The window's build: the page the program serves is `front/index.html`, built into the program. When the source
//! tree holds the tool's page (`round9/tool/index.html`), the given page is that page with the repository's path taken
//! out (the page uses it only when opened from the disk, never when served), so the program holds no path of this PC.
use std::io::Write;
use std::path::Path;

/// The page's line that names the repository: `window.TOOL_EXTRA = {"repo":"<path>",...`.
const REPO_FIELD: &str = "window.TOOL_EXTRA = {\"repo\":\"";

/// The page with the repository's path emptied.
fn given_page(page: &str) -> String {
    let Some(start) = page
        .find(REPO_FIELD)
        .and_then(|i| i.checked_add(REPO_FIELD.len()))
    else {
        return page.to_owned();
    };
    let (head, rest) = page.split_at(start);
    match rest.find('"') {
        Some(end) => {
            let (_, tail) = rest.split_at(end);
            format!("{head}{tail}")
        }
        None => page.to_owned(),
    }
}

fn refresh_page(manifest: &Path) -> Result<(), String> {
    let tool = manifest.join("../../../tool/index.html");
    let front = manifest.join("front");
    let given = front.join("index.html");
    let mut out = std::io::stdout().lock();
    for watched in [&tool, &given] {
        writeln!(out, "cargo:rerun-if-changed={}", watched.display()).map_err(|e| e.to_string())?;
    }
    let Ok(page) = std::fs::read_to_string(&tool) else {
        return if given.exists() {
            Ok(())
        } else {
            Err(format!(
                "no page: neither {} nor {}",
                tool.display(),
                given.display()
            ))
        };
    };
    let want = given_page(&page);
    if std::fs::read_to_string(&given).ok().as_deref() != Some(want.as_str()) {
        std::fs::create_dir_all(&front).map_err(|e| format!("{}: {e}", front.display()))?;
        std::fs::write(&given, want).map_err(|e| format!("{}: {e}", given.display()))?;
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").map_err(|e| e.to_string())?;
    refresh_page(Path::new(&manifest))?;
    tauri_build::build();
    Ok(())
}
