# The session tree: design brief (2026-12-02)

Written by the top session after the owner said the work had drifted from its purpose. It replaces the task in
`research-tree/build/TREE-DESIGN-STATE.md`; that task, and the draft its third session wrote
(`docs/program/hypotheses/TREE-IN-HARNESS-HYPOTHESIS-2026-12-02.md` with its notes), served another purpose and are
superseded. State, limits, log and hand-overs of this work: `research-tree/build/CONTEXT-TREE-STATE.md`.

## What it is for (his purpose, from his words below)

A system that keeps the context window of every session in its best range, by itself, the way a database keeps its
B+ tree index in shape. A session whose window grows past the range is split into two; sessions that are small are
merged; what a session has done is stored outside its window and what does not matter is pruned, so a session can
shrink; and all of it runs without anyone deciding each step. The aims are his seven measures, chiefly fewer
hallucinations (a window that grows until it compacts loses state in its summary), fewer tokens (every call re-reads
the whole window), and never needing to compact. The source of the design is the whole of database B-tree
engineering, not split and merge alone: every algorithm and optimisation that field uses, each taken in the form that
fits sessions with the reason, or set aside with the reason. It is not a literal B+ tree. It is a part of the harness:
it plugs into harness kit v2 and the other parts, though none of them is built yet.

## His words, unedited (they outrank this brief)

2026-11-13, where the idea was first given (transcript
`C:/Users/User/.claude/projects/C--Users-User-Documents-projects-EMS-workshop1/423aac92-9218-409f-aa40-f95c9fbfe131.jsonl`,
line 6893): "the metrics that we're looking at is throughput, efficiency, token count, token cost, time taken, quality
of output, hallucinations. Taking these into consideration i think you've missed what actual bottlenecks are, for these
mainly as we have worked on even if only proposed or talked about in chats about ideas that could solve these, as all
of these are a big issue in agentic ai, you didnt mention the ensemble models we used in one chat for simulating and
selecting paths and if it helped or not, another idea for example is treating multiagent orchestration as B+ tree data
structure but in the form of distributed systems where we split and merge based on if context window increases the 40
percent threshold ( threshold may depend a lot on which model is being used) this idea for example would help with the
hallucination issue a lot and the observatiuon we made that you missed that the orchestrator ends up accumulating a ton
of tokens and eventually has to compact or clear, with this we might not ever have to use compact and could be very
effcient and helpful, DO YOU GET THE POINT?"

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

2026-12-02: "Yes, okay, I understand now. Also, add one more rule that the scope of the teaching learning material should
be equivalent or greater than the scope of the actual task at hand. Only then will the teaching material will be useful
and be approved, okay? And if it is the scope is equivalent or greater, then you don't need me to say yes, go for it.
Okay, you can just take care of that on your own. Plus, you can start child sessions to like keep on with the context."

2026-12-02, on the drift: "While we're at it, I think we might be drifting from the main purpose of the B tree, which you
can correct me if I'm wrong. The point is to fix the context window problems where if it increases the optimal context
range, we split the session into 2 sessions, and if it is below a certain point where 2 sessions are below 100K, we can
merge them since we're working with the context window where it's stored and pruning out shit that doesn't matter,
etc., etc. We're going to build a sort of setup and system for that. As well, obviously, otherwise why would 2 sessions
after having a large context window go down to 100K or whatever? I don't know. But that is what we were going for.
Hopefully this would be saving a lot of cost for us as well. Because of the less context being processed. No, but no
less context would not be processed. It would just be we would always be in the optimal range, and it would be
automated just like the B plus tree system is automated in databases in the indexing in the indexing stuff and the
stuff like that. So let me know if I am correct about us drifting or not."

2026-12-02, his next message: "And that isn't it, okay? Like there's a lot of optimizations, a lot of algorithms, a lot
of stuff that's done in the B tree stuff in the databases which where this idea is inspired from. And if it was not
going towards this, then what was the point of the tree in the session? Even after all of that learning and
downloading the documents, how did we just still get there and ignore this important breakthrough we could have made?"

Recorded as r58-0063 (his purpose) and r58-0603 (the drift).

## How the work drifted (so that it does not again)

- 13 Nov: the idea (above). 14 Nov: written as a split-and-merge rule for sessions and replayed over 97 recorded
  windows (`docs/program/SPLIT-RULE-2026-11.md`); he approved one live trial at the 300K line. The trial never ran.
- From 16 Nov the tree became the research programme's tree (protocol v2): keys became research questions, the parent
  a model session, and the split on the window one of several split rules that disagree (t1-0111). On 20 Nov its
  purpose was written as "the tree for quality and fewer hallucinations" (r57-0047), meaning research; the same day he
  saw no sign of his B+ tree in the pilot's page (r57-0613).
- Database mechanisms were borrowed one at a time to repair faults of the research tree (round 3's tree lane, FAULTS
  row 18), never mapped as a whole onto session windows.
- On 1 and 2 Dec the design brief took its purpose from r57-0047; three design sessions (9.23 M tokens) worked on
  research quality.

So: the purpose comes from his words above. The research tree's record may be read for parts that carry over, each
checked against this purpose, never as the design.

## What the record already holds for this purpose

| Where | Size | What it holds |
|---|---|---|
| `docs/program/SPLIT-RULE-2026-11.md` | 100 KB | The rule of 14 Nov (part 1; 1.10: the B+ tree and distributed-systems parts and where the analogy stops), the scoring fixed before the replay (part 2), the replay over 97 windows (part 3), the decision (part 5), the 300K trial fixed but never run (part 6) |
| `docs/program/SUMMARY-CHECK-2026-11.md` | 68 KB | How often the compaction summaries on record state something false |
| `docs/program/AFTER-COMPACTION-2026-11.md` | 59 KB | Signs of a session going wrong after a compaction |
| r57-0171, r57-0175, r57-0176, t1-0108, t8-0107, r57-0008 (`bash library/lookup.sh -f <id>`) | records | Measured hand-over point 247-273K; a cached re-read counts about 1 % of an Opus fresh token on the meter; cache life one hour for a session, five minutes for a helper; 97 % of tokens re-read a window (other repositories); the window ceiling hook, a hand-over forced at a line (today's crude split, with no merge and no pruning); one session, one purpose |
| `docs/program/evidence/round3-2026-11-18/t1-report.md`; t1-0300 to t1-0361 | 31 KB | Concurrent B-trees, buffer and B-epsilon trees, fill, engines in use (PostgreSQL never merges partly full pages; InnoDB fills 15/16 in key order), as quoted |
| `harness-kit-v2/ARCHITECTURE.md`, `README.md`; `research-tree/build/KIT-ARCH-CURRENT.md` | 57, 3, 21 KB | The harness it plugs into: its parts, what is true now, what runs next, its withdrawn claims |
| `research-tree/build/TREE-DESIGN-STATE.md` (hand-overs) and session 3's draft | | Superseded. Parts that may carry over, each to be re-checked: the parent as a program (kit v2's ledger and dispatcher), fencing by epoch, the hand-over as the ordinary case |
| `docs/program/learning/` | 99 KB | Rule 9: read in full before the hypothesis is written |

Measured in this design step: a fresh Opus session in this repository starts at about 60-90K tokens (system text,
tools, memory, the board); its window line is about 276-285K.

## The parts the design must decide (the task's scope)

1. **What is managed, and what plays each role.** What a session's context is made of (fixed start, instructions,
   files read, tool results, its own reasoning, the record of what it did); what is live in the window and what is
   stored outside it (files, notes, kit v2's ledger and site record); what a key is (a unit of work, a place in the
   code, a question?), what a node is, whether a parent is a session or a program, what an entry in a parent holds. The
   database roles (page, key, separator, pointer, buffer pool, disk, log) mapped to session things where they fit, and
   where the mapping breaks.
2. **The cost, the best range and the thresholds.** The cost of a unit of work as the window grows: the fixed start
   every new session pays; each call re-reading the whole window (fresh against cached, the cache's life); quality
   falling as the window grows and at each compaction; what a split, a merge or a hand-over costs and loses. From these,
   the best range per model and kind of job, the split point, the merge point and the gap between them (so sessions do
   not split and merge back and forth), computed from measurements, never set by hand (CLAUDE.md rule 7, r57-0002). His
   40 % (13 Nov) and 100K (2 Dec) are his examples, to be checked against the computation. Name every figure that must
   be counted first and how it is counted from the transcripts on this PC.
3. **Split.** When; how the work is divided (by key range with a separator, by the work not yet started, through work
   in flight); what each half starts with and what it does not inherit; how the parent learns of the split (a
   B-link-style link so the new session works before the parent is updated); what happens to work in flight.
4. **Merge and redistribution.** When two small sessions merge, or one hands part of its work to a sibling instead
   (redistribution before merge, as B-trees do); the gap that stops oscillation; whether merging pays for sessions at
   all (PostgreSQL never merges partly full pages: why, and whether its reason holds here) and what it costs (one window
   re-read instead of two, against work done side by side). His point: sessions shrink enough to merge only if context
   is stored outside the window and pruned.
5. **Store and prune: the window as a buffer pool.** What stays in the window and what is evicted to the record; the
   replacement policy (LRU, CLOCK, LRU-K, 2Q, ARC and the others the material shows; resistance to a large one-off read
   pushing out what is in use); what is pinned; how evicted context is brought back when needed and fetched ahead; how
   what is stored is kept short (prefix and suffix truncation, deduplication, as models of a short note). What the
   platform allows: if a running window cannot be edited, pruning means choosing what a fresh session starts with; if
   it can (context editing, clearing old tool results, a memory tool), say how.
6. **The log, checkpoints and recovery.** What a session writes before an act counts (write-ahead); what a checkpoint
   is here (a hand-over, a split, a merge); how a session that dies, is stopped or reaches a limit is recovered without
   losing or doubling work (redo and undo, ARIES); how a split or merge is made atomic.
7. **Concurrency.** Several sessions working while the tree changes shape: how a split or merge is made safe while
   siblings and the parent work (latch coupling, optimistic coupling, B-link); how updates to a parent are batched so
   it wakes less (buffer trees, B-epsilon trees; the recorded sink is the parent's window, t1-0403).
8. **Automation.** Who watches each window and acts, on what signal, at what cost per act; running without the owner's
   typed turns (r57-0042) and without a model session as the watcher where a program can do it; what the hooks and kit
   v2's ledger and dispatcher do; the work done in the background (as a database's background writer, vacuum or
   compaction).
9. **The plug into kit v2 and the rest of the harness.** Which part of kit v2 does each act; what this system needs
   from each part (assumed, since none is built, and said so); what kit v2 must change or add. Kit v2's short workers
   and loaded prefixes already change how windows grow: say how the two fit.
10. **The platform facts it rests on.** Whether a running window can be edited or pruned (`KIT-ARCH-CURRENT.md` says
    not: check the platform's own documentation on compaction and its control, context editing, clearing tool results,
    the memory tool, subagents); whether a program outside a session can start, stop and message sessions; what a fresh
    start costs; how the cache behaves across a split. Each marked established (with its source), assumption, or count
    first.
11. **Every other mechanism, considered and placed.** All the mechanisms of database B-tree engineering the teaching
    material shows beyond the above: bulk loading and the fill factor, prefix B-trees and key compression,
    variable-size nodes, write-optimised trees, LSM trees and background compaction as a model of merging in the
    background, range partitioning with automatic split and merge of ranges in distributed stores, and the rest. For
    each, one row: what it does in a database, its session form, fits or not, why, where it breaks. Nothing is left out
    unconsidered.
12. **What the pilot must test, and what refutes the design.** What of the 300K trial fixed on 14 Nov (SPLIT-RULE part
    6) still holds; the measures (hand-over fidelity first, then tokens, time, quality); the result that would refute it.

## Teaching material (rule 8 of `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`)

Its scope must cover the database side of parts 1 to 11 at their depth or deeper: storage and pages, the buffer pool
and its replacement policies, B+ trees with their maintenance and optimisations, index concurrency, logging and
recovery, distributed partitioning. A full university course on database systems covers these (a candidate: Carnegie
Mellon's 15-445/645, whose lecture notes and slides are public; use the latest offering). For the working set and
thrashing (parts 2 and 5), an operating systems text's chapters on memory (a candidate: the free book OSTEP). On the
session side (window length and quality, compaction, the platform's controls) no course exists: rest on the record's
measurements and the platform's own documentation, and say so. Check the scope against the parts before downloading,
and write source, size and why the scope fits into the state file; such downloads need no yes. Files go under
`research-tree/build/teaching/context-tree/`, each in its own new folder (not committed: that folder's `.gitignore`
holds `*`). Fetch the files themselves and read their text, never a fetch tool's summary. Searches carry no project
name or path (CLAUDE.md rule 4).

## The standard

`docs/program/RESEARCH-METHOD-RULES-2026-11-25.md` in full: rules 1 to 8; the standard a hypothesis must meet; the form
the hypothesis gate reads (per decision a block `### D1. Title` with seven labelled paragraphs in this order: Depends
on, Alternatives, Ruled out, Choice, Why, Rests on, Refuted if; a `## ` heading with "graph of decisions" before the
first block and one with "Consistency across the decisions" after the last). He did not ask for a graph of thoughts
here, so the hypothesis carries the line `Not reached by a graph of thoughts: <what was done instead>`. Every decision
rests on a named passage of the teaching material, an entry of the learning files, a file of the record, or is marked
`assumption` or `count first`. Mechanisms, not scoreboards. Counts are named with how to make them, not made, in this
step.

## The work: three sessions in turn

An Opus session here starts at 60-90K and stops near 276-285K, so the work is cut by parts, and each session decides
only the parts whose material it has read itself, in full (rule 2).

- **Session A: learn, the cost, what is stored.** Find, scope-test and fetch the teaching material for the whole
  design, and record it. Read in full: the course's lectures on storage and the buffer pool; the operating-systems
  chapters on replacement and the working set; `SPLIT-RULE-2026-11.md`, `SUMMARY-CHECK-2026-11.md`,
  `AFTER-COMPACTION-2026-11.md`, `KIT-ARCH-CURRENT.md`; the platform documentation for part 10; the records named
  above. Decide parts 1, 2, 5 and 10.
- **Session B: the structure.** Read in full: the course's lectures on B+ trees (all of them), index concurrency,
  logging, recovery and distributed partitioning; `t1-report.md`; kit v2's `ARCHITECTURE.md` and `README.md`; session
  A's decision blocks and the passages they rest on. Decide parts 3, 4, 6, 7, 8, 9 and 11.
- **Session C: the hypothesis.** Read in full: the learning folder (the hypothesis gate requires it, no offset or limit,
  since the session's last compaction), the notes file, and the passage each decision rests on. Write the hypothesis
  from the decision blocks in dependency order, with the consistency section and part 12, and one picture of the system
  inside kit v2. A decision found inconsistent is reopened with its reason, not papered over.

A and B write each decision as a block with the seven labels into the notes file, to disk as soon as it is reached. If
the window nears its line before your parts are done, write the hand-over into the state file (decided, read, left)
and stop. At your token limit stop and hand back. When done, write DONE in the state file's log with your files and
end your turn. Do not commit: the top session does.

## Deliverables

- `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (session C)
- `docs/program/hypotheses/CONTEXT-TREE-2026-12-02.notes.md` (sessions A and B; no "-HYPOTHESIS-" in its name, so the
  gate does not judge it as a hypothesis)
- `docs/program/hypotheses/context-tree/`: the picture of the system inside kit v2's pipeline (SVG and PNG, and
  draw.io as kit v2's own diagram is made)

Plain words throughout. The top session reports to the owner.

## Out of scope

The JavaScript hooks this PC still runs (his words). Building, running or measuring anything. Any download other than
teaching material that passes rule 8. Questions to the owner (CLAUDE.md rule 7: derive, compute, or mark count first).

## Session C runs on Fable and reads everything (the owner, 2026-12-02, r58-0066)

His words: "use fable for the final one after all the learning is done it has a biggger context limit to properly
process and reason through it all". This replaces the third bullet of "The work: three sessions in turn". Session C:

- starts after A and B are done, on Fable (its window line is about 500K, against Opus's 276-292K);
- reads in full, itself, all of it: the teaching material A and B read (the course notes and slides under
  `research-tree/build/teaching/context-tree/`, the book's chapters, and the platform pages the decisions rest on);
  the record the brief lists (`SPLIT-RULE-2026-11.md` in full, part 6 included; `SUMMARY-CHECK-2026-11.md` and
  `AFTER-COMPACTION-2026-11.md` in full; `t1-report.md`; kit v2's `ARCHITECTURE.md` and `README.md`;
  `KIT-ARCH-CURRENT.md`); the learning folder (the hypothesis gate requires it); and the notes file with every block of
  A and B;
- reasons through the design as one whole: for each of A's and B's decisions it keeps, corrects or replaces it, and a
  decision it changes says what changed and why; then writes the hypothesis, the consistency section, part 12 and the
  picture, as the deliverables say.

Every call re-reads the whole window, so read large files in few calls and write in few large writes.

**Added 2026-12-02, after session B.** B stopped at its window line with D3 (split) and D4 (merge and redistribution)
written; D6, D7, D8, D9 and D11 are not. C decides those five itself, as blocks with the seven labels in the notes
file, from the material it reads in full and B's working notes in the state file's hand-over, before it writes the
hypothesis. A second Opus session would re-read the same material and could again stop at its line, and C reads all of
it anyway.
