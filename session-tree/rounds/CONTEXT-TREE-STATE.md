# The session tree: state of the design step

Session f0150aac
Kind orchestrate, model Opus: the top session. It starts the design sessions, counts their tokens and reports to the owner.
Brief: `research-tree/build/briefs/CONTEXT-TREE-BRIEF-2026-12-02.md` (his words in it outrank it and this file).
Purpose: r58-0063 (his, 2026-12-02). Why the earlier design was set aside: r58-0603.
Cap 31 M tokens for the design step (raised by the owner on 2026-12-02: from 14 M to 23 M, r58-0064, "Yes, raise to 23M"; from 23 M to 31 M, r58-0067, "Yes, 31M"), counted over its design sessions from their transcripts; 16,975,688 spent before C's working turn, so 14.02 M is left for C (limit 14 M).
Child limit per design session: token limit 4.5 M (expected about 3.1 M, basis: the three design sessions of this step, 4.21, 2.51 and 2.51 M counted from their transcripts, input + cache creation + cache read + output, once per message id). A, B and C at 4.5 M each: 13.5 M, within the 13.77 M left; what A or B leaves unspent stays in the cap.

## Sessions

| Session | Parts | Limit | State |
|---|---|---|---|
| A: learn, the cost, what is stored (`local_8174ddb3-aff9-4b72-8b75-b5159c65e8cc`, Opus) | 1, 2, 5, 10; the teaching material for the whole design | 4.5 M | done 2026-12-02: D1, D2, D5, D10 in the notes file; about 3.0 M |
| B: the structure (`local_4bfc86a9-6609-4d70-8190-9d7b7a6e5b52`, Opus) | 3, 4, 6, 7, 8, 9, 11 | 4.5 M | handed over 2026-12-02 at its window line: D3, D4 written; D6 to D9 and D11 left, with B's working notes |
| C: the hypothesis, on Fable (`local_38e9fceb-9168-43aa-ac4f-4b315d8243e8`; opened on Opus, switched to Fable from its next turn) | reads everything; keeps or corrects A and B; consistency, 12, the picture | 14 M (cap 31 M, his yes) | done 2026-12-02: the hypothesis, D6 to D9 and D11, the picture; see the log |

## Teaching material fetched (source, size, why the scope fits)

Fetched by session A on 2026-12-02 with curl, text by pdftotext, each file in its own folder under
`research-tree/build/teaching/context-tree/` (not committed). No search engine was used: the course's home page and the
book's site were fetched directly; no project name or path left this PC.

| folder | source | size (PDF, text) |
|---|---|---|
| cmu15445-f26-notes-03-storage1 | CMU 15-445/645 Database Systems, Fall 2026 (the latest offering; the course home redirects to it), lecture notes, https://15445.courses.cs.cmu.edu/fall2026/notes/03-storage1.pdf | 475 KB, 13.5 KB |
| cmu15445-f26-notes-04-bufferpool | same course, notes/04-bufferpool.pdf (Memory & Disk Management) | 315 KB, 17.1 KB |
| cmu15445-f26-notes-05-storage2 | notes/05-storage2.pdf (tuple and log-structured storage, LSM compaction, catalogs) | 272 KB, 6.3 KB |
| cmu15445-f26-notes-06-storage3 | notes/06-storage3.pdf (storage models, compression) | 57 KB, 14.1 KB |
| cmu15445-f26-notes-08-indexes1 | notes/08-indexes1.pdf (B+ trees) | 433 KB, 14.4 KB |
| cmu15445-f26-notes-09-indexes2 | notes/09-indexes2.pdf | 1,075 KB, 12.6 KB |
| cmu15445-f26-notes-10-indexconcurrency | notes/10-indexconcurrency.pdf | 290 KB, 17.4 KB |
| cmu15445-f26-notes-22-logging | notes/22-logging.pdf | 523 KB, 16.7 KB |
| cmu15445-f26-notes-23-recovery | notes/23-recovery.pdf | 812 KB, 13.9 KB |
| cmu15445-f26-notes-24-distributed1 | notes/24-distributed1.pdf | 976 KB, 15.2 KB |
| cmu15445-f26-slides-04-bufferpool | slides/04-bufferpool.pdf (no text layer came out) | 6,947 KB, none |
| cmu15445-f26-slides-23-distributed | slides/23-distributed.pdf | 5,496 KB, 54.0 KB |
| ostep-vm-beyondphys | Arpaci-Dusseau, Operating Systems: Three Easy Pieces v1.10, ch. 21, https://pages.cs.wisc.edu/~remzi/OSTEP/vm-beyondphys.pdf | 108 KB, 27.2 KB |
| ostep-vm-beyondphys-policy | same book, ch. 22 (replacement policies, thrashing) | 199 KB, 42.1 KB |
| ostep-vm-complete | same book, ch. 23 (VAX/VMS and Linux: segmented FIFO, 2Q) | 172 KB, 50.9 KB |
| docs-cc-* (16 pages), docs-api-* (9 pages) | the platform's own documentation, not teaching material, for part 10: https://code.claude.com/docs/en/<page>.md and https://platform.claude.com/docs/en/<path>.md | 1.6 MB in all |
| cmu15445-f26-schedule | the course's schedule page, https://15445.courses.cs.cmu.edu/fall2026/schedule.html, fetched by session B to see which lectures are posted (slides up to 23, notes up to 24) | 95,706 B HTML |
| tinykv-course-project3 | Talent Plan's TinyKV course (a course project on a range-partitioned key-value store; the text calls itself learning material), project 3, https://raw.githubusercontent.com/talent-plan/tinykv/course/doc/project3-MultiRaftKV.md | 18,901 B Markdown |
| deepdive-tikv-data-sharding | Deep Dive TiKV, the TiKV authors' teaching text, "Data Sharding", https://tikv.org/deep-dive/scalability/data-sharding/ | 21,105 B HTML, 3,547 characters of text |
| deepdive-tikv-multi-raft | same text, "Multi-raft", https://tikv.org/deep-dive/scalability/multi-raft/ | 20,675 B HTML, 3,052 characters of text |

Why the scope fits (rule 8 of `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`): the course is a full university
course on database systems, and the ten lectures fetched cover every database part of the brief's parts 1 to 11 at a
course's depth or deeper: storage and pages (03, 05, 06), the buffer pool and its replacement policies (04), B+ trees
with their maintenance and optimisations (08, 09), index concurrency (10), logging and recovery (22, 23), and
distributed partitioning (24, slides 23). The book's chapters 21 to 23 cover replacement (optimal, FIFO, random, LRU,
clock, scan resistance, dirty pages, prefetching, clustered writes), thrashing and admission control, and real systems'
policies. Limits found in reading: notes 04 name LRU-K and ARC briefly, with no algorithm; chapter 22 names the working
set in one sentence and leaves out Denning's working-set model and page-fault-frequency control, so D5 uses only what it
says (admission control). Not checked by A: whether lecture 24 covers automatic split and merge of key ranges (part 11);
session B checks it and fetches more course material if not.

Checked by session B (2026-12-02): lecture 24's notes cover partitioning schemes, consistent and rendezvous hashing,
replication and distributed concurrency control, not the automatic split and merge of ranges. The slides give it one
slide ("Partitioning and placement": dynamic splitting by size or load; a control plane that manages boundaries,
placement, replication, rebalancing), with no protocol and no merge. So B fetched more (the last four rows above; no
search engine, the URLs fetched directly, no project name or path sent). Why their scope fits: TinyKV's project 3 takes
a range-partitioned store's split end to end at a course's depth (a size check on a tick, the split key, an epoch
raised by every split and checked on every request, ids from the scheduler, heartbeats, the scheduler's refusal of
stale reports, a balance rule that stops moving back and forth); the Deep Dive pages add why range over hash, that a
split or merge changes only metadata, and the merge of small siblings. With the course's slide they cover part 11's row
on distributed stores and the distributed side of parts 3, 4, 7 and 8. Not covered by any of it: the protocol of a
range merge (how both ranges are frozen and joined); D4 rests there on the course's B+ tree merge and says so.

## Log

- 2026-12-02, top session: brief written, records r58-0063 and r58-0603 added, the old design state marked superseded,
  `research-tree/build/teaching/context-tree/` made (its `.gitignore` holds `*`). Session A to be started.
- 2026-12-02, top session: session A started (Opus, kind analyse, limit 4.5 M; meter before the start: all models 49 %,
  Fable 44 %, reset 2026-12-07 12:00 UTC). The top session's own spend by its transcript, the investigation of
  2026-12-01 and the coordination of this step together: 18,671,972 tokens, mostly re-reads of its own window at
  250-340K (the problem this design is for). B and C need about 9 M more than the 4.77 M left: cap asked of the owner.

- 2026-12-02, session A (transcript a2d54144, Opus): **DONE.** Files:
  `docs/program/hypotheses/CONTEXT-TREE-2026-12-02.notes.md` (D1, D2, D5, D10, each with the seven labels; blocks are
  numbered by the brief's part, so B writes D3, D4, D6 to D9, D11); the material table above; the hand-over below; the
  material under `research-tree/build/teaching/context-tree/`. Spend: 2,365,034 tokens counted from the transcript over
  its first 14 messages (input, cache writes, cache reads, output, once per message id), about 3.0 M with the last
  four; limit 4.5 M. The window hook's checkpoint (292 K) came while D2 and D5 were being written; both were finished
  before its hard line.

- 2026-12-02, top session: session A's spend recounted from its transcript (a2d54144, 20 message ids): 4,236,707
  tokens, window peak 314,401 (its own figure, about 3.0 M, was low). Left of the cap for this redo: 13.77 - 4.24 =
  9.53 M. Session B started (Opus, kind analyse, limit 4.5 M; meter before the start: all models 50 %, Fable 44 %).
  C keeps up to 4.5 M; B and C together fit in the 9.53 M left.

- 2026-12-02, session B (transcript 5fc113fd, Opus): **handed over at its window line, not done.** Written: D3 and D4
  in `docs/program/hypotheses/CONTEXT-TREE-2026-12-02.notes.md`, the headings of D6, D7, D8, D9, D11 (marked not
  written), the material check and four new rows in the material table above, the hand-over below. Left: D6, D7, D8, D9,
  D11. Spend counted from the transcript, once per message id: 2,465,933 tokens over 15 message ids before the hand-over
  write, window peak 298,330; the hand-over call and the closing call add about 0.6 M more (to be recounted by the top
  session). Limit 4.5 M.

- 2026-12-02, top session: the owner ruled that C runs on Fable and reads everything (r58-0066; brief, last section).
  C opened on Opus with a hold (reply ready, no reading) and switched to claude-fable-5-2 from its next turn; it works
  when the top session sends go after B. Its need: a Fable design session that reads to its line spent 7 to 14 M
  (KIT-ARCH-CURRENT section 5 item 11; the kit's second design session 11.28 M), so limit 14 M, expected about 10 M.
  Spent so far 13,469,364 (old brief 9,232,657 + A 4,236,707); with B at most 4.5 M the 23 M cap leaves C about 5 M:
  cap 32 M asked of the owner.

- 2026-12-02, top session: B stopped at its window line (checkpoint 298 K) with D3 and D4 written; its spend by its
  transcript (5fc113fd, 18 message ids): 3,424,044, window peak 319,854. C's holding turn (592bd563): 82,280. Spent on
  the design step: 16,975,688. B's five open parts (D6, D7, D8, D9, D11) go to C, which reads all the material anyway
  (brief, last section, added the same day). C's limit 14 M (expected about 11 M: a Fable session that reads to its
  line spends 7 to 14 M, KIT-ARCH-CURRENT section 5 item 11, and C now also decides five parts). The 23 M cap leaves
  6.02 M: cap 31 M asked of the owner. C holds until then.

- 2026-12-02, session C (transcript 592bd563, Fable): **DONE.** Files, none committed:
  `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (132 KB, 1,418 lines: the design on one page, what
  was read, the graph of decisions, eleven blocks in dependency order each with the seven labels, the consistency
  section, part 12, what is established, assumed and to be counted, limits; the gate's own form check gives 0 faults;
  it was put together by a script from C's own sections and the blocks of the notes file, then copied into place);
  `docs/program/hypotheses/CONTEXT-TREE-2026-12-02.notes.md` (D6, D7, D8, D9 and D11 written by C in place of B's
  stubs; A's and B's blocks are untouched there: C's corrections to them are made in the hypothesis and named in the
  line under each heading); `docs/program/hypotheses/context-tree/` (`context-tree.png`, `.svg`, `.drawio`,
  `build-diagram.mjs`; the PNG was looked at whole after each build; the draw.io file was not opened in draw.io).
  *What C decided or changed.* (1) The best range is not a constant of the model: W* − F = sqrt(2 R g), and R is
  mostly the successor finding its feet, so the range follows the price of a start, as a node's size follows the cost
  of an access on its medium; kit v2's short worker is that law where a start is nearly free (D2 point 7). (2) A
  PreCompact hook can block a compaction, and idle compaction exists (on by default from 200 K; the 18 summaries on
  file that were prepared ahead, all behind their tail): "never compact" can be enforced, not hoped for (D10 points 7
  and 8, D8 point 6). (3) No session of kit v2 can be pruned in place; A's branch for API-run workers is removed (D5).
  (4) The write-back is an entry forced at every place boundary and held by the hook; a brief is generated from the
  ledger; nothing rests on a last act (D5 point 3, D6). (5) The cut of a range is computed, not asked of a session
  (D1). (6) D6 to D9 and D11 (one row per mechanism, about a hundred) are C's. (7) His figures: 400 K lies near the
  meter's best line for a session that never waits (about 430 K, computed, an estimate) and above the count line
  (247 to 273 K, measured); 100 K is the size of a merged start. (8) Said plainly in the document: no gain figure;
  the token case over "compact earlier" rests on cheaper starts and on dividing work ahead; the case on
  hallucinations is not shown by anything on file and is a hypothesis with its tests in part 12.
  *Read.* In full: course notes 03 to 06, 08 to 10, 22 to 24, TinyKV project 3, both Deep Dive pages, OSTEP 21 and 22,
  the three records of 14 November, the t1 report, kit v2's two documents, KIT-ARCH-CURRENT, the method rules, the
  two learning files the gate requires, the context-window page. At passages: OSTEP 23, the distributed slides, seven
  platform pages. Not read: the buffer-pool slides (no text layer), three learning files on trained models, the other
  saved platform pages (the hypothesis, section 3, lists them).
  *Window.* The brief's "about 500 K" is r57-0098; since r58-0001 the hook holds a Fable session only by the
  compaction cap (`window-ceiling.mjs`, version 3), so C finished in one window, peak 591,707 at this entry. C's own
  estimates of its window ran low throughout; the figures here are from the transcript.
  *Spend,* counted from the transcript once per message id: 5,231,175 tokens over 15 message ids up to this entry;
  the closing calls after it add about 1.3 M (to be recounted by the top session). Limit 14 M. Nothing was built, run
  or measured. No question was put to the owner.

## Hand-overs

**Session A to B and C (2026-12-02).**
- *Decided:* D10 (pruning on this platform means choosing what a fresh session starts with; compaction steered and
  placed as a backstop; programs can start sessions headless; cache by exact prefix per model); D1 (the window as
  buffer pool, the record as disk; keys are kit v2's places in code-map order, plan items off code; the parent is a
  program, kit v2's dispatcher and ledger; an entry's fields, epoch included); D2 (split at W* = F + sqrt(2Rg) per
  model and kind, or lower at a quality line once counted; measured 247 to 273 K for Opus coordinators; merge on open
  load with half the room as the gap; merging two near-fresh sessions saves no re-reading; his 40 % and 100 K checked);
  D5 (eviction at hand-over; carry list pinned, by the plan, by frequency, never tool output; ghost list; write-back
  before eviction; bypass for large reads; the PC's facts into the catalog).
- *Read in full:* CMU notes 03, 04, 05, 06; OSTEP ch. 22; `SPLIT-RULE-2026-11.md` parts 1 to 5 (lines 1 to 965);
  `KIT-ARCH-CURRENT.md`; `RESEARCH-METHOD-RULES-2026-11-25.md`; `harness-kit/ORCHESTRATION.md` sections 5 to 8; records
  r58-0063, r58-0603, r57-0171, r57-0175, r57-0176, t1-0108, t8-0107, r57-0008.
- *Read in part:* `SUMMARY-CHECK-2026-11.md` and `AFTER-COMPACTION-2026-11.md`: the result in short and part 3 of each;
  their parts 1 and 2 (scoring, count tables) not read. The platform pages at the passages D10 rests on, found by
  keyword, not in full.
- *Not read:* `SPLIT-RULE-2026-11.md` part 6 (the 300 K trial, for C's part 12); OSTEP ch. 21 and 23; course notes 08,
  09, 10, 22, 23, 24 and the slides (B's); the API prompt-caching page and the Agent SDK pages (D10 marks what rests on
  them as assumption); `docs/program/learning/` (C's).
- *Left for B:* parts 3, 4, 6, 7, 8, 9, 11. D2's merge test and D1's entry fields feed parts 4 and 7; D10 point 3
  (context editing for API-run workers) is a question for part 9.

**Session B to its successor and C (2026-12-02; transcript 5fc113fd).** B reached the window hook's checkpoint (298 K)
after D3 and D4; by D3's own rule a due session takes no new work, so it wrote back what it had worked out and stopped.
- *Decided (in the notes file, seven labels each):* D3 split (three triggers: an early half-split of unstarted places
  when W + g·m passes W*, the line, and load; the separator; the start of each side; the remainder test; the parent is
  the ledger, one commit, the B-link property held by the hook and the guards; claimed places pinned); D4 merge and
  redistribution (merge only at hand-over, never on fill; the order close, redistribute, joint successor, roll-over or
  split; redistribution before a new session; periodic rebuild instead of eager merges; wrong splits merged; the gap as a
  packing margin Q with p from a critical ratio, marked assumption; his 100 K is the size of a merged start).
- *Read in full by B:* course notes 05, 08, 09, 10, 22, 23, 24; the distributed slides at partitioning and placement;
  tinykv-course-project3; deepdive-tikv-data-sharding and -multi-raft; `SPLIT-RULE-2026-11.md` part 1;
  `t1-report.md`; `harness-kit-v2/ARCHITECTURE.md` and `README.md`; A's D1, D2, D5, D10; records r58-0063, r58-0603.
- *Left:* D6, D7, D8, D9, D11 (headings in the notes file, marked "Not written yet"). Whoever writes them reads the
  material each rests on itself (rule 2): notes 22 and 23 for D6; notes 10, 08 sections 2 and 4.2, 24 section 6 for D7;
  kit v2's `ARCHITECTURE.md`, TinyKV part C, the Multi-raft page, notes 05 and 09 section 5 for D8 and D9; for D11 all
  of the above. B's working notes below are its write-back, a start to check against the material, not decisions.
- *For C:* A's D5 point 1 keeps in-place eviction "for workers kit v2 runs through the API"; kit v2 as designed runs no
  worker that way (its workers are Claude Code sessions copied from a loaded prefix, section 12), so that set is empty
  unless the Agent SDK carries context editing (A's assumption). D4 adds a time test to A's merge test (ii) and a state
  "starting" to A's entry states; neither contradicts A.

B's working notes for the blocks left (write-back; to be checked against the material):
- *D6.* The log is the ledger, written only by programs from observed acts. Write-ahead: a structure change is committed
  before any session is started, told or stopped for it; a finding counts when written; a window is let go only clean
  (D5). FORCE at every act, because a model's acts cannot be replayed (a rerun differs), so ARIES's repeating of history
  holds for program acts only; NO-STEAL is the aim, but the platform steals windows (crash, sleep, usage limit, stop),
  so partial work stays in the site's copy, built on or discarded (kit v2 section 9). LSNs: records numbered; an entry
  keeps the LSN of its last change; a session the last it has seen; the hook appends what changed since. Checkpoints:
  per range the hand-over brief; for the tree a fuzzy checkpoint of the ledger with no pause (active sessions, places
  with unlanded partial work and the LSN that first dirtied each, a master record); blocking ruled out (a pause past the
  cache life rewrites every waiting window). Recovery: a dead or stopped session's lease runs out, its places return
  with their accounts, a successor starts from the last checkpoint plus a pointer to the dead transcript, the generation
  rises; at a usage limit nothing starts that cannot drain first (the board's row for r57-0414 and a1-0400: a reserve
  for running units); a dead dispatcher runs analysis over the ledger, redo of program acts idempotent by LSN, undo of
  acts not committed, each undo logged as a compensation record. A split or merge is atomic as shadow paging: new
  entries and briefs written first in state "starting", one commit switches routing and raises epochs, the old session
  is fenced, closed after "taken"; failure before the switch discards the shadow. Change data capture: the ledger feeds
  the owner's page.
- *D7.* Latches: short program steps on the ledger, one writer, never held across a model call. Locks: kit v2's claims
  with lease and generation. No session waits on another's claim (notes 10's no-wait: it records the dependency and goes
  on). Readers on snapshots are never blocked; they learn of changes at the step boundary (the hook) or when the guards
  refuse an act with the owner named (B-link right link; TinyKV's errors); optimistic, since splits are rare against
  acts. Only unclaimed places move. Messages go to places, routed by the ledger. Inner sessions (planners, his
  conversation) get a buffer in the ledger, flushed when an event is urgent or when the cost of waiting passes a wake's
  fixed re-read (B-epsilon, notes 08 4.2; t1 report rank 1, C50 in part); duplicates dropped. Hot ranges split by load.
  The centralized coordinator of notes 24 section 6 is the ledger. A running session is never steered by message (kit
  v2 B4).
- *D8.* The tree keeper is part of kit v2's dispatcher, a program. Two watchers: a hook at each step boundary in each
  managed session (fill from the usage line, open load and LSN from the entry; stops intake at W* as the window ceiling
  hook does, t8-0107); and the keeper on a tick over all transcripts and the ledger (TinyKV's split check and heartbeats,
  an interval that grows when there is nothing to do; Multi-raft's one loop over all ready groups), starting headless
  sessions with program-made briefs. Ruled out: a session watching itself (kit v2 B1, B2), a model watcher, sessions
  starting successors (B5), the owner's typed turns (r57-0042). Background work: the background writer (FORCE), vacuum
  (close finished entries, free slots, release lapsed prefixes), compaction of the record as an LSM (a range's delta
  notes merged by key into one current note, the most recent change per key kept, notes 05; leveled, since successors
  read more than sessions write), the loader preparing successors inside the band; no model summaries. His
  conversation: the program prepares its successor and he moves with one step; it routes nothing and gets pages.
- *D9.* Not a separate tool: the window part of kit v2's dispatcher; inner nodes are ledger entries; the epoch is kit
  v2's generation. Clients: lane 1's session, chain workers, planners, long specialists and mergers, his conversation;
  short workers are held to the line only. Per part: map and memory give key order and per-kind window figures; the
  gate's re-look is the split of a lane-1 session; the loader prepares successors (lowers R, so W* falls); planners are
  inner nodes with a buffer; the ledger needs range entries for sessions owning several places, the four acts, the hook
  and the state "starting"; a chain's length is D2's W* for its kind; parts 7 to 11 unchanged. Kit v2 removes the
  orchestrator's window by construction (B9).
- *D11.* One row per mechanism of notes 05, 08, 09, 10, 22, 23, 24, the slides, TinyKV, the Deep Dive pages and the t1
  report; rows for notes 03, 04, 06 and OSTEP point to A's D1 and D5. Placements B reached: fits and placed (B-link,
  split, borrow and merge, merge threshold, bulk load and fill factor, suffix truncation, prefix compression and
  deduplication for briefs, partial index = only long sessions managed, include columns = entry fields, B-epsilon, LSM
  compaction for notes, Bw-tree deltas with consolidation, WAL, LSNs, fuzzy checkpoints, ARIES for program acts, shadow
  paging, CDC, group commit, locks and latches, optimistic crabbing, no-wait, write-set rollback, range partitioning,
  logical partitioning on a shared disk, dynamic splitting, control plane, epochs, heartbeats, the 2x balance rule, a
  centralized coordinator, Bloom filters over closed sessions' reads as count first, inverted index = transcript search,
  replication = a loaded prefix as a spare, restart limits per range); does not fit (intra-node search, interpolation,
  pointer swizzling beyond inline pinned items, hash and consistent or rendezvous hashing, round robin, latch
  crabbing, Bw-tree help-along, skip lists, multi-primary, federation, a vector index (no trained part, kit v2 D91)).

## Top session checkpoint (2026-12-02, about 07:15 UTC; its window at about 300 K of its 329 K line)

- C wrote the design on its Fable turn (to 21:22 UTC on 2026-12-01). In C's session at 06:29 UTC the owner said he is
  not satisfied ("im not satisfied with the design its not good enough and wont provide us enough benefits") and asked
  for an independent Fable refuter that first becomes expert in the database material, then learns eight fields from
  nature and science (his message in C's transcript 592bd563, 06:29 UTC, holds them), then a designer. He set a cap of
  34 M for that round ("Yes, 34 M", 06:47 UTC: 18 M refuter, 14 M designer, about 2 M to start them). That round is run
  from C's session, which he steers; this file's step (cap 31 M) is closed.
- Counted from transcripts at this checkpoint: C 13,742,143 (limit 14 M); the design step before the new round
  30,717,831 of its 31 M cap; the refuter (b4b0f003, four helpers) 10,377,137 of its 18 M, paused while its helpers
  fetch the eight fields' material. Meter: all models 60 %, Fable 56 % (44 % a day earlier), reset 2026-12-07 12:00 UTC.
- The top session hands nothing further on: the new round's coordinator is C.
