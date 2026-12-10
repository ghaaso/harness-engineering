# Step 2, reader C1: the partly read texts, a map (10 December 2026)

A map, not a reading and not a judgment. Rows: the 95 rows of `STEP1-TEXTS.jsonl` whose state is "read in part". Machine-readable: `STEP2-PARTLY-READ.jsonl` (one row per text; its `segments` list gives each unread stretch with its class and its heading basis). Scripts: `c1/` beside this file (`build.mjs` builds the rows from the line ranges in `c1/spec*.mjs`; `c1/resolve.mjs`, `c1/arch.mjs`, `c1/mkmd.mjs`).

## How the numbers were made

- Tokens = characters of the unread lines of the plain copy divided by 4 (a line counts its characters plus one). Counting only; no unread text was read, only its headings were searched.
- Line numbers: the earlier readers worked on the `text.squeezed.txt` (or `squeezed.txt`) copy where there is one (checked: the headings the index names fall at its line numbers, e.g. X-001 References at 602, X-008 Michaelis-Menten at 282, X-029 4 Regeneration at 2377, X-073 appendix at 793), and on `text.txt` elsewhere. For X-124 and X-127 the "squeezed copy" does not exist on disk; it equals the plain copy with blank lines taken out (checked at lines 22, 111, 319 of X-124), so that copy was made in `c1/nb/`.
- Class from headings alone: `R` reference list, acknowledgements, front or back matter; `O` outside the purpose the text was fetched for; `I` inside it; `?` the headings do not tell (also: no headings at all in the stretch). The purpose is the `fetched_for` of the row. Where the text has few or no headings the stretch is `?`.
- Row class = the class holding most unread tokens in that row; where a row has only an upper bound or only pictures, the class of its one stretch.
- Where the places read are not given by the index (the "passages only" rows and the twelve Claude Code pages), the unread part is an upper bound: the whole text. These are marked `upper bound` in `bound` and are kept out of the exact totals below.
- Archives (X-089 to X-092): tokens from the member sizes of `listing.txt` in bytes divided by 4, over text-type members only; images, binaries and vendored static files are not counted. "Read" bytes are the figures the row gives (about 175,000; 120,000; 75,000; 12,000).

## Totals per class

| class | rows (row class) | unread tokens, counted exactly or by size rule | unread tokens, upper bounds only |
|---|---|---|---|
| R | 17 | 415,814 | 0 |
| O | 12 | 1,509,925 | 508,384 |
| I | 51 | 1,492,505 | 376,790 |
| ? | 15 | 707,184 | 44,506 |
| all | 95 | 4,125,428 | 929,680 |

Token figures are by stretch (a row with a large reference list and a body counts each stretch in its own class), the row count by the row's main class.

## Totals per field

| field | rows | R | O | I | ? | stretches not countable |
|---|---|---|---|---|---|---|
| genetics | 6 | 20,316 | 0 | 25,359 | 2,362 | 0 |
| chemistry | 8 | 23,792 | 6,021 | 67,457 | 11,115 | 0 |
| published systems | 14 | 58,834 | 562,862 | 1,066,953 | 295,258 | 0 |
| tree: Barnes-Hut | 3 | 2,513 | 12,389 | 18,208 | 7,561 | 1 |
| tree: chromatin | 2 | 29,687 | 0 | 0 | 15,754 | 0 |
| tree: database | 4 | 3,900 | 0 | 85,250 | 0 | 0 |
| tree: dentate gyrus and CA3 | 3 | 3,098 | 0 | 0 | 0 | 1 |
| tree: hippocampus and cortex | 4 | 119,286 | 319,501 | 75,557 | 34,310 | 1 |
| tree: immune | 4 | 74,487 | 83,920 | 0 | 48,045 | 1 |
| tree: grid cells | 1 | 0 | 0 | 5,587 | 0 | 0 |
| tree: mushroom body | 1 | 0 | 0 | 6,244 | 0 | 0 |
| laboratory scheduling | 5 | 10,554 | 0 | 62,361 | 30,672 | 0 |
| agent systems | 17 | 13,823 | 0 | 262,174 | 27,526 | 0 |
| structure of code | 17 | 21,710 | 751 | 193,810 | 56,729 | 3 |
| learning bank | 6 | 33,814 | 1,032,865 | 335 | 222,358 | 0 |

(Token columns include the upper-bound rows of that field; the previous table separates them.)

## What could not be told

- X-192 cmu15445-*, ostep-*, deepdive-*, tinykv-* (group): upper bound only: 341 KB of text named by LOST-INVENTORY-TREE line 26; no file path, no places (upper bound 85,250 tokens).
- X-196 dgca3-rolls-textbook-2023: cannot tell: only the pdf (src.pdf, 33,919,019 bytes, a whole book) is on disk; no plain copy of chapter 9 and no page range for it.
- X-197 Wei 2015 (gridcells-*, key not given): inferred: gridcells-wei2015/text.txt (59,692 chars) is a prefix of text.full.txt (82,041); the index names no file or lines.
- X-198 Litwin-Kumar 2017 (mushroombody-*, key not given): inferred by size difference only (81,107 vs 56,133 chars; the two files differ from the first character, so not a prefix); no file or lines named.
- X-199 Altan-Bonnet, Mora, Walczak (immune-*, key not given): cannot tell: immune-altan-bonnet-2019/text.txt (101,100 chars) holds I, II.D, III, VI, VII.C, VIII under their headings; the named sections IV and V and II.A-C are not found in it by heading, so their size is not in the plain copy.
- X-200 Kumaran 2016 (dgca3-*, key not given): glossary counted; Box 10 not counted (not in the plain copy).
- X-201 Warren and Salmon 1993 (barneshut-*, key not given): cannot tell: pdf pictures (barneshut-warren-salmon-hashed-oct-tree/src.pdf); plain copy text.txt is 42,500 chars and holds the formula garbled.
- X-285 B15 (sub-agents.md): upper bound only: whole text, read places not given (upper bound 28,531 tokens).
- X-286 B15 (api.md): upper bound only: whole text, read places not given (upper bound 10,228 tokens).
- X-287 B15 (how-claude-code-works.md): upper bound only: whole text, read places not given (upper bound 4,936 tokens).
- X-288 B15 (hooks.md): upper bound only: whole text, read places not given (upper bound 75,479 tokens).
- X-289 B15 (agent-view.md): upper bound only: whole text, read places not given (upper bound 36,579 tokens).
- X-290 B15 (claude-projects.md): upper bound only: whole text, read places not given (upper bound 16,881 tokens).
- X-291 B15 (costs.md): upper bound only: whole text, read places not given (upper bound 11,825 tokens).
- X-292 B15 (headless.md): upper bound only: whole text, read places not given (upper bound 9,816 tokens).
- X-293 B15 (worktrees.md): upper bound only: whole text, read places not given (upper bound 11,444 tokens).
- X-294 B15 (cross-session-messaging.md): upper bound only: whole text, read places not given (upper bound 9,352 tokens).
- X-295 B15 (events.md): upper bound only: whole text, read places not given (upper bound 9,655 tokens).
- X-296 B15 (scheduled-tasks.md): upper bound only: whole text, read places not given (upper bound 5,080 tokens).
- X-310 C1 / crystal: upper bound only: whole text, read places not given (upper bound 25,156 tokens).
- X-311 C2 / zimmermann: upper bound only: whole text, read places not given (upper bound 24,956 tokens).
- X-312 C3 / llmmodulo: upper bound only: whole text, read places not given (upper bound 19,350 tokens).
- X-313 C4 / bsac: approximate (read size given only as a round figure) (upper bound 24,947 tokens).
- X-324 C11 / t2-cmu210: cannot tell: figures are pictures; the text layer has them garbled and the plain copy is counted whole elsewhere.
- X-325 C11 / t1-cs243: cannot tell: figures are pictures; the text layer has them garbled and the plain copy is counted whole elsewhere.
- X-326 C11 / t1-mit6189: cannot tell: figures are pictures; the text layer has them garbled and the plain copy is counted whole elsewhere.
- X-346 D8: approximate (read size given only as a round figure) (upper bound 57,289 tokens).
- X-358 D18: upper bound only: whole text, read places not given (upper bound 451,095 tokens).

Other limits:
- X-038: the index says the passages "on the reaction and its running" were passed over but gives no lines; they were taken as 2.1 and 3.1 by heading.
- X-165: chapter edges of the Frank book (chapters 4 and 6) were placed by the first numbered section, plus or minus about 70 lines.
- X-055: the index gives lines 80 to 116 (laboratory assays) for `text-from-xml.txt`; its other note (Methods lines 60 to 164 unread) differs and is not used.
- X-151: the index says section 8 at text lines 239 to 417, but the reference list begins at line 400 of the plain copy; only the reference list is taken as unread.
- X-237: the two index files disagree (not read / read); the whole text is taken as unread.
- X-339: the whole course textbook (1,392,675 characters) is also unread and is not counted in the row.
- X-346: the plain copy is 299,154 characters while the row says about 70 KB was extracted; the unread part is given as the difference, approximately.
- Classes `I` and `O` follow the purpose line of the row only; for the tree rows that is a lost-item code (for example BH-4, DB-3), read from `LOST-INVENTORY-TREE.md`. No judgment of any design is made.

## The rows

| id | field | unread tokens | class | bound |
|---|---|---|---|---|
| X-001 courtot2018-dormant-origins | genetics | 17,392 | R | counted |
| X-002 ora-germinal-centre-A | genetics | 5,922 | R | counted |
| X-006 arxiv-2501.12274-dna-storage-random-ac | genetics | 12,608 | I | counted |
| X-007 arxiv-1004.5587-coverage-statistics | genetics | 2,405 | I | counted |
| X-008 arxiv-1504.02494-proofreading-thermody | genetics | 9,042 | I | counted |
| X-009 cellres2008-fidelity | genetics | 668 | R | counted |
| X-024 c5-wsc2016-dow-debottlenecking | chemistry | 2,622 | I | counted |
| X-025 icheme-xviii-23-pfd | chemistry | 6,867 | I | counted |
| X-029 catalyst-deactivation-review | chemistry | 76,759 | I | counted |
| X-030 lovei-multistep-flow-design | chemistry | 2,386 | R | counted |
| X-038 mdpi-parallel-flow-distribution | chemistry | 3,557 | O | counted |
| X-044 11-01.txt | chemistry | 4,616 | ? | counted |
| X-045 11-02.txt | chemistry | 4,250 | O | counted |
| X-046 11-03.txt | chemistry | 7,328 | I | counted |
| X-055 virtualflow-2020 | published systems | 5,619 | O | counted |
| X-056 ai-co-scientist | published systems | 74,608 | O | counted |
| X-057 ai-kosmos | published systems | 34,771 | O | counted |
| X-058 ai-robin | published systems | 21,317 | I | counted |
| X-059 ai-biodiscoveryagent | published systems | 30,901 | ? | counted |
| X-060 plan-segler-mcts | published systems | 12,597 | ? | counted |
| X-061 plan-retro-star | published systems | 13,524 | I | counted |
| X-062 plan-askcos | published systems | 24,348 | ? | counted |
| X-073 nothaft-sigmod-2015 | published systems | 3,167 | R | counted |
| X-075 nothaft-thesis-2017 | published systems | 35,977 | R | counted |
| X-089 fireworks | published systems | 237,123 | I | counted (bytes/4 from member sizes; read |
| X-090 toil | published systems | 1,292,799 | I | counted (bytes/4 from member sizes; read |
| X-091 VFVS | published systems | 111,533 | I | counted (bytes/4 from member sizes; read |
| X-092 fah-client-bastet | published systems | 85,623 | I | counted (bytes/4 from member sizes; read |
| X-111 barnes-treecode-guide | tree: Barnes-Hut | 7,552 | I | counted |
| X-119 gadget2-springel2005 | tree: Barnes-Hut | 33,119 | O | counted |
| X-124 dekker-mirny-2024 | tree: chromatin | 34,679 | R | counted |
| X-127 mirny-dekker-2021 | tree: chromatin | 10,762 | R | counted |
| X-140 denning1968-working-set | tree: database | 836 | R | counted |
| X-146 megiddo-modha2003-arc | tree: database | 1,372 | R | counted |
| X-147 oneil1993-lruk | tree: database | 1,692 | R | counted |
| X-149 krotov-hopfield-2016 | tree: dentate gyrus an | 1,098 | R | counted |
| X-151 scholarpedia-hopfield | tree: dentate gyrus an | 1,043 | R | counted |
| X-158 olafsdottir-2018 | tree: hippocampus and  | 7,653 | R | counted |
| X-161 rasch-born-2013 | tree: hippocampus and  | 134,353 | R | counted |
| X-163 sutton-barto-cmu | tree: hippocampus and  | 406,648 | O | counted |
| X-165 frank2002-book | tree: immune | 189,411 | O | counted |
| X-168 mayer2015-arxiv | tree: immune | 14,089 | ? | counted |
| X-169 mayer2019-pnas | tree: immune | 2,952 | R | counted |
| X-192 cmu15445-*, ostep-*, deepdive-*, tinyk | tree: database | <= 85,250 | I | upper bound only: 341 KB of text named b |
| X-196 dgca3-rolls-textbook-2023 | tree: hippocampus and  | - | I | cannot tell: only the pdf (src.pdf, 33,9 |
| X-197 Wei 2015 (gridcells-*, key not given) | tree: grid cells | 5,587 | I | inferred: gridcells-wei2015/text.txt (59 |
| X-198 Litwin-Kumar 2017 (mushroombody-*, key | tree: mushroom body | 6,244 | I | inferred by size difference only (81,107 |
| X-199 Altan-Bonnet, Mora, Walczak (immune-*, | tree: immune | - | I | cannot tell: immune-altan-bonnet-2019/te |
| X-200 Kumaran 2016 (dgca3-*, key not given) | tree: dentate gyrus an | 957 | R | glossary counted; Box 10 not counted (no |
| X-201 Warren and Salmon 1993 (barneshut-*, k | tree: Barnes-Hut | - | I | cannot tell: pdf pictures (barneshut-war |
| X-237 A10 | laboratory scheduling | 27,161 | I | counted |
| X-241 A14 | laboratory scheduling | 18,281 | ? | counted |
| X-246 A19 | laboratory scheduling | 27,883 | I | counted |
| X-247 A20 | laboratory scheduling | 24,940 | ? | counted |
| X-248 A21 | laboratory scheduling | 5,322 | I | counted |
| X-269 B1 | agent systems | 7,252 | I | counted |
| X-270 B2 | agent systems | 7,146 | I | counted |
| X-273 B5 | agent systems | 18,009 | ? | counted |
| X-275 B7 / llmcompiler | agent systems | 18,478 | I | counted |
| X-279 B11 | agent systems | 22,832 | I | counted |
| X-285 B15 (sub-agents.md) | agent systems | <= 28,531 | I | upper bound only: whole text, read place |
| X-286 B15 (api.md) | agent systems | <= 10,228 | I | upper bound only: whole text, read place |
| X-287 B15 (how-claude-code-works.md) | agent systems | <= 4,936 | I | upper bound only: whole text, read place |
| X-288 B15 (hooks.md) | agent systems | <= 75,479 | I | upper bound only: whole text, read place |
| X-289 B15 (agent-view.md) | agent systems | <= 36,579 | I | upper bound only: whole text, read place |
| X-290 B15 (claude-projects.md) | agent systems | <= 16,881 | I | upper bound only: whole text, read place |
| X-291 B15 (costs.md) | agent systems | <= 11,825 | I | upper bound only: whole text, read place |
| X-292 B15 (headless.md) | agent systems | <= 9,816 | I | upper bound only: whole text, read place |
| X-293 B15 (worktrees.md) | agent systems | <= 11,444 | I | upper bound only: whole text, read place |
| X-294 B15 (cross-session-messaging.md) | agent systems | <= 9,352 | I | upper bound only: whole text, read place |
| X-295 B15 (events.md) | agent systems | <= 9,655 | I | upper bound only: whole text, read place |
| X-296 B15 (scheduled-tasks.md) | agent systems | <= 5,080 | I | upper bound only: whole text, read place |
| X-310 C1 / crystal | structure of code | <= 25,156 | ? | upper bound only: whole text, read place |
| X-311 C2 / zimmermann | structure of code | <= 24,956 | I | upper bound only: whole text, read place |
| X-312 C3 / llmmodulo | structure of code | <= 19,350 | ? | upper bound only: whole text, read place |
| X-313 C4 / bsac | structure of code | 24,947 | I | approximate (read size given only as a r |
| X-314 C5 / codeplan | structure of code | 18,082 | I | counted |
| X-315 C6 / agentless | structure of code | 24,518 | I | counted |
| X-316 C7 / heartbeat | structure of code | 15,881 | I | counted |
| X-317 C8 | structure of code | 46,323 | I | counted |
| X-319 C9b | structure of code | 18,863 | I | counted |
| X-324 C11 / t2-cmu210 | structure of code | - | ? | cannot tell: figures are pictures; the t |
| X-325 C11 / t1-cs243 | structure of code | - | ? | cannot tell: figures are pictures; the t |
| X-326 C11 / t1-mit6189 | structure of code | - | ? | cannot tell: figures are pictures; the t |
| X-327 t3-skyframe | structure of code | 13,926 | I | counted |
| X-332 t4-impact | structure of code | 10,612 | I | counted |
| X-333 t4-swegoogle | structure of code | 12,255 | I | counted |
| X-337 LANE-C.md | structure of code | 9,912 | I | counted |
| X-338 AUDIT-C.md | structure of code | 8,219 | I | counted |
| X-339 D1, D2 (Gallager) | learning bank | 33,605 | ? | counted |
| X-340 D1, D2 (Zukerman) | learning bank | 192,875 | ? | counted |
| X-345 D7 | learning bank | 86,376 | O | counted |
| X-346 D8 | learning bank | 57,289 | O | approximate (read size given only as a r |
| X-348 D10 | learning bank | 468,132 | O | counted |
| X-358 D18 | learning bank | <= 451,095 | O | upper bound only: whole text, read place |

DONE C1 rows=95
