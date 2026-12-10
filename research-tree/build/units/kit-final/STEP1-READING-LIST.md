# Step 1: every fetched text, its state, and the reading list (J1, 10 December 2026)

One row per text in `STEP1-TEXTS.jsonl` (365 rows). Built from the four U readers' 446 rows, the disk listing D1 (595 files) and the map.

## How the rows were made

- A text is what an index row names: a folder under the texts root (`research-runs\kit-redo-2026-12-07\`), a named file inside a documentation folder (U4 kept one row per index entry), a text in an earlier round's folder (`kit-arch-2026-12-01` and others), or a group row of the earlier round under `research-tree\build\teaching\context-tree\`.
- Doubles merged: 81 pairs, every one a tree text named both by U2 (`SOURCES-INDEX-TREE.md`) and by U3 (the manifests, index B), matched by the folder on disk. No other text is named twice by key or path across the U files.
- On disk: checked against D1 for the texts root (a folder is on disk when D1 lists files in it); for earlier rounds' folders by a stat of the path the index gives (no file opened). Rows whose index gives only a pattern (`gridcells-*`) or no name are marked so.
- Size: characters of one copy. Where a folder holds `text.txt` (or `text-full.txt`) that file alone counts; the squeezed copy, the archive listing, the source note and the manifests never count; a PDF counts only where no plain copy exists. For a documentation folder whose index row names files, the named files count. Tokens = characters / 4. Archives (16 `.zip` under `published-systems\repos\`) are never unpacked: their members are counted (D1 `entries`), their text is not.
- State: one of read in full; read in part (with the part); unread; not had. Where two U rows give a state and one is silent, the stated value is kept. Where one reader saw two files that differ, its own settlement is kept: it is in each case the later file (listed in `STEP1-MAP.md` (f)). Where no file records a reading of a text on disk (`not said`), the text counts unread: 4 texts.
- `tree\vessels\murray1926-I` holds one PDF of 1,817 bytes with no text layer (a challenge page; INDEX-CHECK line 77): counted not had, not unread.
- Decisions: a text bears on a decision when a map row that cites the text (its `source` or `how_known` names the text's key or folder), or a map row of the account entry the index names for it, is traced into that decision. Otherwise `none traced`. Texts never read have no account entry, so they show `none traced` by construction: what they were fetched for is the only pointer.

## Counts

Where the texts lie: the texts root of the round (as the index check of 8 December counted), earlier rounds' folders that the indexes name, rows the indexes name with no single path.

| group | in the root | in earlier rounds' folders | named, no single path | on disk, all | read in full | read in part | unread | not had | rows |
|---|---|---|---|---|---|---|---|---|---|
| genetics, chemistry, the published systems | 88 | 7 | 1 | 96 | 37 | 28 | 31 | 14 | 110 |
| the session tree's nine fields | 80 | 2 | 8 | 90 | 8 | 22 | 60 | 26 | 116 |
| the kit's own four fields | 35 | 77 | 1 | 113 | 28 | 45 | 40 | 26 | 139 |
| **all** | 203 | 86 | 10 | 299 | 73 | 95 | 131 | 66 | 365 |

As the state file's table A has them, for the texts root only (on disk / read / unread):

| group | on disk | read, a partly read text counted read | unread | read, a partly read text counted unread | unread | table A (8 December) |
|---|---|---|---|---|---|---|
| genetics, chemistry, the published systems | 88 | 60 | 28 | 35 | 53 | 88 / 59 / 29 |
| the session tree's nine fields | 80 | 23 | 57 | 8 | 72 | 81 / 23 / 58 |
| the kit's own four fields | 35 | 16 | 19 | 11 | 24 | 33 / 14 / 19 |
| **all** | 203 | 99 | 104 | 54 | 149 | 202 / 96 / 106 |

The same for every text on disk, earlier rounds' folders included:

On disk 299: read in full 73, read in part 95, unread 131. A partly read text counted read: read 168, unread 131. Counted unread: read 73, unread 226. Not had: 66.

Differences from table A: the root's first group is 88 here as there; the tree has 80 (table A 81: the challenge page is not a text); the kit's fields have 35 rows for the 33 folders of table A, because U4 keeps one row per index entry (two Work Queue pages in one folder, two Spark pages, one row for the three `mit2852-shi_*` folders). The five tree texts that the part-B reader read in part were already counted read by the index check (its lines 23-26).

### "106" against "about 150"

- 106 is the index check of 8 December 22:40 (`INDEX-CHECK-2026-12-08.md` lines 14-18): texts root only, a partly read text counted read (its line 6).
- "About 150 texts on disk that no reader of the round read" is written in `TRANSFER.md` line 1372 (whose writer says it did not open the indexes) and in v3 line 951. Neither says how it was counted.
- From these rows: the texts root, a partly read text counted unread, gives 149 (104 unread and 45 read in part). That is the one count here that comes to about 150. Counting earlier rounds' folders instead, with partly read counted read, gives 131 unread on disk. The records do not say which count was meant; the match with 149 is a match of numbers, not a statement in the records.

## The reading list: every text on disk that is unread or read in part

Tokens are of the whole text. `decisions` as defined above. The price and the packets are in `STEP1-PRICE.md`.

### genetics (3 unread, 6 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-001 | courtot2018-dormant-origins | part: lines 1 to 300 of 601 (references from 602) | 26,142 | root | G12 (LOST-INVENTORY.md line 33): graduate treatment of start places prepared in excess, with sizes; E1 (LOST-… | B1 | D112, D114, D115 |
| X-002 | ora-germinal-centre-A | part: lines 1 to 300 | 14,422 | root | G4 (LOST-INVENTORY.md line 25): the germinal centre cycle in detail, sought by another open route after a wai… | B2 | D117 |
| X-005 | immune-kaiser-t4 | unread | 4,514 | earlier | G5 (LOST-INVENTORY.md line 26): T4 page fetched and not read by the field session | none | none traced |
| X-006 | arxiv-2501.12274-dna-storage-random-acc… | part: lines 1 to 130 | 22,728 | root | G2, G3 (LOST-INVENTORY.md lines 23 to 24): coding for a noisy many-copy channel; statistics of pooled, labell… | B4 | none traced |
| X-007 | arxiv-1004.5587-coverage-statistics | part: lines 1 to 180 | 7,354 | root | G2, G3 (LOST-INVENTORY.md lines 23 to 24): as above; E12 coverage law owed (LOST-INVENTORY.md line 83) | B4 | none traced |
| X-008 | arxiv-1504.02494-proofreading-thermodyn… | part: lines 1 to 170 | 15,716 | root | G12 (LOST-INVENTORY.md line 33): graduate treatment of accuracy in proofreading and its limits | B5 | none traced |
| X-009 | cellres2008-fidelity | part: abstract and references; nothing usable | 8,207 | root | G12 (SOURCES-INDEX.md line 139): a graduate treatment of copying fidelity with its measured sizes, as a subst… | none | none traced |
| X-016 | arxiv-2305.05656-dna-storage-coverage | unread | 37,884 | root | G2 and G3 (SOURCES-INDEX.md line 140; LOST-INVENTORY.md lines 23 to 24): coding for a noisy many-copy channel… | none | none traced |
| X-017 | assembly page (G5) | unread | not given | index | G5 (LOST-INVENTORY.md line 26): pages fetched and not read by the field session | none | none traced |

### chemistry (2 unread, 8 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-024 | c5-wsc2016-dow-debottlenecking | part: lines 1 to 230 | 8,165 | root | C5 (LOST-INVENTORY.md line 44): debottlenecking as taught; the textbook chapter was behind a subscription | K4 | none traced |
| X-025 | icheme-xviii-23-pfd | part: lines 1 to 170 | 14,520 | root | C10 (LOST-INVENTORY.md line 49): layers of protection in process safety | K5 | D116 |
| X-029 | catalyst-deactivation-review | part: lines 26 to 95 and 2377 to 2486 | 95,577 | root | C16 (LOST-INVENTORY.md line 55): the cycle between regenerations of a catalyst that loses activity | K8 | none traced |
| X-030 | lovei-multistep-flow-design | part: the body, all (planning logic only) | 5,639 | root | C4 (LOST-INVENTORY.md line 43): route selection and telescoping in process chemistry; open copies sought at t… | K9 | none traced |
| X-036 | c3-skogestad-2004-chapter | unread | 2 | root | C3 (SOURCES-INDEX.md line 138): the plantwide control course the earlier round failed to get; _found-A.md | none | none traced |
| X-037 | merrifield-nobel | unread | 17,765 | root | C6 (LOST-INVENTORY.md line 45): capping of failed chains on a support and the stepwise-yield law; the founder… | none | none traced |
| X-038 | mdpi-parallel-flow-distribution | part: lines 1 to 486; the passages on the reaction and its runnin… | 13,505 | root | C7 (LOST-INVENTORY.md line 46): flow chemistry, many small reactors side by side | "K2, added" | D120 |
| X-044 | 11-01.txt | part: the remainder after the first 8,500 characters (lines 38 to… | 6,594 | earlier | C14 (LOST-INVENTORY.md line 53): control texts read only to their first 8,500 characters; bringing a cascade … | K15 | none traced |
| X-045 | 11-02.txt | part: the remainder after the first 8,500 characters (lines 64 to… | 6,303 | earlier | C14 (LOST-INVENTORY.md line 53): as above | K15 | none traced |
| X-046 | 11-03.txt | part: the remainder after the first 8,500 characters (lines 41 to… | 9,290 | earlier | C14 (LOST-INVENTORY.md line 53): as above | K15 | none traced |

### published systems (26 unread, 14 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-055 | virtualflow-2020 | part: all except lines 80 to 116 (laboratory assays, passed over) | 21,632 | root | P1 (LOST-INVENTORY.md line 61): published systems that do genome-scale work in parallel at very large width, … | C3 and "C3, added" | D111 |
| X-056 | ai-co-scientist | part: lines 110 to 330 and 724 to 1060 | 93,362 | root | P2 (LOST-INVENTORY.md line 62): the AI research harnesses published for genetic engineering and chemistry, re… | A1 | D116, D117 |
| X-057 | ai-kosmos | part: lines 46 to 189 and 960 to 1030 | 51,091 | root | P2 (LOST-INVENTORY.md line 62): the AI research harnesses published for genetic engineering and chemistry, re… | A2 | D121 |
| X-058 | ai-robin | part: lines 80 to 132 and 329 to 400 | 31,348 | root | P2 (LOST-INVENTORY.md line 62): the AI research harnesses published for genetic engineering and chemistry, re… | A3 | none traced |
| X-059 | ai-biodiscoveryagent | part: lines 138 to 231 and 500 to 526 | 41,123 | root | P2 (LOST-INVENTORY.md line 62): the AI research harnesses published for genetic engineering and chemistry, re… | A4 | none traced |
| X-060 | plan-segler-mcts | part: lines 9 to 60, 244 to 290, 735 to 772 | 20,026 | root | P3 (LOST-INVENTORY.md line 63): engineered planning systems of chemistry that search the tree of a synthesis … | B1 (planners) | none traced |
| X-061 | plan-retro-star | part: lines 9 to 60, 95 to 111, 398 to 420 | 37,227 | root | P3 (LOST-INVENTORY.md line 63): engineered planning systems of chemistry that search the tree of a synthesis … | B2 (planners) | none traced |
| X-062 | plan-askcos | part: lines 1 to 316 and 409 to 631 (not the two sections on cond… | 37,621 | root | P3 (LOST-INVENTORY.md line 63): engineered planning systems of chemistry that search the tree of a synthesis … | B3 (planners) | none traced |
| X-063 | plan-aizynthfinder | unread | 11,640 | root | P3 (LOST-INVENTORY.md line 63): engineered planning systems of chemistry that search the tree of a synthesis … | none | none traced |
| X-064 | ai-crispr-gpt | unread | 25,726 | root | P2 (LOST-INVENTORY.md line 62): the AI research harnesses published for genetic engineering and chemistry, re… | none | none traced |
| X-065 | ai-chemcrow | unread | 27,529 | root | P2 (LOST-INVENTORY.md line 62): the AI research harnesses published for genetic engineering and chemistry, re… | none | none traced |
| X-066 | ai-coscientist-2023 | unread | 26,196 | root | P2 (LOST-INVENTORY.md line 62): the AI research harnesses published for genetic engineering and chemistry, re… | none | none traced |
| X-067 | ai-el-agente | unread | 135,633 | root | P2 (LOST-INVENTORY.md line 62): the AI research harnesses published for genetic engineering and chemistry, re… | none | none traced |
| X-068 | ai-aviary | unread | 24,992 | root | P2 (LOST-INVENTORY.md line 62): the AI research harnesses published for genetic engineering and chemistry, re… | none | none traced |
| X-069 | ai-paperqa2 | unread | 27,789 | root | P2 (LOST-INVENTORY.md line 62): the AI research harnesses published for genetic engineering and chemistry, re… | none | none traced |
| X-070 | lab-chemos | unread | 18,100 | root | P2 (LOST-INVENTORY.md line 62): the AI research harnesses published for genetic engineering and chemistry, re… | none | none traced |
| X-071 | lab-a-lab | unread | 19,978 | root | P2 (LOST-INVENTORY.md line 62): the AI research harnesses published for genetic engineering and chemistry, re… | none | none traced |
| X-073 | nothaft-sigmod-2015 | part: body lines 1 to 796 and appendices B to E (squeezed lines 7… | 28,786 | root | P1 (LOST-INVENTORY.md line 61): published systems that do genome-scale work in parallel at very large width, … | C4; "C4, added" item 8 | D124 |
| X-074 | adam-avocado-2015 | unread | 32,243 | root | P1 (SOURCES-INDEX.md line 153): the same system as adam-2013, a later report; _found-D.md D04 (added from sea… | none | none traced |
| X-075 | nothaft-thesis-2017 | part: chapters 1, 3 to 6, 8, 9, sections 10.1 and 10.3, chapter 1… | 83,762 | root | P1 (LOST-INVENTORY.md line 61): published systems that do genome-scale work in parallel at very large width, … | "C4, added" | D124 |
| X-080 | parabricks-pmc10230726 | unread | 12,618 | root | P1 (SOURCES-INDEX.md line 152): as parabricks-bmc-2023; _found-D.md D18 | C10 | none traced |
| X-087 | aiida-2015 | unread | 23,378 | root | P1 (SOURCES-INDEX.md line 150): published systems that run work in parallel at very large width, computationa… | none | none traced |
| X-088 | aiida-2020 | unread | 36,419 | root | P1 (SOURCES-INDEX.md line 151): as aiida-2015; _found-D.md D12 | none | none traced |
| X-089 | fireworks | part: core/rocket_launcher.py, core/rocket.py, features/multi_lau… | 0 (archive, 630 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | "C12, added" | D120 |
| X-090 | toil | part: leader.py lines 261 to 1466 and 1493 to 1716; job.py lines … | 0 (archive, 714 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | "C5, added" | none traced |
| X-091 | VFVS | part: all.ctrl, prepare-todolists.sh, continue-jobline.sh, templa… | 0 (archive, 157 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | "C3, added (code)" | D111 |
| X-092 | fah-client-bastet | part: Unit.cpp lines 275 to 400, 430 to 505, 555 to 575, 995 to 1… | 0 (archive, 219 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | "C6, added (code)" | D117 |
| X-093 | adam | unread | 0 (archive, 721 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | none | none traced |
| X-094 | halvade | unread | 0 (archive, 187 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | none | D111, D113, D119, D124 |
| X-095 | aiida-core | unread | 0 (archive, 2248 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | none | none traced |
| X-096 | Biomni | unread | 0 (archive, 258 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | none | none traced |
| X-097 | BioDiscoveryAgent | unread | 0 (archive, 50 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | none | none traced |
| X-098 | virtual-lab | unread | 0 (archive, 2154 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | none | none traced |
| X-099 | chemcrow-public | unread | 0 (archive, 65 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | none | none traced |
| X-100 | coscientist | unread | 0 (archive, 22 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | none | none traced |
| X-101 | paper-qa | unread | 0 (archive, 218 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | none | none traced |
| X-102 | aviary | unread | 0 (archive, 163 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | none | none traced |
| X-103 | robin | unread | 0 (archive, 966 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | none | none traced |
| X-104 | aizynthfinder | unread | 0 (archive, 212 members) | root | P1/P2 group purpose (SOURCES-INDEX.md lines 157 to 161): the code of public systems, taken so that how each i… | none | none traced |
| X-110 | P5 | unread | 22,495 | earlier | P5 (LOST-INVENTORY.md line 65) | none | none traced |

### tree: database (13 unread, 4 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-131 | arge-buffer-tree-au-slides | unread | 2,775 | root | DB-5 (write-optimised trees: buffer trees) // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TRE… | none | none traced |
| X-132 | arge-buffer-tree-dartmouth-handout | unread | 2,192 | root | DB-5 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-133 | arge1996-buffer-tree-brics-rs-96-28 | unread | 20,151 | root | DB-5 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-138 | comer1979-ubiquitous-btree | unread | 14,757 | root | DB-9 (node summaries, prefix and suffix truncation), taken as an extra because it covers prefix B-trees (H3) … | none | none traced |
| X-139 | cornell-cs432-2006-spatialdb | unread | 2,547 | root | DB-8 (multi-dimensional and spatial indexes) // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-T… | none | none traced |
| X-140 | denning1968-working-set | part: whole, appendix included, to the references; OCR scan, form… | 13,728 | root | DB-3 (line 1206) // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-141 | denning1980-working-sets-past-present | unread | 5 | root | DB-3 (the working-set model and page-fault-frequency control); the pages need rendering as pictures // not gi… | none | none traced |
| X-142 | duke-cps216-index-notes-part2 | unread | 1,497 | root | DB-8 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-143 | freiburg-infosys-multidim-indexing | unread | 5,158 | root | DB-8 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-144 | guttman1984-rtrees | unread | 7,627 | root | DB-8 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-145 | itu-blg341-lecture14-spatial | unread | 3,933 | root | DB-8 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-146 | megiddo-modha2003-arc | part: whole to the references; symbol font lost in extraction (li… | 19,027 | root | DB-4 (line 1078) // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-147 | oneil1993-lruk | part: whole to the references; OCR scan, many characters misread,… | 13,786 | root | DB-4 (line 1145) // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-148 | oneil1996-lsm-tree | unread | 29,288 | root | DB-5 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-192 | cmu15445-*, ostep-*, deepdive-*, tinykv… | part: "Read at passages only or not at all, and so owed here: the… | not given | index | DB-1 (whole database teaching set on disk; owed a whole reading) | none | none traced |
| X-193 | dgca3-cmu15445-f26-notes-07-hashtables | unread | 3,981 | earlier | DB-6 (hash tables that grow without a stop-the-world rebuild) | none | none traced |
| X-194 | buffer-pool slides (name not given) | unread | not given | index | DB-2 (the buffer-pool slides: no text layer, never read) | none | none traced |

### tree: Barnes-Hut (11 unread, 3 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-111 | barnes-treecode-guide | part: the guide (text-treeguide.txt) whole; the three source file… | 18,843 | root | BH-1, the guide half (line 1274-1275) // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-S… | none | none traced |
| X-112 | barnes2026-treecode2 | unread | 26,882 | root | an extra beside BH-4 and BH-5, taken for opening criteria (H3) // not given in the manifest, SOURCES-INDEX-TR… | none | none traced |
| X-113 | beatson-greengard-fmm-short-course | unread | 16,941 | root | the group "FMM / error control course notes" (H3); item not recorded (nearest: BH-6, the error bound, and BH-… | none | none traced |
| X-114 | bindel-cs5220-f11-lec23 | unread | 2,314 | root | same group [cell refers to the row above: the group "FMM / error control course notes" (H3); item not recorde… | none | none traced |
| X-115 | bindel-cs5220-s10-lec21 | unread | 2,289 | root | same group [cell refers to the row above: the group "FMM / error control course notes" (H3); item not recorde… | none | none traced |
| X-116 | dehnen2002 | unread | 10,016 | root | BH-4 (updating a tree as bodies move) and BH-5 (individual time steps), per H3 "BH-4/5" // not given in the m… | none | none traced |
| X-117 | dehnen2014 | unread | 23,675 | root | BH-4 and BH-5 (H3) // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-118 | fmm-encyclopedia-2012 | unread | 8,001 | root | the group "FMM / error control course notes" (H3); item not recorded // not given in the manifest, SOURCES-IN… | none | none traced |
| X-119 | gadget2-springel2005 | part: 3 (opening), 3.1, 3.1.1-3.1.3, 4.2 (to the sentence on work… | 39,735 | root | BH-4, BH-5, BH-R in part (line 1321-1322) // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE… | none | none traced |
| X-120 | makino-etal2006-blocktimesteps | unread | 11,386 | root | an extra for BH-5 (individual and block time steps), per H3 // not given in the manifest, SOURCES-INDEX-TREE-… | none | none traced |
| X-121 | salmon1991-thesis | unread | 120,812 | root | BH-3 (Salmon's 1991 thesis; the earlier fetch failed twice) // not given in the manifest, SOURCES-INDEX-TREE-… | none | none traced |
| X-122 | trenti-hut2008-nbody-review | unread | 8,641 | root | an extra listed with BH-4 and BH-5 (H3); item not recorded // not given in the manifest, SOURCES-INDEX-TREE-B… | none | none traced |
| X-123 | umd-astr415-class21-treecodes | unread | 2,724 | root | the group "FMM / error control course notes" (H3); item not recorded // not given in the manifest, SOURCES-IN… | none | none traced |
| X-201 | Warren and Salmon 1993 (barneshut-*, ke… | part: formula garbled in extraction; "on disk (pictures)" | not given | index | BH-6 (the error-bound formula of Warren and Salmon 1993) | none | none traced |

### tree: chromatin (5 unread, 2 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-124 | dekker-mirny-2024 | part: lines 111-318 of the squeezed copy (four mechanisms; physic… | 43,966 | root | CH-3 / CH-R candidates (LOST-INVENTORY-TREE.md line 94-95, 156-157) // CH-R (lost item): "the sizes the 2021 … | DK-1 to DK-7 (FIELD-TREE-chro… | none traced |
| X-125 | libretexts-bergtrom-8.04-genes-chromatin | unread | 4,333 | root | CH-1, the open route in place of the Alberts chapter (a cell-biology textbook chapter on chromatin) // not gi… | none | none traced |
| X-126 | libretexts-jakubowski-23.03-chromosome-… | unread | 15,765 | root | CH-1, as above [cell refers to the row above: CH-1, the open route in place of the Alberts chapter (a cell-bi… | none | none traced |
| X-127 | mirny-dekker-2021 | part: body whole (lines 28-339 of the squeezed copy) and figure 1… | 23,834 | root | CH-3 / CH-R candidates (LOST-INVENTORY-TREE.md line 94-95, 156-157) // CH-3 (lost item): "the loop model was … | MD-1 to MD-13 (FIELD-TREE-chr… | none traced |
| X-128 | mirny-imakaev-abdennur-2019 | unread | 15,869 | root | CH-3 (work on loop formation and the two organisers' competition); taken as an extra, dated 2019 and not afte… | none | none traced |
| X-129 | mit-6047-compiled | unread | 7,102 | root | CH-2 (open courseware on chromatin and the contact map) // not given in the manifest, SOURCES-INDEX-TREE-B.md… | none | none traced |
| X-130 | saarland-hic-v7 | unread | 6,291 | root | CH-2, as above // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |

### tree: immune (11 unread, 4 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-164 | arxiv-1910.13357-antibody-repertoire-le… | unread | 34,507 | root | IM-6 (a price for autoimmunity set against the price of a miss in one cost function): diversity against self-… | none | none traced |
| X-165 | frank2002-book | part: chapter 4 and chapter 6 whole; the other fourteen chapters … | 215,686 | root | IM-1 (LOST-INVENTORY-TREE.md line 101, 158-159) // IM-1 (lost item), first half chapter 4: "the book-level tr… | FR4-1 to FR4-12, FR6-1 to FR6… | none traced |
| X-166 | immunodominance-cd4-2015 | unread | 10,374 | root | the immunodominance review sought beside IM-1 (the helper's note: narrow, helper cells only; the Yewdell 2006… | none | none traced |
| X-167 | immunodominance-cd8-2021 | unread | 13,870 | root | same [cell refers to the row above: the immunodominance review sought beside IM-1 (the helper's note: narrow,… | none | none traced |
| X-168 | mayer2015-arxiv | part: appendices A to G, table II, captions of figures 6-10; main… | 23,672 | root | IM-3 (LOST-INVENTORY-TREE.md line 103, 159) // IM-3 (lost item): "the appendices are not on disk", "where its… | MY-A to MY-G (FIELD-TREE-immu… | none traced |
| X-169 | mayer2019-pnas | part: main text whole (significance statement to end of Materials… | 15,916 | root | IM-6 (LOST-INVENTORY-TREE.md line 106, 159-160) // IM-6 (lost item): asked for "a price of a miss in a cost f… | MN-1 to MN-8 (FIELD-TREE-immu… | none traced |
| X-170 | mit-hst176-apoptosis | unread | 3,415 | root | IM-2, the open route in place of Janeway (memory, B-cell activation, self-tolerance) // not given in the mani… | none | none traced |
| X-171 | mit-hst176-b_lymphocytes | unread | 5,814 | root | IM-2 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-172 | mit-hst176-hdt_b_lympho | unread | 4,176 | root | IM-2 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-173 | mit-hst176-hdt_lymph_act | unread | 5,382 | root | IM-2 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-174 | mit-hst176-mem_death_immun | unread | 5,867 | root | IM-2 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-175 | mit-hst176-memorydeath | unread | 13,232 | root | IM-2 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-176 | mit-hst176-t_lymphocytes | unread | 4,347 | root | IM-2 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-177 | perelson-weisbuch-sfi-wp | unread | 310 | root | IM-5 (the physicists' review; the 1997 version is paywalled); the pages need rendering as pictures // not giv… | none | none traced |
| X-199 | Altan-Bonnet, Mora, Walczak (immune-*, … | part: the listed sections are the ones owed, "read at passages on… | not given | index | IM-4 (sections named as unread) | none | none traced |

### tree: dentate gyrus and CA3 (0 unread, 3 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-149 | krotov-hopfield-2016 | part: whole except the reference list; formulas partly garbled (l… | 15,269 | root | DG-4 (entry names the capacity of completion; the inventory Got list names it with the Hopfield article, LOST… | none | none traced |
| X-151 | scholarpedia-hopfield | part: section 8 whole (text lines 239-417) in this round; section… | 10,180 | root | DG-4 (the last section of the Hopfield article, cut by the helper) (line 463) // not given in the manifest, S… | none | none traced |
| X-200 | Kumaran 2016 (dgca3-*, key not given) | part: the owed parts are box 10 and the glossary | not given | index | DG-5 (Kumaran 2016 box 10 and glossary) | none | none traced |

### tree: grid cells (5 unread, 1 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-152 | burak-fiete-2009 | unread | 29,996 | root | GC-3, the half that could be got (Mathis and others 2012 was not reachable) // not given in the manifest, SOU… | none | none traced |
| X-153 | moser-2015 | unread | 17,047 | root | GC-4 (dropped for size in round 2; remapping) // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-… | none | none traced |
| X-154 | moser-moser-2014-network-mechanisms-of-… | unread | 10,351 | root | an extra beside GC-4 (H1) // no inventory id given: an extra, not on the list (found while looking for Stenso… | none | none traced |
| X-155 | rns-rome-lecture6-2023 | unread | 5,395 | root | GC-6 (a prose chapter on residue number systems); a poor match (index words), slides only (H1) // not given i… | none | none traced |
| X-157 | touretzky-cmu15883-hc-gridcells | unread | 3,521 | root | GC-1 (a course text that teaches the code and its read-out); slides only, thin (H1) // not given in the manif… | none | none traced |
| X-197 | Wei 2015 (gridcells-*, key not given) | part: "Read at passages only or not at all" (which passages not s… | not given | index | GC-5 (derivation sections: Wei 2015 methods and appendix) | none | none traced |

### tree: hippocampus and cortex (3 unread, 4 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-158 | olafsdottir-2018 | part: main text whole (summary to end of Conclusions, Box 1, five… | 22,470 | root | HC-7 (line 670) // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | FIELD-TREE-hippocampus-cortex… | none traced |
| X-159 | pmc10710481 | unread | 21,277 | root | HC-7 (reviews and papers on replay in memory and planning) // not given in the manifest, SOURCES-INDEX-TREE-B… | none | none traced |
| X-160 | pmc4721959 | unread | 21,696 | root | HC-7 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-161 | rasch-born-2013 | part: II.F.2, II.F.3, opening of III, III.A.1-III.A.5, IV.D, IV.E… | 146,206 | root | HC-2 (line 827) // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-162 | squire-2015-memory-consolidation | unread | 24,478 | root | HC-1 (a course or textbook text on how sleep replay selects), only partly met: no course text was found, this… | none | none traced |
| X-163 | sutton-barto-cmu | part: chapter 14 sections 14.5, 14.6; chapter 15 sections 15.2-15… | 435,646 | root | HC-6 (line 765) // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-196 | dgca3-rolls-textbook-2023 | part: "only 9.2.8.4-5 read" (inventory HC-8); index: "read at pas… | not given | earlier | HC-8 and DG-1 (Rolls chapter 9; B.4.6 to B.4.9) | none | none traced |

### tree: mushroom body (1 unread, 1 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-180 | parnas-2024-learn-mem | unread | 24,675 | root | MB-2 (a course or textbook text on the fly circuit itself; the primer is not open), as a substitute (H1) // n… | none | none traced |
| X-198 | Litwin-Kumar 2017 (mushroombody-*, key … | part: "Read at passages only or not at all" (which passages not s… | not given | index | MB-6 (derivations: Litwin-Kumar 2017 methods) | none | none traced |

### tree: blood vessels (10 unread, 0 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-181 | capillary-pruning-2020 | unread | 35,143 | root | VB-5 (veins; the cost of building or rebuilding a vessel); the cost as such was not found separately // not g… | none | none traced |
| X-182 | duke-cv-notes | unread | 4,661 | root | VB-1 (a table of the tiers); partial: it holds no tier table, only prose and a pressure list (H2) // not give… | none | none traced |
| X-183 | huo-kassab-2011 | unread | 11,513 | root | VB-3 (measurements at real junctions; junction exponents) // not given in the manifest, SOURCES-INDEX-TREE-B.… | none | none traced |
| X-184 | keelan-hague-2020 | unread | 11,840 | root | VB-3 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-186 | pries-secomb-physiology | unread | 14,399 | root | VB-4 (the local rule, remodelling by flow, in equations) // not given in the manifest, SOURCES-INDEX-TREE-B.m… | none | none traced |
| X-187 | pries-secomb-shear-adaptation | unread | 11,535 | root | VB-4 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-188 | savage-deeds-fontana-2008 | unread | 29,657 | root | VB-3 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |
| X-189 | secomb-hemodynamics-2016 | unread | 40,034 | root | VB-1; partial: vessel counts and geometry by class are in its Figure 8, which is not in the text (H2) // not … | none | none traced |
| X-190 | umd-fisher-lecture6 | unread | 23,358 | root | VB-1; partial: the tier table is scrambled and has area and velocity only (H2) // not given in the manifest, … | none | none traced |
| X-191 | vessel-pruning-remodeling-2023 | unread | 19,541 | root | VB-5 // not given in the manifest, SOURCES-INDEX-TREE-B.md or FETCH-TREE-B-STATE.md | none | none traced |

### tree: several fields (1 unread, 0 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-195 | gridcells-*, hippocampus-*, dgca3-*, mu… | unread | not given | index | not given at this place; round 2 texts | none | none traced |

### laboratory scheduling (19 unread, 5 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-237 | A10 | part: S line 61 lists it among "still to be read"; L line 29 stat… | 27,160 | earlier | A10 (LOST-INVENTORY-KIT.md line 29): "AiiDA 1.0 paper, provenance graph, work chains" | none | none traced |
| X-238 | A11 | unread | 17,980 | earlier | A11 (LOST-INVENTORY-KIT.md line 30): "Colmena paper, steering simulations by learned models" | none | none traced |
| X-239 | A12 | unread | 15,791 | earlier | A12 (LOST-INVENTORY-KIT.md line 31): "DeepDriveMD paper, coupled simulation and learning" | none | none traced |
| X-241 | A14 | part: lines 1 to 800 of 2,651 (prose and function reference); cla… | 26,723 | earlier | SOURCES-INDEX-KIT.md line 27: "a central-scheduler system's futures and its workers that hold state" | FIELD-KIT-labsched.md A14 (SO… | none traced |
| X-243 | A16 | unread | 16,277 | earlier | A16 (LOST-INVENTORY-KIT.md line 35): sections of Pegasus "Optimizing workflows"; LOST-INVENTORY-KIT.md line 3… | none | none traced |
| X-244 | A17 | unread | 117 | earlier | A17 (LOST-INVENTORY-KIT.md line 36): on disk only | none | none traced |
| X-245 | A18 | unread | 29,157 | earlier | A18 (LOST-INVENTORY-KIT.md line 37): Nextflow docs and design records | none | none traced |
| X-246 | A19 | part: checkpoint section (earlier round); rest unread | 32,933 | earlier | A19 (LOST-INVENTORY-KIT.md line 38): "Snakemake rules page beyond the checkpoint section" | none | none traced |
| X-247 | A20 | part: sections 2.5.1 to 2.5.3, 3.4 (earlier round) | 28,739 | earlier | A20 (LOST-INVENTORY-KIT.md line 39): "Snakemake method article beyond 2.5.1 to 2.5.3, 3.4" | none | none traced |
| X-248 | A21 | part: results "not kept" (earlier round) | 31,040 | earlier | A21 (LOST-INVENTORY-KIT.md line 40): "Decima, learned scheduling: results not kept"; read for sizes and condi… | none | none traced |
| X-249 | A22 (wms-characterization) | unread | 18,223 | earlier | A22 (LOST-INVENTORY-KIT.md line 41): four surveys of workflow systems | none | none traced |
| X-250 | A22 (bux-leser-survey) | unread | 27,676 | earlier | A22 (LOST-INVENTORY-KIT.md line 41): four surveys of workflow systems | none | none traced |
| X-251 | A22 (common-components) | unread | 11,540 | earlier | A22 (LOST-INVENTORY-KIT.md line 41): four surveys of workflow systems | none | none traced |
| X-252 | A22 (community-roadmap) | unread | 16,253 | earlier | A22 (LOST-INVENTORY-KIT.md line 41): four surveys of workflow systems | none | none traced |
| X-253 | A23 | unread | 41,526 | root | A23 (LOST-INVENTORY-KIT.md line 42): Pegasus 2015 overview paper; SOURCES-INDEX-KIT.md line 102: "the engine'… | none | none traced |
| X-254 | A23 (evolution 2019) | unread | 19,317 | root | manifests/kit-A-labsched-MANIFEST.md line 25: "Not the target but obtained on the way" | none | none traced |
| X-255 | A24 | unread | 23,225 | root | A24 (LOST-INVENTORY-KIT.md line 43): FireWorks paper; SOURCES-INDEX-KIT.md line 103: "dynamic workflows, the … | none | none traced |
| X-256 | A25 (CWL) | unread | 21,680 | root | A25 (LOST-INVENTORY-KIT.md line 44): Galaxy, CWL and Toil papers; WDL scatter; SOURCES-INDEX-KIT.md line 104:… | none | none traced |
| X-257 | A25 (WDL spec) | unread | 100,558 | root | SOURCES-INDEX-KIT.md line 105: "scatter and gather as the language states it" | none | none traced |
| X-258 | A25 (Toil) | unread | 6,362 | root | SOURCES-INDEX-KIT.md line 106: "a scalable workflow engine's design" | none | none traced |
| X-259 | A25 (Galaxy 2018) | unread | 12,882 | root | SOURCES-INDEX-KIT.md line 107: "the most used genomics workbench" | none | none traced |
| X-260 | A25 (Galaxy 2022) | unread | 10,600 | root | SOURCES-INDEX-KIT.md line 107: "the most used genomics workbench" | none | none traced |
| X-261 | A26 (configuration) | unread | 61,252 | root | A26 (LOST-INVENTORY-KIT.md line 45): Spark speculative execution; SOURCES-INDEX-KIT.md line 108: "backup copi… | none | none traced |
| X-262 | A26 (job scheduling) | unread | 4,324 | root | SOURCES-INDEX-KIT.md line 108: "backup copies of slow tasks" (the page does not contain the word speculat, MA… | none | none traced |

### agent systems (11 unread, 17 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-269 | B1 | part: body pp. 1 to 9 whole; appendices A to D not read | 16,076 | earlier | SOURCES-INDEX-KIT.md line 16: "parallel agents writing one codebase: the field's own question" | FIELD-KIT-agents.md B1 (SOURC… | D113 |
| X-270 | B2 | part: body whole to the references; appendices C and D read, B fo… | 21,961 | earlier | SOURCES-INDEX-KIT.md line 46: "parallel coding agents: delegation by a dependency graph, worktree isolation, … | FIELD-KIT-agents.md B2 (SOURC… | D111, D118 |
| X-273 | B5 | part: body whole to the references (lines 1 to 353); appendices A… | 32,583 | earlier | SOURCES-INDEX-KIT.md line 47: "parallel coding agents with separate principals and no orchestrator: contradic… | FIELD-KIT-agents.md B5 (SOURC… | D113, D118 |
| X-274 | B6 | unread | 34,443 | earlier | B6 (LOST-INVENTORY-KIT.md line 58): "Why multi-agent systems fail, MAST" | none | none traced |
| X-275 | B7 / llmcompiler | part: sections 1, 2.2, 3, 4, 6 (lane C); results and the rest unr… | 23,822 | earlier | B7 (LOST-INVENTORY-KIT.md line 59): "LLMCompiler (same paper as C/O3)"; LANE-B s.7, s.8 "leads only" | none | none traced |
| X-276 | B8 | unread | 30,117 | earlier | B8 (LOST-INVENTORY-KIT.md line 60): "how many iterations, what it costs in runs" | none | none traced |
| X-277 | B9 | unread | not given | earlier | B9 (LOST-INVENTORY-KIT.md line 61): "runs its edge optimisation needs" | none | none traced |
| X-278 | B10 | unread | 68,039 | root | B10 (LOST-INVENTORY-KIT.md line 62): "those are in their papers"; SOURCES-INDEX-KIT.md line 109: "a system th… | none | none traced |
| X-279 | B11 | part: method read, no results read; section 5 on unread | 29,415 | earlier | B11 (LOST-INVENTORY-KIT.md line 63): "its results and their conditions" | none | none traced |
| X-280 | B12 | unread | 9,169 | root | B12 (LOST-INVENTORY-KIT.md line 64): "does a dependency level wait for its slowest issue"; SOURCES-INDEX-KIT.… | none | none traced |
| X-281 | B13 | unread | 4,044 | root | B13 (LOST-INVENTORY-KIT.md line 65): "Codeswarm"; SOURCES-INDEX-KIT.md line 111: "coding agents as a swarm on… | none | none traced |
| X-283 | B14 (subagents) | unread | 8,246 | earlier | B14 (LOST-INVENTORY-KIT.md line 66): "LangChain subagents and handoffs tutorials" | none | none traced |
| X-284 | B14 (handoffs) | unread | 4,782 | earlier | B14 (LOST-INVENTORY-KIT.md line 66) | none | none traced |
| X-285 | B15 (sub-agents.md) | part: opened only at lines (earlier round); mechanism parts to be… | 28,532 | earlier | B15 (LOST-INVENTORY-KIT.md line 67): Claude Code docs on disk opened only at lines (AUDIT-B s.10) | none | none traced |
| X-286 | B15 (api.md) | part: opened only at lines (earlier round); mechanism parts to be… | 10,230 | earlier | B15 (LOST-INVENTORY-KIT.md line 67): Claude Code docs on disk opened only at lines (AUDIT-B s.10) | none | none traced |
| X-287 | B15 (how-claude-code-works.md) | part: opened only at lines (earlier round); mechanism parts to be… | 4,936 | earlier | B15 (LOST-INVENTORY-KIT.md line 67): Claude Code docs on disk opened only at lines (AUDIT-B s.10) | none | none traced |
| X-288 | B15 (hooks.md) | part: opened only at lines (earlier round); mechanism parts to be… | 75,481 | earlier | B15 (LOST-INVENTORY-KIT.md line 67): Claude Code docs on disk opened only at lines (AUDIT-B s.10) | none | none traced |
| X-289 | B15 (agent-view.md) | part: opened only at lines (earlier round); mechanism parts to be… | 36,645 | earlier | B15 (LOST-INVENTORY-KIT.md line 67): Claude Code docs on disk opened only at lines (AUDIT-B s.10) | none | none traced |
| X-290 | B15 (claude-projects.md) | part: opened only at lines (earlier round); mechanism parts to be… | 16,883 | earlier | B15 (LOST-INVENTORY-KIT.md line 67): Claude Code docs on disk opened only at lines (AUDIT-B s.10) | none | none traced |
| X-291 | B15 (costs.md) | part: opened only at lines (earlier round); mechanism parts to be… | 11,828 | earlier | B15 (LOST-INVENTORY-KIT.md line 67): Claude Code docs on disk opened only at lines (AUDIT-B s.10) | none | none traced |
| X-292 | B15 (headless.md) | part: opened only at lines (earlier round); mechanism parts to be… | 9,815 | earlier | B15 (LOST-INVENTORY-KIT.md line 67): Claude Code docs on disk opened only at lines (AUDIT-B s.10) | none | none traced |
| X-293 | B15 (worktrees.md) | part: opened only at lines (earlier round); mechanism parts to be… | 11,444 | earlier | B15 (LOST-INVENTORY-KIT.md line 67): Claude Code docs on disk opened only at lines (AUDIT-B s.10) | none | none traced |
| X-294 | B15 (cross-session-messaging.md) | part: opened only at lines (earlier round); mechanism parts to be… | 9,353 | earlier | B15 (LOST-INVENTORY-KIT.md line 67): Claude Code docs on disk opened only at lines (AUDIT-B s.10) | none | none traced |
| X-295 | B15 (events.md) | part: opened only at lines (earlier round); mechanism parts to be… | 9,656 | earlier | B15 (LOST-INVENTORY-KIT.md line 67): Claude Code docs on disk opened only at lines (AUDIT-B s.10) | none | none traced |
| X-296 | B15 (scheduled-tasks.md) | part: opened only at lines (earlier round); mechanism parts to be… | 5,080 | earlier | B15 (LOST-INVENTORY-KIT.md line 67): Claude Code docs on disk opened only at lines (AUDIT-B s.10) | none | none traced |
| X-297 | B16 | unread | 131,994 | root | B16 (LOST-INVENTORY-KIT.md line 68): "Claude Code mods reference beyond api.md and events.md"; SOURCES-INDEX-… | none | none traced |
| X-308 | B18 (speculative actions) | unread | 21,735 | root | B18 (LOST-INVENTORY-KIT.md line 70): speculative actions inside one agent, named as a lead | none | none traced |
| X-309 | B18 (PASTE) | unread | 27,101 | root | manifests/kit-B-agents-MANIFEST.md line 19: "taken for the speculative tool calls half of the item" | none | none traced |

### structure of code (9 unread, 17 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-310 | C1 / crystal | part: passages read by the audit; not read end to end by the desi… | 25,155 | earlier | C1 (LOST-INVENTORY-KIT.md line 77); handover/kit-v3-build-2026-12-10/01-reading-sources.md line 55 | none | none traced |
| X-311 | C2 / zimmermann | part: passages by the audit; not read end to end by the design st… | 24,956 | earlier | C2 (LOST-INVENTORY-KIT.md line 78) | none | none traced |
| X-312 | C3 / llmmodulo | part: passages by the audit; not read end to end by the design st… | 19,349 | earlier | C3 (LOST-INVENTORY-KIT.md line 79) | none | none traced |
| X-313 | C4 / bsac | part: about 60 K of 160 K | 39,947 | earlier | C4 (LOST-INVENTORY-KIT.md line 80): the rest beyond the sections read | none | none traced |
| X-314 | C5 / codeplan | part: s.5.2 and results unread | 34,301 | earlier | C5 (LOST-INVENTORY-KIT.md line 81): "s.5.2 on what its two contexts are worth, and results" | none | none traced |
| X-315 | C6 / agentless | part: sections 1 and 3; results unread | 32,631 | earlier | C6 (LOST-INVENTORY-KIT.md line 82): "results and their conditions" | none | none traced |
| X-316 | C7 / heartbeat | part: pages 1 to 3 read; rest unread | 19,659 | earlier | C7 (LOST-INVENTORY-KIT.md line 83): "beyond pages 1 to 3" | none | none traced |
| X-317 | C8 | part: lines 360 to 372, 849 to 872, 1353 to 1400, 2894 to 2935 of… | 48,495 | root | C8 (LOST-INVENTORY-KIT.md line 84): slicing in place of Notkin's lecture behind a sign-in; SOURCES-INDEX-KIT.… | none | none traced |
| X-318 | C9a | unread | 38,298 | root | C9 (LOST-INVENTORY-KIT.md line 85): Reps slides (403); SOURCES-INDEX-KIT.md line 75: "reachability over depen… | none | none traced |
| X-319 | C9b | part: lines 555 to 600 and 1032 to 1058; rest unread | 20,222 | root | C9 (LOST-INVENTORY-KIT.md line 85); SOURCES-INDEX-KIT.md line 75 | none | none traced |
| X-320 | C10 | unread | 6,957 | root | C10 (LOST-INVENTORY-KIT.md line 86): Edinburgh lecture gone (410); SOURCES-INDEX-KIT.md line 76: "in place of… | none | none traced |
| X-324 | C11 / t2-cmu210 | part: text read; figures (pp. 2 to 3 per S line 63; "T3 pages 2 t… | 3,971 | earlier | C11 (LOST-INVENTORY-KIT.md line 87): figures garbled as text, to be rendered as pictures | none | none traced |
| X-325 | C11 / t1-cs243 | part: text read; figures (slides 16 and 21 per S line 63) never s… | 4,633 | earlier | C11 (LOST-INVENTORY-KIT.md line 87) | none | none traced |
| X-326 | C11 / t1-mit6189 | part: text read; figures (slides 59 to 66 per S line 63) never se… | 8,193 | earlier | C11 (LOST-INVENTORY-KIT.md line 87) | none | none traced |
| X-327 | t3-skyframe | part: around lines 47 to 51; rest unread | 16,411 | earlier | handover/kit-v3-build-2026-12-10/01-reading-sources.md line 45: "the build engine's evaluation model"; no pur… | none | none traced |
| X-328 | t3-salsa-a | unread | 914 | earlier | handover/kit-v3-build-2026-12-10/01-reading-sources.md line 46 | none | none traced |
| X-329 | t3-salsa-b | unread | 163 | earlier | handover/kit-v3-build-2026-12-10/01-reading-sources.md line 46 | none | none traced |
| X-330 | t3-rustanalyzer | unread | 7,003 | earlier | handover/kit-v3-build-2026-12-10/01-reading-sources.md line 47 | none | none traced |
| X-331 | t4-york | unread | 1,879 | earlier | handover/kit-v3-build-2026-12-10/01-reading-sources.md line 48 | none | none traced |
| X-332 | t4-impact | part: around lines 50 to 52; rest unread | 10,869 | earlier | handover/kit-v3-build-2026-12-10/01-reading-sources.md line 49 | none | none traced |
| X-333 | t4-swegoogle | part: around lines 125 to 133, 200 and 272; rest unread | 12,747 | earlier | handover/kit-v3-build-2026-12-10/01-reading-sources.md line 50; T lines 1397-1400 and the cut by rule | none | none traced |
| X-334 | t5-aider (docs) | unread | 3,547 | earlier | handover/kit-v3-build-2026-12-10/01-reading-sources.md line 51 | none | none traced |
| X-335 | t5-aider (post) | unread | 3,547 | earlier | handover/kit-v3-build-2026-12-10/01-reading-sources.md line 51 | none | none traced |
| X-336 | t5-stackgraphs | unread | 4,518 | earlier | handover/kit-v3-build-2026-12-10/01-reading-sources.md line 52 | none | none traced |
| X-337 | LANE-C.md | part: section A whole read by the design session; the rest unread | 14,383 | earlier | TRANSFER.md line 1402: the earlier round's field file | none | none traced |
| X-338 | AUDIT-C.md | part: section 3 whole read by the design session; rest unread | 10,818 | earlier | TRANSFER.md line 1405 | none | none traced |

### learning bank (1 unread, 6 read in part)

| id | key | state | tokens | where | fetched for | account entry | decisions |
|---|---|---|---|---|---|---|---|
| X-339 | D1, D2 (Gallager) | part: s.6.7 and 6.7.1 whole; rest of ch. 6 not read; the whole dr… | 39,637 | root | D1, D2 (LOST-INVENTORY-KIT.md lines 94-95): rework and re-entrant flow; SOURCES-INDEX-KIT.md line 33: "the la… | FIELD-KIT-learning.md D1, D2 … | none traced |
| X-340 | D1, D2 (Zukerman) | part: s.20.1 whole with homeworks 20.1 to 20.3; rest of the book … | 197,808 | root | SOURCES-INDEX-KIT.md line 34: "same; worked examples with numbers" | FIELD-KIT-learning.md D1, D2 … | none traced |
| X-341 | D3 | unread | 0 | root | D3 (LOST-INVENTORY-KIT.md line 96): "the course's own book"; SOURCES-INDEX-KIT.md line 44: purpose not record… | none | none traced |
| X-345 | D7 | part: ch. 11, 12, 13 whole; rest of the book not read | 113,883 | earlier | D7 (LOST-INVENTORY-KIT.md line 100): chapters 11 to 13; SOURCES-INDEX-KIT.md line 39: "cause and effect, prob… | FIELD-KIT-learning.md D7 (SOU… | none traced |
| X-346 | D8 | part: ch. 7, 8, 9 whole with notes; rest not read | not given | earlier | D8 (LOST-INVENTORY-KIT.md line 101); SOURCES-INDEX-KIT.md line 40: "the chapters the learning bank named as u… | FIELD-KIT-learning.md D8 (SOU… | none traced |
| X-348 | D10 | part: those sections whole; the rest of the book not read | 471,676 | root | D10 (LOST-INVENTORY-KIT.md line 103): telling a limit of the framing from a limit of the problem; SOURCES-IND… | FIELD-KIT-learning.md D10 (SO… | D110 |
| X-358 | D18 | part: sections read in the earlier round; "not read: outside the … | not given | earlier | D18 (LOST-INVENTORY-KIT.md line 111): the whole book on disk; D\MANIFEST.md part 2 | none | none traced |

## Texts not had (listed apart; no fetch is proposed)

| id | field | key | why not had and the link, as written |
|---|---|---|---|
| X-018 | genetics | G1 | not had: purpose, after the safety stop of the chemistry session; no link given |
| X-019 | genetics | G7 | not had: bot check, not got round; no link given in these files |
| X-020 | genetics | genetics second table of _found-C.md | not had: bot checks or an account notice; links in _found-C.md (not among these files) |
| X-047 | chemistry | C2 textbook | not had: failed ("not found"; only unofficial uploads); no link given |
| X-048 | chemistry | C4 handouts | not had: sign-in (not got round); failed (empty reply); sign-in address listed for the owner |
| X-049 | chemistry | C5 chapter | not had: sign-in (a textbook chapter behind a subscription); the chapter is listed for the owner |
| X-050 | chemistry | C11 | not had: purpose (reaction-level examples; the rule on making compounds) |
| X-051 | chemistry | C12 | not had: failed (server did not answer); no link given |
| X-052 | chemistry | chemistry second tables of _found-A.md … | not had: see _found-A.md and _found-B.md, second tables (not among these files) |
| X-105 | published systems | virtual-lab paper | not had: the Nature page returned an html page, not a PDF; link not given in these files |
| X-106 | published systems | repositories listed and not downloaded | not had: listed and not downloaded; links in _found-D.md (not among these files) |
| X-107 | published systems | two systems with no public repository | not had: no public repository; named in KIT-REDO-STATE.md section "Whole repositories downloaded" (not among these files) |
| X-108 | published systems | second tables of _found-A, _found-B, _f… | not had: see the four list files (not among these files) |
| X-109 | published systems | P4 | not had: nothing kept (his answer of 7 December: "Nothing kept, search") |
| X-185 | tree: blood vessels | murray1926-I | the folder holds one PDF of under 5 KB with no text layer (a challenge page, INDEX-CHECK line 77): not a text |
| X-202 | tree: chromatin | NBK21054 (Alberts, Molecular Biology of… | not had: sign-in, paywall or bot check; needs the owner; link ncbi.nlm.nih.gov/books/NBK21054/ |
| X-203 | tree: immune | NBK10757 (Janeway, Immunobiology) | not had: sign-in, paywall or bot check; needs the owner; link ncbi.nlm.nih.gov/books/NBK10757/ |
| X-204 | tree: several fields | murray1926 (PMC1084489, PMC1084544, PMC… | not had: PDF route answered with a proof-of-work challenge, publishers with 403; needs the owner |
| X-205 | tree: immune | bioRxiv 2020 preprint on discrimination… | not had: bioRxiv 403 |
| X-206 | tree: hippocampus and cortex | Klinzing 2019 | not had: needs the owner; no open copy found |
| X-207 | tree: hippocampus and cortex | Brodt 2023 | not had: not open access; needs the owner; a copy seen in a place of unclear licence and not taken (line 176) |
| X-208 | tree: dentate gyrus and CA3 | Teyler and Rudy 2007 | not had: needs the owner; no open copy found |
| X-209 | tree: grid cells | Stensola 2012 | not had: needs the owner; a copy seen in a place of unclear licence and not taken (line 176) |
| X-210 | tree: mushroom body | Modi 2020 | not had: sign-in; needs the owner |
| X-211 | tree: Barnes-Hut | Barnes and Hut 1986 (doi 10.1038/324446… | not had: needs the owner |
| X-212 | tree: Barnes-Hut | Salmon and Warren 1994 (doi 10.1006/jcp… | not had: needs the owner |
| X-213 | tree: database | 2Q (vldb.org) | not had: vldb.org 403 |
| X-214 | tree: database | Graefe, Modern B-tree techniques (doi 1… | not had: needs the owner |
| X-215 | tree: database | Prefix B-trees (doi 10.1145/320521.3205… | not had: needs the owner |
| X-216 | tree: mushroom body | classroom edition of the hashing paper … | not had: 403 |
| X-217 | tree: hippocampus and cortex | HC-3 founding paper of 1995 (two stores) | not had: time-outs and resets, not refusals; "worth one more try from another network" (line 178-179) |
| X-218 | tree: mushroom body | information-retrieval textbook chapters… | not had: time-outs and resets (line 178-179) |
| X-219 | tree: grid cells | Mathis and others 2012 | not had: not reachable; time-outs and resets (line 178-179; line 148) |
| X-220 | tree: mushroom body | Dasgupta 2018 and Sharma 2018 supplemen… | not had: state "on disk / open"; not listed in the fetched set (line 84, 153-154) |
| X-221 | tree: mushroom body | MB-7 two papers dropped for size (not n… | not had: open; not named |
| X-222 | tree: hippocampus and cortex | HC-1 course or textbook text on how sle… | not had: not found anywhere open; several searches, papers and reviews only (line 181-182) |
| X-223 | tree: mushroom body | MB-2 Campbell and Turner 2010 primer | not had: not open; repository timed out; only a review (Parnas 2024) taken as a substitute (line 80, 154) |
| X-224 | tree: chromatin | CH-1 a full chapter of a standard chrom… | not had: not found anywhere open (line 183) |
| X-225 | tree: several fields | VB-1 five-column table of vessel tiers | not had: not found anywhere open; Duke notes hold no table (line 164, 183) |
| X-226 | tree: immune | Perelson and Weisbuch 1997, Rev Mod Phy… | not had: paywalled; the Santa Fe Institute working paper 95-06-056 is on disk as a scan (line 1474 of the index) |
| X-263 | laboratory scheduling | A27 | not had: held elsewhere, read in an earlier round, not re-read (LOST-INVENTORY-KIT.md line 46) |
| X-264 | laboratory scheduling | A25 (Toil PDF) | not had: PMC PDF links return a 1.8 KB proof-of-work page; amplab.cs.berkeley.edu/wp-content/uploads/2016/07/Toil.pdf = 503; links https://pmc.ncbi.nlm.nih.gov/articles/PMC5546205/pdf/nihms887759.pdf, bioRxiv 10.1101/06… |
| X-265 | laboratory scheduling | A25 (Galaxy 2018 PDF) | not had: challenge page, https://pmc.ncbi.nlm.nih.gov/articles/PMC6030816/pdf/gky379.pdf (manifests/kit-A-labsched-MANIFEST.md line 45) |
| X-266 | laboratory scheduling | A25 (Galaxy 2022 PDF) | not had: behind the same challenge; Europe PMC render gave "Just a moment" (manifests/kit-A-labsched-MANIFEST.md line 45); no address written for the 2022 PDF |
| X-267 | laboratory scheduling | A23 (academia.edu copy) | not had: https://www.academia.edu/download/42876952/Pegasus_a_workflow_management_system_for20160220-24616-28dbl9.pdf returned 403 (manifests/kit-A-labsched-MANIFEST.md line 43) |
| X-268 | laboratory scheduling | A24 (authors copy) | not had: did not answer (timeout) (manifests/kit-A-labsched-MANIFEST.md line 28) |
| X-282 | agent systems | B13 (PyPI codeswarm) | not had: client-challenge page, not bypassed, https://pypi.org/project/codeswarm/ (manifests/kit-B-agents-MANIFEST.md lines 12, 23) |
| X-298 | agent systems | B16 not taken (plugins/mods/gallery) | not had: "Not taken (listed in llms.txt)", https://code.claude.com/docs/en/plugins/mods/gallery.md (manifests/kit-B-agents-MANIFEST.md line 15) |
| X-299 | agent systems | B16 not taken (plugins/mods/troubleshoo… | not had: "Not taken (listed in llms.txt)", https://code.claude.com/docs/en/plugins/mods/troubleshoot.md (manifests/kit-B-agents-MANIFEST.md line 15) |
| X-300 | agent systems | B16 not taken (plugins/install) | not had: "Not taken (listed in llms.txt)", https://code.claude.com/docs/en/plugins/install.md (manifests/kit-B-agents-MANIFEST.md line 15) |
| X-301 | agent systems | B16 not taken (plugins/publish) | not had: "Not taken (listed in llms.txt)", https://code.claude.com/docs/en/plugins/publish.md (manifests/kit-B-agents-MANIFEST.md line 15) |
| X-302 | agent systems | B16 not taken (plugins/cli-reference) | not had: "Not taken (listed in llms.txt)", https://code.claude.com/docs/en/plugins/cli-reference.md (manifests/kit-B-agents-MANIFEST.md line 15) |
| X-303 | agent systems | B16 not taken (plugins/marketplace-refe… | not had: "Not taken (listed in llms.txt)", https://code.claude.com/docs/en/plugins/marketplace-reference.md (manifests/kit-B-agents-MANIFEST.md line 15) |
| X-304 | agent systems | B16 not taken (plugins/create-marketpla… | not had: "Not taken (listed in llms.txt)", https://code.claude.com/docs/en/plugins/create-marketplace.md (manifests/kit-B-agents-MANIFEST.md line 15) |
| X-305 | agent systems | B16 not taken (plugins/measure) | not had: "Not taken (listed in llms.txt)", https://code.claude.com/docs/en/plugins/measure.md (manifests/kit-B-agents-MANIFEST.md line 15) |
| X-306 | agent systems | B16 not taken (plugin-evals) | not had: "Not taken (listed in llms.txt)", https://code.claude.com/docs/en/plugin-evals.md (manifests/kit-B-agents-MANIFEST.md line 15) |
| X-321 | structure of code | C8 original (Notkin) | not had: SI (sign-in page) (LOST-INVENTORY-KIT.md line 84) |
| X-322 | structure of code | C9 original (Reps slides) | not had: FF (403) (LOST-INVENTORY-KIT.md line 85) |
| X-323 | structure of code | C10 original (Edinburgh) | not had: FF (410, gone) (LOST-INVENTORY-KIT.md line 86) |
| X-359 | learning bank | D1a (Kumar) | not had: Springer paywall; no author-page copy; a third-party mirror (springerlink.bibliotecabuap.elogim.com) is not a lawful open copy and was not used, https://link.springer.com/article/10.1007/BF01158930 (manifests/k… |
| X-360 | learning bank | D1c | not had: no separate source fetched (manifests/kit-D-learning-MANIFEST.md line 15; SOURCES-INDEX-KIT.md lines 89-90 "not found as such") |
| X-361 | learning bank | D11 | not had: no open-access edition found, only unofficial copies on spam sites, not used; https://factoryphysics.com/supply-chain-science-1st-edition (manifests/kit-D-learning-MANIFEST.md line 17) |
| X-362 | learning bank | D12 | not had: subscription or purchase; an unverified PDF on a university site not used; https://link.springer.com/doi/10.1007/978-1-84628-319-2 (manifests/kit-D-learning-MANIFEST.md line 18) |
| X-363 | learning bank | D13 | not had: sold (EUR 23.99 eBook); PhilArchive copy https://philarchive.org/archive/MENAIT-4 of unclear rights, not downloaded; https://www.aup.nl/en/book/9789048531615/an-introduction-to-interdisciplinary-research (manif… |
| X-364 | learning bank | D14 | not had: no open-access edition found, no publisher page confirmed (manifests/kit-D-learning-MANIFEST.md line 20) |
| X-365 | learning bank | D16 | not had: "not open; listed" (LOST-INVENTORY-KIT.md line 109) |

