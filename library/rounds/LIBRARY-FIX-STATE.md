# Library fix: who does what (coordinator e3838c4f, 2026-12-04)

The owner's words, in full, which outrank this file: "measurement shows the lookup library encompasses only 10 percent
of the work we've done, investigate and fix the library, have a helper session help you out", then: "And listen, the
whole job, the helper session's job should be to properly investigate and find out the issue, structural architecture,
or any of kind. Then another helper session will be provided those issues, and that will help it, like separate tasks
for each session. Okay,"

The issues: `library/AUDIT-2026-12-04.md` (L01 to L13), written by the investigating session 00e5d8b2.

## Cap

60 M tokens for the library work (the owner, 2026-12-04; `research-tree/build/LIBRARY-COVERAGE-STATE.md` line 44).
The investigation spent 17.82 M, leaving 42 M for the fixes. Meter at 09:46 UTC: week 20 %, five hours 37 %.

## Done here

- L10, the commit: the eight untracked journal files are committed (5c1ddc15, 125 records).

## Sessions and the files each owns (no file has two owners at once)

Wave 1, side by side, all in the shared checkout on `bilal/build`:

| Session | Issues | Owns | Model | Limit |
|---|---|---|---|---|
| A | L07, plus the tool parts of L08 (length warning), L09 (replacement warning) and L10 (stage what it appends) | `tools/journal-rules.mjs`, `tools/journal.mjs`, `tools/check-commit.mjs` and their tests | Opus | 6 M |
| B | L03 (without the `journal.mjs` call), L04, plus the start-hook lines of L02 and L10 | `tools/board.mjs` (new), `library/INDEX.md`, `library/INDEX-draft.md`, `.claude/hooks/library-start.mjs` and its tests | Sonnet | 4 M |
| C | L05, L06 | `library/lookup.sh`, a catalogue builder in `tools/` (new) | Sonnet | 4 M |
| D | L02 (without the start-hook line) | `tools/git-hooks/commit-msg` (new), a check script in `tools/` (new), `harness-kit/ORCHESTRATION.md`, `tools/library-coverage.mjs` (share its rule; output unchanged) | Opus | 5 M |
| E | L01 | new journal files only, through `node tools/journal.mjs`; `docs/program/library-coverage-2026-12-04/records/` | Opus coordinating Sonnet readers | 16 M |

Wave 2, after A and B hand back:

| F | L03's call from `journal.mjs` to `board.mjs`; L08 and L09 records (the 27 and the 21) | `tools/journal.mjs`, new journal records | Opus | 4 M |

Wave 3, after all others:

| G | L12, L13, every session's README notes, the measure after | `library/README.md`, `library/GLOSSARY.md`, `tools/library-coverage.mjs`, `library/tests/`, the owner's page | Sonnet | 3 M |

L11 (the library on `main`) needs the owner's word: it goes in his report, not to a session.

## Rules for every session

- `library/README.md` belongs to G alone. Every other session writes the README changes its fix needs as a section
  "README notes" in its hand-back file; G applies them.
- Hand back through `research-tree/build/library-fix/<letter>.md`, its last line "done" (or "stopped: <why>").
- Commit only your own files, by explicit paths; never push; never reset.
- Ids keep the shape `<prefix>-<digits>`; A writes the new numbering in its hand-back; C's id pattern accepts four or
  more digits.

## Progress

- 09:47 L10 commit done. Wave 1 starting.
- 09:55 Wave 1 started: A local_5a4283ae (lib-fix-a), B local_bbc4893b (lib-fix-b), C local_046f0d4b (lib-fix-c),
  D local_edaf49ee (lib-fix-d), E local_1b5ce75f (lib-fix-e). Next: F once A.md and B.md end "done"; G after all.
- 2026-12-04 wave 1 all handed back "done": A bf752e5e (numbering, warnings, staging), B 774d4c2e fb50e5c4 (board.mjs,
  board within cap; new start hook staged in research-tree/build/library-fix/B-hook/, NOT installed: the app refused
  edits to .claude/hooks; two Copy-Item lines in B.md install it, the owner's to run), C de48c914 (ranked lookup,
  catalogue), D b47b09a5 (record-or-reason commit check), E 23d51954 (320 records, all 131 documents named).
- Tokens counted from transcripts per message id (subagents included): audit 18.65 M, A 5.28, B 15.22 (limit 4),
  C 4.75, D 5.10, E 26.14 (limit 16): 75.15 M against the 60 M cap, coordinator not counted. Cap passed: F and G held
  until the owner raises it (asked: 85 M, that is F 4 M + G 4 M + coordination).
- Cap raised to 85 M by the owner (2026-12-04, his words: "yes, raise it to 85 M", answering "cap: may the library
  work's budget rise from 60 M to 85 M tokens so the last two fixes can run?"). F (limit 4 M) and G (limit 4 M) start
  side by side; G takes its after-measure only once F.md ends "done".
- Meter before F and G: week 22 %, five hours 56 %. F local_e6eb218f (lib-fix-f), G local_c551fca2 (lib-fix-g) started.
- NEXT, the owner's words (2026-12-04): "after the fixes are done have a fable max auditor audit the library". Once F.md
  and G.md end "done": start one session, kind analyse, model Fable, effort max, to audit the library as the fixes leave
  it (fresh eyes: brief it with the code and `library/AUDIT-2026-12-04.md`'s method, not with the sessions' conclusions).
  Its token limit needs a cap from the owner: the 85 M cap has about 2 M left after F and G.
- Coordinator e3838c4f is at its window line; the next coordinator resumes from this section.
- Cap raised to 95 M by the owner (2026-12-04, his words: "yes, raise it to 95 M", answering "cap: may the budget rise
  from 85 M to 95 M tokens for the Fable audit?"). The Fable audit's limit: 10 M, a hard stop.
- F and G handed back done. Meter before the audit: week 23 %, Fable week 36 %, five hours 63 %. Fable audit started:
  local_215b0f7d (lib-audit-fable); its first turn came up on Opus xhigh (the app would not apply a model above the
  starter's), so it was stopped within a minute, switched to Fable and max, and restarted. It writes
  library/AUDIT-2-2026-12-04.md and an owner page; investigate only.
- Fable audit handed back (edeb4531, about 8 M by its own estimate, not counted): library/AUDIT-2-2026-12-04.md, 14
  issues, nothing committed; owner page https://claude.ai/artifact/JFyf1WWDfNgEMLvmRmaTsu. G's "225 of 228" counted only
  documents with certain file-name words: all work documents since 2026-11-18 are 323 of 1,125 named (about 3 in 10);
  about 1 in 7 of their figures held. Two tasks need the top session: the owner's missing rulings, and installing the
  start hook. A fix round of the 14 waits for the owner's word and a cap.
- Counted from the transcripts (count-tokens below): F 10.59 M (limit 4), G 9.83 M (limit 4), Fable audit 5.71 M
  (limit 10). The library work so far: 101.3 M against the 95 M cap; F and G passed their limits by about 2.5 times.
- The owner's yes to round 2 (2026-12-04, his words: "yes, go ahead", answering "approve: should a fresh coordinator
  give the 14 issues to separate fixing sessions, one each, after first proposing a budget to you?"). After the
  compaction this session's window stands at 153 K of 400 K, and a child coordinator cannot start sessions on turns
  begun by notices, so this session coordinates round 2 itself.

## Round 2: the issues of `library/AUDIT-2-2026-12-04.md` (M01 to M14)

One session per issue, except where two issues share their main file: then one session does them in turn, as the
audit itself says for M04 with M07 and for M06 then M11 (one session at a time on each file). Limits are computed from
round 1's counted costs: code sessions A, B, C, D, F, G cost 4.75 to 15.22 M, median 7.6 M; the backfill E cost
26.14 M for 131 documents of 2.33 MB, about 11 M per MB read in full.

Every session counts itself: `node research-tree/build/library-fix/count-tokens.mjs <its name>` after each step; at
90 % of its limit it writes its hand-back and stops. Round 1's limits were passed because sessions estimated.

Fixed for all briefs: a task is closed by a later record's field `closes` (a list of ids), the issue tracker's form;
reader-written records are those whose prefix matches `x<digits>`, `lc<digits>`, `lb<digits>` or `ld<digits>`, kept as
one list in `library/reader-prefixes.txt` (one pattern a line); R2 writes with prefixes `lb1` to `lb9`, R7 with `ld1` to
`ld9` (not `lc10` and up: the journal tool matches `lc1` inside `lc10.jsonl` until R3 repairs it); `library/working-folders.txt`
lists folders of working material, one path a line from the repository root, `#` for comments, a missing file meaning
none. Hand-backs go to `research-tree/build/library-fix/round2/<name>.md`, last line "done" or "stopped: <why>".

| Name | Issues | Owns | Model | Limit | Wave |
|---|---|---|---|---|---|
| R1 record check | M02 (the rule by place and role), M03, M14 (substring test) | `tools/check-record.mjs`, its test, `tools/record-gaps.mjs` (new), the landing step's call | Opus | 8 M | 1 |
| R2 breadth backfill | M02 (sort the 897, write their records) | `library/working-folders.txt`, journal files `lb1` to `lb9`; Haiku extracts unit hand-backs into a fixed form, Sonnet reads the rest | Opus, helpers | 30 M | 1 |
| R3 journal tool | M06 (the `closes` field, the pass over the 93), M11, M14 (line 114), M13 (commit check under 1 s) | `tools/journal-rules.mjs`, `tools/journal.mjs`, `tools/check-commit.mjs`, `tools/journal.test.mjs` | Opus | 14 M | 1 |
| R4 lookup | M08, M10 (the list and lookup's mark), M06 (lookup marks a closed task) | `library/lookup.sh`, `library/tests/`, `library/reader-prefixes.txt` | Sonnet | 8 M | 1 |
| R5 standing instructions | M09; drafts of M11's four replacements and M14's eight malformed records | a staging file under `round2/`; the top session appends | Sonnet | 5 M | 1 |
| R6 board | M04, M07, M12, M10 (board part), M05 (the staged hook's warning and NEXT) | `tools/board.mjs`, its test, `library/INDEX.md`, `library/JOURNAL-FILES.md`, `.gitignore`, `tools/journal.mjs` lines for generated files, `research-tree/build/library-fix/B-hook/` | Sonnet | 10 M | 2 (after R3, R4) |
| R7 depth | M01, M10 (the measures' part) | `tools/library-coverage.mjs`, `tools/footprint-check.mjs`, journal files `ld1` to `ld9` | Opus, helpers | 20 M | 2 (after R1, R2) |
| R8 measure and blind test | M13 (the rest) | the measure's fixed run, `library/tests/` (after R4) | Sonnet | 8 M | 3 |
| R9 guide | M14 (the rest), every hand-back's README notes | `library/README.md`, `library/GLOSSARY.md` | Sonnet | 5 M | 3 (last) |

The top session: appends R5's drafts after reading them; installs the start hook once R6 is done (M05); README rule 3
stands as it was before round 1 (rulings and adjudications are the top session's; a child drafts them), which R9
restores. Total: 108 M for the sessions and about 6 M for coordination, asked as 115 M.

- Cap for round 2: 115 M (the owner, 2026-12-04, answering "Yes, 115 M" to "cap: ... May round 2 spend up to 115 M
  tokens, about 2 % of the week? It would start after the five-hour window resets in about 40 minutes."). Meter when
  asked: five hours 88 % (resets 13:50 UTC), week 26 %, Fable week 39 %. Wave 1 starts after the reset.
- 13:17 UTC, meter: five hours 90 %, week 26 %, Fable week 39 %. Wave 1 started, each session first waiting in the
  background until 13:52 UTC: R1 local_cda36216 (lib2-r1), R2 local_2fa97de3 (lib2-r2), R3 local_6315dba1 (lib2-r3),
  R4 local_67d25e45 (lib2-r4), R5 local_8136cafe (lib2-r5). Shared brief: `research-tree/build/library-fix/round2/BRIEF-COMMON.md`.
  Next: R6 once R3 and R4 hand back; R7 once R1 and R2 hand back; R8 and R9 last; the top session appends R5's drafts.
- Wave 1 handed back, counted (marker "Your name: lib2-rN."): R1 7.98 M (limit 8) done; R2 25.38 M (limit 30)
  stopped with 110 result documents unread (1,432 KB, about 8.4 M), 569 records, 511 of the 898 named (was 101); R3
  12.10 M (limit 14) done, 8 of 93 open tasks closed, 76 not known; R4 6.09 M (limit 8) done; R5 5.94 M (limit 5) done,
  29 drafts. Wave 1: 57.49 M against 65 M of limits. The top session fixed `.claude/hooks/journal-watch.test.mjs`
  (handles, R3's note; 12 of 12 pass).
- Wave 2, meter 14:25 UTC: five hours 23 %, week 29 %. R6 takes R3's note on the P0 commit-check test and R1's note on
  the kit-unit landers. R7's limit rises from 20 to 22 M to take R2's 110 unread documents first; the round's sum stays
  inside 115 M (57.5 + 10 + 22 + 8 + 5 + coordination).
- Wave 2 started: R6 local_7ed92397 (lib2-r6), R7 local_66bf13ef (lib2-r7). The top session appended R5's 29 drafts
  (rulings r58-0090 to r58-0099 and r58-1000 to r58-1004, the plateau and Rust-folder rulings with his words found in
  his messages of 2026-11-25 and 2026-11-30; adjudications r58-0800 to r58-0803; replacements r58-0115 to r58-0118,
  r58-0400, r58-0605, r58-0606, r58-0700) and r58-0119 (the counted costs); commit 8f511738 with the Fable audit and
  this file. Left for the top session: pointers from the memory entries and CLAUDE.md rules to the ruling ids
  (`round2/lib2-r5-map.md`); R2's notes for the top session (`lib2-r2.md`); installing the start hook after R6.
- Wave 2 back. R7 21.76 M (limit 22), commit 131a78c6: depth share in the measure (15.4 % of figures held, was 13.6 %),
  463 records (ld), R2's unread documents read; the blind sample's second match and the lowest-depth backfill not run.
  R6 8.06 M (limit 10), NOT finished: the owner rejected its tool call at 15:25 UTC, a second run of
  `tools/journal.test.mjs` (the first took about 10 minutes and failed one case, the board check after an append). Its
  work is uncommitted in the shared checkout (`tools/board.mjs` and test, `tools/journal.mjs` and test, `.gitignore`,
  `library/INDEX.md`, `library/JOURNAL-FILES.md` staged for removal, the P0 test). No hand-back. Held until the owner
  says whether it resumes. Round 2 so far: 87.31 M of sessions against the 115 M cap, coordination not counted.
