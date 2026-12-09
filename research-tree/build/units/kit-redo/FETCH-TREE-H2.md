# FETCH-TREE-H2: record of helper H2 (collect, Sonnet), 2026-12-07
Fields: chromatin, immune, vessels. Folders under `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\<field>\<source>\` with `orig.*` and `text.txt`; each field has a `MANIFEST.md` (bytes, characters, licence line, how got).
Method: curl --ssl-no-revoke; pdftotext -layout; PMC and LibreTexts pages as HTML with tags stripped by a script (paragraphs kept whole; spot-checked); folded at 200. WebSearch used for locating only, with public titles.
Skipped (biology rule): MIT 6.047 chapter 22 sections 22.3.1-22.3.2 (bench methods) cut out of `text-ch22-chromatin-interactions.txt`; the rest of that 43 MB compiled book not extracted. Saarland slide 3 holds a short description of the contact-capture steps, left in the text (noted, not removed). The reviews and papers were stored whole (no protocol sections seen; not read).

## chromatin
- CH-1: GOT, open route: `libretexts-jakubowski-23.03-chromosome-packaging` (63,061 chars, CC BY-SA, Jakubowski and Flatt, not OpenStax) and `libretexts-bergtrom-8.04-genes-chromatin` (17,333 chars, CC BY). Both are one LibreTexts page each, not whole chapters (23.01-23.02 of Jakubowski are on genome mapping and transposons, 8.01-8.03 and 8.05 of Bergtrom not fetched). The Alberts chapter: NEEDS THE OWNER, not requested: Molecular Biology of the Cell 4th ed., chapter 4, NCBI Bookshelf https://www.ncbi.nlm.nih.gov/books/NBK21054/
- CH-2: GOT: `mit-6047-compiled` (original 43.5 MB; `text-ch22-chromatin-interactions.txt` 28,409 chars, lamina and Hi-C contacts, chromosome territories, compartments) and `saarland-hic-v7` (25,165 chars, Hi-C, biases and correction). MIT 7.91J not fetched. 6.047 Fall 2015 slides page marks the 3D-chromatin lecture slides unavailable (not fetched).
- CH-3: GOT: `dekker-mirny-2024` (175,865 chars, Cell 2024), `mirny-dekker-2021` (95,336, 2022), `mirny-imakaev-abdennur-2019` (63,475; 2019, not after 2019, extra). No Fudenberg review after 2019 found by the search.
- CH-R: no separate tabulating text; the three reviews above are the candidates (they give loop and domain sizes in the text; not checked for a table).

## immune
- IM-1: GOT: `frank2002-book`, whole book from the author's own link (stevefrank.org/antiVar/antiVarCut.pdf), 2,305,735 bytes, 862,745 chars. Chapters not split out.
- IM-2: Janeway: NEEDS THE OWNER (NCBI Bookshelf, not requested; book page https://www.ncbi.nlm.nih.gov/books/NBK10757/ for the 5th edition). Open route GOT: MIT OCW HST.176 Fall 2005, seven files `mit-hst176-*` (memory and death x2, B lymphocytes, B-lymphocyte tolerance slides, lymphocyte activation slides, T lymphocytes, apoptosis; 13.7k-52.9k chars each). No self-tolerance-only or germinal-centre-only note found.
- IM-3: GOT: `mayer2015-arxiv` (arXiv 1407.6888, 2,426,398 bytes, 94,686 chars, with appendices).
- IM-5: PART: `perelson-weisbuch-sfi-wp`, SFI working paper 95-06-056 (earlier form, 4,507,311 bytes). It is a scan: text.txt holds only 1,241 chars (title page). Needs page pictures (Windows.Data.Pdf). The 1997 Rev Mod Phys version: not got (APS, paywalled; not requested).
- IM-6: GOT: `mayer2019-pnas` (63,664 chars, PMC), `arxiv-1910.13357-antibody-repertoire-least-damage` (138,026 chars; diversity against self-reactivity, "least damage"). A 2020 bioRxiv preprint on host/parasite signature overlap: bioRxiv returned 403 (bot check), stopped on that host; link https://www.biorxiv.org/content/biorxiv/early/2020/10/16/2020.10.12.335620.full.pdf (needs the owner).
- Immunodominance review: GOT: `immunodominance-cd4-2015` (41,494 chars) and `immunodominance-cd8-2021` (55,481 chars, SARS-CoV-2 focus). Not a general review; the Yewdell 2006 Immunity review was not found open.

## vessels
- VB-1: PART. `duke-cv-notes` fetched (82,633 bytes, 18,645 chars) but it holds NO tier table (prose and a pressure list only). `umd-fisher-lecture6` (Fisher, Maryland, adapted from Guyton and Hall, (c) author, openly posted; 93,433 chars): the tier table comes out scrambled and has only area and velocity, no number, radius, pressure columns. Also `secomb-hemodynamics-2016` (160,137 chars): vessel counts and geometry by class are in its Figure 8 (not in text). No open text with the full five-column table found. Guyton copies on other hosts (tsmu.edu, uomustansiriyah.edu.iq) not used (copies of a commercial textbook).
- VB-2: NOT GOT, NEEDS THE OWNER. Murray 1926 I (PNAS 12:207, PMC1084489), II (PNAS 12:299, PMC1084544), branching angle (J Gen Physiol 9:835, PMC2140901). Tried: europepmc.org render backend 403; pmc.ncbi.nlm.nih.gov PDF returns a proof-of-work challenge page (bot check); pnas.org 403; rupress.org 403. Links: https://pmc.ncbi.nlm.nih.gov/articles/PMC1084489/ , .../PMC1084544/ , .../PMC2140901/ (scanned pages).
- VB-3: GOT: `keelan-hague-2020` (arXiv 2007.07039, 725,697 bytes, 47,361 chars), `huo-kassab-2011` (46,053 chars), `savage-deeds-fontana-2008` (118,628 chars).
- VB-4: GOT: `pries-secomb-shear-adaptation` (46,140 chars, 2008, the model), `pries-secomb-physiology` (57,597, 2014).
- VB-5: GOT: `vessel-pruning-remodeling-2023` (78,164 chars) and `capillary-pruning-2020` (140,573). Cost of building a vessel as such: not found separately.
- VB-R: see VB-1.

Hosts that stopped me: europepmc.org render (403), PMC PDF endpoint (proof-of-work), pnas.org, rupress.org, biorxiv.org (403). PMC HTML article pages, arXiv export, LibreTexts, OCW answered normally.
