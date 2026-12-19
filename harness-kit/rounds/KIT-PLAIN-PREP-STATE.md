Session 78b75a38
Cap 10 M tokens

# Preparing the timing of plain sessions on three large jobs: state (11 December 2026)

Started by the session local_048f2abc (the shared notes folder of that name). Kind analyse, Opus, effort high.
Nothing was downloaded, installed, built or run; no container started. The split measurement's files and run folder
were not touched. Finished 17:15 UTC.

## Deliverables (all written)
1. `research-tree/build/units/kit-plain/DOWNLOADS.md`: about 221 MB in all (base images 164 MB from Docker Hub; the
   end commits' pinned packages 57 MB from registry.npmjs.org and PyPI); 50 to 98 MB a job; only open jobs fetched.
   Sizes from public metadata (16:55 to 17:05 UTC), program and output in `units/kit-plain/sizing/`.
2. `research-tree/build/briefs/KIT-PLAIN-PACE-2026-12-11.md`: the brief for the session that runs it.
3. The cap (brief, section 8): 215 M for all three (expected 172 M: six runs at 0.405 M a minute, 159.8 M, plus 12 M
   for the coordinating session; times 1.25); one job alone 58 to 94 M; a job that turns out fast costs one run of
   about 8 to 13 M (6 to 25 M in the band).
4. This file; hand-over note `KIT-PLAIN-PREP-HANDOVER.md` in the shared notes folder.

## Written, not run (each to be tried by the running session; faults fixed there)
- `units/kit-plain/images/<job>/Dockerfile` (base images pinned by digest; Black's `requirements.txt`).
- `units/kit-plain/tools/`: `common.sh` (job table), `linux.sh` (the session's wrapper, logs each call), `prepare.sh`,
  `reference.sh`, `judge.sh` (network off), `make-context.sh`, `parse-jest.js`, `parse-junit.py`,
  `run-session-resume.mjs` (the split heads' stdin runner plus `--resume`), `predict-pace.mjs` (the added predictions).
- `units/kit-plain/jobs/<job>/env-note.md` (how the session runs commands; appended to the request).

## Choices made here, with reasons (rules 7 and 9)
- Session on Windows, job commands in a network-off container through a wrapper: the test by hand's way, the only
  plain session timed on this PC, so paces compare.
- The image holds the end commit's packages, the judge uses them: no network to install the session's own lockfile.
  Cost: the session can see the package names of the end commit (as in the test by hand). Said in the result.
- Node 10 for Vue core (no version named; its packages are of October 2018); Python 3.7 for Black (named by its CI);
  pytest 4.4.2, the last release before Black's end commit (the commit names none).
- Two runs a job (two runs of one job differed 1.83 times; the needed paces lie within that factor); one if the
  first decides the job out by pace; a third only if two straddle the needed pace; the packet's stop at 1.8 kept.

## Tokens
- 8.2 M at 17:14 UTC (counted from the transcript by `c2-tokens.mjs`, once a message id). No helper.

DONE
