# The session tree: every session's window kept in its best range (hypothesis, 2026-12-02)

Written by design session C (Fable), the last of three. Sessions A and B (Opus) read the teaching material and wrote
six decision blocks. C read all of the material again itself, kept or corrected each of those blocks, wrote the five
that were left, and wrote this document. The brief, with the owner's words unedited:
`research-tree/build/briefs/CONTEXT-TREE-BRIEF-2026-12-02.md` (his words outrank it and this document). The decision
notes of all three sessions: `docs/program/hypotheses/CONTEXT-TREE-2026-12-02.notes.md`. The picture:
`docs/program/hypotheses/context-tree/context-tree.png`.

**Standing. Nothing here is built. Nothing was run, measured or tested in this step.** It is a hypothesis: a design
with its reasons. The owner has not passed it. Every figure says what produced it.

Not reached by a graph of thoughts: three sessions in turn decided the parts in dependency order, each from teaching material it read itself; the last one read all of it in one window, kept, corrected or wrote each block and checked the blocks against each other. It is one line of reasoning: no separate thoughts were generated and scored, and nobody outside these sessions has checked it.

## 1. What it is for

His purpose (2 December; first given on 13 November): keep the context window of every session in its best range, by
itself, as a database keeps its B+ tree in shape. A session whose window grows past the range is split. Small sessions
are merged. What a session has done is stored outside its window and what does not matter is pruned, so that a
session can be small again. Nobody decides each step. His aims: fewer hallucinations, fewer tokens, never needing to
compact. The source is the whole of database B-tree engineering, each part in the form that fits. It is a part of
harness kit v2, not a tool beside it.

## 2. The design on one page

1. **What the tree is.** An index over the work, not over storage. The keys are kit v2's places, in the order of its
   code map. A range is a run of neighbouring places, and each range has one session responsible for it. The record
   (the repository, the site records, the ledger, the transcripts) is the disk; a session's window is a small,
   volatile copy of parts of it. So a split or a merge moves no data. It changes who is responsible.
2. **The inner nodes are a program.** Range, owner, epoch, fill and open load are entries in kit v2's ledger, written
   only by its dispatcher. No session routes, so no orchestrator's window grows: what he observed on 13 November is
   answered by construction.
3. **The best range is computed, per model and kind of session.** A window starts at F and grows by g a call; a
   change of session costs R. Tokens per call are least when the session is replaced at W* = F + sqrt(2 R g). The
   range runs from F to W*. A quality line takes the place of W* if a count finds one below it.
4. **The range follows the price of a start.** R is mostly the successor finding its feet. Whatever makes a start
   cheaper (a brief made by a program, one batched read, a prefix loaded ahead) lowers W*. Kit v2's short worker is
   this law where a start is nearly free; a long session is the same law where a start is dear.
5. **Pruning is choosing what the next session starts with,** because a running window cannot be edited. A start
   holds: the fixed start, cut to its kind; the range and its borders; what binds it; the open places, each with its
   next step; what the plan names, loaded in one read; and pointers to what was used at least twice. Tool output,
   one-off reads and finished work stay in the record.
6. **Split before the window fills.** When a session's projected end window passes its line, the places it has not
   started go to a neighbour with room, or to one new session. The old session keeps its context and its started
   work. At the line itself, started work rolls over to one successor.
7. **Merge only where a start is due anyway.** No running session is merged for being small: a small window is
   cheap. Two neighbours that fall due together get one successor; a small remainder goes to a neighbour. His 100K is
   the size of such a merged start.
8. **Nothing depends on a last act.** A session writes a short entry in a fixed form at every place boundary, so its
   window is never more than one place ahead of the record. A brief is generated from the ledger by a program, at any
   moment. The recovery path is the ordinary path.
9. **Two programs run it.** A hook in each session at every step boundary reads the fill, tells the session what
   changed and holds it to the line. A keeper in the dispatcher, on a tick, projects, decides, commits and starts
   successors without anyone typing. Compaction by the platform is switched off, or blocked while the keeper lives.

**What this gives, and what it does not claim.** Derived here: a line per kind of session and a rule for each act,
all from quantities that can be counted. From the replay of 14 November (an estimate; SPLIT-RULE part 3): a lower line
removes 22 to 41 % of what session windows re-read, counted in tokens, and 6 to 11 % on the meter, and a split is not
shown ahead of an earlier compaction at the same line. So the token case of the tree over "compact earlier" rests on
two things the replay did not have: starts made cheaper, and work divided before it enters a window. The case on
hallucinations is not shown by anything on file: no count links mistakes to fill, the summaries are right on what a
script can recheck, and a fresh session makes as many tool mistakes as a compacted one. It is a hypothesis with its
tests named in part 12. No gain figure is given.

## 3. What was read for it

Read in full by session C: course notes 03, 04, 05, 06, 08, 09, 10, 22, 23 and 24; TinyKV's project 3 and the two
Deep Dive pages; OSTEP chapters 21 and 22; `SPLIT-RULE-2026-11.md` (all six parts), `SUMMARY-CHECK-2026-11.md`,
`AFTER-COMPACTION-2026-11.md`, the t1 report, kit v2's `ARCHITECTURE.md` and `README.md`, `KIT-ARCH-CURRENT.md`, the
research method rules, the brief, the state file and the notes file with every block of A and B; the two learning
files the gate requires (`MECHANISMS-NEURAL.md`, `MECHANISMS-DATA.md`); the platform's context-window page.

Read at the passages a decision rests on, found by search in the saved copies: OSTEP chapter 23 (segmented FIFO,
clustering, copy-on-write, 2Q); the distributed slides ("Partitioning and placement"); the platform's pages on hooks,
prompt caching, headless runs, sessions, costs and environment variables, and the API's page on context editing.
Journal entries read: r58-0063, r58-0603, r58-0066, r58-0067, r57-0171, r57-0175, r57-0176, t1-0108, t8-0107, r57-0008,
r57-0098.

Not read by C: the buffer-pool slides (no text layer came out; the lecture's notes were read); three files of the
learning folder (`MECHANISMS-REASONING.md`, `COMPARISON-WITH-OUR-WORK-2026-11-25.md`, `MECHANISMS-GPU-TRAINING.md`:
they are about trained models, and nothing here is trained); the other saved platform pages (agent teams, agent view,
memory, settings, sub-agents, troubleshooting, cross-session messaging, checkpointing, and the API's pages on
compaction, the memory tool, context windows and prompt caching): what D10 takes from those rests on session A's
reading. No entry of the two learning files bears on this design: they hold what graph models and data steps can and
cannot do, and no decision cites one.

## 4. The graph of decisions

Blocks carry the number of the brief's part they decide. Each rests on the ones before it in this order, which is the
order they are printed in:

D10 (what the platform allows) → D1 (what is managed) → D2 (the cost and the range) → D5 (store and prune) → D3
(split) → D4 (merge and redistribution) → D6 (log and recovery) → D7 (concurrency) → D8 (automation) → D9 (the plug
into kit v2) → D11 (every other mechanism).

| block | decides | first written by | standing after session C |
|---|---|---|---|
| D10 | the platform facts | A | kept; five facts added: a compaction can be blocked, idle compaction, no pruning in place anywhere in kit v2, what a hook can do, the cache across forks |
| D1 | what is managed, the roles | A | kept; the cut is computed, not asked of a session; kit v2's own kinds of session; the tree as an index over work |
| D2 | cost, range, thresholds | A | kept; the range follows the price of a start; the meter's line computed; the backstop is a blocked tripwire |
| D5 | store and prune | A | corrected: no branch in place; write-back forced at each place boundary; five points added |
| D3 | split | B | kept; the same test runs first when work is handed out |
| D4 | merge and redistribution | B | kept; slots; the gap as a pair of marks |
| D6, D7, D8, D9, D11 | log and recovery; concurrency; automation; the plug; all other mechanisms | C | written by C from the material and B's working notes |

A line in italics under each heading says what session C did to that block. Where C changed A's or B's text, the
change is made in the text and named in that line.

### D10. Part 10: the platform facts it rests on

*Session A's block, kept. Session C read the hooks, prompt-caching, headless, costs and environment-variable pages at
the passages named and the context-window page in full, and added points 7 to 11. Point 7 changes how D2's backstop
works; point 9 leaves no session of kit v2 that could be pruned in place.*

**Depends on.** His purpose (r58-0063: split, merge, context stored outside the window and pruned, all automated,
never needing to compact). The claim in `KIT-ARCH-CURRENT.md` that a running window cannot be edited, to be checked.
Nothing earlier in these notes: D1, D2 and D5 rest on this block.

**Alternatives.** What "prune" can mean on this platform:
(a) inside a running Claude Code session, item by item, done by a program (a hook or the harness removes chosen tool
results or reads);
(b) inside a running session by compaction: the history before the kept tail replaced by a summary, steered by the
PreCompact hook and topped up by a SessionStart hook on the compact source;
(c) by replacement: the session ends and a fresh one starts with what the harness chooses (fixed start, brief,
pointers); everything else stays in the record and in the old transcript;
(d) in place by rule on the API: context editing (old tool results and thinking cleared past a trigger, the last few
kept), server-side compaction (on demand, at a threshold, in the background, recent turns kept word for word) and the
memory tool (files the application keeps), for a worker the harness drives through the API or SDK rather than as an
interactive Claude Code session.

**Ruled out.** (a): no page read offers it. The hooks give PreCompact and PostCompact around a compaction, and no event
that removes a chosen item. Claude Code does clear old tool results by itself (costs page, "Expected rebuilds": "by
compaction or by clearing old tool results from context"), but no passage read says when, or lets a hook or setting
steer it. `/rewind` drops the turns after a chosen prompt and offers a summarize action, but it is a menu for the
person; the passages read give it no program form. (b) as the means: a summary written from a full window is behind
its own hand-over in 74 of 117 cases on record, and sessions make more of their own mistakes right after a compaction
(0.58 against 1.35 per 100 calls); his words ask never to need it. It stays as the backstop.

**Choice.** The design rests on these facts.
1. *Established.* Inside a running Claude Code session a program can remove nothing item by item. What leaves a running
   window: the whole older history by compaction (`/compact` with a focus, or automatic at the auto-compact window),
   the whole conversation by `/clear`, the later turns by `/rewind` (by hand), and old tool results by Claude Code's
   own clearing, which the design cannot steer. So pruning, in this design, is (c): choosing what a fresh session
   starts with. `KIT-ARCH-CURRENT.md` holds in that form; it is wrong if read as "nothing ever leaves a running window".
2. *Established.* Compaction can be steered and placed. PreCompact's output becomes instructions for the summary; a
   SessionStart hook matching the compact source adds its output afterwards; system prompt, CLAUDE.md and memory reload;
   up to five of the files read or edited, the most recently modified, are read again; background commands and
   subagents keep running. The trigger is set by `CLAUDE_CODE_AUTO_COMPACT_WINDOW` (a token count of 100,000 or more),
   `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE` (it can only lower the trigger), `autoCompactWindow` per subagent and, on this PC,
   per model in the owner's settings (400,000 for Opus, compacting near 368 K: SPLIT-RULE 1.2). So the backstop can sit
   above the split line (D2).
3. *Established.* On the API a program that runs its own loop can clear old tool results and thinking by rule, compact
   on the server and give the model a memory directory it keeps itself. That is eviction in place by rule (oldest tool
   results first), open to a kit v2 worker only if kit v2 runs that worker through the API or SDK; which workers do is
   part 9 (session B). *Assumption:* whether the Agent SDK passes these parameters for Claude Code sessions is not
   known; its pages were not read in this step.
4. *Established.* A program can start sessions with no person's turn (`claude -p`, and the Agent SDK from Python or
   TypeScript), continue one (`--continue`, `--resume`) or start a copy of one (`--fork-session`). A session can send
   another a message, which is text only, "never the sender's conversation history or files", and can ask for one
   notice when another goes idle or exits. In the desktop app a session cannot start a session on a turn the person did
   not type (ORCHESTRATION.md section 5; r57-0171). So the watcher and starter of the tree can be a program that starts
   headless sessions. *Assumption:* a program can stop only what it started, by ending that run; stopping a running
   interactive session from outside is not in the pages read.
5. *Established, measured here.* A fresh Opus session in this repository starts at 60 to 90 K (measured in this design
   step); the first call of a recorded main session read 75 to 88 K by project group, 79 K median, and an agent's 51 to
   67 K (SPLIT-RULE 1.2, table A5). That start is re-read on every call.
6. *Established.* The cache matches the exact start of each request; a change anywhere recomputes all that follows;
   there is no per-file caching; each model has its own cache; the layers are system prompt, project context
   (CLAUDE.md and memory: rebuilt at a session's start, at `/clear` and at `/compact`) and the conversation. A main
   session's cache lives one hour, a helper's five minutes (r57-0176, observed). A cached re-read weighs about 1 % of an
   Opus fresh token on the meter (r57-0175, measured). Across a split, then: a child that starts fresh can read from
   cache only the part of its start that is byte-identical to a request of the same model within the cache's life; its
   brief and all after it are written fresh. A fork reads its parent's whole history from cache and starts as full as
   its parent (SPLIT-RULE 1.4: the opposite of what a split is for). *Count first:* how much of a fresh session's first
   call is a cache read when a session with the same start ran within the hour (the usage line of first calls in the
   transcripts on this PC, cache read against cache creation).
7. *Added by session C. Established (hooks page, "PreCompact").* A PreCompact hook can block a compaction, by exit
   code 2 or by returning the decision "block". Blocked before the model's own limit, "Claude Code skips it and the
   conversation continues uncompacted"; blocked when it was triggered to recover from a context-limit error, the
   request fails. The event fires for automatic and for idle compaction alike (matcher `auto`).
8. *Added. Established (environment-variables, prompt-caching and hooks pages).* Idle compaction: a long conversation
   left idle on the one-hour cache is compacted by Claude Code, by default from 200,000 tokens of context (settable,
   not below 100,000); `idleCompaction: false` turns it off, and `DISABLE_AUTO_COMPACT` turns off the automatic and
   the idle form together. These are the 18 of 117 summaries on file that were prepared ahead, a median 65 minutes
   before the boundary; all 18 were behind their kept tail (SUMMARY-CHECK 2.2, 2.7).
9. *Added. Established for the pages saved.* None of the sixteen Claude Code pages names context editing, so point 3
   opens nothing for a session kit v2 starts: its workers are Claude Code sessions. And where a program does run its
   own loop, the API's page says clearing tool results "invalidates cached prompt prefixes when content is cleared":
   each clearing is paid as a rewrite of what follows it.
10. *Added. Established (hooks and headless pages); only the first was exercised here.* At a step boundary a hook
    can: refuse a tool call (PreToolUse; seen live in the window ceiling, journal t8-0107); run after a batch of tool
    calls and stop the loop before the next model call (PostToolBatch); add text to the session's context at the
    point where it fired, up to 10,000 characters (`additionalContext`); keep a session from stopping (Stop). A
    headless session runs the project's hooks unless it is started with `--bare`, which the page says will become the
    default for `-p`, so the keeper has to ask for hooks.
11. *Added. Established (prompt-caching page, "Subagents and the cache", "Which TTL each request gets").* A fork's
    first request reads its parent's cache; a subagent's does not. Main conversations, `-p` runs and Agent SDK turns
    share the long-lived cache bucket; forks, subagents and compaction get five minutes. A compaction ends the
    conversation's cached prefix.

**Why.** These facts fix the form of the other parts. Nothing can be taken out of a running interactive window by a
program, so between hand-overs a window is an append-only log and the only clean eviction is a new session (D1, D5).
Compaction can be placed above the line and steered, so never compacting means handing over before the trigger, with
compaction left as a logged failure (D2). Programs can start sessions headless, so the parent can be a program and the
tree runs without the owner's typed turns (D1; part 8). The start is re-read on every call and cached only per model
and byte-exact prefix, so a split's cost is mostly the child's start and brief (D2). The pages were read at the passages
these facts stand in, found by keyword in the saved copies, not each page in full; the API's prompt-caching page and
the Agent SDK's pages were not read.

**Rests on.** platform (copies under `research-tree/build/teaching/context-tree/docs-*`): cc context-window, "What
survives compaction"; cc costs, "Expected rebuilds"; cc checkpointing, "Rewind and summarize"; cc hooks, event table and
PreCompact output; cc env-vars; cc sub-agents; cc headless; cc sessions; cc cross-session-messaging; cc prompt-caching,
"How the cache is organized" and "Actions that invalidate the cache"; api compaction overview; api context-editing,
"Server-side strategies"; api memory-tool; record: `docs/program/SPLIT-RULE-2026-11.md` (1.2, 1.4);
record: `docs/program/SUMMARY-CHECK-2026-11.md` (result in short); record: `docs/program/AFTER-COMPACTION-2026-11.md`
(result in short); record: `harness-kit/ORCHESTRATION.md` (section 5); journal r57-0171; r57-0175; r57-0176;
assumption (the Agent SDK's parameters; stopping a running interactive session); count first: cache reads in fresh
sessions' first calls.

**Refuted if.** A documented Claude Code control lets a hook or program remove chosen items from a running session (then
D5's eviction runs in place and continuously, and splits are needed less often); the Agent SDK carries context editing
into Claude Code sessions (the same, for SDK-run sessions); or the first-call count shows a fresh start is mostly written
fresh even when a same-start session ran within the hour (then a start weighs on the meter about a hundred times what
the token count shows, and the line moves up on the meter).

### D1. Part 1: what is managed, and what plays each role

*Session A's block, kept with three changes by session C, made in the text. The cut of a range is computed by the
program, not asked of the due session: A's sentence contradicted D3 point 2 and kit v2's finding that a session's
account of itself is a hint. The managed sessions are named as kit v2's own kinds; kit v2 has no coordinator session.
An entry's states include "starting", from D4. Points 7 and 8 under "where the mapping breaks" are C's.*

**Depends on.** D10 (no item-level eviction in a running session; a program can start sessions headless; the start is
re-read on every call). His purpose: every session's window kept in its best range; on 13 Nov he named the
orchestrator's growing window, which ends in a compaction or a clear, as the observation behind the idea.

**Alternatives.**
What a key is: (k1) a unit of work, plan items grouped into scopes with a durable home (SPLIT-RULE 1.1); (k2) a place
in the code as kit v2's code map names it, with the work items on each place; (k3) a research question, as in the
research tree; (k4) a span of tokens or time in the window.
What a parent is: (p1) a model session holding the key table (SPLIT-RULE's "inner session"); (p2) a program: kit v2's
dispatcher, with its ledger as the key table; (p3) no parent, sessions coordinating through files.
What is managed: (m1) every model window, helpers included; (m2) the sessions whose windows can reach the line.

**Ruled out.** (k3): not his purpose; the research tree's keys were questions, and that was the drift (r58-0603). (k4):
half a window's tokens is not a unit of work; a window is a log of interleaved scopes (SPLIT-RULE 1.4). (p1): a session
parent's window grows with every message it routes and must itself roll over, started by the owner (SPLIT-RULE 1.6,
1.10 point 7); that growth is what he observed on 13 Nov, and calls times window is where tokens go (t1-0108: 97 % of
tokens re-read a window). (p3): with no parent the due session starts its own successors and becomes their parent, so
the tree deepens at every split (SPLIT-RULE 1.8 step 5), and nobody watches the fills. (m1): a helper is a tool call of
its session; its result returns into that window; helper windows barely reach the lines (11 of 2,826 passed 400 K,
SPLIT-RULE 3.5); a node per helper adds bookkeeping where no window is at risk.

**Choice.**
What a session's context is made of, and where each part lives:

| part | live in the window | stored outside | role |
|---|---|---|---|
| fixed start: system prompt, tools, CLAUDE.md, memory index, the board a hook injects | yes, re-read every call, cached as the prefix | the files themselves | the catalog: what every query needs, loaded at start; not evicted |
| the brief it started with | yes | the brief file | the node's header: its range, separators, pointers |
| files read, tool results | from the call that read them on | the repository, the transcript | clean pages: copies of the record; dropping one costs only a re-read |
| its reasoning, decisions, findings not yet written down | yes | nowhere until written | dirty pages: written to the record before the window is let go |
| the record of what it did | yes | the transcript on disk, searchable for exact text | the log |

The roles:
- *disk:* the record, that is the repository, state and notes files, kit v2's ledger and site record, the transcripts, memory
  files. It survives, it is large, and a thing in it must be read into a window to be used.
- *buffer pool:* the session's window: small, volatile (lost at a hand-over or a compaction except what was written),
  and the only place the model can use anything.
- *page:* a context item, what one act brings into a window: a file or a range of one, a note, a ledger entry, a tool
  result. Its *page id* is its pointer (path and lines, commit, ledger id).
- *page directory* (durable, page id to place): the ledger's index and the code map. *Page table* (in memory, which
  pages are in which frames): the window's manifest, the items this window holds, which a program reads from the
  transcript, since every read is a logged call.
- *pin:* work in flight on an item: a helper or command running, an edit not committed. A pinned window is not let go
  (SPLIT-RULE 1.8, the drain).
- *dirty flag and background writer:* findings and decisions written to the record as they happen keep a window clean,
  so letting it go is the fast path.
- *key:* a unit of work placed in the code: kit v2's places, in the code map's order (nearby places adjacent), with the
  work items on each; where the work is not on code, plan items in plan order. A *scope* is a key range: a run of
  adjacent places with a durable home.
- *separator:* the boundary place between two siblings' ranges, kept in the parent's entries.
- *node:* a leaf is a model session doing the work of its range; an inner node is a set of entries in kit v2's ledger,
  kept by its dispatcher, a program.
- *an entry in a parent:* range (first and last key); owner (session id); epoch (raised at every change of owner, so a
  late write by an old owner can be refused); state (starting, open, blocked, due, handing over, done); pointers to the durable
  result and to the latest hand-over; the fill of the owner's last call; its open load (items left, expected calls).
- *log:* the transcript records what was done; what makes an act count (write-ahead) is part 6 (session B).
- *buffer pool manager:* the program that decides what a session starts with and when it is let go: kit v2's
  dispatcher (assumed; part 9).
- *the owner's root conversation:* a session with no routing state, kept in range by hand-over like a leaf.

What is managed: every session that can reach the line. In kit v2 these are lane 1's session, a chain worker, a planner and the person's own conversation; kit v2 has no coordinator session, since its dispatcher is a program. A
helper is part of its session's window (its result) and is bounded by its brief; a short kit v2 worker ends before the
line by design and is held to the line only.

Where the mapping breaks:
1. A frame can be freed; a window cannot. Between hand-overs a window is an append-only log (D10), so eviction is
   wholesale, by a new session.
2. Items vary in size and leave no slot to reuse.
3. The model re-reads the whole window on every call, where a processor touches only the pages it needs. A database
   pays for its pool in memory; a session pays for its window on every call, which reverses the "fuller is better" of
   pages (SPLIT-RULE 1.10 point 4).
4. A page holds data; a window also holds understanding, dirty until written (SPLIT-RULE 1.10 point 6).
5. The platform's compaction is the operating system paging without the plan's knowledge. The course's reason for a
   buffer pool, that the database "almost always wants to control things itself" (flushing in order, prefetching,
   replacement), is the reason the harness hands over itself, before the platform's trigger.
6. Fill and open load come apart: the window only fills; the work rises and falls (SPLIT-RULE 1.10 point 3).
7. *Added by session C.* The tree indexes the work, not storage. In a database the nodes are the data. Here the data
   is the record, sessions hold copies of parts of it, and the tree says who is responsible for which range. So a
   split or a merge moves no data and changes only ledger entries: the course's shared-disk form, where a node is
   responsible for keys it does not store and responsibility is reassigned without moving them (notes 24, sections 2
   and 4; Deep Dive, data sharding).
8. *Added.* The key has levels: kit v2's box, area and place. A range is a prefix of that key (notes 08, composite
   keys and prefix search), and separators fall on box and area borders first.

**Why.** Each role is put where the course places its function: disk is what survives and must be read to be used; the
pool is the small volatile place where work happens; dirty pages are what exists only there and must be written before
the frame is reused. Keys as ordered places follow from locality: a range keeps related work in one window, where
dealing work out by hash makes every child re-read the shared context (SPLIT-RULE 1.4; the course's "spatial control").
Kit v2 already hands work out by places and keeps a code map ("a worker is a short session for one place", KIT-ARCH-
CURRENT section 6), so the tree uses the key space of the harness it plugs into. The program parent follows from D10
(programs can start sessions headless), from the record (a session parent's window grows with all it routes) and from
his 13 Nov observation; it is the carry-over the brief names ("the parent as a program") and it holds against his
purpose, because it removes the orchestrator's growing window instead of managing it. The cut of a range is computed by the program from the open load, the chains, the claims and the registered reads (D3 point 2); no session is asked, since a question costs a call at a full window and a session's account of itself is a hint (kit v2 section 6).

**Rests on.** teaching: cmu15445-f26-notes-03-storage1, sections 1, 3, 5, 6 (pages, page ids, the page directory);
teaching: cmu15445-f26-notes-04-bufferpool, sections 1 and 2 (frames, page table, dirty flag, pin count), 3 ("Why not
use the OS?"), 4 (dirty pages, background writing), 7; teaching: cmu15445-f26-notes-05-storage2, section 4 (system
catalogs); record: `docs/program/SPLIT-RULE-2026-11.md` (1.1, 1.4, 1.6, 1.8, 1.10, 3.5);
record: `research-tree/build/KIT-ARCH-CURRENT.md` (sections 2, 6); journal t1-0108; r58-0063; r58-0603; D10;
assumption: kit v2's ledger, code map and dispatcher work as described there (none is built).

**Refuted if.** Work on this PC does not cut into ranges of places with few reads across ranges (count first: in
recorded sessions, the share of reads that fall outside the places of the item being worked on; if most cross, ordered
places give no locality and the keys become plan items); or a program parent cannot start and follow sessions headless
on this PC (then the parent is a session, with the growth that brings).

### D2. Part 2: the cost, the best range and the thresholds

*Session A's block, kept. Session C changed point 5 (the backstop is a tripwire whose compaction is blocked: D10
points 7 and 8) and one clause of the reasons (what the count line costs on the meter), and added points 7 and 8.
Point 7 is the main addition of this document: the best range is not a constant of the model; it follows the price
of a start.*

**Depends on.** D10 (the start is re-read every call; cache weights; compaction can be placed above the line); D1 (a
node is a session; a split reads the window, a merge reads the open load).

**Alternatives.** For the split point: (s1) a fixed share of the window, his 40 % of 13 Nov (SPLIT-RULE swept 30, 40
and 50 %); (s2) the token-count optimum of a renewal cycle, W* = F + sqrt(2 R g), already the record's form for a
coordinator's hand-over (ORCHESTRATION.md section 5), measured at 247 to 273 K for the build's roots (r57-0171); (s3)
the same optimum on the meter, where a cached re-read weighs about 1 % of a fresh token (r57-0175); (s4) a quality
line: the fill at which a session's own mistakes per call start to rise. For the merge point: (g1) his 100 K of 2 Dec,
two sessions below it; (g2) a test on open load, with half the room as the gap (SPLIT-RULE 1.7, from the B+ tree's
minimum fill).

**Ruled out.** (s1) as the rule: a share is computed from nothing; on our record four models show the same 1,000,000
window, so "per model" was per compaction setting (SPLIT-RULE 1.2); 400 K sits above where 130 of 159 recorded
compactions happen, and Opus under the owner's setting never reaches it (SPLIT-RULE 3.5 point 3, part 4). It is kept as
the check. (s3) alone: on the meter the square-root term grows by sqrt(1/0.01), about ten times, which puts the line
deep in the region where the platform says response quality degrades as a conversation grows ("context rot"); it is
reported beside the line, not used to set it. (s4) alone: not measured; the record links no error to fill (SPLIT-RULE
part 4, TK-FILL), and the fullest 30 calls before a compaction had the fewest mistakes, with fill and the session's
learning confounded (AFTER-COMPACTION 3.3). (g1) as a window test: a window never shrinks (D10), so two sessions are
under 100 K only just after their start, and merging two such windows saves no re-reading (computed in point 4).

**Choice.**
1. *The cost of work, in tokens counted equally.* A session starts working at F (its window at its first work call),
   grows by g a call, and each hand-over costs R (the successor's tokens up to its first work call, plus the
   predecessor's hand-over calls). Over a stretch of n calls it reads n F + g n²/2; per call, with R spread over the
   stretch, c(n) = F + g n/2 + R/n. The minimum is at n* = sqrt(2R/g), a window of W* = F + sqrt(2Rg) (the
   economic-order-quantity form). The curve is flat: handing over at half or twice n* costs 0.25·sqrt(2Rg) more a call,
   under a tenth for the roots' figures (F 169 K, R 2.33 M, g 1.3 to 2.3 K implied by r57-0171). A session that waits
   adds its cache lapses (each rewrites the whole window: 154 K on average for helpers, ORCHESTRATION.md section 7),
   which lowers its W*.
2. *What a hand-over costs and loses.* In tokens, R. In quality: sessions make 1.35 mistakes per 100 calls in the 30
   calls after a compaction against 0.58 before, and change less (4.6 state-changing calls in 30 against 7.2); a fresh
   start runs at 0.93 to 1.13 (AFTER-COMPACTION). What is lost is mostly working knowledge of the PC and tools, and any
   understanding never written down (SPLIT-RULE 1.10 point 6). A compaction summary also lags its own hand-over in 63 %
   of cases (SUMMARY-CHECK). These argue for fewer hand-overs; the platform's "context rot" argues for smaller windows.
3. *Split point.* W_split = W* per model and kind of job, from F, R and g counted on this PC; if the quality count
   finds a lower fill W_q where mistakes start to rise, W_split = W_q. Measured today for one kind only: Opus
   coordinators, 247 to 273 K (283 K with the session windows' 2.8 K a call, SPLIT-RULE 3.1). For a leaf whose successor
   orients in 0.5 to 1 M tokens from a start near 100 K the form gives about 155 to 175 K (an estimate on an assumed R).
4. *Best range and gap.* A session's window lives between its start and W_split; the flat band [F + sqrt(2Rg)/2,
   F + 2·sqrt(2Rg)] is the room in which the hand-over is done, the drain (work in flight finished or parked) inside
   it. Merge: two siblings at a step boundary go into one fresh session when (i) the merged open load fits in half the
   room, g·(m_A + m_B) ≤ (W_split − W₀)/2, with m the expected calls left and W₀ = F plus both briefs, so the merged
   session is at most half full and does not split straight after; and (ii) it pays:
   m_A(W_A − W₀) + m_B(W_B − W₀) + the overheads of keeping two (wakes, cache lapses, messages between them) exceeds
   g·m_A·m_B + R_merge. For two sessions near W₀, (ii) fails on re-reading alone: the history shed is near zero and
   the joined growth adds g·m_A·m_B. A merge saves re-reading only when both windows hold much finished history, which
   is when each is near its own hand-over: then it is two hand-overs into one successor. Whether to merge or hand work
   to a sibling is part 4 (session B).
5. *Backstop.* The auto-compact trigger sits above the band's top plus the drain as a tripwire: reaching it is logged as a rule failure (SPLIT-RULE 1.3 point 4), and the compaction itself is blocked by the PreCompact hook while the keeper is alive and the model's own limit is not reached, so the session is handed over instead. Idle compaction is switched off for managed sessions (D10 points 7 and 8; D8 point 6).
6. *His figures checked.* 40 % of these windows is 400 K; the computed coordinator line is 247 to 283 K, about 25 to
   28 %, lower than his line and just above SPLIT-RULE's guessed floor of three starts (237 to 264 K); for leaves the
   form gives lower still. "The threshold may depend a lot on which model": yes, through F, R and g, which differ by
   model and kind of job, and through W_q once counted. 100 K: right as a size at which two sessions can merge without
   splitting again; the gain of such a merge is the second session's overheads, not fewer tokens per call.
7. *Added by session C: the line follows the price of a start.* W* − F = sqrt(2 R g), and R is mostly the successor
   finding its feet: its calls times its window (17 calls and 2.33 M tokens for the roots, journal r57-0171). A start
   that is one batched read, or a copy of a prefix loaded ahead, cuts R by about a factor of ten (estimate: two calls
   near 110 K, 0.2 M), and the form then gives a stretch of about 14 calls and a line some 30 K above the start.
   This is the course's rule that the size of a node follows the cost of an access on the medium: large nodes on
   slow disks, small ones in memory (notes 08, section 3.1). Three things follow. Kit v2's unit, a short worker per
   place started by a switch, is this optimum where a start is nearly free, not a second idea. Kit v2's "length of a
   chain before it is handed on" is W* for the kind "chain". And every gain in the store (D5, D8) lowers the best
   range, so the range is recomputed from the R measured on the job and never fixed.
8. *Added: the same form on the meter.* With a cached re-read at about 1 % of a fresh token (journal r57-0175),
   W*_meter = F + sqrt(2 R_m g / (0.01 + λ)), where R_m is the fresh tokens of a hand-over and λ the share of calls
   that follow a cache lapse (a lapse writes the whole window fresh). For the roots' figures with no lapses this is
   about 430 K, and handing over at the count line then costs about a fifth more on the meter than the meter's own
   best; with one lapse in twenty calls the meter's line falls to about 275 K, the count line (computed here from
   R_m 169 K and g 2 K: estimates, not measurements). So for a session that waits (a planner, his conversation) the
   two lines meet, and for one that never waits the count line is the dearer one on the meter. Both are shown; the
   split point stays the count line or W_q, as point 3 says, until W_q is counted.

**Why.** Tokens go where calls meet windows (t1-0108), and the renewal form weighs the one cost that grows with the
window (re-reading what has piled up) against the one paid per hand-over (the successor's start and orientation); it is
the record's own derivation and the only line measured for a kind of session. Setting the line at the token-count
optimum, below the meter's, errs toward quality, his first aim; on the meter it costs more than the meter's own best line for a session that never waits, and nothing for one that waits (point 8). The merge test cannot read the window because the window never falls; it reads the work left. The
B+ tree's half-full rule gives the gap: a split leaves two half-loaded children, a merge a half-full one.

**Rests on.** record: `harness-kit/ORCHESTRATION.md` (sections 5, 7); journal r57-0171; t1-0108; r57-0175;
record: `docs/program/SPLIT-RULE-2026-11.md` (1.2, 1.3, 1.7, 1.10, 3.1, 3.5, part 4); record:
`docs/program/AFTER-COMPACTION-2026-11.md` (result in short, 3.2, 3.3, 3.5); record:
`docs/program/SUMMARY-CHECK-2026-11.md` (result in short, 3.2); platform: api compaction overview; api context-windows;
teaching: ostep-vm-beyondphys-policy, 22.11 (when working sets exceed memory, do less work well); D10; D1;
count first, each from the transcripts on this PC:
F: the context of a session's first state-changing call, per model and kind (root, planner, coordinator, writer),
fresh starts and successors apart; g: the median slope of context per call inside a stretch, per model and kind;
R: for successors on record, tokens from the first call to the first state-changing call, plus the predecessor's calls
from its first hand-over write to its last call; W_q: mistakes per 100 calls (AFTER-COMPACTION's classifier and its
hand-read kinds) in bands of fill, within stretches of the same age, so fill and learning come apart (the Fable and
Sonnet windows that ran to about 970 K give the high bands); the drain: calls from a line's first crossing to the
hand-over taking effect (r57-0171: root 3 ran from 248 to 305 K for want of a typed turn, which a program parent
removes); merge overheads: wakes, cache lapses and the tokens each rewrote, per waiting session; the meter: each line's
cost with r57-0175's weights, shown beside it.

**Refuted if.** The counts give a cost curve that is not flat near W*, or an R so large that W* lies above the
compaction trigger (then the line is set by quality alone and the trigger must be raised); the fill count shows mistakes
rising well below W* (the line moves down to W_q); or SPLIT-RULE part 3's replay, rerun at the computed lines, again
gives the split no more net tokens than an earlier compaction window at the same line (1.05 to 1.06 at 30 to 50 %), in
which case the line's case rests on quality alone.

### D5. Part 5: store and prune, the window as a buffer pool

*Session A's block, corrected by session C in the text at three places. Nothing is evicted in place for any session
of kit v2 (point 1 and the first exclusion: D10 point 9). The write-back is forced at each place boundary and held
by the hook, in place of "checked at hand-over" (point 3): a program cannot see what was never written, and a check
at the end is a last act. One dependency was reworded to match. Points 8 to 12 are C's.*

**Depends on.** D10 (no item-level eviction in a running Claude Code session; compaction as backstop; context editing only where a program runs its own loop on the API); D1 (items as pages, dirty context, the record as disk); D2 (the line; F and R are what eviction
trades).

**Alternatives.** When eviction happens: (e1) continuously in place, as a buffer pool evicts on a miss; (e2) at
hand-over, by choosing what the successor starts with; (e3) by compaction, the platform's own policy. Which items a
successor carries: (r1) recency, LRU (the platform keeps the recent turns word for word and re-reads up to five most
recently modified files); (r2) CLOCK; (r3) frequency, LFU; (r4) LRU-K, the two-list approximation, ARC: items used at
least twice, with ghost lists of what was evicted; (r5) the plan's knowledge of the future: Belady's optimal policy
approximated by the open items' next steps (the course's plan-aware pool: priority hints, localisation per query);
(r6) a summary of everything. A large one-off read: (b1) let into the window; (b2) bypass, a helper reads it and returns
a short result.

**Ruled out.** (e1): no session of kit v2 can be edited in place by a program (D10 points 1 and 9). (e3) as the means: a summary from a full
window lags its hand-over in 74 of 117 (SUMMARY-CHECK), and a recency policy carries the last turns, which after a burst
of one-off reads are not the working set; kept as the backstop. (r1) alone: sequential flooding and no regard for
frequency (CMU 04, "Issues"; OSTEP 22.6, the looping workload). (r2): an approximation of LRU for when exact history is
dear; a hand-over decides once, from the transcript's exact history. (r3) alone: ignores time, keeps stale items. (r6):
compression must be lossless, lossy schemes belong to the application (CMU 06, section 3); a pointer is lossless because
the item stays in the record. (b1): in a window nothing is pushed out; a large read inflates the window and brings the
hand-over forward, and the platform's "autocompact is thrashing" error is one output refilling the window after each
compaction (cc troubleshooting).

**Choice.**
1. *When.* At hand-over, for every session: kit v2 runs no worker through the API and no Claude Code page read names context editing, so nothing is evicted in place (D10 point 9). Compaction is the last net only: blocked while the keeper is alive (D10 point 7) and, where it has to run, steered by the PreCompact hook with the carry list below and topped up by the SessionStart compact hook.
2. *What a successor starts with* (the replacement policy, applied once per hand-over by the program that writes the
   start, from the due session's own list):
   - pinned, always: the owner's words that bind the range (pointers to his verbatim lines), the decisions that bind
     it (ids, one line each), the open items each with its next step, the range, its separators, what it must not
     touch;
   - by the plan (the optimal policy approximated): what the next steps name, fetched ahead so the first steps do not
     miss, and nothing else ahead (prefetch only where use is likely, OSTEP 22.10; CMU 04, pre-fetching on the plan);
   - by frequency inside its range (LRU-2, as in MySQL's two lists): items read at least twice in the stretch, as
     pointers with a one-line prefix, not as content;
   - never: tool output, one-off reads, finished items, other ranges (localisation: each child of a split gets only
     its own range's items);
   - the ghost list: every item read in the stretch and not carried, kept in the record as pointers with the call that
     read it, so a successor's re-read is known as a miss on something evicted (ARC's ghost lists); the miss count sets
     how much is carried (count first).
3. *Write-back before eviction.* Dirty context (decisions, findings, reasons, dead ends) is written to the record as an entry at every place boundary, and the hook lets no next place be taken without it (D6 point 2). So a window is never more than one place ahead of the record and can be let go at any step boundary, as a dirty page is written before its frame is reused (CMU 04, dirty pages and background writing; OSTEP 22.9). A program cannot see what was never written; that part is lost at any change of session, and it is bounded to one place.
4. *Kept short.* A carried item is a short prefix inline and a pointer to the full text (CMU 03, overflow pages and
   "German strings"); repeated facts become ids (dictionary encoding, CMU 06); a note holds what changed since the last
   checkpoint (delta encoding). The working knowledge of the PC and its tools, which a fresh session and a compacted
   one both lose (`python` not on the path, the shell's length limit, the wait tool), goes into the fixed start, the
   catalog every window loads (AFTER-COMPACTION 3.2, 3.7 point 6; CMU 05, system catalogs).
5. *Brought back.* On demand by pointer when the work touches it (demand paging); old exact text from the closed
   session's transcript, searched (SPLIT-RULE 1.5).
6. *Bypass.* A large one-off read goes to a helper that returns a short result, so the window never holds it (CMU 04,
   buffer pool bypass; cc context-window: a subagent keeps large reads out of the main window).
7. *Thrashing.* When the working set of a range (the items its open work keeps touching) does not fit between F and
   W_split, sessions hand over again and again; the cure is admission control, less work per window: the range is
   split (OSTEP 22.11; part 3, session B).
8. *Added by session C: one batched read.* What the plan names is read in the successor's first call, side by side,
   or is already in its loaded prefix; never one item a call. R is calls times window (D2 point 7), so the number of
   calls a successor needs to find its feet is the first thing a start is built to cut (OSTEP 22.10, grouping; kit
   v2 part 3).
9. *Added: inline or pointer, computed.* An item of s tokens that the stretch will need with chance p is carried
   inline when p·W > (1 − p)·s·m: a miss costs one more call at the window W, and an unused inline item is re-read
   on each of the stretch's m calls. Small and likely items go inline; large or unlikely ones stay pointers (the
   course's short string inline against prefix and pointer; OSTEP 22.1: the cost of an access is the hit cost plus
   the miss rate times the miss cost). p per kind of item comes from the ghost list's hits (count first).
10. *Added: the carry list is ranked and cut at a budget,* pinned items first, so a larger budget only adds items
    and never changes the order (the stack property, OSTEP 22.3).
11. *Added: a second chance for what was never written.* A closed session stays resumable, and for about an hour its
    window is still in the cache. A successor's question that neither the record nor a search of the transcript
    answers is put to a copy of the closed session; it costs one call at the old window and does not grow the old
    transcript (OSTEP 23, the second-chance lists of segmented FIFO; D10 point 11). assumption: a headless fork can
    be asked this way (not exercised). count first: how often successors ask.
12. *Added: the fixed start is the floor.* It is re-read on every call of every session (60 to 90 K here), so each
    kind of session gets only the catalog it needs: a worker's start is not the conversation's (the course's
    separate pools, each with its own policy: notes 04, section 6). The PC's facts go in because a miss on them was
    measured (AFTER-COMPACTION 3.2); anything else has to earn its place the same way.

**Why.** Under D10 the window is a buffer pool whose only eviction is wholesale, so the replacement policy is applied at
the one moment a new set of frames is filled: the successor's start. The harness, like a database and unlike an
operating system, knows the plan, so it can come near the optimal policy where an operating system has only history
(OSTEP 22.2; CMU 04, conclusion: evictions, allocations and pre-fetching from the plan); where the plan is silent, the
frequency-aware policy resists the flood of one-off reads that LRU and the platform's recency summary suffer. Pointers
keep what is carried short and lossless. Write-back makes every hand-over a clean eviction, and it is why the summary's
lag (written from a stale view) does not arise for a brief written as the session's last act (SUMMARY-CHECK 3.5). The
PC's facts in the catalog answer the one loss the record measured after a compaction.

**Rests on.** teaching: cmu15445-f26-notes-04-bufferpool, sections 2, 4 (LRU, CLOCK, LFU, sequential flooding, LRU-K and
its ghost cache, MySQL's approximation, localisation, priority hints, ARC, dirty pages, background writing), 6
(pre-fetching, bypass, several pools), 7; teaching: ostep-vm-beyondphys-policy, 22.2, 22.5, 22.6, 22.9, 22.10, 22.11,
22.12; teaching: cmu15445-f26-notes-03-storage1, section 10; teaching: cmu15445-f26-notes-06-storage3, sections 3 and 5;
teaching: cmu15445-f26-notes-05-storage2, section 4; record: `docs/program/SPLIT-RULE-2026-11.md` (1.5, 1.8, 2.2);
record: `docs/program/SUMMARY-CHECK-2026-11.md` (result in short, 3.1, 3.5); record:
`docs/program/AFTER-COMPACTION-2026-11.md` (3.2, 3.5, 3.7); platform: cc context-window; cc hooks; cc troubleshooting;
api context-editing; D10; D1; D2; count first: a successor's re-reads of items on its ghost list in its first calls,
and how often a carried item is never read.

**Refuted if.** Successors re-read evicted items so often that R exceeds what the line saves (the ghost-list misses
against D2's R); a brief carried by plan and frequency drops open loops more often than the platform's summary with its
kept tail (the reader's check of the 300 K trial, SPLIT-RULE 6.4); or the PC's facts in the catalog leave the
after-compaction mistakes where they were (the AFTER-COMPACTION count rerun on later transcripts).

### D3. Part 3: split

*Session B's block, kept. Session C added point 9: the same test runs first when work is handed out, and which of kit
v2's sessions split.*

**Depends on.** D1 (keys are kit v2's places in the code map's order; a range is a run of adjacent places; the parent
is the dispatcher's ledger; an entry carries range, owner, epoch, state, pointers, fill and open load); D2 (the line
W* = F + sqrt(2Rg) per model and kind, the band around it in which the hand-over is done, g, R, the open load m;
thrashing); D5 (what a successor starts with; write-back before a window is let go; thrashing cured by splitting the
range); D10 (a window never shrinks; a fork starts as full as its parent; a program can start sessions headless).
Kit v2: a chain stays in one hand; claims carry a lease and a generation; the loader prepares starts ahead.

**Alternatives.**
When: (w1) at the line, when the window reaches W* (SPLIT-RULE 1.3); (w2) on predicted overflow: when the window now
plus the growth its open load still needs, W + g·m, passes the line while part of the range is unstarted (a B+ tree
splits on the insert that overflows a node; TinyKV's split checker looks at a region's size on every tick and cuts it
before it is too big); (w3) by load: a range woken or refused much more than its siblings (the slides: split "based on
size or load"); (w4) never split, only roll over to one successor.
How the work is divided: (d1) by key range at a separator at the median of the open load, into fresh sessions
(SPLIT-RULE 1.4); (d2) the half-split of the B-link tree: the old session keeps the places it has started and those
before a separator; the unstarted places after it go to one new sibling (t1 report, "split in the B-link form for
unstarted keys"); (d3) into k parts packed at a margin, as a bulk load; (d4) by tokens of the window; (d5) by dealing
items out (hash); (d6) by function (one builds, one reviews); (d7) by fork.
How the parent learns: (p1) the old session holds its range while the parent updates (latch coupling); (p2) B-link:
the new node and the link first, the parent's entry after; (p3) the session starts its own successors and becomes
their parent.
Work in flight: (f1) stopped at the line; (f2) drained: finished or parked (SPLIT-RULE 1.8); (f3) moved with its
partial work to the new sibling.

**Ruled out.** (w1) as the only trigger: when the line is reached the old window holds the whole stretch and cannot be
halved (SPLIT-RULE 1.10 point 1), so every child is a fresh start and the understanding of started work is lost; it
stays as the hard trigger. (w4) as the rule: the successor fills at the same rate, a chain (SPLIT-RULE 1.4); it stays
for work that cannot be cut. (d4), (d5), (d6): SPLIT-RULE 1.4 (a window is a log of interleaved scopes; dealing out
destroys locality; two owners per item). (d7): the child starts above the line (D10). (p1): it holds nodes across a
slow step of minutes and model calls (SPLIT-RULE 1.10 point 8; t1 report: lock coupling "not proposed"; notes 10: basic
crabbing takes the root's write latch for every change). (p3): the tree deepens at every split (SPLIT-RULE 1.8 step 5),
and the desktop app refuses a start on a turn nobody typed (D10 point 4). (f1): the act in progress is redone at a full
start. (f3): the partial work's understanding is in the old window, which the receiver cannot read, so it is redone
anyway, and a held claim that moves needs a fence on a running act.

**Choice.**
1. *Three triggers*, read by a program at every step boundary (D8):
   (a) *the early half-split*: when the projected end window W + g·m passes the line and the range holds unstarted
   places, the range is cut so that the old session keeps what it has started plus the unstarted places that still
   fit, W + Q·g·m_keep ≤ W* (Q the margin of D4 point 6), and the rest goes to the adjacent sibling with room (D4
   point 3) or, failing that, to one new sibling if the remainder test (point 4) passes. The old session goes on with
   its context and, if the cut was right, ends before its line with no hand-over at all.
   (b) *the line*: at W* the session is due (D2's band). It takes no new place, drains (point 6), and its remaining
   work is placed in D4's order: close if nothing is left; a small remainder to a sibling with room; one successor
   shared with a sibling also due; else a roll-over (one fresh successor) when the rest is one chain or one range that
   cannot be cut, or a split into k fresh successors when it divides, k the number of sessions that holds the remaining
   load packed at D4's margin, two at least.
   (c) *by load*: a range whose session is woken or refused much more than its siblings (D7 point 6) is cut at the
   median of its events, not of its load.
2. *The separator.* Start from the median of the open load in key order (work still to do, never tokens already in the
   window: SPLIT-RULE 1.4 step 3) and move it to the nearest boundary that (i) cuts no chain (kit v2: a chain stays in
   one hand), (ii) leaves no claimed place on the far side, (iii) has the fewest registered reads across it (kit v2
   section 6). The separator is a place id kept in the ledger as a guide post; no work need sit on it (notes 08: inner
   keys are guide posts; suffix truncation keeps the shortest key that routes). If no boundary passes (i) and (ii),
   there is no split: the work rolls over. Cross-cutting state (joins, rules, rulings) goes to neither side; it stays
   in the record with its one writer, the planner (SPLIT-RULE 1.4 step 4; kit v2 part 4).
3. *What each side starts with.* A new session starts with D5's start and nothing else: the fixed start (the
   catalog); the brief the program makes from the ledger (its range and separators; the owner's words that bind it, by
   pointer; the decisions that bind it, by id; its open places, each with its next step; what it must not touch);
   pointers chosen by the plan and by frequency, for its own range only (localisation); the pointer to its ghost list.
   Where kit v2's loader holds a loaded prefix for the range's site, the new session is a copy of that prefix with the
   brief appended, so its reading is paid ahead (kit v2 D93). It does not inherit the old session's conversation, tool
   output, file bodies read, finished places, the other side's range, or any summary (SPLIT-RULE 1.5). The old session
   in a half-split inherits nothing new: at its next step boundary the hook appends one line to it, its new last key
   and who owns the places after it (the B-link high key and right link, D7 point 2).
4. *The remainder test: whether a new sibling pays.* Giving away m_u calls of unstarted work saves the old session the
   re-reading of its own history on those calls and the joint growth, m_u·(W − W₀) + g·m_keep·m_u, with W₀ the new
   session's start; it costs R_new, the new session's start and orientation less what the loader paid ahead. A new
   sibling is started when the saving exceeds R_new. Otherwise the remainder stays where it fits, or goes to a sibling
   with room or to the next wave (D4; t1 report: "a small remainder to an unstarted sibling or the next wave").
5. *How the parent learns.* The parent is the ledger, written by one program (D7 point 1). The split is one commit (D6
   point 6): the old entry narrowed to [first key, separator) with its epoch raised; the new entry [separator, last
   key) in state "starting", with its own epoch and a pointer to its brief; the moved places re-pointed (none is
   claimed). The new session is started after the commit, checks its brief against the record and writes "taken"
   (SPLIT-RULE 1.8 step 6); until then its range's events wait for it in the ledger. Routing is by the ledger from the
   commit on, so the new session works before any session that holds a view of the tree (a planner, the old session)
   has learned of the split: the B-link property, where the slow party is the sessions' windows, not the index. An act
   of the old session on a moved place is refused by the guards with the new owner named (TinyKV's ErrKeyNotInRegion
   and ErrEpochNotMatch).
6. *Work in flight.* A claimed place is pinned: it never moves in a split. At the line the due session stops intake,
   lets running helpers and commands finish or parks them, has its partial work kept in the site's copy with its last
   check result and entry, and is let go clean (SPLIT-RULE 1.8; kit v2 section 9; D5 point 3). Parked places return to
   the ready set with their account (kit v2 rule 14). Work that cannot be parked is finished past W*, up to the band's
   top; there the session is stopped and its places return with their accounts.
7. *Thrashing.* A range handed over again and again with few places landed per stretch has a working set larger than
   the room between F and W*; it is split (admission control, D5 point 7). A single place whose working set alone is
   too large goes back to its planner to be cut (kit v2 rule 4), and its large reads go to helpers (the bypass of D5).
8. *Inner sessions and the root.* A planner splits as kit v2 already says (a box too large for one write gets its own
   planner) and rolls over at a level boundary from its kept product (kit v2 section 9). The owner's conversation has
   no range to divide; it only rolls over (D8 point 5).
9. *Added by session C: admission first, and who splits.* The test of point 1(a) runs first when work is handed out:
   the dispatcher gives a place to a long session only if W + Q·g·m stays under that session's line with the place
   counted, which is the course's "safe" node, one that an insert cannot split (notes 10, section 5). So a range is
   not over-filled to begin with, and the early half-split is the same test failing later, when realised growth has
   outrun the estimate. In kit v2 the split acts on lane 1's session (the gate's second look widens the job) and on
   a planner (a box too large for one write). A chain rolls over. A short worker neither splits nor rolls over.

**Why.** A B+ tree splits a full node on the insert that overflows it (notes 08, insertion); a window cannot be halved
after the fact, so the split that keeps most is the one made before the old window holds anything of what moves: the
unstarted places, as the B-link half-split moves the right half to a new node while the left keeps its place (notes
08: sibling pointers allow "efficient splits"; t1 report). That costs one start for the unstarted work, where a split
at the line costs two starts and loses the understanding of started work. Distributed range stores cut on size by a
periodic check and hand the split key to a control plane (the slides: dynamic splitting, control plane; TinyKV part B),
and their split changes only metadata (Deep Dive, data sharding), as here it changes only ledger entries: the work's
files stay where they are. The epoch raised at a split and checked on every act is TinyKV's RegionEpoch, whose
version rises at every split and fences stale owners. The median of open load, file-disjoint sides and cross-cutting
state outside both are SPLIT-RULE 1.4's; the separator as a guide post with the fewest cross reads follows notes 08
(guide posts, suffix truncation) and kit v2's registered reads, the one measure of locality the harness keeps. Packing
successors at a margin follows bulk loading, which leaves room in each leaf for later inserts (notes 08 4.6); here the
later inserts are kit v2's found places.

**Rests on.** teaching: cmu15445-f26-notes-08-indexes1, section 2 (properties, sibling pointers, insertion), 4.5
(suffix truncation), 4.6 (bulk insert); cmu15445-f26-notes-10-indexconcurrency, section 5 (latch crabbing, optimistic
crabbing); cmu15445-f26-slides-23-distributed, "Partitioning and placement" (dynamic splitting by size or load,
control plane); tinykv-course-project3, part B (split check on a tick, split key, RegionEpoch's version,
ErrKeyNotInRegion and ErrEpochNotMatch, one region keeps the metadata); deepdive-tikv-data-sharding (range
partitioning; a split changes metadata only); record: `docs/program/SPLIT-RULE-2026-11.md` (1.3, 1.4, 1.5, 1.8, 1.10);
record: `docs/program/evidence/round3-2026-11-18/t1-report.md` (the rows on the B-link split of unstarted keys, the
small remainder and the one script step; the operation map); record: `harness-kit-v2/ARCHITECTURE.md` (section 4 part
6; section 6; section 7 rules 7, 13, 14; section 9); D1, D2, D5, D10. count first: g and expected calls per open place,
per model and kind (transcripts and the ledger's rates); R_new with and without a loaded prefix; registered reads across
candidate separators; places landed per stretch (thrashing). assumption: a range's open load can be estimated from its
places and per-kind rates well enough to project the end window (kit v2 computes sizes from rates measured on the job;
none is measured yet).

**Refuted if.** (1) New siblings re-read so much of the old range's shared context that R_new exceeds what the
half-split saves (the remainder test's two sides, counted on the pilot); (2) work does not go in key order, so
unstarted places lie scattered and no separator cuts off a block of them (the moved set is then a list of ids, t1
report C86 in part, and the locality D1 rests on is not there); (3) projected end windows miss by more than the band on
most sessions (then only the line trigger is usable, and the early split is dropped); (4) most splits are wrong
splits: the two sides read across the separator or message each other above the share D4 point 5 uses.

### D4. Part 4: merge and redistribution

*Session B's block, kept. Session C added points 8 and 9.*

**Depends on.** D2 (a window never falls, so a merge test reads open load; A's merge tests (i), half the room, and
(ii), it pays; merging two near-fresh sessions sheds nothing; a merge pays when both windows hold much finished
history: two hand-overs into one successor); D3 (the line, the half-split, the remainder test); D1 (entries, open
load); D5 (the start; pruning happens at a hand-over); D10 (a window shrinks only by being replaced).

**Alternatives.**
(m1) his rule as said on 2 Dec: two sessions below about 100 K merge, a test on the window;
(m2) the B+ tree's rule on underflow: below half full, borrow from a sibling, else merge (notes 08, deletion);
(m3) never merge a partly full node; one that empties closes (PostgreSQL: t1 report, C96; "no merge" in its proposal);
(m4) merge at hand-over: two siblings due at about the same time get one fresh successor (A's D2 point 4);
(m5) redistribution: a session with more than it can finish hands unstarted places at its separator to an adjacent
sibling with room, before any new session is started (B* redistribution on overflow, t1 report; SPLIT-RULE 1.7 names
it borrowing and leaves it out);
(m6) merge in place, mid-stream: the sibling with the lower fill absorbs the other's remaining places and the other
closes (SPLIT-RULE 1.7 condition 3);
(m7) leave under-full sessions and rebuild periodically: at a wave or level boundary, re-pack the remaining work of a
planner's ranges into fresh sessions (notes 08 3.2 and 4.6);
(m8) merge a wrong split: two siblings that keep reading across their separator or messaging each other (SPLIT-RULE
1.7).
For the gap: (g1) half the room (A's D2); (g2) a margin from how far real loads stray from their estimates; (g3)
TinyKV's balance rule: move only when the difference exceeds twice the moved size.

**Ruled out.** (m1) as a test on running windows: two windows under 100 K belong to two sessions that have just started;
merging them sheds nothing and adds the joint growth g·m_A·m_B (D2 point 4). His number survives as the size of a
merged successor's start (point 7). (m2) eager, as the rule: eager merging thrashes, constant splits and merges under
mixed work (notes 08 3.2), and an under-full session costs nothing per call (a small window is cheap: SPLIT-RULE 1.10
point 4); its only costs are a slot and a start already paid. (m6) as a general act: every later call of the absorber
re-reads the absorbed places' context, and the closing session's understanding is lost; it pays only where the closing
window is much larger than the absorber's, which is the due session of point 2, so it survives there only.

**Choice.**
1. *Merging happens at hand-over, never on fill.* PostgreSQL's choice holds here, and more strongly: no running session
   is merged for being under-full, and one whose open load reaches zero closes and frees its slot (t1 report). The
   course's reasons for putting merges off are thrashing and the cost of the change (notes 08 3.2: eager merging
   thrashes; batched merging; "some DBMSs leave underfilled nodes in place and periodically rebuild the tree"); and a
   page's under-fill wastes space, where a session's costs nothing per call.
2. *The order at a due session* (D3 point 1b), cheapest first, as a B-tree tries to borrow before it merges (notes 08,
   deletion):
   (a) nothing left: close.
   (b) redistribute: a small remainder at an edge of the range goes to the adjacent sibling with room (its projected
   end window with the moved places stays under its line at the margin of point 6) when that costs less than a fresh
   successor: m_r·(W_s − W₀) + g·m_s·m_r + O_r < R_new, with m_r the moved work in calls, W_s and m_s the sibling's
   window and its own work left, O_r the sibling's reading for the moved places, R_new a fresh start for them. The
   separator moves in one ledger commit (D6 point 6); the sibling learns at its next step boundary (D7 point 2).
   (c) merge at hand-over: if an adjacent sibling is due as well, or will be within this one's drain, and the two
   remainders together fit in half the room of one fresh session (A's test (i)), the two get one successor with both
   briefs, provided A's test (ii) holds and so does the time test, min(m_A, m_B)·t_call < t_start: one session does in
   series what two would do side by side, so a merge costs time unless the smaller remainder takes less than a start.
   (d) otherwise D3: a roll-over or a split.
3. *Redistribution on predicted overflow.* Before D3's early half-split starts a new session, the unstarted places past
   the separator go to the adjacent sibling with room if (b)'s inequality holds for them (B* redistribution on
   overflow; t1 report: a small remainder "to an unstarted sibling with room"). A new session is started only when no
   sibling has room or the move costs more than a start.
4. *A periodic rebuild instead of eager merges.* At a level boundary (kit v2: where a planner hands over or re-cuts its
   boxes) or a wave boundary, the dispatcher may re-pack the remaining work under one planner: ranges in key order,
   packed into fresh sessions at the margin of point 6, as a bulk load (notes 08 4.6). Only the sessions for which it
   pays are re-packed: those whose shed history times calls left, Σ m_i·(W_i − W₀), exceeds the starts it costs. This is
   the course's batched merging and periodic rebuild (notes 08 3.2).
5. *A wrong split is merged.* Two siblings whose registered reads across the separator, or messages to each other,
   cost more in tokens than a merge would (each cross read or message counted) are one range: their messages are
   routed to each other directly at once, and at the next hand-over of either they get one successor by (c) without its
   size test (SPLIT-RULE 1.7, "a wrong split").
6. *The gap, computed.* Every act that packs work into a session (a split's children, a merge's successor, a
   redistribution's receiver) packs it to a margin: the session's projected end window, with its estimated load scaled
   by Q, the q_{1−p} quantile of realised over estimated load per kind (t1 report: f = 1/q_{1−p}(R)), stays under its
   line. p, the accepted chance that a packed session overflows, is set where the expected cost of an overflow (one more
   hand-over: R and its quality loss, D2 point 2) equals that of the slack (a start spread over less work); assumption:
   this is the critical-ratio rule of stocking under uncertain demand, from outside the material read. Load never moves
   back: it moves only from a session that is closing or overloaded to one that, after the move, is projected to end
   below the donor (TinyKV's rule: the difference must exceed twice the moved size, so the target stays smaller than the
   source). With A's half-room rule for a merged successor, a merge cannot cause a split straight after, nor a split a
   merge.
7. *His 100 K checked.* A merged successor starts at W₀ = F plus both briefs; F is 60 to 90 K on this PC (D10 point 5),
   so W₀ is about 70 to 100 K. His "two sessions below 100 K merge" is the size of a merged start, reached when two
   pruned successors become one. A merge does not lower the tokens a call reads; it saves one start, a slot, the double
   orientation of adjacent ranges and the messages between them.
8. *Added by session C: when slots bind.* Kit v2's width is the platform's count of sessions at once. When ready
   places wait for a slot, a session with a small remainder gives it to a neighbour by point 2(b) and closes, if the
   waiting saved exceeds the delay of doing that remainder in series (count first: ready places waiting per slot).
9. *Added: the gap is a pair of marks.* A hand-over starts above W* and ends near the start F, far below it, as a
   page daemon starts below a low mark and frees up to a high one (OSTEP 21.6). A window therefore cannot go back
   and forth; only load can, and point 6 stops that.

**Why.** A B+ tree merges and redistributes to keep nodes at least half full, so that space is not wasted and the tree
stays shallow (notes 08: properties, deletion). In sessions the cost runs the other way: a small window is cheap and a
start is dear (SPLIT-RULE 1.10 point 4; D2), so a merge saves only starts and slots, and only at the moment a start is
due anyway, the hand-over. That is why PostgreSQL's policy fits better than the textbook rule, and why the course's
alternative to eager merging, leaving under-full nodes and rebuilding in batches, is the form taken. Redistribution
before a split and before a merge is the B-tree's order, and here it is the cheapest act, since the receiver is running
already and pays only its reading of the moved places. Distributed stores merge small sibling ranges by changing
metadata only (Deep Dive: multi-raft, data sharding), as the ledger does here; their guard against moving back and
forth is TinyKV's twice-the-size rule, which a closing donor makes stronger. A merge serialises work that would run side
by side, a cost a page merge does not have; hence the time test.

**Rests on.** teaching: cmu15445-f26-notes-08-indexes1, section 2 (properties; deletion: borrow, then merge), 3.2
(merge threshold: thrashing, batched merging, periodic rebuild), 4.6 (bulk insert, room left in leaves);
deepdive-tikv-multi-raft (merge of small sibling regions); deepdive-tikv-data-sharding (split and merge change
metadata only); tinykv-course-project3, part C (balance: move only when the difference exceeds twice the region's
size); record: `docs/program/SPLIT-RULE-2026-11.md` (1.7, 1.10 point 4); record:
`docs/program/evidence/round3-2026-11-18/t1-report.md` (rows on merge, rebalance and the small remainder; f =
1/q_{1−p}(R); C96, C98, C99 as quoted there); D1, D2, D3, D5, D10. Not in the material: the protocol of a range merge in
a distributed store (how both ranges are frozen and joined); here it is one ledger commit by the only writer (D6, D7).
assumption: the critical ratio for p (point 6). count first: t_call and t_start per model (seconds, from transcripts);
the spread of realised over estimated load per kind (the ledger's planned against landed places, on the pilot); cross
reads and messages between siblings per place; how often two siblings fall due within one drain.

**Refuted if.** Merged successors split again soon after (the margin is wrong); redistributed places cost the receiver
more re-reading and orientation than a fresh successor would have (point 2b's two sides, counted); or a periodic
rebuild re-packs sessions whose new starts cost more than the history they shed. For his idea as a whole: if, counted
on the pilot, merges at hand-over are rare (siblings seldom fall due together, remainders are seldom small), merging is
a small part of the design and the gain lies in the line and the split.

### D6. Part 6: the log, checkpoints and recovery

*Written by session C (Fable, 2026-12-02) from course notes 22 and 23, kit v2's sections 6, 8 and 9, and session B's
working notes, each checked against the material.*

**Depends on.** D1 (the record as disk, the window as volatile memory, the parent a program); D5 (a window is let go
only clean); D3, D4 (the structure changes to be made atomic); D10 (a window can be lost at any moment: crash, sleep,
usage limit, stop; a transcript can be resumed; hooks act at step boundaries). Kit v2: the ledger of observed facts,
claims with lease and generation, the four guards, a worker that stops (its section 9).

**Alternatives.**
What the log is: (l1) the session's own notes file, written by the session (today's state files); (l2) the ledger,
written by programs from observed acts, with the transcripts and the code's version history beside it; (l3) the
transcript alone.
When what a session learned reaches the ledger: (f1) at the end, in a hand-over note; (f2) forced at every place boundary, as a
fixed-form entry; (f3) continuously, every thought.
What a checkpoint is: (c1) a session's hand-over note; (c2) nothing per session: the entries are current to the last
place boundary and a brief is generated from them; a fuzzy snapshot of the ledger for the tree; (c3) a blocking
checkpoint: pause every session and write all state.
Recovery of a dead session: (r1) resume its transcript; (r2) a successor from the work; (r3) both, by a rule.
Making a structure change atomic: (a1) steps in sequence with "taken" marks (SPLIT-RULE 1.8); (a2) shadow entries and
one commit.

**Ruled out.** (l1) and (f1): a note left to the end may not get written, and information is lost at a hand-over that
is left to it (kit v2 13.2, B3); it is also written from a full window as its last act. (l3): the transcript records
what a window held, not what is true of the work; nothing can be routed or fenced from it. (f3): every write is a call
that re-reads the window; the entry per place is the grain at which a successor can take over. (c1): it exists only
if the session lived to write it, and a path used only in an emergency fails in one (kit v2 section 9). (c3): a
session cannot be paused inside a call, and a pause longer than the cache's life makes every waiting window be written
again in full (D10 point 6). (r1) alone: a session past its line, looping, or stopped by the platform's safety check
must not be resumed (kit v2 B11). (r2) alone: it pays a start where the dead window was sound and had room. (a1):
nothing makes "read not taken, write taken" one step, and the old session can still write after the hand-over
(SPLIT-RULE 1.10 point 11).

**Choice.**
1. *Three logs, one authority.* The ledger is the log of the work and of the tree: every claim, lease, check result,
   entry, landing and structure change is a numbered record, written by the dispatcher's program from what it
   observed. The transcript is the log of one window. The code's own history (the kit's line and each site's copy) is
   the log of the code. Only the ledger says who owns what.
2. *Write-ahead, in three rules.* A structure change (split, redistribution, merge, roll-over) is committed in the
   ledger before any session is started, told or stopped for it. A finding or decision counts when its entry is in the
   ledger: what is only in a window is uncommitted. A change to code counts when it has landed on the kit's line
   through the guards. The hook lets a session take its next place only after the entry of the last one is written.
3. *Force and steal, as they fall here.* A model's reasoning cannot be made again by replaying a log (a rerun
   differs), so what a session learned is forced to the record at each place boundary; redo by repeating history is
   used for program acts only. The platform can take a window at any moment, so unfinished work must already be
   outside it: the partial change stays in the site's copy with its last check result and the entry so far, and a
   successor builds on it or discards it (kit v2 section 9). That is the course's steal with force. A database rarely
   takes that pair because it pays for both; here an entry is a few hundred tokens once per place, and windows are
   lost whether the design allows it or not. Undo is cheap: a place's base snapshot is kept, so discarding partial
   work needs no before-image in the log.
4. *Sequence numbers.* Every ledger record has a number. A range's entry keeps the number of its last change. The
   hook keeps, per session, the last number that session has been told, and at a step boundary appends what changed
   after it and concerns the session: its range's borders and owner, a join it has read, an escaping change it
   registered a read on (kit v2 section 6).
5. *Checkpoints.* For a session: none of its own. Its entries are current to its last finished place, and its brief
   is generated by program from the ledger at any moment, so the ordinary start and the recovery start are one path.
   For the tree: a fuzzy checkpoint, written while sessions run: the active sessions with their state and last
   number, the places holding unlanded partial work with the number that first dirtied each, and a master record
   that points at the latest snapshot. Ledger records older than the snapshot needs are archived, never deleted.
6. *A session that dies, is stopped or reaches a limit.* Its lease runs out by the clock; nothing waits for it to
   report (kit v2 B6). Its claimed place returns to the ready set with its account, the generation is raised, and a
   late result from the old generation is refused, so nothing is done twice. Lost: at most the reasoning of the one
   place in flight since its last entry. Then one of two starts. *Resume* (the transcript is the redo log of the
   window, and the platform replays it) when the dead window was below its line, its remaining load still fits (D3's
   test) and it did not stop through a fault of its own. *From the work* when it was past its line, stalled, looping
   or stopped by the safety check; and when it stood still for longer than the cache's life with a window above the
   band's lower edge, since a resume then writes the whole window fresh where a start from the work writes only a
   start. At a usage limit nothing is started that cannot finish its place first; places in flight are parked with
   their accounts.
7. *The keeper itself.* It is a program whose state is the ledger. On restart: analysis from the master record
   forward (which sessions were active, which structure changes were open); redo of program acts, each skipped when
   the entry already carries its number; undo of structure changes that had not committed, each undo written as a
   record of its own so that a second failure does not repeat it. Sessions it had started are adopted while their
   lease is valid and fenced otherwise.
8. *A structure change is atomic.* The new entries and the program-made briefs are written first, in state
   "starting", beside the old ones. One commit record switches routing to them and raises the epochs. Before it
   nothing has changed, and a failure discards the shadow entries; after it the old owner is fenced. The change is a
   short step of the one writing program, never held across a model call.
9. *Other uses of the log.* The owner's page reads the ledger as a stream of changes, so it shows observed facts and
   leaves an unknown as unknown. Several records are flushed together.

**Why.** The course's reason for a write-ahead log is that volatile memory is fast and is lost at a crash, so what
must survive is on stable storage before it counts (notes 22, sections 1 and 6). A window is that volatile memory,
with two differences that fix the form. It can be lost at any call, without warning, which rules out anything that
depends on a last act. And its content cannot be recomputed from a log, because the model is not deterministic, which
rules out the usual economy of not forcing data at commit: what is not written is gone. So the rule is the simple
one, force at every commit, and the commit is the place boundary, kit v2's own unit. Shadow paging gives the atomic
change: updates go to a shadow copy and one switch of the root makes them current, with undo by dropping the shadow
and no redo (notes 22, section 4); its costs in a database (copying, scattered writes, one writer) do not arise for a
handful of ledger rows written by one program. ARIES gives the keeper's restart (analysis, redo, undo with
compensation records, fuzzy checkpoints: notes 23, sections 2 to 5); it holds here for program acts, which can be
repeated exactly. The fence by generation is kit v2's, and it is the same number as D1's epoch.

**Rests on.** teaching: cmu15445-f26-notes-22-logging, sections 1 to 8 (undo and redo, steal and force, shadow paging,
write-ahead logging, group commit, change data capture, logging schemes, checkpoints); teaching:
cmu15445-f26-notes-23-recovery, sections 2 to 5 (sequence numbers, commit and abort with compensation records, the two
tables, fuzzy checkpoints, the three phases); record: `harness-kit-v2/ARCHITECTURE.md` (sections 6, 8, 9; 13.2 B3,
B6, B11, B16); record: `docs/program/SPLIT-RULE-2026-11.md` (1.8, 1.10 points 8 and 11); D1, D3, D4, D5, D10;
assumption: a program can resume a headless session with its window as it was (read in the headless and sessions
pages, not exercised); assumption: entries in a fixed form hold enough for a successor (kit v2 names the same
assumption); count first: places closed without an entry; a successor's rework on a place taken over half done, with
the entry and without; the share of dead sessions that were below their line; tokens written fresh by a resume after
a long stop.

**Refuted if.** Successors started from the generated brief and the entries redo or miss more than successors given a
note the old session wrote at its end (the end note then returns as a supplement, and the bound of one dirty place
does not hold); entries are missing or wrong so often that the hook's rule only moves the loss; or resumed sessions
go wrong more often than fresh successors on the same places (recovery is then always from the work).

### D7. Part 7: concurrency

*Written by session C (Fable, 2026-12-02) from course notes 10, 08 and 24, TinyKV part B, the t1 report and session
B's working notes.*

**Depends on.** D1 (the parent is a program; sessions hold copies of the record); D3, D4 (only unstarted places
move); D6 (one commit per structure change; sequence numbers; the epoch). Kit v2: claims with lease and generation
kept by a program; registered reads; a running session is not steered by message (13.2 B4).

**Alternatives.** (c1) latch coupling: hold the parent while the child changes, release it when the child is safe;
(c2) optimistic coupling: assume no structure change and retry under write latches when wrong; (c3) the B-link form:
change the node, link the new one, post to the parent afterwards, readers follow the link; (c4) one global lock:
pause all sessions during a change; (c5) one writer, readers on snapshots; (c6) several writers of the tree with
versioned compare-and-swap; (c7) no coordinator: sessions agree among themselves. For a receiving session's wakes:
(w1) a wake per message; (w2) a buffer, flushed in batches.

**Ruled out.** (c1): the latch would be held across a model call of minutes (SPLIT-RULE 1.10 point 8; t1 report,
"not proposed"), and the basic form takes the root's write latch for every change (notes 10 section 5). (c4): as
D6's blocking checkpoint. (c6): needed only when several parties write the tree; here one program does. (c7): the
course's decentralised form needs synchronised clocks and cannot see its deadlocks (notes 24 section 6); agents that
kept locks among themselves ran twenty at the pace of two or three (kit v2 B18). (w1): each wake re-reads the whole
window whatever the message's size (t1 report, "fewer parent wakes"). The Bw-tree's help-along, where a passing
thread finishes another's half-done split: a passing session would spend a call on seconds of file work (t1 report).

**Choice.**
1. *One writer.* The dispatcher's program is the only writer of ranges, owners and epochs. No latch protocol among
   sessions exists, because no session writes the tree. A structure change holds the ledger for one program step.
2. *Sessions are readers on snapshots and are never blocked.* A window is a copy of parts of the record as they were
   when read. A session whose range was narrowed goes on with its claimed place; at its next step boundary the hook
   appends its new last key and the owner of what lies beyond (the high key and right link of the B-link tree). An
   act on a place it no longer owns is refused by the guards with the owner named.
3. *Locks are claims, and nobody waits.* A claim on a place, with lease and generation, is held for the place's
   duration and kept by the program. A session that needs something another holds does not wait: it registers the
   read and goes on, and is told, stopped or brought up to date when an escaping change lands (kit v2 rule 15). With
   no waiting there is no deadlock. An abandoned attempt is undone by discarding its proposal.
4. *Only unclaimed places move.* So a split, a redistribution or a merge never has to fence a running act. The fence
   by epoch is needed only when an owner is replaced after it died or stalled (D6 point 6).
5. *No messages between sessions.* What one session must learn from another reaches it through the record, at its
   step boundary. A message to a running session waits for its turn to end, and interrupting it costs its work (kit
   v2 B4).
6. *Wakes are batched.* A session that receives (a planner: findings that touch a join, a lens's findings; the
   person's conversation: results) has a buffer in the ledger. A planner is woken when an item is urgent (work is
   being built on the join it concerns) or when leaving the buffer waiting costs more than one wake, which is a full
   re-read of the planner's window. Items for the same key are merged and the latest kept. The person's conversation
   is not woken at all: it gets a page.
7. *One change per range at a time,* in commit order. Changes to different ranges do not interact.
8. *A long reader holds its snapshot.* The site copy a long session reads from is kept until it ends and removed by
   the vacuum afterwards (D8).

**Why.** A database latches because many threads write one structure within the same microseconds (notes 10 sections
1 and 5). Here the writers of the structure can be reduced to one program, the course's centralised coordinator
(notes 24 section 6); its known weakness, that it becomes the bottleneck, does not bind when a change takes one
program step and comes once in some tens of model calls per session. What is left of concurrency control is the
readers: sessions that hold an older view. For them the B-link idea is exact: a reader that reaches a node after its
split is neither blocked nor failed, it is sent on by the link (notes 08 section 2; t1 report), and a range store
does the same with an epoch checked on every request (TinyKV part B). No-wait is the course's rule where latches
cannot be ordered: give up and retry instead of waiting (notes 10 section 5); registered reads make the retry rare,
because a reader is told only when what it read has escaped. The buffer in front of a planner is the write-optimised
tree, where changes wait in the inner node and go down in batches (notes 08 section 4.2); the refuter's narrowing in
the t1 report sets its trigger: batching saves only the fixed part of a wake, and a held-back correction lets work go
on stale.

**Rests on.** teaching: cmu15445-f26-notes-10-indexconcurrency, sections 1, 2 and 5 (locks and latches, crabbing,
optimistic crabbing, no-wait, the write-set); teaching: cmu15445-f26-notes-24-distributed1, sections 2, 4 and 6
(shared disk, logical partitioning, the centralised coordinator); teaching: cmu15445-f26-notes-08-indexes1, sections
2 and 4.2; teaching: tinykv-course-project3, part B (the epoch checked on every request, the errors that name the
owner); record: `docs/program/evidence/round3-2026-11-18/t1-report.md` (the rows on the split's second step, fewer
parent wakes, copy-on-write records with one writer; the list "not proposed"); record:
`harness-kit-v2/ARCHITECTURE.md` (section 6; rules 13 and 15; 13.2 B4, B18); record:
`docs/program/SPLIT-RULE-2026-11.md` (1.10 points 8 and 11); D1, D3, D4, D6; assumption: a planner's cost of delay
can be read from the places being built on a join; count first: acts refused by the guards after a structure change;
calls a session spent on stale state before its notice; for planners, wakes saved and stale work caused by the
buffer.

**Refuted if.** Notices at step boundaries come too late: sessions spend more calls on stale ranges or joins than a
wake per change would have cost; the buffer in front of planners causes more stale work than the wakes it saves; or
structure changes queue behind one another (not expected: the writer's load is changes an hour times seconds each).

### D8. Part 8: automation

*Written by session C (Fable, 2026-12-02) from TinyKV parts B and C, the Deep Dive pages, OSTEP chapter 21, course
notes 04 and 05, the platform's hooks and headless pages, and session B's working notes.*

**Depends on.** D2 (the line and the band); D3, D4 (the acts); D5 (the start); D6 (entries, numbers, recovery); D7
(one writer); D10 (what hooks and headless sessions can do; idle compaction; blocking a compaction).

**Alternatives.** Who watches: (a1) each session watches itself (the fill gauge of SPLIT-RULE 6.3); (a2) a model
session as the watcher; (a3) a hook in each session only; (a4) an outside program only; (a5) both programs: a hook at
each step boundary and a keeper on a tick. Who starts successors: (s1) the due session; (s2) the owner; (s3) the
keeper, headless. Background work: (b1) none; (b2) the database's set, each in its session form.

**Ruled out.** (a1): told in writing to write as they read, five of five sessions still went past their line, and a
session's own estimate of its window ran low by about half (kit v2 B1, B2); in this design step session C's own
estimates ran 7 to 15 % under the transcript's figure. (a2): it is the orchestrator again, a window that grows with
all it watches. (a3): a hook runs only when its session makes a call; it cannot see a dead session or start a
successor. (a4): it cannot stop a call before it is sent or tell a session anything. (s1): the tree deepens at every
split, and a session started by a session could not start sessions (kit v2 B5). (s2): a step on him at every
hand-over (SPLIT-RULE 1.6); a root waited at 318 K for his typed turn (journal r57-0171). (b1): the record then grows
without bound, and a pruned start stops being small.

**Choice.**
1. *The hook,* in every managed session, at each step boundary (after a batch of tool calls, and before a tool
   call). It reads the fill from the transcript's last usage line, and the session's entry and last-told number from
   the ledger. It appends what changed since that number (D6 point 4). It warns some calls before the line. At the
   line it refuses a new place. Past the band's top it refuses everything but the entry of the place in flight, and
   it stops the loop once the keeper has the successor ready. It costs a program run and, when it speaks, some tens
   of tokens.
2. *The keeper,* part of kit v2's dispatcher, on a tick whose interval grows while there is nothing to do. It reads
   every managed session's fill and the ledger, projects each end window W + Q·g·m, and takes the first act that
   applies: close; redistribute; one successor for two due siblings; roll-over; split; at a level or wave boundary,
   re-pack (D3, D4). It commits the change (D6 point 8), makes the brief from the ledger, and starts the successor
   headless with the hooks on, or as a copy of a loaded prefix. It ends a session whose lease ran out. Every step
   record the hook writes is that session's heartbeat.
3. *Signals,* all read by programs: the fill; g per kind, measured on the job and at first taken from memory's
   figures; the open load, from places and calls per place; the lease clock; check results; ledger numbers. Nothing
   is asked of a model.
4. *Cost per act.* A structure change costs program time. A start costs R, or one cached call where a loaded prefix
   stands ready. A notice costs its own tokens. Watching costs no model call.
5. *The person's conversation.* It has no range and routes nothing. The keeper prepares its successor's start while
   it is idle (his words that still bind, by pointer; open threads; decisions by id) and marks it due on his page;
   he moves in one step. The keeper cannot move him.
6. *No compaction by the platform.* For managed sessions idle compaction is switched off, and the PreCompact hook
   blocks an automatic compaction while the keeper's heartbeat is fresh, logging a rule failure; the session is
   handed over instead. If the keeper is gone the compaction runs, steered by the carry list (D5).
7. *Background work,* by programs. (i) The checkpointer (D6 point 5). (ii) The vacuum: finished entries closed,
   slots freed, loaded prefixes nobody needs left to lapse, site copies no reader holds removed, old ledger segments
   archived. (iii) Compaction of what is stored: the account of a place or an area is a pile of entries, one per visit;
   a program merges them by field into one current note, the latest value winning, as a log-structured store keeps
   the latest change per key; leveled, because every start reads the account while an entry is written once. (iv) The
   loader: when fewer than a low mark of starts stand ready for the ranges nearing their line, it prepares starts up
   to a high mark, so that R is paid off the path. (v) Statistics: g, calls per place, R, misses on the ghost list,
   realised over estimated load, per kind, kept in memory for the next job.

**Why.** Index maintenance in a database is automatic because programs watch sizes and act on thresholds: a split
checker on a tick hands a split key to a control plane, regions report by heartbeat, and the scheduler's interval
grows when it finds nothing to do (TinyKV parts B and C; the slides' control plane; Deep Dive, one loop over all
groups). The two programs here are that pair, each placed where it can act: only a hook can stop a call or speak to
a session; only an outside process can see a dead one and start another. Models are kept out of the loop because the
record shows they do not hold themselves to a line and misjudge their own fill. The background set follows the
course: a page daemon that works between a low and a high mark and groups its work (OSTEP 21.6); background writing,
so that eviction is the fast path (notes 04 section 4); and compaction, which keeps reads short in a store whose
writes only append (notes 05 section 2). That last one is what his words ask for: context stored outside the window
helps only if what is stored stays short, or the next start is as large as the window it replaced.

**Rests on.** teaching: tinykv-course-project3, parts B and C (the split check on a tick, heartbeats, the scheduler's
interval); teaching: deepdive-tikv-multi-raft (one loop over all groups); teaching: cmu15445-f26-slides-23-distributed,
"Partitioning and placement" (control plane); teaching: ostep-vm-beyondphys, 21.6 (watermarks, the background daemon,
grouping); teaching: cmu15445-f26-notes-04-bufferpool, section 4 (background writing); teaching:
cmu15445-f26-notes-05-storage2, section 2 (compaction, leveled for read-heavy use); record:
`harness-kit-v2/ARCHITECTURE.md` (section 4 part 3; sections 6, 9; 13.2 B1, B2, B5, B6, B8); record:
`docs/program/SPLIT-RULE-2026-11.md` (1.6, 6.3); journal r57-0171, t8-0107; D2, D3, D4, D5, D6, D7, D10; assumption:
the keeper can start, copy and end headless sessions at the rate needed (kit v2 section 12: not exercised);
assumption: his conversation can be moved in one step (a new session he opens, or a clear after which a session-start
hook loads the prepared start: read for the compact case, not exercised for this one); count first: the hook's
reading against the app's figure; sessions that grow without tool calls; projected against realised end windows;
ready starts used against prepared.

**Refuted if.** Sessions pass the line in ways the hook cannot see (talk without tool calls) often enough to matter;
projected end windows miss by more than the band for most sessions; the keeper cannot start sessions at the rate
needed; or program-made briefs leave successors short, so that R rises instead of falling.

### D9. Part 9: the plug into kit v2 and the rest of the harness

*Written by session C (Fable, 2026-12-02) from kit v2's `ARCHITECTURE.md` and `README.md`, `KIT-ARCH-CURRENT.md` and
session B's working notes.*

**Depends on.** All earlier blocks. Kit v2 as compiled: eleven parts, three lanes, the ledger, eighteen rules, a
worker that stops; none of it built.

**Alternatives.** (p1) a separate tool beside the kit, with its own state and watcher; (p2) a part of kit v2: the
window side of its dispatcher, ledger, loader and hooks; (p3) kit v1's window ceiling kept as it is: a line and a
forced hand-over, with no merge, no pruning and no tree.

**Ruled out.** (p1): two records of who owns what, two fences, two watchers; his words ask for one harness, and kit
v2's own rule is one mechanism for lease and generation, not two (its section 6). (p3): it is today's crude split; it
stops a window growing and does nothing about what the successor starts with, which is where the cost lies (D2 point
7).

**Choice.**
1. *What it is in kit v2.* The rules by which the dispatcher keeps long sessions in range, the fields the ledger
   needs for that, and the hook. The tree's inner nodes are ledger entries; its epoch is kit v2's generation; its
   hand-over is kit v2's ordinary start from the work.
2. *Its clients.* Lane 1's session; a chain worker; planners; a specialist or merger that runs long; the person's
   conversation. A short worker is held to the line by the hook and needs nothing else: it ends before the line by
   design.
3. *Part by part.* Map and memory (1): give the key order (box, area, place) and keep the window figures per kind.
   Gate (2): its second look is how a lane 1 job that outgrows one window is widened (D3 point 9). Loader (3):
   prepares successors' starts ahead; a successor is a copy of a loaded prefix with its brief appended; its clock is
   the cache's life. Planners (4): leaves with a buffer in front (D7 point 6); they roll over at a level boundary
   from their kept product, and a box too large is their split. Ledger and dispatcher (5): hold the range entries,
   the four acts, the tick and the table of lines per kind. Workers (6): the chain's computed length is W* for its
   kind (D2 point 7). Sorter, landing line, whole-check runners, lenses, hand-back (7 to 11): unchanged; a lens is a
   fresh window by definition.
4. *What kit v2 must add.* Range entries for a session that owns several places, with fill, projected end, last
   number and the states starting and due. The four acts as dispatcher rules beside its rules 10, 11, 13 and 14. The
   step-boundary hook (kit v1's window ceiling is the part to start from). Window figures per kind in memory. A rule
   that keeps an area's account short (D8 point 7 iii): kit v2 keeps the account and says nothing of its growth. Idle
   compaction off and the blocking PreCompact hook for the sessions it runs. The person's conversation as a managed
   session.
5. *What it assumes of kit v2,* none of it built: a ledger outside the sessions with one writer; a dispatcher that
   can start, copy and end sessions; registered reads; a loader whose prefix makes a start cheap.
6. *How the two fit.* Kit v2 lowers R: a start becomes a switch. By D2 the best stretch then shrinks toward one
   place, which is kit v2's worker. Where a start stays dear (a chain, a job of judgment, a codebase with no check,
   a planner), the stretch is long and the window needs keeping: those are this design's clients. If kit v2's first
   test fails and a loaded prefix is no cheaper than a cold start, kit v2 falls back to long-lived writers on runs
   of nearby places (its section 10), and every writer becomes a client: the tree matters most exactly where kit
   v2's own bet is lost.

**Why.** His words: it "has to be plugged into the whole harness", "not an independent tool". Kit v2 already holds
what a tree of sessions needs: a key space made by a program (the map), a metadata tier with one writer, epochs,
leases, and a start from the work as the ordinary path. What it lacks is the window as a managed quantity: it bounds
a worker by what it is given and ends it by program, computes "the length of a chain" from rates without saying how,
and leaves the planner's and the person's windows to a line. This design supplies that quantity and its rules, and
adds nothing kit v2 would have to run twice.

**Rests on.** record: `harness-kit-v2/ARCHITECTURE.md` (sections 1, 4, 5, 6, 7, 9, 10, 12, 16); record:
`research-tree/build/KIT-ARCH-CURRENT.md` (sections 4, 6); journal r58-0063; D1 to D8, D10; assumption: every part of
kit v2 named here works as its document says (none is built or exercised); count first, on kit v2's own test steps:
the share of a job's calls made by sessions that pass half their line (if small, the tree's part is small).

**Refuted if.** Range entries cannot be added without breaking kit v2's place-level rules; or on real jobs nearly all
calls are made by short workers and the long sessions never near their line (the tree is then a small part of kit v2:
the planner's and the conversation's roll-over, and the formula for a chain).

### D11. Part 11: every other mechanism, considered and placed

*Written by session C (Fable, 2026-12-02) from all the teaching material, the t1 report and session B's working
notes. One row per mechanism; a row points to the block that decides it.*

**Depends on.** D1 to D10. His second message of 2 December: the source is the whole of database B-tree engineering,
"a lot of optimizations, a lot of algorithms".

**Alternatives.** (t1) carry over split and merge only; (t2) carry each mechanism over by name wherever a likeness
can be found; (t3) one row per mechanism: what it does in a database, its form for sessions, and whether its reason
holds here.

**Ruled out.** (t1): his words. (t2): likeness without the reason is how single mechanisms were borrowed to repair
the research tree (journal r58-0603), and SPLIT-RULE 1.10 lists where likeness stops.

**Choice.** The table. "yes": the mechanism's reason holds for sessions and it is placed. "in part": the form carries
with a changed reason, or waits on a count. "no": its reason is absent here.

| mechanism, as the material gives it | form for sessions | fits | decided in, or why not |
|---|---|---|---|
| **Storage and pages (notes 03, 05, 06)** | | | |
| volatile memory above non-volatile disk | the window above the record | yes | D1 |
| sequential access beats random access | what is needed is read in one call, side by side | yes | D5 point 8 |
| page, page id, page directory | item, pointer, the ledger's index and the map | yes | D1 |
| fixed-size pages | none: items vary and leave no slot to reuse | no | D1, break 2 |
| slotted page, tuple header | the entry's fixed form: fields a program can check | yes | D6 point 2 |
| overflow page; short value inline, long one as prefix and pointer | the same, by a computed rule | yes | D5 points 4 and 9 |
| external value storage, outside the guarantees | large artefacts by pointer only | in part | D5 |
| a null stored as its own mark | an unknown stays unknown in the ledger and on his page | yes | D6 point 9 |
| update in place | none: a running window is append-only | no | D10 point 1 |
| log-structured storage: sorted runs, compaction (universal, leveled), tombstones | entries appended per visit, merged by program into one note per place and area, leveled | yes | D8 point 7 |
| summary table and key filter per run | a note's header; a filter over a closed session's reads, to know "never read there" | in part | count first; D5 point 5 |
| index-organised storage | the account is kept on the place itself | yes | kit v2, state on the work |
| system catalog | the fixed start, cut per kind of session | yes | D1; D5 point 12 |
| kinds of workload (short writes; long analysis) | a line per kind of session | yes | D2 |
| row, column and hybrid layouts | a brief holds all fields of its own places; a lens reads one angle across places | in part | kit v2 part 10 |
| lossless compression, late materialisation | a pointer is expanded only when used | yes | D5 point 4 |
| dictionary and delta encoding; run-length, bit-packing, bitmap | ids for repeated facts; a note as what changed; the rest are byte tricks | in part | D5 point 4 |
| general-purpose block compression | a model's summary of everything: lossy | no | D5, (r6) |
| change log beside a compressed page | new entries beside the merged note until the next merge | yes | D8 point 7 |
| a delta store feeding an analytical copy | his page, fed from the ledger's changes | in part | D6 point 9 |
| **Buffer pool and replacement (notes 04; OSTEP 21 to 23)** | | | |
| buffer pool, frame, page table, dirty flag, pin | window, manifest, unwritten findings, place in flight | yes | D1 |
| write-back cache | changed: entries are written through at the place boundary | in part | D6 point 3 |
| "why not the operating system" | eviction is not left to the platform's compaction | yes | D1, break 5; D8 point 6 |
| the optimal policy (furthest future use) | the plan's next steps choose what a start carries | yes | D5 point 2 |
| FIFO, random | none: they ignore importance | no | D5 |
| LRU, CLOCK, the use bit | recency alone carries the last one-off reads | no, as the rule | D5, (r1) (r2) |
| LFU | ignores time | no, alone | D5, (r3) |
| LRU-K, two lists (2Q), ARC with ghost lists | items read at least twice; the ghost list | yes | D5 point 2 |
| the stack property | the carry list is ranked and cut at a budget | yes | D5 point 10 |
| scan resistance; buffer pool bypass | a large one-off read goes to a helper | yes | D5 point 6 |
| localisation per query; priority hints | each side of a split gets its own range's items; the plan marks what matters | yes | D5 point 2 |
| clean pages evicted first; a dirty page written before eviction | a window is let go only clean | yes | D5 point 3; D6 point 2 |
| background writing; page daemon between two marks; grouping | forced entries; ready starts between two marks; one batched read | yes | D8 point 7; D4 point 9 |
| pre-fetching; demand paging | plan-named items loaded ahead; the rest by pointer when touched | yes | D5 points 2 and 5 |
| multiple buffer pools | a start per kind of session | yes | D5 point 12 |
| scan sharing | one loaded prefix read once and copied by every worker of the area | yes | kit v2 part 3 |
| I/O scheduling by priority | the dispatcher's order of ready work; slots per kind of command | yes | kit v2 rules 10 and 11 |
| swap space, present bit, the fault handled in software | the record; a miss is a re-read; programs service the structure | yes | D5 point 5; D8 |
| a blocked process leaves the processor to others | a session takes other ready work while a command runs | yes | kit v2 lane 1 |
| thrashing, admission control, the out-of-memory killer | less work per window; the hard stop past the band as last resort | yes | D5 point 7; D3 point 7; D8 point 1 |
| resident-set limit with global second-chance lists | a line per session; a closed session's warm window as second chance | in part | assumption; D5 point 11 |
| copy-on-write | a worker is a copy of a loaded prefix; a fork reads its parent's cache | yes | D10 point 11; kit v2 |
| large pages | a wider range for a kind whose start is dear | yes | D2 point 7 |
| **B+ tree (notes 08, 09)** | | | |
| balance: every leaf at one depth | holds by construction: sessions are leaves, inner nodes are entries | yes | D1 |
| nodes at least half full | not wanted: a small window is cheap | no | D4 |
| split on overflow, middle key copied up | unstarted work split off on projected overflow; the separator in the ledger | yes | D3 |
| borrow from a sibling, then merge | redistribute, then one successor for two | yes | D4 point 2 |
| sibling pointers (B-link) | the appended line: the new last key and the owner beyond | yes | D3 point 5; D7 point 2 |
| composite key, prefix search | key = box, area, place; a range is a prefix | yes | D1 point 8 |
| clustered index; fetching in page order | work in map order; reads grouped by file | yes | D1; D5 point 8 |
| node size by storage medium | the best range by the price of a start | yes | D2 point 7 |
| merge threshold relaxed; batched merges; periodic rebuild | no merge on fill; re-pack at a level or wave boundary | yes | D4 points 1 and 4 |
| variable-length keys by pointer or key map | entries hold pointers | yes | D1 |
| search inside a node (linear, binary, interpolation) | none: a model reads its whole window | no | nothing to search |
| pointer swizzling | an item in use held inline in place of its pointer | in part | D5 point 9 |
| write-optimised tree: buffers in inner nodes | the buffer in front of a planner | yes | D7 point 6 |
| prefix compression; deduplication | a range's common path once; a repeated fact as an id | yes | D5 point 4 |
| suffix truncation | a separator is the shortest key that routes: a border id | yes | D3 point 2 |
| bulk load, fill factor | ranges packed to a margin when work is handed out | yes | D3 point 9; D4 point 6 |
| skip list | none: no pages and no balance to keep; its lazy delete is the vacuum | no | D8 point 7 |
| trie, radix tree | the key's levels; a level with one child is removed | in part | SPLIT-RULE 1.7 |
| inverted index | search of transcripts and the record for exact text; the map's users of a name | yes | D5 point 5 |
| vector index | none now: it needs a trained part | no | kit v2, no trained part |
| partial index | only sessions that can reach the line are managed | yes | D1 |
| include columns | an entry carries fill and open load, so the keeper need not open a transcript | yes | D1 |
| **Index concurrency (notes 10)** | | | |
| latch kinds and their implementations | a detail of the one writing program | no | D7 point 1 |
| latch granularity (table, page, slot) | claims at the grain of a place; a range is a reservation | yes | D7 point 3 |
| latch crabbing | not used | no | D7, (c1) |
| the safe node (one an insert cannot split) | the admission test when work is handed out | yes | D3 point 9 |
| optimistic crabbing | nothing is reserved ahead; the keeper acts when a projection fails | yes | D7 |
| no-wait; the private write-set | register the read and go on; discard the proposal | yes | D7 point 3 |
| **Logging and recovery (notes 22, 23)** | | | |
| steal and force | forced entries; partial work kept outside the window | yes | D6 point 3 |
| shadow paging | the atomic structure change; the user's code changed in one step | yes | D6 point 8; kit v2 gate 3 |
| journal of before-images | base snapshots; the earlier state kept at the hand-back | yes | kit v2 section 8 |
| write-ahead log; group commit; change data capture | the three rules; several records per flush; his page | yes | D6 points 2 and 9 |
| physical, logical and physiological records | code as differences; structure acts as operations; entries per place | yes | D6 point 1 |
| sequence numbers; the two tables; fuzzy checkpoint; master record | the same, on the ledger | yes | D6 points 4 and 5 |
| blocking checkpoint | none: a call cannot be paused, and a long pause rewrites every window | no | D6, (c3) |
| ARIES: analysis, redo, undo with compensation records | for program acts; a window's redo is the platform's resume | in part | D6 points 6 and 7 |
| **Distributed stores (notes 24, the slides, TinyKV, Deep Dive)** | | | |
| shared disk; logical partitioning | all sessions on one record; responsibility without storage | yes | D1 point 7 |
| shared nothing; physical partitioning | none: it would move data at every split | no | D1 point 7 |
| push the query to the data, or pull the data | work goes to the session that already holds its context, else a start is paid | yes | D4 point 2; kit v2 rule 10 |
| range partitioning | ranges of places in map order | yes | D1 |
| hash, consistent and rendezvous hashing | none: they destroy locality and matter only when data must move | no | D3, (d5) |
| dynamic split by size or load; merge of small neighbours; metadata only | the same | yes | D3; D4 |
| control plane, scheduler, heartbeats, a growing interval | the keeper | yes | D8 point 2 |
| an epoch raised at each change and checked on each request; stale reports refused | generation and the guards | yes | D3 point 5; D6 point 6 |
| balance rule: move only if the difference exceeds twice the size | load never moves back | yes | D4 point 6 |
| leader transfer: stop new proposals, help the target catch up | stop intake; prepare the successor's start | yes | D3 point 6; D8 point 7 |
| a snapshot sent to a new peer | a fresh session gets the brief and the loaded prefix, not the history | yes | D3 point 3 |
| one membership change at a time | one structure change per range at a time | yes | D7 point 7 |
| replication, replicas, K-safety | a loaded prefix as a warm spare; second attempts are kit v2's own | in part | kit v2 section 9 |
| centralised coordinator | the one writer | yes | D7 point 1 |
| decentralised coordination; multi-primary; federation | none | no | D7, (c7) |
| **From the t1 report (engines as quoted there)** | | | |
| a small known job: two levels, bulk-loaded, nothing structural while work runs | a small job is lane 1 with one session; the tree does nothing | yes | D9 |
| fill from the spread of realised over estimated load | the margin Q | yes | D4 point 6 |
| PostgreSQL: partly full pages are not merged | no merge on fill | yes | D4 point 1 |
| more epochs or an inner level; depth by fan-out | changed: with a program parent no window bounds the fan-out; depth is kit v2's planning levels | in part | D1; D9 |
| one bounded summary per child, rewritten (leveling) | one current note per place and area | yes | D8 point 7 |
| copy-on-write records, one writer, readers on snapshots, long readers pin versions | the same | yes | D7 points 1, 2 and 8 |
| delta chains with consolidation (Bw-tree) | entries and their merge | yes | D8 point 7 |
| help-along (a passing thread finishes a split) | none | no | D7 |
| a hot node: duplicates dropped; restarts bounded, then escalated | merged buffer items; kit v2's computed passes, then a specialist | yes | D7 point 6; kit v2 rule 9 |
| a unit that outgrows its window: split or hand over (left open there, t1-0111) | both, by rule: unstarted work is split off ahead, started work rolls over | yes, as a hypothesis | D3 |

**Why.** Most rows carry over because their reason is the same trade: a small, fast, volatile place over a large,
slow, durable one, with programs deciding what is where. The rows that do not carry over fail on one of three facts.
A running window cannot be edited in place, so everything that updates or evicts in place becomes "at the start of
the next session". A model reads its whole window at every call, so space is paid per call (full nodes are not
wanted) and nothing inside a node needs searching. And the tree's writer can be one program, so the latch protocols
are not needed. Each "in part" row names what changed.

**Rests on.** teaching: every folder of the material table in `research-tree/build/CONTEXT-TREE-STATE.md` (course
notes 03 to 06, 08 to 10, 22 to 24, the distributed slides at "Partitioning and placement", TinyKV project 3, the two
Deep Dive pages, OSTEP chapters 21 and 22 in full and 23 at its passages on segmented FIFO, clustering, copy-on-write
and 2Q); record: `docs/program/evidence/round3-2026-11-18/t1-report.md`; record: `docs/program/SPLIT-RULE-2026-11.md`
(1.10); record: `harness-kit-v2/ARCHITECTURE.md`; D1 to D10; assumption: each "in part" row; count first: the filter
over closed sessions' reads; questions put to a closed session.

**Refuted if.** A mechanism marked "no" proves to have a session form with a measured gain (it is then placed); or a
row marked "yes" fails where its block is tested (each row stands or falls with the block it names).

## 5. Consistency across the decisions

Checked by session C across all eleven blocks. Each line names what was compared.

1. **One fence.** D1's epoch, kit v2's generation and D6's fence are one number, raised at every change of owner and
   checked by kit v2's guards. No block has a second one.
2. **One way to start.** A split's new session, a roll-over, a merged successor, a start after a session died, and a
   short worker all start from the work: the fixed start, a prefix or one batched read, and a brief made from the
   ledger (D5, D6 point 5, D9). No block has a start that exists only for recovery.
3. **One line.** W* is defined in D2, tested as W + Q·g·m in D3, read as room in D4, held by the hook and projected
   by the keeper in D8, all from the same F, R and g.
4. **A window never falls.** From D10 point 1: D2's merge test reads load, not fill; D4 merges only at a hand-over;
   D5 prunes only at a start. After C's correction no block evicts anything in place.
5. **No block trusts a session's account of itself, or a last act.** A's text asked the due session where to cut its
   range and checked for unwritten findings at the hand-over; B's separator is computed, and kit v2 records that
   sessions pass their line when told not to and misjudge their own fill. Settled for the computed cut and for
   entries forced at each place boundary (D1, D5 point 3, D6 point 2, D8).
6. **Nothing goes back and forth.** A window cannot (it restarts far below its line: D4 point 9). Load cannot (it
   never moves back: D4 point 6). A merged successor starts at most half full (D2 point 4), so a merge cannot cause a
   split.
7. **Compaction.** D2 point 5, D8 point 6 and D10 points 7 and 8 agree: off or blocked while the keeper lives; the
   carry list of D5 steers it only when the keeper is gone.
8. **The merge tests.** A's two (the joint load fits in half the room; it pays in tokens), B's third (time: the
   smaller remainder takes less than a start) and C's fourth (a slot is wanted) are all kept in D4; none overrides
   another.
9. **States of an entry.** A's five and B's "starting" make six (D1).
10. **His words against the design.**
    "split and merge based on if context window increases the 40 percent threshold (threshold may depend a lot on
    which model)": the line is computed per model and kind. For the one kind measured, Opus coordinators, the count
    line is 247 to 273K (measured, journal r57-0171). The meter's line for the same figures is about 430K for a
    session that never waits and about 275K for one whose cache lapses once in twenty calls (computed in D2 point 8:
    estimates). His 400K lies near the meter's best line for a session that never waits, and above the count's.
    "if it is below a certain point where 2 sessions are below 100K, we can merge them ... otherwise why would 2
    sessions after having a large context window go down to 100K": a window goes down only by being replaced with a
    pruned start (D10, D5); two such starts made into one are about 70 to 100K (D4 point 7). His number is the size of
    a merged start. What the merge saves is a start and a slot, not tokens per call.
    "we might not ever have to use compact": D8 point 6.
    "automated just like the B plus tree system is automated in databases": D8.
    "we're not going to blindly get into the B plus tree itself": D1 point 7, D11.
    "it has to be plugged into the whole harness": D9.
    "there's a lot of optimizations, a lot of algorithms": D11, one row each.
11. **Not the research tree.** No key is a research question. The t1 report is used for mechanisms as quoted from
    database texts, not as the design. Its open point (split or hand over when a unit outgrows its window, t1-0111)
    is answered inside this design by a rule (D3), as a hypothesis.
12. **Left open on purpose.** Whether fill lowers quality (W_q: nothing on file shows it), and how many sessions
    under kit v2 run long enough to need the tree (D9's count). Neither is assumed either way by any block.

## 6. Part 12: what the pilot must test, and what refutes the design

Nothing below has run. The trial of 14 November (SPLIT-RULE part 6) was fixed for the rule of that day; this says what
of it still holds.

**Still holds.**
- Two arms on the same kind of work: the tree's hand-over against an earlier compaction at the same token count (6.1,
  6.2).
- The unit is one hand-over as the next window receives it. In the compaction arm that is the summary together with
  its kept tail and the git status (6.4).
- The main measure is a reader's check, on a prompt frozen beforehand, of every statement of the latest state (right,
  wrong, overtaken in the kept tail, cannot tell) and of every open loop (carried, dropped) (6.4). The scripted check
  of pointers stays a floor only (6.3).
- The baseline over recorded summaries comes first: dropped open loops have never been counted (6.7). It needs agent
  runs and his word.
- The measured figures that take the place of the replay's guesses: a new session's first call, its extra reading by
  call 20, the calls from the first crossing to the hand-over taking effect (6.5).
- Rule failures are counted: a compaction that fired, a session past the band's top, a range left without an owner
  (6.3).
- The after-compaction count rides along as counts, never as the test: it would need 177 hand-overs an arm
  (AFTER-COMPACTION 3.7).

**No longer holds.**
- The line as 300K, a share of the window: the line is computed per kind (D2).
- The root as an inner session whose successor he opens (1.6): the parent is a program (D1).
- Briefs written by the due session at the line (1.8, step 4): entries at place boundaries and a brief made by a
  program (D6).
- Two fresh leaves at the line as the main act: the split of unstarted work ahead comes first (D3).
- The arms' settings: idle compaction has to be named in both (as shipped in the compaction arm, off in the tree's:
  D10 point 8).
- Test N3's bar of 162 calls a leaf: unlike units, as that file itself found (3.4).

**The steps, inner first.** Each is judged before the next is paid for. They ride on kit v2's own test steps, since
the tree is part of it.
- *Step 0: counts from the transcripts on this PC, no model calls.* F, g and R per model and kind; the cache-read
  share of first calls; the drain; lapses per waiting session; mistakes per 100 calls by band of fill inside stretches
  of the same age (W_q); the share of reads that cross a range (D1). And, with agent runs on his word, the baseline of
  dropped open loops.
- *Step 1: one hand-over, both ways, on the same work.* A successor started from entries and a program-made brief
  against a successor after a compaction at the same fill. Read: the reader's check; calls and tokens to the first
  state-changing call (R); re-reads of items on the ghost list; mistakes in the first 30 calls.
- *Step 2: the early split, on one job with two long sessions.* Projected against realised end windows; R of the new
  session; reads and notices across the separator; rework.
- *Step 3: the whole keeper on real jobs,* paired with stock as shipped and with an earlier compaction at the same
  line, each job at least twice per arm, on repositories that are not his as well: tokens per accepted unit of work
  with fresh, cache-written and cache-read apart; time; compactions fired; rule failures; faults found afterwards.

**Order of the measures.** Hand-over fidelity first: his first aim is hallucinations, and it is the one thing the
replay could not see. Then tokens, counted and on the meter. Then time. Then quality after the hand-back.

**What refutes the design.**
- *Fidelity.* The share of the tree's hand-overs with a wrong statement or a dropped loop is not below the compaction
  arm's, scored on what the next window receives. The tree then has no case on hallucinations; its case is tokens
  alone.
- *Tokens.* With measured F, g and R, tokens per accepted unit are not below the earlier-compaction arm's, counted
  and on the meter. Together with the line above, the tree adds nothing to "compact earlier" and gives way to it.
- *The start.* Program-made briefs leave successors re-reading so much that R is no lower than the hand-written
  hand-overs on file (2.33 M for a coordinator). W* then stays where it is today, and the design shrinks to the line.
- *The quality line.* Mistakes do not rise with fill up to the compaction trigger, and the meter shows no gain. The
  line's case is then counted tokens only.
- *Rule failures* in more than one hand-over in ten (the threshold of 6.4, a guess, kept as fixed there).
- *The plug.* On kit v2's real jobs long sessions rarely near their line (D9).

**Sizes, from the files.** Ten hand-overs an arm show a halving only if at least 80 % of the baseline's summaries
have an event, or events run at 2.4 a summary or more (6.7). Otherwise the size that the baseline prints is needed.

## 7. What is established, what is assumed, what has to be counted first

| standing | what |
|---|---|
| established, with its source in the block | the platform facts of D10, as read in its pages (none exercised by us except a hook refusing a call); the hand-over point of Opus coordinators, 247 to 273K (measured); a fresh start of 60 to 90K (measured); the counts of the summary check and of the after-compaction check; the replay's exposure counts |
| assumption, each named in its block | kit v2's parts work as its document says; a headless session can be resumed, copied and asked as the pages say; entries in a fixed form are enough for a successor; a range's load can be estimated well enough to project an end window; the rule that sets the packing margin; his conversation can be moved in one step |
| count first, each with how it is counted | F, g and R per model and kind; W_q; the drain; lapses; the share of reads that cross a range; misses on the ghost list; realised over estimated load; reads across separators; dropped open loops; the share of calls made by sessions past half their line |

Computed in this document and nowhere measured: the meter's lines (about 430K and about 275K), the stretch of about
14 calls for a start of 0.2 M, and "about a fifth more on the meter". They are arithmetic on recorded figures and one
assumed start. They are not forecasts.

## 8. Limits

- Sessions of one model family wrote all of it, and C corrected A and B from the same material. Nobody else has
  checked it. The real runs are the check.
- Nothing was measured in this step.
- Kit v2 is not built; the design is written against its document, and changes with it.
- The platform's pages were read in copies saved on 2 December 2026, most of them at passages. The platform changes.
- A's and B's blocks stand as they wrote them, except where the line under a heading says what C changed.
