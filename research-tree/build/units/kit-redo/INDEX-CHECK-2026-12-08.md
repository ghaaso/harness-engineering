# Index check, 8 December 2026: does each index list every unread text with what it is and why it was fetched

Checked at about 22:40 on 8 December 2026 (Sonnet, read kind). Root of the texts:
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\`. A text = a folder holding `text.txt` /
`text.squeezed.txt` / a PDF / the pages of a documentation site, or a repository archive `.zip`. "Read" = the index, or
a field account, or the part-B index says it was read (a partly read text counts as read). A row is "complete" when it
gives (a) the path, (b) what it is (author, year, kind) and (c) what it was fetched for. Method: every folder under
`genetics\`, `chemistry\`, `published-systems\` (and its `repos\`), `kit\`, `tree\` was listed and looked up by name in
its index, then its row was read. Not touched: `SOURCES-INDEX-GENETICS-B.md`, `SOURCES-INDEX-TREE-B.md`, every
`FIELD-*.md` and `FETCH-*-STATE.md`.

## Counts

| index | texts on disk | read | unread | unread rows already complete | rows added or completed by this check |
|---|---|---|---|---|---|
| `SOURCES-INDEX.md` (genetics 13, chemistry 23, published systems 36 folders + 16 archives) | 88 | 59 | 29 | 1 | 28 (16 text rows, 12 archive rows) |
| `SOURCES-INDEX-TREE.md` (nine fields) | 81 | 23 | 58 | 0 | 58 |
| `SOURCES-INDEX-KIT.md` (new root: A 13, B 6, C 3, D 11 folders) | 33 | 14 | 19 | 18 | 1 added; 4 paths repaired |

Read, by field, for `SOURCES-INDEX.md`: chemistry 21 of 23; genetics 11 of 13 (six of these are marked "not read" in
`SOURCES-INDEX.md` itself and were read since by the genetics reader B, per `SOURCES-INDEX-GENETICS-B.md`;
`courtot2018-dormant-origins` is read to line 300 of 601 only); published systems 23 of 36 folders and 4 of 16
archives (fireworks, toil, VFVS, fah-client-bastet). For the tree: the 23 read are the 18 with entries in part 2 of
`SOURCES-INDEX-TREE.md` (two of mushroom-body, three of dentate-ca3, one of grid-cells, three of hippocampus-cortex,
seven of database, two of barnes-hut) and the five in `SOURCES-INDEX-TREE-B.md` (`frank2002-book` chapters 4 and 6
only, `mayer2015-arxiv` appendices, `mayer2019-pnas`, `mirny-dekker-2021`, `dekker-mirny-2024` two sections). The
tree readers of part B were still writing when this was checked: texts they read afterwards will move from
unread to read, and the rows added here for them stay correct as descriptions.

Why the unread rows were not complete: in `SOURCES-INDEX.md` the published-systems table has a level column but no
column for what each was fetched for, and the chemistry and genetics rows give "level; why the scope fits" only for the
read texts; in `SOURCES-INDEX-TREE.md` part 1 every row is folder, size and "not yet", so none of the 58 had (b) or (c);
in `SOURCES-INDEX-KIT.md` the "Fetched in this round" tables carry (a), (b), (c) for every unread text except one.

## What was changed

### `SOURCES-INDEX-KIT.md`
- Paths repaired in four rows, by script (a tab stood where `\t` of `\taskvine` and `\text.txt` had been, and in one row
  every backslash was missing): A15 now `A\cromwell-cache\text.txt`; A1 `A-labsched\taskvine\`; A2
  `A-labsched\workqueue\manual.txt` (the original read `A-labschedworkqueuemanual.txt`, with no separator at all);
  A9 `A\aiida-engine\text.txt`. No tab character is left in the file.
- One row added, after the D15 chapter 13 row: **D3**, Gershwin, "Manufacturing Systems Engineering" (1994), front pages
  v-x only, `D-learning\D3-gershwin-mse\pagesv-x.ps`, 72,929 bytes. Source: `D-learning\MANIFEST.md` ("Got" and
  "Not open"). Purpose cell reads "purpose not recorded in the manifest".

### `SOURCES-INDEX.md` (new last section "Unread texts: what each is and what it was fetched for")
Rows added, 16 texts:
- chemistry: `c3-skogestad-2004-chapter` (C3 extra; scanned, no text layer).
- genetics: `cellres2008-fidelity` (G12b; abstract and references only); `arxiv-2305.05656-dna-storage-coverage` (G2, G3).
- published systems, group P2: `ai-crispr-gpt`, `ai-chemcrow`, `ai-coscientist-2023`, `ai-el-agente`, `ai-aviary`,
  `ai-paperqa2`, `lab-chemos`, `lab-a-lab`; group P3: `plan-aizynthfinder`; group P1: `aiida-2015`, `aiida-2020`,
  `parabricks-pmc10230726`, `adam-avocado-2015`.
Titles and authors in these rows were taken from the head of each text, marked "from the text"; purposes from
`LOST-INVENTORY.md` rows G2, G3, G12, C3, P1, P2, P3 and `_found-C.md`, `_found-D.md`. Rows added, 12 source archives
(`repos\adam`, `halvade`, `aiida-core`, `Biomni`, `BioDiscoveryAgent`, `virtual-lab`, `chemcrow-public`, `coscientist`,
`paper-qa`, `aviary`, `robin`, `aizynthfinder`): owner and branch, bytes and files from the manifest. The record gives a
purpose only for the group, never for one archive; the section says so. Already complete and left alone:
`merrifield-nobel` (author, year, kind, why).

### `SOURCES-INDEX-TREE.md` (new last section "Part 3")
58 rows, one per unread text, in nine small tables by field: barnes-hut 11, chromatin 5, grid-cells 5,
hippocampus-cortex 3, mushroom-body 1, database 11, immune 11, vessels 11 (dentate-ca3 has none unread). What it is:
from each field's `MANIFEST.md`. Fetched for: the lost-item id of `LOST-INVENTORY-TREE.md`, as the helpers' records
`FETCH-TREE-H1.md`, `H2`, `H3` tie each text to it. Where a helper names a group but not an item (the five FMM and
course notes of barnes-hut; `trenti-hut2008-nbody-review`; the two immunodominance reviews), the cell says "item not
recorded".

## What could not be matched or is not settled
- `SOURCES-INDEX.md` still carries, above my section, six genetics rows marked "not read" that
  `SOURCES-INDEX-GENETICS-B.md` shows read. I did not edit them: a reader is writing the B file. A designer should take
  the B file as the later word.
- `SOURCES-INDEX-GENETICS-B.md` lists `courtot2018-dormant-origins` lines 300 to 601 unread and the earlier-round T4 page
  (`kit-arch-2026-12-01\E\immune-kaiser-t4`) unread; the T4 page is not under the root checked here.
- No text layer on disk, so unreadable until rendered as pictures: `chemistry\c3-skogestad-2004-chapter`,
  `tree\database\denning1980-working-sets-past-present`, `tree\immune\perelson-weisbuch-sfi-wp`. Body missing:
  `genetics\cellres2008-fidelity` (abstract and references only). `merrifield-nobel` has letters split by spaces.
  `tree\vessels\murray1926-I` holds only a 1.8 KB challenge page: not a text, counted as unread.
- Purposes the records do not state: all of D3's; the single purpose of any one source archive; which lost item the
  FMM and course notes of barnes-hut and `trenti-hut2008-nbody-review` serve; the second `aiida` and `adam-avocado-2015`
  purposes are the group's (P1), from the inventory, not a per-text reason.
- Outside the root checked, and so not counted: the "On disk, still to be read (old root)" table in
  `SOURCES-INDEX-KIT.md` (texts in `kit-arch-2026-12-01`); it is out of date, since most of its rows (B2, B5, A5 to A9,
  A13, A14, D7, D8, D17) are read in the first table of the same file. The fields-C-and-D and fields-A-and-B tables there
  also still say "none read yet" for texts the first table records as read. Part 1b of `SOURCES-INDEX-TREE.md` (round-2
  texts under `research-tree/build/teaching/context-tree/`). `published-systems\_download-log.txt` is a log, not a text.
- In the kit index, A2 had "factory man page not read" in its read cell and a separate A2 (rest) row marking it whole:
  I left both.

Done: every unread text on disk in the three indexes (`SOURCES-INDEX.md`, `SOURCES-INDEX-TREE.md`, `SOURCES-INDEX-KIT.md`)
now has a row with its path, what it is and what it was fetched for, or the words "purpose not recorded"; the four kit
paths are repaired.
