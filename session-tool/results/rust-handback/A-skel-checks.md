A-skel-checks: stopped at the token limit (4.12 M of 3.9 M).
Done: `research-tree/build/rust-plan/_page-runs.md` (baselines B1-B3, proof P1, gate G1-G4, quiet-slot rules, about 43 min); rows `l2-checks-1` (3.0 M), `-2` (2.4 M), `-3` (3.3 M); skeletons in `checks/`: `l2-sets`, `l2-baselines`, `l2-page` (`.mjs` + `.test.mjs`). No existing `checks/*.mjs` changed.
Tests: `l2-page.test.mjs` 0 of 4 pass on empty bodies (the oracle bites). `l2-sets` and `l2-baselines` tests not run (QUIET, then the limit).
Not done: those two runs. `checks/baseline.json` is absent (R0).
Refusals: (1) "migration gate (floors and done): this command may write failure-modes.md, which holds the migration's floors: a change needs a journal record with status owner ("owner: r57-NNNN" in the command or the brief)." That was a shell write of rows that only named the file; the rows were then written with Write. (2) "this command may write checks/l2-page.test.mjs; change the floor check with Write or Edit, so the hook can see that no check id is dropped." I did that edit with Edit.
Tokens: build-invariant: Rust A-skel-checks step 2.0 | calls 47 | tokens 4.12 M
