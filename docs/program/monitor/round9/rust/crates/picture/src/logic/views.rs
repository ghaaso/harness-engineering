//! The four views and the steps between them (`app.js`: `known`, `setLevel`, `wider`, `zoomIn`, `hint`, `askPick`, the
//! click on the picture, the drop of a dragged box). A session is opened only when he points at it; leaving for All sessions
//! or Hooks forgets the open one; "One session" and "Its files" with none on show ask him to pick (R-002, R-011 to R-015).
//!
//! Unit `l2-logic-views` (with [`crate::logic::page`]); oracle `oracle/views.json`.

use serde::Serialize;

use crate::layout::input::{Level, Session};

/// The page shown: Now or History.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PageName {
    #[default]
    Now,
    History,
}

/// What the views hold (`page`, `level`, `open`, `group`, `sel`, `unfold`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct View {
    pub page: PageName,
    pub level: Level,
    pub open: String,
    /// Two sessions or more opened together (level 2 only).
    pub group: Vec<String>,
    /// The picked file (level 3 only).
    pub sel: String,
    /// The linked files the open session has not used are shown.
    pub unfold: bool,
}

/// Whom a step names: nobody, one session, or several to open together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick<'a> {
    Nobody,
    One(&'a str),
    Several(&'a [String]),
}

/// What a step asks of the page beyond the view itself. The glue carries them out (a toast, the outline, the panel).
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// The picture is laid out again; `jump`: the camera may jump and the arrows hide for [`HIDE_MS`].
    Redraw { jump: bool },
    /// "Click a session on the picture to open it", every session outlined for 1800 ms (`askPick`).
    AskPick,
    /// How to point, at most once in 5 s (`hint`).
    Hint(String),
    /// Any other notice, its text (HTML as today's page shows it).
    Toast(String),
    /// Replay from a minute (`playFrom`).
    PlayFrom(f64),
    /// Open a part, a hook or a file in the side panel (`openPart`).
    OpenPart(String),
    /// Open the answer sheet, the stop question or the app for a session (`op:` actions).
    OpenAnswer(String),
    AskStop(String),
    OpenApp(String),
    /// A ring round a hook for 2800 ms (the jump list).
    Flash(String),
}

/// How long the arrows hide after a change of view (`hideUntil = now + 560`).
pub const HIDE_MS: f64 = 560.0;
/// How long a hint stays away after one is shown.
pub const HINT_EVERY_MS: f64 = 5000.0;

/// `known(tag)`: a session with that tag has started by `m`.
#[must_use]
pub fn known(_sessions: &[Session], _tag: &str, _m: f64) -> bool {
    false
}

impl View {
    /// `setLevel(l, tag)`; `l` is clamped to 0..=3 (so `wider` passes `level - 1`).
    pub fn set_level(&mut self, _l: i8, _pick: Pick<'_>, _sessions: &[Session], _m: f64) -> Vec<Effect> {
        Vec::new()
    }

    /// `wider()`.
    pub fn wider(&mut self, _sessions: &[Session], _m: f64) -> Vec<Effect> {
        Vec::new()
    }

    /// `zoomIn(pt)` given what `aim` found there; `aimed` is `None` for the Narrower button (at no place).
    pub fn zoom_in(&mut self, _aimed: Option<&[String]>, _sessions: &[Session], _m: f64) -> Vec<Effect> {
        Vec::new()
    }

    /// A click on the picture: the element's action (`data-a`: `hooks`, `s:<tag>`, `t:<minute>`, `f:<file>`, `h:<part>`,
    /// `p:<part>`, `unfold`, `op:<what>:<tag>`); `panes_open`: the side panel shows something.
    pub fn click(&mut self, _action: &str, _panes_open: bool, _sessions: &[Session], _m: f64) -> Vec<Effect> {
        Vec::new()
    }

    /// A dragged box let go: two or more open together, one alone, none says so.
    pub fn drop_box(&mut self, _tags: &[String], _sessions: &[Session], _m: f64) -> Vec<Effect> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use crate::logic::page::tests::run_views_case;
    use crate::logic::testing::oracle;
    use serde_json::Value;

    const ORACLE: &str = include_str!("oracle/views.json");

    #[test]
    fn steps_match_the_page_from_six_start_states() -> Result<(), String> {
        let o = oracle(ORACLE)?;
        for (i, case) in o.get("cases").and_then(Value::as_array).ok_or("no cases")?.iter().enumerate() {
            run_views_case(&o, i, case)?;
        }
        Ok(())
    }
}
