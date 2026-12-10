# U1 hand-back (table form U; 10 December 2026)

Read in full, each in one call: `SOURCES-INDEX.md` (176 lines), `SOURCES-INDEX-GENETICS-B.md` (20), `LOST-INVENTORY.md` (102),
`INDEX-CHECK-2026-12-08.md` (91), the three manifests `chemistry-MANIFEST.md` (9), `genetics-MANIFEST.md` (9),
`published-systems-MANIFEST.md` (57), all under `research-tree/build/units/kit-redo/`. Also the "His words" section of
`KIT-FINAL-DESIGN-STATE.md` (lines 7 to 21) and the brief. The disk was listed (folder names only) to set `had`.

Rows written: `U-U1.part1.jsonl` 20 (genetics), `part2` 32 (chemistry), `part3` 36 (published-systems texts), `part4` 22
(16 source archives and 6 lost or group items). Total 110. All lines parse, all 13 keys present.

Counts of `state`: read in full 37; read in part 28; unread 43; not said 2. `had`: on disk 96; not had 14.

How it was made: the rows are Write-tool data in a generator script (scratchpad `gen-u1.js`) that wrote the four JSONL files, because the rows share long strings.
Paths in `file` are root-relative (root = `research-runs\kit-redo-2026-12-07\`, as the index writes them), except
earlier-round texts, written under `kit-arch-2026-12-01\`.

Not done or not settled:
- `SOURCES-INDEX.md` and `SOURCES-INDEX-GENETICS-B.md` differ on six genetics texts (14.5, 8.1, qbio-0611046, the two
  MDPI reviews, 2111.01189): I give `read in full` and both places in `state_from` (IC lines 69 to 71 call the B file later).
  The same holds for fireworks-2015, gatk-2010, gatk-spark-2018, parabricks-bmc-2023, adshcspark-2019 (the 8 December
  rows replace "not read").
- The chemistry rows carry no per-text link; links are in `_found-A.md`, `_found-B.md`, `_found-C.md`, `_found-D.md`,
  which are not in my part. Only the 16 published-systems links of the manifest are in the rows.
- The second tables of the four list files ("sought and not got") are named in no file of my part, so they are four group rows,
  not one row per item.
- The `v3_bears_on` column is judged from the purpose words only; many are `not clear`.
- Two sizes appear for published-systems texts: the index's bytes (reading text) and the manifest's text.txt bytes; they differ.
- The assembly page (G5) has no folder name in my files; the C14 control texts' three folder names are written with separators lost in the index
  (path checked on disk).

DONE U1 rows=110
