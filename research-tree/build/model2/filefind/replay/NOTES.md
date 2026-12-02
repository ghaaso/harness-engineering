# mb-REPLAY notes (the replay driver, C01; the seam tests no leak, C57, and same inputs, C58)

Written as the work went; the last line is written last. Kept in this folder (one of this unit's own paths), not at
the copy's root, for the reason mb-FIX gives (mb-ENV's root `NOTES.md` would collide at landing).

## Read before code (2026-12-02)

OVERRIDES.md; three of the four skills named, in full (verification-before-completion, writing-good-tests,
property-based-testing with its generating reference); diagnosing-bugs not opened: no fault went past one hypothesis.
The common brief; the row `mb-REPLAY.json`; the owner's words (MODEL-BUILD-STATE.md section and his four answers;
DATA-CONTRACT-STATE.md); the specification's "Names used here", "Shortfalls", M15 in full, "Changes to the unit
list", "What stays to be measured"; INVENTORY part A rows C01, C57, C58 (and C02 to C10, C59 for what reads this
unit's output); the data contract v0.3 in full; PD P1, P2, P3 (lines 132-213); MECHANISMS-DATA.md in full (D 1.2,
4.4, 6.1-6.4, 7.1, 9.1, 9.4 are the ones this unit rests on); LANDING-NOTES.md; mb-FIX's and mb-PARSE's notes and the
code they landed.

Copy `C:/model-build/units/mb-REPLAY`, branch `mb/u/mb-REPLAY`, cut from `mb/land` at 31373e7f. Image
`d2-embed-gpu:4`: git 2.39.5.

## What was built

Under `research-tree/build/model2/` (this unit's two paths only):

| file | what |
|---|---|
| `filefind/replay/driver.py` | `replay(git_dir, QuestionInput, RenameConfig) -> Replay`: the files of the tree the question sees (base commit, then the question's patch applied by `git apply` in an empty folder outside any repository, to copies of the files the patch names), every commit reachable from the base (sha, parents, author and committer time in UTC, message), and per commit and per parent the files it changed (`Touch`: path, old path, git's status, similarity, lines added and removed). `cut_clone(src, commit, dest)`: a bare repository holding exactly the objects reachable from one commit (`pack-objects --revs` into `index-pack`); the source is only read |
| `filefind/replay/inputs.py` | `input_rows` / `input_bytes`: every input row of a question as sorted JSON texts (question record, files, parser rows from mb-PARSE, commits, touches, the text handed to the encoder for every span and commit): the comparison form of M15 point 4 |
| `tests/replay/test_no_leak.py` | C57: the token, every later commit id and every later file absent for all 8 stand-in questions; history equal to the hand-walked ancestor sets; the patch applied and the answer not (C2/1, C1/1, by hand); a clone with a replace ref, a graft or refs pointing at the planted commit gives the same bytes |
| `tests/replay/test_same_inputs.py` | C58: for all 8 questions, bytes from a clone cut at the base equal bytes from the full clone, and the cut holds exactly the hand-counted commits and no token; the rows cover the kinds M15 point 4 names that exist; the full clone's own configuration (rename detection off, limit 1, patience, quotePath, noprefix) changes nothing; a hand-written history with two inexact renames in one commit under `diff.renameLimit=1` gives the same bytes and two R rows |
| `tests/replay/test_properties_histories.py`, `histories.py` | Hypothesis over generated histories (1 to 8 commits with merges and up to two moves per commit, a planted commit and commits after it, refs anywhere, a drawn patch, drawn parser and rename settings; 200 examples each, no example database): no leak and same inputs under a hostile full-clone configuration; oracles from the generator's own model for the history (ancestors, parents in order), the tree (base plus the patch's paths from the target) and the touches (changed paths per commit and parent; added minus removed equals the change in line count) |

How the rule "only through git at base_commit plus the patch" is held, by construction, not by filtering: every
object read is reached from the base by ids inside objects (commit to tree and parents, tree to entries); no ref,
tag, `--all`, reflog or object listing is read; commits are parsed from raw bytes (grafts and a commit-graph cannot
change parents); `GIT_NO_REPLACE_OBJECTS=1`; no system or user configuration; every diff option that changes a result
is on the command line (`-M`, `-l`, `--diff-algorithm=myers`, `--no-ext-diff`, `--no-textconv`), because `diff-tree`
reads `diff.renameLimit` from the clone's own configuration (checked in the image: with the limit at 1, two inexact
renames come out as D and A rows).

## Tests

The three landing commands of the row, each through the lane (`run-in-image.mjs`: kit-queue, `docker run --rm
--network none`, `d2-embed-gpu:4`), one container at a time, on the state committed with these notes, as printed:

```
test_no_leak.py:              14 passed in 1.52s    exit 0
test_same_inputs.py:          11 passed in 1.87s    exit 0
test_properties_histories.py:  2 passed in 28.77s   exit 0
```
Hypothesis statistics (one run, before the two-moves change): 200 passing per property; events in the oracle test:
merge 24 %, rename 22 %, patch 17 %, histories of 1 to 7 reachable commits.

Each invariant shown failing once on a broken copy (copies in this unit's scratch folder, one mutation each in
`driver.py`, the same image, network off), then passing on the real copy above:

| invariant | mutation | result on the broken copy |
|---|---|---|
| no leak (reads only from the base) | the walk also starts from every branch (`rev-parse --branches`) | 24 failed, 2 passed (all but the two tests of the tree's files, which the walk does not touch) |
| replace refs are not followed | `GIT_NO_REPLACE_OBJECTS` dropped | 1 failed: `test_a_clone_that_points_at_the_future_changes_nothing[replace]` |
| inputs are base plus the patch | the patch skipped | 2 failed: the hand-worked patch test, the tree oracle |
| the clone's configuration changes nothing | `-l<limit>` dropped from the command line | 2 failed: the property same-inputs test, `test_the_clones_rename_limit_changes_nothing` |
| the cut is a cut | `cut_clone` packs `--all` | 8 failed: every `test_cut_clone_and_full_clone_give_the_same_bytes` |
| touches against every parent | merges diffed against the first parent only | 1 failed: the touches oracle |

The rename-limit mutation first passed every test (26 passed): the stand-in has one rename per commit. The two tests
that now catch it were added for that; the other five mutations were run before that addition (the tests only grew).
No graft mutation was run: the driver calls no command that reads grafts; the graft case stands as a guard.

## Handed back (open in the designs and the specification; nothing decided, each with its facts)

1. **The driver's output form** is not defined (INVENTORY C01: "output form not stated"). Built as above; the points
   inside it that change an input, each a reading to confirm, not a choice to keep:
   a. **The question record** carries `question_id, kind, text, asked_at, base_commit, patch`. Not carried, as not
      handed over at use: `tier`, `unit_id`, `n_in_unit`, `source`, `flags`. Whether `kind` and `trace_present` count
      as handed over (PD P3: kind from the caller or by pattern) is open.
   b. **A merge's change**: touches are recorded against every parent (the lossless fact, D 4.4). Whether the
      change-facts store counts a merge against its first parent, all parents or not at all is not said in PD P2.
   c. **Commit facts**: sha, parents, author and committer time (UTC), message. No author identity (PD P2 names no
      column; the contract codes people, git holds names). `landed_at` is not in git, so it is not read.
   d. **Encoder text**: a span's content and a commit's message, verbatim. Any template or path prefix the encoder
      unit adds is not specified.
   e. **Binary files**: git's rule (a NUL in the first 8000 bytes); `.gitattributes` not read. A text file or a commit
      message that is not UTF-8 raises (DC section 3 says UTF-8; no fallback). Real repositories hold some; the rule
      for them is open. Symlinks and submodules are recorded, not parsed.
   f. **Patch application**: `git apply` with its defaults (no 3-way); a patch that does not apply raises; a file's
      mode after the patch is read from the executable bit.
2. **Rename detection** (M15 point 3, "git's default until it is stated"): plumbing `diff-tree` detects none by
   default; the porcelain detects renames at 50 % since git 2.9 (`diff.renames=true`), limit 1000. Read as the latter:
   `GIT_DEFAULT_RENAMES = RenameConfig("50%", 1000)`, copies not detected. It is a parameter, so meta.json's value
   goes in when Player 1 states it; labels and inputs must use the same one (D 1.2).
3. **M15 point 4 in part**: the word index, the link edges and the row of exact columns are built by mb-STORES and
   mb-GCOL, not yet landed. This unit's comparison covers the files, the parser's rows, commits, touches, encoder
   texts and the question record; the stores' own landing test ("stores from a cut clone equal stores from the full
   clone") is where the rest is compared.
4. **Parser settings** (mb-PARSE point 2): window size, overlap and token counter have no value; the tests use
   fixtures (20, 5, whitespace words) and the property test draws them.
5. **Languages** (mb-PARSE point 1): `input_rows` parses every text file and so raises `GrammarUnavailable` on a
   repository holding any file of a code language without an offline grammar (`.sh`, `.go`, ...). The stand-in has
   none.
6. **Time**: the driver applies no time filter; it trusts `base_commit` (DC section 4's guarantee, Player 1's check
   2). A wrongly chosen base is not caught here.
7. **Cost not measured**: each replay re-reads and diffs the whole reachable history (two batched `diff-tree --stdin`
   calls). On large repositories the stores may need to read once per repository and take views per question (PD P2
   says counts are views at the moment); not measured.
8. **Shared scratch folder**: the scratch folder of this session is shared with other units' workers; a file of this
   unit (`mut/make.mjs`) was removed by another process while a `mut/` folder and `mutate.sh` of theirs appeared.
   Moved to a subfolder of its own (`scratchpad/mb-REPLAY-own`). No gate refused a call.

DONE

## Repair of 2 Dec (review entry 1.1: the question record handed over was held by no test)

The one repair round for entry 1.1 of `research-tree/build/model-build/reviews/mb-FIX-REVIEW.md` (his word: "Start
them now", r58-0076). Nothing else of the review is repaired. Copy `C:/model-build/units/mb-REPLAY`, branch
`mb/u/mb-REPLAY`: `git merge --no-ff mb/land` (7befe033) gave the merge commit a54e6bcc (the branch was an ancestor of
`mb/land`, so a plain merge would have been a fast-forward and no new merge commit); no reset, rebase or amend.

Read for it: OVERRIDES.md; the four skills named (verification-before-completion, writing-good-tests, diagnosing-bugs,
property-based-testing); the common brief and the row; the review's header, section 1 and line R13; these notes; his
words in MODEL-BUILD-STATE.md (the build's words; his answer of about 09:46 UTC); DC sections 1, 4, 6 and 11; the
specification's "Names used here", M15 and M1 (lines 136-171); PD P3.

**What counts as handed over at use, and on what.** Settled by the contract: `text` (DC 142, "exactly what a user
would hand over"; an issue's as first written, DC check 3), `asked_at` (DC 76), `base_commit` (DC 77) and `patch`
(DC 141), the items of DC section 1. Not handed over: the answer's `unit_id` (DC 85: answers never enter an input),
`source` and the six flags (DC section 1; spec M1, lines 167-168: they "are columns of Player 1's tables, which the
pipeline does not read at use"). Not settled: `kind` and `question_id` (handed back below, points 9 and 10).

**Added** (in `tests/replay/test_no_leak.py`, so the landing's own run of that file holds them; 16 cases):
- `test_the_question_record_holds_the_values_at_use_and_nothing_else`, for all eight questions: the one question row
  in the inputs' bytes equals, key for key, the values written out by hand from `standin_history.py` (the tier
  table's rules for the moment and the base, the texts, the three patches worked hunk by hunk). The patches' blob ids
  were checked once with node's crypto over the hand-written file versions: all seven equal the stand-in's.
- `test_no_value_of_the_rows_other_columns_is_in_the_inputs`, for all eight: the answer's unit id (for a lone commit
  also its 12 hex alone: that commit comes after the base), `source` and the six flag names are not in the inputs'
  bytes. It first asserts that the hand-written unit and source are the row's own, so the search is not vacuous. Not
  searched for in the bytes: the tier, which `question_id` holds (point 10), and `n_in_unit`, a small number any input
  holds as text; the record's exact keys keep both out of the record.

The driver is unchanged: the test shows it hands over exactly those six values and no later one.

**Runs** (each through the lane: kit-queue, `docker run --rm --network none`, `d2-embed-gpu:4`; one container at a
time):
```
working state (before the commit)        test_no_leak.py                      30 passed in 1.51s     exit 0
R13 on a scratch copy of 40193cba        test_no_leak.py test_same_inputs.py  16 failed, 25 passed in 3.08s  exit 1
committed state 40193cba (the row's three commands as written):
                                         test_no_leak.py                      30 passed in 1.75s     exit 0
                                         test_same_inputs.py                  11 passed in 1.54s     exit 0
                                         test_properties_histories.py          2 passed in 27.30s    exit 0
```
The scratch copy is `git archive 40193cba` of the model tree with R13 applied by `break-r13.js` (one exact-string
replacement); its diff against a pristine copy is the one line `text=row.text + "\n" + row.unit_id` in
`QuestionInput.from_row`. Under it the 16 new cases fail (eight on the record, eight on the bytes, e.g.
`('I3/1', 'c-d81e5f2deea0')`) and the 25 old ones pass, as the review printed for R13.

**A gate refused one call.** The unit gate (U3) refused a Write into the session's scratch folder: this unit writes
only in its copy, its build folder `C:/model-build/target-mb-replay/`, its ready file and its hand-back. Not worked
round: the scratch work moved to the build folder, and what two earlier shell calls had put in the scratch folder (a
blob-id script, two archive copies) was removed. One of those copies held a first attempt at R13 made with sed, whose
`\n` became a real newline (a syntax error, not R13); it was not run. Left on disk for the end:
`C:/model-build/target-mb-replay/` (`r13/`, `pristine/`, `break-r13.js`).

**Handed back** (open in the contract and the specification; held as built by the new test, not decided):
9. **`kind` in the record** (point 1a, still open). PD P3: the kind comes "from the caller where it knows ... and by
   pattern otherwise"; DC 12: what the pipeline computes at use it computes in training too. Neither says whether in
   training and test the row's `kind` stands for the caller's statement or the pipeline's pattern must give it. If the
   latter, `from_row` drops it and the test's table changes with it.
10. **`question_id` in the record** (review entry 5.1, for the end). It carries the tier (DC 137), which a user does
   not hand over (DC section 1). Held as built.
Point 1a's other open item, `trace_present`, is read as settled: the flags are columns of Player 1's tables (spec M1,
above), and the pipeline's own trace flag (spec M1, block G) is computed from the text. The test holds it out with the
other five.

DONE
