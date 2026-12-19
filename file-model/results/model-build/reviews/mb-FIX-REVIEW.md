# Review of mb-FIX with mb-REPLAY and mb-LABEL (the one blind review, kind refute, Opus, 2 Dec 2026)

Brief: `research-tree/build/briefs/MODEL-BUILD-REVIEW.md`. Read first: `worker-skills/OVERRIDES.md`, then as reference
`copies/code-review-and-quality/SKILL.md` and `copies/writing-good-tests/writing-good-tests.md`. The claims tested: the
rows `model-plan/mb-FIX.json`, `mb-REPLAY.json`, `mb-LABEL.json`; blocks M8, M9 and M15 of
`docs/program/hypotheses/one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md`; the data contract v0.3
(`docs/program/hypotheses/one-model/DATA-CONTRACT.md`, cited DC <line>); the last sections of
`docs/program/learning/MECHANISMS-DATA.md`. The builders' notes were read last.

Work as landed: `mb/land` at `d86640c2` (mb-FIX landed as `31373e7f`, mb-LABEL as `d4379205`, mb-REPLAY as
`b6e74837`), scratch copy `C:/model-build/reviews/mb-FIX` (detached worktree, removed at the end). Every container:
`d2-embed-gpu:4`, `--network none`, one at a time, each shell call under 240 s. Paths below are under
`research-tree/build/model2/` unless they say otherwise. Entries are written in the order they were reached: the leak
first.

## 0. The row tests as written (scratch copy, clean, HEAD d86640c2)

```
docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q <file>
tests/fixture/test_determinism.py        4 passed in 1.33s
tests/fixture/test_planted_token.py      5 passed in 1.01s
tests/fixture/test_contract_columns.py  39 passed in 4.56s
tests/fixture/test_added_cases.py       20 passed in 1.24s
tests/replay/test_no_leak.py            14 passed in 1.31s
tests/replay/test_same_inputs.py        11 passed in 1.73s
tests/replay/test_properties_histories.py 2 passed in 28.54s
tests/labels/test_label_mapping.py      10 passed in 1.83s
tests/labels/test_carried_ranges.py      6 passed in 1.45s
tests/labels/test_weights.py             9 passed in 1.56s
```

## 1. The leak (mb-REPLAY with the stand-in of mb-FIX)

How a statement was broken: one exact-string replacement in the scratch copy, the named test files run, the file
restored. Driver and list: scratchpad `mut/driver.py`, `mut/muts.json`; each batch ran as
`docker run --rm --network none -v C:/model-build/reviews/mb-FIX:/w -v <scratch>/mut:/m -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 /m/driver.py /m/muts.json <ids>`.

**1.1 breaking. The question record handed over is fixed by no test: the answer's unit id put into an input passes
all 25 leak and same-input tests.** `filefind/replay/driver.py:87` (`QuestionInput.from_row`) is the one statement
that chooses which columns of a question row are "available at use"; `filefind/replay/inputs.py:36` writes that
record into the inputs. Broken as `text=row.text + "\n" + row.unit_id` (the answer's unit: `pr-4` for I1/1,
`c-<sha12 of late>` for I3/1, `c-<sha12 of fix5>` for E1/1, each a later commit than the question's base):
```
R13	not caught	25 passed in 2.21s      (tests/replay/test_no_leak.py, tests/replay/test_same_inputs.py)
```
Why nothing sees it: the token is not in any question row; `test_no_leak.py:52` looks for later commits' full
40-hex ids only (a unit id holds 12); the cut-clone comparison builds the same record on both sides; no test compares
the record with hand-worked values. The same holds for `source` (`c-<sha12>` of the fix for C2 and I3 questions) or any
flag (`text_edited_later`, `several_fixes` are facts about later history). This is the row's own invariant ("no leak";
DC 277: inputs from `base_commit` + `patch` only) broken with no test failing. Wanted: per fixture question, the
record in the inputs equal to the six at-use values written by hand, and none of the other five columns' values in
the bytes.

**1.2 the tests see a real leak, not only the planted one (checked, no fault).** Token-free leaks were planted and
caught; what caught them was the hand-worked reachable set (`test_no_leak.py:49`) and the cut-clone comparison
(`test_same_inputs.py:54`, `:69`, `:88`), never the token (`:48`):
```
R2  history also walked from every branch head but main (p2, r2, s2, c6b, t1: no token)   CAUGHT 19 failed, 6 passed
R4  history = reachable set + every commit whose committer time is before asked_at         CAUGHT 12 failed, 13 passed
    (for I2/1 this pulls in r1 and r2, PR #2's own commits, dated 03-16 and 03-17, before the question at 03-17 12:00:
     the answer's own change, with no token in it)
R1  history and tree from refs/heads/main                                                   CAUGHT 14 failed
R5  GIT_NO_REPLACE_OBJECTS dropped (driver.py:147)                                          CAUGHT 1 failed [replace]
R6  the patch skipped (driver.py:365)                                                       CAUGHT 1 failed, 24 passed
R7  only first parents followed (driver.py:237)                                             CAUGHT 6 failed, 19 passed
```
The planted token sits in one commit, `future`, at main's tip after every question. It is reached only by a reader
that goes to main's tip or to all refs. A leak by commit dates, by another branch, by the fix's own commits (I2/1),
or through a table other than git never touches it. For the driver this is covered. A later unit whose no-leak test
only looks for the token would pass with any of these leaks; it needs the reachable set or the cut clone as well.

## 2. Every statement broken (one at a time, restored after its run)

57 broken, 47 caught, 10 not caught (one of them, R10, equivalent). Lines are on `mb/land` d86640c2.

| id | statement broken (file:line) | printed | caught |
|---|---|---|---|
| R1 | history and tree from refs/heads/main (`replay/driver.py:418`) | 14 failed | yes |
| R2 | also walk every branch head but main (driver.py:418) | 19 failed, 6 passed | yes |
| R4 | add every commit dated before asked_at (driver.py:418) | 12 failed, 13 passed | yes |
| R5 | replace refs honoured (driver.py:147) | 1 failed, 13 passed | yes |
| R6 | patch skipped (driver.py:365) | 1 failed, 24 passed | yes |
| R7 | first parents only (driver.py:237) | 6 failed, 19 passed | yes |
| R8 | root commit's touches dropped (driver.py:302) | 1 failed, 26 passed (property test only) | yes |
| R9 | rename options not passed to diff-tree (driver.py:309) | 2 failed, 9 passed | yes |
| R10 | `--diff-algorithm=myers` dropped (driver.py:309) | 13 passed | no: equivalent (plumbing reads no diff.algorithm; myers is the default) |
| R11 | the cut clone holds everything (driver.py:438) | 8 failed, 3 passed | yes |
| R12 | touches left out of the inputs (`replay/inputs.py:57`) | 2 failed, 23 passed | yes |
| R13 | answer's unit id in the question record (driver.py:87) | 25 passed | **no** (entry 1.1) |
| R16 | sub-folders not read (driver.py:266) | 9 failed, 16 passed | yes |
| R18 | commit text for the encoder left out (inputs.py:56) | 1 failed, 24 passed | yes |
| F1 | the generator's git inherits the caller's environment (`contract/standin.py:40`) | 1 failed, 3 passed | yes |
| F2 | commit times read as local time (standin.py:57) | 4 passed in the UTC container; with `-e TZ=Asia/Kathmandu`: 1 failed (`test_build_equals_the_checked_in_file`) | only in a non-UTC container (entry 4.4) |
| F3 | token also in `shift`'s calc/fmt.py (`contract/standin_history.py:101`) | 2 failed, 3 passed | yes |
| F4 | token taken out of future's core.py (standin_history.py:83) | 1 failed, 4 passed | yes |
| F5 | column landed_src dropped (`contract/schema.py:295`) | 2 failed, 33 passed, 4 errors | yes |
| F6 | a cell's record may hold extra keys (schema.py:247) | 39 passed | **no** |
| F7 | a probability above 1 accepted (schema.py:109) | 48 passed | **no** |
| F8 | Parquet types not checked (`contract/readers.py:139`) | 1 failed, 38 passed | yes |
| F9 | old_path rule off (schema.py:361) | 2 failed, 37 passed | yes |
| F10 | id's tier rule off (schema.py:368) | 1 failed, 38 passed | yes |
| F11 | train_until < test_from not checked (readers.py:70) | 1 failed, 38 passed | yes |
| F12 | JSON times in any ISO form, offset dropped (schema.py:145) | 2 failed, 37 passed | yes |
| F15 | n_in_unit 0 accepted (schema.py:311) | 48 passed | **no** |
| F17 | naive or shifted Arrow times accepted (schema.py:151) | 1 failed, 38 passed | yes |
| L1 | map_line: `>` for `>=` (`labels/carry.py:165`) | 5 failed, 5 passed | yes |
| L1b | map_line: a deletion counted before its own line (carry.py:165) | 4 failed, 6 passed | yes |
| L2 | a line changed in between maps to nothing (carry.py:164) | 3 failed, 7 passed | yes |
| L3 | pure insertion keeps only the line before (carry.py:179) | 4 failed, 6 passed | yes |
| L4 | a rename read under its new path (carry.py:251) | 5 failed, 5 passed | yes |
| L5 | rename map reversed (carry.py:115) | 1 failed, 9 passed | yes |
| L6 | files created in between not detected (carry.py:268) | 6 failed, 4 passed | yes |
| L7 | incidental rows taken as right (carry.py:285) | 4 failed, 12 passed | yes |
| L8 | own-file guard off (carry.py:277) | 1 failed, 9 passed | yes |
| L9 | equal commits carry to nothing (carry.py:261) | 3 failed, 7 passed | yes |
| L10 | carried-to-nothing flag never set (carry.py:283) | 2 failed, 14 passed | yes |
| L11, L12 | skeleton always / never right (`labels/units.py:60`) | 2 failed each | yes |
| L13 | fall-back takes the last window, not the first (units.py:49) | 10 passed | **no** |
| L14 | overlap test strict (units.py:24) | 4 failed, 12 passed | yes |
| L15 | fall-back flag not set (units.py:50) | 1 failed, 9 passed | yes |
| L16 | stored runs dropped (`labels/store.py:111`) | 4 failed, 2 passed | yes |
| L17 | stratum shares counted by repository (`labels/weights.py:40`) | 3 failed, 6 passed | yes |
| L18 | p_depth not applied (weights.py:61) | 2 failed, 7 passed | yes |
| L19 | no cap (weights.py:119) | 3 failed, 6 passed | yes |
| L20 | cap at the mean (weights.py:113) | 2 failed, 7 passed | yes |
| L21 | `training_questions` returns every question (weights.py:130) | 25 passed | **no** (entry 3.1) |
| L22 | draw probability ignored (weights.py:80) | 1 failed, 8 passed | yes |
| L23 | n_in_unit ignored in training (weights.py:119) | 4 failed, 5 passed | yes |
| L24 | kinds pooled (weights.py:109) | 4 failed, 5 passed | yes |
| L25 | rename-limit flag never set (carry.py:121) | 16 passed | **no** |
| L26 | mean's denominator over all weights (weights.py:90) | 1 failed, 8 passed | yes |
| L27 | draw probability above 1 accepted (weights.py:78) | 9 passed | **no** |
| L30 | a masked file gives a training pair (carry.py:291) | 1 failed, 15 passed | yes |

## 3. The labels (mb-LABEL)

**3.1 breaking. M8 point 1's rule "a question with no rankable right file gives no training pair" is code that no
test and no caller runs, and the training weights take whatever they are handed.** `filefind/labels/weights.py:127-130`
(`training_questions`) is called nowhere on `mb/land` (grep of model2: its definition only), and L21 (it returns every
question) passes all 25 label tests. `training_weights` (weights.py:105) refuses nothing. Handed the questions with no
pair, it spreads each repository's total of 1 over questions that give no example, so the total over the examples
that train falls below 1 in exactly the repositories with added-file or incidental-only answers. Handed two groups at
once, it scales and caps them together (probe P2: `gh-1` train and `gh-3` valid weighted in one call, no refusal).
The row's check "every repository's training total as stated" then fails with no test failing. mb-ROWS (it writes the
training weights) depends on this without anything saying so. Wanted: `training_weights` takes `has_pair` per
question and the group, and refuses a question with no pair or from another group; one test with a no-pair question.

**3.2 for the end. Labels read the clone's own rename limit; the replay does not (M15 point 3: "Labels and inputs must
agree on which file is which").** `carry.py:81` gives git only `-M`; `carry.py:63-72` keeps out system and user
configuration but not the repository's own. The replay passes `-M50% -l1000` (driver.py:65-71). Probe P1 (two inexact
renames between base and label_base, clone config `diff.renameLimit=1`):
```
clone with no config     : [('right', 'x1.txt', [((2, 2),)], ())]
clone with renameLimit=1 : [('created_between', None, [], ('rename_limit_hit',))] n_right 0 has_pair False
replay touches at c1 (same clone): [('R', 'x1.txt', 'y1.txt'), ('R', 'x2.txt', 'y2.txt')]
```
A right file is dropped and the question loses its pair. Only a flag says so, and L25 shows no test reads that flag.
The two sides also take the rename setting as two separate values (a `rename_args` tuple, a `RenameConfig`), and
nothing ties them when `meta.json` states one.

**3.3 for the end. The own-file guard misreads paths that git quotes or that hold a space** (`carry.py:229-235` splits
on the first space and does not unquote). Probe P3: `diff --git a/pkg/with space.md b/pkg/with space.md` -> own =
`['ace.md b/pkg/with space.md', 'pkg/with']`; `"a/pkg/caf\303\251.py"` -> `['/pkg/caf\303\251.py"']`. In both cases
the patched file, given as its own answer, is NOT refused and becomes `right`: its lines are counted at the unpatched
base while the inputs hold the patched file.

**3.4 for the end. A planted-fault question (tier E4) cannot be labelled.** DC 160: its patch is the planted change and
its answers are the planted files; `carry.py:277` refuses every such row (probe P4: `LabelError: gh-9/E4/1: m.py is in
the question's own patch`). Its `label_base` ("the fix's own parent") is not a commit either. This raises, so it is not
silent; the stand-in has no E4 question, so no test has met it.

**3.5 for the end. The stand-in cannot tell apart the readings of the skeleton rule (the builder handed this point
back, `units.py:9-10`).** Probe P6: a hunk over `X = 1` and `def f():` carries to one run (1,2); only `function:f` is
right, not the skeleton, though a module-level line changed. The same hunk on line 1 alone makes the skeleton right.
The stand-in's module-level hunk (I1/1, line 3) has blank lines round it, so both readings give the same answer
there. Nothing catches L13 (first window) either: the only fall-back file with windows has one window.

**3.6 checked, no fault:** every hand-worked value in `tests/labels/test_label_mapping.py` was worked again from the
file versions in `standin_history.py`: I1/1 (CORE_2 -> CORE_3 inserts after line 2; (4,1) -> 3; (7,0) -> lines 7, 8
-> 6, 7), I2/1 (a rename at label_base read under its old path, identity map) and C1/1 ((3,0) -> 3, 4). The line map
was read against git's -U0 header rules for deletions (`+n,0` sits after new line n) and insertions (`-n,0`), and the
weights' formulas against M9 point 3 word by word. The measure weights match M9 point 3. The training weights match
it on the questions handed in.

## 4. The stand-in (mb-FIX): the cases of the contract it lacks

Present, and checked against git by its tests: the eleven cases of DC 274-276; M15's added cases; tiers C1, C2, I1,
I2, I3, E1, E2; changes M, A, D, R; merge methods merge, squash, rebase, direct; landed_src push and committer; an
unmerged PR; a question whose base is a branch commit (E2/1); PR commits dated before a question and not reachable
from its base (r1, r2 for I1/1 and I2/1). What it lacks, and so no later unit is tested on:

**4.1 for the end.** Tiers E3, E4 (asked_at null, patch = the planted change, answers = the patched files: entry 3.4)
and E5. `incidental` values other than none and lockfile (generated, vendored, format_only, binary, bot_edit,
bulk_rename). The question flags is_bot, is_bulk, time_suspect and several_fixes (false on every question). Link kinds
cross_ref and manual. `depth` git and rerun. A repository with no host (`local-<name>`, host_id null, created_at null,
has_host false: DC section 13). A second repository, cluster, stratum or group, or a fork, so the shares and M13's
train-only rule have nothing to work on.

**4.2 for the end; this one bears on the leak.** There is no `time_suspect` history (committer time before author
time; mainline times going backwards). The replay hands every reachable commit's author and committer times to the
inputs with no check against asked_at (driver.py:410-423). DC 77-80 puts the guarantee on Player 1's check 2, and no
Player 2 code checks it again at load (D 9.4). No question is asked between a commit's committer time and its landed
time (merge1 at 10:00:00 / 10:00:30, r1x and r2x at 09:00:00 / 09:00:30 have none in between), so "visible =
landed_at" never decides anything for any question. The stand-in's own check 2
(`tests/fixture/test_added_cases.py:270-275`) treats p1 and p2 as branch commits (committer time), although merge1
puts them on main. That is lenient, and harmless here.

**4.3 for the end.** It has no binary file, no text that is not UTF-8, no symlink, no submodule, no executable mode, no
file without a final newline, and no path with a space or a non-ASCII character. Probe P5: one Latin-1 text file in a
tree stops the whole question (`ReplayError: docs/old.txt: not UTF-8`, `replay/driver.py:108-114` via
`inputs.py:38-39`); in a real repository that would stop every question of it. It raises, so it is not silent.

**4.4 for the end. The determinism test's time zone does nothing.** `tests/fixture/test_determinism.py:28`
(`monkeypatch.setenv("TZ", ...)`) changes no zone in the running process (there is no `time.tzset()`), and the
generator's git gets `TZ=UTC` from `git_env`. F2 (commit times read as local time) passes it. Only the checked-in JSON
catches F2, and only in a container whose own zone is not UTC.

**4.5 for the end. Typed-reader rules that no test holds:** F6 (a struct cell with an extra key is dropped, not
refused), F7 (p_incl or p_depth above 1 read as valid, though the weights divide by it), F15 (n_in_unit 0 read as
valid) and L27 (a draw probability above 1). The contract's `versions_missing` flag (DC 205) has no column in
`issue_versions`.

## 5. The seams

- **5.1 for the end.** The question record carries `question_id` = `<repo_id>/<tier>/<n>` into the inputs
  (`inputs.py:36`). The tier records how the question was made; a user does not hand it over (DC section 1). Nothing
  stops a later unit reading it as a feature.
- **5.2 for the end; mb-EVAL depends on this seam.** `stratum_group_shares` (weights.py:34-47) computes "the share of
  its stratum's drawn clusters that went to its group" from the repositories it is handed. Probe P2: handed the
  validation group only, it gives every share as 1.0 and `gh-3` a weight of 5.0 instead of 15.0, with no error. Every
  drawn repository must be passed in, and nothing refuses a subset.
- **5.3 checked, no fault.** Times: the typed rows hold UTC datetimes, `QuestionInput.from_row` writes the contract's
  JSON form, and the replay's commit times use the same form, so string order is time order. Labels and inputs number
  lines the same way (git and `parse/spans.py:190-192` both split on `\n` only). A right file is never a patched file
  (carry.py:277, except in entry 3.3), so the carried base lines are the lines the parser saw.

## 6. The builders' notes (read last)

What they already said: mb-REPLAY 1a lists the six columns of the question record as a reading (entry 1.1 is about
the missing test, not the reading); 1e says non-UTF-8 text raises (4.3); 2 says "labels and inputs must use the same"
rename setting (3.2 shows they do not by construction); 6 says the driver trusts base_commit (4.2). mb-LABEL 2 (the
skeleton reading, 3.5), 7 (training weights over the questions handed in; `training_questions` keeps those with a
pair; entry 3.1 adds that no test or caller holds it), 9 (rename limit not stated). mb-FIX 9 (check 2's reading).

Handed-back points that another unit of this group depends on with nothing saying so:
- **mb-FIX 5 (hunk numbers at zero context; a pure insertion's old_start is the line it follows)** -> mb-LABEL's
  `label_lines` (carry.py:170-179) takes the line before and after exactly on this reading. If Player 1 numbers an
  insertion by the line after it, every pure-insertion label moves by one line, with no error.
- **mb-FIX 2 (JSON forms: flags as an object of six booleans, hunks with four keys)** -> read by mb-REPLAY
  (`from_row`) and mb-LABEL (`a.hunks`); M15 point 2 confines a change to the JSON adapter, as built.
- **mb-FIX 6 (C1's label_base)** -> mb-LABEL; it carries either way (its note), checked on C1/1 only.
- **mb-REPLAY 2 and mb-LABEL 9 (rename setting)** -> each depends on the other's reading; nothing ties them (3.2).
- **mb-FIX 1 (asked_at null only for E4)** -> mb-REPLAY's `QuestionInput` takes None; mb-LABEL cannot label E4 (3.4).

## 7. Not checked

- Units outside the group (mb-PARSE, mb-QUEST, mb-STORES, mb-TRAIN, mb-POD) beyond the seams named; unlanded units
  (mb-EVAL, mb-ROWS) not read: entries 3.1 and 5.2 name what they will depend on.
- Every one of the 15 answer rows' hunks by hand: I1/1, I2/1 and C1/1 were worked again; the rest rest on
  `test_check_4` (the hunks against git's own diff), which held.
- M9 points 2, 4, 5 (sample, interval, more-hours rule): mb-EVAL's.
- Hypothesis tests ran with their own example counts and no other seed; the property generator's coverage events
  were not printed.
- No Player 1 fixture exists to run the seam tests on; nothing ran on the card.

Scratch copy before removal and its removal:
```
git status --short | wc -l -> 0
HEAD -> d86640c2ab8247b6ef60f932d96b7b7627428188
git -C C:/model-build/repo worktree remove --force C:/model-build/reviews/mb-FIX -> exit 0
worktrees left under reviews/mb-FIX -> 0
```

DONE
