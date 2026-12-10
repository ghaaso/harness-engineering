# Unit FR: the repaired copy of the teammate's tree for the *fresh* future

## The base (recorded before any change)

- Commit: `2a64d2fbc6dd65451879ba84f227482c54b55db2` (origin/work/2026-12-10-context-tree; merge commit, Eashah, 2026-12-09).
- Taken with: `git archive --format=tar 2a64d2fb research-tree/build/ctree research-tree/build/model2/filefind`
  (252 files, 2,129,920 bytes), extracted with `tar --force-local -x` into `fresh/tree/`.
- sha256 of that archive: `fdb4debf86e4a3df1faa209f93df41850e037d3c8989303d24717452e9f7f254`.
- An untouched extraction for the diff: `C:/ctt-runs/stage0/fresh-test/pristine/` (and the archive itself at
  `C:/ctt-runs/stage0/fresh-test/her-2a64d2fb.tar`). Her branch was not checked out, pushed, merged or edited.

## What was built

- `tree/`: her code with the repairs; the change is `REPAIRS.diff` (`git diff --no-index` of the untouched extraction
  against `tree/`: 6 files, 237 lines added, 25 removed; 152 of the added lines are the new tests).
- `ctt-fresh.mjs` (the runner's five calls), `pathmap.mjs` (Windows paths in a hook event to the daemon's), `selftest.mjs`
  (all calls once on a made-up repository), `run-tests.sh` (her suite in the image). The interface: `RUNNER-CALLS.md`.

## The three repairs (plan D1 point 2 (i); READING.md section 4)

(a) **The start carries the opening instructions.** `window/packet.py` `build(..., opening=)`: the job's opening text goes
first and whole, outside the packet's 9,000-character budget (the budget stays the tree's own parts'); `main` reads it from
`--opening` or the config's new `opening` key (`hook/core.py` Config), and a named file that is missing is an error, never
left out. `setup` copies the job's `opening.md` into the store home, so the store holds this donor's entries and the
opening instructions (D5 point 2).

(b) **No judge input.** The open item's line no longer quotes the place's `done_test` or "the job's done check"
(`packet.py` `_state_part`; for the relay's hand-over too, since it is judge input there as well). New config key
`witness_run` (default true, her behaviour): false makes the landing at a place do the invalidation only, with no test
run and so no witness by check or by use (`store/feed.py` `on_place_commit`, `hook/place.py` `_landing`). `freeze: true`
keeps set points, promotion and cold marks still. The runner's `start` writes the state from the places and filings only.

(c) **No claim true only of the old window.** `build(note=None)` is a start with no last window: the header says "Start: a
fresh window takes up the job ..." and there is no note block (`packet.py` `build`; `main` without `--note`). With a note
(or an empty one, for a window that left none) her hand-over wording stays as it was, because there it is true.

Added beside them, for the write path at a step boundary: `hook/place.py` `mark_place` and the command `place <name>
<commit> [session]` (her boundary's record and landing for a commit that already exists; RUNNER-CALLS.md says why).

Tests: `window/test_fr_repairs.py`, 10 tests, each naming the wrong version it catches; all 10 fail on her unrepaired code
(checked) and pass on the copy. One assertion of hers turned round: `test_packet.py:46` asserted that the done test is in
the packet; it now asserts it is not. Her suite: 419 passed on the untouched extraction, 429 passed on the repaired copy
(`C:/ctt-runs/stage0/fresh-test/pristine-tests.log`, `repaired-tests.log`).

## The image (his word of 2026-12-11 04:00 covers this test)

`docker run --rm --network none` in `d2-embed-gpu:4`: Python 3.11.2, git 2.39.5, tar, tree-sitter 0.27.0 with
tree-sitter-python 0.25.0, -javascript 0.25.0, -typescript 0.23.2 (all three import), pytest 9.2.0. Her whole suite runs
in it (above). Nothing was downloaded or installed; `:5` was not needed.

## Running on Windows (READING.md section 5)

- Mounts: `--mount type=bind,source=C:/a/b,target=/c/a/b` works; a target with a drive letter does not exist in Linux, so
  her "same path inside as outside" becomes "the `/c/` form inside", and `pathmap.mjs` turns the event's Windows paths into
  that form (and a Read cut's path back). Mounted: the code (ro), the work folder (ro), the tree's home (rw: store, logs,
  maps), the transcript folder (ro).
- `bridge.sh` and `ctree.sh` run unchanged from Git Bash when called by their `/c/...` path with `MSYS_NO_PATHCONV=1`
  (their `$(dirname "$0")/client.py` is then the daemon's path, and Git Bash does not rewrite it).
- A hook call round-trips: the selftest's Read event comes back with exit 0, the daemon's record has `path: src/count.js`,
  no error, and the transcript read; a later Read of the same file gets the filed entries back as `additionalContext`.
  About 0.8 to 1.3 s a call, wall time, on the fresh window only.
- Not shown: that the platform runs a hook command through Git Bash on Windows (no model calls in this unit).

## What could refuse on a fresh window (T-7; for the coordinator's replay of the reference acts)

- The line (READING.md 3, source 1): cannot fire; `line` is null.
- A binding entry with an armed check (source 2): cannot fire, for two separate reasons: a store filled by the write path
  holds no check (her `file` fields have none; `importer.py` and `arm_job.py` are not used), and with the witness off no
  entry is ever settled, so none is binding.
- Filing refusals (source 3) meet only the copy's entries, through the runner, never feature work.
- Not a refusal but an act changed: her read cut (`hook/cut.py`) can narrow a whole-file Read to the span an entry's trace
  names. Only the fresh window meets it; the replay should look at the `cut` field of the log records.
- The hook fails open: an error or a reply later than 20 s gives the window nothing, and the record says so.

## Proposed DEPARTURES lines (for the coordinator to add)

1. **DEPARTURE.** Trust by witness is off in the *fresh* future: no test run at a place, so no entry is ever settled or
   binding; everything the start and the hook deliver is a hint. The design trusts by witness (D1 point 2 (ii)); here a
   witness would carry test results into the store (T-6). The result is about the tree with trust off. Bears on every
   *fresh* run.
2. **NOT A DEPARTURE (from the plan); narrower than her design.** The place is recorded by the runner at the donor's step
   commit, and her in-window boundary (the filing prompt after a matching commit) is set to match nothing: entries are
   taken from a copy at each boundary (plan D3 point 4), so the fresh window is never asked to file during its step.
3. **DEPARTURE unless the runner returns the answers.** Her writer is told each outcome and files again. If the runner
   does not send the copy the `text` of each entry not filed and `file` again once, the store holds fewer entries than her
   write path would. Bears on every *fresh* run.
4. **DEPARTURE (her build, already narrower than the design; READING.md H-2).** The start packet has no catalog and no area
   record (second design, line 146).
5. **READING.** The opening instructions sit outside the 9,000-character packet budget; the design is silent on them.
6. **READING.** `freeze: true` (her comparison switch, S9): set points, promotion and cold marks do not move during a run.
7. **READING.** The settings file wires her template's three events. SessionStart's hand-over is replaced by the seeded
   packet (same entries, held once), and PostToolUse's only use here would be the boundary (line 2).
8. **READING, a limit on B-5.** The landing marks an entry stale when the commit changes the code its `trace` names. An entry
   filed with `places` but no `trace` is never marked stale; the copies are shown the `trace` field but may leave it out.
9. **READING.** Each hook call adds about 1 s of wall time to the fresh window's tool calls (docker exec and two node
   starts); time is read as working time apart from waiting (plan D2 point 3).

## Seen, left as hers

- The packet's store part begins with her deliver's own line `[session tree] prompt at -` (a question with no place).
- `invalidated` was empty in the self-test because the made-up entries had no traces (line 8 above).

DONE
