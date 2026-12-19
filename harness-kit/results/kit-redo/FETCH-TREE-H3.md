# FETCH-TREE-H3 (barnes-hut, database), 2026-12-07
Folders under C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\ ; each field has a MANIFEST.md. All PDFs checked: end with %%EOF.
Route notes: ifa.hawaii.edu, thesis.library.caltech.edu, vis.pku.edu.cn timed out on connect (000, three tries, not a bot check). Used web.archive.org for the Barnes guide and thesis.caltech.edu for the thesis. vldb.org returned 403 (stopped on that host); core.ac.uk returned 403 (stopped).

## barnes-hut
- BH-1 guide: GOT barnes-treecode-guide (guide html 56,798 B, text 45 K chars; plus treegrav.c, treeload.c, treedefs.h pages, code, via Internet Archive copy of 2020-06-24). Barnes and Hut 1986: NOT got. Only open copy found is a course copy at vis.pku.edu.cn (connect timeout twice). Needs the owner: https://doi.org/10.1038/324446a0 ; retry link https://vis.pku.edu.cn/course/visclass_f25/material/A_hierarchical_O(N log N)_force_calculation_algorithm.pdf
- BH-2 Salmon and Warren 1994 "Skeletons from the treecode closet" (doi 10.1006/jcph.1994.1050): NOT got. Searches found only core.ac.uk/download/71170965.pdf (403, bot check) and paywalled listings. Needs the owner.
- BH-3 salmon1991-thesis: GOT, 10,018,418 B, 483 K chars (full length checked against Content-Length).
- BH-4/5: GOT gadget2-springel2005 (159 K chars), dehnen2002 (40 K), dehnen2014 (95 K), plus extras: trenti-hut2008-nbody-review, makino-etal2006-blocktimesteps (block/individual time steps), barnes2026-treecode2 (Barnes 2026, opening criteria).
- FMM / error control course notes: GOT beatson-greengard-fmm-short-course, fmm-encyclopedia-2012, bindel-cs5220-f11-lec23, bindel-cs5220-s10-lec21, umd-astr415-class21-treecodes.
- Caveat: formulas in the astro papers and Beatson-Greengard are garbled in text; originals kept.

## database
- DB-7, DB-10: GOT cmu15445-f26-notes-15-optimization1, -16-optimization2, -21-multiversioning (schedule has no note 18; multiversioning is note 21).
- DB-4: GOT oneil1993-lruk, megiddo-modha2003-arc. 2Q (Johnson, Shasha 1994): NOT got; only vldb.org/conf/1994/P439.PDF (403). Needs the owner.
- DB-3: GOT denning1968-working-set. denning1980-working-sets-past-present: original got (2.4 MB) but it is a scan with no text layer, text.txt is empty; no OCR tool here. Needs OCR.
- DB-5: GOT bender2015-b-epsilon-trees-login, oneil1996-lsm-tree, arge1996-buffer-tree-brics-rs-96-28 (earlier version of Algorithmica 2003 paper; the 2003 version is Springer only), arge-buffer-tree-dartmouth-handout, arge-buffer-tree-au-slides.
- DB-9: Graefe 2011 "Modern B-tree techniques" (doi 10.1561/1900000028): NOT got; only the publisher (priced), no open author copy found. Needs the owner. Bayer and Unterauer 1977 (doi 10.1145/320521.320530): NOT got, no open copy found; needs the owner. Extra got: comer1979-ubiquitous-btree (discusses prefix B-trees).
- DB-8: GOT guttman1984-rtrees (Princeton course copy; scan with OCR layer, 30 K chars, may be garbled), duke-cps216-index-notes-part2 (little text layer), itu-blg341-lecture14-spatial, freiburg-infosys-multidim-indexing, cornell-cs432-2006-spatialdb.
Text files folded with fold -s -w 200 (max line 200); the pdftotext raw mode (not -layout) was used to avoid column interleaving, except the three CMU notes and the Hawaii html (tag-stripped).
