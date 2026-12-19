//! Errors of the layout. Every export of the glue returns them as values (FM-30): no panic reaches Wasm.

use std::fmt;

/// What can go wrong while laying out or decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutError {
    /// An id the data names is not in it (`what`, `id`).
    Missing(&'static str, String),
    /// A draw-list buffer that does not decode (`position`, `why`).
    BadList(usize, &'static str),
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(what, id) => write!(f, "{what} {id} is not in the data"),
            Self::BadList(at, why) => write!(f, "draw list entry {at}: {why}"),
        }
    }
}

impl std::error::Error for LayoutError {}
