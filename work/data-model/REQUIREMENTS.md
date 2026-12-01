# The Data Hypothesis against this code

Each requirement of the "Data Hypothesis" (hypothesis 1 of 2) is put in one of four states:

- **Done**: built, with a test in `test_dm.py` or a check in `checks.py` that would fail if it broke.
- **Partial**: some of it is built; what is missing is named.
- **Not built**: nothing yet, and nothing stops it but work.
- **Blocked**: it needs something not on this Mac or not yet allowed: data, an access token, an install,
  or the owner's word.

Only the git side of the design is built. Everything that needs the host's records (pull requests, issues,
check logs), a download, or running other people's code is blocked. Nothing here trains a model.

## Decision 3: what is stored

| Requirement | State | Where, and what is missing |
|---|---|---|
| Raw layer kept untouched (the clone) | Done | Every git call is read-only and offline (`store.GIT_ENV`). Tested: no file under a clone changes during build and check; the run log compares the clone's refs before and after. |
| A derived store, one fact per row, rebuilt by code | Done | `store.SCHEMA`, `store.build()`. One store per repository; it refuses to overwrite. |
| Content by hash | Done | `blobs`. The loss test re-hashes stored content to git's ids. `checks.complete()`: every content git reaches is stored, nothing extra. |
| The tree of each commit | Done | `tree_entries`. Complete, as above; stored trees must agree with stored changes. |
| Each commit with its parents, both times and its full message | Done | `commits`, `parents`. Full message tested (body included). |
| Each change with old and new content, lines added and removed, merges included, nothing filtered | Done | `changes`, one row per changed path per parent. Loss test: stored changes equal a fresh `git diff-tree`; sampled diffs rebuilt from stored content equal git's hunk for hunk. Git's rename similarity score is stored in `changes.score` (since 30 Nov), copied from `diff-tree --raw` (`R086` -> 86) and never computed. It is NULL for other statuses, and the loss test compares it. A store built earlier has no `score` column, and nothing is filled in for it (`store.has_score`). It matters because git prints `R100` for some renames whose content changed, and the old extractor's rule reads the score. |
| When a commit reached the main line | Done | `commits.visible_time`, `arrived_seq`. Tested on a branch merged late. |
| Stable file identity across renames | Done | `lineage`, `changes.file_id`. Tested on a rename. |
| Parsed facts keyed by content; resolution keyed by tree | Partial | Python: full (`ast`). JavaScript and TypeScript: full with `--ts-parser` (TypeScript's own parser, `ts_facts.js`), otherwise imports and path strings by pattern, marked `depth = 'pattern'`. Other languages (Ruby, Go, …): recorded as unparsed, with the reason. |
| Pull requests with their commits in order | Partial | From git alone: each main-line merge with the commits that arrived through it, ordered by author time (`Store.merge_units`, `merge_order`). The host's pull requests are blocked, and so are squash-merged and rebased ones that leave no merge. |
| Issues with every version of their text; links with kind and time | Blocked | Tables exist, empty. Needs the host's API, an access token and the owner's word. |
| Error texts with their source | Partial | Table exists with a `tier` that must be named (a CHECK constraint, tested). Nothing fills it: every real source is blocked (decision 10). |
| The repository with its cluster, stratum, probability; its licence | Partial | Licence recorded from the top-level licence file or `package.json` (shortcut: keyword match; tested). Cluster, stratum and probability come from the draw, which is blocked. |
| Rules about which commits count (endings, sizes, merges) are views | Partial | Computed as counts (`counts.count2`). No named loading views yet. |
| Authors resolved and stored as a keyed code | Partial | HMAC code per repository; the key file is outside the store (tested: no email in the store). Resolution is git's own `.mailmap` only. |
| Bots and generated files flagged | Done | `commits.is_bot`, `changes.generated`, `blobs.generated`, by name and path patterns. Tested. |
| Where the store came from | Done | `source`: clone path, ref, full ref name, the exact commit, when the remote copy was fetched, origin URL without credentials, refs digest, git version and environment, diff options, parser, hash of the deriving code, `data_kind`, the full validation. Tested. |

## Decisions 4 to 6: depth, code, time

| Requirement | State | Where, and what is missing |
|---|---|---|
| Everything git gives, for every repository | Done | For any local full clone. A clone that is shallow, partial, has missing objects or grafts, is empty, or lacks the ref is refused with the reason (`store.validate`, six tests). |
| Host records and re-run tests for sub-samples | Blocked | The host's API and the owner's word; re-running needs installs. |
| A parser per language over every content | Partial | Python, and JS/TS with `--ts-parser`: TypeScript 5.9.3, already on this Mac in `campusmind-frontend/node_modules`, used with the owner's approval of 29 Nov 2026. It runs under node's permission model (it can read only its own files, cannot write or start programs); its version, path and file hash are recorded in `source.parser`. Tested. Other languages: none yet. |
| Defines, uses, imports, path strings, comments, size, language | Partial | All of them for Python and, with the parser, for JS/TS (tested); size and language for all other languages. |
| Imports resolved per tree; every failure kept with its reason | Done | `resolutions`, reasons such as `external`, `relative_not_found`, `alias_unresolved` (a shortcut: `tsconfig` paths are not read). Tested. Fixed 30 Nov: `./x.js` now resolves to `x.ts`/`x.tsx` when no `x.js` exists, as in TypeScript and the old extractor (`JS_SWAP`, test `test_js_import_names_its_ts_source`). The bug was found by the old-extractor comparison. It lost 1,112 of 3,476 relative imports on Twin-ai's latest tree, and none on the other three JS/TS repositories. After the rebuild, Twin-ai keeps all 31,222 of the old extractor's import links. |
| Uses resolved; a name that matches but cannot be resolved is a link of its own | Partial | Python and JS/TS (with the parser): `reference` and `reference_ambiguous` links at question time, by name only (no scope or type resolution). Not stored as rows. |
| Test links by import and by name, each with its rule | Done | `test_import`, `test_name`, `test_name_ambiguous`. Tested. |
| Folders; every kind of file kept with its parse depth | Done | Tested. |
| Every fact carries the time it became visible; the loader serves only facts strictly before the asking time | Done | `assert_before` on every example. The cut-store and planted-fact leak tests run for both question tiers. |
| Both commit times kept; a rewritten history flagged | Done | Both stored. Merge units carry `flags.rewritten` when author-time order contradicts the parent links. |

## Decisions 7 to 10: cuts and the three questions

| Requirement | State | Where, and what is missing |
|---|---|---|
| Split by repository and by cut-off date, with gaps | Not built | Needs the drawn sample. |
| Change question, first tier: a pull request's first commit asks for the files its later commits touch | Partial | Built from git merges (`tier = 'merge'`), tested. Host pull requests are blocked. |
| Change question, second tier: one changed file with its diff asks for the rest of its commit | Done | `tier = 'commit'`, unit weighs one, kept apart from the first tier. |
| Added and deleted files are labels of their own kind | Done | `new`, `deleted`, `alive`, `not_alive`. Tested. |
| Task words from issue texts as first written | Blocked | The host's issues with their versions. |
| Pull-request descriptions as a marked tier | Blocked | The host. |
| Commit messages as the weakest marked tier | Done | `Store.message_question`, `tier = 'commit_message'`. Tested. |
| Error question: reported, recorded, re-run tiers | Blocked | Issues and check logs are on the host; re-running needs the owner's word. |
| Error question: planted faults, for training only | Not built here | `clinic-lite` in `work/memory-bench` has planted bugs. They are synthetic and stay out of real stores. |
| Error question: existing labelled sets | Blocked | A download. |

## Decisions 11 to 14: weights, measures, checks, what a model is handed

| Requirement | State | Where, and what is missing |
|---|---|---|
| One unit of work weighs one, split over its examples | Done | `Store.examples`, `merge_example`. |
| Scores per repository, then weighted by inclusion probability, with intervals | Partial | Per repository and per tier, with the spread across units. The weighted mean and intervals need the draw. |
| The size of a change stored as a fact; bulk changes flagged | Partial | `n_files_in_unit` and event sizes are in every example. No bulk flag yet. |
| Candidates are all files alive at the asking time | Done | Tested. |
| Baselines for the change question | Done | Co-change with the 1/(n−1) weight, recently changed, same folder, import neighbours. |
| Baselines for task words and errors | Not built / Blocked | Text search needs a task-words source worth searching; trace files need error texts. |
| Measures: rank among all alive files, recall@1/5/10/20, reciprocal rank of the first, hits@10 over min(10, n) | Done | `counts.measures`. |
| Readings: unseen repository after the cut-off, seen, the owner's two, cold start, whole span | Not built | Need a split, a model, or the PC. |
| Loss test | Done | Sampled commits and the whole-store object check. Tested to catch a lost change and lost content. |
| Leak tests: the loader's assertion, the cut store, the planted fact | Done | Both tiers. |
| Leak test: shuffled labels fall to chance | Blocked | Needs a model (hypothesis 2). |
| A description of every repository; a missing-values table with causes | Done | `checks.describe`, `checks.missing`. Train-versus-test comparison needs a split. |
| The sample held against its list; content shared across the split | Blocked / Not built | Need the list and a split. |
| The regression check against the old extractor | Done, on the six local repositories | Scope set by the owner of this work on 1 Dec 2026: the old D4 extractor (commit `49a8fd3`, run unchanged) against the new pipeline on the six repositories on this Mac (`d4_regress.py`). PASS: 44,883 commits and 212,801 change lines, rename scores included, are identical. The old rules applied to the new store give the old extractor's events and eligible commits exactly. Every other difference is traced to a known weakness of the old design. Not covered: the old frozen examples of FixFlow, the clinic repository and Zulip, which are on the PC. |
| A typed neighbourhood per question | Partial | Seeds with their diff, candidates with content ids, events with size and age, typed links, missing flags. Amounts are not yet relative to the repository's own scale. |

## Decisions 2 and 15, and the seven counts

| Requirement | State | Where, and what is missing |
|---|---|---|
| The list from the public event archive; the stratified two-phase draw; clusters of forks | Blocked | A download and the owner's word. |
| The pilot of about 30 drawn repositories | Blocked | Downloads. The local repositories are a convenience sample, so they show whether the pipeline works and what the counts look like. They cannot support a general claim. |
| The owner's two as tests on unopened stretches | Blocked | On the PC. |
| Count 1: right files reached by each kind of link, with and without earlier joint change | Done | `counts.count1`, per tier. Decision 5 is judged only over starting files whose names a parser read (`counts.names_read`, per store); without `--ts-parser`, JS/TS name reach is zero by construction. |
| Count 2: outside the seven endings, new right files, outside 2–50 files, arrival differs | Done, with one caveat | The seven endings are confirmed by the old extractor's own code (`extract.mjs` `CODE`, `.cjs` included). Caveat: count 2 filters by ending only, while the old code also skipped `node_modules`, `vendor`, `third`, `.git`, `dist` and `build` folders and `*.min.js`. |
| Count 3: distinct contents and size; uses left unresolved; issues and PRs on the host | Partial | Contents: done. Unresolved uses: every language a parser read (Python, JS/TS). Host records: references in git counted (`counts.availability`); the records themselves blocked. |
| Counts 4 to 7: the list, the pilot, issues and checks on the pilot, labelled sets | Blocked | As above. Merged branches of several commits are counted from git. |
