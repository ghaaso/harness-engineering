//! The replay clock (`app.js`: `step`, `setPlaying`, `setSpeed`, the play button, Space and the arrow keys, the scrub
//! bar, `setPage`, `playFrom`, `__tool.perf`). One frame moves the minute by at most 100 ms of wall time times the rate;
//! the picture is laid out again when something is dirty, the quarter-minute changes or a hook call is passed.
//!
//! Unit `l2-logic-clock` (needs `l2-logic-calls`, `l2-logic-views`); oracle `oracle/clock.json`.

use serde::Serialize;

use truth::{Known, Status, Why};

use crate::layout::input::Level;
use crate::layout::js;
use crate::logic::calls::Call;
use crate::logic::views::{Effect, PageName, View};

/// The longest frame the clock counts (`Math.min(dt, 100)`).
pub const MAX_DT_MS: f64 = 100.0;
/// History plays at this speed at least (`playFrom`, and live History).
pub const MIN_HISTORY_SPEED: f64 = 10.0;
/// Speed is minutes of the day per minute of wall time; the rate is per millisecond.
const MS_PER_MINUTE: f64 = 60_000.0;
/// A frame over this is slow (`over34` of `perf`).
pub const SLOW_FRAME_MS: f64 = 34.0;

/// What History saves of Now (`saved`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Saved {
    pub m: f64,
    pub playing: bool,
    pub speed: f64,
}

/// A status in force from a time on (the reader's `StatusChange`: epoch milliseconds, the status with how it is known).
#[derive(Debug, Clone, PartialEq)]
pub struct StatusStep {
    pub from_ms: f64,
    pub status: Known<Status>,
}

/// One session's changes of status, oldest first (R-028: History shows the status in force at its minute).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatusTrack {
    pub id: String,
    pub steps: Vec<StatusStep>,
}

/// The status in force at `at_ms`: the last change at or before it. A session with no change by then is not known
/// (R-090: never a word made up for a time the records do not reach).
#[must_use]
pub fn status_in_force(steps: &[StatusStep], at_ms: f64) -> Known<Status> {
    let n = steps.partition_point(|s| s.from_ms <= at_ms);
    match n.checked_sub(1).and_then(|i| steps.get(i)) {
        Some(step) => step.status.clone(),
        None if steps.is_empty() => Known::NotKnown { why: Why::NoRecord },
        None => Known::NotKnown {
            why: Why::NoRecordByThen { at_ms },
        },
    }
}

/// `__tool.perf()`: frames counted, the slowest, and how many were over 34 ms.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Perf {
    pub frames: usize,
    pub slowest: f64,
    pub over34: usize,
}

/// The clock's state (`m`, `T0`, `T1`, `playing`, `speed`, `rate`, `follow`, `holding`, `saved`, `frames`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Clock {
    pub m: f64,
    pub t0: f64,
    pub t1: f64,
    pub playing: bool,
    pub speed: f64,
    /// Minutes of the day per wall-clock millisecond (`speed / 60000`).
    pub rate: f64,
    /// Live and on Now: the minute follows the wall clock.
    pub follow: bool,
    pub live: bool,
    /// The answer sheet is open: the replay holds.
    pub holding: bool,
    pub saved: Option<Saved>,
    pub frames: Vec<f64>,
    pub last_ts: f64,
    pub last_tick: f64,
    /// The hook-call count of the last laid-out frame (`None` before the first).
    pub last_idx: Option<usize>,
    /// The end as the last frame left it: History whose minute is at or past it rests at its end.
    pub last_end: f64,
    /// Epoch milliseconds of minute 0 of the replay's day (the reader's minutes count from it).
    pub origin_ms: f64,
    /// Each session's changes of status, from the reader.
    pub tracks: Vec<StatusTrack>,
    /// Each session's status at the minute last played or shown by `set_page` or `play_from` (session id, status).
    pub shown: Vec<(String, Known<Status>)>,
}

impl Clock {
    /// A clock for the replay from `t0` to `t1` (or live), on Now: live follows the wall clock.
    #[must_use]
    pub fn new(t0: f64, t1: f64, speed: f64, playing: bool, live: bool) -> Self {
        Self {
            m: t0,
            t0,
            t1,
            playing,
            speed,
            rate: speed / MS_PER_MINUTE,
            follow: live,
            live,
            holding: false,
            saved: None,
            frames: Vec::new(),
            last_ts: 0.0,
            last_tick: -1.0,
            last_idx: None,
            last_end: t1,
            origin_ms: 0.0,
            tracks: Vec::new(),
            shown: Vec::new(),
        }
    }

    /// Each session's status in force at minute `m` of the day, in the order of `tracks`.
    #[must_use]
    pub fn statuses_at(&self, m: f64) -> Vec<(String, Known<Status>)> {
        let at_ms = self.origin_ms + m * MS_PER_MINUTE;
        self.tracks
            .iter()
            .map(|t| (t.id.clone(), status_in_force(&t.steps, at_ms)))
            .collect()
    }

    /// Pick, for each session, the status in force at the minute now played.
    fn pick_status(&mut self) {
        self.shown = self.statuses_at(self.m);
    }

    /// `step(ts)`: `now_m` is the wall clock's minute (live only); `hook` the hook calls; `dirty` a change asks for a
    /// layout. Returns whether the picture is laid out again this frame.
    pub fn step(&mut self, ts: f64, now_m: f64, hook: &[Call], dirty: bool) -> bool {
        let dt = if js::truthy(self.last_ts) {
            ts - self.last_ts
        } else {
            0.0
        };
        self.last_ts = ts;
        if self.follow {
            self.m = now_m;
            self.t1 = self.m;
            if js::truthy(dt) {
                self.frames.push(dt);
            }
        } else if self.playing && !self.holding {
            if js::truthy(dt) {
                self.frames.push(dt);
            }
            if self.live {
                self.t1 = now_m;
            }
            self.m = js::min(self.t1, self.m + js::min(dt, MAX_DT_MS) * self.rate);
            if self.m >= self.t1 {
                self.playing = false;
            }
        } else if self.live && !self.holding {
            // Live History, resting: the record ends at the newest read (a read sets the end) or the wall clock,
            // whichever is later. Resting at the end, the minute moves on with it, so the newest read is shown as it
            // was read and not as "not known" for the seconds between two reads. A minute he moved back stays put.
            let at_end = self.m >= self.last_end;
            self.t1 = js::max(self.t1, now_m);
            if at_end {
                self.m = self.t1;
            }
        }
        self.last_end = self.t1;
        let tick = (self.m * 4.0).floor();
        let idx = upper_bound(hook, self.m);
        let again = dirty || !js::feq(tick, self.last_tick) || self.last_idx != Some(idx);
        if again {
            self.last_tick = tick;
            self.last_idx = Some(idx);
        }
        again
    }

    pub fn set_playing(&mut self, playing: bool) {
        self.playing = playing;
    }

    /// `setSpeed(v)`; the caller reschedules the calls at the new rate.
    pub fn set_speed(&mut self, speed: f64) {
        self.speed = speed;
        self.rate = speed / MS_PER_MINUTE;
    }

    /// The Play button: at the end it starts again from the beginning.
    pub fn play_button(&mut self) {
        if !self.playing && self.m >= self.t1 {
            self.m = self.t0;
        }
        self.playing = !self.playing;
    }

    /// Space (not while following live).
    pub fn toggle(&mut self) {
        if !self.follow {
            self.playing = !self.playing;
        }
    }

    /// The arrow keys: one minute on or back, inside the replay (not while following live).
    pub fn nudge(&mut self, minutes: f64) {
        if self.follow {
            return;
        }
        self.m = if minutes < 0.0 {
            js::max(self.t0, self.m + minutes)
        } else {
            js::min(self.t1, self.m + minutes)
        };
    }

    /// The scrub bar dragged to a minute.
    pub fn scrub(&mut self, m: f64) {
        self.m = m;
    }

    /// `setPage(p)`: History saves Now's minute, speed and play and shows the end; Now restores them (live: follows).
    pub fn set_page(&mut self, view: &mut View, page: PageName, now_m: f64) -> Vec<Effect> {
        if page == view.page {
            return Vec::new();
        }
        self.holding = false;
        if page == PageName::History {
            self.saved = Some(Saved {
                m: self.m,
                playing: self.playing,
                speed: self.speed,
            });
            self.playing = false;
            self.follow = false;
            self.m = if self.live { now_m } else { self.t1 };
            if self.live {
                self.t1 = self.m;
                self.set_speed(MIN_HISTORY_SPEED);
            }
        } else if self.live {
            self.follow = true;
            self.set_speed(1.0);
        } else if let Some(saved) = self.saved {
            self.m = saved.m;
            self.set_speed(saved.speed);
            self.playing = saved.playing;
        }
        view.page = page;
        if view.level != Level::Files {
            view.sel.clear();
        }
        self.pick_status();
        vec![Effect::Redraw { jump: true }]
    }

    /// `playFrom(t)`: History, from `t` inside the replay, at 10x at least, playing.
    pub fn play_from(&mut self, view: &mut View, t: f64, now_m: f64) -> Vec<Effect> {
        if view.page != PageName::History {
            self.set_page(view, PageName::History, now_m);
        }
        self.m = js::min(js::max(t, self.t0), self.t1);
        if self.speed < MIN_HISTORY_SPEED {
            self.set_speed(MIN_HISTORY_SPEED);
        }
        self.playing = true;
        self.pick_status();
        vec![Effect::Redraw { jump: true }]
    }

    /// `perf(reset)`.
    pub fn perf(&mut self, reset: bool) -> Perf {
        let slowest = self.frames.iter().fold(0.0, |a, &d| js::max(a, d));
        let over34 = self.frames.iter().filter(|d| **d > SLOW_FRAME_MS).count();
        let out = Perf {
            frames: self.frames.len(),
            slowest: js::round(slowest * 10.0) / 10.0,
            over34,
        };
        if reset {
            self.frames.clear();
        }
        out
    }
}

/// `ub(HOOKC, m)`: the count of leading hook calls at or before `m` (calls are in time order).
fn upper_bound(hook: &[Call], m: f64) -> usize {
    hook.partition_point(|c| c.t <= m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::calls::tests::fixture;
    use crate::logic::page::tests::{page_from, view_of};
    use crate::logic::testing::{oracle, same};
    use serde_json::{Value, json};

    const ORACLE: &str = include_str!("oracle/clock.json");

    #[test]
    fn frames_match_at_three_speeds_and_at_the_end() -> Result<(), String> {
        let o = oracle(ORACLE)?;
        let (_, calls, _) = fixture(10.0)?;
        for run in o.get("runs").and_then(Value::as_array).ok_or("no runs")? {
            let f = |k: &str| run.get(k).and_then(Value::as_f64).unwrap_or_default();
            let mut c = Clock::new(
                f("t0"),
                f("t1"),
                f("speed"),
                run.get("playing0")
                    .and_then(Value::as_bool)
                    .unwrap_or_default(),
                false,
            );
            c.m = f("m0");
            let start = run.get("start").and_then(Value::as_str).unwrap_or_default();
            for (i, fr) in run
                .get("frames")
                .and_then(Value::as_array)
                .ok_or("no frames")?
                .iter()
                .enumerate()
            {
                let render = c.step(
                    fr.get("ts").and_then(Value::as_f64).unwrap_or_default(),
                    0.0,
                    &calls.hook,
                    i == 0,
                );
                same(
                    &format!("{start} frame {i}"),
                    &json!({ "ts": fr.get("ts"), "m": c.m, "playing": c.playing, "render": render }),
                    Some(fr),
                )?;
            }
        }
        Ok(())
    }

    fn step(from_ms: f64, status: Status) -> StatusStep {
        StatusStep {
            from_ms,
            status: Known::worked_out(status, truth::Rule::InATurn),
        }
    }

    fn known(status: Status) -> Known<Status> {
        Known::worked_out(status, truth::Rule::InATurn)
    }

    #[test]
    fn status_in_force_is_the_last_change_at_or_before_the_minute() {
        let steps = [step(100.0, Status::Working), step(200.0, Status::Quiet)];
        assert_eq!(status_in_force(&steps, 150.0), known(Status::Working));
        assert_eq!(status_in_force(&steps, 200.0), known(Status::Quiet));
        assert_eq!(status_in_force(&steps, 9e9), known(Status::Quiet));
        assert_eq!(
            status_in_force(&steps, 50.0),
            Known::NotKnown {
                why: Why::NoRecordByThen { at_ms: 50.0 }
            }
        );
        assert_eq!(
            status_in_force(&[], 50.0),
            Known::NotKnown { why: Why::NoRecord }
        );
    }

    #[test]
    fn set_page_and_play_from_pick_each_sessions_status_at_the_played_minute() {
        let mut c = Clock::new(0.0, 100.0, 10.0, true, false);
        c.origin_ms = 1_000_000.0;
        let at = |m: f64| 1_000_000.0 + m * MS_PER_MINUTE;
        c.tracks = vec![
            StatusTrack {
                id: "a".into(),
                steps: vec![
                    step(at(10.0), Status::Working),
                    step(at(60.0), Status::Finished),
                ],
            },
            StatusTrack {
                id: "b".into(),
                steps: vec![step(at(70.0), Status::Working)],
            },
        ];
        let mut view = View::default();
        c.m = 30.0;
        c.set_page(&mut view, PageName::History, 0.0);
        // History shows the end (minute 100): a finished, b working
        assert_eq!(
            c.shown,
            vec![
                ("a".to_string(), known(Status::Finished)),
                ("b".to_string(), known(Status::Working))
            ]
        );
        c.play_from(&mut view, 20.0, 0.0);
        assert_eq!(
            c.shown,
            vec![
                ("a".to_string(), known(Status::Working)),
                (
                    "b".to_string(),
                    Known::NotKnown {
                        why: Why::NoRecordByThen { at_ms: at(20.0) }
                    }
                )
            ]
        );
        // Now restores the minute Now had (30): a working, b not yet known
        c.set_page(&mut view, PageName::Now, 0.0);
        assert_eq!(c.shown.len(), 2);
        assert_eq!(
            c.shown.first().map(|x| x.1.clone()),
            Some(known(Status::Working))
        );
    }

    #[test]
    fn buttons_keys_and_pages_match() -> Result<(), String> {
        let mut o = oracle(ORACLE)?;
        let (co, _, _) = fixture(10.0)?;
        if let Some(obj) = o.as_object_mut() {
            obj.insert(
                "t0".into(),
                co.pointer("/input/t0").cloned().unwrap_or_default(),
            );
            obj.insert(
                "t1".into(),
                co.pointer("/input/t1").cloned().unwrap_or_default(),
            );
        }
        // one page through every act in order, as the oracle ran them (History saves what Now restores)
        let acts = o.get("acts").and_then(Value::as_array).ok_or("no acts")?;
        let mut p = page_from(&o, acts.first().and_then(|a| a.get("before")))?;
        for act in acts {
            let what = act.get("what").and_then(Value::as_str).unwrap_or_default();
            let (t0, t1) = (p.clock.t0, p.clock.t1);
            match what {
                "play at end" => {
                    p.clock.m = t1;
                    p.clock.play_button();
                }
                "play" => p.clock.play_button(),
                "space" => p.clock.toggle(),
                "right at end" => p.clock.nudge(1.0),
                "left" => p.clock.nudge(-1.0),
                "left at start" => {
                    p.clock.m = t0 + 0.5;
                    p.clock.nudge(-1.0);
                }
                "history" => {
                    p.clock.m = t0 + 209.0; // 03:29 on the replay's day, as the oracle sets it
                    p.clock.set_speed(60.0);
                    p.clock.set_page(&mut p.view, PageName::History, 0.0);
                }
                "now" | "now again" => {
                    p.clock.set_page(&mut p.view, PageName::Now, 0.0);
                }
                "playFrom early" => {
                    p.clock.set_speed(1.0);
                    p.clock.play_from(&mut p.view, t0 - 30.0, 0.0);
                }
                "playFrom late" => {
                    p.clock.set_page(&mut p.view, PageName::Now, 0.0);
                    p.clock.set_speed(60.0);
                    p.clock.play_from(&mut p.view, t1 + 30.0, 0.0);
                }
                "speed 1" => p.clock.set_speed(1.0),
                other => return Err(format!("unknown act {other}")),
            }
            same(what, &view_of(&p), act.get("after"))?;
        }
        Ok(())
    }
}
