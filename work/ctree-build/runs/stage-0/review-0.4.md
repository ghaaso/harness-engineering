# Review 0.4: the one blind review of the stage 0 counts (refute)

What was reviewed: the code on `build` at a44f01b8 (pieces 0.2, 0.3a and 0.3b). I checked it out detached in my own worktree `~/ctree-build/review-0.4` and removed that worktree afterwards. No branch was changed and nothing was committed.

How the tests ran: in `ctree-counts:1` with the network off. Before any change, the whole ctree suite passed, 39 of 39. For each mutation I changed one statement, ran the whole suite, and restored the file with `git checkout` (checked clean afterwards).

How I read it: the designs and the code first, the NOTES files only afterwards. Line references use these prefixes:
- D: the second design (`03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`)
- A: the architecture (`03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md`)
- plan: `01-plan/CONTEXT-TREE-BUILD-PLAN.md`
- code: paths under `research-tree/build/ctree/`

Privacy: real data was read only as counts, from `~/ctree-build/out-reader` (0.2's records: 78,945 calls) and `~/ctree-build/out-replay-smoke`. No text, code or commands from it appear here.

## Table: one row per count

| count | design line | code file:line | computes what the design defines? | the mutation (one changed statement) | caught? |
|---|---|---|---|---|---|
| (1) composition (catalog, packet, again, dead, own) | D 1116-1117, refutation D 1137; plan 126 | counts/reader.py:210-271; counts/counts.py:58-67 | **no**: two faults, both make the dead share too low (B1) | M1: reader.py:253 `if e in rset:` made never true, so items made just before a compaction still count | **no** (39 pass). No reader test has a compaction. Extra mutation X1 (`last >= e` changed to `>`) was caught |
| (2) working set per kind of act | D 1117-1118 | reader.py:235-244; counts.py:75-80 | yes, as a stand-in (a key shared with an earlier result). Folder keys inflate it (S1) | M2: counts.py:77 the Bash kind taken from the last program, not the first | **no** |
| (3) the needs: what was read again or worked out again | D 1118-1119; plan 109 | counts/replay.py:52-55, 316-319, 353-355, 455-475 | **no**: most of the "reads" are not reads (B2) | none needed: the fault is shown directly on a fixture (B2) | n/a |
| (3) place key | D 381-388, D 466, D 474 | replay.py:196-198, 431 | yes. A route counts only if it named the entry before the need (declared; it keeps the comparison from being 100 % by construction) | M3b: replay.py:431 `ci <= upto` changed to `ci < upto`. (M3, `upto = call_i` at line 469, changes nothing: reads again are checked before the call's lookups run) | yes (3 failed) |
| (3) reach | D 381-384; A 438 | replay.py:108-113, 199-201 | yes: one hop, src uses dst, the five stored link kinds | M4: replay.py:111 edges read the other way round (dst to src) | yes (2 failed) |
| (3) shared rare identifiers | D 385-388 | replay.py:208-220 | partly: no score floor and no best-few cut in the route share (declared choice 9). The route share is an upper bound; only the `budget:*` rows cut (S6) | M5: replay.py:215 `df <= cap` changed to `df < cap` | yes (2 failed) |
| (3) store handles | A 438 (J9 step 2); plan 125 | replay.py:202-207, 323-336, 547 | partly: only error template and command context are replayed; prose and intent are not (declared). The template route brings every counted error-again need by construction (B3) | M6: replay.py:547 the `handles` total built without command context | **no** (39 pass). Extra mutation X3 (no command-context handle on the error entry, line 380) was caught |
| (3) unused share at each budget | D 1119-1120, D 481 | replay.py:384-425, 564-568 | yes as declared (entries delivered whole, no headlines). B2's pseudo-reads distort it | M7: replay.py:418 `> ai` changed to `>= ai` (the delivering act counts as using it) | yes (2 failed) |
| (4) names that did not exist | D 1120; D5 point 4, D 471 | counts/names.py:39-48; counts/names_map.py:170-191 | yes. The headline rate also counts untracked files that exist (S10) | M8: names_map.py:190 `elif a.ok:` changed to `else:` (a failed act makes the path exist) | yes (1 failed) |
| (5) reach widths | D 1120; D 381-384; plan 129 | counts/reach.py:42-54 | yes | M9: reach.py:47 `count(DISTINCT src)` changed to `count(src)` | yes (2 failed) |
| (5) co-use not adjacent in the map's order | D 1120-1121 | reach.py:57-68, 88-92 | yes | M10: reach.py:89 `< CO_WINDOW` changed to `<=` | yes (2 failed) |
| (5) repeats across jobs | D 1121 | reach.py:110-123 | yes | M11: reach.py:110 jobs sorted by name, not by their first call | **no** |
| (6) routing against a fixed line | D 671-673 (D8 point 1), D 655 (W*); plan 130 | counts/routing.py:165-224 | yes, with the declared oracle S and m | M12: routing.py:188 `D = max(0, We - S)` (catalog and packet counted as dead weight) | yes (2 failed) |
| (7) the first design's counts | D 1122-1123 | counts.py:81-93, 125-144 | yes. Bands are absolute tokens, not fill (S3) | M13: counts.py:88 growth divided by `n`, not `n - 1` | **no** |
| D11's share | D 967; plan 127 | counts.py:94-100, 145-153 | yes | M14: counts.py:99 any session of at most N calls is a short worker, main sessions included | yes (1 failed) |
| catalog p | D 224-227; A 579 | reader.py:189-208, 347-352; counts.py:101-109, 154-155 | yes. An instruction file's p means "read again" (S4) | M15: counts.py:155 `p_session` built from acts, not from sessions | **no** |
| catalog c | A 579, refutation A 591; plan 131 | replay.py:486-511, 514-521 | yes, as a stand-in (distinctive name parts seen earlier in the window; an instruction file by its folder) | M16: replay.py:503 all name parts, not only the distinctive ones | **no** (39 pass). Extra mutation X4 (instruction reach by its own path, line 501) was caught |
| catalog h | A 579 ("h from the record of misses"); D 224-227 | replay.py:507-510, 521 | **no**: a floor (the item's own size); unknown for tools, agents and MCP servers. Declared (S5) | M17: replay.py:521 `h_floor` divided by all uses, unknowns included | **no** |
| maps: the commit at a session's start | plan 109 | maps/core.py:181-198 | yes | M18: core.py:191 the first reflog entry by then, not the last | yes (1 failed) |

**Mutations: 10 caught out of 18 tried (one per count).** The 3 extra mutations were all caught. One more was equivalent (M3) and is not counted. The builders' own tallies (0.3a's table; 0.3b's "20 of 22") were not re-run: they are claims, not evidence.

## Breaking findings

**B1. Count (1) is wrong, and both faults push it towards its own refutation ("little dead weight").**

(a) References made after a compaction keep earlier items alive.
- Where: reader.py:236-243 looks items up by key across epochs; reader.py:255-256 then caps the last reference at the end of the item's own epoch.
- Effect: an item that is read before a compaction and named again only after it counts as "referred to again" until its epoch ends. By the design it is dead: it is gone before anything uses it.
- Fixture (a probe, not committed): a read at call 1, a compaction at call 4, the same path read again at call 5. The code gives again = 400 and dead = 0 at calls 2 and 3. It should give dead = 400.
- On 0.2's records (81 compactions), with references kept to the item's own epoch:
  - long sessions: dead share 0.1065 rises to 0.1214
  - main sessions: 0.0841 rises to 0.1064

(b) Folder keys count as references.
- Where: reader.py:163 makes a Bash act's keys every path-like word, including the folder of a `cd`.
- Effect: any later command naming that folder "refers to" every earlier result keyed by it.
- With folder-like keys (the session's cwd, and any path without an extension) not counted as references:
  - long sessions: dead 0.1065 rises to 0.1449
  - helpers: 0.1499 rises to 0.2232

Both fixed together:
- long sessions: dead 0.1065 becomes 0.162, and again 0.091 becomes 0.036
- main sessions: dead 0.084 becomes 0.128
- the median dead share per call in long sessions: 0.087 becomes 0.148

The no-extension filter also drops extensionless files, so (b) is an upper estimate. NOTES.md (choice 2) calls the dead share "an upper bound"; for these two effects it is a lower bound. M1 also survives, because no test of the reader has a compaction.

**B2. Count (3)'s needs are mostly not reads.** This affects the shares of every route and the unused share.

- The rule: replay.py:52-55 (`is_read`) treats a Bash act as a read of all its path words whenever any segment runs cat, head, tail, sed and the like. So `cd <repo> && python <script> | tail -3` is filed, and counted as read again, both for the repository folder and for the script it ran.
- Fixture (probe through `Replay`): one such command in each of two jobs gives two "read again" needs. The folder's need is brought by the place key, only because an earlier `ls <repo>` in the window named the folder.
- On 0.2's records:
  - 30,574 Bash acts count as reads only through a later segment (50,731 paths); 16,353 have a read program first.
  - Of the 85,243 paths in Bash "reads", 25,163 look like folders and 2,009 are the session's cwd.
  - Against that, there are 3,520 Read-tool acts.
  - In 0.3a's own smoke run, 107 of the 112 needs and all 19 counted needs are Bash acts.
- Effect:
  - The need set (the denominator of every route share) is dominated by commands that ran a file, not read it.
  - Folder needs are brought by the place key whenever an earlier act named the folder. That inflates place against reach and identifiers, which points towards D4/D5's refutation (plan 124).
  - Folder pseudo-entries are delivered and then "used" by any later command in that folder. That pushes the unused share down, away from its refutation.
- NOTES-0.3a choice 7 states the rule, not this effect.

**B3. Count (3), store handles: the number the verdict reads is not pinned by any test.**
- M6 (the `handles` total without command context, replay.py:547) passes all 39 tests. None of `totals`' unions is asserted: `handles`, `place+reach`, `place+ids@s`, `place+reach+ids@s`, `all@s` and every `budget:*` row. Only `place`, `reach` and `beyond_place` are.
- Beyond the test gap, the count answers less than plan line 125 asks:
  - Prose and intent handles are not replayed (declared).
  - The template route brings every counted error-again need at the failing act by construction (replay.py:323-336, 475). So for templates "handles add nothing beyond names" can only come out if no error ever repeats.

**B4. Catalog c (plan 131): the distinctiveness rule is not tested.**
- M16 (all name parts instead of only the distinctive ones, replay.py:503) passes all 39 tests, because no two items in the fixture share a name part.
- The instruction-file rule is pinned (X4 caught).
- The computation itself matches a reasonable reading of A 579. The gap is in the tests.

## Small findings (listed, no repair asked)

- **S1. (2)** M2 survives: the Bash kind label is never asserted. Working sets also include matches on folder keys (see B1b).
- **S2. (5) repeats.** M11 survives: in the fixture, sorting jobs by name and by start gives the same order.
- **S3. (7)** M13 survives: growth is never asserted. The mistakes "by band of fill" use absolute window tokens, while sessions have different context limits (the 400K+ band exists).
- **S4. p.** M15 survives. An instruction file's p means "the session read it again", which is rare by construction because the file is already loaded.
- **S5. h.** Only a floor equal to the item's size, and unknown for tools, agents and MCP. M17 survives. With h = s, section 7's test (A 565-566) almost never lets an item into T0. 0.6 must not read T0 membership off `h_floor`.
- **S6. Identifiers route.** Every positive score counts as a candidate, and entries are listed under all their identifiers. D 386-387 ("a long entry sets no more lists than a short one"; a floor of score) is not followed. `ids@s` in `routes` is therefore an upper bound.
- **S7. One entry per file.** replay.py:368 keeps only the latest read's range and identifiers. A read again of an earlier range is credited to routes that matched another range's identifiers.
- **S8. Token weights.** A Bash read of several files gives each need the whole result's tokens (replay.py:450), while filing splits the result between the files (362). Token-weighted shares over-weight these needs.
- **S9. Budget per repository.** The budget is applied per repository consulted (replay.py:332-337), so an act that touches two repositories gets two budgets.
- **S10. (4)**
  - The headline `missing_per_100_checked` counts untracked, ignored or generated files that do exist. "Names that did not exist" (plan 128) is better read from `missing|notfound`.
  - A Grep or Glob at a repository root comes out as `outside`: `under()` needs a trailing slash (names_map.py:77-80).
- **S11. Commits.** (4) and (5) resolve the commit at the call's time (names_map.py:178); (3) uses the session's start (replay.py:265). The same act can be mapped at two commits.
- **S12. (1) The unattributed share.**
  - `other` is 0.35 of window tokens.
  - Sizes are characters // 4, which likely understates code and JSON results, and the remainder lands in `other`.
  - `own` includes thinking, and 130 calls have a negative `other`.
  - With a third of the window unattributed, "little dead weight" cannot be read off the shares alone.
- **S13. Runner.** `--max-jobs` does not limit count (6) (names_run.py:47-48). Smoke runs only.
- **S14. The equivalent mutant M3** (see the table) confirms NOTES-0.3a's own remark about it.

DONE 2026-12-03T17:31Z
