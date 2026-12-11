# The positions count: how real past changes come apart (programs only, no model)

Session 8e9778d7 (Sonnet, kind build), 10 December 2026. Brief: `research-tree/build/briefs/KIT-POSITIONS-COUNT.md`. State: `research-tree/build/KIT-POSITIONS-COUNT-STATE.md`. The sandbox with the scripts, the one-line-per-change files and the run logs: `C:\Users\User\Documents\projects\kit-sandbox` (own git, no remote). The count measures three codebases; it does not test the design and says nothing for or against it.

How a number here is known: **[m]** = counted by program over real commits and the standard indexers' output (no model read or wrote any code); **[c]** = computed from [m] numbers by the design's formula; **[e]** = an estimate, with its basis. The speed bound is the design's law (section 5 of `harness-kit-final/ARCHITECTURE.md`): a job whose largest island holds a share h of the writing is at most 1/h times faster than one line. It is a ceiling worked out from the count, not a speed that was seen.

## The answer

900 real past changes (the newest 300 that touch three or more places, in each of three codebases: Black, Hono and Vue core), each cut the way the design's section 5 cuts a job.

1. **Counting every place a change touches** (function bodies, signatures, type shapes, list entries, test blocks and keys of settings files, as the brief defines places), the largest tangle in the typical change holds **half of the writing** (median 50 %, 90th percentile 98 %) [m]. That allows at most **2.0 times** for the typical change [c]. By change: 52 % allow 2 times or more, **23 % allow 4 times or more, 8 % allow 8 times or more**, and 8 % are one single tangle (1 time). The spread is wide, not a mean: from a change that is one tangle to changes whose pieces are all separate.
2. **Most of that room is not code.** 34 % of all places are in test files and 30 % are keys of settings files [m], and each of those stands as a separate piece. Leaving tests and settings out (386 changes still have three or more code places), **the typical change is one tangle: the largest piece holds 98 % of the writing, 48 % of the changes are a single piece, and only 3 % allow 4 times or more, 1 % allow 8 times or more** [m, c]. The bound's median is 1.02 times.
3. **The design's removals, as far as a program can apply them**, take all-place changes to a median of 2.6 times (30 % at 4 times or more, 10 % at 8 times or more) and code-only changes to a median of 1.7 times (41 % at 2 times or more, 8 % at 4 times or more, 2 % at 8 times or more) [c]. What stays after the removals is mostly calls into bodies that changed and flows of data, which a program cannot take out.
4. **Joint change in the history** (links between places that changed together earlier) moves little: 92 % of changes are unchanged, in 8 % the largest piece grows [m]. **Grouping by file** is the coarsest view and takes the median bound down to 1.2 times (5 % at 4 times or more) [m].
5. **What holds the largest piece together** (changes whose largest piece has two or more places, base): a name the change itself introduces 51 %, calls 11 %, a shared type 4 %, a flow of data 3 %, a changed signature 2 %, no single kind 28 %. After the removals: calls 53 %, a flow of data 18 %, no single kind 18 % [m]. The longest chain of true dependence is short: median 2 places, 90th percentile 4, largest 14.
6. **How far this can be trusted.** The indexers see 90 % of the changes' files completely; names found in the text that the indexer did not link move the largest share by more than 5 points in 10 % of changes and by more than 20 points in 5 % [m]. Links made at run time (a test and the code it checks), names built from strings and settings read by code are not seen: the count is therefore **more favourable to splitting than reality** where those links matter. See "What the indexer cannot see" below.

In plain words: where a change is counted with its tests and settings, a good share of changes have room for a few lanes; where only the code is counted, most real changes in these three codebases are one connected piece, and what the design's removals give is a factor near 1.7 for the typical change and 4 or more for about one change in twelve. Three codebases in two languages are a small sample; the sections below say what was not tested.

## What was counted, in the order the brief gives

**Codebases** (chosen by the brief's rules, named in the state file before they were cloned; three teams, three sizes, two languages, all MIT). [m]

| codebase | language | code files at the newest state (tests and non-code files counted by the same filter as the count) | non-merge commits read | of them with 3 or more places, not pure rename or reformat | pure reformat / pure rename / fewer than 3 places | changes counted (the newest of those) | dates of the changes counted | time to index one state |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Black | Python | 71 files, 30444 lines (8388 in tests) | 2570 | 839 | 33 / 2 / 1695 | 300 | 2023-12-27 to 2026-12-09 | 29 s |
| Hono | TypeScript | 417 files, 97499 lines (67012 in tests) | 2950 | 1644 | 132 / 4 / 1169 | 300 | 2026-01-27 to 2026-12-10 | 12 s |
| Vue core | TypeScript | 519 files, 175801 lines (107202 in tests) | 3000 | 1467 | 86 / 6 / 1440 | 300 | 2025-12-18 to 2026-12-10 | 16 s |

Whole clones with history: 81 MB; tools 145 MB (`@sourcegraph/scip-typescript` 0.6.2 and `@sourcegraph/scip-python` 0.6.8, installed with scripts off into the sandbox; the Python one was patched in one place because it stops at once on Windows, see the state file).

**Changes.** Every non-merge commit among the newest 2570 (Black), 2950 (Hono) and 3000 (Vue core). A commit is a *change*; the commit subjects of all three carry pull-request numbers, so a change is mostly one pull request. A change is kept if it touches 3 or more places and is not a pure rename or pure reformatting (columns above). The newest 300 kept in each codebase are the sample.

**Places** (a parser, not the indexer; `scripts/lib/places.mjs`): the own text of a function or method (its signature, *face*, and its body as two places), a class, interface, type or enum (*shape*), one element of a long list literal (*entry*), one `describe` or `it` block (*test*), a module-level constant, and one key of a JSON, YAML, TOML, INI or CFG file (*conf*); a definition the change adds is *new*, one it removes is *delete*, one it moves or renames is *rename*, a place that differs only by renamed names is *adapt*. A place counts only if its text differs after comments, spacing and trailing commas are ignored. Import lines are left out (an accumulating list the design reduces). Lockfiles, generated files, fixtures, test data and documents are not places. The lines written by a place are its added lines, at least 1.

**Links** (`scripts/analyse.mjs`), at the state of the code just before the change, from the indexer: a place that contains a use of something another touched place defines or writes. Kinds: *call* (into a body), *face* (into a signature that changed, or a body to its own signature), *type* (into a type's shape or a field of it), *data* (a read or write of a variable, a field or a module constant that another touched place defines or writes), *list* (entries of one list) and *list-read* (a place that reads a list whose entries change), *rename*. Plus *new-name*: a place whose text after the change uses a name that a new definition of the change carries, because the indexer cannot know a name that does not exist yet; and links from new places to old touched places by a name that exactly one definition in the project carries. A write is read off the source text (an assignment sign after the use), since neither indexer marks writes.

**Pieces** are the connected places; the *largest piece* is the one with the most writing; h is its share of the writing; the bound is 1/h [c]. The *kind that holds it* is the kind of link whose removal leaves the largest piece at half or less; else a single place whose removal does (reported apart); else "mixed". The *longest chain of true dependence* is the longest path over the directed links (reader to what it reads), a ring of places that need each other counting as one step.

**The three other ways**, each from the same base and reported apart: (a) the design's four removals, applied as far as a program can tell (next section); (b) the base plus links between places that changed together in earlier history (two or more earlier changes, with a variant of one; commits of more than 30 places left out; the identity of a place is its file and its definition's name); (c) places grouped by file, the coarsest view.

## The four removals: which a program could apply

[m] counts from the tables below (R6).

| removal (section 5) | applied by program? | how | links it took away in 900 changes |
|---|---|---|---|
| (i) an accumulating list becomes a reduction | **yes**, for entries of one list literal and its head | entries of the same list are linked by a chain; the chain is cut | 22 |
| (ii) a new name becomes a reserved private name | **yes**, for names the change introduces that no existing definition carries | the *new-name* links are cut (a name that also names an existing definition keeps its link) | 5758 |
| (iii) a read of a face another place changes becomes a read of the entry | **yes**, for a place that reads a signature or a type's shape that the change rewrites | links into a changed face or shape, and a body's link to its own changed signature, are cut | 1348 |
| (iv) a spanning rename gets a forwarding form | **partly**: only where the text of the old and new definitions is equal after one name substitution | links into the renamed definition are cut; whether the language keeps an alias was assumed, not tried | 16 |
| **not applied, a program cannot tell** | a call into a body that the change rewrites, a flow of data, a read of the combined list | the head would have to declare an order or a contract, which a program cannot read from the code | 31 % of all links stay (R6, last column) |

## Results

### R1. The sample

| codebase | changes counted | places a change (median / 90th / largest) | changes with 10 or more places | places in test files | lines written (median / 90th) |
| --- | --- | --- | --- | --- | --- |
| black | 300 | 5 / 22 / 412 | 24 % | 11 % | 25 / 99.1 |
| hono | 300 | 7 / 34.1 / 626 | 36 % | 46 % | 47 / 287.8 |
| core | 300 | 5 / 13 / 49 | 30 % | 38 % | 51.5 / 201.1 |
| ALL | 900 | 6 / 22 / 626 | 30 % | 34 % | 39 / 177.2 |

Places by kind, all changes: new 4214, conf 3759, body 1844, delete 1530, face 540, shape 308, test 299, entry 55, rename 53, adapt 6.

### R2. The largest piece, by the share of the writing it holds (h), in each way

| codebase | way | min | 10th | 25th | median | 75th | 90th | max | mean | one piece only | bound 1/h: median | 90th | share of changes with bound 2 or more | 4 or more | 8 or more |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | base (indexer links) | 0.04 | 0.18 | 0.34 | 0.67 | 0.94 | 1.00 | 1.00 | 0.63 | 18 % | 1.48 | 5.55 | 37 % | 18 % | 7 % |
| black | (a) with the design's removals applied by program | 0.04 | 0.17 | 0.32 | 0.47 | 0.68 | 0.85 | 1.00 | 0.49 | 3 % | 2.12 | 6.00 | 56 % | 20 % | 8 % |
| black | (b) base plus joint change (two or more earlier changes) | 0.05 | 0.19 | 0.35 | 0.74 | 0.97 | 1.00 | 1.00 | 0.65 | 20 % | 1.35 | 5.38 | 35 % | 18 % | 6 % |
| black | (b') base plus joint change (one earlier change) | 0.05 | 0.20 | 0.40 | 0.78 | 0.97 | 1.00 | 1.00 | 0.67 | 22 % | 1.29 | 5.00 | 32 % | 16 % | 6 % |
| black | (c) places grouped by file | 0.14 | 0.36 | 0.60 | 0.89 | 1.00 | 1.00 | 1.00 | 0.77 | 31 % | 1.13 | 2.78 | 20 % | 6 % | 0 % |
| black | cross-check: base plus names found in the text (floor) | 0.04 | 0.19 | 0.40 | 0.71 | 0.97 | 1.00 | 1.00 | 0.66 | 20 % | 1.40 | 5.28 | 33 % | 17 % | 6 % |
| black | cross-check: also names that several definitions share (ceiling) | 0.05 | 0.20 | 0.40 | 0.77 | 0.98 | 1.00 | 1.00 | 0.67 | 22 % | 1.29 | 5.12 | 31 % | 17 % | 6 % |
| black | base without places in test files | 0.08 | 0.50 | 0.75 | 1.00 | 1.00 | 1.00 | 1.00 | 0.85 | 58 % | 1.00 | 2.00 | 11 % | 5 % | 3 % |
| hono | base (indexer links) | 0.01 | 0.20 | 0.31 | 0.50 | 0.74 | 0.91 | 1.00 | 0.53 | 4 % | 2.00 | 5.00 | 51 % | 17 % | 5 % |
| hono | (a) with the design's removals applied by program | 0.01 | 0.13 | 0.22 | 0.36 | 0.53 | 0.70 | 1.00 | 0.39 | 1 % | 2.79 | 7.44 | 73 % | 32 % | 9 % |
| hono | (b) base plus joint change (two or more earlier changes) | 0.01 | 0.20 | 0.32 | 0.52 | 0.79 | 0.93 | 1.00 | 0.54 | 6 % | 1.93 | 5.00 | 49 % | 17 % | 5 % |
| hono | (b') base plus joint change (one earlier change) | 0.01 | 0.21 | 0.32 | 0.53 | 0.81 | 0.97 | 1.00 | 0.56 | 7 % | 1.89 | 4.88 | 48 % | 17 % | 5 % |
| hono | (c) places grouped by file | 0.10 | 0.49 | 0.64 | 0.86 | 0.97 | 1.00 | 1.00 | 0.79 | 23 % | 1.17 | 2.05 | 13 % | 2 % | 1 % |
| hono | cross-check: base plus names found in the text (floor) | 0.01 | 0.21 | 0.32 | 0.53 | 0.81 | 0.96 | 1.00 | 0.56 | 7 % | 1.89 | 4.76 | 48 % | 16 % | 4 % |
| hono | cross-check: also names that several definitions share (ceiling) | 0.01 | 0.21 | 0.33 | 0.55 | 0.85 | 0.97 | 1.00 | 0.57 | 8 % | 1.82 | 4.68 | 46 % | 15 % | 4 % |
| hono | base without places in test files | 0.03 | 0.50 | 0.84 | 1.00 | 1.00 | 1.00 | 1.00 | 0.88 | 69 % | 1.00 | 2.00 | 13 % | 2 % | 1 % |
| core | base (indexer links) | 0.06 | 0.11 | 0.25 | 0.36 | 0.55 | 0.78 | 1.00 | 0.42 | 3 % | 2.77 | 9.00 | 68 % | 33 % | 13 % |
| core | (a) with the design's removals applied by program | 0.06 | 0.10 | 0.21 | 0.33 | 0.49 | 0.67 | 1.00 | 0.37 | 1 % | 3.00 | 9.57 | 77 % | 37 % | 14 % |
| core | (b) base plus joint change (two or more earlier changes) | 0.06 | 0.11 | 0.25 | 0.36 | 0.55 | 0.80 | 1.00 | 0.42 | 4 % | 2.77 | 9.00 | 68 % | 33 % | 13 % |
| core | (b') base plus joint change (one earlier change) | 0.06 | 0.11 | 0.25 | 0.37 | 0.59 | 0.85 | 1.00 | 0.43 | 5 % | 2.71 | 9.00 | 67 % | 33 % | 13 % |
| core | (c) places grouped by file | 0.08 | 0.33 | 0.50 | 0.72 | 0.90 | 1.00 | 1.00 | 0.68 | 14 % | 1.39 | 3.00 | 27 % | 8 % | 7 % |
| core | cross-check: base plus names found in the text (floor) | 0.06 | 0.11 | 0.25 | 0.40 | 0.64 | 0.91 | 1.00 | 0.45 | 6 % | 2.51 | 9.00 | 63 % | 31 % | 13 % |
| core | cross-check: also names that several definitions share (ceiling) | 0.06 | 0.11 | 0.25 | 0.40 | 0.67 | 0.96 | 1.00 | 0.46 | 8 % | 2.49 | 9.00 | 61 % | 31 % | 13 % |
| core | base without places in test files | 0.06 | 0.72 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 0.94 | 78 % | 1.00 | 1.39 | 4 % | 2 % | 1 % |
| ALL | base (indexer links) | 0.01 | 0.16 | 0.28 | 0.50 | 0.78 | 0.98 | 1.00 | 0.53 | 8 % | 2.00 | 6.15 | 52 % | 23 % | 8 % |
| ALL | (a) with the design's removals applied by program | 0.01 | 0.13 | 0.25 | 0.38 | 0.56 | 0.77 | 1.00 | 0.42 | 2 % | 2.62 | 8.00 | 69 % | 30 % | 10 % |
| ALL | (b) base plus joint change (two or more earlier changes) | 0.01 | 0.17 | 0.29 | 0.50 | 0.82 | 0.99 | 1.00 | 0.54 | 10 % | 2.00 | 6.00 | 51 % | 23 % | 8 % |
| ALL | (b') base plus joint change (one earlier change) | 0.01 | 0.17 | 0.29 | 0.52 | 0.85 | 1.00 | 1.00 | 0.55 | 11 % | 1.94 | 6.00 | 49 % | 22 % | 8 % |
| ALL | (c) places grouped by file | 0.08 | 0.39 | 0.57 | 0.81 | 0.98 | 1.00 | 1.00 | 0.75 | 23 % | 1.23 | 2.55 | 20 % | 5 % | 3 % |
| ALL | cross-check: base plus names found in the text (floor) | 0.01 | 0.17 | 0.29 | 0.53 | 0.83 | 1.00 | 1.00 | 0.55 | 11 % | 1.90 | 6.00 | 48 % | 21 % | 8 % |
| ALL | cross-check: also names that several definitions share (ceiling) | 0.01 | 0.17 | 0.30 | 0.54 | 0.88 | 1.00 | 1.00 | 0.57 | 13 % | 1.85 | 6.00 | 46 % | 21 % | 8 % |
| ALL | base without places in test files | 0.03 | 0.53 | 0.91 | 1.00 | 1.00 | 1.00 | 1.00 | 0.89 | 70 % | 1.00 | 1.88 | 10 % | 3 % | 1 % |

Same, by the share of the places (not the lines) in the largest piece:

| codebase | way | median share of places | 90th | mean | bound by places: median | share with 4 or more |
| --- | --- | --- | --- | --- | --- | --- |
| black | base (indexer links) | 0.56 | 1.00 | 0.54 | 1.80 | 27 % |
| black | (a) with the design's removals applied by program | 0.33 | 0.67 | 0.34 | 3.00 | 47 % |
| black | (b) base plus joint change (two or more earlier changes) | 0.67 | 1.00 | 0.58 | 1.50 | 26 % |
| black | (c) places grouped by file | 0.75 | 1.00 | 0.72 | 1.33 | 8 % |
| hono | base (indexer links) | 0.33 | 0.87 | 0.42 | 3.00 | 37 % |
| hono | (a) with the design's removals applied by program | 0.24 | 0.50 | 0.25 | 4.18 | 64 % |
| hono | (b) base plus joint change (two or more earlier changes) | 0.33 | 0.88 | 0.44 | 3.00 | 34 % |
| hono | (c) places grouped by file | 0.74 | 1.00 | 0.72 | 1.36 | 4 % |
| core | base (indexer links) | 0.33 | 0.69 | 0.37 | 3.00 | 43 % |
| core | (a) with the design's removals applied by program | 0.25 | 0.50 | 0.27 | 4.00 | 58 % |
| core | (b) base plus joint change (two or more earlier changes) | 0.33 | 0.75 | 0.37 | 3.00 | 43 % |
| core | (c) places grouped by file | 0.67 | 1.00 | 0.62 | 1.50 | 9 % |
| ALL | base (indexer links) | 0.33 | 0.89 | 0.44 | 3.00 | 36 % |
| ALL | (a) with the design's removals applied by program | 0.25 | 0.60 | 0.29 | 4.00 | 56 % |
| ALL | (b) base plus joint change (two or more earlier changes) | 0.37 | 0.94 | 0.46 | 2.68 | 34 % |
| ALL | (c) places grouped by file | 0.67 | 1.00 | 0.68 | 1.50 | 7 % |

### R2c. Code places only: tests and non-code files left out; changes that still have 3 or more places

| codebase | changes | way | min | 10th | 25th | median | 75th | 90th | mean | one piece only | bound 1/h: median | 90th | share with bound 2 or more | 4 or more | 8 or more | median places in the change |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | 169 | base | 0.04 | 0.43 | 0.77 | 0.98 | 1.00 | 1.00 | 0.84 | 47 % | 1.02 | 2.33 | 11 % | 4 % | 1 % | 4 |
| black | 169 | (a) removals | 0.04 | 0.30 | 0.42 | 0.60 | 0.76 | 0.88 | 0.59 | 5 % | 1.67 | 3.34 | 39 % | 7 % | 1 % | 4 |
| hono | 119 | base | 0.02 | 0.41 | 0.60 | 0.92 | 1.00 | 1.00 | 0.79 | 42 % | 1.08 | 2.47 | 18 % | 5 % | 3 % | 6 |
| hono | 119 | (a) removals | 0.02 | 0.25 | 0.36 | 0.50 | 0.69 | 0.86 | 0.53 | 3 % | 2.00 | 4.05 | 51 % | 13 % | 3 % | 6 |
| core | 98 | base | 0.19 | 0.59 | 0.80 | 1.00 | 1.00 | 1.00 | 0.88 | 55 % | 1.00 | 1.70 | 4 % | 1 % | 0 % | 4 |
| core | 98 | (a) removals | 0.10 | 0.37 | 0.48 | 0.68 | 0.87 | 1.00 | 0.67 | 11 % | 1.46 | 2.73 | 33 % | 3 % | 1 % | 4 |
| ALL | 386 | base | 0.02 | 0.49 | 0.72 | 0.98 | 1.00 | 1.00 | 0.84 | 48 % | 1.02 | 2.04 | 11 % | 3 % | 1 % | 5 |
| ALL | 386 | (a) removals | 0.02 | 0.29 | 0.41 | 0.60 | 0.78 | 0.93 | 0.59 | 6 % | 1.67 | 3.40 | 41 % | 8 % | 2 % | 5 |

How the changes spread over the share held by the largest piece, code places only (base):

| codebase | way | 25 % or less | over 25 % to 50 % | over 50 % to 75 % | over 75 % to under 100 % | 100 % (one piece) |
| --- | --- | --- | --- | --- | --- | --- |
| black | base | 4 % | 8 % | 13 % | 28 % | 47 % |
| black | (a) | 7 % | 32 % | 34 % | 22 % | 5 % |
| hono | base | 5 % | 13 % | 19 % | 21 % | 42 % |
| hono | (a) | 13 % | 39 % | 29 % | 16 % | 3 % |
| core | base | 1 % | 3 % | 17 % | 23 % | 55 % |
| core | (a) | 3 % | 30 % | 31 % | 26 % | 11 % |
| ALL | base | 3 % | 8 % | 16 % | 25 % | 48 % |
| ALL | (a) | 8 % | 33 % | 32 % | 21 % | 6 % |

Kind of link that holds the largest piece, code places only (base): black (151): mixed: no one kind or one place 54 %, a name the change introduces 30 %, calls (a function many places call, or a chain of calls) 5 %, a flow of data 3 %, a shared type 3 %, the face of a changed signature 2 %, a list read by a place 1 %, none 1 %, a rename 1 %; hono (98): a name the change introduces 43 %, mixed: no one kind or one place 32 %, none 7 %, calls (a function many places call, or a chain of calls) 6 %, a shared type 5 %, the face of a changed signature 5 %, a flow of data 1 %, a list read by a place 1 %; core (95): mixed: no one kind or one place 46 %, a name the change introduces 36 %, a flow of data 4 %, none 3 %, a shared type 3 %, calls (a function many places call, or a chain of calls) 3 %, the face of a changed signature 2 %, a list read by a place 2 %; ALL (344): mixed: no one kind or one place 46 %, a name the change introduces 35 %, calls (a function many places call, or a chain of calls) 5 %, a shared type 3 %, none 3 %, a flow of data 3 %, the face of a changed signature 3 %, a list read by a place 1 %, a rename 0 %.

### R2d. Code places only, and only changes that write code: 3 or more code places and 10 or more lines added to them (deletions and settings-only changes left out)

| codebase | changes | way | min | 10th | 25th | median | 75th | 90th | mean | one piece only | bound 1/h: median | 90th | share with bound 2 or more | 4 or more | 8 or more | median places in the change |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | 137 | base | 0.08 | 0.63 | 0.80 | 0.99 | 1.00 | 1.00 | 0.88 | 49 % | 1.01 | 1.59 | 5 % | 1 % | 1 % | 5 |
| black | 137 | (a) removals | 0.08 | 0.33 | 0.43 | 0.59 | 0.78 | 0.91 | 0.60 | 4 % | 1.69 | 3.04 | 38 % | 6 % | 1 % | 5 |
| hono | 88 | base | 0.10 | 0.50 | 0.68 | 0.93 | 1.00 | 1.00 | 0.83 | 42 % | 1.07 | 1.99 | 10 % | 2 % | 1 % | 7 |
| hono | 88 | (a) removals | 0.10 | 0.28 | 0.39 | 0.53 | 0.72 | 0.85 | 0.55 | 1 % | 1.88 | 3.63 | 49 % | 9 % | 1 % | 7 |
| core | 86 | base | 0.19 | 0.57 | 0.82 | 1.00 | 1.00 | 1.00 | 0.88 | 55 % | 1.00 | 1.76 | 5 % | 1 % | 0 % | 5 |
| core | 86 | (a) removals | 0.10 | 0.35 | 0.47 | 0.69 | 0.87 | 0.99 | 0.66 | 10 % | 1.44 | 2.88 | 35 % | 3 % | 1 % | 5 |
| ALL | 311 | base | 0.08 | 0.56 | 0.77 | 0.99 | 1.00 | 1.00 | 0.87 | 49 % | 1.01 | 1.78 | 6 % | 2 % | 1 % | 5 |
| ALL | 311 | (a) removals | 0.08 | 0.32 | 0.42 | 0.60 | 0.78 | 0.94 | 0.60 | 5 % | 1.68 | 3.17 | 40 % | 6 % | 1 % | 5 |

How the changes spread over the share held by the largest piece, code places only (base):

| codebase | way | 25 % or less | over 25 % to 50 % | over 50 % to 75 % | over 75 % to under 100 % | 100 % (one piece) |
| --- | --- | --- | --- | --- | --- | --- |
| black | base | 1 % | 4 % | 14 % | 32 % | 49 % |
| black | (a) | 6 % | 32 % | 34 % | 24 % | 4 % |
| hono | base | 2 % | 8 % | 22 % | 26 % | 42 % |
| hono | (a) | 9 % | 40 % | 30 % | 20 % | 1 % |
| core | base | 1 % | 3 % | 15 % | 26 % | 55 % |
| core | (a) | 3 % | 31 % | 28 % | 27 % | 10 % |
| ALL | base | 2 % | 5 % | 16 % | 29 % | 49 % |
| ALL | (a) | 6 % | 34 % | 31 % | 24 % | 5 % |

Kind of link that holds the largest piece, code places only (base): black (131): mixed: no one kind or one place 53 %, a name the change introduces 33 %, calls (a function many places call, or a chain of calls) 4 %, a flow of data 3 %, a shared type 2 %, the face of a changed signature 2 %, a list read by a place 1 %, a rename 1 %, none 1 %; hono (79): a name the change introduces 51 %, mixed: no one kind or one place 28 %, none 9 %, calls (a function many places call, or a chain of calls) 5 %, a shared type 4 %, the face of a changed signature 3 %, a list read by a place 1 %; core (85): mixed: no one kind or one place 49 %, a name the change introduces 36 %, a flow of data 5 %, none 4 %, a shared type 2 %, calls (a function many places call, or a chain of calls) 2 %, the face of a changed signature 1 %; ALL (295): mixed: no one kind or one place 45 %, a name the change introduces 39 %, calls (a function many places call, or a chain of calls) 4 %, none 4 %, a flow of data 3 %, a shared type 3 %, the face of a changed signature 2 %, a list read by a place 1 %, a rename 0 %.

### R3. How the changes spread over the share held by the largest piece (base)

| codebase | way | 25 % or less | over 25 % to 50 % | over 50 % to 75 % | over 75 % to under 100 % | 100 % (one piece) |
| --- | --- | --- | --- | --- | --- | --- |
| black | base | 18 % | 19 % | 20 % | 25 % | 18 % |
| black | (a) | 20 % | 36 % | 25 % | 15 % | 3 % |
| black | (b) | 18 % | 17 % | 17 % | 29 % | 20 % |
| black | (c) | 6 % | 14 % | 19 % | 30 % | 31 % |
| hono | base | 17 % | 34 % | 24 % | 20 % | 4 % |
| hono | (a) | 32 % | 41 % | 18 % | 8 % | 1 % |
| hono | (b) | 17 % | 32 % | 24 % | 21 % | 6 % |
| hono | (c) | 2 % | 11 % | 23 % | 42 % | 23 % |
| core | base | 33 % | 35 % | 19 % | 10 % | 3 % |
| core | (a) | 37 % | 40 % | 15 % | 7 % | 1 % |
| core | (b) | 33 % | 35 % | 19 % | 10 % | 4 % |
| core | (c) | 8 % | 19 % | 27 % | 32 % | 14 % |
| ALL | base | 23 % | 29 % | 21 % | 18 % | 8 % |
| ALL | (a) | 30 % | 39 % | 20 % | 10 % | 2 % |
| ALL | (b) | 23 % | 28 % | 20 % | 20 % | 10 % |
| ALL | (c) | 5 % | 15 % | 23 % | 35 % | 23 % |

### R4. What each other way does to the same change, against the base

| codebase | way | changes where the bound rises | unchanged | falls | median bound, base | median bound, this way | median share of lines in largest piece, base | this way |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | (a) removals | 48 % | 52 % | 0 % | 1.48 | 2.12 | 0.67 | 0.47 |
| black | (b) joint change | 0 % | 86 % | 14 % | 1.48 | 1.35 | 0.67 | 0.74 |
| black | (c) by file | 0 % | 50 % | 50 % | 1.48 | 1.13 | 0.67 | 0.89 |
| black | cross-check (names in text) | 0 % | 81 % | 19 % | 1.48 | 1.40 | 0.67 | 0.71 |
| hono | (a) removals | 35 % | 65 % | 0 % | 2.00 | 2.79 | 0.50 | 0.36 |
| hono | (b) joint change | 0 % | 93 % | 7 % | 2.00 | 1.93 | 0.50 | 0.52 |
| hono | (c) by file | 0 % | 24 % | 76 % | 2.00 | 1.17 | 0.50 | 0.86 |
| hono | cross-check (names in text) | 0 % | 90 % | 10 % | 2.00 | 1.89 | 0.50 | 0.53 |
| core | (a) removals | 20 % | 80 % | 0 % | 2.77 | 3.00 | 0.36 | 0.33 |
| core | (b) joint change | 0 % | 98 % | 2 % | 2.77 | 2.77 | 0.36 | 0.36 |
| core | (c) by file | 0 % | 31 % | 69 % | 2.77 | 1.39 | 0.36 | 0.72 |
| core | cross-check (names in text) | 0 % | 90 % | 10 % | 2.77 | 2.51 | 0.36 | 0.40 |
| ALL | (a) removals | 35 % | 65 % | 0 % | 2.00 | 2.62 | 0.50 | 0.38 |
| ALL | (b) joint change | 0 % | 92 % | 8 % | 2.00 | 2.00 | 0.50 | 0.50 |
| ALL | (c) by file | 0 % | 35 % | 65 % | 2.00 | 1.23 | 0.50 | 0.81 |
| ALL | cross-check (names in text) | 0 % | 87 % | 13 % | 2.00 | 1.90 | 0.50 | 0.53 |

### R5. The kind of link that holds the largest piece together (base; changes whose largest piece has two or more places)

View: base

| kind that holds the piece | black (173 changes) | hono (128 changes) | core (75 changes) | ALL (376 changes) |
| --- | --- | --- | --- | --- |
| a name the change introduces | 32 % | 69 % | 64 % | 51 % |
| mixed: no one kind or one place | 46 % | 9 % | 17 % | 28 % |
| a list read by a place | 1 % | 2 % | 0 % | 1 % |
| a shared type | 6 % | 2 % | 3 % | 4 % |
| a flow of data | 3 % | 1 % | 8 % | 3 % |
| calls (a function many places call, or a chain of calls) | 8 % | 17 % | 5 % | 11 % |
| the face of a changed signature | 2 % | 0 % | 3 % | 2 % |
| a rename | 1 % | 0 % | 0 % | 0 % |

View: (a) after the removals

| kind that holds the piece | black (92 changes) | hono (53 changes) | core (31 changes) | ALL (176 changes) |
| --- | --- | --- | --- | --- |
| a flow of data | 17 % | 9 % | 32 % | 18 % |
| calls (a function many places call, or a chain of calls) | 54 % | 64 % | 32 % | 53 % |
| mixed: no one kind or one place | 24 % | 9 % | 13 % | 18 % |
| a list read by a place | 2 % | 2 % | 0 % | 2 % |
| a name the change introduces | 2 % | 15 % | 23 % | 10 % |

One place whose removal splits the largest piece (base): black: 32 % of changes (test place 6, new definition 20, function or body 26, type 4); hono: 34 % of changes (function or body 11, test place 23, new definition 8, type 2); core: 43 % of changes (new definition 4, test place 18, function or body 6, type 3, list entry 1); ALL: 35 % of changes (test place 47, new definition 32, function or body 43, type 9, list entry 1).

### R6. The links, and what the four removals take away

| codebase | links a change (median) | places with no link (share) | call (body) | face | type | data | list | list-read | new name | rename | removed by (i) list | (ii) new name | (iii) face or shape | (iv) rename | stay: calls into bodies, data, list reads |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | 2 | 38 % | 14 % | 11 % | 16 % | 28 % | 0 % | 13 % | 17 % | 0 % | 12 | 494 | 799 | 10 | 55 % |
| hono | 1 | 36 % | 7 % | 1 % | 9 % | 10 % | 0 % | 4 % | 68 % | 0 % | 4 | 4885 | 385 | 4 | 21 % |
| core | 0 | 53 % | 14 % | 10 % | 8 % | 21 % | 1 % | 1 % | 45 % | 0 % | 6 | 379 | 164 | 2 | 36 % |
| ALL | 1 | 40 % | 9 % | 5 % | 11 % | 15 % | 0 % | 6 % | 53 % | 0 % | 22 | 5758 | 1348 | 16 | 31 % |

Links as a share of all base links in the row; "places with no link" is a rough bound (places that could have a link, against twice the links).

### R7. The longest chain of true dependence (places in a row, base)

| codebase | median | 90th | largest | changes with a ring (places that need each other) | median chain as a share of the places |
| --- | --- | --- | --- | --- | --- |
| black | 2 | 4 | 14 | 12 % | 0.33 |
| hono | 2 | 4.1 | 12 | 13 % | 0.25 |
| core | 1 | 3 | 7 | 19 % | 0.25 |
| ALL | 2 | 4 | 14 | 15 % | 0.25 |

### R8. What the indexer misses, measured by names in the text

| codebase | changes with a touched file the indexer had no record of | names found in text with no indexer link (a change, median) | changes where adding them moves the largest share by more than 5 points | by more than 20 points | median bound, base | with names added | changes where a non-code key is named in code |
| --- | --- | --- | --- | --- | --- | --- | --- |
| black | 11 % | 0 | 13 % | 5 % | 1.48 | 1.40 | 6 % |
| hono | 11 % | 0 | 7 % | 4 % | 2.00 | 1.89 | 4 % |
| core | 9 % | 0 | 8 % | 6 % | 2.77 | 2.51 | 1 % |
| ALL | 10 % | 0 | 10 % | 5 % | 2.00 | 1.90 | 4 % |

### R8b. How much of the base is visible, and how many places have no link at all

| codebase | places with no link at all (changes under 400 places) | changes with at least one link | changes whose touched code files were all in the index | median bound for those | median bound for the others | changes with a joint-change link (two or more earlier) | (one or more earlier) | changes with a non-code key among the places | non-code keys among all places |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | 55 % | 64 % | 89 % | 1.39 | 3.00 | 36 % | 49 % | 47 % | 32 % |
| hono | 58 % | 58 % | 89 % | 1.95 | 2.72 | 25 % | 43 % | 14 % | 28 % |
| core | 67 % | 48 % | 91 % | 2.91 | 1.65 | 14 % | 27 % | 32 % | 31 % |
| ALL | 59 % | 57 % | 90 % | 2.00 | 2.45 | 25 % | 40 % | 31 % | 30 % |

## Ten changes shown in full (R9)

Chosen by script from the changes with 4 to 30 places, three or more code places and ten or more lines added to code (so that deletions and settings clean-ups are not shown as the best cases), sorted by the bound of the base: examples 1 and 2 have the highest bound, 3 and 4 the lowest, 5 to 10 are spread between the 20th and the 90th percentile of that order. In each block: "links" read "reader → what it reads"; pieces are place numbers; "(a)" is after the removals. Example 5 was used to check the program against the code: it first showed no link from `createQueryDigest` to `cloneRawRequest`, which the source has; the fault (a function declared as a constant was read as data) was repaired and the whole count rerun, so every number here is from the repaired program. Example 3 was checked the same way after the repair: its three calls into `is_part_of_annotation` and the call of the new function are in the source.

#### Example 1. Black, ba88fc37, 2024-04-24: Simplify string tokenization regexes (#4331)

12 places in 1 files, 12 lines written. Links from the indexer and the names the change introduces: 0 (none). Largest piece in the base: 1 places, 8 % of the writing, so at most 12.00 times faster; it is held by: none. Longest chain of true dependence: 1. After the removals (a): largest piece 8 %, bound 12.00. With joint change (b): 8 %, bound 12.00. By file (c): 100 %, bound 1.00. Names in the text (cross-check): 8 %.

| # | kind | place | lines written |
| --- | --- | --- | --- |
| 0 | body | `src/blib2to3/pgen2/tokenize.py` Single | 1 |
| 1 | body | `src/blib2to3/pgen2/tokenize.py` Double | 1 |
| 2 | body | `src/blib2to3/pgen2/tokenize.py` Single3 | 1 |
| 3 | body | `src/blib2to3/pgen2/tokenize.py` Double3 | 1 |
| 4 | body | `src/blib2to3/pgen2/tokenize.py` SingleLbrace | 1 |
| 5 | body | `src/blib2to3/pgen2/tokenize.py` DoubleLbrace | 1 |
| 6 | body | `src/blib2to3/pgen2/tokenize.py` Single3Lbrace | 1 |
| 7 | body | `src/blib2to3/pgen2/tokenize.py` Double3Lbrace | 1 |
| 8 | body | `src/blib2to3/pgen2/tokenize.py` _string_middle_single | 1 |
| 9 | body | `src/blib2to3/pgen2/tokenize.py` _string_middle_double | 1 |
| 10 | body | `src/blib2to3/pgen2/tokenize.py` _fstring_middle_single | 1 |
| 11 | body | `src/blib2to3/pgen2/tokenize.py` _fstring_middle_double | 1 |

Links (reader → what it reads): none.
Pieces in the base (place numbers): {0} {1} {2} {3} {4} {5} {6} {7} {8} {9} {10} {11}.
Pieces after the removals (a):  and 12 single places.

#### Example 2. Hono, be1f7498, 2026-09-30: fix(build): keep internal types private in bundled d.ts and avoid a self-referencing JSX.IntrinsicElements (#5485)

10 places in 10 files, 10 lines written. Links from the indexer and the names the change introduces: 0 (none). Largest piece in the base: 1 places, 10 % of the writing, so at most 10.00 times faster; it is held by: none. Longest chain of true dependence: 1. After the removals (a): largest piece 10 %, bound 10.00. With joint change (b): 10 %, bound 10.00. By file (c): 10 %, bound 10.00. Names in the text (cross-check): 10 %.

| # | kind | place | lines written |
| --- | --- | --- | --- |
| 0 | body | `adapters/aws-lambda/vite.config.ts` <module> | 1 |
| 1 | body | `adapters/bun/vite.config.ts` <module> | 1 |
| 2 | body | `adapters/cloudflare-workers/vite.config.ts` <module> | 1 |
| 3 | body | `adapters/deno/vite.config.ts` <module> | 1 |
| 4 | body | `adapters/lambda-edge/vite.config.ts` <module> | 1 |
| 5 | body | `adapters/netlify/vite.config.ts` <module> | 1 |
| 6 | body | `adapters/service-worker/vite.config.ts` <module> | 1 |
| 7 | body | `adapters/vercel/vite.config.ts` <module> | 1 |
| 8 | shape | `src/jsx/base.ts` JSX.IntrinsicElements | 1 |
| 9 | body | `vite.config.ts` <module> | 1 |

Links (reader → what it reads): none.
Pieces in the base (place numbers): {0} {1} {2} {3} {4} {5} {6} {7} {8} {9}.
Pieces after the removals (a):  and 10 single places.

#### Example 3. Black, 2a45cecf, 2024-09-15: Fix crashes with comments in parentheses (#4453)

4 places in 3 files, 48 lines written. Links from the indexer and the names the change introduces: 4 (call 3, new-name 1). Largest piece in the base: 4 places, 100 % of the writing, so at most 1.00 times faster; it is held by: call. Longest chain of true dependence: 3. After the removals (a): largest piece 100 %, bound 1.00. With joint change (b): 100 %, bound 1.00. By file (c): 100 %, bound 1.00. Names in the text (cross-check): 100 %.

| # | kind | place | lines written |
| --- | --- | --- | --- |
| 0 | body | `src/black/linegen.py` bracket_split_build_line | 8 |
| 1 | new | `src/black/linegen.py` _ensure_trailing_comma | 38 |
| 2 | body | `src/black/nodes.py` is_part_of_annotation | 1 |
| 3 | body | `src/black/trans.py` StringMerger.do_match | 1 |

Links (reader → what it reads): 0→2 call; 3→2 call; 0→1 new-name; 1→2 call.
Pieces in the base (place numbers): {0,1,2,3}.
Pieces after the removals (a): {0,1,2,3}.

#### Example 4. Black, cb8cddd3, 2026-06-07: fix quadratic fmt: skip/off handling in normalize_fmt_off (#5169)

4 places in 1 files, 33 lines written. Links from the indexer and the names the change introduces: 4 (face 2, call 1, new-name 1). Largest piece in the base: 4 places, 100 % of the writing, so at most 1.00 times faster; it is held by: mixed. Longest chain of true dependence: 3. After the removals (a): largest piece 61 %, bound 1.65. With joint change (b): 100 %, bound 1.00. By file (c): 100 %, bound 1.00. Names in the text (cross-check): 100 %.

| # | kind | place | lines written |
| --- | --- | --- | --- |
| 0 | body | `src/black/comments.py` normalize_fmt_off | 8 |
| 1 | face | `src/black/comments.py` convert_one_fmt_off_pair | 6 |
| 2 | body | `src/black/comments.py` convert_one_fmt_off_pair | 12 |
| 3 | new | `src/black/comments.py` _is_attached | 7 |

Links (reader → what it reads): 0→1 face; 0→2 call; 2→1 face (own face); 2→3 new-name.
Joint-change links added in (b): 1–0, 2–0.
Names found in the text, no indexer link: 1→2 lex.
Pieces in the base (place numbers): {0,1,2,3}.
Pieces after the removals (a): {0,2} and 2 single places.

#### Example 5. Hono, 7a34a89a, 2026-11-16: refactor(request)!: derive body representations from the cached bytes (#5385)

30 places in 5 files, 207 lines written. Links from the indexer and the names the change introduces: 16 (call 3, new-name 13). Largest piece in the base: 7 places, 31 % of the writing, so at most 3.23 times faster; it is held by: new-name. Longest chain of true dependence: 3. After the removals (a): largest piece 14 %, bound 7.14. With joint change (b): 31 %, bound 3.23. By file (c): 92 %, bound 1.08. Names in the text (cross-check): 31 %.

| # | kind | place | lines written |
| --- | --- | --- | --- |
| 0 | new (test) | `runtime-tests/bun/index.test.tsx` suite formData() | 2 |
| 1 | new (test) | `runtime-tests/bun/index.test.tsx` suite formData() > app | 3 |
| 2 | new (test) | `runtime-tests/bun/index.test.tsx` suite formData() > test Should parse a FormData body passed to app.request() | 7 |
| 3 | delete (test) | `src/middleware/cache/index.test.ts` suite Cache Skipping Logic > test Should bypass QUERY caching after the body was read dire | 0 |
| 4 | new (test) | `src/middleware/cache/index.test.ts` suite Cache Skipping Logic > test Should cache QUERY after the body was read directly as F | 3 |
| 5 | body | `src/middleware/cache/index.ts` createQueryDigest | 0 |
| 6 | delete (test) | `src/request.test.ts` suite cloneRawRequest > test drops stale content length when cloning consumed multipart r | 0 |
| 7 | delete (test) | `src/request.test.ts` suite cloneRawRequest > test clones request when external code populated bodyCache.json | 0 |
| 8 | new (test) | `src/request.test.ts` suite Body methods with caching > test req.formData() returns an externally cached value w | 13 |
| 9 | new (test) | `src/request.test.ts` suite Body methods with caching > suite formData() after another representation has been c | 12 |
| 10 | new (test) | `src/request.test.ts` suite cloneRawRequest > test keeps the original bytes and headers when cloning consumed m | 6 |
| 11 | new (test) | `src/request.test.ts` suite cloneRawRequest > test throws when external code populated bodyCache without the by | 4 |
| 12 | new (test) | `src/request.test.ts` suite cloneRawRequest > test bodyCache has no json slot | 3 |
| 13 | new (test) | `src/request.test.ts` suite Body cache built from text | 3 |
| 14 | new (test) | `src/request.test.ts` suite Body cache built from text > encoder | 1 |
| 15 | new (test) | `src/request.test.ts` suite Body cache built from text > createRequest | 13 |
| 16 | new (test) | `src/request.test.ts` suite Body cache built from text > invalidUtf8Json | 5 |
| 17 | new (test) | `src/request.test.ts` suite Body cache built from text > test cloneRawRequest() after json() drops a stale Conte | 9 |
| 18 | new (test) | `src/request.test.ts` suite Body cache built from text > test cloneRawRequest() after json() and arrayBuffer() d | 8 |
| 19 | new (test) | `src/request.test.ts` suite Body cache built from text > test cloneRawRequest() after json() keeps a matching Co | 12 |
| 20 | new (test) | `src/request.test.ts` suite Body cache built from text > test json() returns independent objects when the body i | 16 |
| 21 | new (test) | `src/request.test.ts` suite Body cache built from text > binary | 1 |
| 22 | new (test) | `src/request.test.ts` suite Body cache built from text > test arrayBuffer() after text() keeps the original byte | 14 |
| 23 | new (test) | `src/request.test.ts` suite Body cache built from text > test formData() after text() keeps the bytes of a multi | 8 |
| 24 | new (test) | `src/request.test.ts` suite Body cache built from text > test text() is the source for %s | 17 |
| 25 | new (test) | `src/request.test.ts` suite Body cache built from text > test arrayBuffer() after text() returns the UTF-8 bytes | 7 |
| 26 | shape | `src/request.ts` BodyCache | 1 |
| 27 | body | `src/request.ts` HonoRequest.#cachedBody | 29 |
| 28 | body | `src/request.ts` cloneRawRequest | 4 |
| 29 | new | `src/request.ts` utf8TextRegex | 2 |

Links (reader → what it reads): 5→28 call; 6→28 call; 7→28 call; 2→1 new-name; 4→1 new-name; 15→14 new-name; 16→14 new-name; 17→15 new-name; 18→15 new-name; 19→15 new-name; 20→15 new-name; 17→16 new-name; 18→16 new-name; 22→21 new-name; 23→21 new-name; 27→29 new-name.
Pieces in the base (place numbers): {14,15,16,17,18,19,20} {5,6,7,28} {1,2,4} {21,22,23} {27,29} {0} {3} {8} {9} {10} {11} {12} {13} {24} {25} {26}.
Pieces after the removals (a): {5,6,7,28} and 26 single places.

#### Example 6. Black, 148efe40, 2026-03-01: Warn when target version exceeds runtime Python version (#4983)

8 places in 2 files, 76 lines written. Links from the indexer and the names the change introduces: 3 (new-name 2, call 1). Largest piece in the base: 4 places, 50 % of the writing, so at most 2.00 times faster; it is held by: new-name. Longest chain of true dependence: 3. After the removals (a): largest piece 32 %, bound 3.17. With joint change (b): 50 %, bound 2.00. By file (c): 100 %, bound 1.00. Names in the text (cross-check): 50 %.

| # | kind | place | lines written |
| --- | --- | --- | --- |
| 0 | body | `src/black/__init__.py` main | 7 |
| 1 | body | `src/black/__init__.py` check_stability_and_equivalence | 9 |
| 2 | new | `src/black/__init__.py` _target_versions_exceed_runtime | 7 |
| 3 | new | `src/black/__init__.py` _version_mismatch_message | 10 |
| 4 | new (test) | `tests/test_black.py` TestASTSafety.test_target_version_exceeds_runtime_warning | 10 |
| 5 | new (test) | `tests/test_black.py` TestASTSafety.test_target_version_exceeds_runtime_no_warning_with_fast | 10 |
| 6 | new (test) | `tests/test_black.py` TestASTSafety.test_target_version_at_runtime_no_warning | 8 |
| 7 | new (test) | `tests/test_black.py` TestASTSafety.test_target_version_exceeds_runtime_clear_error_message | 15 |

Links (reader → what it reads): 0→2 new-name; 1→2 new-name; 7→1 call.
Names found in the text, no indexer link: 4→0 lexm; 5→0 lexm; 6→0 lexm.
Pieces in the base (place numbers): {0,1,2,7} {3} {4} {5} {6}.
Pieces after the removals (a): {1,7} and 6 single places.

#### Example 7. Black, 917ef58f, 2026-10-26: Simplify how we preserve skipped code and comments (#5617)

15 places in 5 files, 55 lines written. Links from the indexer and the names the change introduces: 26 (type 10, call 6, face 3, data 7). Largest piece in the base: 10 places, 67 % of the writing, so at most 1.49 times faster; it is held by: mixed. Longest chain of true dependence: 4. After the removals (a): largest piece 64 %, bound 1.57. With joint change (b): 75 %, bound 1.34. By file (c): 75 %, bound 1.34. Names in the text (cross-check): 67 %.

| # | kind | place | lines written |
| --- | --- | --- | --- |
| 0 | shape | `src/black/comments.py` ProtoComment | 2 |
| 1 | face | `src/black/comments.py` generate_comments | 1 |
| 2 | body | `src/black/comments.py` generate_comments | 17 |
| 3 | body | `src/black/comments.py` list_comments | 5 |
| 4 | body | `src/black/comments.py` _handle_regular_fmt_block | 2 |
| 5 | body | `src/black/linegen.py` LineGenerator.visit_default | 1 |
| 6 | body | `src/black/ranges.py` convert_unchanged_lines | 1 |
| 7 | face | `src/black/ranges.py` _TopLevelStatementsVisitor.__init__ | 1 |
| 8 | face | `src/black/ranges.py` _convert_unchanged_line_by_line | 1 |
| 9 | face | `src/black/ranges.py` _convert_node_to_standalone_comment | 1 |
| 10 | face | `src/black/ranges.py` _convert_nodes_to_standalone_comment | 1 |
| 11 | shape | `src/blib2to3/pytree.py` Leaf | 5 |
| 12 | face | `src/blib2to3/pytree.py` Leaf.__init__ | 1 |
| 13 | body | `src/blib2to3/pytree.py` Leaf.clone | 2 |
| 14 | new (test) | `tests/test_black.py` BlackTestCase.test_line_ranges_fmt_off_prefix_comment_indentation_is_stable | 14 |

Links (reader → what it reads): 1→11 type; 2→3 call; 2→11 type; 2→12 call; 3→0 type; 4→11 type; 4→12 call; 5→11 type; 5→1 face; 5→2 call; 6→7 call; 6→8 face; 10→11 type; 12→11 type; 13→11 type; 13→12 call; 2→0 type; 4→0 type; 0→3 data; 2→3 data; 4→3 data; 4→13 data; 4→5 data; 11→5 data; 13→5 data; 2→1 face (own face).
Joint-change links added in (b): 9–10, 11–12, 11–13, 12–13, 0–1, 0–2, 0–3, 0–5, 1–3, 2–3, 1–5, 2–5, 3–5, 9–8, 10–8.
Names found in the text, no indexer link: 1→2 lex.
Pieces in the base (place numbers): {0,1,2,3,4,5,10,11,12,13} {6,7,8} {9} {14}.
Pieces after the removals (a): {0,2,3,4,5,11,12,13} {6,7} and 5 single places.

#### Example 8. Hono, d07b2c12, 2026-12-03: fix(router)!: reject an optional parameter right after a wildcard (#5558)

8 places in 9 files, 92 lines written. Links from the indexer and the names the change introduces: 3 (call 1, new-name 2). Largest piece in the base: 4 places, 82 % of the writing, so at most 1.23 times faster; it is held by: new-name. Longest chain of true dependence: 2. After the removals (a): largest piece 39 %, bound 2.56. With joint change (b): 82 %, bound 1.23. By file (c): 85 %, bound 1.18. Names in the text (cross-check): 82 %.

| # | kind | place | lines written |
| --- | --- | --- | --- |
| 0 | body (test) | `src/router/common.case.test.ts` runTest | 8 |
| 1 | body | `src/router/pattern-router/router.ts` PatternRouter.add | 6 |
| 2 | new (test) | `src/router/utils.test.ts` <module> | 0 |
| 3 | new (test) | `src/router/utils.test.ts` suite checkOptionalParameter > test Should throw an error for an optional parameter right  | 16 |
| 4 | new | `src/router/utils.ts` checkOptionalParameter | 36 |
| 5 | rename (test) | `src/utils/url.test.ts` suite url > suite checkOptionalParameter | 2 |
| 6 | rename (test) | `src/utils/url.test.ts` suite url > suite checkOptionalParameter > test checkOptionalParameter | 22 |
| 7 | delete | `src/utils/url.ts` checkOptionalParameter | 0 |

Links (reader → what it reads): 6→7 call; 3→4 new-name; 6→4 new-name.
Joint-change links added in (b): 0–1, 6–7.
Pieces in the base (place numbers): {3,4,6,7} {0} {1} {2} {5}.
Pieces after the removals (a): {6,7} and 6 single places.

#### Example 9. Black, 59b9d858, 2024-01-24: Create the 2024 stable style (#4106)

29 places in 5 files, 65 lines written. Links from the indexer and the names the change introduces: 89 (type 23, face 3, call 13, data 48, list-read 2). Largest piece in the base: 27 places, 97 % of the writing, so at most 1.03 times faster; it is held by: mixed. Longest chain of true dependence: 4. After the removals (a): largest piece 46 %, bound 2.17. With joint change (b): 97 %, bound 1.03. By file (c): 100 %, bound 1.00. Names in the text (cross-check): 97 %.

| # | kind | place | lines written |
| --- | --- | --- | --- |
| 0 | body | `src/black/comments.py` _contains_fmt_skip_comment | 13 |
| 1 | body | `src/black/linegen.py` LineGenerator.line | 2 |
| 2 | body | `src/black/linegen.py` LineGenerator.visit_test | 12 |
| 3 | body | `src/black/linegen.py` LineGenerator.visit_suite | 1 |
| 4 | body | `src/black/linegen.py` LineGenerator.visit_simple_stmt | 2 |
| 5 | body | `src/black/linegen.py` LineGenerator.visit_async_stmt | 1 |
| 6 | body | `src/black/linegen.py` LineGenerator.visit_tname | 3 |
| 7 | body | `src/black/linegen.py` LineGenerator.__post_init__ | 1 |
| 8 | body | `src/black/linegen.py` transform_line | 1 |
| 9 | body | `src/black/linegen.py` should_split_funcdef_with_rhs | 0 |
| 10 | body | `src/black/linegen.py` _maybe_split_omitting_optional_parens | 1 |
| 11 | body | `src/black/linegen.py` delimiter_split | 1 |
| 12 | body | `src/black/linegen.py` normalize_invisible_parens | 1 |
| 13 | body | `src/black/linegen.py` _maybe_wrap_cms_in_parens | 0 |
| 14 | body | `src/black/lines.py` Line._is_triple_quoted_string | 1 |
| 15 | body | `src/black/lines.py` Line.is_complex_subscript | 1 |
| 16 | body | `src/black/lines.py` EmptyLineTracker.maybe_empty_lines | 2 |
| 17 | body | `src/black/lines.py` EmptyLineTracker._maybe_empty_lines | 4 |
| 18 | body | `src/black/lines.py` EmptyLineTracker._maybe_empty_lines_for_class_or_def | 3 |
| 19 | body | `src/black/lines.py` is_line_short_enough | 3 |
| 20 | body | `src/black/lines.py` can_omit_invisible_parens | 1 |
| 21 | shape | `src/black/mode.py` Preview | 2 |
| 22 | shape | `src/black/nodes.py` TEST_DESCENDANTS | 0 |
| 23 | shape | `src/black/nodes.py` ASSIGNMENTS | 0 |
| 24 | body | `src/black/nodes.py` whitespace | 1 |
| 25 | face | `src/black/nodes.py` is_stub_suite | 1 |
| 26 | body | `src/black/nodes.py` is_stub_suite | 1 |
| 27 | new | `src/black/nodes.py` TEST_DESCENDANTS[syms.namedexpr_test] | 1 |
| 28 | new | `src/black/nodes.py` ASSIGNMENTS[":"] | 1 |

Links (reader → what it reads): 0→21 type; 1→21 type; 2→21 type; 3→21 type; 3→25 face; 3→26 call; 4→21 type; 4→1 call; 4→25 face; 4→26 call; 5→1 call; 5→21 type; 6→21 type; 7→21 type; 7→5 call; 8→21 type; 8→19 call; 8→9 call; 8→11 call; 9→21 type; 10→20 call; 10→21 type; 10→19 call; 11→21 type; 12→13 call; 12→21 type; 13→21 type; 14→21 type; 15→21 type; 16→21 type; 16→17 call; 17→21 type; 17→18 call; 18→21 type; 19→21 type; 20→21 type; 24→21 type; 26→21 type; 9→1 data; 11→1 data; 16→1 data; 17→1 data; 18→1 data; 1→9 data; 11→9 data; 16→9 data; 17→9 data; 18→9 data; 1→11 data; 9→11 data; 16→11 data; 17→11 data; 18→11 data; 7→1 data; 10→1 data; 14→1 data; 15→1 data; 20→1 data; 1→7 data; 9→7 data; 10→7 data; 11→7 data; 14→7 data; 15→7 data; 16→7 data; 17→7 data; 18→7 data; 20→7 data; 7→9 data; 10→9 data; 14→9 data; 15→9 data; 20→9 data; 7→11 data; 10→11 data; 14→11 data; 15→11 data; 20→11 data; 7→23 list-read; 8→11 data; 15→22 list-read; 18→16 data; 17→16 data; 16→18 data; 23→22 data; 24→22 data; 22→23 data; 24→23 data; 26→25 face (own face).
Joint-change links added in (b): 4–25, 4–26, 17–16, 16–21, 17–21, 4–3, 19–21, 10–20, 12–21, 8–21, 7–21, 18–21, 17–18, 10–21, 7–12, 12–24.
Names found in the text, no indexer link: 8→1 lex; 19→1 lex; 25→26 lex.
Pieces in the base (place numbers): {0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26} {27} {28}.
Pieces after the removals (a): {1,3,4,5,7,8,9,10,11,14,15,16,17,18,19,20,22,23,24,26} {12,13} and 7 single places.

#### Example 10. Hono, c968177d, 2026-05-25: feat(compress): add contentTypeFilter option and `COMPRESSIBLE_CONTENT_TYPE_REGEX` re-export (#4961)

13 places in 2 files, 50 lines written. Links from the indexer and the names the change introduces: 23 (call 1, type 1, new-name 21). Largest piece in the base: 13 places, 100 % of the writing, so at most 1.00 times faster; it is held by: new-name. Longest chain of true dependence: 5. After the removals (a): largest piece 24 %, bound 4.17. With joint change (b): 100 %, bound 1.00. By file (c): 100 %, bound 1.00. Names in the text (cross-check): 100 %.

| # | kind | place | lines written |
| --- | --- | --- | --- |
| 0 | new (test) | `src/middleware/compress/index.test.ts` suite Compress Middleware > suite contentTypeFilter | 1 |
| 1 | new (test) | `src/middleware/compress/index.test.ts` suite Compress Middleware > suite contentTypeFilter > suite RegExp | 5 |
| 2 | new (test) | `src/middleware/compress/index.test.ts` suite Compress Middleware > suite contentTypeFilter > suite RegExp > app | 1 |
| 3 | new (test) | `src/middleware/compress/index.test.ts` suite Compress Middleware > suite contentTypeFilter > suite RegExp > test should compress  | 6 |
| 4 | new (test) | `src/middleware/compress/index.test.ts` suite Compress Middleware > suite contentTypeFilter > suite RegExp > test should not compr | 6 |
| 5 | new (test) | `src/middleware/compress/index.test.ts` suite Compress Middleware > suite contentTypeFilter > suite function | 4 |
| 6 | new (test) | `src/middleware/compress/index.test.ts` suite Compress Middleware > suite contentTypeFilter > suite function > app | 1 |
| 7 | new (test) | `src/middleware/compress/index.test.ts` suite Compress Middleware > suite contentTypeFilter > suite function > test should compres | 6 |
| 8 | new (test) | `src/middleware/compress/index.test.ts` suite Compress Middleware > suite contentTypeFilter > suite function > test should not com | 6 |
| 9 | shape | `src/middleware/compress/index.ts` CompressionOptions | 1 |
| 10 | body | `src/middleware/compress/index.ts` compress | 11 |
| 11 | delete | `src/middleware/compress/index.ts` shouldCompress | 0 |
| 12 | new | `src/middleware/compress/index.ts` ContentTypeFilter | 1 |

Links (reader → what it reads): 10→11 call; 10→9 type; 1→0 new-name; 5→0 new-name; 9→0 new-name; 10→0 new-name; 12→1 new-name; 1→2 new-name; 3→2 new-name; 4→2 new-name; 5→2 new-name; 6→2 new-name; 7→2 new-name; 8→2 new-name; 10→5 new-name; 1→6 new-name; 2→6 new-name; 3→6 new-name; 4→6 new-name; 5→6 new-name; 7→6 new-name; 8→6 new-name; 9→12 new-name.
Joint-change links added in (b): 9–10.
Pieces in the base (place numbers): {0,1,2,3,4,5,6,7,8,9,10,11,12}.
Pieces after the removals (a): {10,11} and 11 single places.

## What the indexer cannot see, and how much that is

- **Links made at run time.** A test checks code it never names (a request sent through the application, a fixture). No static indexer links them. In the all-place count tests are separate places and are *more* independent than they are (34 % of places are in test files); the code-only count leaves them out for that reason. How much of this there is cannot be measured by an indexer; the all-place bound is therefore an upper estimate for the tests.
- **Names built from strings, dynamic dispatch, configuration read by code.** Not linked. Measured only by a text check: a key of a non-code file named as an identifier or a string in a touched code place occurs in 4 % of changes [m] (R8). That check finds names, not reads.
- **Links the change itself creates between two old places** (A newly calls B). The indexer saw the earlier state, in which the call is not there. Found only by the text check below, and only where a name is carried by one definition in the project.
- **Types from outside libraries and Python environments.** No package was installed (that is a download the owner did not bound), so a value whose type comes from a library is unresolved in TypeScript, and Python ran with an empty environment (Pyright reads annotations and inference in the project only). Links that run through such a value are missed. Not separately measured; it is in the gap the text check shows.
- **Files outside the index.** In 10 % of changes a touched code file was not in the index at all (test or build files that the project's configuration does not include); those changes have no indexer links in that file [m] (R8b). For the other 90 % the median bound is 2.00, for the 10 % it is 2.45: not a bias in one direction.
- **How much, by the text check** [m]: a name found in the text of one touched place that names one (floor) or a few (ceiling, 2 to 10 definitions) definitions of another, with no indexer link. Median per change: 0 links. It moves the largest share by more than 5 points in 10 % of changes and by more than 20 points in 5 %; the median bound goes from 2.00 to 1.90 (floor) and 1.85 (ceiling), and the share of changes at 4 times or more from 23 % to 21 % (R2). This bounds the indexer's misses only for names that appear as names; it is a floor on what is missing, not a measure of the run-time and string cases above.
- **Names introduced by the change are linked by name alone**, so a local variable of the same name in two places makes a link that is not there. That kind of link holds 51 % of the pieces in the base and is removed by removal (ii); the base is therefore pessimistic for splitting where it matters most, and view (a) is the fairer of the two for those links.

## What was not measured

- The design's own cut program, its head, its template, the order of units and the width of anything: this is a simple cut of past changes, with the changes as the answer key for which places they touched. Finding the places for a job that has not been done was not tested.
- No model wrote anything, so whether a piece can be written right in one request, and the speed or the tokens of any width, are not in this count. 1/h is a ceiling by the design's formula.
- Only three codebases, two languages, one licence, squash-merging teams, the newest 300 qualifying changes of each (Black's reach back to December 2023, the others to early 2026). Other languages (Rust, Go, Java), other sizes, other practices of change are not in it. A "change" here is a commit, mostly a pull request; a coding job may be smaller or larger.
- Lines written are the added lines of a place, at least 1 for each place, so a deleted place counts 1. Deletion-only changes and settings clean-ups therefore show many tiny independent pieces; R2d leaves them out by asking for ten or more lines added to code.
- A place cannot be smaller than a whole body: a change that rewrites one large function cannot go below the share that function holds. The bound by places (R2, second table) is given beside the bound by lines.
- Joint change uses the identity file plus definition name; a moved or renamed definition loses its history; a threshold of two earlier changes is one choice (one is shown beside it).
- Imports are not places. A change that adds or removes imports in many files is counted by its other places.
- Python class attributes assigned through `self` are linked where the indexer resolves them; calls on an untyped argument are not.
- Compared with nothing: no other indexer, no other cut, and no repeat on other samples of history. The scripts keep the one-line-per-change files so a variant can be rerun in about a minute (analysis) or half an hour (indexing).

## Where everything is

In `C:\Users\User\Documents\projects\kit-sandbox`: `scripts/` (`lib/places.mjs`, `lib/git.mjs`, `lib/scip.mjs`, `lib/graph.mjs`, `history.mjs`, `select.mjs`, `index-states.mjs`, `analyse.mjs`, `report.mjs`, `examples.mjs`, `facts.mjs`), `runs/<codebase>/history.jsonl` (every commit read, one line each), `selected.json`, `results.jsonl` (one line per counted change, with every view), `detail.jsonl` (places and links of each change), `occ/` (what the indexer returned for the touched files), `runs/logs/` (the run logs), `runs/report.md` (the tables below as generated). Up to 11 indexers ran at a time on this PC; indexing 900 states took about 32 minutes, the analysis about a minute for all. The codebases are in `C:\Users\User\Documents\projects\kit-sandbox-codebases\` with local working copies in `_wt` (not downloads). Nothing outside these two folders was installed; the Python 3.13 that `uv` already held was not used.

DONE
