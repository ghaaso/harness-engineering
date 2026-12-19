# Brief: positions for code, the solution (kind analyse, model Fable)

Deliverable: `docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md`

The owner's words outrank this brief. They are verbatim in `research-tree/build/KIT-SANDBOX-PLAN.md` (every block
headed "His words"; the last three are the ones this work answers). Read them first, in full.

## What he asked for

The kit's final design can only be fast if a job's pieces can be written side by side. A genome pipeline can do that
because a genome has a coordinate that says what is near. He wants the same for code: "proper solid positions to the
code so that the speed up and it all works like the genome stuff". One session studies the field that knows this,
from learning material and not from research papers, works out the ways of solving it, and puts a hypothetical
solution in front of him. He also asked whether a graph is the best way to give positions at all, and said that if it
is a graph, "it is of utmost importance that the graph be optimized for our use case and not just be a general
graph. Building the graph optimizations themselves will play a big role in the whole pipeline." Model tests come
after your solution, not before.

You are the one who designs, so you read what your choices lean on yourself, in full (`CLAUDE.md` rule 9). No helper's
summary is the basis of a choice. A helper may only locate material.

## Start from what exists

- The design: `harness-kit-final/ARCHITECTURE.md` sections 1, 3, 4, 5, 7 and 9 (the map, locating, the template, the
  cut, what a request holds, the looks), and behind them the decision blocks they name in
  `docs/program/hypotheses/KIT-FINAL-HYPOTHESIS-2026-12-10.md` (open those blocks, not the whole record).
- What the last round already read of this field: the five code-structure accounts under
  `research-tree/build/units/kit-final/accounts/` (names holding `codestruct`), 316 entries, and the field's earlier
  file `research-tree/build/units/kit-speed/arch/LANE-C.md` with its audit `arch/audit/AUDIT-C.md`. An account is a
  reader's text: a choice of yours that leans on one opens the source first. The source texts are public; their web
  locations are in `handover/kit-v3-build-2026-12-10/01-reading-sources.md`, and copies are on this PC under
  `C:\Users\User\Documents\projects\research-runs\`.
- The files in `docs/program/learning/` (read them in full; they also show the form of a learning file), and
  `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`.

## Then learn what is missing, from learning material

Find learning material whose scope is at least the task's (rule 9: courses, lecture notes, textbook chapters, a
tool's own manual for mechanics; no word from him is needed for it, its download included; write source, size and
why the scope fits into your state file). A paper is read only where no learning material covers a point, and then
for its mechanism, never for a results table. No project name, path or code goes into any search or request. The
fetch tool returns a summary: read the real text (`curl --ssl-no-revoke`, then `pdftotext`; the memory notes on fetch
summaries and on slow downloads have the recipes). Write each part of your learning notes as soon as its source is
read.

The topics below are where to look. They are not a method and not an answer: you learn the methods from the
material and are handed none.

1. **What can carry positions for code, and what each can and cannot guarantee.** The map of who reads and writes
   what (dependence, calls, types, slicing, what a program can and cannot see in code without types); the tree of
   modules and packages; regions, ownership and effects; when two pieces may run side by side (compilers) and when two
   changes conflict (databases); nearness learned from history or from meaning. Is a graph the best carrier, and of
   which relation?
2. **If a graph: the graph made for this use, not a general one.** What its nodes are and at what grain; which kinds
   of link it holds; which links must be exact and which may be likely; how it is built by programs with no model;
   how it is kept current when code changes; which questions it must answer for the kit (are two places independent;
   what does a place reach; which pieces stay connected; which tests reach a place; what must a place be shown) and
   what each costs in time and memory at the size of real codebases; how it is stored and indexed for those questions.
3. **The cut.** How pieces are chosen so that the fewest links span them, the pieces are of like size and the chain
   of true dependence is short; what removes a far link before grouping (the design's four removals and what the
   field teaches beyond them); what no method removes and stays the problem's.
4. **Where a learned model on the graph fits and where it must not decide.** The owner has built graph models that
   rank the files a change needs; the design so far has no trained part.

## What the solution has to state

- The carrier, chosen against its alternatives, with what each guarantees and what would refute the choice.
- The graph as an engineered thing: every choice of item 2 with its reason, its cost and its size as a derivation,
  and what is measured to settle each number.
- The cut and the removals, with the law for what they can reach (the design's bound is 1/h for the largest piece
  and 1/(s + (1 - s)/p) for the whole).
- **Two derivations he asked for.** (a) What the solution gives against one line of the same work, where four lanes
  can never give more than four. (b) What it gives against the vendor's session as shipped on the same job, where
  the work for each piece differs too (a session spends several requests on a piece; the design spends about one),
  so the two gains multiply. Say which parts of each are measured, which derived, which assumed.
- What positions change on the test side of the lanes (only the tests that reach a piece).
- How the sandbox tests of `KIT-SANDBOX-PLAN.md` change with the solution in them.
- The count: a second session is counting, with no model, how real past changes are tangled and by which kind of
  link (`research-tree/build/units/kit-positions/COUNT.md` when it exists). Use it where it bears on a choice. If it
  is not there when you write, say which choices wait for it.

## Form

- Learning notes: `docs/program/learning/MECHANISMS-CODE-POSITIONS.md`, in the form of the files there: mechanisms
  with what each can do, what it cannot, and the counterexample, with the source's page; "Sources" first (address,
  bytes, what was read, why the scope fits). No leaderboard tables, no "X beat Y", no published gain as a reason.
- The solution: the deliverable above, in the hypothesis gate's form (`node tools/check-hypothesis.mjs <file>` prints
  ok; the memory note on gate tripwires names two traps when writing such a file). Every decision with its
  alternatives, the strengths and weaknesses of each for our use, why the choice follows, what would refute it. Each
  mechanism carried with its law, its condition and its size (his word of 7 December on kit v2: "generic and
  simplistic"). Where nothing decides, do not pick and do not ask him: name the measurement that decides, and the
  value used until then.
- A picture of the solution as a pipeline (a draw.io file with PNG beside it) and a page for him, published
  privately: the picture first, few words, nothing dropped; no file paths, record ids or unit codes on it.

## Limits

token limit 17 M (expected about 13 M, basis r58-0067 hc1-0110)

No adversarial review, no refuter, no panel (his ruling of 9 December). No build, no model test, no run on any
codebase: the count is another session's. Nothing installed. You write your learning notes, your deliverable, the
picture, and your own state file `research-tree/build/KIT-POSITIONS-STATE.md` (your `Session` line, a line `Cap 17 M
tokens`, the meter reading, the sources with sizes, where you stand); nothing else in the repository. Keep each shell
call under 240 s. If a gate refuses a call, do not work round it: note it and go on. If your window nears its line
before the solution is written, write what is decided into the deliverable and what is left into your state file,
and say so to him; do not thin the reading to fit. If the work would pass the limit, stop and ask him with "cap:".

Done: the form check prints ok on the deliverable, its last line is `DONE`, the page is published, and your report to
him gives the solution in plain words, the answer first, short, with what is still not known.
