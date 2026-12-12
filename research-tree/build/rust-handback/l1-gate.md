# l1-gate hand-back
Done: R0 run (baseline.json written, 10 of 13; C-027, C-041, C-044 "live page showed no data in 90 s" on today's tool, fixture 20261124T1708Z). Level 1 gate run on lane 1, target build: exit 1. Fails: C-004 (timeout 900 s), C-006 and C-011 (slowest frame 20.7/20.8 ms vs today 16.8), C-008 (file pane), C-013 (no Runtime.evaluate answer), C-024 (build.logFile null), C-027, C-029 (no live data). Then the run crashed: undici AssertionError assert(!this.paused), in the check's /live feed read; later checks did not run.
No check body changed. Result: C:/rust-work/units/l1-gate/L1-GATE-RESULT.md; commit in the copy; ready file empty. Working tree also carries run side effects (shots, snapshot.json) not committed.
No hook refusal. Tokens: not counted.
