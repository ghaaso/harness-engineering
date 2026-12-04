# ROLL-A done

Files: ROLLUP-RUST.md, lb2.jsonl, ROLLUP-MODEL.md, lb3.jsonl (all in round2-r2).

Records by kind:
- lb2.jsonl (Rust move): 44 records: 23 fact (21 groups; l3 split in two parts and one more group split, because 564 bytes would not hold every unit name), 21 open.
- lb3.jsonl (model build): 48 records: 24 fact (20 units, G0, landing, plan, runbook), 24 open.

Checks: check-numbers.mjs on lb2.jsonl: pass 44, fail 0; on lb3.jsonl: pass 48, fail 0 (after fixing the plan note's source and shortening G0). Dry runs of tools/journal.mjs (--prefix lb2, --prefix lb3): nothing refused, nothing written.

Doubts:
- Dates are the files' modification days (1 or 2 Dec for the Rust move, 2 or 3 Dec for the model build); git has no added-date for most (untracked or committed later). Runbook and some mb files show 2026-12-03 although the lookup list says 2 Dec.
- "Main things built" per Rust group is a short summary I wrote from the first 105 characters of each unit's "what", not from the full hand-backs.
- Model facts and open items are built from the Haiku extracts, not from the NOTES files; figures are cut at about 90 bytes. Open items in claims are cut at about 100 bytes and show at most four per unit and file, so not all are listed; the rollup tables hold all of the Rust ones.
- fp-L joined fp-K, fp-T joined fp-R, l2 glue and skel joined. A-picture-2 outcome is unknown (pointer only); the runbook's too.
- Verdict text is shared by the units of one group review (two or three units each); mb-CHAN, ENV, FLOOR, PARSE, QUEST, SMOKE, STORES have no verdict.
- mb-GRAM-NOTES.md and the two build logs in model-handback were not in the extracts and are not covered.
- A temporary copy of the generator was written to tools/ for one second and deleted; no other file outside the five was written.

- Dry-run warnings only: four lb2 records (the l3 and one more group) are over 1500 characters because of long evidence lists; two lb3 open records quote "replaced" and "overrides" from the hand-backs, with no supersession meant.

DONE ROLL-A
