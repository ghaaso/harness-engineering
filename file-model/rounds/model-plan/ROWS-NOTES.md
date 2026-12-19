# ROWS-NOTES: the model build's unit rows (2 Dec 2026)

Brief: `research-tree/build/briefs/MODEL-BUILD-ROWS.md`. 20 rows, `research-tree/build/model-plan/mb-<NAME>.json`, mb-ENV to
mb-SMOKE. mb-G0 has no row (its notes do not say it needs one; it is landed). `dry-pass.json` and `dry-fail.json` are
untouched. The rows were written by a script kept outside the deliverable folder (scratchpad); the files are the record.

## Where each field comes from

| field | source |
|---|---|
| `unit`, `kind`, `model`, `needs` | ORCH section 3. Change: mb-MERGE also needs mb-GCOL (spec, "Changes to the unit list"). mb-SMOKE needs the 19 other rows ("everything"); mb-G0 is not listed as a need (landed, no row) |
| `expected_M`, `limit_M`, `basis` | ORCH section 3 head: Opus 32.3, Sonnet 5.5; limit 48.45 and 8.25 (1.5 x) |
| `plan_rows` | ORCH section 3 column "Builds". mb-ENV has none (ORCH names no C-number for it); C53 is in mb-TRAIN and mb-POD and C59 in mb-EVAL and mb-SMOKE because ORCH names it in both |
| `spec_blocks` | the "Units:" line closing each block M1 to M15 of the specification, plus its "Changes to the unit list" table (mb-ENV: M12, M14; mb-FIX, mb-REPLAY: M15). mb-PARSE and mb-QUEST are named by no block: empty |
| `learning` | ORCH section 6: the learning files by unit. LS1 = MECHANISMS-RANKING, LS2 = MECHANISMS-CALIBRATION, LS3 = MECHANISMS-INTERVALS (the sprint files exist in `docs/program/learning/`). The lecture notes (`tonellotto`, items 2 to 4) that ORCH names for mb-RETR and mb-READ are under `docs/program/hypotheses/one-model/notes/`, not in the learning folder, so they are not in the field |
| `waits_for` | the sprint a unit rests on (ORCH section 3 "Needs" lists LS1/LS2/LS3, which are not rows) |
| `skills` | `worker-skills.json`: the kind's list plus `by_unit`. mb-RETR and mb-READ are build-invariant in ORCH but the file lists their skill under kind "build": the unit entry was followed (ORCH section 5 says their builders load it). mb-POD is build-invariant in the file's terms, but its pod skills are listed under "run" and "orchestrate-deep": they were added by unit name, with the file's condition (only after his word on the rental) |
| `files` | ORCH column "Owns", under `research-tree/build/model2/`. Added: each unit's own test folder `tests/<name>/` (ORCH names `tests/<unit>/` in its first paragraph; only mb-FIX's `tests/fixture/` is in a column). mb-SMOKE's tests live in `smoke/`. mb-ENV's `pyproject.toml` and `tools/` are taken as under the model root (ORCH does not say) |
| `checks` | ORCH "Lands through" plus every item of the specification's change table, and the "Units:" lines' tests |
| `tests` | one command per named test file, the form of the dry rows, on `d2-embed-gpu:4`, with `-e PYTHONPATH=/w/research-tree/build/model2/` so `filefind` imports and `pytest -q`. 86 commands |
| `review_with` | ORCH "Blind reviews": FIX with REPLAY and LABEL; ROWS with MERGE; RETR with READ; GCOL with GMODEL; EVAL with CALIB; TRAIN with POD. Sonnet units: empty list |
| `phase`, `level`, `srs_rows`, `fm_rows`, `lane` | the Rust row's fields kept for compatibility (`lane` as in the dry rows) |

## What the gates read

`G0-NOTES.md` is still a progress log: it does not yet say what the gates read in a row. As told, the rows follow the Rust
plan's format (`EXISTING.md` part 4) and the dry rows. The gate reads, as far as the notes show, `unit` (prefix `mb-`),
`kind`, `model`, `needs`, `limit_M`, `skills`. If the finished notes name another field, the rows need that field added.

## Left open by a source

1. **Test file names are chosen here.** The sources name the checks, not the files; each row says the file the unit must
   create. A unit that must rename one needs its row changed (rows are read from the main checkout at landing).
2. **mb-ENV**: "the image builds offline" and "the test runner" are not a `docker run`. They are recorded in the unit's own
   notes; the four commands run on the built image. `test_bf16_card.py` carries `--gpus all`: `mb-rules.mjs` allows it, but
   the landing check does not go through the card gate, so it fails if a card job holds the card. The top session decides
   whether to run it at landing or at the end check.
3. **mb-SMOKE**: the card run needs his word and is a record, not a landing test. Its three landing commands are the
   parts that need no card (line format, shuffle on processors, the fixture's whole path); the file names are mine.
4. **Package markers.** `filefind/__init__.py` and `filefind/graph/__init__.py` belong to no row. Namespace packages
   (no `__init__.py` above a unit's folder) avoid the question; a unit that needs one must say so in its notes.
5. **Unowned**: no row owns `research-tree/build/model2/` itself, or `tests/` as a folder; only subfolders are owned.
6. **mb-FLOOR**: the "eight scores equal the table's columns" item belongs to the end check, not a row test (ORCH: end
   check; spec: "the end check gains"). Stated in its `checks`.
7. **mb-POD**: MPS cannot be tried on this PC (said in its row). The pod skills are read only after his word on the rental.
8. **Neither token figure was measured on Python model code** (ORCH section 8); stated in each `basis`.

## Checks (run 2 Dec 2026; script outside the folder; `refusal` is `mb-rules.mjs`'s own function)

```
parse ok: 20 rows
missing units: [] extra: []
bad needs: []
path owners duplicated/nested: []
blocks unnamed: []
tests refused by mb-rules: [] total commands 86
acyclic order length 20
limit check true
```

(Every file parses as JSON; every `needs` names a row; no path has two owners or a nested owner; each of the 20 units of
ORCH section 3 has a row; every block M1 to M15 is named by a row; every test command passes the landing check's own rule
for form; the `needs` graph has no cycle; each limit is 1.5 x its expected.)

DONE
