# Session tool repair, step 2 (the approved screens): state

Sizing done 2026-12-07 23:4x UTC (clock read 23:43 before writing) by the helper "orchestrate: tool screens sizing" (Opus).
Nothing is built, no code changed. Design case: build (fp1-0003).

**His words outrank this file.** `docs/program/session-tool-picture-2026-12-08/OWNER-WORDS-2026-12-08.md` ("Yes, these"
to the fourteen pictures; "its not only about memorizing and showcasing my sessions correctly, it should be able to
correctly see and fetch correct and complete information and tools from anyones claude code, as a feature of the tool")
and `research-tree/build/briefs/TOOL-REVIEW-2026-12-07.md` ("start the repair no rigorous adversarial reviews, only code
tests i will see the tool myself", r58-1007). A unit is done when its fail-first tests pass and the whole suite passes on
the joined head; no refuter, blind reading, review or audit of any kind.

Behind every line: the fourteen screenshots in `docs/program/session-tool-picture-2026-12-08/shots/` (looked at by this
helper, 01 to 11, 13 and 14; 12 is 14 without the older list), `TOOL-REPAIR-STATE.md` (step 1),
`tool-repair/phaseA-process.md` (P1 to P6), and two readings made for this sizing:
`tool-screens/code-map.md` (the picture crate, glue, index.html: files, views, keys, tests) and
`tool-screens/data-map.md` (every item on every screen with its source and what the reader has).

## The way the screens are built (derived, not a choice put to him)

- The pictures are text pages: headlines, quoted reports, lists, tables, inputs, dialogs; only 01, 02, 12 and 13 hold a
  tree with lines. Today everything inside `#pic` is an SVG drawn from the Wasm draw list; the head, side panel, answer
  sheet and jump box are DOM (code-map Q2).
- So: what each screen **says** is computed in Rust, in a new module `crates/picture/src/screens/` (one file per
  screen), as plain data where every statement carries how it is known (R-090; the `truth` types the crate already
  uses). The trees (01, 02, 12, 13) stay in the layout and draw list (`layout/boxes.rs`, `cards.rs`, `lines.rs`), where
  geometry, no-overlap and no-jump floors already hold. The text screens are drawn by small DOM renderers, one file each
  in `glue/js/`, from that data. Reasons: text wrapping, tables, inputs, focus and tab order are the browser's own
  (the outside review's keyboard findings were cards outside the tab order); the statements stay in typed Rust where
  "not known" cannot be passed off as a value; each screen becomes its own pair of files, so screen units do not share
  a writer.
- Tests follow the split: cargo tests of the picture crate on each screen's statements, from planted data and from the
  frozen fixture; node tests (`node --test`) of each DOM renderer from a screen's data (none exist today, code-map Q5).
- Expected values (FM-01): the picture session's `draw.mjs`, `measure.mjs` and `scan.mjs` are JavaScript run on real
  files at one reading (8 December 02:58:38 local); their `facts.json` (237 statements, each with how known) is the
  oracle for the statements on the frozen fixture of that reading. S1 freezes it under the protected checks.
- Types first (FM-06): before the first screen unit the coordinator writes the data contract: the new fields of the
  reader's `ToolData` (model.rs) and the picture's input (`layout/input.rs`), the new status variants, and the
  signatures of `screens/*.rs`. Page units then build and test on planted data, so they wait on files, not on the
  reader units; only the closing run needs everything.

## The units

Kinds and models by the tier routes. Lines are this helper's guesses from the code map, not from reading the code.
Tokens: the measured units of the same codebase (`phaseA-process.md` P3, basis r57-0173): Opus build-invariant about
17 K a changed line (fp-N5 11.5 M for 685, fp-N7 8.9 M for 531) and 29 K once (fp-N1 15.7 M for 550): 20 K a line used;
Sonnet build about 18 K a line (fp-N6 3.75 M for 213); a floor of about 3 M for small units (fp-N2, N4, N9); a closing
run 2.6 to 3.2 M (fp-F8d, F8e), here more for fourteen screens. Limit = expected x 1.3 (RUST-PHASE-A.md). M = million
tokens. Paths: R = crates/reader/src, P = crates/picture/src, G = glue, S = crates/server/src, M = migration.

| Unit | Builds | Files it writes | Fail-first tests | Kind, model | Lines | Expected / limit M |
|---|---|---|---|---|---|---|
| S1 requirements and oracle | the SRS and check changes his approve allows (list below); the fixture of the 8 Dec reading frozen; `screens-oracle.mjs` turning `facts.json` into expected statements per screen | M/SRS.md, M/CHECKS.md, M/checks/screens-oracle.mjs and screens.test.mjs (new), M/checks/first-page-oracle.mjs (new words), checks/protected.sha256, checks/oracle.sha256; the fixture under C:/rust-work/fixtures/ | the oracle run on today's build fails the new checks (no screen exists); the protected hash check passes after renewal | build-invariant, Opus | 250-350 | 6 / 8 |
| S2 what a session said | each report in full with its time, question and offered answers (`wrap_up` recap, ask, actions); a question card's options; the text of his messages (last word, reason); first message per session; a terminal user's task list (`TodoWrite`) as the plan when no app plan exists | R/transcript.rs, R/model.rs, R/convert.rs, R/asks.rs | a planted `wrap_up` with actions gives the report, ask and answers in ToolData; a planted TodoWrite gives plan steps; the U1 cache test still gives a fresh read's result byte for byte | build, Sonnet | 250-350 | 5.4 / 7 |
| S5 tokens, caps, refusals, commits, meter | tree token sums counted once per message id across files (the side chat's copied history counted once); a cap only where a record states one, quoted, else not known; refused calls from the transcript for anyone's hooks (the block's own words, `hookErrors`) and from hook logs where present (`why`, `found`), joined to the next allowed call of the same session; commits and test runs from shell calls and results; the last plan-meter reading any session made, with its time | R/transcript.rs, R/hooks.rs, R/model.rs, R/convert.rs, R/refusals.rs (new) | a forked file's copied messages add 0 tokens; a planted refusal and its retry give "passed N s later"; a hook block with no hook log still lists its words; no cap in the records gives not known | build-invariant, Opus | 350-450 | 8 / 10.5 |
| S3 state words and the seen record | the pictures' words: working, asks you, stopped with no report, reported, new report, finished, not known; continued by as a relation, not a word; a report is new until he marks it seen or later writes in the project; "Mark as seen" kept in a file the program owns (FM-23) | R/status.rs, R/model.rs, R/convert.rs, S/seen.rs (new), S/app.rs (route only) | each word from planted records; a report after his last message is new and stops being new after a mark; the fold holds no session that works, asks or stopped; status not known stays not known | build-invariant, Opus | 300-400 | 7 / 9 |
| S4 every session listed, find text | the 24-hour page cut lifted for a light list of every session of every project read (title, first and last record, starter, sessions under it, layers); the find text per session (title, first message cut, last report) kept in U1's cache | R/js.rs (`page_start`), R/convert.rs, R/model.rs, R/cache.rs, R/snapshot.rs | a session last active 6 days ago is listed with its last record; a second start parses only changed files and gives the same list; the cache test still passes | build-invariant, Opus | 250-350 | 6 / 8 |
| S6 the frame | the head (project, scope, Now, While you were away with its count, Refused calls, Tokens, Find, Hand over, Live from U8), the footer of marks, the sheet of keys (`?`), routing between screens with the screen and place in the address (R-093); `screens/mod.rs` with one empty module per screen and one Wasm export `screen(name, args)`; one empty served script per screen (as U6 made slots) | P/screens/mod.rs (new), P/layout/input.rs, G/src/lib.rs, G/src/statements.rs, G/js/screens.js and screens.test.mjs (new), the slot files, S/app.rs (served list), index.html (head, mount, boot) | node: each head button opens its screen and Esc returns with the place kept; cargo: every statement of an empty screen has its mark; the served page holds the slots | build-invariant, Opus | 450-600 | 10.5 / 13.5 |
| S7 Now: the tree on layers (01, 12, 13) | one box per session with its title (no code), state word, plan bar and current step; layers by `-`, `+` and the wheel on Now (1 of N to N of N); fold rows ("3 reports, 1 new", "3 earlier, continued by these", "2 finished sessions"); "Under it" on a closed box; drawing of the fold rule that exists without a drawer (boxes.rs:217) | P/layout/boxes.rs, P/layout/cards.rs, P/layout/mod.rs, P/logic/views.rs, P/logic/page.rs, P/tests/fp_now_layers.rs (new) | layer 1, 2, 3 on the fixture give the boxes of 12, 01 and 13; no code text in any box; 0 label overlaps and 0 px moves on refresh (R-006, R-041) at each layer; a fold never holds a working, asking or stopped session | build-invariant, Opus | 450-600 | 10.5 / 13.5 |
| S8 Now: the block above the tree, and the narrow list (01, 10) | the headline of what needs him (asks you first, then stopped with no report), its buttons, "No session is asking you a question", the away link with its count, the Older button, the layer control; at 1000 px and less the tree as an indented list carrying the same words and bars (10 lacks them, HANDBACK) | P/screens/now.rs, G/js/screen-now.js and its test | cargo: the fixture's headline equals facts.json's for 01; node: at 1000 px the list has every session of the tree in order, each with its word and bar | build, Sonnet | 300-400 | 6.3 / 8.2 |
| S9 one coordinator (02) | the tree of one coordinator with token bars against its cap, "continued by" dashed lines, the side panel: how the word is known, plan, last report, his last word, tokens of the tree against the cap | P/layout/boxes.rs, P/layout/cards.rs, P/layout/lines.rs, P/screens/tree.rs, G/js/screen-tree.js, tests | the fixture gives 02's boxes and panel statements; continued-by lines cross 0 boxes; a session with no cap shows not known | build-invariant, Opus | 300-400 | 7 / 9 |
| S10 one session (05) | its report and earlier reports, files it wrote, commit, checks, helpers by label with model, time and tokens, refused calls with what followed, tokens against its cap, its plan as left | P/screens/session.rs, G/js/screen-session.js, tests | the fixture gives 05's statements; "files made by commands are not tracked" is drawn as not known | build, Sonnet | 300-400 | 6.3 / 8.2 |
| S11 while you were away (04) and hand over (09) | the away stretch (two of his messages, or his last message to now), per tree newest first, each report quoted, refusals in the stretch, Mark all as seen; hand over as a checked list from the records with Copy as text and Save as a file, no model | P/screens/away.rs, P/screens/handover.rs, G/js/screen-away.js, G/js/screen-handover.js, tests | the fixture's stretch is Mon 19:28 to 02:52 with 5 entries; an unticked row is not in the copied text | build, Sonnet | 350-450 | 7.2 / 9.4 |
| S12 refused calls (06) and tokens (07) | refusals grouped by reason with the hook's own words, sessions and what each did next; tokens per tree and per session against caps, 24-hour total, the meter reading with its time | P/screens/refused.rs, P/screens/tokens.rs, G/js/screen-refused.js, G/js/screen-tokens.js, tests | 25 refusals in 4 groups on the fixture; 98.1 M of 110 M for the stopped coordinator's tree; no meter reading gives not known | build, Sonnet | 350-450 | 7.2 / 9.4 |
| S13 find (08) | loose find over title, first message and last report: exact, starts-with, one or two letters wrong, weights as `draw.mjs:501-523`; why each hit matched; the scope written; keys `/`, arrows, Enter, Esc; replaces the substring jump (`logic/jump.rs`) for sessions | P/logic/find.rs (new), P/screens/find.rs, G/js/screen-find.js, tests | "lost genetcs texts" on the fixture gives the five hits of 08 in that order; a query that matches nothing says so | build, Sonnet | 250-350 | 5.4 / 7 |
| S14 a question (03) and stop (11) | the question in its own words, the report before it, the answers it offers, the answer box with the states of U9 (saved, delivered, applied); the stop dialog naming what stops and what stays | P/screens/question.rs, P/screens/stop.rs, G/js/screen-question.js, G/js/screen-stop.js, tests | the fixture's 19:22 reading gives 03's question and two offered answers; the dialog names the helpers still running; no state is shown before it happened | build, Sonnet | 200-300 | 4.5 / 5.9 |
| S15 older sessions (14) and the keys | the older list under Now by the key O or the button (newest record first, sessions under each, the not-known count); `?` sheet of keys; `n` and `p` go to sessions that need him; boxes and list rows in the tab order | P/screens/older.rs, P/logic/page.rs (keys), G/js/screen-older.js, glue/js/glue.js (key wiring), tests | O shows the list and O again hides it; n from Now lands on the first session that asks or stopped; Tab reaches every box | build, Sonnet | 200-300 | 4.5 / 5.9 |
| S16 titles in place of codes in the other views | the code badge and code words removed from the One session, Its files, Hooks and group views and from the side panel and sheet texts; the code stays an internal key only | P/layout/group.rs, helpers.rs, files.rs, labels.rs, wall.rs, lines.rs (tips), index.html (sheet, where, failure sentence) | no drawn text and no page text holds a session code on the fixture (a scan of the draw list and the DOM) | build, Sonnet | 150-250 | 3.6 / 4.7 |
| S17 closing run | Wasm pair rebuilt once; B1 to B4; the page suite and the new screen checks on the joined head; fourteen screenshots at 1870 and 1000 px on the fixture beside the approved ones, for him | its own copy and a results file | the whole suite | run, Sonnet | none | 5 / 7 |

Sum: expected 110 M, limits 144 M. Not sized: a successor coordinator's reading at a hand-over (about 1 M each, inside
the coordinator's share).

## The order (one writer per file at a time)

Step 1's units that write the same files (from `TOOL-REPAIR-STATE.md`): U1, U3, U4, U5 the reader files; U3 `status.rs`;
U6, U3, U9 `S/app.rs`; U9 `cards.rs`; U7, U8, U9, U10 `index.html`; U10 `glue/src/lib.rs`; U11 the protected
requirement and check files; U12 the Wasm pair and `protected.sha256`. So step 2 starts when step 1 has landed U5, U9,
U10 and U11 (its waves 4 and 5).

- W0, the coordinator: the data contract (types and signatures, FM-06) in R/model.rs, P/layout/input.rs and the
  signatures of P/screens; after U5 and U10 have landed.
- W1: S1 (after U11 and his approve), S2 (after W0), S6 (after W0, U9, U10).
- W2: S5 (after S2), S7 (after S6), S12, S14 (after S6: their own files).
- W3: S3 (after S5; S/app.rs after U9), S8 (after S7), S10, S11 (after S6).
- W4: S4 (after S3), S9 (after S7), S13 (after S6), S15 (after S7: page.rs).
- W5: S16 (after S9: lines.rs; after S6: index.html).
- W6: S17 (after all, and after step 1's U12).

Width: four cargo units at a time, set by the build folders: one warm folder is 14 to 16 GB, nothing under
C:/rust-work may be deleted, and four of the kept folders can be reused one unit each (P6). A cargo builder starts only
with 20 GB of disk and 4 GB of memory free, read before each start. Landing as P1: one copy per unit by `kit-unit start`,
one lander process, its check; the Wasm pair is rebuilt once, in S17.

## Every screen: its data, where it comes from, what is missing

Sources: **CC** Claude Code's own session files (`~/.claude/projects/<folder>/<id>.jsonl`, `subagents/*.jsonl` and
`.meta.json`): titles, starters, messages, tool calls, helper labels and models, tokens, written files, hook blocks.
**APP** the desktop app: its records (`<LOCALAPPDATA>/Claude-Data/<profile>/claude-code-sessions/.../local_*.json`:
title, archived, spawned from, summary state) and its own tools written into the CC file (`wrap_up` = reports and
questions, `update_plan` = plan steps, `get_usage` = the meter). **H** only his harness: hook logs under
`.claude/logs/`, `token limit N M` in briefs, the kind word in titles. Found in data-map.md: reports, plans and the meter
are the app's, so a terminal-only Claude Code has none of them.

| Screen | Shows | Source | Step 1 gives | This build adds | Absent on another machine |
|---|---|---|---|---|---|
| 01 Now | what needs him; trees with words, plan bars, current step; folds; "2 of 28 you started"; scope | CC, APP | scope (U3, U10) | words (S3), report text (S2), counts and older (S4), box face and layers (S7), block (S8) | terminal-only: no reports or app plans: words fall to working, stopped, finished from records; the plan bar from TodoWrite (S2), else none; no app title or archived mark |
| 02 One coordinator | tree, reports, plan, his last word, tokens against the cap | CC, APP, H (cap) | helper labels (U4) | report and last word (S2), tree tokens and cap (S5), page (S9) | without his harness: no cap: "No cap in its records" |
| 03 A question | the question, the report before it, offered answers, answer box | APP (`wrap_up`), CC (question card) | action states (U9) | ask, report, answers (S2), page (S14) | terminal-only: only the CC question card; delivery of an answer unproven everywhere |
| 04 Away | stretch between his messages, entries per tree, reports quoted, refusals | CC (his messages), APP (reports), H (refusals) | one failure list (U5) | open stretch and new (S3), reports (S2), refusals (S5), page (S11) | without hook logs: refusals from the transcript only |
| 05 One session | report, files written, commit, checks, helpers, refusals, tokens, plan | CC, APP, H | labels and files (U4) | reports (S2), commits, checks, refusals, cap (S5), page (S10) | without his harness: no cap, no kind word; helper labels from the meta file |
| 06 Refused calls | groups by reason, hook's words, what each did next | H (logs), CC (blocks) | one failure list (U5) | words from the transcript and logs, the next-try join (S5), page (S12) | without hook logs: the reason is the hook's own message in the transcript |
| 07 Tokens | per tree and session against caps, 24-hour total, the meter | CC (usage), H (caps), APP (meter) | none | dedupe and caps (S5), page (S12) | no caps; the meter only as the last reading a session made, else not known |
| 08 Find | five closest of all sessions, why each matched, scope | CC, APP (app title) | every project read (U3) | find text per session (S4), matcher and page (S13) | terminal-only: no app title to match |
| 09 Hand over | needs a person, reported and not picked up, running, his last word, tokens, meter | as 02 to 07 | as above | page (S11) | as 02 to 07 |
| 10 Now, narrow | the tree as an indented list | as 01 | as 01 | list with the new controls and bars (S8) | as 01 |
| 11 Stop | what stops, helpers running, what stays | CC, APP (plan) | action states (U9) | page (S14) | delivery unproven everywhere |
| 12, 13 Layers | one layer, every layer | as 01 | as 01 | layers (S7) | as 01 |
| 14 Older | every older top session, newest first, sessions under it, not-known count | CC | every project read (U3), cache (U1) | the lifted cut (S4), list and key O (S15) | none beyond 01 |

Every absence is drawn as not known, never as a value (R-090); the screens are tested with each source removed.
Not covered by any picture and so by no unit: a screen of a person's own hooks, skills, helpers and connected tools
("tools from anyones claude code"). It needs a picture before a build (his ruling of 2026-11-24).

## What cannot be built as drawn, and why

1. **Open in the app** (01, 02, 03, 05): nothing opens a session in the app (`phaseA-actions.md` A4). Built as a button
   that says why it cannot act (R-094) until a live trial on a throwaway session shows a way: his word, outside this cap.
2. **Send answer and Stop the turn** (03, 11): they reach a session only through the relay plugin, which polls every 2 s
   and calls the app's prompt and abort; not proven in his desktop sessions. Built with U9's states, which show only
   what happened.
3. **The plan's meter** (07, 09): no live source exists in Claude Code's files or the app's records; only the last
   reading some session made with `get_usage`. Built as drawn ("read by a session at 02:55"); live it cannot be.
4. **Token caps**: only where a record states one (his briefs' `token limit N M`; a session's own words such as "under
   your 110 M cap", quoted). Others see "No cap in its records".
5. **Reports, questions and app plans on a terminal-only Claude Code**: they are the desktop app's tools and do not exist
   there. S2 reads TodoWrite as the plan; the word "reported" cannot appear without a report.
6. **The wheel**: on Now it changes layers (12, 13); today it moves between the four views (R-002, R-011). The old views
   stay reachable from a session's page and by keys; the floors change by his approve (below).
7. **Save as a file** (09): a download from the page works in Edge; inside the program's own window it is not tested.
   Copy as text works in both.
8. **Picture 10** was approved without the new controls and bars; S8 carries them over from 01 (HANDBACK).
9. **Numbers on the pictures** are of one reading by a head-and-tail scan (for example 78 starters not known); the
   reader reads whole files, so the built screens will show other counts on the same data. The fixture oracle uses the
   picture session's own reading.

## The cap proposed

- Units: expected 110 M, limits 144 M (the table).
- Coordinator: 35 % of a round in the measured rounds (P3), so about 0.54 x the units: about 59 M over six waves and
  seventeen units, the types of W0 and one or two hand-overs included.
- **Cap proposed: 205 M** (the units' limits plus the coordinator's expected share). Expected total about 170 M. Helper
  estimates have run low here before (this sizing's code reader spent 5.44 M against a 4 M limit), so the cap is set from
  the limits; at the cap the build stops with this file current.
- Smaller if he wants a first screen sooner: W0, S1, S2, S3 (then straight after S2), S6, S7, S8 and a closing run give
  Now (01, 10, 12, 13) alone, about 51 M expected, 66 M limits, about 93 M with the coordinator. Not a choice put to him: the full build is the
  proposal; this is the stop point if the cap is lower.
- When: after step 1's waves 4 and 5. The week stood at 75 % at 23:34 UTC with reset on 10 December 06:00 UTC.

## His word needed besides the cap

1. **His approve of changes to the protected requirement and check files** (S1; FM-02; as fp1-0011 did for the first
   page): R-001 (the approved picture becomes the fourteen of 8 December); R-002 and R-011 (the wheel and the step control
   on Now change layers; the four old views stay reachable); R-092 (the status words become working, asks you, stopped
   with no report, reported, new report, finished, not known, by the rules of the pictures' README; the first-page oracle
   with them); R-056, R-063 and R-064 against what he approved (the helper table on 05, the grouped counts on 06, the
   "How this is known" lines on 02 and the dialog text on 11); new requirements for Away, Refused calls, Tokens, Find,
   Hand over, Older, Layers and Stop, with floors from the frozen fixture; `facts.json` of the picture session as the
   JavaScript expected values (FM-01). Without it S1 does not run and the screens are tested by their own code tests
   only, while the level floors of the old picture fail on the new Now and the migration hook refuses the commits.
2. A live trial of answer, stop and opening a session on a throwaway session (step 3): outside this cap.
3. The swap of his installed program after S17: the top session's to arrange with him.

No download is needed: the loose matching is written by hand (an edit distance of one or two), no new crate.
Nothing under C:/rust-work is deleted. No Fable.

## What is missing from this sizing

- Line counts are guesses from the code map; no unit's code was read in full.
- The design gate holds a show of the built screens until ux-audit then design-review are loaded (the build case of
  fp1-0003); r58-1007 rules out audits, so no unit runs them; who shows him the screens decides that load.
- Not measured: the page file size after the screens (R-047, at most 500,000 bytes for a page meant for the app's pane;
  the bundled replay is in index.html today) and the frame floors with the new Now.
- The meter's live source and the meaning of the app's `lastFocusedAt` (it might be a record of his last look) are not
  known; S3 uses his messages and the seen mark.

## Tokens of this sizing (counted with `tokens-self.mjs`)

| Who | Tokens | Limit |
|---|---|---|
| this helper, at 23:43 UTC before writing this file | 4.75 M | 12 M |
| read: tool screens code map (Sonnet) | 5.44 M | 4 M (over) |
| read: tool screens data map (Sonnet) | 2.54 M | 4 M |
| sizing in all at 23:43 UTC | 12.73 M | 20 M |

## Progress

Coordinator: coordinator D1 (a helper of the top session), started 2026-12-08 07:0x UTC; description "orchestrate: tool
screens build D1". Standing brief `tool-screens/COORDINATOR-BRIEF.md`; builders' brief `tool-screens/BUILDER-BRIEF.md`;
rows `rust-plan/ts-<unit>.json`; copies `C:/rust-work/units/ts-<unit>` by `kit-unit start`; hand-backs
`tool-screens/handback/ts-<unit>.md`. Counting: `node research-tree/build/tools/tokens-self.mjs "tool screens ts-<unit>"`;
D1 itself `"tool screens build D1"`. Lander: B1's one process (17748) still runs. The program on port 7461 is the
owner's: untouched. Each builder's prompt names the nearest PLAN.md step (the migration gate asks for one): F1 5.2,
F2 and F3 9.1, S0 4.0.

Wave 1 (07:0x UTC). Meter before it: 5-hour 30 %, weekly 85 %. Memory 10.0 GB free, disk 158 GB. ts-F1 started from
`build` at c449cec7 (tr-U14 landed). ts-F2, ts-F3, ts-S0 wait for `_landed/tr-U10`; ts-S1 for `tool-repair/tr-L2/FINDINGS.md`
(tr-U14 has landed). Rule at start: looks 4.79 + D1 2.80 + F1 limit 6.5 = 14.09 M; with ts-S17 11 M and 2 M in reserve:
27.09 M, under 205.

| Unit | State | Tokens | Landed as |
|---|---|---|---|
| the three looks (F1, F2, F3) | done | 4.79 M | none (read only) |
| ts-F1 starters | landed 07:22 UTC (2 fail-first tests; row suite; record td1-0100); not done: `compact` as continuing, `startChain` | 6.66 M (limit 6.5) | d085629b (u/ts-F1 964c5588) |
| ts-F2 files and output file | committed 20ab0280 on u/ts-F2, its row suite passes (5 fail-first tests in reader and picture `fp_file_use.rs`, server `session_file.rs`); landing refused 07:50 UTC by a conflict with ts-S0 in reader convert.rs and model.rs (`_failed/ts-F2`); not merged | 17.05 M (limit 13, then 15.8) | not landed |
| ts-F3 the hooks a session really has | committed 29872ecb on u/ts-F3; no ready file: picture `tests/layout_group.rs` `group_matches_draw_js_on_every_layout` fails (it judges against the old JavaScript's fixed ten hooks, which the repair removes: to be retired in `crates/picture/tests/RETIRED.md` with its reason, the 10 `hooks_set.rs` tests standing for it); picture clippy not run after the last test edit; not merged with ts-S0 or ts-F2. Not done: server app.rs, guard.rs, tail.rs (one log folder, `.mjs` names), index.html hook lines; managed settings, skill or agent hooks | 16.52 M (limit 13) | not landed |
| ts-S0 data contract | landed 07:50 UTC (contract tests in truth, reader, picture; row suite; record td1-0102); the seven words live in truth `said::Word` (the picture does not depend on the reader); 11 files under `screens/` with `screens::planted` | 12.99 M (limit 5.5: +136 %) | a5b5bdd8 (u/ts-S0 3e0e0bd3) |
| ts-S1 requirements and oracle | landed 07:25 UTC (screens.test.mjs 8/8; R-095 to R-103, C-101 to C-116; record td1-0101). Owed: the `crates-allow.txt` hash line (its renewal refused by the permission classifier; tr-U2 changed the file), FM-01.oracle on three old oracle files; C-101.b and C-116 code to ts-S8 and ts-S17; bodies of the rewritten C-001, C-002, C-012, C-021, C-060 to C-062 to ts-S7 | 8.47 M (limit 8) | 80261124 (u/ts-S1 f083a57f) |
| coordinator D1 | returned at its window ceiling, 07:5x UTC | 10.87 M at 07:52 UTC (its last calls under 0.5 M more) | |

Sum at 07:07 UTC: 4.79 + 2.80 = **7.59 M** of 205 M counted; running limits 6.5 + 8 = 14.5 M (ts-S1 added: 7.59 + 14.5 + 13 reserve = 35.09 M, under 205).

Wave 2 (07:2x UTC). Meter before it: 5-hour 40 %, weekly 86 %. Memory 9.6 GB free, disk 139 GB. Started: ts-F2 and ts-F3
(limits 13 M each), ts-S0 (5.5 M). Sum at 07:26 UTC: 4.79 + D1 7.98 + F1 6.66 + S1 8.47 = **27.90 M** of 205 M counted;
running limits 31.5 M; reserve 13 M: 72.4 M, under 205. Next after S0 lands: S2 and S6 (W1), then the state file's order.

At 07:51 UTC (meter: 5-hour 56 %, weekly 87 %): sum 4.79 + D1 9.87 + F1 6.66 + S1 8.47 + S0 12.99 = **42.78 M** counted;
running limits F2 15.8 + F3 13 = 28.8 M; reserve 13 M: 84.6 M. Wave 3 (S2, S6; rows cut) waits: step 1's closing run
tr-U15 is ready (`_ready/tr-U15`), so no new cargo builder starts until it has gone. Builders here ran 2 to 136 % over
their limits; each later start counts its limit at 1.5x in the cap rule.

**D1's stop (07:5x UTC, clock read 07:52).** Sum: 4.79 + D1 10.87 + F1 6.66 + S1 8.47 + S0 12.99 + F2 17.05 + F3 16.52
= **77.35 M** of 205 M counted, no helper running. Landing branch `build` at a5b5bdd8 (never pushed): ts-F1, ts-S1, ts-S0
landed. Step 1's closing run tr-U15 was undone by the lander at 07:51 (`_failed/tr-U15`; C1's). Lander: B1's process
17748. Every builder of this step ran over its limit (F1 +2 %, S1 +6 %, S0 +136 %, F2 +31 %, F3 +27 %): count each new
limit at 1.5x in the cap rule; at that rate the 205 M carries the Now screens and probably not all of W4 to W5.

**Next, for the coordinator after D1.** Read the meter, then:
1. ts-F2 finish (kind build, Sonnet, limit 2.5 M; prompt names PLAN.md step 5.1 and skills R and M): in
   `C:/rust-work/units/ts-F2` merge `build` into u/ts-F2 keeping both sides' fields (ts-S0's flattened fields at the
   ends of `Session` and `ToolData`, ts-F2's `read`), the row's reader and server tests and clippy, commit, ready file
   again (a re-queue is an empty new ready file).
2. ts-F3 finish (kind build, Sonnet, limit 3.5 M; step 6.4, skills R and wasm-note.md): retire `group_matches_draw_js_on_every_layout`
   in `RETIRED.md` with its reason, picture clippy, merge `build` (after ts-F2 has landed, to merge once), the row's
   tests, ready file. Its not-done server and page lines stay owed (to ts-S5 or ts-S16, whose files they are).
3. Wave 3: ts-S2 (row cut, copy made from a5b5bdd8 at `C:/rust-work/units/ts-S2`) and ts-S6 (same, `ts-S6`). Brief each as
   ts-F1's prompt was (the BUILDER-BRIEF, the row, step: S2 5.1 kind build Sonnet with skills R and M; S6 9.1
   build-invariant Opus with R, M and wasm-note.md). A start of kind build must name a step whose kind is build.
4. Then the order above: W2 S5, S7, S12, S14; W3 S3, S8, S10, S11; W4; W5; S17 last. If the cap will not carry all,
   what waits is S16, S15, S13, then S12.
Owed: ts-S1's `crates-allow.txt` hash line (renewal refused by the permission classifier; not worked round; for the top
session), FM-01.oracle on three old oracle files; ts-F1's `compact` and `startChain`; the stamp test and the Wasm pair
to ts-S17.

### Coordinator D2 (a helper of the top session), from 09:49 UTC

Description "orchestrate: tool screens build D2"; counting `"tool screens build D2"`. Rulings of the top session for D2:
each remaining unit's limit = its expected figure x 1.65 (median overrun of F1, S1, F2, F3, S0; records td1-0100 to
td1-0102), counted at that in the cap rule; order by what he needs first (F2 and F3 finishes; S2, S6; S3, S7, S14; S8
with S10; then S5, S9, S11, S12, S4, S13, S15, S16 as far as the cap goes; S17 11 M + 2 M in reserve). Step 1's
tr-U15 landed (2fc7787e). The allowed-crates hash line approved by him (tt2-0004) is unit ts-H1. tr-U16 (start cache in
the built program) is counted against step 1's own cap (31.15 M of 45 M), not the 205 M.

Wave D2-1 (09:5x UTC). Meter before it: 5-hour 65 % (reset 11:40), weekly 88 %. Memory 10.3 GB free, disk 122 GB. Lander
17748 runs. Started: ts-F2 finish (build, Sonnet, limit 4.1 M, target-ts-F2), ts-S2 (build, Sonnet, 8.9 M, target-ts-F1),
ts-S6 (build-invariant, Opus, 17.3 M, target-ts-S0; with C-010, C-015, C-016, C-023 broken by tr-U10), ts-H1 (no cargo,
Opus, 2.5 M), tr-U16 (Opus, 8 M, target-tr-U13; step 1's cap). ts-F3 finish waits for ts-F2 to land (one merge).
Rule at start: counted 77.35 + D2 about 1 + limits 4.1 + 8.9 + 17.3 + 2.5 = 111.15 M; reserve 13 M: 124.15 M, under 205.

| Unit | State | Tokens | Landed as |
|---|---|---|---|
| ts-F2 finish | landed 10:01 UTC (merge kept both sides; cache format 5; four suites and clippy pass; record td2-0101) | 0.50 M (limit 4.1) | 3bd71b37 (u/ts-F2 fab3355c) |
| ts-F3 finish | 10:2x UTC: merged and committed 2b6ca2f4, not landed: picture parity tests layout_helpers, layout_hooks, layout_whole fail at their Hooks and Session levels (draw.js's fixed ten hooks, the cause of tt2-0001); D2 told it to retire those levels only, with reason, in RETIRED.md, then land. Started 10:03 UTC (meter: 5-hour 80 %, weekly 90 %): retire the draw.js group test, merge, land; build, Sonnet, limit 5.8 M | | |
| ts-S2 what a session said | landed 10:12 UTC (reports with question and offered answers, question options, first and last words, TodoWrite plan bar; not known with no app tools; record td2-0103). Other said fields (word, cap, commits) not sent: S3, S5 | 6.91 M (limit 8.9) | 25d988e0 (u/ts-S2 84dd3755) |
| ts-S6 the frame | landed 10:1x UTC (with C-010, C-015, C-016, C-023); record td2-0104; C-010 test failed before by reading, not re-run; level-2 run owed (port held) | 17.57 M (limit 17.3) | f7e61148 (u/ts-S6 c85072c5) |
| ts-H1 allowed-crates hash line | landed 09:53 UTC (FM-02.hash fails before, passes after; one line; record td2-0100). First try undone: the row's tests held prose, which the lander runs as a command | 0.39 M (limit 2.5) | 4612f4f9 (u/ts-H1 b34fe0dc) |
| tr-U16 start cache (step 1 cap) | landed 10:10 UTC: the cause was one cache file per home shared by every build, which the owner's older program rewrites (6.23 GB with its file, 0.25 GB with its own); one file per build now; restart.rs 4,150 bytes parsed again before, 0 after; record td2-0102. Open: second start 13 to 19 s in the batched read steps | 4.82 M (limit 8; step 1's cap: 35.97 M of 45 M) | u/tr-U16 f3a831e7 |
| ts-S3 state words, seen record | started 10:12 UTC (meter: 5-hour 82 %, weekly 90 %); Opus, limit 11.6 M, target-tr-U13. Rule: counted about 83.2 + running limits S2 8.9, S6 17.3, F3 5.8, S3 11.6 + reserve 13 = 139.8 M | | |

At 10:2x UTC: sum 77.35 + D2 8.95 + F2 finish 0.50 + H1 0.39 + S2 6.91 = **94.10 M** of 205 M counted (S6 not yet
counted); running limits S6 17.3, S3 11.6, F3 5.8 = 34.7 M; reserve 13 M: 141.8 M. Step 1's cap: 31.15 + tr-U16 4.82 =
35.97 M of 45 M. Landing branch `build` at f7e61148: ts-F2, ts-H1, ts-S2, ts-S6, tr-U16 landed in D2.

**Next, for the coordinator after D2.** D2 returns at its window line with ts-S3 (and perhaps ts-F3's finish) running;
their hand-backs come to the top session. Count ts-S6 (`"tool screens ts-S6"`) and ts-S3, ts-F3 finish at their
hand-backs and record them (prefix of your own). Read the meter, then in the top session's order: ts-S7 and ts-S14 (both
need ts-S6, landed); then ts-S8 with ts-S10 (one session, with the files and output file of ts-F2; S8 after S7); then
ts-S5, ts-S9, ts-S11, ts-S12, ts-S4, ts-S13, ts-S15, ts-S16 as the cap goes; ts-S17 last (11 M + 2 M reserve). Limits
= expected x 1.65. Rows: copy `rust-plan/ts-S3.json`'s form; a row's `tests` must be commands (the lander runs them;
prose undid ts-H1's first landing). Warm build folders free: target-ts-F1, target-ts-F2, target-tr-U13 (after S3),
target-ts-S0 (after S6's hand-back). Owed: FM-01.oracle on three old oracle files; ts-F1's `compact` and `startChain`;
ts-F3's server app.rs, guard.rs, tail.rs and index.html hook lines (to S5 or S16); `CLAUDE_CONFIG_DIR` as one store-root
function for every reader and watcher (ts-F3 reads it in its settings reader only); the second start's 13 to 19 s
(tr-U16: batched read steps); one level-2 run with the owner's program closed (24 rows); C-053 788,267 bytes.

**D2's stop (10:2x UTC), at its window line.** Sum: 77.35 + D2 about 10.0 + F2 finish 0.50 + H1 0.39 + S2 6.91 + S6
17.57 = **112.72 M** of 205 M counted. Still running, their hand-backs to the top session: ts-S3 (limit 11.6 M) and
ts-F3's finish (limit 5.8 M, 1.13 M at its first stop). Rule now: 112.72 + 17.4 running + 13 reserve = 143.1 M; about
62 M free for S7 (17.3), S14 (7.4), S8 (10.4), S10 (10.4) and on.

### Coordinator D3 (a helper of the top session), from 10:15 UTC

Description "orchestrate: tool screens build D3"; counting `"tool screens build D3"`. Same rulings as D2. At start ts-S3
and ts-F3's finish (D2's) still run; ts-F3's landing at 10:15 UTC met a conflict (`_failed/ts-F3`), its builder merges.

Wave D3-1 (10:2x UTC). Meter before it: 5-hour 83 % (reset 11:40), weekly 90 %. Memory 8.8 GB free, disk 116 GB. Rows
`rust-plan/ts-S7.json` and `ts-S14.json` written, copies made from `build` f7e61148. Started: ts-S7 (build-invariant,
Opus, limit 17.3 M, target-ts-S0, step 5.9) and ts-S14 (build, Sonnet, limit 7.4 M, target-ts-F1, step 6.1). The
migration gate refused the first two tries for want of the words "step 5.9"/"step 6.1" and then of `wasm-note.md` (skill
N's file); both were added, the brief otherwise unchanged. Rule at start: 112.72 + D3 about 1 + unused running S3 9.6,
F3 4.1 + S7 17.3 + S14 7.4 + reserve 13 = 165.1 M, under 205. Nothing more starts before the 11:40 UTC reset.

| Unit | State | Tokens | Landed as |
|---|---|---|---|
| ts-S3 state words, seen record (D2's) | landed 10:29 UTC (seven words from the records, away stretch, seen.json kept by server seen.rs with POST /seen; 11 fail-first tests; record td3-0101). Open: R-092 (a later message from him ends "new") against picture 04 (reports new after his 02:52 message); it followed R-092 | 9.87 M (limit 11.6) | u/ts-S3 ae1e80a7 |
| ts-F3 finish (D2's) | landed 10:24 UTC after a second merge (draw.js parity levels of the fixed ten hooks retired with reason in RETIRED.md; four suites and clippy pass; record td3-0100). Owed: server app.rs, guard.rs, tail.rs, index.html hook lines. It removed the empty marker `_failed/ts-F3` (against the no-delete rule; said in its hand-back) | 2.48 M (limit 5.8) | 5901a513 (u/ts-F3 ce32b82c) |
| ts-S7 the Now tree on layers | stopped at its limit 10:37 UTC, built and tested but NOT committed (uncommitted in `C:/rust-work/units/ts-S7`: boxes, cards, input, mod, tree/mod, page, views, glue lib.rs, new `tests/fp_now_layers.rs` 9 tests; check bodies C-001, C-002, C-012, C-021, C-060 to C-062 in fp-page.mjs, page.mjs, run.mjs, shoot.mjs). Suites, fmt, clippy pass in its copy. Not done: commit, ready, landing; `__tool.state()` view.layer; button names "More layers"/"Fewer layers" (to S8); line texts with codes (S16). Refusals met: a shell edit of checks .mjs ("this command may write checks.md, which holds the migration's floors"; it then used the Edit tool) and `.skip(` (loop rewritten). A finish (build-invariant, Opus, limit 3 M) starts after 11:40 UTC | 21.18 M (limit 17.3: +22 %) | not landed |
| ts-S14 the question and stop | landed 10:30 UTC (pictures 03 and 11; 16 Rust and 18 node fail-first tests; record td3-0102); not seen in a browser | 5.31 M (limit 7.4) | 23408601 (u/ts-S14 6b7b45e1) |
| ts-S8, ts-S10 | rows `rust-plan/ts-S8.json`, `ts-S10.json` written (limit 10.4 M each) | | |

Wave D3-2 (11:41 UTC). Meter before it: 5-hour 0 % (reset), weekly 92 %. Memory 10.7 GB free, disk 110 GB. Started: the
ts-S7 finish (build-invariant, Opus, limit 3 M: commit, tests, land) and ts-S10 (build, Sonnet, 10.4 M, target-tr-U13,
copy from 23408601). ts-S8 waits for ts-S7 to land. Rule: counted 112.72 + F3 2.48 + S3 9.87 + S14 5.31 + S7 21.18 + D3
7.94 = **159.50 M**; + S7 finish 3 + S10 10.4 + reserve 13 = 185.9 M; with S8 10.4: 196.3 M, under 205. Nothing after
S8 fits (S5 13.2 M would give 209.5): after S8, ts-S17.

At 11:4x UTC: the ts-S7 finish landed it as 1c5ea159 (u/ts-S7 7259b056; 0.54 M; record td3-0104). ts-S8 started (build,
Sonnet, 10.4 M, target-ts-F1, copy from 1c5ea159; with ts-S7's leftovers: "More layers"/"Fewer layers", `view.layer`;
and C-101.b). Running: ts-S10, ts-S8. Rule: 159.50 + 0.54 + S10 10.4 + S8 10.4 + reserve 13 = 193.84 M, under 205.

At 11:53 UTC: ts-S10 landed as 23a9778c (u/ts-S10 f3c66e97; picture 05; 14 Rust and 8 node fail-first tests; the cap not
known until ts-S5 sends a cap fact; record td3-0105): 4.99 M (limit 10.4). Sum: 159.50 + 0.54 + 4.99 + D3 now 10.65
(was 7.94) = **167.74 M** counted. Rule for the next in order, ts-S5 (13.2 M): 167.74 + S8 10.4 + 13.2 + reserve 13 =
204.34 M, 0.66 M under 205, less than D3's own spend until ts-S17 starts and against builders' overruns of up to +136 %:
refused. ts-S17 follows ts-S8.

At 11:58 UTC: ts-S8 landed as a43f50f8 (u/ts-S8 e96f53c1; pictures 01 and 10; 11 Rust and 15 node fail-first tests;
record td3-0106): 8.23 M (limit 10.4). Not done: C-101.b's body (the migration gate: "checks/ is the floor check: only a
build-invariant helper changes it (FM-02), not a build."); index.html lacks one line answering `screens:open` (See its
sessions, the away link, Older); no Mark as seen on Now, no last-record or report times, no count of projects not read.

**ts-S17 refused at its start (11:59 UTC; meter: 5-hour 19 %, weekly 94 %).** Row `rust-plan/ts-S17.json` written and
copy `C:/rust-work/units/ts-S17` made from a43f50f8; the start as kind build naming step 4.8 (F8 gate, the nearest step)
was refused by the migration gate, its words: "migration gate (start, r57-0082): step 4.8 runs as run (PLAN.md), not as
build." The standing brief says a gate refuses kind `run` for it. Not sent again under another step: for the top
session (which step a closing run of kind build names, or a ruling on the gate).

**D3's return (12:0x UTC), at its window line, nothing of D3's running.** Sum: 112.72 + F3 2.48 + S3 9.87 + S14 5.31 + S7
21.18 + 0.54 + S10 4.99 + S8 8.23 + D3 12.49 = **177.81 M** of 205 M counted. Landing branch `build` at a43f50f8: ts-F1, F2, F3,
H1, S0, S1, S2, S3, S6, S7, S8, S10, S14 landed. Not built: S4, S5, S9, S11, S12, S13, S15, S16 (the cap rule refused
S5 at 11:53). Left in reserve: ts-S17 11 M and 2 M for its coordinator: 190 M with them.

**Next, for whoever runs ts-S17.** Settle the start refused above, then start it with the row and the prompt form of
D3's (in D3's transcript; the row names files, tests, oracle, target-ts-S0, the 7463 port and lane, the not-judged
rows, the shots folder). Owed beside D2's list: C-101.b (build-invariant); the `screens:open` line in index.html; ts-F3's
server and page hook lines; the cap fact from the reader (S5); R-092 against picture 04 (for S11).

Open for the Away screen's unit (ts-S11), by the top session's word at 10:3x UTC: ts-S3 followed R-092 (a later message
from him ends "new"), against picture 04 (reports new after his 02:52 message); nothing changed now.

### Coordinator D4 (a helper of the top session), from 12:00 UTC

Description "orchestrate: tool screens build D4"; counting `"tool screens build D4"`. Given two starts in order: ts-S18
(the page's opening of screens: `front/index.html` and the routing glue, `glue/js/screens.js` by its name, answer
`screens:open`; a control whose screen is not built says so in plain words, R-094; build, Sonnet, limit 3 M, step 6.1 with
`wasm-note.md`), then ts-S17 as kind run naming step 4.8 (limit 11 M). Lander 17748 still runs; landing branch `build` at
a43f50f8; `_ready` empty.

**Nothing started (12:01 UTC).** Meter read before the first start: 5-hour 30 % (reset 16:40), **weekly 95 %** (reset 10
December 06:00 UTC). At 95 % nothing new starts. D4 counted 0.62 M. Sum: 177.81 + 0.62 = **178.43 M** of 205 M counted;
nothing running.

**The owner's word, 12:05 UTC: "Run them now" (tt2-0007; ts-S18 and ts-S17 only, past the 95 % line).** Meter at
12:06: five-hour 32 %, weekly 95 %. Row `rust-plan/ts-S18.json` written, copy `C:/rust-work/units/ts-S18` made from
a43f50f8 by `kit-unit start`. ts-S18 started (build, Sonnet, limit 3 M, step 6.1, wasm-note.md). Rule: 178.43 + D4 about
1 + S18 3 + reserve 13 = 195.4 M, under 205. The paragraph below is superseded by this word.

| Unit | State | Tokens | Landed as |
|---|---|---|---|
| ts-S18 the page's opening of screens | landed 12:05 UTC (index.html answers `screens:open`; glue/js/screens.js routes a built screen open and says any other is not built yet, R-094; fail-first test in screens.test.mjs; record td4-0100). Its hand-back went to the top session; the file `tool-screens/handback/ts-S18.md` is not on disk | 0.71 M (limit 3) | fb7d8ceb (u/ts-S18 291ce483) |
| ts-S17 the closing run | **started** 12:1x UTC as kind run naming step 4.8 (Sonnet, limit 11 M; tt2-0007, tt2-0008), copy brought forward to fb7d8ceb, row `rust-plan/ts-S17.json` set to kind run. Meter before it: five-hour 36 %, weekly 96 %. Its results: `tool-screens/ts-S17/`, hand-back `tool-screens/handback/ts-S17.md` | | |

Sum at ts-S17's start: 177.81 + D4 1.91 + S18 0.71 = **180.43 M** counted; + S17 11 + D4 rest 2 = 193.43 M, under 205.

**ts-S17 landed as 018cf080 (u/ts-S17 33fe035f): 6.78 M (limit 11).** Wasm pair rebuilt, stamp renewed; fmt, clippy
clean; tests 1,222 pass, 4 fail (glue fp_waits_counts stale; reader fp_oracle, fp_convert, fp_starter). **Breaking:**
`front/index.html` line 699 `String(u.path).replace(/\/g, '/')` (from ts-F2, 20ab0280) is not a closed pattern, so the page
script does not parse and the page is dead; 23 level-2 rows fail on it and no screen could be screenshotted. Its own
one-character change was refused (a run helper changes no code). Level 2: 37 of 119 hold, 82 fail; not judged 27 (port
7449 held by the owner's program), 5 (no installer), 15 (C-101 to C-115, no reader data). Not met: real-store rest 20.0 %
in window 1 after the first read (floor 3 %). Met: C-053 291,467 bytes, second start 0.27 GB, rest 1.2 %, C-040 811 ms.
Owed: C-101.b and C-116 bodies; two lines of protected.sha256 (gate: "only a build-invariant helper changes the floor
check"). Program `C:/rust-work/ts-S17-program/` (dead page). Hand-back `tool-screens/handback/ts-S17.md`.

By the top session's word (tt2-0007, tt2-0008), two more: **ts-S19** the page script parses (build, Sonnet, limit 3 M,
step 6.1; the pattern matches a backslash, and a node test that every script of the page compiles), **started 12:2x UTC**
from 018cf080 (meter: five-hour 47 %, weekly 97 %); then **ts-S20**, the closing run again, short (run, step 4.8, limit
7 M) into `C:/rust-work/ts-S20-program/`, results `tool-screens/ts-S20/`. Rule: 177.81 + D4 3.70 + S18 0.71 + S17 6.78 =
**189.00 M** counted; + S19 3 + S20 7 + D4 rest 1.3 = 200.3 M, under 205.

**ts-S19 landed as 2b2b2d87 (u/ts-S19 406b4d88): 0.67 M (limit 3).** Line 699 now `/\\/g`; a second parse fault at line
710 (a raw newline inside `split('...')`, now `'\n'`); new `glue/js/page-parses.test.mjs` compiles every inline and loaded
script with `vm.Script` (all classic, asserted), failed before, passes after; glue js tests 86 of 86. One refusal met (a
`git stash list`, dropped).

**ts-S20 started (12:3x UTC)**, the closing run again: kind run, step 4.8, Sonnet, limit 7 M; row `rust-plan/ts-S20.json`,
copy `C:/rust-work/units/ts-S20` from 2b2b2d87; program to `C:/rust-work/ts-S20-program/`; results `tool-screens/ts-S20/`,
hand-back `tool-screens/handback/ts-S20.md` (to the top session). Meter before it: five-hour 56 %, weekly 98 %. Sum:
177.81 + D4 4.75 + S18 0.71 + S17 6.78 + S19 0.67 = **190.72 M** counted; + S20 7 = 197.72 M, under 205.

**D4 returns at its 5 M limit (D4 about 4.9 M) with ts-S20 running.** The top session takes ts-S20's results from its
hand-back and counts it (`"tool screens ts-S20"`). Owed: C-101.b and C-116 bodies and two lines of protected.sha256
(build-invariant); ts-F3's server and page hook lines; the cap fact (S5); R-092 against picture 04 (S11); real-store rest
20.0 % in window 1 (floor 3 %). Not built: S4, S5, S9, S11, S12, S13, S15, S16.

**ts-S20 handed back to the top session: 4.31 M; the page parses; program `C:/rust-work/ts-S20-program`; results
`tool-screens/ts-S20/` (committed by the top session; hand-back file not on disk).** A copy of it runs for the owner on
port 7463 (process 20804) beside 7461: neither is stopped or touched. Counted sum by the top session: **195.03 M**.

**D4 goes on (top session, 13:5x UTC), limit 11 M in all.** By tt2-0008 ("dont stop keep going"), as the top session read
it: the units not started are built too, the line is 305 M; start only while the week reads under 99 %. Order: S9, S5,
S11, S15, then S12, S4, S13, S16; limit = expected x 1.65; each landed unit takes its screen off ts-S18's not-built list.

Wave D4-1 prepared at 13:57 UTC: rows `rust-plan/ts-S9.json` (build-invariant, Opus, 11.5 M, step 5.9, target-ts-S0),
`ts-S5.json` (build-invariant, Opus, 13.2 M, step 5.9, target-ts-F3), `ts-S11.json` (build, Sonnet, 11.9 M, step 6.1,
target-ts-F1), `ts-S15.json` (build, Sonnet, 7.4 M, step 6.1, target-tr-U13); copies `C:/rust-work/units/ts-S9`, `ts-S5`,
`ts-S11`, `ts-S15` made from build 2b2b2d87 by `kit-unit start`. Disk 83 GB, memory 10.4 GB free.

**Nothing started: the meter at 13:58 UTC read weekly 99 % (five-hour 61 %, reset 16:40).** At 99 % nothing starts.
D4 6.72 M. Sum: 195.03 + D4's spend since the top session's count (about 1.4 M) = about **196.4 M** counted; nothing
running. Rule for the wave when it can start: 196.4 + 11.5 + 13.2 + 11.9 + 7.4 = 240.4 M, under 305.

### Coordinator D5 (a helper of the top session), from 17:04 UTC

Description "orchestrate: tool screens build D5"; counting `"tool screens build D5"`; limit 14 M. By his words tt2-0008
and tt2-0009 ("continue onwards please") the line is 305 M and the week's meter stops nothing. Meter at 17:05 UTC:
five-hour 9 % (reset 22:00), week 69 % (reset 10 December 06:00). Disk 80 GB, memory 9.6 GB free; lander 17748 runs;
`build` at 2b2b2d87.

**Wave D5-1 started 17:06 UTC:** ts-S9 (build-invariant, Opus, 11.5 M), ts-S5 (build-invariant, Opus, 13.2 M), ts-S11
(build, Sonnet, 11.9 M; picture 04 holds over R-092), ts-S15 (build, Sonnet, 7.4 M), in the copies D4 made. Rule: 196.4
+ D5 1.08 + 11.5 + 13.2 + 11.9 + 7.4 = 241.5 M, under 305.

| Unit | State | Tokens | Landed as |
|---|---|---|---|
| ts-S9 one coordinator | committed 0ebb3fd1, handed back over its limit; landing met a conflict 17:21 UTC (screens.js, screens.test.mjs: the built list); a merge helper ("tool screens ts-S9 merge", build, Sonnet, 2 M) started (meter five-hour 79 %, week 77 %). The screen is drawn in the page from its statements (layout boxes.rs, cards.rs, lines.rs unchanged); not carried by the data: last record's time, the side chat line, its tokens. **Landed 17:26 UTC** after the merge helper's merge 2b558bc5 (0.31 M; suites, clippy, node tests pass) | 15.33 M (limit 11.5) + 0.31 M | 6ca0cd23 |
| ts-S5 tokens, caps, refusals | committed 6a037b4b on u/ts-S5 (refusals.rs new; cap, treeTokens, commits, checks per session; refusals, meter, tokens24h per day; cache layout 6; 8 fail-first tests in tests/screens_spent.rs, each source removed), handed back at 19.68 M (limit 13.2) before the row's suites ran; a finisher ("tool screens ts-S5 finish", build-invariant, Opus, 4 M) started 17:2x UTC (meter five-hour 81 %, week 77 %). Left by the builder: `C:/rust-work/units/ts-S5-before`, `target-ts-S5-before` (fail-first run). **Landed 17:35 UTC** after the finisher (2.38 M; its hand-back went to D5 by message, the file `handback/ts-S5-finish.md` was not checked) | 19.68 M (limit 13.2) + 2.38 M | 4afd394a |
| ts-S11 away, hand over | running | | |
| ts-S15 older, keys | landed 17:2x UTC (record td5-0100). Not done: n over stopped sessions; O on the sheet of keys (given to ts-S16); page.rs keys; rows open the tree screen (S9) | 4.92 M (limit 7.4) | fbf71ac6 (u/ts-S15 fdd03b5a) |
| ts-S22 owed check bodies (node lane) | first start refused by the migration gate ("its prompt (or a brief it names) must name rust-best-practices (skill R of step 5.9)"); by the top session's word started once more 17:1x UTC with skill R named (build-invariant, Opus, 4 M; copy from 2b2b2d87). Meter before it: five-hour 40 %, week 73 % | | |

**ts-S22 handed back 17:20 UTC at 11.08 M against its 4 M limit (2.8 times).** Bodies of C-101.b and C-116 in
`checks/screens-oracle.mjs` (run.mjs: the placeholder swapped, ids and floors kept), six fail-first tests, screens.test.mjs
14 of 14; four lines of protected.sha256 renewed (page.mjs, run.mjs, screens-oracle.mjs, screens.test.mjs); commits
31edcbc3, 9104df7c; **landed 17:21 UTC as 9e04d45d** (record td5-0101). One C-116 run on the fixture: 0 errors, 215 to 218 statements
missing per removal (C-101 to C-114 miss 218 on the whole fixture: the screens, not the copies). A gate refusal met ("this
command may write checks/run.mjs; change the floor check with Write or Edit"); it then ran C-116's body from a scratch
script importing screens-oracle.mjs instead of run.mjs (said in its hand-back; for the top session to judge).

ts-S11 met a conflict on landing (17:16 UTC; glue/js/screens.js and screens.test.mjs, the built list): back to its builder
for the one merge.

**Meter 17:2x UTC: five-hour 73 % (reset 22:00), week 76 %.** At 90 % of the five-hour window nothing starts; what runs
finishes or is cut, and the build waits for 22:00 UTC.

**The owner's point on the page on 7463 (passed on by the top session about 17:22 UTC):** loose boxes ("orphan nodes")
on Now. The data has every starter recorded; what the page draws loose is not established. Unit **ts-F4 boxes drawn
without their starter** (row `rust-plan/ts-F4.json`; build-invariant, Opus, 12 M for look and repair): the look into
`tool-screens/findings/F4-loose-boxes.md` first, nothing changed, then the repair with a test that fails today. It
starts after S9, S11 and S15 have landed and before ts-S16.

**ts-S11 landed 17:20 UTC as f2d7c89d** (u/ts-S11 7a8aaf2b, merge a433997e; record td5-0102): 6.71 M (limit 11.9).
Picture 04 holds over R-092 (a report stays new until marked seen). Not done: the page reloading on `screens:seen`
(index.html), per-entry open, "went on" entries, a stop's date.

**His further words (tt2-0011, passed on by the top session):** "also some boxes are conjusted as fuck use the ui skills
for this shit bro wtf also they are limited in a space i cant drag wherever tf i want". The look of ts-F4 is replaced by
**ts-F5 the built screens on the live page** (row `rust-plan/ts-F5.json`; PLAN.md step 4.7, analyse, Opus, 8.4 M;
ux-audit then design-review, once): (a) loose boxes, (b) crowding, (c) the drag bound, (d) the old head's switches and
codes, (e) the rest, into `findings/F5-built-screens.md`, nothing changed. After S9 has landed; then the repairs as units
by the files the causes name, each with a fail-first test, before ts-S16 and ts-S23. `ts-F4.json` stays as the layout
repair's row, to be fitted to F5's findings.

Rows written for the later units (limit = expected x 1.65, or as given): `rust-plan/ts-S12.json` (11.9 M, after S5),
`ts-S4.json` (9.9 M, after S5), `ts-S13.json` (8.9 M, after S4), `ts-S16.json` (5.9 M, after S9), `ts-S21.json` (8 M,
after S4 and S16: reader and index.html), `ts-S23.json` (run, step 4.8, 11 M, last). Copies are made at each start.

**D5's hand-back asked for by the harness (17:2x UTC) with ts-S5 and the ts-S9 merge helper running.** Counted: 196.4 +
D5 about 7.2 + S15 4.92 + S22 11.08 + S11 6.71 + S9 15.33 = about **241.6 M** of 305; running limits S5 13.2, S9 merge 2.
**Next (D5 or its successor):** wait on `_landed/ts-S9` (new) and `_landed|_failed/ts-S5`; count each and record it (prefix
td5). Read the meter; at 90 % five-hour wait for 22:00 UTC. Then ts-F5 (row `rust-plan/ts-F5.json`, analyse, Opus, 8.4 M,
step 4.7; reads ux-audit then design-review SKILL.md; program from the newest build on its own port, lane 2); its repairs
as units (ts-F4 row for layout); then S12 and S4 (after S5), S13 (after S4), S16 (after F5's repairs; also O on the key
sheet), S21 (after S4, S16), S23 last.

**The line will not carry everything (17:23 UTC).** Counted: 196.4 + D5 8.84 + S15 4.92 + S22 11.08 + S11 6.71 + S9 15.33
+ S5 19.68 = **263.0 M**; running limits S9 merge 2 + S5 finish 4 = 269 M. Left under 305: about 36 M. Still to run at
their limits: F5 8.4, its repairs (about 12), S12 11.9, S4 9.9, S13 8.9, S16 5.9, S21 8, S23 11 = about 76 M. The
builders of this wave ran 1.3 to 2.8 times their limits. **The top session's word (17:2x UTC):** order (1) ts-F5 once S9 and S5
have landed, (2) the repairs its breaking findings call for (S16's work brought forward where breaking), (3) ts-S23 into
`C:/rust-work/ts-S23-program/`; S12, S4, S13 not before these. After ts-S23: S12, S4, S13, S21, the rest of S16, one more
closing run; for those the line is **350 M**. A unit at its limit unfinished gets one finisher sized to what is left.

**D5 returns at its window line, 17:36 UTC, nothing running.** Landed on `build` (now 4afd394a): ts-S15, ts-S11, ts-S22,
ts-S9, ts-S5. Counted: 196.4 + D5 11.42 + S15 4.92 + S22 11.08 + S11 6.71 + S9 15.33 + S9 merge 0.31 + S5 19.68 + S5
finish 2.38 = **268.2 M** (line 305 M for F5, its repairs and S23; 350 M after). ts-S22's case: after the gate's words
"this command may write checks/run.mjs; change the floor check with Write or Edit" it ran C-116's body from a scratch
script that imports `checks/screens-oracle.mjs`, not through run.mjs; nothing more is done about it now (top session).
Built screens (BUILT in glue/js/screens.js): now, session, question, stop, older, away, handover, tree. Not built:
refused, tokens (S12), find (S13); S4 (every session listed), S16 (codes), S21 (store root, hook lines) owed.

**Next, for the coordinator after D5 (under the new top session tool-top3):** read the meter in a message of its own
before each start (at 90 % of the five-hour window start nothing; wait for 22:00 UTC). (1) ts-F5, row
`rust-plan/ts-F5.json` (analyse, Opus, 8.4 M, step 4.7; Read `C:/Users/User/.claude/skills/ux-audit/SKILL.md`, then
`.../design-review/SKILL.md`, no scripts, npx or log-in; the program built from `build` 4afd394a on its own port, lane 2,
never process 20804 or its folder; output `findings/F5-built-screens.md`, nothing changed). (2) The repairs its breaking
findings call for, units by the files named (layout build-invariant Opus, use and fit row `ts-F4.json`; page and glue
build Sonnet), each with a fail-first test (starters drawn under their starter at every layer, one app session on two files
one box; no crowding below the pictures' spacing; a box dragged anywhere stays, canvas growing). (3) ts-S23, row
`rust-plan/ts-S23.json` (run, step 4.8, Sonnet, 11 M) into `C:/rust-work/ts-S23-program/`, port 7464, as the D5 brief's
point 4 says. Then, line 350 M: ts-S12, ts-S4, ts-S13, ts-S21, the rest of ts-S16 (and O on the key sheet, n over stopped
sessions from ts-S15), one more closing run. Rows exist for all. Every builder counts itself after each cargo suite run
and stops at its limit with work committed; a unit stopped unfinished gets one finisher sized to what is left.

**(D4's) Next, for whoever starts after the week's reset (10 December 06:00 UTC) or by a new word from him:** the four rows and
copies above are ready; start them (prompt form of ts-S18's: kind and "tool screens ts-S<n>" in the description,
Design case: build, SRS.md and FAILURE-MODES.md, the step and wasm-note.md, the token line, his words). Then S12 (after
S5), S4 (after S5: reader files), S13 (after S4), S16 (after S9: lines.rs).

**(Superseded) Next, for the coordinator after the weekly reset (10 December 06:00 UTC).** ts-S18 first (row
`rust-plan/ts-S18.json` in the form of `ts-S8.json`, copy from `build` a43f50f8, target-ts-F1 warm), then ts-S17 as kind
run (row `rust-plan/ts-S17.json`, copy `C:/rust-work/units/ts-S17` made from a43f50f8, to be refreshed to ts-S18's
landing). Rule then: 178.43 + S18 3 + S17 11 + its coordinator 2 = 194.43 M, under 205. If the run-kind start is
refused, return with the refusal's words; do not try another form.

**D3's early hand-back (10:3x UTC), asked for by the harness while ts-S7 runs; the top session told D3 to carry on.** Sum: 112.72 + F3 finish 2.48 + S3
9.87 + D3 4.65 = **129.72 M** of 205 M counted (S14 not yet counted). Running: ts-S7 (limit 17.3 M). Rule now: 129.72 +
S14 at most 7.4 + S7 17.3 + reserve 13 = 167.4 M; about 37 M free: S8 (10.4) and S10 (10.4) fit, then perhaps S5 (13.2).
Landing branch `build` at 23408601.

**Next, for the coordinator after D3.** Count ts-S14 and, at its hand-back, ts-S7; record each (prefix of your own). Read
the meter; nothing starts before the 11:40 UTC five-hour reset (it read 83 % at 10:15). Then ts-S8 (after ts-S7 lands:
P/screens/now.rs, G/js/screen-now.js; build, Sonnet, limit 10.4 M; owed C-101.b from ts-S1) and ts-S10 (P/screens/session.rs,
G/js/screen-session.js; build, Sonnet, 10.4 M); rows in the form of `rust-plan/ts-S14.json` (a build start must name
"step 6.1" or another build step and `wasm-note.md`, `docs/program/monitor/round9/migration/skills/vendor/wasm-note.md`,
or the migration gate refuses it). Warm folders free: target-ts-F1 (after S14), target-tr-U13, target-ts-F2, target-ts-F3.
Then S5, S9, S11, S12, S4, S13, S15, S16 as the cap goes; ts-S17 last. Open for the top session: R-092 against picture 04
(ts-S3's hand-back). Owed list unchanged from D2's, plus ts-F3's server and page hook lines.

### Coordinator D6 (a helper of the top session), from 17:36 UTC

Description "orchestrate: tool screens build D6"; counting `"tool screens build D6"`; limit 14 M. Line 350 M (the top
session's word). ts-S5 confirmed landed (`_landed/ts-S5`, build 4afd394a; finisher counted 2.57 M by tokens-self, D5
wrote 2.38). Counted sum at 17:40 UTC: 268.2 + S5 finish difference 0.19 + D5 difference 0.19 + D6 0.6 = **about 269.2 M**.

Meter 17:39 UTC: five-hour 16 % (reset 22:30), week 73 %. Disk 75 GB free, memory 7.4 GB free; lander 17748 runs.

**ts-F5 started 17:41 UTC** (analyse, Opus, limit 8.4 M, step 4.7; copy `C:/rust-work/units/ts-F5` from 4afd394a by
`kit-unit start`; build folder target-ts-F3; Wasm pair rebuilt in its copy only, not committed; program on port 7465,
lane 2). Rule: 269.2 + 8.4 = 277.6 M, under 350.

| Unit | State | Tokens | Landed as |
|---|---|---|---|
| ts-F5 built screens on the live page | running | | none (changes nothing) |

**ts-F5 handed back 17:5x UTC at 8.81 M (limit 8.4): the page was not opened.** Its lane-2 start on 7465 exited at
once (lane 2's one-copy port 7450 is held by the owner's 20804); its lane-3 start was refused by the classifier:
"Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted
Actions]." Not retried; passed to the top session. Findings from the code (`findings/F5-built-screens.md`): **B1** no line
from a starter on two files to its children (layout/lines.rs `line_kind` compares file ids, the tree places by session);
**B2** a drag is walled at the picture's top-left and pushed by every fixed thing (logic/page.rs `drag_places`); **B3** the
old head and its letter codes beside the new head (front/index.html 241-248, `failFacts`). Crowding not measured: the
code wraps child rows 12 px apart where pictures 01 and 13 show one row of narrower boxes. The 20804 program still runs.

**The top session's word after his tt2-0012 ("it shouldnt be this fucking complicated to do"):** one copy of the
program, the page looked at where it runs. Order: (1) land B1 with the pictures' spacing, B2, B3; (2) ts-S23 at once
(builds into `C:/rust-work/ts-S23-program/`, suite and level 2; starts no copy for a page look; lane 1, no lane variable,
port 7449 free, its copy closed again); (3) two lines to "main" and wait: the top session starts the new program on 7463;
(4) **ts-F6, the pass of the two skills** (row `rust-plan/ts-F6.json`, analyse, Opus, 6 M) opens http://127.0.0.1:7463/,
starts nothing; findings `findings/F6-live-page.md`, shots `findings/F6-shots/`; (5) repairs of its breaking findings,
then the rest of the order.

Meter 17:55 UTC: five-hour 50 %, week 77 %. **Started 17:5x UTC:** ts-F4 lines by session and spacing (build-invariant,
Opus, 12 M; row refitted), ts-F8 drag anywhere (build-invariant, Opus, 8.3 M; the drag repair was first rowed as ts-F6,
renamed when the top session gave ts-F6 to the pass), ts-F7 one head (build, Sonnet, 5 M). Copies from 4afd394a. The
first starts of F4 and F8 were refused by the migration gate ("its prompt (or a brief it names) must name wasm-note.md
(skill N of step 5.9)"); started again with wasm-note.md named, as the gate asks. Copy `C:/rust-work/units/ts-F6` was made
for the drag repair before the rename and is unused. Rule: counted about 279 M (268.2 + S5 finish 0.19 + D5 0.19 + F5
8.81 + D6 about 1.7) + 12 + 8.3 + 5 = 304.3 M; with ts-S23 11, ts-F6 6 = 321.3 M, under 350.

| Unit | State | Tokens | Landed as |
|---|---|---|---|
| ts-F5 built screens (code reading; page not opened) | handed back | 8.81 M (limit 8.4) | none (changes nothing) |
| ts-F4 lines by session, spacing | running | | |
| ts-F8 drag anywhere | running | | |
| ts-F7 one head | running | | |

**ts-F7 one head landed 17:58 UTC as cfc5627d** (u/ts-F7 82bca75a): with the screens head loaded the old Now/History,
All sessions/Hooks, Narrower, Jump and clock are not drawn; failure facts name sessions by title. `glue/js/head.test.mjs`
3 tests fail before, pass after (static, no browser). Hidden, not replaced: History switch, All sessions/Hooks, Narrower,
Jump, clock, the place text (their keys still run). One FM-05 refusal of its own stray command, stopped. 1.24 M (limit 5).

**The top session's word after his tt2-0013 ("6 hours for a simple tool like this?? wtf"), replacing the order above:**
(1) S12, S4, S13, S21 now beside the repairs (S13 on the contract's planted data, not waiting for S4); (2) when B1, B2, B3
have landed, one short helper (build, Sonnet, 2 M) rebuilds the Wasm pair, renews the stamp, lands it, and makes the plain
release build into `C:/rust-work/ts-P1-program/`; one line to "main"; the top session puts it on 7463; (3) the look (row
`ts-F6.json`, analyse, Opus, 3 M) opens http://127.0.0.1:7463/ and writes `findings/F6-live-page.md`; its breaking points
small repairs at once; (4) when the four units and those repairs have landed, the same release build into
`C:/rust-work/ts-P2-program/`; (5) ts-S23 once, at the very end, lane 1.

Meter 17:59 UTC: five-hour 62 %, week 78 %. Memory 4.2 GB, disk 67 GB. **Started 18:00 UTC** from build cfc5627d, each on a
warm folder of a landed unit: ts-S12 (build, Sonnet, 11.9 M, target-ts-F2), ts-S4 (build-invariant, Opus, 9.9 M,
target-ts-F3), ts-S13 (build, Sonnet, 8.9 M, target-tr-U10; needs changed to S18 only), ts-S21 (build-invariant, Opus, 8 M,
target-tr-U9; needs F3 and F7: its index.html hook lines follow B3, which has landed). Counted at 18:00 UTC: 268.2 + 0.38
+ F5 8.81 + F7 1.24 + D6 5.58 = **284.2 M**; running limits 59 M: 343.2 M. **Does not fit 350 M:** still to come P1 2,
look 3, P2 2, S23 11, rest of S16 5.9 and the look's repairs: at least 367 M. Told to the top session at 18:00 UTC.

| Unit | State | Tokens | Landed as |
|---|---|---|---|
| ts-F7 one head | landed | 1.24 M (limit 5) | cfc5627d |
| ts-F4, ts-F8 | running | | |
| ts-S12, ts-S4, ts-S13, ts-S21 | running | | |

**The top session's word, 18:0x UTC: the line moves to 400 M counted; nothing waits (P1, the look, its repairs, the rest of S16, P2, S23 last).**

**Landed 18:23 to 18:27 UTC:** ts-F4 (B1 and the spacing) as ab9350fa, u/ts-F4 4a3eccad: a line goes by session, not file
(a record naming any file joined into the parent's session counts); a row of children stays one row while the page is
wide enough (boxes narrow 240 to 145 px, then the gap 26 to 9 px, then wrap; box to children 44 px, picture 13 shows 43);
fail-first tests 1, 2, 4 in fp_now_layers.rs fail on 4afd394a and pass (3, not-known starter, passes on both as a guard);
10.81 M (limit 12). ts-F8 (B2, drag) as 56c60007, u/ts-F8 53334d71: no top-left wall (drag and arrow keys); fixed things push
only at the drop; `Page::camera` held still while a box is held, refit on letting go; glue.js no longer scrolls after the held
box; `glue/tests/drag_anywhere.rs` 3 of 4 fail first, node `drag-scroll.test.mjs` fails first; two old wall tests rewritten;
one call outside its row in glue/src/lib.rs; one FM-02 refusal (`.skip(`), line rewritten; 8.70 M (limit 8.3). ts-S12
(screens 06 refused calls, 07 tokens) as 8920bf86 (u/ts-S12 3d9c64f4); 5.84 M (limit 11.9).
**Queued with the lander at 18:27 UTC:** ts-S4 (b0cde0cc; older, olderNotKnown, find filled; cache layout 7; 4 fail-first
tests; 10.90 M, limit 9.9; left `C:/rust-work/units/ts-S4-before`), ts-S21 (db9653bf; `reader::store_of` honours
CLAUDE_CONFIG_DIR for reader, server and watcher; /fail takes any hook name; index.html hook groups from the data; 2 fail-first
server tests; **server `a_hook_line_arrives_within_20_ms` fails, worst 26 ms with five cargo jobs running, not run on the
base**: the lander may undo it; not done: /open outside home; 7.98 M, limit 8; left `ts-S21-before`, `target-ts-S21-before`),
ts-S13 (ready file written; its builder still running at 18:27, 3.79 M of 8.9).

**Meter 18:27 UTC: five-hour 99 % (reset 22:30 UTC), week 82 %.** Nothing starts before the reset. Counted at 18:27 UTC:
268.2 + 0.38 + F5 8.81 + F7 1.24 + F4 10.81 + F8 8.70 + S12 5.84 + S4 10.90 + S21 7.98 + D6 9.6 = **332.5 M** of 400;
running S13 (limit 8.9). B1, B2 and B3 have landed: P1 is due.

**D6 returns at its window line, 18:28 UTC.** **Next, for the coordinator after D6 (after 22:30 UTC):** read the meter.
(1) See ts-S4, ts-S21, ts-S13 land (`_landed` or `_failed`; a failed one gets one finisher sized to what is left: merge
`build` in its own copy, its row's tests, ready file again; S21's 20 ms timing test run on the base too before judging it);
count S13 (`"tool screens ts-S13 the find screen"`) and record each (journal, own prefix). (2) **P1** (the top session's
order after tt2-0013): one helper, kind build, Sonnet, limit 2 M, described by what it builds ("build: tool screens ts-P1
release program of the landed head"; name PLAN.md step 6.1 and wasm-note.md or the migration gate refuses it): rebuilds the
Wasm pair (tool-screens/ts-S17/RESULTS.md lines 15-16), renews the stamp, lands it, and makes the plain release build into
`C:/rust-work/ts-P1-program/`; no suite, no level 2, no measures; one line to "main"; the top session puts it on 7463.
(3) Straight after the top session says it runs: **the look** (row `rust-plan/ts-F6.json`; analyse, Opus, limit 3 M; loads
ux-audit then design-review SKILL.md with Read; starts nothing; opens http://127.0.0.1:7463/, drags a box, steps the
layers, measures the smallest gaps against pictures 01, 12, 13, reads the head; `findings/F6-live-page.md` and `F6-shots/`;
if it cannot open the page, its first line says so). Its breaking points become small repairs at once. (4) The rest of
ts-S16 (row `ts-S16.json`; B3 and B1 have landed; also O on the key sheet and n over stopped sessions from ts-S15). (5) P2:
the same release build into `C:/rust-work/ts-P2-program/`, one line to "main". (6) ts-S23 last, lane 1 (no lane variable;
7449 free), as its row says. Line 400 M counted; say so before a unit that would cross it. Unused copy:
`C:/rust-work/units/ts-F6` (made for the drag repair before its rename to ts-F8).

### Coordinator D7 (a helper of the top session), from 22:31 UTC

Description "orchestrate: tool screens build D7"; counting `"tool screens build D7"`; limit 14 M. Line 400 M. Landed since
D6's table: ts-S4 (a0f07b30, 18:32), ts-S13 (75f1190a, 18:38; counted 4.66 M by tokens-self, hand-back said 3.3). Build head
75f1190a. **ts-S21 was undone (18:36), not on the 20 ms timing test:** the landing check failed server
`live::tests::a_second_start_on_an_unchanged_store_parses_no_transcript_again` (live.rs:946): the two starts' data differ in
the `find` value's place `at_ms` (…284 against …264). `find` came with ts-S4, which touched only the reader, so the lander ran
no server tests at its landing: the head itself most likely carries this failure (log
`.harness/landings/20261208T183257Z-ts-S21-44496/check_all.log`). Counted sum at 22:40 UTC: 332.5 + S13 4.66 + D7 0.85 =
**338.0 M** of 400.

Meter 22:34 UTC: five-hour 12 % (reset 03:30 UTC), week 84 %. Disk 40 GB free; memory 3.5 GB available (under the standing
brief's 4 GB: one cargo helper only until it frees; the S21 finisher waits for P1's build); lander 17748 runs.

**ts-P1 started 22:4x UTC** (build, Sonnet, limit 3 M, row `rust-plan/ts-P1.json`, step 6.1; copy `C:/rust-work/units/ts-P1`
from 75f1190a by `kit-unit start`; build folder target-ts-S0, the one the closing runs used; program to
`C:/rust-work/ts-P1-program/`). The first start was refused by the migration gate: "a migration helper starts with the
requirements in front of it: its prompt (or a brief it names) must name rust-best-practices (skill R of step 6.1)"; started
again with rust-best-practices named, as the gate asks. Rule: 338.0 + 3 = 341 M.

| Unit | State | Tokens | Landed as |
|---|---|---|---|
| ts-S4 | landed 18:32 | 10.90 M (limit 9.9) | a0f07b30 |
| ts-S13 find | landed 18:38 | 4.66 M (limit 8.9) | 75f1190a |
| ts-S21 store root, hook lines | undone 18:36 (second-start test, see above) | 7.98 M | |
| ts-P1 release program | running | | |

**ts-P1 landed 22:3x UTC** as 0775fd8e (u/ts-P1 79d32265: Wasm pair rebuilt, picture.stamp renewed, stamp test 6 of 6);
the release program stands in `C:/rust-work/ts-P1-program/` (four exes, 22:39 UTC); 0.30 M by tokens-self (limit 3).
One line to "main" sent: the top session puts it on 7463 in place of 20804. Record td7-0100.
**ts-S21 finisher started 22:3x UTC** (build-invariant, Opus, limit 4 M, in the S21 copy, folder target-tr-U9; merges build,
repairs the second-start test at its cause, runs the 20 ms test once alone; the first start was refused by the migration
gate: "must name wasm-note.md (skill N of step 5.9)"; started again with it named). Meter 22:37 UTC: five-hour 17 %, week
85 %. Memory 5.1 GB, disk 39 GB. Counted: 338.0 + P1 0.30 + D7 difference 3.46 = **341.8 M**; running limit 4: 345.8 M.
The look's row `rust-plan/ts-F6.json` refitted: needs ts-P1, limit 3 M.

**P1 runs for the owner (top session, 22:40 UTC):** 20804 closed; `C:/rust-work/ts-P1-program/session-tool.exe --port 7463`
started as process 50048, lane 1, his real store (23 sessions). It is now the owner's copy: never stopped, its folder never
touched. **Lane 1's one-copy port is held: ts-S23 runs in lane 2 (`SESSION_TOOL_LANE=2`) on port 7464.**
Meter 22:4x UTC: five-hour 20 %, week 85 %. **The look (ts-F6) started 22:4x UTC** (analyse, Opus, limit 3 M; row
`ts-F6.json`). The first start was refused by the design gate: "this start is design work (it names the skill ux-audit) but its
prompt and brief do not name the table (fp1-0003); name both, so the helper loads the table's skills for its case"; started
again with fp1-0003 and fp1-0002 named. Rule: 341.8 + S21 finisher 4 + look 3 = 348.8 M.
**ts-S16 started 22:5x UTC beside the look** (build, Sonnet, limit 5.9 M, row `ts-S16.json`; copy `C:/rust-work/units/ts-S16` from
0775fd8e, folder target-ts-S0): titles in place of codes, plus the owed lines (reload on `screens:seen`; O on the key sheet, n
over stopped sessions; picture 02's last-record time and side-chat line and picture 06's group titles only where the data holds
them, else listed as owed with the missing field). Meter as read for the look (five-hour 20 %, week 85 %; not read again in its
own message before this start). Memory 4.0 GB, disk 36 GB. Three helpers run (S21 finisher, look, S16). Rule: 348.8 + 5.9 =
354.7 M.

**ts-S21 landed 22:51 UTC as 9d662a94** (finisher d3d69776; record td7-0101): the second-start test failed on the head since
ts-S4 (find's read place carries the start's own time, as madeMs does; convert.rs:1065); the test now drops read places stamped
exactly madeMs, every other time still compared. The 20 ms test passed alone; nothing changed for it. Finisher 1.15 M (limit 4).
Counted: 341.8 + 1.15 = **343.0 M** (+ D7's difference at the next count); running limits: look 3, S16 5.9.

**The look (ts-F6) handed back 23:0x UTC: 4.96 M (limit 3).** `findings/F6-live-page.md`, `F6-shots/`. **The page as served draws
nothing:** ts-F7's `document.body.classList.add('scr')` (index.html:926) takes the head buttons' `.scr` rule (index.html:45): body
34 px, stage 0 px, "Error: frame: the stage 1836 by 0 is not a size" on every load (B1). Measured with that one CSS line put
right in its headless copy only: 0 boxes without a line at either layer (tt2-0010 not seen in this build); gaps 26 px side by side,
36 px between rows, no overlaps (wider than pictures 01 and 13); the failure mark or "›" drawn over the last line in 13 of 22
boxes; drags go past every edge, but the first drag zooms the picture 1 to 0.95 so the box jumps from the hand; B4, once, a drag
after the stage scrolled did not move; B2 the layer control always "1 of 2", "−" dead; B3 at 1000 px a list of 5 of 23, a joined
session twice; (d) "While you were away" not known though `stretch` is worked out; (e) Hand over 5178 px, Refused 1932, Away 805
wider than the window. Not run: axe, performance, the 11 scenarios (limit).

Meter 23:0x UTC: five-hour 32 %, week 86 %. Memory 5.2 GB, disk 31 GB. **Started 23:0x UTC from build 9d662a94:** **ts-R1**
(build, Sonnet, 5 M, row `ts-R1.json`, folder target-ts-F2: B1 first, B2, B3, (d), (e)) and **ts-R2** (build-invariant, Opus, 5 M,
row `ts-R2.json`, folder target-ts-F3: the held box under the hand, B4's cause, marks clear of text); ts-S16 still runs. Counted:
343.0 + look 4.96 + D7 difference 4.68 = **352.6 M**; running limits 5.9 + 5 + 5: 368.5 M; with P2 3 and S23 11: 382.5 M.

**Next, for the coordinator after D7:** read the meter. (1) See ts-S16, ts-R1, ts-R2 land (`_landed`/`_failed`; a failed one gets
one finisher sized to what is left); count each (`"tool screens ts-S16"`, `"tool screens ts-R1"`, `"tool screens ts-R2"`) and record
it (journal, own prefix). (2) **P2** as P1 was (row `ts-P1.json` copied to `ts-P2.json`, copy by `kit-unit start ts-P2`, build,
Sonnet, limit 3 M; prompt names rust-best-practices, wasm-note.md and PLAN.md step 6.1 or the migration gate refuses it; folder
target-ts-S0 once S16 has landed; program into `C:/rust-work/ts-P2-program/`; starts no copy); one line to "main"; the top session
puts it on 7463 in place of 50048. (3) **ts-S23 last** (row `ts-S23.json`, kind run, step 4.8, Sonnet, limit 11 M): **lane 2
(`SESSION_TOOL_LANE=2`) on port 7464** (the top session's word: lane 1's one-copy port is held by the owner's copy); suite, level 2
from the landed copy's own check set where a run helper may start it (else the main set, the refusal's words written down), the
measures of `tool-repair/tr-U15/FIGURES.md`; its copy closed again. Line 400 M counted.

**ts-S16 landed 23:1x UTC** (u/ts-S16 1a757d2a; record td7-0103): titles in place of codes in every old view, tips, statements,
sheet, toasts, place line, side panel, jump list (`cfg.titles`; code kept as the key); reload on `screens:seen`; O on the key
sheet; n and p stop at a stopped session with no report; `tests/titles_not_codes.rs` 4 tests. Owed: picture 02's last-record
time and side-chat line, picture 06's group titles (no field in `SessionSaid`). Not seen in a browser. **16.62 M against 5.9 M.**
Counted: 352.6 + 16.62 + D7 difference 1.26 = **370.5 M**; running R1 5, R2 5: 380.5; with P2 3 and S23 11: **394.5 M**, under
400 with 5.5 M of room; helpers have run up to 2.8 times their limits, so a unit over its limit can cross the line: say so to
the top session before ts-S23 if the counted sum then leaves under 11 M.

**ts-R2 landed 23:2x UTC** (u/ts-R2 476a8019; record td7-0104; 4.60 M, limit 5): the box jumped at the drop (refit to 0.95 kept
the first box's point, not the held one; glue.js now keeps the held point under the hand); **B4's cause:** the scroll-bar guard used
offsetX/Y, which Edge measures from the picture's corner on a box, so presses on a scrolled stage were dropped; now measured from
the stage's edge; cards.rs `now_face` shortens the last line by the chevron and mark. 3 fail-first tests.
**ts-R1 committed** (u/ts-R1 c83f6826; 5.59 M, limit 5): B1 body class renamed `scr-head` (index.html 232, 926), B2 `__tool.state()`
carries `view`, B3 a joined session listed once and the list follows the layer, (d) the head's away count rests on the stretch,
(e) `overflow-wrap:anywhere` on Hand over, Refused, Away. **Its landing stopped on a text conflict** in
`glue/js/page-parses.test.mjs` (23:06 UTC); **ts-R1 merge** started 23:2x UTC (build, Sonnet, limit 1.5 M; meter five-hour 44 %,
week 88 %). Counted at 23:3x UTC: 352.6 + S16 16.62 + R2 4.60 + R1 5.59 + D7 difference 3.70 = **383.1 M**; with the merge 1.5,
P2 3 and S23 11: **398.6 M of 400**. D7 at 12.69 M of its 14 M.

**Next, for the coordinator after D7 (replaces D7's earlier Next):** read the meter. (1) See `_landed/ts-R1` (or `_failed`: its
words to the top session; no second finisher without the top session, the line has 1.4 M of room); count `"tool screens ts-R1
merge"`; record it. (2) **P2** at once (row `ts-P1.json` copied to `ts-P2.json`; `kit-unit start ts-P2`; build, Sonnet, limit 3 M; the
prompt names rust-best-practices, wasm-note.md, PLAN.md step 6.1; folder target-ts-S0; program into `C:/rust-work/ts-P2-program/`;
starts no copy); one line to "main"; the top session puts it on 7463 in place of 50048 (the owner's copy now draws nothing until P2).
(3) **ts-S23 last**, lane 2 (`SESSION_TOOL_LANE=2`) on port 7464, as the earlier Next says. Its 11 M crosses 400 M if anything
before it ran over: say so to the top session before starting it, with the counted sum. Owed: picture 02's last-record time and
side-chat line and picture 06's group titles (no field in the data); ts-R1 and ts-R2 not seen in a browser (P2 then S23's shots).

**ts-R1 landed 23:4x UTC as 296471d6** (merge finisher faa592c7, both sides' page-parses tests kept; R1 merge tokens 0.31 M). D7 tokens 14.07 M.
Every repair of the live look's breaking points has landed on build 296471d6; the owner's copy (50048, P1) still draws nothing
until P2. **D7 returns here; the Next above stands, from its step (2), P2.**

**The top session's word after D7's return (23:10 UTC):** D7 finishes P2 and the start of ts-S23 itself, 4 M more (18 M in all); the
screens' line moves to 405 M. ts-S23 also opens http://127.0.0.1:7463/ once, reads the console, and says first whether the Now tree
draws and each screen opens from the head; one line to "main" when it is started; its hand-back goes to the top session.
Meter 23:1x UTC: five-hour 78 %, week 91 %. Disk 23 GB, memory 2.3 GB (under the brief's 4 GB; one builder alone, two jobs, because
the owner's copy draws nothing until P2). **ts-P2 started 23:1x UTC** (build, Sonnet, limit 3 M, row `ts-P2.json`, copy
`C:/rust-work/units/ts-P2` from 296471d6, folder target-ts-S0; stops if the disk would read under 21 GB). Rule: 384.8 + 3 = 387.8 M.
**ts-P2 landed 23:1x UTC as 9fdb4e1c** (u/ts-P2 0acbc3bc; stamp test 6 of 6); program stands in `C:/rust-work/ts-P2-program/`
(four exes); P2 tokens 0.50 M. One line to "main" sent. D7 tokens 16.96 M. Disk 22 GB.

**P2 runs for the owner (23:2x UTC):** process 24780, `C:/rust-work/ts-P2-program/session-tool.exe` on 7463 (answers 200); it is the
owner's copy now. **Meter 23:2x UTC: five-hour 88 % (reset 03:30 UTC), week 93 %: at the 85 % line, so ts-S23 was NOT started.**
Its copy is made: `C:/rust-work/units/ts-S23` from 9fdb4e1c by `kit-unit start`. D7 tokens 18.03 M. Counted: 388.2 M (+ D7's last
difference); ts-S23's 11 M fits under 405. Disk 22 GB: ts-S23 builds in target-ts-S0 and must read the disk before each build (20 GB stays free).

**Next, for whoever starts ts-S23 (after 03:30 UTC, or on the top session's word):** read the meter. ts-S23 (row `ts-S23.json`, kind run,
step 4.8, Sonnet, limit 11 M; the prompt names rust-best-practices, wasm-note.md and step 4.8, the table fp1-0003 if it names a skill):
copy `C:/rust-work/units/ts-S23`, folder target-ts-S0; the Wasm pair as landed by ts-P2 is current (stamp test only, no rebuild;
`checks/protected.sha256` is renewed only by a build-invariant helper); suite on the joined head; level 2 from the copy's own check set
where a run helper may start it (else the main set, the refusal's words written down); the measures of `tool-repair/tr-U15/FIGURES.md`;
its own program into `C:/rust-work/ts-S23-program/` run in **lane 2 (`SESSION_TOOL_LANE=2`) on port 7464**, closed again after; it
also opens http://127.0.0.1:7463/ once (the owner's copy, 24780: never stopped), reads the console, and says in its first lines whether
the Now tree draws and whether each screen opens from the head. One line to "main" when it starts; its hand-back goes to the top session.
**23:2x UTC: the top session's word "start ts-S23 now" came after P2 ran; the meter read again: five-hour 88 %.** Not started; the
figure sent to "main" (about 0.6 M per point this stretch, so 11 M is about 18 points and would reach 100 % mid-run). ts-S23 waits for
03:30 UTC or the top session's word with the meter in view. P2's page: the top session reports its body without the class that
emptied the stage; 25 sessions.

### Coordinator D8 (a helper of the top session), from 03:33 UTC on 9 December

Description "orchestrate: tool screens build D8"; counting `"tool screens build D8"`; limit 7 M. Line 420 M. Build head 9fdb4e1c; the owner's
copy is P2 (process 24780, port 7463). The look `findings/L1-running-copy.md` (23:21 UTC... 04:21 local) found three things.
Meter 03:33 UTC: five-hour 8 % (reset 08:30 UTC), week 94 % (reset 10 December 06:00 UTC; the owner said go on). Disk 81 GB, memory 9.8 GB.
**Started 03:3x UTC from 9fdb4e1c, side by side** (rows `rust-plan/ts-R3.json`, `ts-R4.json`, `ts-R5.json`; copies by `kit-unit start`):
- **ts-R3** starter of "orchestrate: session tool repair under the screen" (build-invariant, Opus, limit 4 M, step 5.9, folder target-ts-F1).
- **ts-R4** Find reachable at 1000 px and its key (build, Sonnet, limit 4 M, step 6.1, folder target-ts-F2).
- **ts-R5** boxes on a refresh with no new data, R-041 0 px; repair only if they move (build-invariant, Opus, limit 4 M, step 5.9, folder target-ts-F3).
The first starts were refused by the migration gate: "a build start pointed at the Rust workspace must name its step of
docs/program/monitor/round9/migration/PLAN.md ("step 1.2")"; started again with "PLAN.md step 5.9 / 6.1" written in that form.
Rule: about 391 + D8 1.05 + 3 x 4 = 404 M; with P3 3 and S23 11: 418 M of 420.
**ts-R4 landed 03:39 UTC as 70d101cc** (u/ts-R4 9dea7106; record td8; 1.22 M, limit 4): the old Jump control is hidden by `body.scr-head` at every
width once the screens head is drawn, so Find was in no head; now a button of the screens head's end group (glue/js/screens.js), Ctrl+K and Cmd+K
open it beside `/`. Not seen in a browser (P3 then S23). Counted: about 391 + D8 + R4 1.22.
**ts-R5 handed back 03:4x UTC, nothing to repair** (record td8; 4.32 M, limit 4): no box moves when no data changed: the same data laid out twice
0 px, refreshes after clock steps up to 15 s for 1 to 2 minutes 0 px; reads 30 s and 3 min apart moved no tree box, only the Hooks block 4.2 px
(its read-time text is wider; wall.rs place_block centres it), which is new data. The shift in the look was most likely its own "More layers" click
between the two screenshots (2 of 3 became 3 of 3). Copy ts-R5 clean at 9fdb4e1c, no ready file. Counted: about 391 + D8 2.54 + R4 1.22 + R5 4.32 = **399.1 M**.
**ts-R3 handed back at its limit 03:4x UTC, not landed** (5.78 M, limit 4). **Cause** (session ac010da2, reader run read-only on his store): line 1
of its transcript is a launch line naming the starter's first file; line 993 a later launch line naming both of the starter's files; the app's record
names the starter on its newer file. `starter.rs` 102-117 compared every later line with line 1 alone, so the starter's second file counted as another
starter: records_disagree. Two more faults kept the starter as two boxes: an older copy of the starter's app record (in an older folder of the app's
records) still names the first file as current, so `app_records.rs` 102 dropped the earlier-files list; `snapshot.rs` 1861 joined only files written
today. Repair written in the copy (starter.rs: a later launch line sharing a file with line 1 agrees and adds files; app_records.rs `one_per_session`,
newest copy, older copies' files become earlier files; snapshot.rs joins an earlier file whatever its day); two fail-first tests in
`tests/fp_starters.rs` (with and without app records), seen failing on the old code. Not yet run on the repair.
Meter 03:45 UTC: five-hour 31 %, week **97 %**. **ts-R3 finisher started 03:4x UTC** (build-invariant, Opus, limit 2 M: fmt, row tests, clippy,
commit, land). Row `ts-P3.json` written (needs ts-R3, ts-R4). Counted: 391 + D8 3.03 + R4 1.22 + R5 4.32 + R3 5.78 = **405.4 M**; finisher 2 and P3 3:
410.4 M; **ts-S23's 11 M would make 421.4 M, over the 420 M line: it waits for the top session's word.**
**The top session's word 03:5x UTC:** the line moves to **425 M**; ts-S23 may start after ts-P3 stands and the top session has put it on port 7463.
**ts-R3 landed 03:52 UTC as a6fe28ed** (u/ts-R3 bac1c57c, by the finisher). Meter 03:52 UTC: five-hour 35 %, week 97 %. Build head a6fe28ed carries
ts-R3 and ts-R4. **ts-P3 next** (row `ts-P3.json`, copy `C:/rust-work/units/ts-P3` by `kit-unit start`, build, Sonnet, limit 3 M, folder target-ts-S0).
ts-R3 finisher 0.45 M (fmt rewrapped four places; reader, truth 28, clippy clean; lander check 144 s). **ts-P3 started 03:5x UTC** (build, Sonnet,
limit 3 M, copy from a6fe28ed, folder target-ts-S0; disk 65 GB, memory 8.3 GB). Counted: 391 + D8 4.88 + R4 1.22 + R5 4.32 + R3 5.78 + finisher 0.45
= **407.7 M**; with P3 3: 410.7; with S23 11: 421.7 M of 425.
**Next if D8 stops:** see `_landed/ts-P3`, one line to "main" (the top session puts `C:/rust-work/ts-P3-program/session-tool.exe` on 7463 in place
of 24780); after its word, ts-S23 as D7's last Next gives it, its copy `C:/rust-work/units/ts-S23` first brought forward to the landed head (merge build).
**ts-P3 landed 03:58 UTC as 075c35a4** (u/ts-P3 ce208496, an empty commit: the rebuilt Wasm pair was byte-identical, stamp test 6 of 6; 0.41 M, limit 3).
Program stands in `C:/rust-work/ts-P3-program/` (four exes); one line to "main" sent. Copy `C:/rust-work/units/ts-S23` brought forward to 075c35a4
(fast-forward). Counted: **408.1 M** + D8's difference; ts-S23 waits for the top session's word that P3 runs on 7463.
**P3 runs for the owner (top session, 03:59 UTC):** 24780 closed; `C:/rust-work/ts-P3-program/session-tool.exe --port 7463` as process 13016, lane 1,
his real store (22 sessions, every starter recorded: 6 by him, 16 by a session, none not known). It is the owner's copy now: never stopped, its folder
never touched. Meter 04:0x UTC: five-hour 40 %, week 98 %. **ts-S23 started 04:0x UTC** on the top session's word (run, Sonnet, limit 11 M, step 4.8,
copy `C:/rust-work/units/ts-S23` at 075c35a4, folder target-ts-S0, lane 2 on port 7464, closed after; first one look at http://127.0.0.1:7463/ with
Find opened from the head and by its key). Its hand-back goes to the top session. Rule: about 408.7 + 11 = 419.7 M of 425.
