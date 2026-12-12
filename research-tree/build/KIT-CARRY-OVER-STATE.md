Session b8b6d20e
Session cec047a4
Cap 45 M tokens
Continued by session 9216cec2

## The second session's log (9216cec2, kind analyse, Opus, token limit 12 M; 11 December 2026)

- Counted with `kit-tokens --session b8b6d20e-…`: the first session 13.76 M (25 messages, Fable), its six readers
  4.22 M (Sonnet: 0.18, 0.27, 0.37, 0.52, 1.18, 1.69 M), in all 17.97 M of the 45 M cap; 27.0 M left, over this
  session's 12 M.
- Step 1 done: `carry-check.mjs` run; it ends "ALL DECISIONS HAVE A ROW AND EVERY READER ROW IS PLACED ONCE", no
  duplicate row, nothing to repair. Its output kept as `units/kit-final/CARRY-CHECK.txt` (the name the table cites).
  The counts in section 1, point 2 of `CARRY-OVER.md` were already the program's: in 80 (K 29 + N 51), replaced 19,
  lost unseen 41 (put back 35, out on a measurement 4, switches off 2); ring 2: 105 in, 78 put in, 207 own part, 67
  out, 50 background.
- Step 2: both learning files read in full. Found then that a second session, cec047a4 (Opus, also started from
  b8b6d20e), is doing this same task at the same time and was ahead: it had written the hypothesis file, repaired it
  ("The record is written first"; "Four were overturned") and passed the gate, and had moved on to the picture. My
  copy of the draft (20:32) overwrote its repair; I put its two edits back exactly as its transcript gives them, and
  `node tools/check-hypothesis.mjs` answers ok (exit 0, 20:33). **9216cec2 stops here so that two sessions do not
  write the same files; steps 3 to 5 are cec047a4's.** Nothing else of this work was touched by 9216cec2 but the
  lines above and `units/kit-final/CARRY-CHECK.txt`.

# Carry the earlier work into the final pipeline: state file (11 December 2026)

Kind analyse, model Fable. Brief: `research-tree/build/briefs/KIT-CARRY-OVER-2026-12-11.md` (the owner's words in its
section 1 outrank everything here). Started by the kit's coordinating session. Six reading helpers of kind read on
Sonnet ran and ended (their lists: `research-tree/build/units/kit-final/tracks/`, 507 rows).

Deliverable: `research-tree/build/units/kit-final/CARRY-OVER.md` (last line DONE), with
`docs/program/hypotheses/KIT-FINAL-PIPELINE-CARRIED-HYPOTHESIS-2026-12-11.md` and
`research-tree/build/units/kit-final/final-pipeline-full.svg`.

## STOPPED AT THE WINDOW LINE: a fresh session is needed to finish (about five small steps)

The window-ceiling hook refused further calls at 931 K of context (15:40 UTC, 11 December). Only this hand-over and
results under `units/` could still be written. Nothing is committed. Nothing was built or run but two counting
programs and the formula copy.

**Done, on disk:**
1. `research-tree/build/units/kit-final/CARRY-OVER.md`: the answer, ring 1 (every decision D110 to D173 with its
   mechanisms, coded K, N, R, I, O, S), ring 2 (all 507 reader rows placed), the settlements, the formula, what was
   read. **Its last line DONE is not written yet.**
2. `research-tree/build/units/kit-final/carry-check.mjs`: written, **never run** (the refusal came at its first run).
3. `research-tree/build/units/kit-final/CARRIED-PIPELINE-DRAFT.md`: the whole text of the corrected pipeline in the
   hypothesis form (D272 to D283). It is staged there because the hook would not let a write under `docs/` through.
4. In the sandbox (`C:/Users/User/Documents/projects/kit-sandbox/`), all run and complete:
   `scripts/v2/formula/final/carried/` (`chains.mjs` the ring and chain count; `model.mjs` the formula copy with three
   switches; `run.mjs` the same sweeps; `compare.mjs` old against carried); outputs in `runs2/formula/final/carried/`
   (`CHAINS.md`, `CARRIED.md`, `FINAL.md`, `carried.json`, `chains.json`, `final.json`, `run.log`).

**Left to do, in this order (a fresh session; kind analyse; it needs no helper):**
1. Run `node research-tree/build/units/kit-final/carry-check.mjs` from the repository root. It must end "ALL DECISIONS
   HAVE A ROW AND EVERY READER ROW IS PLACED ONCE". Repair whatever it names in `CARRY-OVER.md` (a row id typed twice,
   a reader row placed twice or not at all: the part 2 rows were typed by hand). Then put its counts into section 1,
   point 2 of `CARRY-OVER.md` (rows already in = K + N; replaced on a stated ground = R; lost unseen = I + O + S, of
   them put back = I). These counts are the three numbers of the owner's message.
2. Read both gate learning files in full with the Read tool, no offset and no limit
   (`docs/program/learning/MECHANISMS-NEURAL.md`, `MECHANISMS-DATA.md`): the hypothesis gate asks it of the session that
   writes. Then write the draft's text to
   `docs/program/hypotheses/KIT-FINAL-PIPELINE-CARRIED-HYPOTHESIS-2026-12-11.md` and run
   `node tools/check-hypothesis.mjs <that file>` until it answers ok. Tripwires: the word "record" followed by a
   colon anywhere outside "Rests on"; a capital D or N followed by a space and a digit anywhere (write D166, never the
   letter alone before a number); every path after "record" and a colon must exist.
3. Draw `research-tree/build/units/kit-final/final-pipeline-full.svg`. Start from
   `research-tree/build/units/kit-final/final-pipeline.svg` (its style rendered clean). Two levels in one file. Top:
   the harness as five connected pipelines (the kit's job pipeline; the session tree; locating; the meter and what
   enforces; the store and the record), each a short chain of named steps, with lines to the stage of the job
   pipeline where it connects (section 8 of the draft has the connections). Below: the job pipeline in full, stage 0
   to stage 6 as in the draft's section 6, every mechanism a short line under its stage with the field or track it
   came from in a tag, and a mark on the lines that were put back. The split is its own panel: the map of positions
   (locations, typed links, outline by default and body in four cases), the rule (rings one hand, one-way reads are
   orders, the rest at once), the kinds of piece, the eight removals, what the cut reports. His notes: pipelines, not
   a wall of one-line boxes; nothing cut. Look at it once as rendered (headless Edge, the command is in the project
   memory "Local page build and preview"; cut a tall shot into pieces of about 1,350 px before reading it).
4. Append the line `DONE` to `CARRY-OVER.md`. Write the hand-over note into the shared notes folder
   (`C:\Users\User\AppData\Local\Claude-Data\claude_pzs8sxrjxfjjc\side-session-notes\local_048f2abc-a931-4c79-aa50-2db2fa667a0f`).
   Tell the coordinating session what to change in `research-tree/build/KIT-CURRENT-FACTS.md` (it is that session's
   file): section 4b gets the carried figures below and the two counts; section 5 gets "the cautious reading gains
   nothing below seven hours" as superseded.
5. The last message is for the owner: at most six short lines, plain words, at most three numbers (how much was
   already in, how much was missing and is put back, how much stays out and why in a word, whether the computed gain
   moved), then the picture. No file paths, no ids.

## The findings in short (so that nothing has to be read again to report)

- Most of the cross-field work is in the final pipeline under other names: the five field sessions read the 10
  December design's architecture file and kept its mechanisms by reference; the final pipeline cited the field
  designs and named none of it.
- Lost unseen and put back (code I): all of the graph-theory recheck but two switches (D165, D166, D169, D171, D172,
  D173); the life of a session worker (D152); the record, forms and enforcement (D148a to c, D149, D151); the meter
  (D145, D137d); reductions, forwarding forms, the resolve at the end, the outline test at acceptance (D129b, D129c,
  D159a, D131a); the base that moves (D131d); the pattern and the stored rule (D132c, D138b); the curve on a reduced
  job (D132g); the selector that names the active limit (D144); the measuring rules (D127c, D153, D153c, D154a).
- From the other tracks, never set against the kit before, put in: the first kit's suite in parts ([m] 596 s to
  120.4 s; four runs at once at 3.67 of four), its built landing and queue programs, rent-or-buy with the holder and
  the commit gate (the designs of 1 December: an answer from the record to the final pipeline's open issue that
  nothing predicts a plain session's pace), the stuck rule for a session, lean session starts, links across
  runtimes in the map, kept answers invalidated by the facts they read, what a successor's start must carry (the
  session tree's trial).
- Stays out on a measurement (code O): variants on other models (D117, D142), batches at the tests (D163a, D170).
  Switches that stay off: packing (D143a), opening a ring by pinned promises (D167).
- Two counts made here on the 57 recorded large jobs [c]: with outlines trusted the "largest connected piece" is one
  single large function in 46 of 57 jobs (rings in 8 of 57, at most 3 % of the lines at the 90th percentile); read
  cautiously the largest piece (64 % of the lines) is mostly one ring (52 %), the heaviest chain holds 58 %, and a
  greedy set of pinned promises that opens the ring is 83 % of its places.
- The formula, same sweeps, 16 lanes and 4 slots, outlines trusted, medians by kind [c, estimates]: at one hour 1.55,
  1.98, 2.31, 2.43 (it was 1.40, 1.76, 2.03, 2.06); at eight hours 3.01, 3.57, 4.02, 4.12 (it was 2.80, 3.23, 3.55,
  3.65). Of that, checkpoints in a session on a group give 1.46 to 2.24 and 2.99 to 4.03; the whole check in parts
  gives the rest and only where a suite runs one file after another. Cautious reading (0.58): the gate leaves the
  plain session from two hours on linked places and places that need thought (1.17 to 1.28 times), from six hours on
  like places; it was nothing below seven hours.

## Meter readings and tokens

- 11 December 2026, 14:58 UTC: weekly all models 64 %, weekly Fable 76 %, reset 17 December 06:00 UTC.
- Not counted from the transcripts yet. This session's window reached 931 K; its own spend is estimated at 10 to 13 M
  (about 25 calls). The six readers' windows ended at 72 K to 244 K (7 to 24 tool calls each); their spend is
  estimated at 4 to 7 M in all. Well under the cap of 45 M; the successor counts it with `kit-tokens`.

## Read (by this session itself)

In full: the brief; `harness-kit/ORCHESTRATION.md`; the current-facts file; the board; the 10 December design (all
5,116 lines); the positions design; its recheck; the redesign of 8 December; the final pipeline; the architecture
design; the redo of failed rounds; the five field designs; the step 3 carry brief; the six readers' lists; the
pieces count; `model.mjs`; both gate learning files. In part: the 10 December round's state file (lines 1 to 683);
the positions state file (last 215 lines); the positions count (lines 1 to 60, 255 to 284); `run.mjs` (the sweep
sections). The lines of ring 2 read before a row went in are listed in `CARRY-OVER.md` section 6.

## A mistake of this session, for the record

The reading was priced at about 330 K tokens of text; with the six readers' lists, the cited lines and both learning
files the window passed 900 K before the hypothesis and the picture were written. The state file should have been
brought up to date, and the hypothesis written, before the readers' lists were read in full.

## Session cec047a4 (Opus, kind analyse): the five steps finished, 11 December 2026

1. `carry-check.mjs` ran clean at its first run: "ALL DECISIONS HAVE A ROW AND EVERY READER ROW IS PLACED ONCE" (output
   `units/kit-final/CARRY-CHECK.txt`). Ring 1, 140 rows [c]: already in 80 (K 29 + N 51); replaced on a stated ground 19;
   lost unseen 41 (I 35 + O 4 + S 2), put back 35. Ring 2, 507 rows: IN 105, P 78, OWN 207, OUT 67, BG 50. The counts
   are in `CARRY-OVER.md` section 1 point 2; its section 4 said "five rows" for code O and now says four, as counted.
2. Both gate learning files read in full. The draft placed as
   `docs/program/hypotheses/KIT-FINAL-PIPELINE-CARRIED-HYPOTHESIS-2026-12-11.md`; `check-hypothesis.mjs` answered ok
   after one wording change it asked for ("The record: written first" became "The record is written first") and one
   to match the count ("Five were overturned" became "Four"). The draft under `units/` keeps the old wording.
3. `units/kit-final/final-pipeline-full.svg` drawn (1800 x 4963) by a generator kept in this session's scratchpad.
   Level 1: the six parts as pipelines with lines to their stages. Level 2: stages 0 to 6, under every stage, measuring;
   every mechanism with its field or track tag and a mark (amber: put back from the kit's own designs; blue: brought in
   from another track); the split as its own panel; where the cross-field work sits; what stays out; the formula.
   Rendered with headless Edge, looked at in four pieces, one repair round (truncated step texts, a label on a line, a
   title crossed by lines, an overlong stage title).
4. DONE appended to `CARRY-OVER.md`. Tokens counted with `kit-tokens` [c]: session b8b6d20e 17.97 M (its own 13.76 M on
   Fable; six readers 4.21 M on Sonnet); this session about 4.4 M on Opus. About 22 M of the 45 M cap.
   Hand-over note: `KIT-CARRY-OVER-HANDOVER-2026-12-11.md` in the coordinating session's notes folder.
