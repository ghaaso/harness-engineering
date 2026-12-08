//! The reader: the session files to the page's data (level 1 of the Rust move). Design: `DESIGN.md`.
pub mod app_records;
pub mod asks;
pub mod cache;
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
pub mod refusals;
pub mod said;
pub mod settings_hooks;
pub mod snapshot;
pub mod starter;
pub mod status;
pub mod takeover;
pub mod transcript;

use error::{Diag, ReadError};
use model::ToolData;
use std::path::{Path, PathBuf};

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

/// The store of sessions for the user whose home folder is `home`, where Claude Code keeps it for any user: the
/// `projects` folder of its config folder, that is `CLAUDE_CONFIG_DIR` when the variable is set, else `<home>/.claude`.
/// Every reader and watcher finds the store through this one function, so the place read and the place watched agree.
#[must_use]
pub fn store_of(home: &Path) -> PathBuf {
    settings_hooks::config_dir_of(home).join("projects")
}

/// [`store_of`] with the config folder's variable given (`None` or empty: not set).
#[must_use]
pub fn store_at(home: &Path, config_env: Option<&std::ffi::OsStr>) -> PathBuf {
    settings_hooks::config_dir(home, config_env).join("projects")
}

/// Hours back from now in which a session's end is read for an open question.
const ASK_WINDOW_MS: f64 = 48.0 * 3_600_000.0;

/// The folder of the user's local application data for the home folder `home`: `<home>/AppData/Local`, where Windows
/// keeps that user's `LOCALAPPDATA`. The app's records are found under it by the user's own profiles, never by this
/// PC's names (R-052), and a fixture's home gives the fixture's records, never the real ones.
#[must_use]
pub fn app_data_of(home: &Path) -> PathBuf {
    // macOS keeps a user's application data under Library/Application Support. Where the desktop app keeps its records
    // there was not seen on a Mac (2026-12-03): if they are not under it, the page rests on the session files alone.
    if cfg!(target_os = "macos") {
        return home.join("Library").join("Application Support");
    }
    home.join("AppData").join("Local")
}

/// One read with the app's records found under the home folder (`app_data_of(&args.home)`); see [`read_all_from`].
///
/// # Errors
/// A `ReadError` when the embedded inputs or the sessions folder cannot be read.
pub fn read_all(args: &Args, diag: &mut Diag) -> Result<ToolData, ReadError> {
    read_all_from(args, &app_data_of(&args.home), diag)
}

/// One read: sessions, the desktop app's records under `app_data` (its `Claude-Data/<profile>/claude-code-sessions`
/// folders), hook logs and asks to the page's data. The first page (`ToolData.first_page`: each session's files,
/// starter, take-over, status and status changes, each with how it is known) rests on the session files and those
/// records; with no record found it rests on the session files alone. Nothing is written. Skipped lines are counted in
/// `diag`.
///
/// # Errors
/// A `ReadError` when the embedded inputs or the sessions folder cannot be read.
pub fn read_all_from(args: &Args, app_data: &Path, diag: &mut Diag) -> Result<ToolData, ReadError> {
    read_all_with(args, app_data, None, None, diag)
}

/// [`read_all`] with the read cache (`cache.rs`): each session file and hook log is parsed only from where `cache`'s
/// last read of it ended (the whole file when it is new, rewritten or shorter), and the result is the same as
/// [`read_all`]'s. Keep one cache for the reads of a run; [`cache::Cache::save`] and [`cache::Cache::load`] keep it
/// between runs in [`cache::cache_file_of`] the home folder. `cache.stats()` then tells what this read parsed.
///
/// # Errors
/// A `ReadError` when the embedded inputs or the sessions folder cannot be read.
pub fn read_all_cached(
    args: &Args,
    cache: &mut cache::Cache,
    diag: &mut Diag,
) -> Result<ToolData, ReadError> {
    read_newest_cached(args, cache, None, diag)
}

/// [`read_all_cached`] of the `newest` session files of the store only (all when `None`): the first read after a start
/// reads the newest files first, in batches, and sends each batch's data (`snapshot::read_snapshot_part`). The data's
/// `scope` says how many session files and project folders were read of how many, and is whole when all were; a read of
/// all of them gives the same data as [`read_all`].
///
/// # Errors
/// A `ReadError` when the embedded inputs or the sessions folder cannot be read.
pub fn read_newest_cached(
    args: &Args,
    cache: &mut cache::Cache,
    newest: Option<usize>,
    diag: &mut Diag,
) -> Result<ToolData, ReadError> {
    cache.begin();
    let data = read_all_with(
        args,
        &app_data_of(&args.home),
        Some(&mut *cache),
        newest,
        diag,
    );
    cache.end();
    data
}

fn read_all_with(
    args: &Args,
    app_data: &Path,
    mut cache: Option<&mut cache::Cache>,
    newest: Option<usize>,
    diag: &mut Diag,
) -> Result<ToolData, ReadError> {
    let replay = embedded::replay()?;
    let px = embedded::parts_index()?;
    let store = store_of(&args.home);
    let sources = snapshot::Sources {
        store: store.clone(),
        repo: args.repo.clone(),
        only: args.folders.clone(),
    };
    let record_folders = app_records::record_folders(app_data);
    let records = app_records::read_records(&record_folders, diag);
    let mut snap = snapshot::read_snapshot_part(
        &sources,
        &records,
        args.now,
        &px,
        diag,
        cache.as_deref_mut(),
        newest,
    )?;
    let hook_lines = hooks::read_hook_logs_with(&args.logs, cache.as_deref_mut(), diag);
    snap.scope.not_read = not_read(&store, &args.logs, app_data, &record_folders);
    let partial = !snap.scope.whole;
    let asks = asks::read_asks_with(
        &snap.sessions,
        &store,
        args.now - ASK_WINDOW_MS,
        cache,
        partial,
    );
    Ok(convert::to_tool_data(
        &snap,
        &replay,
        &hook_lines,
        &asks,
        args.now,
        diag.skipped,
    ))
}

/// What a read finds absent of the user's Claude Code data, each with why, so the page says it instead of showing it as
/// nothing (R-090, R-052): the sessions store, the hook logs, the desktop app's records. Each is looked for the way
/// Claude Code and the desktop app place it for any user; an absent one is a fact of this machine, not a fault.
fn not_read(
    store: &Path,
    logs: &Path,
    app_data: &Path,
    record_folders: &[PathBuf],
) -> Vec<model::NotRead> {
    let mut out = Vec::new();
    let mut say = |what: &str, why: String| {
        out.push(model::NotRead {
            what: what.to_string(),
            why,
        });
    };
    if !store.is_dir() {
        say("sessions", format!("no folder {}", store.display()));
    }
    let has_log = std::fs::read_dir(logs).is_ok_and(|rd| {
        rd.filter_map(Result::ok)
            .any(|e| e.file_name().to_string_lossy().ends_with(".jsonl"))
    });
    if !logs.is_dir() {
        say("hook logs", format!("no folder {}", logs.display()));
    } else if !has_log {
        say("hook logs", format!("no log in {}", logs.display()));
    }
    if record_folders.is_empty() {
        say(
            "desktop app records",
            format!(
                "none under {}: who started a session and whether it is archived rest on the session files alone",
                app_data.join("Claude-Data").display()
            ),
        );
    }
    out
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

/// The folder of the app's records: `--app-data <dir>` when given, else [`app_data_of`] the home folder.
///
/// # Errors
/// `ReadError::Args` when `--app-data` is given without a folder.
pub fn parse_app_data(argv: &[String], home: &Path) -> Result<PathBuf, ReadError> {
    match argv.iter().position(|a| a == "--app-data") {
        None => Ok(app_data_of(home)),
        Some(k) => argv
            .get(k.saturating_add(1))
            .filter(|v| !v.starts_with("--"))
            .map(PathBuf::from)
            .ok_or_else(|| ReadError::Args("--app-data names no folder".to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ts-S21: the store is the config folder's `projects`: `CLAUDE_CONFIG_DIR` when set, else `<home>/.claude`.
    #[test]
    fn the_store_is_under_claude_config_dir_when_set_else_under_the_home() {
        let home = Path::new("/h/sam");
        assert_eq!(store_at(home, None), home.join(".claude").join("projects"));
        assert_eq!(
            store_at(home, Some(std::ffi::OsStr::new(""))),
            home.join(".claude").join("projects")
        );
        assert_eq!(
            store_at(home, Some(std::ffi::OsStr::new("/srv/conf"))),
            Path::new("/srv/conf").join("projects")
        );
    }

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

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn the_app_records_are_looked_for_under_the_home_given() {
        let home = Path::new("C:/fixture/home");
        assert!(
            parse_app_data(&argv(&["--home", "C:/fixture/home"]), home)
                .is_ok_and(|d| d == home.join("AppData").join("Local"))
        );
    }

    #[test]
    fn a_folder_given_for_the_app_records_is_the_one_read() {
        assert!(
            parse_app_data(&argv(&["--app-data", "D:/other"]), Path::new("h"))
                .is_ok_and(|d| d.as_path() == Path::new("D:/other"))
        );
    }

    #[test]
    fn an_app_data_flag_without_a_folder_is_an_error() {
        assert!(parse_app_data(&argv(&["--app-data", "--now", "5"]), Path::new("h")).is_err());
        assert!(parse_app_data(&argv(&["--app-data"]), Path::new("h")).is_err());
    }
}
