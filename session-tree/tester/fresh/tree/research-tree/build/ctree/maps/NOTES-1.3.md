# Piece 1.3: the map with refresh, span ids and hashes

Code: `refresh.py` (new), `core.py` (two small extractions, behaviour of `map_at` unchanged), `__init__.py` (exports).
Tests: `test_refresh.py` (6 tests; each failed first on the missing import; a mutation that reuses by path alone, ignoring
the blob, fails 3 of them). `bench_refresh.py` makes the timings below. All run in `ctree-counts:1`, network off, on
hand-made fixtures; no real repository was mapped.

## What each function does

- `refresh_at(repo, commit, base_commit)`: the map at `commit`, made from the map at `base_commit` (built first if not
  cached). It is the same file `map_at(repo, commit)` gives, in the same cache place, and a map already cached is returned
  as it is. How: it runs `map_at` with mb-STORES' `parse_file` (as `build_store` calls it) replaced for the length of the
  build by a lookup. A file with the same path and git blob id as in the base map is rebuilt from that map's rows
  (`files`, `spans`, `refs`, `imports`); any other file is parsed. Links, word index and history are computed by
  `build_store` as for a fresh build, so the result equals a fresh build row for row (the tests compare `dump_rows`
  and `ctree_unparsed` forwards, backwards, across two commits, over a rename and a deletion).
- `worktree_map(repo)`: the map of the checked-out tree with uncommitted changes: HEAD's tree, with edited, staged,
  deleted and untracked files (not ignored ones; symlinks as mode 120000) swapped in from disk, and HEAD's history. Kept
  apart: `<maps>/_worktrees/<repository name>/<hash of the root>.sqlite`, rebuilt on every call, never in the commit cache.
  Reuses rows from HEAD's cached map, else from the last work-tree map. Git is called read-only
  (`GIT_OPTIONAL_LOCKS=0`); a test shows the index file unchanged. A clean tree gives HEAD's map row for row; a dirty one
  gives the tables of the same tree committed on a clone (`files`, `spans`, `symbols`, `refs`, `imports`, `edges`, words).
- `span_ids(con)`: `{span id: (stable id, content hash)}`.
- `core._out_path`, `core._store`: `map_at`'s cache path with its checks, and its write step, pulled out so the three
  callers share them. `map_at`'s tests pass unchanged.

## Span ids and hashes (J8): which part mb-STORES already gives

- Content hash: given. `spans.content_hash` is the sha256 of the span's text (mb-PARSE). Exposed through `span_ids`.
- Span id: mb-STORES' `spans.id` is `path#kind:symbol:first-last`, so it holds the line numbers. A span whose text did
  not change but moved (code added above it) changes id. So the map's id is not a stable id. `span_ids` adds one:
  `path#kind:symbol`, with `~1`, `~2` on the second and later span of the same path, kind and symbol. Tested: a function
  moved down two lines keeps its stable id and hash; an edited one keeps its stable id and loses its hash; a new symbol
  is a new id; a deleted file's spans are gone; a name defined twice in a file gets two ids.
- Computed from the rows when asked, not stored, so `map_at`'s files are exactly as before.

## Fixture timings (synthetic repository, 12 functions a file, two files change per commit, image on the Mac)

| files, commits | replay alone | fresh build | refresh, one commit | work-tree refresh (2 files) |
|---|---|---|---|---|
| 100, 30 | 0.65 s | 2.18 s | 1.35 s | 2.11 s |
| 300, 60 | 2.12 s | 6.43 s | 4.68 s | 4.75 s |
| 1000, 100 | 5.13 s | 17.15 s | 12.34 s | 12.19 s |

Refresh takes about 70 % of a fresh build, at every size. Single runs, a loaded machine (stage 0 counts running).

What it suggests for J8's refutation ("cannot keep pace with landings"): the refresh as built does not change the
growth. It saves only the parsing; the replay (every blob and the whole history), the links, the word index and the
store writes are still done per refresh, so the time is still about linear in repository size, not in the size of the
landing. At 1000 small files it is 12 s per refresh; whether that keeps pace depends on landings per minute and the
real repository's size, which the trial (1.5) can measure. If it does not keep pace, the next step is a row-level update
(reuse A's commit and touch rows when A is an ancestor of B, write only the changed files' rows, redo only links that
touch them); this needs mb-STORES' private pieces or a change to model2, which this piece did not do. The fixtures are
too small and uniform to say anything about real repositories.

## Not yet known

- Time on a real repository (waits for the trial).
- Stable-id limit: the `~k` ordinal moves when a same-named span is inserted above it, and every window of a file with no
  grammar shifts when lines are inserted (its text changes too). A renamed file gets new ids (paths are in them).
- The refresh uses `filefind.stores.build.parse_file` as a module name and `filefind.replay.driver._entry`
  (private); a change to those in model2 breaks it, and the tests would show it.
- `worktree_map` takes history from `BUILD_FROM`'s full clone when the root is mapped to one, files from the work tree.
  A work tree on a partial clone with HEAD's objects missing raises `MapUnavailable`.
- Two concurrent calls of `worktree_map` for one root replace the same file atomically; the last wins.
- Not run: the full stage 0 data, anything in `~/ctree-build/maps` or `out-run`.

DONE 2026-12-04T08:09:42Z
