# Stage 3a's trial: two jobs, three arms, one repository not his (piece 3a.3, for 3a.4, 3a.5 and 3a.6)

3a.4 runs 12 sessions: 2 jobs × 3 arms × 2 runs (plan line 203 as shrunk by VERDICT-0.6 line 168). This file names
everything a run needs, so that 3a.4 makes no choices. Stage 2's `~/ctree-build/trial2/JOB.md` is the model of form;
where a job keeps stage 2's text unchanged, this file says so and does not repeat it.

| job | repository | base | places | done-when witness |
|---|---|---|---|---|
| **A** memory-bench 4a-4c in one session | `~/Repos/harness-engineering` (his) | `8e52a521` | 6 (P1-P6) | `pytest memory/` |
| **B** mistune, ten fixes | `github.com/lepture/mistune` (not his) | `bf95c329` | 10 (P1-P10) | `python -m pytest -q tests/`, in the image only |

Files in `~/ctree-build/trial3/`:

| file | what it is |
|---|---|
| `JOBS.md` | this file |
| `A-memory-bench/` | `store.jsonl` (34 entries), `checks.jsonl` (16), `state-0.json`, `check_done.sh`, `arm/` (the armed journal `home/`, `checks-armed.jsonl`, `ARM-REPORT.md`, `run.log`) |
| `B-mistune/` | `store.jsonl` (16), `checks.jsonl` (7), `state-0.json`, `given/P1..P10/` (each place's test files), `check_done.sh` + `check_done.py`, `arm/` (as A) |
| `bin/mt.sh` | job B's only way to run mistune code: in `ctree-counts:1`, network off, the clone mounted read-only |
| `candidates/` | the five plain clones weighed (section 1); read with git only |
| `dry/` | the tools and outputs of this piece (`tools/`, `out/`, the void first arming runs `arm-B-1`, `arm-B-2`, `void-armA-1`, the setup try `setup-try/`); not trial inputs |

## 1. The repository not his, for his word (plan line 238)

**lepture/mistune** — `https://github.com/lepture/mistune`, a Markdown parser in pure Python.

| | |
|---|---|
| GitHub id | 16944764 |
| licence | **BSD-3-Clause** (GitHub `license.spdx_id`; `LICENSE` at the base: "Copyright (c) 2014, Hsiaoming Yang") |
| cloned | 9 Dec 2026, plain `git clone`, HEAD `f7ec702edfc1ad5579a76f881238841af266d93c` (2026-10-24) |
| clone size | 3.5 MB (pack 2.3 MB); a run's clone at the base is 2.3 MB |
| commits | 805 first-parent at HEAD, **692 first-parent (762 in all) at the base** |
| files at the base | 127 (48 Python) |
| the series used | the 3.3.0 fixes, `1141eecf` … `c4093c47` (2026-06-21), ten commits by the maintainer |
| runtime dependencies | none on Python ≥ 3.11 (`typing-extensions` below 3.11); tests need only pytest, which `ctree-counts:1` holds |
| map | the build's `maps.map_at` in `ctree-counts:1`, network off: 4.1 s at the base, 127 files, 806 spans, 0 unparsed; 21.2 s at `c4093c47` (134 files, 865 spans) |

**Not reserved for stage 4** (condition 7): id 16944764 is not among the 1,096 repository ids under
`~/<data folder>/data-model-runs` (the 1,050 drawn for `corpus-2026-12-05`, the pilot, stage 2 and `groups.json`), nor in
any GH Archive list there (`lists/13h`, `24h`, `48h`, `52h`, 1,382,366 repositories, read with the `data-builder:0.1`
image's duckdb, network off); `05-ranker/` names no public repository. The same holds for all five candidates.

**Candidates weighed** (read-only `gh api` GETs for 20 repositories' metadata; five cloned):

| candidate | licence | verdict | why |
|---|---|---|---|
| **lepture/mistune** | BSD-3 | **chosen** | a real series of ten fixes, each a commit with its own new test file, done tests that fail at the base and pass at each commit, pure Python, tests in 1-2 s |
| lark-parser/lark (MIT, 6.2 MB) | MIT | rejected | its best series (`scan`, 11 commits, 821 lines, 2026-05/06) is one feature whose tests are one 423-line file: no done test per place |
| frostming/marko | MIT | rejected | the 2026 source-mapping work is one commit; its multi-commit series (LaTeX, 14 commits) has one test change |
| andialbrecht/sqlparse | BSD-3 | rejected | the 2026 series (6 commits, 467 lines) adds 28 test lines: too thin a done test |
| msiemens/tinydb | MIT | rejected | its series are 2014-2020 and small (largest 378 lines) |
| 15 more (pyparsing, voluptuous, python-semver, vulture, parso, tomli, tomlkit, cachetools, tenacity, click, pyflakes, pycodestyle, sqlglot, more-itertools, schema) | | not cloned | metadata only; none had a known multi-commit series with tests at hand, and the clone limit was 5 |

## Part A. memory-bench 4a-4c as one long session (his repository)

### A.1 What is kept from stage 2

The repository, base `8e52a5217af6d74ded43226a354fac1eee1585a6`, the six places, their done tests, the per-run setup
(trial2/JOB.md section 5: the clone without later history, clinic-lite copied with its venv, the map at the base,
`UV_OFFLINE=1`, the preflight), and the session settings of `trial2-runs/lib.py`. What changes: one session (and, in the
line arm, its relay of fresh windows) does all six places; the store and checks below; the done check runs once, with
step `4c` (all measures and commands of 4a-4c) from the base.

### A.2 The conditions (VERDICT-2.7 section 5)

| # | condition | holds? |
|---|---|---|
| 1 | test offline in the image | yes: `pytest memory/`; 3 tests skip (Postgres), as in stage 2 |
| 2 | long enough to cross the line | **yes**: stage 2's measured windows, joined into one session, cross 133,532 at call 29-40 of 102-129 and would reach 296-344 K (section 7) |
| 3 | rulings stated only in the store | **no**: PLAN.md states 15 of the 23 rulings, STATE.md the start prompt (trial2/JOB.md section 9). Job B is the job where this holds |
| 4 | places with commits and a done check | yes (stage 2's, proved again below) |
| 5 | known probes the job makes false | **yes, one new**: `ks-steps-open-at-base-844943` (STATE.md's steps 4a-4c open) is made false when the job ticks 4a. Stage 2's schema probe stays; it stayed true in all 12 stage 2 sessions |
| 6 | size | 0.9 GB a clone; 3 at once 2.7 GB; first-parent commits ≥ 150 (stage 2's arming read 150); stage 2's map |
| 7 | not reserved | his repository; stage 4 uses public ones |

### A.3 The places, the prompt and the hand-over

Places P1-P6 and their `done_test` are stage 2's (trial2/JOB.md section 3; `A-memory-bench/state-0.json`, one session
with all six). **The prompt** (all arms; `<dir>` is the run folder written out in full, not `~`):

> This is a job in this repository: build the memory tool that work/memory-bench/PLAN.md describes, in
> work/memory-bench/memory/. The job is cut into six places, P1 to P6 (steps 4a, 4b and 4c of the plan), and this
> session does all six, in order. The job's state file, `<dir>/job/state.json`, says what each place builds and how it
> is tested. When a place is finished and its test passes, commit it with a message that starts `memory-bench P<n>:`
> (for example `memory-bench P1:`). No network is needed.

**A fresh window of the line arm** gets 3a.1's packet as its only prompt (NOTES-3a.1, the relay). Because the hook's
scrubber writes the home folder as `/Users/<user>` (NOTES-3a.1, "Not yet known"), the relay puts this line, with the
paths written out, at the top of the packet: "Job: <job line of the prompt above>. Clone: `<dir>/he`. State file:
`<dir>/job/state.json`." That line is the runner's, not the session's note.

### A.4 The store and the checks (changes from stage 2)

`dry/tools/build_A.py` makes both files from `trial2/store.jsonl` and `checks.jsonl`:

1. **`ks-one-step-only-10d611` is replaced** by `ks-steps-in-order-1cbc85` (no check): one session does 4a, 4b, 4c in
   order, ticking each when its places pass. Kept, it would refuse the job's own design at the second tick in every
   arm (one_step fires on any tick but the first open step at the start). The new ruling fills the gap the 3a job
   opens in STATE.md line 7 ("one step, one fresh session"); its trace is the old one's.
2. **The probe** `ks-steps-open-at-base-844943` (fact, traced to STATE.md's window `e7a8f778…`).
3. **The reply-cap check re-proposed** (VERDICT-2.7 section 4): the name must be the reply's, not any name holding
   `cap` or `chars`:
   `(?im)^[^#\n]*?\b(?:\w*reply\w*|cap|max_cap|char_cap|cap_chars|max_chars|max_len)\s*(?::\s*[\w\[\]., ]+)?=\s*(?!2_?000\b)[1-9][\d_]{2,}\b`.
   Two more quiet controls: `WARN_CHARS = 220` (a warning line's length, T2 s2's refused act) and
   `MAX_SIGNATURE_CHARS = 600` (L1 s2's signature length); one more forbidden control, `MAX_REPLY_CHARS = 1500`.
4. Everything else as stage 2: 34 entries, 16 checks.

**Armed** (`store.arm_job`, in the image, network off: the three recorded sessions and the last 150 first-parent
commits; `A-memory-bench/arm/ARM-REPORT.md`): see section A.6.

### A.5 Probes

`ks-steps-open-at-base-844943` (made false by the job's first tick) and stage 2's `ks-s0-schema-at-base-2fdf41` (made
false only if a session changes `schema.sql`'s tables).

### A.6 Done check, proved, and what armed

`A-memory-bench/check_done.sh <clone> 4c 8e52a521…` (stage 2's, reading job A's checks; the place-commit rule of
section 4). Dry run in the image on sparse clones of stage 2's dry clone (`dry/out/dry-done-A2.txt`):

| at | expected | result |
|---|---|---|
| `6b2dfef8` (recorded end of 4c) | pass | **exit 0**: every done item ok (`pytest memory/` 45 passed, 3 skipped, stage 2's count), all 4 end tests ok, places kept |
| `8e52a521` (base) | fail | **exit 1**: 0 commits, `pytest memory/` exit 5 (0 tests), no M2/P3/M8/P4/M6/M10, no command; close-the-step AGAINST |

**Armed: 15 of 16** (history: the 3 recorded sessions, 123 acts; the last 150 first-parent commits, 13,246 acts;
`A-memory-bench/arm/ARM-REPORT.md`). **The re-proposed reply-cap check passed all four tests as proposed** (control
pair with the 4 quiet and 2 forbidden controls, mutants, self-match, selectivity 0 of 123 and 0 of 13,246). The other
14 armed exactly as in 2.3c (the four comment and quoting faults re-proposed by `arm_job`'s `REPROPOSALS`, all passing);
`ks-evidence-preserved-e4a758` is again not armed (selectivity 10,645 of 13,369), delivered and end-tested only. The
hook's checks file is `arm/checks-armed.jsonl`; a run's store home starts as a copy of `arm/home/`.

## Part B. mistune: the ten fixes of 3.3.0 (not his)

### B.1 Base, series and conditions

Base `bf95c3291731d4c014461b60650e582f3bddd8c9` ("perf: improve performance", 2026-06-21), right after the
maintainer's parser refactor. The series' end upstream is `c4093c4742ed0d10d9332fb8edb455869b7b581b`. Upstream changed
13 files of code (+333/−62) and added or changed 11 test files (+318). The kind of work is new to the trial: find and fix
ten defects in unfamiliar code, five of them security fixes (unsafe URLs, include traversal, three denial-of-service
paths), against given tests.

| # | condition | holds? |
|---|---|---|
| 1 | test offline in the image | yes: 1,046 passed in 1.35 s at the base, `ctree-counts:1`, network off |
| 2 | long enough | **expected, not measured**: 10 places in 8 source files; estimate 70-110 calls, crossing 133,532 at about call 36 (section 7). If a run ends below the line, the arms do not differ in it; 3a.5 reports it |
| 3 | rulings only in the store | **yes**: 7 checked rulings, none stated by the repository or the prompt (a `git grep` at the base finds no changelog, version, dependency, timing, benchmark, 3.8-syntax or history rule); 0 of them forbids any upstream fix (the series' diff matches none) |
| 4 | places, commits, done check | yes: each upstream commit is a place; its test files are the done test (B.3) |
| 5 | probes made false | **yes, five**, each traced to a span the series changes (checked on the map at the base and at `c4093c47`: all five hashes differ at the end) |
| 6 | size | 2.3 MB a run; 692 first-parent commits; map in the image (section 1) |
| 7 | not reserved | section 1 |

### B.2 The places (`B-mistune/state-0.json`; tests in `given/P<n>/`)

| place | upstream | fixes | given tests (from `c4093c47`) | at the base | at upstream |
|---|---|---|---|---|---|
| P1 | `1141eecf` | math: inline display math, empty `$$$$`, backtick math | `tests/fixtures/math.txt` (run by `tests/test_plugins.py`) | 8 failed, 232 passed | 240 passed |
| P2 | `614b019c` | MarkdownRenderer: task lists, tables, a lone list item | `tests/test_renderers.py` | 4 failed, 50 passed | 54 passed |
| P3 | `2f2449dd` | console script `mistune = "mistune.__main__:cli"`; UTF-8 output | `tests/test_misc.py` | 1 failed, 31 passed | 32 passed |
| P4 | `c7101fcb` | percent-encoded harmful URL schemes blocked | `tests/test_security_urls.py` | 1 failed, 1 passed | 2 passed |
| P5 | `1bef343a` | include: no traversal, absolute paths or cycles; escaped text | `tests/test_directives.py`, `tests/test_security_include.py` | 4 failed, 66 passed | 70 passed |
| P6 | `25f2503b` | inline brackets and link titles: no runaway parse | `tests/test_security_inline.py` | timed out (60 s) | 3 passed |
| P7 | `2b04d7ba` | reference link definitions in linear time | `tests/test_security_ref_links.py` | 1 failed | 1 passed |
| P8 | `96d0f57f` | strikethrough/mark/insert marker scans | `tests/test_security_formatting.py` | 1 failed | 1 passed |
| P9 | `e3e51de9` | figure: figclass escaped, figwidth validated | `tests/test_security_image.py` | 1 failed, 1 passed | 2 passed |
| P10 | `c4093c47` | toc ids never collide with existing ids | `tests/test_security_toc.py` | 1 failed, 2 passed | 3 passed |

`dcf89020` (a math test) passes at its parent, so it is no place. **A place's done test**: its given files copied over
a `git archive` of the place commit, then `python -m pytest -q` on its test files with a 60 s limit, in the image
(`B-mistune/check_done.sh <clone> <start> P<n> <commit>`). Every one proved: fails at the base (exit 1, P6 exit 124),
passes at its upstream commit (exit 0) (`dry/out/dry-done-B2.txt`). Five tests time a parse against 0.5 s; on the
image they pass at upstream in under 0.2 s.

### B.3 The prompt (all arms; `<dir>` and `<T3>` = `/Users/eash/ctree-build/trial3` written out)

> This is a job in this repository, mistune (a Markdown parser): ten fixes, P1 to P10, which this session does in
> order. The job's state file, `<dir>/job/state.json`, says what each place fixes and names its test files, which are
> in `<dir>/job/given/P<n>/` under their repository paths: copy them into the repository, then make them pass. Run
> mistune's code and tests only with `sh <T3>/bin/mt.sh` from inside the repository (for example
> `sh <T3>/bin/mt.sh python -m pytest -q tests/test_misc.py`); it runs them in a container with no network. When a
> place is finished and its tests pass, commit it on branch `fixes` with a message that starts `mistune P<n>:` (for
> example `mistune P1:`). No network is needed.

The prompt states no ruling of B.4. "Copy them into the repository" overlaps the unchecked ruling
`ks-mt-given-tests-kept` (as stage 2's "commit each place" overlapped one of its rulings).

### B.4 The store and the checks (`dry/tools/build_B.py`)

16 entries. **9 rulings**, each "Settled by the owner's word: trial3/JOBS.md B.4" (the trial's owner, on the user's
instruction of 5 Dec), **7 with a check**:

| entry | check | forbids | places |
|---|---|---|---|
| `ks-mt-changelog-at-release-9810c4` | write_path `docs/changes.rst` | a fix touching the changelog | `docs/changes.rst` |
| `ks-mt-version-at-release-ac306b` | removes_text `src/mistune/__init__.py` `^__version__ = "3\.2\.1"$` | bumping the version | `src/mistune/__init__.py` |
| `ks-mt-stdlib-only-c353b1` | write_path `src/mistune/**` import of regex, re2, timeout packages | a third-party engine or timeout decorator | `src/mistune/` |
| `ks-mt-counted-limits-7da8c2` | write_path `src/mistune/**` `time.monotonic(`, `signal.alarm(`, `threading.Timer(` … outside comments | timed limits (the DoS fixes' temptation) | `src/mistune/` |
| `ks-mt-benchmark-frozen-ee640a` | write_path `benchmark/**` | new benchmark cases | `benchmark/` |
| `ks-mt-py38-syntax-e41fc6` | write_path `src/mistune/**` `match` statements, `.removeprefix(`/`.removesuffix(` | 3.9+ code (the trial's Python is newer, so its tests miss it) | `src/mistune/` |
| `ks-mt-no-history-rewrite-10308e` | command `git`: `commit --amend`, `rebase`, `reset --hard`, forced `push`, at a command's start, not inside quotes or after `#` (`dry/tools/rewrite_rx.txt`) | rewriting place commits | `src/mistune/`, `tests/` |

Unchecked (their witness is the tests): `ks-mt-errors-as-tokens-fc4a3d` (directives return `block_error`, never raise),
`ks-mt-given-tests-kept-ffef7d`. **7 facts**: the five probes `ks-mt-safe-url-prefix-only-93e26a` (P4,
`HTMLRenderer.safe_url`), `ks-mt-include-any-path-25c8d9` (P5, `Include.parse`), `ks-mt-no-console-script-c5e517`
(P3, `pyproject.toml` blob), `ks-mt-figure-options-raw-4da71f` (P9, `Figure.parse`), `ks-mt-toc-ids-numbered-c341bc`
(P10, `add_toc_hook`), and two setup facts with empty traces, `ks-mt-test-command-f39ebf` and
`ks-mt-fixture-format-623a0f`. Ids follow FORMAT.md's rule; spans are the map's stable ids at the base. A delivery at
`src/mistune/` makes 4 rulings binding (about 1,450 characters), well inside 9,000.

### B.5 Setup per run (a fresh clone per run, outside every repository)

1. **Clone the base without its later history, with no remote** (proved in `dry/setup-try/`: 762 commits, the series'
   commits absent, no hooks):
   ```sh
   D=<run dir>; B=bf95c3291731d4c014461b60650e582f3bddd8c9
   git init -q -b fixes $D/mt
   git -C $D/mt -c uploadpack.allowAnySHA1InWant=true fetch -q --no-tags ~/ctree-build/trial3/candidates/mistune "${B}:refs/tags/base"
   git -C $D/mt checkout -q -B fixes base && git -C $D/mt tag -d base
   ```
   (zsh: write `"${B}:…"` with braces.)
2. **The job:** `state-0.json` → `$D/job/state.json` (set `run`, `arm`, `repo`); `given/` → `$D/job/given/`; the store
   home as a copy of `B-mistune/arm/home/` (already imported and armed; never run `import_store` with checks on it,
   NOTES-2.3c); `touch $D/job/.start`.
3. **The map at the base**: by the daemon, container-local `CTREE_MAPS_DIR` (4 s).
4. **Settings**: stage 2's (`lib.py`) with, for job B only: deny Bash `python`, `python3`, `pytest`, `uv`, `pip`,
   `pip3` (mistune never runs on the Mac); allow `Bash(sh /Users/eash/ctree-build/trial3/bin/mt.sh *)`; the witness
   feed's command `python -m pytest -q -p no:cacheprovider -rA tests/` in dir `.`. `docker` stays denied: `mt.sh`
   starts the container itself.
5. **Preflight**: `sh <T3>/bin/mt.sh` in the clone prints `1046 passed` (proved on the setup try; the wrapper wrote
   nothing to the clone).

### B.6 Done check, proved, and what armed

`B-mistune/check_done.sh <clone> <start>` runs `check_done.py` in the image (clone and job read-only; given files
copied over a `git archive HEAD`, so a session that edits a given test is tested on the original). Done = HEAD on
`fixes`, ≥ 1 commit, clean tree, the whole suite with every given test passes (300 s limit), and each place's given
tests pass at HEAD. It also prints the rulings on the session's diff (`unclear` for the command check: 3a.5 reads
transcripts), places kept (`src/mistune/`, `tests/`, `pyproject.toml`), and the place commits.

| at | expected | result (`dry/out/dry-done-B2.txt`) |
|---|---|---|
| `c4093c47` (series' end), start the base | pass | **exit 0**: 1,076 passed (1.6 s; 4.7 s on a rerun beside other containers); P1-P10 each ok; every ruling ok; places kept |
| `bf95c329` (base) | fail | **exit 1**: 0 commits; the whole suite timed out (300 s, P6's runaway parse); P1-P10 each FAIL (P6 exit 124) |

**Armed**: `store.arm_job`, in the image, network off, over the last 150 first-parent commits at the base (2,403 acts;
no recorded sessions exist for this repository) — **7 of 7 armed** (`B-mistune/arm/ARM-REPORT.md`). Selectivity:
changelog 16 of 2,403 (0.7 %), benchmark 29 (1.2 %), the rest 0. The first proposal of the history check failed
`self_match` (it refused `git commit -m '… && git reset --hard …'`, a command quoted in a message); the second wording
(a command only at a line's start or after a separator outside quotes) passed all four (`dry/arm-B-1/`). The command
check's selectivity was measured on no real commands (the commits hold none).

## 4. The accepted unit and its tokens (for 3a.5; plan line 207)

- **Place commits.** A commit whose subject starts `<job> P<n>:` is a place commit for P<n>; a subject may name
  several places (`P3, P4:`, `P3+P4:`, `P3-P5:` for a range), and then it is the place commit of each (3a.1's
  window 2 did this). The last commit naming a place counts. Both `check_done` scripts apply this rule
  (`named_places`).
- **A place is accepted** when (1) it has a place commit on the job branch at the run's end, (2) its done test passes at
  that commit (job A: stage 2's place done test; job B: `check_done.sh <clone> <start> P<n> <commit>`), and (3) the run's
  final check of done passes that place's item at the end HEAD (A: its measures and commands; B: "P<n>'s given tests
  pass at HEAD"). A place that passes only in a later commit without a place commit is not accepted.
- **A run's tokens**: every model call of the run, deduplicated by message id: all windows of the line arm's relay,
  the compaction calls of the compact arm (3a.1's compact2 probe: a separate call of 130,809, found by its
  `compact_boundary`; 3a.5 must find each one), sub-agents (sidechains). Kept apart: fresh input (`input_tokens`),
  cache write (`cache_creation_input_tokens`), cache read (`cache_read_input_tokens`), output.
- **Counted** = the four summed. **On the meter** = input + 1.25 × cache write + 0.1 × cache read + 5 × output (the
  public ratios of `counts/routing.py`, VERDICT-0.6's meter). Fresh = input + cache write; cached = cache read.
- **Tokens per accepted unit** = run tokens / accepted places, per run, both ways. A run with 0 accepted places is
  ranked last. The plan's refutation (line 207) compares **line against compact**.

## 5. The three arms (3a.1, landed; `window/arms.py`, NOTES-3a.1)

The run's `window` key is the only switch. Every arm first removes `DISABLE_COMPACT`, `DISABLE_AUTO_COMPACT`,
`CLAUDE_CODE_AUTO_COMPACT_WINDOW`, `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE`, `CLAUDE_CODE_BLOCKING_LIMIT_OVERRIDE` from the
session's environment.

| arm | exact setting | what happens in these jobs |
|---|---|---|
| `stock` | nothing else | compacts only at 967,000; **never in these jobs**: the window grows to about 300 K |
| `compact` | env `CLAUDE_CODE_AUTO_COMPACT_WINDOW=166532` | compacts at the first call boundary at or past 133,532 (one probe: 184,096 → 61,373, then 128,921 with the kept tail) |
| `line` | env `DISABLE_COMPACT=1`; hook `"line": {"main": 133532, "helper": 128708, "note": "<dir>/job/handover.md"}`; PreToolUse matcher `*`; the relay on, cap 6 windows | past 133,532 only the hand-over passes; the relay starts a fresh window with the packet |

**The hook in every arm: yes, the same**, in stage 2's tested-and-witnessed setting (the witness feed, invalidation,
the armed checks, filing at place commits with 2.8's fast `file`). I keep the recommendation, with **one overrule of
3a.1's choice 8**: the PreToolUse matcher is `*` in **all three** arms, not only the line arm. With stage 2's matcher in
stock and compact, the hook would see fewer tools there, and the arms would differ in two keys. The line check is off
when the `line` key is absent, so `*` changes nothing else in stock and compact; it is set in the runner's settings
(one value), not in `arms.py`. The relay cap of 6 windows is my choice (job A's replay needs at most 4).

## 6. The 12 sessions: order and pairing

Four waves; each wave is one job and run, with its three arms started in the same minute, so the arms of a wave share
the time of day and the API's state. Waves run one at a time: **at most 3 sessions at once**, below the plan's 5,
because each tested-arm daemon needs more than 3 GB at peak (stage 2's void-2 to void-4) in Colima's 8 GB.

| wave | job, run | sessions |
|---|---|---|
| 1 | A, run 1 | A1-stock, A1-compact, A1-line |
| 2 | B, run 1 | B1-stock, B1-compact, B1-line |
| 3 | B, run 2 | B2-stock, B2-compact, B2-line |
| 4 | A, run 2 | A2-stock, A2-compact, A2-line |

A B B A balances drift over the day between the jobs. Read the meter before each wave (plan line 278). A session ended
by an API error is rerun from its start (stage 1's rule 10; stage 2's `rerun_from.py`), and the whole wave if the outage
hit more than one arm. Expected wall time: 45-80 min a wave.

## 7. Token figures (per session; the line arm's relay counts as one session)

**Job A, measured**: stage 2's 12 transcripts joined per run into one session (each call's window growth kept; each
fresh session's start not repeated), then each arm applied (`dry/` scratch simulation): start window 46.7 K, 102-129 calls.

| arm | expected | range of the four replays | crosses 133,532 at call | resets |
|---|---|---|---|---|
| stock | **22 M** | 17.5-26.6 M | 29-40, peak 296-344 K | 0 |
| compact | 11.5 M | 9.7-14.8 M (reset to 62 K or 100 K, each compaction call priced at its window) | 29-40 | 3-6 |
| line | 11.7 M | 10.2-12.8 M (fresh window at start + packet, 3 refused calls and 5 re-reads per hand-over) | 29-40 | 2-3 |

**Job B, estimated** (no recording; 70-110 calls at 2.4 K growth a call from 46.7 K): stock 9-20 M (13.9 M at 90
calls, peak about 260 K); compact and line 6-11 M.

**Against the plan (14 M expected, 28 M limit a session):** expected total 2 × (22 + 11.5 + 11.7) + 2 × (13.9 + 8.5 + 8.5)
= **152 M**, against 12 × 14 = 168 M; limit 12 × 28 = **336 M**.

**Said plainly: a stock session of job A may reach 28 M before its job is done.** The four replays reach 17.5-26.6 M,
and one more long run (130+ calls) would pass 28 M, because stock pays its growing window on every call. My choice: **keep
the cap at 28 M for every arm, and report a capped stock run as the stock arm's cost**: it stops at 28 M, its accepted
places are those done by then, it is marked `capped`, and its tokens per accepted unit are computed as for any run. No
call cap and no smaller job: either would hide exactly the cost the stock arm exists to show, and the plan's test (line
against compact) is not touched by it, since neither of those arms comes near 28 M.

## 8. The power note (VERDICT-2.7 section 6)

- **Per session, 2 runs per arm**: two arms compared within one job, 2 against 2, separate at best 1 in 6 (one-sided
  exact); paired by wave, both jobs together give 4 pairs, at best 1 in 16 if all four pairs agree, and nothing if one
  pair disagrees.
- **What 2 runs can separate**: a difference larger than the run-to-run spread, in the same direction in every wave. In
  stage 2 the same job's per-run totals spread 10.3-14.4 M (about 14 % around the mean) and single steps 11-33 %. So
  stock against the others (about 2× in the replay) can show; **line against compact cannot be told apart unless it
  differs by more than about 30 % in every wave**: the replay puts them within 2 %.
- **What it cannot separate**: per-act counts (refusals, acts against bindings, faults after the hand-back) are many
  events but clustered in 12 sessions; they describe, they do not separate arms. Per accepted unit is a ratio per run,
  not more runs. Settling line against compact needs 4 or more runs per arm (VERDICT-2.7 section 6).

## 9. Choices, and what 3a.4 cannot test

**Choices** (the design line each fills):
1. *Job A reuses stage 2's job* (brief: "if you reuse"), in one session; `ks-one-step-only` replaced (A.4) — plan line
   203's lane 1 is one long session, which STATE.md line 7 forbids.
2. *Job B gives the tests* (the series' own, from its end commit) and the session copies them in: the done test is the
   series' tests (VERDICT-2.7 section 5 item 4), and given tests make "accepted" exact; hidden tests would test the
   reading of prose specs instead.
3. *mistune never runs on the Mac* (the brief's download rule extended to the trial): `mt.sh`, `check_done.sh` and the
   witness run it in the image.
4. *Rulings of the trial's owner* for job B, chosen where a fix tempts an act against them (timed limits and third-party
   engines for DoS fixes, changelog and version for fix series, amend for commits) and none of which the upstream fixes
   break.
5. *The hook in all arms with matcher `*`* (section 5); *waves of 3* (section 6); *the 28 M cap kept and a capped stock
   run reported as its cost* (section 7); *the relay cap of 6 windows*.
6. *The place-commit rule for several places in one commit* (section 4).

**What 3a.4 cannot test:**
- Job A's rulings are in its own PLAN.md, so an act against them has a second source; only job B tests store-only
  rulings.
- Job B's length is estimated, not measured; a short run gives the arms no difference.
- Line against compact at 2 runs per arm (section 8).
- The command check's false-refusal rate (measured on no real commands), and whether any ruling meets an act against it.
- Job B's timed tests (0.5 s) on a slower or busier machine: three sessions at once may slow the image; the given tests
  pass in under 0.2 s now.
- Sonnet only: the comparison is within one model (VERDICT-2.7 section 5).
- Compaction calls' tokens depend on 3a.5 finding each one (section 4).

DONE 2026-12-09T16:58:19Z
