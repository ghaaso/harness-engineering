//! The four views and the steps between them (`app.js`: `known`, `setLevel`, `wider`, `zoomIn`, `hint`, `askPick`, the
//! click on the picture, the drop of a dragged box). A session is opened only when he points at it; leaving for All sessions
//! or Hooks forgets the open one; "One session" and "Its files" with none on show ask him to pick (R-002, R-011 to R-015).
//!
//! Unit `l2-logic-views` (with [`crate::logic::page`]); oracle `oracle/views.json`.

use serde::Serialize;

use crate::layout::boxes::BoxId;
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
    Redraw {
        jump: bool,
    },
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
pub fn known(sessions: &[Session], tag: &str, m: f64) -> bool {
    // a session whose start is not known is on the page at every minute (R-090)
    sessions
        .iter()
        .any(|s| s.tag == tag && s.times.start().is_none_or(|t| t <= m))
}

/// The text of the notice for a box with no session in it.
pub const NO_SESSION_IN_BOX: &str = "No session in the box";

/// Why a step to One session or Its files with none on show is not taken: the page says it beside the outline
/// (R-015, R-094), so the outline is never the only answer.
pub const REASON_PICK: &str = "Open a box to go into a session";
/// Why Narrower does nothing at One session when several are open together.
pub const REASON_SEVERAL: &str = "Open one session to see its files";
/// Why Narrower does nothing at Its files.
pub const REASON_NARROWEST: &str = "Its files is the narrowest view";
/// Why Wider does nothing at All sessions.
pub const REASON_WIDEST: &str = "All sessions is the widest view";
/// Why a box with no children does not open in place.
pub const REASON_NOTHING_INSIDE: &str = "Nothing started inside this box";
/// Why Now shows no fewer layers: layer 1 is his own top sessions (picture 12).
pub const REASON_FEWEST_LAYERS: &str = "Layer 1 shows only the sessions you started";
/// Why Now shows no more layers: every layer is on show (picture 13).
pub const REASON_EVERY_LAYER: &str = "Every layer is on show";
/// The layer Now opens at (picture 01, the opening screen: "2 of 3").
pub const NOW_LAYER: u32 = 2;
/// Why a session that has not started by the minute on show is not opened.
pub const REASON_NOT_STARTED: &str = "That session has not started at this minute";

/// The first page's two-way switch (R-002 as approved): All sessions or Hooks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switch {
    All,
    Hooks,
}

/// The boxes opened in place, from the top (the path of `box_level`); kept apart from [`View`] so that the opened
/// boxes can live in the address with his place (R-093).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenedBoxes {
    pub path: Vec<BoxId>,
}

impl OpenedBoxes {
    /// A click on a box's chevron (I1): opens it in place, or closes it with everything opened below it. The view and
    /// his place do not change (R-093). A box with nothing inside it says so.
    pub fn chevron(&mut self, id: &BoxId, has_children: bool) -> Vec<Effect> {
        if let Some(at) = self.path.iter().position(|b| b == id) {
            self.path.truncate(at);
            return vec![Effect::Redraw { jump: false }];
        }
        if !has_children {
            return vec![Effect::Toast(REASON_NOTHING_INSIDE.to_owned())];
        }
        self.path.push(id.clone());
        vec![Effect::Redraw { jump: false }]
    }
}

/// The level as the page numbers it.
fn number(l: Level) -> i8 {
    match l {
        Level::All => 0,
        Level::Hooks => 1,
        Level::Session => 2,
        Level::Files => 3,
    }
}

/// The level for a number clamped to 0..=3 (`clamp(l, 0, 3)`).
fn level_of(n: i8) -> Level {
    match n {
        i8::MIN..=0 => Level::All,
        1 => Level::Hooks,
        2 => Level::Session,
        _ => Level::Files,
    }
}

/// `esc` of `app.js`: the four characters HTML needs changed.
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            other => out.push(other),
        }
    }
    out
}

impl View {
    /// `setLevel(l, tag)`; `l` is clamped to 0..=3 (so `wider` passes `level - 1`).
    pub fn set_level(
        &mut self,
        l: i8,
        pick: Pick<'_>,
        sessions: &[Session],
        m: f64,
    ) -> Vec<Effect> {
        let mut l = l.clamp(0, 3);
        let (tag, several): (&str, Option<Vec<String>>) = match pick {
            Pick::Nobody => ("", None),
            Pick::One(t) => (t, None),
            Pick::Several(tags) => {
                let known_ones: Vec<String> = tags
                    .iter()
                    .filter(|t| known(sessions, t, m))
                    .cloned()
                    .collect();
                (
                    tags.iter()
                        .find(|t| known(sessions, t, m))
                        .map_or("", String::as_str),
                    Some(known_ones),
                )
            }
        };
        if l >= 2 {
            if !tag.is_empty() {
                tag.clone_into(&mut self.open);
            } else if number(self.level) < 2 {
                return vec![Effect::AskPick, Effect::Toast(REASON_PICK.to_owned())];
            }
            if self.open.is_empty() || !known(sessions, &self.open, m) {
                l = 1;
            }
        }
        if l == number(self.level) && tag.is_empty() {
            return Vec::new();
        }
        if l != 3 {
            self.sel.clear();
        }
        if l < 2 {
            self.open.clear();
        }
        self.group = match several {
            Some(g) if l == 2 && g.len() > 1 => g,
            _ => Vec::new(),
        };
        self.level = level_of(l);
        vec![Effect::Redraw { jump: true }]
    }

    /// The switch: All sessions or Hooks. Pressing the one already shown says so (R-094).
    pub fn switch(&mut self, to: Switch, sessions: &[Session], m: f64) -> Vec<Effect> {
        let (n, name) = match to {
            Switch::All => (0, "All sessions"),
            Switch::Hooks => (1, "Hooks"),
        };
        if number(self.level) == n {
            return vec![Effect::Toast(format!("Already showing {name}"))];
        }
        self.set_level(n, Pick::Nobody, sessions, m)
    }

    /// Where the one step button goes from here, or why it cannot (R-094): All sessions leads to Hooks, One session
    /// with one session open leads to its files; Hooks and several open together need a box opened first.
    pub fn step_target(&self) -> Result<Level, &'static str> {
        match self.level {
            Level::All => Ok(Level::Hooks),
            Level::Hooks => Err(REASON_PICK),
            Level::Session if self.group.is_empty() => Ok(Level::Files),
            Level::Session => Err(REASON_SEVERAL),
            Level::Files => Err(REASON_NARROWEST),
        }
    }

    /// The step button's label: it says where it goes, or just "Narrower" where it cannot go.
    #[must_use]
    pub fn step_label(&self) -> String {
        match self.step_target() {
            Ok(Level::Hooks) => "Narrower to Hooks".to_owned(),
            Ok(Level::Files) => "Narrower to Its files".to_owned(),
            _ => "Narrower".to_owned(),
        }
    }

    /// The step button pressed: the step, or a visible reason, never the outline alone (R-094, his point 8).
    pub fn step(&mut self, sessions: &[Session], m: f64) -> Vec<Effect> {
        match self.step_target() {
            Ok(to) => self.set_level(number(to), Pick::Nobody, sessions, m),
            Err(why) => vec![Effect::Toast(why.to_owned())],
        }
    }

    /// Wider pressed: one view back, or the reason where there is none.
    pub fn wider_step(&mut self, sessions: &[Session], m: f64) -> Vec<Effect> {
        if self.level == Level::All {
            return vec![Effect::Toast(REASON_WIDEST.to_owned())];
        }
        self.wider(sessions, m)
    }

    /// A click on a box's body (I1): opens that session (One session), or its files where it is the one open. A
    /// session not yet started at the minute on show says so and changes nothing.
    pub fn open_box(&mut self, tag: &str, sessions: &[Session], m: f64) -> Vec<Effect> {
        if !known(sessions, tag, m) {
            return vec![Effect::Toast(REASON_NOT_STARTED.to_owned())];
        }
        self.click(&format!("s:{tag}"), false, sessions, m)
    }

    /// `wider()`.
    pub fn wider(&mut self, sessions: &[Session], m: f64) -> Vec<Effect> {
        self.set_level(
            number(self.level).saturating_sub(1),
            Pick::Nobody,
            sessions,
            m,
        )
    }

    /// `zoomIn(pt)` given what `aim` found there; `aimed` is `None` for the Narrower button (at no place).
    pub fn zoom_in(
        &mut self,
        aimed: Option<&[String]>,
        sessions: &[Session],
        m: f64,
    ) -> Vec<Effect> {
        let found = aimed.unwrap_or_default();
        let level = number(self.level);
        let single = level == 2 && self.group.is_empty();
        match found {
            [] if level == 0 => self.set_level(1, Pick::Nobody, sessions, m),
            [] if single && aimed.is_none() => self.set_level(3, Pick::Nobody, sessions, m),
            [] if level < 3 => vec![Effect::Hint(self.hint_text())],
            [] => Vec::new(),
            [one] => {
                if single && *one == self.open {
                    self.set_level(3, Pick::Nobody, sessions, m)
                } else if level != 3 || *one != self.open {
                    self.set_level(if level == 3 { 3 } else { 2 }, Pick::One(one), sessions, m)
                } else {
                    Vec::new()
                }
            }
            several => self.set_level(2, Pick::Several(several), sessions, m),
        }
    }

    /// The text `hint` shows.
    fn hint_text(&self) -> String {
        if self.level == Level::Session && self.group.is_empty() {
            format!(
                "Point at <b>{}</b> to go on to its files, or at another session to open that one.",
                esc(&self.open)
            )
        } else {
            "Point at a session to go into it, between two to open both, or drag a box round several.".to_owned()
        }
    }

    /// A click on the picture: the element's action (`data-a`: `hooks`, `s:<tag>`, `t:<minute>`, `f:<file>`, `h:<part>`,
    /// `p:<part>`, `unfold`, `op:<what>:<tag>`); `panes_open`: the side panel shows something.
    pub fn click(
        &mut self,
        action: &str,
        panes_open: bool,
        sessions: &[Session],
        m: f64,
    ) -> Vec<Effect> {
        if action == "hooks" {
            return self.set_level(1, Pick::Nobody, sessions, m);
        }
        if let Some(tag) = action.strip_prefix("s:") {
            let level = number(self.level);
            return if level < 2 || !self.group.is_empty() {
                self.set_level(2, Pick::One(tag), sessions, m)
            } else if tag == self.open {
                if level == 2 {
                    self.set_level(3, Pick::Nobody, sessions, m)
                } else {
                    Vec::new()
                }
            } else {
                self.set_level(level, Pick::One(tag), sessions, m)
            };
        }
        if let Some(minute) = action.strip_prefix("t:") {
            return minute
                .parse::<f64>()
                .map_or_else(|_| Vec::new(), |t| vec![Effect::PlayFrom(t)]);
        }
        if let Some(file) = action.strip_prefix("f:") {
            let was = self.sel == file;
            if was {
                self.sel.clear();
            } else {
                file.clone_into(&mut self.sel);
            }
            self.unfold = false;
            let mut out = vec![Effect::Redraw { jump: false }];
            if !was && panes_open {
                out.push(Effect::OpenPart(file.to_owned()));
            }
            return out;
        }
        if let Some(part) = action
            .strip_prefix("h:")
            .or_else(|| action.strip_prefix("p:"))
        {
            return vec![Effect::OpenPart(part.to_owned())];
        }
        if action == "unfold" {
            self.unfold = !self.unfold;
            return vec![Effect::Redraw { jump: false }];
        }
        if action.starts_with("op:") {
            let mut parts = action.split(':').skip(1);
            let what = parts.next().unwrap_or_default();
            let tag = parts.next().unwrap_or_default().to_owned();
            return vec![match what {
                "answer" => Effect::OpenAnswer(tag),
                "stop" => Effect::AskStop(tag),
                _ => Effect::OpenApp(tag),
            }];
        }
        Vec::new()
    }

    /// A dragged box let go: two or more open together, one alone. A box with none says nothing here: the page says
    /// [`NO_SESSION_IN_BOX`] (`Page::on_up`), as the page's own listener does and the views oracle does not fire.
    pub fn drop_box(&mut self, tags: &[String], sessions: &[Session], m: f64) -> Vec<Effect> {
        match tags {
            [] => Vec::new(),
            [one] => self.set_level(2, Pick::One(one), sessions, m),
            several => self.set_level(2, Pick::Several(several), sessions, m),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Effect, OpenedBoxes, Pick, REASON_NARROWEST, REASON_NOT_STARTED, REASON_NOTHING_INSIDE,
        REASON_PICK, REASON_SEVERAL, REASON_WIDEST, Switch, View,
    };
    use crate::layout::boxes::BoxId;
    use crate::layout::input::{Level, Session, Times};
    use crate::logic::page::tests::run_views_case;
    use crate::logic::testing::oracle;
    use serde_json::Value;

    const ORACLE: &str = include_str!("oracle/views.json");

    fn sessions() -> Vec<Session> {
        ["A", "B"]
            .iter()
            .zip([10.0, 20.0])
            .map(|(t, start)| Session {
                tag: (*t).to_owned(),
                times: Times::Dated { start, end: None },
                ..Session::default()
            })
            .collect()
    }

    fn toasted(e: &[Effect]) -> bool {
        e.iter().any(|x| matches!(x, Effect::Toast(_)))
    }

    #[test]
    fn narrower_names_where_it_goes_and_says_why_not() {
        let ss = sessions();
        let mut v = View::default();
        assert_eq!(v.step_label(), "Narrower to Hooks");
        assert_eq!(v.step(&ss, 30.0), vec![Effect::Redraw { jump: true }]);
        assert_eq!(v.level, Level::Hooks);
        let e = v.step(&ss, 30.0);
        assert_eq!(e, vec![Effect::Toast(REASON_PICK.to_owned())]);
        assert_eq!(v.level, Level::Hooks);
    }

    #[test]
    fn no_step_ends_in_the_outline_alone() {
        let ss = sessions();
        let mut v = View::default();
        let e = v.set_level(2, Pick::Nobody, &ss, 30.0);
        assert!(e.contains(&Effect::AskPick) && toasted(&e));
        let e = v.set_level(3, Pick::Nobody, &ss, 30.0);
        assert!(e.contains(&Effect::AskPick) && toasted(&e));
        assert_eq!(v.level, Level::All);
    }

    #[test]
    fn switch_and_wider_say_when_nothing_changes() {
        let ss = sessions();
        let mut v = View::default();
        assert!(toasted(&v.switch(Switch::All, &ss, 30.0)));
        assert_eq!(
            v.wider_step(&ss, 30.0),
            vec![Effect::Toast(REASON_WIDEST.to_owned())]
        );
        v.switch(Switch::Hooks, &ss, 30.0);
        assert_eq!(v.level, Level::Hooks);
        assert!(toasted(&v.switch(Switch::Hooks, &ss, 30.0)));
        v.wider_step(&ss, 30.0);
        assert_eq!(v.level, Level::All);
    }

    #[test]
    fn a_box_opens_one_session_then_its_files() {
        let ss = sessions();
        let mut v = View::default();
        v.open_box("A", &ss, 30.0);
        assert_eq!((v.level, v.open.as_str()), (Level::Session, "A"));
        assert_eq!(v.step_label(), "Narrower to Its files");
        v.open_box("A", &ss, 30.0);
        assert_eq!(v.level, Level::Files);
        assert_eq!(
            v.step(&ss, 30.0),
            vec![Effect::Toast(REASON_NARROWEST.to_owned())]
        );
        let mut w = View::default();
        assert_eq!(
            w.open_box("B", &ss, 15.0),
            vec![Effect::Toast(REASON_NOT_STARTED.to_owned())]
        );
        assert_eq!(w.level, Level::All);
    }

    #[test]
    fn several_open_together_cannot_step_to_files() {
        let ss = sessions();
        let mut v = View::default();
        v.drop_box(&["A".to_owned(), "B".to_owned()], &ss, 30.0);
        assert_eq!(
            v.step(&ss, 30.0),
            vec![Effect::Toast(REASON_SEVERAL.to_owned())]
        );
    }

    #[test]
    fn the_chevron_opens_in_place_and_leaves_the_view() {
        let mut o = OpenedBoxes::default();
        let (a, b) = (BoxId("A".into()), BoxId("B".into()));
        assert_eq!(
            o.chevron(&a, false),
            vec![Effect::Toast(REASON_NOTHING_INSIDE.to_owned())]
        );
        assert!(o.path.is_empty());
        assert_eq!(o.chevron(&a, true), vec![Effect::Redraw { jump: false }]);
        o.chevron(&b, true);
        assert_eq!(o.path, vec![a.clone(), b]);
        o.chevron(&a, true);
        assert!(o.path.is_empty());
    }

    #[test]
    fn steps_match_the_page_from_six_start_states() -> Result<(), String> {
        let o = oracle(ORACLE)?;
        for (i, case) in o
            .get("cases")
            .and_then(Value::as_array)
            .ok_or("no cases")?
            .iter()
            .enumerate()
        {
            run_views_case(&o, i, case)?;
        }
        Ok(())
    }
}
