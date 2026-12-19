# First page of the session tool: the build's plan

Written 2026-12-01, late evening, by helper P1 (analyse, Opus). Brief: `research-tree/build/briefs/FIRST-PAGE-PLAN-BRIEF.md`.
His words outrank this file and every other: `docs/program/monitor/round9/first-page-poc/OWNER-WORDS-2026-12-01-EVENING.md`
and `research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md` (point 10, truth, outranks the other nine). This is a plan only.
No unit starts before he has given his `approve:` on the lines in (b) and his `cap:` on (d).

Skills table: fp1-0003
Design case: build (for the build. The plan was written as "Design case: picture".)

**What gets delivered.** The Rust tool's first page, built as the approved picture (`first-page-poc/first-page.png`,
version 3 with the truth repairs B1 to B4), running live and covering his ten points. **When it is done:** every
first-page check in (c) holds; no check that held when the build started has fallen; ux-audit and then design-review have
each run once on the live page; and he has seen the screen at 1870 px and at 600 px.

**Where the tool is (measured).** The built tool lives on the local line `build`, in `C:/rust-work/units/_landing` (head
d38c7864, "land: merge u/l2-fin-close into build"). It is not on `bilal/build`: there, the picture crate has signatures
with empty bodies (for example `lay_rails(_tree, …) {}`). Every place cited below is on `build` at d38c7864. Paths are
relative to `docs/program/monitor/round9/rust/`. Level 2 is in place: the picture's logic is Rust compiled to Wasm
(`app/src-tauri/front/wasm/`). The page `app/src-tauri/front/index.html` (300,974 bytes on `build`) keeps the DOM wiring
and the status rule `D.stateAt`. Last runs: level 2 held 74 of 99 checks (l2-gate-4) and level 1 held 79 of 102
(`RUST-OWNER-REPORT-2026-12-01.md`). A full level run takes about 45 minutes (l1-gate-4: 2,761 s) [measured].

## (a) His ten points mapped to the code

| Point | What changes | Where (file:line, function) |
|---|---|---|
| 10 Truth as a type | A new crate `crates/truth` with no dependencies, built for native and for Wasm: `enum Known<T> { Recorded { value, place: Place }, WorkedOut { value, rule: Rule }, NotKnown { why: Why } }`. It has no `Default`, no `value()`, no `unwrap_or` and no `From<Option<T>>`, so the only way to the value is a `match` with an arm for `NotKnown`. A plain `T` cannot be made from a `NotKnown`, so code that treats "not known" as a value does not compile. A doc test marked `compile_fail` proves this (rustdoc, no extra crate). `Rule` and `Place` are enums: every rule the page names is in one list. Over JSON it travels as `{how, value?, place or rule or why}`. The mechanisms are borrowed: provenance of data, and "missing is not a value" (TOOL-REVIEW, "How it is to be enforced"). | reader `model.rs:180` `Session.parent: Option<String>` ("null when the parent is not shown") becomes `starter: Known<Starter>` and `status: Known<Status>`. Picture `layout/input.rs:106-111` `SessionState.state: String` becomes `Known<Status>`. `layout/tree/mod.rs:170`, `layout/mod.rs:172` and `layout/cards.rs:131` each turn a missing state into `"ended"` (`map_or("ended", …)`), which draws "not known" as a fact; they become `NotKnown`. `logic/query.rs:94-117` `overlay` writes "quiet" and "ended" as strings; it takes `Known<Status>` instead. Every drawn text goes through one `say(text, basis)` in `layout/draw.rs`, whose basis is the weakest fact the text rests on (SKILLS-RUN rule B4). A new `__tool.statements()` lists every statement with its basis and its record, for the check. |
| 2 Starter read from both records | The starter is recorded from the launch record in the session's own file, or from the app's record `spawnedFrom`. When both exist and agree, it is recorded with both places named. When they disagree, it is not known and both places are named: no disagreement was seen on 1 Dec, so this rule follows from point 10, not from data. A session he started is recorded as "you": it has no launch record and its first message is typed by him. Anything else is not known. Nothing guesses a starter. A starter that is not on show stays recorded ("started by X, not on show") and gets no line from him. | `snapshot.rs:301` `find_parents`: the fallback at `:310` (`rfind` takes the last session with the same title started within 60 s) is a guess drawn as a certain line. It is removed. `convert.rs:290, 380` (`shown_ids` drops a starter that is not on show, so the session lands under "You") is removed. `transcript.rs:626` reads only `via: "launch"`; `fork`, `clear` and `compact` are added (first-page-poc `README.md`, "What is recorded"), and `:630` `turnOrigin: "human"` is kept. A new `app_records.rs` reads `<LOCALAPPDATA>/Claude-Data/<profile>/claude-code-sessions/**/local_*.json` (as `first-page-poc/measure.mjs:3, 22-34` does) and finds the profile per user, not by this PC's name (R-052). The rule is ported from `first-page-poc/build.mjs:50-60` `starterOf`. Take-overs use the two named rules of `build.mjs:65-76`, marked worked out. |
| 2 Second files of one session merged | One session is one app record. Its files are joined by the app's `cliSessionId` and by the `fork` or `clear` record. On 1 Dec today's tool drew 7 boxes under him, and 1 of them was the second file of a session [measured, README]. | `snapshot.rs` session list (built per file today); `transcript.rs` (`derived-from`); `app_records.rs`. |
| 3 Five status words by named rules | The reader works out the status. The page's JS no longer does. The words are working, waits for you, quiet (work still runs under it), finished (archived, handed over, said done, or its starter finished after it), quiet (stopped a short while ago), abandoned, and not known when there is no record. The first rule that applies wins. The two times, 16 min and 50 min on 1 Dec, are computed from the data each read: 16 min is above all but two of the silences inside turns, and 50 min is the 95th percentile of pauses that were picked up again. The sample size is kept beside each. | Today the rule lives in the page: `front/index.html:224-235` `D.stateAt`, with `ENDED_FOR = 360` and "quiet" whenever there is no end (the long-quiet sessions he saw). A new `crates/reader/src/status.rs` ports `build.mjs:79-99`. `D.stateAt` then reads the reader's word. |
| 4 Layers | The first page shows one box per session he started, or whose starter is not known, holding everything that came of it. Opening a box shows what that session started itself, each again as one box. Boxes open one level at a time, with a path back (N11). | `layout/tree/mod.rs:151` `select_sessions`, `:243` `size_card`, `:305` `lay_rows`, `:440` `lay_cols`, `:468` `lay_tree`, `:485` `lay_all`; `logic/views.rs:222` `click` and `:181` `zoom_in` (open a box). |
| 1 A normal tree | Parent above, children below. When a window is too narrow, a row of children wraps under the same parent line, which keeps the tree's shape (no rails, no sideways scroll; R-009 as changed in (b)). | `layout/tree/rails.rs:12` `lay_rails` is no longer used for sessions. The wrap reuses the rule of `layout/wall.rs:454` `wrap_rows`. |
| 7 One view control | The four step buttons and "Narrower" become one switch "All sessions \| Hooks" (buttons with a pressed state), one step button "Narrower to Hooks", and one line of hint: "One session and Its files open from a box". The four views stay (R-002). | `front/index.html:175-176` (the buttons) and `:376-377` (their texts); `logic/views.rs:118` `set_level`, `:171` `wider` (their meaning is unchanged). |
| 8 Narrower | Every press either changes the page or says why it cannot. Today, with no session open, the button outlines the sessions for 1,800 ms (`AskPick`), which is what he saw as "nothing". | `logic/views.rs:44-60` `Effect` (`AskPick`, `Hint`); `logic/page.rs:256` `on_click`. |
| Hooks block | On the first page the hooks become one block: "Hooks, read <time>" with today's refused and failed counts, each marked by its basis (B3). Clicking it opens the Hooks view, where today's wall stays as it is. In view 0 the live arrows (R-004) go to the block, with labels that name the session, and R-005's limit still holds. | `layout/mod.rs:236-242` (`lay_wall`, `draw_wall` at every view); `layout/wall.rs:322` `lay_wall`, `:790` `draw_wall`. |
| 5 Dragged boxes | Pressing on a box moves it. Its lines follow, because they are drawn from the box anchors (`layout/hits.rs:61` `SessAnchor`), and the tree's structure stays the same. Pressing on empty space still draws the range box (R-013). Each box's place is kept by box id across a refresh, a change of view and a restart. A box that has focus also moves with the arrow keys (N12). | `logic/page.rs:38` `Drag`, `:268` `on_down`, `:279` `on_move`, `:300` `on_up`, `:48` `Key`; `crates/server/src/settings.rs:16` `load` and `:28` `save` (the page's settings in `%LOCALAPPDATA%/dev.harness.session-tool/page-settings.json`, FM-33). |
| 6 His place kept when the view changes | `glue/js/glue.js:131`, `if (jump) { d.stage.scrollTop = 0; … }`, is the jump to the top he saw, and `logic/camera.rs:69` `next_cam` fits a new camera on every jump. The fix borrows scroll anchoring (the browser's `overflow-anchor` mechanism): the thing he acted on, or else the first box in view, keeps its place on screen, and the camera is worked out from that anchor. The view, the opened box and his place also go into the address, so a reload keeps them (N13). | `glue/js/glue.js:131`; `logic/camera.rs:46` `fit_cam`, `:69` `next_cam`; `logic/page.rs:319` `config` (the start state). |
| 9 History with the same boxes | History shows the same boxes and levels as Now, drawn larger, with the clock. The status at a past time comes only from records dated by then. The app's summary and its archive flag only hold the latest state, so a rule that rests on them gives "not known" for earlier times. | `layout/tree/mod.rs:650` `draw_clock`, `:825` `draw_band`; `logic/clock.rs:164` `set_page`, `:198` `play_from`; `logic/query.rs:94` `overlay`. |

**The build-first findings of SKILLS-RUN.md, in its order.**
1. N15, the narrow pane. At 800 x 600 and at a width of 600 px, "You", the first box that waits for him and the count
   of waits can all be reached with no sideways scroll. Places: `logic/camera.rs:40` `max_width`, `:46` `fit_cam`, and
   the tree wrap above.
2. N18. The pop-up of a box that stands for a line of work names whose record it quotes: the box carries the first
   session's name and the latest session's word. Places: the pop-up built from `layout/cards.rs:11` `card` and shown
   by `glue.js`.
3. N10 and N21. A box grows with its name. Places: `layout/tree/mod.rs:243` `size_card` and `cards.rs:11` `card`.
4. N5. Detail opens on click and on keyboard focus, not on hover only. Places: `glue.js` (pointer and focus) and
   `logic/views.rs:222` `click`.
5. N11 to N14. A path back when a box is opened (`layout/mod.rs:140` `header`). A keyboard way to move a box (N12,
   above). His place in the address (N13, above). Real controls: the switch and the step button are `<button>`s, and
   every box gets an element that takes focus, with role button and a name (in the draw-list walker in `glue.js`).
6. N2. The button says where it goes: "Narrower to Hooks".
7. N6 and N9. One type scale and 16 px body text in the pop-up. Places: the styles in `front/index.html` and
   `layout/text.rs`. The checklist items of SKILLS-RUN section 3 go with this step: `lang`, `viewport`, an `h1`,
   `aria-hidden` on decorative shapes, and times in the machine's own time zone (`Intl.DateTimeFormat`). The picture's
   fixed +5 h is not carried over.

Impeccable's build items (added by the coordinator f0b21490, 2026-12-01 about 22:35): its critique ended with no breaking
finding and the picture unchanged; its nine build items, ranked, are I1 to I9 in
`docs/program/monitor/round9/first-page-poc/IMPECCABLE-RUN.md` (first: a box opens two ways with nothing to tell them
apart, his point 7 moved into the box; the count is not a path to the waits inside; no state for stale or failed data;
more than four choices on the first level; the layout breaks past six boxes in a row). The screen units carry them with
the SKILLS-RUN findings; the cap in (d) was not recomputed for them.

## (b) The changes to the SRS, each for his approve:

Section 10 of the SRS says only his `approve:` changes it. Each line below is the proposed new text.

- approve: R-001 reads: "The first page is a tree read top to bottom: him at the root, then one box per session he
  started, holding all that came of it. Opening a box shows what that session started, each again as one box, one level
  at a time. A line from a parent is drawn only where a record shows who started the session. A take-over that was worked
  out is a dashed arrow, with its rule given on demand. A starter that is not known is drawn as not known, never as a
  line from him. A box that waits for him carries the one accent colour. The hooks are one block on the first page and
  have their own view (Hooks)."
- approve: R-002 reads: "Four views: All sessions, Hooks, One session (or several), Its files. On the page they are one
  switch (All sessions, Hooks), one step button that says where it goes, and boxes that open One session and Its files.
  No control looks like another that behaves differently."
- approve: R-007 reads: "Lines are drawn only for 'started' (recorded), for 'took over' (worked out, dashed), for a
  failure, and for the picked file's links. The rest of R-007 stays." (A waiting box shows its accent; the dashed line
  back to him goes.)
- approve: R-008 reads: "Every session, hook, helper and part the data has at a given minute is either on the picture or
  one opening away. It is drawn, wrapped to another row, folded into a count, or folded into a box that says in words
  that work or a wait is inside. Floor: the union of what is drawn over every box opened one level at a time ⊇ today's
  set."
- approve: R-009 reads: "The picture is never drawn smaller than 0.95 of full size. When it would be, rows of boxes wrap
  under their parent, keeping the tree's shape with no rails, and what is left over scrolls downward. There is no
  sideways scroll. At 800 x 600 and at 600 px wide, 'You', the first box that waits for him and the count of waits can be
  reached. Smallest text ≥ 11.9 px."
- approve: R-013 reads: "Pressing on empty space and dragging draws the range box, as today. Pressing on a box moves the
  box: its lines follow, the tree's structure does not change, and its place is kept across a refresh, a change of view
  and a restart. A box that has focus moves with the arrow keys."
- approve: R-015 reads: "No control picks a session for him. One session and Its files open from a box. 'Narrower to
  Hooks' goes to Hooks; where a step cannot be taken, the page says why."
- approve: R-027 reads: "A session waits for him only when a record shows it asked him: its closing report carries an
  ask, or the app's summary of its last turn is blocked with a step for him. In either case no message from him came
  after it and nobody took the job over. The page marks the wait as worked out and shows the record under it. Floor: on
  the fixture, the set of waits equals the first-page oracle's set."
- approve: R-028 reads: "History is the same layered tree as Now, with a clock: the same boxes, drawn larger, one level
  at a time. The status at a past time comes only from records dated by then; otherwise it is not known. Today's
  History checks stay." (His point 9 is later than FEEDBACK-3's "ignore the history for now".)
- approve: R-031 adds: "One exception: the parent. Today's parent is guessed from the title where no launch record names
  one, and is empty when the parent is not on show. It is replaced by the starter with how it is known, judged against
  the first-page oracle (`first-page-poc/measure.mjs` and `build.mjs` run on the same fixture)."
- approve: R-041 adds: "A box he moved stays where he put it."
- approve: R-090 (new, from point 10): "The tool never shows as fact what it does not know. Every fact the reader gives
  and every statement the page makes carries how it is known: recorded (with the record's place), worked out (with the
  rule's name) or not known. In Rust this is a type, so code that uses 'not known' as a value does not compile. The three
  are drawn differently, and a statement takes the mark of the weakest fact under it. Floor: the planted cases are never
  drawn as fact, and 0 statements lack a record. Check: C-090."
- approve: R-091 (new): "A session with two files (fork or clear) is one session, joined by the app's record and by the
  fork or clear record."
- approve: R-092 (new): "Each session has one status word (working, waits for you, quiet, finished, abandoned, not known),
  set by the named rules of `first-page-poc/README.md` ('The rules'). The two times are computed from the data each read."
- approve: R-093 (new): "Changing the view, opening a box or a refresh never moves his place: the thing he acted on keeps
  its place on screen. The view, the opened box and his place are in the address."
- approve: R-094 (new, from point 8): "Every control either does something he can see or says why it cannot."

**The baselines that freeze today's layout, and how each is remade.** Each is remade only after the approve: lines above
are given (CHECKS.md 2.6: replacing `baseline.json` needs his approve). Following FM-01's rule, the expected values come
from JavaScript run on real files, never from the new code.
1. `checks/baseline.json`. C-021 (the set of things drawn) is remade with the union-over-levels rule. C-005, C-017 and
   C-018 walk the views through `#l2` and `#l3`, so they are remade with the new controls. C-027 (page height) and C-028
   (lines) stay as "no worse than today": fewer boxes should pass them [computed expectation, not measured].
2. `l2-sets.json` (made by `l2-baselines.mjs` from `layouts.mjs --sets`; its hash is in `checks/oracle.sha256`). This holds
   FM-01.picture's 88 element sets from today's `draw.js`. The view 0 and History sets are remade by check-side JS from
   the oracle's facts, using the rules of the approved picture: which boxes, lines, words and marks it draws, as
   `first-page-poc/draw.mjs` does. Positions are not compared, as today. The sets for views 1 to 3 stay.
3. The unit-test oracles of the picture crate: `crates/picture/oracle/expected/{tree,cards,lines,whole,group}.json` and
   `crates/picture/src/logic/oracle/{views,camera,query,clock}.json`, all made from today's `draw.js` and `app.js`. The
   cases that change are remade the same way. A test is replaced, never deleted, and the test count does not fall
   (FM-02.count).
4. `C:/rust-work/oracle/` with `checks/oracle.sha256` (today's reader output). It is kept for every field except the
   parent. The first-page oracle (starters, take-overs, statuses with their bases) is added beside it.
5. `layouts.mjs`, the 88 layouts. The narrow layouts that expect rails now expect wrapped rows (R-009).
6. C-002 (12 steps through `#l2`, `#l3` and `#narrower`), C-013 and C-015/C-016 (the narrow layouts). Whether C-013's
   press starts on a box is not checked here. If it does, the press now moves the box, so its start point moves to empty
   space.
7. `checks/shots/`: reference shots for a person, never pixel targets. They are retaken.
8. `checks/protected.sha256` (FM-02.hash) is renewed once at the end, as r58-0055 did.

## (c) Units

Every builder brief names the step, its skill files, its FM checks, a call budget and its token limit, and carries the
lines "Skills table: fp1-0003" and "Design case: build" (the design gate refuses a start without them). Each builder
works in its own copy and build folder, and lands on `build` with the landing scripts (FM-05). The coordinator does not
write code. Screen builders build with real screenshots: headless Edge at 1870 x 1050 and 800 x 600, taken at every
landing (rule 8).

Skill keys (PLAN.md): **R** rust-best-practices, **M** the Microsoft excerpt, **P** the Tauri knowledge patch, **N** the
local Wasm note. **B** means the base checks B1 to B4, with FM-02, FM-03 and FM-06, which every step passes. Limits are
1.5 times the expected figure: r57-0173's largest builder unit was 48.0 M against its median of 32.3 M, a ratio of 1.49.

| Unit | Files | Kind, model | Skills | Limit | Expected (basis) | Checks it must pass |
|---|---|---|---|---|---|---|
| F0 skeleton | new `crates/truth` (whole), plus types and signatures only in the reader (`model.rs`, new `app_records.rs`, `status.rs`), the picture (`input.rs`, `draw.rs` `say`, the box types) and the glue (`statements`) | build-invariant, Opus | R, M | 7.2 M | 4.8 M [measured: G1 of this round, an Opus unit that built one hook with 58 tests] | B; the `compile_fail` doc test; FM-16 (`truth` in `crates-allow.txt`, from F1a); FM-24.wasm; FM-25 |
| F1a oracle and truth check | `checks/make-fixture.mjs` (also copies the app's records), new `checks/first-page-oracle.mjs` (runs `measure.mjs` and `build.mjs` on the fixture with a fixed now), new `checks/truth.mjs` (C-090), `crates-allow.txt` | build-invariant, Opus | none (Node check code) | 9.2 M | 6.1 M [measured: RCHK2, PLAN.md step 0.4] | C-090 is made to fail on purpose (FM-01.breakit) on four planted cases: **parent not known** (a launch record naming an id found in no file); **parent hidden** (a starter recorded but not on show); **parent guessed** (two sessions with the same title within 60 s and no launch record, today's guess); **status not known** (no record after the start). Any of these drawn as a line, a word or a count without its "not known" mark fails. It also lists every statement from `__tool.statements()` with the record under it, and one without a record fails. FM-01.oracle |
| F1b baselines and page checks | the remakes listed in (b) 1 to 7; new C-091 to C-095: place kept (the box he acted on moves ≤ 1 px across Hooks and back, starting from a scrolled place); drag (a moved box keeps its place after a refresh, a change of view and a restart, and its lines end on its anchor); every press of Narrower changes the page or shows a reason; at 800 x 600 and 600 x 800, "You", the first waiting box and the count can be reached with 0 sideways scroll; every box and control can be reached with Tab, and a box moves with the arrows | build-invariant, Opus | none | 17.9 M | 11.9 M [measured: RCHK3, PLAN.md step 0.4] | FM-01.breakit on every new check; FM-02 (no check id dropped) |
| F2 reader | `crates/reader/src/{model,snapshot,transcript,convert}.rs`, new `app_records.rs` and `status.rs` | build-invariant, Opus | R, M | 48.5 M | 32.3 M [measured: the median Opus builder unit with its helpers, r57-0173; quartiles 18.5 and 38.0] | B; FM-01.data (every fact of today but the parent; starter, take-over and status equal the oracle's for every session); .breakit; .oracle; FM-04, 11, 12, 21, 22, 23 (the app keeps its records open); C-030, C-031 (as changed), C-035 (the app's records are never written), the reader half of C-090 |
| F3 tree and boxes | `crates/picture/src/layout/{tree/mod.rs, tree/rails.rs, cards.rs, lines.rs, mod.rs, wall.rs, draw.rs, text.rs}` | build, Sonnet (r57-0082: the design is settled, so picture work is build) | R, N | 26.1 M | 17.4 M [measured: l2-fix-planview-content, a level-2 picture unit, RUST-OWNER-REPORT (g)] | B; FM-01.picture (the remade sets); FM-04, 15, 24.wasm, 30; the page half of C-090; C-003, C-015, C-016, C-020, C-021, C-022, C-023, C-027, C-028 |
| F4 controls, place, drag | `crates/picture/src/logic/{views,page,camera}.rs`, `glue/js/glue.js`, `glue/src/lib.rs`, `app/src-tauri/front/index.html` (header, styles, `D.stateAt`), `crates/server/src/settings.rs` | build, Sonnet | R, N, P | 26.1 M | 17.4 M [measured, same basis as F3] | B; FM-15.calls, FM-20, FM-26.size, FM-29, FM-30, FM-33.port, FM-34 (if HTML5 drag is used); C-001, C-002, C-012, C-013 (as changed), C-091 to C-095, C-006, C-011, C-024 |
| F5 History | `layout/tree/mod.rs` (`draw_clock`, `draw_band`), `logic/clock.rs`, `logic/query.rs` | build, Sonnet | R, N | 21.0 M | 14.0 M [measured: the low end of a first builder helper, r57-0173] | B; FM-01.picture (History sets); C-003, C-005, C-006, C-014; C-090 on History (status at a past time) |
| F7 audit | `first-page-poc/BUILD-AUDIT.md` | analyse, Opus | fp1-0003 build case: **ux-audit** (SKILL.md, walkthrough-checklist.md, workflow-comprehension.md), **then design-review**, once, loaded with Read | 8.4 M | 5.6 M [measured: S1 of this round, five skills on the picture] | Clicks the live page in headless Edge with a profile of its own. Runs no script from the skill folders and downloads nothing (axe-core is not loaded). Breaking findings first, the rest listed |
| F8 gate | the Wasm pair rebuilt once; `protected.sha256` renewed; result files | run, Sonnet | none | 8.3 M | 5.5 M [computed: r58-0058's closing unit, 16.6 M for a rebuild, an install and three level runs, divided by 3] | `run.mjs --level 2` and `--level 1` (the levels share check bodies), one after the other on lane 1. Pass: every first-page check holds, and no id that held in the start's result files (`runs/last-level1.json`, `last-level2.json`, copied at the start) has fallen. Ids in `accepted.json` stay as they are |
| F9 repair | the files of the unit at fault | that unit's kind and model | that unit's | 21.0 M | 14.0 M [measured, r57-0173] | Runs only if F7 or F8 finds a breaking fault, with one round (rule 8); the unit's own checks |
| Coordinator | the build's state file | orchestrate, Opus | none | 18.0 M | 12.0 M [computed: about 70 calls at 0.17 M a call, the middle of the 140 to 200 K a call measured in RUST-DAY-INVESTIGATION] | none |

**Order, and what runs side by side.**
0. His `approve:` on (b) and his `cap:` on (d). Then the coordinator writes the units' rows into
   `research-tree/build/rust-plan/`, in the row format of `briefs/RUST-PHASE-A.md` ("Common"), and adds its own
   "Session" line to `RUST-TOP-STATE.md`. Without that line the unit gate and the floor gate do not hold its builders,
   because they act only on the session that file names. This step waits until the Rust move's closing step (session
   b680340f) has ended.
1. F0 and F1a side by side. F0 writes only `rust/` and F1a writes only `checks/`. The one file they meet on is
   `crates-allow.txt`: F1a writes it, and F0 runs FM-16 after F1a lands.
2. F2 and F1b side by side. F2 writes `crates/reader`. F1b writes `checks/` and the picture crate's oracle files, not its
   source.
3. F3 and F4 side by side, after F0 and F1b. Their files are disjoint: `layout/` against `logic/{views,page,camera}`,
   the glue, the page and `settings.rs`. They meet on two things. The module list in `crates/picture/src/lib.rs` is
   written by F0, so neither touches it. The Wasm pair is a built file that neither commits; F8 rebuilds it once. Each
   builds in its own target folder. Until F2 lands they test on the oracle's facts in the page's data shape (made by
   F1b), and their page half of C-090 runs after F2 has landed.
4. F5, after F3 (they share `layout/tree/mod.rs`) and F2 (it needs the status with dates).
5. F7, once, on the first working page with History in it. Then the coordinator shows him the screen at 1870 px and at
   600 px; the design gate refuses that show until ux-audit and design-review have been loaded. Then F8. F9 only for
   breaking findings.

At most two cargo builders run at once (24 threads, two builders at 8 jobs each, measured at level 1). The width at each
start is computed by r57-0414.

## (d) The build's cap

Expected: F0 4.8 + F1a 6.1 + F1b 11.9 + F2 32.3 + F3 17.4 + F4 17.4 + F5 14.0 + F7 5.6 + F8 5.5 + coordinator 12.0
= **127.0 M**. With the repair reserve F9 (14.0): **141.0 M** [computed from the measured bases above].

Limits: 7.2 + 9.2 + 17.9 + 48.5 + 26.1 + 26.1 + 21.0 + 8.4 + 8.3 + 18.0 = 190.7 M. With F9's 21.0: **211.7 M**.
This equals 1.5 x 141.0 = 211.5 M, rounded.

**Added by the coordinator (f0b21490), 2026-12-01 about 22:25: the trial's verdict, read.** `RUST-L1-STATE.md` lines
85 to 87: trial 1.1 (Sonnet, 5.44 M) "did not pass" by PLAN.md's rule (stopped by the FM-06 gate on 24 clippy lints); an
Opus retry took over. So plain Rust goes to Opus: F3, F4 and F5 are Opus units at 32.3 M each (r57-0173) [measured
basis]. Expected: 141.0 - (17.4 + 17.4 + 14.0) + 3 x 32.3 = **189.1 M**. Limits: 211.7 - (26.1 + 26.1 + 21.0) + 3 x 48.5
= **284.0 M** (1.5 x 189.1 = 283.7) [computed]. **The cap put to him: 284 M.** At 28.4 M a point that is 10.0 points of
the weekly meter; at 62 M a point, 4.6.

**Withdrawn by the coordinator (f0b21490), 2026-12-01 about 22:50, on his words of 22:45** (no Opus where Opus and Sonnet operate the same; FIRST-PAGE-BUILD-STATE.md): the trial stopped Sonnet on clippy lints and a loop-gate miscount, not on a fault of behaviour, so it shows no difference in quality. F3 to F5 stay Sonnet (build), with clippy in their loop. Expected 141.0 M, limits 211.7 M, inside his cap of 284 M (fp1-0012).

(P1's figure before the verdict was read:) **The cap to put to him: 212 M** [computed]. A sum of several units spreads less than one unit does (PLAN.md), so a
limit of 1.5 times the sum is on the safe side. These bases are measured spends, not plans: r57-0173's median was
already 2.8 times its plans, and r57-0188 found no fixed overrun factor. So no further factor is added.

Meter: at 62 M a point (r57-0173), 141 M is 2.3 points and 212 M is 3.4. At 28.4 M a point [computed: in
RUST-DAY-INVESTIGATION, 710 M moved the weekly meter from 0 % to 25 %], 141 M is 5.0 points and 212 M is 7.5. The
weekly meter stood at 35 % for all models at 22:00 (FIRST-PAGE-STATE). The two rates differ by about two times, so the
real rate is a fact to measure: read the meter before and after wave 1, and again between waves (CLAUDE.md rule 5).

## (e) What this plan does not cover

- No code was read beyond the cited lines. Whether other places in `front/index.html` work out or draw status or
  parent was not checked (a search for `parent` found only line 252).
- The starter, take-over and status rules rest on one day of data (1 Dec; first-page-poc README "Limits"). Nothing was
  abandoned or not known that day. The live build is their first test on another day. The app's record fields are
  undocumented and may change.
- Impeccable's critique had not ended when this was written, and its detector needs his approve: for the 24.3 MB
  engine. Its build items are not in (a).
- The verdict of level 1's Sonnet trial was not read here. If plain Rust was sent to Opus, F3 to F5 go to Opus at 32.3 M
  each, which adds about 48 M to the expected figure [computed].
- The known failing checks of levels 1 and 2 are not repaired. The gate judges that nothing fell, not that the level
  run exits 0. Level 3, live answer and stop (R-025) and R-051 are untouched.
- What R-004's arrows look like when they go to the hooks block in view 0 comes from the record (R-004, R-005 and the
  approved block). A still picture cannot show it, so the build is the first look at it.
- The `build` line has not been folded into `bilal/build`. Folding it is the Rust move's step, not this build's.
- How the app's records are found on another person's machine (R-052) is not tested: C-049 needs Windows Sandbox.
- Whether `Known<T>` crosses the Wasm boundary cheaply is measured by FM-15.calls in F4, not here.

Done: plan for the first page's build written: 10 points and 7 build-first findings mapped to rust/ on the build line, 11 SRS changes and 5 new requirements for approve:, 8 baselines with how each is remade, 11 units (9 always, F9 only on a breaking fault, plus the coordinator) in 5 waves, cap 212 M computed (141 M expected).
