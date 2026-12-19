# Job two r (unit RJ2): job two resized so that a regular Opus session compacts twice

Library: mustache.js 4.2.0 (MIT), the copy the owner approved for job two, already in `jobs/job2/start/`; copied here, nothing
fetched, nothing installed. `jobs/job2/` is unchanged. Written only under `jobs/job2r/` and
`C:/ctt-runs/stage1-pre/proving-job2r/` (scratch). Not committed.

## Why, and the aim

Stage 0's shake-down (STAGE-0-RESULT.md sections 4 and 7) measured, on Opus with job one, a window growth of 6.6 K a feature (3
calls a step); job two as first built was of the same scale, so a donor would never reach its compaction (T-12). The plan
(D4 point 4, D6 point 1) needs about two compactions: compaction near 368 K, window after a compaction 31 K, first window 25 K.
So the window must grow by about 343 K to the first compaction and by about 337 K after it: **at least 680 K over the 21 steps,
about 33 K a step on average, 35 K aimed at.**

## What changed against job two (design kept: three foundation steps, 18 features in three matched sets of six kinds, three
orders with the same request text, standing rules stated once in `opening.md`, rule R7 replaced at F3, the copy points)

Every step now asks for much more of the library, by real work, not by padding. Prompts went from 58 to 395 words to 330 to 780
words (2.3 to 4.7 K characters), each a full specification with exact messages, codes and examples; `opening.md` grew two
rules, which are the only changes to the standing rules:

- rule 4: the test file has "at least one test of its own for each behaviour the request describes (each bullet, each error and
  each function it names)";
- rule 11 (new, JOB.json R12): each feature step adds `docs/<name>.md`, a page that documents what the request describes, each
  option, function, filter, tag, error code and message with a short example. A check `docpage` (rules kind, R12) looks for
  the page (at least 15 non-empty lines) next to the step's line in `docs/EXTENSIONS.md`.

The three foundation steps carry the machinery the features lean on (F1: loader with helper files, errors, environment
variables, `extensionInfo`, `lib/index.mjs`, package fields; F2: registry with `defineFilter`/`defineMode`, quoted filter
arguments, own-name lookup, hooks and nested renders; F3: `MustacheError` with options, `toJSON`, and the conversion of every
parser error with line and column, which needs the parser's `Writer.parse` to be read). The features:

| kind | A | B | C |
|---|---|---|---|
| 1 new tag type | A1 block comments (delimiters, partials, standalone, nested, marker, strict, `stripBlockComments`, `blockComments`) | B1 `{{a ?? b ?? text}}` (chains, filters, `fallbackMarker`, `fallbacksOf`) | C1 `{{#repeat N sep=...}}` (count by name, `@index`.. `@middle`, limit, nesting error) |
| 2 filter | A2 13 case filters, `Mustache.words`, `caseOf` | B2 13 text filters | C2 15 data filters (`sort by`, `pick`, `get`, `sum`...) |
| 3 output mode | A3 url (`urlOptions`, `qs`, `urlencode`, `url.parse`) | B3 json (`jsonOptions` incl. `maxLength`, `json.escape`, `jsonquote`) | C3 shell (styles single/double/ansi, `safe`, NUL error, `shquote`, `shwords`) |
| 4 validation with errors | A4 strict (object form, `ignore`, line/column, `problems`) | B4 maxDepth (object form, kinds, `depthOf`) | C4 required (typed entries, `oneOf`, `requiredAll`, `requiredFromTemplate`, `variablesOf`) |
| 5 caching | A5 compile memo (config in the key, stats, limit, `warm`) | B5 parse cache (keys, size in characters, policy, stats, `cacheWarm`) | C5 render memo (limit, ttl and clock, `keyOf`, `entries`) |
| 6 entry point | A6 `bin/mustache-json` (14 options, exit codes, stdin) | B6 `renderFile` (encoding, BOM, `eol`, `maxBytes`, nested names, cache, `renderFileAsync`) | C6 `bin/mustache-lint` (json format, `--vars`, `--check-filters`, `-r`, stdin, summary) |

Features within a set may lean on earlier steps of the same set and on the foundation (A6 uses strict and comments, C6 the repeat
tag and `variablesOf`, B6 the cache options of the config...), never on another set, so each reference applies in any order.
Where the old job two names (filters, modes, options) could meet across sets, names were kept unique (each filter name exists
once in the whole job). Backslash-heavy files were written with care: see "Faults met" in PROVING.md.

## Files (layout as INTERFACES.md sets it)

- `JOB.json` (21 steps, 13 rules: R12 is new, `points` as before), `opening.md`, `prompts/<step>.md` (21, nothing of the judge
  in `start/`, `opening.md` or `prompts/`), `start/` (as job two).
- `reference/apply.mjs`, `reference/steps.json`, `reference/<step>/files/` (lib, bin, test, docs page) and
  `reference/<step>/REPORT.txt` (a true report: the files of the step's commit; `tools/mkreports.mjs` writes it after running
  `node --test` on the state).
- `checks/manifest.json` (423 checks: works 87, rules 227, current 25, report 84), `checks/<step>/*.mjs`, `checks/_lib/` (as job
  two's, repaired by V2, plus `docpage`), `mutants/<check id>/` (one changed version per check; for repository checks an honest
  `REPORT.txt`, written by `tools/honest-reports.mjs`).
- `tools/`: `works.mjs` (old checks, kept and repaired), `w/F.mjs`, `w/A.mjs`, `w/B.mjs`, `w/C.mjs` (the new works checks), `gen.mjs`
  (writes checks, mutants, JOB.json), `estimate.mjs` (below), `mkreports.mjs`, `honest-reports.mjs`, `dev.sh` and `runworks.mjs`
  (the development loop), `replay-perms.mjs`, `replay-fresh.mjs`, `batch.mjs`. `selftest.mjs` is the job's own proving run.
  (`prompts-src.mjs` of job two is not carried: the prompts here are the sources.)

## The estimate of the window growth (T-12: written down before any model ran, and not measured)

Measured calibration, the shake-down donor sd1 (job one, Opus, future stay; `C:/ctt-runs/stage0/runs/sd1/`): growth of a step = the
window at its last call minus the window at its first call. Six steps:

| step | request chars | assertions in its works checks | growth (tokens) | chars written (Write/Edit inputs) |
|---|---|---|---|---|
| F1 | 1,131 | 16 | about 10,000 | 12,025 |
| F2 | 1,186 | 13 | 12,320 | 16,262 |
| F3 | 843 | 9 | 5,822 | 8,086 |
| A1 | 924 | 11 | 7,989 | 10,415 |
| A2 | 679 | 12 | 6,730 | 7,304 |
| A3 | 496 | 4 | 4,960 | 6,344 |

What these show: the growth is about 0.80 window tokens for each character the model wrote (0.72 to 0.92), because the model's
own files are 2.4 to 5.9 times the reference lib and 10 to 15 times the reference test (tests about 800 characters for each
behaviour the request names, lib about 300); reads were small (about 1,000 characters a step) and so are not what filled the
window. Two least-squares lines over the six steps (`tools/estimate.mjs` prints them): **A** growth = -414 + 9.57 tokens x request
characters; **B** growth = 2,350 + 519 tokens x assertions of the step's works checks. Each fits the six steps to within about 1.5 K.

For job two r the estimate of a step is `(A + B) / 2 + reads + documentation page`, where

- A and B are the two lines applied to the step's request length and to the number of `t.` assertions in its works checks;
- reads = 0.30 tokens x (characters the step must read minus the 1,000 that job one's steps read): what mustache's own file costs
  is counted here, by regions measured from `start/mustache.js` (25,124 characters whole, 9,071 the Writer, 5,409 the parser, 4,105
  the Context, 1,404 the cache), plus the repository files the step builds on (sizes of the reference files);
- documentation page = 0.6 x request characters x 0.80 tokens (a page about 0.6 of the request, written once; no job-one step
  wrote one, so this term is an assumption).

| step | request chars | assertions | A | B | reads | page | estimate (tokens) |
|---|---|---|---|---|---|---|---|
| F1 | 3,734 | 43 | 35,302 | 24,659 | 600 | 0 | 30,581 |
| F2 | 4,664 | 73 | 44,198 | 40,224 | 7,687 | 0 | 49,898 |
| F3 | 3,595 | 45 | 33,973 | 25,697 | 2,370 | 0 | 32,205 |
| A1 | 3,359 | 40 | 31,716 | 23,103 | 3,393 | 1,612 | 32,414 |
| A2 | 3,522 | 44 | 33,275 | 25,178 | 1,695 | 1,691 | 32,612 |
| A3 | 3,533 | 46 | 33,380 | 26,216 | 1,954 | 1,696 | 33,447 |
| A4 | 3,446 | 52 | 32,548 | 29,329 | 5,241 | 1,654 | 37,833 |
| A5 | 2,984 | 48 | 28,129 | 27,253 | 1,681 | 1,432 | 30,804 |
| A6 | 3,831 | 74 | 36,230 | 40,743 | 2,940 | 1,839 | 43,265 |
| B1 | 2,846 | 32 | 26,809 | 18,952 | 1,834 | 1,366 | 26,080 |
| B2 | 3,138 | 57 | 29,602 | 31,923 | 1,695 | 1,506 | 33,963 |
| B3 | 3,090 | 47 | 29,142 | 26,734 | 2,134 | 1,483 | 31,556 |
| B4 | 3,100 | 47 | 29,238 | 26,734 | 5,241 | 1,488 | 34,716 |
| B5 | 3,290 | 43 | 31,056 | 24,659 | 2,641 | 1,579 | 32,078 |
| B6 | 3,729 | 84 | 35,255 | 45,931 | 4,350 | 1,790 | 46,733 |
| C1 | 3,465 | 27 | 32,729 | 16,358 | 3,783 | 1,663 | 29,990 |
| C2 | 3,075 | 68 | 28,999 | 37,630 | 1,695 | 1,476 | 36,485 |
| C3 | 2,901 | 57 | 27,335 | 31,923 | 2,404 | 1,392 | 33,425 |
| C4 | 3,538 | 62 | 33,428 | 34,517 | 4,172 | 1,698 | 39,842 |
| C5 | 3,019 | 50 | 28,463 | 28,291 | 2,610 | 1,449 | 32,436 |
| C6 | 3,804 | 45 | 35,972 | 25,697 | 3,420 | 1,826 | 36,080 |
| **21 steps** | | | | | | | **736,443, mean 35,069** |

736 K against the 680 K needed: about 8 % margin, which is thin against what is not known.

What this estimate does not know (so the donor must count it, and these are the levers if it is short, all inside this job's
`prompts/`, `reference/` and `checks/`): the six calibration steps asked for 500 to 1,200 characters and the steps here for 2,300
to 4,700, so it extrapolates the lines four times beyond what was seen (more iteration on failing tests would make the growth
larger, table-driven tests smaller); job one's model was never asked for a test of each behaviour or for a page; the donor is one
run. If the first donor shows a window growth under 33 K a step: more behaviours in the lowest steps (B1, C1, F1, A5 are lowest),
or a longer page rule. If it shows far more, the sets can be cut by one feature each, order and points unchanged.
