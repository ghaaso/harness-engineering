Session 32155de4
Cap 90 M tokens

# The units design by hand against a plain session: state

Brief: `research-tree/build/briefs/KIT-UNITS-TEST-2026-12-11.md`. Kind orchestrate, Opus 5.5 (`claude-opus-5-5`).
Design read as it stood at start: `docs/program/hypotheses/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md`,
modified 2026-12-11 17:00:40 +0500, SHA-256 9799e03b52144e4c7d9f9d95a46fe52b2d7cf2e0b1cff17692a9149e07f2f63c
(another session is bringing its figures in line with logs; this test reads that state).
Run folder: `C:/Users/User/Documents/projects/research-runs/kit-units-test-2026-12-11/`.

## Stage 0: the rule, written before any cut or row was looked at (2026-12-11)

Candidates: the eight jobs of the first packet (`research-tree/build/units/formula-paper/c2-packet/JOBS.md`) that have
a row in the count's per-job rows (`kit-sandbox/runs2/formula/fields/PIECES/rows.json`).
Expected plain-session minutes: the packet's own formula (150 + b n_s) / 60 at b = 4.2 s a place, the packet's lowest
band and the one nearest the measured 1.5 to 4 s a place of `C1-LOGS.md` (the measured figure, so the expected time).
Rule: keep the jobs whose expected minutes lie in 25 to 45; take the smallest; then the smallest from a different
codebase. Ties: fewer places first. If no two qualify: stop (a new job needs its request and judge built).

## Stage 0: candidates and the choice

Jobs of the packet with a row in `rows.json` (set "57"): black-pr11, black-pr01, hono-w5, hono-pr02, core-pr09 (the
three stretches hono-w1-3, core-w2-4, black-w2-4 have no row). Expected minutes at 4.2 s (from each `JOB.md`):
hono-pr02 31.8 (419 places), black-pr01 34.3 (454), hono-w5 35.7 (474), black-pr11 36.5 (485), core-pr09 36.9 (491).
All five lie in 25 to 45. Smallest: **hono-pr02** (hono). Smallest of another codebase: **black-pr01** (black).
The rows of the two, read only after the choice (set "57"; places counted on the whole change, tests included):
- hono-pr02: 626 places; optimistic reading 626 pieces of one place; safe reading 445 pieces, the largest 182 places (29 %).
- black-pr01: 493 places; optimistic 473 pieces, largest 6; safe 199 pieces, the largest 291 places (59 %).

## Missing on this PC for the two jobs' tests and judges (found 2026-12-11, before stage 1)

Each judge installs with the network on; here tests and judges run in containers with the network off, so the
packages must already be on the PC. Checked by running each end version in the local images `kitreal-hono:1`,
`kitreal-black:1` with `--network none`:
- hono-pr02: 1,082 of 1,085 lockfile packages are in `kitreal-hono:1`'s store (counted by `tools/lockdiff.mjs` in the
  run folder against the image's lockfile). Missing, from registry.npmjs.org: `vite-plus@1.0.0-rc.1`,
  `@voidzero-dev/vite-plus-core@1.0.0-rc.1`, `@voidzero-dev/vite-plus-linux-x64-gnu@1.0.0-rc.1`. Size: about 42 MB
  unpacked (the image's own 1.0.0 of the same three: 3.9 + 4.6 + 33 MB), less to transfer. `pnpm install --offline`
  stops on the first of them.
- black-pr01 (black of May 2021): fails at once on pytest 9 / Python 3.13 (`_pytest.store` gone). Needs a Python 3.11
  base image (`python:3.11-slim` from Docker Hub, about 50 MB compressed; only 3.12 and 3.13 are local, and pytest 6.2
  does not run on 3.12) and the 2021 requirements from PyPI: pytest 6.2.5 and its deps, pytest-mock, pytest-cases,
  pytest-xdist, pytest-cov, coverage, parameterized, click, appdirs, toml, regex, pathspec < 1, mypy_extensions,
  typing_extensions, aiohttp 3.x and aiohttp-cors (pre-commit and tox of `test_requirements.txt` too, as the judge
  installs the file): about 20 MB of wheels (an estimate from memory of their sizes, not measured).
- The next jobs by the rule are no better: black-pr11's end version also fails on pytest 9 offline (checked);
  hono-w5 is a 2022 yarn lockfile with no yarn cache here (not run).
Asked the session that started this one for the owner's word; stage 1 (no tests needed) goes on meanwhile, since its
stop rule can end the test without any download.

## Stage 1: how it is done by hand (written before the heads ran)

- The head works blind to the authors' change: the request, the base copy with the given tests, nothing else. The
  brief's (b) says to start from the pieces the count's program found; those pieces were computed from the authors'
  own diff, so handing them to the head (and through the units to the writers) would give the design arm the answer's
  file list, which the plain session does not get, and flatter its clock. The head therefore applies the same rule
  (a place depends on its neighbour's outline, not its inside; applied between units) to its own plan, and the
  program's rows are kept as the yardstick its cut is compared with afterwards.
- Unit size (D242): smallest unit = 3 x start / seconds a place. Measured (`C1-LOGS.md`): start 166 and 198 s,
  1.47 and 3.98 s a place beyond it, so 149 to 339 places; the design writes its band as 45 to 300. **The stop rule
  is applied at 45 places a unit, the design's own lowest figure**, so that no choice of mine ends the test; the count
  at 149 (the measured end most favourable to units) is reported beside it.
- A place: one top-level definition (function, method, class, type, constant, exported binding) created, changed,
  moved or deleted outside test files; one entry of a configuration file counts as one place.
- The head is one session (Opus 5.5, default effort, same settings as every measured session, run by
  `tools/run-session.mjs`). It writes `UNITS.json`, `SEAMS.md` and the seams as stubs, and builds the stubs:
  hono by a type check in `kitunits-hono:1` (built here from `kitreal-hono:1` with that image's later hono source
  removed: the later source holds this very change), whose installed packages are a later version's (offline install
  of this job's lockfile fails, see above), so the type check is approximate; black by a syntax compile in the local
  `python:3.12-slim` (black of 2021 cannot be imported offline), so its stub build checks syntax and names only.
- D244's check at the seam (behaviour checks written from the request by a session that writes no code, hidden from
  the units) and the look at each plan entry against the request: one more session a job after the head, timed.
- The machine was not quiet (the other session's three `kitreal-*` containers ran); the head's span is model time
  in the main and stage 1 is not one of the brief's timed stages, so it ran; said in the result.

## The owner's word on downloads (relayed by the positions session, 11 December)

Asked "approve: may the test of the new design download the test dependencies its two jobs need?"; answered "Yes, up
to 300 MB (Recommended)", the option reading: "These downloads, and the same kind for a replacement job if the cut
drops one: only test dependencies and base images named in the code bases' own requirement files, from the npm
registry, PyPI and Docker Hub, 300 MB in all at most." Conditions: running total kept below (name, version, source,
bytes); each download in its own folder or image; nothing from a download run outside a container; tests and judges
with the network off. Downloads wait for stage 1: if neither job cuts into four units none is needed.
Black's own files name Python 3.6 to 3.9 (its workflow matrix), so the base image is `python:3.9-slim` (the job's
own runtime; the list sent named 3.11 only because pytest 6.2 does not run on 3.12; 3.9 is the same kind and source).

### Downloads, running total

| name | version | source | bytes |
|---|---|---|---|
| (none yet) | | | 0 |

## Stage 1: results so far (heads run 2026-12-11 12:19 to 12:26 UTC, one try each)

| job | head span | tokens | places (head's count) | units (>= 45) | units at 149 | seams | stop rule |
|---|---|---|---|---|---|---|---|
| hono-pr02 | 223 s | 0.94 M | 328 | 4: 112, 50, 74, 92 | 2 | 3 (root vitest config alias and projects; lockfile importers written by the head; package conventions) | passes: run on |
| black-pr01 | 356 s | 1.46 M | 219 | 3: 70, 88, 61 | 1 | 7 (placement map and import directions, checked by AST) | fails: not run further |
| black-pr11 (replacement, next by the rule) | 29 s | about 0.1 M | about 10 (the authors' 485 is mostly a generated table) | 0: one connected change | 0 | none | fails: not run further |
| core-pr09 (replacement, next by the rule) | running | | | | | | |

- hono-pr02's head grouped seven adapter ports into four units to reach 45 places each; at the design's measured size
  (149) it would be two units. It wrote the shared root files itself (s1, s2), so no two units edit one file.
- The download for hono's three packages was refused here by this session's own permission check, the owner's yes
  having come through another session; to be asked of him directly in this session.
- core-pr09 needs 479 of its 754 lockfile packages (Linux x64), and Node 20; likely past 300 MB. Image
  `kitunits-core:1` built locally from `kitreal-core:1` with its later source removed (no download).
