# The runner, repair 2 (unit RR), 2026-12-11

Built by a build-invariant helper (Opus) from the coordinator's brief: three repairs before one long donor run. The owner's
words (`research-tree/build/briefs/CTREE-TESTER-STAGE-0-2026-12-11.md`, "His words") outrank this file. Read before building:
`BUILT.md`, `../INTERFACES.md`, `../fresh/RUNNER-CALLS.md`, `../fresh/BUILT.md`, `../fresh/READING.md`, her gate
(`../fresh/tree/.../store/gate.py`, `hook/filing.py`, `hook/place.py`), `../probes/PROBES-2.md`, `../proving/PROVING-job2.md`,
and the plan's D3, D5, D6 and D10 (read only; not edited). Changed: `ctt-run.mjs` only. Added: `repair2-tests.mjs`, this
file. Nothing under `judge/`, `jobs/` or `fresh/` changed. Stage 0's records (`C:/ctt-runs/stage0/`, `BUILT.md`) are unchanged.
Nothing installed, downloaded or committed.

`ctt-run.mjs`: 1,197 lines, sha256 `3a797acbc91952faf9d0319ce722a03aa140fdf534a58355829349cd36741f6c`.

```
node runner/ctt-run.mjs run ... [--until-compaction] [--window-guard <tokens>|none] [--points auto-before-compaction [--compact-at <tokens>]]
```
Exit codes: 0 done (with `--until-compaction`: stopped after the compaction step, its entries filed and judged); 4 stopped on a
set-up fault, now including the window guard; 5 runner crash; **6 (new) finished without what the run was for**: no compaction in
the steps, or no copy point at or before the compaction step. Running a 6 again changes nothing.

## For the next run (the coordinator's command)

`node runner/ctt-run.mjs run --donor d1 --job <jobs/job1r> --order ABC --until-compaction --points auto-before-compaction --autocompact 400000 --root C:/ctt-runs/stage1-pre`
on Opus. The guard defaults to 400,000 (the `--autocompact` value), and `--compact-at` defaults to 368,000 for that window.
`--points A6` in place of the auto setting also works (see "Choosing the copy point").

## Repair 1: an entry that names no place the map knows

**What the fault is.** Her map lists every file of the place commit, parsed or not (`maps/core.py` `_store`, `ctree_unparsed`;
`gate.py` `_tree`), so `bin/...` and a test are places it knows. What V2's replay hit at A6 and C6 was her **form** rule. An
entry with neither `places` nor `trace` is refused ("what it rests on: a place or a trace item"), and the replay's entry listed
`lib/` files only, so it had none. A copy can write the same: an empty `places`, or a name the map does not hold.

**The repair, by her own rules.** Her gate's form rule (gate.py, rule 2) says "with no places the entry is filed at its
place". Her hook never passes a filing place, because her places are step names and not paths. So the runner gives the step's
place on the map:
- the paths the step's commits added or changed (`git diff --name-only --diff-filter=d <base> <head>`), each on the commit's
  map by construction;
- or `.` (her whole-repository place, `lookup/iface.py`), if the step committed nothing.

It happens in two places:
1. **Before filing.** An entry with no places and no trace gets the step's places. Every other entry is filed as written.
2. **After the copy was told once.** Her rule is that the writer is told and files again, and the runner already sends the
   AGAIN text once. An entry still refused for its places only (no place, or a place in neither map) keeps the places the map
   knows. If none is left, it gets the step's places, and it is filed a third time. Any other refusal (a trace, a form, a
   contradiction) stays the copy's outcome.

The copy's own file is kept as written. The filed versions are `<step>.filed.jsonl`, `<step>.again.filed.jsonl` and
`<step>.placed.jsonl`. `entries.jsonl` gains `placed_by_runner {step_places, first, again, last}` and `filed_placed`.

**What a future is given (D5).** Nothing of the judge. The store holds only this donor's entries; the runner adds a place, a
program fact from the donor's own commit, to an entry that had none. A filed entry reaches *fresh*'s start packet by the done
place's list, whatever its places, so the change is an entry kept that her gate would have dropped. Her repaired tree is
**not** changed. No refusal reaches any future (T-7): filing is the write path, the same for every donor.

**Proved.** Against her real gate in `d2-embed-gpu:4` (`node runner/repair2-tests.mjs --gate`, no model call; records under
`C:/ctt-runs/stage1-pre/toy/gate-test/`). The test step adds only `bin/tool` and a test, no `lib/` file, as job two's A6 does:
- the entry as written, with no place: refused, "refused (form): what it rests on: a place or a trace item";
- with the step's places (`bin/tool, test/t.test.mjs`): filed;
- `bin/` as written: filed;
- `bin/nope`: refused and read as place-only; after the unchanged rewrite, filed at the step's places;
- the placed entries are in the next start's packet;
- daemon torn down.

In the live toy the Haiku copy named its own places (8 of 8 filed, none placed by the runner).

## Repair 2: `--until-compaction`

The steps run in order. After the step in which the donor first compacts, with that step's futures (if it is a point) and its
entries copy filed and judged, `judge pending` runs, the daemon is torn down, and the run exits 0. The result goes to
`until-compaction.json` and `compaction.json`, the state, the log and `manifest.compaction.result`. It records:
- the step and the call (message id) where the compaction happened;
- the window before (the donor's call just before) and after (the first call after);
- the running peak, and how the compaction was found;
- her `compact_boundary` (trigger, tokens before and after).

**Found live: the brief's rule alone runs past a compaction unseen (T-12).** The first toy donor compacted in T1: the
platform's `compact_boundary` says auto, 111,704 tokens before and 21,317 after. But the window went 94,285, then 56,388, not
below half the peak, because the platform keeps a stretch of recent messages after a compaction. The run went on into T2, where
it compacted again (73,780 to 28,393), and the half-peak rule then named T2. I stopped that run, my own, during T2's entries copy.

So the rule is now:
- **The platform's marker first.** The compaction's call is the first donor call after a `compact_boundary` line in a donor
  process. The runner keeps each line's receipt time; for a stage-0 record without one, it takes that process's first window
  drop.
- **"Below half the running peak" only as the backup.**
- **Rebuilt from the records, not the state.** The donor's windows and the compaction come from `steps.jsonl` and `calls.jsonl`
  (finished *stay* units only) at every start and after every donor step. The same records give the same stop, so a resumed run
  stops at the same place (D10).

The resumed toy donor then revised T2 to T1 from its records, made no model call, judged T1 and exited 0. A third run of the
same command changed nothing. In its records, T2's *stay* unit and the killed T2 entries attempt (`fault:runner`) come from the
first version, which ran past the compaction. They are kept, as D10 asks.

## Repair 3: the window guard, and how the compaction setting reaches each process

- **The guard** (`--window-guard`; by default the `--autocompact` number, so 400,000; `none` turns it off) watches every
  process's stream as it runs.
- **It stops on the second strike.** A call past the guard is a first strike. A second call past it with no `compact_boundary`
  between stops the process at once. The step's line gets `fault: window-guard` and the run stops with exit 4 and a plain
  message: "the compaction setting (--autocompact N) did not apply ... so the run cannot go on toward 1,000,000 tokens".
- **Across processes too.** The session's last call before a resumed or forked process counts as a first strike.
- **The same rule after each process**, from the transcript.
- **Why not the first call past it.** The toy shows one call can pass the trigger before the platform compacts: a 94,285 call,
  past a trigger of at most 83,872, after one turn of three reads. The platform checks before every call, so two calls past
  the guard with no compaction between mean the setting did not apply.
- **The cost of waiting.** At most one call over 400 K.
- **The edge it does not cover.** One turn adding over 32 K past the trigger is caught one call later, not missed.

**Calls of a stopped process are now counted.** The first guard run showed that the killed process's last call (94,377)
was in the stream but not in the transcript. Every call the stream shows and the transcript does not is now in `calls.jsonl`,
marked `stream`.

**The route of the setting, per process.** The manifest gains `processes[].compaction_setting`:
- `via`: `flag`, `settings`, `flag and settings`, or `none: the platform default`;
- the flag itself, and any compaction key in the settings file or in the work folder's `.claude/settings*.json`;
- `user_settings_read: false` (`--setting-sources project`), and the compaction variables removed from the environment.

It also gains `compaction_observed` and `max_window`, plus a top-level `compaction` block. In the toy, every process reads
`flag --autocompact 100000`; in the guard run, `none`.

**Is `--autocompact 400000` on the command line what makes Opus compact near 368 K?**
- **It is the only route the setting has into the runner's processes.** PROBES-2 §4: with `--setting-sources project` his
  user settings, where `autoCompactWindow 400000` sits, are not read. The runner removes the compaction variables from the
  environment, and its settings files hold no compaction key. PROBES-2 §3b showed the flag works on a process: at 100,000, a
  fork compacted (auto) before its call at 112 K.
- **That it compacts near 368 K is not shown.** No process has run near 400 K (PROBES-2 §4; every result line says
  `contextWindow 1000000`).
- **What the toy adds** (Haiku, `--autocompact 100000`): no compaction at a 57,170 window; compactions when the platform's
  count reached 83,872, 85,356 and 111,704. So the trigger lies between 57 K and 84 K.
- **What that supports.** The window less a reserve (100 K less 32 K is 68 K, as 400 K less 32 K is 368 K). It rules out the
  window itself (100 K) and 92 % of it (92 K).
- **Not shown on Opus.** The first Opus donor shows it in `compaction.json`; the guard stops it if the setting does not apply.

## Choosing the copy point: `--points auto-before-compaction`

The candidates are the job's points for the order. At each candidate X the runner decides once, saves the decision before
acting, and logs it (`point_decisions`), so a resume makes the same choice:
- W is the donor's last window so far.
- g is the largest growth of one finished step (step one, which carries the system prompt, left out).
- Y is the next candidate, k steps on.
- **Copies are made at X if W + k·g ≥ `--compact-at`**: the compaction is expected before Y starts. They are also made if X
  is the last candidate.
- **None after a compaction.**

`--compact-at` defaults to 368,000 for a 400,000 window (his measured figure, plan D5) and must be named for any other window.

At 35 K a step the rule picks A6 and passes over A3, as the brief's reckoning does. Using the largest growth errs toward the
earlier point. A step that grows past every earlier one by more than the margin could still bring the compaction before the
chosen point. Then the run exits 6 ("no copy point at or before the compaction step") and says so, which a fixed `--points A6`
would do as well.

**Why auto rather than a fixed point.** A fixed point is the same prediction, made before the run without the measured growth.
Shown by tests only (`decidePoint` on job one's ABC: 35 K a step gives A6; one 70 K step gives A3). Not run live.

## Tests and live runs

- `node runner/repair2-tests.mjs --gate`: **49 of 49 held**, log `C:/ctt-runs/stage1-pre/toy/repair2-tests.log`. It covers:
  - the helpers, the parameters and the resume check;
  - the compaction rule and the guard replayed on the recorded toy streams (the half-peak rule alone names T2; the marker
    names T1; the guard holds at 60 K and fires at 50 K and 55 K);
  - repair 1 against her gate.
- **Live toy runs**: Haiku `claude-haiku-5-5`, toy job `C:/ctt-runs/stage1-pre/toy/jobs/toyc` (four steps, five ~70 KB data
  files read in T1 and T2), root `C:/ctt-runs/stage1-pre/toy`. Never Opus.
  - `rr-guard1`: `--autocompact none --window-guard 50000 --three`, T1 only.
    - The first version stopped it live at 94,377 (exit 4).
    - The same command again ran T1 from the same snapshot (hash `c0f7a917...`) as attempt 2 and stopped at 94,296 (exit 4).
      Both attempts are in `steps.jsonl`, and attempt 2's stopped call is counted from the stream.
    - These runs used the single-strike guard. The two-strike version replays them in the tests.
  - `rr-comp1`: `--autocompact 100000 --window-guard 190000 --until-compaction`, entries on. See repair 2.
    - My toy check files first had a broken pattern. The judge called it a set-up fault (exit 2) and the run went on. I
      repaired the four files, and `judge pending` judged T1 (defect share 0).
- **Trial tokens, counted once per message id**:
  - rr-guard1: 0.145 M recorded, plus the first attempt's stopped call (about 0.094 M), which the first version did not record;
  - rr-comp1: 0.926 M (it includes the T2 that ran past the compaction);
  - about **1.17 M in all**, against stage 0's 1.34 M.

## What is not shown

- Opus near 368 K, and whether a 400,000 flag gives that point.
- The two-strike guard live (only replayed on real streams). The single-strike kill path is what ran live.
- `--points auto-before-compaction` live.
- Repair 1's third filing with a real copy: shown against her gate with written entries.
- **A stage-0 donor cannot be resumed by this runner.** The new parameters (the guard's default) differ from its saved state,
  so a run is refused. `status` and `judge-pending` still read it. All stage-0 donors are finished.

## Lines proposed for DEPARTURES.md

41. **READING (repair 1).** An entry the entries copy writes with no place and no trace is given the step's places: the paths
    the step's commits added or changed, else `.`. This is her gate's rule "with no places the entry is filed at its place". An
    entry still refused for its places only after the copy was told once keeps its known places, or gets the step's. Nothing
    else of an entry is changed. Bears on every *fresh* run.
42. **READING (repair 2).** The donor's compaction is the first donor call after a `compact_boundary` line in a donor process;
    a window below half the running peak is the backup. It is rebuilt from the records at every start. Bears on every run that
    reads the fill or stops at the compaction.
43. **NOT A DEPARTURE (repair 3).** The window guard: a second call past `--window-guard` with no compaction between is the
    set-up fault "a setting of the manifest was not the one written" (D10 point 4), and stops the run. The route of the
    compaction setting is recorded per process. Every call the stream shows is counted, including one the transcript lacks.

## The first round's mistakes this unit could repeat

| mistake | kept clear by |
|---|---|
| T-7 | Repair 1 acts only on the write path, the same for every donor; no refusal reaches a future; nothing of the judge. |
| T-12 | `--until-compaction` stops at the platform's own marker (the half-peak rule alone was shown to miss one). A run that never compacts, or makes no copy before the compaction, exits 6 and says so. The guard stops a run whose setting did not apply. |
| D10 | The guard's stop and a kill resumed from the same point, both attempts kept (shown live). The compaction and the point decisions come from the records or are saved before acting, so a resume stops and chooses the same. |

DONE
