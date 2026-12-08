//! One session: what it left (picture 05): its report and earlier ones, the files it wrote, its commits and checks, its
//! helpers by label with model, time and tokens, its refused calls with what followed, its tokens against its cap, and
//! its plan as left.

use super::{Says, not_sent};
use crate::layout::input::ScreensInput;
use truth::Statement;

/// What the screen of one session says.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionPage {
    /// The session's id.
    pub session: String,
    /// Its title, word, starter and kind of job.
    pub header: Statement,
    /// Its last report, quoted in full.
    pub report: Statement,
    pub earlier_reports: Vec<Statement>,
    /// The files it or its helpers wrote.
    pub files: Vec<Statement>,
    /// "Files made by commands or downloads are not tracked".
    pub untracked: Statement,
    /// Its commits, or "None found".
    pub commits: Statement,
    /// Its tests and checks, or "No test or check run found".
    pub checks: Statement,
    /// Its helpers: label, model, time, tokens.
    pub helpers: Vec<Statement>,
    /// Its refused calls and what followed each.
    pub refusals: Vec<Statement>,
    /// Its tokens and its helpers' against its cap.
    pub tokens: Statement,
    /// Its plan's steps as left.
    pub plan: Vec<Statement>,
}

/// The screen of `session`.
#[must_use]
pub fn session(_input: &ScreensInput, session: &str) -> SessionPage {
    SessionPage {
        session: session.to_owned(),
        header: not_sent("Session"),
        report: not_sent("Its report"),
        earlier_reports: Vec::new(),
        files: Vec::new(),
        untracked: not_sent("Files made by commands"),
        commits: not_sent("Commits"),
        checks: not_sent("Tests and checks"),
        helpers: Vec::new(),
        refusals: Vec::new(),
        tokens: not_sent("Tokens"),
        plan: Vec::new(),
    }
}

impl Says for SessionPage {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.header, &self.report];
        out.extend(&self.earlier_reports);
        out.extend(&self.files);
        out.extend([&self.untracked, &self.commits, &self.checks]);
        out.extend(&self.helpers);
        out.extend(&self.refusals);
        out.push(&self.tokens);
        out.extend(&self.plan);
        out
    }
}
