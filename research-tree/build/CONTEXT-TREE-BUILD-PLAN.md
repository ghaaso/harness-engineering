# The session tree pipeline: the build plan (2 December 2026)

Written by session 4 of the pipeline step (kind analyse; Opus, high effort), from the brief
`research-tree/build/briefs/CONTEXT-TREE-PIPELINE-BRIEF-2026-12-02.md`, section "Session 4". State file:
`research-tree/build/CONTEXT-TREE-BUILD-PLAN-STATE.md`. **His words, quoted in full in that brief, outrank this file.**
Nothing in them disagrees with the brief. Required by r57-0034 before any start. Nothing was built, run or measured
for it, except three readings of this PC (transcript folder sizes, free disk, free memory) named where used.

It applies `harness-kit/ORCHESTRATION.md` (the guide) and `.claude/hooks/tier-routes.json` (the routes) and adds no
orchestration rule of its own (r58-0077). Marks: **[m]** measured, with the record or file; **[o]** observed; **[q]**
quoted; **[c]** computed from marked figures, formula shown; **[h]** hypothesis.

## 0. The answer

1. **Five stages, in the architecture's order of tests** (its section 9; the second design's section 6; D11 point 4):
   **0** counts over past sessions, no model call in them; **1** the hook on one long session with a hand-made store and
   one map; **2** the write path on one job with two successors; **3** routing on real jobs; **4** the ranker slot's
   admission, when the file-finding build hands back a trained ranker. Each stage starts only if the one before does
   not refute its part (section 3 says which result changes what).
2. **One top session** (orchestrate, Opus, high) starts every piece; no middle level; no session in this build has
   children of its own, so no Fable (r57-0035).
3. **Tokens, expected 573 M; cap 799 M** [c, section 5], by stage: 0: 38 M (cap 59); 1: 107 M (cap 167); 2: 149 M
   (cap 211); 3: 266 M (cap 342); 4: 14 M (cap 20). Two thirds of it is the trial sessions of stages 1 to 3, which run
   the work under test; the builds are small.
4. **Nothing of it fits before the weekly reset** at the protected line: the meter read 78 % at 10:25 UTC, the line is
   74.5 % now [c, section 6]. Stage 0 starts at the reset, 2026-12-07 12:00 UTC, or earlier on his word.
5. **His word is needed on:** the plan and its cap; each run named in section 4 (sources and sizes there); the start of
   each stage after its predecessor's verdict.

## 1. What exists today, read from the repository (not from memory)

| piece | state | how known |
|---|---|---|
| Kit v1 (`harness-kit/`) | built: eleven Rust programs (`kit-unit`, `kit-queue`, `kit-check`, `kit-tokens`, `kit-window-ceiling`, `kit-tier-hook`, the gates) in `harness-kit/rust/target/release/` | [o] listed 2026-12-02 |
| Kit v2 (`harness-kit-v2/`) | a design only: `ARCHITECTURE.md`, `README.md`, the diagram. No code. Handed to the partner to build | [o] listed; `KIT-ARCH-CURRENT.md` section 6 |
| The knowledge store | a design only (`docs/program/KNOWLEDGE-STORE-DESIGN-2026-11.md`); `tools/ks` exists in no repository on this PC | [o] searched 2026-12-02 |
| The window part | a design only (`CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`) | [o] |
| The file-finding build (the ranker) | running (`MODEL-BUILD-STATE.md`): landed mb-ENV, mb-FIX, mb-REPLAY, mb-PARSE, mb-QUEST, mb-TRAIN, mb-POD, mb-EVAL, mb-STORES, mb-LABEL, mb-FLOOR; mb-CHAN, mb-GCOL, mb-CALIB started 10:22 UTC. Its own plan leaves out the store refresh at use (C09) and the pack, hooks, `locate()` tool and outcome log (C65) | [o] the state file; `MODEL-BUILD-ORCH.md` section 3 |
| Past sessions to count | 5,545 transcript files, about 11.0 GB, under `C:/Users/User/.claude/projects/`, over at least 15 working folders (the largest: the product repository 2.6 GB, this repository 2.1 GB, the clinic folders, onrecord) | [m] `find` and `du`, 2026-12-02 10:30 UTC |
| Machine | C: 20 GB free; 6.6 GB memory free with the model build running | [m] 10:36 UTC |

So this build builds the window part, the lookup and the tuned store; it reuses the model build's landed map code and
evaluation package; it builds the model build's C09 and C65 (they are the same things as the lookup's map refresh, the
hook, the pack and the outcome log, J8 and J9), so the model build must not build them again; and where a kit v2 part is
needed and not built, it uses kit v1 or a named stand-in (section 3, per stage).

## 2. The tree, the code and the landing

```
top (orchestrate, Opus, high)          state: research-tree/build/CONTEXT-TREE-BUILD-STATE.md
 |- stage 0: 0.1 locate · 0.2 build · 0.3a build-invariant · 0.3b build · 0.4 refute · 0.5 run · 0.6 analyse
 |- stage 1: 1.0 run · 1.1a, 1.1b, 1.2 build-invariant · 1.3, 1.4 build · 1.5 analyse · 1.6 four trial sessions · 1.7 run · 1.8 analyse
 |- stage 2: 2.1, 2.2a, 2.2b build-invariant · 2.3 build · 2.4 analyse · 2.5 twelve trial sessions · 2.6 run · 2.7 analyse
 |- stage 3: 3a.1, 3a.2 build-invariant · 3a.3 analyse · 3a.4 sixteen trial sessions · 3a.5 run, read · 3a.6 analyse
 |           (3b: two build-invariant units inside kit v2's dispatcher, when the partner's dispatcher exists)
 `- stage 4: 4.1 build · 4.2 run · 4.3 analyse
```
- **Flat** [q, guide section 2]: a helper in the middle hears its children only by polling (r57-0418). Builders are the
  lean types (`lean-build`, `lean-run`, `lean-read`, `lean-refute`, `lean-analyse`, `lean-locate`): no helpers of their
  own. Trial sessions are leaves.
- **Code** lives in one folder per piece under `research-tree/build/ctree/` (`counts/`, `lookup/`, `hook/`, `store/`,
  `route/`, `slot/`), beside the model build's `model2/`; the hook as a program in kit v1's Rust workspace, because a
  node start costs 170 to 220 ms a run [m, KS 7.7] and the hook runs at every tool call (S5); the lookup and the store
  as one resident Node 24 process on the store's own stack (`node:sqlite`, KS 3.1), so no install. Nothing is written
  under the model build's gated root; its landed code is read and called through its image `d2-embed-gpu:4` with the
  network off.
- **Landing**: kit v1's `kit-unit` [o, built and tested, guide; `ARCHITECTURE.md` section 16] in its own clone,
  `C:/ctree-build/repo` (as the model build keeps `C:/model-build/repo`), units on `u/ct-<unit>`, the landing line
  `build` of that clone, never pushed; each unit's own tests are its landing check; folded into `bilal/build` when a
  stage ends, the commit on his word.
- **Trial copies**: git worktrees at the task's base commit under `C:/ctree-build/trials/<stage>-<arm>-<n>`, outside
  Documents, one per session.

## 3. The pieces, stage by stage

Figures per role [the bases]: **Opus builder unit** (build-invariant, high) expected 8 M, limit 22.5 M [m: the model
build's lean Opus units, median about 8 M, the dearest with its repair 22.51 M; `MODEL-BUILD-STATE.md`, recount of
09:44 UTC 2026-12-02; the guide's 32.3 M, r57-0173, is a unit with helpers of its own, which none here has]. **Sonnet
builder unit** (build, medium) 3.0 M, limit 6.6 M [m: that build's Sonnet units 1.8 to 3.7 M; the limit is the top of
seven Sonnet test builders, 4.3 to 6.6 M, as quoted in `MODEL-BUILD-ORCH.md` section 3]. **Haiku locate** (low) 0.8 M,
limit 1.1 M [m, r57-0173]. **Sonnet run** (medium) 1.55 M, limit 2.3 M [m, r57-0188]. **Sonnet read** 2.05 M, limit
2.7 M [m, r57-0188]. **Opus analyse** (high) 3.72 M, limit 8.1 M [m, r57-0188 mean; hc1-0110 median]. **Opus refute**
(high) 10.6 M, limit 13.4 M [m, r57-0173, range 10.0 to 13.4]. **Long trial session** (test, Sonnet, medium) 14 M,
limit 28 M [m, r57-0173: a first builder helper to its 330 K checkpoint, 14 to 28 M; an Opus figure used for Sonnet by
token count, h]. **Successor trial session** (test, Sonnet, medium) 5.5 M, limit 6.6 M [the Sonnet test builders above].
Efforts are the lowest each route lists [q, routes; guide section 8: the lower one wherever the output is the same].
The trial sessions are kind **test**, whose route is Haiku or Sonnet; Sonnet, because the store records that smaller
models can do worse with memory than without (KS 9, quoted there), and kit v2's place writers are a faster model.
**Not tested by it: Opus long sessions** (kit v2's lane 1 planners).

Every brief: the goal, the files as paths, `Deliverable: <path>`, the limit line `token limit N M (expected about E M,
basis <id>)`, a return under 2 K tokens, the done line last, his words pointed at with the line that they outrank it
[q, guide section 4]. Until the top records the model build's counted unit costs as its own basis (`kit-tokens
--basis`, guide section 3), the Opus and Sonnet builder lines cite r57-0173.

### Stage 0. Counts over past sessions (no model call in the counts)

Built: a reader of transcripts and the counts of the second design's step 0 (1) to (7), with the first counts that
decide the lookup: the replay of the access path, which is the brief's "how often exact names would have found what
was needed"; the catalog's per-item p, c, h (section 7 of the architecture); D11's share of a job's calls made by
sessions other than short workers. The store's handle kinds (prose paraphrase, error template, command context,
intent) are a route in the replay, so the store's own first count (KS-0, repeats a symptom-keyed store could serve)
is met inside it, across repositories rather than one.

| # | piece | kind, model, effort | needs | E | limit |
|---|---|---|---|---|---|
| 0.1 | which transcript folders have a git repository with history covering their sessions' dates; files and sizes per folder; disk the maps need | locate, Haiku, low | | 0.8 | 1.1 |
| 0.2 | the reader: per call its act (tool, path, range, command words, error template), the window's size and its composition by use (catalog, packet, items referred to again, never again, own output); counts (1), (2), (7), D11's share, each catalog item's p | build, Sonnet, medium | 0.1 | 3.0 | 6.6 |
| 0.3a | the replay of the access path (3): for every item read again or worked out again, whether the place key, reach, shared rare identifiers, or a store handle would have brought it; the unused share at each budget; each catalog item's c and h. Maps per repository as of each session's commit from mb-STORES | build-invariant, Opus, high | 0.2 | 8 | 22.5 |
| 0.3b | names used that did not exist (4); reach widths, co-use not adjacent in the map's order, repeats across jobs (5); tokens under D8's test against a fixed line (6) | build, Sonnet, medium | 0.2 | 3.0 | 6.6 |
| 0.4 | one blind review of 0.3a and 0.3b before the run, one changed statement per count that a test must catch (the one review of this build) | refute, Opus, high | 0.3a, 0.3b | 10.6 | 13.4 |
| 0.5 | the run over the corpus, in the image with the network off, through the queue, in the background with a log | run, Sonnet, medium | 0.4 | 1.55 | 2.3 |
| 0.6 | the verdict: each count against its refutation condition; the starting sizes (delivery budget, reach filters, catalog items); what changes below | analyse, Opus, high | 0.5 | 3.72 | 8.1 |

Why the one review sits here and nowhere else [q, guide section 6; his words of r58-0079 against review after
review]: every later stage starts or not on these counts, so a silent fault in them is paid by the whole build; later
stages are judged by their own trials.

**Which result changes the plan, and how** (the refutation conditions are the second design's section 6 and the
architecture's J-blocks):

| count | result | what changes |
|---|---|---|
| (3) the replay | reach and shared identifiers bring little beyond the place key, or deliveries go mostly unused at every budget | D4 and D5 fall: stage 1's lookup and hook are not built; what is left is the first design's line with a tested write path (stage 2 alone, entries carried in the start packet); the ranker slot becomes the only route to cover, and stage 1 is re-planned around the ranker's channels after stage 4 |
| (3), store handles | prose, template and intent handles add nothing beyond names | 1.4 builds exact keys only; the word index and abstention of KS 4.1 wait |
| (1) composition | little dead weight in long-running sessions' windows | stage 3's routing and D6's gate have little to give: 3a.1 shrinks to the backstop line; 1.2 keeps delivery and the check of names |
| D11's share | nearly all calls are made by short workers | D11's own refutation: routing has nothing to do; stage 3 is not built |
| (4) names | names that did not exist are rare | the check of names leaves 1.2 |
| (5) reach widths | reach sets are wide | the inner-node filters of D4 point 4 move into 1.1a; headlines first within the budget |
| (6) routing | the routing test gives the same tokens as a fixed line | J1's refutation: stage 3 keeps the line, 3b is not built, kit v2 keeps rule 10 and reports tokens |
| section 7's c | c near zero for most catalog items | the catalog stays near today's size; the catalog cut leaves 3a.2 |

### Stage 1. The hook on one long session, a hand-made store, one map

Rests on kit v2, not built: the map (part 1) → mb-STORES with a refresh (1.3); the site record and loader (part 3) →
none, the session starts from the repository's own instruction files; the ledger's window manifest (part 5) → kept by
the hook from the session's own transcript until the ledger owns it (J3). The tuned store comes in on its read side
(handles, word index, abstention, the keys of S6, the marks of S10; tunings S3, S4, S5, S8). The ranker slot comes in
as its interface only (J11's contract), filled by the untrained path; the code channels are the model build's mb-CHAN.

| # | piece | kind, model, effort | needs | E | limit |
|---|---|---|---|---|---|
| 1.0 | probe: whether a program can start, resume and end a Claude Code session here, and whether a fork reads its parent's cache (kit v2 section 12: not exercised) | run, Sonnet, medium | | 1.55 | 2.3 |
| 1.1a | the lookup, first half: the question record with the scrubber, candidates by reach and keys and code channels, the check of each candidate, binding first (J9 steps 1 to 4); lands the interface first | build-invariant, Opus, high | stage 0 | 8 | 22.5 |
| 1.1b | the lookup, second half: the untrained score, the cut by J10's rule, the pack, the slot interface (J11), the outcome log | build-invariant, Opus, high | 1.1a's interface | 8 | 22.5 |
| 1.2 | the hook: the act's features, delivery, refusal of a binding a program can check, the check of names, the read cut to the place (D6), the read-event log, the manifest | build-invariant, Opus, high | 1.1a's interface | 8 | 22.5 |
| 1.3 | the map of the trial repository from mb-STORES, refreshed per commit and from the working tree (the model build's C09), with span ids and hashes (J8) | build, Sonnet, medium | | 3.0 | 6.6 |
| 1.4 | the store's read side over a hand-made file | build, Sonnet, medium | 1.1a's interface | 3.0 | 6.6 |
| 1.5 | the trial's task (a recorded task, replayed at its base commit) and the hand-made store: the repository's record of rulings and measured facts, and the items stage 0 found read again or worked out again there; how "an act against a binding" is known | analyse, Opus, high | stage 0 | 3.72 | 8.1 |
| 1.6 | the trial: the task with the hook and without, two starts each (4 sessions) | test, Sonnet, medium | all above | 4 × 14 | 4 × 28 |
| 1.7 | the counts of the trial with stage 0's reader, the hook's log and its time per act | run, Sonnet, medium | 1.6 | 1.55 | 2.3 |
| 1.8 | the verdict; the starting set points for stage 2 | analyse, Opus, high | 1.7 | 3.72 | 8.1 |

Read (step 1): acts against a binding entry; names flagged and corrected; deliveries used; calls to the first
state-changing call; tokens that enter and are never referred to again; checks failed; time per act (open point 3).
**Changes the plan:** sessions act against delivered bindings as often as without → the first aim has no mechanism:
stages 2 and 3 are not built, the store's code is left unwired. Calls to the first state-changing call do not fall →
routing would nearly always say stay: stage 3 shrinks to the line. Time per act large enough to slow the session →
the cheap-checks-only path for most acts is decided before stage 2 (open point 3 is then answered by a measurement, not
solved here). Unused share high at every budget → J6 refuted: delivery only of binding entries. Not tested by it: the
hook's budget shared with kit v2's notices (open point 2), since kit v2 sends none yet.

### Stage 2. The write path, one job with two successors

Rests on kit v2, not built: places (part 4) → the job cut into places by hand in 2.4; the sorter, landing line and
whole check as witnesses (parts 7 to 9) → kit v1's `kit-unit` landings and the repository's own test command; the
ledger (J3) → the entry ids kept in the job's state file. The tuned store comes in on its write side: KS-1's journal and
index, the write gate's subset and KS-3's declarative runner (KS section 10), tuned by S1, S2, S7, S9, S11. Not taken:
KS-4's curated seed (replaced by filing at the place boundary), KS-5's pilot (the trials of stages 1 and 2 are the
comparison), KS-6a and 6b's executable checks (pulled in only if J5's refutation holds, below), KS-7 (the hook), KS-8
(a second host: the home is per repository and machine, S11).

| # | piece | kind, model, effort | needs | E | limit |
|---|---|---|---|---|---|
| 2.1 | the journal and index core with the widened kinds, the state marks and the per-repository home | build-invariant, Opus, high | stage 1 | 8 | 22.5 |
| 2.2a | filing by a program, the test at entry (form, names resolve on the map, repeat or contradiction, scrubber), the witness states (J5: a lens only against) | build-invariant, Opus, high | 2.1's interface | 8 | 22.5 |
| 2.2b | invalidation by events (J7: footprints as the map's spans; an escaping change marks entries due) and the refusal class (J4: control pair, mutants, self-match, selectivity) | build-invariant, Opus, high | 2.1's interface | 8 | 22.5 |
| 2.3 | the entry at the place boundary through the hook; the witness feed from landings and tests; the "latest wins" arm | build, Sonnet, medium | 2.1's interface | 3.0 | 6.6 |
| 2.4 | the job, cut into places; the successors' hand-overs; how a wrong entry is known | analyse, Opus, high | stage 1 | 3.72 | 8.1 |
| 2.5 | the trial: tested-and-witnessed against latest-wins, two starts each; a first session and two successors per run (4 long + 8 successor sessions) | test, Sonnet, medium | all above | 4 × 14 + 8 × 5.5 | 4 × 28 + 8 × 6.6 |
| 2.6 | the counts: wrong entries that reach a successor; rework; the write path's time per entry | run, Sonnet, medium | 2.5 | 1.55 | 2.3 |
| 2.7 | the verdict | analyse, Opus, high | 2.6 | 3.72 | 8.1 |

**Changes the plan:** wrong entries reach successors as often as with latest-wins → J4 and D7 fall: stage 3 runs with
owner rulings as the only binding entries. The write path cannot keep up with an entry per place → J2's refutation:
own index tables per kind, still one journal, before stage 3. Most claims never meet a use followed by a pass → J5's
refutation: KS-6a and 6b's executable checks are planned and priced as their own piece before stage 3 (not in this
cap: their Docker slot and two Opus units, about 16 M expected at the figures above).

### Stage 3. Routing on real jobs

**3a, buildable without kit v2's dispatcher:** routing for lane 1 (one long session: stay, split or a fresh window
started by a program, if probe 1.0 passed; else by the top on his typed turns). Rests on kit v2, not built: the ledger
and dispatcher (part 5) → the window manifests from stage 1 and the routing test as a program; the loader (part 3) →
the start packet T2 alone. The tuned store comes in with upkeep, the views that move set points (KS 4.5, S9, S10) and
promotion to the catalog and site record.

| # | piece | kind, model, effort | needs | E | limit |
|---|---|---|---|---|---|
| 3a.1 | the routing test (D8), the hand-over to a fresh window with its packet, the backstop line (`kit-window-ceiling`, compaction blocked by setting) | build-invariant, Opus, high | stage 2 | 8 | 22.5 |
| 3a.2 | upkeep off the path (D9), set points by a bounded step between jobs and frozen during a comparison (D10, S9), the catalog per kind (section 7) and promotion | build-invariant, Opus, high | stage 2 | 8 | 22.5 |
| 3a.3 | the jobs and the four arms: stock as shipped, an earlier compaction at the same token count, the first design's line, the routing; one repository not his, named with source and size for his word | analyse, Opus, high | stage 2 | 3.72 | 8.1 |
| 3a.4 | the trial: 2 jobs × 4 arms × 2 runs (16 sessions), at most 5 at once | test, Sonnet, medium | all above | 16 × 14 | 16 × 28 |
| 3a.5 | the counts per arm (tokens per accepted unit counted and on the meter, fresh and cached apart; time; compactions; faults after the hand-back) and the read of hand-over fidelity | run and read, Sonnet, medium | 3a.4 | 1.55 + 2.05 | 2.3 + 2.7 |
| 3a.6 | the verdict | analyse, Opus, high | 3a.5 | 3.72 | 8.1 |

**Changes:** tokens per accepted unit not below the earlier-compaction arm, counted and on the meter → the token aim
is refuted: kit v2 keeps its rule 10 and reports tokens; 3b is not built.

**3b, inside kit v2** (not scheduled; starts when the partner's dispatcher and ledger exist; open point 15): the routing
rule beside rule 10 with both recorded (J1), manifests and entry ids in the ledger (J3), the witness feed from the
sorter, landing line and whole check (J4), escaping changes to invalidation (J7), refusal checks at the sorter: two
build-invariant Opus units (16 M, limit 45 M), a replay of how often the two rules disagree (run, 1.55 M) and a verdict
(analyse, 3.72 M): **21.3 M expected, priced into that build, not into this cap.**

### Stage 4. The ranker slot's admission

The ranker's training is the file-finding build's (`MODEL-BUILD-ORCH.md`). This plan meets it at three places: it
reads that build's landed map and channels (stages 0 and 1); it builds that build's C09 and C65 (1.3, 1.1b, 1.2); and
it admits a trained ranker per kind of question only when that build hands one back with its own comparison done.

| # | piece | kind, model, effort | needs | E | limit |
|---|---|---|---|---|---|
| 4.1 | the adapter: the slot calls the ranker's served process; both paths computed; the per-repository fall-back (J11) | build, Sonnet, medium | a trained ranker | 3.0 | 6.6 |
| 4.2 | the admission run per kind, on repositories never used in training, questions after the cut-offs, both paths, through the model build's evaluation package (mb-EVAL) | run, Sonnet, medium | 4.1 | 1.55 | 2.3 |
| 4.3 | the admission verdict per kind, by kit v2's bound (D102: no worse on more repositories than two untrained runs differ) | analyse, Opus, high | 4.2 | 3.72 | 8.1 |

**Changes:** not admitted for a kind → the slot stays empty for it; nothing else changes (the interface is the same).
For entries the slot stays empty until the outcome log, kept from stage 1 on, holds labels across repositories.

## 4. What is run, for his word (CLAUDE.md rule 3)

| stage | run | source and size |
|---|---|---|
| 0 | the counts | this PC's transcripts, `C:/Users/User/.claude/projects/`, 5,545 files, about 11.0 GB [m]; the git histories of the repositories they worked in, on this PC; maps by the model build's code in its existing image, network off. No download. No transcripts of repositories not his exist on this PC; none is fetched in this plan |
| 1 | probe 1.0; the trial 1.6 | a few headless sessions of a few calls; 4 Sonnet sessions, at most 4 × 28 M, on one recorded task in a copy of the repository 1.5 names |
| 2 | the trial 2.5 | 12 Sonnet sessions, at most 4 × 28 + 8 × 6.6 M, on one job in one of his repositories |
| 3 | the trial 3a.4 | 16 Sonnet sessions, at most 16 × 28 M, on two jobs; one repository not his, a download named with source and size by 3a.3 before his word |
| 4 | the admission run | the trained ranker on the PC's card (about 2 GB of 12 GB, estimated in the ranker's design), through the card gate, after the model build's own word on the card |

A trial of Claude Code sessions needs the network to reach the model, so rule 3's container with the network off holds
for the counts, the checks and the store's tests, not for the trial sessions themselves [o].

## 5. Tokens, per stage and in all

Top session: 0.16 M a message expected [m, r58-0200: 3.90 M over 24 messages at windows of 138 to 210 K], 0.24 M at
most [m, r57-0173]; about three messages per start plus ten per stage; one hand-over per stage at 2.3 M [m, r57-0171
and r57-0173 as `MODEL-BUILD-ORCH.md` section 8 uses them].

| stage | pieces, E | top, E | stage E | largest wave's limits above E | top's margin | cap |
|---|---|---|---|---|---|---|
| 0 | 30.67 | 31 messages, 4.96 + 2.3 = 7.26 | 37.9 | 0.3a and 0.3b: 14.5 + 3.6 = 18.1 | 2.5 | **59** |
| 1 | 96.54 | 49 messages, 7.84 + 2.3 = 10.14 | 106.7 | the trial: 4 × 14 = 56 | 3.9 | **167** |
| 2 | 135.99 | 67 messages, 10.72 + 2.3 = 13.02 | 149.0 | four first sessions: 56 | 5.4 | **211** |
| 3a | 251.04 | 76 messages, 12.16 + 2.3 = 14.46 | 265.5 | five sessions at once: 70 | 6.1 | **342** |
| 4 | 8.27 | 19 messages, 3.04 + 2.3 = 5.34 | 13.6 | one analyse: 4.4 | 1.5 | **20** |
| **all** | | | **572.7** | | | **799** |

- **How each cap follows** [c]: the guide's start rule (section 3): before each start, tokens spent plus the unused
  part of running limits plus the new limit stay under the cap. With spending as expected, the tightest moment is the
  largest wave, so a stage's cap = its expected sum + that wave's limits above their expected + the top's messages at
  0.24 against 0.16 M. A stage that overruns stops at its cap, and the top asks "cap:" with the counts (guide).
- **Where the tokens go:** the trial sessions 380 M of 573 M (66 %); builders 92 M; analyses, runs and the review
  52 M; the top 50 M [c].
- **Not measured:** what a lean Opus unit of Node or Rust code here costs (the 8 M median is of Python units); what a
  long Sonnet session costs (the 14 to 28 M is of Opus builders). The top recounts after stage 0's builds with
  `kit-tokens` and re-prices the rest before stage 1; past the cap it asks.

## 6. Token windows and context windows

- **Weekly window** [r57-0414, protect later demand until the reset, h]: line = 100 − 0.21 × hours to the reset [m,
  0.21 points an hour is his own use, one week, as `MODEL-BUILD-ORCH.md` section 8 uses it]. At 10:36 UTC: 121.4 hours,
  line 74.5 %; read 78 % at 10:25 UTC. So nothing starts before 2026-12-07 12:00 UTC unless he lifts the line for this
  build, as he did for the model build (r58-0079, which names that build only). In points: 9 to 22 for the whole build
  at the record's 26 to 62 M a point [m, `MODEL-BUILD-STATE.md` r58-0079 basis; `MODEL-BUILD-ORCH.md` section 8];
  stage 0 about 0.6 to 1.5. Two thirds of the tokens are Sonnet, weighed 0.15 to 0.5 of Opus per fresh token [m,
  r57-0175], so the low end is likelier [h]. No Fable tokens.
- **Meter before each wave**: read in a message before the start, no older than 26 minutes, never in the same message
  [q, guide section 3; r57-0615]. Five-hour window: size not published [q, a1-0327]; a refused start is written into the
  state file and reported, never waited on in silence.
- **Context windows:** the top hands over through its state file at the first quiet point after W*, 247 to 273 K [m,
  r57-0171], and at each stage's end in any case, since the next stage needs his word on a typed turn. Helpers write a
  checkpoint at about 330 K [o, t8-0107]; the app compacts Opus at 368 K. A lean builder unit expected at 8 M reaches
  that line rarely (the model build's units did not, by its recount). Trial sessions are the thing under test: their
  window lines are the arm's own (stock as shipped; the backstop in the design's arms).
- **Caches:** shell calls under 240 s; long runs (stage 0's count, the trials' checks) in the background through
  `kit-queue` with a log, by a small Sonnet run helper, never waiting inside an Opus builder [m, t9-0102].

## 7. When a new session starts, and how many at once

- **The top**: a new one per stage, on his typed turn, from the state file (a successor starts only on a turn he types
  [o, r57-0109, r57-0171]).
- **Trial sessions**: started by a program if probe 1.0 passes; otherwise by the top on a turn he types, at most five
  working at once [o, kit v2 13.2 B5: the app refused a sixth working session started by a session]. Stage 3's 16
  sessions are then four waves, each needing his turn.
- **Width, a number per resource, run at the smallest** [q, r57-0414]: helpers under 20 with the model build's counted
  [m, t8-0109]; heavy commands through the queue's 4 slots shared with the model build [m, r57-0159]; memory read before
  each wave (6.6 GB free now with the model build running); disk: 20 GB free now, at the floor the model build keeps,
  so 0.1 measures what the maps need before 0.3a starts; sessions at once 5. Ready work by wave: 1, 1, 2, 1, 1, 1 in
  stage 0; 4, 3, 4, 1, 1 in stage 1; 2, 3, 4, 5, 1, 1 in stage 2.
- One width line per stage in `research-tree/build/WIDTHS.md` for the count gate.

## 8. Gates met before (report a refusal; never work round it)

The state file carries `Session <8 characters>`, `kind orchestrate`, `Cap <n> M tokens`, `Meter line <n> %`. Every
start: kind first in its description, the limit line with a basis, `Deliverable:` and the piece's path first (creep
gate). The model build's gated root is read only. Questions to him start "approve:", "cap:" or "fact:". Records go in
through `node tools/journal.mjs` only. A git command with the word "merge" trips a gate (memory note "Gate tripwires").

## 9. Not known, and not in this plan

- The cost of the trial sessions (section 5) and how many trials are sent back for a fault in the set-up.
- Whether the hook's added text and refusal behave as the platform's page says (only a refusal has been exercised
  here, t8-0107); stage 1 is the first exercise.
- Whether the past sessions' repositories still have the history the replay needs (0.1).
- The sixteen open points of the architecture's section 10 are not solved here; points 2, 3 and 15 are met by
  measurements in stages 1 and 3b, and the rest stay open.


DONE 2026-12-02T10:39:26Z
