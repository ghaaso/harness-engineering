# tools/count: the counted places of a job

What it does: it counts the places of a job between two commits of a git repository on your machine. A place is a part
of a definition (a function body, its outline, a field, a configuration entry) that the change touches. The count is
the number `n` that the formula in `../formula/` takes. It runs no model and sends nothing out. Marks: [m] measured,
[c] counted by a program, [assumed].

## Use

```
node count-job.mjs <repo folder> <base commit> <end commit> [--out <file>] [--lang ts|py] [--id <job id>]
```

Started with no arguments it prints its usage and exits 0. `base` is the commit before the job's first change and `end`
is the commit after its last. It prints, and the record file holds:

- places in all, and **places outside tests** (this is `n`, the counted places of the formula);
- of those, code places (the rest are configuration places);
- files and added lines outside tests;
- the links between places and the places the two readings (optimistic, safe) see;
- errors reading files, files too large to read (over 600,000 characters), and whether the indexer failed. Read that
  last line first: if it says YES the figures are not a count.

The record is one line of JSON in the `--out` file (default `count-<job id>.jsonl`). The upper figure of a split reads
it: `node ../formula/count-authors.mjs --record <file> --job <id> --out <folder>`, then
`node ../formula/count-plan.mjs ...` (see `../formula/README.md`).

One call on a two-commit range of public Hono (two places outside tests, 76 links) took 26 s on the Windows PC [m,
this PC, 12 December 2026]. A job of about 600 places took minutes here [assumed from the earlier counts: the indexer
runs once on each state of the project; a large project takes the most time]; give the process 8 GB of memory.

## Which languages the counting reads (a fact from the code)

- **TypeScript and JavaScript**: files ending `.ts .tsx .mts .cts .js .jsx .mjs .cjs`, parsed with the `typescript`
  package; the indexer is scip-typescript. Declaration files `.d.ts` are left out.
- **Python**: files ending `.py .pyi`, parsed with the parser inside scip-python (pyright's); the indexer is scip-python.
- **Configuration** files (`.json .yml .yaml .toml .ini .cfg`) are counted as places that are not code.
- **Nothing else.** Go, Rust, Java, C, C++, Ruby, PHP, Swift, Kotlin and every other language are not read at all: a
  change in them gives no places. If no TypeScript, JavaScript or Python file changed, `count-job.mjs` says so and
  stops (exit 2). **A job in another language has no counted places here**; you would need to count its places by
  another means and say how.
- One language a run. A change with both languages is counted in the one with more changed files, and the other is
  named in a note and left out. Pass `--lang` to choose.
- Left out of every count (by path): `node_modules`, `dist`, `build`, `out`, `temp`, `.git`, minified files, lock files,
  snapshots, folders named `fixtures`, `testdata`, `test/data`, `profiling`, files named `CHANGELOG`, `CHANGES`,
  `HISTORY`. A place is "in a test" when its path has a `tests`, `test`, `__tests__` or `spec` folder, or is named
  `test_*.py`, `*.test.ts`, `*.spec.ts` (and the same for js) or `conftest.py`.

## What it needs

- node 18 or later (written and run on node 24), and `git` on the PATH. The repository is read with `git`; it is not
  changed (the states are taken out with `git archive` into a work folder that is deleted at the end; set `COUNT_WORK`
  to choose the folder, default a folder in the system temporary folder; the free space on that disk must be over 4 GB).
- **Three packages that are not built into node, which this folder does not contain and does not install. Providing
  them is a step of yours** (a local install or a container; put them in one `node_modules` folder and point
  `COUNT_NODE_MODULES` at it, default `./node_modules` beside `pkgs.mjs`):
  - `typescript`, version 6.0.3 [m: the version the earlier counts ran with];
  - `@sourcegraph/scip-typescript`, version 0.6.2 [m]: needed for TypeScript or JavaScript;
  - `@sourcegraph/scip-python`, version 0.6.8 [m]: needed for Python (its pyright parser is also loaded from its `dist`
    folder). No Python install was needed on the machine where the earlier counts ran [m].
  Example of a local install of yours: `npm install --prefix <folder> typescript@6.0.3 @sourcegraph/scip-typescript@0.6.2
  @sourcegraph/scip-python@0.6.8`, then `COUNT_NODE_MODULES=<folder>/node_modules`. A newer version may count differently:
  say the version in your numbers.
- With no package at all, `count-job.mjs` prints its usage and `../formula/count-authors.mjs` runs (it needs only node);
  the count itself stops with "Cannot find module".

## What was copied, and each change made (reason)

Copied from the programs of the earlier count (the sandbox's `scripts/v2` and `scripts/lib`), no logic changed:
`lib/git.mjs`, `lib/graph.mjs`, `lib/places.mjs`, `lib/scip.mjs`, `v2/index2.mjs`, `v2/run.mjs`, `v2/facts-ts.mjs`,
`v2/facts-py.mjs`, `v2/rules.mjs`, `v2/measures.mjs`.

1. Every file ends with the two lines `var DONE` and `DONE` (the rule of this folder).
2. `pkgs.mjs` is new: the one place that says where the three packages are. Reason: the originals read them from a
   fixed `tools/node_modules` folder beside the sandbox.
3. `lib/places.mjs`, `v2/facts-ts.mjs`, `v2/facts-py.mjs`, `v2/index2.mjs`: the package paths come from `pkgs.mjs`.
4. `v2/index2.mjs`: the empty environment file that scip-python wants (`[]`) is written to a temporary file just before
   use. The original kept it as a file in the sandbox (and the rule here is no `.json` file in the folder).
5. `v2/run.mjs`: the work folder comes from `COUNT_WORK`; the command line that ran many changes from a selection file
   is removed (it read folders of the sandbox). `stateOf` is unchanged.
6. `v2/facts-ts.mjs`, `v2/facts-py.mjs`, `v2/measures.mjs`: the small test command lines at their ends are removed (they
   read folders of the sandbox). The counting functions are unchanged. The test files were not copied.
7. `count-job.mjs` is new: it does what `one()` of the earlier packet count did (diff, places, the state before and
   after, the record, the readings) for one job, with the commits as arguments. The earlier count took each job's
   commits from a selection file. Its modules are loaded after the usage check so that the usage prints without the
   packages.

DONE
