# The tree in the harness: design step (state, brief and checkpoint)

Session 34bdbece
Session f0150aac
Kind orchestrate, model Opus (the top session of the tree work; app id local_ of the owner's session "what is left").
Cap 14 M tokens for the design step, counted from its start (the owner heard "7 to 14 M" and said yes, 2026-12-02).
Child limit 12 M tokens, basis measured: a Fable session that reads to its line costs 7 to 14 M (KIT-ARCH-CURRENT.md
section 5 item 11); the kit's second design session spent 11.28 M (same file, section 6).
Rules in force: r58-0061 (teaching material as wide as the task; child sessions allowed), CLAUDE.md rules 7 to 9.

## The owner's words, unedited (they outrank this file)

2026-12-01, asking for the investigation: "i think the b+ tree thing we planned is up next dont remember what else is
left to build for this harness engineering thing so investigate that too and get back to me"

2026-12-02: "What are the 25 number rules? I don't remember what you're talking about, first of all. And we also have to
consider the fact that this B plus tree system, the whole this shit. And I remember to some extent that we decided that
we're not going to blindly get into the B plus tree itself exactly. And we're going to use the optimized version of it
that fits our use case best. And additionally, what I was going to say is that we have to consider the fact that whole
system has to be plugged into the whole harness itself, of which the harness kit V.2, V2 or whatever we're going to
decide to happen, and all the other parts, it has to be plugged into that. It's not an independent tool that is not
going to be related to any of those, even though none of those are done yet. So we can't really be sure of what to be
considering and what to be not. I just want you to keep in mind when you plan out how we're going to actually start
doing this shit. The PC may still run on the old JavaScript hooks, but like ignore that. That is none of your concern.
This session is simply for the B plus tree stuff. Okay, like I keep saying B plus tree, but I don't mean that
literally. Don't take it as a source of truth. Understood?"

2026-12-02, after being told the plan (read the tree's record and kit v2 in full, write the tree's form for our use as
a hypothesis placed inside the harness with one picture, then redo the pilot on top of it): "Yes, okay, I understand
now. Also, add one more rule that the scope of the teaching learning material should be equivalent or greater than the
scope of the actual task at hand. Only then will the teaching material will be useful and be approved, okay? And if it
is the scope is equivalent or greater, then you don't need me to say yes, go for it. Okay, you can just take care of
that on your own. Plus, you can start child sessions to like keep on with the context."

## What is known (checked 2026-12-01 from files and git; `docs/program/WHAT-IS-LEFT-2026-12-01.md` section 2)

- The tree's scripts (`research-tree/tcb/`) are built, 13 fixes in, suite passes, model-checked, never run for real.
  As built the tree runs on its own: its own run folder, scripts and coordinator (protocol v2).
- The pilot was set up on 2026-11-24 in `C:/Users/User/Documents/projects/research-runs/pilot-2026-11` and never started
  (r57-0075, r57-0076). Its brief predates the research rules of 2026-11-25.
- The record already declined the literal B+ tree: the B+ parts were adapted and deferred (`FAULTS.md` row 18);
  round 3's tree lane gave the form by case and seven ranked parts, all untested (t1-0400 to t1-0409; t1-0111: the
  split rules disagree).
- Kit v2 (`harness-kit-v2/ARCHITECTURE.md`) does not mention the tree. Nothing of kit v2 is built.

## The task of the design session (kind analyse; model Fable, as the kit's design sessions)

Deliver the tree's form for our use, placed inside the harness, as a written hypothesis to the standard of
`docs/program/RESEARCH-METHOD-RULES-2026-11-25.md` (rules 1 to 8 and "The standard a hypothesis must meet"): for each
decision the alternatives, their strengths and weaknesses for our use, why the choice follows, what would refute it;
where the material is silent, an assumption marked as such. Nothing is built or run.

1. Learn the method first, from teaching material whose scope is equal to or greater than this task's (rule 8): list
   the parts this task must decide, then find material that covers them all. Downloads that pass need no yes; write
   source, size and why the scope fits below. Nothing else is installed.
2. Read in full yourself: the tree's record (`research-tree/START-HERE.md` and what it points to for design: protocol v2,
   `DESIGN-RECORD.md`, `SELECTIONS-MAP.md`, `ATTACK-AND-COST-RECORD.md`, `FAULTS-AND-FIXES.md`, round 3's tree lane
   `docs/program/evidence/round3-2026-11-18/t1-report.md`), `research-tree/build/PILOT-PLAN.md`,
   `research-tree/build/COMPLEXITY.md`; kit v2 in full; `docs/program/hypotheses/one-model/WHERE-IT-STANDS-2026-12-01.md`.
3. Where the tree meets the harness: how work is split and handed out, the record of the work, the checks and gates,
   the hand-over between sessions, and what the tree is for (quality and fewer hallucinations, r57-0047). State what the
   tree needs from each other part, not how those parts are built; none of them is settled, so say what is assumed.
4. "B+ tree" is the owner's name, not the spec: take from tree structures only what fits, with the reason.
5. End with what the pilot must test after this, and what of the 24 November set-up still holds.

Deliverables: `docs/program/hypotheses/TREE-IN-HARNESS-HYPOTHESIS-2026-12-02.md`, its `.notes.md`, and one picture of
where the tree sits in kit v2's pipeline under `docs/program/hypotheses/tree-in-harness/` (SVG and PNG, and draw.io as
kit v2's own diagram is made). Plain words. Not shown to the owner by you: the top session reports.

Working: write as you go into the notes file and the log below. If your window nears its line, write the hand-over
below in full text and stop: the top session starts your successor. At 12 M tokens stop and hand back. When done,
write "DONE" with the files below and end your turn.

## Teaching material fetched (source, size, why the scope fits)

- 2026-12-02, design session 3. **Wooldridge, "An Introduction to MultiAgent Systems", 2nd edition, chapter 8
  "Working Together", the author's lecture slides** (`https://www.cs.ox.ac.uk/people/michael.wooldridge/pubs/imas/distrib/2up/lect08-2up.pdf`;
  442,712 bytes, 49 slides, 24,458 bytes of text by pdftotext; one search, one download, into the session scratchpad;
  read in full by session 3; extraction in the notes file, section 5.3). **Why the scope fits.** Rule 8 is read per
  decision (the hypothesis says why): the material a decision rests on must be at least as wide as that decision. The
  chapter's subject is how agents that one owner designs solve together a problem none of them solves alone:
  decomposition, who divides, allocation, solution, synthesis, inconsistency, managing dependencies, joint commitment
  and its end, multiagent planning. The tree's decisions on which jobs to split, who runs the split, how keys are handed
  out and how results are combined are cases of that subject (agents = sessions, owner = the harness), so its scope is
  equal to or greater than theirs. It is silent on checking results against sources, token windows and moving a
  session's context; the decisions on those rest on the record's borrowed designs and the learning files, and say so.

## Log

- 2026-12-02: rule 8 recorded (r58-0061, CLAUDE.md rules 3 and 9). Top session at its window line; design session to
  be started from this file.
- 2026-12-02, design session 1 (Opus, kind analyse; app id of its starter local_f8bc5f25-5d16-4928-86b5-37423cb144fe):
  **stopped at its window checkpoint, not done.** The window hook put this Opus session's line at 276-285 K with the
  checkpoint at 184-202 K; the start alone (system text plus the board the start hook injects) took about 60 K, the
  reading below the rest. Tokens not counted from the transcript; by the window's growth over about 25 calls,
  roughly 3 to 4 M. Nothing built, run, downloaded or committed; no helper started.
- 2026-12-02, design session 2 (Opus, kind analyse; Claude Code session `fd01078c-bdfb-4aa1-9db3-28ebfd2dc94f`):
  **stopped at its window checkpoint, not done.** Session 1's spend counted from its transcript, once per message id:
  4,213,172 tokens (24 message ids), so 9.79 M of the 14 M cap remained and session 2 went on. Session 2 read in full
  protocol v2 section 16, `DESIGN-RECORD.md`, `SELECTIONS-MAP.md`, `ATTACK-AND-COST-RECORD.md` and wrote their
  extraction into the notes file (section 4). Its window: 93 K after 5 calls, 170 K after 14, about 180 K at the stop.
  Its spend: 1,719,564 after 14 calls by its transcript, about 2.3 M at the stop (recount from `fd01078c-...jsonl`).
  Remaining of the cap: about 7.5 M. Nothing built, run, downloaded or committed; no helper or session started.

## Hand-over from design session 1 (full text; the successor starts here)

**Files written.** One file only: `docs/program/hypotheses/TREE-IN-HARNESS-2026-12-02.notes.md` (the notes file; named
without "-HYPOTHESIS-" on purpose: `.claude/hooks/hypothesis-gate.mjs` judges the form of any file matching
`*-HYPOTHESIS-*.md`, so a notes file with that word in its name would be refused; `KIT-ARCHITECTURE-2026-12-02.notes.md`
is the precedent). The hypothesis itself and the picture are not started.

**Read in full by session 1** (its extraction is in the notes file, sections 1 and 2, with the places): this file; the
board; `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`; `research-tree/START-HERE.md`; both learning files;
`research-tree/build/KIT-ARCH-CURRENT.md`; `harness-kit-v2/ARCHITECTURE.md` and `README.md`; round 3's
`t1-report.md`; `research-tree/FAULTS-AND-FIXES.md`; `docs/program/hypotheses/one-model/WHERE-IT-STANDS-2026-12-01.md`;
protocol v2 sections 1 to 15 (lines 1-880); `.claude/hooks/hypothesis-gate.mjs` lines 1-170 (the form it enforces).

**Not read yet** (the successor reads these itself, rule 2): protocol v2 section 16 (lines 881-1404: the build, which
amends R4-R7, R9, R10, R12, R57 and adds R59, R60; where it differs from sections 1-15 it holds);
`research-tree/DESIGN-RECORD.md` (163 lines); `research-tree/SELECTIONS-MAP.md` (173 lines; D2-01, D2-02, D3-01, D3-12
decide the split-or-hand-over question); `research-tree/ATTACK-AND-COST-RECORD.md` (170 lines);
`research-tree/build/PILOT-PLAN.md` (261 lines); `research-tree/build/COMPLEXITY.md` (328 lines). The hypothesis gate
also needs both learning files read again, in full, by the session that writes the hypothesis (Read with no offset and
no limit, since its last compaction).

**Teaching material (rule 8): not searched or fetched yet.** The parts this task must decide (session 1's list, for
the successor to check): (1) what the tree is for inside the harness: research for quality and fewer hallucinations
(r57-0047); (2) how a question is split and handed out (decomposition, the shape: depth, fan-out, splitting work that
grows); (3) how results come back up and are combined (synthesis; conflicting findings); (4) the checks and gates that
make a result trusted (verification of claims against sources; independent review; calibration of checkers);
(5) hand-over between sessions; (6) the record of the work (provenance per claim); (7) scheduling under token windows;
(8) how the tree sits in a larger pipeline (kit v2). Candidates session 1 thought of, none checked against the scope
test: a multi-agent systems course or textbook part on cooperative distributed problem solving (task sharing and
result sharing, the contract net, functionally accurate cooperation, organisational structures; e.g. Durfee's chapter
in Weiss's "Multiagent Systems", or the lecture decks of Wooldridge's "An Introduction to MultiAgent Systems"); the
Cochrane Handbook (protocol first, two independent extractors, synthesis, certainty; protocol v2's evidence layer
already rests on it, and its "overviews of reviews" is a two-level tree of reviews); a distributed-systems course on
re-execution and on untrusted workers (redundancy and validation in volunteer computing). Session 1 found no single
text that covers all eight parts; the successor applies rule 8 as written (scope equal to or greater than the task's)
and records each download in the section above. Searches must carry no project name or path (CLAUDE.md rule 4).

**Design seeds** (notes file section 2.6, unchecked, to be attacked with the teaching material before anything is
written): (1) the tree fills the one cell kit v2's gate has no lane for, a job that is wide and whose worth is
judgment; (2) the tree's parent becomes kit v2's ledger and dispatcher, a program, so the coordinator's window (the
recorded sink, t1 rank 1) and its hand-over disappear by construction, resting on an untested platform fact (an
outside process starts sessions); (3) protocol v2's seven layers map onto kit v2's parts nearly one to one (epochs and
fencing = lease and generation; one restart path = the hand-over as the ordinary case; witness by script = the
sorter's check that runs; fresh reviewer and checker = lenses; question id = place; field = box; shared definitions
= joins written first; frozen field protocol = gate 1; synthesis = gate 3); (4) a conflict to settle: kit v2's
"lenses are never a gate" against protocol v2's measured judgment checker; (5) the B+ parts keep only "what must
share one window" and t1's three cases, and the split-or-hand-over conflict may dissolve under short workers, except
for keys that share context; (6) the tree's quality machinery (witness, seeded faults, held-out seed recall,
"agreement never raises a claim", the dismissal bar) is what kit v2 lacks for judgment work.

**Advice to the top session on the successor.** The reading left is about 55 K tokens of record, about 17 K of learning
files again, plus the teaching material, plus writing the hypothesis (seven labelled paragraphs per decision) and the
picture. On Opus the window line here sits near 276-285 K with a start of about 60 K: one Opus session cannot read the
rest and write as well. Either a Fable successor (line about 500 K, `tier-routes.json` allows Fable for analyse), or
two Opus sessions in turn: the first reads the rest and the teaching material and writes its extraction into the notes
file; the second reads both learning files, the notes and the places it rests on, and writes the hypothesis and the
picture.

## Hand-over from design session 2 (full text; the successor starts here, after reading session 1's above)

**Files written.** Only the notes file `docs/program/hypotheses/TREE-IN-HARNESS-2026-12-02.notes.md`, section 4: 4.1
protocol v2 section 16; 4.2 `DESIGN-RECORD.md`; 4.3 `SELECTIONS-MAP.md` with a reading of the split-or-hand-over
question; 4.4 `ATTACK-AND-COST-RECORD.md`; 4.5 where it stopped. The hypothesis and the picture are not started.

**Read in full by session 2:** this file, the notes file, protocol v2 section 16 (lines 881-1404),
`research-tree/DESIGN-RECORD.md`, `research-tree/SELECTIONS-MAP.md`, `research-tree/ATTACK-AND-COST-RECORD.md`. With
session 1's reading, the whole record the brief names is read except two files.

**Not read yet:** `research-tree/build/PILOT-PLAN.md` (261 lines, 28 KB) and `research-tree/build/COMPLEXITY.md` (328
lines, 33 KB), both needed for brief item 5 (what the pilot must test; what of the 24 November set-up holds). The
learning folder now holds four files: `MECHANISMS-DATA.md` (23 KB), `MECHANISMS-NEURAL.md` (44 KB),
`MECHANISMS-REASONING.md` (15 KB), `COMPARISON-WITH-OUR-WORK-2026-11-25.md` (17 KB); session 1 read the first two only.
CLAUDE.md rule 9 says the whole folder; the writer checks which files `.claude/hooks/hypothesis-gate.mjs` requires and
reads at least those in full, with no offset or limit, after its last compaction.

**What session 2's reading changed in the seeds (notes 2.6):**
- Seed 2 (the parent becomes a program) is supported by the record's own traces: M1-M6 and every open defect of
  section 16 sit in the machinery that wakes a parent which is a model session (alarm, watcher, endturn, acked_seq,
  --ce fence, drain hand-over), and SELECTIONS-MAP D1-10 already split the coordinator into a deterministic script and
  a judgment session. Needed whoever the parent is: attempt-epoch fencing at the acceptor, the cut at the fence,
  progress not liveness, the restart limit, slots held by unconfirmed stops, commit by exclusive create. It still
  rests on the untested platform fact that an outside process can start and stop sessions (kit v2 section 12).
- Seed 5 (the split-or-hand-over conflict): D2-01, D2-02, D3-01 and D3-12 all split by key before research on the key
  starts and differ only on a running window that grows; with short workers the unstarted keys go back to the ledger
  (a split) and the started key continues from its committed cards (a hand-over). Keys that share context are the
  exception (D2-01's own failure). Unchecked: attack it.
- Brief item 4 ("B+ tree" is the owner's name): the record answers it. The attack's shape verdict (rj:1022-1028): the
  plain hierarchy earns its place, "The B+ tree analogy does not earn its place"; ranked change 10 deletes
  "balanced", "inner nodes hold keys", "split on overflow". DESIGN-RECORD #16 and protocol v2 section 7 keep the B+
  parts only for what must share one window (two capacities, fill factor, key-range split with a separator, never
  drop a key).
- Seed 1 (the gate's empty cell): the attack's new risk 4 says teams gain on decomposable tasks and lose on
  sequential ones (figures through fetch summaries; quote from the paper before resting on them, r57-0014). The lane's
  gate must ask about that mechanism beside "wide" and "judgment".
- Seed 4 (lenses never gate, against a measured checker): unchanged, to settle.

**Teaching material (rule 8): still not searched.** Session 1's eight parts and candidates above stand. Read the
rule's record first (`bash library/lookup.sh -f r58-0061`). A reading to settle in writing, not a question for the
owner (rule 7): whether one text must cover all eight parts, or each decision rests on material whose scope covers
that decision; write which reading is used and why. Searches carry no project name or path (rule 4). The fetch tool
returns summaries: download the file itself and read its text (memories `reference-fetch-tool-summaries` and
`reference-slow-downloads-and-pdf-pages`); record source, size and why the scope fits in the section above.

**Advice to the top session on the successor (measured here).** This Opus session's start took about 88 K (93 K after
five calls, the state file about 4 K of it), and reading about 45 K tokens of record plus writing about 8 K of notes
took it to about 180 K: an Opus session has about 90 K of room before its checkpoint. Left: PILOT-PLAN and COMPLEXITY
(about 17 K), the teaching material in full (unknown; one textbook chapter is likely 20-50 K), the learning files
(17-25 K), the notes (about 13 K), the places a decision rests on (about 10 K), then the hypothesis (about 15-20 K
written) and the picture (about 10 K). One Opus session cannot hold that. Rule 9 asks that the session that designs
reads the teaching material itself, so that reading and the writing belong in one session: a Fable successor (line
about 500 K; `tier-routes.json` allows Fable for analyse) holds both. If Opus: session 3 reads PILOT-PLAN and
COMPLEXITY, searches and scope-tests the teaching material, downloads what passes and records it; session 4 reads the
teaching material in full, the learning files and the notes, and writes. Spend so far: session 1 4.21 M, session 2
about 2.3 M; about 7.5 M of the 14 M cap remains. A Fable session that reads to its line costs 7 to 14 M (KIT-ARCH-CURRENT
section 5 item 11), so the cap may bind before the hypothesis is written: that is for the top session to take to the
owner.
- 2026-12-02, design session 3 (Opus, kind analyse; Claude Code session `b41335ed-10f2-4823-aa54-b85607141bfc`):
  started. Spend of sessions 1 and 2 counted from their transcripts (input + cache creation + cache read + output, once
  per message id): session 1 4,213,172 (24 ids, window peak 272,497); session 2 2,505,174 (18 ids, window peak
  197,172); together 6,718,346. Remaining of the 14 M cap: 7,281,654, above the 6 M floor, so session 3 goes on with
  7.28 M as its limit. Working order changed so the design gets written: skeleton first, each decision to disk in turn.
- 2026-12-02, top session, after the owner said the work had drifted from his purpose (r58-0063, r58-0603): design
  session 3 stopped by the top session. Its spend by its transcript: 2,514,311 tokens (15 message ids, window peak
  263,037). Sessions 1 to 3 together: 9,232,657 of the 14 M cap. **This file's task and the draft it produced
  (`docs/program/hypotheses/TREE-IN-HARNESS-HYPOTHESIS-2026-12-02.md` and its notes) are superseded.** The design is
  redone from `research-tree/build/briefs/CONTEXT-TREE-BRIEF-2026-12-02.md`; its state is
  `research-tree/build/CONTEXT-TREE-STATE.md`.
