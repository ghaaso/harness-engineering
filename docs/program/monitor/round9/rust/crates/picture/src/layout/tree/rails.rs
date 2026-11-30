//! Rails: when the tree is wider than `maxW`, one row per session, its line at the left as in a commit-log graph and
//! its box to the right of all lines (draw.js `if (treeW + ... > MAXW) RAILS = true` and the `else` branch after it).

use super::Tree;

/// Rail pitch between two lines.
pub const RP: f64 = 20.0;

/// Lays the shown sessions out as rails: rows again without sharing, `rx`, `dy`, `cx`, `tree_l`, `tree_r`, `bus_x`,
/// `box_x`, `x_you`.
pub fn lay_rails(_tree: &mut Tree, _history: bool) {}
