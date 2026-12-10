# ACC-O6 hand-back (reader O6, step 2 of the kit's final-design round, 10 December 2026)

Files written (all in `research-tree/build/units/kit-final/accounts/`): ACC-O6-chemistry.md, ACC-O6-barnes-hut.md,
ACC-O6-grid-cells.md, ACC-O6-mushroom-body.md, ACC-O6-immune.md; one plain copy made, `plain/gridcells-wei2015-appendix1.txt`
(Wei 2015 appendix 1, from `src.xml`, 91 lines).

| id | text | lines read | entries |
|---|---|---|---|
| X-046 | 11-03.txt (cascade) | 38-208 of 207 (+1 unterminated) | 9 (O6-1 to O6-10; O6-8 only notes K15 already holds the failure item) |
| X-044 | 11-01.txt (feedback) | 38-121; the `?` part judged inside C14 and read whole | 6 (O6-11 to O6-16) |
| X-024 | debottlenecking, text.squeezed.txt | 225-316 of 370 | 5 (O6-17 to O6-21) |
| X-025 | IEC 61511 / LOPA, text.squeezed.txt | 165-626 of 646 | 9 (O6-22 to O6-30; O6-31 is a boundary note) |
| X-111 | treedefs.h, treeload.c, treegrav.c | 123 + 319 + 268, whole | 14 |
| X-197 | Wei 2015, text.full.txt + appendix copy | 131-240 of 240; appendix 1-91 | 11 |
| X-198 | Litwin-Kumar 2017, text.full.txt | 1082-1745 of 1784 | 14 |
| X-168 | Mayer 2015 arXiv | headings and opening lines of 1-470 | 0 |

What was not done, and why:
- X-168 lines 1-470: the main text, outside the purpose (IM-3: the appendices, where the optimum is derived); read in
  round 2 from the published copy. One line in ACC-O6-immune.md. References 976-1055 not opened (class R).
- Reference lists of X-024 (316-371) and X-025 (626-647) not read (class R); X-198 lines 1746-1784 (acknowledgements,
  footnotes) not read.
- X-024's replication-count formula (Law and Kelton) has lost its symbols in the text layer; pdftoppm is not on this
  machine, so the page was not rendered. Only the surviving fragments and the variable roles are written.
- X-025's exponents lost their minus signs and its tables 3, 6 and 7 are interleaved; readings are marked "(read as)".
  The text's 10^-2 and 10^-5 for the compressor do not match its table 6; both written as printed.
- X-197 and X-198: no file named in the rows; identified as stated at the head of each account (prefix check for Wei;
  headings for Litwin-Kumar).
- No safety stop occurred. Laboratory detail in X-044's examples (reagents) left out under rule 6.

DONE O6 texts=8 entries=68
