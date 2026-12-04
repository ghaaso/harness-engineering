# lib2-r5 hand-back (R5: the owner's standing instructions as ruling drafts; M09, M11, M14)

## What changed and why

Nothing in the journal, the memory folder, CLAUDE.md or the README was written. Two files were made:

- `research-tree/build/library-fix/round2/lib2-r5-drafts.jsonl`: 29 draft records for the top session to append (no `id`: the tool assigns them; `date` is the day it became true, `by` is left for the tool). 15 rulings (his words quoted), 1 mistake (Topaz licence), 1 fact (Docker socket), 4 adjudications (M11), 8 replacement records (M14, list fields as lists).
- `research-tree/build/library-fix/round2/lib2-r5-map.md`: each of the 30 dated instructions and CLAUDE.md's rules, the ruling that holds it (existing id or draft line) and where it lives today.

Finding: 13 of the 30 already have a ruling that lookup shows in its first ten lines (the audit's loose match counted up to 18); 17 had none. CLAUDE.md rules 2, 3 and 4 have no ruling record either (the map). Quotes: taken from the repository file that holds his words (verified word for word), otherwise from his typed message in the session transcript (outside the repository, verified word for word, cited by transcript id in the draft's note); for three drafts no verified words exist: big picture (two fragments from the memory entry only), plateau and Rust build folders (none). The journal tool's bound on a claim (564 bytes, R3's CLAIM_MAX) refused three replacement records, so those three carry the first part of the claim and the rest, unchanged, in the note.

## Checks and results

- Dry run `node tools/journal.mjs research-tree/build/library-fix/round2/lib2-r5-drafts.jsonl --prefix lib2r5`: exit 0; 36 ids shown; 11 warning lines. First lines: library/journal/2026-12-04/lib2r5.jsonl  (new file) /   {"id":"lib2r5-0001","kind":"ruling","status":"owner","claim":"The owner ruled that a monitor or status page he reads must be understood at a glance, not by reading extensive tables: it must let him view, understand and decide from it, live, con
- Quotes against their sources: glance: verbatim in the typed message, transcript 6e74b4b6; big-picture: UNVERIFIED: fragments only in the memory entry; hung-job: verbatim in research-tree/build/IMPROVE-STATE.md; from-what-he-gives: verbatim in the typed message, transcript b9f8b72e; structural: verbatim in research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; name-the-field: verbatim in research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; speed-from-work: verbatim in the typed message, transcript 13fe10f2; estimate: verbatim in the typed message, transcript 470516f5; never-unknown: verbatim in research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md; first-page-nine: verbatim in research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md; plain-wording: verbatim in the typed message, transcript 22e6c7c3; diagram-pipelines: verbatim in the typed message, transcript 22e6c7c3; tree-nodes-lines: verbatim in the typed message, transcript 34cb9690.
- Lookup check of the 13 existing: proof of concept before build lc2-0001 (line 2); a brief carries his words lc2-0002 (line 1); no procedural creep r57-0063 (line 2); generalise across repositories r58-0011 (line 1); read the material yourself (a hypothesis strong before a test) r58-0012 (line 1); graph of thoughts r58-0027 (line 1); commit and push before limits r58-0030 (line 3); branch scheme r58-0008 (line 6); no self-made method lc2-0009 (line 1); first screen sparse fp1-0005 (line 1); teaching material scope r58-0061 (line 3); owner track vs teammate r57-0057 (line 1); derive the architecture r58-0021 (line 1).
- The audit's "Check" (all 30 in the first ten lines) can run only after the append for the 17 drafts.
- Not run: the journal tool's `--append`; the unit tests (no code changed).

## Tokens

Counted with count-tokens.mjs (my transcript, once per message id): 14f2ba66-3c98-403a-8390-db964395ba04  1 files  30 messages  4.60 M against the limit of 5 M.

## README notes (for R9)

Add one rule: a standing instruction of the owner is a ruling record carrying his words; the memory entry and the CLAUDE.md rule point at its id, and the record is the source when they differ. Add the sentence that a ruling taken from memory carries the evidence path of the memory entry (outside the repository) when no repository file holds his words, and its note says where the words were verified.

## Notes for others

- Top session: read the drafts (especially the three with no verified words), then append with `node tools/journal.mjs research-tree/build/library-fix/round2/lib2-r5-drafts.jsonl --prefix <your prefix> --append`; the tool assigns ids and puts the memory-path evidence in as given. Then add "ruling: <id>" lines to the memory entries and CLAUDE.md rules (the map lists which). Rules 1 to 4 of CLAUDE.md: see the map.
- R3 (journal tool): if a claim bound or a required `handles` arrives, the longest draft claim is 549 characters and every draft has handles.
- The memory entries of the audit's six "no record" instructions and of the twelve "no ruling" ones are covered by the drafts (the map).

## What is left

Appending, the pointers in memory and CLAUDE.md, the README rule, and the first-ten-lines check for the drafts; the words of the plateau and Rust build folders rulings if the owner's messages are found (plateau: session 7a07b86e near 2026-11-25 10:50 UTC).

done
