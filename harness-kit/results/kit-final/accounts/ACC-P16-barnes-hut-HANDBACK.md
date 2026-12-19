# Hand-back P16 (Barnes-Hut tree code and relatives), step 2 of the kit-final round, 2026-12-10

Account: `research-tree/build/units/kit-final/accounts/ACC-P16-barnes-hut.md` (48 entries, P16-1 to P16-48).

## Texts read

| id | key | lines | read | entries |
|---|---|---|---|---|
| X-112 | barnes2026-treecode2 | text.txt 2649 | whole, 1-2649 | 19 |
| X-117 | dehnen2014 | text.txt 3373; UTF-8 copy 3166 | text.txt 1-500, then the UTF-8 copy whole, 1-3166 | 17 |
| X-116 | dehnen2002 | text.txt 1080; UTF-8 copy 982 | UTF-8 copy whole, 1-982 | 12 |

UTF-8 copies made with `pdftotext -enc UTF-8` into `accounts/plain/` (barnes2026-treecode2.utf8.txt,
dehnen2014.utf8.txt, dehnen2002.utf8.txt), because the `text.txt` copies drop Greek letters and signs.

## What could not be done

- Barnes 2026: the italic letters of the formulas (theta, N, d, l, delta, eps) are lost in both plain copies; laws are
  written with the lost letter in brackets where the sentence names it. Eq. 4, 6 and 7 (softened quadrupole) cannot be
  recovered in full from the copies.
- Dehnen 2002 Table 1: the interaction-count columns lose their alignment in the copy; only N and N_cells are copied.
- In both Dehnen texts the signs "<~" and ">~" are lost; written as `[<~]`, `[>~]` where the sentence needs one. The
  root sign of Dehnen 2014 eq. 69 may be lost.
- Dehnen 2002 was fetched for BH-4 (tree update) and BH-5 (individual steps) and holds neither; Dehnen 2014 holds
  forces for active subsets under block steps and names tree recycling only as untested.
- No figures were read as pictures; figure values come from the copy's text and captions only.

DONE P16 texts=3 entries=48
