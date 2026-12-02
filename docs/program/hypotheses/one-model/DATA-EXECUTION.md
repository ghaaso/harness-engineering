# Data execution guide (for Player 1)

**Version 0.1, 1 Dec 2026.** Goes with the data contract (v0.3 or later). **Player 1** builds the data; **Player 2** builds the models.
The contract says **what** to deliver. This guide says **how, and in what order**.

---

## 0. Read first (two minutes)

- **You build the training data. Player 2 builds the models.** The contract is the line between you.
- **Deliver only what comes from outside the pipeline:** the repo and its history, the question as a user would give
  it, the moment it was asked, the answer. Do **not** parse code, build indexes or make features. Player 2's pipeline
  does that, so training and real use run the same code.
- **Leaks are how this fails.** A question must never see anything from after its moment. Section 4.2 and section 9
  are the guard.
- **Never delete to clean. Flag.** Keep the raw API answers so every table can be rebuilt.
- **Player 2's two private repos never come to you.** Your builder must also run offline, so Player 2 can run it.
- **Ask Player 2 first** before any download, clone run or paid query, naming the source and size. Each stage says
  where.

---

## 1. The stages

| # | stage | you deliver | gate before the next |
|---|---|---|---|
| 0 | Set-up | environment, token, disk plan | Player 2's word on downloads |
| 1 | Fixture repo | made-up repo + its expected answers | Player 2's driver runs on it |
| 2 | Builder, on one public repo | all tables for the public repo of the old data; regression check | Player 2 builds against it |
| 3 | The list | list of candidate repos + its spread | Player 2's word on the archive pass (size first) |
| 4 | Pilot, ~30 repos | tables for 30 repos + the first counts | group sizes and dates set with Player 2 |
| 5 | Full corpus | everything in the contract | all checks pass |
| 6 | Offline builder | container for the private repos | Player 2 runs it on their own PC |

Every stage is a command that can be **re-run and resumes** where it stopped. Write to a temp name, then rename.

---

## 2. Stage 0: set-up

- **Machine:** Linux (or Docker). Python 3.11+, git 2.40+, pyarrow, polars or duckdb, an HTTP client.
- **GitHub token:** read-only, public data. Limits: REST about 5,000 requests an hour; GraphQL a points budget an
  hour. Read the remaining-limit headers and back off on 403/429.
- **Code:** one package, one command per stage (`fixture`, `build-repo`, `list`, `draw`, `checks`).
- **Logs:** every API call (URL, status, time) goes into the repo's `raw/` beside the answer.
- **Disk:** clones are the big item. The pilot measures it. Tell Player 2 the full-run size before stage 5.

---

## 3. Stage 1: the fixture repo

**Goal:** a small made-up repo whose right answers are known, so both sides can test against it at once.

**Build it with a script** (reproducible: fixed `GIT_AUTHOR_DATE` / `GIT_COMMITTER_DATE`). It must contain:

- a main line of 10+ commits;
- a PR merged **with a merge commit** (3 commits; the first touches 1 of its 3 files);
- a PR **squash-merged**, and a PR **rebase-merged**;
- **the leak trap:** a branch commit authored *before* a question's moment but merged *after* it;
- a rename, an added file, a deleted file;
- a bot commit, a lockfile change, a whitespace-only change;
- a commit whose committer time is earlier than its author time;
- **a planted future commit** holding a unique token (e.g. `LEAK_TOKEN_7f3a`), landed after every question.

**Fake host data** in one JSON file: issues, PRs, links, CI runs. Include an issue edited after its fix, an issue
closed by a keyword ("Fixes #3"), and a CI check that fails and then passes.

**Output:** the repo, the fake host JSON, and `expected.json` with every question (tier, asked_at, base_commit, patch)
and every answer.

**Done when:** your builder's output on the fixture equals `expected.json` exactly (an automated test).

---

## 4. Stage 2: the builder, on the public repo of the old data

Build it on one public repo first: the public one the old data used (zulip). Player 2 can then build against real
data early, and the old data gives a regression check.

### 4.1 Clone

- `git clone --bare <url> git/`
- `git -C git fetch origin '+refs/pull/*/head:refs/pull/*/head'`: **PR heads are needed** (squash-merged PRs leave
  their commits off the main line).
- Record `default_branch` (from the API), `head_commit`, `cloned_at`.

### 4.2 The main line and `landed_at` (the leak guard)

- Main line: `git rev-list --first-parent --reverse <default_branch>`, with author and committer times.
- **`landed_at` from pushes, when the archive has them:** for each push event to `refs/heads/<default>` in time order,
  every first-parent commit after the push's `before` up to its `head` landed at the event's time
  (`landed_src = push`). First check that your window's push events carry `before` and `head`.
- **Fallback:** `landed_at` = the main-line commit's committer time (`landed_src = committer`).
- **Commits brought in by a merge** (`git rev-list M^1..M` for each main-line merge `M`) get `landed_at(M)`.
- **Make it safe:** if times go backwards along the main line, flag `time_suspect` and use the **running maximum**
  for picking bases. Never pick a base by a time that is too early.

### 4.3 Units (a PR, or a lone commit)

| merge_method | how to recognise it |
|---|---|
| `merge` | the main-line commit has 2 parents; its second parent is the PR head |
| `squash` | the PR's merge commit has 1 parent; the PR's own commits are not on the main line |
| `rebase` | a run of main-line commits matches the PR's commits by `git patch-id` |
| `direct` | a main-line commit belonging to no PR |

- **Net change** of a unit = `git diff <first main-line parent> <last main-line commit of the unit>`.
- **No host (local repos):** units come from merge commits (the second-parent side) and lone commits.
- **`is_bot`:** login ends in `[bot]`, or is in a list (dependabot, renovate, github-actions, pre-commit-ci...).
  Keep the list in `meta.json`.
- **People:** map each login or email to `p0001`... in order of first appearance. **Keep the map private; never
  deliver it.** A deleted user is `p-ghost`.

### 4.4 Answers: files and lines

- `git diff -M -U0 <label_base> <tip>`: change kind (`M A D R`), old and new path, hunks from
  `@@ -a,b +c,d @@` (a missing count means 1; 0 means none).
- **`label_base`** = the unit's first main-line parent. For E2 it is the failing commit.
- **`incidental` flags** (flag, never drop):
  - `binary`: git reports binary;
  - `format_only`: the file's diff is empty under `git diff -w --ignore-blank-lines`;
  - `lockfile`: by name (package-lock.json, yarn.lock, pnpm-lock.yaml, poetry.lock, uv.lock, Pipfile.lock,
    Cargo.lock, go.sum, composer.lock, Gemfile.lock...);
  - `generated` / `vendored`: `.gitattributes` (`linguist-generated`, `linguist-vendored`) plus path rules;
  - `bot_edit`, `bulk_rename`.
- Keep every rule list in `meta.json`.

### 4.5 Questions, tier by tier

**C2: one file's diff → the unit's other files**
- For each main-line unit, one question per changed file.
- `patch` = that file's diff; `base_commit` = the unit's first main-line parent.
- `asked_at` = author time of the unit's first commit. This is a convention, marked as such.

**C1: a PR's first commit → the PR's other files**
- Only PRs of 2+ commits whose first commit touches fewer files than the net change.
- `patch` = the first commit's own diff; `base_commit` = its parent; `asked_at` = its author time.
- Answers = files of the net change that the first commit did not touch.
- Flag `rewritten` when the PR was force-pushed (all commit times equal, or early commits missing).

**I1: an issue as first written → the unit that closed it**
- Links, all kept in `links`:
  - the timeline's "closed by" (GraphQL `ClosedEvent.closer`);
  - the PR's `closingIssuesReferences`;
  - closing keywords in PR bodies and **landed** commit messages:
    `(close|closes|closed|fix|fixes|fixed|resolve|resolves|resolved) #N`, case-insensitive.
- The question uses the closer; otherwise the last landed keyword-linked unit. Several fixes: flag `several_fixes`.
- `text` = title + body of version 0; `asked_at` = issue created;
  `base_commit` = the last main-line commit landed before `asked_at`.
- Flag `text_edited_later`. Flag when the issue was opened after the fix's first commit (a count the data plan asks for).

**I2: a PR description as first written**
- `asked_at` = PR opened; base as in I1; answers = the net change.

**I3: a commit message**
- For `direct` and `squash` units only; base = the first parent.

**E1: an I1 with a trace**
- An I1 whose version-0 text matches a trace pattern. Keep the patterns per language in `meta.json`:
  - Python `Traceback (most recent call last):`
  - Java `at pkg.Class.method(File.java:12)`
  - JavaScript `at fn (file.js:10:5)`
  - Go `goroutine N [running]:` with `file.go:line`
  - Rust `panicked at`
  - Ruby `from file.rb:10:in`
- Frames: raw path, path resolved in the repo at `base_commit` (or null), line, function, `in_repo`.

**E2: CI fails, then passes**
- GitHub Actions only. On a PR, commit X has check K failing; a later commit Y on the same PR has K passing.
- `asked_at` = the failing run's end; `base_commit` = X.
- `text` = the failing step's log as captured.
- Answers = `git diff X Y`.
- Logs expire after a retention period: flag `log_kept`. Count these first.

**E3, E4 and E5: not in v1**
- E3 and E4 need Player 2's word. E5 is counted first (stage 4), then Player 2 decides.

### 4.6 Host records

- GraphQL: issues with their edit history (`userContentEdits`); timeline (closed, cross-referenced, connected); PRs
  with commits and `closingIssuesReferences`.
- REST: check runs per commit; run logs.
- **Check version 0 by hand on 5 issues.** It must equal the text as first posted. If the API cannot give it, set
  `versions_missing`.
- Every raw answer goes in `raw/` as JSON lines.

### 4.7 `describe.json`

Change sizes, merge methods, bulk changes, squash habit, issue use, languages, tests, bots, clone size.

### 4.8 Regression check

- Apply the old data's filters as a view:
  - 7 file endings;
  - commits of 2 to 50 code files;
  - no merges;
  - added files are never answers;
  - first message line only.
- Player 2 sends the old examples of this public repo.
- Your output must reproduce them and the old counts. **Explain every difference before stage 3.**

**Done when:** the fixture test passes; this repo's tables pass every check in section 9; the regression check is
explained; delivered to Player 2.

---

## 5. Stage 3: the list

**Player 2's word first:** say the source and the size.

- **Source:** the public GitHub event archive (hourly files, also as a public BigQuery dataset). Measure the size
  before running anything: a dry run of the query, or the summed file sizes.
- **Window:** the 12 months ending at `test_from`. Until Player 2 gives that date, use a provisional one and mark it.
- **Per repo:** pushes to the default branch, distinct pushers, active months, first and last event, fork flag,
  language.
- **Filters:** activity only at this point (file counts are not in events). Record every filter as a view.
  The "multi-file changes" condition is checked after cloning, in phase 2.
- **Strata:** bins by activity, people, language and size, from the list's quantiles. Write them in `meta.json`.
- **Clusters:** fork links now; the same root commit (`git rev-list --max-parents=0 HEAD`) after cloning.

**Deliver:** part 1 of `COUNTS.md`: the list's size and spread.

---

## 6. Stage 4: the pilot (about 30 repos)

**Player 2's word first:** the clones, with their estimated size (from the API's repo size).

- Draw ~30 clusters at random by the stratified design; keep each probability.
- Run the builder on all 30.
- **Measure and deliver in `COUNTS.md`:**
  - clone size and build time per repo;
  - API requests per repo;
  - questions per tier, per repo;
  - issues closed by a linked change, and the share first written before the fix;
  - share of issues edited later; whether edit versions came back;
  - error texts among linked issues;
  - failing-then-passing CI whose logs still exist;
  - PRs of 2+ commits;
  - share of commits whose committer time and landed time differ;
  - per existing public labelled set: repos, examples, languages, licence.
- **Then, with Player 2:**
  - Player 2 runs the plain baselines on the pilot;
  - together you set the group sizes (scores' spread between repos against within one);
  - the `is_bulk` rule;
  - the depth sub-sample rates;
  - `test_from`.

---

## 7. Stage 5: the full corpus

**Player 2's word first:** the full clone and API run, with its size and hours from the pilot.

1. **Groups:** draw `test` clusters first, from every stratum; then `valid`, `merge_fit`, `calib`; the rest is `train`.
2. **Phase 2:** within the phase-1 sample, draw by size, history length, language and age. Over-draw small repos and
   short histories. `p_incl` = phase 1 × phase 2.
3. **Depth:**
   - git data for all;
   - host records for a sub-sample that over-draws repos that link issues (estimated first from closing keywords in
     their commit messages); keep `p_depth`;
   - re-run tests: not in v1.
4. **Build, check, fix the code, rebuild.** Never patch a table by hand.

**Deliver:** the corpus and `CHECKS.md`.

---

## 8. Stage 6: the offline builder

- **A Docker image** with your builder. Entry: `build-local --repo <path> --out <path>`, run with `--network none`.
- **No host:** host tables empty. Only tiers C1 (where merge commits show branches), C2 and I3.
- **Test it on the fixture with the network off.**
- Player 2 runs it on Player 2's PC. Nothing comes back to you.

---

## 9. The checks, and how to run each

| check | how |
|---|---|
| Keys | duckdb: ids unique; every answer → question → unit; every `base_commit` exists in git |
| Time, main-line base | the running-max `landed_at` of `base_commit` < `asked_at` |
| Time, branch base (C1, E2) | `git rev-list <base> --not <default_branch>`: every committer time < `asked_at` |
| Text time | issue questions use version 0 only |
| Diff rebuild | 200 random units: rerun `git diff`, compare hunks exactly |
| Empty answers | none, unless flagged with the reason |
| Missing values | table per column and repo, with the cause; train against test |
| Sample against list | drawn against listed, per stratum |
| Split | no cluster in two groups; the same blob in train and test repos is counted, not removed |
| Fixture | builder output = `expected.json` |
| Regression | section 4.8 |

Results go in `CHECKS.md`: pass or fail, with counts.

---

## 10. Traps that silently break the data

- **Squash merges:** without PR heads fetched, C1 is impossible.
- **Force-pushed PRs:** early commits are gone. Flag `rewritten`; use what remains.
- **Commit dates come from the author's machine.** Never use them alone for time; use push times where possible.
- **Edited issue bodies often contain the answer** ("fixed in x.py"). Version 0 only.
- **Closing keywords** in commits that never landed do not count.
- **Renamed default branch:** use the current one; the history chain is the same.
- **Vendored code and monorepos:** keep them, flag them, don't skip.
- **LFS pointers and submodules:** keep them as files, flag them.
- **Paths:** keep the bytes; if not valid UTF-8, escape and flag.
- **Time zones:** convert to UTC when parsing.
- **Archive and API disagree:** keep both, flag. Never pick one silently.

---

## 11. Done means

- Every table of the contract exists for every repo.
- Every check passes, or the failure is explained in `CHECKS.md` with the rows flagged.
- `COUNTS.md`, the offline builder and the raw answers are delivered and kept.
