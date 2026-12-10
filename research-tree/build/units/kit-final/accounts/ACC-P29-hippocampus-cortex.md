# Account P29: hippocampus and cortex (step 2 of the kit's final-design round; reader P29, Opus, 2026-12-10)

In the field's own terms only. Nothing is carried over to software or to the kit. Every place is a line range of the
plain copy `text.txt` beside each original under
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\hippocampus-cortex\<key>\`. Every size is from
rats unless "people" is said. Where the field account `FIELD-TREE-hippocampus-cortex.md` already holds a mechanism, the
entry carries its name (HP-A to HP-M) and adds only what that account lacks or has differently. Surgical, histological
and recording-hardware procedure is not written (rule 6); only the analysis rules that decide what counts as an event.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-159 | pmc10710481 (Huelin Gorriz, Takigawa, Bendor 2023) | 673 | 1-673 | 15 (P29-1 to P29-15) |
| X-160 | pmc4721959 (Igloi, Gaggioni, Sterpenich, Schwartz 2015) | 1056 | 1-1056 | 9 (P29-16 to P29-24) |
| X-162 | squire-2015-memory-consolidation (Squire, Genzel, Wixted, Morris 2015) | 1110 | 1-1110 | 19 (P29-25 to P29-43) |

---

# X-159. Huelin Gorriz, Takigawa, Bendor 2023, "The role of experience in prioritizing hippocampal replay" (pmc10710481)

Design used by every entry of this text (lines 46-58, 287-300): male rats, n = 4, 19 sessions. Each day: PRE 1 h sleep
in a rest box; RUN1 first exposure to two novel tracks, track 1 always 16 laps, track 2 1, 2, 3, 4 or 8 laps (one
condition a day, 5 days, pseudo-randomised), the two exposures separated by 10 min rest; POST1 2 h rest/sleep; RUN2
re-exposure, about 15 min per track; POST2 1 h. Reward at each end of the track every lap. Tracks, textures, cues and
room layout changed every day so that each day's tracks were novel. "The majority of sessions had at least 50 place
cells per track" (lines 73-74). Sleep replay analysed over the first 30 min of cumulative sleep (lines 89-91, 432-433).

## P29-1. Two-stage storage under a time-limited bottleneck, which makes prioritisation necessary (X-159 pmc10710481)
- What it is: episodes are first encoded by the hippocampus; during sleep they are consolidated, "information initially
  stored in the hippocampus gradually transformed into a stable, long-term memory" (lines 27-28). Because consolidation
  "is a time-limited process, there is an information bottleneck for memory storage and a need for efficiency"; the
  hypothesis is that the brain prioritises important and novel memories "while delaying or even triaging memories that
  are less important to consolidate, leading to their eventual forgetting" (lines 35-37). As memories are more strongly
  consolidated, the need to continue consolidating them "should decrease, providing more opportunities for the
  consolidation of newer memories" (lines 37-38).
- Law: none stated as a formula. Rule as quoted above (lines 35-38).
- Sizes (people, cited from other studies): the saliency bias in memory needs sleep; "if subjects remained awake
  following training ... for a similar time period, no bias in-memory processing is observed" (lines 39-40); "if sleep
  does not occur within the 24-h period following the behavioral task, any saliency bias in memory is permanently lost,
  even with two nights of recovery sleep following sleep deprivation" (lines 40-42).
- Conditions: salience takes several forms in people: emotional, repetition, reward, perceived future relevance (being
  told after training that a test will follow) (lines 38-39). The window for prioritisation is limited (lines 42-43).
- Cannot do: "how the hippocampus tags salient memories during learning for later prioritization during this sleep
  window for consolidation is unknown" (lines 42-43).
- Depends on: none in this text.
- Place: Introduction, lines 26-43.

## P29-2. Selection: repetition raises the rate of sleep replay of a track (HP-D, the "amount" factor, with sizes) (X-159 pmc10710481)
- What it is: on a novel track, more laps run in one waking bout gives a higher rate of replay of that track in the
  sleep that follows (POST1). "the rate of sleep replay increased with the number of laps run by the animal" (lines
  91-93); on track 2 "replay rates decreased as the number of laps was reduced across protocols" (line 93).
- Law: none as a formula; the rule "higher replay rates with more experience on a novel track (more laps)" (lines
  124-125).
- Sizes: POST1 sleep replay rate, first 30 min of cumulative sleep, mean ± SD: track 1 (16 laps) = 0.0310 ± 0.01
  events/s; track 2 (1-8 laps) = 0.0185 ± 0.0077 events/s; two-sided Wilcoxon signed-rank p = 0.0002, n = 19 (lines
  94-95). The same difference is seen in the proportion of active place cells in replay events (lines 95-96). Rate =
  number of replay events over 30 min of cumulative sleep divided by 30 min (lines 432-433). RUN1 behaviour: the extra
  laps on track 1 raised time immobile (speed < 4 cm/s) and time running (both p = 0.00013, n = 19); running speed did
  not differ (p = 0.94) (lines 54-58).
- Conditions: holds when both tracks are novel (RUN1 to POST1). The 30 min window was chosen because it "represents the
  longest minimum duration that all animals attained in most sessions" (lines 89-91). The result held when POST1 replay
  was decoded with RUN2 place fields (stable after 15 min of running) and with place fields from the final single lap
  of each track (lines 129-133). Rest replay (not sleep) showed the same direction in POST1 but not significantly:
  T1 = 0.0186 ± 0.0074, T2 = 0.0160 ± 0.0081, p = 0.3164, n = 19 (lines 125-128).
- Cannot do: "our data does not address whether repetition of the spatial trajectory, overall time of the behavioral
  episode, and/or time inactive during which awake replay normally occurs are key factors modulating sleep replay, as
  they were largely interdependent in our experimental design" (lines 255-256). Reward came with every lap, so reward
  and replay rate cannot be separated (lines 256-258). Track 1 always had more laps and was always first in the
  re-exposure; a recency effect is possible but earlier data suggest it "is not a significant effect" (lines 133-136).
- Depends on: P29-13 (what counts as a replay event).
- Place: Results, Fig. 3, lines 89-108; Discussion lines 238-240.

## P29-3. Selection: familiarity lowers the rate of sleep replay of a track (HP-D, the "newness" factor, with sizes) (X-159 pmc10710481)
- What it is: in the re-exposure (RUN2) both tracks get about the same time (about 15 min each), but track 1 is more
  familiar (always more laps in RUN1). In the sleep after (POST2), the more familiar track replays less: "the more
  familiar track replayed less during periods of putative sleep" (lines 109-112).
- Law: rule "lower replay rates with greater familiarity (i.e., more prior experience on the same track)" (line 125).
- Sizes: POST2 sleep replay rate, first 30 min of cumulative sleep, mean ± SD: T1 = 0.0265 ± 0.010 events/s,
  T2 = 0.0366 ± 0.011 events/s, two-tailed Wilcoxon p = 0.002, n = 19 (lines 112-113). Rest replay in POST2:
  T1 = 0.0100 ± 0.0056, T2 = 0.0188 ± 0.0072, p = 0.0010, n = 19 (lines 127-128). RUN2 behaviour: no difference in
  time immobile (p = 0.78) or mobile (p = 0.26); speed p = 0.97 (lines 56-58).
- Conditions: the cumulative bias in POST2 was negative (track 2 more) "throughout POST2 (albeit over a shorter sleep
  session)" (lines 122-124). "The effects of prior experience on familiarity may be influenced by the amount of time
  elapsed between RUN1 and RUN2, and whether or how much time the animal slept during this period, however, these were
  not varied parametrically" (lines 240-241).
- Cannot do: as P29-2 (lines 133-136, 240-241).
- Depends on: P29-13.
- Place: Results, Fig. 3C and E, lines 109-128; Discussion lines 239-240.

## P29-4. The bias between memories is held while the overall replay rate decays (HP-C, the time window, with a difference) (X-159 pmc10710481)
- What it is: the cumulative track replay bias (count of track 1 events minus track 2 events in a window) "grew linearly
  in the positive direction" through POST1, so the bias "was present at the start of the sleep session and was
  maintained throughout POST1, beyond the 30 min" (lines 114-117). The sleep replay rate of both tracks "slowly decayed
  (with a similar slope) during POST1" (lines 118-119): "a constant bias in the rate of sleep replay between tracks
  during POST1 can nevertheless still be maintained in spite of an overall decrease in sleep replay rates over time"
  (lines 119-120). In POST2 the decay slopes differed between tracks, "suggesting that decay rates are not always fixed
  and may depend on behavioral parameters in the task (e.g., familiarity)" (lines 120-121).
- Law: bias = number of track 1 replay events minus number of track 2 replay events within a window (lines 114-115);
  found to grow linearly in time in POST1 (line 116).
- Sizes: POST1 lasted 2 h, POST2 1 h (lines 49, 51). The text contrasts reports of replay decaying "within the first
  hour of sleep" with reports of replay lasting "for hours, and even days, after the experience" (lines 117-118); it
  gives no own decay constant.
- Conditions: equal slopes in POST1 (both tracks novel); unequal slopes in POST2 (different familiarity) (lines
  118-121). Dashed parts of the curves have fewer than half the animals contributing (lines 106-107).
- Cannot do: no decay constant or functional form is given.
- Depends on: P29-2, P29-3.
- Place: Results, Fig. 3D-E and Fig. S4, lines 114-124.

## P29-5. Theta sequences scale with repetition but not with familiarity (X-159 pmc10710481)
- What it is: theta sequences are "the ordered firing of place cells occurring every theta cycle, encoding spatial
  trajectories sweeping from behind to in front of the animal's current position" (lines 139-140); impaired theta
  sequences degrade later sleep replay, so they "may be necessary for the initial formation of memory traces" (lines
  140-141). Their sequential structure strengthened as laps increased (lines 146-148). Their number was higher on track 1
  in RUN1 (matching POST1 sleep replay) but did not differ in RUN2 (not matching POST2) (lines 148-151).
- Law: none stated.
- Sizes: RUN1 number of theta sequences, mean ± SD: T1 = 1546 ± 647, T2 = 263 ± 205, p = 0.0001, n = 19 (lines
  148-150); RUN2: T1 = 1751 ± 753, T2 = 1702 ± 850, p = 0.5732, n = 19 (lines 150-151). Detection: theta band 4-12 Hz
  (line 367); cycles 80-200 ms kept, speed filter, cycles within 20 cm of a track end excluded, windows with fewer than
  2 active units excluded; decoded in 10 ms windows; significance above the 95th percentile of three shuffles (lines
  394, 436-455).
- Conditions: "theta sequences occur at a much higher number than awake replay events"; the authors speculate they
  "provide a more realistic mechanism for the synaptic strengthening across cell assemblies, a likely prerequisite for
  subsequent sleep replay", and "once enough theta sequences have occurred for sleep replay to manifest, awake replay
  likely becomes the more important factor in deciding which memories should be prioritized or triaged" (lines
  248-250).
- Cannot do: "these results do not eliminate a possible role for theta sequences in sleep replay, especially when the
  environment was novel" (lines 212-213).
- Depends on: none in this text.
- Place: Results, Fig. 4, lines 137-160; Discussion lines 242, 248-250; Methods lines 436-455.

## P29-6. Awake replay rate rises with novelty (remapping) and does not track repetition (X-159 pmc10710481)
- What it is: local awake replay is replay of the track the animal is on, occurring outside locomotion-driven theta,
  "when the animal is resting, grooming, or consuming reward" (lines 142-143, 405-406). Its rate did not differ between
  tracks in RUN1 (both novel) but was higher on the less familiar track in RUN2 (lines 162-166). "the more the place
  cells remapped (or were not stable) between RUN1 and RUN2 for a given track ... the higher the rate of local awake
  replay" (lines 179-180).
- Law: awake replay rate = number of local replay events on the track divided by total time immobile (speed < 4 cm/s)
  (lines 433-434). Regression of RUN2 awake replay rate on the population vector correlation between RUN1 and RUN2:
  R2 = 0.273, p = 4.49 × 10−4, n = 38 (lines 173-179).
- Sizes: RUN1 awake replay rate: T1 = 0.13 ± 0.042 events/s, T2 = 0.12 ± 0.070 events/s, p = 0.60, n = 19 (lines
  163-164); RUN2: T1 = 0.086 ± 0.033, T2 = 0.13 ± 0.042, p = 0.0038, n = 19 (lines 165-166). A single lap on track 2
  gave a qualitatively much lower rate than the other protocols (line 163).
- Conditions: reward, emotion and novelty "have all been implicated as drivers for an increased rate of awake replay,
  suggesting that awake replay rates increase with the salience of an experience or the need to update the cognitive
  map" (lines 252-253). Remote awake replay of an environment other than the current one is "less frequent" but
  possible (lines 143-144), and can be triggered by external cues, e.g. an observer rat watching a demonstrator run a
  trajectory (lines 259-261).
- Cannot do: rate alone did not explain the combined effect of repetition and familiarity on sleep replay (line 182).
- Depends on: P29-13.
- Place: Results, Fig. 5, lines 162-181.

## P29-7. The cumulative number of awake replay events is the tag that sets sleep replay priority (HP-D, the factor that unites repetition and novelty) (X-159 pmc10710481)
- What it is: the count of awake replay events over a behavioural episode depends on both time on the track (as theta
  sequences do) and on familiarity (as awake replay rate does), and it mirrors sleep replay in both POST1 (T1 > T2) and
  POST2 (T1 < T2) (lines 182-188). "a memory will be prioritized to be replayed during sleep if there has previously been
  more awake replay of this memory, cumulatively over the behavioral episode, with the repetition of an experience and
  the novelty of the context as factors that can generate more awake replay" (lines 246-247). "the prioritization of
  offline sleep replay was more parsimoniously explained across our entire dataset by the cumulative number of awake
  replay events" (lines 213-214).
- Law: the mixed-effect model, quoted: "Sleep replay rate ~ rate of awake replay + number of awake replay + number of
  theta sequence + total time spent on the track + (1/animal)" and "Sleep replay rate ~ rate of awake SWR events +
  number of awake SWR events + number of theta cycles + total time spent on the track + (1/animal)" (lines 462, 465);
  all terms z-scored, a term counts when the 95 % confidence interval of its standardised beta does not overlap zero
  (lines 466-467).
- Sizes: awake replay number, RUN1: T1 = 53.1 ± 35.5, T2 = 9.5 ± 8.5, p = 0.0001; RUN2: T1 = 37.5 ± 17.0, T2 = 56.1 ±
  20.8, p = 0.0013, n = 19 (lines 185-187). Simple regressions on POST sleep replay rate, n = 76: time on track
  R2 = 0.347 ("p = 1.3 × 108" as printed); number of theta sequences R2 = 0.390, p = 1.02 × 10−9; rate of awake replay
  R2 = 0.219, p = 1.2 × 10−5; number of awake replay R2 = 0.554, p = 7.9 × 10−15; number of theta cycles R2 = 0.338,
  p = 2.22 × 10−8; rate of awake SWR events R2 = −0.013, p = 0.806; number of awake SWR events R2 = 0.497,
  p = 7.27 × 10−13 (lines 197-202). Mixed model: only the betas of the rate and cumulative number of awake replay were
  above zero (lines 207-208); with oscillation-only terms, only the cumulative number of awake SWR events (lines
  209-210). For rest replay (not sleep), awake replay rate and number but not theta sequences predicted, and awake
  replay number was the best predictor (lines 210-212).
- Conditions: the three neural correlates are collinear across protocols, which is why the mixed model was used (lines
  202-204). Holds over the whole dataset of both exposures (line 213).
- Cannot do: does not separate repetition, total episode time and time inactive (lines 255-256); does not show how
  awake replay tags a memory: "A fundamental question remains" (line 266).
- Depends on: P29-5, P29-6, P29-13.
- Place: Results, Fig. 6 and Fig. 7, lines 182-223; Discussion lines 243-247; Methods lines 457-467.

## P29-8. The tag holds cell by cell (X-159 pmc10710481)
- What it is: for place cells with fields on both tracks, the difference in the number of awake replay events a cell
  takes part in (track 1 minus track 2) during RUN predicts that cell's difference in sleep replay participation in the
  following POST: "the more times a cell participates in the replay of a given track, the more likely that cell is to
  participate during the sleep replay of that track" (lines 225-229).
- Law: none as a formula; a decoding-independent check classified an SWR event as a track 1 or track 2 reactivation
  "when the proportion of one of the track's selective place cells was 20% greater than the proportion from the other
  track" (lines 230-231).
- Sizes: significant regression in 18 of 19 POST1 sleep sessions and 16 of 19 POST2 sleep sessions (line 228). Firing
  during awake SWR events explained firing during POST SWR events but not during PRE SWR events (lines 233-234).
- Conditions: holds "regardless of their magnitude of firing rate on the track or overall level of participation
  during sleep replay" (lines 234-235); the check used a non-overlapping population (cells with fields on both tracks)
  from the classifying population (track-selective cells) (lines 231-232).
- Cannot do: none stated beyond P29-7.
- Depends on: P29-7.
- Place: Results, Fig. S8 and S9, lines 225-235; Discussion lines 245-246.

## P29-9. Lower salience is made up by longer exposure, because the count is rate times time (X-159 pmc10710481)
- What it is: "even when reward or novelty is lower, longer duration or more repetitive experiences can still lead to
  more sleep replay and stronger memories, because while the overall rate of awake replay can be lower, this is
  compensated by an increased time period during the behavior when awake replay can occur" (lines 253-255).
- Law: none stated as a formula; the count follows from the definition of the rate as events per time immobile (lines
  433-434) and the account of the cumulative number in lines 182-184 ("as a consequence of time spent on the track").
- Sizes: none stated beyond P29-6 and P29-7.
- Conditions: stated as a discussion claim, supported by cited work (refs 21, 56; line 254).
- Cannot do: the same interdependence of repetition, time and inactivity (lines 255-256).
- Depends on: P29-6, P29-7.
- Place: Discussion, lines 251-258.

## P29-10. The mark for keeping can be set after the event (HP-F; the mechanism proposed here) (X-159 pmc10710481)
- What it is: because people's memories can be selectively strengthened in sleep when they are told after training that
  only a subset will be rewarded, "there must be a mechanism by which memories can be tagged post hoc to receive a
  higher priority for consolidation" (lines 261-262). Proposed: "when new information is provided after the behavioral
  task, increasing its future relevance, awake remote replay of the task could theoretically occur, leading to the
  prioritization of this memory during sleep replay" (lines 262-263). Awake replay's ability to reactivate a remote
  environment while the animal is awake and "able to process new cues" is "not previously observed with theta
  sequences" (lines 258-259). Other functions of awake replay (planning, storage) may be "simply a byproduct of what part
  of the cognitive map needs to be tagged" (lines 264-265).
- Law: none stated.
- Sizes: none stated.
- Conditions: proposal ("We would postulate", line 262); not tested in this study.
- Cannot do: "we cannot discount the possibility that awake replay may also serve other functions" (line 264).
- Depends on: P29-6, P29-7.
- Place: Discussion, lines 258-265.

## P29-11. The cortex votes on what the hippocampus replays (HP-G, with the mechanism proposed here) (X-159 pmc10710481)
- What it is: "Which memory replays during sleep at a given moment is likely a stochastic process, however, the
  probability of a salient memory replaying could still be increased by the brain" (lines 266-267). The proposed cause
  is "increased excitability of cortical neurons that represent the behavioral episode" (lines 267-268). Cited evidence:
  "epochs of increased cortical activity (up states) precede epochs of increased hippocampal activity (frames) during
  which replay occurs"; "the content of cortical activity prior to a sharp-wave ripple can be used to predict what the
  hippocampus will replay"; a task-related sound in sleep raises the chance its trajectory replays (lines 268-271). So
  "cortical activity at the start of a cortical upstate influences which memories can replay", and cortical circuits of
  a memory with raised excitability "may in turn have a more influential vote on what the hippocampus replays" (lines
  271-273).
- Law: none stated; replay choice is stated as a stochastic draw with a bias (lines 266-267).
- Sizes: none stated.
- Conditions: the vote happens "specifically during the upstate" (line 272).
- Cannot do: proposal; not tested here.
- Depends on: P29-12 for how the excitability is raised.
- Place: Discussion, lines 266-273.

## P29-12. Awake replay with dopamine potentiates cortical circuits; the potentiation runs down with replay, a self-limiting triage (X-159 pmc10710481)
- What it is: one possibility: "awake replay may occur alongside the reactivation of neuromodulatory pathways (e.g.,
  dopamine), to allow the offline potentiation of co-activated cortical circuits" (lines 274-275); coordinated replay
  between the VTA and hippocampus "has been observed in awake but not sleeping animals" (lines 275-276). The
  potentiation is "likely temporary": since sleep replay rate falls over cumulative sleep, "the potentiating effects of
  awake replay on sleep replay rate should diminish with sufficient sleep such that a memory progressively loses its
  priority for replay" (lines 276-278). "This provides a potential feedback mechanism for the memory triage process where
  the more a memory replays, the more its replay rate is decreased, effectively de-prioritizing a memory that has
  sufficiently replayed" (lines 278-279).
- Law: stated in words: the more a memory replays, the more its replay rate falls (lines 278-279).
- Sizes: none stated beyond the decay in P29-4.
- Conditions: proposal ("One possibility", line 274).
- Cannot do: not tested here.
- Depends on: P29-4, P29-7, P29-11.
- Place: Discussion, lines 274-279.

## P29-13. How a replay event is told from chance: this study's thresholds (HP-B, with this text's sizes) (X-159 pmc10710481)
- What it is: candidate events come from multi-unit bursts and ripple power; each is decoded to a trajectory and kept
  only if its sequence score beats three different shuffles; events are then sorted into sleep, rest and awake local
  replay.
- Law: decoder, equation 1: "P(x∣n)=CP(x)∏i=1Nfi(x)niexp−τ∑i=1Nfi(x)" with C a normalisation constant summed across
  both tracks, fi(x) the rate of the ith place field, n spikes in window τ (lines 389-393). Score: weighted correlation
  between time and decoded position weighted by posterior probability, equations 2-4 (lines 408-416). Significant if
  "greater than the 95th percentile of the distribution for all three shuffles" (line 424): spike-train circular shift,
  place-field shift, circular shift of position (lines 419-423).
- Sizes: MUA binned in 1 ms, Gaussian sigma 5 ms, bursts of maximum 300 ms with z > 3 (lines 400-401); ripple band
  125-300 Hz (line 367), smoothed with a 0.1 s moving average, threshold z = 3 (lines 401-402); speed filter 5 cm/s;
  at least 5 active units; duration 100-750 ms; at least five 20 ms decoding bins; events within 50 ms merged (lines
  402-404). Decoding windows: 250 ms on the track, 20 ms for replay, 10 ms for theta sequences (lines 393-394); 10 cm
  position bins for decoding (line 385). Sessions with decoding error above 15 cm in the re-exposures discarded (line
  396). Events significant for both tracks: mean proportion 0.0431 ± 0.0048 (first exposure) and 0.0571 ± 0.0047
  (re-exposure); assigned to a track if its Bayesian bias score was above 60 %, else discarded (lines 424-428). Events
  split at the MUA minimum in the middle third, each half tested at p < 0.025 (lines 429-431). Sleep (not rest) replay:
  mean speed in a 1 min bin below 4 cm/s and z-scored MUA of the top one-third units above 0 (lines 78-80, 405-407);
  this putative-sleep detection correlated with an LFP theta/delta method at 0.51 ± 0.15 (lines 371-379). Place cell:
  half-width half max above 500 µs, mean rate below 5 Hz, peak above 1 Hz on at least one track, spikes kept between
  4 and 50 cm/s (lines 382-384).
- Conditions: thresholds for velocity and MUA "were visually checked for each data and session and corrected if needed"
  (lines 373-374). The authors judge multi-track events too few "to have any major impacts" (line 428).
- Cannot do: none stated here (the dispute over shuffles is in the field account, HP-B).
- Depends on: none.
- Place: Results lines 72-80; Methods lines 365-434.

## P29-14. Place maps: global remapping between tracks, stability across exposures (X-159 pmc10710481)
- What it is: "place cells globally remapped between tracks, while having similar place fields on the same track
  between RUN1 (first exposure) and RUN2 (re-exposure)" (lines 72-73). Median decoding error fell as laps on a novel
  track rose (lines 129-130). 15 min of running is "a sufficient amount of time for acquiring a stable hippocampal
  representation of the track" (lines 298-299).
- Law: none stated.
- Sizes: 15 min for a stable representation (line 299); most sessions at least 50 place cells per track (lines 73-74).
- Conditions: the tracks were made different enough (textures, distal cues, room panels) to make the hippocampus remap
  (lines 303-310).
- Cannot do: "the place cell representations may partially remap between RUN1 and RUN2" (line 132), checked with other
  place-field sources (P29-2, conditions).
- Depends on: none.
- Place: Results, Fig. 2, lines 72-88, 129-133; Methods lines 298-310.

## P29-15. Neocortex-hippocampus dialogue and manipulations as the basis for the replay-consolidation link (X-159 pmc10710481)
- What it is: the link between replay, consolidation and sleep rests on "(1) a cortico-hippocampal dialog during sleep,
  leading to coordinated replay activity, and (2) a memory enhancement (or disruption) following a positive (or
  negative) manipulation in sleep and/or replay" (lines 31-33). During offline states (quiet rest, non-REM sleep), place
  cells "spontaneously reactivate this sequential pattern, reinstating a neural memory trace of the spatial trajectory"
  (lines 29-31).
- Law: none stated.
- Sizes: none stated (cited refs 6-18).
- Conditions: offline states: quiet restfulness and non-REM sleep (line 30).
- Cannot do: none stated.
- Depends on: none.
- Place: Introduction, lines 27-33.

Lines 480-673 are source data notes, acknowledgements, author contributions, data and code availability and references
(read; no mechanism).

---

# X-160. Igloi, Gaggioni, Sterpenich, Schwartz 2015, "A nap to recap or how reward regulates hippocampal-prefrontal memory networks during daytime sleep in humans" (pmc4721959)

People throughout. Design used by every entry of this text (lines 137-145, 365-381, 427-475): 31 healthy volunteers aged
18-30, Sleep group n = 16, Wake group n = 15 (one excluded later, so 15 and 15 in the analyses, line 474). Eight series
of six pictures in a fixed order; four series high reward (HR, dollar symbol), four low reward (LR, cent symbol); every
participant got the same final payment, 120 Swiss Francs (lines 427-433). Encoding: each series seen once, 2000 ms per
picture (line 436). Learning: two-alternative forced choice with feedback, 3 blocks, each series once per block (lines
439-448). Then a 90 min nap (Sleep) or 90 min quiet waking reading in dim light, 25 lux (Wake), both under
polysomnography (lines 450-453); at least 40 min awake before the test (line 453). Test the same afternoon on direct
pairs and on inference pairs of order 1 and 2 (one or two pictures between), no feedback; a surprise retest three months
later, 25 of 31 returned (lines 456-468). A pair counted as learnt if chosen correctly at least twice of three times;
3.1 ± 2.26 pairs of 40 per participant failed and were removed (lines 472-473). fMRI throughout (lines 605-621).

## P29-16. Selection by reward in people, which shows only in the long term (HP-D, the reward factor, with sizes) (X-160 pmc4721959)
- What it is: "post-learning sleep favors the selectivity of long-term consolidation: when tested three months after
  initial encoding, the most important (i.e., rewarded, strongly encoded) memories are better retained, and also
  remembered with higher subjective confidence" (lines 86-88); "highly rewarded pictures were better remembered at both
  time points (at the expense of lowly rewarded ones), but only for participants who had slept" (lines 105-106).
- Law: none stated as a formula.
- Sizes: test (same afternoon): HR better than LR, F(1,84) = 15.88, p < 0.001; closer relational distance better,
  F(2,84) = 4.16, p = 0.018; Sleep better than Wake, F(1,84) = 4.52, p = 0.036; within HR, Sleep > Wake F(1,84) = 5.07,
  p = 0.027; within LR, F(1,84) = 1.52, p = 0.22; Group x Reward interaction not significant, F(1,84) = 0.23, p = 0.63
  (lines 184-186). Retest at three months: no main effect of Group, Reward or Relational Distance (all p > 0.05); Group
  x Reward interaction F(1,66) = 4.21, p = 0.044; Sleep group HR > LR T(32) = 2.91, p = 0.006; Wake group T(38) = -0.25,
  p = 0.80 (lines 226-228). Reaction times: HR faster than LR, means F(1,84) = 4.8263, p = 0.031, medians F(1,84) =
  6.8350, p = 0.011 (lines 512-514); test-phase means about 940-1434 ms (Table 1, lines 297-346).
- Conditions: the interaction is "only significant at retest" (author response, line 945; Discussion line 351:
  "although this interaction effect was not present at short-term"). Both groups at the same learning level for HR and
  LR by block 3 (line 176; Table 3 lines 477-501: pairs correct 3 of 3 times, HR 15.60 ± 0.48 and LR 12.93 ± 0.55 of 20).
  Vigilance (PVT) did not differ between groups at any time point (lines 586-588; Table 2 lines 383-424). No participant
  of the Wake group fell asleep (line 603).
- Cannot do: the reviewers state that "All results presented in this paper would be similarly predicted if one assumes
  that strength of memory is determined directly during encoding" (lines 907-908); see P29-22. The authors note the
  Abstract was changed because the test-day interaction was not significant (lines 943-948).
- Depends on: P29-19 (equal learning baseline).
- Place: Abstract lines 86-91; Results lines 181-190, 226-228; Methods lines 427-514; author response lines 943-948.

## P29-17. Slow sleep spindles track the selective gain for rewarded memories (X-160 pmc4721959)
- What it is: in the Sleep group, the number of slow spindles (11-13 Hz) correlated with the memory improvement from
  learning to test for HR trials and not for LR trials (lines 186-188). "slow sleep spindles were critically involved in
  the consolidation of series with high reward outcome" (line 282). Sleep spindles "may induce long-term synaptic
  plastic changes ... thus consolidating newly learned information into a more stable form of long-term memory" (lines
  283-284). Slow spindles are dominant over the prefrontal lobe and are related to "a cross-linking of transferred
  information within prefrontal circuitry"; VTA activity is raised during slow spindles in people (lines 284-286).
- Law: none stated as a formula. Classification rule: "Slow sleep spindles were defined as spindles with predominant
  frequency between 11 and 13 Hz and fast spindles between 13.1 and 15 Hz" (lines 599-600).
- Sizes: HR R = 0.69, p < 0.001; LR R = -0.27, p > 0.05; difference between the two correlations Fisher's z = 2.15,
  two-tailed p = 0.01 (lines 187-188). With slow spindle density (number per second of sleep) R = 0.586, p = 0.028
  (lines 189-190). No correlation between HR improvement and sleep duration (lines 188-189). Measured slow spindles mean
  12.55 Hz (SEM 0.08), fast spindles mean 14.33 Hz (SEM 0.06) (lines 602-603). Fast spindles mainly parietal, slow
  spindles prefrontal; the distribution of fast and slow is "reported to be bimodal" (lines 600-602). Sleep scored in
  20 s epochs by two independent scorers; 14 naps scored; EEG at 250 Hz (lines 592-597); one participant's sleep data were lost to a computer failure (line 454); the text gives 14 naps scored (line 596) and does not reconcile this with 16 in the Sleep group.
- Conditions: holds for the 90 min daytime nap, participants woken only from stages 1, 2 or REM (lines 452-453).
- Cannot do: "we did not acquire fMRI data during sleep in our study" (lines 1023-1024), so the spindle link is by
  correlation with later measures.
- Depends on: P29-16.
- Place: Results lines 186-190; Discussion lines 282-289; Methods lines 590-603; author response lines 963-968.

## P29-18. Sleep integrates separate items into associations through the hippocampus (X-160 pmc4721959)
- What it is: sleep "does not only strengthen memory for recently (and possibly more strongly) encoded items ... but also
  boosts the integration of associative memories, via a hippocampus-dependent mechanism" (lines 291-292). Inference
  trials (non-consecutive pairs) test "the strength of the integration of non-consecutive images in a sequence" (lines
  182-183). Because reaction times for inference trials did not differ from direct trials, consolidation "involved the
  integration of discrete events (i.e., generalization of memories) rather than sequential inferential reasoning" (lines
  292-294). This "could promote the conversion of implicit forms of memory into more explicit and conscious memories ...
  and also facilitate the access to remote associations" (lines 294-295).
- Law: none stated. The contrast used: inference 2 > inference 1, because inference 2 trials have "higher integrative
  demands" with "a very similar learning status" (lines 956-960).
- Sizes: the number of slow spindles correlated with right hippocampus activation for HR inference 2 versus HR inference
  1, z-score = 3.75 at (27x, -16y, -11z), p < 0.05 SVC, and not for LR (lines 223-224). Test session, Sleep versus
  Wake for HR versus LR: right hippocampus z = 4.04 at (30x, -10y, -23z), p < 0.05 SVC (lines 219-220). Retest: left
  hippocampus HR versus LR during inference 2 in Sleep versus Wake, z = 3.78 at (-36x, -28y, -8z), p < 0.05 SVC; no group
  difference for direct and inference 1 trials (lines 229-230). Each series gives 5 direct pairs, 4 inference-1 pairs,
  3 inference-2 pairs (lines 459-460). No main effect of relational distance on reaction time (lines 512-513).
- Conditions: participants were told in advance that an inference task would come and asked "to memorize series as
  wholes rather than as isolated pair-wise associations" (lines 433-434).
- Cannot do: the authors had no a priori hypothesis on which side of the hippocampus is active; subthreshold peaks
  (p < 0.05) appear on the other side for all contrasts (lines 1034-1036).
- Depends on: P29-17.
- Place: Results lines 217-230; Discussion lines 291-295; Table 1 lines 297-346; author response lines 956-961.

## P29-19. At encoding, the dopaminergic midbrain carries the reward gain in learning (X-160 pmc4721959)
- What it is: "Reward-related performance improvement during the learning phase (HR vs. LR) was paralleled by an
  increase in midbrain activity, in a region compatible with the ventral tegmental area (VTA)" (lines 177-178). The
  learning-phase analysis entered the HR minus LR performance difference as a covariate to find regions "selectively
  contributing to reward-related performance improvement" (lines 627-629).
- Law: none stated as a formula.
- Sizes: learning: HR > LR F(1,28) = 35.86, p < 0.001; learning across blocks F(2,56) = 20.68, p < 0.001; Reward x
  Block F(2,56) = 4.72, p = 0.012; no group difference F(1,28) = 2.59, p > 0.05; HR and LR at similar levels by block 3
  (post-hoc p > 0.05) (lines 174-177). VTA z-score = 3.71 at (-3x, -13y, -20z), p < 0.05 SVC (lines 178-179, 629).
  Table 3: per participant, pairs correct 3 of 3: HR 15.60 ± 0.48, LR 12.93 ± 0.55; 2 of 3: HR 3.37 ± 0.39, LR 5.00 ±
  0.45; 1 of 3: HR 0.83 ± 0.17, LR 1.57 ± 0.29; 0 of 3: HR 0.20 ± 0.09, LR 0.50 ± 0.14 (of 20 direct pairs each, lines
  484-501).
- Conditions: performance above chance (50 %) in all three blocks (line 177).
- Cannot do: the reviewers say the equal level in block 3 "seems to come from performance reaching ceiling and does not
  exclude stronger encoding for HR trials" (lines 907-908).
- Depends on: none.
- Place: Results lines 173-179; Fig. 2 supplement 1 lines 202-206; Methods lines 623-630; Table 3 lines 477-501.

## P29-20. Long after sleep, rewarded memories are recalled through stronger hippocampus-striatum and hippocampus-prefrontal coupling (HP-H, the slow store, with this text's sizes) (X-160 pmc4721959)
- What it is: at the three-month retest, coupling of the right hippocampus with the caudate nucleus and with the medial
  prefrontal cortex during HR versus LR hits was higher in the Sleep group than in the Wake group (lines 231-234). The
  strength of caudate-hippocampus coupling correlated with the number of slow spindles in the nap; hippocampus-mPFC
  coupling did not (lines 234-236). Conclusion: "slow spindles may primarily favor the long-term consolidation of
  rewarded stimuli across striatal and hippocampal networks" (lines 287-288). The findings "fit the general theoretical
  framework according to which memories are stored in the medial prefrontal cortex ... but may recruit the hippocampus
  for recall"; for rewarded memories "the striatum may have an important contribution" (lines 1027-1029).
- Law: psychophysiological interaction model with three regressors: the psychological factor (HR vs. LR hits), the
  right hippocampus activity, and their interaction (lines 636-640).
- Sizes: caudate z = 3.41 at (15x, 20y, 7z), p < 0.05 SVC; mPFC z = 2.99 at (15x, 59y, -5z), p < 0.05 SVC (lines
  232-233). Caudate coupling against slow spindles: R = 0.591, p = 0.028 (line 235); Spearman, n = 12 (line 977); beta
  values taken in a 10 mm diameter sphere (lines 644, 976). Post-hoc: the hippocampal interaction was due to HR > LR in
  the Sleep group only, p = 0.03 (lines 230-231). Across all four interactions HR > LR held in the Sleep group, while
  the reverse (LR > HR) in the Wake group was significant only at test (lines 987-989).
- Conditions: measured at retest only; the mPFC role is a speculation: "We may speculate that enhanced hippocampal
  recruitment for HR trials at retest could possibly foster recall processes subserved by the mPFC" (lines 288-289).
- Cannot do: the reviewers note the first claim of spindles favouring hippocampus-PFC interplay "was not directly backed
  up" (lines 970-973); the authors withdrew it to the caudate link. No effects were found in nucleus accumbens,
  orbitofrontal cortex or amygdala, which the reviewers asked about (lines 911-913); the response does not give an
  account of their absence (lines 1017-1036).
- Depends on: P29-17.
- Place: Results lines 231-236; Discussion lines 286-289; Methods lines 632-645; author response lines 970-981,
  1027-1030.

## P29-21. Sleep raises confidence only for correct recall of rewarded items (X-160 pmc4721959)
- What it is: "sleep after learning reinforces the subjective feeling of recollection for correct recall" (line 350).
  The effect is not a general rise in confidence: confidence for incorrect responses did not differ between groups
  (lines 257-259). Medium to high confidence at retest goes with parahippocampal (contextual information about a memory)
  and striatal (putamen; "an internal error signal about probable outcome in the absence of feedback") activation (lines
  352-355).
- Law: none stated.
- Sizes: test: 'certain' on hits, Group F(1,78) = 4.90, p = 0.029; Reward F(1,78) = 59.06, p < 0.001; Sleep > Wake
  within HR hits F(1,78) = 6.63, p = 0.01, not LR F(1,78) = 0.73, p = 0.39 (lines 256-257). Incorrect responses: HR U =
  72.50, p = 0.35; LR U = 84, p = 0.51 (lines 258-259). Retest: Reward F(1,66) = 18.92, p < 0.001; HR vs. LR within the
  Sleep group p = 0.003, Wake p = 0.38 (lines 259-260). Retest imaging, some confidence versus guess, HR inference 2,
  Sleep > Wake: parahippocampus z = 3.49 at (27x, -25y, 26z); putamen z = 3.46 at (-18x, -1y, 7z), both p < 0.05 SVC
  (lines 262-264).
- Conditions: at retest "there were very few certain responses", so 'certain', 'by elimination' and 'not sure' were
  pooled against 'guess' (lines 261-262). Two participants did not understand the confidence question and were excluded
  from it (lines 464-465).
- Cannot do: none stated.
- Depends on: P29-16.
- Place: Results lines 254-264; Discussion lines 350-355.

## P29-22. Reward as a relevance tag, in two steps: sealed at encoding, used in sleep (X-160 pmc4721959)
- What it is: "rewards may act as a 'relevance tag' that would prioritize the neural reprocessing of associative
  memories during sleep via a 2-step process: (i) during encoding, potential rewards activate dopaminergic midbrain
  regions, which would seal a 'relevance tag' to recently learned and rewarded information; (ii) during sleep (in
  particular sleep oscillations), the activation of a striatal-hippocampal network would favor the reprocessing of recent
  memories with a high relevance" (lines 357-359). In the response: step (2) "would plausibly implicate the activation
  of a VTA-striatum-hippocampal network ... and be coordinated by oscillatory activity during sleep, in particular sleep
  spindles ..., during which the human VTA has been found to be activated" (lines 1020-1023).
- Law: none stated beyond the two steps.
- Sizes: none beyond P29-17, P29-19, P29-20.
- Conditions: step 1 "is substantiated by our data showing that VTA activity at encoding mediates the acquisition of
  highly rewarded material" (lines 1019-1020); step 2 rests on correlations, no imaging during sleep (lines 1023-1025).
  A cited study gave the future-relevance instruction after encoding and found the same selective benefit "for
  information with a similar level of initial encoding" (lines 1003-1005).
- Cannot do: "a descriptive model" (line 1017), not a tested one.
- Depends on: P29-17, P29-19, P29-20.
- Place: Discussion lines 357-361; author response lines 1017-1032.

## P29-23. Encoding strength against reward value as the cause of the selection, and how the text separates them (X-160 pmc4721959)
- What it is: the reviewers' counter-account: "memory consolidation can also be adaptive if important information is
  encoded more strongly, and consolidation simply affects everything according to its encoding strength" (lines
  906-907). The authors' answer: only well-encoded pairs (correct at least 2 of 3 times) were kept; a new analysis split
  items by encoding strength (2 or 3 correct) and found no effect and no interaction, "thus suggesting that associated
  reward value rather than stronger encoding promotes sleep-related memory consolidation in our study" (lines 997-1002).
  A cited study found "sleep favors the consolidation of less well encoded material (more than thoroughly encoded
  material)" (lines 1002-1003). The authors still "acknowledge ... that encoding strength may also have an influence"
  (lines 1007-1009).
- Law: none stated.
- Sizes: encoding strength at test F(1,74) = 0.0002, p > 0.05; all interactions with it p > 0.05 (lines 1000-1001).
- Conditions: a second counter-point: all participants got the same total payment, which could have levelled reward
  before sleep (lines 886-889); the authors answer that participants could not tell during learning what they would
  receive and believed at debriefing they got the most because they performed well (lines 934-941).
- Cannot do: the split by encoding strength covers only 2 against 3 correct of 3; pairs below 2 were removed (lines
  472-473, 997-1000).
- Depends on: P29-16, P29-19.
- Place: decision letter lines 886-889, 906-909; author response lines 929-941, 992-1009.

## P29-24. Traces are reinforced by reactivation and trimmed by downscaling, both by tagging, both at spindles and slow waves (cited, X-160 pmc4721959)
- What it is: "In animals and humans memory traces are reinforced through neural reactivation and trimmed through
  synaptic downscaling. Critically, both neural replay and synaptic downscaling entail the tagging of neural elements
  coding for specific memories and coincide with the occurrence of specific oscillatory elements in sleep such as sleep
  spindles, and slow wave activity" (lines 119-122). Animal studies show coordinated replay in memory and reward
  structures during slow-wave sleep; CA1 and CA3 firing encodes high or low reward outcome of items (lines 124-127). Open
  question stated: whether replay of rewarded memories "primarily involves the transfer of hippocampal memories to
  cortical sites ... or the strengthening of memory-reward associations, implicating hippocampal-striatal interactions"
  (lines 128-130).
- Law: none stated.
- Sizes: none stated.
- Conditions: stated from cited literature, not tested here.
- Cannot do: none stated.
- Depends on: none.
- Place: Introduction lines 119-133.

Lines 647-850 are acknowledgements, funding, contributions, ethics, supplementary file names and references; lines
852-1036 are the decision letter and author response (read; their content is in P29-16, P29-18, P29-20, P29-22,
P29-23); lines 1038-1056 associated data (no mechanism).

---

# X-162. Squire, Genzel, Wixted, Morris 2015, "Memory consolidation", Cold Spring Harb Perspect Biol 7:a021766 (squire-2015-memory-consolidation)

A review. The field account names a round-2 source "SQ" and cites from it a compression of 7-10 times and the schema
sizes of HC5; the round-2 copy was not opened here, so each entry below is written whole from this plain copy and names
the field account's mechanism where it is the same. Most sizes are cited by the review from other studies; the study is
named where the text names it.

## P29-25. Systems consolidation: the standard model (HP-H, as this text states it) (X-162 squire-2015)
- What it is: "Conscious memory for a new experience is initially dependent on information stored in both the
  hippocampus and neocortex. Systems consolidation is the process by which the hippocampus guides the reorganization of
  the information stored in the neocortex such that it eventually becomes independent of the hippocampus" (lines
  66-67). "The idea is not that memory is literally transferred from the hippocampus to the neocortex, for information
  is encoded in the neocortex as well as in hippocampus at the time of learning. The idea is that gradual changes in the
  neocortex, beginning at the time of learning, establish stable long-term memory by increasing the complexity,
  distribution, and connectivity among multiple cortical regions" (lines 90-92). "Direct transfer of information from
  the hippocampus to the cortex is not thought to occur in consolidation" (line 408). Fig. 3A: information is stored at
  once in the hippocampus and in multiple cortical modules; after learning "the hippocampal formation guides a process
  by which cortical modules are gradually bound together over time" (lines 357-359).
- Law: none as a formula. Two usages kept apart: synaptic/cellular consolidation (e.g. protein synthesis) "stabilize[s]
  synaptic plasticity within hours after learning"; systems consolidation is "gradual reorganization of the brain systems
  that support memory, a process that occurs within long-term memory itself" (lines 85-87).
- Sizes: the standard model's process is "slow, occurring across weeks, months, or even longer" (lines 358-359). First
  proposed in 1900 for retroactive interference (lines 77-78); quantitative studies of retrograde amnesia began "only in
  the 1970s" (line 508).
- Conditions: long-term memory is dynamic: "reconstructive and vulnerable to error"; "under some conditions, long-term
  memory can transiently return to a labile state (and then gradually stabilize), a phenomenon termed reconsolidation";
  the rate depends on prior knowledge (lines 93-95). Consolidation "occurs for both facts and events and for both spatial
  and nonspatial information, although it appears to be masked in tasks that depend prominently on spatial navigation"
  (lines 512-513).
- Cannot do: "empirical inconsistencies and theoretical disagreements remain" (line 69).
- Depends on: P29-26, P29-33.
- Place: Abstract lines 66-72; introduction lines 77-103; Fig. 3 lines 357-361; Conclusions lines 506-514.

## P29-26. Two stores, opposite settings: a fast hippocampus trains a slow neocortex by interleaving (HC1 and HC2, as this text states the model) (X-162 squire-2015)
- What it is: in the neurocomputational models (McClelland and others 1995), "elements of information are first stored
  in a fast-learning hippocampal system. This information directs the training of a 'slow learning' neocortex ...
  Training of the neocortex by the hippocampus (termed 'interleaved' training) allows new information to be assimilated
  into neocortical networks with a minimum of interference" (lines 97-100). In simulations, "rapid learning of new
  information, which was inconsistent with prior knowledge, was shown to cause interference and disrupt previously
  established representations ('catastrophic interference'). The gradual incorporation of information into the neocortex
  during consolidation avoids this problem" (lines 100-102).
- Law: the 2013 revision: "neocortical learning is characterized, not so much as fast or slow, but as dependent on
  prior knowledge. If the information to be learned is consistent with prior knowledge, neocortical learning can be more
  rapid" (lines 102-103). Past experience "may make the extraction of statistical regularities easier and faster" (lines
  350-351).
- Sizes: none stated.
- Conditions: catastrophic interference arises for information "inconsistent with prior knowledge" learned rapidly
  (lines 100-101).
- Cannot do: none stated here.
- Depends on: none.
- Place: introduction lines 97-103; lines 346-351.

## P29-27. The temporal gradient of retrograde amnesia in people, and its length (HC17, time course not constant, with this text's sizes) (X-162 squire-2015)
- What it is: "recent memories are more vulnerable to injury or disease than remote memories" (lines 79-80). Damage
  limited to the hippocampus gives a graded loss over a few years before the damage; damage over larger medial temporal
  (and lateral temporal) regions gives loss over decades; yet even then some remote memory is spared, so "information
  initially requires the integrity of medial temporal lobe structures, but is reorganized as time passes so as to depend
  much less (or not at all) on these same structures" (lines 110-123).
- Law: none as a formula.
- Sizes: patients after electroconvulsive therapy: temporally limited retrograde amnesia "extending back 1-3 years"
  for television programmes broadcast a single season (lines 110-112). Six patients with bilateral damage limited to the
  hippocampus, a test of 250 news events covering 50 years: "graded memory loss extending just a few years into the
  premorbid period" (lines 113-114). Imaging of recall of news events 1-30 years old gave similar results (lines
  114-115). "the human hippocampus can be needed to support memory for factual information (semantic memory) for as long
  as a few years after learning, but is not needed after that time" (lines 115-117). Larger medial temporal lesions:
  "severe retrograde memory loss covering decades" (lines 119-120).
- Conditions: needs patients "with well-characterized lesions who developed a memory impairment at a known time" (lines
  112-113). Sparing despite medial temporal lesions: recognition of famous faces (H.M.), spatial knowledge of the
  childhood environment (E.P.) (lines 120-121).
- Cannot do: none stated beyond P29-28.
- Depends on: P29-25.
- Place: section "Studies of retrograde amnesia in memory-impaired patients", lines 108-123.

## P29-28. Remote episodic memory after hippocampal damage: the standard model against multiple-trace theory (X-162 squire-2015)
- What it is: multiple-trace theory, later the transformation hypothesis, "holds that memories retaining contextual
  details (such as episodic memories) remain dependent on the hippocampus so long as they persist"; consolidation into
  the neocortex involves "a loss of time and place, contextual information, and a transition to more gist-based,
  fact-like semantic memory" (lines 147-150). Its prediction: hippocampal damage should give "fact-based narratives that
  reflect semantic knowledge and lack episodic (time and place) information" (lines 150-152). The test by
  remember-know: patients with restricted lesions "produced as many details as controls and also rated most of their
  memories as 'remember'" (lines 161-163). Patients who cannot remember any past event (K.C., S.S., G.T.) have
  "significant damage outside the medial temporal lobe" (lines 167-169). Conclusion: "autobiographical memories
  consolidate and ultimately depend on a distributed network of cortical regions" (lines 176-177).
- Law: none as a formula; the remember-know procedure separates "remembering (becoming aware of one's own past)" from
  "knowing" (lines 154-159).
- Sizes: "remember" ratings 87.1 % for patients against 80.3 % for controls (three patients with hippocampal lesions
  and two with large medial temporal lesions) (lines 161-163). Remote childhood portion of the autobiographical memory
  interview: three questions, maximum score 9 (lines 129, 137); patients with damage limited to the medial temporal lobe
  can recall remote events, "this capacity is diminished when the damage extends into the neocortex" (lines 138-139).
  Recall of recent episodes was impaired (line 130).
- Conditions: findings are "mixed"; one study's four patients all had posterior temporal cortex damage and "the best
  predictor of retrograde memory performance was the volume of the posterior temporal cortex and the cingulate cortex";
  another of eight patients had MRI for only four, two with lateral temporal damage (lines 140-145). Narratives are hard
  to corroborate and scoring hard to duplicate across laboratories (lines 125-127).
- Cannot do: a condition as severe as K.C.'s "has not, to our knowledge, been described for patients with restricted
  hippocampal lesions" (lines 175-176) - the claim rests on absence of such cases.
- Depends on: P29-27.
- Place: lines 125-177, Fig. 1 lines 133-139.

## P29-29. Imaging the shift over time from hippocampus to neocortex, and the limits of imaging (X-162 squire-2015)
- What it is: in prospective designs, hippocampal activity falls and neocortical activity rises with time after
  learning; hippocampus-cortex connectivity falls while connectivity within cortex rises (lines 206-211, 219-224).
- Law: none as a formula. Method limits stated: imaging "does not indicate whether a structure is necessary for
  retrieval"; a gradient "might also reflect differences in the extent to which memories of different ages are relearned
  and reencoded as they are recollected" (lines 181-185); "it is often difficult to know whether measured activity
  reflects reencoding or retrieval" (lines 202-203).
- Sizes: Takashima 2009: face-location sets studied 24 h and 15 min before the test; hippocampus down, neocortex up,
  hippocampus-cortex connectivity down, within-cortex connectivity up; "This temporal gradient is shorter than what is
  typically observed in lesion studies" (lines 208-211). Furman 2012: film clips over months; hippocampal activity fell
  for recognition but stayed stable for recall; cortex fell as well (lines 214-216). Yamashita 2009: fractal pairs
  studied 8 weeks before and just before the test, accuracy equated by more study time for the old set; right hippocampus
  more active for new, left temporal neocortex for old, "across a period of 50 days" (lines 219-224). Rekkas and
  Constable 2005: hippocampal activity higher for remote than recent ("a result not anticipated by any account", lines
  200-202).
- Conditions: prescan interviews make all memories effectively recent and work against finding a gradient (lines
  195-197); in prospective studies, surviving remote memories are the durable ones (lines 218-219), addressed by
  equating accuracy (lines 221-222). Null results "may reflect a failure to detect a true difference" (lines 189-190).
- Cannot do: "More work is needed to settle this issue" (line 190).
- Depends on: P29-25.
- Place: section "Neuroimaging studies of normal memory", lines 179-224.

## P29-30. Replay and reactivation in people and in quiet waking, within hours and over weeks (HP-A and HP-M, with this text's cases) (X-162 squire-2015)
- What it is: "neural replay ... refers to the spontaneous recurrence of hippocampal activity that occurred originally
  during learning" (lines 227-228). In people: hippocampal areas active in virtual route learning were active again in
  slow-wave sleep, and the degree correlated with next-day performance; odour cues during slow-wave sleep but not REM
  sleep raised hippocampal activity and reduced forgetting (lines 229-232). Replay-like activity also occurs in quiet
  waking, "suggesting that consolidation-related processes may proceed whenever the hippocampus is not otherwise engaged
  in encoding activity" (lines 235-236). Over longer intervals: in trace eyeblink conditioning in rats, association-
  selective activity in the medial prefrontal cortex "developed over a period of several weeks and in the absence of
  continued training" (lines 245-246). "The extended hippocampal-cortical communication resulting from replay is thought
  to lead gradually to a memory that is represented in the neocortex and independent of the hippocampus" (lines
  247-248).
- Law: none stated.
- Sizes: reactivation in the human studies "occurred within hours of the learning episode" (lines 232-233). Staresina
  2013: object-scene pairs, a 2-min delay, then cued recall; recall of each event predicted by the similarity of
  entorhinal patterns between encoding and delay (lines 240-241). Tambini 2010: hippocampus-lateral occipital
  connectivity rose in post-learning rest and predicted later memory (lines 236-238). Several weeks for prefrontal
  development (line 246).
- Conditions: the waking studies involve activity "rather soon after learning", so "it will be useful to evaluate the
  possible role of rehearsal, either intentional or spontaneous" (lines 241-242).
- Cannot do: rehearsal is not excluded (line 242).
- Depends on: P29-25.
- Place: lines 226-248.

## P29-31. Animal temporal gradients: where they are found, where they fail, and the gold standard (X-162 squire-2015)
- What it is: after a lesion, a group with a long interval between training and surgery performs "paradoxically better
  than a group with a shorter training-surgery interval"; "the finding that remote memory can be better than recent
  memory after a lesion is usually considered to be the gold standard for showing memory consolidation" (lines 282-284).
- Law: the rule just quoted (lines 283-284).
- Sizes: monkeys, object discriminations learned at five intervals before hippocampal formation lesions: problems
  learned 12 weeks before remembered better than those just before (lines 259-261, Fig. 2A line 270). Context fear in
  rats: lesion 28 days after conditioning, fear kept; 1 day, lost (lines 262-263). Within subjects: freezing in a context
  conditioned 50 days before the lesion, not in one conditioned just before (lines 263-264). Social transmission of food
  preference: "similar but shorter" gradient (lines 261-262). Water maze reminder (Atlantis platform): platform available
  after 60 sec; a second probe 1 h later better, but only in partially lesioned rats trained shortly before the lesion,
  not in remote groups (lines 293-297).
- Conditions: the gradient is not always found: one group "repeatedly failed" in context fear; another found none
  "despite systematic manipulation of ... lesion method, lesion size, single trial training, and massed and spaced
  multitrial training" (lines 286-288); none in the water maze, the dry-land "oasis" maze, after extended pre-lesion
  training, or in an annulus with reduced navigation (lines 290-302). In the same rats a gradient appeared for context
  fear but not for spatial memory (lines 303-304). Possible cause: spatial navigation needs the hippocampal formation for
  expression, so memory consolidated in cortex may not be shown, "possibly including some long-term storage of spatial
  information in the hippocampus" (lines 299-303). In the water maze "a temporal gradient can appear ... once access to
  memory is improved but in the direction opposite to that predicted by standard consolidation theory" (lines 296-297).
- Cannot do: "it is unclear why it is not always observed with either permanent lesions or temporary inactivation"
  (line 322); "there is presently uncertainty about both the time course of the gradients and the factors that mediate
  them" (lines 399-400).
- Depends on: P29-25.
- Place: section "Are temporal gradients of retrograde amnesia reliably observed in animals?", lines 257-322; Fig. 2
  lines 266-280.

## P29-32. Turning the hippocampus off only during the consolidation period (X-162 squire-2015)
- What it is: since "the hippocampus has to be active at the time of retrieval for the expression of both recent and
  remote memory in rodents", the test is to inactivate it reversibly during the putative consolidation period while
  leaving learning and recall normal (lines 307-309). Result in one study: "'turning off' the hippocampus for 7 days
  after learning, despite normal function during encoding and retrieval, does cause retrograde amnesia" (lines 311-312).
  Cutting the temporoammonic path from entorhinal cortex to CA1 after learning gave poor memory later, "interpreted as
  interrupting hippocampal-neocortical dialogue. That is, after learning, ongoing cortical input conveyed by the
  temporoammonic path is required to consolidate long-term spatial memory" (lines 316-318).
- Law: none as a formula.
- Sizes: Riedel 1999: blockade of GluR1-5 receptors in the dorsal hippocampus for 7 days, beginning 1 or 5 days after
  learning; retention tested 16 days after training; a deficit with either start (lines 309-311). Broadbent 2010:
  continuous post-training infusions for 7 days did not replicate (lines 315-316). Remondes and Schuman 2004: memory
  tested 28 days later was poor (lines 316-317).
- Conditions: the Riedel study "lacked a long-delay condition before the onset of hippocampal inhibition" (line 312).
- Cannot do: "it is unclear whether the pharmacological intervention affects only the dialogue between the hippocampus
  and neocortex ... or might also affect memory traces within the hippocampus itself" (lines 313-315); follow-up is
  needed on cortical structures (retrosplenial, anterior cingulate, medial prefrontal) (lines 318-319).
- Depends on: P29-25.
- Place: lines 307-322.

## P29-33. Fit sets the slow store's speed: schemas (HC5, with what this text adds) (X-162 squire-2015)
- What it is: "Rapid assimilation of information into a schema should speed up the time course of systems
  consolidation" (line 333). Rats first learned multiple flavour-place paired associates in an event arena (a schema of
  what food is where); after a schema was acquired, new pairs became independent of the hippocampus within about two
  days (lines 333-340). Fig. 3B: where cortical modules are already connected at the start of learning, binding "may
  involve the assimilation of new information into an existing 'schema' rather than the slower process of creating
  intercortical connectivity" (lines 359-361). "the rate of this process depends on the extent to which new information
  can be related to preexisting knowledge, such as networks of connected neurons called 'schemas'" (lines 511-512).
- Law: none as a formula; the rule quoted from line 333.
- Sizes: schema learning "slow, ∼6 weeks" (line 336); lesions 3 h after new pairs: memory poor; 2 days after: memory
  good (lines 338-339).
- Conditions: initial schema learning is hippocampus dependent (lesions before training impaired it, lines 336-337).
  What this text adds to HC5: animals in context fear and water maze studies are "experimentally naive", without a
  history of prior learning, and "this exceptional degree of control ... may be incorrect"; "the temporal parameters of
  consolidation are not a biological given ... but can be influenced by cognitive factors, that is, the time course of
  consolidation is not fixed" (lines 344-348); "the temporal gradient of retrograde amnesia is not a fixed entity"
  (line 329). The paired-associate gradient may be short "because the animals do not remember the individual events
  associated with a paired-associate learning trial, but can nevertheless modify a preexisting semantic memory in the
  cortex" (lines 348-350). The three tasks compared: context fear (gradient), water maze (usually none), event arena
  (gradient) (lines 342-345).
- Cannot do: none stated beyond "an important topic of current study" (line 348).
- Depends on: P29-26.
- Place: section "Interpreting behavioral measures and cognitive factors", lines 324-361; Conclusions lines 511-512.

## P29-34. Detail and gist over time: the loss of context discrimination (X-162 squire-2015)
- What it is: the ability to tell the training context from a novel one "diminishes over the course of a month";
  hippocampal inactivation impaired fear in the training context after 1 day but not after 28 days (lines 363-365). Two
  readings: "consolidation occurs against a background of normal forgetting", or consolidation "gradually extracts
  statistical regularities while permitting details to be lost" (lines 366-367). At 14 days, inactivating the
  hippocampus impaired memory in animals that discriminated contexts but not in those that did not; one reading: "if a
  detailed contextual ('episodic-like') memory is available ... the hippocampus is engaged and required ... if only a
  'semantic' or 'gist' memory is available ... memory can be supported by the cortex alone" (lines 369-374).
- Law: none as a formula.
- Sizes: 1 against 28 days (line 364); 14 days (line 369); a significant negative correlation between discrimination
  and freezing in the novel context; none with freezing in the trained context (lines 369-371).
- Conditions: the alternative reading: the two groups were split by discrimination and may differ in their rate of
  consolidation; the high-discrimination group "might take longer to consolidate" - "This result would imply that even
  memory for detail can consolidate" (lines 376-380).
- Cannot do: states its own test: "if a much longer period of posttraining consolidation were allowed, enabling the
  high-discriminating group to fully consolidate, hippocampal inactivation would have no effect despite successful context
  discrimination" (lines 380-381); not reported as run.
- Depends on: P29-25, P29-28.
- Place: lines 362-381; Fig. 2B lines 271-273.

## P29-35. Over weeks memory follows the distribution of experience, not the last instance; gist extraction or summation of residual traces (X-162 squire-2015)
- What it is: mice learned a platform that moved each day; tested 1 day after 8 days of training they searched the
  most recent location; tested after 30 days they searched by the "cumulative statistical distribution of training
  experience across days" (lines 383-387). Proposed: consolidation "entails an active process of extracting the gist or
  pattern from what was learned, although forgetting individual instances (including the most recent instance)" (lines
  392-393). The review's alternative: "Successive training days to platforms in distinct locations will create multiple
  rapidly declining memory traces whose residual strength over time may not decline to zero. Instead, these traces could
  gradually summate to result in particular areas of the water maze having different associative strengths ... even in
  the absence of a specific pattern extraction process" (lines 394-397).
- Law: none as a formula; the summation account stated in words (lines 394-397).
- Sizes: north quadrant used twice as often as east in training; after 30 days mice searched north "twice as often"
  (lines 384-386); 8 days of training; tests at 1 and 30 days (line 385). A new location was remembered better if it
  conflicted with the distribution learned 30 days before than with one learned 1 day before (lines 387-389).
- Conditions: the investigators hold the finding unlikely to come from degradation over time or from recency alone
  (lines 391-392).
- Cannot do: "it is unclear whether a qualitative process/mechanism of gist extraction is, in practice, actually
  required" (lines 393-394); "The possibility that there are qualitative changes in the character of memory during
  consolidation is currently an active area of research" (line 400).
- Depends on: P29-34.
- Place: lines 383-400.

## P29-36. Metabolic and gene-activity markers move from hippocampus to cortex over weeks (X-162 squire-2015)
- What it is: after radial-maze training, 2-DG uptake was high in the hippocampus when testing came shortly after, with
  "a time-dependent decrease in hippocampal uptake when testing was delayed for several weeks, and ... a corresponding
  increase in 2-DG uptake in the neocortex"; immediate early genes such as c-fos follow the same pattern (lines
  405-408). Across up to 80 brain areas, the correlation matrix of c-fos expression changed strikingly between 1 and 30
  days, "strongly suggestive of a time-dependent reorganization and stabilization of neocortical networks" (lines
  420-423).
- Law: none stated.
- Sizes: cortical increase 25 days after radial-maze learning in mice (Fig. 2C, lines 273-274); up to 80 brain areas;
  1 against 30 days (lines 420-421).
- Conditions: c-fos "likely reflects increased neural activity at the time of retrieval, but this activation does not
  necessarily measure retrieval itself"; retrieval may carry new encoding of the test itself (lines 424-428).
- Cannot do: "Less clear is what these changes correspond to in terms of underlying memory processes" (line 424).
  Large-scale optical recording over the consolidation period "might require a head-fixed, virtual-reality paradigm"
  (lines 473-475).
- Depends on: P29-25.
- Place: section "Monitoring metabolic, immediate early gene, and neurophysiological signatures", lines 402-428,
  473-475.

## P29-37. The mark: cortical tags set at encoding direct the later rewiring (HC9, here set at encoding in cortex) (X-162 squire-2015)
- What it is: "the process of cortical stabilization may require guidance"; one suggestion is "a 'tagging' process at
  neocortical synapses. Tagging refers to a local, posttranslational change in cortical neurons that occurs in parallel
  with memory encoding" (lines 408-411). In social transmission of food preference, a tag in orbitofrontal cortex at
  encoding "would help to ensure that the gradual, hippocampus-driven rewiring of cortical networks ... is directed
  appropriately" (lines 413-415). "neocortical tags are set early at the time of memory encoding and time-dependent
  changes develop across time as dynamic interactions occur between the hippocampus and neocortex" (lines 417-418). Two
  immediate early genes (zif-268, Arc) were up-regulated in midline neocortex at encoding of new schema-consistent
  information; "The magnitude of the increase for these IEGs was related to how readily the new information would later
  be expressed" (lines 430-433). Consistent with neurons being "recruited into a memory trace as a function of neuronal
  excitability" (lines 434-435). Rapid tagging implies "a memory trace of some kind is rapidly formed in the cortex",
  episodic-like rather than gist (lines 490-492).
- Law: none as a formula. The tag is "AMPA- and N-methyl-d-aspartate receptor-dependent, information-specific, and
  capable of modulating remote memory persistence by affecting the temporal dynamics of hippocampal-cortical
  interactions" (lines 415-417, the chemical name shortened here).
- Sizes: none stated.
- Conditions: "in line with standard consolidation theory" (line 417).
- Cannot do: none stated.
- Depends on: P29-25, P29-33.
- Place: lines 408-418, 430-435, 490-495.

## P29-38. Push and pull in sleep: replay strengthens, downscaling weakens (HC12, as this text states it) (X-162 squire-2015)
- What it is: two proposed sleep mechanisms. Replay: "the reactivation of patterns of network activity that had
  occurred during previous experience and that are thought to lead to potentiation of relevant synaptic connections in
  the cortex. Replay starts in the hippocampus and propagates to the cortex, with reprocessing there to extract
  statistical overlap from different encoding episodes" (lines 438-440). Downscaling: "with sleep homeostatically but
  nonspecifically regulating synaptic weights to improve the signal-to-noise ratio of memory traces" (lines 441-442).
  "The combined 'push-pull' action of replay on the one hand ('push' equals potentiating 'important' traces) and
  downscaling on the other ('pull' equals weakening irrelevant traces) may together aid the construction and updating
  of memory networks in the cortex" (lines 442-444).
- Law: push = potentiate important traces; pull = weaken irrelevant traces (lines 442-443).
- Sizes: none stated.
- Conditions: proposed that consolidation occurs specifically in NREM sleep (line 438). "Sleep replay seems to be a
  widespread phenomenon requiring participation and cooperation among many different brain areas, whereas downscaling
  is thought to be a more local process, which is locally initiated and regulated" (lines 444-445).
- Cannot do: none stated.
- Depends on: P29-39.
- Place: lines 437-445.

## P29-39. The chain that starts replay in sleep, and replay's properties (HP-A and HP-G, with this text's sizes) (X-162 squire-2015)
- What it is: "To initiate replay in the hippocampus, a slow oscillation starts in the prefrontal cortex", alternating
  UP states (generalised excitation, depolarised membranes) and DOWN states (relative silence); it "travels across the
  brain to the medial temporal lobe ..., where it is followed by sharp wave ripples in the hippocampus" (lines 447-450).
  During ripples, sequences of earlier experience replay "in a temporally compressed form" (lines 450-451). Replay
  "seems to be homeostatically regulated": "The increased appearance of sharp wave ripples after their disruption is seen
  only after a significant learning period" (lines 453-454). The memory replayed "can be recognized by the typical
  morphology of the ripple", and "longer memories seem to be replayed across multiple sharp wave ripples" (lines
  454-455). Sleep replay, "but not during the awake state", is "directly communicated to the prefrontal cortex" (lines
  455-457). Replay is also found in striatum, motor cortex and visual cortex (lines 457-458). Ripples followed by
  neocortical spindles give "secondary larger waves of increased firing rates" in cortex; in one study "the cortex became
  functionally deafferented from hippocampal inputs during sleep spindles"; spindles may also have a separate local
  cortical role (lines 459-461).
- Law: none as a formula; the order: prefrontal slow oscillation, then medial temporal lobe, then ripples, then
  (optionally) spindles (lines 447-461).
- Sizes: "During sharp wave ripples, 30% of hippocampal neurons increase their firing rate" (line 450); "Replay occurs
  7-10 times faster than the original experience" (line 453).
- Conditions: the slow-oscillation travel was seen in intracranial recordings of patients evaluated for epilepsy
  surgery (lines 448-449).
- Cannot do: none stated.
- Depends on: none.
- Place: lines 447-461.

## P29-40. Cueing biases replay without adding to it (HP-E, this text's case) (X-162 squire-2015)
- What it is: in rats, two tracks were associated with distinct sounds; "cueing replay during sleep did not increase
  the absolute amount of replay. Instead, cueing biased replay toward the cued content at the cost of the noncued
  content" (lines 464-465). In people, cueing via smell or sound associations aimed to raise the probability of replay
  (lines 463-464); odour cueing worked in slow-wave sleep, not REM (lines 231-232).
- Law: the rule quoted (lines 464-465).
- Sizes: two tracks (line 464); no counts given.
- Conditions: cueing in sleep.
- Cannot do: none stated.
- Depends on: P29-39.
- Place: lines 463-465.

## P29-41. Sleep replay for consolidation, awake replay for working memory and planning (HP-I, this text's statement) (X-162 squire-2015)
- What it is: interrupting ripples "with electrical stimulation whenever they occur" has "hinted at the possibility that
  replay during sleep is important for consolidation processes, whereas awake replay is more associated with spatial
  working memory and navigational planning"; yet "both awake and sleep replay do seem to contribute to later memory
  performance ..., with awake replay, perhaps, serving to initially stabilize memory but with sleep replay operating in
  association with systems consolidation" (lines 467-471). "Detection and shutdown of hippocampal sharp-wave ripples ...
  slows learning of a spatial radial-arm maze task" (Fig. 2D, lines 274-275).
- Law: none stated.
- Sizes: none stated.
- Conditions: stated as "hinted" (line 468).
- Cannot do: none stated.
- Depends on: P29-39.
- Place: lines 467-471; Fig. 2D lines 274-275.

## P29-42. Brief against prolonged inhibition of the hippocampus at remote recall (X-162 squire-2015)
- What it is: optogenetic inhibition of CA1 "blocked the acquisition and retrieval of contextual fear conditioning";
  brief inhibition "consistently interfered with retrieval" even at long delays, while "more extended pharmacological and
  optogenetic inhibition spared remote memory, but impaired recent memory, revealing a temporal gradient" (lines
  483-485). Brief inhibition lowered c-fos at recall in CA1 and anterior cingulate cortex; extended inhibition lowered
  it in CA1 but raised it in anterior cingulate (lines 485-486).
- Law: none stated.
- Sizes: brief inhibition 5 min; retrieval impaired after 28 days, 9 weeks and 12 weeks (line 484).
- Conditions: two readings: prolonged inhibition "allows for compensatory activity to develop and that this compensatory
  activity supports remote memory performance", or it "allows nonspecific effects of the inhibition to wear off" (lines
  486-488).
- Cannot do: the text does not decide between the two readings (lines 486-488).
- Depends on: P29-31.
- Place: lines 482-488; Fig. 2E lines 275-277.

## P29-43. A cortical trace alone is enough to express a memory (X-162 squire-2015)
- What it is: retrosplenial cortex neurons active during context fear conditioning were tagged (via c-fos) with a
  light-gated channel; later light activated "just this subset", and the mice froze, also when the hippocampus was
  inactivated (lines 497-501). "although the hippocampus may ordinarily serve to guide the process of neocortical
  stabilization, its role can be bypassed if another (exogeneous) method is used to activate the appropriate subset of
  neocortical neurons"; "memory traces in the cortex are sufficient for memory expression" (lines 501-504). The proposal
  behind it: if the hippocampus's role in consolidation "is to engage cortical neurons selectively during the
  stabilization process", this might be achieved by selectively activating those cortical neurons (lines 493-495).
- Law: none stated.
- Sizes: greater freezing 24 h after conditioning under light than before conditioning, with the hippocampus
  inactivated (Fig. 2F, lines 278-280); without light, "hippocampal activity was essential to reactivate memory so soon
  after conditioning" (lines 279-280).
- Conditions: "the method of bypassing the hippocampus is artificial" (line 503); a context discrimination procedure
  was used (lines 500-501).
- Cannot do: a "proof-of-principle" (line 503).
- Depends on: P29-37.
- Place: section "The use of molecular-genetic techniques", lines 477-504; Fig. 2F lines 277-280.

Lines 516-1110 are acknowledgements, footnotes and references (read; no mechanism).
