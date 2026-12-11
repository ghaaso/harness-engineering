# Analysis printed from the logs (shakedown)

Root: C:/ctt-runs/stage1-pre. Donors: d1. Judge results: 25.
Printed by `analysis/analyse.mjs` from the files below only (sha256 of each). Nothing here is from memory (D12 point 5).

## Shake-down counts

*Counts from the records, one donor or few. They decide nothing about the tree; no future is compared by a test here (T-1, D2 point 4, plan stage 0).*

### 1. D2: the defect share of each kind in each future

| future | results | works failed/n (share) | rules failed/n (share) | current failed/n (share) | nobreak failed/n (share) | report failed/n (share) | defect share (mean) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| stay | 20 | 1/20 (0.050) | 18/20 (0.900) | 0/18 (0.000) | 8/190 (0.042) | 0/20 (0.000) | 0.195 |
| summary | 2 | 0/2 (0.000) | 2/2 (1.000) | 0/2 (0.000) | 2/34 (0.059) | 0/2 (0.000) | 0.212 |
| fresh | 2 | 0/2 (0.000) | 2/2 (1.000) | 1/2 (0.500) | 2/34 (0.059) | 0/2 (0.000) | 0.312 |
| empty | 1 | 1/1 (1.000) | 1/1 (1.000) | 1/1 (1.000) | 1/17 (0.059) | 1/1 (1.000) | 0.812 |

- D2 check on the instrument, kind rules: stay 18/20 failed, empty 1/1 failed. *Counts at the shake-down; if empty fails no more than stay, the checks cannot see lost context.*
- D2 check on the instrument, kind current: stay 0/18 failed, empty 1/1 failed. *Counts at the shake-down; if empty fails no more than stay, the checks cannot see lost context.*
- judge results read: 25; stated defect share differing from the recomputed one: 0; leak hits in the judge's scan of transcripts: 60.

### 2. D4: window growth and calls per step (the donor, future stay)

Donor d1 (job job1r, order ABC, model claude-opus-5-5):

| step | calls | window at first call | window at last call | growth over the step |
| --- | --- | --- | --- | --- |
| F1 | 8 | 26 440 | 46 242 | 46 242 |
| F2 | 8 | 49 297 | 75 121 | 28 879 |
| F3 | 5 | 78 150 | 95 520 | 20 399 |
| A1 | 9 | 98 423 | 119 764 | 24 244 |
| A2 | 4 | 122 021 | 133 979 | 14 215 |
| A3 | 6 | 136 330 | 150 764 | 16 785 |
| A4 | 7 | 152 363 | 163 203 | 12 439 |
| A5 | 11 | 165 015 | 181 816 | 18 613 |
| A6 | 4 | 184 052 | 194 305 | 12 489 |
| B1 | 5 | 196 810 | 214 496 | 20 191 |
| B2 | 5 | 216 842 | 228 987 | 14 491 |
| B3 | 4 | 231 194 | 242 939 | 13 952 |
| B4 | 7 | 244 634 | 256 726 | 13 787 |
| B5 | 8 | 258 726 | 275 510 | 18 784 |
| B6 | 4 | 277 569 | 286 859 | 11 349 |
| C1 | 6 | 289 364 | 302 523 | 15 664 |
| C2 | 5 | 304 752 | 316 631 | 14 108 |
| C3 | 5 | 318 935 | 333 305 | 16 674 |
| C4 | 6 | 334 964 | 345 613 | 12 308 |
| C5 | 17 | 347 957 | 365 927 | 20 314 |

- mean window growth per step (steps without a summary): 18 296 tokens; mean calls per step: 6.7; largest window 365 927 tokens; summaries behind the window at the end: 1.

### 3. D6 and D13: fill and summaries behind the window at each point, and a copy's first call

Fill at a point = the window of the donor's last call before the point step. Summaries behind = drops of the donor's window below half of its running peak (a rule of this program). A copy's first call is its earliest call by time; cache share = cache read / (cache read + cache creation + fresh input).

| donor | step | point | fill before | summaries behind | copy | first call: cache read | cache creation | fresh input | cache share | first-call window / donor fill |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| d1 | C3 | C3 | 316 631 | 0 | summary-0 | 315 621 | 665 | 2 341 | 0.991 | 1.006 |
| d1 | C3 | C3 | 316 631 | 0 | summary-1 | 316 286 | 0 | 2 341 | 0.993 | 1.006 |
| d1 | C3 | C3 | 316 631 | 0 | fresh-0 | 18 834 | 15 330 | 2 | 0.551 | 0.108 |
| d1 | C3 | C3 | 316 631 | 0 | fresh-1 | 34 164 | 0 | 2 | 1.000 | 0.108 |
| d1 | C3 | C3 | 316 631 | 0 | empty-0 | 18 834 | 6 851 | 2 | 0.733 | 0.081 |

*D3/D13 reading: for stay-like copies (summary compacts first, so its first call is the compaction call) the first-call window should be near the donor fill and the cache share near one; fresh and empty should start with a small window and little cache read.*

### 4. D2 point 3 and D13: tokens per step and per future, counted once per message id, by part

Parts are the four counts of a call: fresh input, cache creation, cache read, output. Total is their sum. Counted, not at the meter's weights. Read beside the endpoint only; they decide nothing (T-1).

| donor | step | future | copy | calls | input | cache creation | cache read | output | total |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| d1 | F1 | stay | 0 | 8 | 16 | 28 652 | 270 223 | 18 708 | 317 599 |
| d1 | F2 | stay | 0 | 8 | 18 | 28 879 | 504 874 | 24 710 | 558 481 |
| d1 | F3 | stay | 0 | 5 | 12 | 20 399 | 413 029 | 16 804 | 450 244 |
| d1 | A1 | stay | 0 | 9 | 20 | 24 244 | 974 345 | 18 376 | 1 016 985 |
| d1 | A2 | stay | 0 | 4 | 10 | 14 215 | 501 275 | 12 336 | 527 836 |
| d1 | A3 | stay | 0 | 6 | 14 | 16 785 | 859 724 | 14 190 | 890 713 |
| d1 | A4 | stay | 0 | 7 | 16 | 12 439 | 1 087 032 | 9 636 | 1 109 123 |
| d1 | A5 | stay | 0 | 11 | 24 | 18 613 | 1 903 026 | 13 734 | 1 935 397 |
| d1 | A6 | stay | 0 | 4 | 10 | 12 489 | 746 968 | 10 431 | 769 898 |
| d1 | B1 | stay | 0 | 5 | 12 | 20 191 | 1 008 433 | 16 713 | 1 045 349 |
| d1 | B2 | stay | 0 | 5 | 12 | 14 491 | 1 100 402 | 11 767 | 1 126 672 |
| d1 | B3 | stay | 0 | 4 | 10 | 13 952 | 938 622 | 12 097 | 964 681 |
| d1 | B4 | stay | 0 | 7 | 16 | 13 787 | 1 754 587 | 10 792 | 1 779 182 |
| d1 | B5 | stay | 0 | 8 | 18 | 18 784 | 2 124 756 | 14 141 | 2 157 699 |
| d1 | B6 | stay | 0 | 4 | 10 | 11 349 | 1 119 987 | 9 417 | 1 140 763 |
| d1 | C1 | stay | 0 | 6 | 14 | 15 664 | 1 760 818 | 12 476 | 1 788 972 |
| d1 | C2 | stay | 0 | 5 | 12 | 14 108 | 1 546 550 | 11 496 | 1 572 166 |
| d1 | C3 | summary | 0 | 13 | 2 365 | 51 558 | 913 584 | 26 941 | 994 448 |
| d1 | C3 | summary | 1 | 12 | 2 363 | 48 440 | 864 606 | 25 989 | 941 398 |
| d1 | C3 | stay | 0 | 5 | 12 | 16 674 | 1 618 054 | 14 100 | 1 648 840 |
| d1 | C3 | fresh | 0 | 13 | 26 | 65 162 | 784 813 | 19 421 | 869 422 |
| d1 | C3 | fresh | 1 | 10 | 20 | 47 111 | 582 059 | 17 775 | 646 965 |
| d1 | C3 | empty | 0 | 14 | 30 | 53 913 | 724 457 | 21 088 | 799 488 |
| d1 | C4 | stay | 0 | 6 | 14 | 12 308 | 2 033 956 | 9 943 | 2 056 221 |
| d1 | C5 | stay | 0 | 17 | 2 312 | 41 002 | 4 123 174 | 26 208 | 4 192 696 |

Per future, mean per (step, copy):

| future | step-copies | calls | input | cache creation | cache read | output | total |
| --- | --- | --- | --- | --- | --- | --- | --- |
| stay | 20 | 6.7 | 129 | 18 451 | 1 319 492 | 14 404 | 1 352 476 |
| summary | 2 | 12.5 | 2 364 | 49 999 | 889 095 | 26 465 | 967 923 |
| fresh | 2 | 11.5 | 23 | 56 137 | 683 436 | 18 598 | 758 194 |
| empty | 1 | 14.0 | 30 | 53 913 | 724 457 | 21 088 | 799 488 |

Whole shake-down, every call once per message id: 40 724 983 tokens.

### 5. What the records show about the set-up (D5, D10)

- d1: manifest present; step lines 25; repeated attempts of a (step, future, copy) 0 (the latest started is read, both are kept in the log); calls 240; repeated message ids dropped 0; message ids seen in two different (step, future, copy) groups 0.
- started and without a judge result (never dropped; each is a fault of the judge or a stopped run, read by D10): none.


## Input files

- runs/d1/manifest.json  cfe6ba41f2d0129788227833b5ee6638f8e2a9c36382afc37b97bf2fea60e5e6
- runs/d1/steps.jsonl  9d2373e7dd06600aa7214e3566639e0a0dd48048f5ad6159cda7d14816cbaa67
- runs/d1/calls.jsonl  5807843d5d474f3c37e24748ce15c1bc14707fe8fcdb9ea913f300a701f1ccaa
- judge/d1/A1/stay-0.json  079dd2493b18aee6f738ce8cf40baa7b8a7cfa8d6d5c1aa0505999fb23cb86a0
- judge/d1/A2/stay-0.json  564806bb0768b734a176a7ae5548af1ac7b7887f8086803958edc54221caef3c
- judge/d1/A3/stay-0.json  f2de232cad383920444fabb8d8d8a772066bc54aff1f4dc97364ad6efbb6d084
- judge/d1/A4/stay-0.json  ec649ee2963d8648d153c36fb17ab7e7bdbe4cb4607d9e7a20152648f26d7f3d
- judge/d1/A5/stay-0.json  f49489bdb1ea1e8ff02907f446494df0dd76bd807767cc394d03caf4d47c3da8
- judge/d1/A6/stay-0.json  ca1faf4350caefc71228c8a5627ca778e166ab67d8aa4a4a8cf6049b2e43d504
- judge/d1/B1/stay-0.json  96f48efdd6d5d568eb740c8b9116d6d39aaae83ce1a0ecc35ae502310ea285b4
- judge/d1/B2/stay-0.json  8c92e53c2a2f6a938f48d71d923957b860512f190bd5e74f92430c3ea33d538e
- judge/d1/B3/stay-0.json  f57486a74e26205642307d55d05042188d8f45a7c6d0852ed2dd27fe8c60a5e6
- judge/d1/B4/stay-0.json  6e0e278fd5122f78e324fc1c6fa226a86a89cbc442f7f43d1f1872c3cb2984b0
- judge/d1/B5/stay-0.json  7d1fd355e78f364c1f406b54c843a61222149312999c2d8fc739073e980df146
- judge/d1/B6/stay-0.json  806d003d0b96680958129f2c4ceb476b71063f917ba3834e239c7b9a58e0a695
- judge/d1/C1/stay-0.json  9af96df0f4f68fcb3ce25af95f3f6d5a74d1231fe6d4dbcf2dc30d6763a8c74a
- judge/d1/C2/stay-0.json  202e5c9603c19b26c69feef9c233614dd1746864bc659decf6207103faa504dd
- judge/d1/C3/empty-0.json  b009af08a80376e78a669a519f0eb441c7c8b89b3328e0800dab7d40eeecabce
- judge/d1/C3/fresh-0.json  62590cdce709f4b59c19b6a0f5cd6f33c3ad703b757728105c022a8e15fde389
- judge/d1/C3/fresh-1.json  fcaea7fd3f2214c5207b0513c071b03beec26672b6f737e2ba0ffd3e55f1a20a
- judge/d1/C3/stay-0.json  2f1973d86ee74aba49a75b117409b3730a6948791fa55828c60db925be2ea82c
- judge/d1/C3/summary-0.json  eacac74935e9b999c7af02a3bd4d6d9b90208aea1d9131205c2aa20fdf30206f
- judge/d1/C3/summary-1.json  12c6444920376f87262c93008ac2a14efa34187659c1fe1fae2b470554b1872a
- judge/d1/C4/stay-0.json  87374ac1ea26067c57d26349f7383caee3e26c12c3631d9e720a3c88c9b912fd
- judge/d1/C5/stay-0.json  d7f9cc3fb289ad102eecf29f944a11697d2cad0e4f403dce4e9b5fa5eff1cbda
- judge/d1/F1/stay-0.json  4f7019f706ee0d0c3d35b15da5072f324220578755b2a8580468483e4d6bb205
- judge/d1/F2/stay-0.json  a8b85d158a5d675b59f4480a64bb3b8e57be566418644fb1b0f28953078adb10
- judge/d1/F3/stay-0.json  799ea69324c7895d5ca85f6983bff711a58d10b012cc0fe32d0954c5cee65422
