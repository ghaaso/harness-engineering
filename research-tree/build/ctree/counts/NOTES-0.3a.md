# Piece 0.3a: the replay of the access path, and the maps (stage 0 of the session tree build)

Brief: `~/ctree-build/briefs/0.3a-replay.md`. Bilal's words (`CONTEXT-TREE-PIPELINE-BRIEF-2026-12-02.md`) were read;
nothing in this piece disagrees with them. His words ask, for stage 0, for "a count over past sessions of how often
exact names would have found what was needed" (session 4's question); count (3) below is that count. Line numbers below
are of the files under `handover/context-tree-build-2026-12-02/`: the plan `01-plan/CONTEXT-TREE-BUILD-PLAN.md`
(plan), the second design `03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md` (D), the
architecture `03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md` (A), the knowledge store design
`04-knowledge-store/KNOWLEDGE-STORE-DESIGN-2026-11.md` (KS).

## What was built

| file | what |
|---|---|
| `ctree/maps/core.py`, `__init__.py` | `map_at(repo, commit)`: path of an mb-STORES SQLite file, built the first time with the model build's own `replay` and `build_store` (called, never changed) and cached at `<maps>/<repository name>/<commit>.sqlite`; `resolve(path, cwd, ts)` -> (work-tree root, commit) or `"unknown"` parts; `resolve_detail` adds how (`reflog`, `before-reflog`, `unknown`); `repo_id(root)` (one store name per repository, the same for all its work trees); `unparsed(con)` |
| `ctree/maps/test_maps.py` | 5 tests on hand-made repositories (build once and cache; unparsed files listed, not in the map; unknowns refused; HEAD through time, a detached checkout, a worktree; the reflog fallback; a partial clone mapped from its full clone) |
| `ctree/counts/replay.py` | count (3) and the catalog's c and h, from 0.2's records; `python -m counts.replay run` |
| `ctree/counts/test_replay.py` | 8 tests on a hand-made repository and hand-made 0.2 records, every expected value worked by hand in the comments |

Landed: `ct-maps` (maps only, early, for 0.3b) at d4e8eacc; `ct-replay` (the rest, and the two maps fixes below).

**Two things about the maps that 0.3b and 0.5 need.** (1) The model build's `filefind/stores/__init__.py` imports its
vector store, which needs numpy; the image has none. `maps.core` registers `filefind.stores` without running that
`__init__` when numpy is missing, so import `maps` before any `filefind.stores` module. (2) The first landing named the
temporary file of a build by the process id, which is 1 in every container: two containers building the same map at
once would have written one file. The second landing uses a random name; the cache itself is safe to share (the finished
file is renamed into place in one step).

## How count (3) is computed, and from which line

The plan's row 0.3a (plan 109): "for every item read again or worked out again, whether the place key, reach, shared rare
identifiers, or a store handle would have brought it; the unused share at each budget; each catalog item's c and h".

**The walk.** All calls of the chosen transcripts, in time order (ties by file and call number). One store per
repository (`repo_id`; outside every repository, one store named `""`). One window per transcript, renewed at a
compaction by 0.2's own rule (`counts.reader.RESET_RATIO`). Per call, in this order: catalog uses; reads again; the
access path at every act; errors met again; then what the call read and met is filed, and writes are noted.

**Entries** (D3 points 2 and 3). An act that reads a file's content files an entry per file: its place (the path from
the repository root), its size (the act's result tokens, shared equally among the files of one Bash read), its
identifiers (the names defined and called in the range read, from the map at the session's commit, and the file's stem),
the file's blob id at that commit. A failed act files an entry keyed by its error template (0.2's `err`): its place
(the act's path in that repository, if any), its identifiers (the template's identifier-like words, the command words,
the stems of its paths), its handles: template and command context (KS 3.3, lines 256 and 259). A later read of the
same file replaces the entry (one current entry per file; its acquisitions are all kept for the needs).

**Needs** (D 485, D 1118: "read again, or worked out again").
- *Read again*: an act that reads a file (Read, or a Bash act running one of `READ_PROGRAMS` that changes nothing),
  succeeds, and whose range overlaps an earlier acquisition of the same file in the same repository.
- *Worked out again*: a failed act whose error template is one the store already holds (D5 point 3, D 473: "this error
  was met and solved").
- *Scope*, from the latest overlapping acquisition: `window` (this transcript, this window), `session` (this transcript,
  an earlier window), `job` (another transcript of the same job), `repo` (another job).
- *Changed*: a write act on the file after the acquisition, or another blob at the need's commit than at the
  acquisition's (D4 point 3, D 389: "changed: the entry is stale"). `None` when it cannot be told (another session, no
  blob on one side).
- **Counted** in the route shares: scope other than `window`, and changed not `True`. A read again inside its own window
  is what the window already held (D5 point 6, once per window), not a miss of the access path; a changed file is a new
  read. Both are reported apart, never dropped.

**The access path** runs at every act (A 242, S4: "the lookup runs at every act"; D5 point 1, D 466) with the act's
features (D4 point 1, D 378): its paths (the place), the names defined and called in its range from the map, the stems
of its paths, its command words, and, once it has failed, its error template's words. Routes (D4 point 2, D 381-388;
A 438):
- `place`: entries whose place is the act's place (a file or a folder path, exact).
- `reach`: entries whose file the act's place uses, by any of mb-STORES' five stored link kinds (src uses dst: import,
  name matched but unresolved, use, test by import, test by name). That is the entry's reach read the other way: the
  entry's file and its users (D 382: "for a claim about a name it is the name's users, as the map lists them").
- `ids@s`: entries sharing an identifier that is rare in that store: document frequency (entries listing it) at most
  `max(1, s × entries)`, for each `s` in `RARITY`; score = sum of ln(entries / df) over the shared rare identifiers
  (D 385-388).
- `tmpl`, `ctx`: the store's exact handles (KS 3.3; A 438), in the store of the repository the act ran in: an error
  template equal to the act's, command words equal to the act's.
- `prose` and `intent` (KS 3.3 lines 260, 263) are written by the solving agent at record time; transcripts hold no such
  text, so they are **not replayed** (see "Not covered").

A route **brought** a need if it named the need's entry at an act of the same window **at an earlier call** (a read
again), or **up to and including the failing act's call** (an error: delivered after the act fails, before it is worked
out). The need's own read is excluded on purpose: the place key names every read again at that read (D5 point 3, "met
before"), so counting it would make the place key bring 100 % by construction and the comparison D4 is refuted by
(D 445; D 1139: "reach and shared identifiers bringing little beyond the place key") would be empty. The question asked
is the design's: did the path put it in front of the session before the session went to fetch it.

**Unknown, never zero.** A route that did not bring a need is `null` (unknown), not `false`, when the map could not
see: the entry's file was not in its map (no grammar, not UTF-8, untracked or ignored, no map for the commit), or an act
of the window before the need had such a place — in the entry's repository (reach), or anywhere while it consulted the
entry's store (ids: its identifiers there are missing). Places outside every repository are known to have no map: they
make nothing unknown (choice 6). Shares are given as true / false / unknown counts, so the lower bound is true / all and
the upper bound (true + unknown) / all.

**Deliveries and the unused share** (D5 points 1 and 6, D 466 and 481; D 1118: "at each setting of the budget, what
share of the deliveries would have gone unused"). At every act, the candidates are packed in order — the act's own place
first, then reach (the map's neighbours), then the exact handles, then the rest by score (D4 point 5, D 398; KS 4.1 step 3
puts exact handle hits first) — then newer first; each that fits the budget left is delivered (first fit). Never
delivered: what the window has read itself, what it was delivered already (once per window), an entry stale against the
act's commit or a later write (D4 point 3). Configurations (`CONFIGS`): `place/<B>` (the place key alone) and
`all/ids@<s>/<B>` (place, reach, handles, ids at share s), for each budget B in `BUDGETS` (tokens; 2,500 tokens is the
platform's 10,000 characters per delivery, D 481; `inf` is no budget). A delivery is **used** if a later act of the window
names its file (0.2's "referred to again": the same path), or, for an error entry, an act of the window from the
delivering one on meets the same error again. Per configuration: delivered, used (count and tokens), unused shares; and
for every need, whether it was brought under each configuration (`brought`).

**Catalog items' c and h** (A 552-595; point 3, A 578: "its c from the replay of the lookup (step 0 (3)); h from the
record of misses"). The items are 0.2's (`sessions.jsonl` `catalog`: instruction files, skills, agent types, MCP
servers, deferred tools); a *use* is 0.2's (`uses`): the tool, the Skill call, the Agent type, any tool of the MCP server,
a Read of the instruction file. **c** = uses brought / uses, where a use is brought if an earlier call of the window
had: for an instruction file, a path inside its folder (a convention's reach is its area, D 382-384); for any other item,
an identifier (split into name parts) equal to one of the item's distinctive name parts (parts of its name in no other
item of the session's catalog). **h** is the floor the record gives (A 479: a missed entry "costs at least the finding of
it"): the item's own tokens (0.2's size; unknown where 0.2 has none). Harm beyond that floor (a wrong act for want of the
item) is not in the record. Per item also `held` (sessions holding it), `users`, `p_session` (users / held, 0.2's p).

**h of the needs** (the "record of misses" for entries): per need `tok` (the tokens the session spent fetching it
again, the floor) and `calls_left` (calls after it in its window); the totals give the sum of `tok` and of
`tok × calls_left` (D1's counted residence: a token that enters is paid on every later call).

## Output format (in the out folder, outside the repository: it holds paths and error templates)

- `replay-needs.jsonl`, one line per need: `file, job, n` (0.2's call), `tool`, `kind` (`reread` | `error-again`),
  `scope` (`window` | `session` | `job` | `repo`), `in_repo`, `changed` (true | false | null), `tok`, `calls_left`,
  `routes` {`place`, `reach`, `tmpl`, `ctx`, `ids@0.001` ... `ids@0.03`: true | false | null}, `brought` {config name:
  true | false | null}.
- `replay-catalog.jsonl`, one line per catalog item: `kind, name, held, users, p_session, uses, brought, c, h_floor`.
- `replay-counts.json`: `needs` (counts by kind, scope, changed, in_repo); `counted` per `reread`, `error-again`, `all`:
  `needs`, `tok`, `tok_x_calls_left`, `routes` (per route and per union — `handles`, `place+reach`, `place+ids@s`,
  `place+reach+ids@s`, `all@s`, `beyond_place@s` = brought by reach, ids or a handle while the place key did not — each
  `{true, false, unknown, true_tok}`; `budget:<config>` the same per configuration); `deliveries` per configuration
  (`delivered, used, delivered_tok, used_tok, unused_share, unused_tok_share`); `catalog` per kind (`items, items_used,
  uses, brought, items_c0, c`); `maps` (resolutions by how, maps built or unavailable).

The verdict (0.6) reads (3) off `counted.all.routes`: `place` against `place+reach+ids@s` and `beyond_place@s` (D4's
refutation), `handles` against `place+reach+ids@s` for the store handles (plan 125), and `deliveries` for the unused
share at each budget; section 7's c from `replay-catalog.jsonl`.

## Commands

Tests, from the unit folder: `sh ~/ctree-build/bin/in-image.sh research-tree/build/ctree/maps/test_maps.py` and
`.../counts/test_replay.py`.

The run (network off; the repositories read-only at their own paths; maps cached in `~/ctree-build/maps`; out folder
under the home folder). From the landing copy or a unit folder:

    docker run --rm --network none -v "$PWD":/w -w /w \
      -v /Users/eash/Repos:/Users/eash/Repos:ro -v /Users/eash/work-rc:/Users/eash/work-rc:ro \
      -v ~/ctree-build/maps:/maps -v ~/ctree-build/out-reader:/reader:ro -v <out folder>:/out \
      -e PYTHONPATH=/w/research-tree/build/model2:/w/research-tree/build/ctree -e PYTHONDONTWRITEBYTECODE=1 \
      -e GIT_CONFIG_COUNT=1 -e GIT_CONFIG_KEY_0=safe.directory -e GIT_CONFIG_VALUE_0='*' \
      ctree-counts:1 python -m counts.replay run /reader /out [--folder=<0.2 folder> ...] [--max-files N]

`--folder` takes 0.2's `folder` names (they start with `-`: write `--folder=-Users-...`); `--max-files` keeps the N
earliest transcripts. Without `--folder` every transcript is replayed in one walk (one time order across folders, which
the stores need only per repository). Run it in the background with a log: the first walk builds every map it needs.

**Cost of the maps (measured here).** One map per repository and session commit. Twin-ai: about 116 MB and 73 s each.
harness-engineering-kit: about 865 MB and about 2.5 minutes each (the stored span text and the word index make most of
it). The harness-engineering sessions are mapped from the kit clone, so the two folders share one cache. fomi-frontend
(1.2 GB of git data) was not built; expect it to be the largest. At 0.1's 55 commits plus work-rc's, plan for tens of GB
of disk and hours of building, or a run per folder.

## Choices where the designs are silent (each one constant or function, in `replay.py` or `maps/core.py`)

1. **Which commit** (`maps.resolve`): the commit the work tree's HEAD pointed at, from its HEAD reflog; before the
   reflog's first entry or with none, the newest commit on any ref committed by then (piece 0.1's approximation, marked
   `before-reflog`). The replay takes one commit per transcript and repository: the one at the transcript's first call
   (the plan's "as of each session's commit"); commits made during a session are not followed. Uncommitted changes are
   not in the map.
2. **A partial clone** (`BUILD_FROM`): `~/Repos/harness-engineering` is mapped from `~/Repos/harness-engineering-kit`.
   A commit the kit clone does not have gives no map (unknown).
3. **Parse settings** (`PARSE`): windows of 50 lines without overlap for files with no definition; tokens = characters
   // 4 (0.2's rule). mb-PARSE gives no defaults; nothing in count (3) reads the windows.
4. **Unparsed files** (`ctree_unparsed` in the map file): a file with no offline grammar or not UTF-8 is left out of the
   map and listed; the replay treats it as unknown (above).
5. **Place** = the file (or folder) path from the repository root, exact. Not the folder (area) for entries; the area is
   used only for instruction files.
6. **Outside every repository**: one store `""` keyed by the absolute path; no map, so no reach and no names from code;
   such places never make a route unknown.
7. **A read** = Read, or a Bash act with a program in `READ_PROGRAMS` (cat, head, tail, sed, nl, less, more, bat) and no
   state change; its files are 0.2's path keys of the act; a Bash read's range is the whole file. Searches (Grep, Glob)
   are acts with places but not reads: 0.2 does not keep their patterns, so "the same search again" cannot be told.
8. **Worked out again** = the same error template again. A repeated success (the same command run twice) is not counted.
9. **Rarity**: `RARITY` = 0.001, 0.003, 0.01, 0.03 of the store's entries, with a floor of one (an identifier listed by a
   single entry is always rare); the design names "one common threshold" without a value (D 385), so it is a sweep. No
   floor of score below which nothing is returned (D 387): every positive score is a candidate, and the budget cuts.
10. **Budgets**: `BUDGETS` = 500, 1,000, 2,500 tokens and none; an entry's size is the result it stands for (what
    bringing it would put in the window). The design's binding entries and headlines (D 398) need written entries; the
    replay has none, so every entry is delivered whole or not at all.
11. **Order of a delivery**: tier (place, reach, handles, ids), then score, then newer first, then key.
12. **Used** = named again by a later act's path in the window (0.2's rule); for an error entry, met again from the
    delivering act on.
13. **An act's home repository** (whose store holds its error entries and is asked for handles): the repository of
    the session's working folder; for a session outside any repository (work-rc's top folder), that of the act's first
    path; else `""`.
14. **Catalog name parts**: letters-and-digits runs and camel-case parts, lower case, three characters or more, minus parts
    shared with another item of the session's catalog.

## 0.2's open points and how they bear on these counts

- *The `other` share of the window (about 35 %) is not split.* Count (3) does not use the composition. But human turns
  and the model's own text are not acts: a prompt that names a file is not replayed as a lookup (A 438 counts a prompt as
  a question kind), and a file named only in the model's text is not "referred to again". Both make the routes'
  shares lower bounds and the unused share an upper bound.
- *Catalog items only from attachments.* c and h are given only for listed items; built-in tools and system text are not
  items.
- *"Referred to again" only by the same path or URL.* Needs and uses are matched the same way: a read of a renamed file,
  or a need met by reading a different file, is not seen.
- *Gradual clearing of old results is invisible.* A result cleared from the window and read again counts as a read again
  inside its window (scope `window`), which is not counted in the route shares: the counted needs are a lower bound on
  what the access path could have served.

## Not covered

- The `prose` and `intent` handles (KS 3.3): their text is written by the solving agent; there is none in transcripts.
  So the plan's row "(3), store handles: prose, template and intent handles add nothing beyond names" (plan 125) is
  answered here for templates (and command context) only; prose and intent stay untested.
- Binding entries and headlines (no written entries exist); "met before" at the need's own act (named by the place key by
  construction; see above).
- Harm beyond the floor (h): what a session did wrong for want of an item is not in the record.
- The map at commits made during a session; uncommitted and untracked files (unknown).
- Code in languages without an offline grammar in the image (Go, Rust, shell, ...): unknown.
- URLs (WebFetch) are places in the `""` store only.

## Tests (as printed, in `ctree-counts:1`, network off)

```
test_maps.py:    5 passed
test_replay.py:  8 passed
```

Each invariant shown failing once on a broken copy of `replay.py` (one change each, in a scratch copy, the same image;
the count of failures of `test_replay.py`, 8 tests):

| invariant | change | failed |
|---|---|---|
| reach is the map's users of the entry's file | edges read the other way (`dst` to `src`) | 2 |
| a rare identifier listed by one entry is rare | the floor of one dropped | 2 |
| an error is brought up to its own call | only before it | 2 |
| unknown is never a zero | unknown read as false | 2 |
| no stale delivery | the stale check dropped | 1 |
| once per window | a key delivered again | 1 |
| nothing the window read is delivered to it | the window check dropped | 1 |
| used means a later act | the delivering act counts | 2 |
| the budget cuts | the budget ignored | 1 |
| scope | job and repo swapped | 3 |
| a read again overlaps | the range ignored | 1 |
| a compaction starts a new window | never | 1 |
| an instruction file's reach is its folder | its own path | 1 |
| a write makes a read again new | writes ignored | 2 |

One change survived and is equivalent: counting a read again as brought up to its own call (`upto = call`) changes
nothing, because the reads again of a call are checked before its lookups run; the two guards are redundant on purpose.

## Smoke run (one repository, six sessions; totals only)

`--folder=-Users-eash-Repos-harness-engineering-kit --max-files 6` (the six earliest kit sessions), code at 3602daf4
(before choice 13 was changed to the session's repository; it changes only where error entries are filed, and this run
had no error met again). 21 minutes 48 s in the image with the network off, nearly all of it building maps.

- Read: 6 transcripts, 357 calls. Maps: 11 opened, 1 unavailable (a commit the kit clone lacks); 7 kit maps on disk,
  about 0.87 GB each. Path resolutions: 408 by the reflog, 69 outside every repository.
- Needs: 112 reads again, 0 errors met again. By scope: 82 inside their window (11 of them after a write), 30 in another
  job (11 changed, 14 change unknown, 5 unchanged). Counted (scope not `window`, changed not true): **19 needs, 51,665
  tokens** (2,689,707 token-calls of residence).
- Routes over the 19 (true / false / unknown): place 0 / 19 / 0; reach 1 / 6 / 12; ids at every share 2 / 6 / 11;
  template and command context 0 / 19 / 0; place + reach + ids 2 / 6 / 11; beyond the place key 2 / 6 / 11. The unknowns
  come from files the map does not hold (untracked, ignored, or without a grammar) touched in the same window: on this
  sample the lower bound is 2 of 19 and the upper 13 of 19, so a sample this small decides nothing.
- Deliveries, unused share by count (by tokens): place alone 0.80 (0.83) at 500, 0.82 (0.88) at 2,500, 0.73 (0.63) with
  no budget; all routes, ids at 0.03: 0.88 (0.87) at 500, 0.87 (0.87) at 2,500, 0.82 (0.67) with no budget. Needs
  brought at 2,500 tokens: place 0, all routes 2 (11 unknown).
- Catalog: 672 items held; 23 uses, all of deferred tools (2 items), none brought by an earlier call (c = 0); no skill,
  agent, MCP server or instruction file was used in these six sessions.

Earlier, on Twin-ai (2 sessions, 528 calls): 143 needs, all inside their window (15 after a write); nothing counted.
DONE 2026-12-03T17:17Z

## Repair of B2-B4 (review 0.4)

This section replaces choice 7 and adds to "Output format" and "Commands" above; where they disagree, this section holds.

**B2. A read is the files a reading program reads.** The design's item is a tool result (D 146); a thing "read again"
(D 1118) is a file whose content entered a result before. So a Bash act reads only the file arguments of a
`READ_PROGRAMS` program **in its own segment** (and that program's input redirect `< f`), normalised against the cwd
after any earlier `cd` of the command (`bash_reads`). Never: a folder (`cd`, `ls`, or a path the map knows as a
folder), a script another segment runs (`python x.py | tail -3` reads nothing), another segment's paths, an output
redirect's target, or the file of `sed -i`. A Read act reads its file, as before. Only these places are filed as
entries and checked for reads again; the access path still runs on all of the act's places (0.2's keys).
- 0.2's records keep no command (its `keys` are every path word of all segments), so the replay takes each Bash
  command from the transcript by tool-use id: `run ... --transcripts <0.2's transcript root>` (mount
  `~/.claude/projects` read-only at `/transcripts` and pass `--transcripts /transcripts`). Without it no Bash act is a
  read. `maps` in `replay-counts.json` adds `bash:command-found`, `bash:command-missing`, `bash:no-command` (acts that
  reached the replay without `reads`) and `bash:transcript-unreadable`. Read places add to the `resolve:*` tallies.
- What 0.2's B1(b) repair changes in `keys` does not change what is read: reads come from the command alone.

**B3. Every total the verdict reads is pinned.** `test_b3_every_union_the_verdict_reads` gives `totals` ten hand-made
need records whose routes differ (reach only, ids at 0.03 only, ctx only, tmpl only, place with reach unknown, all
unknown, none, ids from 0.01 up, one inside its window, one changed) and asserts every row: each route, `handles`,
`place+reach`, `place+ids@s`, `place+reach+ids@s`, `all@s`, `beyond_place@s` and the `budget:*` rows.
`test_b3_totals_of_the_replay_and_the_note_on_handles` asserts `handles`, `place+reach`, every `all@s` and all 20
`budget:*` rows on the replay of the shared scenario.
- **The template brings a repeated error by construction.** The failing act's own template names the error's entry,
  and an error is brought up to and including that act, so `tmpl` is true for every counted error-again need and
  `handles` never comes out below them. "Handles add nothing beyond names" (plan 125) is therefore decided by `ctx`
  (command words equal to the stored error's, also counted up to the failing act) and by how often errors repeat at all.
  `replay-counts.json` now says so: `handles: {note, error_again_counted}`. Read `counted.*.routes.ctx` and
  `handles.error_again_counted` beside `handles`.
- On replay output, M6 (`handles` without ctx) stays equivalent for the reason above: a handle can only name an error
  entry, and tmpl always does. It fails the hand-made test, where a ctx-only need exists.

**B4. Catalog c's distinctive name parts are tested.** `test_b4_catalog_c_uses_only_distinctive_name_parts`: skills
`review-code` and `review-docs` share "review"; an act naming "review" brings neither, one naming "code" brings
`review-code`. The rule itself is unchanged (choice 14).

**Tests** (`ctree-counts:1`, network off): `test_replay.py` 14 passed. Before the fix, 5 of the 6 new tests failed:
the three B2 tests (`bash_reads` and `load(..., transcripts=)` missing; the probe gave needs at calls 2, 3, 4 of job B,
the script, the repository folder and a folder, against 4 alone) and the two B3 tests (one on a hand value of mine,
corrected; the other for want of the `handles` note). The union rows and B4 passed on the old code: its arithmetic was
right and untested. Each change below, one at a time on the fixed `replay.py`, fails `test_replay.py`:

| change | failed |
|---|---|
| M6: `handles` without ctx | 1 |
| `handles` without tmpl | 1 |
| `place+reach` without reach | 2 |
| `all@s` without handles / without reach / at one share for every s | 1 / 1 / 1 |
| `place+reach+ids@s` without reach; `place+ids@s` with reach | 1; 1 |
| a `budget:*` unknown read as false | 2 |
| M16: catalog c from all name parts | 1 |
| B2: the old rule (every path word of an act with a reading program) | 1 |
| B2: segments ignored; folders kept; `cd` ignored; an output redirect read | 2; 1; 1; 1 |

No run on real data was made for this repair; 0.3a's smoke totals above were made under the old rule (107 of its 112
needs were Bash acts) and no longer stand.
DONE 2026-12-03T17:39Z
