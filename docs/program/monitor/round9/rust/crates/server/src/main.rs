//! `server [--port <n>] [--repo <dir>] [--home <dir>] [--logs <dir>] [--front <dir>] [--now <ms>]`: the session
//! tool's live feed and page on 127.0.0.1 (see `app.rs`). Any error ends it with a line and exit code 1.
use std::process::ExitCode;

fn main() -> ExitCode {
    let all: Vec<String> = std::env::args().collect();
    let argv = all.get(1..).unwrap_or_default();
    match server::app::run(argv) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            server::live::log(&e.to_string());
            ExitCode::FAILURE
        }
    }
}
