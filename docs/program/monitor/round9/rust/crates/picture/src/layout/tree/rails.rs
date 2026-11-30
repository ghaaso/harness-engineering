//! Rails: when the tree is wider than `maxW`, one row per session, its line at the left as in a commit-log graph and
//! its box to the right of all lines (draw.js `if (treeW + ... > MAXW) RAILS = true` and the `else` branch after it).

use super::{Band, Tree, lay_cols, lay_rows};
use crate::layout::js;

/// Rail pitch between two lines.
pub const RP: f64 = 20.0;

/// Lays the shown sessions out as rails: rows again without sharing, `rx`, `dy`, `cx`, `tree_l`, `tree_r`, `bus_x`,
/// `box_x`, `x_you`. `gaps` are the folded stretches the rows leave room for.
pub fn lay_rails(tree: &mut Tree, gaps: &[Band], history: bool) {
    lay_rows(tree, gaps, true);
    lay_cols(tree);
    let cols = tree.max_col.map_or(0, |m| m.saturating_add(1));
    let rails_w = js::num(cols) * RP + 12.0;
    let shown = tree.shown.clone();
    let mw = shown
        .iter()
        .filter_map(|&i| tree.all.get(i))
        .fold(0.0_f64, |m, n| js::max(m, n.w));
    tree.tree_l = -js::round((rails_w + mw + 36.0) / 2.0) + if history { 82.0 } else { 0.0 };
    tree.box_x = tree.tree_l + rails_w;
    let (tree_l, box_x) = (tree.tree_l, tree.box_x);
    for &i in &shown {
        if let Some(n) = tree.all.get_mut(i) {
            n.rx = tree_l + js::num(n.col) * RP + 8.0;
            n.dy = if n.card { 20.0 } else { 13.0 };
            n.cx = box_x + if n.card { n.w / 2.0 } else { n.pill_w / 2.0 };
        }
    }
    tree.tree_r = box_x + mw;
    tree.bus_x = tree.tree_r + 16.0;
    tree.x_you = box_x + 100.0;
}
