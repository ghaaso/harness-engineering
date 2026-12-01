//! The reader: the session files to the page's data (level 1 of the Rust move). Design: `DESIGN.md`.
pub mod app_records;
pub mod asks;
pub mod convert;
pub mod embedded;
pub mod error;
pub mod hooks;
pub mod js;
pub mod lines;
pub mod measure;
pub mod model;
pub mod paths;
pub mod plan;
pub mod snapshot;
pub mod starter;
pub mod status;
pub mod takeover;
pub mod transcript;

use error::{Diag, ReadError};
use model::ToolData;
use std::path::PathBuf;

/// The folders and the time of one read.
#[derive(Debug, Clone)]
pub struct Args {
    /// "Now" in epoch ms.
    pub now: f64,
    /// The home folder: its `.claude/projects` holds the sessions.
    pub home: PathBuf,
    /// The repository.
    pub repo: PathBuf,
    /// The folder of the hooks' logs.
    pub logs: PathBuf,
    /// The project folders under `.claude/projects` to read (by name); empty reads every one.
    pub folders: Vec<PathBuf>,
}

/// Hours back from now in which a session's end is read for an open question.
const ASK_WINDOW_MS: f64 = 48.0 * 3_600_000.0;

/// One read: sessions, hook logs and asks to the page's data. Skipped lines are counted in `diag`.
///
/// # Errors
/// A `ReadError` when the embedded inputs or the sessions folder cannot be read.
pub fn read_all(args: &Args, diag: &mut Diag) -> Result<ToolData, ReadError> {
    let replay = embedded::replay()?;
    let px = embedded::parts_index()?;
    let store = args.home.join(".claude").join("projects");
    let sources = snapshot::Sources {
        store: store.clone(),
        repo: args.repo.clone(),
        only: args.folders.clone(),
    };
    let snap = snapshot::read_snapshot(&sources, args.now, &px, diag)?;
    let hook_lines = hooks::read_hook_logs(&args.logs, diag);
    let asks = asks::read_asks(&snap.sessions, &store, args.now - ASK_WINDOW_MS);
    Ok(convert::to_tool_data(
        &snap,
        &replay,
        &hook_lines,
        &asks,
        args.now,
        diag.skipped,
    ))
}

/// Reads the program's arguments: `--now <ms> --home <dir> --repo <dir> --logs <dir>`.
///
/// # Errors
/// `ReadError::Args` when one is missing or `--now` is not a number.
pub fn parse_args(argv: &[String]) -> Result<Args, ReadError> {
    let find = |name: &str| -> Result<&String, ReadError> {
        argv.iter()
            .position(|a| a == name)
            .and_then(|k| argv.get(k.saturating_add(1)))
            .ok_or_else(|| ReadError::Args(format!("{name} is missing")))
    };
    let now = find("--now")?
        .parse::<f64>()
        .map_err(|e| ReadError::Args(format!("--now: {e}")))?;
    Ok(Args {
        now,
        home: PathBuf::from(find("--home")?),
        repo: PathBuf::from(find("--repo")?),
        logs: PathBuf::from(find("--logs")?),
        folders: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arguments_are_read() {
        let argv: Vec<String> = ["--now", "5", "--home", "h", "--repo", "r", "--logs", "l"]
            .iter()
            .map(ToString::to_string)
            .collect();
        assert!(parse_args(&argv).is_ok_and(|a| js::feq(a.now, 5.0) && a.logs.as_path() == std::path::Path::new("l")));
    }

    #[test]
    fn a_missing_argument_is_an_error() {
        assert!(parse_args(&["--now".to_string(), "5".to_string()]).is_err());
    }
}
