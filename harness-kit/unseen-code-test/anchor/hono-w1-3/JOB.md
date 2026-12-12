# hono-w1-3: the anchor job

What it is: public Hono (https://github.com/honojs/hono), a small web framework. The job is its development from the 94th
commit to version 1.x, 2 June 2022 as the end: 266 commits, middleware (basic auth, JWT, caching and others), routing and
context features, fixes. It is a long mixed piece, not one task. Kind: places that need thought [assumed]. Well-known open
code: the models have probably seen it, so a session writes much of it from recall; read the pace below as a lower bound.

- Base commit `00adeb7bcb90761ab567b8b0cfd464e278eebdd5`, end commit `9da10ac44ba01b1c9f058a9deae6c94f56bbaf12`.
- Counted places outside test files: 646 [c] (counted on the whole union of the changes, not the sum of its windows, 1309).
- Whole check, the build and the test run in the image: 275 s [m] (the run here).
- Given tests: 29 files laid over the base tree (`given.txt`), 9 files removed because absent at the end (`removed.txt`).
- Tests that fail on the end commit itself: `known-failing.txt` (6 tests, all in the JWT file) [m]. Make your own with
  `node ../../tools/run/reference.mjs . <work root>`; it keeps this list, writes yours to `known-failing.new.txt` and prints
  the difference. A difference is yours to settle: the list that matches your image decides (copy the new one over).
- The test command needs a build first: Hono's tests load the built package (`dist`), so `yarn build` runs before jest
  (`build` in `job.mjs`). Without it whole suites fail to run.
- Image: Node 16, yarn 1, the end commit's packages (`IMAGE.md`).

The run measured here [m] (one run, the owner's Windows PC, 11 December 2026, Opus 5.5 at the default effort, plain
session, the tools of `tools/run/` in their earlier form):

- Wall time 1,012 s; 1.34 s a counted place, as (T - 150) / n [c].
- 8.60 M tokens, 85 turns [m].
- First edit after 488 s [m].
- Judge: FINISHED.

What this shows: a plain session did this stretch in about 17 minutes. Because Hono is well known, the writing was largely
from recall; the figure is a lower bound for code the models have not seen. Not tested here: another machine, another model
or effort, code the models have not seen.

DONE
