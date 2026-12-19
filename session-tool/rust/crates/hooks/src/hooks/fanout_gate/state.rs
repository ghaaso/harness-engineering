//! The session's state file: the `.md` file that names the session as `Session <first 8 characters>`, with the
//! cap, the meter line, the Fable meter line and every session it names.

use super::Where;
use super::fsx;
use super::jsv::{Js, Thrown};
use super::patterns::{self, Patterns};
use crate::shared::js;
use std::path::PathBuf;
use std::time::UNIX_EPOCH;

/// What the state file says.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    /// The file.
    pub path: PathBuf,
    /// The file below the root, with forward slashes (as the messages name it).
    pub rel: String,
    /// The last `Cap ... <n> M tokens`, in tokens.
    pub cap: Option<f64>,
    /// The last `Meter line ... <n> %`.
    pub line: Option<f64>,
    /// The last `Fable meter line ... <n> %`.
    pub fable_line: Option<f64>,
    /// Every `session <8 hex digits>` it names, lower case, each once, in order.
    pub sessions: Vec<String>,
}

/// The time a file was last changed, in nanoseconds either side of 1970 (`statSync(p).mtimeMs`, finer).
fn mtime(p: &std::path::Path) -> Option<i128> {
    let t = std::fs::metadata(p).ok()?.modified().ok()?;
    match t.duration_since(UNIX_EPOCH) {
        Ok(d) => i128::try_from(d.as_nanos()).ok(),
        Err(e) => i128::try_from(e.duration().as_nanos())
            .ok()
            .and_then(i128::checked_neg),
    }
}

/// `stateFile(sess8)`: the most recently changed `.md` file of the state folder that names the session.
///
/// # Errors
/// Where the JavaScript throws: a file that matched but cannot be stat'ed while the matches are sorted.
pub fn state_file(p: &Patterns, w: &Where<'_>, sess8: &str) -> Js<Option<State>> {
    let dir = match w.kit {
        Some(k) => k.state.clone(),
        None => w.root.join("research-tree").join("build"),
    };
    let Some(entries) = fsx::list(&dir) else {
        return Ok(None);
    };
    let hits: Vec<PathBuf> = entries
        .iter()
        .filter(|e| e.name.ends_with(".md"))
        .map(|e| dir.join(&e.name))
        .filter(|f| p.names_session(&fsx::read_text(f).unwrap_or_default(), sess8))
        .collect();
    let path = if hits.len() > 1 {
        let mut timed = Vec::with_capacity(hits.len());
        for h in hits {
            let Some(t) = mtime(&h) else {
                return Err(Thrown(format!(
                    "ENOENT: no such file or directory, stat '{}'",
                    h.display()
                )));
            };
            timed.push((t, h));
        }
        // Newest first; a stable sort keeps the listing order of equal times, as the JavaScript's does.
        timed.sort_by_key(|t| std::cmp::Reverse(t.0));
        timed.into_iter().next().map(|(_, h)| h)
    } else {
        hits.into_iter().next()
    };
    let Some(path) = path else {
        return Ok(None);
    };
    let text = fsx::read_text(&path).unwrap_or_default();
    let (mut cap, mut line, mut fable_line) = (None, None, None);
    for l in patterns::split_lines(&text) {
        let s = p.strip_lead(l);
        if p.cap_line(s)
            && let Some(c) = p.cap_num(s)
        {
            cap = Some(c);
        }
        if let Some(m) = p.meter(s) {
            line = Some(m);
        }
        if let Some(m) = p.fable(s) {
            fable_line = Some(m);
        }
    }
    let mut sessions: Vec<String> = Vec::new();
    for s in p.sessions(&text) {
        if !sessions.contains(&s) {
            sessions.push(s);
        }
    }
    // `path.slice(ROOT.length + 1)`, counted in UTF-16 units as JavaScript counts.
    let root_len = js::len(&w.root.to_string_lossy()).saturating_add(1);
    let units = js::utf16(&path.to_string_lossy());
    let rel = String::from_utf16_lossy(units.get(root_len..).unwrap_or(&[])).replace('\\', "/");
    Ok(Some(State {
        path,
        rel,
        cap,
        line,
        fable_line,
        sessions,
    }))
}
