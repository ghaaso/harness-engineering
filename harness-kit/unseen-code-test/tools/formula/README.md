# tools/formula: the pass line and the split's figures

What it does: it computes. Nothing is run and nothing is timed. It answers one question for a job: at what pace of a
plain session (seconds for each counted place) does it pay to split the job, that is, to leave the plain session and
work in parts side by side with a median speed-up of at least 1.5. Marks: [m] measured, [c] computed, [assumed].
All programs need node only (18 or later; run on 24). No package.

## passline.mjs

```
node passline.mjs --places N --share S --check C [--kind thought] [--lanes 16 --slots 4] [--target 1.5] [--parts 1] [--old]
node passline.mjs --places N --share S --check C --pace B        (the speed-up at a measured pace)
node passline.mjs --tables <folder>                              (the whole set of tables; takes minutes)
```

With no arguments it prints its usage and exits 0.

- `N`: the counted places outside tests, from `../count/count-job.mjs`. Not a plan's count of definitions: a plan's
  places are about 2.7 times fewer (2.0 to 3.6 over three jobs) [m].
- `S`: the share of the work that goes through one hand (0 to 1). Typical values on the earlier jobs lie from 0.03 to
  0.31 [c]; from about 0.45 to 0.58 nothing pays up to 60 s a place [c].
- `C`: the seconds one whole check (the full test suite as the judge runs it) takes.
- `--kind`: `thought` (places that need thought; the default and the kind to read for code the models have not seen),
  `linked`, `like`, `cmd`, `recall` (code the model recalls, from two timed runs of well-known code).
- Without `--pace`: the least pace that pays, with the plain session's minutes at that pace, the route the gate takes,
  the median speed-up and the 10th percentile over 600 draws. With `--pace B`: the speed-up at that pace
  (median, 10th, 90th) and the route; route `plain` means the gate keeps the plain session and the speed-up is 1.00.
- Your measured pace for a job is `b = (T - 150) / n` (T: the plain session's wall seconds; n: counted places), as
  `../run/numbers.mjs` gives it.

The line printed by `node passline.mjs --places 600 --share 0.12 --check 300` [m: run 12 December 2026 on the Windows
PC; it runs in under a second]:

```
pass line: 2.8 s a place (a plain session of about 34 minutes on the places); route unit, median speed-up 1.50, 10th 1.25 (600 places, 0.12 through one hand, whole check 300 s, kind thought, target 1.5; estimate, nothing run)
```

This is the figure of the measured-inputs table (2.8 s at 600 places, 12 % through one hand, 300 s check, 16 lanes and
4 slots) [c]. The pace is a pass line, not a prediction: a job whose plain session is slower than it pays to split
[c]. The inputs behind it: the planner's time (9 plans on 3 jobs, so 3 independent), the plain session's time before its
first edit (2 runs), tokens a minute (2 runs); the plain-session pace by kind is not measured on unseen code
[assumed]. The two timed runs were of well-known code the sessions wrote from recall, so the time before the first
edit is likely longer on code the models have not seen, which lowers the line.

## The split's other programs (the upper figure)

Order for one job: `../count/count-job.mjs` (record) -> `count-authors.mjs` (the authors' own change as ties) ->
a head's plan (`PLAN.json`, made by the head sessions of `../split/`) -> `count-plan.mjs` -> `cut-model.mjs`.

```
node count-authors.mjs --record <records.jsonl> --job <job id> --out <folder>
node count-plan.mjs --plan <PLAN.json> --authors <folder>/authors-<job id>.json --job <job id> [--out <file>]
node cut-model.mjs --plans <folder of plan-*.txt> --check <seconds> [--kind thought] [--parts 1] [--out <file>]
```

- `count-authors.mjs`: reads the record and writes `authors-<job>.json` and `AUTHORS.md` (the ties by the optimistic and
  safe readings, and the largest piece, ring, chain and width of the whole change, by places and by lines). This is
  the upper figure of a split: how tied the job is by what the authors really wrote. Needs only node (it uses
  `../count/v2/measures.mjs`).
- `count-plan.mjs`: counts a head's plan: the lower figure (ties the plan itself shows), the upper figure (the authors'
  links between places the plan holds in different pieces), groups, and how many of the plan's places match the
  authors' places by file and name. It writes the figures to `--out` (default `plan-<job>.txt`; JSON inside).
- `cut-model.mjs`: puts each plan's measured structure into the carried formula (`carried-model.mjs`) and prints the
  route and the median speed-up, and the least pace that pays for each kind. Estimates [c].
- The plan file format is that of the earlier cut run: `places` (id, file, name, kind, action, leans), `entries`
  (kind, fixes, readers); `../split/validate-plan.mjs` checks it.

## What was copied, and each change made (reason)

Copied from the sandbox's `scripts/v2/formula/final/`:
`measured/model.mjs` -> `model.mjs`, `measured/passline.mjs` -> `passline.mjs`, `carried/model.mjs` ->
`carried-model.mjs`, `cut/graph.mjs`, `cut/count-plan.mjs`, `cut/count-authors.mjs`, `cut/cut-model.mjs`.

1. Every file ends with `var DONE` and `DONE`.
2. `model.mjs`: no change (it imports nothing). Its comments name `../carried/model.mjs`: that file is here as
   `carried-model.mjs`.
3. `passline.mjs`: the function `passLine` and `speedup` are unchanged. The end of the file, which only wrote the tables
   to a folder of the sandbox, is replaced by the command line above; the table writer is kept behind `--tables
   <folder>` and writes `passline-new.txt` (JSON inside) in place of `.json`.
4. `count-authors.mjs`, `count-plan.mjs`, `cut-model.mjs`: the folders and the three fixed jobs (Hono, Vue core, Black)
   are replaced by arguments, so each runs on one job of yours; their counting is unchanged. `count-plan.mjs` no longer
   reads the plans from the heads' folders of the earlier run. The per-job whole check and kind that `cut-model.mjs`
   held for the three jobs are now `--check`, `--kind`, `--parts`. Output files end in `.txt` (JSON inside) because
   this folder holds no `.json`.
5. `count-authors.mjs` takes `measures.mjs` from `../count/v2/`; `cut-model.mjs` takes `carried-model.mjs` from this
   folder.
6. Not copied: `cut/report.mjs`, `cut/passline.mjs`, `cut/recall.mjs`, `cut/sample.mjs`, `cut/symcount.mjs` and
   `measured/moved.mjs`, `stopgo.mjs`, `tables.mjs` (they write the earlier run's reports or compare old and new inputs).

DONE
