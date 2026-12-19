# What timing plain sessions on the three large jobs needs that is not on this PC (11 December 2026)

Written by session 78b75a38 for the brief `research-tree/build/briefs/KIT-PLAIN-PACE-2026-12-11.md`. **Nothing here has
been downloaded.** This is the list the owner is asked to approve. Sizes were read on 11 December 2026, 16:55 to 17:05
UTC, from public registry metadata only (no package body fetched; no name, path or code of the owner's own projects
in any request) by `sizing/sizes.mjs`; its full output is `sizing/sizes.json`.

## The answer

About **221 MB** to download in all, from three public registries: one base image a job from Docker Hub (164 MB) and
the job's own test dependencies at its end commit (57 MB). On disk about three times that (estimate below).

| job | base image (Docker Hub, linux/amd64, compressed) | test dependencies (pinned by the job's own files) | transfer |
|---|---|---|---|
| `hono-w1-3` (Hono, 2022) | `node:16-bullseye-slim`, 69.5 MB | 540 npm packages of the end commit's `yarn.lock`, 28.8 MB of tarballs | 98.2 MB |
| `core-w2-4` (Vue 3, 2018) | `node:10-slim`, 47.4 MB | 840 npm packages of the end commit's `yarn.lock`, 24.8 MB | 72.2 MB |
| `black-w2-4` (Black, 2019) | `python:3.7-slim`, 47.1 MB | 19 PyPI files: the end commit's `Pipfile.lock` pins and the judge's pytest of that date, 3.3 MB | 50.5 MB |
| all | 164.0 MB | 56.9 MB | **220.9 MB** |

Only the jobs that the split measurement leaves open are timed (the brief, section 3), so only their rows are
fetched: one job is about 50 to 98 MB.

## How each size is known

- **npm tarballs [measured from headers]**: each `resolved` address of the lockfile was asked for its first byte
  (`Range: bytes=0-0`); the size is the total in the `Content-Range` answer of `registry.npmjs.org`. All 1,524 addresses
  answered; none failed. Every address is pinned with its integrity hash in the lockfile, so the set is exact.
- **Unpacked npm size [registry metadata, part estimate]**: `dist.unpackedSize` of each version where the registry
  gives it (619 of Hono's 683 addresses of start and end, 316 of Vue core's 841): 5.07 and 5.01 times the tarballs.
  So the end installs take about 146 MB (Hono) and 124 MB (Vue core) on disk, before yarn's own copies.
- **PyPI files [registry metadata]**: the `size` of the file chosen from `https://pypi.org/pypi/<name>/<version>/json`
  (the cp37 manylinux1 x86_64 wheel where there is one, else the universal wheel, else the source archive).
- **Base images [registry metadata]**: `images[].size` for linux/amd64 of
  `https://hub.docker.com/v2/repositories/library/<repo>/tags/<tag>`; that is the compressed transfer. Unpacked, an
  image is commonly about 2.5 times that (not measured here), so about 0.4 GB for the three.
- **On disk in all**: about 0.4 GB of base images, 0.27 GB of npm installs, under 0.02 GB of Python packages, plus
  each image's layer of them: about 0.7 to 0.9 GB [estimate].

## Per job, exactly

### hono-w1-3: Hono from its 94th commit to version 1.x

- **Runtime**: Node 16, named by the end commit's own CI file (`.github/workflows/ci.yml`, `node-version: [16.x]`);
  yarn 1, which the official Node images carry. Not on this PC: the local Node images are 22 and 24, and the end's
  test environment (`jest-environment-miniflare` 2.4, `miniflare` 2.4) is of Node 16's time.
- **Image**: `node:16-bullseye-slim` from Docker Hub, digest
  `sha256:d0612de981085d97da2a3e65ee77e806063f4238262d6f5855fd6564584cf1c0` (amd64), last pushed 2023-09-07; 69.5 MB.
- **Packages**: the end commit's (`9da10ac4`) `yarn.lock`, 540 tarballs from `registry.npmjs.org`, 28.8 MB; the
  largest are `typescript` 4.6.3 (11.4 MB) and `prettier` 2.6.2 (4.2 MB). No package of the lockfile downloads a
  binary of its own at install (none of puppeteer, esbuild, node-sass, electron, playwright, sharp); `fsevents` is
  optional and skipped on Linux.
- **Not needed**: the start commit's lockfile (484 tarballs, 26.0 MB; 683 for the two together, 49.4 MB). The
  session works with the end's packages installed, as the judge does (the brief, section 4, says why).

### core-w2-4: the first weeks of Vue 3

- **Runtime**: no file of the end commit names a Node version; its packages (jest 23.6, ts-jest 23.10, TypeScript
  3.1, lerna 3.4) are of October 2018, when Node 10 was the long-term release. Node 10 is the plainest choice
  [chosen here, written down]; Node 8 would serve too. Yarn 1 with workspaces (`packages/*`).
- **Image**: `node:10-slim` from Docker Hub, digest
  `sha256:64c30c91d628d40eb8f772ee1477f78aff820e317e8afbc5160857ee804e4b70` (amd64), last pushed 2021-04-10; 47.4 MB.
- **Packages**: the end commit's (`98e79943`) `yarn.lock`, 840 tarballs, 24.8 MB; the largest `typescript` 3.1.3
  (7.5 MB), `prettier` 1.14.2 (1.9 MB). `fsevents` 1.2.4 (0.8 MB) is optional and macOS only: counted, skipped on
  Linux. No binary download at install.

### black-w2-4: Black from its first commit to May 2019

- **Runtime**: Python 3.6 or 3.7 by the end commit's `.travis.yml` and `setup.py`; 3.7 chosen (both are named; 3.7
  is the newer). The local Python images are 3.12 and 3.13, on which `typed-ast` 1.3.1 (imported by `black.py`) has no
  wheel and does not build, and `kitreal-black:1` is Black of today on 3.13: not usable.
- **Image**: `python:3.7-slim` (3.7 on Debian bookworm) from Docker Hub, digest
  `sha256:ffd28e36ef37b3a4a24f6a771a48d7c5499ea42d6309ac911a3f699e122060be` (amd64), last pushed 2023-09-21; 47.1 MB.
- **Packages** (PyPI), 19 files, 3,338,893 bytes:
  - the end commit's `Pipfile.lock`, runtime part: aiohttp 3.5.4, aiohttp-cors 0.7.0, appdirs 1.4.3, async-timeout
    3.0.1, attrs 19.1.0, chardet 3.0.4, click 7.0, idna 2.8, multidict 4.5.2, toml 0.10.0, yarl 1.3.0;
  - `typed-ast` 1.3.1 (required by the end's `setup.py`; the lock pins it in its development part) and coverage
    4.5.3 (the CI's test command runs under it; pinned in the same part);
  - the judge's pytest, which the end commit does not name (its CI runs the tests with unittest; pytest only writes
    the result file): pytest 4.4.2, the last release before the end commit's date (8 May 2019), with what it needs
    on 3.7: py 1.8.0, six 1.12.0, more-itertools 7.0.0, atomicwrites 1.3.0, pluggy 0.11.0 [the rule "the newest
    release on or before the end commit" chosen here, written down].
  - `yarl` 1.3.0 has no Linux wheel for 3.7: its source archive (0.16 MB) is used; its build falls back to pure Python
    where no compiler is present [from memory of yarl's build file, to be confirmed when the image is built; if it
    stops instead, `gcc` from Debian's archive is the one more download, about 40 MB, named before it is fetched].

## What is on this PC already (checked by listing only)

- **The three codebases** with both commits of each job: `C:/Users/User/Documents/projects/kit-sandbox-codebases/`
  `hono`, `core`, `black` (clones of the public repositories; `git cat-file` finds each base and end commit). The
  packet's `prepare.sh` clones from them with `C2_REPO_URL`, so no clone is fetched.
- **Images**: `kitreal-hono:1` (Node 24, pnpm, Hono of today), `kitreal-core:1` (Vue core of today),
  `kitreal-black:1` (Python 3.13, Black of today), `kitunits-hono:1-3`, `kitunits-core:1`; base images `node:22-slim`,
  `node:22-bookworm`, `node:22-alpine`, `node:24-bookworm-slim`, `python:3.12-slim`, `python:3.13-slim-bookworm`. None
  carries these jobs' runtimes or their 2018 to 2022 packages: the `kitreal` images hold today's lockfiles (pnpm),
  not these yarn and Pipfile locks.
- **What the test by hand fetched** (`research-tree/build/KIT-UNITS-TEST-STATE.md`): three packages of Hono of today
  (35.2 MB, in `kitunits-hono:2`); nothing for these three jobs.
- **The runner and its settings**: `research-runs/kit-cut-2026-12-11/tools/run-session-stdin.mjs` (the request on
  standard input), `session-settings.json`, `tokens.mjs`; the packet's `prepare.sh`, `judge.sh`, `reference.sh`,
  `tools/c2-snap.sh`, `tools/c2-tokens.mjs`.
- **The images to build** from the downloads are written, not built: `images/<job>/Dockerfile` beside this file.

## The ask, in one line

Approve: download for the timing of plain sessions on whichever of the three jobs the split measurement leaves
open, only the base image and the end commit's pinned test packages listed above for each such job, from Docker Hub,
registry.npmjs.org and PyPI, about 221 MB at most for all three, each into its own image; nothing from them run
outside a container; tests and judges with the network off.
