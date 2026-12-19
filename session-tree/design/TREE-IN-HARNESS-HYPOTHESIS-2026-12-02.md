# The research tree inside the harness: a hypothesis (2026-12-02)

Status: hypothesis. Nothing here is built, run or measured. Written by design session 3 (Opus, kind analyse) from the
tree's record, kit v2 and teaching material it read itself; the brief and log are `research-tree/build/TREE-DESIGN-STATE.md`,
the working notes `TREE-IN-HARNESS-2026-12-02.notes.md` beside this file.

Not reached by a graph of thoughts: the owner did not ask for one for this step; each decision below is reasoned from
the record and the teaching material, with its alternatives, and the graph of decisions says which rests on which.

The owner's words (2026-12-02, in full in the state file) outrank this file: the "B+ tree" is his name for the tree,
not its specification; take the form that fits our use; the tree is not an independent tool, it plugs into the whole
harness (kit v2 and the other parts), none of which is built, so what it needs from them is stated as assumed.

## The answer first

- **Where it sits.** The tree becomes a fourth lane of kit v2, the research lane, chosen by the kit's own gate for a job
  that is wide, judged rather than checked by a program, and that splits into sub-questions answerable apart (D1). It is
  for quality and fewer hallucinations, not speed.
- **Who runs it.** Not a model session: kit v2's ledger and dispatcher, a program. Sessions are started only for
  judgment: the planners that write the question list and shared definitions before research, one short worker per
  sub-question, checkers, a fresh synthesis at each level, an adjudicator for a conflict (D2). This removes the
  coordinator's window, the recorded sink, and every wake fault of the build, if a program can start a session.
- **What of the "B+ tree".** Only what governs what must fit in one window: two capacities per node, a fill factor
  computed from the job, loading in key order, unstarted keys moved by the program, no key ever dropped. Not height,
  balance, search or merges (D3). The shape is a plain two-level hierarchy of ownership with reads by pointer.
- **How it works.** Keys are written and frozen before research and handed out one per worker (D4); work that outgrows a
  window is split if unstarted and continued from committed cards if started, which ends the record's split-or-hand-over
  conflict (D5); one record serves kit and tree (D6); a program gate, fed by a script witness and by checkers that can
  only lower a claim and whose detection is measured, decides what is trusted (D7); results come up as fresh syntheses
  that cite cards, conflicts adjudicated from sources or shown (D8); one dispatcher admits every lane's work (D9).
- **Next.** First measure whether a program can start and stop a session; then, once the kit's inner loops exist, run the
  lane against one session at the same cap on paired questions, with seeded faults (D10). From the 24 November set-up
  the parent-independent scripts, the roles and the run-root rule hold; the coordinator, its watcher and drains, and the
  593 M plan do not.

## Teaching material and how rule 8 is read

Rule 8 (r58-0061: teaching material counts only when its scope is equal to or greater than the task's) is read per
decision: the material a decision rests on must be at least as wide as that decision's question. The owner's reason is
that narrower material is not useful; no single text covers a tree of model sessions inside a coding harness, and a
whole-task reading would either leave every decision without material or let a text on one mechanism stand for all.

Read here, in full: Wooldridge, An Introduction to MultiAgent Systems (2nd ed.), chapter 8, "Working Together", the
author's lecture slides (49 slides; source, size and scope in the state file; extraction in the notes, section 5.3;
cited as "IMAS 8, slide n"). Its subject, how agents that one owner designs solve together a problem none solves alone,
is wider than D1, D2, D4, D8 and the coordination part of D9. It is silent on checking results against sources, on
token windows and on moving a session's context: D5, D6, D7 and D9 rest on the designs the record borrowed whole from
named sources (protocol v2 section 1: MapReduce and OTP supervision, Clark-Wilson, the Cochrane Handbook, IEEE 1012)
and on the learning files. No new material was read for those in this step.

## The graph of decisions

- D1, which jobs go to the tree: rests on no other decision.
- D2, the parent: on D1. D3, the shape: on D2. D4, the split and hand-out: on D2 and D3.
- D5, work that outgrows a window: on D2 and D4. D6, the record: on D2 and D5.
- D7, trust: on D6. D8, synthesis: on D3 and D7. D9, starts and windows: on D2 and D5.
- D10, the pilot: on all of them.

Two decisions carry the rest. D1: the lane exists only if it beats one session at the same cap. D2: the parent is a
program only if a program can start a session. D10 tests these two first.

### D1. Which jobs go to the tree

**Depends on.** Nothing; it places the tree in kit v2's gate.

**Alternatives.** (a) The tree as built: its own tool, run root, scripts and coordinator, started by hand for research.
Strong: built and tested by script. Weak: the owner ruled it out on 2 December ("not an independent tool"); it
duplicates the kit's ledger, starts and gates. (b) Kit v2's lane 1, one long session, for every job whose worth is
judgment. Strong: no split, nothing lost between parts. Weak: a wide job fills the window on reading alone (kit v2
B1); one reader doing a field's 155 calls would cost 33.2 M and pass compaction, five readers 13.9 M (COMPLEXITY
section 4). (c) A fourth lane of kit v2, the research lane, chosen by the kit's own gate for a job that is wide, whose
worth is judgment, and that decomposes. (d) No lane: the tree's checks lent to every lane, its structure dropped.

**Ruled out.** (a) by the owner's ruling. (b) for wide jobs, by B1 and the measured reading cost; it stays the lane for
narrow judgment jobs. (d) alone: the checks work on cards tied to stored sources, which a split research job produces
in number; (d) survives as a by-product (D7: a lens's detection rate measured by seeded faults).

**Choice.** (c). The gate sends a job to the research lane when all three hold: (1) its worth is judgment, no program
tells right from wrong in full (else lanes 2 or 3); (2) it is wide, the reading estimated from its question list is
above one session's quality line (else lane 1); (3) it decomposes into sub-questions, each answerable from sources on
its own once the shared definitions are fixed, whose answers join back into the question (else lane 1, or a chain held
by one worker, D5). The lane is for quality and fewer hallucinations (r57-0047), not speed.

**Why.** The deck names two reasons to bring in other agents: the goal cannot be reached "in isolation", or the agent
"would prefer not to ... because of solution quality, deadline" (IMAS 8, slide 17). Here the first is the window (B1)
and the second is quality: a fresh window per sub-question, a check outside the writer, every claim tied to a stored
source. Kit v2 has lanes for wide work a program can check and for judgment that fits one window; the cell "wide and
judgment" is empty, and research sits in it. The third test is the mechanism behind the record's new risk 4 (teams
gain on decomposable work, lose on sequential work; its figures came through fetch summaries and are not rested on): a
sequential chain gains no parallel reading and pays every hand-over. Decomposable means the split is lossless: the
parts' answers must give back the question (D 4.3, D 4.8), and a dependency between two sub-questions is checkable
only where both meet (D 4.9).

**Rests on.** record: harness-kit-v2/ARCHITECTURE.md (lanes, gate, B1); record: research-tree/ATTACK-AND-COST-RECORD.md
(new risk 4); record: research-tree/build/COMPLEXITY.md (section 4); record: docs/program/hypotheses/TREE-IN-HARNESS-2026-12-02.notes.md
(section 5.3); D 4.3, D 4.8, D 4.9; assumption: the gate can estimate a research job's reading from its question list
before it runs (nothing measured).

**Refuted if.** On paired research questions at the same token cap, the lane does not answer more questions with a
confirmed card within its conditions than one session does (protocol v2's comparison 1, McNemar per question), or does
so only at a cost the seven measures do not repay; or the "wide" test sends the lane jobs that one session finishes
under its line with the same result.

### D2. Who runs the tree: the parent

**Depends on.** D1 (the tree is a lane of the kit, so it can use the kit's programs).

**Alternatives.** (a) Protocol v2 as built: a coordinator that is a model session, woken by a watcher script and an
alarm, handing over by a drain at 133.2 K, each successor opened by the owner. Strong: built; 965 tests pass; the
protocol model holds for the idealised design. Weak: every model fix M1-M6 and every open defect sits in waking a
model parent (alarm, watcher, end of turn, the start fence, the drain); the coordinator's window is the recorded sink
(t1 rank 1; one ran to 404 K, kit v2 B9); 17-38 successors on typed turns by the plan's count, 5-10 like for like;
coordination is 27 % of the pilot's tokens. (b) COMPLEXITY's path e2: a Fable coordinator session with one Opus helper
per field. Strong: the owner acts once; no mid-run hand-over; only what the app is known to do. Weak: still a model
parent, polling (13.0-18.7 M a field against 9.6-13.5 M); helpers share their caller's process and settings, so role
guards weaken; no helper orchestrator has run a real field. (c) Kit v2's ledger and dispatcher, a program outside every
session, hold the tree's structure, leases, admission and restarts; model sessions only where judgment is needed: the
planner that writes the question list and shared definitions before research, a worker per key, checkers, the
synthesis at each level, an adjudication. (d) The contract net: the parent announces a key, workers bid, it awards.

**Ruled out.** (a): its fault class comes from the parent being a session that must be woken, and the record already
split that coordinator into a deterministic script and a judgment session (SELECTIONS-MAP D1-10). (b): a step towards
(c) that keeps a model in the loop of every start; it stays the fallback. (d): a bid rests on the contractor knowing
its marginal cost against its resources (IMAS 8, slides 25-26); sessions do not know theirs (kit v2 B2: a session's own
window estimate runs low by half), which is why protocol v2 section 10 left bidding out.

**Choice.** (c). The parent is a program. At run time it holds no judgment: it reads the frozen question list, hands
out keys, fences attempts, restarts, admits and records; a decision that needs judgment goes to a short session started
for it (a planner when found work touches a shared definition, an adjudicator for a conflict). Fallback if no outside
program can start a session: the same program-held state, with a thin session that only carries out the program's next
legal action (D1-10's split), its window bounded by D9's start rate.

**Why.** The deck puts the question as "who does the division ... Is it centralized? Which agents have knowledge of
task structure?" (IMAS 8, slides 8-9); it handles inconsistency first by not allowing it, "the only view that matters is
that of the manager agent" (slide 32); and for planning "the more decentralized it is, the harder it is" (slide 47). So
the division and the allocation are central. The record adds that the central part must not be a session: a program
holds state without a window, needs no waking and never hands over, which removes the recorded sink and the wake faults
by construction. What the protocol model shows is needed whoever the parent is stays: fencing by attempt epoch checked
at the acceptor, the cut at the fence, progress not liveness, the restart limit, slots held by unconfirmed stops,
commit by exclusive create. These are kit v2's lease, generation and commit guards under other names.

**Rests on.** record: docs/program/RESEARCH-TREE-PROTOCOL-v2-2026-11-16.md (section 16); record: research-tree/SELECTIONS-MAP.md
(D1-10); record: docs/program/evidence/round3-2026-11-18/t1-report.md (rank 1); record: research-tree/build/COMPLEXITY.md
(path e2); record: harness-kit-v2/ARCHITECTURE.md (sections 6 and 12); record: docs/program/hypotheses/TREE-IN-HARNESS-2026-12-02.notes.md
(section 5.3); assumption: an outside program can start and stop a session with a set model, folder and tools (kit v2
section 12: not exercised; the app refused a start on a turn that another session began).

**Refuted if.** No outside program can start a session with a set model, folder and tools, and the fallback's thin
session costs as many tokens per started key as protocol v2's coordinator; or a run shows the run-time parent needs
judgment often (escalations to a planner or an adjudicator on a large share of keys), so the judgment sessions' wakes
bring the sink back.

### D3. What is kept from tree structures, and the shape

**Depends on.** D2 (a program parent waits for free, so a level costs only its synthesis).

**Alternatives.** (a) A literal B+ tree: balanced height, inner nodes holding separator keys, split on overflow, merge
on underflow, search from the root. Strong: a known structure with proven bounds. Weak: its guarantees concern finding
keys in a large ordered set at bounded height; at 7-10 fields there is nothing to search, and balancing or merging
while work runs would move or combine half-done work of live sessions. (b) Flat: the program and one worker per key,
one synthesis at the top. Strong: no level to pay for. Weak: the top synthesis must read every key's result
(over-loading and over-squashing, N 11.1); "merge once at the top" is refuted in the record (C51); keys that share a
field's definitions and sources get no place where their dependencies are checked (D 4.9). (c) A plain hierarchy of
ownership: the question (its planner, its final synthesis), then fields (keys that share definitions and sources; a
field planner before, a field synthesis after), then keys (question ids, one worker each); a third level only where
t1's case (c) holds. From the B+ tree only what governs what must share one window: two capacities per node (what its
synthesis must hold, C_node; what its work may spend, A_leaf); a fill factor leaving room for keys found while working;
bulk loading at plan time in key order, keys that share context in one field; unstarted keys moved by the program to a
sibling or a new field, the move recorded where an old reader finds it (B-link's link); no key ever dropped (an
over-limit pack is cut to its limit, the rest listed as not covered). (d) A graph of sub-questions with several parents.

**Ruled out.** (a): the record's attack found "The B+ tree analogy does not earn its place" and deleted "balanced",
"inner nodes hold keys" and "split on overflow"; protocol v2 section 7: "Height, search, latches and merges add
nothing." (b): a refuted top merge, and no place for cross-key dependencies. (d) for ownership: two owners of one key
are two writers and two views (IMAS 8, slide 32: the manager's view is the one that counts); kept only for reading, a
key another field needs is read by pointer to its card (SELECTIONS-MAP D8-01, D8-09).

**Choice.** (c), with reads by pointer: a tree for ownership (each key owned by one field, each field by the root), and
any reader reaching a source card directly, never through a chain of summaries. Depth two by default; a level is added
only where t1's case (c) holds, its summary compresses and its children run at once, decided in tokens. The fill factor
is computed per job from the measured ratio R of realised to estimated work per key (t1 case (a): f = 1/q_{1-p}(R)),
never set; until R is measured on the job, the record's 0.75 is a placeholder.

**Why.** The deck's decomposition is "typically a recursive/hierarchical process" and its synthesis "may be
hierarchical", with different solutions at different levels of abstraction (IMAS 8, slides 8 and 11): a hierarchy is
the expected shape, a balanced search tree is not. Hierarchies shorten routes to O(log_S n) hops (N 11.3), but each hop
through a fixed-size summary loses detail as depth grows (N 11.1); the pointer rule takes the claims off that route, so
a summary only guides and depth costs no evidence. Choosing a partition is NP-hard and done by heuristics (N 12.4); ours
is the planner's, with one rule: keys bound by a dependency sit in one field, or the dependency becomes a key of their
common parent (D 4.9). The B+ parts kept are those about capacity, because a field's synthesis must fit one window as a
node must fit one page; the parts about search and balance answer a problem the tree does not have.

**Rests on.** N 11.1, N 11.3, N 12.4, D 4.9; record: research-tree/ATTACK-AND-COST-RECORD.md (shape verdict, change 10);
record: docs/program/RESEARCH-TREE-PROTOCOL-v2-2026-11-16.md (section 7); record: docs/program/evidence/round3-2026-11-18/t1-report.md
(cases a-c); record: research-tree/SELECTIONS-MAP.md (D8-01, D8-09); record: docs/program/hypotheses/TREE-IN-HARNESS-2026-12-02.notes.md
(section 5.3); assumption: a field's shared context can be written down (joins, cards) well enough for a worker that
never saw the field to use it.

**Refuted if.** A field's synthesis from its keys' cards misses findings that one session holding the whole field keeps
(findings of the field-session arm with no card behind them in the tree arm); or cross-key dependencies are so frequent
that most keys need a sibling's answer before they can start (the job was sequential: back to D1).

### D4. How a question is split into keys and handed out

**Depends on.** D3 (the shape the split fills), D2 (who hands out).

**Alternatives.** (a) Workers split as they go: a worker that finds its question too large divides it and starts
others. Strong: the split uses what the reading found. Weak: a session started by a session cannot start sessions (kit
v2 B5); a split made after reading sources is anchored by them (protocol v2 P2) and lets the search decide what is known
(P16); no list exists to test the split against. (b) Protocol v2 as built: the coordinator writes every question list
before the first wave (the attack's row 2: children never see the owner's hopes); a field protocol frozen and hashed
before the search (question ids, criteria with reason codes, routes, the smallest effect of interest per measure);
packs loaded in key order. Strong: a frozen list makes coverage and a dismissal checkable. Weak: its author is the model
coordinator D2 removes. (c) Kit v2's planning by levels applied to research: the top planner writes the fields and the
shared definitions (the joins: terms, typed conditions, the smallest effect of interest per measure, the card schema),
which pass gate 1; each field's planner writes its question ids and criteria (the field protocol), frozen and hashed
before any search; the dispatcher hands out the keys. (d) Contract-net announcements and bids (ruled out in D2).

**Ruled out.** (a) by B5 and by anchoring; a worker may still propose found work (below). (b) as a mechanism of its
own: its content is kept whole inside (c), only its author changes.

**Choice.** (c). Two tests before the list is frozen: coverage (every part of the question maps to at least one key, so
the answers can be joined back into it) and dependencies (a comparison or a shared baseline between two keys is placed
where both meet: in one field, or as its own key of the common parent). Hand-out: one key per worker at a free slot, in
key order, no bidding; the brief carries the key, its criteria, the joins by version, pointers to the cards it may
read, its spend limit and its end states. A key ends in one of three states that the worker records before it stops:
answered (cards committed); not answerable within the stop rule (search log kept; the dismissal stays an open hazard
unless a card bounds the effect below the smallest effect of interest); or withdrawn by the planner. Found work: a new
sub-question enters the ledger as a proposed key, added by the program unless it touches a shared definition, in which
case it goes to the field's planner (kit v2's rule for found work).

**Why.** The deck's announcement encodes the task, "any constraints (e.g., deadlines, quality constraints)" and meta-task
information (IMAS 8, slide 18): that is the key's brief. Its joint persistent goal ends only when it is mutually
believed satisfied, impossible, or no longer wanted, and the agent first makes that known (slides 43-44): the three end
states recorded in the ledger. A split is legitimate only if the join returns exactly the original (D 4.3); a split
that drops what the parts share brings back rows that never existed (D 4.8). For research the same failure is answers
from sub-questions that fixed different conditions, joined into comparisons that were never made, which is why the
joins are written and frozen first. A dependency spanning two parts needs a join to check (D 4.9). Focused context beats
the full one (the attack's row 11), so the brief points instead of copying.

**Rests on.** D 4.3, D 4.8, D 4.9; record: harness-kit-v2/ARCHITECTURE.md (planning by levels, gate 1, found work);
record: docs/program/RESEARCH-TREE-PROTOCOL-v2-2026-11-16.md (layer 4); record: research-tree/ATTACK-AND-COST-RECORD.md
(rows 2 and 11); record: docs/program/hypotheses/TREE-IN-HARNESS-2026-12-02.notes.md (section 5.3); assumption: a
planner session can write sub-questions whose answers join back without loss (only coverage is checkable before a run).

**Refuted if.** A large share of keys cannot be answered without another key's answer (dependencies not preserved, seen
in the synthesis's adjudications); or the frozen list misses parts of the question that the single-session arm answers;
or found work keeps touching shared definitions, so the field planners are woken as often as a coordinator would be.

### D5. Work that outgrows a window: split, hand-over or chain

**Depends on.** D4 (keys and their brief), D2 (the program sees every key's state).

**Alternatives.** (a) Hand-over at the computed point (protocol v2 R50, W* = P + S + sqrt(2 H0 g)): a successor goes on
from a note. Strong: the work stays in one line. Weak: a note written at the end loses information (kit v2 B3; protocol
v2 P4), and "no field read gives a way to move understanding from one worker to another" (kit v2 section 9). (b) Split
the unstarted work (t1 case b): a worker's unstarted keys go back to the ledger for others. (c) Continue a started key
from its committed work: a new worker starts from the key's committed cards and search log, not from a note (kit v2:
every start is a start from the work). (d) A larger window: one session to its quality line (protocol v2 F2 (a)).
Strong: no hand-over. Weak: B1, and the review then runs at the most crowded point of the window (the attack's risk 12).

**Ruled out.** (a): it is the record's own loss mechanism. (d) as the rule: a key sized for one worker never needs it;
it stays only for the chain below.

**Choice.** (b) for unstarted keys and (c) for a started one. The record's four split rules (t1-0111) stop conflicting:
all four split by key before research and differ only on a running window that grows, and here the two act on
different objects. The worker commits cards as it goes, so a stop at its line loses only the calls since its last
commit. Exception, a chain: keys that each need the previous one's reading stay with one worker up to a computed
length, the point where the re-reading a new worker would need costs more than the window it saves (kit v2 section 9's
chain rule). Spend is measured by script, never by the worker (B2): at 0.8 of its limit it is told to commit; at the
limit it is cut.

**Why.** Session 2's reading of SELECTIONS-MAP (D2-01, D2-02, D3-01, D3-12) is that every rule splits by key before
research; with short workers the unstarted keys are the split and the started key is the hand-over, both from committed
work. What a worker understood and did not write is lost in every form (the record's D3-13: impressions not written as
cards cannot be flushed); small keys and frequent commits bound that loss, notes do not. The deck's joint persistent goal
gives the rule for the stop: a worker that reaches its line or finds the key impossible records it before stopping, so
no one goes on working from a stale belief (IMAS 8, slide 44).

**Rests on.** record: research-tree/SELECTIONS-MAP.md (D2-01, D2-02, D3-01, D3-12, D3-13); record: docs/program/evidence/round3-2026-11-18/t1-report.md
(case b, t1-0111); record: harness-kit-v2/ARCHITECTURE.md (section 9, B1-B3); record: docs/program/hypotheses/TREE-IN-HARNESS-2026-12-02.notes.md
(sections 4.3 and 5.3); assumption: a worker can commit cards in small batches without losing quality (not measured).

**Refuted if.** On the same key, a worker that continues from cards gives a worse answer (plants missed, citation
failures) than one worker that held the key through; or keys often need more than one continuation, which says the
sizing in D4 and D9 is wrong.

### D6. The record of the work

**Depends on.** D2 (the program writes the record), D5 (continuation reads committed work).

**Alternatives.** (a) Two records: kit v2's ledger for the kit, and the tree's own store in a run root outside every
repository (task table, commit records, cards and packs in its own git). Strong: built (protocol v2 layer 2's scripts).
Weak: two sources of truth for one job's state; the independent tool the owner ruled out. (b) One record: kit v2's
ledger holds the tree's key rows (key = place; claim, lease and generation = attempt, epoch and fence; commit by
exclusive create = ownership moved in one commit), and the tree's content store is each key's product under it:
append-only, content-addressed snapshots of every page read, typed cards, packs frozen by hash, citations as foreign
keys checked at commit. (c) One board every session reads and writes (a blackboard). (d) A database engine (left out on
purpose in protocol v2 section 10).

**Ruled out.** (a): the duplication is the independent tool again. (c): "Mutual exclusion over BB required ->
bottleneck. Not concurrent activity." (IMAS 8, slide 28); the record's attack found the same with locks (row 6: twenty
agents ran at the throughput of two or three) and chose per-session outputs merged by script. (d): the tree's load
needs a few guards at commit, not an engine.

**Choice.** (b). One writer per file: each worker writes only its key's folder; the program alone writes the ledger,
which records observed facts only (kit v2 A10). A card holds a quote of at most 15 words, the number with its
conditions, the source's snapshot hash and its key; a correction is a new card that supersedes, never an edit; a
sentence of any synthesis names one pack, and commit refuses an uncited fact or a citation outside that pack and flags a
number equal to no cited value. Labels (pending, witnessed, confirmed, unverifiable, rejected, superseded; a sentence's
staleness) are computed by one script. Readers register what they read, and a superseded card marks their outputs stale
(kit v2's registered reads). This also answers the record's open question on knowledge moving between nodes (r57-0505):
a worker learns a sibling's findings by reading its committed cards at its start, and a later correction reaches it as a
staleness label, not as a message.

**Why.** A fact stored once avoids the update, insert and delete anomalies of copies (D 4.1); facts that become known at
different times belong in different rows (D 4.4), so a finding is its own card, written when known. A dependency can be
refuted by data, never proved by it (D 4.2): checks at commit test references and scope, not truth, which is why trust
is a decision of its own (D7). The deck's subscribe/notify is the registered read: a reader is told when what it read
changes (IMAS 8, slide 29). Kit v2 already has the lease, the generation and four commit guards; the tree adds only the
citation constraint, so one mechanism serves both.

**Rests on.** D 4.1, D 4.2, D 4.4; record: docs/program/RESEARCH-TREE-PROTOCOL-v2-2026-11-16.md (layer 2); record: harness-kit-v2/ARCHITECTURE.md
(section 6); record: research-tree/ATTACK-AND-COST-RECORD.md (row 6); record: docs/program/hypotheses/TREE-IN-HARNESS-2026-12-02.notes.md
(section 5.3); assumption: kit v2's ledger, not built, can take a per-place product with constraints checked at commit.

**Refuted if.** The ledger's commit guards cannot express the citation constraint without a second writer; or checkers
find uncited or out-of-pack facts in syntheses that commit let through; or a synthesis still cites a superseded card
that the registered reads did not mark.

### D7. What makes a result trusted: checks and gates

**Depends on.** D6 (labels and citations live in the record).

**Alternatives.** (a) Kit v2's rule as it stands, "lenses are never a gate; programs gate": the research gate is a
script witness (the quote found in the stored page bytes, the number within w characters of it), the schema and the
citations. Strong: no correlated judgment decides. Weak: a script sees that a quote exists, not that the claim drawn
from it is right; a number swapped with its baseline, a dropped condition, a sentence wider than its card or a planted
instruction (protocol v2's classes J1-J4) pass it. (b) Protocol v2's: a judgment checker (reads only its batch, fixed
brief, a verdict from a fixed list) promotes witnessed to confirmed when its fault class is qualified by seeded faults
(14 calls a class at d0 = 0.8). Strong: it catches J1-J4 and its detection rate is measured. Weak: it is a model, and a
same-model checker is not independent (kit v2 C10). (c) Several checkers voting, or agreement raising a claim. (d) A
checker from another model family (protocol v2's F3, "the cheapest real diversity").

**Ruled out.** (c): two instances of one model are not independent (the record's D1-04, D4-02, D5-05, D6-01, D8-03); the
attack's row 3 found wrong models agreeing often (its figure came through a fetch summary): agreement never raises a
claim. (d) for now: an outside model would receive project text (rule 4) and none is set up; it stays the way to real
diversity later.

**Choice.** (a) and (b) joined so that the gate is always a program. It reads script facts (witness, schema, citations)
and checker verdicts, and a verdict can only lower a claim (reject or flag), never raise one alone. "Confirmed" is the
program's label for a card that is witnessed and that a checker of a qualified class did not reject; a class whose
measured detection is below d0 is unqualified, and the program reverts its confirmations to witnessed. Kit v2's rule
stands (programs gate) and protocol v2's checker stands as a measured detector feeding it. The measurement is also what
the tree gives the kit: any lens used to catch faults can have its detection rate measured by seeded faults and be used
the same way. The lane's hallucination count for the seven measures is the gate's own output: witness rejections,
checker rejections, citation failures and the seeded escape rate.

**Why.** The deck's first answer to inconsistency is not to allow it, with one view that counts (IMAS 8, slide 32);
here that view is a program's, so no model's confidence settles a label. Result sharing helps because pieces can be
cross-checked (slide 27), but only as far as the check is independent of the writer, and a same-model check is not
(kit v2 C10); so it is used only where its detection rate is measured, and only in the direction that cannot add a
falsehood. Writers commit confident falsehoods and constraints check references, never truth (protocol v2 layer 2;
D 4.2): a script alone cannot carry trust and a checker alone cannot be trusted, and each covers the other's blind side.

**Rests on.** D 4.2; record: docs/program/RESEARCH-TREE-PROTOCOL-v2-2026-11-16.md (layers 3 and 5); record: harness-kit-v2/ARCHITECTURE.md
(part 10, C10); record: research-tree/ATTACK-AND-COST-RECORD.md (rows 1 and 3); record: research-tree/SELECTIONS-MAP.md;
record: docs/program/hypotheses/TREE-IN-HARNESS-2026-12-02.notes.md (section 5.3); assumption: the seeded classes J1-J4
stand for the faults that occur (a real fault outside them is not measured).

**Refuted if.** Fresh seeds, held out from the calibration, escape a qualified class at a rate above 1 - d0; or
confirmed cards are later found wrong by faults outside the seeded classes; or false rejections remove so many true
cards that the lane answers fewer questions than the single-session arm.

### D8. How results come back up: synthesis and conflicts

**Depends on.** D3 (the levels), D7 (what is trusted).

**Alternatives.** (a) Merge once at the top (refuted in the record, C51). (b) One bounded summary per child, rewritten at
each report, the parent reading summaries (t1 rank 5). Strong: a bounded size per child. Weak: summaries of summaries
lose detail with depth (N 11.1). (c) A fresh synthesis session at each level boundary that reads only trusted items: the
field's frozen pack of witnessed or confirmed cards and its children's syntheses; every sentence cites a card (a foreign
key), so the summary guides and the evidence stays one pointer from any reader; a conflict between cards goes to one
adjudication tied to the sources. (d) The researcher reviews and synthesises its own work in its window (F1 (a), the
owner's core idea).

**Ruled out.** (a): refuted. (b) as the carrier of evidence; kept only as the bound on a synthesis's size (C_node).
(d) as the rule: the record does not fuse research and review (D8-07) and the window is most crowded at the end (the
attack's risk 12); it stays as the arm the pilot measures (F1, D10), since the owner's idea is open until measured.

**Choice.** (c). A field's synthesis runs once its keys have ended in one of D4's three states, from the frozen pack, in
a fresh session; the root's synthesis reads the field syntheses and reaches cards by pointer. Per-key status stays
visible to the end: answered, not answerable, withdrawn, in conflict. A disagreement between cards is never settled by
votes or by the more confident writer: one adjudication reads both cards' stored sources and writes an object under the
same citation constraints; if the sources do not settle it, both claims are shown side by side.

**Why.** The deck's synthesis "may be hierarchical", with different solutions at different levels of abstraction (IMAS
8, slide 11), and its three answers to inconsistency (slides 31-32) are each used where they fit: not allowed into a
claim (the gate), resolved (the adjudication, tied to sources rather than to discussion, since discussion between copies
of one model conforms and protocol v2 section 10 left debate out), and degrading gracefully (both claims shown). An
aggregate hides where a part fails (D 7.3), so the per-key status is kept. Summaries over-squash with depth (N 11.1), so
evidence travels by pointer. Reading only trusted items keeps web text and drafts from steering the synthesis (protocol
v2 layer 3).

**Rests on.** N 11.1, D 7.3; record: research-tree/DESIGN-RECORD.md (#17); record: research-tree/SELECTIONS-MAP.md (D8-01,
D8-07); record: research-tree/ATTACK-AND-COST-RECORD.md (risk 12); record: docs/program/RESEARCH-TREE-PROTOCOL-v2-2026-11-16.md
(layer 3, section 10); record: docs/program/hypotheses/TREE-IN-HARNESS-2026-12-02.notes.md (section 5.3); assumption: a
fresh session can synthesise a field from its pack without the researchers' unwritten context (F1 measures it).

**Refuted if.** The root synthesis states findings that no cited card supports (citation failures at the top above the
leaves' rate); or a fresh synthesis misses findings that the same-window synthesis of F1's arm keeps; or adjudications
are needed on a large share of keys (the decomposition was wrong: D4).

### D9. Starts, admission and token windows

**Depends on.** D2 (the program decides starts), D5 (what a key may spend).

**Alternatives.** (a) Protocol v2's admission in the tree's own scripts: per task, dependencies committed, protocol
hash, gate, self-test, at most 2 live children (never above 3), memory, a reservation of measured spend plus the
remaining expected spend of live tasks; restart limit 1. Strong: built and model-checked. Weak: a second scheduler beside
the kit's, drawing on the same windows and slots with no shared view. (b) Kit v2's dispatcher for every lane, the tree's
keys included: one view of slots and windows, sizes computed from rates measured on the job; the tree's per-task checks
become its admission rules for research keys. (c) Waves: all keys of a level started at once. (d) Bidding by marginal
cost (ruled out in D2).

**Ruled out.** (a) as a separate scheduler: two schedulers over one set of windows each believe they own the room.
(c): the record chose per-task admission over waves (DESIGN-RECORD #14); a wave waits on its slowest key and starts keys
whose dependencies are not committed.

**Choice.** (b). One dispatcher. A research key starts when its dependencies are committed, the joins version it was
written against is current, its field protocol is frozen, its reservation fits every token window it draws on (each
bucket kept, none taken as the one that binds), and a slot is free by the smallest of the per-resource numbers (memory,
the app's helper count, the check, a parent's window where there is one). Which key starts next follows the board's rule
(r57-0416). Kept from protocol v2: fencing by attempt epoch at the acceptor; restart limit 1 per attempt; slots held by
stops not yet confirmed; progress judged by the fall of a variant (a stall is c calls with no fall, a hang h ticks with
no call); the reading deduplicated across keys by a cache of snapshots, never the use.

**Why.** The deck defines coordination as "managing dependencies between agents" (IMAS 8, slide 33) and treats
problematic interactions as critical sections after an interaction and safety analysis (slides 47-48): here the
dependencies are committed results and the critical sections are the shared windows and slots, which one scheduler must
hold. Its "action equality" (slide 34), two agents planning the same act so that one can be spared, is the reading cache:
two keys that need one page fetch it once (SELECTIONS-MAP D1-11). A bid by marginal cost (slides 25-26) would need
sessions to know their cost; the dispatcher computes it from measured rates instead.

**Rests on.** record: research-tree/DESIGN-RECORD.md (#14); record: harness-kit-v2/ARCHITECTURE.md (section 6, rules 11
and 12); record: library/INDEX.md (r57-0414, r57-0416, a1-0403, r57-0813); record: docs/program/RESEARCH-TREE-PROTOCOL-v2-2026-11-16.md
(layer 1); record: research-tree/SELECTIONS-MAP.md (D1-11); record: docs/program/hypotheses/TREE-IN-HARNESS-2026-12-02.notes.md
(section 5.3); assumption: the board's rulings on windows and starts, themselves hypotheses, hold for research keys.

**Refuted if.** Keys are refused or overrun because sizes computed from the job's rates miss by more than the reserve;
or the research lane and the other lanes starve each other under one dispatcher (waits per lane); or keys rarely share
pages, so the reading cache is not worth its upkeep.

### D10. What the pilot tests, and what of the 24 November set-up holds

**Depends on.** D1 to D9.

**Alternatives.** (a) The pilot as set up on 24 November (PILOT-PLAN version 2): its own run root, a Fable coordinator
the owner opens, the 25 scripts, ten child sessions, a fix round of three builder units; expected 418 M, cap 593 M.
Strong: ready, every node costed. Weak: it tests the independent tool and the model-session parent that D1 and D2
replace; one field, chosen, of which "nothing it shows generalises"; the tree's machinery is about 345 M around one
field's 72.9 M of research (COMPLEXITY). (b) COMPLEXITY's path e2 on seven fields (about 0.98 B). Strong: real research
output for one act of the owner. Weak: a production run, not a test of this form; it drops the witness, the seeded
faults, the held-out coverage and comparison 1, which this hypothesis rests on. (c) A pilot of this form, in the order
of what changes the next step: first the platform fact D2 rests on (can a program start and stop a session with a set
model, folder and tools), a measurement of minutes; then the tree's own claims on whatever kit parts exist: comparison 1,
the lane against one session at the same cap on paired questions (D1); seeded faults with held-out seeds through the
gate (D7); continuation from cards against a key held through (D5); fresh synthesis against same-window synthesis, the
owner's F1 (D8). (d) No pilot: build the lane into the kit and use it.

**Ruled out.** (a): it measures what this hypothesis removes, and its cost buys mostly a coordinator. (b) as the pilot:
it can be the first use after one. (d): D1's refutation is untested and the record's new risk 4 says the lane may lose
to one session; using it untested builds on a guess.

**Choice.** (c), once kit v2's inner loops exist (the kit's test order is its build order), since the tree is a lane
and needs the ledger, the dispatcher and the gates. The platform fact can be measured now and alone, since D2's form
depends on it. Comparison 1 runs over several paired questions, not one field: one field "can show a difference above
|S1 - S2| ... not equality", and nothing chosen generalises. Of the 24 November set-up these hold: the parent-independent
scripts and their tests (fencing, the cut, the progress watch, the restart limit, commit by exclusive create, snap and
witness, labels, certify, seed, protocol freeze, compare, cost), the card schema and field protocol, the reader and
checker roles and briefs, the run root's rule of living outside every repository with its own history, and the costed
bases (one build, one round, small n). Superseded: the coordinator and its brief, the watcher, alarm and drains, the
owner-typed successors, fix unit 1 (models through the coordinator's start act), and the 593 M cap with its readings
of a past week.

**Why.** A test runs only if its result can change what is done next (r57-0033): the platform fact decides D2's form,
so it comes first; comparison 1 decides whether the lane exists (D1); the seeded faults decide whether "confirmed" means
anything (D7). The pilot as set up answers none of these for this form, and its largest parts pay for the parent that
D2 removes (coordination 27 % and the model fix 11 % of its tokens, COMPLEXITY section 1).

**Rests on.** record: research-tree/build/PILOT-PLAN.md; record: research-tree/build/COMPLEXITY.md; record: docs/program/RESEARCH-TREE-PROTOCOL-v2-2026-11-16.md
(sections 11 and 16); record: harness-kit-v2/ARCHITECTURE.md (test order); record: research-tree/ATTACK-AND-COST-RECORD.md
(new risk 4); assumption: kit v2's inner loops are built before the pilot (nothing of kit v2 is built today).

**Refuted if.** The pilot as designed cannot change the next step: comparison 1 too small to show a difference the
seven measures care about (then it is resized before it runs, not after); or the platform fact fails and the fallback
costs as much as protocol v2's coordinator (then D2 is reopened, not the pilot).

## Consistency across the decisions

- D2 and D3: no model session waits anywhere; a level costs one synthesis session when its keys have ended. COMPLEXITY's
  finding that a level of polling helpers does not pay in tokens does not arise, since the program waits for free.
- D5 needs D6: continuation from cards works only if cards are committed as the work goes; one writer per file and
  commit by exclusive create make that safe.
- D7 reads D6's labels, D8 reads only what D7 trusts, and D4's end states are D8's per-key status.
- D9 admits by D4's dependencies and D5's spend, in the kit's one scheduler (D2).
- Kit v2's "programs gate" and protocol v2's measured checker are reconciled in D7 without changing either: the checker
  only lowers, the program labels.
- Open tension 1: D2 rests on an unmeasured platform fact. If it fails, the fallback puts a thin session in the start
  loop; D9's start rate bounds its window, and D10 measures the fact first.
- Open tension 2: D4 may show at planning time that a job is sequential. The job then leaves the lane before any
  research, as D1's third test allows; the gate is asked again.
- Open tension 3: D8 does not take the owner's idea (the researcher reviews in its own window) as the rule, but keeps it
  as F1's arm; D10 measures it. It is not settled here.

## What the tree needs from each other part of the harness (assumed, none built)

| Part | What the tree needs from it | Standing |
|---|---|---|
| Kit v2's gate | Three tests (judgment, wide by the reading estimated from the question list, decomposable); sends a job to the research lane or back | Assumed; the gate today asks size and kind |
| Planners by levels | A top planner that writes fields and shared definitions for a question; a field planner that writes question ids, criteria, routes and the smallest effect of interest; frozen at gate 1, where the owner approves the question list as protocol v2 has it | Assumed |
| Ledger | Key rows with claim, lease, generation; the commit guards plus the citation constraint; registered reads with staleness; found work added by the program | Assumed (D6) |
| Dispatcher | Starts and stops sessions with a set model, folder and tools; per-resource slot numbers; window buckets with reservations; the restart limit; the reading cache | The platform fact is not measured (D2) |
| Snapshot and witness | Page bytes stored by hash before a card can be witnessed | Built in the tree's scripts, never run |
| Lenses | Used as checkers only through the narrow interface (its batch only, a fixed brief, a verdict from a fixed list), detection measured by seeds, lowering only | Assumed (D7) |
| Hand-back (gate 3) | The root synthesis with per-key status and conflicts shown; the lane's seven measures | Assumed |
| File-finding model | Nothing, except that a key that reads code gets its files from it like any worker | Its own record |
| Token pipeline (library, graph, router) | Nothing required: the tree serves quality, token saving is a separate pipeline (r57-0047); a worker may be pointed at prior records | Ruling |
