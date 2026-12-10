//! 2-S2, the ledger (design section 6, "the record of the work"): kept by the dispatcher's program, outside every
//! session, as an append-only JSON-lines file per run. Its state is rebuilt by replaying the file, so the dispatcher
//! can stop and start again from it (section 9, "the dispatcher itself stops").
//!
//! Per place it holds the joins' version, the claim (owner, lease, generation), the registered reads at file grain,
//! the check results, the entry, and the end (landed, or left the loop). The rules it enforces, in the design's words:
//! - "Ownership moves in one commit on the ledger. The old worker is fenced first." A claim is one appended line that
//!   fences the current owner, if any, and gives the next generation.
//! - "A late result from an old generation is refused." A result, read, entry or landing for any generation but the
//!   current claim's is refused; the refusal is itself recorded.
//! - "Every commit to the kit's line passes four guards: a currently valid lease; a uniquely named output; the current
//!   version of the joins; the identity of the dispatcher."
//! - A lease ends by the clock (2-OD11: the lease is the watchdog); a stalled claim is fenced and the place returns
//!   to the ready set with its account.
//!
//! Times are passed in (milliseconds since 1970), so the rules can be tested without waiting.

use crate::util::{Res, append_jsonl, jsonl};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Where a place is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// In the ready set: nobody owns it.
    Ready,
    /// Owned under a lease.
    Claimed,
    /// Its change is on the run's line.
    Landed,
    /// It left the loop (no planner until step 3).
    Left,
}

/// One place's record.
#[derive(Debug, Clone)]
pub struct Place {
    /// Where it is.
    pub state: State,
    /// The current claim's generation (0 before the first claim).
    pub generation: u64,
    /// The current or last owner.
    pub owner: String,
    /// When the current claim's lease ends.
    pub lease_end: u64,
    /// The joins' version it was given.
    pub joins_version: u64,
    /// Registered reads, at file grain.
    pub reads: BTreeSet<String>,
    /// Check results, in order, each with its generation.
    pub results: Vec<Value>,
    /// The entry of the current or last claim.
    pub entry: Option<Value>,
    /// The accounts left by fenced claims (what a successor starts from).
    pub accounts: Vec<Value>,
}

/// The ledger of one run.
#[derive(Debug)]
pub struct Ledger {
    path: PathBuf,
    /// The dispatcher's identity (guard 4).
    pub dispatcher: String,
    /// The joins' current version (guard 3).
    pub joins_version: u64,
    /// Every place, by id.
    pub places: BTreeMap<String, Place>,
    /// Output names used so far (guard 2).
    outputs: BTreeSet<String>,
    /// Places in the order they landed.
    pub landed: Vec<String>,
}

impl Ledger {
    /// Opens the ledger at `path` for `dispatcher`, replaying what is already there. A new file starts with the
    /// joins at `joins_version`.
    pub fn open(path: &Path, dispatcher: &str, joins_version: u64) -> Res<Self> {
        let mut l = Self {
            path: path.to_path_buf(),
            dispatcher: dispatcher.to_owned(),
            joins_version,
            places: BTreeMap::new(),
            outputs: BTreeSet::new(),
            landed: Vec::new(),
        };
        let old = jsonl(path);
        if old.is_empty() {
            l.commit(&json!({"ev": "open", "dispatcher": dispatcher, "joins_version": joins_version}))?;
        } else {
            for ev in &old {
                l.apply(ev);
            }
        }
        Ok(l)
    }

    /// Appends one line and applies it: one commit.
    fn commit(&mut self, ev: &Value) -> Res<()> {
        append_jsonl(&self.path, ev)?;
        self.apply(ev);
        Ok(())
    }

    /// Records a refusal (which changes no state) and gives it as the error.
    fn refuse(&self, place: &str, what: &str, generation: u64, why: String, t: u64) -> Res<()> {
        append_jsonl(
            &self.path,
            &json!({"ev": "refused", "t": t, "place": place, "what": what, "generation": generation, "why": why}),
        )?;
        Err(why)
    }

    /// Applies one recorded line to the state (also used to replay the file).
    fn apply(&mut self, ev: &Value) {
        let s = |k: &str| ev.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let n = |k: &str| ev.get(k).and_then(Value::as_u64).unwrap_or_default();
        let place = s("place");
        let kind = s("ev");
        match kind.as_str() {
            "open" => {
                self.dispatcher = s("dispatcher");
                self.joins_version = n("joins_version");
            }
            "add" => {
                self.places.insert(
                    place,
                    Place {
                        state: State::Ready,
                        generation: 0,
                        owner: String::new(),
                        lease_end: 0,
                        joins_version: n("joins_version"),
                        reads: BTreeSet::new(),
                        results: Vec::new(),
                        entry: None,
                        accounts: Vec::new(),
                    },
                );
            }
            "land" => {
                if let Some(p) = self.places.get_mut(&place) {
                    p.state = State::Landed;
                    self.outputs.insert(s("output"));
                    self.landed.push(place);
                }
            }
            // Step 3 (additive): the joins' version moves when a planner changes a join.
            "joins" => self.joins_version = n("version"),
            // Step 3: a landed place built on a join that changed is cancelled and made again.
            "reopen" => {
                if let Some(p) = self.places.get_mut(&place) {
                    p.state = State::Ready;
                    p.joins_version = n("joins_version");
                    p.entry = None;
                    self.landed.retain(|x| *x != place);
                }
            }
            _ => {
                let Some(p) = self.places.get_mut(&place) else { return };
                match kind.as_str() {
                    "claim" => {
                        p.state = State::Claimed;
                        p.generation = n("generation");
                        p.owner = s("owner");
                        p.lease_end = n("lease_end");
                        p.entry = None;
                    }
                    "fence" => {
                        p.state = State::Ready;
                        p.accounts.push(ev.get("account").cloned().unwrap_or(Value::Null));
                    }
                    "reads" => p.reads.extend(
                        ev.get("files")
                            .and_then(Value::as_array)
                            .map(Vec::as_slice)
                            .unwrap_or_default()
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned),
                    ),
                    "result" => p.results.push(ev.clone()),
                    "entry" => p.entry = ev.get("entry").cloned(),
                    "leave" => p.state = State::Left,
                    // Step 3: a place in flight told of a changed join is brought up to it.
                    "bring_up" => p.joins_version = n("joins_version"),
                    _ => {}
                }
            }
        }
    }

    /// Adds a place to the ready set, with the joins' current version.
    pub fn add(&mut self, place: &str, t: u64) -> Res<()> {
        if self.places.contains_key(place) {
            return Err(format!("place `{place}` is in the ledger already"));
        }
        let v = self.joins_version;
        self.commit(&json!({"ev": "add", "t": t, "place": place, "joins_version": v}))
    }

    /// The place's record.
    pub fn place(&self, place: &str) -> Res<&Place> {
        self.places.get(place).ok_or_else(|| format!("place `{place}` is not in the ledger"))
    }

    /// Moves ownership of `place` to `owner` in one commit: the current owner, if any, is fenced in the same line,
    /// and the claim gets the next generation and a lease to `t + lease_ms`. Gives the generation. A landed place, or
    /// one that left the loop, cannot be claimed.
    pub fn claim(&mut self, place: &str, owner: &str, lease_ms: u64, t: u64) -> Res<u64> {
        let p = self.place(place)?;
        let (state, generation) = (p.state, p.generation);
        if matches!(state, State::Landed | State::Left) {
            let why = format!("place `{place}` is {state:?}; it cannot be claimed");
            self.refuse(place, "claim", generation, why, t)?;
        }
        let fenced = (state == State::Claimed).then_some(generation);
        let next = generation.saturating_add(1);
        self.commit(&json!({
            "ev": "claim", "t": t, "place": place, "owner": owner, "generation": next,
            "lease_end": t.saturating_add(lease_ms), "fenced": fenced,
        }))?;
        Ok(next)
    }

    /// Whether `generation` of `place` holds a valid lease at `t`.
    #[must_use]
    pub fn lease_valid(&self, place: &str, generation: u64, t: u64) -> bool {
        self.places
            .get(place)
            .is_some_and(|p| p.state == State::Claimed && p.generation == generation && t <= p.lease_end)
    }

    /// The refusal of anything from a generation that is not the current, unfenced claim.
    fn current(&self, place: &str, generation: u64, what: &str, t: u64) -> Res<()> {
        let p = self.place(place)?;
        if p.state == State::Claimed && p.generation == generation {
            return Ok(());
        }
        let why = if p.generation == generation {
            format!("{what} for `{place}` refused: generation {generation} is no longer claimed ({:?})", p.state)
        } else {
            format!("{what} for `{place}` refused: generation {generation} is not the current one ({})", p.generation)
        };
        self.refuse(place, what, generation, why, t)
    }

    /// Fences the current claim (a stall, or the owner's end): the place returns to the ready set with `account`.
    pub fn fence(&mut self, place: &str, generation: u64, why: &str, account: &Value, t: u64) -> Res<()> {
        self.current(place, generation, "fence", t)?;
        self.commit(&json!({"ev": "fence", "t": t, "place": place, "generation": generation, "why": why, "account": account}))
    }

    /// Registers reads at file grain.
    pub fn reads(&mut self, place: &str, generation: u64, files: &[String], t: u64) -> Res<()> {
        self.current(place, generation, "reads", t)?;
        self.commit(&json!({"ev": "reads", "t": t, "place": place, "generation": generation, "files": files}))
    }

    /// Records a check result; one from an old generation is refused.
    pub fn result(&mut self, place: &str, generation: u64, result: &Value, t: u64) -> Res<()> {
        self.current(place, generation, "result", t)?;
        self.commit(&json!({"ev": "result", "t": t, "place": place, "generation": generation, "result": result}))
    }

    /// Records the claim's entry (its fixed form is checked before, by the caller).
    pub fn entry(&mut self, place: &str, generation: u64, entry: &Value, t: u64) -> Res<()> {
        self.current(place, generation, "entry", t)?;
        self.commit(&json!({"ev": "entry", "t": t, "place": place, "generation": generation, "entry": entry}))
    }

    /// Lands the place's change, through the four guards: a currently valid lease; a uniquely named output; the
    /// current version of the joins; the identity of the dispatcher.
    pub fn land(&mut self, place: &str, generation: u64, output: &str, joins_version: u64, dispatcher: &str, t: u64) -> Res<()> {
        let why = if !self.lease_valid(place, generation, t) {
            Some(format!("landing `{place}` refused: no valid lease for generation {generation}"))
        } else if output.is_empty() || self.outputs.contains(output) {
            Some(format!("landing `{place}` refused: output name `{output}` is not unique"))
        } else if joins_version != self.joins_version {
            Some(format!(
                "landing `{place}` refused: joins version {joins_version} is not the current one ({})",
                self.joins_version
            ))
        } else if dispatcher != self.dispatcher {
            Some(format!("landing `{place}` refused: `{dispatcher}` is not the dispatcher"))
        } else {
            None
        };
        if let Some(w) = why {
            return self.refuse(place, "land", generation, w, t);
        }
        self.commit(&json!({
            "ev": "land", "t": t, "place": place, "generation": generation, "output": output,
            "joins_version": joins_version, "dispatcher": dispatcher,
        }))
    }

    /// The place leaves the loop (it would go to the box's planner, which step 2 does not have).
    pub fn leave(&mut self, place: &str, generation: u64, why: &str, t: u64) -> Res<()> {
        self.current(place, generation, "leave", t)?;
        self.commit(&json!({"ev": "leave", "t": t, "place": place, "generation": generation, "why": why}))
    }

    /// Step 3: a planner changed the joins; the version goes up by one. Places given the old version cannot land until
    /// they are brought up or re-opened (the third guard).
    pub fn joins(&mut self, what: &Value, t: u64) -> Res<u64> {
        let v = self.joins_version.saturating_add(1);
        self.commit(&json!({"ev": "joins", "t": t, "version": v, "what": what}))?;
        Ok(v)
    }

    /// Step 3: the place is told of the current joins and works on them from now on.
    pub fn bring_up(&mut self, place: &str, t: u64) -> Res<()> {
        self.place(place)?;
        let v = self.joins_version;
        self.commit(&json!({"ev": "bring_up", "t": t, "place": place, "joins_version": v}))
    }

    /// Step 3: a landed place whose join changed is cancelled; it returns to the ready set on the current joins.
    pub fn reopen(&mut self, place: &str, why: &str, t: u64) -> Res<()> {
        if self.place(place)?.state != State::Landed {
            return Err(format!("`{place}` is not landed; only a landed place is re-opened"));
        }
        let v = self.joins_version;
        self.commit(&json!({"ev": "reopen", "t": t, "place": place, "joins_version": v, "why": why}))
    }

    /// Step 3: a registration note (a landed change's class; who was told), recorded only.
    pub fn note(&mut self, what: &Value, t: u64) -> Res<()> {
        self.commit(&json!({"ev": "note", "t": t, "what": what}))
    }

    /// The entries of the landed places, in landing order.
    #[must_use]
    pub fn landed_entries(&self) -> Vec<(String, Value)> {
        self.landed
            .iter()
            .filter_map(|p| self.places.get(p).and_then(|r| r.entry.clone()).map(|e| (p.clone(), e)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh(name: &str) -> Result<Ledger, String> {
        let dir = std::env::temp_dir().join(format!("kit2-ledger-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join("ledger.jsonl");
        if path.exists() {
            std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        let mut l = Ledger::open(&path, "d1", 1)?;
        l.add("p", 0)?;
        Ok(l)
    }

    #[test]
    fn a_lease_expires_by_the_clock() -> Result<(), String> {
        let mut l = fresh("lease")?;
        let g = l.claim("p", "w1", 100, 1_000)?;
        assert!(l.lease_valid("p", g, 1_100));
        assert!(!l.lease_valid("p", g, 1_101));
        assert!(l.land("p", g, "out-1", 1, "d1", 1_101).is_err());
        Ok(())
    }

    #[test]
    fn a_late_result_from_an_old_generation_is_refused() -> Result<(), String> {
        let mut l = fresh("late")?;
        let g1 = l.claim("p", "w1", 1_000, 0)?;
        l.fence("p", g1, "stall", &json!({"last": "vet failed"}), 10)?;
        assert!(l.result("p", g1, &json!({"ok": true}), 11).is_err());
        let g2 = l.claim("p", "w2", 1_000, 12)?;
        assert_eq!(g2, g1.saturating_add(1));
        assert!(l.result("p", g1, &json!({"ok": true}), 13).is_err());
        l.result("p", g2, &json!({"ok": true}), 14)?;
        assert_eq!(l.place("p")?.results.len(), 1);
        assert_eq!(l.place("p")?.accounts.len(), 1);
        // A move of ownership fences the old owner in the same line.
        let g3 = l.claim("p", "specialist", 1_000, 15)?;
        assert!(l.entry("p", g2, &json!({}), 16).is_err());
        l.entry("p", g3, &json!({"decided": []}), 16)?;
        Ok(())
    }

    #[test]
    fn each_of_the_four_guards_refuses_a_landing() -> Result<(), String> {
        let mut l = fresh("guards")?;
        l.add("q", 0)?;
        let g = l.claim("p", "w", 1_000, 0)?;
        assert!(l.land("p", g, "o", 1, "d1", 2_000).is_err(), "lease");
        assert!(l.land("p", g, "o", 2, "d1", 1).is_err(), "joins version");
        assert!(l.land("p", g, "o", 1, "intruder", 1).is_err(), "dispatcher");
        assert!(l.land("p", g, "", 1, "d1", 1).is_err(), "output name");
        l.land("p", g, "o", 1, "d1", 1)?;
        let h = l.claim("q", "w", 1_000, 2)?;
        assert!(l.land("q", h, "o", 1, "d1", 3).is_err(), "output name used twice");
        l.land("q", h, "o2", 1, "d1", 3)?;
        assert!(l.claim("p", "w", 1_000, 4).is_err(), "a landed place is not claimed again");
        Ok(())
    }

    #[test]
    fn entries_are_stored_and_read_back_after_a_restart() -> Result<(), String> {
        let mut l = fresh("entries")?;
        let g = l.claim("p", "w", 1_000, 0)?;
        l.reads("p", g, &["a.go".to_owned()], 1)?;
        l.entry("p", g, &json!({"decided": [{"at": "a.go:3", "text": "x"}]}), 2)?;
        l.land("p", g, "o", 1, "d1", 3)?;
        let again = Ledger::open(&l.path, "d1", 1)?;
        assert_eq!(again.landed_entries(), l.landed_entries());
        assert_eq!(again.landed_entries().len(), 1);
        assert_eq!(again.place("p")?.state, State::Landed);
        assert!(again.place("p")?.reads.contains("a.go"));
        Ok(())
    }

    #[test]
    fn a_changed_join_refuses_old_work_until_it_is_brought_up_and_reopens_landed_work() -> Result<(), String> {
        let mut l = fresh("joins")?;
        l.add("a", 1)?;
        l.add("b", 1)?;
        let g = l.claim("a", "w", 1000, 2)?;
        l.land("a", g, "r/a/1", 1, "d1", 3)?;
        let gb = l.claim("b", "w", 1000, 4)?;
        assert_eq!(l.joins(&json!({"changed": "j1"}), 5)?, 2);
        assert!(l.land("b", gb, "r/b/1", l.place("b")?.joins_version, "d1", 6).is_err());
        l.bring_up("b", 7)?;
        l.land("b", gb, "r/b/2", l.place("b")?.joins_version, "d1", 8)?;
        l.reopen("a", "join j1 changed after release", 9)?;
        assert_eq!(l.place("a")?.state, State::Ready);
        assert_eq!(l.landed, vec!["b".to_owned()]);
        let again = Ledger::open(&l.path, "d1", 1)?;
        assert_eq!(again.joins_version, 2);
        assert_eq!(again.place("a")?.state, State::Ready);
        assert_eq!(again.place("a")?.joins_version, 2);
        assert_eq!(again.landed, vec!["b".to_owned()]);
        Ok(())
    }
}
