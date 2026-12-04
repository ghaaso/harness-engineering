# Library round 2, R2: records for the work documents the library cannot see (lib2-r2, 2026-12-04)

The owner's words, which outrank this file: `research-tree/build/LIBRARY-FIX-STATE.md` lines 3 to 7 and
`library/AUDIT-2-2026-12-04.md` lines 3 to 7. Issue: the content part of M02 in `library/AUDIT-2-2026-12-04.md`.

## Result

- Records appended through `node tools/journal.mjs` (dry run, then `--append`, every line accepted): 569 under the
  prefixes lb1 to lb9, files `library/journal/2026-12-04/lb1.jsonl` to `lb9.jsonl`.

  | prefix | records | by kind | holds |
  |---|---|---|---|
  | lb1 | 26 | pointer 26 | the 14 working folders, the 27 briefs by stream (7 records), the 5 earlier versions |
  | lb2 | 44 | fact 23, open 21 | Rust move hand-backs, by group (roll-up) |
  | lb3 | 48 | fact 24, open 24 | model build hand-backs, per unit (roll-up) |
  | lb4 | 71 | fact 38, open 31, pointer 2 | research tree build 2026-11-23, improve round, big run cards, library fix round 1 |
  | lb5 | 49 | fact 19, hypothesis 12, open 10, pointer 4, mistake 4 | context tree readers a and b |
  | lb6 | 47 | fact 26, open 8, pointer 6, hypothesis 4, mistake 3 | context tree readers c and d |
  | lb7 | 57 | fact 39, open 10, hypothesis 5, mistake 2, pointer 1 | session tool round 9 |
  | lb8 | 69 | fact 27, hypothesis 22, open 10, pointer 7, mistake 3 | model facts, kit decision layer, learning |
  | lb9 | 158 | fact 66, hypothesis 57, open 13, pointer 14, mistake 8 | one model, kit speed a, b, c, e |

- The 898 work documents: named by a current record at the start 101, now 511 (`node S/list897.mjs`). 387 are not
  named by a current record, by class: working folders 277 (named only as a folder by lb1 and listed in
  `library/working-folders.txt`, so a check that reads that file counts them out), results 110 (the 110 unread and
  the rest of their streams), hand-backs 0, briefs and earlier versions 0.
- Lookup check: `bash library/lookup.sh mb-GMODEL` shows 4 records read from documents (lb3-0107 and lb3-0507 hold the
  hand-back of mb-GMODEL).
- `node tools/journal.mjs --check`: the journal is in a state the tool wrote; the board is current (INDEX.md 215
  lines, cap 220).

## The sort

By place and role (classify script and `plan.json` in the scratchpad, 898 documents, 8,341 KB):

| class | documents | KB | handled by |
|---|---|---|---|
| W: 14 working folders | 285 | 2,193 | one pointer per folder, `library/working-folders.txt` (lb1) |
| P: 27 briefs, 5 earlier versions | 32 | 260 | pointers (lb1) |
| X: hand-backs (rust 187, model 33, research tree build 45, improve and big run 24) | 289 | 960 | Haiku extracts, then roll-ups (lb2, lb3) and lb4 |
| R: results, 182 read, 110 unread | 292 | 4,928 (read 3,496, unread 1,432) | 14 Sonnet readers (lb5 to lb9) |

## How

Two waves of readers and extracts, then this finisher. Meter readings (five hours, week): wave 1 6 %, 27 %; wave 2
14 %, 28 %; finisher 19 %, 29 %. Helpers: 8 Haiku extracts (289 hand-backs, none skipped), 14 Sonnet readers (context
tree a to d, round9 a and b, model facts, kit decision layer, learning, one model, kit speed a, b, c, e), 2 roll-up
helpers (lb2, lb3), this finisher (lb1, lb4, the append). The readers worked from `F/BRIEF-READERS.md`, round 1's
method condensed. All 780 `check-numbers.mjs` lines passed before the merge; lb1 and lb4 (97 lines) passed here.
`F` is `docs/program/library-coverage-2026-12-04/round2-r2`.

## Rulings

Ten drafts of rulings (round9-a 7, kit-dec 3) are in `F/RULINGS-DRAFT.jsonl`, not appended (README rule 3): for the
top session to adjudicate.

## Commits

- 21e887f6: library/working-folders.txt, library/journal/2026-12-04/lb1.jsonl to lb9.jsonl, the folder F, this file.

## Checks

- `check-numbers.mjs` on lb1 and lb4: pass 97, fail 0 (second run, no line needed a fix).
- Dry run and append of lb1 to lb9: no refusal; `--check` clean.
- `lookup.sh mb-GMODEL`: a record shows. 898 named: 101 before, 511 after.

## Tokens

Counted for session 63508e8c (this session, helpers included): 23.14 M before this file and the commits (limit 30 M,
stop at 27 M). The readers' rate: 11.98 M tokens for 14 readers over lists of 2,048 KB, so about 6.0 M per MB of
documents read (input, cache and output, once per message id). One more transcript names R-kit-speed-d (1.13 M);
it is not in the rate, because the match by name is not certain.

## README notes (for R9)

- `F/` (`docs/program/library-coverage-2026-12-04/round2-r2/`) is round 2's breadth backfill: prefixes lb1 to lb9;
  with lists (`R-*.txt`), extracts (`X-*.jsonl`), roll-up tables (`ROLLUP-*.md`), readers' drafts and hand-backs.
- `library/working-folders.txt`: 14 folders, one path a line, `#` comments, a reason line above each path; read by
  the record check.
- The readers' measured rate: about 6.0 M tokens per MB of documents read.

## Notes for others

- R1: `library/working-folders.txt` is written with 14 folders. The 27 briefs and 5 earlier versions sit inside result
  folders, so only a role rule by name (`BRIEF*.md`, `*-BRIEF*.md`, `*-v1.md`) or counting them works; they now have
  pointer records (lb1). `handover/` holds four originals that lb records name.
- R3: the journal tool's 564-byte claim limit made readers move clauses into `note`.
- Top session: `F/RULINGS-DRAFT.jsonl`; the open records whose claims begin "proposed correction of" (one in
  `library/journal/2026-12-04/lb9.jsonl`, found by grep); conflicts the readers flagged in `F/R-*.done.md` (read them):
  kit speed lanes E and F keep the 209 s first-write median as a hand-over cost against `KIT-ARCH-CURRENT.md`
  section 3 item 1; RSK2 and RSK3 disagree on the Tauri skill package.
- R7: the unread list below is the list for depth work.
- R6: the journal tool rebuilt `library/INDEX.md` and `library/JOURNAL-FILES.md`; they are left uncommitted (R6's).

## What is left

Lists with no `R-<name>.done.md`. `R-kit-speed-d` was refused by the creep gate as a second running audit-type helper;
the others were not started for the token limit. Tokens at the readers' rate of 6.0 M per MB; the 110 documents are
1,432 KB, about 8.4 M tokens in all.

| list | documents | KB | tokens at the rate |
|---|---|---|---|
| R-diagram | 8 | 140 | 0.8 M |
| R-improve | 7 | 113 | 0.7 M |
| R-kit-alg | 8 | 207 | 1.2 M |
| R-kit-design | 10 | 160 | 0.9 M |
| R-kit-speed-d | 3 | 111 | 0.7 M |
| R-monitor-old | 11 | 81 | 0.5 M |
| R-old-build | 31 | 210 | 1.2 M |
| R-refute-a | 13 | 117 | 0.7 M |
| R-refute-b | 11 | 108 | 0.6 M |
| R-top9 | 8 | 185 | 1.1 M |

Also left uncommitted for R6: the board files `library/INDEX.md` and `library/JOURNAL-FILES.md`.

stopped: the results not read are listed under "What is left"; their readers were not started (limit 30 M, 23.14 M counted, 8.4 M needed)
