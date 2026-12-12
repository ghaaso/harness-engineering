# The kit's flaws by their nature, and the architecture: the brief (11 December 2026)

Written by the positions session (098f62e2, Fable) on the owner's word. One session works from this file. It takes
the place of the joining session planned in `research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`
(read that file's sections 1 to 6 too: the pipeline, the formula, the record, the marks and the limits are the
same). The owner's words in section 1 outrank everything else here.

## 1. His words (verbatim, 11 December 2026)

After field 3's repair of the lost rounds was described to him as structural:

> You call those structural fixes, but I'm seeing it as rules and regulations to work around this flaw, not an actual architectural fix. The pipeline is still flawed. We're just restricting and putting rules here and there to work around these methods. So this is not a good way to deal with architectural things. I think we need to investigate the issues that are and what nature of those issues are, which are either rule-based, structural, architectural, or whatever kinds of. Make a list and then have helpers learn how architectural, structural flaws are handled and fixed, and then move forward with that. Are you understanding this? Our way of fixing things, I think, is why it's taking so long, and we're failing here and there.

A few minutes later:

> Also, yes, measure how often the last session also fails, etc., etc., and do that measurements as well.

Earlier the same day (the other brief's section 1 has the rest): only jobs of an hour or more matter; one optimised
part (the splitting) does not make the pipeline bad; every bottleneck goes through its field.

## 2. Where things stand

- One real test: kit v3 as his teammate built it, eight runs, lost to a plain session
  (`research-tree/build/KIT-RESULTS-2026-12-10.md`; the audit `research-tree/build/units/kit-v3-audit/AUDIT.md`
  sorts what it found into faults of the build, faults of the test and costs of the design).
- The designs on paper: `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md` (what v3 built: one request
  a place by a worker with no tools that holds nothing; a plan by one head first; every change through a row of
  checks; closed rounds; all-or-nothing hand-back), `KIT-FINAL-HYPOTHESIS-2026-12-10.md`, the positions design and
  its recheck. The earlier architecture work: `KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` (five candidate
  architectures; writers as warm sessions on runs of nearby places) and its notes
  `KIT-ARCHITECTURE-2026-12-02.notes.md` (sections 1 to 3: a bank of 98 rules on how a production pipeline is
  engineered).
- The formula and its stress: the other brief's section 3.
- Five field designs of this morning, each a repair of one bottleneck inside the present architecture:
  `docs/program/hypotheses/KIT-FIELD-1-CHECKS-…`, `KIT-FIELD-2-LOOK-…`, `KIT-FIELD-3-ROUNDS-…`,
  `KIT-FIELD-4-LANES-AND-PLAN-…` (still being written when this brief was made; read it if it is there),
  `KIT-FIELD-5-REQUESTS-…`, each `-HYPOTHESIS-2026-12-11.md`, with notes under `docs/program/learning/`.
- The teammate's raw logs of four v3 runs:
  `C:/Users/User/Documents/projects/research-runs/teammate-raw-2026-12-11/kit3-final-fomi-raw/` (read only; another
  project's code: nothing from it leaves this PC). A session is measuring them:
  `research-tree/build/units/formula-paper/C1-LOGS.md` when it exists, its table (a) being what holds for any design.
- A table of the measurements the designs ask for is being collected:
  `research-tree/build/units/kit-fields/MEASUREMENTS.md` when it exists.

The coordinating session's own first list, given to the owner. Its kinds and its sorting are its own and
provisional: replace both with the discipline's.

| issue | kind it was given |
|---|---|
| the design assumed a plain session spends about 180 s a place; measured 1.5 to 10 s | aim |
| the design's end lines compare the kit with its own floor, never with a plain session | aim |
| one request a place, by a worker that holds nothing and has no tools: every piece is handed its context afresh and cannot test or mend its own work | architectural |
| a test run and a second-model look for every change | follows from the worker that holds nothing; fields 1 and 2 rewire it |
| a failed change is thrown away, never mended; one place left without an accepted change fails the round, because its old text no longer builds against the plan (measured on the logged runs) | follows from that worker and from all-or-nothing hand-back; field 3 calls in a session with tools |
| one plan by one model before any place, closed while a round runs, asked for again after a failed round | architectural |
| all-or-nothing hand-back behind one whole check | architectural, kept for quality |
| second writers on other models fail together | a rule: a mechanism whose premise proved false |
| widths below the design's; the third round as a hard stop; planted faults on three changes in ten | rules and settings |
| crashing stand-ins; a neighbour's stand-in blamed on the place; the whole plan redone after one failure; steps inside a wave one after another; no path for small jobs | faults of the build |

## 3. What the session does, in order

1. **State file first**: `research-tree/build/KIT-ARCHITECTURE-FLAWS-STATE.md`, first lines `Session <first 8
   characters of your session id>` and `Cap 20 M tokens`. Keep it current; write files early.
2. **Learn how flaws of this kind are handled**, from teaching material at least as wide as the problem (CLAUDE.md
   rule 9; courses, lecture notes and textbook chapters first; you read every text yourself, in full; public
   sources, source, bytes and why the scope fits in the state file; texts under
   `C:/Users/User/Documents/projects/research-runs/kit-architecture-flaws-2026-12-11/`, each in its own folder;
   about 400 K tokens of text at most). The question to the material: how is a flaw of the architecture or of the
   structure told apart from a fault of a rule or of the building; how is its cause established; how is it repaired
   rather than worked around; what marks a workaround. Pointers, not a method, and not a complete list: the
   architecture of software and systems (how an architecture is judged against measured qualities; what separates a
   local tactic from a change of architecture; how architectures decay and are rebuilt); principles of system
   design (modules, coupling, where state lives, where a check belongs); engineering design theory on coupled
   designs and on contradictions that are removed rather than traded; systems thinking on fixes that treat the
   symptom. The earlier bank of 2 December is prior work: build on it and say what it lacked for this question.
3. **Write the method**: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md`: the kinds of flaw in the
   discipline's own words, the test that tells one kind from another, how a cause is established, how each kind is
   repaired, what a workaround looks like, and the counterexample for each.
4. **Diagnose the kit by that method.** Every issue (the test, the audit's three kinds, the formula's terms, the
   five field designs, the raw-log tables if present) with its kind, its evidence, and the founding choice or
   assumption it follows from. The chain from what was seen to its causes as a graph, every link with its evidence
   and its mark. For each of the five field designs: the level it acts at, and whether it removes a cause or
   compensates for one.
5. **The repair at the level of the cause.** What must change in the founding choices (the unit of work and what it
   holds; where independence comes from; where checking lives; what is handed back and when; the aim and its
   baseline, which is to beat a plain session on jobs of an hour or more), written as requirements. Then whole
   architectures side by side, among them the plain session itself, plain sessions side by side on a cut of the
   job, the kit as designed, the candidates of 2 December, and whatever the discipline adds; the choice by the
   method, with what each alternative is strong and weak at for this use, and what would refute the choice. The
   field designs and the positions design are parts for the chosen architecture where it needs them; they are not
   its plan. Where the formula's structure still holds, compute its figure in the other brief's baseline cells and
   on a job of one hour and of six; where the new architecture needs other terms, write them. Attack your own
   design before calling it sound: how it fails, who runs each rule, what it costs in each of the seven measures.
   Name what is measured first, with sizes.
6. **Deliverable**: `docs/program/hypotheses/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md` (decisions D234 to
   D249 in the form the method rules fix; `node tools/check-hypothesis.mjs <file>` passes), and one page for the
   owner, published privately: on the first screen, sparse, the issues by their nature, the causes they come from,
   the architecture drawn as a pipeline and its figure against a plain session, everything that is computed and not
   run marked so; the detail on demand. The page is the one picture he sees before anything is built.
7. **Report.** Your last message is for the owner: the answer first (which flaws are of which nature, what the
   causes are, what changes, what is not known), plain words, a handful of numbers, no file paths and no record
   ids, the page's link. Under 2 K tokens.

## 4. Limits

- Kind analyse, model Fable, no helper and no session of your own. `token limit 20 M (expected about 14 M, basis
  the counted field sessions of this round: 6.10, 7.33, 8.98 and 11.50 M, with a wider reading and the page)`.
  Count with `node C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/tools/sum-session.mjs
  <your id>` after the reading and before the hypothesis. If the work would pass 20 M: stop and ask him with "cap:".
- No model run, no pipeline run, no build, no install, no experiment. Programs that compute with the formula only,
  under `kit-sandbox/scripts/v2/formula/fields/ARCH/`, outputs under `runs2/formula/fields/ARCH/`; import the
  existing programs, never change them. Shell calls under 240 s.
- Privacy: no project name, path, identifier or code goes into a web search or an outside request. A web fetch tool
  returns a summary: fetch files with `curl --ssl-no-revoke` and read the text.
- Shared checkout: touch only your own files; commit nothing; never stash, reset or switch branches; no journal
  records. The teammate's branches and files are read only (`git show origin/<branch>:<path>`).
- Every number carries how it is known; a formula's figure is an estimate, not a test. The design is general: any
  person's codebase and language. Design questions are not put to him; a question starts "approve:", "cap:" or "fact:".
