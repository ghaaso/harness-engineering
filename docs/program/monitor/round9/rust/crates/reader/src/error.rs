//! The error type of the reader and the notes of what it skipped (FM-21).

use std::fmt;
use std::path::{Path, PathBuf};

/// Why a read failed; each variant carries its cause.
#[derive(Debug)]
pub enum ReadError {
    /// A file or folder could not be read.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// A JSON text did not parse.
    Json {
        what: String,
        source: serde_json::Error,
    },
    /// A pattern of the parts list did not compile.
    Regex { pattern: String, message: String },
    /// The program was started with wrong arguments.
    Args(String),
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Json { what, source } => write!(f, "{what}: bad JSON: {source}"),
            Self::Regex { pattern, message } => write!(f, "pattern {pattern}: {message}"),
            Self::Args(message) => write!(f, "arguments: {message}"),
        }
    }
}

impl std::error::Error for ReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Json { source, .. } => Some(source),
            Self::Regex { .. } | Self::Args(_) => None,
        }
    }
}

/// What the read skipped: every bad line is counted, the first ones are named with file and line.
#[derive(Debug, Default)]
pub struct Diag {
    /// The number of lines skipped.
    pub skipped: u64,
    /// The first notes, `file:line: why`.
    pub notes: Vec<String>,
}

/// How many notes are kept.
const NOTES_KEPT: usize = 50;

impl Diag {
    /// Counts one skipped line of a file (`line` counts from 1).
    pub fn skip(&mut self, file: &Path, line: usize, why: &str) {
        self.skipped = self.skipped.saturating_add(1);
        self.note(format!("{}:{line}: {why}", file.display()));
    }

    /// Keeps a note that is not a skipped line.
    pub fn note(&mut self, text: String) {
        if self.notes.len() < NOTES_KEPT {
            self.notes.push(text);
        }
    }

    /// Takes in what another read skipped (a file read on its own thread), after what this one holds.
    pub fn absorb(&mut self, other: Self) {
        self.skipped = self.skipped.saturating_add(other.skipped);
        for text in other.notes {
            self.note(text);
        }
    }
}
