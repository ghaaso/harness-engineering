# l2-triage-run hand-back (step 2.4, cluster "running program and data")

Read: l2-gate's L2-GATE-RESULT.md, runs/last-level2.json, the lane logs of the run (%TEMP%/checks-lanes-1pFPcP: phase P
04:57 to 05:24 local, phase Q to 05:42), the check bodies (page.mjs, misc.mjs, data.mjs, drive.mjs, run.mjs), main.rs,
build.rs and the glue sources. The gate ran at fba7fa23; _landing was e43b8827 when briefed and is now 05f8017a
(l1-fix-window-net-2 landed). Every id below ran on lane 1 (the build runs on lane 1 only).

**No repair row written.** No cause is a fault of the Rust program in a file a row may hold. Each cause is one of these:
the overlap with another builder's starts, the glue page, a fix that landed after the gate's commit, or the check's
set-up. The one fault in the program's own output (C-047 e) is in front/wasm/, which l2-fix-glue-page holds.

## Per id

- **C-005, C-007: re-run. The overlap explains both.** They were the first two build starts of phase P (04:57, 30 s
  each, lane log `log-checks-41088-p1.txt` lines 2 and 3), and C-008 onward answered with the same exe and arguments.
  The empty "()" means the program printed nothing and exited. main.rs `let Ok(single) = TcpListener::bind(single_addr())
  else { ... return Ok(()); }` (line 237): a start that finds port 7449 held exits at once, silent, with exit code 0.
  window-net-2's test starts held 7449 then (RUST-TOP-STATE, 87b3053e note). Not a program fault, but the silent exit is
  why the check could only say "()". A line on stderr there would name the cause next time. That is main.rs: not a row.
- **C-006: re-run after l2-fix-glue-page. It is a consequence of the glue page.** Now at 10x had slowest 20.9 ms against
  today's 16.8. History and 800 x 600 held. At the gate build.rs had rewritten front/index.html from tool/index.html (build.rs
  line 29, main.rs `const PAGE = include_bytes!("../front/index.html")`), so the "build" page was today's JavaScript page.
  Both sides drew the same code. The difference is the host: today's page ran in headless Edge at about 60 Hz, the build's in
  the WebView2 window at about 144 Hz (l1-gate-2: 1551 frames against 543). The window was out of sight since l1-fix-quiet-window.
  Level 1 failed the same way (20.7/20.8 ms, l1-gate.md). If it still fails with the Wasm page, triage it then.
- **C-012: re-run after the glue page. The cause is the set-up or the window, not the page.** Only part b fails (0| where 1|
  is wanted). b is the one wheel at the far right of the stage (`farR = [sg[2] - 40, ...]`, page.mjs line 205, about x = 1830).
  The checks emulate 1870 x 1050 (drive.mjs line 217, `Emulation.setDeviceMetricsOverride`), but the window is 1600 x 1000
  (main.rs `WIDTH`/`HEIGHT`). Since quiet-window it is also placed left of every monitor. A wheel event beyond the real view
  is most likely dropped. The same check held at l1-gate-2 with the window on screen (b 1|). This is not proven: another
  unit's session-tool.exe held 7419/7449/9342 during this triage, so no probe was run. The re-run should log
  `window.innerWidth` beside b. Either fix is outside every row: the window size or placement is in main.rs, and setting the
  window bounds is in the driver (drive.mjs).
- **C-025: re-run after the glue page. It is a consequence of the glue page and a host-dependent measure.** 6 arrows in the
  air against a cap of 4. The page was today's JavaScript. The count samples after `later(2)` and `later(3)` animation frames
  (page.mjs line 476), so a 144 Hz window samples at other replay instants than headless Edge at 60 Hz. The same check gave 4
  in the window at l1-gate-2 and 6 in the window on 30 Nov (A-lanes.md). If it still fails with the Wasm page, the check's
  set-up needs its owner. It is not a Rust fault.
- **C-033: no row. The program is right; the set-up fails.** At the gate (fba7fa23) l1-fix-measure-ref was not yet in (it
  landed as d62093ab after it), and 201 is exactly its pre-fix count. The capped count is 201: `contains` stops after 200.
  At the tip it fails again with 201. measureCmd measures the live main checkout and home (targets.json), and the stored
  tool/data files are a snapshot of d72b5862. Files added to the main checkout since then shift the position-compared lists:
  `links.parts.doc:briefs[59].file: "…/KIT-SPEED.md" not "…/LEARNING-COMPILE.md"` (KIT-SPEED.md is untracked and new).
  Test run: today's links.mjs and rw.mjs (copied to scratch) and reader.exe measure, run at the same moment, gave
  **0 missing**. A repair belongs to the check's set-up: a frozen tree for measureCmd, or both sides measured in the same
  run. That needs the owner's record like r58-0051. Reported, not edited.
- **C-046: re-run. l1-fix-window-net-2 covers it.** d is the 2 connections to 40.100.7.128, from WebView2's OneAuth/WAM sign-in
  to Microsoft's account servers. That fix (d9d65cbe, ACCOUNT_FEATURES in main.rs) was not in fba7fa23. It landed as
  05f8017a, and its oracle C-046 passed.
- **C-047: no row. Two causes in held files, one check that predates a ruling.**
  - a: the owner approved `$.session.id` in r58-0049, but `modFaults` in misc.mjs still refuses it. A build-invariant edit
    with that record is needed (FM-02). Reported.
  - e, the identifier: it is "measure", found inside the word "measured" in picture.js line 213. wasm-bindgen copied a doc
    comment there from rust/glue/src/lib.rs line 1290: "…the events and the measured links.".
  - e, the name section: front/wasm/picture_bg.wasm was generated without `wasm-bindgen --remove-name-section`.
  - Both e causes are in front/wasm/, which l2-fix-glue-page holds. Fold them into that row or into one after it: reword
    line 1290, then regenerate with `--remove-name-section`.
  - Warning: once glue-page puts glue.js in front/wasm, e will also find "inside" (a comment, line 4) and "schedule". glue.js
    line 321 is `window.__tool.schedule`, which R-030 requires and C-025/C-026 call. C-047 e and R-030 conflict there. That
    needs a ruling on the check, not code.

## Re-run list (after l2-fix-glue-page lands; build at or after 05f8017a)
`node run.mjs --level 2 --lanes 4 --only C-005,C-006,C-007,C-012,C-025,C-046`, with no other copy of session-tool.exe
running (7449 free) and SESSION_TOOL_WINDOW=background. C-033 and C-047 stay failing until their set-up and front/wasm
items above are done.
