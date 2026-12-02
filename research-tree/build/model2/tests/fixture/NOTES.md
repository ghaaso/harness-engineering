# mb-FIX notes (the stand-in fixture and the typed readers of the contract's tables)

Written as the work went; the last line is written last. Kept here, not at the copy's root: mb-ENV's `NOTES.md`
already sits at the root of `mb/land`, and every unit writing that one root file would collide at landing. This folder
is one of this unit's own paths.

## Read before code (2026-12-02)

Common brief, row `mb-FIX.json`, OVERRIDES.md, the four skills named (verification, good tests, property-based testing
read; diagnosing-bugs not needed: no fault went past one hypothesis), MODEL-BUILD-STATE.md (his words, the wave
blocks), LANDING-NOTES.md, the specification's "Names used here", M15 in full, M8, M1 (terms, columns), M9 (groups,
weights), M13 (negatives), "Changes to the unit list" and "What stays to be measured"; INVENTORY rows C57 to C59; the
data contract v0.3 in full; MECHANISMS-DATA.md in full; the ORCH rows of mb-FIX and the units that need it.

Copy `C:/model-build/units/mb-FIX`, branch `mb/u/mb-FIX`, cut from `mb/land` at 0fef276d. Image `d2-embed-gpu:4`:
git 2.39.5, Python 3.11.2.

## What was built

Under `research-tree/build/model2/`:

| file | what |
|---|---|
| `filefind/contract/schema.py` | the contract's 12 tables (sections 5 to 8), every column in the contract's order with a typed kind; `meta.json`'s three named keys (section 9). Formats enforced: UTC times to the microsecond, 40-hex ids, relative POSIX paths, `p0001` codes, the id patterns, every value set the contract lists, probabilities in (0, 1]; row rules: `old_path` exactly for a rename, `asked_at` blank only for E4, a question id's tier is its row's, a unit's first commit is the first of its commits |
| `filefind/contract/readers.py` | one typed reader for both sources: `read_json_fixture` (the fixture's JSON) and `read_parquet` / `write_parquet` (the corpus, zstd, exact Arrow types: timestamp[us, UTC]); rows are frozen dataclasses, lists tuples, cells with structure (hunks, frames, flags) frozen dataclasses. A missing or extra column, a wrong type or a value outside its set raises `ContractError` |
| `filefind/contract/standin_history.py` | the stand-in's history written out by hand: 22 commits of a small package `calc`, every file version in full, every answer's hunks worked by hand in comments, all host records |
| `filefind/contract/standin.py` | `build(dest)`: a bare repository `<dest>/gh-0/git` written by `git fast-import` (branches, tags, `refs/pull/*/head`), `gh-0/raw/ci-6-1.log`, and `<dest>/standin.json` (`{"meta", "tables"}`, canonical text), read back through the typed reader. git runs with no system or user configuration, UTC, no inherited GIT_* variable |
| `tests/fixture/standin.json` | the built file, checked in (31,359 bytes) so a unit can read it without building; a test holds it equal to a fresh build |
| `tests/fixture/test_*.py`, `gitread.py`, `conftest.py`, `__init__.py` | the four landing tests; `__init__.py` makes the folder a package so its test file names cannot clash with another unit's |

The cases it holds (DC 274-276 and M15 point 2), each checked against git in `test_added_cases.py`: five branches
besides main; a squash merge (PR #4); merge commits (PR #1, #6); a rebase (PR #2: `r1`/`r2` re-made as `r1x`/`r2x`,
same change and author, committed later); a rename (cli.py to command.py), an added and a deleted file; a bot commit
and a lockfile change; issue #3 edited after its fix landed; the planted future commit (token
`STANDIN_FUTURE_TOKEN_7f3a9c51e2d84b06`, 2025-08-01, in its message and two blobs); a pure insertion mid-function and
a module-level hunk (I1/1); a file created between a question's commit and its fix (calc/fmt.py); questions whose two
commits differ (C1/1, I1/1, I2/1) and agree (the other five); an event of 51 files; two questions with two start kinds
(C2/1: change and named; E1/1: trace and named); a file changing with a right file inside the gap (README.md, 5 days)
and outside it (calc/__init__.py, 31 days), gap_days 14; the repository row with stratum, p_incl and p_depth. Eight
questions of tiers C1, C2, I1, I2, I3, E1, E2; the stand-in also passes the contract's checks 1, 2, 4 and 5.

Downstream use: `from filefind.contract.standin import build`; `s = build(empty_dir)` gives `s.git_dir`,
`s.json_path`, `s.fixture.tables[...]`, `s.sha[label]`, `s.token`. Labels are those of `standin_history.COMMITS`.

## Tests

The four landing commands of the row, run as written through the lane (`kit-queue --dir
C:/model-build/repo/.harness/lane --capacity 4 -- docker run --rm --network none -v $MB_COPY:/w ...`,
MB_COPY=C:/model-build/units/mb-FIX), output as printed:

```
(on commit 26e7194f)
test_determinism: 4 passed in 0.82s       exit 0
test_planted_token: 5 passed in 0.69s     exit 0
test_contract_columns: 39 passed in 4.20s exit 0
test_added_cases: 20 passed in 1.05s      exit 0
```
(The whole folder at once, earlier: 68 passed in 3.79s.) Every container started with `--rm`, one at a time; none of
this unit's is left (the two running afterwards were other units' tests).

Each invariant shown failing once on a broken copy (copies in the scratch folder, one mutation each, same image,
network off), then passing on the real copy above:

| invariant | mutation | result on the broken copy |
|---|---|---|
| two runs give the same ids | the builder reads the caller's HOME and git configuration | `test_two_runs_same_commit_ids_and_bytes` FAILED; 1 failed, 3 passed |
| the token is in the clone, reachable from no base | the token line added to `late` (E1/1's base) | `test_token_is_in_the_clone`, `test_token_reachable_from_no_question_base` FAILED; 2 failed, 3 passed |
| every contract column read back | `is_test` dropped from the answers reader | 3 failed, 4 errors, 32 passed (the column list, a hand row, the round trip, and every read of the stand-in) |
| the added cases present | the bulk event made 50 files, not 51 | `test_an_event_of_51_files`, `test_check_4_unit_counts_equal_gits_diff` FAILED; 2 failed, 18 passed |

One test was wrong on its first run and corrected (not the code): the rebase check compared patch ids with context
lines, and a rebase legitimately moves the context (README has one more line on main); it now compares changed lines
(`git show -U0`).

## Handed back (readings where the contract and the specification leave a point open; none edited)

1. **Null-ability** is not stated by the contract. Read as null-able: `repos.host_id`, `repos.created_at`,
   `units.opened_at` (a lone commit), `questions.asked_at` (E4 only, as its tier row is blank), `answers.old_path`
   (renames only), `issues.closed_at`, `pulls.merged_at/closed_at/merge_commit/merge_method`, `ci_runs.log_ref`, a
   frame's `path/line/func`. Everything else is required.
2. **JSON forms of cells** are not stated: times `YYYY-MM-DDTHH:MM:SS.ffffffZ`; `meta.json` dates `YYYY-MM-DD`;
   `gap_days` a number; `flags` an object of the six named booleans; `hunks` objects with the four keys; frames
   objects with the five keys; `stratum` a string label.
3. **Parquet types** are read strictly (string, int64, float64, bool, timestamp[us, UTC], lists, structs). A Player 1
   file with large_string or ns timestamps raises; if his files use other Arrow types the reader's type table is the
   one place to change, and the round-trip tests run again.
4. **`meta.json`** names three keys. The schema version is written as `schema_version` (name of this unit's choosing);
   the rename option and the draw's first-phase figures (M15 points 1 and 3) have no key names yet; any other key is
   kept untyped in `Meta.other`.
5. **Hunk numbers** follow git's unified-diff header at zero context (a pure insertion's old_start is the line it
   follows; an added file is 0,0; a deleted file's new side is 0,0). DC check 4 compares with git's diff, so this is
   the reading that makes the check exact.
6. **C1's `label_base`**: "the fix's own parent" is ambiguous for a C1 question. Read as the PR's first commit (the
   parent of the rest of the PR), so C1/1's base (`bot`) and label_base (`p1`) differ. The other reading is the PR's
   own base. mb-LABEL's carrying works either way; Player 1's builder states which.
7. **A rebase-merged unit's `commits`**: read as the re-made commits on the default branch (`r1x`, `r2x`);
   `pull_commits` keeps the host's originals (`r1`, `r2`).
8. **An issue question's text** is "title + body"; joined here by a blank line.
9. **DC check 2 for a PR commit later merged**: the contract gives landed_at for default-branch commits and committer
   time for branch-only ones; a merged PR commit is both. The test reads it as committer time when the commit is on a
   branch or pull ref (it was visible as work in progress), else the landing of the first default-branch commit that
   contains it. E2/1 (base: the failing head of PR #6, merged five days later) needs this reading.
10. **`versions_missing`** (DC section 8) is named as a flag but is in no table's column list; it is not in the
    readers.
11. **The flags "asked after the bound" and "created after the bound"** (M15 point 1) are computed by Player 2 from
    the cut-off, are not contract columns, and are on no unit's row; not built here.
12. **Not in the stand-in** (neither DC 274-276 nor M15 asks for them): tiers E3, E4, E5; a `time_suspect` row; a
    question flagged is_bot, is_bulk or several_fixes (the columns are read; their values are all false);
    `describe.json`; an event of exactly 50 files (the last size the bank's filter keeps). Each can be added as a
    commit row without touching the readers.
13. `repo_id` is `gh-0`: host id 0 is no real repository's. Question `source` values are written `c-<sha12>`,
    `pr-<n>`, `issue-<n>`, `ci-<pr>-<n>` (the contract does not give their form).
14. The notes live in this folder, not at the copy's root (see the top).

No gate refused a call. One shell call was refused by the tool's own safety check (a `rm -rf` on a path built from a
variable, for a scratch folder); it was rewritten without the removal, nothing in the repository was involved.

DONE
