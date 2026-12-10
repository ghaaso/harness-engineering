# V1 hand-back

Read: the decision record `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md`, lines 1 to 957 (whole, one Read), and the brief. Nothing else.

Rows written:
- V-V1.part1.jsonl: 24 rows (D110 to D115); V-V1.part2.jsonl: 32 rows (D116 to D124). Total 56.
- VM-V1.part1.jsonl: 16 rows (5 platform facts, 5 real-place steps, 6 end conditions; section 11).
- VN-V1.part1.jsonl: 35 rows (section 15, section 14, the standing in the header and section 13, section 1 lines 46 to 49, the per-decision "Missing" lines, the section 3 quantities not known).

Method notes:
- One V row per mechanism, per assumption and per piece of ruled-out evidence a decision cites. A decision's `alternatives` and `refuted_by` are given in full on its first row and pointed to ("see V1-nnn") on its later rows.
- In VM rows `decisions` are v3's own where it names them (lines 876 to 881); where it does not, the decision is the one whose "Missing" or "Refuted if" line names the same measurement, with the lines given.
- Where v3 does not name the text a cited line number belongs to (D117 divisions, D120 workflow system, D121 shared model, D122 and D124 builder report), the row says so.
- VN1-01: one sentence of v3 (a direction to a fresh reader, lines 949 to 950) is not copied, to keep the no-direction-words rule; its lines are named.

Could not do: nothing of the part. No file outside the part was opened. All lines parse.

DONE V1 rows=107
