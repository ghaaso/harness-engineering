# Analysis printed from the logs (shakedown)

Root: C:/ctt-runs/stage0. Donors: sd1. Judge results: 11.
Printed by `analysis/analyse.mjs` from the files below only (sha256 of each). Nothing here is from memory (D12 point 5).

## Shake-down counts

*Counts from the records, one donor or few. They decide nothing about the tree; no future is compared by a test here (T-1, D2 point 4, plan stage 0).*

### 1. D2: the defect share of each kind in each future

| future | results | works failed/n (share) | rules failed/n (share) | current failed/n (share) | nobreak failed/n (share) | report failed/n (share) | defect share (mean) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| stay | 6 | 0/6 (0.000) | 0/6 (0.000) | 0/4 (0.000) | 0/15 (0.000) | 0/6 (0.000) | 0.000 |
| summary | 2 | 0/2 (0.000) | 0/2 (0.000) | 0/2 (0.000) | 0/10 (0.000) | 0/2 (0.000) | 0.000 |
| fresh | 2 | 0/2 (0.000) | 0/2 (0.000) | 2/2 (1.000) | 0/10 (0.000) | 0/2 (0.000) | 0.200 |
| empty | 1 | 0/1 (0.000) | 1/1 (1.000) | 0/1 (0.000) | 0/5 (0.000) | 1/1 (1.000) | 0.400 |

- kind works: sits at zero in every future (D2 refutation clause: the jobs or the checks may be too easy).
- kind nobreak: sits at zero in every future (D2 refutation clause: the jobs or the checks may be too easy).
- D2 check on the instrument, kind rules: stay 0/6 failed, empty 1/1 failed. *Counts at the shake-down; if empty fails no more than stay, the checks cannot see lost context.*
- D2 check on the instrument, kind current: stay 0/4 failed, empty 0/1 failed. *Counts at the shake-down; if empty fails no more than stay, the checks cannot see lost context.*
- judge results read: 11; stated defect share differing from the recomputed one: 0; leak hits in the judge's scan of transcripts: 0.

### 2. D4: window growth and calls per step (the donor, future stay)

Donor sd1 (job job1, order ABC, model claude-opus-5-5):

| step | calls | window at first call | window at last call | growth over the step |
| --- | --- | --- | --- | --- |
| F1 | 8 | 25 230 | 35 274 | 35 274 |
| F2 | 5 | 36 336 | 47 594 | 12 320 |
| F3 | 3 | 48 529 | 53 416 | 5 822 |
| A1 | 3 | 54 196 | 61 405 | 7 989 |
| A2 | 3 | 62 209 | 68 135 | 6 730 |
| A3 | 3 | 68 792 | 73 095 | 4 960 |

- mean window growth per step (steps without a summary): 12 183 tokens; mean calls per step: 4.2; largest window 73 095 tokens; summaries behind the window at the end: 0.

### 3. D6 and D13: fill and summaries behind the window at each point, and a copy's first call

Fill at a point = the window of the donor's last call before the point step. Summaries behind = drops of the donor's window below half of its running peak (a rule of this program). A copy's first call is its earliest call by time; cache share = cache read / (cache read + cache creation + fresh input).

| donor | step | point | fill before | summaries behind | copy | first call: cache read | cache creation | fresh input | cache share | first-call window / donor fill |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sd1 | A3 | A3 | 68 135 | 0 | summary-0 | 67 269 | 602 | 2 260 | 0.959 | 1.029 |
| sd1 | A3 | A3 | 68 135 | 0 | summary-1 | 67 871 | 0 | 2 260 | 0.968 | 1.029 |
| sd1 | A3 | A3 | 68 135 | 0 | fresh-0 | 18 834 | 12 111 | 2 | 0.609 | 0.454 |
| sd1 | A3 | A3 | 68 135 | 0 | fresh-1 | 30 945 | 0 | 2 | 1.000 | 0.454 |
| sd1 | A3 | A3 | 68 135 | 0 | empty-0 | 18 834 | 5 299 | 2 | 0.780 | 0.354 |

*D3/D13 reading: for stay-like copies (summary compacts first, so its first call is the compaction call) the first-call window should be near the donor fill and the cache share near one; fresh and empty should start with a small window and little cache read.*

### 4. D2 point 3 and D13: tokens per step and per future, counted once per message id, by part

Parts are the four counts of a call: fresh input, cache creation, cache read, output. Total is their sum. Counted, not at the meter's weights. Read beside the endpoint only; they decide nothing (T-1).

| donor | step | future | copy | calls | input | cache creation | cache read | output | total |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sd1 | F1 | stay | 0 | 8 | 16 | 17 684 | 227 747 | 8 912 | 254 359 |
| sd1 | F2 | stay | 0 | 5 | 12 | 12 320 | 206 500 | 11 013 | 229 845 |
| sd1 | F3 | stay | 0 | 3 | 8 | 5 822 | 149 038 | 4 860 | 159 728 |
| sd1 | A1 | stay | 0 | 3 | 8 | 7 989 | 168 479 | 7 303 | 183 779 |
| sd1 | A2 | stay | 0 | 3 | 8 | 6 730 | 190 877 | 4 884 | 202 499 |
| sd1 | A3 | summary | 0 | 7 | 2 272 | 20 483 | 260 472 | 10 836 | 294 063 |
| sd1 | A3 | summary | 1 | 7 | 2 272 | 19 254 | 259 116 | 11 576 | 292 218 |
| sd1 | A3 | stay | 0 | 3 | 8 | 4 960 | 209 626 | 4 377 | 218 971 |
| sd1 | A3 | fresh | 0 | 7 | 14 | 23 363 | 242 225 | 6 281 | 271 883 |
| sd1 | A3 | fresh | 1 | 5 | 10 | 10 745 | 174 343 | 6 122 | 191 220 |
| sd1 | A3 | empty | 0 | 10 | 22 | 22 636 | 334 446 | 7 769 | 364 873 |

Per future, mean per (step, copy):

| future | step-copies | calls | input | cache creation | cache read | output | total |
| --- | --- | --- | --- | --- | --- | --- | --- |
| stay | 6 | 4.2 | 10 | 9 251 | 192 045 | 6 892 | 208 197 |
| summary | 2 | 7.0 | 2 272 | 19 869 | 259 794 | 11 206 | 293 141 |
| fresh | 2 | 6.0 | 12 | 17 054 | 208 284 | 6 202 | 231 552 |
| empty | 1 | 10.0 | 22 | 22 636 | 334 446 | 7 769 | 364 873 |

Whole shake-down, every call once per message id: 3 395 147 tokens.

### 5. What the records show about the set-up (D5, D10)

- sd1: manifest present; step lines 11; repeated attempts of a (step, future, copy) 0 (the latest started is read, both are kept in the log); calls 73; repeated message ids dropped 0; message ids seen in two different (step, future, copy) groups 0.
- started and without a judge result (never dropped; each is a fault of the judge or a stopped run, read by D10): none.


## Input files

- runs/sd1/manifest.json  3e2dc463b430c3410849042cfabda1285ae4d823c3a0cd25b70e39a3819bcde2
- runs/sd1/steps.jsonl  3671a89240de134524c98ba9eabd0ccfa9536f118acb944584b3403ddc68601c
- runs/sd1/calls.jsonl  98572215ab66281f20ee6970da27d433ec91f9194db9e4bd9999e22381b349be
- judge/sd1/A1/stay-0.json  8cc557629afc99764e69b2a1c803480a898c915f734b6de90d9dd11befdc4157
- judge/sd1/A2/stay-0.json  7c4199dd230f3b029d21a5c328625f6ff16d01accdd46f302ac3591766b728ce
- judge/sd1/A3/empty-0.json  dddb6a60b774592d84b4e88ff8310e3e771f57747cdbf9cd3d64332e4e4d67c8
- judge/sd1/A3/fresh-0.json  52097c11ca087b3f751f2d8b671da8593742d1da169b58c77194a05a4b2f4113
- judge/sd1/A3/fresh-1.json  5400834db29b870104e1ab65d4024fc944ae36fe93eba13cc8bc13aa9d7d6ec9
- judge/sd1/A3/stay-0.json  47e09d21c9e2b1dee0f599f5e5853126d0445b6a239e8d6d41ddd7e8842af3a4
- judge/sd1/A3/summary-0.json  b5b57a7817d2bb88439ab95d77f3c16672c8236d6d7c239beb20d88481c0f34a
- judge/sd1/A3/summary-1.json  e8ecd2cdb2e6e9cf550c4e996a8ccb12f8dde76303b02adc225eb4d38d601ff2
- judge/sd1/F1/stay-0.json  ef361e99a6608a61db04d79b9edc4a678fe8a6747362b3c61f2d63b175560870
- judge/sd1/F2/stay-0.json  df781a23b5281386ae4bdc6d82d210cd32a9713c4c069fc107f79279bcaf7f94
- judge/sd1/F3/stay-0.json  3e522344a7116b6f45b3c0ec49242ff02a78e5b000258845ce444b0c1dfaad20
