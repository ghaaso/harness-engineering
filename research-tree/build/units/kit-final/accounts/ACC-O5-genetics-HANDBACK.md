# ACC-O5-genetics: hand-back (reader O5, step 2 of the kit's final-design round, 10 December 2026)

Account: `research-tree/build/units/kit-final/accounts/ACC-O5-genetics.md`.

## Texts read (line numbers of `text.squeezed.txt`, the numbering of STEP2-PARTLY-READ.jsonl and FIELD-GENETICS.md)

| id | key | lines in copy | read now | entries |
|---|---|---|---|---|
| X-006 | arxiv-2501.12274-dna-storage-random-access | 1069 | 131-998 (868) | O5-1 to O5-10 (10) |
| X-008 | arxiv-1504.02494-proofreading-thermodynamics | 766 | 171-722 (552) | O5-11 to O5-18 (8) |
| X-007 | arxiv-1004.5587-coverage-statistics | 354 | 181-293 (113) | O5-19 to O5-22 (4) |

All segments of class I and ? in the packet's rows were read whole, in order. Segments of class R (reference lists,
acknowledgements: X-006 999-1069, X-008 723-766, X-007 294-354) were not read.

## What could not be done, or was done differently

- The squeezed copies are Latin-1 and lose Greek letters, roots and fraction bars. UTF-8 copies were made with
  `pdftotext -enc UTF-8` into `accounts/plain/<key>.utf8.txt` and consulted for symbols only; places stay in squeezed
  line numbers. Several formulas are flattened in both copies; the account gives them as far as they read and marks
  "(flattened)" or "(reader's reading)": X-006 equation 7 (coefficient of the optimal share), Lemma 5 and the exact
  k = 3 limit of [6] (rational functions of α), the first lower bound on Tq(n, k); X-007 the explicit solution of
  Example 3.2.1.
- Figures did not come through as images; their parameter values and axis ranges are taken from captions and tick
  labels.
- No laboratory procedure was in the read parts; no safety stop occurred.

DONE O5 texts=3 entries=22
