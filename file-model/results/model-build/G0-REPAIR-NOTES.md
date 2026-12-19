# mb-G0 repair: notes (build-invariant, Opus; brief research-tree/build/briefs/MODEL-BUILD-G0-REPAIR.md)

Written as the work goes. Scratch copies under the session scratchpad, folder `rep/` (hooks in `rep/.claude/hooks`,
landing tools in `rep/tools`). Live files replaced one at a time once their tests pass; the replaced files are kept in
`research-tree/build/model-build/g0-repair-old/`. Nothing committed.

## Plan (the structural causes)

1. **A list that cannot be used.** Cause: `buildsList()` in both gates returns `[]` (or skips the entry) on a read,
   parse or field fault, and "no entry" means "nobody held". Change: one validation (`listFault`) in both gates, the
   same rules: the file read and parsed, `builds` a non-empty array, every entry an object with `state`, `prefix`,
   `rows`, `word`, `handback` non-empty strings, `project` a string (empty = this repository), `code` a non-empty list
   of strings, `skills`/`overrides`/`skills_dir` strings when present. Any fault makes the whole list unusable. Who is
   held is then read from the last list that was usable (`.claude/logs/builds-last-good.json`, written by either gate
   whenever the list is usable and differs from it; git ignores `.claude/logs`); with no such copy every session is
   taken as held. A held session's Agent start is refused (unit gate) and its stop blocked (floor gate) with the fault
   named; the Rust top is refused and blocked the same way (its "rows not ours" set is built from the list). Writes and
   shell calls are not refused on this ground, so the list can be repaired.
2. **(a)** `builderOf` for a session held by an entry: the `<kind>: <word> <unit>` form as before; failing that, a
   whole word beginning with the entry's prefix makes the start a builder of that unit unless its kind is one that
   does not write (READ_KINDS: a reviewer, reader or runner of a unit stays a reader, as the skills table's refute case
   needs). So the row, kind, model, needs, copy, limit and one-helper checks apply whatever the other words. **(b)** The
   places where a build's code is written are a field of its entry, `code` (`{copies}` = the copies folder of the
   entry's project kit.json, `{project}` = the entry's project folder, any other value a path, relative to the
   repository or absolute). U2 refuses a start that is not a unit, is not of a reading kind, and whose prompt names
   one of them (absolute in any spelling, or relative). The first-page entry's `code` is the Rust workspace and
   `{copies}` (exactly today's U2); the model entry's is `{project}`, `{copies}` and the model root. The Rust top keeps
   the hardcoded pair as before.
3. **One name, one unit.** `unitKey(u)` = trimmed, lower case; every comparison of unit names in both gates goes
   through it (the twin check, the pending-allow check, landings, needs, starts in the log, holds, rows' needs).
4. **The landing check's test.** `mb-lander.test.mjs` next to it: a temporary tree with copies of `mb-lander.mjs` and
   `mb-rules.mjs`, a row, a git copy whose HEAD carries `Land-Unit:`, and a stand-in `docker` script first on PATH.
   To let one stand-in serve both docker calls, the engine probe runs through `bash -c` as the row tests already do.

## Items (cause, change, test, output)

### Progress log

- Unit gate, scratch copy: items 1, 2, 3 in; old 27 cases pass; five new cases (`repair 1` two, `repair 2a`, `repair 2b`,
  `repair 3`) appended to the copy of unit-gate.test.mjs (block kept at scratch `unit-new.txt`). Scratch run:
  `tests 32, pass 32, fail 0`. Same test file against today's live unit-gate.mjs and builds.json (scratch `today/`):
  `tests 32, pass 27, fail 5`, exactly the five new cases ("expected a refusal, got 0" for 1, 1, 2b, 3; 2a got U2's
  message instead of the row's). Next: floor gate.
- Floor gate, scratch copy: items 1 and 3 in; old 30 cases pass; three new cases appended (scratch `floor-new.txt`).
  Scratch `tests 33, pass 33, fail 0`; against today's floor-gate.mjs: `tests 33, pass 30, fail 3` (the three new).
- Landing tools: `mb-lander.test.mjs` written; scratch `tests 5, pass 5, fail 0`.
- Live files replaced one at a time, each after its tests passed (builds.json first, as today's hooks ignore the new
  field: today's unit gate with the new list `tests 27, pass 27`); old copies in `g0-repair-old/` (builds.json,
  unit-gate.mjs and .test, floor-gate.mjs and .test, mb-lander.mjs). The test files only gain lines at their end
  (`diff`: unit-gate.test `425a426,520`, floor-gate.test `289a290,339`, no line removed).

### Item 1. The list of builds can never release a held session

- Cause: `buildsList()` (both gates) returned `[]` on a read or parse error and skipped an entry missing a field;
  "no entry" meant "no one held", and the floor gate built the Rust top's set of foreign prefixes from that list (F1,
  F2, F6, F9). A missing `handback` also fell back silently to the Rust hand-back folder.
- Change: `listFault()` + `buildsList()`, the same in both gates. Usable only if read, parsed, `builds` a non-empty
  array, each entry an object with name, state, prefix, rows, word, handback, `code` (new, item 2b), a string
  `project`, and skills/overrides/skills_dir strings when present. A usable list is copied to
  `.claude/logs/builds-last-good.json`. An unusable one: the held sessions are those of the last usable list (none
  kept: every session), plus the Rust top; the unit gate refuses their Agent starts (`unit gate (list):
  .claude/hooks/builds.json cannot be used: <fault>. ...`), the floor gate blocks their stops (`floor (list): ...`,
  the same 8-in-a-row count). Writes and shell calls pass on this ground so the list can be repaired. Live: the live
  `builds-last-good.json` exists and equals `builds.json` (`cmp`).
- Tests: unit-gate.test `repair 1` (two cases: eight kinds of fault, each refused for a first-page session and the
  Rust top, naming the fault; another session, a Write and a git status pass; with no usable list seen every session
  is refused; a model session is held by the last usable list and passes once the list is repaired); floor-gate.test
  `repair 1` (two cases: six kinds of fault for the model and first-page coordinators, with and without a ready unit;
  the Rust top no longer blocked by fp-F0 but by the fault; another session passes; with no usable list every session
  is blocked and the ninth stop in a row passes). All fail on today's files ("expected a refusal, got 0"; floor: no
  block), pass on the new ones.

### Item 2. A held session of the model build starts only planned units

- Cause: (a) `builderOf` knew only `<kind>: <word> <unit>`; without the word no row check ran (F3, REVIEW-U3). (b) U2
  refused only the Rust workspace and the copies folder, hardcoded for every build (REVIEW-U4).
- Change: (a) for a session held by an entry, failing the word form, a whole word beginning with the entry's prefix
  makes the start that unit's builder unless its kind is a reading kind (locate, extract, read, collect, run, analyse,
  refute: a reviewer of a unit, as the skills table's refute case needs, stays a reader); a building start (any other
  kind, or none) naming a unit with no row is refused. The row, kind, model, needs, copy, limit and one-helper checks,
  and U3 (`unitOfAgent` uses the same function), apply. (b) builds.json gets `code` per entry: first-page
  `["docs/program/monitor/round9/rust", "{copies}"]` (today's U2 exactly), model `["{project}", "{copies}", <the
  model root, relative>]`. `codePlaces()` makes them folders (absolute in any spelling; a relative one also as
  written, either slash); U2 refuses a start that is not a unit, not of a reading kind, and names one. The Rust top
  keeps the hardcoded pair.
- Tests: unit-gate.test `repair 2a` (no-word forms refused by row, needs, kind, no kind word, no row; the right
  no-word start passes and a second start in the word form is then refused as pending; a running no-word helper is a
  twin; a reviewer naming the unit passes) and `repair 2b` (the clone in both slashes, the copies, the model root
  relative in both slashes and absolute: refused; a notes path and a look-alike folder pass; a read start naming the
  clone and the model root passes; the first-page places refused as before). On today's file 2a got U2's message
  instead of the row's and 2b "expected a refusal, got 0".

### Item 3. One name, one unit

- Cause: unit names compared as written: the twin check `x.unit === unit`, the pending-allow check, landings and needs
  (unit gate); landings, starts in the log, holds and needs (floor gate). Windows finds the row file in any case, so
  `mb-gmodel` passed beside a running `mb-GMODEL` (F4, REVIEW-U5).
- Change: `unitKey(u)` = trimmed, lower case; every comparison above goes through it (the floor's `unitOfDesc`, rows'
  prefixes and the skills table already compared lower case). Same code for every build; all old cases pass.
- Tests: unit-gate.test `repair 3` (twin, pending start, a need landed under another case, the Rust top's relay vs
  RELAY); floor-gate.test `repair 3` (start in the log, landing, Hold, the Rust top). Both fail on today's files.

### Item 4. The landing check has a test

- Cause: `mb-lander.mjs` had no test file; `check` returning 0 always went uncaught (review L3a).
- Change: `research-tree/build/model-build/tools/mb-lander.test.mjs` (five cases: all pass; a failing test alone,
  first or last fails the check and every test still runs; a refused row test fails before any docker call; a dead
  engine is exit 75 with no test run; no trailer or no tests fails). The stand-in is a `docker` script first on PATH.
  One change to mb-lander.mjs: `docker info` now runs through `bash -c`, as the row tests already do
  (`spawnSync('docker')` on Windows finds only an .exe, so no script stand-in could answer it). On this PC the direct
  and the bash form both print `29.9.2`.
- Mutations, each on a copy: `return ok ? 0 : 1` -> `return 0`: `tests 5, pass 4, fail 1` (the failing-test case);
  `if (r.status !== 0) ok = false` -> `ok = r.status === 0`: `tests 5, pass 4, fail 1`. Today's mb-lander.mjs with
  the new test: `tests 5, pass 3, fail 2` (its probe reaches the real engine, not the stand-in).

## The reviewer's scratch cases, again, against copies of the live hooks (`cmp` equal)

    unit-gate.test + rv-unit.txt, --test-name-pattern=REVIEW: tests 9, pass 8, fail 1
    ✔ REVIEW-U1 builds.json unreadable: a first-page builder on the wrong model is still refused
    ✔ REVIEW-U2 builds.json first-page entry without "word": ... still refused
    ✔ REVIEW-U3 model build: "build: mb-GMODEL" (no word Model) whose needs have not landed ... is refused
    ✔ REVIEW-U4 model build: an unplanned writer "general: train the graph model" naming the model root and the clone is refused
    ✔ REVIEW-U5 model build: a second helper for mb-GMODEL named in another case is refused
    ✔ REVIEW-U7, U8, U9 (controls, as before)
    ✖ REVIEW-U6 a held builder's docker run with the network on (F5: for the end of the build, not repaired)

    floor-gate.test + rv-floor.txt, --test-name-pattern=REVIEW: tests 5, pass 1, fail 4
    ✖ REVIEW-F1, F2, F3: the stop IS blocked, but these cases also assert the ready unit's name in the reason; the
      reason now names the list's fault instead (with no usable list the held entry, and so its units, is unknown).
    ✖ REVIEW-F5 (F7: for the end of the build, not repaired)
    ✔ REVIEW-F4 (control)
    The same F1-F3 asserting only the block (scratch rv-floor-blockonly.txt): tests 3, pass 3, fail 0
    F1 reason: floor (list): .claude/hooks/builds.json cannot be used: it is not JSON (Expected property name or '}' in JSON at position 2 (line 1 column 3)). A held session does not stop until it is repaired. Block 1 of 8 in a row.
    F2 reason: floor (list): .claude/hooks/builds.json cannot be used: it cannot be read (ENOENT: no such file or directory, open '...\builds.json'). A held session does not stop until it is repaired. Block 1 of 8 in a row.
    F3 reason: floor (list): .claude/hooks/builds.json cannot be used: entry 2 (model) lacks word. A held session does not stop until it is repaired. Block 1 of 8 in a row.

## Final counts, live files, as printed

    .claude/hooks/unit-gate.test.mjs        tests 32, pass 32, fail 0, skipped 0
    .claude/hooks/floor-gate.test.mjs       tests 33, pass 33, fail 0, skipped 0
    .claude/hooks/hypothesis-gate.test.mjs  tests 25, pass 25, fail 0, skipped 0
    research-tree/build/model-build/tools/mb-lander.test.mjs  tests 5, pass 5, fail 0, skipped 0
    research-tree/build/model-build/tools/mb-rules.test.mjs   tests 10, pass 10, fail 0, skipped 0

## Left open (not touched)

- What the model top now meets: a building start naming an mb- word with no row is refused (as this repair's own
  start would be: mb-G0 has no row), so a repair of the build needs a row (or an on_finding row) to start: the
  owner's "only planned units". A description naming no unit and a prompt naming no code place still passes U2; that
  is the rule as briefed (a text check cannot see a hidden path).
- The model root's other form, an absolute `<drive>:/research-runs/<model root name>`, is not in the model entry's
  `code` (the brief names the clone, the copies and the model root); one more value if wanted.
- With no usable list ever seen on a machine (a fresh clone), every session's starts are refused and stops blocked
  until the list is fixed: loud by design, but wide.
- The review's rest list (F5, F7, F8 and the others) is unchanged; the Rust ports of the hooks are not changed.
DONE
