//! The opened session's files at level 3 (draw.js "that session's files, by the folder they live in"): the files it and
//! its running helpers used, with reads and writes; the picked file's links (files it names, files that name it), those
//! the session did not use folded into a count unless `cfg.unfold`; folders (`folderOf`, small subfolders merged up),
//! columns of files inside a folder, folders in rows no wider than `maxW` with a lane under each row for link lines;
//! the folder and file nodes and `anchors.file`.

use super::input::{Link, ReadWrite};
use super::tree::{HelperSlot, Tree};
use super::wall::Wall;
use super::{Ctx, Out};

/// Why a file is drawn that the session did not use.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Extra {
    /// Used by the session or its helpers.
    #[default]
    No,
    /// The picked file itself.
    Sel,
    /// Named by the picked file.
    Out,
    /// Names the picked file.
    In,
}

/// One file (`fm[p]`).
#[derive(Debug, Clone, Default)]
pub struct FileSlot {
    pub id: String,
    pub lit: bool,
    pub self_used: bool,
    pub helpers: f64,
    pub rw: Option<ReadWrite>,
    pub extra: Extra,
    /// Index into `Files::folders`.
    pub folder: usize,
    pub h: f64,
    pub dx: f64,
    pub dy: f64,
}

/// One folder box.
#[derive(Debug, Clone, Default)]
pub struct Folder {
    pub name: String,
    /// Indices into `Files::files`, sorted by name.
    pub files: Vec<usize>,
    pub writes: bool,
    pub extra: Extra,
    pub cols: f64,
    pub w: f64,
    pub h: f64,
    pub x: f64,
    pub y: f64,
    pub row: usize,
    /// Its column among the folders of its row.
    pub ci: usize,
}

/// Where a drawn file sits (`pos[id]`).
#[derive(Debug, Clone, Copy, Default)]
pub struct FilePos {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub folder: usize,
    /// Its middle height (`my`).
    pub my: f64,
}

/// What the files section placed, for the tracks and labels.
#[derive(Debug, Clone, Default)]
pub struct Files {
    pub files: Vec<FileSlot>,
    pub folders: Vec<Folder>,
    /// The picked file's links to drawn files, in their order.
    pub lout: Vec<(String, Link)>,
    pub lin: Vec<(String, Link)>,
    /// Linked files folded into one count.
    pub n_fold: f64,
    pub all_w: f64,
    pub y_f: f64,
    pub files_bottom: f64,
    /// Space under each row of folders for link lines (`LANE`).
    pub lane: f64,
    pub pos: Vec<(String, FilePos)>,
}

/// `folderOf(file)`: `outside the repository`, `repository root`, or the first two folders of the path.
#[must_use]
pub fn folder_of(_file: &str) -> String {
    String::new()
}

/// Collects the files and folders and places them.
#[must_use]
pub fn lay_files(_ctx: &Ctx<'_>, _tree: &Tree, _hs: &[HelperSlot]) -> Files {
    Files::default()
}

/// The folder curves from the session, the `fold:` and `p:` nodes, `anchors.file`.
pub fn draw_files(_ctx: &Ctx<'_>, _tree: &Tree, _wall: &Wall, _files: &mut Files, _out: &mut Out) {}
