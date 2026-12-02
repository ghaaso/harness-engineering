# The cut of fp-F2 to fp-F5 into units (fp-F0, 2026-12-01)

Made by fp-F0 (the skeleton writer) under `research-tree/build/briefs/FIRST-PAGE-WAVE-A.md`. The rows are in this
folder, one a unit, written by `make-rows.mjs` (which also prints the table). The coordinator copies them into
`research-tree/build/rust-plan/`, adds their PLAN.md steps and removes the parent rows fp-F2 to fp-F5.

**Expected figures.** expected_M = the parent's measured figure (FIRST-PAGE-ORCH.md (c)) x this unit's share of the
parent's work items: the (a) rows and the SKILLS-RUN / IMPECCABLE-RUN build items it carries, weighted 0.25 to 2.
limit_M = 1.3 x expected_M. No unit is over 6 M expected (the largest is fp-C2, 5.44 M).

| Parent | Parent expected | Units | Sum of units | Sum of limits (parent's limit) |
|---|---|---|---|---|
| fp-F2 reader | 32.3 | 8 | 32.30 | 41.98 (48.5) |
| fp-F3 tree and boxes | 17.4 | 5 | 17.41 | 22.63 (26.1) |
| fp-F4 controls, place, drag | 17.4 | 4 | 17.40 | 22.61 (26.1) |
| fp-F5 History | 14.0 | 4 | 14.00 | 18.20 (21.0) |
| All | 81.1 | 21 | 81.11 | 105.42 (121.7) |

| Unit | Parent | Kind, model | Expected / limit M | Needs to start | Files (writes) | Target folder | Carries |
|---|---|---|---|---|---|---|---|
| fp-R1 | F2 | build, Sonnet | 3.59 / 4.67 | F0, F1a | reader `app_records.rs` | target-reader | point 2, the app's records (read) |
| fp-R2 | F2 | build-invariant, Opus | 5.38 / 6.99 | F0, F1a | reader `transcript.rs`, `starter.rs` | target | point 2 starter from both records; point 10, no guess |
| fp-R3 | F2 | build, Sonnet | 3.59 / 4.67 | F0, F1a | reader `takeover.rs` | target-server | the two take-over rules |
| fp-R4 | F2 | build-invariant, Opus | 5.38 / 6.99 | F0, F1a | reader `snapshot.rs` | target-l1-gate-4 | second files merged (R-091); the 60 s title guess removed |
| fp-R5a | F2 | build-invariant, Opus | 4.49 / 5.84 | F0, F1a | reader `status.rs` (times, status_at) | target-l1-fix-base-lint | point 3, five words by named rules |
| fp-R5b | F2 | build-invariant, Opus | 2.69 / 3.50 | R5a | reader `status.rs` (changes) | target-l1-fix-base-lint | point 9, status at a past time |
| fp-R6a | F2 | build-invariant, Opus | 4.49 / 5.84 | R1, R2, R3, R4, R5a | reader `convert.rs`, `model.rs` | target | Session carries starter and status as `Known`; shown_ids stops dropping starters |
| fp-R6b | F2 | build-invariant, Opus | 2.69 / 3.50 | R6a, R5b | reader `lib.rs`, `main.rs` | target | read_all wiring; the reader half of C-090 against the first-page oracle |
| fp-P1 | F3 | build-invariant, Opus | 2.90 / 3.77 | F0 | picture `layout/boxes.rs` | target-A-skel-hooks | point 4 layers; I2 (data), I4 |
| fp-P2 | F3 | build, Sonnet | 3.87 / 5.03 | F0 | `layout/tree/mod.rs` (not draw_clock, draw_band), `tree/rails.rs` | target-l2-fix-layout | point 1 normal tree; N15, I5 wrap; N10, N21 |
| fp-P3 | F3 | build, Sonnet | 3.87 / 5.03 | F0 | `layout/cards.rs`, `layout/lines.rs` | target-A-skel-layout | point 2 lines; I1 (chevron), I6, N18 |
| fp-P4 | F3 | build, Sonnet | 3.87 / 5.03 | F0 | `layout/mod.rs`, `layout/wall.rs` | target-l2-gate-3 | hooks block; N11, I2 (path), I3 |
| fp-P5 | F3 | build-invariant, Opus | 2.90 / 3.77 | F0 | `layout/draw.rs`, `layout/text.rs`, `glue/src/statements.rs` | target-pv-view-2 | point 10 on the page: say, statements; I7, I9 |
| fp-C1a | F4 | build, Sonnet | 3.26 / 4.24 | F0 | `logic/views.rs` | target-fence | points 7 and 8; I1 (click half) |
| fp-C1b | F4 | build, Sonnet | 4.35 / 5.65 | F0 | `front/index.html` | target-inst | point 7 controls; N2, N6, N9, N14; SKILLS-RUN section 3; D.stateAt reads the reader's word |
| fp-C2 | F4 | build, Sonnet | 5.44 / 7.07 | F0 | `logic/camera.rs`, `glue/js/glue.js` | target-A-lanes | point 6; N5, N13, N14, N15 |
| fp-C3 | F4 | build, Sonnet | 4.35 / 5.65 | F0 | `logic/page.rs`, `server/src/settings.rs`, `glue/src/lib.rs` | target-l3-gate-3 | point 5; N12, N13 (page half), I8 |
| fp-H1a | F5 | build, Sonnet | 4.67 / 6.07 | P2 | `layout/tree/mod.rs` (draw_band) | target-l2-fix-layout | point 9, same boxes larger |
| fp-H1b | F5 | build, Sonnet | 3.50 / 4.55 | H1a | `layout/tree/mod.rs` (draw_clock) | target-l2-fix-layout | point 9, the clock |
| fp-H2a | F5 | build-invariant, Opus | 3.50 / 4.55 | F0 | `logic/query.rs` | target-l3-triage | points 9 and 10, status at a past time |
| fp-H2b | F5 | build, Sonnet | 2.33 / 3.03 | F0 | `logic/clock.rs` | target-win | point 9, playback |

**Kind and model.** Opus (build-invariant) only where the truth rule or a check lives: the starter (R2), the removal
of the guess (R4), the status rules (R5a, R5b), the reader's output and its oracle test (R6a, R6b), which boxes hang
from him (P1), `say` and the statements list (P5), and the status at a past time (H2a). The rest is plain code:
Sonnet (build), with clippy in its loop from the first compile. 9 Opus units (34.42 M), 12 Sonnet units (46.69 M).

**Order.**
1. Once fp-F0 lands: P1 to P5, C1a to C3, H2a and H2b may start (they code against fp-F0's types). Once fp-F1a also
   lands: R1 to R5a. That is 17 units at once; the cargo lane (capacity 6) spaces their compiles.
2. R5b after R5a; R6a after R1 to R4 and R5a; H1a after P2 (same file).
3. R6b after R6a and R5b; H1b after H1a.
Landing order, kept by the coordinator (the start gate cannot): P2, P3 and P4 land after P1; every picture, control and
History unit lands after fp-F1b (its remade baselines and oracle files); C1b after R6b (the page reads the reader's new
fields). "fp-F1b" means whatever units fp-F1a's cut makes of it.

**Files disjoint.** Every pair that may run at once writes different files. Shared files are split by function only
along a `needs` line: `status.rs` (R5a then R5b) and `layout/tree/mod.rs` (P2, then H1a, then H1b). The module lists
(`reader/src/lib.rs`, `picture/src/layout/mod.rs`, `glue/src/lib.rs`) already name fp-F0's new modules, so no unit
adds a module line; R6b, P4 and C3 own those files later for other reasons.

**Target folders.** No new target folder (disk). Each unit that may run at once with another has its own existing
folder, so no two compiles wait on one cargo lock. Units after a `needs` line reuse their predecessor's folder.
Folders first warmed on the hooks crate (target-l3-*) or other work are cold for `picture` and `reader`: their first
build is longer and the folder grows; the coordinator's rule (free disk at least 20 GB before a cargo start) holds.

**Build items assigned** (SKILLS-RUN.md and IMPECCABLE-RUN.md, first-page-poc folder, to the unit owning the files):
N2 C1b; N5 C2; N6 and N9 C1b (styles) and P5 (text.rs sizes); N10 and N21 P2; N11 P4; N12 C3; N13 C2 (address in
glue.js) and C3 (start state in page.rs); N14 C1b (buttons) and C2 (focusable boxes in the walker); N15 P2 (wrap) and
C2 (camera); N18 P3; SKILLS-RUN section 3 checklist C1b; I1 P3 (chevron) and C1a (what each click opens); I2 P1 (the
waits inside) and P4 (the count as a path); I3 P4; I4 P1; I5 P2; I6 P3; I7 P5; I8 C3; I9 P5.

**What fp-F0 fixed for every unit** (the types are fixed, FM-06; a unit that needs a change says so in its hand-back):
`crates/truth` (Known, Basis, Place, AppField, Rule, Why, Status, Starter, Statement, `not_sent`); in the reader
`model.rs` (LaunchVia, Launch, TakeOver, Threshold, StatusTimes, StatusChange, FirstPageFacts), `app_records.rs`,
`starter.rs`, `takeover.rs`, `status.rs`; in the picture `input.rs` (SessionState gains `status` and `starter`, both
`Known`, not sent by default), `layout/boxes.rs` (BoxId, WorkBox, BoxLevel, box_level), `draw.rs` (`DrawList::say`,
`statements`); in the glue `statements.rs` (`statements_json`, the `statements` export). Today's `Session.parent` and
`SessionState.state` stay until R6a and the picture units move their readers off them, so the build line keeps working
in between.
