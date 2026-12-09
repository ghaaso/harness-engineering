# Hippocampus and cortex: account for the redo round (written by reader 4 of the tree's fields, Opus, 2026-12-08)

In the field's own terms only; nothing carried over to software. The base is the round-2 field file
`research-tree/build/units/context-tree-2/FIELD-HIPPOCAMPUS-CORTEX.md` (HC1-HC17 and the finisher's section 6), whose
body was read in full before this was written. This account is written from three entries read in this round by
reader 3c86c40b (`SOURCES-INDEX-TREE.md` part 2) and from the last lines of one of them, read here:

- **OB** = Olafsdottir, Bush, Barry 2018, "The Role of Hippocampal Replay in Memory and Planning" (review; main
  text, Box 1, figure captions and Conclusions read whole; entry OB1-OB11);
- **SB** = Sutton and Barto, second edition 2018, sections 14.5, 14.6, 15.2-15.6, 15.11 (textbook; entry SB1-SB8);
- **RB** = Rasch and Born 2013, sections II.F.2, II.F.3, the opening of III, III.A.1-5, IV.D, IV.E (review; entry
  RB1-RB6).

The lost items closed by these readings are HC-7 (OB whole), HC-6 (the SB sections named) and HC-2 (the RB
sections named). The texts were not opened again for this account except OB's Conclusions.

**How each size below is known.** "OB", "SB", "RB" = read in this round, at the place given in the entry. "round 2"
= a figure the round-2 file quotes from its own texts (CCN, KHM, SQ, BW, SW, MD, Sutton and Barto chapter 8,
RB13 cut, Rolls 9.2.8, van der Meer and Bendor 2025); not opened again here. Every size is from rodents unless
"people" or "primates" is said.

## 1. Mechanisms, with law, sizes, dependencies and limits

**HP-A. Replay events: what they are and how big.** In sleep and quiet waking the CA1 field shows sharp wave
ripples, 40-120 ms bursts at 140-250 Hz (OB1); RB gives 100-300 Hz for the ripple band and says a ripple involves
"only small subpopulations" of cells, a different set from ripple to ripple (RB6). Within ripples cells fire in the
order they fired during movement: an event lasts 100-300 ms, about 20 times faster than the experience (OB1); 10-20
times in slow-wave sleep (RB3); 7-10 times (round 2, SQ); the medial prefrontal cortex's reactivation is compressed
6-7 times and follows hippocampal ripples by about 40 ms (RB3). In REM sleep replay runs near the speed of the
experience (OB1). *Law of the compression:* one experience can be run many times in one rest period; the number of
runs is set by event duration against rest duration, not stated as a count in any text read. *Depends on:* stillness
and the absence of theta (OB3); recordings of 50-100 place cells per session (OB1). *Cannot:* the texts give no
count of how many distinct experiences one rest period covers.

**HP-B. How a replay event is told from chance, and the dispute over it.** Three steps (OB2): candidate events
from the ripple band, or multi-unit firing above three standard deviations for 40-500 ms; decoding in about 10 ms
windows by Bayes' rule with a flat prior and Poisson firing; a constant-speed line fitted to the position-time
matrix, its fit ranked against more than 100 shuffles. *Cannot (stated):* each shuffle assumes a different null;
shuffling spikes across cells is "overly liberal"; tracks reduce experience to few sequences. So every count of
replay in this field depends on which shuffle was used.

**HP-C. The time window of replay after learning.** Strongest in the first 20-40 min of sleep or rest after learning,
then decays; rarely seen past 24 h (RB3). Learning raises ripple size and number for up to 2 h (RB6). After learning
the spindle density around ripples rises for up to 2 s (RB6). Waking activity explains 10-30 % of the variance of the
same cells' firing in the sleep that follows (RB3). Replay is "most pronounced on the first day of exposure ... and
diminished on subsequent days" (OB4). *Law, as found:* replay of an experience is front-loaded and falls with time
and with familiarity. *Cannot:* early studies used overtrained animals (RB3), so the decay figures mix both.

**HP-D. Selection: what is replayed more, and how well each factor stands.** Found: newness (novel over familiar,
reverse replay especially; OB4); reward (ripples more common after correct rewarded turns than after unrewarded
errors; OB4); amount (fields "longer or more frequently explored" reactivate more strongly; RB3); cued content (sounds
played in sleep bias replay to where they were heard; OB4, RB5); dopamine released in a novel place strengthens its
later CA1 reactivation and retention (OB4). In people (RB1): relevance for future plans is "consistently found" (a
reward promised after learning for one of two equal sequences, a test announced after learning); emotion and the
strength of first learning are inconsistent. **Counterexamples to a simple rule:** replay also favoured parts of the
maze "not currently in use and which had not been recently visited", and paths the animal was trained to avoid
(OB4). *Cannot (stated):* "the mechanism controlling which precise sequence of place cells is replayed is also
unknown" (OB4); "the mechanisms underlying this selection process are unclear" (RB1). No text read gives a count of
traces replayed against traces not replayed, or a selection rule in numbers.

**HP-E. Replay is a fixed amount: cueing moves it, does not add to it.** Cueing one side of a track in sleep biased
which place cells reactivated, more strongly early in non-REM sleep, but "did not increase the overall number of
reactivations, suggesting a capacity-limiting mechanism" (RB5). The reason given for selecting at all: "global and
unselective strengthening would inevitably produce a system overflow" (RB1). *Law, as found:* a budget of replay per
sleep period, spent by bias. *Cannot:* the size of the budget is not given in any text read.

**HP-F. The mark for keeping can be set after the event.** In every experiment on expected relevance in people, the
expectancy "was induced after the encoding phase" (RB1); a reward announced afterwards gave the larger overnight
gain; only subjects told of a test showed recall tied to slow-wave activity. One candidate mark at encoding: cell
groups that fired while prefrontal-hippocampal theta coherence was high "showed a distinctly increased probability to
be reactivated" (RB1). Reward delivered in sleep each time one place cell fired made the animal spend more time in
that cell's field afterwards (OB6): the mark can be written during replay itself. *Cannot (stated):* whether a mark set
after encoding works the same way as one at encoding "remains to be investigated" (RB1).

**HP-G. The cortex takes part, not always second.** Visual cortex replays the same paths at the same time,
sometimes "with no hippocampal contribution"; deep medial entorhinal layers lag CA1 by about 10 ms; superficial layers
replay without coordinated hippocampal activity (OB6). Ventral striatal reward firing re-emerges just after
hippocampal replay and did "not decay during the 40 min recording" (RB3). *Timing law:* the cortical slow
oscillation (0.1-4 Hz delta in OB6) suppresses ripples and spindles in its down-phase and releases them in its
up-state; the hippocampus follows by about 50 ms; ripples nest in fast-spindle troughs (10-20 Hz spindles in OB6),
proposed as the transfer step; during slow frontal spindles 200-500 ms later the cortex "might be 'functionally
deafferented'" (RB6). Stronger ripple-spindle coupling went with recall; when encoding was cut short, stimulating
cortex at each ripple "rescued" the memory (OB6).

**HP-H. The model of consolidation, as these texts state it.** An episode is written into cortical networks with its
parts "bound together" by the hippocampus; reactivation strengthens cortex-to-cortex links; slow-wave reactivations
"might only tag" cortical synapses for later strengthening in REM sleep; general features emerge "simply because
commonalities ... are more frequently reactivated"; repetition allows integration "without overwriting these older
memories" (RB2). OB5 restates it as "an active process by which new memory traces are selected and incorporated into
the existing corpus of knowledge at variable rates and with differential success according to their content"; the
rate depends on related prior knowledge; the time scale is "of decades in humans". *Cannot:* doubt "whether memory
traces ever become fully independent of the hippocampus" (OB5). *Four caveats (OB7):* novelty and salience findings
were made mostly awake; disrupting ripples may disrupt the state, not replay; replay may only stabilise traces in
the hippocampus; preplay is disputed. *Causal evidence:* blocking CA3 output cut ripples, reactivation and later
recall; ripple suppression (84 % of pulses in slow-wave sleep) impaired spatial memory (RB4); interrupting ripples
slowed learning (OB4); but "direct disruption of memory reactivations ... has not yet been demonstrated" (RB4).

**HP-I. Offline against online replay: the proposed switch.** On reaching or leaving a decision point awake replay is
forward, local, task-focused and precedes correct choices; when the animal lingers it is forward and reverse,
"distributed across the apparatus", "suggestive of consolidation" (OB9). "'Offline replay' ... is likely to consist
almost entirely of consolidative replay. 'Online replay' ... will be mixed" (OB9). Interrupting ripples at decision
points impaired choices, at other points not (OB8). Forward replay before movement, reverse at reward, "no longer clear
cut" (OB8). Replay joins parts met separately and shows a part "seen but not experienced" (OB8). *Standing:* a
hypothesis; "specific mechanisms are still lacking" (OB, Future Directions). The review's last question: "Is the
content of replay prescribed or can it adapt to changing demands, dictated by current tasks and behavioural state?"
(OB Conclusions, read here).

**HP-J. What becomes of familiar traces.** One reading of REM replay: it "may help erasing episodic memory information
once it becomes familiar" (RB3). Whether replay matures cortical memories, stabilises new hippocampal assemblies, or
both, is listed as open (OB Conclusions). For traces never selected, no text read in this round says.

**HP-K. A learned model of the world, and the shift from planning to habit (the computation).** A cognitive map is
a learned model with a state-transition part and a reward part, learned without reward ("latent learning", SB1).
A model-free learner changes its action in a state only by visiting it, "possibly many times"; for a model-based one
"a change in its model automatically (through planning) changes its policy" (SB2). *Sizes:* devaluation reduced
pressing after 100 rewarded presses of training, "had little effect" after 500 (SB2). *Arbitration law (Daw, Niv,
Dayan 2005, as SB2 states it):* each process proposes; the one judged more trustworthy by its confidence acts; early,
the planner, because it chains short predictions accurate with little experience; later, the habit, because planning
errs through model inaccuracies and short-cuts such as "tree-pruning". *Where:* dorsolateral striatum for habit,
dorsomedial for goal-directed, orbitofrontal cortex for the reward part, the hippocampus for the transition part
(forward sweeps at a choice point, matching the path taken; SB8). *Open (stated):* whether planning is all at
decision time or models are "sometimes engaged in the background to refine or recompute value information" (SB8).

**HP-L. The surprise signal about reward.** Phasic dopamine firing carries "an error between an old and a new estimate
of expected future reward" (SB4): the TD error, reward plus discounted value of the new state minus value of the old
(SB3). Four matches: response only to unpredicted reward; cues acquire it; it moves to the earliest reliable cue;
firing drops below baseline when a predicted reward is omitted (SB4, SB6: responses moved to a cue 1 s earlier; fewer
neurons responded once learned; 23-44 neurons averaged). *Sizes of the broadcast:* one dopamine axon about 500,000
synaptic contacts, 100-1,000 times a typical neuron's (SB5). *Depends on:* a baseline rate (negative errors), a
distinct internal signal per time step after a cue (SB4). *Cannot:* when reward comes early, neurons respond but do
not dip at the expected time as the model predicts (SB7); "it is unlikely that a unitary master reward signal ...
exists" (SB3); subpopulations differ, so the error may be a vector (SB5). Not known "whether dopamine directly
modulates the occurrence of replay" (OB4).

**HP-M. Outside rodents.** Ripples near 100 Hz, about 50 ms, locked to slow waves; reverse-order reactivation in a
30-second planning period (MEG); reactivation frequency at rest correlates with later memory; "none of these studies
provide direct evidence for hippocampal replay" (OB10).

## 2. Round-2 mechanisms with their sizes and conditions

| round-2 | sizes | conditions | place and how known |
|---|---|---|---|
| HC1 two stores, opposite settings | step size 1 memorises the last outcome, 0.005 settles on the rate, 0.1 wavers | one unit, outcome two times in three | round 2 (CCN fig. 7.7) |
| HC2 replay, interleaved | events 100-300 ms; compression about 20 (OB1), 10-20 in slow-wave sleep (RB3), 7-10 (round 2, SQ), 6-7 in prefrontal cortex (RB3); ripples 40-120 ms at 140-250 Hz (OB1) | stillness, no theta; offline or quiet waking | OB1, OB3; RB3; round 2 |
| HC3 replay chosen by worth | no count of chosen against not chosen in any text read; reward, newness, amount found; future relevance "consistently found" in people | counterexample: unvisited and avoided paths replayed (OB4) | OB4, RB1, RB3 |
| HC4 the kept form changes kind | rule found by more than twice as many after sleep; 59 % rule against 41 % faster | one task, people, practice before sleep | round 2 (BW, SW) |
| HC5 fit sets the slow store's speed | two new pairs in one exposure after about six weeks of schema; survived lesion at two days, not three hours; human time scale of decades (OB5) | a learned schema; consistent items only | round 2 (KHM, SQ); OB5 |
| HC6 both stores at recall | no size | | round 2 |
| HC7 replay recombines | no size; joins parts met separately; shows parts seen, not experienced | | OB8; round 2 |
| HC8 offline against awake | awake: forward, local before a choice; offline almost wholly consolidative | ripple interruption at decision points only impairs choices | OB8, OB9 |
| HC9 the mark, separate, late, fading | marks degrade over 24 h faster than items (round 2, SW); set after encoding in every relevance experiment (RB1); theta-coherence mark at encoding (RB1) | people for relevance; rats for coherence | RB1; round 2 |
| HC10 gain times need | no size beyond the small floor of gain | small deterministic worlds | round 2 (MD) |
| HC11 prioritized sweeping | no size in the sections read here | discrete states | round 2 (SB ch. 8) |
| HC12 push, pull, fixed budget | cueing biases without adding (RB5); budget size not given; replay strongest 20-40 min, rarely past 24 h (RB3) | non-REM, early in sleep | RB3, RB5 |
| HC13 general form asserts false particulars | no size in this round | | round 2 |
| HC14 not a transfer | cortex replays without hippocampus; entorhinal lag about 10 ms; prefrontal lag about 40 ms | | OB6, RB3 |
| HC15 fate of the fast trace | open (OB5, OB Conclusions); REM may erase the familiar (RB3) | | OB, RB3 |
| HC16 cheap familiarity | no size | | round 2 |
| HC17 time course not constant | facts need the fast store for years in people, weeks in animals, two days where they fit; "decades" (OB5) | | round 2; OB5 |
| section 6, habit against planning (the finisher's question on idle-time review) | 100 against 500 presses; dopamine axon about 500,000 contacts | lever, devaluation by illness away from the lever | SB2, SB5 |

## 3. What the texts do not hold, and what is unread

No text read gives a count of traces replayed against traces dropped, the size of the replay budget, or a selection
rule stated in numbers; the only formal rule remains MD's (round 2), by simulation. No teaching text on selection in
sleep exists among those read; SB treats the computation and the dopamine signal, not sleep. Every count of replay
depends on the shuffle used (HP-B).

Unread on disk for this field (index part 1): `pmc10710481`, `pmc4721959`, `squire-2015-memory-consolidation` (round
2 read its own copy), the rest of `rasch-born-2013` (I, II.A-E, II.F.1, III.B, III.C, IV.A-C, IV.F, V-IX), the rest of
`sutton-barto-cmu` (chapter 8 from 8.5, 14.1-14.4, 14.7, 15.1, 15.7-15.10, 15.12-15.13). In the round-2 set, Rolls
chapter 9 beyond 9.2.8.4-5 (HC-8).
