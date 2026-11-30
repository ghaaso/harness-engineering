# Level 3 gate result (unit l3-gate, PLAN row 3.2), build tip 1a7a7959

Command: `node run.mjs --level 3 --lane 1` inside checks/, target build. harness-hooks built in release
(`cargo build -p harness-hooks --release --locked`, exit 0, 38 s) into C:/rust-work/target-l3-gate;
targets.json build.hookBin set to its harness-hooks.exe. No settings, check body, floor or baseline changed.

## Exit code: 1 (the run process died within seconds)
Output: one FAIL line, then an unhandled Node error.
- C-024 did not run: "not built: no program log (targets.json build.logFile) to search for 'panicked at'" (the check's input is empty; same as level 1).
- Then node crashed: AssertionError assert(!this.paused) in undici Parser.finish / Socket.onHttpSocketEnd (the same crash as l1-gate, in checks/drive.mjs feed()). No PASS lines were printed.

## Did not run (the level 3 verdict for them is unknown)
Everything except C-024: C-030, C-031, C-032, C-033, C-035, C-040, C-041, C-046, C-047, C-048, C-049, C-050, C-051, C-052, C-063 (person),
C-070 and all FM checks of level 3 (FM-base.*, FM-01.* to FM-36.none, including FM-01.hooks, FM-08.hooks, FM-26.*, FM-28.pipe; 46 FM ids).
It is not known which of these ran before the crash, because the runner prints nothing for passes before the end.
The hook-specific checks (C-050, C-051, C-052) therefore have no result. Per the brief, stopped after the crash; no re-run.
Log: C:/rust-work/l3-run.log (not committed).
