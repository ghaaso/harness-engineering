# Build report: packet 2 data and tools

## Built (all under packet-2/)
- `tools/places.mjs`, `tools/spans.py`: eligible places, draw, templates, `--verify <clone> <job>`. Writes `places/places.json` (1076 places, ids unique), `places/templates/<job>.json` (6 jobs), `places/SUMMARY.md`.
- `tools/plant.mjs` (+ `tools/plant-check.mjs`), `tools/fastcheck-py.py`, `tools/fastcheck-ts.mjs` (+ `tools/fastcheck-check.mjs`), `tools/reach.mjs` (+ hand-made coverage in `tools/selftest/cov/`), `tools/c5-jobs.mjs` -> `places/c5-jobs.json`.
- All programs pass `node --check` and were run. No path of this PC is in any output file (grep checked on places.json, templates, SUMMARY.md, c5-jobs.json).

## Counts (full detail in places/SUMMARY.md)
Eligible places / drawn: hono-w1-3 111 / c4 34, hono-w5 78 / 33, hono-pr02 63 / 33, black-w2-4 172 / 34, black-pr11 10 / 10, black-pr01 205 / 33, core-w2-4 154 / m1 25, core-pr09 283 / m1 25.
Templates (entries, tokens at chars/4): hono-w1-3 199, 10143; hono-w5 138, 6259; hono-pr02 123, 7108; black-w2-4 261, 13660; black-pr11 11, 186; black-pr01 287, 31470.
c4 places with own entry and read set inside the first quarter / first half of entries: hono-w1-3 1 / 6; hono-w5 4 / 7; hono-pr02 4 / 4; black-w2-4 3 / 6; black-pr11 2 / 2; black-pr01 2 / 2.

## Things that differ from the brief or need the reader's eye
- **black-pr11 has only 10 eligible places** (the job changes 10 functions), so its c4 sample is 10, not 33, with no pool; the Black c4 total is 77, not 100. The m1 split marks all 10. Top-up for black must come from the other black jobs' pools.
- Records name a function by its place at the base commit. When a function was moved to another file (black-pr01 splits one file into many; 186 renames), the place is found by name among the files the job adds or changes, if the name is unique there; `file` is the end file, `baseFile` the old file, `moved` true. Ambiguous names were dropped (0 occurred).
- The record holds two nodes for some functions (same file and name): merged into one place, reach united (hono-w1-3 12, hono-w5 12, black-w2-4 21, core-w2-4 12, core-pr09 3).
- Drops are counted per job in SUMMARY.md: deleted at the end commit (not a place at the end), parser did not find it (hono-w5 42, hono-w1-3 7, hono-pr02 6, black-pr01 6, others fewer), nested function (none occurred).
- Changed/new is by parser (same qualified name in the same file at base); it disagrees with the record's own kind in a few jobs (SUMMARY.md last line of each job). Template entries not found by the parser: hono-w5 46, hono-w1-3 15, black-pr01 11, hono-pr02 6, black-w2-4 1. Template cycles: many entries had to be placed by the cycle rule (e.g. black-pr01 201 of 287), since data links make dense cycles; this makes the order of leaning close to file/line order in cyclic parts.
- Class entries in templates are whole text, as briefed; black-pr01's template is 31 K tokens.
- Counted reach lists test files of the record, which include a few non-test-named files the count treats as tests (for example `benchmarks/handle-event/index.js`).
- places.json holds `sample` (c4, pool, m1 for Vue core, or null), `m1` (true for the m1 subset), `poolOrder`.
- c5-jobs.json: n and n_s are from the first packet's SELECTION.md table, except black-w2-4 and the chosen jobs which use the count's own union figures (795 / 573; pr11 485 / 485; pr01 493 / 454). The test command of each job was derived from its end commit's tox.ini / .travis.yml by me (python tests/test_black.py for pr08, pr04, w2-4; pytest with no_python2 for pr01; no_jupyter for the rest); given tests = added or changed test/fixture files of the range. Plan law seconds: 93.6, 174.1, 217.6, 266.1, 329.6, 513.0, 517.7, 673.3.
- A stray `t.tar` created by a failed first attempt in the hono clone was removed at once; `git status` of the clone is clean. No other change to the clones.

## Checks
- `--verify`: hono-w5 (90 places) 0 mismatches; black-pr11 (10) 0; black-pr01 (205) 0 (run on the local clone, same as the source; not yet on a different clone).
- Plants (`tools/plant-check.mjs`, 50 drawn places each, seed 20261211+i): TypeScript 27 planted, 23 refused (no operator applies: short bodies with no comparison, number, boolean, sign or throw), 0 fail to parse (TypeScript parser). Python 33 planted, 17 refused, 0 fail `ast.parse` (container). Operators used TS: number 9, comparison 7, boolean 7, error-drop 3, sign 1; Py: number 15, comparison 9, boolean 4, sign 3, error-drop 2. A bare number plant is never in a string or comment (AST for TS, own lexer for Python). Refusal rate is high for small places; draw more places per plant if 57 plants a codebase are needed (the pools allow it).
- fastcheck (`tools/fastcheck-check.mjs`, five places each, authors' file passes, then the file with the place replaced by a plant): Python worker in a container: authors' text ok on 5 of 5; median 94 ms a check (includes pipe into the container); the planted texts passed (these plants change values, not names; the check finds undefined names and syntax errors only). TypeScript worker (LanguageService on the compiler at kit-sandbox's tools, temporary `git archive` export of hono-w5's end tree without its node_modules, deleted after): authors' text ok 5 of 5; median 106 ms; 2 of 3 planted checks that ran flagged a new type error (`parseBody`), which shows the relative verdict works. The first call of a worker is slower (cold program); the median includes it. With the codebase's real node_modules the baseline will differ, but the verdict is relative.
- reach: hand-made istanbul and coverage.py files in `tools/selftest/cov/`: a file executing a line inside a span reaches the place; one executing a line outside does not; coverage.py path suffix match works. Use `--job` since the same path occurs in several jobs.

## Not done / limits
- Python qualified names of nested functions and Black's old Python 2 grammar files that 3.12 cannot parse: no such drop occurred in the jobs (parseError count 0 in the Python results), but a parse failure would show as "parser did not find it".
- `--verify` was run only on the local clones.
- Tokens and tool calls: about 45 tool calls; tokens not visible to me (estimate 0.4 to 0.6 M).

DONE
