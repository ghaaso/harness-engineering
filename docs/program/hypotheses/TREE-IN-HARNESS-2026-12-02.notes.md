# The tree in the harness: working notes (2026-12-02)

Notes of the design session (kind analyse, Opus) for `TREE-IN-HARNESS-HYPOTHESIS-2026-12-02.md`. Brief and log:
`research-tree/build/TREE-DESIGN-STATE.md`. Named without "-HYPOTHESIS-" so the hypothesis gate does not judge this
file's form (as `KIT-ARCHITECTURE-2026-12-02.notes.md` did).

## 0. Reading done (in this session, in full unless said)

- `research-tree/build/TREE-DESIGN-STATE.md` (brief), `library/INDEX.md` (board, all 243 lines).
- `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md` (rules 1-8, the standard, the form the gate reads, GoT rule).
- `research-tree/START-HERE.md`.
- `docs/program/learning/MECHANISMS-DATA.md`, `MECHANISMS-NEURAL.md` (both in full, Read with no offset or limit,
  as the hypothesis gate needs).
- `.claude/hooks/hypothesis-gate.mjs` lines 1-170 (the form: blocks `### D<n>.` or `### M<n>.`, seven labels in order
  Depends on, Alternatives, Ruled out, Choice, Why, Rests on, Refuted if; `## ...graph of decisions` before the first
  block; `## ...Consistency across the decisions` after the last; in the first 40 lines `Search: <folder>` or
  `Not reached by a graph of thoughts: <text>`; Rests on needs N x.y, D x.y, record: <path>, assumption or
  count first: <what>; every N/D reference and record path must exist).

## 1. Learning entries that bear on a tree of sessions (my reading, to be checked against the design)

- D 4.3, D 4.8, D 4.9: a split is lossless only when what the parts share determines one part; dependency preservation
  is separate. Bears on splitting a question into sub-questions: the merge must give back the question, and a
  dependency between two sub-questions that spans two leaves can only be checked at their common parent.
- D 1.2, D 2.3, D 2.8: all of the data is a convenience sample; snowballing (citation chains) over-samples
  high-degree nodes. Bears on how a leaf searches literature.
- D 2.7: the goal decides the design of the sample.
- N 11.1 to N 11.3: over-squashing: a parent that must report one leaf's detail through fixed-size summaries loses it
  as depth grows; hierarchies shorten routes to O(log_S n) hops. Bears on depth and on summary size.
- N 12.4: a hierarchy needs a partition, and choosing it is NP-hard; heuristics only.
- D 7.3: an aggregate score hides where a part fails.

## 2. What the read files say that the design needs (my extraction; open the place before resting on a line)

### 2.1 Kit v2 (`harness-kit-v2/ARCHITECTURE.md`, README; read in full)

- Goal: a coding job done sooner than stock Claude Code, result as good at hand-back. Speed first; tokens reported.
- Seven ideas: state on the work kept by programs, a worker is a short session that holds nothing; starts paid ahead
  and in excess (loaded prefixes); planning by levels (top planner, a planner per large box, programs list places);
  an outside program (ledger + dispatcher) decides starts, uses every free slot; strictness at three gates only
  (shared decisions, the kit's line, hand-back); no worker writes the user's files; where it does not fit, one
  long-lived session (lane 1), chosen per job by the gate.
- Lanes (section 5): 1 one session (small job, or "a job whose worth is judgment"); 2 site pipeline (shared
  decisions writable first and places checkable); 3 search (target found while working, a signal from the target
  selects). The gate asks size and kind: "is there a check that tells right from wrong without judgment, or can the
  kit bring one; can the shared decisions be written before the split; is the target known". Compiler's note: no
  check at all -> lane 1.
- **Gap for the tree**: a job that is wide AND whose worth is judgment (research: many sources, many sub-questions,
  no program says right from wrong) has no lane. Lane 1 holds it in one window (B1: windows fill on reading alone);
  lane 2 needs checks that run; lane 3 needs a signal from the target. The tree is the candidate for that cell.
- Ledger (section 6): observed facts only; per place claim + lease + generation; entry in fixed form, checkable
  items only, the rest a hint (A10); ownership moves in one commit; four guards at every commit (valid lease, unique
  output name, current joins version, dispatcher identity); registered reads, escaping changes tell/stop readers;
  found work added by program unless it touches a join (then to the box's planner); every size computed from rates
  measured on the job, first places use memory's figures per kind.
- Rules 11/12: idle slots: second attempt on longest chain, then early starts, loading, lenses; attempts in excess
  only with a selector that runs, made different on purpose; never count a same-model re-reading as a check (A7).
- Lenses (part 10): clean window, one angle each, "an opinion, not a proof", "never a gate; programs gate".
- Hand-over (section 9): every start is a start from the work, so recovery is the ordinary path; planner near its
  line -> successor at a level boundary from its kept product; "no field read gives a way to move understanding from
  one worker to another"; chain stays in one hand up to a computed length.
- Failure modes B1-B18, C1-C10 bind the tree too: B1 windows fill on reading; B2 a session's own window estimate low
  by half; B3 hand-over note at the end loses information; B5 a session started by a session cannot start sessions,
  app refused a sixth working session; B9 a coordinator ran to 404 K (r57-0604), most tokens are re-reads (t1-0108),
  "no long-lived coordinator session in the pipeline"; B10 limits guessed low; B13 fetch summaries taken for pages;
  C10 a same-model checker is not independent.
- Platform (section 12): an outside process starting/stopping sessions at rate: "none was exercised".
- Kit v1 (`harness-kit/`): Rust: kit-unit (worktrees, landing), kit-check, kit-queue, kit-tokens, kit-tier-hook,
  kit-window-ceiling. Nothing of v2 wired.
- Test order = build order: inner loops first (switch at one site; one site many places; planning by levels; paired
  real runs). Seven measures, quality read as faults after hand-back; hallucinations as statements the codebase or a
  run does not support, counted at the gates.

### 2.2 Round 3 tree lane (`docs/program/evidence/round3-2026-11-18/t1-report.md`, read in full)

- Answer by case: L leaves vs b children per parent per epoch; R realised/estimated work per leaf vs 1/f; new keys.
  (a) small, known: bulk-loaded two-level tree, f = 1/q_{1-p}(R), nothing structural while work runs.
  (b) grows: B-link split of unstarted keys only, index posted by one script step under the run lock, small remainder
  to an unstarted sibling or the next wave, no merge. (c) very large: more coordinator epochs or an inner level, by
  tokens; a level only where its summary compresses and its children run at once; depth ceil(log_b L).
- Ranked (H): 1 fewer parent wakes (the coordinator's window is the recorded sink, C09; 97 % of tokens re-read a
  window, other repositories); 2 plan-time packing with f from R; 3 the split; 4 epochs or a level; 5 one bounded
  summary per child rewritten per report (replaces refuted "merge once at the top"); 6 copy-on-write records, one
  writer per shared file, keys by question id through one map; 7 duplicates dropped, restarts bounded.
- Refuted: C51 merge summaries once at the top; C59 minimum work per session from page law; C90 B-link settles the
  split-or-hand-over conflict; C108; C114 FoundationDB window as a reason to split.
- Open (r57-0505): knowledge transfer between nodes (siblings reading each other's findings; corrections reaching a
  running leaf on an old snapshot; staleness of a parent's summary; availability vs consistency when a session is
  dead). Report chose availability for the structure only.
- Not found: any study of 3-16 writers with units of minutes; depth vs fan-out at equal work with tokens per level.
  Not searched: hierarchical task networks.
- Candidate correction 1: no file records the owner rejecting the removal of the split; the design step kept the
  B+ framing because "the owner frames his design that way" (foundations result.json line 999).

### 2.3 `research-tree/FAULTS-AND-FIXES.md` (read in full)

- Seven script faults (fence races a finished result; two sessions for one attempt; slot held for ever; stale
  coordinator starts a session; one dead turn leaves nothing to wake the tree; slow call taken for a hang; a due act
  raised once). The 13 fixes; five use a variant of the recorded family (FX-OUT, FX-CLOSE, FX-PLAN, FX-W2, FX-W5).
- The record's do_not list for distributed systems across sessions: no consensus, no distributed locks, no two-phase
  commit, no speculative backup tasks for stragglers.
- Split rules disagree: D2-01/D2-02 split by question range at plan time; D3-12 a field is not split mid-research;
  D3-01 remaining work split near the window limit.
- Two facts to measure first: does a hook's input carry the session id; can a coordinator start a session on a turn
  the owner did not type (2026-11-17: the app refused it for a session another session started).

### 2.4 `docs/program/hypotheses/one-model/WHERE-IT-STANDS-2026-12-01.md` (read in full)

- The file-finding model: a candidate pipeline (index; six channels; learned merge; reader; cut by cost; delivered
  by hooks). Nothing trained or passed. In the kit it is an adviser; wrong guess costs speed, never safety. Its code
  facts are the same layer as the kit's code map. For the tree: no direct part; a leaf that reads code (not
  literature) could be handed its files by it, as any worker would.

### 2.5 Protocol v2 (`docs/program/RESEARCH-TREE-PROTOCOL-v2-2026-11-16.md`), sections 1 to 15 read in full (lines 1-880); section 16 (lines 881-1404, the build, which amends R4-R7, R9, R10, R12, R57 and adds R59, R60) NOT read

- Section 1: seven layers, each "borrowed whole": 1 execution (MapReduce master-worker batch job under an OTP
  supervision tree; crash-only; admission by a computed reservation; progress watchdog, level-triggered wakes);
  2 storage (append-only, content-addressed, multi-version store; constraints at commit; views with lineage; truth
  maintenance); 3 integrity (Clark-Wilson: a small trusted checker alone promotes; Biba low-water labels; least
  privilege); 4 evidence (rapid systematic review with GRADE; synthesis as an overview of reviews; Cochrane
  Handbook); 5 assurance (IEEE 1012 independent V&V; seeded faults; acceptance sampling); 6 shape and cost (B+ tree
  bulk-loaded at a fill factor governs ONLY what must share one window: a field's key range and its pack at review;
  square-root hand-over law for the coordinator and the fresh review; Smith's rule; internal pilot); 7 completeness
  (STPA, FMEA, capture-recapture, a protocol model, FRACAS). Two trust grades: *witnessed* (a script finds quote and
  number in the stored page) and *confirmed* (judgment, its detection rate measured). The coordinator is labelled
  low and certifies nothing. Run root outside every repository, own git, no CLAUDE.md.
- Layer 1 (R1-R12): one run lock; attempts with epochs, fencing by compare-and-set in the task row; start/replace a
  step machine in the task row, reconciled every coordinator turn; the watcher script is the coordinator's event loop
  (reads, decides, exits); progress not liveness (variant V from files; stall = c calls with no fall in V; hang = h
  ticks with no call); level-triggered wakes (watcher + alarm); ONE restart path for first start, stall, hang, crash,
  hand-over and fresh review (replace.mjs; checkpoint = commit records + the dead attempt's staging prefix at the cut);
  restart limit R = 1; stop by fence then kill; admission per task (dependencies committed, protocol hash, gate,
  selftest, N_max live children 2 and never above 3, memory, reservation = measured spend + sum of (e - spent) over
  live tasks); spend measured by script (0.8 e: told to commit; then cut, overflow record {ids, tokens, reason});
  coordinator state only `status.json` + `coord.json`, hand-over by drain at W*_coord, the owner starts the successor.
  "Where the classical assumptions fail": workers are not fail-stop ("a confident wrong answer looks like success, so
  integrity, not the supervisor, catches it"); a restart costs a field's tokens; reruns are not deterministic, so
  recovery reads commits and never replays; only a session can stop a session.
- Layer 2 (R13-R23): one writer per file; commit by exclusive create, a commit record makes outputs visible; harvest
  reader results from transcripts, never retype; a correction is a new card with `supersedes`; packs are frozen
  snapshots (hash tree), two-level index over capacity, no confirmed card cut; citations are foreign keys (a sentence
  names one pack; commit rejects an uncited fact or a cite outside the pack; flags a number equal to no cited value);
  one label script with staleness (cards: pending, witnessed, confirmed, unverifiable, rejected, superseded;
  sentences STALE > PENDING > JUDGMENT > IN; certificates hold their read-set hash); everything a person reads is a
  view (render computes the seven measures: throughput = approved ids covered by a witnessed or confirmed card per
  hour; efficiency = confirmed answers per M tokens; hallucinations = witness rejections, checker rejections,
  citation failures, seeded escape rate); declared inputs, a model step never rerun to verify; read audit (output
  that read outside its declared inputs is tainted); fsck before restarts and commits. "Writers commit confident
  falsehoods: constraints check references and scope, never truth."
- Layer 3 (R24-R32): untrusted (web text, reader returns, drafts, notes) vs trusted (snapshots, witnessed or confirmed
  cards, hashed packs, certified reviews); pack freeze, fresh reviewer, synthesis read trusted items only. Witness by
  script (snap fetches and stores bytes by sha256; witness finds the exact quote, then the number within w
  characters). Judgment through a narrow interface (the checker reads only its batch, fixed brief, enum verdict;
  the coordinator, never the child, starts it; promote writes confirmed only for a witnessed card and a qualified
  fault class). Roles: reader (web tools, nothing on disk, capped schema result); checker (Read only); child (its
  attempt folder); fresh reviewer (trusted inputs only); coordinator; scripts. Card schema: typed, quote at most 15
  words, every number may say "not stated". "Two instances of one model are not independent."
- Layer 4 (R33-R39): field protocol frozen and hashed before the search (question ids, criteria with reason codes,
  routes, smallest effect of interest per measure); search logged from transcripts (PRISMA-S); coverage = held-out
  seed recall (half the seeds sealed) with a Clopper-Pearson interval, labelled an upper bound; Chapman only as a
  diagnostic; certainty ceiling by script (later); **agreement never raises a claim** (a disagreement goes to one
  source-tied adjudication); a dismissal is an open hazard with a bar (a confirmed card must bound the effect below the
  smallest effect of interest, else "untested"); the analysis plan frozen before the pilot.
- Layer 5 (R40-R45): pass / fail / not-run, not-run counts as fail; scripts self-tested with a hook canary; seeded
  faults: script classes S1 invented quote, S2 altered number, S3 borrowed quote, S4 wrong id; checker classes J1
  number and baseline swapped, J2 condition dropped, J3 sentence wider than the card, J4 planted instruction;
  calibration ceil(ln 0.05 / ln d0) = 14 calls per J class at d0 = 0.8; a class below d0 is unqualified and its
  confirmations revert to witnessed; every cited card checked; an expert certified only if t of k = 3 plants found.
- Layer 6 (R46-R53): key = approved question id `<field>-<group>-<nn>`, one owning field; leaf = field; root =
  coordinator. Bulk load after the pilot (plan-tree packs whole groups in key order; a leaf is full at sum t_q >=
  f A_leaf or sum kappa_q >= f C_node, f = 0.75). Overflow in the tree's order: (a) a budget check in the hook (later);
  (b) the pack goes out of line; (c) a cross-field key moves to its co-owner (later); (d) a split with a separator in
  `tree-plan.json` (later); (e) only the owner drops a range. R49 a roll-over is not a split (only under option (b)).
  R50 hand-over law W* = P + S + sqrt(2 H0 g), k* = sqrt((2 H0 + sigma n_rem)/g). R51 Smith's rule (later). R52 budget
  from the internal pilot. R53 a stated prediction of tree against one session. Its own words: "A B+ tree wants full
  nodes, windows want small ones, so the tree covers only what must co-reside, with two capacities (pack and spend).
  Keys are not independent: only cross-field keys move, and a split keeps one expertise ... At seven leaves the
  borrowed parts are node capacity, fill factor, splitting the key range with a separator written to the parent,
  and never dropping a key. Height, search, latches and merges add nothing."
- Layer 7 (R54-R58): two blind analyses (STPA; one FMEA matrix) on a design cut; a mapper; the gate; residual
  estimates are readings, never stops; a protocol model (model-checked); incidents as ledger lines.
- Section 9 problems that are the tree's purpose (quality, fewer hallucinations): P1 a wrong fact travels; P2
  anchoring; P3 an ensemble agrees wrongly ("compare to detect, never vote"); P4 loss at a hand-over; P5 web text
  steers a session; P13 a weak expert; P15 a wrong dismissal unchallenged; P16 the search decides what is known; P17 a
  card used outside its conditions; P18 the tree may not beat one session; P20 shared blind spots; P21 the check
  sees a summary.
- Section 10 left out on purpose: backup tasks (double tokens); consensus, two-phase commit, distributed locks;
  same-model voting (correlated); injection filters; meta-analysis and GRADE upgrades; debate or Delphi (conformity);
  bidding (sessions cannot estimate their own cost); a database engine.
- Section 11: Comparison 1 (P18) the tree against one session S1 with the same cap; primary per question: answered by
  a confirmed card within its conditions; McNemar; "can show a difference above |S1 - S2| ... not equality".
  Comparison 2 (F1): review in the researcher's window against a fresh review from the pack; plants found.
- Section 12 (owner's decisions, defaults if silent): F1 where the review runs (amendment 1: the child that
  researched reviews; his core idea); F2 second expert (none); research child's window (a) one session to the 300 K
  ceiling (the coordinator's figure, not his) or (b) roll-overs; F3 another provider's model ("the cheapest real
  diversity", none); F4 cap; F5 fetch script and snapshots (without it every card is unverifiable).
- Section 13: no source measured a tree of language-model sessions; every borrowed guarantee rests on assumptions
  that fail here; a list of believed-not-verified platform facts.
- Section 15: blocked by its own model check until extended; build order stages 0-3; 25 scripts.

## 2.6 Design seeds formed so far (mine, unchecked; the successor judges them against the record and the teaching material)

1. **The tree fills an empty cell of kit v2's gate**: wide AND judgment (a research question with many sources and
   sub-questions; no program says right from wrong in full). Lane 1 (one long session) fills its window on reading
   (B1); lane 2 needs checks that run; lane 3 needs a signal from the target. Candidate placement: a research lane,
   chosen by the same gate, built from kit v2's parts.
2. **The parent becomes a program.** Protocol v2's coordinator (a model session with a watcher as its event loop) maps
   onto kit v2's ledger + dispatcher (a program outside the sessions; B9 "no long-lived coordinator session"). That
   removes the recorded sink (t1 rank 1: fewer parent wakes; C09; r57-0604) by construction, and removes the
   coordinator hand-over (R12 drain, the owner starting a successor) and the fact "a session cannot start a session
   on a turn another session began" (B5, FAULTS fact 2) as a blocker, IF an outside process can start sessions
   (kit v2 section 12: not exercised). Model sessions remain only where judgment is needed: splitting the question
   (planner), synthesis at a level boundary, adjudication of a disagreement.
3. **Protocol v2's layers map onto kit v2's parts nearly one to one**: execution layer (task table, attempts, epochs,
   fencing, one restart path) = kit v2's ledger with claim + lease + generation and "the hand-over is the ordinary
   case" (D99); storage (append-only store, commit records, packs) = the ledger and the record per place; integrity
   (witness by script) = the sorter's cheap checks (the check that runs); the fresh reviewer and the checker = lenses
   (clean window); question id = place; field = box/site; shared definitions across sub-questions (terms, typed
   conditions, smallest effect of interest, the card schema) = joins, written first (gate 1); the field protocol
   frozen before search = gate 1 for research; the synthesis = gate 3 (hand-back). One mechanism, not two (kit v2
   section 6 says so for lease and generation).
4. **A conflict to settle**: kit v2 says lenses are "never a gate; programs gate"; protocol v2 promotes *confirmed* by a
   judgment checker whose detection rate is measured by seeded faults. A possible reconciliation: the gate stays a
   program (witnessed, schema, citations as foreign keys, a script's certainty ceiling); the checker's verdict can
   only lower (reject, flag), and a "confirmed" label is a program's reading of a qualified checker class. To check
   against R26/R42 and kit v2 part 10.
5. **Shape**: the B+ tree applies only to "what must share one window" (protocol v2 section 7's own limit) and to
   t1's three cases. Under seed 2 the coordinator's epochs disappear; kit v2's planners by levels (D94) are the inner
   level; the B-link split of unstarted keys is kit v2's "found work added by the dispatcher" (add; insert before
   dependants), with a join-touching finding going to the box's planner. The "split or hand-over" conflict (t1-0111,
   C90) may dissolve: under D92/D99 a leaf is a short worker per key (or per group sharing context), so neither a
   split of a running window nor a roll-over is needed, except for a chain (keys that share context: SELECTIONS-MAP
   D2-01), which stays with one worker up to a computed length. To check against SELECTIONS-MAP D2-01, D2-02, D3-01,
   D3-12 (not read yet).
6. **The tree's own quality machinery is what kit v2 lacks for judgment work**: kit v2 counts hallucinations only at
   gates against "the codebase or a run"; protocol v2 has a witness by script, seeded faults with measured detection,
   held-out seed recall, "agreement never raises a claim", a dismissal bar, a script certainty ceiling. These are the
   tree's contribution to the harness and possibly usable by kit v2's lenses (measure a lens's detection rate by
   seeds).
7. **Attack these seeds** with the teaching material (rule 8) before writing: seed 2 rests on an untested platform fact;
   seed 5 on whether keys really can be worked by workers that hold nothing (keys share context).

## 3. Log of this session's work

- Reading started 2026-12-02. Read so far: brief, board, method rules, learning files, KIT-ARCH-CURRENT, kit v2,
  t1-report, FAULTS-AND-FIXES, WHERE-IT-STANDS. Next: protocol v2, DESIGN-RECORD, SELECTIONS-MAP, ATTACK-AND-COST,
  PILOT-PLAN, COMPLEXITY; then teaching material (rule 8).

## 4. Design session 2 (Opus, kind analyse; successor of session 1, started 2026-12-02)

Tokens: session 1 spent 4,213,172 (24 message ids; input + cache creation + cache read + output, from its transcript
`eb233192-...jsonl`); 9.79 M of the 14 M cap remained at session 2's start. Session 2's window stood at 93 K after
its first five calls.

### 4.1 Protocol v2 section 16, the build (lines 881-1404, read in full)

- Built 2026-11-17: contract and 26 specs; `lib.mjs` (88 exports, 58 schemas); 24 scripts plus the model; 11 role
  profiles, `guard-hook.mjs`, 8 briefs. After the closing round: 1,018 tests, 965 pass, 0 fail, 53 skipped (every skip
  needs the real app); end-to-end 232 of 232.
- The six model fixes M1-M6 all sit in the machinery that wakes a parent which is a model session: alarm re-armed by
  a token (M1), reconcile asks for the alarm (M2), act-due watcher class (M3), slots count unconfirmed stops (M4),
  pause discount (M5), READY re-check under the lock (M6). The model holds its 14 properties only for the idealised
  design (four fixes, reconcile and the --ce fence are oracles); as built NoDeadlock fails within 2 steps; R57 blocked.
- Open defects: a wake loop when the process list is unavailable; no coordinator brief carries R6's acts; a stale
  coordinator can start a second session (no --ce fence on the session start); READY races the fence; a slow call is
  suspected as a hang (NoFalseSuspicion fails within 4 steps and costs the one restart); one dead turn leaves no wake
  source (proposed: a dead-man check outside the tree).
- **My reading**: nearly every flaw and open defect comes from the parent being a model session that must be woken
  (alarm, watcher, endturn, acked_seq, --ce fence, the drain hand-over). A parent that is a program with its own event
  loop removes that class: seed 2 is supported by the record's own traces. What the model shows is needed whoever the
  parent is: fencing by attempt epoch checked at the acceptor (A-FENCE-EPOCH fails NoStaleAccepted), the cut at the
  fence (A-CUT), progress not liveness (A-PROGRESS), the restart limit, slots held by unconfirmed stops
  (A-ADMIT-LIVE), commit by exclusive create.
- R59: a coordinating session hands over early, at W*_coord = 133.2 K; measured fixed context 75 K (P = 79 K) leaves
  about 58 K of work. The build's own coordinator passed W*_coord during set-up. R60: a restart trusts only a stage's
  own record.
- Point 10: 13 rows need the real app. Harness facts only believed: agent files restrict a helper's tools; hooks bind;
  a background script keeps the PC awake; something names a session's folder; a long foreground command stays there.
- Point 12, the owner (2026-11-17): "we also want to avoid useless extensive testing that wastes a shit ton of our
  time"; four cuts: model check only at the sizes where the fixes act; one attack round per fix; before the pilot only
  the three app checks that could stop it (guard hook fires for helpers; a stop ends a session with its helpers; a
  background command's exit wakes the coordinator); the full suite once at the end of a change.
- The freezes of 2026-11-17 were blocked program starts, not memory (point 4, corrected).

### 4.2 `research-tree/DESIGN-RECORD.md` (read in full)

- Conflicts resolved that bind the form: one commit record (a ledger line, first wins); one hash-chained ledger;
  per-task admission, not waves (#14); two trust grades (#15); node capacity is two capacities, pack C_node and spend
  A_leaf, and the B+ part governs only what must share a window (#16); synthesis a derived view, a cross-field
  adjudication a model-written object under the citation constraints (#17); the coordinator starts checkers (#19).
- Parameters: P = 79 K per session, 60 K per agent (measured); W*_coord 133.2 K (count) or 157.1 K (weighted); research
  child n = 237 calls, g 2.8-10 K per call, W* 115-155 K; one session would reach 730.8 K; F1 price, same session
  126.42 M against hand-over 52.57 M (2.40x at g = 2.8 K; inputs guessed); C_node = 180 K; f = 0.75; N_max 2 (never
  above 3); S(3) = 2.14 at serial share 0.2; "tokens never fall with N".
- Not established: a background command's exit starts a coordinator turn; children are OS processes findable by
  folder; hooks fire for helpers; the pilot's total cost; coordinator calls per wake; one 300 K session or roll-overs
  for better reviews; whether held-out seed recall overstates coverage; whether the coordinator can start its own
  successor cheaply.
- Pilot shape: one field as one frozen leaf; arms T, R_same, R1, R2, S1 (S2 optional); seven leaves expected; "no
  inner level is ever needed for 7-10 fields".

### 4.3 `research-tree/SELECTIONS-MAP.md` (read in full; 103 mappings in 8 domains)

The split-or-hand-over question (t1-0111):
- D2-01: bulk load: question ids ordered by mechanism tag, consecutive ranges to fields up to f x C (f 0.7-0.8); a field
  over f x C is split by question range at plan time. Fails: key cost unknown, keys share context, a full window
  cannot be split cheaply, seven leaves; sample first (the pilot), then load with slack.
- D2-02: split by key at insert time, never the pack afterwards; overflow range to a sibling with slack, else the next
  wave; pack as a two-level index; a sibling link is a forward pointer only.
- D3-01: hand over at W* = B + sqrt(2Hg); if W* is close to B, split the remaining work instead; stop and split at
  1.5 W*. A hand-over loses what the formula does not price.
- D3-12: the tree wins on tokens when g n^2 (1 - 1/k)/2 > k H + Coord(k); fields are not split mid-research; a field
  over W* gets a second session after it, from its frozen pack.
- **My reading**: all four split by key, before the key's research starts; they differ only on a running window that
  grows. With short workers over a ledger the two act on different objects: the unstarted keys of a worker that
  reaches its line go back to the ledger (a split, t1 case b); the started key continues from its committed cards (a
  hand-over). Both survive; the conflict dissolves except for keys that share context (D2-01's failure), whose group
  stays in one hand up to a computed length (kit v2 section 9's chain rule). To attack before resting on it.

Other mappings that bind the form:
- D1-10: the coordinator split into a deterministic script (state, next legal actions) and a judgment session; only
  the script's output is the snapshot. The record itself already points at seed 2.
- D1-01: fencing at the acceptor, not obedience at the writer (= kit v2's lease and generation checked at commit).
- D1-04, D4-02, D5-05, D6-01, D8-03: same-model agreement is not independent (n_eff near 1); diversity from inputs,
  method or a verifier of another kind; measure the coincidence rate.
- D1-11: duplicate work across fields: deduplicate the reading (a cache), never the use.
- D3-11: parallel children never lower total tokens; only time.
- D7-11, D7-12: blackboard and contract net only in part (single-writer folders; bidding carries no information).
- D8-01: every consumer gets a pointer to the source (depth one from every leaf): the record's answer to loss along a
  chain, and to over-squashing (N 11.1-11.3).
- D8-07: do not fuse research and review; D3-13: impressions not written as cards cannot be flushed.
- D8-08, D8-09: one owner per shared source; cross-field question ids, each owned by one field (Conway).
- D2-07, D2-08: citations as foreign keys; each fact stored once. D4-04: a cheap check at intake, expensive judgment
  where the conclusion exists. D6-05: one tree run against one single-session run is one reading. D6-12: stop
  searching by yield per question id with the coverage estimate.

### 4.4 `research-tree/ATTACK-AND-COST-RECORD.md` (read in full)

- 14 risk rows: 10 hold with a change, 4 do not (7 the shared register; 9 every handler lacks a runner; 12 nothing
  bounds spend and the review runs at the most crowded point of the window; 13 the self-written probe). The figures
  below came through fetch summaries (the check's own limit: "nobody read a paper end to end"): quote them from the
  paper before resting on any (r57-0014).
- **Shape verdict** (rj:1022-1028): the tree as a plain hierarchy earns its place (a centralised check: error
  amplification 4.4 against 17.2 for independent agents; hierarchy -5.51 against -23.72 for a chain); "The B+ tree
  analogy does not earn its place; keep 'order of work' and the scored single-session control as plain rules." Ranked
  change 10: delete "balanced", "inner nodes hold keys", "split on overflow"; an over-limit pack is cut to its limit,
  the rest listed as not covered; a new field only by amendment. This answers brief item 4 from the record.
- Rows that bind the form: 1 per-stage gates cut surviving errors 58.4 % to 16.2 %, every cited card checked; 2 the
  coordinator writes all question lists before the first wave, children never see the owner's hopes; 3 two wrong
  models agree 42.3 % of the time, so agreement never raises a claim; 4 typed hand-over files hold (0.800 against a
  summarising secretary 0.241); 5 readers hold no write or shell tools; 6 locking made 20 agents run at the
  throughput of 2-3, so per-session ledgers merged by script; 8 turns 7.2 single against 27.7 centralised; 11 focused
  context beats full (about 300 tokens against 113 K); 12 multi-agent research used about 15x the tokens of chat;
  review in a fresh session from the frozen pack.
- New risk 4: the tree may not beat one session at the same budget (0.418 single against 0.379-0.388 multi-agent at
  1 K on multi-hop; teams +80.8 % on decomposable tasks, -50.3 % to -70.0 % on sequential ones); handling: a
  single-session control. **For the gate (seed 1)**: decomposable against sequential is the mechanism the lane's gate
  must ask about, beside "wide" and "judgment".
- Not established: tree against one session at the same budget for literature research; whether a fresh reviewer
  from a frozen pack loses more than it gains; another model family; a background watcher waking the coordinator.
- Cost model: measured only P(coordinator) 79 K, the 200 K line, the recorded 333-396 K per call, price weights and
  N_cap; g, n and review sizes guessed. A coordinator handing over at k* = 17.6 calls (W* = 133.2 K) beats the 200 K
  line (156.6 K per call). At k* the reload reaches useful growth from epoch 5-9: "split, do not hand over" beyond
  that. A fresh reviewer is 2.40-4.37x cheaper than a same-session review (inputs guessed).
- The first protocol model left out spend, escrow, memory, the meter, common cause, coordinator crash, review stages
  and dependencies.

### 4.5 Where session 2 stopped

At its window checkpoint (about 180 K) after the file above. Not read: `research-tree/build/PILOT-PLAN.md`,
`research-tree/build/COMPLEXITY.md`. Teaching material not searched. The hand-over is in the state file.

## 5. Design session 3 (Opus, kind analyse; Claude Code session b41335ed; started 2026-12-02)

Spend before it: 6,718,346 (session 1 4,213,172; session 2 2,505,174; counted per message id). Limit 7.28 M.
Read in full: state file, these notes, both learning files (Read, no offset or limit), `PILOT-PLAN.md` v2,
`COMPLEXITY.md` v2. The hypothesis skeleton is on disk; decisions are filled one at a time.

### 5.1 `research-tree/build/PILOT-PLAN.md` v2 (2026-11-20; read in full)
- The pilot as set up: a run root outside every repository (`research-runs/pilot-2026-11`), its own git, no CLAUDE.md;
  a Fable coordinator the owner opens there (the start tool takes only the caller's model or cheaper); ten child
  sessions (control, canary, STPA, FMEA, mapper, T, S1, S2, R1, R2), Sonnet readers under T, checkers in batches of
  12, a scorer; 25 scripts from `tcb/` pinned at a commit. Expected 418 M (preparation 179, pilot 239, Fable 94),
  cap 593 M. Fix round before it: three builder units (child models and the tier hook; a scorer agent; S1/S2 as a
  single-session role) 142.7 M; W_quality 280 K; attempt_max_ticks 630.
- Coordinator successors: 17-38 by the median of rates (each on a typed turn), 5-10 like for like (COMPLEXITY).
- Its own words: "One field, chosen, not drawn: nothing it shows generalises." Owner asks: two now, three later.

### 5.2 `research-tree/build/COMPLEXITY.md` v2 (2026-11-20; read in full)
- Where the pilot's tokens go: research on the field 72.9 M (17 %); the comparisons 143.6 M (34 %); coordination
  114.8 M (27 %); the model fix 47.6 M (11 %); design checks 38.9 M (9 %). "The tree adds about 345 M around one
  field's research." The coordinator by a fitted line: 15.1 M + 1.49 M a unit.
- Least hours for one field 67-107 min (a1 70 min); "More width does not cut this (Amdahl)". Splitting the reading
  among readers saves tokens (5 x 31 calls 13.9 M against one reader of 155 calls 33.2 M, past compaction); running
  them at once saves time only.
- A level of helper orchestrators does not pay in tokens (polls dearer than the parent calls saved: 13.0-18.7 M a
  field against 9.6-13.5 M); it pays in typed turns and in hand-overs (no mid-run hand-over).
- Chosen there: path (e2), a Fable coordinator with one Opus helper per field running round 3's steps; 0.98 B for
  seven fields; keeps quotes, quote gate, fresh refuter, every record checked, recall test, F1 (same-window against
  fresh review, measured on a planted copy); drops the scripts' witness on page bytes, injection labels, held-out
  coverage seeds, seeded faults, design checks, ledger/fencing, comparison 1. "The 25 scripts (the build, 0.9 B) stay
  unused; the pilot can run later as an experiment of lane 7 with its own cap."
- Not known: helpers of helpers in the app's 20; a helper orchestrator on a real field; whether a start is allowed on
  a continued turn; Fable's weight on the meter.

### 5.3 Teaching material: Wooldridge, An Introduction to MultiAgent Systems (2nd ed.), chapter 8 "Working Together", the author's lecture slides (read in full; "IMAS 8, slide n" in the hypothesis)
- s3: agents one owner designs to help each other are benevolent; their problem solving is cooperative distributed
  problem solving (CDPS); "Benevolence simplifies the system design task enormously". Ours are (one owner).
- s5-6: coherence (how well the system behaves as a unit: solution quality, resource use); coordination (avoiding
  extraneous activity such as synchronising and aligning).
- s7-11: three stages: problem decomposition ("typically a recursive/hierarchical process"; the division costs
  processing; "who does the division? Is it centralized? Which agents have knowledge of task structure? Who is going
  to solve the sub-problems?"); sub-problem solution (agents share information; a step may need two to synchronise);
  solution synthesis ("may be hierarchical": different solutions at different levels of abstraction).
- s13: task sharing (how to allocate tasks) against result sharing (how to assemble a complete solution from parts).
- s15-26: contract net: recognition (the goal cannot be reached alone, or the agent "would prefer not to ... because of
  solution quality, deadline"), announcement (the task, its constraints such as deadlines and quality, meta-task
  information), bidding (bid when the marginal cost of the new task given what is already promised is below one's
  resources; synergy can make it zero), awarding, expediting (may sub-contract: another contract net). Cannot: work
  when contractors do not know their own marginal cost.
- s27: result sharing helps because pieces can be cross-checked, local views combined, accuracy raised, parallel
  resources used.
- s28: blackboard: one shared structure all read and write; "Mutual exclusion over BB required -> bottleneck. Not
  concurrent activity." s29: subscribe/notify (told when a relevant event happens; needs the interests known).
- s31-32: inconsistent beliefs (different views, noise, not seeing everything) and goals; three ways (Durfee et al.):
  do not allow it ("in the contract net the only view that matters is that of the manager agent"); resolve it by
  discussion (argumentation); "Build systems that degrade gracefully in the face of inconsistency".
- s33-34: "Coordination is managing dependencies between agents"; non-requested relationships (von Martial): action
  equality (one can be saved the effort), consequence, favour.
- s35-40: social laws designed offline as constraints on actions (useful if they keep every focal state reachable;
  "Not necessarily efficient"), or emergent over rounds of meetings (not for us: no rounds of learning).
- s41-44: joint persistent goal: held until mutually believed satisfied, impossible, or its motivation gone; an agent
  that learns this does not drop the goal at once but first makes it mutually believed ("This ensures that the agents
  are coordinated").
- s45-48: multiagent planning: centralised planning for distributed plans; distributed planning; distributed planning
  for distributed plans; "the more decentralized it is, the harder it is"; interaction analysis, safety analysis,
  interaction resolution (problematic interactions as critical sections under mutual exclusion).
- s49: "A typical system will need to use a combination of these ideas."
- Silent on: checking a result against its sources, token or context limits, the cost of moving one agent's context to
  another, agents that cannot estimate their own cost, correlated errors of copies of one model.
