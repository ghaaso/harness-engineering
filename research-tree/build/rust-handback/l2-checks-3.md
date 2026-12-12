# l2-checks-3 hand-back

**Done:** commit 82f6710a on `u/l2-checks-3`; ready file lists `l2-page.test.mjs`. `l2-page.mjs` built; FM-15.calls and FM-29.grow judged in node; FM-01.picture reads the frozen sets; FM-01.breakit gains the picture break; targets `wasmLayoutCmd`, `wasmPkg` set. The tests now hold the floors (at most 3, equal to fresh, -0/NaN).

**Tests:** `l2-page.test.mjs` 7 of 7 pass (the 4 original tests failed on the skeleton). P1 on lane 1 alone, run against the l2-glue-2 release server (it embeds 730b95b8's glue and Wasm): FM-15.calls exit 1 on 'calls' (4 in a frame), exit 0 on the build (1). FM-29.grow exit 1 on 'stale' (empty), exit 0 on the build. FM-01.breakit exit 0 (5 caught). `--list` keeps every id.

**Not done:** G2 and G4 (gate).

**Hook refusals:** "FM-05: git stash … refused" (a `git stash list`; dropped).

**Tokens:** 9.03 M, 90 calls (over the 4.3 M limit).

## Landing repair

Done: build (de98c975, now one past b93d9424) merged into u/l2-checks-3 as 3334b32c; targets.json keeps build's hookBin, pluginDir, frontDir and the branch's _note, wasmLayoutCmd, wasmPkg; nothing else edited. l2-page.test.mjs: 7 of 7 pass. Ready file rewritten (the test path). No hook refusals. Tokens: 0.23 M, 9 calls.
