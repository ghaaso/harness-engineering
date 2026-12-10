# Hand-back of reader P36 (the branching of blood vessels), 10 December 2026

Account: `research-tree/build/units/kit-final/accounts/ACC-P36-vessels.md` (76 entries, P36-1 to P36-76).

## Texts read (each whole, first line to last)

| id | key | lines (wc of text.txt) | entries |
|---|---|---|---|
| X-182 | duke-cv-notes | 346 | 11 |
| X-190 | umd-fisher-lecture6 | 2097 | 28 |
| X-191 | vessel-pruning-remodeling-2023 | 782 | 14 |
| X-184 | keelan-hague-2020 | 735 | 8 |
| X-187 | pries-secomb-shear-adaptation | 493 | 9 |
| X-183 | huo-kassab-2011 | 1178 (last line 1179 has no newline) | 6 |

No existing account of this field (`kit-redo/FIELD-*.md` has none), so rule 2 did not apply; all entries are new.

## What could not be done, or was done in part

- X-183 huo-kassab-2011: every displayed equation ((2.1)-(2.5), appendices A, B, C, the relative-error formula) is an
  image in `orig.html` and absent from the plain copy; the images are not on disk and were not fetched. The exponents
  are taken from Table 3 and the prose (3, 1, 0.43, 2.33, 0.78); the full formulas, the cost function (C 1) and the
  resistance law (C 2) are not in the account.
- X-184 keelan-hague-2020: the given plain copy drops all Greek letters. A UTF-8 copy was made with
  `pdftotext -enc UTF-8 -layout` into `accounts/plain/keelan-hague-2020.utf8.txt` (same 735 lines, same numbering);
  relation signs such as "<~" and one "!=" are lost in both copies, and Table 1's columns are offset by one row.
- X-190 umd-fisher-lecture6: the plain copy loses the figures (Guyton and Hall plots, caption only) and scrambles the
  cross-section/velocity table, the Reynolds table, the permeability table and the Starling force lists (figures one
  row off their names). The entries give the figures in the order they stand and say so; the tier of each velocity in
  the first table cannot be read.
- X-182 duke-cv-notes: the Poiseuille formula and the net-filtration formula lose eta, pi and the oncotic symbol in the
  plain copy; noted in the entries.
- X-191: molecular pathways written only as signals that organise remodeling; no laboratory procedure written. The
  platform's safety check did not stop any part.

DONE P36 texts=6 entries=76
