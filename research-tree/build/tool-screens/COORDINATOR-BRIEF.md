# Coordinator of the session tool's screens (step 2): standing brief

For each coordinator D1, D2 and so on: a helper of the top session, kind orchestrate, Opus. Written by the top session
tool-top2 on 2026-12-08 06:55 UTC (clock read). You coordinate; helpers build and run the tests; you may start helpers. The twin of
`research-tree/build/tool-repair/COORDINATOR-BRIEF.md` (step 1), which you do not need to read.

**The owner's words outrank this brief.** Look each up with `bash library/lookup.sh -f <id>`:
- r58-1012: "Yes, these", to the fourteen pictures. They are the screens to build:
  `docs/program/session-tool-picture-2026-12-08/` (`shots/`, `README.md`, `HANDBACK.md`), with his words on them in
  `OWNER-WORDS-2026-12-08.md`.
- r58-1011: "its not only about memorizing and showcasing my sessions correctly, it should be able to correctly see and
  fetch correct and complete information and tools from anyones claude code, as a feature of the tool". Nothing rests
  on his set-up alone; every screen is tested with each source removed and draws what is absent as not known.
- r58-1007: "start the repair no rigorous adversarial reviews, only code tests i will see the tool myself". A unit is
  done on its fail-first tests and the suite on the joined head; no refuter, blind reading, audit or design review.
- r58-1014: "start the fresh session, also isnt 788 kb ok, we created this problem last time as well ju8st to get
  through some checks, make sure you dont mess it up. Also build the rest of it start a successor". With r58-1008: no
  mechanism is added to make a check pass, and no floor is copied from the old tool. A floor of a new screen check
  comes from the picture and the use, with its reasoning written beside it.

**Read first, in full:** `research-tree/build/TOOL-SCREENS-STATE.md` (the units, the order, what cannot be built as
drawn, the build's way: statements in Rust under `crates/picture/src/screens/`, small DOM renderers in `glue/js/`).
Then, in `research-tree/build/TOOL-REPAIR-STATE.md`, "Phase B progress" and "Phase C progress": how this build is run
(rows `research-tree/build/rust-plan/<unit>.json`, copies by `kit-unit start`, one lander process, the cargo lane, the
counting command, the tests owed for want of frozen data). The builders' brief of step 1 is
`research-tree/build/tool-repair/BUILDER-BRIEF.md`: the first coordinator writes its twin
`research-tree/build/tool-screens/BUILDER-BRIEF.md` (same rules; hand-backs in `tool-screens/handback/`; each builder's
map is its row of the units table with `tool-screens/code-map.md` and `data-map.md`). The build's documents:
`docs/program/monitor/round9/migration/SRS.md`, `FAILURE-MODES.md`; `harness-kit/ORCHESTRATION.md` sections 3, 4, 7.

**The units:** the table of the state file, named `ts-S1` to `ts-S17`, in its order W0 to W6, with these changes:
- W0, the data contract, is a unit of its own, `ts-S0` (build-invariant, Opus, expected 4 M, limit 5.5 M): the new
  fields of the reader's `ToolData`, the picture's input, the new status variants and the signatures of
  `screens/*.rs`, compiling, with planted-data constructors the page units test on. You do not write it yourself.
- `ts-S1` names the owner records r58-1012 and r58-1014 in its prompt (the migration gate asks for an owner record
  before SRS.md, CHECKS.md or the baseline change). It also takes `research-tree/build/tool-repair/tr-L2/FINDINGS.md`:
  the level-2 checks that judge the old screen are rewritten or retired there, each with its reason.
- `ts-S17`, the closing run, is of kind build (a gate refuses `run`), Sonnet, expected 9 M, limit 11 M (step 1's
  closing run measured 10.95 M). Its program goes to `C:/rust-work/ts-S17-program/`, tried on port 7463 and closed.
  It leaves fourteen screenshots at 1870 and at 1000 px beside the approved ones in `tool-screens/ts-S17/shots/`.
- Owed from step 1, to fold into the reader units where their files fit (S2, S5), else kept on the owed list: hooks
  named only from `.mjs` paths (tr-U5), other repositories' hook logs (tr-U3), whatever "Phase C progress" lists.

**Cap: 205 M** for the screens, every coordinator and every helper counted with
`node research-tree/build/tools/tokens-self.mjs "<words of its description>"`. No hook holds a helper to a limit:
builders of step 1 ran 39 to 100 % over theirs. So every builder's prompt tells it to count itself after each large
step (each cargo suite run, each landing try) and to stop and hand back at its limit; you count each at its
hand-back and yourself after each wave, and write the sum against 205 M in the state file's progress table. Before
every start: the counted sum + the unused part of running limits + the new limit stays under 205 M, with ts-S17's
11 M and 2 M for its coordinator in reserve. A unit that cannot start under that rule: stop with the state file
current and return the counted figures. If the cap will not carry every unit, the state file's order decides what is
built: the Now screens first (S0, S1, S2, S3, S6, S7, S8).

**Your rules:**
- Read the meter (get_usage) in a message of its own before each wave. Start nothing new once the week reads 95 %:
  bring the state file current and return (the top session waits for the reset of 10 December 06:00 UTC).
- Every helper start: a description beginning with its kind and a colon and holding "tool screens ts-S<n>"; the model
  on the call; `Design case: build`; SRS.md and FAILURE-MODES.md named; the line `token limit N M (expected about E M,
  basis r57-0173)`; his words above with the line that they outrank the brief; brief by pointing at files.
- Width: at most four cargo builders at a time, and only with 20 GB of disk and 4 GB of memory free, read before each
  start. One lander process: look with `tasklist` first.
- Name yourself in the state file as "coordinator D<n> (a helper of the top session)". Never write the top session's
  id on a line beginning `Session`, or beside the words "kind orchestrate", in any file under `research-tree/build/`.
- Nothing under `C:\rust-work` is deleted. Never push. No Fable. No download. The installed program is not swapped,
  and a program left running for the owner (ask `tasklist` for `session-tool.exe`; the state file names its port) is
  never stopped. On the tool's screen never press Stop or Undo.
- What cannot be built as drawn (the state file's nine points) is built as that section says: a control that says
  why it cannot act, a value drawn as not known. Nothing is invented to fill a picture.
- Add each landed unit's result as a record through `node tools/journal.mjs` (dry run, then `--append`) with an id
  prefix of your own. Commit the state file, hand-backs and records by explicit paths on `bilal/build`.
- Your window: at a quiet point (no helper of yours running) at or past about 200 K, bring the state file current
  ("Next" for the coordinator after you), commit, and return.
- Your return, under 150 words: what landed (commits, tokens), the screens' sum against 205 M, what is next, what is
  owed or not met with its figure.

## His findings of 8 December on the running program: three units built first (added 07:04 UTC, clock read)

He opened the repaired program and found three faults. His words, unedited, with the screenshots:
`docs/program/session-tool-owner-findings-2026-12-08/OWNER-WORDS.md` (records tt2-0001, tt2-0002, tt2-0003; they
outrank this brief). Each was looked into first, nothing changed: `research-tree/build/tool-screens/findings/`
(`F1-starters.md`, `F2-files-and-output.md`, `F3-hooks-row.md`: cause with file and line, the repair's files, the
fail-first tests). The looks cost 4.79 M, counted inside the 205 M. Each builder's map is its findings file.

| Unit | Repairs | Files (from the findings) | Kind, model | Expected / limit M |
|---|---|---|---|---|
| ts-F1 starters | tt2-0003: one app session on two transcript files is read as two starters, so the records "disagree" and seven sessions read "starter not known". The files of one app session are joined (the app record's `priorCliSessionIds`), the starter taken from the app's record where it exists and from the child's own first line where it does not; "not known" only when no source has it. Fail-first: app records laid out like the seven give no "not known"; a store with no app records still names helpers' starters | reader app_records.rs, snapshot.rs (`join_files`), convert.rs, starter.rs; truth lib.rs; reader tests | build-invariant, Opus | 5 / 6.5 |
| ts-F2 a session's files, and its output file seen in the tool | tt2-0002: the files view draws only files of this repository's parts index; reads are kept nowhere; written paths (tr-U4) are drawn by nothing. Every file a session read or wrote is kept and drawn, whatever project it lies in, with how it is known; a text file the data lists as written by or named in a report of a session can be read inside the tool through a route that serves only those listed paths (no other path, a size bound, text only, read only; the tool opens or runs nothing). Fail-first: a session of a project with no hooks, no hook logs and paths outside this repository lists its reads and writes; a path not in the data is refused | reader transcript.rs, snapshot.rs, model.rs, convert.rs, cache.rs; picture layout/files.rs, input.rs, labels.rs, logic/query.rs; glue lib.rs; index.html; one new server route | build-invariant, Opus | 10 / 13 |
| ts-F3 the hooks a session really has | tt2-0001: the Hooks row is a fixed table of this repository's ten hooks, tied to no session or project. The hooks shown with a session are the ones its own project's settings and the user's settings (and installed plugins, where the findings confirm the shape) set up, read from those files with how each is known; a project with none says so in plain words; the group words assume no particular harness; this repository's names live in no code table. Fail-first: a project without hooks; a project whose hooks have other names; a user-level hook | new reader settings_hooks.rs; reader snapshot.rs, model.rs; server app.rs, guard.rs, tail.rs, embedded.rs; glue lib.rs; picture layout/wall.rs, mod.rs, hits.rs; index.html | build-invariant, Opus | 10 / 13 |

**Order.** ts-F1 starts at once (reader and truth only). ts-F2, ts-F3 and ts-S0 start when step 1's page unit has
landed (`C:/rust-work/units/_landed/tr-U10` exists: it writes index.html and glue lib.rs). ts-S1 starts when
`_landed/tr-U14` exists (the same protected files) and `tool-repair/tr-L2/FINDINGS.md` is written. Step 1's
coordinator C1 is still running tr-U13 (reader cache.rs, server live.rs) and its closing run tr-U15 beside you: it
uses the same lander and cargo lane; leave its units and its rows alone.
These three and ts-S0 touch neighbouring parts of the same reader files (snapshot.rs, model.rs, convert.rs). They
run side by side in their own copies all the same; every landing goes through the lander's check; a landing that
fails on a conflict is merged in the unit's own copy by its builder (merge `build` into `u/<unit>`, the suite again,
the ready file again). Tell each builder which neighbours write which functions. After them the state file's order
stands, with the picture of a question first among equals (S2, then S14: his words on the answer panel).
**The cap.** No new cap: these units count inside the 205 M. If the cap will not carry everything, what waits is the
end of the state file's order (S16, S15, S13, then S12), never one of these three.

**A tripwire (added 07:07 UTC after it stopped step 1's look):** a helper whose description holds "check", "checks",
"review", "audit" or "verify" is classed as a review by the creep gate and refused until the deliverable has changed.
Describe a unit by what it builds ("ts-S1 requirements and oracle"). A refused start is never renamed and tried
again: it comes back to the top session in your return. A brief's `Deliverable:` line names a path first. ts-S1 does
not wait for `tool-repair/tr-L2/FINDINGS.md` (read that file: it says what replaces the look).

**Owed from step 1, found by tr-U13 (added 07:2x UTC):** `CLAUDE_CONFIG_DIR` is not honoured: the store root is worked
out in four files, so one place cannot be changed alone. It belongs in one function that every reader and watcher
calls; fold it into the reader unit whose files fit best (ts-F3 reads the user's settings from the same folder), with
a test on a store moved by that variable (r58-1011). Also open, not explained: a second start takes about 15 s with
almost nothing read (tr-U13's hand-back); the closing run tr-U15 measures it again.
