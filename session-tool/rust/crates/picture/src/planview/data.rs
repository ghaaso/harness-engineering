//! The plan structure the view is laid out from: the fields of the approved drawing's `data.json` that the layout
//! reads (`C:/planview-poc/v2/extract2.mjs` and `structure.mjs`, owner: r58-0039). The reader (`crates/reader`,
//! unit pv-reader) produces the same structure from transcripts; fields the layout does not read are ignored.

use serde::Deserialize;

/// The whole input: one group of sessions and the measured links between them.
#[derive(Debug, Clone, Deserialize)]
pub struct Plan {
    /// When the transcripts were read (ms since the epoch).
    pub made: f64,
    /// The group's name: the first crumb.
    pub group: String,
    /// The links between the sessions of the group (`measureGroup`).
    pub structure: Group,
    /// The sessions, in the order they began.
    pub sessions: Vec<Session>,
}

/// `measureGroup`: who started or handed over to whom, and starts that leave the group.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    /// Links between two sessions of the group, in the order measured.
    pub links: Vec<Link>,
    /// Sessions started by a session of the group that are not in it.
    #[serde(default)]
    pub leaving: Vec<Leaving>,
    /// Sessions with more than one parent (shorts).
    #[serde(default)]
    pub two_parents: Vec<String>,
}

/// One link between two sessions of the group.
#[derive(Debug, Clone, Deserialize)]
pub struct Link {
    /// The earlier session (short id).
    pub from: String,
    /// The later session (short id).
    pub to: String,
    /// `started`, `named as the one before` or `names a file it wrote`.
    pub kind: String,
    /// For a file link: the file names the later session's first message names.
    #[serde(default)]
    pub files: Option<Vec<String>>,
}

/// A start that leaves the group.
#[derive(Debug, Clone, Deserialize)]
pub struct Leaving {
    /// The session that started it (short id).
    pub from: String,
    /// The title it was started with.
    pub title: String,
    /// When (ms).
    pub t: f64,
}

/// One session and its plan.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    /// The short id (first eight characters).
    pub short: String,
    /// The session's title (`kind: words`).
    pub title: String,
    /// First event (ms).
    pub start: f64,
    /// Last event (ms).
    #[serde(default)]
    pub end: Option<f64>,
    /// Still running when the transcripts were read.
    pub live: bool,
    /// What the session did after it last touched its plan.
    pub after_plan: AfterPlan,
    /// The task list and its steps.
    pub plan: PlanSteps,
    /// The measured shape of the plan (`measureSession`).
    #[serde(rename = "struct")]
    pub shape: Shape,
}

/// Work done after the plan was last changed.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct AfterPlan {
    /// Helpers started.
    pub helpers: f64,
    /// Sessions started.
    pub sessions: f64,
    /// Files written.
    pub writes: f64,
}

/// The plan tool's steps, numbered from 1 in the order they first appeared.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanSteps {
    /// When the plan was last changed (ms).
    #[serde(default)]
    pub last_change: Option<f64>,
    /// Step `n` is at index `n - 1`.
    pub steps: Vec<Step>,
}

/// What happened to a step, as the extractor names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StepState {
    /// Went in progress, then ticked done.
    Done,
    /// Ticked done without ever being marked in progress.
    DoneOnly,
    /// In progress now (a live session).
    Now,
    /// Left in progress when the session went quiet.
    Open,
    /// Dropped from the list unfinished.
    Dropped,
    /// Never reached (a quiet session).
    NotReached,
    /// Next on the list (a live session).
    Next,
}

/// One step of a plan.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    /// Its number, from 1.
    pub n: u32,
    /// Its words on the list.
    pub text: String,
    /// The list version that added it.
    pub ver: u32,
    /// What happened to it.
    pub state: StepState,
    /// Its times in progress, `[from, to]` (ms).
    #[serde(default)]
    pub spans: Vec<[f64; 2]>,
    /// When it was ticked done (ms).
    #[serde(default)]
    pub done_at: Option<f64>,
    /// When it was dropped (ms).
    #[serde(default)]
    pub dropped_at: Option<f64>,
}

/// `measureSession`: the parts, the order worked and what crosses between parts.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shape {
    /// How many versions the list had.
    pub lists: u32,
    /// A part is one rewrite of the list that added steps, in the order written.
    pub parts: Vec<Part>,
    /// Steps held by more than one list.
    #[serde(default)]
    pub carried: Vec<Carried>,
    /// Every time a step went in progress (or was ticked without a start), in clock order, repeats merged.
    #[serde(default)]
    pub seq: Vec<SeqEvent>,
    /// The order worked, step to step.
    #[serde(default)]
    pub edges: Vec<WorkEdge>,
    /// Pairs of steps in progress at the same time.
    #[serde(default)]
    pub parallel: Vec<[u32; 2]>,
    /// How often the work went back to an earlier part.
    #[serde(default)]
    pub part_returns: u32,
}

/// One part of a plan.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    /// Its number, from 1.
    pub n: u32,
    /// When its list was written (ms).
    pub t: f64,
    /// The owner's message just before it, if any.
    #[serde(default)]
    pub said: Option<String>,
    /// The steps it added, in written order.
    pub steps: Vec<u32>,
    /// When the list was reworded without adding steps (ms).
    #[serde(default)]
    pub reworded_at: Vec<f64>,
}

/// A step held by the lists of more than one part.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Carried {
    /// The step.
    pub step: u32,
    /// The part that added it.
    pub from: u32,
    /// The other parts whose lists hold it.
    pub into: Vec<u32>,
    /// Of those, the parts whose list was written before the step was done.
    pub into_unfinished: Vec<u32>,
}

/// One entry of the order worked.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct SeqEvent {
    /// When (ms).
    pub t: f64,
    /// The step.
    pub n: u32,
}

/// One move of the order worked: from step `a` to step `b`.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct WorkEdge {
    /// The step left.
    pub a: u32,
    /// The step taken up.
    pub b: u32,
    /// `b` had been worked before: the work went back.
    pub back: bool,
}
