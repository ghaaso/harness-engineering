# Data contract: file-finding pipeline

**Version 0.3, draft, 2 Dec 2026.** Both sides build against this. **Player 1** builds the data; **Player 2** builds the pipeline and the models. Change it only together; bump the version.

**What this feeds:** every candidate design: the 1 Dec pipeline, the graph models and the plain baselines, all
trained and compared on the same questions and groups. None is proven yet, so the contract favours none of them.

---

## 1. The one rule

> **If the pipeline computes it at use, the pipeline computes it in training too.**

So the data side delivers only what, at use, comes from outside the pipeline:

1. the **repository** and its history (a git clone),
2. the **question**, as a user would hand it over,
3. the **moment** it is asked,
4. and, for training only, the **answer** (what the fix changed).

Why: one code path for training and use means no train/use mismatch.

---

## 2. Who does what

| Player 1 (data) | Player 2 (pipeline and models) |
|---|---|
| Pick the repositories (population, list, random draw) | Replay driver: check out the question's commit, apply its patch |
| Clone them in full | Parser: spans (one per definition), symbols, references, imports |
| Collect host records (issues, PRs, links, CI logs) | Word index, vectors, history counts |
| Build the questions (all kinds and tiers) | "Named" files from the question text |
| Build the answers (labels) and their flags | The candidate models: the pipeline (channels, merge, reader, calibration) and the graph models |
| Assign groups (train / test etc.) and dates | Negatives, shortlists, training, evaluation |
| Run the data checks; describe each repo | Claude Code hooks and the re-ask tool |
| Make the first counts and the pilot | Scoring Player 2's two private repos on Player 2's PC |

**Shared:** this contract, the fixture repo, the seam tests (section 11).

---

## 3. What gets delivered

```
corpus/
  meta.json                 dates, draw design, schema version
  repos.parquet             one row per repository
  CHECKS.md                 every check: pass or fail, with counts
  COUNTS.md                 the first counts and the pilot
  <repo_id>/
    git/                    bare clone: all branches, tags, refs/pull/*/head
    raw/                    host API answers exactly as received (JSON lines)
    mainline.parquet        the default branch, commit by commit
    units.parquet           units of work (a PR, or a lone commit)
    questions.parquet
    answers.parquet
    issues.parquet  issue_versions.parquet  pulls.parquet  pull_commits.parquet
    links.parquet   ci_runs.parquet         errors.parquet
    describe.json           the repository's description (section 10)
```

**Formats**

- Parquet with zstd. JSON for `meta.json` and `describe.json`.
- Text: UTF-8.
- Times: UTC, microseconds.
- Paths: POSIX, relative to the repository root.
- Commit and blob ids: full 40-character hex.
- People: a code per repository (`p0001`...). Never names or emails.
- `repo_id`: `gh-<host numeric id>` (survives renames); a repo with no host: `local-<name>`.

---

## 4. Time: the rule that stops leaks

- **`asked_at`**: the moment the question is asked.
- **`base_commit`**: the code the question sees. The pipeline reads the repo **only** through git at `base_commit`
  (plus the question's `patch`). Nothing else.
- **The guarantee:** every commit reachable from `base_commit` was visible before `asked_at`.
  - Visible = `landed_at` for commits on the default branch.
  - Visible = committer time for commits only on a branch (PR work in progress).
- **`landed_at`**: when a commit became reachable from the default branch.
  - Push time to the default branch from the event archive, when known (`landed_src = push`).
  - Else the committer time of the first default-branch commit that contains it (`landed_src = committer`).
- **Answers are the only future data.** They never enter an input.
  - The model side may read later history for label rules (e.g. "this file changed with a right file soon after,
    so it is not a safe negative"), on train groups only.
- **Flag `time_suspect`** when: committer time < author time, default-branch times go backwards, or history was rewritten.

---

## 5. Tables: repositories and history

### repos.parquet

| column | meaning |
|---|---|
| repo_id, full_name, host_id | ids |
| cluster_id | forks and copies are one cluster (fork link, same first commit, same content) |
| stratum | the draw's stratum |
| p_incl | probability its cluster was drawn (phase 1 × phase 2) |
| group | `train`, `valid`, `merge_fit`, `calib`, `test` (one cluster, one group) |
| depth, p_depth | `git` / `host` / `rerun`, and the probability of that sub-sample |
| default_branch, head_commit, created_at, cloned_at | |
| has_host | false for a local repo with no host |
| licence | SPDX id, `none` or `unknown` |
| main_language, n_commits_mainline, n_files_head, archived | |

### mainline.parquet (the default branch, first-parent order)

`idx, sha, author_time, committer_time, landed_at, landed_src, time_suspect`

### units.parquet (one row per unit of work)

A unit = a merged PR, else a default-branch commit that came in on its own.

| column | meaning |
|---|---|
| unit_id | `pr-<n>` or `c-<sha12>` |
| kind | `pr` or `commit` |
| commits | list of shas, in authored order |
| first_commit, landed_commit | first commit; the default-branch commit that brought it in |
| merge_method | `merge`, `squash`, `rebase`, `direct` |
| opened_at, landed_at | |
| author_code, is_bot | |
| n_files, lines_added, lines_removed | the net change |
| is_bulk | large mechanical change (rule written in `meta.json`) |

---

## 6. Questions

### questions.parquet (one row per question)

| column | meaning |
|---|---|
| question_id | `<repo_id>/<tier>/<n>` |
| kind | `change`, `issue`, `error` |
| tier | see the tier table; **tiers are never pooled** |
| asked_at, base_commit | section 4 |
| patch | unified diff applied on `base_commit` before asking (change questions; empty otherwise) |
| text | exactly what a user would hand over: issue title + body as first written; error output as captured; for a change, its commit message if one exists yet |
| unit_id | the unit whose change is the answer |
| n_in_unit | questions made from this unit (weight = 1 / n_in_unit) |
| source | issue number, PR number, CI run id, or set name |
| flags | `is_bot`, `is_bulk`, `time_suspect`, `text_edited_later`, `several_fixes`, `trace_present` |

### The tiers (how real the question is)

| tier | the question | asked_at | base_commit | patch | answer |
|---|---|---|---|---|---|
| **C1** | first commit of a merged PR (PR has 2+ commits; first touches fewer files than the whole) | first commit's author time | parent of the first commit | first commit's diff | the PR's other files |
| **C2** | one file's diff inside a default-branch commit of 2+ files | the commit's author time | its first parent | that file's diff | the commit's other files |
| **I1** | issue: title + body **as first written**, linked to the unit that closed it | issue created | last default-branch commit landed before it | | the closing unit's files |
| **I2** | PR description as first written (marked: written with the change) | PR opened | last default-branch commit landed before it | | the PR's files |
| **I3** | commit message (marked: written after the change) | author time | first parent | | the commit's files |
| **E1** | an I1 whose first text holds a stack trace or error output | as I1 | as I1 | | as I1 |
| **E2** | a failing CI check on a PR that later passes | failing run's end | failing run's head commit | | files changed between failing head and passing head |
| **E3** | the fix's tests run on the code before the fix (later; Player 2's word per run) | fix opened | pre-fix commit | | the fix's files |
| **E4** | a planted fault, with its test output (**training only**) | | commit planted on | the planted change | the planted files |
| **E5** | an existing public labelled set (its repos join the clusters) | as the set gives | as the set gives | | as the set gives |

**Rules**

- Keep every question. Flag, never filter. No "keep only if a model already finds it" filter.
- C2 makes one question per changed file of a commit (millions; cheap rows).
- Trace files of an error stay in the text. They are an input, never hidden.

---

## 7. Answers (labels)

### answers.parquet (one row per question × file the fix changed)

| column | meaning |
|---|---|
| question_id | |
| path | the file's path at `label_base` (new path for an added file) |
| old_path | for renames |
| change | `M` modified, `A` added, `D` deleted, `R` renamed |
| label_base | the commit the line numbers refer to: the fix's own parent |
| hunks | list of `{old_start, old_len, new_start, new_len}` |
| lines_added, lines_removed | |
| is_test | the file is a test |
| incidental | `none`, `lockfile`, `generated`, `vendored`, `format_only`, `binary`, `bot_edit`, `bulk_rename` |

**Rules**

- Labels are **lines, not spans**. The pipeline maps lines to its own unit (spans today; the design still tests spans
  against plain chunks).
- All files of the fix are rows. Incidental ones are flagged, never dropped.
- Added files are answers too (`A`: "a new file belongs here").
- A change question's own files (its patch) are not answers.
- Known gap: a file the agent had to read but did not change is in no label.

---

## 8. Host records

Delivered for the tiers, for audit and for later use. The model does not read them in v1.

| table | columns |
|---|---|
| issues | number, created_at, closed_at, state, author_code, is_bot, title_v0, body_v0, labels, n_versions |
| issue_versions | number, version (0 = first), edited_at, title, body. No edit history from the host: one version, flag `versions_missing` |
| pulls | number, opened_at, merged_at, closed_at, base_ref, base_sha_at_open, head_sha, merge_commit, merge_method, author_code, title_v0, body_v0, n_commits |
| pull_commits | number, idx, sha |
| links | from_kind, from_id, to_kind, to_id, kind (`closing_keyword_pr`, `closing_keyword_commit`, `timeline_closed`, `cross_ref`, `manual`), visible_at, source |
| ci_runs | pr, head_sha, check, conclusion, started_at, ended_at, log_ref (file in `raw/`), log_kept |
| errors | error_id, tier, text, source, frames: list of `{raw_path, path, line, func, in_repo}` |

`raw/` keeps every host answer untouched, so any table can be rebuilt from it.

---

## 9. Groups, dates and weights

**Groups.** Whole clusters only. Draw `test` first from every stratum, then `valid`, `merge_fit`, `calib`; the rest
is `train`.

- `valid`: settings are chosen on it.
- `merge_fit`: the merge is fitted on it.
- `calib`: confidence and the cut are calibrated on it.
- `test`: scored once, at the end.
- **Sizes come from the pilot**, not by choice. Planning figures only: about 150 test and 60 valid clusters, 400 to
  1,500 train.

**Dates** (in `meta.json`): `train_until`, `gap_days`, `test_from`.

- Test questions are asked after `test_from`.
- `test_from` is no earlier than the training cut-off of any pretrained model used. **Player 2 supplies that date**
  once the models are named.
- The gap is about as long as a change usually lives, so one piece of work never straddles a boundary. Measured, and
  written down.

**Weights.** `p_incl` per repo, `n_in_unit` per question. The model side computes the weights from these.

---

## 10. The draw (population and list)

- **Population:** public repositories whose default branch got multi-file changes in a 12-month window ending at
  `test_from`, with a minimum history. The minimum is set after the list's spread is seen.
- **List:** every repository with a push in that window, from the public event archive.
- **Draw:** two phases, stratified. Phase 1 from the list by activity and number of people pushing. Phase 2 by size,
  history length, main language and age. Small repos and short histories are over-drawn. Every cluster keeps its
  probability.
- **Depth:** git data for every drawn repo. Host records for a sub-sample, which over-draws repos that link issues to
  fixes (estimated from the clone first). Re-run tests for a sub-sample of that, later. Probabilities kept.
- **Licence:** recorded. Nothing is left out for licence until Player 2 rules.
- **describe.json per repo:** change sizes, merge methods, bulk changes, squash habit, issue use, languages, tests,
  bots, clone size.

---

## 11. Checks (in `CHECKS.md`, every build)

**Player 1's checks**

1. **Keys:** ids unique; every reference resolves (answer → question → unit; `base_commit` exists in git).
2. **Time:** for every question, nothing reachable from `base_commit` is visible at or after `asked_at`. Zero allowed.
3. **Text time:** issue questions use version 0 only.
4. **Diff rebuild:** for a sample of units, answers rebuilt from git equal git's own diff.
5. **No empty answers** unless flagged, with the reason.
6. **Missing values:** per column and repo, with the cause; train compared with test.
7. **Sample vs list:** drawn repos against the list, per stratum.
8. **Split:** no cluster in two groups. The same file content in a train and a test repo is counted and reported, not
   removed.
9. **Regression:** run on the public repo of the old data, with the old filters as a view, the new builder reproduces
   the old examples and counts. Any difference is explained before anything is built on the new data.

**Seam tests (both sides, before any training)**

- **The fixture:** a small made-up repo from Player 1, with three branches, a squash merge, a merge commit, a
  rebase, a rename, an added and a deleted file, a bot commit, a lockfile change, an issue edited after its fix, and a
  **planted future commit holding a unique token**. Its questions and answers come in a JSON file.
- **No leak:** Player 2's replay driver builds inputs from `base_commit` + `patch` only. The token never appears.
- **Same inputs:** inputs built from a clone cut at `base_commit` equal inputs built from the full clone.
- **Shuffle test:** with shuffled answers, a trained model falls to chance.

---

## 12. Order of delivery

1. **The fixture repo** (unblocks Player 2's driver at once). Then item 3 (one public repo end to end) comes before the pilot, as the execution guide orders it.
2. **The first counts** (in `COUNTS.md`):
   - the list: size; spread by activity, size, people, language;
   - a pilot of about 30 drawn repos: clone sizes, host requests per repo, questions per tier;
   - per pilot repo: issues closed by a linked change and first written before it; share of issues edited later;
     whether the host gives edit versions;
   - error texts among linked issues; PRs with failing-then-passing checks whose logs still exist; PRs of 2+ commits;
   - share of commits whose committer time and landed time differ;
   - per existing public labelled set: repos, examples, languages, licence.
   With these, Player 2 runs the plain baselines on the pilot, and both compute the group sizes.
3. **One public repo end to end:** the public repo of the old data (zulip), all tables.
4. **The full corpus.**

Meanwhile Player 2 builds against the fixture.

---

## 13. Player 2's private repos

- They never leave Player 2's PC and are never trained on.
- Player 1's builder must run **offline**: in a container, network off, on a local clone, with no host.
  - Then host tables are empty, and only tiers C1 (if merge commits show the branches), C2 and I3 exist.
- Player 2 runs it there and scores with the trained weights brought back.

---

## 14. Not in this contract (Player 2's side)

Parsing, spans, symbols, links between files, word index, vectors, named files, history counts, the six channels,
negatives, shortlists, features, training, calibration, the hooks and the tool, agent transcripts (for the cost of
finding a file by hand), and the log of what was delivered against what was used.

---

## 15. Still open (each settled by a count, not by a choice)

| open | settled by |
|---|---|
| `test_from` | the training cut-offs of the models Player 2 names |
| group sizes | the pilot (spread of scores between repos against within one) |
| `is_bulk` rule | the pilot's spread of change sizes |
| depth sub-samples | host requests and hours per repo, from the pilot |
| how much data | the pilot, sized for the large models on the rented cards, not for the 12 GB card |

---

## 16. What changed from the 26 Nov data plan

- Parsing and "what a model is handed" moved to Player 2's pipeline (the one rule, section 1).
- Groups now: train, valid, merge_fit, calib, test.
- Labels are at line level; the span is the model side's choice.
- Everything else of that plan stands: the random draw, whole repos held out, the raw record kept, time-correct
  inputs, tiers never pooled, the checks.

Downloads (the event archive, clones, host records, any labelled set) need Player 2's word, named with source and size.
