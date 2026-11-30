//! The session nodes (draw.js "session nodes" and "what he can do with the opened session"): a card for an open or
//! picked session (state chip, title lines, step or report, helpers, failure badge), a pill for the rest (mark, tag,
//! fitted title, failure label), the rails' dot, the `s:` boxes, and beside an opened session its actions (`op:`)
//! and, in history, the start times of it and its ancestors (`tm:`).

use super::draw::DrawList;
use super::tree::{SessionNode, Tree};
use super::{Ctx, Out};

/// `cardHtml(n)`.
pub fn card(_ctx: &Ctx<'_>, _n: &SessionNode, _list: &mut DrawList) {}

/// `pillHtml(n)`.
pub fn pill(_ctx: &Ctx<'_>, _n: &SessionNode, _list: &mut DrawList) {}

/// Every shown session as a node, in `shown` order; sets `x0`.
pub fn draw_sessions(_ctx: &Ctx<'_>, _tree: &mut Tree, _out: &mut Out) {}

/// Answer, Open in the app and Stop beside the opened session, and its times in history.
pub fn draw_focus_ops(_ctx: &Ctx<'_>, _tree: &Tree, _out: &mut Out) {}
