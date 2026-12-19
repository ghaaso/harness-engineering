# l1-fix-quiet-window hand-back
**Start the program quietly with `SESSION_TOOL_WINDOW=background`.** The window opens wholly off every monitor, never takes focus or the foreground, has no taskbar button, and a second start does not bring it forward. The page still draws (242 frames a second, screenshot not blank) and the debugging port works. Without the variable it opens as before. The checks set it themselves (run.mjs and the env in targets.json). Committed a1de09d5. target-inst rebuilt offline (exe and installer).
Tests: cargo test 4/4; fmt and clippy clean; run.test.mjs 10/11 (C-081..086 not in the registry, not this change).
Page run (`--only C-001,C-043`, slot 1): the same as gate-2. C-001 timed out at 900 s; C-043 got no answer to Page.navigate. 397 window samples: none on screen, none in the foreground. Label run through kit-queue, not `--lanes` (the copy has no kit-queue).
Found: each build of the window rewrites front/index.html from the tool page, which undoes l2-glue-2's page. I put back the committed file.
Tokens: 5.08 M, 63 calls. That is over the 1.6 M limit.
