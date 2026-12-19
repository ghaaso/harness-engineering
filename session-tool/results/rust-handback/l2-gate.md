# l2-gate hand-back
Done: server, reader and session-tool rebuilt offline from the copy (session-tool in target-l2-gate: target-inst's exe was held by a running process, not mine). targets.json points at the copy. `run.mjs --level 2 --lanes 4`: exit 1, 62 of 99 hold, 37 fail (2697 s). L2-GATE-RESULT.md committed 728e877a (checks/ folder), ready file empty.
Cause of most failures: the window build rewrote front/index.html from the tool page (page without glue); window.__tool.plan absent (C-081..086), no __wasm (FM-15/20/29/30). Also the page loads /wasm/glue.js, but front/wasm has only picture.js and picture_bg.wasm. File put back after the run.
Not done: plan-view screenshot (no plan view in the built program). kit-queue.exe copied into the copy for --lanes.
Tokens: not counted; about 70 calls.
