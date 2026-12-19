# F6: the live page on 7463 (ts-F6, PLAN.md step 4.7)

Page opened: yes, http://127.0.0.1:7463/ (process 50048, build 0775fd8e, 23 sessions), headless Edge, read-only (a guard blocked every POST, /outbox and /open; no box opened, no Stop, no Undo).
**Answer first: as served, the page draws no picture at all.** The head's button class `.scr` also lands on `<body class="scr">`, so the body is 34 px tall,
the stage is 0 px tall and the Wasm frame stops with "Error: frame: the stage 1836 by 0 is not a size" (shots 01, 02). Nothing can be stepped, dragged or seen.
To answer (a) to (e) anyway, I added that one CSS line in my headless copy only (`body.scr{height:100%;padding:0;border-radius:0;background:#fff}`)
and measured what he would see after that repair. With it: **0 boxes without a line** at either layer; boxes 26 px apart side by side, 36 px between rows,
no overlaps; drags go past every edge and the picture grows; the layer control's count is wrong and its "−" is dead; at 1000 px the list holds 5 of 23 sessions.
Verdict under ux-audit: **Fail** (hard gates: layout collapse and a console error on every load). Not run: axe, performance, the 11 scenarios, the
self-critique helper (the brief's scope and limit). Token limit 3 M was passed (4.4 M by tokens-self at the last count): written at that point and stopped.
Pictures 01, 12, 13 were not measured in px by me; the gap comparison below uses F5's reading of them.

Paths: page source `docs/program/monitor/round9/rust/app/src-tauri/front/index.html` (served file is byte-identical to 0775fd8e), glue `rust/glue/js/`,
picture logic `rust/crates/picture/src/`. Screenshots in `F6-shots/`. Driver: `C:/Users/User/AppData/Local/Temp/claude/s/568158708781/scratchpad/f6/`
(`all.mjs`, `drag2.mjs`, `keys.mjs`, `guard.mjs`; measurements in `run/*.json`).

## Breaking points

### B1. The picture is not drawn: `body.scr` takes the head buttons' `.scr` rule (shots 01 at 1870 px, 02 at 1000 px)
- Measured: `body` 34 px high (html 1000), `#mid` 0 px, `#stage` 1836 x 0; `#nodes > g` holds only "You" and Hooks; `#err` reads
  "Error: frame: the stage 1836 by 0 is not a size" on every load, at 1870 and 1000 px. The head itself is cut at 34 px. Hovering anywhere greys the whole body (`.scr:hover`).
- Where: `index.html:45` `.scr { border:0; background:none; height:34px; padding:0 12px; border-radius:8px; ... }` (the head buttons) and
  `index.html:926` `document.body.classList.add('scr')`, used by `index.html:232` `body.scr #pages, body.scr #levels, ... { display:none }`.
  Brought in by 82bca75a "Screens head: hide the old head's switches and letter codes (ts-F7, finding B3)", landed in 0775fd8e.
- This is why he saw a broken page; whatever he saw as "orphan nodes" before, this build shows no boxes at all.
- Smallest repair (page, build Sonnet): rename the body class, e.g. `body.scr-head` at 926 and 232 (or scope line 45 to `#head .scr`).
- Test that fails today: a page check under `migration/checks/` (headless Edge on a served copy): after boot `#stage.clientHeight > innerHeight / 2`,
  `#nodes > g[data-a^="s:"]` count > 0, and `#err` is empty. Today: 0, 2 nodes, the error above. A node-only form: no selector in the page's
  style sheets for a class that the page script puts on `body` (grep `.scr {` vs `body.classList.add('scr')`).

### B2. The layer control says "1 of 2" whatever is drawn; its "−" is disabled, so the mouse cannot go to layer 1 (shots 03, 04)
- Measured (with B1's line): Now opens with 22 boxes and 22 lines (every layer) while the control reads "1 of 2" with "−" `aria-disabled="true"`.
  "+" gives the toast "Every layer is on show". The keys and Ctrl+wheel do step: `-` gives 6 boxes / 6 lines and the toast "Layer 1 shows only the
  sessions you started"; `+` back to 22. The control's count stays "1 of 2" through every step, at 1870 and 1000 px (`run/keys-1870.json`, `keys-1000.json`).
- Why: `glue/js/screen-now.js:60-65` `layerOf` reads `state.view.layer`, but `window.__tool.state()` has no `view` key (its keys: page, live, m, clock,
  level, open, ... scale, scroll, rails, nodes, ...); so it falls back to the screen statement `p.layer` (`crates/picture/src/screens/now.rs:331`
  `layer_statement`), computed without the page's layer. The picture's own layer is `Page::layer_on_show` (`logic/page.rs:397`).
- Smallest repair: the glue's `state()` returns `view.layer = { at: page.layer_on_show(), of: page.layers_of }` (glue `src/lib.rs`, the state export),
  and the picture opens at `NOW_LAYER` as pictures 12/01 say.
- Test that fails today: `glue/js/screen-now.test.mjs` with a real `__tool.state()` shape (no hand-made `view`), or a page check: after `-`,
  `.lyr .cnt` reads "1 of 2" and after `+` "2 of 2"; today it reads "1 of 2" after both and "−" stays disabled at 2 of 2.

### B3. At 1000 px Now is a list of 5 of 23 sessions; the layer keys change nothing on it (shot 05)
- Measured: the picture is hidden (0 boxes on show), the list has 5 rows plus "1 report" and "1 finished session"; `-`/`+` change the hidden
  picture's lines (6 / 22) but the list stays at 5 rows. No child session (e.g. the 6 under "Harness architecture v2 design gaps") can be reached from it.
  The same session "Session tool Rust migration orchestration" is listed twice (1 of 6 steps, and 4 of 5 steps).
- Where: `glue/js/screen-now.js:96-113` `list(p)` draws the rows of the Rust screen `now` as read once, not the picture's layer;
  the duplicate is `sessions` holding both `e3838c4f` (STRM) and `2b55d274` (STR2, files `e3838c4f,2b55d274`): the tree joins them, the list and the Tokens screen do not.
- Smallest repair: `list(p)` re-reads the screen with the page's layer (B2's `view.layer`) and indents children; `screens/now.rs` rows skip a session whose id is a file of another session on show (as `boxes.rs` already does).
- Test that fails today: `crates/picture/tests` for `screens::now` on the real store's shape: a session whose first file is another session's id gives one row, not two; at layer 2 the rows include the children.

### B4. A drag after the stage has scrolled did not move the box (seen once; shot 08)
- Seen in `run/summary-fixed.json`: after a box was dragged up-left past the edge (stage then scrolled 523, 833 and scale 0.95), three drags in a row on
  "orchestrate-deep" (press at 879, 609, move to 1866, 996 and to 2800, 2000, release) left it where it was; it only took the focus frame.
  In a fresh load with the stage at scroll 0 the same drags all worked (`run/drag2-dr.json`). Cause not established; suspect the press point not
  turned into picture coordinates with the stage's scroll (glue.js pointer handlers). Test: in a page check, scroll `#stage` to (400, 400), drag a box 300 px right, assert its `translate` x grew by about 300 / scale.

## (a) Boxes drawn without a line to their starter
- As served: none drawn at all (B1).
- With B1's line, 1870 px: layer 1 of 2: 6 boxes, 6 lines, 0 without a line. Layer 2 of 2: 22 boxes, 22 lines, 0 without a line. All 23 sessions have a
  recorded starter in `/data.json` (`firstPage[].starter`), every starter is in the data; F5's B1 (starter on two files) shows its line: "Session tool Rust
  migration orchestration" (box `s:STRM`, files e3838c4f + 2b55d274) has its three children joined (`run/fixed-1870-layer1.json`).
- At 1000 px there are no boxes (the list, B3).

## (b) The smallest gap between boxes
- With B1's line, 1870 px, layer 2: side by side 26 px (design / orchestrate, `CG = 26`), between rows 36 px (Harness architecture / orchestrate-deep);
  layer 1: rows 36 px or more. No two boxes overlap; boxes 240 x 110 or 240 x 91.
- Against the pictures (F5's reading, not my px): 01 about 15 px between boxes of about 210 px; 13 about 9 px between six boxes of about 145 px. So the
  live gaps are wider, not narrower. What reads as crowded is inside the boxes: in 13 of 22 boxes the red warning mark or the "›" is drawn over
  the last line's text, by 5 to 11 px ("Wait for the usage reset at 23▲2 U›.", "Bring review brief current; re▲rt", "list t›."; shot 04).
  Where: the box's last line in `crates/picture/src/layout/cards.rs` is not shortened by the room the mark and the chevron take.
  Test: in `cards.rs` tests, a box with a failure mark and a long step line: the step text's right edge < the mark's left edge.
- The tree also runs one row of up to 6 boxes 240 px wide (1570 px), and a dark arrow from "orchestrate-deep" runs down into the "Harness architecture" box (shot 04).

## (c) Where a drag stops
- As served: nothing to drag (B1).
- With B1's line, fresh load, 1870 px: a box dragged to (1866, 996), (2800, 2000) and (-600, -500) went where the hand put it; nothing bounded it.
  The picture grew to hold it (1860 x 1750 to 3678 x 2692) and the stage scrolls to it (shots 06, 07). On the first drag past the right edge the whole
  picture zoomed out (scale 1 to 0.95), so the box jumped from under the hand (held at 1836, 982, lands at 1682, 949). F5's B2 (wall at the top-left) is not seen in this build.
  The one stop seen is B4.

## (d) "Not known" where the data has the fact
- "While you were away" in the head shows "?" and Now's block says "While you were away: not known ›", while `/data.json` `stretch` holds
  `{ how: "worked out", value: { from_ms: 1796753815536, to: now }, rule: "between your messages" }` and the Away screen itself draws from it (2929 characters).
  Where: `screens.js:153` takes the count from `screen().head[0]`; Now's `p.away` statement (`screens/now.rs`). Test: with `stretch` worked out, the head count and Now's away line are not "not known".
- Tokens: "No cap in its records" for six sessions: `sessions[].cap` is null in the data, so this is right. Refused calls: its 19 not-known marks are things no record holds (no later allowed call); right.

## (e) Other faults
- Screens wider than the window: Hand over overflows by 5178 px at 1870 (5841 at 1000), Refused calls by 1932, Away by 805 (shots 09 to 11): a long unbroken line sets the width. Where: the screens' CSS (`screen-handover.js`, `screen-refused.js`) lacks `overflow-wrap:anywhere` on statements.
- The head's failure chip is a single line of session titles cut with "..." (shot 04).
- "Open in the app" is a primary button that only says it is not connected (`screen-now.js:129`).
- Console: one 404 for /favicon.ico on every load.

## Interaction record (short)
1870 and 1000 px; per width: load, layer buttons and keys, Ctrl+wheel, screenshots per step; drags: up-left edge and beyond, down-right edge and beyond, back;
the head's five screens opened by click at both widths, console read each run. Steps 0.9 to 1.6 s apart (the drivers' sleeps).
