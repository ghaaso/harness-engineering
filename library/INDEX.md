# Library board: what every session needs (version 2, 2026-12-04)

This file is hand-written: the look-up table below, which the start hook carries into every session. The rest of the board is generated from the journal by `node tools/board.mjs` (after every append; the files are not tracked, so in a new clone run it once) into `library/board/`:
- `board/START.md`, the start part: the owner's newest rulings and the NEXT task (the start hook carries it with the table).
- Read on demand, newest first, one line a record, in pages of at most 12,404 bytes: `board/rulings.md`, `facts.md`, `results.md`, `status.md`, `hypotheses.md`, `mistakes.md`, `open.md` (every open task that no later record closes), `corrections.md`, `pointers.md`, `files.md` (a row for every journal file, with words to search it for).
- Hand-written, on demand: `KNOWN-GAPS.md` (what the library does not hold; read it before saying "not recorded").
Words: `GLOSSARY.md`. Rules and how to add records: `README.md`. One record: `bash library/lookup.sh -f <id>`; by word: `bash library/lookup.sh <word>`. `node tools/board.mjs --check` holds the board to its caps in bytes and refuses a line of this file or of `KNOWN-GAPS.md` that names a superseded record.

## Before you do this, look this up (one record answers it first)
| You are about to | Look up | In short |
|---|---|---|
| Ask the owner how something should work, or which option | r57-0001, r57-0151 | Do not; derive, compute or measure. The question tool refuses a question not starting "approve:", "cap:" or "fact:" |
| Set a limit, a timeout, a threshold or a budget | r57-0002 | Computed against the objective, not his preference |
| Start a helper or a child session | r58-0077, r57-0150, r57-0034, r57-0035 | Follow `harness-kit/ORCHESTRATION.md` and the tier routes, with no orchestration document made up for the occasion; the smaller model and the lower effort wherever the output would be the same (the owner, 2026-12-02); routes from kind of job to model; the hook refuses the rest; in the build only as its orchestration document plans; Fable for an orchestrator whose children have children |
| Choose or check the model of a helper | r57-0150, r57-0120, r57-0108 | The routes, the hook, what an agent definition does not fix |
| Decide how many helpers, sessions or heavy commands run at once | r57-0414, r57-0710, r57-0707 (how it is built in), t8-0108, t8-0110, o2-0401, o2-0403 | A number per resource, run at the smallest, token windows and the parent's window included (version 2); the count gate refuses a start past 20 or a declared width, the fan-out gate one whose limits pass the cap (t8-0108, t8-0110); the rest untested |
| Decide how many workers one check can feed | c1-0300, c1-0301, c1-0400, c1-0401, c1-0408 | One slot: N* = (S + Z)/S [quoted]; c slots: c (S + Z)/S, computed, a hypothesis; waits start below it |
| Raise what the check can carry | c1-0403 to c1-0405, c1-0310, c1-0329, c1-0330, c1-0324 | Shorten the run first (Ekstazi: 32 % on average, 54 % on long suites), then batch what waits, then test ahead on the success path; the ranking is a hypothesis |
| Batch changes at the check | c1-0311, c1-0312, c1-0314 to c1-0317, c1-0402, c1-0404 | Dorfman [quoted]: best pool 11 at 1 % failing, 3 at 30 % (1 % saved); pays only where changes wait; the large CI gains came with many concurrent builds |
| Let two writers change one file | r57-0415, w1-0400 to w1-0407, r57-0128 | Floor: own copies, every landing through the check; then reshape hot places, version-checked writes, claims below the file, wait for a hot pair; no default owner; all hypotheses (version 2) |
| Let model sessions write one file under version checks | w1-0353, w1-0354, w1-0356, w1-0401 | STORM [quoted]: 82.5 % against 63.8 % for own worktrees, 66.4 % for one agent, at most 4 writers, one preprint, no repeated runs; bash writes bypass it |
| Fix the order of writes before units start | w1-0331 to w1-0334, w1-0357, w1-0405 | Order first needs each unit's sets in advance [quoted], which sessions do not know; a dependency-ordered plan survives (preprint, gpt-5-mini); landings go in one order through the check |
| Make a unit wait for a hot place, or redo it | w1-0403, w1-0327, w1-0335 | No general answer in the literature (w1-0327); compute per pair from redo tokens and wait; better, take the hot write out of the unit |
| Decide what to do when a job is slow | r57-0414, r57-0129, o2-0401 (memory), o2-0403 (the check) | Find which resource gives the smallest number |
| Ask whether more work side by side uses more tokens | r57-0414, b1-0125, r57-0115, r57-0514 | The same tokens in total except redone work and a waiting session's re-reads at each wake; reasoned, one trial |
| Pace a refilling token window | r57-0414, r57-0813, a1-0400, a1-0402, a1-0312 | Keep a reserve for running units, protect later demand (the owner's own use) until the reset, spend the rest at once while the queue fits; until Q37 measures later demand, re-plan at (1 - u)/(1 - s) from u > s; hypothesis on quoted forms |
| Decide whether a unit may start under two or more windows | a1-0403, a1-0312, a1-0314, a1-0317, a1-0318, a1-0404 | Fit in every bucket (RFC 2698, ATM [quoted]); for our windows fit all, prices summed, each kept, not "the dearer binds" (hypothesis) |
| Rely on how the provider's windows reset | a1-0323 to a1-0330, a1-0501, a1-0504 | 5-hour period from the first message, resets in full; weekly at a fixed time per account; no sizes, no carry-over rule [quoted, pages fetched 2026-11-19] |
| Choose a dearer or a cheaper model while a window binds | a1-0405, a1-0507, a1-0332, a1-0333 | Value minus summed price x window usage, a redo counted (hypothesis); no saving read in tokens on code |
| Choose which unit starts next | r57-0416 | Fit filters; in a short window value per token, the oldest held unit first at the reset; memory or the check: a reservation for the oldest; worker-only units: version 1's order until Q34 |
| Schedule a few long units | a1-0406, a1-0337, a1-0338, a1-0342, a1-0407, a1-0408 | Reservation for the oldest unit that does not fit, shortest first behind it (EASY++: wait -23 %, four logs replayed [quoted]); one-worker units: first come, first served |
| Work on the owner's B+ tree (the tree, splitting or merging sessions) | r58-0063, r58-0603, r58-0200, r58-0081 | His purpose (2026-12-02, first given 2026-11-13): keep every session's context window in its best range by itself, modelled on the whole of database B-tree engineering (split, merge, store and prune, log, concurrency), plugged into kit v2; not the research tree's purpose (r57-0047); brief `research-tree/build/briefs/CONTEXT-TREE-BRIEF-2026-12-02.md`; the pipeline architecture, passed by him on 2026-12-02 (r58-0081): `docs/program/hypotheses/CONTEXT-TREE-PIPELINE-2026-12-02.md` |
| Choose the tree's shape for work that grows while it runs | t1-0401, t1-0405, t1-0300, t1-0304, t1-0111 | B-link split of unstarted keys, posted by one script step; a small remainder to a sibling or the next wave (hypothesis on quoted mechanisms); split or hand-over still open (t1-0111) |
| Choose more coordinator rounds (epochs) or an inner level | t1-0402, t1-0406, t1-0335, t1-0339, t1-0340, t1-0504 | Whichever costs fewer tokens; a level only where its summary compresses and its children run at once; untested |
| Cut the coordinator's tokens in the tree | t1-0403, t1-0500, t1-0108, t1-0117 | Fewer parent wakes, rank 1 by the cost it acts on (97 % of tokens re-read a window, other repositories); tokens per wake not measured |
| Cite a figure on merges that are clean but wrong | r57-0305, x06-0356, x06-0360 | Human teams; shares of all merges, of clean merges, or of correct builds: say which |
| Stop a helper writing outside its files | r57-0105, r57-0402 | Seen working once |
| Start a session in a new folder | r57-0026, r57-0122 | Check the tier hook first |
| Start work nobody asked for | r57-0007 | Not without his word |
| Run a test, a review or a model run | r57-0004, r57-0033, r57-0417 | Only if the result changes what is done next; check before work is stacked on a part, the rest once at the end |
| Use a rule from a design document | r57-0010 | Proven, measured here, or hypothesis; say which |
| Choose how a rule is enforced | r57-0011, r57-0151 | Hooks or scripts, whichever works best, or both; what is enforced today and what it cannot see |
| Change a journal line or an archived file | README rule 1, r57-0151 | Never; the record guard and the commit check refuse it; a correction is a new record |
| Choose a method from one measurement | r57-0015 | The bottleneck depends on the workload |
| Cite a figure from a paper | r57-0014 | Quote it from the paper, not a summary |
| Read a paper behind a sign-in or a bot check | r57-0014, "Known gaps" | Find the open copy; else list it for the owner's sign-in, never get round it |
| Rest a decision on a record whose id begins with `x` | r57-0130 | Read the place it cites first: 71 % of fill 1 were checked by script only |
| Save a finding | r57-0016 | A structured record; steps in `README.md` |
| Add a record | r57-0016, t8-0113 | Only through `node tools/journal.mjs` (dry run, then `--append`); the guard refuses any other write under `journal/` |
| Write a skill or anything every session loads | r57-0019 | Only at source quality |
| Report to the owner | r57-0017 | Short; what is and is not; plainly not sure |
| Carry on past a large context | r57-0008, t8-0107 | Hand over to a fresh child session through files; the window ceiling hook refuses calls above the session's line except the hand-over ones (t8-0107) |
