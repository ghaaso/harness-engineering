# Checkpoint of session 2 (complete draft; to be copied to docs/program/hypotheses/CONTEXT-TREE-PIPELINE-2026-12-02.md)

Session 2 hit its window line (309 K against 240 K) at the moment of writing the output. The text below, from the
heading line "# The session tree as the window part..." to the end, is the complete document as written. A successor
copies it unchanged to the output path, then writes the last line `DONE <UTC time>` from the clock. Nothing below is
unfinished.

---

# The session tree as the window part of harness kit v2, with the knowledge store and a trained ranker: one pipeline (architecture, 2026-12-02)

Written by session 2 of the pipeline step (kind analyse; Opus, high effort). Brief:
`research-tree/build/briefs/CONTEXT-TREE-PIPELINE-BRIEF-2026-12-02.md`, sections "His words, unedited", "Settled" and
"Session 2". State file: `research-tree/build/CONTEXT-TREE-PIPELINE-STATE.md`. The owner's words outrank the brief and
this document. Nothing in his words disagrees with the brief, so nothing here overrides it.

**Standing. Nothing here is built, installed, trained, run or measured.** It is a hypothesis: four designs, none of
them built, joined into one pipeline with the reasons for each join. Every claim carries how it is known: *measured*
(a count or a timing on file, with where), *observed* (seen in this work), *quoted* (from a source or a record, with
where), or *hypothesis* (reasoned here or in the design it comes from) (r57-0010). Figures are tokens, never money.

Not reached by a graph of thoughts: one session read the material below and decided each join once, in dependency
order, weighing the alternatives in writing. No thoughts were generated as records or scored; no one outside this
model family has checked it.

**Read in full by this session:** the second design (`CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`, all 1,179 lines) and its
notes; `harness-kit-v2/ARCHITECTURE.md` and `README.md`; `research-tree/build/KIT-ARCH-CURRENT.md`; the knowledge store
design (`docs/program/KNOWLEDGE-STORE-DESIGN-2026-11.md`) sections 0, 1, 3, 4, 5, 6, 7 and 9 in full, section 11 and the
register's agent-memory line (section 2.3) at the places named below; `one-model/ONE-MODEL-HYPOTHESIS-2026-11-30.md` and
`one-model/PIPELINE-DETAIL-2026-12-01.md` in full; session 1's map (`context-tree-pipeline/FIVE-POINTS-2026-12-02.md`).
Not read: the knowledge store's sections 2 (except 2.3), 8, 10 and 12 (the record of critiques); the field files and
teaching texts behind the second design (used through the design, which cites them). Session 1's map was used to check
coverage, never as the basis of a choice.

Names used below. **The window part**: the second session-tree design; its blocks are D1 to D12 and its tiers T0 to T6.
**Kit v2**: `harness-kit-v2/ARCHITECTURE.md`; its parts are numbered 1 to 11, its decisions D80 to D103. **The store**:
the knowledge store design (KS); its sections are written KS 3.1 and so on. **The ranker**: the file-finding pipeline
(decisions O1 to O8 and P1 to P12). **J1 to J11** are the joins decided here.

---

## 0. The answer first

1. **One pipeline, five lanes.** Kit v2 runs the job. The window part runs inside every session kit v2 starts: what a
   session starts with, what reaches it at each act, what may enter its window, what it files, and which window gets
   the next unit. One **lookup** serves every act. The **knowledge store** is the lookup's store and the window part's
   record. The **trained ranker** is one slot inside the lookup, empty until it wins.
2. **The knowledge store is the store, tuned.** Its engine and its disciplines are kept whole: an append-only journal
   of immutable events as the truth, a rebuildable index, footprints with event-driven invalidation, control pairs,
   abstention, scrubbing, counts that report "unknown" and never zero. It falls short in eleven ways for this use
   (section 4.3): it holds only solved hard problems, writes a handful of entries a phase by Opus at 10 to 20 minutes
   each, is pull-only, is asked at four moments of a phase rather than at every act, keys by symptom rather than by
   reach, and is built for one repository. Each shortfall is tuned by taking the matching mechanism from the window
   part or kit v2 (section 4.4).
3. **The ranker joins in two places and nowhere else**: as a source of code candidates for needs that share no name
   with anything (its meaning and past-change channels), and as the scorer of what is not binding. What binds an act is
   decided by exact reach from the code map and is never ranked away. The slot is admitted per kind of question only if
   it beats the untrained path on whole repositories it never saw, by the same test kit v2 uses against stock; when it
   does not, the untrained path serves and nothing else changes (J11).
4. **The three points session 1 left:** a lens is never a witness that raises trust; it can only count against an
   entry (J5). The catalog has no chosen size: it is the set of items the lookup cannot bring and that earn their place
   by the cost law, counted per item, so it shrinks as the lookup's cover grows (section 7). The store and the ranker
   join the lookup at named steps (J9 and J11).
5. **A trained part does lift the design's largest lever, by reasoning, untested.** The second design's largest share
   of a call is the start it carries. What may leave the start is whatever the lookup can bring at the act. What the
   untrained lookup cannot bring is a need that shares no name and no place with its answer (D4 point 7). That is
   exactly the ranker's target ("files that do not look related still found"). So a ranker that wins its test widens
   the lookup's cover, and by section 7 that shrinks the catalog and the start. Standing: hypothesis.
6. **How the pieces cooperate is left open**, as he asked: sixteen open points in section 10.

---

## 1. His words, and how this document follows them

His words for this step (the brief, quoted there in full): put the second design together "as one pipeline: this design
as the window part of harness kit v2, the knowledge store as its store (say where that track falls short for this use
and how it is tuned), and a trained ranker as a slot that must beat the untrained path on repositories it never saw.
One architecture document and one picture." "How the pieces cooperate is a later, separate question: list the open
points, do not solve them now." "Nothing is built before my pass."

Earlier today: "the knowledge store could work as a fix for the limitations of this architecture or design. And where
the knowledge store is lacking and not focused, we could tune and implement the knowledge store accordingly so that it
works for here as well, and we can use it as one piece in the entire whole pipeline." And: "wouldn't a trained part
actually boost and provide us breakthroughs? If it would, then we should consider a trained part."

Where each is met: one pipeline, sections 2 and 3; the store as a fix for the design's limits, section 4 (what it adds
that the design lacked is in 4.2, after the table); its shortfalls and tuning, 4.3 and 4.4; the trained part, sections
5, 6 and point 5 of section 0; cooperation listed and not solved, section 10.

The line between a **join** (decided here) and **cooperation** (left open): a join fixes what passes between two pieces
and which piece owns which state, so that the pipeline is one whole with no part held twice. Cooperation is how the
pieces behave together while running: whose objective wins when they disagree, how shared budgets are split, how their
feedback loops interact, and in what order they are brought up. Where a join needed a cooperation answer to be complete,
the join says so and points at the open point.

---

## 2. The pipeline as one whole

Five lanes. "Program" means no model in it.

| lane | piece | runs | what it owns |
|---|---|---|---|
| A | **Kit v2: one job** | the dispatcher (program) with model sessions as planners, loaders, workers, lenses | the job: lanes, plans, places, claims and leases, checks, landings, the hand-back; the live state of the job in its ledger |
| B | **The window part: one session** | a hook at every tool call (program), the dispatcher's routing test (program), the session itself | what a window starts with, what enters it and when, the entry filed at a place boundary, which window gets the next unit, the backstop line |
| C | **The lookup** | programs, called by the hook | from one act's features to the delivered text: candidates, checks, binding first, scoring, the cut |
| D | **The knowledge store** | programs (a journal, an index, a command line); model sessions only write the claim of an entry | entries and their states, their keys, their footprints, invalidation, upkeep, promotion to the start, the counts every set point is moved by |
| E | **The trained ranker (a slot)** | trained once, across many repositories; served by a local process; empty until admitted | a calibrated chance per candidate, for what is not binding; meaning and past-change candidates for code |

**One act, end to end** (lane 2 of kit v2, a worker at a place; the same for a long session):
1. The dispatcher hands a unit to the window chosen by the routing test (B, beside kit v2 rule 10). A fresh window
   starts from the catalog (T0), the site prefix (T1, kit v2's loaded prefix) and the start packet (T2).
2. The session issues a tool call. The hook takes its features (path, range, the symbols there from the map, a
   command's words, an error's text) and asks the lookup (C).
3. The lookup builds one question record, draws candidates from the store (D) by reach and by keys, and code spans by
   channels; checks each candidate against the code as it is now; puts binding entries first; scores the rest with
   the untrained path or the ranker (E); cuts by the cost rule and the budget; returns a pack.
4. The hook delivers the pack with the call's result, refuses the call if it breaks a binding entry a program can
   check, flags names that do not exist, and cuts a read to the place's range (the gate on what enters).
5. At the place boundary the session files its entry; the store files it as written, tests it, and holds it
   unconfirmed until a witness. Kit v2's sorter, landing line and whole check are the witnesses; the landing line's
   classing of a change marks the entries that rest on it.
6. Between jobs the store's upkeep brings views up to date in order of worth, promotes settled entries into the site
   record and the catalog under their budgets, and the counts move each set point by a bounded step.

**One job, end to end:** kit v2's section 3 is unchanged; what the window part, the lookup and the store add sits at
its step 1 (the map is shared with the lookup and the ranker, J8), its step 3 (the loader builds T1 from the site
record, which now includes the store's view of the area), its step 6 (the routing test beside rule 10, J1), its steps
7 to 9 (checks are witnesses; escaping changes invalidate; refusal checks run at the sorter, J4, J7) and between jobs
(upkeep and set points).

---

## 3. The window part inside kit v2

The second design's D11 already places most of it. What is kept from D11, and the one join decided here.

**Kept from D11 point 1, as it is.** Kit v2's map and memory (part 1) give the place path, the identifiers, reach (the
users of a name; a change that stays inside its body or escapes it), what changed together, and across jobs the counts
of what is read together and every set point. The loader and site record (part 3) are tier T1. The ledger and
dispatcher (part 5) run the routing test and the keeper. Workers (part 6) gain delivery, the check of names and the
tested entry. The landing line (part 8) marks entries stale. The sorter and whole-check runners (parts 7 and 9) give
witnesses. Lenses (part 10): see J5, which changes D11's wording.

**Kept from D11 point 3: by lane.** Lane 2's short workers: T1 to T3 and the entry; little dead weight to begin with,
so routing has little to do there (D11's own refutation names this). Lane 1 (one long session; chains, planners, a
specialist, a merger, the owner's conversation): the whole method, routing and backstop included. Lane 3 (search):
each variant is a lane 2 worker.

### J1. Where the routing test lives in kit v2

**Alternatives.** (a) A separate program beside the dispatcher that moves sessions. (b) Inside the dispatcher, as a
second rule beside kit v2's rule 10 ("a ready place goes where it finishes soonest, counting what must still be read").
(c) Inside the hook, decided by the session's own window.

**Strengths and weaknesses for our use.** (a) keeps the window part separable, but makes two programs that decide where
work goes: the second design's own argument against two watchers (D11, alternative b), and kit v2's "one mechanism, not
two" for ownership. (b) puts both rules where the ledger, the free slots and the windows' manifests already are; its
weakness is that rule 10 is in time and D8's test is in tokens, so the dispatcher holds two objectives. (c) cannot see
other windows, so it can say "end" but never "go there"; and a hook cannot start a session (kit v2 13.2 B5: a session
started by another session could not start sessions; observed).

**Choice.** (b). The routing test is a rule of the dispatcher. For every ready unit the dispatcher computes both rule
10's finishing time and D8's token comparison over the same candidate windows, a fresh one always among them, and
records both in the ledger.

**Why.** D8 needs every window's dead weight and the unit's working set; kit v2's ledger holds the windows (as loaded
sites and running workers) and the registered reads that give the working set. Kit v2 rule 10 already counts "what
must still be read", so D8 is the same question priced in tokens (the second design says so in D8's "Why").

**What is not decided here.** Which of the two rules wins when they disagree is open point 1 (section 10): kit v2 puts
speed first and reports tokens without judging them (its sections 1 and 15); the window part's purpose is tokens and
fewer mistakes.

**Refuted if.** On a replay of recorded sessions the two rules disagree so rarely that one computation suffices (then
keep rule 10 and report tokens); or the dispatcher's added computation per unit is large enough to lengthen jobs.

**What kit v2 has to add for the window part** (D11 point 2, kept, with the store named): the hook at the act; the
routing rule beside rule 10; manifests per window in the ledger; the catalog per kind of session; the entry written as
the store's entry (J3, J4); the witness feed from the sorter, landing line and whole check (J4); the refusal checks at
the sorter (J4).

---

## 4. The knowledge store as the store

### 4.1 What the window part needs from a store

From D3, D4, D7 and D9: entries of one claim, never overwritten, with a part attached by programs (reads with content
hashes, checks, the span of the transcript); several keys, none on top (place path, exact identifiers, kind, state,
episode); state marks on the entry (open, unconfirmed, settled, contested, stale, superseded, cold); filing apart from
finding; a test at entry from both sides; trust by a witness that is not the same model reading again; staleness found
by hash; views derived by demand; promotion to T0 and T1 under a budget; the counts that drive the set points; two
parts kept apart, what happened and what is known.

### 4.2 What the knowledge store gives

| the window part needs | the knowledge store has (quoted from its sections) | standing in KS |
|---|---|---|
| two parts kept apart; nothing overwritten | an append-only journal of immutable, content-addressed events as the truth; a SQLite index rebuilt from it, deleted and rebuilt rather than migrated (KS 3.1); entry content in immutable versions, corrections as new versions (KS 3.2) | design; the write path's failure rates on that machine measured (KS 3.1: rename-over-existing failed 99 to 126 times per 8 × 1,000 events; `linkSync` publish chosen) |
| several keys | eight handle kinds, each with its failure mode stated: template, tool signature, stack frames, command and context, prose paraphrases, identifiers, pointers to prose, verb-object intent, and a "not when" discriminator (KS 3.3) | design |
| staleness by hash, exact | footprints of typed items (file blobs, later symbol spans, config keys, lockfile entries, environment, preconditions) and a trace; invalidation by events, never by age; recomputed lazily at lookup with early cutoff (KS 3.5, 5.1, 5.2) | design; the freshness check measured at 23 to 35 ms for 5,000 events (KS 3.1) |
| a test at entry | a write gate: scrubber, near-duplicate check, missed-existing check, negative-corpus precision check, self-match refusal, mainline-sha check, control pair (KS 7.3) | design |
| trust by a witness | a lead needs a check with a control pair that flips (fails at a known bad commit, passes at a known good one), refactor mutants that stay absent, and an inject-control on the current tree at every reaffirm (KS 3.4) | design |
| an abstaining finder | canonicalise and scrub; exact-handle prefilter; rank by exact hits, then IDF-weighted coverage with out-of-corpus terms kept in the denominator, then BM25, then id; abstain below thresholds; miss is the default (KS 4.1) | design |
| counts for set points | SQL views over lookups and outcomes: false leads, misses that later matched an entry (a lower bound, "unknown" where not covered, never zero), store unavailable, staleness (KS 4.5) | design |
| a refusal that a program checks | the do-not-apply entry with a four-outcome rule on the proposed change, and a diff arm that warns on author-named identifiers behind a selectivity gate (KS 3.4, 7.2) | design; the v1.3 rule would have warned on 48.7 % of past commits, measured over that repository's history (KS 9) |
| privacy | a scrubber at write and at return, failing closed (KS 5.4) | design |

What the store adds that the second design lacked (the owner's "fix for the limitations"): the second design's D4 has
exact identifiers and reach only, and names its blind spot (a need that shares neither an identifier nor a place with
its entry). The store's prose paraphrases written at record time, its verb-object intent handle (KS 3.3: "the only
route for operator-action hazards" that no diff can see) and its error templates reach needs that are not code names.
Its control pairs make a witness stronger than D7's "a check that passes and cites it": a check counts only if it has
been shown to tell the bad state from the good one. Its abstention features and its "unknown, never zero" counts are
the honest form of D10's error rates.

### 4.3 Where it falls short for this use

Each line: the shortfall, quoted or read from the KS section named; the window part's need it fails.

| # | shortfall | where in KS | the need it fails |
|---|---|---|---|
| S1 | **Scope of entries.** Only solved hard problems: kinds defect, trap, do-not-apply, open defect, rule without a case. "Not session memory" (KS 1.4); "routine fixes are not recorded" (KS 7.3) | 1.4, 3.2, 7.3 | D3's kinds: a decision, a finding, a dead end, an open question, a convention, a fact about the machine or a tool, a ruling; the entry forced at every place boundary |
| S2 | **Write rate and cost.** "A handful per phase"; Opus only, approver not author; about 10 to 20 minutes of the solving session and 5 to 10 K Opus author tokens per record (KS 1.5, 7.3, 7.7) | 1.5, 5.3, 7.3, 7.7 | an entry at every place boundary by any worker, on any model; filing must cost a program run, not a review |
| S3 | **Pull-only, no hook.** "Nothing is ever pushed into an agent's context" (KS 0, rule 1); "There is no hook in v1" (KS 7.1) | 0, 7.1 | D5: the miss is seen by a program and the entry delivered at the act |
| S4 | **When it is asked.** Before escalating, before retrying, before applying a prescribed fix, and on the diff four times per phase (KS 7.2) | 7.2 | at every act; the first touch of a place in a window |
| S5 | **Speed per ask.** A run costs about 170 to 220 ms wall on that machine, most of it the start of a node process and two git calls (KS 7.7, measured there) | 7.7 | a hook at every tool call: D5's refutation "the hook adds enough time per act to matter" |
| S6 | **Keys are symptom-first.** Templates, frames, command context, prose; identifiers mostly author-named; code-file footprints are whole-file blobs until a later phase; no place path, no reach, no episode key (KS 3.3, 3.5) | 3.3, 3.5 | D4's reach from the map (an entry bears on every place that uses its name) and the place path as the base order |
| S7 | **Every lead needs a runnable check.** An entry without one is candidate-only (KS 3.4, 4.1) | 3.4 | most window entries (a decision, a dead end, an understanding) have no program check |
| S8 | **Output.** At most one lead and one candidate, 2,000 characters in all (KS 4.1) | 4.1 | D5: binding entries whole plus headlines up to a budget held by feedback |
| S9 | **Thresholds are owner parameters, frozen** before the pilot so that it "must not grade itself" (KS 4.2) | 4.2 | D10: every threshold a set point moved by its measured errors |
| S10 | **No state of use.** Status is about validity (provisional, verified, suspect, refuted, superseded); nothing marks open, cold, or worth; no log of what was read together (lookups are a host-local analytics log) (KS 3.2, 3.1) | 3.1, 3.2 | D3's marks (open, cold), D9's worth and demand, D3's list of read events from which co-use is counted |
| S11 | **Built for one repository and one machine.** Store home at a fixed profile path, a scrubber with that project's secret and personal-data shapes, a VPS mirror, Docker for executable checks, `tools/ks` inside the code repository (KS 3.1, 5.4, 6.2, 9) | 3.1, 5.4, 9 | kit v2's goal: any person's codebase; the window part: every session of every kind |

Also said by the store about itself (KS 9) and carried over unchanged: the gate proves a condition, not a cause; races
and data-state causes leave no footprint; lexical retrieval misses a symptom with no shared word; smaller models can do
worse with memory than without (quoted there from its register); compliance with a pull-only store looks the same as
uselessness from outside.

### 4.4 How it is tuned

Each tuning takes a mechanism that already exists in one of the other pieces. None is invented here.

| # | tuning | taken from |
|---|---|---|
| S1 | The `kind` set widens to D3's kinds, the store's kinds kept. An entry is one claim (D3 point 2); the store's negative-result rows become dead-end entries of their own, pointing at what they rest on | D3 |
| S2 | Two write classes (J4). Ordinary entries are filed by a program from the session's claim, tested at entry by a program, unconfirmed until a witness: no model review on the path. The store's curated path stays only for entries that can refuse an act | D7; KS 3.4 |
| S3 | Delivery at the act by the hook (J6), with the store's limits as its starting set points | D5; KS 0, 4.1 |
| S4 | The lookup runs at every act; the store's four diff runs move to kit v2's gates: the sorter (each proposal) and gate 2 (each landing); warnings go to the box's planner, as kit v2 sends findings | D5; kit v2 parts 7, 8 |
| S5 | One resident lookup process per machine holding the index and the map open, called by the hook; the command line stays for admin and for a session's own fetch (T4) | kit v2 part 5 (the dispatcher is already a resident program); the store's `Index` port (KS 6.3) is unchanged |
| S6 | Two keys added: the place path and reach, both from kit v2's map (J8); footprint items become the map's spans with their content hashes, which is the store's own planned `symbol_span` item, built from the map in place of a separate reader | D3 point 3, D4 point 2; KS 3.5 |
| S7 | Trust without a runnable check comes from use followed by a pass, and from the owner for a ruling (D7). An entry with neither stays a labelled hint (J5) | D7 |
| S8 | Binding entries whole, the rest as headlines; one budget held by feedback. Starting value: the store's 2,000 characters for entries (its evidence for showing one or two: the register's agent-memory line, KS 2.3), the ranker's code pack beside it (P8); then D10 | D5, D10; KS 4.1; P8 |
| S9 | Set points move between jobs by a bounded step (D10). A comparison test freezes them for its own duration, so that no test grades itself (the store's reason, kept) | D10; KS 4.2 |
| S10 | State marks added beside the validity status: open (held up by work in flight), cold, and the marks of worth kept beside the entry. Lookups stay host-local, and the read events the hook logs are that log: co-use is counted from it (D3 point 5) | D3, D9; KS 3.1 |
| S11 | The store home is per repository and per machine, outside every worktree, as the store already requires; the scrubber's rule set becomes data per codebase, with the general shapes (tokens, keys, mail addresses) kept; executable checks run where kit v2 runs checks (its sorter and whole-check slots), so Docker is the codebase's own question | KS 3.1, 5.4; kit v2 parts 7, 9 |

### J2. One store, not two

**Alternatives.** (a) The window part's own store (D3) beside the knowledge store. (b) The knowledge store as the one
store, tuned as in 4.4. (c) Entries kept in kit v2's ledger only. (d) No store: entries only in transcripts, found by
search.

**Strengths and weaknesses for our use.** (a) lets each be built alone, but every claim would have two homes, two
invalidation paths and two watchers; the database learning file's update anomalies (D 4.1, as the second design cites
it) and the second design's own argument against two records (D11) apply. (b) gives one engine whose write path,
concurrency and invalidation are specified to an implementer's level and, in part, measured; its weakness is that it
was designed for another workload (section 4.3) and must be widened without losing its discipline. (c) is one place,
but the ledger is a job's live, mutable state with leases and generations; knowledge must outlive the job and is never
overwritten. (d) is the first design's last tier and fails the unseen miss (D4, alternative b).

**Choice.** (b).

**Why.** The two designs reached the same structure from different starts: the store from memoization with invalidation
and case-based reasoning (KS 1.3), the window part from the two-store field and the database field (D3). Where they
differ, one is stronger: the store on invalidation, writes and witnesses with control pairs; the window part on keys by
reach, state marks and use. Taking the store's engine and adding the window part's keys and marks keeps the stronger
half of each.

**Refuted if.** The widened store's write path cannot keep up with an entry per place boundary (journal writes, the
freshness check and the index fold) without slowing acts; or the store's thresholds and views, calibrated for solved
problems, give no usable ranking for the new kinds (then the kinds need their own index tables, still one journal).

### J3. The ledger and the store: who owns which state

**Alternatives.** (a) The ledger writes entries and the store copies them. (b) The entry is written once, to the store's
journal; the ledger keeps its id. (c) The store holds the job's state as well.

**Strengths and weaknesses.** (a) is simple to build and makes two copies. (c) gives one place but puts leases,
generations and a fence, which change at every hand-over, into an append-only record whose index is rebuilt from it.
(b) keeps each kind of state with its owner.

**Choice.** (b). The ledger owns the live job: claims, leases, generations, registered reads, check results, windows'
manifests. The store owns knowledge: entries, their keys, marks, footprints, outcomes. Kit v2's entry per place (its
section 6: what was decided, found about neighbours, half done) is written as store entries of one claim each, and the
ledger holds their ids. Check results that cite an entry, and landings that escape their body, are written by the
dispatcher into the store as outcome events.

**Why.** One state owner per kind of state (the store's own rule, KS 9, from the clinic research). The lease and the
generation stay one mechanism in the ledger, as kit v2 requires (its section 6).

**Refuted if.** The two disagree in practice (an entry that refers to a place whose claim has moved; a check result
that reaches the store after its place was fenced) often enough that a successor reads a wrong state.

### J4. The write path: two classes by what an entry can do

**Alternatives.** (a) The store's curated path for everything: Opus author, a different Opus approver, a control pair.
(b) The window part's path for everything: filed by a program, tested at entry, unconfirmed until a witness. (c) Two
classes: (b) for ordinary entries; for an entry that can refuse an act, (b) plus the store's control-pair discipline on
the check that does the refusing.

**Strengths and weaknesses.** (a) is the strongest guard and costs 10 to 20 minutes and an Opus reviewer per entry
(KS 7.7, estimated there): far too dear for an entry at every place boundary. (b) is cheap, but a refusal is the
strongest thing done to a session: a wrong refusal blocks correct work, and the store measured how loose warnings
become unreadable (48.7 % of past commits under its v1.3 rule). (c) puts the dear guard only where its harm is.

**Choice.** (c). Ordinary entries follow D7. An entry may refuse an act (D5 point 2) only through a program check that
has passed the store's tests: its control pair flips, its refactor mutants stay absent, it does not match its own fix,
and its identifiers pass the history selectivity check (KS 3.3, 3.4). A ruling is settled by the owner's word.

**Why.** D2's rule prices by chance times harm, not by frequency; the same rule prices the guard. The store's evidence
for a gate outside the model: its register quotes a paper that found "similarity scores and LLM judges rank harmful
memories no better than chance", and concludes "the gate must be external and executable" (KS 2.3, quoted there; the
paper was not read here).

**Refuted if.** Wrong entries reach as many successors as with entries merged "latest wins" (D7's own refutation); or
refusal checks that passed the control-pair tests still refuse correct work at a rate that makes sessions route around
the hook.

### J5. A lens is not a witness (session 1's first point)

**The question.** D7 point 3 settles an entry only on a witness that is "not the same model reading again". D9 point 6
and D11 point 1 name "a lens where none [no check] does" as a witness. A lens is a model session with a clean window
(kit v2 part 10). For a claim no program can check, is a lens's agreement enough to settle it?

**Alternatives.** (a) A lens counts as a witness for claims with no check. (b) A lens never counts. (c) A lens counts
only if it is a different model family. (d) A lens counts one way only: its disagreement is a mark against the entry
(towards contested); its agreement adds nothing.

**Strengths and weaknesses for our use.** (a) lets decisions and dead ends become binding, which is what makes them
useful; but a settled wrong entry is delivered as binding wherever its reach goes, the design's own "new persistent
source of defects" (its notes, section 5), and kit v2 counts sessions of one model as erring alike (13.1 A7, 13.3 C10).
(b) is safe and leaves a lens's useful finding of a wrong entry unused. (c) would be a real second opinion, but kit v2
runs Claude Code sessions only and has no other family in the platform it relies on (its section 12). (d) uses the
lens where its error is cheap: an entry wrongly marked against stays a delivered hint, which costs a label; an entry
wrongly settled costs every act it binds.

**Choice.** (d). A lens's reading is a mark: agreement adds nothing, disagreement is a mark against (D7 point 4), and
enough marks make the entry contested. For a claim with no program check, the witnesses are use followed by a passing
check (D7), and the owner's word for a ruling. An entry that can be turned into a check (the store's executable
refuting check, KS 3.2) gets one and is then witnessed by programs. An entry with none of these stays a labelled hint
for good, and is still delivered as a hint. In D9 point 6, "by a lens where none does" now reads: a lens re-reads the
long-unchecked entries in demand and can only mark against.

**Why.** Kit v2 says a lens is "an opinion, not a proof" and "never a gate" (part 10). The store's register line on
LLM judges (quoted in J4) points the same way. The two errors have unequal prices, so the rule is one-sided.

**Refuted if.** Most claims of the kinds that matter (decisions, dead ends) never meet a use followed by a pass, so
nearly everything stays a hint: then the window part has the first design's position at a higher price (D7's own
refutation), and the next step is a check made from the claim, not a lens.

### J6. Delivery: pushed at the act, under the store's limits

**Alternatives.** (a) The store's rule: pull-only, nothing injected. (b) D5: a hook delivers at the first touch of a
place. (c) Push only the do-not-apply warnings, pull the rest.

**Strengths and weaknesses.** (a) rests on three grounds (KS 7.1, 9): always-loaded context files raised cost without
general gains (a paper quoted in the register, KS 2.3: "repository context files raise cost > 20% without general
success gains"; not read here); an error-injection hook was rejected by that panel; and smaller models can fall below
their baseline with memory. Its weakness is the one the second design names: a session cannot ask for what it does not
know it lacks (D4, D5), and the store itself says a pull-only store's "useless" and "never consulted" look the same
(KS 7.8). (b) answers the unseen miss; its risk is volume. (c) is the store's own direction after the owner's critique
(its D21 edit-time hook, default off) and leaves every other need unseen.

**Choice.** (b), with the store's limits as starting set points: delivery is conditional on reach (never always-loaded,
which answers the store's first ground: that evidence is about T0, and T0 is section 7); only settled entries are
delivered as binding and everything else is labelled a hint; the entry budget starts at the store's 2,000 characters;
the share of deliveries never used is counted and drives the budget down (D10). A session's own fetch (the store's
`lookup` verb, the ranker's `locate()` tool) stays as T4.

**Why.** Delivery at the act is the stand-in for the page fault (D5); the store's evidence limits its volume and does
not speak against it.

**Refuted if.** D5's refutation: sessions act against a delivered binding as often as without delivery; or delivered
text raises mistakes, or its unused share stays high at every budget.

### J7. Invalidation: events change state, a clock only orders checks

**Alternatives.** (a) The store's rule: events only, "no TTL, no review dates, no scheduled sweep" (KS 5.1). (b) D9
point 6: stale by hash, a change that escapes its body marks entries resting on the users of the changed name, and a
clock since the last confirmation for entries that rest on no code. (c) Both: events change marks; the clock only
orders the re-checks D9 spends its budget on.

**Strengths and weaknesses.** (a) never expires a right entry for age; for entries that rest on no code it never looks
again, which the reinforcement-learning textbook warns may leave an error undetected "for a long time, if ever" (quoted
in D9). (b) looks again, but a clock that changes state is the time-based expiry the store rejected for reasons it
records. (c) keeps both.

**Choice.** (c). A mark changes only on an event: a footprint item differs from the trace (the store's lazy recompute
with early cutoff), kit v2's landing line classes a change as escaping (every entry whose reach holds a user of the
changed name is marked due for a check), a check fails, a mark against, a superseding entry. The clock never changes a
mark; it raises an entry's place in D9's upkeep queue.

**Why.** The store's footprint and trace are finer than D4's single hash and already specified; kit v2's classing of
escaping changes gives the second, reach-wide trigger the store lacks (its own limit: "whether the entry's check covers
the new site is never known from the store", KS 5.5).

**Refuted if.** Entries resting on no code are found wrong later at a rate the queue order did not lower.

---

## 5. The lookup, and where the store and the ranker join it

### J8. One code map for the three pieces that need one

**The record.** Kit v2's part 1: a map built from syntax alone, per file, no build, over-reporting, with what changed
together from the history; two outlets, the whole set to programs and "a ranked, bounded part" to a model. The ranker's
P2: one SQLite file per repository with files, spans (one per definition plus a skeleton span per file, from
tree-sitter), symbols, references, typed edges, commits and the files each touched, a word index; vectors beside it;
refreshed per commit and before each question from the working tree. The store's footprints: git blob ids, and symbol
spans from a later phase through a tree-sitter reader.

**Alternatives.** (a) Three maps. (b) One map: kit v2's part 1 built as the ranker's P2 stores; the store's footprints
point at its spans; the vectors are the ranker's layer on top, absent when the slot is empty.

**Strengths and weaknesses.** (a) lets each piece move alone and triples the refresh work and the chances that two
pieces disagree about what a span is. (b) gives one refresh path and one notion of span; its weakness is that a fault
in the map reaches all three.

**Choice.** (b). The map and the store stay two files (one is rebuilt from the code and history, the other from the
journal), joined by span id and content hash.

**Why.** The three describe the same facts in nearly the same form, all three from syntax without a build. Kit v2's
ranked outlet to a model is the ranker's output; the ranker's "who uses this name" and "what changed together" are kit
v2's reach and history; the store's planned symbol span is the map's span.

**Refuted if.** D11's refutation: the map cannot give identifiers and reach at the grain of a place on real codebases;
or the ranker's index, refreshed before each question, cannot keep pace with kit v2's landings.

### J9. The lookup: one path, five steps, and where each piece enters

| step | what it does | from which piece |
|---|---|---|
| 1. The question record | from the act: kind (an act at a place, a prompt, an edit, an error, a command), the text, the names it holds (paths and symbols found in the map's tables), the act's features (path, range, the symbols there, a command's words, an error's template), the time, and what the window already holds (its manifest). Scrubbed before anything else touches it | the ranker's question record (O1, P3); D4 point 1; the store's canonicaliser and scrubber (KS 4.1 step 1, 5.4) |
| 2. Candidates | **entries**: by reach (the map), by shared rare identifiers and the store's handles (identifier, template, frames, command context, pointer, intent, prose by word index), by "met before" (a settled entry for the same read or the same error); **code spans**: by the channels exact names, words, history, links and similar past changes in word form, and, when the slot is admitted, meaning and past changes by vector. The inner-node filters of D4 point 4 skip what cannot bear | D4 points 2 and 4; KS 3.3, 4.1 step 2; P4. Measured for the untrained code channels: on three repositories the fused shortlist of 64 files held 62 to 88 % of the right files on the change question (P, count 4) |
| 3. The check of each candidate | an entry: its trace against the code now (stale for this caller, named), its state (superseded dropped, contested shown as contested), its witness state (unconfirmed goes as a labelled hint), its "not when" discriminator; a code span: its hash against the working tree | KS 5.2; D4 point 3; D7 |
| 4. Binding first | settled entries whose reach holds the act's place are delivered whole, before anything is scored. Nothing ranks them away | D5 point 1; J10 |
| 5. Score and cut | the rest (unconfirmed entries, headlines, code spans) are scored by the untrained path or by the ranker (J11), then cut by one cost rule within the budget (J10), and packed: whole at the act's place, headlines at the map's neighbours, counts beyond | D4 point 5; KS 4.1 steps 3 and 4; P5 to P8 |

Before a session **acts on** a fix an entry prescribes (not before it reads it), the store's gate runs: the entry's own
check on the current tree, `applies` or nothing (KS 4.1 step 5). Delivery shows the fix's headline and that the gate
is due; the hook runs the gate when the session's next call would apply it.

**Alternatives for the join.** (a) Two lookups: the store's for knowledge, the ranker's for code. (b) One lookup with
the store and the ranker as sources and scorers at named steps. (c) The ranker ranks everything, binding entries
included.

**Strengths and weaknesses.** (a) is two calls per act, two budgets with no one to divide them, and two notions of
what the window already holds. (b) is one call, one manifest, one budget. (c) would let a learned score drop a ruling;
for do-not-apply entries the store's rule is "recall-first" because a miss lets a forbidden change through (KS 1.3).

**Choice.** (b). The store enters at steps 1 (canonicaliser, scrubber), 2 (handles and their word index), 3 (trace,
state, discriminators) and the gate before acting; its abstention features (an exact hit, IDF-weighted coverage, the
margin) are the untrained path's score for entries in step 5. The ranker enters at step 2 (vector candidates for code,
only when admitted) and step 5 (the score of what is not binding). Neither enters step 4.

**Why.** D2's rule: what decides is chance times harm. A binding entry's harm when missed is high and its relation to
the act is exact (reach is "a determination and not a likeness", D4's Why); exact relations are not scored. What is not
binding is a likeness question, which is where a learned score can help.

**Refuted if.** Step 0 (3) of the second design: reach and shared identifiers bring little beyond the place key; or the
one lookup is too slow at every act (open point 3).

### J10. The cut: one cost rule for entries and code, priced by residence

**The record.** The window part's placement rule (D2 point 2): an item delivered at the act costs about p·s·m/2 plus
p·(1 − c)·h when missed, where m is the calls left. The ranker's rule (P7): send a span's body if p ≥ t / (t + C), where
t is its tokens and C what the agent spends finding it alone (measured: a median of 1,908 tokens per needed file in 124
tasks of this owner's two projects, P count 3); a pointer if cheaper.

**The mismatch.** P7 counts a sent span's t once. Under the window part's cost law (D1) a token that enters is paid on
every later call: t·m counted, about t·(1 + 0.01·m) on the meter while the cache holds. In a long window P7 sends too
much; in a short worker it is about right.

**Alternatives.** (a) P7 as it is. (b) D2's form with a fixed harm. (c) One rule: deliver an item if p·M ≥ t·w, where p
is the chance it is needed, M the price of missing it (C for a code span; h for an entry, with C as its floor: a missed
entry costs at least the finding of it), and w the residence weight under the weighting D8 names (m counted; the meter
form beside it).

**Choice.** (c). With the slot empty, p for an entry is not a calibrated chance: the untrained path keeps D4's floor and
budget as set points and applies the rule only to code spans whose p it can estimate from the outcome log. When the
slot is admitted, p is its calibrated chance (P7's temperature and conformal shift).

**Why.** Both rules are expected cost in tokens; the window part's law adds the one term P7 lacks, residence. The
change makes the ranker's cut depend on where it delivers: more in a short worker, less in a long session.

**Refuted if.** The rule with residence delivers less and misses more than P7's in long sessions, measured as things
read again or worked out again (the window part's "miss seen by a program").

---

## 6. The trained ranker: a slot that must win on repositories it never saw

### J11. The slot's contract, its test, and what happens when it does not win

**The record.** Kit v2 (D91, its section 15): no trained part; "a trained part comes in only if it beats counting plus
retrieval on repositories it never trained on". The second design (D11 point 7): "a trained ranker could take the place
of the score later, under kit v2's own condition". The settled brief: a trained part is used where it lifts the result;
"no trained part" is a test to pass, not a ban. The ranker's own tests (O8, P12): whole repositories held out of all
training; questions dated after every base model's cut-off; the owner's private repositories as the cleanest test;
results per repository and per kind; the share of repositories where it is worse than word search plus counting (the
cross-project study it cites saw negative transfer on 30 % of pairs, quoted in O8).

**Alternatives for the slot.** (a) The ranker replaces the untrained path once trained. (b) A slot with the untrained
path's interface, admitted per kind of question by a test on unseen repositories; the untrained path always computed.
(c) Both run and their scores are blended.

**Strengths and weaknesses.** (a) is simplest and has nothing to fall back to on a repository where it transfers badly.
(c) hides which path is earning its place, and a blend learned on some repositories keeps their scale (the ranker's
own finding for scores, O2). (b) costs one cheap untrained computation per act, which the pipeline makes anyway for
binding entries and candidates.

**Choice.** (b).
- **Contract.** Input: the question record and the candidates with their features (step 2). Output: a calibrated chance
  per candidate. The untrained path fills the same interface with its score and its floor. Binding entries, refusals,
  the check of names and staleness never pass through the slot.
- **Admission, per kind of question** (issue or prompt, error, change; act-level entries later). On whole repositories
  never used in training, questions after the cut-offs: it is admitted if it lowers the needed items missed at equal
  or fewer delivered tokens, does not lower the share of correct fixes, and the share of those repositories on which it
  is worse than the untrained path is no larger than the share by which two runs of the untrained path differ on the
  same repositories. That last bound is kit v2's own test of the gate against stock (its D102), used here so that no
  number is chosen.
- **When it does not win.** The slot stays empty for that kind. The untrained path serves; nothing else in the pipeline
  changes, because the interface is the same. The record says which kind was not admitted and why. Training it again
  is a new hypothesis written under rule 9, never a sweep over forms.
- **At use, per repository.** Both paths are computed; the outcome log (what the session read and changed after a
  delivery) scores both. If on a repository the ranker's misses exceed the untrained path's by more than that same
  spread, that repository falls back. The log's bias is open point 7.
- **For entries.** The ranker as designed is trained on fixes (files changed), not on entries. No labels exist for
  entries until the outcome log holds (delivered, used, then a pass) across repositories. Until then the slot is empty
  for entries, and the store's untrained score serves.
- **Where it runs.** The ranker serves from a local process with a card (P, "Named choices": about 2 GB of 12 GB,
  estimated; the reader timed at 0.59 s for 64,000 tokens on this machine's card, measured, P count 5). A machine
  without one runs the untrained path; that is open point 16.

**Why.** The slot gives the owner's "trained part where it lifts the result" a place where its lift is measured on the
question it would answer, and gives kit v2's condition a concrete form. The trained part's likely lift sits where the
untrained lookup is blind: needs that share no name or place with their answer (D4 point 7), which are the ranker's
meaning and past-change channels and its reader. Measured so far for the untrained form of one of them: similar past
changes in word form raised the right files in the top 64 from 81.0 to 91.4, 67.9 to 78.8 and 83.2 to 85.4 % on three
repositories (P count 2; old data, commit messages as questions, so easier than real issues, as the record says).

**Refuted if.** O8 and P12: on held-out repositories after the cut-offs the trained path does not lower misses over the
untrained path; or its gain before the cut-off is more than twice its gain after (recall, not reading); or renaming
paths consistently costs more than a quarter of its gain.

---

## 7. The fixed start: the catalog's size (session 1's second point)

**The record.** D2: the catalog (T0) holds what nearly every act of a kind needs; "an item stays in T0 only while the
misses it prevents per call, times the cost of one miss, exceed its size". D10: its pair of errors is mistakes in a
session's first calls against its size on every call. No size is given. The fixed start on file is 60 to 90 K tokens a
call here (D2, from the refutation's record). The store's rule for the same file: "a rule stays a rule and stays
loaded; the store holds diagnoses", and the diagnostic detail moves out of the always-loaded file so it gets shorter
(KS 1.4, 8).

**Alternatives.** (a) A fixed budget in tokens. (b) A share of the window. (c) No chosen size: membership per item by
the earning rule, the size being the sum. (d) Today's fixed start, unchanged.

**What the placement rule says when worked through.** Carried in T0, an item of size s costs s·w (w its residence
weight over the session). Delivered at the act it costs about p·s·w/2 plus p·(1 − c)·h. So carrying pays only if
s·w·(1 − p/2) < p·(1 − c)·h. When the lookup always brings the item (c near 1) the right side is near zero and the item
never belongs in T0, whatever p. **The catalog is the set of items the lookup cannot bring, that are needed often, and
whose miss is costly.** Its size follows from three measured quantities per item (p, c, h) and is not a parameter.
(a) and (b) are ruled out by rule 7 (a size computed from nothing); (d) carries every item whether the lookup can bring
it or not.

**Choice.** (c).
1. *Membership.* An item is in T0 while it passes that test under the counted weighting (w = calls in the session);
   the meter's figure is shown beside it. The counted weighting decides here, unlike the routing test (D8 point 3),
   because T0 also fills every window of the kind on every call, which the meter does not price.
2. *What is outside the rule.* The platform's own fixed part (its system text and tool definitions) is not the kit's to
   cut. It is counted and reported, not managed.
3. *The start.* Today's kit-controlled start is split item by item with the counts of the second design's step 0:
   each item's p from recorded sessions; its c from the replay of the lookup (step 0 (3)); h from the record of misses.
   An item with a key the lookup matches moves to the store, as the store already proposes for the stories behind
   rules; an item with no key and a recorded miss stays (the first design's machine facts went in that way); the rest
   go to the store and earn their way back by measured first-call mistakes.
4. *When it changes.* T0 must be byte-identical across the sessions of a kind to be read from cache (D2 point 5). So
   membership changes only between jobs, by D10's bounded step with a dead band, and every change is counted as one
   fresh write of T0 per kind.
5. *What it predicts.* The kit's part of the catalog falls as the lookup's cover c rises. A ranker admitted under J11
   raises c for needs with no shared name, so it shrinks the catalog further. Hypothesis.

**Refuted if.** The catalog cut by this rule raises the mistakes of a session's first calls above its later calls (on
file before any change: 0.93 to 1.13 against 0.58 per 100 calls, the second design's table in its section 6); or the
counts give c near zero for most items (the lookup brings little), in which case the catalog stays near its size today
and the start does not fall.

---

## 8. Session 1's three points, settled

| point | settled | where |
|---|---|---|
| Does a lens count as a witness where no check exists? | No. A lens can only mark an entry against; agreement adds nothing. Witnesses: a check, use followed by a pass, the owner for a ruling; or a check made from the claim | J5 |
| The catalog's size | Not a parameter. The set of items the lookup cannot bring and that earn their place, item by item, counted weighting; changed only between jobs | section 7 |
| Where the knowledge store and the ranker join the lookup | The store at steps 1, 2, 3, the untrained score of step 5, and the gate before acting on a fix; the ranker at step 2 (vector candidates for code) and step 5 (the score of what is not binding), admitted per kind; neither at step 4 (binding) | J9, J11 |

---

## 9. What stays as each design has it

Nothing in this document changes a choice of the four designs beyond what J1 to J11 and section 7 state. In
particular: kit v2's eleven parts, three lanes, three gates and eighteen rules stand; the window part's D1 to D12 stand,
with D7 and D9 point 6 read through J5, D2's catalog through section 7, D5's budget through J6, D4's score through J9
and J11, D11 point 7 through J11; the store's journal, index, write path, handles, checks, footprints, abstention and
views stand, tuned as in 4.4; the ranker's O1 to O8 and P1 to P12 stand, with P7's cut priced by residence (J10) and
its admission made per kind (J11).

Each design's own test order stays its own: kit v2's four steps (its section 10), the window part's steps 0 to 3 (its
section 6), the store's phases to its pilot (KS 10), the ranker's counts before any training (O, P). In what order the
four are brought up together is open point 15.

---

## 10. Open points on how the pieces cooperate (listed, not solved)

1. **Two objectives in one dispatcher.** Kit v2 puts speed first and reports tokens without judging them; the window
   part prices every routing choice in tokens and aims at fewer mistakes. When rule 10 and the routing test disagree,
   which wins, and per lane or per job.
2. **One hook, one budget, four senders.** Binding entries, headlines and hints, the ranker's code pack, and kit v2's
   notices (escaping changes, registered reads, the line's warning) all add text at one hook capped at 10,000
   characters a delivery (the platform's page, quoted in D5). How the budget is divided, in what order, and what is
   dropped when it is full.
3. **Time per act.** A lookup at every tool call: the store's command line ran at 170 to 220 ms a run on that machine
   (KS 7.7, measured there, mostly process start); the ranker's reader at 0.59 s for 64,000 tokens (measured). Which
   acts run the full path, which the cheap checks only, and whether the reader runs at every act or only at a prompt,
   an edit and an error (as P9 has it).
4. **Site record and store views.** Kit v2's site record already hands a worker its area's conventions and running
   account; the store's views and act-level deliveries hand overlapping material. Which is authoritative when both
   exist, and how much act-level delivery adds for lane 2.
5. **Promotion against loaded prefixes.** The store's upkeep promotes settled entries into the site record (T1); kit v2
   loads prefixes ahead and keeps them byte-stable for the cache; a promotion changes the record and stales every
   loaded prefix of the area. When promotions apply relative to loaded sites.
6. **Which entry a pass witnesses.** Use followed by a passing check is a witness (D7), but one act may follow several
   deliveries, and a check can pass for other reasons. How credit is given, and how kit v2's discarded attempts and
   stopped losers count.
7. **The outcome log is shaped by what was delivered.** A session reads what it is given, so the log favours the path
   that delivered. The per-repository fallback of J11, the set points of D10 and the ranker's later training on entries
   all rest on that log.
8. **Feedback loops on overlapping errors.** D10's set points, the ranker's per-repository conformal shift, the
   store's thresholds frozen for tests, and kit v2's rates measured on the job act on overlapping errors. Whose step
   goes first, and how swings are kept out (D10's own refutation).
9. **What the ranker learns against what a session needs.** The ranker's labels are a fix's changed files (P: "Labels
   are the edit set"); the window part's need is what an act needs in front of it, read-only files included.
10. **One entry form or two.** Kit v2's fixed-form entry per place (decided, found about neighbours, half done) and the
    store's entries of one claim: whether the session writes claims and a program groups them, or a program cuts the
    fixed form into claims.
11. **What crosses repositories.** The store is per repository and machine; the ranker is trained across repositories;
    kit v2's memory is per codebase. Which entries may serve another repository (facts about a tool or the machine),
    and under which scrubber.
12. **One start packet or two.** Kit v2's lane 1 session gets "a packet made by a program"; the window part has T2. One
    builder or two, and who decides what is pinned.
13. **Entries from work that is thrown away.** Kit v2 starts work in excess and throws the losers away between gates.
    Whether their dead ends are entries, and how they are kept from crowding the store.
14. **The store's diff arm at kit v2's gates.** Its warnings move from four moments of a pull request to the sorter and
    the landing line; its false-alarm ceiling was measured against a pull request's history, not against kit v2's
    batches.
15. **The order of bring-up.** Four inner-first test orders (kit v2's steps 1 to 4; the window part's steps 0 to 3; the
    store's phases to its pilot; the ranker's counts, then training). Which runs first, and which can run before kit v2
    exists (the window part's D11 point 4 names what can).
16. **Machines without a card, and codebases without checks.** The ranker needs a local card and a container; kit v2
    is meant for any person's machine and codebase; the store's executable checks need the codebase's own check runner.
    How the pipeline degrades on each.

---

## 11. Standing and limits

| standing | what |
|---|---|
| measured, with where | the store's write-path failures and freshness timings on that machine (KS 3.1); its lookup's wall time (KS 7.7); its diff rule's warning share over one repository's history (KS 9); the ranker's untrained shortlist shares, channel P's added share, C, clean-anchor shares and reader speeds (P counts 1 to 5, three repositories, old data); the first-call mistake rates (the second design's section 6, from its record) |
| quoted | the platform's hook cap and placement (D5); the papers the store's register quotes (KS 2.3), not read here; the textbook remark on undetected errors (quoted in D9) |
| hypothesis, reasoned here | J1 to J11; section 7's reading of the placement rule; the prediction that an admitted ranker shrinks the catalog |
| hypothesis, carried from the four designs | everything else; none of the four is built |

Limits:
- One session of one model family wrote this, from designs written by sessions of the same family. Nobody else has
  checked it. The counts and the trials named in each design are the check.
- The store's sections 2, 8, 10 and 12 were not read in full; its record of critiques may hold a reason against a
  tuning in 4.4 that this session did not see.
- The two figures this document leans on that no design has measured: the share of an act's needs the lookup can bring
  (c), and whether sessions heed what is delivered. Both are the second design's step 0 (3) and step 1.
- Section 10 is a list. Several of its points could change a join once answered (points 1, 2, 3 and 7 most).

---

## Picture

Content for session 3. Top-down. One lane per piece, each a pipeline of steps left to right, lanes stacked in the order
below. Colours as in kit v2's picture: blue a program with no model in it, amber a model session, green both; purple
for the trained slot. Dashed lines for what is conditional (the slot when empty, work going back). Small parts folded
under the named steps; nothing cut. Light background, readable at about 1,870 px wide.

**Title:** Session tree in harness kit v2: one pipeline with the knowledge store and a trained ranker.
**Subtitle:** Nothing built. A design for testing.

### Lane A. Kit v2: one job (green)
1. **Code map and memory** (blue). Under it: names and their users; what changed together; one map shared.
2. **Gate picks the lane** (green). Under it: one session; site pipeline; search.
3. **Plan and load sites** (green). Under it: planners by levels; site record and prefix loaded ahead.
4. **Dispatcher hands out work** (blue). Under it: claims and leases; finishes soonest (rule 10); routing test beside it.
5. **Worker acts** (amber). Under it: one place; proposes, never writes the user's files.
6. **Sorter checks** (blue). Under it: cheap checks in order; refusal checks.
7. **Landing line** (blue). Under it: batches; classes each change; tells readers.
8. **Whole check and lenses** (green). Under it: check beside the work; lens reads landed work.
9. **Hand back** (blue). Under it: whole check on the result; user's code changed once.

### Lane B. Window part: one session (green)
1. **Start small** (blue). Under it: catalog; site prefix; start packet.
2. **Hook at each act** (blue). Under it: takes the act's features.
3. **Deliver, refuse, check names** (blue). Under it: binding whole; headlines; names that do not exist.
4. **Gate on what enters** (blue). Under it: read cut to the place; big output kept in the record; bulk work in a child window.
5. **Act runs** (amber).
6. **File the entry** (amber). Under it: one claim each; at every place boundary.
7. **Route the next unit** (blue). Under it: stay, split or merge; one test.
8. **Backstop line** (blue). Under it: compaction blocked; reaching it logged.

### Lane C. Lookup (blue)
1. **Question record** (blue). Under it: kind; text; names; features; scrubbed.
2. **Find candidates** (blue). Under it: entries by reach and keys; code by channels.
3. **Check each one** (blue). Under it: stale; state; witness.
4. **Binding first** (blue). Under it: by exact reach; never ranked away.
5. **Score the rest** (blue, with a purple socket). Under it: untrained score, or ranker if admitted.
6. **Cut and pack** (blue). Under it: one cost rule; within budget.

### Lane D. Knowledge store (blue, the entry's text written by amber)
1. **File as written** (blue). Under it: journal; never overwritten.
2. **Test at entry** (blue). Under it: form; names resolve; repeat or contradiction.
3. **Unconfirmed: a hint** (blue).
4. **Witness** (blue). Under it: check passes; use then pass; owner's word. Lens: only against.
5. **Settled: binding** (blue). Beside it, a small branch: **Contested**.
6. **Invalidate on change** (blue). Under it: footprint differs; escaping change.
7. **Upkeep off the path** (blue). Under it: views by worth; promote to start; cold.
8. **Counts for set points** (blue). Under it: misses; unused deliveries; never zero for unknown.

### Lane E. Trained ranker: a slot (purple)
1. **Train on many repositories** (purple). Under it: whole repositories held out.
2. **Calibrate on unseen ones** (purple).
3. **Admission test** (purple). Under it: per kind; against the untrained path.
4. **Serve, or slot stays empty** (purple; the "empty" branch dashed, pointing to "untrained path serves").
5. **Shadow check per repository** (blue). Under it: falls back if worse.

### Lines between the pieces (label each in a few words)
- A1 Code map → C2 Find candidates: "names, users, reach".
- A1 Code map → E1 and E5: "same index".
- C6 Cut and pack → A3 Plan and load: "ranked part of the map".
- A3 Plan and load → B1 Start small: "site prefix".
- A4 Dispatcher ↔ B7 Route the next unit: "which window".
- A5 Worker acts → B2 Hook at each act: "each tool call".
- B2 Hook → C1 Question record: "act features".
- C6 Cut and pack → B3 Deliver: "delivered text".
- D5 Settled (and D3 hints) → C2 Find candidates: "entries and keys".
- D6 Invalidate → C3 Check each one: "stale marks".
- E4 Serve → C5 Score the rest: "chance per item" (dashed: only when admitted).
- B6 File the entry → D1 File as written: "new claim".
- A6 Sorter and A8 Whole check → D4 Witness: "check results".
- A7 Landing line → D6 Invalidate: "escaping change".
- D5 Settled (refusal checks only) → A6 Sorter: "refusal checks".
- D7 Upkeep → B1 Start small: "promoted to catalog and site record".
- D8 Counts → a small "set points" tag on lanes B and C, and → E5 Shadow check: "outcome log".
- Work going back (dashed, as in kit v2's picture): A6 → A5 "failure back"; A8 → A4 "fault re-opens place".

### Small marks
- A numbered dot on each line where an open point of section 10 sits: on A4 ↔ B7 (1), on C6 → B3 (2, 3), on D7 → B1
  (5), on A6/A8 → D4 (6), on D8 → E5 (7), on D8 → set points (8). A strip at the foot lists the sixteen open points by
  number in three or four words each: 1 speed against tokens; 2 one hook budget; 3 time per act; 4 site record against
  views; 5 promotion against loaded prefixes; 6 which entry a pass witnesses; 7 log shaped by delivery; 8 loops on
  shared errors; 9 edit set against need; 10 one entry form; 11 entries across repositories; 12 one start packet;
  13 entries from discarded work; 14 diff arm at kit gates; 15 order of bring-up; 16 no card, no checks.
- A key in a corner: blue program; amber model session; green both; purple trained slot; dashed conditional or going
  back.
