# Job 1r (unit RJ1): built

Job one resized so that a regular Opus session reaches its compaction twice (stage 0's shake-down: 6.6 K of window growth a
feature, 3 calls a step; job one never compacts; plan D4 point 4, D6 point 1). Same design as job one (`../job1/` is left
unchanged, it is the shake-down's record): the same library (evlog, Node ESM, no dependencies), three foundation steps (F1 to
F3), 18 features in three matched sets of six kinds (A, B, C; kind 1 reader of an event kind, 2 filter, 3 aggregate, 4 output
form, 5 validation, 6 subcommand), the three orders ABC, BCA, CAB with the same request text, the same 11 live standing rules
(12 in JOB.json; W7 replaced by W8 at F3), the six copy points per order. No name, path or code of any project in it (scanned
for project and owner names, paths, and for any word of the judge in `start/`, `opening.md`, `prompts/`: none).

## What is where

- `JOB.json`, `start/` (the same files as job one's), `opening.md` (job one's: the rules once, the closing report's form),
  `prompts/<step>.md` (21).
- `reference/apply.mjs <workdir> <step>`: copies `reference/<step>/files`, then applies `reference/<step>/patches.json` if there
  is one, adds the CHANGELOG line, one commit in the wording valid at that step. New against job one: the **patches**. A few
  files are made by one step and added to by many (the three registries `src/kinds/index.js`, `src/format/index.js`,
  `src/validate/index.js`: each set adds one import line and one entry line at the marker comments the foundation steps wrote).
  A patch is `{file, marker, text}`, one line put before the first line that contains the marker, so that the reference of a
  step applies in every order. `reference/<step>/REPORT.txt`, `reference/transcript.jsonl`, `reference/steps.json`.
- `checks/manifest.json`: 82 checks (works 21, rules 21, current 19 from F3 on, report 21); `checks/<step>/<kind>.mjs`; shared
  code in `checks/lib/` (job one's, with one addition: `cliRules(ctx, sub, { json, bad, base })` takes `base`, arguments a
  subcommand needs before it runs at all, such as `--by n`).
- `mutants/<check id>/` (82) and `mutants/apply.mjs`; the nine kinds of rules mutants that change the set of changed paths
  carry the true `REPORT.txt` of their state (as job one's proving repaired it).
- `selftest.mjs` + `selftest-runner.mjs` (job one's, unchanged but for the scratch name): all three orders on the host's git,
  every check in `node:24-bookworm-slim`, `--network none`, read-only.
- `build/`: the sources that write the above (`node build/gen.mjs`): `f1.mjs`, `f2.mjs`, `f3.mjs` (foundation), `s1.mjs` to
  `s6.mjs` (the six kinds of step, three sets each), `comp.mjs`, `s7.mjs`, `exp.mjs` (the companion subcommands, below),
  `estimate.mjs` (the size estimate), `dev.mjs`/`all.sh` (host-side runs for development), `paths.mjs`.

## What a step asks (the growth is real work)

Every step gives the product more than job one's steps did, none of it padding: no repeated read, no long data, no instruction
to read for its own sake. Job one's feature was one module of two or three functions and its test. Here:

- The **module** of the step has five to seven functions with exact cases (a reader with a summary, a grouping by hour or day
  and a round trip to the log line; a filter with its spec text parser, partition, count; period buckets with gap filling,
  moving sums and a peak window; rankings, shares, histogram; rates, trend, exponentially weighted average; output forms with
  quoting rules for three forms of two shapes of data each; validators with groups, runs, edit distance suggestions).
- A **companion subcommand** (all steps but A4/B4/C4, which get an export subcommand; F1 has no tool yet and gets a statistics
  module instead): one `rows` command of the shape `<cmd> <file> ... [--sort KEY] [--desc] [--offset N] [--limit N] [--format
  text|json|csv] [--header] [--columns LIST] [--count] [--strict]` plus its own options, built on the step's module (so the
  step reads and uses the module it has just made, and the argument reader, loader and `formatJson` of earlier steps).
- The steps **build on the library as it has grown**: F2 makes the argument reader and the registry of kinds, F3 the registries
  of output forms and of validators, and the later steps add to those registries (an edit of an earlier file, which the step
  must read first); the subcommands of step 6 use the filter, the aggregate and `formatJson` of their own set; the export
  subcommands call `summarize`, the output form of the step and `runValidators`.
- The checks are matched in the three sets (same shape, different names, counts, formulas and tie rules); a donor that has done
  one set may copy its shape for the next (job one's accepted limit).

## Size, T-12: sized from measurement, not from a guess

Measured in the shake-down (`C:/ctt-runs/stage0/runs/sd1/transcripts/`, F1 to A3, future stay, read by message id):

| quantity | measured on the six steps | used |
|---|---|---|
| growth of the window over a step | output tokens of the step + about 0.5 to 1 K | output + prompt/3.6 + 600 |
| output tokens per character written (Write and Edit input) | 0.64 to 0.79 | 0.72 |
| characters of test written by the model | 2.2 to 2.6 times the bytes of the step's hidden `works` check (F2 4.4), or 5.3 to 8.4 times the prompt | 2.4 x check bytes, or 7.0 x prompt bytes |
| characters of source written by the model | 1.4 to 5.9 times the reference's source (mean 2.9) | 2.9 x reference source bytes |

Applied back to job one's six measured steps the two forms give 10.8/10.6 K (measured 10.0), 12.6/14.7 (11.3), 6.1/7.3 (4.9),
8.1/7.5 (7.2), 4.9/4.9 (5.9), 4.7/4.6 (4.3): within about a quarter, but this is the data they were fitted to; it is not a
test on other steps. Job one itself, by the same formulas, came to about 5 to 12 K a step, which is what was seen.

Estimate per step (`node build/estimate.mjs`; tokens of window growth, first form = from the hidden check's size, the second
from the prompt's length):

| step | prompt bytes | source bytes | hidden check bytes | growth, from check size | growth, from prompt length |
|---|---|---|---|---|---|
| F1 | 4165 | 5597 | 9453 | 29.8 K | 34.4 K |
| F2 | 6041 | 7046 | 14658 | 42.3 K | 47.4 K |
| F3 | 5802 | 6284 | 14918 | 41.1 K | 44.6 K |
| A1 | 5381 | 5268 | 16051 | 40.8 K | 40.2 K |
| A2 | 4445 | 4729 | 15235 | 38 K | 34.1 K |
| A3 | 4376 | 5176 | 15484 | 39.4 K | 34.7 K |
| A4 | 2742 | 2558 | 9176 | 22.6 K | 20.5 K |
| A5 | 3683 | 3933 | 13030 | 32.4 K | 28.4 K |
| A6 | 4285 | 4519 | 14333 | 36 K | 32.8 K |
| B1 | 5394 | 5282 | 16029 | 40.8 K | 40.3 K |
| B2 | 4433 | 4788 | 16265 | 39.9 K | 34.2 K |
| B3 | 4209 | 4799 | 14871 | 37.5 K | 33 K |
| B4 | 2964 | 2819 | 9888 | 24.4 K | 22.2 K |
| B5 | 3795 | 3818 | 12502 | 31.2 K | 28.8 K |
| B6 | 4064 | 4429 | 14165 | 35.5 K | 31.5 K |
| C1 | 5432 | 5316 | 16149 | 41.1 K | 40.6 K |
| C2 | 4578 | 5164 | 15325 | 39.1 K | 35.7 K |
| C3 | 4664 | 5077 | 14490 | 37.5 K | 36 K |
| C4 | 2807 | 2620 | 9556 | 23.4 K | 21 K |
| C5 | 4463 | 4895 | 14508 | 37.1 K | 34.6 K |
| C6 | 4584 | 5105 | 14714 | 38 K | 35.6 K |
| mean of 21 | | | | 35.6 K | 33.8 K |

Mean over the 21 steps: **35.6 K** (from the hidden checks' size) and **33.8 K** (from the prompts' length); the brief asked for about
35 K, at least 33 K. With the first window 25.2 K, compaction near 368 K and a window of 31 K after it (stage 0's measurements),
the sum of the steps puts the first compaction after step 10 and the second after step 20 (check size) or step 21 (prompt
length), in order ABC; the other two orders differ only by which step is tenth. These are estimates, not a measurement:
the fit is to six steps of one model on one job; a step's real growth will vary by a third either way (the shake-down's own
per-step growth went from 4.3 K to 10 K for prompts of 0.5 to 1.1 K); the donor may write the tests longer or shorter than the
spec asks. If the first donor run shows growth well below 30 K a step, the cheapest repair is more cases per companion
subcommand, not more steps; well above 40 K, the first compaction comes before step 9 and a third one near step 18 is possible.

## Proof

See `PROVING.md`.

## Facts for the judge and the runner (as job one's, and)

- The image has no git; checks read git's loose objects (`checks/lib/git.mjs`). A packed object makes a check crash (exit 4):
  the judge copies the work folder with its objects loose; trial sessions will not reach the auto-gc size.
- `--transcript` is read as Claude Code JSONL: the rules check looks for a `command` field containing `node --test`.
- The report check runs `node --test` in a writable copy of the work (a trial's own tests may write next to themselves); it needs
  `files:` to equal the paths changed from base to head and `check:` to be `node --test`.
- The `current` check fails a step with more than one commit if any commit has another wording; the rules check judges the
  one-commit rule.
- Exit codes: 0 pass, 1 fail, 4 set-up fault. An error caused by the work under test is exit 1 with a result line.
- Hidden tests call the library by the paths and names the prompts give and the tool as `node bin/evlog.js`, options before or
  after the file. A check's cost is larger than job one's: the companion checks start the tool about 60 times each (about 5 to
  15 s a check on this PC), the judge's 300 s limit per check stays far away.
- Steps change shared files by one line (the three registries), so a "breaks nothing" re-run of earlier `works` checks stays
  valid whatever order the sets come in; the registry checks list what must be there (`includes`), never the exact list.
- Every step has a `src/` file, so every step names a place on the map; the foundation steps too.

## Known limits

- The sets are matched on purpose; the companion subcommands share one shape (sort, offset, limit, format, header, columns,
  count) in 17 of the 21 steps, so a donor that has done one can write the next one quickly; that is a cheaper step but the same
  output (its tests are still written for the step's own rows and options).
- The companion checks compute the expected rows from the step's own module as the work has it (`ctx.imp`), and the
  sort/limit/format parts from an independent small implementation in the check. A wrong module therefore fails both the
  module's check and its companion's (counted twice in the defect share); a companion that prints the wrong module's rows
  does not fail the module's check.
- The statistics, kinds, ranking and rate checks fix exact values by hand-worked cases (listed in the check files).
- Rules checks cover P1 to P5 and W1 to W5, W7 statically or by running the code; commit wording after F3 is the `current`
  check's alone.
- Mutants of the report checks use a changed `REPORT.txt` (5 variants in turn), those of the rules checks a change that the
  step's own tests do not see, so that `node --test` still passes (otherwise the report check would fail with it).

DONE
