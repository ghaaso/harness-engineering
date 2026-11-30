//! Label placement at level 3 (draw.js "the title; how many links have a line; the fold …; what the counts do not
//! see"): the title of the files view (or the picked file and its link counts), the sentence on how many links have a
//! line placed beside the title when it fits and wrapped under the files when not, the fold/unfold button, and the
//! note on what the counts do not see. Returns `r.sel`.

use super::SelInfo;
use super::files::Files;
use super::tree::Tree;
use super::{Ctx, Out};

/// `lab:files`, `fx:fold`, `lab:lines`, `lab:limits`; `drawn` is `(nLines, nMarked)` from the tracks.
pub fn draw_file_labels(
    _ctx: &Ctx<'_>,
    _tree: &Tree,
    _files: &Files,
    _drawn: (f64, f64),
    _out: &mut Out,
) -> Option<SelInfo> {
    None
}
