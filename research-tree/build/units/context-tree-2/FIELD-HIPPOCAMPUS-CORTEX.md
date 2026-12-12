# Field file: the hippocampus and the neocortex as two memory stores, from a full reading (field session A, 2026-12-02)

Written by field session A (Fable, transcript ae25ad29) from its own reading of every text below, in full. The first
refuter's version, written from passages, is kept unchanged as `FIELD-HIPPOCAMPUS-CORTEX.passages.md`. The numbers
HC1 to HC7 mean the same mechanisms as in that version, so that `REFUTATION.md` still points at the right entries;
HC8 to HC17 are new. Organising principles only. Nothing here is a design: each "for sessions, this needs" line is a
question for the designer.

His words for this field: "Fast store in front, slow store behind. The hippocampus takes the write. During sleep it
replays some of those traces into cortex and drops the rest. That is an LSM tree whose compaction is not 'merge the
whole level.' It replays what was surprising or rewarded. Steal: compact by utility, not by size ratio. A cold level
that never paid for itself should not be rewritten."

## 1. The sources, tested against his scope rule

Texts are under `research-tree/build/teaching/context-tree/`. "Teaching" means a course, lecture notes or a textbook
chapter (rule 1); a review or a paper is not teaching material by itself.

| short name | text | kind | what it covers of his note | read |
|---|---|---|---|---|
| CCN | O'Reilly and others, *Computational Cognitive Neuroscience* ed. 5, chapter 7 "Memory" (`hippocampus-ccnbook-ed5`) | textbook chapter | the two stores and why; consolidation in three paragraphs | in full, 7.1 to 7.6.1 |
| KHM | Kumaran, Hassabis, McClelland 2016 (`hippocampus-kumaran2016`) | review by the theory's authors | the theory whole, replay and its roles, the hypothesis that replay reweights experience | main text in full; its ten boxes and glossary were cut by the fetch helper and are read with the second field |
| SQ | Squire, Genzel, Wixted, Morris 2015 (`hippocampus-squire2015`) | review | the evidence for and against consolidation; replay and down-scaling in sleep | in full |
| BW | Born and Wilhelm 2012, "System consolidation of memory during sleep" (`hippocampus-born-wilhelm2012`, **added**) | review by the model's authors | sleep as the offline period; that consolidation is selective; what is erased; how the memory changes | in full |
| SW | Stickgold and Walker 2013, "Sleep-dependent memory triage" (`hippocampus-stickgold-walker2013`, **added**) | review | what marks a memory for keeping or forgetting; the forms a kept memory takes | body in full (abstract to summary) |
| SB | Sutton and Barto, *Reinforcement Learning: An Introduction*, 2nd edition, draft copy from a university course page, chapter 8, sections 8.1 to 8.4 and 8.9 (`hippocampus-sutton-barto-ch8`, **added**) | textbook chapter | replay from a store as a computation; replay in random order against replay in order of priority; what happens when the stored model is wrong | 8.1 to 8.4, 8.9 and the chapter's remarks in full; 8.5 to 8.8 not fetched (sample against full updates, search) |
| MD | Mattar and Daw 2018, "Prioritized memory access explains planning and hippocampal replay" (`hippocampus-mattar-daw2018`, **added**) | one paper | the only formal statement found of "replay in order of utility", with its derivation and its own list of limits | in full, methods and derivation included |

**Where the first set fell short, and what was done.** The first three texts cover "fast store, slow store, replay"
and the evidence. They are thin on two points his note turns on: what decides which traces are replayed, and what
happens to the rest. Chapter 7 gives selection one clause and KHM one section stated as a hypothesis. Four texts were
added. Only one of them (SB) is teaching material, and its subject is the computation, not the brain. **No textbook
chapter or course text was found that teaches how sleep replay selects**: one open introductory textbook of
behavioural neuroscience was found by search, and by the search result's summary (not opened) its memory chapter
names consolidation without replay or selection. So on selection the field rests on a textbook for the computation,
two reviews for the biology and one paper for the rule. That is said here so that nobody takes it for more.

**Not read, with the reason.** The founding paper of 1995 (fetched by the helper, dropped at 297 KB): its argument
for two stores is in CCN 7.3 and in KHM's summary, and the points of his note that were short are others. A long
review of sleep and memory (2013) and a mechanisms review (2019): the first is several hundred KB, the second has no
copy in the open archive. The database side of his note (the log-structured merge tree) is not my reading: it is
taken from `FIELD-DATABASE.md` DB3.1, the first refuter's reading of the course note.

## 2. Mechanisms

**HC1. Two stores with opposite settings, because the two jobs conflict.**
*Function:* keep the particulars of single events, and also extract what holds across many.
*How:* the slow store is "parametric rather than item-based": knowledge sits in shared connection weights
"optimized for the entire domain". It must change in small steps for two stated reasons: "each experience represents
a single sample from the environment", and "the optimal adjustment of each connection depends on the values of all
of the other connections" (KHM, "Summary of the theory"). The textbook shows the first reason with one unit that
sees an outcome occurring two times in three: at step size 1 it "only memorizes the very last outcome", at 0.005 it
settles on the true rate, at 0.1 it wavers (CCN figure 7.7). A generic network forced to learn a second list after a
first lost the first entirely where people kept about half (CCN 7.1, figure 7.1): catastrophic interference. The
fast store holds each event in a sparse code that overlaps little with the others, so one exposure is enough and
does not damage the rest. "The things you do to make the generic neural model better at episodic memory actually
interfere with its ability to be a good model of neocortex" (CCN 7.3).
*Rests on:* a slow store whose entries share parameters. That sharing is what makes a fast write harmful.
*Cannot:* the fast store alone "would also be insufficient due to capacity limitations and its limited ability to
generalize"; separated codes disregard "shared structure between experiences, thereby limiting both efficiency and
generalization" (KHM). The field's counterexample: people with exceptional memory for episodes "often suffer from a
commensurate difficulty with generalizing" (CCN 7.3). The slow store alone cannot act on one event (KHM's lion at
the watering hole).
*Softened by its authors:* the split is "a softening of the originally strict dichotomy" (KHM, concluding remarks):
the fast store does some generalising (HC7) and the slow store is sometimes fast (HC5).
*Without the field's words:* one store takes each event whole and at once; a second holds what is common to many
events and is changed in small steps, because each of its parts serves many events.
*For sessions, this needs:* a slow store whose content is general and shared (rules, the map, what every start
loads), so that a hasty write from one episode can damage it. A set of notes filed by key is not that: one note
does not corrupt another. Of the two reasons only the first carries over as it stands (one episode is one sample).

**HC2. Replay: while idle, the fast store presents its items to the slow store again, many times, mixed with other
material.**
*Function:* lets the slow store take in a new item without losing old ones.
*How:* in rest and sleep, recent experiences are reactivated in bursts, compressed in time ("by a factor of about
20", KHM; "7-10 times faster", SQ), which "allows a single event to be replayed many times during a single sleep
period". The new item is "interleaved with replay and/or ongoing exposure to other experiences" (KHM, "Replay ...").
A cortical slow rhythm times the bursts so that what the fast store sends arrives while the slow store is able to
change (BW, "Sleep's role ..."). Disrupting the bursts impairs later memory (KHM; SQ figure 2D); presenting during
deep sleep a smell that was present at learning improved memory for what was learned, and did not when given awake
or in the other sleep stage (BW, "Reactivation ...").
*Rests on:* idle time; the item still intact in the fast store when its turn comes; a slow store that is not taking
new input at that moment (HC8).
*Not settled:* "Which other memories are selected for interleaving with the new experience remains an open
question": all recent ones, related ones, or patterns the slow store generates from its own knowledge (KHM). The
measured reactivation is "relatively weak", and the textbook's verdict on consolidation as a whole is that it occurs
"at least to some extent, in at least some situations" (CCN 7.3.2). Whether a given reactivation is set off by an
input or arises by itself, "e.g. due to the relative freshness of a representation", is "an unsolved issue" (BW).
*Not the only path:* "disrupting replay slows learning without abolishing it" (MD 2.1). Replay speeds the slow
store's learning; it is not the only way that store learns.

**HC3. What is replayed is chosen, and the choice follows worth, not frequency or recency alone.**
*Function:* keeps rare but important events from being "swamped by the wealth of typical experiences" (KHM).
*What the texts report as found:* replay "may be biased towards rewarding events" (KHM); in sleep it represents
rewarded parts of a place more than similar unrewarded parts (MD 2.3); it is more frequent in new surroundings and
falls as they become familiar, while the places most visited are the ones most likely to take part when replay does
occur (MD 2.5); in people, sleep kept emotional items over neutral ones, items tied to a money reward, items the
person was told would be tested, and items marked "remember" over items marked "forget" (SW, "Sleep-dependent
consolidation"; BW, "Selectivity ...").
*What is the authors' hypothesis:* that the fast store lets "the general statistics of the environment ... be
circumvented by the reweighting of experiences", by preferential storing, stabilising and replay, for experiences
that are "surprising or novel; high in reward value (either positive or negative) or in their informational content
(e.g. in reducing uncertainty about the best action to take in a given state)" (KHM, "Proposed role ...").
*Rests on:* a signal of worth that reaches the store (HC9); a store or a replay time too small for everything, so
that choosing matters (HC12).
*Cannot:* the reweighting can run away: "a unique aversive experience may be transformed into a persistent and
dominant representation through a runaway process of repeated reactivation" (KHM); the paper on the utility rule
names rumination and craving as the same fault (MD abstract, discussion). And it biases the slow store: "Under what
conditions does the proposed hippocampal reweighting of experiences result in a biased neocortical model of
environmental structure?" is listed as open (KHM, outstanding questions).
*Without the field's words:* what is passed from the fast store to the lasting one is picked by a recorded worth,
not taken in order of arrival; picking distorts the lasting store's picture of how often things happen.
*For sessions, this needs:* a worth per stored trace that a program can read; a rule against runaway; an account of
the bias that selection puts into whatever general store is fed.

**HC4. What arrives in the slow store is not what left the fast one.**
Consolidated memories become "more 'semanticized' and generalized, integrating with other existing memories, as
compared to the more distinct and crisp pattern separated representations originally encoded" (CCN 7.3.2). The
reviews name three outcomes for a kept memory: it is strengthened as it was; it is fitted into existing knowledge;
or several new items are merged into a new general pattern, from which the common gist or a rule is drawn "even
while individual item-memories are forgotten" (SW, "Memory evolution", figure 2). After sleep more than twice as
many people found a hidden rule in a task they had practised, and only if they had practised it before sleeping
(BW, "Changes in quality ..."). Which of the outcomes happens is not predictable from the texts: in the same task
59 % found the rule and 41 % instead got faster at the long way (SW, "Selective memory evolution").
*For sessions, this needs:* two questions kept apart: what happened in that episode (exact, fast store), and what is
now known (general, slow store). Passing an item on changes its kind.

**HC5. How fast the slow store takes an item depends on whether it fits what is already there.**
Animals that had learned a set of flavour-place pairs over about six weeks learned two new pairs in one exposure,
and these survived removal of the hippocampus two days later (not three hours later); in an unfamiliar arena there
was no such rapid learning (KHM, "Rapid schema-dependent consolidation"; SQ, "Interpreting behavioral measures").
In the model, consistent items were learned rapidly "without disrupting existing knowledge", inconsistent ones "much
more slowly and necessitated interleaved training", with the same small step size in both cases. The authors amend
the theory: the need for slowness "only applies when new information is inconsistent with existing knowledge", and
the slow store's rate is "prior-knowledge dependent, rather than being slow per se" (KHM).
*Counterexample this gives:* "new things must wait in the fast store" is false for things that fit.
*For sessions, this needs:* a test of fit between a new finding and what is stored. What fits can be filed at once
and cheaply; what contradicts needs the slow path, and is what HC3 marks as significant.

**HC6. Recall uses both stores together, and frequent use moves the load.**
Tasks fall "on a continuum, with varying degrees of dependence on the two learning systems depending on task, item,
and other variables" (KHM, "Joint contribution ..."). "If a memory pattern is reactivated frequently, then these
cortical connections can be strong enough to drive reactivation of the full memory, without the benefit of the
hippocampus at all" (CCN 7.2.1). Without the fast store new general knowledge can still be learned, slowly, and is
"more brittle in the way it could be accessed" (CCN 7.3.1). Whether anything is found at all "depends critically on
how the system is probed" (CCN, chapter opening).

**HC7. Replay also recombines.** It can start far from where the animal is, "reflect novel shortcut paths by
stitching together components of trajectories", look ahead before a choice, and run through places "seen but never
visited" (KHM, "Additional roles of replay"). Passing the fast store's output back in as its next input links
separately stored items into inferences never experienced (KHM, "The hippocampus, inference and generalization");
"weak" traces "that support only relatively poor item recognition" still gave "near-normal generalization". The
utility paper treats forward, backward and remote replay as one operation done in different orders (MD,
discussion). Replay is a computation over stored items, not only a copy.

**HC8. Passing-on happens offline, and a reactivation while awake does the opposite of one in sleep.**
*How:* "Because both stores are used also for encoding of information, this encoding could interfere and disturb the
proper consolidation process", so reactivation and redistribution "take place in offline periods" (BW, "Stability
versus plasticity"). Replay-like activity also occurs in quiet waking, "whenever the hippocampus is not otherwise
engaged in encoding" (SQ, "Neuroimaging studies"). The same cue-driven reactivation, followed by learning a
competing layout, weakened the first memory when given awake and strengthened it when given in deep sleep (BW,
figure 2): awake reactivation "may primarily serve to update the reactivated memory with new information", after
which it must settle again; reactivation in sleep hardens it.
*Without the field's words:* reading a trace while new input is arriving opens it to change; replaying it while no
input arrives fixes it.
*For sessions, this needs:* to know which of its reads of stored material happen in the middle of work (the item
may be rewritten by what is going on) and which happen while idle.

**HC9. The mark that selects a trace is separate from the trace, can be set afterwards, and fades faster than the
trace.**
*How:* selection "appears to be governed by salience tags attached to memories during or shortly after encoding and
subsequently utilized during sleep" (SW). The mark can be set after the event: reward announced only after
learning, a test announced only after learning (SW; BW: "the expectancy manipulation occurred after the learning
phase"). It is specific: being told to think about or to suppress an item made no difference; "it was the specific
awareness of future relevance" that did (SW). Marks "degrade over 24 hr, ... faster than the item-memories
themselves, suggesting that the tags may be distinct from the memories themselves": without sleep in the first night
the difference between marked and unmarked items shrank (SW). A plan already carried out lost its advantage (BW).
The slow store also sets marks of its own at the time of the event, which later guide where the passed-on memory
lands (SQ, "Monitoring ...": cortical "tagging").
*Not settled:* the mechanisms that create the marks and that gate by them "remain largely uncharacterized"; whether
a mark is required at all for the plainest kind of keeping is "unclear" (SW). "The underlying mechanisms of this
selection process are presently obscure" (BW).
*Without the field's words:* worth is recorded beside the item, by a different process, sometimes after the fact,
and the record of worth is short-lived: selection has to run before the marks are gone.
*For sessions, this needs:* a place for worth that is written by events after the trace (a check passed or failed,
a correction, a later re-use) and a rule for how long an unused mark counts.

**HC10. The worth of one replay can be defined: what it would change, times how often that will matter.**
*How (MD, methods 4.2):* the value of replaying one stored step is the gain in future reward from the change of
behaviour it causes, and it factors into two terms. *Gain*: how much better the choice at that point becomes
because of the update. *Need*: how often, discounted by distance in time, that point is expected to be reached.
Both must be above zero: "a backup that has no effect on behavior has zero utility even if the target state is
expected to be visited in the future"; and "the utility of a backup is zero if a state is never expected to be
visited again, even if this backup would greatly impact behavior". The rule explains an asymmetry found in animals
that "surprise" alone does not: backward replay rises after a reward grows and falls after a reward shrinks, because
bad news about the best option changes nothing when no better option exists; bad news that makes another option
preferable is replayed (MD 2.4). With learning, gain falls (little is left to change) and need concentrates on the
routes actually used (MD 2.5).
*Rests on:* a prediction of what will be needed, learned only from real experience ("only experience can teach an
agent about the situations it is likely to encounter", MD 2.5); knowing what an update would change before doing it.
*Cannot (the paper's own list, discussion and methods):* it is "not intended as ... a mechanistic or process-level
account": computing gain "requires that the agent knows the effect of a backup on its policy prior to deciding
whether to perform it", which the authors call "admittedly unrealistic"; a working version "will require heuristics
or approximations". It is short-sighted: it "neglects the possibility that a backup may harvest additional gains by
setting the stage for other, later backups". It was shown only in small, fixed, deterministic worlds, with
uncertainty left out. The worths were "re-computed for all experiences after each planning step". And every
experience was given a small floor of gain, "to capture an assumption of persistent uncertainty due to the
possibility of environmental change": the rule as run never lets an item's worth reach exactly zero.
*How sure:* a theory, by simulation, matched to published recordings in kind and "with no parameter fitting"; one
paper.
*Without the field's words:* handle a stored item again only if doing so would change what is done, and in
proportion to how soon and how often the place it bears on will be reached.
*For sessions, this needs:* an estimate, per stored item, of whether it would change what a session does (gain) and
of whether a session will be in the place it applies to (need). Both are predictions; neither is a size or an age.

**HC11. Ordering replay by priority, in the textbook's form; and the two ways it goes wrong.**
*How (SB 8.2, 8.4):* the same update rule serves real events and events recalled from the store, so recalled events
can be worked through in any spare moment, "in small, incremental steps", interrupted "at any time with little
wasted computation". Recalling stored events at random wastes almost all the work: early on "it is pointless to back
up along almost all transitions". Prioritized sweeping keeps a queue of "every state-action pair whose estimated
value would change nontrivially if backed up, prioritized by the size of the change"; after each update it puts the
items leading into the changed one on the queue if their own change would pass a small threshold, and so works
backward from what changed "until quiescence".
*Rests on:* knowing, for each stored item, which items lead into it; separate, countable items.
*Cannot, 1 (SB 8.4):* "the algorithms appear to rely on the assumption of discrete states. ... If function
approximation is used to learn the model or the value function, then a single backup could influence a great many
other states. It is not apparent how these states could be identified or processed efficiently." Where one change
touches many general entries at once, the queue has no way to list what to visit.
*Cannot, 2 (SB 8.3):* replay works from the store, and "when the model is incorrect, the planning process will
compute a suboptimal policy". An error that promises too much is found out by trying. An error the other way is not:
when a better way opens and the stored model does not know it, "the modeling error may not be detected for a long
time, if ever"; "the more they planned, the less likely they were" to find it. The textbook's remedy is to count the
time since each item was last tried against the real world and give a bonus that grows with it, on the presumption
that "the more time that has elapsed, the greater ... the chance that the dynamics of this pair has changed"; "all
this testing has its cost".
*Without the field's words:* work through stored items in order of how much each would change, following the chain
backward from each change; and re-check against the world, on purpose, the items that have gone longest unchecked,
because replay can only repeat what the store believes.
*For sessions, this needs:* for a stored finding, the list of findings and rules that depend on it; and a clock per
item since it was last confirmed against the code or a run.

**HC12. Forgetting: a push and a pull, a fixed amount of replay, and an unsettled question.**
*How:* two processes are proposed for sleep: replay, a "push" that strengthens "important" traces, and
"downscaling", a "pull" that weakens across the board "to improve the signal-to-noise ratio"; replay is widespread
and coordinated, downscaling local (SQ, "Monitoring ..."). Selection is needed at all because "a global
strengthening of newly acquired memory traces ... would inevitably result in a system overflow" (BW,
"Selectivity"). Replay behaves like a fixed budget: it "seems to be homeostatically regulated", and cueing one
content during sleep "biased replay toward the cued content at the cost of the noncued content" without raising the
total (SQ). People with more of the sleep rhythm tied to consolidation recalled more of the "remember" items and
fewer of the "forget" items, which does "not appear to fit a simple decay theory" (SW).
*Not settled:* "Do memories not selected for consolidation just decay over time, or is there an active unlearning
of hippocampal memories during sleep?" (BW, "Perspective"). That the slow rhythm drives "processes actively erasing
information from hippocampal sites that are irrelevant for future behaviour, thus freeing the hippocampus for the
encoding of new information" is offered as speculation (BW, "Selectivity").
*The textbook's angle:* most people forget "the vast majority of the daily flux", keeping "only the particularly
salient or meaningful events"; the few who keep nearly everything do it by "obsessive rehearsal and retrieval", and
complain that they are "unable to forget" (CCN 7.1). Keeping is the effortful act there; losing is the default.
*For sessions, this needs:* a statement of what happens to a trace that is never selected: it is left to age out,
or it is removed, and at whose cost it sits there meanwhile.

**HC13. The general form has a price: it asserts particulars that never occurred.**
After studying lists of words related to one unlisted word, people who slept were more likely than people who stayed
awake "to falsely remember encountering the common link" word; memory for the listed words fell while memory for the
unlisted gist word did not (SW, "Gist extraction"). The review's own figure for merging items says it "can also lead
to a false memory ('I saw EFG')". In animals the ability to tell the trained place from a similar one faded over a
month while the memory itself became independent of the hippocampus, and only animals that could still tell the
places apart still needed the hippocampus (SQ, "Interpreting behavioral measures"): either consolidation "gradually
extracts statistical regularities while permitting details to be lost", or it "occurs against a background of
normal forgetting"; the text leaves both open.
*Without the field's words:* a store of generalisations answers a question about one episode with what is typical,
and reports it as remembered.
*For sessions, this needs:* never to answer "what happened in that run" from the general store. His first aim is
fewer hallucinations: this is the field's named way in which a summary store produces them.

**HC14. It is not a transfer. Both stores are written at the event; the fast store holds the binding.**
"The idea is not that memory is literally transferred from the hippocampus to the neocortex, for information is
encoded in the neocortex as well as in hippocampus at the time of learning" (SQ, introduction); "new information is
initially encoded in parallel into both the temporary and the long-term store", and the temporary store then acts
as "an internal 'trainer'" of the other (BW). What the fast store holds is the conjunction: it binds "all the
disparate elements of an episode" and at recall reinstates them "out into the cortex" (CCN 7.2.1). Consolidation is
the slow store's parts becoming connected to each other so that they can be recalled together without the binder
(SQ figure 3). Activating the marked cortical cells directly recalled a memory one day old with the hippocampus
switched off: the content was in the slow store from the first day; what was missing was the way to call it up
(SQ, "The use of molecular-genetic techniques").
*Without the field's words:* the fast store is the record of which parts belong together; the parts lie in the big
store from the start. Passing on means the big store learns the grouping itself.
*For sessions, this needs:* to say, for whatever a session's fast store is, whether it holds content or holds what
ties content together and where it lies. The field's fast store is the second kind.

**HC15. What becomes of the fast trace afterwards is open, and so is whether it stays true to a slow store that
changes.**
Open questions listed by the theory's authors: "What is the fate of hippocampal memory traces after systems-level
consolidation is complete?" and "Are hippocampal representations updated to incorporate changes in neocortical
representations (the 'index maintenance' problem), and if so how?" (KHM). On the first, one view holds that general
knowledge can leave the fast store entirely while detailed episodes need it "even after years" (BW; SQ: the
multiple-trace and transformation views); the other, that detailed episodes also become independent, on the ground
that patients without a hippocampus recall early episodes in detail and as remembered, not merely known (SQ,
"Studies of retrograde amnesia").
*For sessions, this needs:* an answer the field does not give: whether the exact trace may ever be dropped once its
general form is filed, and how a pointer into the general store is kept right when that store is rewritten.

**HC16. A cheap "seen before" signal exists apart from recall.**
The slow store by itself gives a coarse, graded sense of familiarity after one exposure; recalling the particulars
needs the fast store. The two are separable (the first survives loss of the hippocampus) and the view is "now widely
accepted" (CCN 7.4). The hippocampus may also compute how new a situation is and send that onward, "purely
conjecture at this point" (CCN 7.3.5).
*For sessions, this needs:* a decision on whether "have I met this before" is asked separately from, and more
cheaply than, "what do I have on it".

**HC17. The time course is not a constant, and the measurements are disputed.**
In people the fast store is needed for facts "for as long as a few years"; in animals for weeks, or two days where
the item fits (HC5). The graded loss that defines consolidation "is seen too often to discount" but "not always
observed", and not in one much-used spatial task (SQ, "Animal studies"); the gradient "is not a fixed entity".
Recalling something may re-store it, so activity at recall does not show where a memory lives; and in studies over
time the old memories that remain are the durable ones, compared with a mix (SQ, "Neuroimaging studies").
*For any test built on this field:* a measure taken at recall changes what is measured, and survivors bias a
comparison of old against new.

## 3. His note, point by point

**"Fast store in front, slow store behind."**
*For:* HC1; it is the textbook's own account, with the reason. *Against:* the fast store is not in front in the
sense of a path that everything passes through: both stores are written at the event (HC14), recall uses both
(HC6), and what fits is taken by the slow store at once (HC5). *Not said:* any size relation between the stores.

**"The hippocampus takes the write."**
*For:* it takes the part of the write that can be taken in one exposure, the binding of the event's elements
(HC14, CCN 7.2.1). *Against:* "information is encoded in the neocortex as well as in hippocampus at the time of
learning" (SQ); the content is in the slow store from the first day. *Not said:* that the fast store holds a
complete copy.

**"During sleep it replays some of those traces into cortex and drops the rest."**
*For:* replay in sleep, with causal evidence (HC2); that only some traces are passed on is the reviews' central
claim (HC3, HC9), and the model "predicts that ... only some of the information encoded into the temporal store is
transferred to the long-term store whereas others become erased" (BW). *Against, or narrower:* replay also occurs
awake, with a different effect (HC8); "into cortex" is not a copy (HC4, HC14); and whether the rest is dropped by an
act or merely fades is an open question in the texts (HC12). *Not said:* what fraction is replayed; how long an
unreplayed trace lasts.

**"That is an LSM tree whose compaction is not 'merge the whole level.'"**
The likeness: a store that takes writes cheaply in front of one organised for reading, and a background process
that moves material from the first to the second (`FIELD-DATABASE.md` DB3.1). By the method's test (`METHOD.md`
point 2: state the connection inside the source field, then look for a critical difference), the texts give six
differences, each on a feature the log-structured tree depends on:
1. *The record changes kind.* A merge keeps every live record as it was; the same key returns the same value from
   any level. Here the passed-on form is general and the particulars are not in it (HC4), and it can assert
   particulars that never occurred (HC13). A lookup cannot be answered from "whichever level has it".
2. *Nothing is moved.* Both stores are written at the start; the background process teaches the second store a
   grouping it already holds the parts of (HC14).
3. *The front store is not emptied by the process.* What becomes of its trace is open (HC15). In the database the
   flush exists to empty the memory table.
4. *The trigger is not fullness.* It is idle time (HC8) and a mark of worth that expires (HC9). The texts name no
   threshold of size. Fullness appears only as the reason selection is needed (HC12).
5. *The work per item is not one rewrite.* It is many repetitions, mixed with related old material (HC2), unless the
   item fits, when it is nearly free (HC5). The cost depends on the item's relation to what is stored, not on its
   size.
6. *It cannot run while writes arrive.* The field's process needs the stores not to be taking input (HC8); the
   database's runs beside the writes.
So the texts support "a fast store, a slow store and a background process between them", and they do not support
reading that process as a merge of levels with a different trigger. What they describe is nearer to this: an
offline process in which the record of events trains a general store, on a selection, and in which the two stores
answer different questions afterwards.

**"It replays what was surprising or rewarded."**
*For:* reward, as found (HC3); newness, as found (replay falls with familiarity, MD 2.5); "surprising or novel"
as the authors' hypothesis (KHM); emotion and announced future use, as found in people (SW, BW). *Against:* it is
not surprise as such. A reward that shrinks is a surprise and lowers backward replay; the rule that fits is "what
would change what is done" (HC10, MD 2.4). And worth in people was set by expected future use, not by a past event:
a test or a reward announced afterwards, a plan not yet carried out (HC9). *Not said:* that these signals are the
only ones; the reviews call the selection mechanism uncharacterised.

**"Steal: compact by utility, not by size ratio."**
*For:* the utility of one replay has a definition (HC10) and a textbook procedure orders replay by the size of the
change (HC11). *Against, as limits a taker must meet:* the defined utility cannot be computed as defined, by its
authors' own statement, and needs an approximation; it needs a prediction of future need, learned from experience;
the procedure needs separate items with known dependants and has no known form where one change touches many
general entries (HC11); selection by worth distorts the general store and can run away (HC3). *Not said:* that
utility replaces a bound on size. The texts treat the limit on capacity or on replay time as the reason for
selecting (HC12): the budget stays, utility decides how it is spent.

**"A cold level that never paid for itself should not be rewritten."**
*For:* zero need or zero gain gives zero utility (HC10); replay of what is already learned dies down (MD 2.5);
re-working items that would not change is "pointless" (SB 8.4). *Against:* the textbook's shortcut example (HC11): a
store that only replays what it believes useful never learns that a neglected part has become wrong, and the remedy
is to re-check long-untested items on purpose. The utility paper likewise keeps a floor under every item's gain for
"the possibility of environmental change". So "not rewritten" holds; "never looked at again" is the failure the
textbook warns of. Also, the criterion in the texts looks forward (expected need), with past use as its evidence;
"never paid for itself" looks back. The two differ for an item that has not yet been needed but will be.
*Not said:* anything on the cost of keeping an unreplayed item.

## 4. What the full reading changes in the earlier version

- "'Drops the rest' is not said in the passages read": it is said, as the outcome and as the model's prediction
  (BW), with the mechanism open (HC12).
- HC2's compression factor has two values in the texts (about 20; 7 to 10).
- HC3's standing is wider than "reward as evidence, the rest hypothesis": newness, emotion and announced future use
  are reported as found; and the sharper statement of what is chosen is HC10, which corrects "surprising".
- New, absent from the earlier version: that it is not a transfer (HC14); offline against awake (HC8); the separate,
  expiring mark (HC9); the rule and the procedure with their limits (HC10, HC11); the fixed replay budget and the
  open question of erasure (HC12); false particulars from the general form (HC13); the open fate of the fast trace
  and of its pointers (HC15); the cheap familiarity signal (HC16); the disputes over measurement (HC17).

## 5. What I am not sure of

- Selection in sleep rests on reviews and one paper, not on a teaching text (section 1).
- SB was read in a draft copy of the second edition (a university course's reading copy; the authors' own site
  refused the request as too many); section numbers are the draft's.
- The search summary quoted to me that awake replay counts predict which memories are replayed in sleep; that is
  from a search result, not from a text I read, and is not used above.
- KHM's boxes (the theory's account of the sub-regions, replay in machine learning) are read with the second field;
  anything they add to this file is noted in `REFUTATION-ADD-A.md`.

## 6. Added by the finisher (session 0cdb1b15, Fable, 2026-12-02): how replay selects, from further texts

Every paragraph of this section is the finisher's and carries the mark [finisher]. Nothing above it was changed.
What was tried for each text, and what could not be had, is in `FINISH.md`, part 3.

[finisher] **Texts added, against his scope rule.**

| short name | text | kind | read |
|---|---|---|---|
| RB13 | Rasch and Born 2013, "About sleep's role in memory", Physiological Reviews: its sections I.B.3, II.C, II.F.2, III.A.1 to III.A.5 and III.B.1 (`hippocampus-rasch-born2013-sections`; cut from the open archive's page, pmc.ncbi.nlm.nih.gov/articles/PMC3768102/, 1.87 MB; text 40 KB) | a review of book length, by the authors of the sleep model; not teaching material by itself. Its scope is the whole of sleep and memory, wider than the point | the cut in full. II.F.2, "Selectivity of memory consolidation during sleep", is the section his note turns on. The rest of the review was not read |
| RO23 | Rolls, *Brain Computations and Connectivity*, 2nd edition 2023, sections 9.2.8.4 and 9.2.8.5 (`hippocampus-rolls-textbook-2023-s9-2-8`; cut from the file already on disk, no new download; 22 KB) | textbook, one author's own proposal | in full |

[finisher] **There is still no course or textbook text that teaches how sleep replay selects.** RO23 is a textbook,
and its account of selection is not about sleep. On selection in sleep the field now rests on three reviews by the
model's own school (BW, SW, RB13), one textbook for the computation (SB) and one paper for the rule (MD).

[finisher] **On HC3 and on his sentence "It replays what was surprising or rewarded" (RB13, II.F.2).**
- The reason for selecting at all is the one BW gives: "global and unselective strengthening would inevitably
  produce a system overflow".
- The review sorts the factors by how well they stand. *Found consistently:* "the relevance of an encoded memory
  for an individual's future plans": a reward promised after learning, a test announced after learning, items
  marked to be remembered, an action intended for later; and, of a practised skill, its goal more than its
  movement. Its conclusion is that sleep "specifically strengthen[s] those memories, which are relevant for our
  goals and future behavior". *Found by some and not by others:* emotion ("others failed to reveal such
  effects"), and the strength of the first learning, where the data "are not consistent" (a gain for memories of
  middling strength in one account, for weak ones in some studies, for strong ones in others). *Favouring access:*
  learning that was explicit, and dependence on the hippocampus at learning.
- Surprise is not among the factors the section names. Reward is, in the form of expected later reward. So the
  text supports "rewarded" in a forward-looking sense and does not support "surprising".
- Its own verdict on the mechanism (2013): "the mechanisms underlying this selection process are unclear".

[finisher] **On HC9, the mark (RB13, II.F.2).** One candidate mark is named: the coupling of prefrontal cortex and
hippocampus in one rhythm while the event is taken in. In rats, cell groups that fired under that coupling were
more likely to be reactivated in the next deep sleep. Whether such a mark can also be set after the event, which
is what the experiments on announced relevance require, "remains to be investigated".

[finisher] **Amount of experience does count (RB13, III.A.1).** In rats, cell groups for places "longer or more
frequently explored during waking showed stronger reactivation during succeeding sleep". Replay is strongest in
the first 20 to 40 minutes of sleep or rest and then decays, and waking activity explains 10 to 30 % of the firing
in the sleep after. So frequency is one input to what is replayed, beside worth. HC3's heading ("not frequency or
recency alone") is right with the weight on "alone".

[finisher] **On HC12: a budget, and what becomes of the rest (RB13, III.A.5, II.C, III.A.3).** Cueing one content
during sleep "did not increase the overall number of reactivations, suggesting a capacity-limiting mechanism for
replay activity": a second text for the fixed budget. On removal the review gives three things. An older proposal,
that dreaming sleep unlearns unwanted patterns, has no evidence for it and several findings against it. Its current
form is a general weakening of connections in deep sleep "to prevent saturation" (named in II.C; its own section
is not in the cut). And one finding in rats: as a stretch of track grows familiar, its replay in the other sleep
stage shifts to the phase at which connections weaken, which "suggest[s]" that this stage "may help erasing
episodic memory information once it becomes familiar". So where removal is proposed, it acts on what has become
familiar. For what was never chosen, HC12's open question stands.

[finisher] **A textbook's account of selection, which is not about sleep (RO23, 9.2.8.5).** The author's proposal:
"many of these episodic events are stored 'on the fly' in unstructured form"; "most of the daily episodic events
will have no value association". Later, "when we are not faced with a barrage of incoming information", events are
recalled together with their value. Where an event has no value and is not new, "we are likely to think no more
about" it. Where it has, "we are likely to keep thinking about the whole episode", and that prolonged going-over
is what builds general knowledge, which is "only likely to be formed if [it has] some utility". The same value
signal also acts at the moment of the event, by a chemical signal that eases storage "when rewarding, punishing,
or novel stimuli are encountered". *Standing:* the author calls it "a clear and testable hypothesis"; it rests on
connections traced in the human brain, not on a test of the proposal.
*For his note:* the selecting signal, value and newness, is close to his "surprising or rewarded". *Against it:*
the selecting act is waking recall in quiet time, not replay in sleep; and what is selected is how deeply an
event is gone over, not which trace is copied. *Against HC9, as a second view:* here the value is stored as one
part of the event itself, beside what, where and when (9.2.8.4), and comes back with it at recall; in HC9 the
mark is separate from the trace and fades faster. The texts do not settle between the two.
*For sessions, this needs* (a question, as in the entries above): whether the worth of a stored finding is kept
inside the finding or beside it, and whether going over what was learned happens in idle time at all (ADD-A,
section 2, found that H spends its idle time on loading).

[finisher] **A third text, read after the two above: van der Meer and Bendor 2025, "Awake replay: off the clock but
on the job", Trends in Neurosciences** (`hippocampus-bendor2025-review`; an open copy in an author's university
repository, discovery.ucl.ac.uk/id/eprint/10206993, 890 KB; text 40 KB without its reference list; read in full).
*Kind:* an opinion article by two researchers of replay, mostly on rodents. Not teaching material; its own words
for its main claims are "hypothesize", "speculate" and "propose". It is here because it is the one text found whose
subject is the very point of his note, and it settles the item this file's section 5 left as "from a search result".
- *The problem, stated:* "there is not enough time during sleep to sufficiently replay all our waking experiences.
  Thus, the brain must select what it needs to remember and what it can afford to forget"; and in sleep "all of
  the factors that relate to the salience of the memory are no longer present" to tell the brain which to take.
- *The proposed answer is two steps.* While awake, in pauses, an experience is replayed; each such replay adds to
  a mark on the circuits that hold it ("a latent excitable state"). In sleep the mark sets the priority: "it is
  the cumulative number of awake replay events that correlates with the subsequent sleep replay rate (and
  consolidation priority) of the memory". How the mark produces more sleep replay "is unknown".
- *What raises awake replay:* newness and reward are reported as found; the authors' hypothesis is that the
  common cause is prediction error, "including novelty and unexpected changes to reward, stimulus, and context".
  *Which content* a replay carries they take from MD's rule (gain times need, HC10).
- *Amount counts as well:* with more laps on a track "the rate of sleep replay will increase proportionally".
- *The mark can be set later and from elsewhere:* what makes a memory matter "does not need to occur at the same
  time that the memory is initially encoded", and awake replay of an earlier memory in another place can mark it
  "based on new information". This is a mechanism proposed for HC9's late mark.
- *What becomes of the rest:* experiences "judged to be irrelevant for future behavior are triaged, leading to an
  insufficient number of replays to be consolidated, eventually resulting in their forgetting". No act of
  removal: too few turns, then fading. A hypothesis, like the rest.
- *On HC7:* the article finds "only marginal evidence" that awake replay guides the choice in front of the
  animal, and reads it as learning done ahead, for later.

[finisher] **His sentence "It replays what was surprising or rewarded", after all three texts.** *Rewarded:*
supported, most firmly as expected later reward or use (RB13: "consistently"). *Surprising:* one text now proposes
it as the driver (prediction error raises awake replay, which marks for sleep); it is that text's hypothesis. RB13
does not name it, and MD's finding stands that a surprise which changes no choice is not replayed (HC10). The
readings fit together if surprise is what *triggers* going over an experience and gain times need is what decides
*which part* is gone over; no text states that. *Not in his sentence, and in two texts:* sheer amount of
experience also raises replay. *Selection has two stages* in the newest account: marking while awake, cheaply and
repeatedly, and spending a fixed budget in sleep by the marks.
*For sessions, this needs* (a question, as above): a place where a stored finding collects marks from cheap
events while work goes on (it was touched again, it was confirmed, something new bore on it), and an offline step
whose budget is spent by those marks. A4 applies: such events exist only if a program records them.
