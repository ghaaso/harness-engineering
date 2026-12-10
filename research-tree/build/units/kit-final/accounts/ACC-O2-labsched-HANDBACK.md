# Hand-back O2 (laboratory scheduling; step 2 of the kit's final-design round)

Account: `research-tree/build/units/kit-final/accounts/ACC-O2-labsched.md`. Field account consulted (head and a search
for A10, A19, A21, AiiDA, Snakemake, Decima; its A9 entry read for the overlap): `kit-redo/FIELD-KIT-labsched.md`.

## Texts read (plain copies under `research-runs\kit-arch-2026-12-01\A\`)

| id | key | plain copy, lines | read | entries |
|---|---|---|---|---|
| X-237 | A10 | `aiida-1.0\text.txt`, 943 | 1-943, whole (943 lines) | 17 (O2-1 to O2-17) |
| X-246 | A19 | `smk-rules\text.txt`, 2370 | 1-1836 and 2207-2370 (2000 lines), plus 2200-2206 for context | 28 (O2-18 to O2-45) |
| X-248 | A21 | `decima\text.txt`, 1354 | 597-843, s.7 Evaluation (247 lines) | 8 (O2-46 to O2-53) |

Total: 3,190 lines read; 53 entries.

## Notes and what could not be done

- X-237 is the AiiDA 1.0 paper (arXiv 2003.12476), not the engine paper of the field account's A9 (2007.10312). Where
  the two overlap (work chains, task queue, broadcasts, back-off and connection pooling) the entries carry A9's
  mechanism names and add only what this text has besides (O2-7, O2-11, O2-12, O2-14).
- X-237: the Performance section's table and figure numbers are interleaved with prose in the extraction; Fig. 6b bar
  labels cannot be assigned to bars with certainty (said in O2-15).
- X-246: lines 1837-2206 (the earlier-read checkpoint section) also hold, by the page's own table of contents, "Rule
  inheritance", "Accessing auxiliary source files", "Template rendering integration", "Setting default flags", "MPI
  support" and the head of "Continuously updated input". They are not in this packet's part and were not read here.
- X-248: lines 844-1354 (Discussion, references, appendices D to J, including H optimality, I robustness, J incomplete
  information) are outside the row's unread part and were not read. The extraction drops the exponent symbol in the
  tuned weighted-fair formula (said in O2-46) and garbles figure axis labels.
- No safety stop, no instruction in the texts acted on, nothing run from them.

DONE O2 texts=3 entries=53
