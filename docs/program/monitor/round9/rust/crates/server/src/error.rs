//! The server program's one error type (FAILURE-MODES.md FM-21): what failed, and the address, path or option it
//! failed on.

use std::fmt;
use std::path::PathBuf;

/// Why the server program could not start or go on.
#[derive(Debug)]
pub enum ServeError {
    /// An option is missing its value or the value is not usable.
    Args(String),
    /// The listening socket could not be opened.
    Bind {
        /// The address asked for.
        addr: String,
        /// The cause.
        source: std::io::Error,
    },
    /// A worker thread could not be started.
    Thread {
        /// Which worker.
        what: &'static str,
        /// The cause.
        source: std::io::Error,
    },
    /// A folder the program needs could not be read.
    Io {
        /// The folder.
        path: PathBuf,
        /// The cause.
        source: std::io::Error,
    },
}

impl fmt::Display for ServeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Args(why) => write!(f, "options: {why}"),
            Self::Bind { addr, source } => write!(f, "cannot listen on {addr}: {source}"),
            Self::Thread { what, source } => write!(f, "cannot start the {what} thread: {source}"),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl std::error::Error for ServeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Args(_) => None,
            Self::Bind { source, .. } | Self::Thread { source, .. } | Self::Io { source, .. } => {
                Some(source)
            }
        }
    }
}
