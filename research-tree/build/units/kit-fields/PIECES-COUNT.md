# Pieces: how real jobs cut into independent pieces once the outlines that cross them are fixed

**Every figure here is a count by a program over data already recorded (no run, no model, no tokens). It is not a test of a session.**

## Reading used

Main: `optimistic` of `scripts/v2/measures.mjs` (unchanged; its `judge()` gives the verdict on each link). Why it matches D243: D243 says a place depends on its neighbour's outline and not its inside; `optimistic` trusts outlines (`trustOutline` on), counts a link into a changed outline as an outline read (class `entry`, not a tie), and keeps as ties only body reads of a thin outline, inheritance, tests that call a body directly, and state reads of untyped locations. A tie is any link `judge()` returns as class `dep`. `safe` (every doubt a tie; reach tests; closed effects) is given beside it as the cautious end.

Difference from D243 and from `measure()`: `measure()` takes the places that become template entries out of the work before it counts pieces. Here every place stays in the count (a place whose outline is read by another is still work to write) and only the non-tie links are removed; so the pieces are the groups of places still connected by ties. `measure()`'s own piece count is not used. Size of a place in lines = `max(1, add)` as in `measures.mjs`. A piece "of at least 5 %" is at least 5 % of the job's lines (the places version is in the second table block). Bound = all lines over the larger of (largest piece, all lines / 16) = min(lines / largest piece, 16). Code view = places that are not tests or settings (`!test && !conf`); jobs with no code place are left out of code rows. No 3-place filter is applied. Programs: `kit-sandbox/scripts/v2/formula/fields/PIECES/pieces.mjs`, `summarise.mjs`; per-job rows: `kit-sandbox/runs2/formula/fields/PIECES/rows.json`.

## Tables

Each figure cell is median / 25th / 75th / 90th percentile. "pooled" = every piece of every job in the row counted once.

### optimistic; the 57 large jobs; code places only

| codebase | jobs | pieces | pieces >= 5 % of lines | pieces >= 5 % of places | largest share of lines | largest share of places | largest piece, lines | largest piece, places | places a job | lines a job | bound, 16 units | a piece, places (pooled) | a piece, lines (pooled) | share with 4+ pieces of >= 5 % lines | ... of >= 5 % places | largest piece > half of lines | ... > half of places | bound >= 2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | 19 | 75 / 58 / 203.50 / 427.80 | 2 / 1 / 2.50 / 5 | 0 / 0 / 0.50 / 1 | 0.08 / 0.06 / 0.23 / 0.39 | 0.03 / 0.02 / 0.05 / 0.09 | 85 / 21.50 / 118.50 / 309.80 | 3 / 1 / 5.50 / 10.80 | 77 / 60 / 221 / 453.20 | 517 / 258.50 / 1273 / 1762.20 | 12.93 / 4.50 / 16 / 16 | 1 / 1 / 1 / 1 | 1 / 1 / 3 / 15 | 21 % | 5 % | 11 % | 0 % | 89 % |
| hono | 19 | 78 / 52.50 / 197.50 / 330.20 | 2 / 1 / 4.50 / 5.20 | 0 / 0 / 0 / 1.60 | 0.09 / 0.06 / 0.20 / 0.33 | 0.02 / 0.01 / 0.04 / 0.15 | 60 / 41.50 / 102.50 / 162.40 | 1 / 1 / 3 / 4.20 | 92 / 53.50 / 201.50 / 333.40 | 470 / 327.50 / 1173 / 1384.00 | 11.05 / 5.01 / 16 / 16 | 1 / 1 / 1 / 1 | 1 / 1 / 5 / 14 | 37 % | 11 % | 5 % | 5 % | 95 % |
| core | 19 | 105 / 48.50 / 174 / 268.80 | 2 / 1 / 4 / 5.20 | 0 / 0 / 0 / 0.20 | 0.21 / 0.11 / 0.38 / 0.52 | 0.02 / 0.01 / 0.03 / 0.05 | 122 / 64.50 / 230.50 / 406.00 | 1 / 1 / 3 / 4.20 | 105 / 48.50 / 177 / 271.20 | 652 / 420.50 / 1244.50 / 1452.80 | 4.66 / 2.61 / 8.83 / 12.52 | 1 / 1 / 1 / 1 | 1 / 1 / 4 / 12 | 32 % | 0 % | 16 % | 0 % | 84 % |
| ALL | 57 | 83 / 53 / 195 / 345.40 | 2 / 1 / 4 / 5 | 0 / 0 / 0 / 1 | 0.12 / 0.07 / 0.28 / 0.49 | 0.02 / 0.01 / 0.04 / 0.09 | 79 / 40 / 146 / 321.40 | 1 / 1 / 4 / 6.40 | 92 / 53 / 217 / 348.80 | 517 / 317 / 1288 / 1620.80 | 8.04 / 3.51 / 15.09 / 16 | 1 / 1 / 1 / 1 | 1 / 1 / 4 / 14 | 30 % | 5 % | 11 % | 2 % | 89 % |

### optimistic; the 57 large jobs; all places

| codebase | jobs | pieces | pieces >= 5 % of lines | pieces >= 5 % of places | largest share of lines | largest share of places | largest piece, lines | largest piece, places | places a job | lines a job | bound, 16 units | a piece, places (pooled) | a piece, lines (pooled) | share with 4+ pieces of >= 5 % lines | ... of >= 5 % places | largest piece > half of lines | ... > half of places | bound >= 2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | 19 | 109 / 69.50 / 341 / 471.40 | 2 / 1 / 2 / 2.40 | 0 / 0 / 1 / 1 | 0.16 / 0.06 / 0.30 / 0.44 | 0.04 / 0.01 / 0.09 / 0.15 | 101 / 36.50 / 312.50 / 511.00 | 6 / 1.50 / 12.50 / 47.20 | 110 / 69.50 / 438.50 / 486.60 | 610 / 271.50 / 1911.50 / 2821 | 6.12 / 3.33 / 16 / 16 | 1 / 1 / 1 / 1 | 1 / 1 / 3 / 13 | 11 % | 0 % | 11 % | 5 % | 89 % |
| hono | 19 | 122 / 68 / 501.50 / 757.00 | 2 / 0.50 / 5 / 6 | 1 / 0 / 2 / 12.00 | 0.20 / 0.07 / 0.30 / 0.43 | 0.06 / 0.01 / 0.13 / 0.17 | 105 / 66.50 / 267 / 502.60 | 4 / 1 / 16 / 71.00 | 145 / 78 / 647 / 832.20 | 747 / 424 / 2756 / 3331.80 | 5.05 / 3.31 / 12.98 / 16 | 1 / 1 / 1 / 1 | 1 / 1 / 4 / 10 | 37 % | 16 % | 5 % | 0 % | 95 % |
| core | 19 | 141 / 91.50 / 197 / 411.80 | 2 / 2 / 3 / 4.40 | 0 / 0 / 1 / 1 | 0.24 / 0.11 / 0.34 / 0.39 | 0.03 / 0.01 / 0.09 / 0.17 | 207 / 99 / 356.50 / 901.40 | 5 / 1 / 21.50 / 26.00 | 153 / 105 / 231 / 433.40 | 773 / 497.50 / 1836.50 / 2559.20 | 4.18 / 2.92 / 9.09 / 12.19 | 1 / 1 / 1 / 1 | 1 / 1 / 4 / 14 | 21 % | 0 % | 5 % | 0 % | 95 % |
| ALL | 57 | 127 / 70 / 296 / 483.20 | 2 / 1 / 3 / 5.40 | 0 / 0 / 1 / 2 | 0.20 / 0.08 / 0.31 / 0.41 | 0.04 / 0.01 / 0.10 / 0.17 | 117 / 61 / 312 / 622.20 | 4 / 1 / 17 / 47.40 | 145 / 70 / 419 / 572.00 | 747 / 444 / 2059 / 3125.40 | 5.08 / 3.19 / 12.17 / 16 | 1 / 1 / 1 / 1 | 1 / 1 / 4 / 12 | 23 % | 5 % | 7 % | 2 % | 93 % |

### optimistic; the 900 real changes; code places only

| codebase | jobs | pieces | pieces >= 5 % of lines | pieces >= 5 % of places | largest share of lines | largest share of places | largest piece, lines | largest piece, places | places a job | lines a job | bound, 16 units | a piece, places (pooled) | a piece, lines (pooled) | share with 4+ pieces of >= 5 % lines | ... of >= 5 % places | largest piece > half of lines | ... > half of places | bound >= 2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | 240 | 3 / 2 / 5 / 14 | 3 / 2 / 4 / 6 | 3 / 2 / 5 / 8 | 0.57 / 0.38 / 0.80 / 1 | 0.33 / 0.20 / 0.50 / 1 | 10 / 4.75 / 19.25 / 32.20 | 1 / 1 / 1 / 1 | 3 / 2 / 5.25 / 14 | 18 / 8 / 41 / 80.30 | 1.76 / 1.25 / 2.63 / 4 | 1 / 1 / 1 / 1 | 1 / 1 / 3 / 11 | 32 % | 41 % | 55 % | 14 % | 45 % |
| hono | 278 | 2 / 1 / 5 / 10 | 2 / 1 / 4 / 5 | 2 / 1 / 4 / 7 | 0.75 / 0.44 / 1 / 1 | 0.50 / 0.25 / 1 / 1 | 5 / 2 / 13.75 / 31.30 | 1 / 1 / 1 / 1 | 2 / 1 / 5 / 10 | 9 / 3 / 22.75 / 85.10 | 1.33 / 1 / 2.25 / 3.77 | 1 / 1 / 1 / 1 | 1 / 1 / 6 / 14 | 26 % | 27 % | 64 % | 40 % | 36 % |
| core | 209 | 2 / 1 / 4 / 7 | 2 / 1 / 3 / 5 | 2 / 1 / 4 / 7 | 0.75 / 0.51 / 1 / 1 | 0.50 / 0.25 / 1 / 1 | 10 / 6 / 19 / 29.20 | 1 / 1 / 1 / 1 | 2 / 1 / 4 / 7 | 15 / 7 / 30 / 51.00 | 1.33 / 1 / 1.94 / 2.94 | 1 / 1 / 1 / 1 | 3 / 1 / 8 / 17 | 22 % | 27 % | 75 % | 36 % | 25 % |
| ALL | 727 | 3 / 1 / 5 / 10 | 2 / 1 / 4 / 5 | 2 / 1 / 4 / 7 | 0.67 / 0.44 / 1 / 1 | 0.33 / 0.20 / 1 / 1 | 8 / 4 / 17 / 31 | 1 / 1 / 1 / 1 | 3 / 1 / 5 / 10 | 13 / 5 / 32 / 70 | 1.50 / 1 / 2.29 / 3.50 | 1 / 1 / 1 / 1 | 1 / 1 / 5 / 13 | 27 % | 32 % | 64 % | 30 % | 36 % |

### optimistic; the 900 real changes; all places

| codebase | jobs | pieces | pieces >= 5 % of lines | pieces >= 5 % of places | largest share of lines | largest share of places | largest piece, lines | largest piece, places | places a job | lines a job | bound, 16 units | a piece, places (pooled) | a piece, lines (pooled) | share with 4+ pieces of >= 5 % lines | ... of >= 5 % places | largest piece > half of lines | ... > half of places | bound >= 2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | 300 | 5 / 3 / 9 / 22 | 4 / 3 / 5 / 7 | 4 / 3 / 6 / 11 | 0.40 / 0.25 / 0.57 / 0.76 | 0.20 / 0.12 / 0.33 / 0.33 | 11 / 3 / 24 / 38 | 1 / 1 / 1 / 1 | 5 / 3 / 9 / 22 | 25 / 12 / 52 / 99.10 | 2.50 / 1.75 / 4 / 7.08 | 1 / 1 / 1 / 1 | 1 / 1 / 2 / 10 | 50 % | 59 % | 31 % | 1 % | 69 % |
| hono | 300 | 6 / 3 / 12 / 29 | 3 / 2 / 5 / 8 | 4 / 2 / 7 / 11 | 0.47 / 0.28 / 0.76 / 0.96 | 0.25 / 0.17 / 0.50 / 0.80 | 21 / 10 / 43 / 94.50 | 2 / 1 / 4 / 7 | 7 / 4 / 14 / 34.10 | 47 / 23 / 94 / 287.80 | 2.12 / 1.31 / 3.61 / 5.88 | 1 / 1 / 1 / 1 | 1 / 1 / 5 / 15 | 44 % | 51 % | 45 % | 24 % | 55 % |
| core | 300 | 5 / 3 / 10 / 13 | 4 / 3 / 7 / 11.10 | 5 / 3 / 9 / 12 | 0.33 / 0.22 / 0.52 / 0.75 | 0.20 / 0.11 / 0.33 / 0.34 | 21 / 1 / 44 / 64 | 1 / 1 / 1 / 2.10 | 5 / 4 / 11 / 13 | 51.50 / 12 / 104 / 201.10 | 3 / 1.92 / 4.63 / 11 | 1 / 1 / 1 / 1 | 2 / 1 / 14.25 / 34 | 60 % | 71 % | 27 % | 5 % | 73 % |
| ALL | 900 | 5 / 3 / 10 / 19 | 4 / 3 / 5 / 8 | 4 / 3 / 7 / 12 | 0.40 / 0.25 / 0.60 / 0.85 | 0.25 / 0.13 / 0.33 / 0.52 | 17 / 6 / 36 / 62 | 1 / 1 / 1.25 / 4 | 6 / 4 / 11 / 22 | 39 / 15 / 84 / 177.20 | 2.50 / 1.67 / 4 / 8 | 1 / 1 / 1 / 1 | 1 / 1 / 5 / 17 | 51 % | 60 % | 34 % | 10 % | 66 % |

### safe; the 57 large jobs; code places only

| codebase | jobs | pieces | pieces >= 5 % of lines | pieces >= 5 % of places | largest share of lines | largest share of places | largest piece, lines | largest piece, places | places a job | lines a job | bound, 16 units | a piece, places (pooled) | a piece, lines (pooled) | share with 4+ pieces of >= 5 % lines | ... of >= 5 % places | largest piece > half of lines | ... > half of places | bound >= 2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | 19 | 61 / 26.50 / 142.50 / 236.60 | 1 / 1 / 2 / 2 | 1 / 1 / 1 / 1.20 | 0.69 / 0.30 / 0.81 / 0.82 | 0.40 / 0.17 / 0.58 / 0.60 | 273 / 98 / 1024.50 / 1419.60 | 33 / 10 / 73.50 / 111.20 | 77 / 60 / 221 / 453.20 | 517 / 258.50 / 1273 / 1762.20 | 1.46 / 1.24 / 3.29 / 16 | 1 / 1 / 1 / 1 | 1 / 1 / 1 / 4 | 0 % | 0 % | 63 % | 47 % | 37 % |
| hono | 19 | 64 / 35 / 149.50 / 276.60 | 1 / 1 / 2 / 3.20 | 1 / 1 / 1 / 2.40 | 0.55 / 0.33 / 0.67 / 0.76 | 0.23 / 0.16 / 0.30 / 0.37 | 310 / 119.50 / 670 / 743.00 | 20 / 8 / 52.50 / 79.20 | 92 / 53.50 / 201.50 / 333.40 | 470 / 327.50 / 1173 / 1384.00 | 1.81 / 1.49 / 3.09 / 5.93 | 1 / 1 / 1 / 1 | 1 / 1 / 3 / 7 | 11 % | 11 % | 58 % | 11 % | 42 % |
| core | 19 | 57 / 40 / 124.50 / 209.20 | 1 / 1 / 2 / 3.20 | 1 / 1 / 1 / 1 | 0.67 / 0.51 / 0.77 / 0.84 | 0.32 / 0.17 / 0.41 / 0.44 | 378 / 192.50 / 893.50 / 1089.80 | 30 / 6.50 / 53 / 81.80 | 105 / 48.50 / 177 / 271.20 | 652 / 420.50 / 1244.50 / 1452.80 | 1.50 / 1.30 / 1.98 / 4.40 | 1 / 1 / 1 / 1 | 1 / 1 / 2 / 5 | 11 % | 0 % | 74 % | 5 % | 26 % |
| ALL | 57 | 61 / 32 / 140 / 264.80 | 1 / 1 / 2 / 3 | 1 / 1 / 1 / 1.40 | 0.64 / 0.36 / 0.77 / 0.82 | 0.28 / 0.16 / 0.42 / 0.60 | 305 / 122 / 843 / 1105.40 | 24 / 7 / 55 / 90.60 | 92 / 53 / 217 / 348.80 | 517 / 317 / 1288 / 1620.80 | 1.57 / 1.30 / 2.80 / 5.36 | 1 / 1 / 1 / 1 | 1 / 1 / 2 / 6 | 7 % | 4 % | 65 % | 21 % | 35 % |

### safe; the 57 large jobs; all places

| codebase | jobs | pieces | pieces >= 5 % of lines | pieces >= 5 % of places | largest share of lines | largest share of places | largest piece, lines | largest piece, places | places a job | lines a job | bound, 16 units | a piece, places (pooled) | a piece, lines (pooled) | share with 4+ pieces of >= 5 % lines | ... of >= 5 % places | largest piece > half of lines | ... > half of places | bound >= 2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | 19 | 69 / 39.50 / 200.50 / 330.80 | 1 / 1 / 1.50 / 2 | 1 / 1 / 1 / 2 | 0.71 / 0.30 / 0.79 / 0.90 | 0.36 / 0.17 / 0.59 / 0.73 | 289 / 105.50 / 1554.50 / 1875.60 | 48 / 14 / 81 / 192.00 | 110 / 69.50 / 438.50 / 486.60 | 610 / 271.50 / 1911.50 / 2821 | 1.41 / 1.26 / 3.29 / 16 | 1 / 1 / 1 / 1 | 1 / 1 / 1 / 3 | 0 % | 0 % | 63 % | 37 % | 37 % |
| hono | 19 | 101 / 38 / 358 / 493 | 1 / 1 / 1.50 / 3.40 | 1 / 1 / 1 / 5.80 | 0.66 / 0.51 / 0.80 / 0.85 | 0.34 / 0.26 / 0.50 / 0.62 | 633 / 246 / 1774.50 / 2432.40 | 59 / 16.50 / 183.50 / 290.20 | 145 / 78 / 647 / 832.20 | 747 / 424 / 2756 / 3331.80 | 1.52 / 1.25 / 1.98 / 4.27 | 1 / 1 / 1 / 1 | 1 / 1 / 1 / 4 | 11 % | 16 % | 74 % | 21 % | 26 % |
| core | 19 | 112 / 52.50 / 147 / 267.60 | 1 / 1 / 2 / 2.20 | 1 / 1 / 1 / 1 | 0.70 / 0.43 / 0.86 / 0.87 | 0.32 / 0.12 / 0.46 / 0.53 | 555 / 250 / 1572 / 2148.20 | 57 / 7 / 81.50 / 99.60 | 153 / 105 / 231 / 433.40 | 773 / 497.50 / 1836.50 / 2559.20 | 1.42 / 1.17 / 2.34 / 5.24 | 1 / 1 / 1 / 1 | 1 / 1 / 1 / 5 | 5 % | 0 % | 68 % | 21 % | 32 % |
| ALL | 57 | 101 / 41 / 233 / 421.60 | 1 / 1 / 2 / 2 | 1 / 1 / 1 / 1.40 | 0.68 / 0.40 / 0.83 / 0.88 | 0.34 / 0.19 / 0.51 / 0.64 | 412 / 178 / 1593 / 2252.20 | 54 / 11 / 92 / 234 | 145 / 70 / 419 / 572.00 | 747 / 444 / 2059 / 3125.40 | 1.47 / 1.21 / 2.52 / 5.54 | 1 / 1 / 1 / 1 | 1 / 1 / 1 / 4 | 5 % | 5 % | 68 % | 26 % | 32 % |

### safe; the 900 real changes; code places only

| codebase | jobs | pieces | pieces >= 5 % of lines | pieces >= 5 % of places | largest share of lines | largest share of places | largest piece, lines | largest piece, places | places a job | lines a job | bound, 16 units | a piece, places (pooled) | a piece, lines (pooled) | share with 4+ pieces of >= 5 % lines | ... of >= 5 % places | largest piece > half of lines | ... > half of places | bound >= 2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | 240 | 2 / 1 / 3 / 7 | 2 / 1 / 2 / 4 | 2 / 1 / 3 / 5 | 0.90 / 0.66 / 1 / 1 | 0.67 / 0.50 / 1 / 1 | 15 / 6 / 33.25 / 60.30 | 2 / 1 / 4 / 8 | 3 / 2 / 5.25 / 14 | 18 / 8 / 41 / 80.30 | 1.11 / 1 / 1.51 / 2.34 | 1 / 1 / 1 / 1 | 1 / 1 / 2 / 11 | 12 % | 18 % | 84 % | 62 % | 16 % |
| hono | 278 | 2 / 1 / 3.75 / 8 | 1 / 1 / 2 / 4 | 1 / 1 / 3 / 5 | 0.94 / 0.60 / 1 / 1 | 0.71 / 0.38 / 1 / 1 | 6 / 2 / 15.75 / 55.60 | 1 / 1 / 2 / 4 | 2 / 1 / 5 / 10 | 9 / 3 / 22.75 / 85.10 | 1.06 / 1 / 1.67 / 2.32 | 1 / 1 / 1 / 1 | 1 / 1 / 5 / 13 | 12 % | 19 % | 78 % | 56 % | 22 % |
| core | 209 | 1 / 1 / 2 / 4 | 1 / 1 / 2 / 3 | 1 / 1 / 2 / 4 | 1 / 0.84 / 1 / 1 | 1 / 0.64 / 1 / 1 | 12 / 6 / 26 / 46 | 2 / 1 / 3 / 4 | 2 / 1 / 4 / 7 | 15 / 7 / 30 / 51.00 | 1 / 1 / 1.19 / 1.79 | 1 / 1 / 1 / 3 | 4 / 1 / 11 / 27 | 7 % | 14 % | 92 % | 79 % | 8 % |
| ALL | 727 | 2 / 1 / 3 / 7 | 1 / 1 / 2 / 4 | 2 / 1 / 3 / 5 | 0.95 / 0.69 / 1 / 1 | 0.75 / 0.50 / 1 / 1 | 10 / 4 / 26 / 53.80 | 1 / 1 / 3 / 5 | 3 / 1 / 5 / 10 | 13 / 5 / 32 / 70 | 1.05 / 1 / 1.45 / 2.13 | 1 / 1 / 1 / 2 | 1 / 1 / 4 / 15 | 10 % | 17 % | 84 % | 65 % | 16 % |

### safe; the 900 real changes; all places

| codebase | jobs | pieces | pieces >= 5 % of lines | pieces >= 5 % of places | largest share of lines | largest share of places | largest piece, lines | largest piece, places | places a job | lines a job | bound, 16 units | a piece, places (pooled) | a piece, lines (pooled) | share with 4+ pieces of >= 5 % lines | ... of >= 5 % places | largest piece > half of lines | ... > half of places | bound >= 2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| black | 300 | 3 / 2 / 6 / 18 | 2 / 1 / 4 / 6 | 3 / 1 / 5 / 7 | 0.73 / 0.33 / 0.94 / 1 | 0.50 / 0.25 / 0.75 / 1 | 16 / 4 / 41 / 83 | 2 / 1 / 4 / 8 | 5 / 3 / 9 / 22 | 25 / 12 / 52 / 99.10 | 1.37 / 1.06 / 3 / 5.26 | 1 / 1 / 1 / 1 | 1 / 1 / 2 / 7 | 28 % | 37 % | 63 % | 44 % | 37 % |
| hono | 300 | 3 / 2 / 6 / 17 | 1 / 1 / 2 / 4 | 2 / 1 / 3 / 6 | 0.94 / 0.77 / 1.00 / 1 | 0.73 / 0.50 / 0.95 / 1 | 40 / 17 / 83.50 / 199.30 | 4 / 2 / 8 / 19.10 | 7 / 4 / 14 / 34.10 | 47 / 23 / 94 / 287.80 | 1.06 / 1.00 / 1.29 / 2.65 | 1 / 1 / 1 / 1 | 1 / 1 / 1 / 7 | 11 % | 23 % | 86 % | 73 % | 14 % |
| core | 300 | 3 / 1 / 5 / 12 | 1 / 1 / 4 / 10.10 | 2 / 1 / 5 / 12 | 0.95 / 0.33 / 1 / 1 | 0.75 / 0.25 / 1 / 1 | 46.50 / 1 / 97.25 / 195.10 | 3 / 1 / 5 / 10 | 5 / 4 / 11 / 13 | 51.50 / 12 / 104 / 201.10 | 1.05 / 1 / 3.04 / 9 | 1 / 1 / 1 / 4 | 1 / 1 / 2 / 62 | 30 % | 38 % | 68 % | 61 % | 32 % |
| ALL | 900 | 3 / 2 / 6 / 13 | 1 / 1 / 3 / 6 | 2 / 1 / 4 / 8 | 0.89 / 0.45 / 1.00 / 1 | 0.67 / 0.30 / 0.94 / 1 | 32.50 / 7 / 75 / 155 | 3 / 1 / 6 / 11 | 6 / 4 / 11 / 22 | 39 / 15 / 84 / 177.20 | 1.12 / 1.00 / 2.23 / 5.01 | 1 / 1 / 1 / 1 | 1 / 1 / 2 / 9 | 23 % | 33 % | 72 % | 59 % | 28 % |

## The nine hour-long jobs of COUNT-LARGE (a plain session at 7 s a place and a 150 s start reaches an hour)

Selected by the same rule from `runs2/formula/large/apply.json`: 150 + 7 x places >= 3600 s. Found: 9 jobs (COUNT-LARGE says nine). Reading `optimistic`; in cells: pieces / pieces >= 5 % of lines / largest share of lines / largest share of places / bound at 16 units; for code places only, then all places. Piece sizes (places,lines), the five largest, are for all places.

| job | codebase | places | lines | code: pieces / 5 % pieces / largest lines / largest places / bound | all: same | five largest pieces, all places (places,lines) |
| --- | --- | --- | --- | --- | --- | --- |
| black-w3 | black | 536 | 2889 | 215 / 2 / 6 % / 2 % / 16 | 471 / 2 / 16 % / 9 % / 6.12 | (47,472) (5,213) (1,88) (1,79) (4,75) |
| black-pr01 | black | 493 | 5140 | 443 / 1 / 6 % / 1 % / 16 | 473 / 1 / 6 % / 1 % / 16 | (5,317) (1,184) (1,113) (4,110) (1,97) |
| hono-w1 | hono | 675 | 2531 | 315 / 1 / 7 % / 1 % / 15.09 | 672 / 0 / 3 % / 1 % / 16 | (1,88) (1,57) (1,54) (1,42) (1,29) |
| hono-w2 | hono | 766 | 3055 | 282 / 2 / 9 % / 1 % / 11.05 | 585 / 2 / 36 % / 16 % / 2.80 | (125,1091) (17,210) (14,121) (1,72) (5,71) |
| hono-w3 | hono | 668 | 2981 | 165 / 3 / 7 % / 2 % / 14.79 | 418 / 4 / 31 % / 18 % / 3.21 | (119,929) (30,252) (48,236) (44,189) (1,71) |
| hono-w5 | hono | 1371 | 3231 | 391 / 0 / 4 % / 1 % / 16 | 1340 / 0 / 2 % / 1 % / 16 | (1,76) (3,63) (5,55) (3,51) (2,42) |
| hono-pr02 | hono | 626 | 3735 | 167 / 0 / 3 % / 1 % / 16 | 626 / 0 / 1 % / 0 % / 16 | (1,51) (1,49) (1,44) (1,44) (1,38) |
| hono-pr01 | hono | 1097 | 7014 | 400 / 0 / 4 % / 0 % / 16 | 1097 / 0 / 2 % / 0 % / 16 | (1,117) (1,78) (1,72) (1,66) (1,65) |
| core-w2 | core | 510 | 3736 | 235 / 2 / 10 % / 4 % / 9.63 | 482 / 1 / 10 % / 4 % / 9.70 | (19,385) (1,139) (9,123) (1,114) (3,51) |

The nine, code places: median pieces >= 5 % of lines 1; median largest share of lines 6 %; share with 4 or more such pieces 0 % (0 of 9); largest piece over half 0 %; median bound 16.

The nine, all places: median pieces >= 5 % of lines 1; median largest share of lines 6 %; share with 4 or more such pieces 11 % (1 of 9); largest piece over half 0 %; median bound 16.
The nine under `safe`, code: median pieces >= 5 % 1; median largest share of lines 63 %; 4 or more: 0 of 9.
The nine under `safe`, all: median pieces >= 5 % 1; median largest share of lines 75 %; 4 or more: 0 of 9.

## What could not be counted, and limits

- The count is on recorded links as `records.jsonl` holds them; links the recording program could not resolve (its `unknown` counts: unresolved calls, parse errors, files without index) are absent, so pieces may be more separated than the code truly allows. Under `optimistic` this is the loosest case; `safe` only partly closes it.
- The 57 large jobs: 57 records were counted by the earlier program; no job was left out here. Jobs of the nine are those the formula's 7 s a place rate puts at an hour; the real hour of a plain session is unmeasured (COUNT-LARGE says so).
- Pieces are of places already changed by the job (the 57 are real pull requests or windows of history on three codebases: Black, Hono, Vue core). Nothing on other codebases or on jobs written fresh from a request. A piece is a group of places tied by links; whether a head could write the outlines that cross them (D243 seams) was not tested; the cost of seams is not counted.
- Tests and settings places are in the all-places view; the units design may treat them differently.
- One reading is the main one; the choice of `optimistic` over `safe` moves figures, shown in both blocks.

DONE