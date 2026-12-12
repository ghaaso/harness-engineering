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

## Stage 1 closed (12:40 UTC)

- core-pr09: head 360 s; 465 places; 3 units by package (165, 135, 165); stop rule: not run further. No other job of
  the packet qualifies, so the test goes on with **hono-pr02 alone** (said in the result).
- hono-pr02 download done with the owner's direct yes in this session: 3 packages, the store grew 35,166,963 bytes
  (image `kitunits-hono:2`); `kitunits-hono:3` adds offline settings (no download). Running total: 35.2 MB.
- Judges: the packet's judge passes the untouched base (its root test command does not run the adapters' tests, at the
  end commit too: 5,261 tests either way). Added judge 2: the 14 given test files under a judge-owned vitest config.
  Base: judge 1 FINISHED, judge 2 NOT FINISHED; authors' version: both FINISHED (134 tests). Finished = both.
- Offline, pnpm cannot regenerate the lockfile (needs registry metadata); both arms are told the same, and the head
  had already written the lockfile entries as seam s2.
- Seam check and look (D244 at the seam): one session, 214 s; 94 checks written (`SEAMCHECK/check.mjs`, hidden from
  the units), 20 passing on the plan alone; no seam found wrong; two gaps (adapters' own test script and tsconfig
  types) left to the units.
- `research-tree/build/units/kit-fields/PREDICTIONS.md` SHA-256 94dcd87a405fa1f288b72a8370ff06d98b595d9eeb5f1184386896b7477c93c5
- Tokens after stage 1: 27.08 M counted (this session about 22 M of it; heads 2.5 M; seam check about 0.8 M).
- Price of the rest: plain session 13 to 34 M (0.84 M a minute as the teammate's run, 15 to 40 minutes); four units
  12 to 30 M; mending 2 to 10 M; this session about 10 M; 37 to 84 M against 63 M left. Each once, as planned; a
  stop with "cap:" if a stage would pass it.

## Stage 2 to 4: ready (12:50 UTC), waiting for the quiet machine

- Copies: `s/hono-pr02/plain` (base + given tests), `u1` to `u4` (the head's seams commit), `accepted` (the landing's
  accepted work). Prompts: the request word for word, "(none)" known failing, the same environment note for both arms;
  the units' prompts add their piece, write set and SEAMS.md (`tools/unit-prompt.mjs`).
- Width: four units at once (the cut's four; 12 cores and 31 GB carry it: a unit's container test takes about 1 to
  2 GB and a minute; ORCHESTRATION section 2's smallest resource is the cut itself).
- Landing: `tools/land.sh` (D245, one unit as it ends: its diff from the seams commit applied to the accepted work,
  writes outside the write set listed, its adapters' tests run on that state). Whole check: `tools/judge-hono.sh`
  (both judges) plus the seam checks `SEAMCHECK/check.mjs`. Mending: one session on the accepted work if it fails.
- Asked the positions session at 12:45 UTC to hold the other session's test count; its containers (kitreal-black,
  kitreal-core) were still running at 12:50.

## Stage 2 done: the plain session (quiet machine from 12:54:29 UTC)

- Background, for both arms: `ctree-hook-d1` (d2-embed-gpu:4), the owner's services (temporal and its databases, postiz
  and its databases, clinic-dev-db-1); two other sessions of this work active on the account (light programs, no
  containers). No `kitreal-*` container.
- Plain session: spawned 12:54:35 UTC, handed back 12:59:03 (268 s wall, 15 turns, 14 model calls, 0.79 M tokens,
  largest window 72 K). Judge: both FINISHED (5,261 tests; 14 of 14 given files, 134 tests). It ported all seven
  adapters, updated the lockfile by hand, ran the adapters' own tests and builds in the container.
- So the plain session needs 4.5 minutes on this job, not the packet's predicted 31.8 (its 419 places at 0.28 s
  a place beyond a start: it moved files with shell commands). The design's head and seam check alone took 437 s.
- Stage 3: the four units started together at 13:00:25 UTC.
Timed stages done 2026-12-11T13:06:37Z: plain session 12:54:35 to 12:59:03 UTC; units 13:00:25 to 13:03:52 (u1 13:03:52); landings and whole check to 2026-12-11T13:06:37Z. No timed stage remains.

## Done (13:20 UTC)

- Stage 3 and 4: four units 154 to 207 s, 1.42 M tokens, every piece finished, nothing written outside a write set;
  landings by program all applied and passed; whole check passed both judges first time (5,396 tests; 134); no
  mending. Hidden seam checks: no real fault in either arm (their failures read in the result).
- Result: `research-tree/build/units/kit-fields/UNITS-TEST.md` (last line DONE). Design program clock 721 s against
  the plain session's 268 s: speed-up 0.37; by hand 46.8 min.
- Page, private: https://claude.ai/artifact/XtDhn1F2G8zp33YVATwWNH (looked at once, rendered from its file in the
  browser pane; the pane is not signed in to claude.ai).
- Tokens at the end: about 38 M counted of the 90 M cap (this session about 31 M; measured sessions 6.7 M).
- Nothing committed; containers started here all ended (`--rm`); images kitunits-hono:1 to :3 and kitunits-core:1 kept.
