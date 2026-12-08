# F5: the built screens on the live page (ts-F5, PLAN.md step 4.7)

Unit ts-F5 (analyse), started by coordinator D6. Copy `C:/rust-work/units/ts-F5` at `build` 4afd394a. No code changed, nothing committed.
Paths below are relative to `docs/program/monitor/round9/rust/` in that copy. Skills loaded first, in order: ux-audit, then design-review.

## Read first: what this pass could and could not do
- **Built:** the Wasm pair was rebuilt in the copy (glue, wasm32 release, 1 m 06 s; wasm-bindgen 0.2.130 into `app/src-tauri/front/wasm`). Then
  the release build of session-tool, server, reader and harness-hooks, with `WASM_STAMP_WRITE=1` (a release build stops on a stale stamp),
  in `C:/rust-work/target-ts-F3/release/`. In the copy, so `picture.stamp` and the pair are changed there and not committed.
- **Page not opened. The program did not start.** On lane 2 (`SESSION_TOOL_LANE=2 session-tool.exe --port 7465`, real store and fixture) it
  exited at once, before it served anything (`served false`; `taskkill` found no process 22264 / 43840). Likely cause: lane 2's one-copy
  port (7450) is held by the owner's program, process 20804 on 7463, which ts-S20 started with `SESSION_TOOL_LANE=2`. A second start on that
  lane passes on to the copy already running and exits. Process 20804 was not touched by me, but such a start may have sent it a
  "come forward" signal: the owner should know.
- **Refusal met:** the rerun on lane 3 was refused by the permission classifier: "Permission for this action was denied by the Claude
  Code auto mode classifier. Reason: [Destructive or Unwanted Actions]." I stopped that line and did not work round it.
- **So:** no screenshot of my own, no px measurement, no drag run, no console read. The verdict under ux-audit is **Incomplete**: there was
  no interaction and no Interaction Manifest. The findings below come from reading the code at 4afd394a and from ts-S20's screenshot
  `research-tree/build/tool-screens/ts-S20/shots/01-now-1870.png` (fixture, 1870 px, built at 2b2b2d87, three units older).
  Each finding says how it is known. The driver is ready to run: `scratchpad/f5/all.mjs` (CDP: layers 1..N at 1870 and 1000 px,
  boxes without an incoming line joined against `/data.json`, overlaps and gaps, overflowing text, five drags beyond the canvas, the head).
- Tokens: the brief's limit of 8.4 M was nearly used up by the time the build finished, so I stopped here.

## Breaking findings

### B1 (a) A box placed under its starter can be drawn with no line to it: the line test compares file ids, not sessions. Known from the code; not yet seen on data.
- **Where:** `crates/picture/src/layout/lines.rs:114-125` `line_kind`: `Known::Recorded{Starter::Session{id}} if *id == parent.id`. The child's
  starter comes from `starter_of` (lines.rs:96-99), which reads the state of the node's own file (`n.x` is the `rposition` of that file's
  id, tree/mod.rs:270). `started_by_you` (lines.rs:102-110) works the same way. The tree, by contrast, places sessions by *session*.
  In `boxes.rs:310-338`, `index` maps every file id to its first file on show (`heads`), and the parent is read from `latest_state` over
  all the session's files.
- **Why it leaves an orphan:** since ts-F1 (in this head) a starter that rolled onto a new file is named by its CURRENT file (e.g.
  `2b55d274`). The box of that starter stands at its FIRST file on show (`e3838c4f`, boxes.rs:18-22). So the child hangs under the right
  box (placed by `boxes::layers_to`, tree/mod.rs:298-303), but `line_kind` finds `2b55d274 != e3838c4f` and draws no line
  (lines.rs:946-959, `let Some(kind) = ... else continue`). The same applies to a child whose first file holds a different starter
  record than its latest file. This is the shape of his tree: the old top and the model build's top each run over two files, and seven
  sessions were started from them (F1-starters.md).
- **Repair (layout, build-invariant Opus):** `crates/picture/src/layout/lines.rs`. Take the line's kind from the session, not the file. A
  line is drawn when the child's box-root parent (`SessionNode::parent`, already worked out from the record) is `p`, and its kind comes from
  the starter of the child's latest file (`WorkBox::starter` or `boxes::latest_state`). `started_by_you` likewise from `n.work.starter`.
  Keep "no record, no line" (R-090).
- **Fail-first test:** `crates/picture/tests/fp_now_layers.rs`, new
  `a_child_of_a_starter_on_two_files_has_its_line_at_every_layer`. Session P is files P1 (earlier) and P2 (current), joined. Child C is
  `Recorded Session{id: P2}`, P is `Recorded You`. For layer 1..=N, decode `Layer::Lines` and assert a path with
  `data-from = s:<P tag>` and `data-to = s:<C tag>`. I expect it to fail today, at line 119.
- **Not established:** whether his real data at this head shows this. That needs the page run (driver above) and a comparison of
  `noLine` against `/data.json` `firstPage`.

### B2 (c) A dragged box cannot go left of or above the picture's top-left box. Every label, hook, fold and "You" stops it. Known from the code; drag not run.
- **Where:** `crates/picture/src/logic/page.rs:218-240` `drag_places`: `edge` is the least `x0`/`y0` of every box and fixed thing. When
  let go (`soft = false`, page.rs:973) a box beyond the edge is put back at it. While held it gives at most `WALL_GIVE = 60` px
  (page.rs:137). page.rs:241-245: every non-session hit box (`fixed`, page.rs:905-910: hooks, folds, labels, ops) pushes the held box
  aside (`way_off`). Places are clamped to ±`MAX_PLACE_PX = 20 000` (page.rs:44, 689-690).
- **The other side:** `apply_places` (layout/mod.rs:505-520) runs at mod.rs:549, *after* `lay_wall` (548). The hooks block and its
  lines are laid out from the tree before his move. Whether the camera's size (`out.bb`, and through it glue.js:126-133, which clamps
  scroll to `camApplied.w/h`) grows with a box moved past the right or bottom edge is **not measured**. If it does not, the box goes
  where the stage cannot scroll. "Limited in a space" fits both causes.
- **Repair:** `crates/picture/src/logic/page.rs` (build-invariant Opus, page logic): no top-left wall. Grow the picture's bounds to hold
  every placed box, and let `fixed` things push only while they overlap at the drop, not on the way. Plus `layout/mod.rs`: bounds after
  places.
- **Fail-first test:** in `page.rs` tests, beside `a_dragged_box_gives_at_the_pages_limit_...` (page.rs:1455). Drag a box to
  (-400, -300) and to (+3000, +2000) past the bounds, then let go. Assert its place equals the hand's, and that the next layout's
  `Picture.bb` contains the moved box. Today the first part fails at the edge clamp.

### B3 (d) The old head is still drawn beside the new one, with letter codes. Seen in ts-S20's screenshot (2b2b2d87); the code at 4afd394a is unchanged here.
- **Seen:** `ts-S20/shots/01-now-1870.png`. Two "Now" buttons: the new nav and the old `#pages` Now/History. The old `#views` All
  sessions / Hooks, "Narrower to Hooks", and "One session and Its files open from a box". The chips "3 sessions wait for you" and
  "Owner report, Window ceiling, Tier hook failed on STRM, MMSA, TMBP, MBTS, GAST, SC, TOT…" (codes, cut). "Jump" sits beside the new
  "Hand over". The head is two rows high.
- **Where:** `app/src-tauri/front/index.html:241-248` (`#clock`, `#pages`, `#levels` with `#views`, `#narrower`, `#where`, `#jumpb`,
  `#chips`); chips text at 509-518 (`failFacts` joins tags). The screens head is added beside them (`#screens`, `#screensEnd`,
  index.html:240, 248; `scrHead`, ~885).
- **Repair (page, build Sonnet):** `index.html` hides `#pages`, `#levels`, `#jumpb`, `#chips` and `#clock` when `screens.js` is
  loaded (the screens head carries Now, Find, Hand over). The failure chip says titles, not tags (`failFacts`).
- **Fail-first test:** a page check (node, headless Edge, under `migration/checks/`, build-invariant to add). With screens loaded,
  `#head` holds exactly one visible button named "Now", no visible `#views` or `#narrower`, and its text matches no
  `\b[A-Z]{2,5}\b` code.

## The rest (not breaking, or not established)
- (a) Boxes whose starter is not known, worked out or not on show stand as roots with no line, by design (R-090;
  `tree/mod.rs:730-763` `lay_rows` puts them below his boxes). To him they read as orphans. Whether any are left on his data after ts-F1
  needs the run. ts-F1 did not join `compact` records (handback/ts-F1.md).
- (b) Crowding, spacing rules (from code, not measured). Sibling gap `CG = 26` (tree/mod.rs:460), parent-to-row `CARD_GAP = 26`
  (464), wrapped rows `ROW_GAP = 12` (467), wrap indent `INDENT = 14` (462), `BOX_W = 240` (357). Fixed face room: `FACE_BAR = 34` +
  `FACE_UNDER = 70` (cards.rs ~1362). When a row of children is wider than the page they wrap under the parent's left line
  (tree/mod.rs:584-609), rows 12 px apart. Picture 13 has six siblings of about 145 px with about 9 px gaps in one row, and 01 has
  about 210 px boxes with about 15 px gaps. So the approved spacing is narrower boxes in one row, not wrapped rows. The px measure at
  each layer and at 1870 and 1000 px is owed (the driver writes it).
- (b) In ts-S20's shot "Under it: 1 stopped with no report · 4 finished" wraps over two lines inside the box. Its underline runs through
  the text (dotted, worked out), which reads as crowded.
- (e) The Layers control: in ts-S20's shot it is "– 1 of 4 +" with the count in a small blue chip, and "or the mouse wheel" floats
  far right of the tree. Picture 12 shows a plain "1 of 3" between bordered buttons.
- (e) "While you were away: not known ›" is a link to nothing known, on the first screen (ts-S20 shot).
- (e) The key `p` opens the plan view and also steps to the previous waiting box (two listeners, code-map Q4 i).

## What rests on the owner's own set-up
B1's shape (a starter on two files) comes from the desktop app rolling a session onto a new file (`priorCliSessionIds`). A terminal-only
user has no such records. The lane clash comes from his program running on lane 2.

## Owed
The run of `scratchpad/f5/all.mjs` (full path `C:/Users/User/AppData/Local/Temp/claude/s/568158708781/scratchpad/f5/all.mjs`) on a free
lane, or with 20804 closed by the owner. That run gives the screenshots and the px figures, confirms B1 and B2 on data, and gives the
ux-audit manifest. The program built in `C:/rust-work/target-ts-F3/release/`.
