//! The lines (draw.js "you, and the lines of the tree", "lines to the hooks that stay drawn", "the waiting line"):
//! the owner's node, the bus and the lines from parent to child (tree, rails or the opened session's chain), the
//! coloured lines from a session to its hooks with their end marks, and the dashed line from a waiting session back to
//! the owner with its label. Everything goes to the `lines` buffer except the `you` node.

use super::tree::Tree;
use super::wall::Wall;
use super::{Ctx, Out};

/// The bus, the tree's lines and the `you` node.
pub fn draw_tree_lines(_ctx: &Ctx<'_>, _tree: &Tree, _wall: &Wall, _out: &mut Out) {}

/// The lines to the hooks, passed first and failed last so failures lie on top.
pub fn draw_hook_lines(_ctx: &Ctx<'_>, _tree: &Tree, _wall: &Wall, _out: &mut Out) {}

/// The waiting lines back to the owner and `… wait(s) for your answer`.
pub fn draw_waiting(_ctx: &Ctx<'_>, _tree: &Tree, _out: &mut Out) {}
