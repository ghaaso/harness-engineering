# l2-fix-glue-page hand-back
Done (commit 8b421d5d in the copy, ready file empty): build.rs reads front/index.html and never writes it. The build stops if the page does not load /wasm/glue.js. It copies glue.js and planview.js from glue/js into front/wasm whenever they differ; front/wasm/.gitignore keeps those copies out of git. After the build, front/index.html is unchanged against build. The offline release build passes (3 min) and clippy is clean.
Oracle (lanes 4, targets.json put back):
- Held: C-081, C-082, C-083, C-086, FM-15.calls, FM-20.ready, FM-29.grow, FM-30.errors, C-042.
- Failed: C-084, "9 differences from the transcript" (time-order edges not drawn). C-085, "2 items missing from the step" (a command not shown; 25 s shown, 27 s in the transcript). Both are plan-view faults outside my files. C-013, "no answer to Runtime.evaluate". C-043, "no answer to Page.navigate".
Still to fix: main.rs's comment on PAGE still says "made from the tool's page".
Tokens: not counted; 27 calls.
