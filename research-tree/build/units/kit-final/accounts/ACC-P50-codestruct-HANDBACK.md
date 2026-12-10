# Hand-back P50 (stopped at the window line)

Account: `research-tree/build/units/kit-final/accounts/ACC-P50-codestruct.md` (780 lines).

| id | key | lines in plain copy | lines read | entries |
|---|---|---|---|---|
| X-318 | C9a, Reps TR1386 (`reps-tr1386-iisc.txt`) | 2176 | 1-2176 | 22 (P50-1 to P50-22) |
| X-314 | C5, CodePlan (`codeplan/paper.txt`) | 1911 | 1-1911 | 11 (P50-23 to P50-33) |
| X-315 | C6, Agentless (`agentless/paper.txt`) | 1780 | 1-1780 | 9 (P50-34 to P50-42) |
| X-337 | LANE-C.md | 584 | 1-584 | 0 written |

The table at the head of the account still says "(filled below)" for X-314, X-315 and X-337; the figures above replace
it.

What could not be done:
- X-337 (LANE-C.md) was read whole, but its 15 entries (P50-43 to P50-57) were refused by the window-ceiling hook at
  244 K (line 239 K) before they were written. A fresh reader needs about 15 K tokens of reading for it. LANE-C is a
  secondary text: its sections A (lines 42-218) and 2.4-2.8 (lines 438-583) report T1-T11 and O1/O3; section 2.7
  repeats CodePlan, already covered from the paper.
- Plain copies are not UTF-8; pdftotext lost most mathematical symbols in Reps (noted in the account). Tables 2-3 of
  CodePlan and 1, 2, 5 of Agentless are scrambled; values given in copy order, with the alignment caveats written.
- Comparative leaderboard rows of Agentless Tables 1, 5, 6 not transcribed (CLAUDE.md rule 9).
- The field's existing account (`FIELD-KIT-codestruct.md`) holds no entry, so nothing was matched to existing names.

DONE P50 texts=4 entries=42
