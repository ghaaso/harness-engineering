# Step 4 jobs (4-S1)

Made by `kit2 step4 prepare`. Each job is a real commit (4-OD1 to 4-OD3). The request is its message, word for word (`jobs/<id>/request.md`); the reference is its diff (`jobs/<id>/reference.diff`). The fixed folder is the parent's tree, exported with `git archive` and made read-only; for t1 every test file is taken out (4-no-tests). The baseline ran the whole check at the parent, offline: Go's `go vet` and `go test` in each module the commit touched (with the job's flags, 4-env); click's own tests with pytest. Its failures are set aside (part 9).

The held-out tests (4-heldout) are the test files the commit adds or changes (t1: every test file at the commit), kept in `<work>/<id>/heldout` and never in an arm's folder. Go runs whole test packages, so each held-out folder's test files are all the reference's. The functions counted are the test functions the commit adds or changes (t1: all of them; 4-heldout-count). Only those that pass at the reference can count as faults later. The parent's column shows what each job must change: most fail or do not build there, because they test what the commit adds.

The user's code (4-user-code) is a git repository with the history up to the parent only, checked out at the parent; its tree is checked equal to the parent's.

| job | language | kind | commit | parent | fixed folder | files | test files taken out | changed files | request words | baseline at the parent | held-out files | held-out functions | pass at the reference | at the parent: pass / fail / no build / other | user's code |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| f1 | Go | wide | `d9486934c` | `eee0fef63` | `de3e8c38a24c4c84` | 1234 | 0 | 22 | 73 | services/generation-service: tests pass (0 set aside) | 47 | 5 | 5 | 0 / 0 / 5 / 0 | 3171 commits, tree = parent's |
| f2 | Go | chain | `0c26458cc` | `9f3f32baa` | `6c29334f49103f97` | 1181 | 0 | 41 | 224 | pkg: tests fail (2 set aside); services/generation-service: tests pass (0 set aside) | 34 | 9 | 3 | 0 / 0 / 3 / 0 | 3100 commits, tree = parent's |
| f3 | Go | small | `978af273e` | `11cd985f3` | `decfb4608ddce68d` | 1500 | 0 | 3 | 88 | services/asset-service: tests fail (2 set aside) | 7 | 1 | 1 | 0 / 0 / 1 / 0 | 3745 commits, tree = parent's |
| e1 | Go | wide | `b9f96a0fd` | `36f9adb32` | `8696cbd95ff436af` | 134 | 0 | 13 | 38 | (root): tests pass (0 set aside) | 5 | 15 | 15 | 2 / 1 / 12 / 0 | 781 commits, tree = parent's |
| t1 | Go | wide | `3aaf147e3` | `a675c6b3e` | `4b485cd2dd942503` | 80 | 22 | 12 | 98 | (root): tests pass (0 set aside) | 21 | 764 | 755 | 755 / 0 / 0 / 0 | 853 commits, tree = parent's |
