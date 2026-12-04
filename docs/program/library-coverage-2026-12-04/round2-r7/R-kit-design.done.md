# R-kit-design: done (round 2, R7)

Documents read (all ten of the list, each once, in full): FRAME.md (8 KB), P1-ACCOUNT-SPLIT.md (30 KB), P2-PROTOCOL.md (28 KB),
P3-CODE-FACTS.md (19 KB), P4-MODEL.md (27 KB), integ/A-head.md (7 KB), integ/B-tail.md (13 KB), integ/C-faults.md (7 KB),
sources-F1.md (14 KB), sources-F2.md (7 KB). Also read: RETRACTED-2026-12-02.md and KIT-ARCH-CURRENT.md section 3.

Records: 47 in `R-kit-design.jsonl`: hypothesis 31, open 5, pointer 5, fact 5 (measured 1, observed 2, quoted 2), mistake 1.
Exact count by kind from the file: see the dry run (47 records, nothing refused).

Checks: check-numbers.mjs pass 47, fail 0. Dry run `node tools/journal.mjs ... --prefix ld4` accepted every record (nothing written).
First dry run refused `status` missing on pointer and open records and one claim over 564 bytes; both corrected.

Lookups: no current record names any of the ten documents. The only related records are lc6-0407, lc6-0409 (kit system design as a whole) and kd1-0400; records cite them in `see`.

Doubts:
- P2 D35 says five deliberate breaks turned lines FAIL but names six lines (S3, S4, S12, X07, X08, X20); recorded in a note.
- The speed figures in integ/A-head (2.7, 4.0, 6.3, 5.7 against one session; 0.98 to 2.8 against stock) come from the earlier job picture; KIT-ARCH-CURRENT.md section 3 items 3, 4 and 11 withdraw ceilings, simulation passes and the designer's own pass rules. The records carry them as best-case arithmetic with that note, not as current.
- P4 candidates: the table has 20 rows (one groups several models) while A-head says twenty-one candidates.
- The F1 and F2 source lists are pointers; notes files P1.notes.md to P4.notes.md and the fetched texts were not in my list and were not read.
- The 9 of 28 and 0 of 10 figures in P3 are cited from other library records, not measured by it.

DONE R-kit-design
