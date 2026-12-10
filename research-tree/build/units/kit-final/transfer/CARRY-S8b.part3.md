
---

## Hippocampus and cortex: a fast store, a slow store, and what passes from one to the other

Sources of the old account opened here: Rasch and Born 2013 (`rasch-born-2013`), Olafsdottir, Bush and Barry 2018
(`olafsdottir-2018`), Sutton and Barto 2018 (`sutton-barto-cmu`, chapters 14 and 15). The new account P29 (Huelin
Gorriz 2023, Igloi 2015, Squire 2015) was read whole by its reader and is taken as [account]. In the kit the fast
store is the record of the job in hand; the slow store is what stands between jobs (the map's conventions, rules a
program applies, lessons, the text at the root of a prefix).

### S8b-20. Two stores with opposite settings: one takes an item whole at once, the other learns it by small interleaved steps
- From: A10-060 (HC1), A10-061 (HC2), A10-047 (HP-A), A10-054 (HP-H), A10-053 (HP-G), A10-073 (HC14), P29-1
  (`pmc10710481` lines 26 to 43), P29-15 (lines 27 to 33), P29-25 (`squire-2015-memory-consolidation` lines 66 to
  103, 357 to 361, 506 to 514), P29-26 (lines 97 to 103, 346 to 351), P29-39 (lines 447 to 461), P29-43 (lines 477
  to 504), P22-22 (`moser-2015` lines 108 to 120), P22-27 (lines 166 to 176).
- In the field: an episode is taken in once by the fast store, which binds its parts (the place together with
  "events that take place or took place there", P22-22); in rest and sleep it is run again, compressed, and each
  run changes the slow store a little. "Training of the neocortex by the hippocampus (termed 'interleaved'
  training) allows new information to be assimilated into neocortical networks with a minimum of interference";
  in the simulations "rapid learning of new information, which was inconsistent with prior knowledge, was shown to
  cause interference and disrupt previously established representations ('catastrophic interference')" (P29-26)
  [account]. **Law** (one unit, an outcome that comes two times in three): a step size of 1 holds only the last
  outcome, 0.005 settles on the rate, 0.1 wavers between (A10-060, round 2) [account]. **Sizes:** a replay event
  lasts 100 to 300 ms; "firing patterns observed during waking are replayed at a much faster (10–20 times) rate"
  (`rasch-born-2013` line 590) [opened], 7 to 10 times (P29-39), 6 to 7 times in the prefrontal cortex, which
  follows the hippocampus by about 40 ms (lines 600 to 603) [opened]; "30% of hippocampal neurons increase their
  firing rate" in a ripple (P29-39). The slow store's own change is "slow, occurring across weeks, months, or
  even longer" (P29-25). **It is not a transfer:** "information is encoded in the neocortex as well as in
  hippocampus at the time of learning"; the fast store "guides a process by which cortical modules are gradually
  bound together" (P29-25); the cortex also replays with no hippocampal part (A10-073); a cortical trace switched
  on from outside is enough to express the memory (P29-43, a proof of principle). **The bottleneck:**
  consolidation "is a time-limited process", so items are ranked and some are left to be forgotten (P29-1).
  Conditions: stillness, no movement rhythm; the causal evidence is the loss of learning when ripples are
  interrupted (P29-15, A10-054); "direct disruption of memory reactivations ... has not yet been demonstrated"
  (`rasch-born-2013` lines 634 to 635) [opened].
- In the kit: the record of one job against the standing store. As a rule: a finding of one job is written whole
  and at once into the job's record and is not written at full weight into the standing store; it reaches the
  standing store by repeated small updates in idle time, taken together with what is already there; the standing
  store is also written directly during the job, weakly (S8b-22: the mark).
- Law carried: estimate <- estimate + a (case - estimate): a = 1 for the job's record, a small a for a standing
  figure (a pass share per kind of place, a habit's confidence); the standing figure settles over about 1/a
  cases (200 at 0.005) [mine]. Interference: a store that is rewritten as a whole at each update (a text of
  conventions that a model re-summarises) is in the field's sense a learner with a large step, and loses old
  items when a new one is added without the old ones being presented again; a table of separate entries kept by a
  program has no such loss, and there the interleaving is not needed.
- Condition carried: idle time in which the record can be gone over: met between jobs; its cost is tokens where a
  model does the going over (S8b-25). An offline period inside the cache's life (Q4): not met for anything a
  model has to re-read after five minutes or an hour.
- Size carried: the three step sizes; compression of 7 to 20 as the field's quotient of doing against re-running.
  For the kit, a program's re-run of a record costs no tokens and has no such quotient; a model's re-run costs
  its window again (Q6).
- Group: 9 (f) (touches 8)
- Competes with, depends on: the record's group 8 (state outside the worker: one record, sufficient); S8b-23
  (when the slow store may be fast); S8b-28.
- Opened: `rasch-born-2013` lines 586 to 609, 624 to 635.

### S8b-21. What is gone over again: the count of re-runs made while still at work, raised by newness
- From: A10-050 (HP-D), A10-062 (HC3), A10-069 (HC10), A10-070 (HC11), P29-2 (`pmc10710481` lines 89 to 108),
  P29-3 (lines 109 to 128), P29-5 (lines 137 to 160, 436 to 455), P29-6 (lines 162 to 181), P29-7 (lines 182 to
  223, 457 to 467), P29-8 (lines 225 to 235), P29-9 (lines 251 to 258), P29-11 (lines 266 to 273).
- In the field: not every trace is replayed alike. **Sizes** (four rats, 19 sessions, two new tracks a day): more
  laps, more sleep replay of that track: 0.0310 against 0.0185 events a second for 16 laps against 1 to 8
  (P29-2); more familiar, less: 0.0265 against 0.0366 on re-exposure (P29-3). **Law, as found:** the one
  quantity that follows both is the cumulative number of replay events of that track made awake, during pauses
  on it: it explains 0.554 of the variance of the later sleep replay rate (n = 76), against 0.347 for time on
  the track, 0.390 for the number of theta sequences and 0.219 for the rate of awake replay (P29-7); it holds
  cell by cell in 18 of 19 and 16 of 19 sessions (P29-8). The count is rate times time: the rate rises with
  newness (it follows how much the map of the track changed between visits, R2 = 0.273, P29-6), the time with
  repetition; so "longer duration or more repetitive experiences can still lead to more sleep replay" where
  newness or reward is lower (P29-9). Which trace runs at a given moment "is likely a stochastic process" whose
  odds the slow store shifts: what the cortex is doing just before predicts what the hippocampus replays
  (P29-11, a proposal with cited evidence). A formal rule exists only by simulation in small worlds: priority =
  gain x need (A10-069, round 2) [account]. **Counter-cases:** replay also "preferentially represented portions
  of the maze that were not currently in use and which had not been recently visited", and paths the animals
  "were incentivised to avoid" (`olafsdottir-2018` lines 276 to 280) [opened]. **Cannot:** repetition, total time
  and time at rest "were largely interdependent" in the design and reward came with every lap (P29-2); "the
  mechanisms underlying this selection process are unclear" (`rasch-born-2013` line 515) [opened]; no text gives
  a count of traces replayed against traces dropped.
- In the kit: which entries of a job's record are gone over in idle time (checked again, summarised, moved into
  the standing store). As a rule: an entry's priority is the number of times it was read or used again while
  the job ran; that count is higher for an entry that changed the map and for one that stayed in use long; the
  standing store's own state (what the next jobs are expected to touch) shifts the odds.
- Law carried: priority_i = (re-reads a minute) x (minutes in use), counted during the job. The kit already
  counts registered reads (the record's v2 D98); the count costs no tokens. No counterpart: gain x need as a
  computed worth; no text gives it in numbers outside small worlds.
- Condition carried: a count kept per entry while the job runs: a choice of the kit. That the count predicts
  what is worth keeping: in the field a correlation over 19 sessions; in the kit not known.
- Size carried: the field's 0.554: the count explains a little over half of what is replayed. Nothing for the
  kit.
- Group: 9 (f) (touches 9 (b))
- Competes with, depends on: S8b-22 (a mark set by word or by result); S8b-32 (shares by frequency of need);
  S8b-25.
- Opened: `olafsdottir-2018` lines 274 to 302; `rasch-born-2013` lines 484 to 523.

### S8b-22. The mark for keeping: apart from the item, set at the time or afterwards, and gone within a day
- From: A10-052 (HP-F), A10-068 (HC9), P29-1 (`pmc10710481` lines 26 to 43), P29-10 (lines 258 to 265), P29-16
  (`pmc4721959` lines 86 to 91, 181 to 190, 226 to 228), P29-17 (lines 186 to 190, 282 to 289), P29-19 (lines 173
  to 179), P29-22 (lines 357 to 361, 1017 to 1032), P29-23 (lines 886 to 889, 906 to 909, 992 to 1009), P29-37
  (`squire-2015-memory-consolidation` lines 408 to 418, 430 to 435), P22-25 (`moser-2015` lines 148 to 155).
- In the field: what is consolidated is decided by a mark that is not the item. It can be set afterwards: a
  reward promised "after learning (and before sleep)" for one of two equally trained sequences gave that one the
  larger gain; being told of a later test gave the larger benefit, and only then did recall follow slow-wave
  activity; "in all of these experiments, the expectancy about the later relevance of the memories was induced
  after the encoding phase" (`rasch-born-2013` lines 503 to 510) [opened]. It can be set at the time: cell groups
  that fired while two regions' rhythms were coupled "showed a distinctly increased probability to be
  reactivated" (lines 517 to 518) [opened]; a reward signal at learning "would seal a 'relevance tag'" that sleep
  then uses (P29-22, "a descriptive model"); marks in the cortex set at encoding "direct" the later rewiring, and
  their size "was related to how readily the new information would later be expressed" (P29-37). Attention, "and
  not merely general arousal", decides which new maps are kept stable (P22-25). **Sizes:** in people the
  selection by reward shows only late: no interaction the same afternoon, an interaction at three months (the
  sleep group remembered high-reward items better, p = 0.006; the wake group did not, p = 0.80) (P29-16); the
  gain for rewarded items followed the count of slow spindles in a 90-minute nap, R = 0.69, and not for the
  others (P29-17). **The mark fades:** it degrades over 24 hours faster than the item (A10-068, round 2); "if
  sleep does not occur within the 24-h period ... any saliency bias in memory is permanently lost, even with two
  nights of recovery sleep" (P29-1) [account]. **Cannot:** whether a late mark works as an early one "remains to
  be investigated" (lines 519 to 521) [opened]; a rival reading, that keeping simply follows how strongly an
  item was first taken in, is answered in one study by a split that found no effect of strength (P29-23); the
  proposed route for a late mark, a waking re-run of the old task when the news arrives, is untested (P29-10).
- In the kit: a field on a record entry that says "keep" or "move into the standing store", separate from the
  entry's content. As a rule: it can be written when the entry is made (by the result that came with it: the
  check it helped to pass) or later (by the owner's word, by a later job that needed it); a mark that is not
  acted on in the next idle period lapses; the entry itself outlives its mark.
- Law carried: none in numbers. The rule's three parts (separate, settable after the event, shorter-lived than
  the item) are carried as conditions on the form of the record.
- Condition carried: an idle period soon after the mark: in the field within 24 hours; in the kit the period
  after a job. Whether late marks select as well as early ones: open in the field, not known in the kit.
- Size carried: the field's 24 hours as the life of a mark against months for the item; in people the effect of
  the mark is seen at three months and not the same day, so a test of the kit's marks made at once would in the
  field's terms show nothing.
- Group: 9 (f)
- Competes with, depends on: S8b-21 (priority from counts needs no mark); S8b-29 (a surprise is a mark made by
  a result).
- Opened: `rasch-born-2013` lines 484 to 523.

### S8b-23. How fast the slow store takes a new item is set by how well it fits what is already there
- From: A10-064 (HC5), P29-33 (`squire-2015-memory-consolidation` lines 324 to 361, 511 to 512), P29-26 (lines 97
  to 103), P22-23 (`moser-2015` lines 122 to 136).
- In the field: rats first learned a frame of what food is where; "schema learning [was] slow, ∼6 weeks"; after
  it, new pairs seen once needed the fast store for hours, not weeks: a lesion three hours after left memory
  poor, one two days after left it good (P29-33). **Law**, as the model's authors revised it: "neocortical
  learning is characterized, not so much as fast or slow, but as dependent on prior knowledge. If the information
  to be learned is consistent with prior knowledge, neocortical learning can be more rapid" (P29-26); "the time
  course of consolidation is not fixed" (P29-33). In the fast store itself a new surrounding is first laid onto
  a frame "drawn from a set of preexisting maps": 10 of 12 cells had their place at once, others "took several
  minutes" (P22-23) [all account]. Conditions: the frame was itself learned with the fast store; consistent items
  only; the usual animal studies use animals with no prior learning, and their time courses may mislead (P29-33).
- In the kit: a finding that fits a frame the standing store already has (a convention recorded, a known kind of
  place with its rule) against one that fits none. As a rule: the first is filed in the standing store after one
  or two cases; the second stays in the job's record, whole, until enough like cases have come to make a frame;
  nothing that contradicts the standing store is written into it quickly (S8b-20's interference).
- Law carried: cases needed before filing falls with fit: from about 1/a (S8b-20) with no frame to one or two
  with a frame.
- Condition carried: a measure of fit a program can compute (the case matches a stored kind above the threshold
  of S8b-16): a choice of the kit; its error is that threshold's.
- Size carried: the field's six weeks against two days, 21 times [mine: 42/2]. In jobs: not known.
- Group: 9 (f)
- Competes with, depends on: S8b-16, S8b-24, S8b-36 (a remembered frame applied to a case it no longer fits).
- Opened: account only.

### S8b-24. What the slow store keeps is the spread of the cases, not the last case; the general form can state a false particular
- From: A10-063 (HC4), A10-072 (HC13), P29-34 (`squire-2015-memory-consolidation` lines 362 to 381), P29-35
  (lines 383 to 400).
- In the field: mice learned a goal that moved each day. Tested 1 day after 8 days of training they searched
  the most recent location; tested after 30 days they searched by the "cumulative statistical distribution of
  training experience across days": the quadrant used twice as often was searched twice as often (P29-35).
  The power to tell the training setting from a new one "diminishes over the course of a month" (P29-34). After
  sleep more than twice as many people found a hidden rule (A10-063, round 2). The price: the general form
  asserts particulars that are false (A10-072, round 2; no size) [all account]. **Two readings, undecided:** an
  active drawing-out of the pattern, or many fading traces whose leftovers add up "even in the absence of a
  specific pattern extraction process" (P29-35); whether detail too consolidates, only more slowly, is the
  text's own untested question (P29-34).
- In the kit: what a standing entry holds about a kind of place after many jobs. As a rule: it holds rates over
  the cases (how often this kind passed at the first try, which fault came how often), and the job's record
  holds the last case in full; a worker that needs the particular is given the record, and one that needs the
  expectation is given the standing entry.
- Law carried: by the second reading no mechanism of drawing-out is needed: a sum of decaying traces already
  gives the spread: entry <- entry x (decay) + case. This is the step law of S8b-20 seen over many cases.
- Condition carried: cases that recur by kind: the same condition as memory across jobs (S8b-33: few kinds at a
  time).
- Size carried: the field's 1 day against 30 days for the turn from the last case to the spread.
- Group: 9 (f)
- Competes with, depends on: S8b-23; the record's group 8, point 1 (what a too coarse record loses is what
  holds across many places).
- Opened: account only.

### S8b-25. Going over the record is a fixed amount: a cue moves it and does not add to it; each pass lowers an item's turn
- From: A10-051 (HP-E), A10-071 (HC12), A10-049 (HP-C), A10-056 (HP-J), A10-074 (HC15), P29-4 (`pmc10710481`
  lines 114 to 124), P29-12 (lines 274 to 279), P29-24 (`pmc4721959` lines 119 to 133), P29-38
  (`squire-2015-memory-consolidation` lines 437 to 445), P29-39 (lines 447 to 461), P29-40 (lines 463 to 465).
- In the field: "global and unselective strengthening would inevitably produce a system overflow"
  (`rasch-born-2013` line 488) [opened]. Sounds tied to one side of a track, played in sleep, biased which cells
  replayed; "cueing did not increase the overall number of reactivations, suggesting a capacity-limiting
  mechanism" (line 657) [opened]; it "biased replay toward the cued content at the cost of the noncued content"
  (P29-40) [account]. **Time course:** "most prominent within the first 20–40 min of sleep or rest after learning
  and decays later" (lines 590 to 591) [opened]; between two tracks the difference in replay stays constant
  while both rates fall with a like slope (P29-4). **Self-limiting, as proposed:** "the more a memory replays,
  the more its replay rate is decreased, effectively de-prioritizing a memory that has sufficiently replayed"
  (P29-12). **Push and pull:** replay strengthens the traces that matter; a general scaling-down weakens the rest
  "to improve the signal-to-noise ratio" (P29-38, P29-24). The amount is regulated: more ripples follow their
  disruption only "after a significant learning period" (P29-39) [account]. For what has become familiar, one
  reading is that another sleep stage "may help erasing episodic memory information once it becomes familiar"
  (lines 615 to 616) [opened]; what becomes of the fast trace is otherwise open (A10-074). **Cannot:** the size
  of the budget is in no text read.
- In the kit: the work done on a job's record in idle time (re-checking, summarising, moving into the standing
  store) and, wider, the store of the record's 9 (b). As a rule: it has a fixed budget per idle period; a cue
  (the owner's word, a failed check, a mark) changes the split and not the total; an entry's turn falls with
  every pass it has had, so the budget moves on by itself; all entries not gone over are weakened a little each
  period; an entry that has reached the standing store is dropped from the fast one.
- Law carried: sum of b_i = B, fixed; a cue to i moves an amount to it from the others; the turn of i falls with
  the passes it has had; all weights x (1 - d) each period. B has no value in the field.
- Condition carried: a budget that can be held fixed: met (it is tokens, and R3's width says what a period
  affords). The record's 9 (b) has the first clause; the falling turn and the general weakening are added here.
- Size carried: the field's 20 to 40 minutes of strongest replay after two hours or less of learning. B in
  tokens: a choice inside the meter; nothing to compute.
- Group: 9 (b) (touches 9 (f))
- Competes with, depends on: S8b-32 (how a fixed budget is shared by frequency of need); S8b-17 (how many items
  a store holds); S8b-21.
- Opened: `rasch-born-2013` lines 484 to 490, 586 to 660.

### S8b-26. Re-running while at work serves the choice in hand; re-running at rest serves the store
- From: A10-055 (HP-I), A10-066 (HC7), A10-067 (HC8), P29-18 (`pmc4721959` lines 217 to 230, 291 to 295), P29-30
  (`squire-2015-memory-consolidation` lines 226 to 248), P29-41 (lines 467 to 471), P22-28 (`moser-2015` lines 178
  to 192).
- In the field: "when animals actively engage in a task, such as at a decision point, replay becomes task
  focused": forward paths from where the animal is; "accurate spatial choices tended to be preceded by forward
  replay focused on the animal's current position"; when the animal lingers, replay turns to paths "in both
  forward and reverse directions that were distributed across the apparatus ... suggestive of consolidation";
  "'Offline replay' ... is likely to consist almost entirely of consolidative replay. 'Online replay' ... will
  be mixed" (`olafsdottir-2018` lines 285 to 300) [opened]. Many replay events ran from the present place to the
  goal, and the animal then took that path; this needs "previous experience with the environment and the rules
  of the task" (P22-28). Replay-like activity runs "whenever the hippocampus is not otherwise engaged in encoding
  activity" (P29-30). Replay joins parts that were met apart and shows a part seen but not walked (A10-066); in
  people a nap raised the linking of items never shown together, with the reaction times of direct recall
  (P29-18) [account]. Standing: a hypothesis; the same review says the distinction "is not particularly useful"
  where replay simply fetches what the present choice needs (lines 297 to 298) [opened].
- In the kit: reading the record again at two moments. As a rule: at a decision in the job (which place next,
  which variant) what is fetched is local and forward (what this choice touches and what follows from it); in
  idle time what is gone over is spread over the whole record and serves the standing store; whenever a worker
  or a slot is not taking in new work it falls to the second; going over joins entries that were made apart
  into one that no single step produced.
- Law carried: none in numbers. The switch is the state of engagement, not a controller.
- Condition carried: a record already built and rules already known (the field: the forward kind needs an
  established map): met after the map is made, not in the first minutes of a job on unknown code.
- Size carried: none.
- Group: 9 (f)
- Competes with, depends on: the record's group 8, point 6 (what a model derives from several workers' outputs
  is the weakest kind of statement: the joining of entries is of that kind); S8b-25.
- Opened: `olafsdottir-2018` lines 274 to 302.

### S8b-27. The planner and the habit: which of two ways of deciding acts, and what the habit cannot see
- From: A10-057 (HP-K), A10-077 (section 6, the finisher's question).
- In the field: one way of deciding chains a learned model of what leads to what; the other has stored what to
  do in each state and changes only by meeting that state again, "possibly many times" (A10-057) [account].
  **Law** (Daw, Niv and Dayan, as the textbook gives it): "Each process proposes an action, and the action chosen
  for execution is the one proposed by the process judged to be the more trustworthy of the two as determined by
  measures of confidence that are maintained throughout learning. Early in learning the planning process ... is
  more trustworthy because it chains together short-term predictions which can become accurate with less
  experience ... But with continued experience, the model-free process becomes more trustworthy because planning
  is prone to making mistakes due to model inaccuracies and short-cuts necessary to make planning feasible, such
  as various forms of 'tree-pruning'" (`sutton-barto-cmu`, chapter 14, lines 1474 to 1485) [opened]. **Sizes:**
  rats trained to 100 rewarded presses stopped pressing when the reward was made worthless; rats trained to 500
  did not: "devaluation had little effect on their lever-pressing; in fact, if anything, it made it more
  vigorous" (lines 1450 to 1466) [opened]. The model can be learned with no reward at all (A10-057). "Other ideas
  have been proposed for how animals arbitrate" (lines 1485 to 1488) [opened].
- In the kit: for a kind of place, either a worker plans the change from the map (a model request) or a program
  applies a stored rule (a habit: a codemod, a template, a kept answer). As a rule: both are scored on the same
  cases; the one with the higher measured confidence for that kind acts; a habit is blind to a change in what is
  wanted, so a change of the request or of the code under it sends its kinds back to planning (S8b-29 is the
  signal).
- Law carried: act by the larger of two confidences, each kept per kind and updated by outcomes; planning's
  errors grow with the depth of the chain and with pruning, the habit's fall with the number of cases met. The
  count at which they cross is per kind and is measured, not read.
- Condition carried: enough repeats of a kind for a habit to be scored: the same sparsity condition as S8b-33.
  A confidence that is calibrated: not known for a model's plan.
- Size carried: the field's 100 against 500 repeats for the turn to habit, in one task. The record's 9 (f) holds
  this pair; the arbitration law above is given here in the text's own words.
- Group: 9 (f)
- Competes with, depends on: the record's published-systems A3 (a model's steps that come out the same every
  time are a program); group 6, 1 (b) (the cascade of model strength: a habit is the cheapest level of it).
- Opened: `sutton-barto-cmu/text-ch14.txt` lines 1440 to 1492.

### S8b-28. The fast copy has to be kept until the slow store holds the item
- From: A10-076 (HC17), P29-27 (`squire-2015-memory-consolidation` lines 108 to 123), P29-31 (lines 257 to 322),
  P29-32 (lines 307 to 322).
- In the field: damage to the fast store loses what was learned lately and spares what is old. **Sizes:** in
  people with damage limited to the hippocampus the loss reaches back "just a few years"; with wider damage,
  decades (P29-27). In animals: fear of a setting learned 28 days before the lesion kept, 1 day before lost;
  problems learned 12 weeks before remembered better than those just before; "remote memory can be better than
  recent memory after a lesion" is the accepted sign (P29-31). Switching the fast store off for 7 days after
  learning, with learning and recall untouched, caused loss in one study and not in another (P29-32). With a
  frame in place the period is two days (S8b-23). **Cannot:** the gradient is not always found, in particular not
  for finding one's way; "there is presently uncertainty about both the time course of the gradients and the
  factors that mediate them" (P29-31) [all account].
- In the kit: how long a job's record (and anything else that exists once: a worker's proposal, a cached read)
  is kept. As a rule: it is kept until what it holds has been moved into the standing store or marked as not
  wanted; a record deleted, or a cache entry lapsed, before that loses exactly the newest findings.
- Law carried: retention time of the fast copy >= the time the slow store takes for that item; that time is
  short for an item that fits a frame and long for one that does not (S8b-23).
- Condition carried: a slow store that can say what it already holds: a choice of the kit (a key per moved
  entry).
- Size carried: the field's periods (two days with a frame; weeks in animals, years in people without). In the
  kit the two given lives are the cache's five minutes and one hour (Q4): anything a later job needs from a
  model-read prefix is lost at that line unless it was written down by a program first [mine].
- Group: 8 (touches 9 (f) and *invalidation and reuse*)
- Competes with, depends on: S8b-25 (drop from the fast store what has been moved); S8b-23.
- Opened: account only.

### S8b-29. The surprise signal: one broadcast number, the outcome against what was expected
- From: A10-058 (HP-L).
- In the field: a reinforcement signal is not the reward: "the reinforcement signal at time t is the TD error":
  the reward plus the (discounted) value of the new state minus the value of the old (`sutton-barto-cmu`,
  chapter 15, lines 177 to 182) [opened; the Greek letters are lost in the copy]. Such errors "signal
  discrepancies between current and earlier expectations of reward over the long-term" (lines 195 to 200)
  [opened]. The cells that carry it answer an unexpected reward, stop answering a reward once it is predicted,
  answer instead "the earliest predictors of" it, and fall "below baseline if a reward ... is omitted" (lines
  637 to 638, by the search) [opened in part]. **Sizes:** one such cell "makes roughly 500,000 synaptic contacts"
  (line 414), 100 to 1,000 times a typical cell's (A10-058) [account]. **Cannot:** "it is unlikely that a unitary
  master reward signal ... exists" (lines 172 to 175) [opened]; when a reward comes early the predicted dip does
  not follow; the signal may be a vector (A10-058) [account].
- In the kit: one number per checked place: the check's result minus the pass share expected for that kind of
  place (Q8). As a rule: nothing is updated where the result is as expected; where a pass was expected and the
  check failed, the number is negative and it is sent to every part that keeps an expectation about that kind
  (the habit's confidence of S8b-27, the standing entry of S8b-24, the allocation of S8b-32); the signal moves
  to the earliest step that predicts the result, so that a kind known to fail is caught where it is recognised
  and not where it fails.
- Law carried: delta = result + expected worth of what follows - expected worth before. The result becomes pass
  or fail; the worths become the expected pass shares held per kind. No counterpart is needed for the discount.
- Condition carried: an expectation held per kind before the check runs: not met until Q8 is measured per kind.
  One signal for all receivers: met by a program that writes it once to the record.
- Size carried: none; the field's width of broadcast (one sender, half a million receivers) is its own.
- Group: 9 (f) (touches 5, point 8: a setting that returns to its base)
- Competes with, depends on: S8b-19 (newness read from the tag, early and inexact); S8b-22; S8b-27.
- Opened: `sutton-barto-cmu/text-ch15.txt` lines 172 to 204.
