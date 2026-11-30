# Level 1 gate result (unit l1-gate, step 1.6), build tip b3f61a5f

## R0: baseline (`node checks/run.mjs --baseline --target today`)
Exit 1. baseline.json was absent and is now written with 10 of 13 baseline measures (it never replaced an existing file).
Three measures did not run: C-027, C-041, C-044. Each: "the live page showed no data in 90 s".
Probe (today's server, fixture C:/rust-work/fixtures/20261124T1708Z, lane 1): the server reads the fixture (21 KB, 1 session in
live/snapshot.json) and the page is live with nodes 12, but the page state stays at sessions 0, calls 0 for 60 s. Not shown whether
the fault is today's tool on this fixture, the fixture (dated 24 Nov, session files older than the tool's window) or the check's wait.
The 13 baseline checks of level 2 still lack 3 numbers: baseline.json is incomplete until the owner decides (replacing it needs him, r57-0083).

## Level 1 gate (`node checks/run.mjs --level 1 --target build --lane 1`)
Exit 1 (the run process died with an unhandled error after about 40 min). FAIL lines:
- C-004 did not run: the page run stopped, timed out after 900 s; last line "minutes walked: 90".
- C-006 worse in slowest frame: Now at 10x slowest 20.7 ms vs today 16.8 (over 34 ms 0, missed refreshes 0 both); History at 60x 20.7 vs 16.8. The floor is "no slower frame than today in the same run" (a measured program shortfall, not a check fault).
- C-008 shows no heading without "#", no line numbers on lib.mjs, a folder lists no names (program: the file pane of the build).
- C-011 same slowest-frame shortfall with a pane open: 20.8 ms vs 16.8.
- C-013 did not run: no answer to Runtime.evaluate.
- C-024 did not run: targets.json build.logFile is null (the check's input is empty, not a program fault).
- C-027, C-029: live page showed no data in 90 s (the same symptom as in R0 against today: likely common cause, not the build alone).
- Then node crashed: AssertionError assert(!this.paused) at undici Parser.finish / Socket.onHttpSocketEnd (the /live event feed's fetch in checks/drive.mjs feed() read after the socket ended; an unhandled error in the check's own code path; no PASS lines were printed, the log holds only these FAIL lines).
No check body was changed. Full log: gate1.log, r0.log (not committed).
Not tested: checks after C-029 in order did not run (the process died), so the level-1 verdict for them is unknown.
