# mb-G0 review (refute, Opus, one review)

Brief: research-tree/build/briefs/MODEL-BUILD-G0-REVIEW.md. Old files: research-tree/build/model-build/g0-old/.
Scratch copies only; no live file changed. Findings written as found.

## Findings

Set-up: scratch tree `<scratch>/m/.claude/hooks` holds copies of the three new hooks, their test files, builds.json,
hook-under-test.mjs, count-gate.mjs and tools/check-got.mjs, check-hypothesis.mjs. `t.sh <tree> <name>` runs
`node --test <name>.test.mjs` there and prints the counts and failing cases.

### F0. Baseline: the new test files on scratch copies of the new hooks

    $ sh t.sh m hypothesis-gate   -> tests 25, pass 24, skipped 1 (the "in this checkout" case skips outside the repo)
    $ sh t.sh m unit-gate         -> tests 27, pass 27, fail 0
    $ sh t.sh m floor-gate        -> tests 30, pass 30, fail 0

### F1 (breaking). builds.json missing: the first-page build's sessions are no longer held (item 4)

The old test files (g0-old/*.test.mjs) do not copy builds.json into their fixture, so running them unchanged against
the new hooks is exactly the "builds.json missing" case:

    $ cp g0-old/*.test.mjs o/.claude/hooks/  (tree o = new hooks, old tests)
    $ sh t.sh o unit-gate
    tests 20, pass 15, fail 5
    ✖ first page: a second helper for one unit is refused, also when the first runs under another named session
    ✖ first page: a unit whose needs have not landed is refused; once landed it passes
    ✖ first page: a wrong model is refused, build raised to build-invariant on Opus is refused, the row's kind and model pass
    ✖ first page: an old Rust row is never this build's; the Rust top and another session are as before
    ✖ first page: every named session is held; without FIRST-PAGE-BUILD-STATE.md it passes untouched
    $ sh t.sh o floor-gate
    tests 27, pass 23, fail 4
    ✖ first page: a start logged by an earlier named session counts, another session's does not; a Hold in its state file holds
    ✖ first page: the Rust top never sees the fp- rows; its own ready row still blocks it
    ✖ first page: the last named session cannot stop while an fp- unit is ready and a slot free; with none ready it passes
    ✖ scope: another session passes        (only its "log is empty" line: the missing list is logged for every session)

Cause (unit-gate.mjs `buildsList()`, same in floor-gate.mjs): a read or parse error returns `[]`, "no entry holds
anyone", and `if (!isTop && !FP) process.exit(0)`. Before mb-G0 the first-page build was held by a hardcoded state
file and did not depend on any list file. So one deleted, half-written or mis-edited builds.json lets every
first-page and model-build session start unplanned builders, second helpers, units whose needs have not landed, and
stop with ready units: fail-open, where the skills table (same unit, same author) fails closed. No new test covers
the missing or unreadable list. This also means the invariant "the first-page build's sessions are judged exactly as
before" now rests on a file that did not exist before.

### Review cases run (unit gate)

Tree r = new hooks + new test file with nine cases appended (`<scratch>/rv-unit.txt`); each asserts what the rule
demands, so a failing case is a way past. They reuse the file's own fixtures (fpFixture, mbFixture, gPrompt, helper).

    $ node --test --test-name-pattern=REVIEW unit-gate.test.mjs
    pass 3, fail 6
    ✖ REVIEW-U1 builds.json unreadable: a first-page builder on the wrong model is still refused      -> expected a refusal, got 0
    ✖ REVIEW-U2 builds.json first-page entry without "word": a first-page builder on the wrong model is still refused -> got 0
    ✖ REVIEW-U3 model build: "build: mb-GMODEL" (no word Model) whose needs have not landed, prompt in the main checkout, is refused -> got 0
    ✖ REVIEW-U4 model build: an unplanned writer "general: train the graph model" naming the model root and the clone is refused -> got 0
    ✖ REVIEW-U5 model build: a second helper for mb-GMODEL named in another case is refused -> got 0
    ✖ REVIEW-U6 model build: a held builder runs a test container with the network on: refused -> got 0
    ✔ REVIEW-U7 a "build: Model mb-DATA" start with no model given is refused (row says sonnet)
    ✔ REVIEW-U8 control: the same start on sonnet passes
    ✔ REVIEW-U9 skills named only in "Do not read ..." still pass (a cannot-see, as expected of a text check)

### F2 (breaking). An entry with a missing field drops that build silently (item 4)

REVIEW-U1 and U2 above: an unreadable builds.json, or the first-page entry without "word", and a first-page builder on
the wrong model passes (exit 0). `buildsList()` skips an entry that lacks state, prefix, rows or word with a log line
only. Same code in floor-gate.mjs (shown for the floor gate in F7). The other builds do not stay held.

### F3 (breaking). A held model-build session can start an unplanned writer (owner's words: "can start only planned units")

REVIEW-U3: description `build: mb-GMODEL` (kind build, unit named, but without the word `Model`), prompt naming the
overrides file and the build kind's skills, deliverable in the main checkout, needs not landed: passes. The skills
check runs (it finds the unit by prefix) but `builderOf` needs `<kind>: Model <unit>`, so there is no row, kind,
model, needs, copy, limit or second-helper check. REVIEW-U4: `general: train the graph model` naming the model root
and the clone: passes. Cause: for a start that is not a builder, U2 refuses only a prompt naming RUST_WS or the
copies folder (`hit` in startGate, unit-gate.mjs ~line 418). For the first-page build those are where its code is
written; for the model build its code is written under the clone, the model root and the main checkout, none of
which U2 knows. The entry has no field for "the build's folders", so the model build gets the Rust build's U2.

### F4 (breaking). A second helper for one unit, by changing the case of the unit name

REVIEW-U5: a helper `build-invariant: Model mb-GMODEL` runs; a start `build-invariant: Model mb-gmodel` passes. The
builder regex is case-insensitive, the row file is found on Windows' case-insensitive disk, needs and prompt checks
pass, and the twin test is `x.unit === unit` (case-sensitive). The same code path existed before mb-G0 for the Rust
and first-page builds (not new; not run against the old hook here).

### F5 (rest, read as a gap against the brief's list). A held builder's own docker run with the network on is not gated

REVIEW-U6: a Bash call `docker run --rm --network host d2-embed-gpu:3 ...` by a helper of an mb- builder: passes. No
hook checks docker network flags (`grep -l -i -E "network[ =]none|--network" .claude/hooks/*.mjs` (non-test) prints
nothing). The landing check (mb-rules.mjs) holds landings only; mb-G0 was not asked to gate a builder's own runs.

### Review cases run (floor gate)

Tree r, floor-gate.test.mjs with five cases appended (`<scratch>/rv-floor.txt`), using its mbFix, mbRow, fpRow,
helper, stop, blocked:

    $ node --test --test-name-pattern=REVIEW floor-gate.test.mjs
    pass 1, fail 4
    ✖ REVIEW-F1 builds.json unreadable: the model build's last session still cannot stop with mb-DATA ready     -> expected a block
    ✖ REVIEW-F2 builds.json missing: the first-page coordinator still cannot stop with fp-F0 ready             -> expected a block
    ✖ REVIEW-F3 model entry without "word": the model build's last session still cannot stop with mb-DATA ready -> expected a block
    ✖ REVIEW-F5 a helper described "read: Model mb-DATA" does not make mb-DATA count as running                -> expected a block
    ✔ REVIEW-F4 a running helper "build: Model mb-data" (other case) counts as running

### F6 (breaking, same cause as F1/F2). The floor gate lets the held sessions stop when builds.json is missing, unreadable or an entry lacks a field

REVIEW-F1, F2, F3: with a unit ready and a slot free, the stop passes. F2 is the first-page coordinator, which before
mb-G0 was held by a hardcoded path and could not be released this way.

### F7 (rest). The floor gate counts any helper whose description has "<kind>: Model ... <unit>" as running that unit

REVIEW-F5: a helper `read: Model mb-DATA` makes the ready mb-DATA count as running, so the session may stop.
`unitOfDesc` takes any kind and any word after `Model`. The unit gate refuses that exact start (the row's kind
differs), so it is reachable only through a description the unit gate admits that also carries a second unit's name
(e.g. `build: Model mb-FIX after mb-DATA`, where the unit gate reads mb-FIX and the floor gate takes the first row in
its own order); not run. Inherited from the Rust version of the rule.

### Review case run (hypothesis gate)

Tree r, hypothesis-gate.test.mjs with one case appended (`<scratch>/rv-hyp.txt`): data pass only, no card or spec
pass, so every step should get exit 2.

    $ node --test --test-name-pattern=REVIEW hypothesis-gate.test.mjs
    H1 cd into build of a unit copy, relative model2: 0
    H2 dot-dot in a Write path: 0
    H3 shell variable for the prefix: 0
    H4 runpod python SDK: 0
    H5 control: plain absolute write in the clone: 2
    H6 control: PowerShell write in a unit copy: 2
    (same six results with g0-old/hypothesis-gate.mjs in tree ho)

### F8 (breaking by the brief's class, inherited, no effect today). Writes under the model root past the pass check

H1 (`cd <unit copy>/research-tree/build && python model2/train.py`), H2 (a `..` in a Write path) and H3 (a shell
variable) reach the model root without both passes; H4 reaches a rented machine through the runpod Python package.
ROOTS_RE needs the literal `research-tree/build/model2` (or `/research-runs/model2`) in the text; RENTED_RE needs
`ssh `, `scp `, `rsync ` or `runpodctl`. The old hook gives the same results, so mb-G0 did not make this; it did not
close it either, though the model root now also lives in a clone and in unit copies, where the builders `cd` as a
matter of course. Today both passes are valid (G0-NOTES; the in-repo test case), so the gate is open and these
bypasses change nothing until a pass goes stale (an edit of either document). Then a builder working with relative
paths in its copy is not held.

## Item 1: one broken statement per invariant

`<scratch>/mut.mjs <id>` copies tree m, replaces exactly one statement (it refuses when the text occurs other than
once), runs the hook's own test file on the copy, prints the counts and the failing cases, and deletes the copy.

| id | invariant | statement changed | result |
|---|---|---|---|
| I1a | G0: model root closed with one pass | OPENS `model2: [CARD_DESIGN, BUILD_SPEC]` -> `[CARD_DESIGN]` | caught: 3 fail of 25 |
| I1b | G0: a rented machine closed with one pass | OPENS `rented` -> `[CARD_DESIGN]` | caught: 1 fail |
| I1f | G0: a rented machine closed without passes | OPENS `rented` -> `[]` | caught: 2 fail |
| I1c | G0: closed with a stale hash | fileFault hash test -> `if (false)` | caught: 2 fail |
| I1d | G0: closed with a ruling not the owner's | fileFault ruling test -> `if (false)` | caught: 2 fail |
| I1e | G0: opens with both (nothing more needed) | model2 also needs `{ kind: 'DATA' }` | caught: 1 fail (only the stale-hash case, which alone has no data pass) |
| I3a | G0: a session on no state file passes the unit gate as before | `if (ss.some(...))` -> `if (true)` | caught: 12 fail of 27 |
| I3b | G0: ... and the floor gate | match on last line -> `if (ss.length > 0)` | caught: 2 fail of 30 |
| B1 | G0 (What to build B): floor holds the last Session line | `ss[ss.length - 1]` -> `ss[0]` | caught: 5 fail |
| B2 | G0 (B): no second helper across the named sessions | `if (FP) for (... otherSessionDirs` -> `if (false)` | caught: 1 fail (a first-page case; no model-build case covers it, same code) |
| I4a | G0: refused without the overrides file | `if (!namesRel(ov)) missing.push(ov);` -> `;` | caught: 2 fail |
| I4b | G0: refused without a unit skill | by_unit of the kind ignored | caught: 1 fail |
| I4c | G0: reviewer needs the builder's unit skills | refute's loop over cases -> `of []` | caught: 1 fail |
| I4d | G0: the skills check at all | `if (FP && B.skills)` -> `if (false)` | caught: 5 fail |
| L2a | LAND: tests run with the network off | mb-rules: drop `net[0] !== 'none'` | caught: 1 fail of 10 (network host) |
| L2b | LAND: same | mb-rules: no network option allowed | caught: 1 fail (no network option) |
| L3a | LAND: a failing unit leaves the line's head unchanged | mb-lander check `return ok ? 0 : 1` -> `return 0` | **not caught: mb-lander.mjs has no test file** (tools folder: mb-lander.mjs, mb-rules.mjs, mb-rules.test.mjs) |
| I2 | G0: no existing case edited or removed | process invariant, checked by diff below (item 3) | one case edited, as G0-NOTES says |
| L1, L4 | LAND: other kit.json unchanged; lines local only | process facts, no code to break | L4 checked: `git -C C:/model-build/repo remote -v` prints nothing; `git branch -a --list '*mb/*'` in the main checkout prints nothing; the clone has mb/land, mb/u/dry-fail, mb/u/dry-pass, mb/u/mb-ENV |

Counted: 17 code invariants or rule statements broken; 16 caught by a test, 1 not (L3a). L3 rests on kit-unit's undo
and the one dry landing recorded in LANDING-NOTES.md; a change to mb-lander's exit code is not held by any test.

## Item 3: the other builds, and the one edited case

    $ diff g0-old/<f>.test.mjs .claude/hooks/<f>.test.mjs   (lines removed: floor 0, unit 0, hypothesis 1 = the import line)
    floor-gate.test: 33a34 (fixture copies builds.json), 239a241,288 (new cases)
    unit-gate.test:  37a38 (fixture copies builds.json), 320a322,424 (new cases)
    hypothesis-gate.test: 7c7 (import existsSync), 167a168,171 (the edited case), 251a256,326 (new cases)

The edited case "steps under data2 need the data pass; model2 and rented machines need both": four lines inserted after
`pass(root, 'MODEL-HYPOTHESIS-1.md', ...)`: model2 stays closed (exit 2) with the DATA and MODEL passes, then
`passBoth(root)`, after which the case's old last two lines (model2 write 0, rsync 0) run unchanged. That is exactly
the rule r58-0071 replaces ("opens only on your pass of the card plan and the specification") and nothing more; its
earlier lines (data2 needs the data pass; model2, ssh and runpodctl closed with the data pass only) are untouched. Not
asserted any more: that a rented machine stays closed with DATA+MODEL (only the model2 write is asserted); the new
case "stay closed without both passes" covers the rented step with one pass.

Rust move and first-page sessions with builds.json present: judged as before. Evidence: the old test files run
against the new hooks fail only where their fixture lacks builds.json (F1) and the one replaced rule; with builds.json
copied in, every old case is in the new files unchanged and passes (F0). The only behaviour change for them is F1/F2/F6.

### F9 (breaking, same cause). Without builds.json the Rust top is blocked by the first-page build's rows

    REVIEW-F6 (floor-gate.test.mjs, tree r): Rust top session, one ready fp-F0 row in rust-plan/:
      with builds.json: stop passes (control);
      builds.json deleted: { decision: 'block', reason: 'floor (RUST-RUN.md section 4, U5): 1 unit ready with a free
      slot: fp-F0 (helpers running 0 of 20). Start them, or write "Hold ..." in RUST-TOP-STATE.md. Block 1 of 8 in a row.' }

FOREIGN (the prefixes the Rust top never sees) is built from the list; an empty list makes the fp- rows the Rust
top's. Before mb-G0 this was a hardcoded `fp-` and could not change. So a broken list both releases the build
sessions (F1, F6) and holds the Rust top to another build's units.

## The builders' notes, read last

G0-NOTES.md does not mention F1/F2/F6/F9 (a missing or broken list releases the builds), F3 (U2 knows only the Rust
folders and the copies), F4 (case of the unit name) or F8; its point 3 ("the root's pattern matches any path holding
the model root's relative path, so no code change was needed") holds for absolute paths only (H1-H3). It does say
the one edited case (agreed above) and that the Rust ports are unchanged. LANDING-NOTES.md says the network-off check
was not shown failing with the network on; mb-rules.test covers that rule (L2a, L2b caught) but mb-lander has no test.

## Summary

Breaking: F1/F2/F6/F9 (one cause: builds.json missing, unreadable or an entry missing a field releases the
first-page and model sessions in both gates and holds the Rust top to fp- rows; before mb-G0 the first-page build did
not depend on this file); F3 (a held model session can start an unplanned writer: U2 knows no model-build folder, and
`build: mb-X` without the word Model skips every row check); F4 (a second helper by the case of the unit name,
inherited); F8 (relative, `..` and variable paths reach the model root; the runpod package reaches a rented machine;
inherited; no effect while both passes are valid).

Invariants: 17 code statements broken, 16 caught by a test; not caught: mb-lander's exit code (no test file).

The rest (no repair now):
- F5: a builder's own `docker run --network host` is not gated by any hook (only landings are).
- F7: the floor gate counts a helper of any kind whose description has "Model ... <unit>" as running that unit.
- The second-helper check is skipped (logged) with no transcript_path or when its lock is not taken (inherited).
- The floor gate lets the stop through after 8 blocks in a row (inherited design).
- The skills check is a text match: "Do not read <overrides> ..." passes (REVIEW-U9); order "overrides first" is not checked.
- Test fixtures copy the live builds.json; its model entry's absolute project is the real clone unless the fixture
  rewrites it (mbFixture and mbFix do).
- mb-rules allows host mounts (a docker socket, any host folder), --cap-add and --pid host; a row test with the
  socket mounted could start a container with the network on (not run).
- mb-lander reads the row's tests from the main checkout at landing time; a builder's shell write to its own row
  (shell writes are not seen by U3) changes the tests its landing runs (not run).
- A state-file prose line beginning "Session <8 hex>" becomes a held session, the last one the floor's (inherited).
- The Rust ports of the three hooks are unchanged (said by the builder).

Scratch: tests and copies under the session scratchpad (`rv-unit.txt`, `rv-floor.txt`, `rv-hyp.txt`, `mut.mjs`,
trees m, o, r, ho). No live file changed.

DONE
