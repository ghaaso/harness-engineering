# Data model: the store, the loader and the checks

This folder builds the data side of the "Data Hypothesis" (hypothesis 1 of 2, the plan for rebuilding the data the
file-prediction model is trained and tested on). It covers what git alone can give, for any local git clone.
Nothing here downloads, trains, calls a host, or writes to a clone. [REQUIREMENTS.md](REQUIREMENTS.md) lists every
requirement of the design as done, partial, not built or blocked.

Needs Python 3.10 or later (3.12 was used) and git 2.44 or later. No packages to install. To read JavaScript and
TypeScript with a real parser, add `--ts-parser DIR` to `run` or `build`, where DIR is a `typescript` package already
on disk (the pilot used `~/work-rc/campusmind-frontend/node_modules/typescript`, 5.9.3) and node 20 or later is on PATH.
Without it, JS and TS are read by pattern.

## Commands

```sh
python3.12 work/data-model/test_dm.py                                  # self-test on made-up repositories
python3.12 work/data-model/dm.py validate CLONE --main origin/main     # usable? from exactly which commit?
python3.12 work/data-model/dm.py run OUT_DIR \
    --repo NAME=CLONE@REF [--repo NAME2=CLONE2@REF2 ...] \
    --endings .py,.js,.jsx,.ts,.tsx,.mjs,.cjs --endings-source "where the list came from"
python3.12 work/data-model/dm.py report OUT_DIR > OUT_DIR/REPORT.md    # repositories side by side, never pooled
```

`run` does, for each repository, in its own folder `OUT_DIR/NAME/`:

1. `validate.json`: refuses with a reason if the clone is not a git repository, is empty, lacks the ref, is shallow
   or partial, has objects missing or grafts. The ref is resolved once to a commit, and everything is built from
   that commit, so a fetch during the run changes nothing.
2. `store.db`: the derived store, recording its source (path, ref, commit, when the remote copy was fetched, git
   version and environment, code hash, `data_kind`).
3. `check.json`: loss test (sampled commits plus every object), leak tests for both question tiers, the
   description, the missing-value table.
4. `count.json`: counts 1 to 3 of the design per tier, and what git shows of pull requests, issues, tests and errors.
5. `score.json`: the naive baselines per tier.

A step whose output already exists is kept, never redone or overwritten; each run adds its own `run-*.json` log,
which also records whether the clone's refs changed during the run. If the ref has moved since `validate.json`
was written, the folder stays on its first commit: the run finishes the missing steps from that commit and notes
the move, or stops if `store.db` was never built. Use a new `OUT_DIR` for the new commit. One repository failing
does not stop the others.

The single steps also exist: `dm.py build CLONE STORE.db --main REF`, `check STORE.db CLONE`, `count STORE.db`,
`score STORE.db`.

`d4_regress.py` is an extra regression test, not decision 1's check. It runs the old D4 extractor unchanged
(commit `49a8fd3`, copied out with `git archive`) on the clones listed in `REPOS`, and compares the result with the
pilot stores, opened read-only. Its steps are `extract`, `tasks` (needs numpy and scipy), `compare` and `explain`.
`compare OUT TAG NAME=RUN_FOLDER` writes to `compare-TAG/` and reads that repository's store from another run folder.
See its docstring.

## Rules the code keeps

- **Offline and read-only.** Every git call runs with `store.GIT_ENV`, which turns off lazy fetching, refuses
  every transport, never prompts, ignores replace objects and takes no index lock.
- **Reproducible.** Results depend only on the commit: this machine's git config and the checkout's
  `.gitattributes` are ignored, and rename detection and the diff algorithm are stated (`DIFF_OPTS`).
- **No names.** Author emails become keyed codes; the key is in `~/.config/data-model/author.key`, outside the store.
- **Kept apart.** Every example names its tier (`merge`, `commit`, `commit_message`), and nothing pools tiers or
  repositories. Error texts must name their tier. Made-up repositories are stored with `data_kind = 'synthetic'`.
- **Use the server's copy of the main branch.** A local `main` is often behind; `origin/main` (or `origin/dev`) is
  the last fetched copy, and reading it needs no download. `validate` notes when a local branch is behind.
- **Outputs stay local.** Stores hold whole repositories. Keep `OUT_DIR` outside every git repository (the pilot
  uses `~/data-model-runs/`); `*.db` is also gitignored here.

## Where each part of the design lives

| Design | Here |
| --- | --- |
| Raw layer kept untouched; derived store of single facts (decision 3) | the clone; `store.py` `SCHEMA`, `build()` |
| Is the clone usable, and from which commit | `store.validate()` |
| Content by hash, trees, commits with both times and full message, changes with merges | `blobs`, `tree_entries`, `commits`, `changes` |
| When a commit reached the main line (decision 6) | `commits.visible_time`, `arrived_seq` |
| Stable file identity across renames | `lineage`, `changes.file_id` |
| Parsed facts keyed by content; resolution keyed by tree; failures kept with reasons (decision 5) | `parses`, `facts`, `resolutions` |
| Authors as keyed codes; bots and generated files flagged | `commits.author_code`, `is_bot`, `changes.generated` |
| Loader serves only facts dated strictly before the asking time, and asserts it | `loader.py` `Store.example`, `assert_before` |
| Change question: merge tier (first commit of a merged branch) and commit tier (decision 8) | `Store.merge_example`, `Store.examples` |
| Task-words question, commit-message tier (decision 9) | `Store.message_question` |
| Per-question neighbourhood (decision 14) | the dict `Store.example` returns |
| Loss test, store-cut test, planted-fact test, description, missing-value table (decision 13) | `checks.py` |
| Counts 1-3, availability of host records; baselines and measures (decisions 11, 12) | `counts.py` |

## Shortcuts

- Python imports: every folder above the importing file is tried as a source root.
- TypeScript path aliases (`@/`, `~/`) are recorded as `alias_unresolved`; `tsconfig` is not read.
- Without `--ts-parser`, JavaScript and TypeScript are read by pattern: imports and path strings, no names.
- Name references are matched by name only: no scopes, no types. A name defined in two files is `reference_ambiguous`.
- A large commit is stood for by a random sample of up to 20 starting files (`--seeds`). The unit still weighs one.
- Licences are matched by their opening words; an unknown one is recorded as unrecognised.
