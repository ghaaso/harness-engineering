# Failed rounds, from their measured cause: the brief (11 December 2026)

> **Correction, 11 December 2026, 13:00 UTC.** Where this file says the failed rounds failed on errors between places that had each passed their own check, the logs read failing check by failing check say otherwise: each failed round failed on one place left without an accepted change, and no two accepted places misfitted (0 of 1,005). Source: `research-tree/build/KIT-ROUNDS-REDO-STATE.md`. Current facts: `research-tree/build/KIT-CURRENT-FACTS.md`.

Written by the positions session (098f62e2, Fable) on the owner's word. One session works from this file. Facts
about the kit come from `research-tree/build/KIT-CURRENT-FACTS.md`; where this brief and that file differ, that file
is the later one. The owner's words in section 1 outrank everything else here.

## 1. His words (verbatim, 11 December 2026)

On how flaws are fixed: `research-tree/build/briefs/KIT-ARCHITECTURE-FLAWS-2026-12-11.md`, section 1 (rules around
a flaw are a workaround; sort each issue by its nature; learn how that kind of flaw is handled, then fix it at its
level). Then, on the table of issues:

> okay this table of bottlenecks cant you run these in parallel like we did the architecture one and then once they're all done we'd test them emulate them?

Asked "cap: start the redo of the failed-rounds fix and the emulator here, in parallel, under 50 M tokens?", he
answered:

> Yes, 50 M

## 2. The issue

In the four logged runs of kit v3, 3 of 8 rounds failed, and all three failed at the whole check, on build and type
errors between places that had each passed their own check [m]. None failed on a place left unaccepted. After such
a round the kit went back to a new plan request and, once, wrote 329 of 348 places again. An hour or more was lost
on the largest job.

Field 3's design (`docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md`) repaired another cause, a
place left over, which the logs do not show: do not build on it. The architecture design
(`KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md`, D245) expects the same kind of fault where two units meet and
has no measurement of it. A test of that design by hand is running and will show real failures at its join, if any
(`research-tree/build/KIT-UNITS-TEST-STATE.md`).

## 3. What the session does, in order

1. **State file first**: `research-tree/build/KIT-ROUNDS-REDO-STATE.md`, first lines `Session <first 8 characters of
   your session id>` and `Cap 16 M tokens`. Keep it current; write files early.
2. **Establish the cause from the evidence, before any reading.** The raw logs are at
   `C:/Users/User/Documents/projects/research-runs/teammate-raw-2026-12-11/kit3-final-fomi-raw/` (read only; another
   project's code: nothing from it leaves this PC). Each run's `kit/facts.jsonl` holds the whole-check records with
   the failing step's output, the generation and template records, and one record a request; `kit/template-*.txt`
   holds each round's plan; `research-tree/build/units/formula-paper/C1-LOGS.md` and its programs
   (`kit-sandbox/scripts/v2/formula/logs/`) show how the logs are read. For each failed whole check: which places
   did not fit; what kind of misfit it was (a signature against the plan, a name that is not there, an import, a
   type the plan left open, a place that kept its old text, something else); whether that place's own check could
   have seen it and why it did not; and whether the positions design's rule (a place depends on its neighbour's
   outline, not its inside, with its four cases where the inside must be read) predicts it. Counted, with the
   evidence lines.
3. **Sort the issue by its nature**, with the method already written:
   `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` (kinds by the smallest change that removes an issue; how
   a cause is established). Say which founding choice it follows from.
4. **Learn how that kind of fault is handled**, from teaching material at least as wide as the problem, read by you
   in full (CLAUDE.md rule 9; courses, lecture notes and textbook chapters first; public sources; source, bytes and
   why the scope fits in the state file; texts under
   `C:/Users/User/Documents/projects/research-runs/kit-rounds-redo-2026-12-11/`, each in its own folder; about
   300 K tokens of text at most). Pointers, not a method, and not a complete list: parts built apart that must fit
   (interfaces and contracts between modules, separate compilation, the ways of integrating parts and what each
   finds when, what a check against a stand-in can and cannot see); changes that join cleanly and are wrong (the
   record: `bash library/lookup.sh x06-0356`, `r57-0305`); this repository's `MECHANISMS-CODE-POSITIONS.md` and the
   recheck `docs/program/hypotheses/KIT-POSITIONS-RECHECK-2026-12-10.md`. Name the classical problem.
5. **Write the mechanisms**: `docs/program/learning/MECHANISMS-FITTING-PARTS.md`: for each, what it does, its law or
   bound with its conditions, what it cannot do, the counterexample.
6. **The repair at the level of the cause**, for both designs on the table: the kit of single places, if it is
   kept, and the units design (its seams, its landing line, its mending session). What must be true before two
   parts are written apart so that they fit; where a misfit is caught and what that costs; what is done again when
   it is caught. Alternatives with what each is strong and weak at for this use; the choice; what would refute it;
   its effect on the seven measures; what has to be measured, each with its size, and which of it the test by hand
   or the emulator (`research-tree/build/briefs/KIT-EMULATOR-2026-12-11.md`) already gives. No rule that only works
   round the misfit: if the cause lies in a founding choice, say so and change the choice.
7. **Deliverable**: `docs/program/hypotheses/KIT-ROUNDS-FROM-CAUSE-HYPOTHESIS-2026-12-11.md` (decisions D250 to D259
   in the form the method rules fix, `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`;
   `node tools/check-hypothesis.mjs <file>` passes).
8. **Report.** Your last message is for the owner: the answer first (what the misfits really were, of what nature
   the issue is, what changes, what is not known), plain words, a handful of numbers, no file paths and no record
   ids. Under 2 K tokens.

## 4. Limits

- Kind analyse, model Fable, no helper and no session of your own. `token limit 16 M (expected about 10 M, basis the
  counted field sessions of 11 December: 6.10 to 11.50 M)`. Count with
  `node C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/tools/sum-session.mjs <your id>`
  after the reading. If the work would pass 16 M: stop and ask him with "cap:".
- No model run, no pipeline run, no build, no install. Programs that read the logs and count are allowed, under
  `kit-sandbox/scripts/v2/formula/fields/ROUNDS/`, outputs under `runs2/formula/fields/ROUNDS/`; change no existing
  program or document. Shell calls under 240 s.
- No project name, path, identifier or code goes into a web search or an outside request. A web fetch tool returns
  a summary: fetch files with `curl --ssl-no-revoke` and read the text.
- Shared checkout: touch only your own files; commit nothing; never stash, reset or switch branches.
- Every number carries how it is known. Four runs of one build on one codebase are what they are: say what they do
  not show. The repair is general: any codebase and language. Design questions are not put to him.
