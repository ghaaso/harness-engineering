# l2-checks-2: hand-back

**Done.** `checks/l2-baselines.mjs` is built: freeze writes once and never replaces a record, the oracle line and its add work, the element lists record exists, and the frames runner runs each of its runs in a fresh process. Committed in the copy as df9c113d. The ready file lists the test.

**Tests.** `l2-baselines.test.mjs`: 0 of 3 passed on the skeleton, 3 of 3 pass now. I ran B1 (node only): it froze `C:/rust-work/oracle/l2-sets.json` (88 sets and 88 configs; sha 88abb485…) and added its line to `checks/oracle.sha256`. `run.mjs --only FM-01.oracle` passes.

**Not done.** B2 (`--frames --runs 3`) is a page run that needs lane 1 and a quiet slot, and the brief forbids page runs, so `l2-frames-today.json` and its line are still to come. The lander or the gate should run it.

**Hook refusal**, word for word, on a heredoc write of my own file that mentions CHECKS.md in a comment: "migration gate (floors and done): this command may write checks.md, which holds the migration's floors: a change needs a journal record with status owner ("owner: r57-NNNN" in the command or the brief)." I wrote the file with the Write tool. CHECKS.md was not touched.

**Tokens:** 1.14 M, 23 calls.
