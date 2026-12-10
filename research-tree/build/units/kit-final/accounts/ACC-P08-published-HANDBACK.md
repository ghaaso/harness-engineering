# Hand-back of reader P08 (step 2, kit's final-design round, 10 December 2026)

Account: `research-tree/build/units/kit-final/accounts/ACC-P08-published.md`. Field: published, engineered systems.

## Texts read

| id | key | plain copy | lines | read | entries |
|---|---|---|---|---|---|
| X-074 | adam-avocado-2015 | `research-runs/kit-redo-2026-12-07/published-systems/adam-avocado-2015/text.txt` | 2263 | 1 to 2263, whole, in order | 24 (P08-1 to P08-24) |
| X-088 | aiida-2020 | `research-runs/kit-redo-2026-12-07/published-systems/aiida-2020/text.txt` | 1397 | 1 to 1397, whole, in order | 26 (P08-25 to P08-50) |

Both bibliographies were read as lists; no entry comes from them.

## Against the field account

- X-074: `FIELD-PUBLISHED-SYSTEMS.md` entry C4 already holds ADAM from the 2013 report and the 2015 paper. Ten entries
  carry C4's names and add only what C4 lacks; the rest (avocado's indexed de Bruijn graph, the finite state machine
  walk, the window over observations, the log-space genotype model, the three stage algorithms, the per-stage table at
  1, 32, 64 and 128 nodes) are new. One difference is recorded: this text attributes the 5,000 differing BQSR bases to
  overlapping paired reads, where C4 has "a sort order invariant".
- X-088: the field account has no AiiDA entry; all 26 entries are new.

## What could not be done

- X-074 Table 4.1 (lines 1781 to 1803): the row labels of the legacy tools are separated from their rows in the plain
  copy, and `pdftotext -layout` on the PDF page gives the same text. The figures are copied; which legacy row is which
  tool (other than the GATK row, by its columns) is not given. Some equation symbols (2.2 to 2.8, 3.2 to 3.8) are partly
  lost in extraction; they are copied with that noted.
- X-088: the two columns are interleaved in the plain copy, so line ranges hold lines of both columns; bar labels of
  Figures 6 to 8 cannot be assigned to bars from the plain copy. Only the figures stated in words are relied on.
- No safety stop, no text left unread.

DONE P08 texts=2 entries=50
