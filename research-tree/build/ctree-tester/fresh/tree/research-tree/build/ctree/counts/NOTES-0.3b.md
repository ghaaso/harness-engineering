# Piece 0.3b: counts 4, 5 and 6 (stage 0 of the session tree build)

Brief: `~/ctree-build/briefs/0.3b-counts.md`. Bilal's words (`CONTEXT-TREE-PIPELINE-BRIEF-2026-12-02.md`) were read; nothing in
this piece disagrees with them (they ask for the counts that decide the lookup, with a refutation for each; (4) to (6)
are the ones that size the check of names, the reach filters and the routing). Plan row 0.3b, lines 96-132; second design
section 6 (lines 1082-1152), D4 (356), D5 (449), D8 (649).

## What was built (Python 3.11, standard library plus the model build's `filefind` and 0.3a's `maps`; image `ctree-counts:1`)

| file | job |
|---|---|
| `names_map.py` | shared: slim per-call records of a job (`load_jobs`), the placement of each act in a repository and commit (`placed_job`, through a `Wiring`), one map as a view (`MapView`), the open maps (`Views`) |
| `names.py` | count (4) |
| `reach.py` | count (5): (a) reach widths, (b) co-use against the map's order, (c) repeats across jobs |
| `routing.py` | count (6): the replay of D8's test against the first design's line |
| `names_run.py` | the runner: `python -m counts.names_run`; wires to `maps.resolve` and `maps.map_at` |
| `names_fixture.py` | hand-made fixtures for the tests (a seven-file repository as a real mb-STORES file, built by `build_store`) |
| `test_names.py`, `test_reach.py`, `test_routing.py`, `test_names_run.py` | 16 tests; with 0.2's 5, 21 pass in the image |

The maps come through one object, `Wiring(locate, map_at)`: `locate(path, cwd, ts) -> (repo, commit) | None`,
`map_at(repo, commit) -> path`. `names_run.maps_wiring()` is the wiring to 0.3a (`resolve`: UNKNOWN repository becomes
None; UNKNOWN commit becomes a commit of None, which `map_at` refuses). A `MapUnavailable` (or any failure of `map_at`)
makes the act "nomap": unknown, counted by exception class in `map_errors`, never counted as a missing name. A file
the image cannot parse is listed by 0.3a in `ctree_unparsed`; `MapView` reads it as existing with language null:
"unknown", not "no symbols" (it adds no width, no edge).

## Commands

Tests, from the unit folder: `sh ~/ctree-build/bin/in-image.sh research-tree/build/ctree/counts/`

Count (6) alone (records only, 22 s, no repository needed):

    docker run --rm --network none -v "$PWD":/w -w /w -v ~/ctree-build/out-reader:/reader:ro -v ~/ctree-build/out-0.3b:/out \
      -e PYTHONPATH=/w/research-tree/build/model2:/w/research-tree/build/ctree -e PYTHONDONTWRITEBYTECODE=1 ctree-counts:1 \
      python -m counts.names_run /reader /out/routing.json --no-maps --only=routing

Counts (4) and (5) over everything (the maps folder read-write, the repositories read-only at the same paths; the git
settings are `in-image.sh`'s; map building is slow, about a minute and 115 MB per commit of a large repository, and is
cached in the maps folder; run it in the background with a log):

    docker run --rm --network none -v "$PWD":/w -w /w -v /Users/eash/Repos:/Users/eash/Repos:ro -v ~/ctree-build/maps:/maps \
      -v ~/ctree-build/out-reader:/reader:ro -v ~/ctree-build/out-0.3b:/out \
      -e PYTHONPATH=/w/research-tree/build/model2:/w/research-tree/build/ctree -e PYTHONDONTWRITEBYTECODE=1 \
      -e GIT_CONFIG_COUNT=1 -e GIT_CONFIG_KEY_0=safe.directory -e GIT_CONFIG_VALUE_0='*' ctree-counts:1 \
      python -m counts.names_run /reader /out/counts456.json --only=names,reach

Options: `--prefix=<folder>`, `--max-jobs=N`, `--max-calls=N` (the first N calls of each job; smoke only). Counts (4) and (5)
read the whole of `calls.jsonl` into memory as slim records (one job at a time is not possible: a job's helpers lie in
other files); count (6) streams it twice. The output holds numbers and field names only.

## Input

0.2's `calls.jsonl` and `sessions.jsonl` (see `NOTES.md`); a call's `cwd` is its file's `cwd` in `sessions.jsonl`.
A job is `folder/session`: the main session and its helpers, in time order.

## Count (4): names that did not exist (`names.py`; section 6 step 0 (4); D5 point 4)

Name acts (a path that should name something that exists): group `file` = Read, Edit, MultiEdit, NotebookEdit (a file);
group `path` = Grep, Glob (a file or a folder); group `bash` = a Bash's first path-like word (kept apart: it may be an
argument). A Write is not a name (it makes a file). For each, at the commit of its place:

| status | meaning |
|---|---|
| `exists` | in the map (folder too, for `path` and `bash`) |
| `made` | not in the map, but an earlier act of the job changed that path (any state-changing act, its keys included) or used it successfully |
| `missing` | under the repository, in neither: what the check of names would flag |
| `outside` | under no repository: not counted |
| `nomap` | no map could be had: unknown |

Each is crossed with the transcript's own sign (`notfound`: the act's result is an error whose template says the file or
path does not exist, `NOT_FOUND` in `names_map.py`): `missing|notfound`, `missing|other` (flagged, yet the call worked:
untracked, generated or ignored files), `exists|notfound`, `made|notfound` (the map or the session says it existed, yet it did
not), and `notfound_by_result` over all acts (needs no map). `nearest_offered`: the names D5 would offer exist (same file name
elsewhere; else the close names in the folder; else in the closest folder); `corrected`: one of them is used by a later
act of the same transcript within 5 calls (`CORRECT_WITHIN`) without an error. Rates: `missing_per_100_checked` (of
exists + made + missing), `missing_per_100_calls`, `notfound_per_100_acts`; `jobs_with_missing`.
Reading: row (4) of the plan: names that did not exist are rare, so the check leaves 1.2. "Rare" has no number in the
design; 0.6 reads the rate and the cross.
Not covered: symbols named in an edit and entries or rulings cited (0.2 keeps no symbol of an edit's text, so those names
cannot be counted without reading transcripts again); a name that exists and is the wrong one (D5 says it passes);
repository paths outside any git work tree.

## Count (5): reach widths, co-use against the map's order, repeats (`reach.py`; D4 points 2, 4; D3 point 5)

Places are the files that Read, Edit, MultiEdit and NotebookEdit acts name and the map holds at the act's commit.
(a) Per distinct (repo, commit, file): `users` = distinct other files with an edge into it of kind `use`, `import`,
`name_unresolved`, `test_import`, `test_name` (D4: the name's users as the map lists them); `widest_name` = the widest name it
defines, in files other than itself that refer to the name (a name defined in several files counts for each: ambiguous
names inflate width; the map's own `use` edge only takes a name defined once); `exposed` = the share of the names defined
in other files that this file refers to (how many of the possible entries, one per name, an act here is within reach of).
Output: `users`, `widest_name` (n, p50, p90, p99, max); `users_share`, `widest_name_share`, `exposed_share` (the same as a
share of the map's other files or names, with `ge_<s>`: how many are at or above the shares 0.05, 0.10, 0.25, 0.50, in
`WIDE_SHARES`); `places`: distinct, known, `unknown_language`, `absent_from_map`.
Refutation (D4): the reach sets so wide that nearly every entry is within reach of nearly every act: read `users_share`
and `exposed_share` at their upper end. Unknown language: not zero, not in the distribution.
(b) Co-use. Two files named by acts of one transcript file within 5 consecutive calls (`CO_WINDOW`, the same call
included) are a pair, once per job. Adjacent in the map's order = in one folder, or at most `ORDER_WINDOW` = 5 places apart
in the sorted path list; adjacent by the map's links = in addition an edge joins them (either direction, any stored kind) or
an event (a commit that is not a merge) touched both. Classes: `near_order`, `linked_only`, `far`, `unknown`. Headline:
`not_adjacent_in_order` (= linked_only + far); strict: `not_adjacent_in_order_or_links` (= far).
(c) Repeats: pairs keyed (repo, path, path); jobs in order of first call; `repeated` = an occurrence whose pair an earlier
job had, in total and per class (`far|repeated`, ...); `distinct_pairs`, `pairs_in_2plus_jobs`.

## Count (6): D8's test against a fixed line (`routing.py`; D8 points 1, 3, 6; first design W* = F + sqrt(2Rg))

A replay on the recorded records of each transcript file (one window). The full definitions are the module's docstring;
in short. Unit = a run of calls at one place (a call's place is the folder of its first act's path; a call with no path
stays); a boundary is where the place changes. At a boundary: S = tokens of held items made before it that the unit refers
to (the part of the working set the window holds), D = window - catalog - packet - S, m = calls of the unit, r = tokens of
the session's first call. Replacing drops every held item not in S (an item referred to later is read again), costs
r + S more, and the window falls to catalog + packet + S. Policies, all asked at boundaries only: `stay` (the recording),
`line` (replace when the window is at or above W* of the session's kind, main or helper, from the same records: F the
median first window, R the median tokens to the first state-changing call, g the median growth per call),
`test` (stay if D*m < r + S, counted), `test_est` (m = mean length of earlier units), `test_meter` (stay if
0.01*D*m + p*W*m < r + S, as D8 writes it, p the kind's measured chance of a lapse per call), `test_meter10` (the same
with 0.1). Two costs: counted = window + output; meter = 0.1*cached + 1.25*(window - cached) + 5*output, cached being the
previous window and output unless the call follows a lapse (gap above 3600 s main, 300 s helper), a replacement or a
recorded epoch start. `stay` reproduces 0.2's counted tokens exactly and the usage's meter to about 1 to 1.5 %.
Output `routing_6`: `constants` (F, R, g, W*, p_lapse per kind), `files`, `totals` per kind and policy (`<policy>.counted`,
`.meter`, `.fresh`, `.boundaries`, `.reread`; `real.counted`, `real.meter`), `paired_files` per kind (how many files the
first policy beat, tied, or lost to the second, per cost).
Refutation (J1): the test gives the same tokens as the line (or "stay" nearly always: `fresh` against `boundaries`).

## Choices where the design is silent (each is one constant or one function)

1. Unit of work and boundary: the folder of the first act's path (`routing.place_of`). Many boundaries (every change of
   folder), so the test is asked often; a unit with a small m makes it say "stay".
2. m is the recorded length of the unit (an oracle; `test_est` is the version that does not look ahead). S is read from the
   recording for every policy alike, the line's too: the successor is assumed to re-read exactly what the unit needs. This
   favours every replacement; the true price of a successor re-learning what it lacks is not in these numbers.
3. A replacement is charged r + S more than the windows (the test's own price of going fresh).
4. The line is the first design's W* = F + sqrt(2Rg) per kind (main, helper), its constants from the corpus' medians; the
   line replaces at the first boundary at or above it (the first design hands over at a quiet point). Count 7's definitions
   of R and g (0.2 points 7) are used. One more kind split (helper agent types) is not made.
5. Prices for the meter: cache read 0.1, cache write 1.25, output 5, per input token (public ratios). D8 point 1 writes the
   dead weight's price as 0.01, which is not the cache-read price in the same units; `test_meter` follows the text and
   `test_meter10` the price. 0.6 should know the design's 0.01 and the ratio used here do not agree.
6. Order of the map (count 5b): the sorted path list; adjacent = same folder or 5 places apart. Co-use = 5 calls. Wide = at
   or above shares of 0.05, 0.10, 0.25, 0.50 of the other files. None of these has a number in the design; each is a
   constant (`reach.py`) and the tables carry the other shares.
7. A name's reach is by name: every file whose refs carry the name counts; the map's edge-based width is `users`.
8. Count (4) of names for Bash is kept apart; a Write is not a name; an earlier successful use of a path in the job makes
   it exist ("made"), so a file created by a command the reader did not see as state-changing still passes.

## How 0.2's open points bear on these counts

- `other` (about 35 % of the window: human turns, reminders, attachments, images, estimation error) is not split. Count 6
  treats it as dead weight at a replacement (it is not in S): D is too large by whatever of it the unit needs. This favours
  replacing. Counts 4 and 5 do not read the window.
- Catalog items come only from attachments: the catalog is constant here (call 1 less the packet), as 0.2 has it; the
  fixed start's built-in parts are inside it and kept by every policy.
- An item is "referred to again" only when a later act names its path or URL: an item the unit used through reasoning, a
  command with no path, a search result, is counted dead, so S is too small and D too large. This favours replacing. The
  design's own live/dead assumption is the same one (D8, assumption 1).
- Gradual clearing of old results is invisible: the recorded windows already hold its effect, so a policy that drops items
  the harness had cleared anyway is credited with a saving that was not there. Not corrected.
- Repository and commit are 0.3a's `resolve`: for a session older than its work tree's reflog the commit is "before-reflog"
  (an approximation: the newest commit by then on any ref). A name in a file newer than that commit is then "missing".

## Tests and the check that they catch a changed statement

16 tests, hand-made records and a hand-made repository only, every expected number worked in the comment above it.
After they passed, 22 single-statement changes were made one at a time in the three count modules (a boundary moved
from `<` to `<=`, a window of 5 calls to 6, the merge exclusion of an event, a reach kind dropped, the cache lifetime of a
main session, the half-window epoch rule, the price r + S without S, the line's `>=` to `>`, the sum in W*, a failed read
making a name exist, the not-found sign taken from any non-success, the "nomap" status counted as missing, and others): 20 were caught by
a failing test; 2 were not and are equivalent (an index test `k < j` that cannot differ because items are indexed after
the call's references are read; `no such file or directory` against `no such file` in the pattern).

## Smoke (totals only; nothing from any transcript or repository is printed or kept)

Counts (4) and (5): 2 jobs of one repository's folder, the first 40 calls each (80 calls with acts), 4 maps opened, 1 map
unavailable (`MapUnavailable`). Count 4, group `file`: 11 acts, 8 checkable, 8 exist, 3 outside, 0 missing, 0 transcript
not-found; group `path`: none; group `bash`: 64 acts, 27 checkable, 24 exist, 1 made, 2 missing, 14 nomap, 23 outside.
Count 5: 4 distinct places, users p50 12 and max 41 of a map with about 3,000 files (share at most 0.013), exposed share
at most 0.005; 6 co-use pairs in 2 jobs: 1 near in order, 2 linked only, 3 far; 0 repeated (too few jobs to say anything).
This shows the pipeline runs end to end; it says nothing about the counts' results.
Count (6) was also run once over all of 0.2's records, because it needs no repository and takes 22 s: 679 files simulated
(551 helper, 128 main); `stay` reproduces the recording (counted equal). These totals are a check of scale, not the
result: piece 0.5 runs the corpus and 0.6 reads it.

## Not covered

Symbols of edits and cited entries (count 4); the wrong name that exists; transcripts of other organisations' repositories
without a work tree on this Mac; the effect of the plan's meter for lapses on parked windows (D8 point 4); several
existing windows to choose among (the test here only chooses between staying and a fresh window); time.

## One commit per transcript (4 Dec)

Option `--one-commit` of `names_run` (`one_commit=True` in `count_names`, `count_reach`, `Views`): every act of a transcript
file is placed at the commit resolved for that file's first act in the same repository (`Views.pinned`, keyed
file and repository), the rule the replay already uses (one commit per session, taken at its first call). Default off: the old
behaviour, one commit per act. User decision of 4 Dec: it cuts the maps needed from about 1,582 to about 260.
Cost: a file created or changed later in a session than its first act can be absent from the pinned map, so it shows as
`missing` (unless an earlier act of the job made or used it): count (4) leans high, and `missing|other` more than
`missing|notfound`. Count (5) places a late-created file as absent from the map. Test: `test_one_commit_pins_a_transcript_to_its_first_acts_commit`
(two acts of one transcript across a commit change; it fails with the option switched off inside `placed_job`).

DONE 2026-12-03T16:55Z
