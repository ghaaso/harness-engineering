# The kit's formula with the three inputs measured on 11 December, and the pass line for any job (12 December 2026)

Stage 1c of `research-tree/build/KIT-PLAN-TO-THE-END-2026-12-11.md`. Session db908a9e, Opus. State
`research-tree/build/KIT-FORMULA-MEASURED-STATE.md`. Programs `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/final/measured/`
(`model.mjs` with `setMode('old' | 'new')`, `passline.mjs`, `moved.mjs`, `stopgo.mjs`, `tables.mjs`); outputs
`kit-sandbox/runs2/formula/final/measured/` (`PASSLINE.md`, `MOVED.md`, `STOPGO.md` and their json). The carried
programs and their outputs are unchanged. **A computation: no model was run, nothing was built.** Marks: [m] measured,
[c] computed, [assumed].

## The answer

**The three measured inputs lower the computed gain only a little**: at one to eight plain hours the median speed-up
falls by 0.00 to 0.16 (one hour, 16 lanes and 4 slots: 1.55, 1.98, 2.31, 2.43 become 1.41, 1.83, 2.21, 2.32 by kind),
most on the kinds whose plan is large against their work; under the cautious reading the small gain on many like places
and on places moved by commands goes [c].

**The pass line**: a job pays (the gate leaves the plain session, median speed-up at least 1.5) only if the plain
session needs more than a pace that falls as the job's counted places rise: for places that need thought with 3 to
12 % of the work through one hand and a 300 s whole check, about 2.8 s a place at 600 places, 1.9 at 1,000, 1.2 at
2,000 and 0.9 at 3,000, which is a plain session of about 34 to 53 minutes on the places; at 31 % through one hand 3.8
to 1.4 s; from about 45 to 58 % through one hand nothing pays up to 60 s a place [c]. A task whose places are only
part of its working time needs a higher line (section 4).

## 1. The three inputs: old, new, how many observations, which unit

| input | old | new (centre, band) | observations | unit and conversion | mark |
|---|---|---|---|---|---|
| the planner's time (head's cut and seams) | H350 = 300 s (223 to 360) at 350 places, from the test by hand | **Href = 453 s (329 to 680) at 620 counted places**; at 350 places and the exponent 0.55 that is 331 s (288 at 0.8, 382 at 0.3) | 9 plans on 3 jobs; the independent unit is the job, so 3 | a plan's places are definitions (179 to 285); the formula's are counted parts of a definition. Each plan is paired with its job's counted places (646, 637, 573): counted / plan places 2.72 at the middle, 2.0 to 3.6 over the nine | [m] |
| the planner's exponent (betah) | 0.55 (0.3 to 0.8) | unchanged | the three jobs lie within 12 % of size (573 to 646) and their times run against size (551 s at the smallest): the codebase decides, not the size; the exponent is not identified (notes 8.3, 8.5) | | [assumed] |
| the plain session's seconds before its first edit | 150 s for places that need thought | **ta = 357 s (261 to 488)**, drawn; for places that need thought and the new kind | 2 runs, 2 jobs (488 s Hono, 261 s Vue core) | seconds; two values give no real interval, the band is their range (notes 8.2) | [m] |
| the plain session's tokens | tokens a counted place by kind: 2,400, 26,000, 40,000, 60,000 | **tokm = 0.60 M a minute (0.51 to 0.71)**; tokens a place = tokm x the pace / 60 (6,300, 14,700, 39,800, 70,000 at the kinds' paces; 12,900 for the new kind); a plain hour 36 M (31 to 42) | 2 runs (8.60 M in 16.9 min, 18.54 M in 26.2 min) | the factor is the pace in minutes a place, with the pace's own spread (0.74 to 1.35); measured per counted place 13,300 and 29,100 | [m] |

- **The planner, read in the right unit, is near the old assumption.** `CUT.md` found the heads 1.6 to 2.1 times the
  assumption because it put the plan's count (definitions) into a formula written in counted places. In counted places
  the middle is about 1.1 times the old centre; the top of the band rises from 360 to about 500 s at 350 places. The
  anchor is moved to the measured size (620 counted places) so that the assumed exponent spreads the figure only away
  from it; above 646 counted places every head time is an extrapolation (at 3,000 places 453 x 4.8^0.55 = about 1,080
  s at the centre).
- **The time before the first edit** is set from runs of recalled code; on code a model has not seen the reading before
  the first edit is likely longer, which makes the plain session slower and the line lower, not higher. The other three
  kinds keep their own measured starts (61, 166, 198 s, from small jobs of the old kit).
- **The tokens** do not enter the gate: they change only the token counts (a plain hour was 13.5 to 61 M by kind, now
  36 M for every kind; the kind constants implied 0.23 to 1.06 M a minute).
- **The plain session's pace by kind is not changed**: the two timed runs were recall and say nothing of unseen code.
  They are a kind of their own, **code the model recalls**: 0.81 and 2.06 s a counted place with each run's own time
  to its first edit (1.34 and 2.23 with the old 150 s), centre 1.29; the pipeline's side as for places that need
  thought. At its two jobs the formula keeps the plain session at every reading of the cut (speed-up 1.00) [c].

## 2. The pass line for any job

The least plain-session pace (seconds a counted place) at which the gate leaves the plain session with a median
speed-up of at least 1.5 over the 600 draws of the sweep; the job's places, share through one hand and whole check
fixed, every other input drawn; checkpoints on, the suite in parts off. In brackets the plain session's minutes at that
pace, a result and not a cause. "none": not up to 60 s a place. Every kind and both widths:
`kit-sandbox/runs2/formula/final/measured/PASSLINE.md` and `passline-new.json`.

For a later program (one job's own numbers; about 0.1 s a call):

```js
import { passLine, speedup } from 'C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/final/measured/passline.mjs';
passLine({ places: 900, share: 0.12, check: 400 });  // { pace, plainMinutes, route, median, tenth }; pace null if none to 60 s
passLine({ places: 900, share: 0.12, check: 400, lanes: 50, slots: 16, kind: 'linked', target: 2, parts: 3.67 });
speedup({ places: 900, share: 0.12, check: 400 }, 4.5); // { route, median, q10, q90 } at a measured pace
```

Places must be counted places; a plan's count is multiplied by about 2.7 (2.0 to 3.6, three jobs).

### Places that need thought (the kind to read for unseen code)

**16 lanes, 4 slots; whole check 100 s**

| places | 3 % | 6 % | 12 % | 20 % | 31 % | 45 % | 58 % | 70 % |
|---|---|---|---|---|---|---|---|---|
| 100 | 5.3 (15) | 5.2 (15) | 5.0 (14) | 5.0 (14) | 5.9 (16) | 15 (31) | none | none |
| 200 | 4.7 (22) | 4.6 (21) | 4.4 (21) | 4.1 (19) | 4.2 (20) | 9.7 (38) | none | none |
| 350 | 3.6 (27) | 3.6 (27) | 3.6 (27) | 3.7 (27) | 3.5 (26) | 7.1 (47) | none | none |
| 600 | 2.4 (30) | 2.4 (30) | 2.4 (30) | 2.4 (30) | 3.1 (37) | 5.5 (61) | none | none |
| 1000 | 1.6 (33) | 1.6 (33) | 1.6 (33) | 1.6 (33) | 2.1 (41) | 4.5 (82) | none | none |
| 1500 | 1.3 (37) | 1.3 (37) | 1.3 (37) | 1.3 (38) | 1.7 (48) | 3.9 (104) | none | none |
| 2000 | 1.1 (41) | 1.1 (41) | 1.1 (41) | 1.1 (42) | 1.4 (54) | 3.7 (128) | none | none |
| 3000 | 0.8 (48) | 0.8 (48) | 0.8 (48) | 0.8 (48) | 1.1 (62) | 3.3 (171) | none | none |

**16 lanes, 4 slots; whole check 300 s**

| places | 3 % | 6 % | 12 % | 20 % | 31 % | 45 % | 58 % | 70 % |
|---|---|---|---|---|---|---|---|---|
| 100 | 7.9 (19) | 7.7 (19) | 7.6 (19) | 8.4 (20) | 12 (26) | 33 (61) | none | none |
| 200 | 6.0 (26) | 5.9 (26) | 5.7 (25) | 5.5 (24) | 6.9 (29) | 19 (68) | none | none |
| 350 | 4.4 (31) | 4.4 (31) | 4.4 (31) | 4.4 (32) | 4.7 (33) | 13 (79) | none | none |
| 600 | 2.8 (34) | 2.8 (34) | 2.8 (34) | 2.9 (35) | 3.8 (43) | 8.8 (94) | none | none |
| 1000 | 1.9 (38) | 1.9 (38) | 1.9 (38) | 2.0 (39) | 2.8 (52) | 6.5 (115) | none | none |
| 1500 | 1.5 (42) | 1.5 (42) | 1.4 (42) | 1.5 (43) | 2.1 (59) | 5.2 (136) | none | none |
| 2000 | 1.2 (46) | 1.2 (46) | 1.2 (46) | 1.2 (47) | 1.8 (64) | 4.6 (159) | none | none |
| 3000 | 0.9 (53) | 0.9 (53) | 0.9 (52) | 1.0 (54) | 1.4 (74) | 3.9 (200) | none | none |

**16 lanes, 4 slots; whole check 600 s**

| places | 3 % | 6 % | 12 % | 20 % | 31 % | 45 % | 58 % | 70 % |
|---|---|---|---|---|---|---|---|---|
| 100 | 12 (25) | 12 (25) | 12 (26) | 14 (29) | 21 (40) | 59 (105) | none | none |
| 200 | 7.9 (32) | 7.8 (32) | 7.6 (31) | 7.9 (32) | 11 (44) | 32 (113) | none | none |
| 350 | 5.6 (39) | 5.6 (39) | 5.6 (39) | 5.7 (39) | 7.2 (48) | 20 (123) | none | none |
| 600 | 3.5 (41) | 3.5 (41) | 3.5 (41) | 3.8 (44) | 4.9 (55) | 13 (139) | none | none |
| 1000 | 2.4 (45) | 2.4 (45) | 2.4 (45) | 2.5 (48) | 3.8 (69) | 9.3 (161) | none | none |
| 1500 | 1.8 (50) | 1.8 (50) | 1.7 (49) | 1.8 (52) | 2.8 (75) | 7.2 (185) | none | none |
| 2000 | 1.4 (54) | 1.4 (54) | 1.4 (53) | 1.5 (56) | 2.3 (81) | 6.0 (206) | none | none |
| 3000 | 1.1 (60) | 1.1 (60) | 1.1 (59) | 1.1 (62) | 1.7 (91) | 4.8 (248) | none | none |

**16 lanes, 4 slots; whole check 1300 s**

| places | 3 % | 6 % | 12 % | 20 % | 31 % | 45 % | 58 % | 70 % |
|---|---|---|---|---|---|---|---|---|
| 100 | 20 (40) | 20 (40) | 22 (43) | 27 (52) | 41 (75) | none | none | none |
| 200 | 12 (47) | 12 (46) | 12 (47) | 14 (54) | 21 (78) | none | none | none |
| 350 | 8.3 (54) | 8.3 (54) | 8.4 (55) | 9.0 (58) | 13 (82) | 38 (229) | none | none |
| 600 | 5.1 (57) | 5.1 (57) | 5.1 (57) | 6.0 (66) | 8.2 (88) | 24 (243) | none | none |
| 1000 | 3.3 (61) | 3.3 (61) | 3.3 (61) | 3.9 (71) | 5.5 (98) | 15 (263) | none | none |
| 1500 | 2.4 (65) | 2.4 (65) | 2.4 (65) | 2.8 (75) | 4.4 (115) | 11 (289) | none | none |
| 2000 | 1.9 (70) | 1.9 (70) | 1.9 (69) | 2.2 (78) | 3.4 (118) | 9.2 (314) | none | none |
| 3000 | 1.4 (77) | 1.4 (77) | 1.4 (76) | 1.6 (86) | 2.4 (128) | 7.0 (354) | none | none |

**50 lanes, 16 slots; whole check 100 s**

| places | 3 % | 6 % | 12 % | 20 % | 31 % | 45 % | 58 % | 70 % |
|---|---|---|---|---|---|---|---|---|
| 100 | 3.9 (12) | 3.9 (12) | 4.0 (13) | 4.3 (13) | 5.6 (15) | 14 (29) | none | none |
| 200 | 3.0 (16) | 2.9 (16) | 2.9 (16) | 3.0 (16) | 3.7 (18) | 9.1 (36) | none | none |
| 350 | 2.6 (21) | 2.5 (21) | 2.4 (20) | 2.3 (20) | 2.8 (22) | 6.7 (45) | none | none |
| 600 | 2.3 (29) | 2.2 (28) | 2.2 (28) | 2.1 (27) | 2.2 (28) | 5.3 (59) | none | none |
| 1000 | 1.6 (32) | 1.6 (32) | 1.6 (32) | 1.9 (37) | 1.9 (38) | 4.3 (78) | none | none |
| 1500 | 1.2 (36) | 1.2 (36) | 1.2 (36) | 1.2 (36) | 1.7 (49) | 3.8 (100) | none | none |
| 2000 | 1.0 (40) | 1.0 (40) | 1.0 (39) | 1.0 (40) | 1.8 (64) | 3.6 (125) | none | none |
| 3000 | 0.8 (46) | 0.8 (46) | 0.8 (46) | 0.8 (46) | 1.6 (87) | 3.2 (165) | none | none |

**50 lanes, 16 slots; whole check 300 s**

| places | 3 % | 6 % | 12 % | 20 % | 31 % | 45 % | 58 % | 70 % |
|---|---|---|---|---|---|---|---|---|
| 100 | 6.1 (16) | 6.1 (16) | 6.5 (17) | 7.5 (18) | 11 (23) | 29 (54) | none | none |
| 200 | 4.0 (19) | 4.0 (19) | 4.1 (20) | 4.5 (21) | 6.2 (27) | 17 (61) | none | none |
| 350 | 3.0 (24) | 3.0 (23) | 2.9 (23) | 3.1 (24) | 4.2 (30) | 12 (73) | none | none |
| 600 | 2.5 (31) | 2.4 (30) | 2.4 (30) | 2.4 (30) | 3.0 (36) | 8.1 (87) | none | none |
| 1000 | 1.8 (36) | 1.8 (36) | 2.0 (40) | 2.0 (39) | 2.3 (44) | 6.1 (107) | none | none |
| 1500 | 1.4 (40) | 1.4 (40) | 1.4 (40) | 1.4 (41) | 1.9 (54) | 4.9 (129) | none | none |
| 2000 | 1.1 (44) | 1.1 (44) | 1.1 (43) | 1.2 (44) | 1.8 (66) | 4.3 (150) | none | none |
| 3000 | 0.9 (50) | 0.9 (50) | 0.9 (49) | 0.9 (51) | 1.7 (91) | 3.7 (192) | none | none |

**50 lanes, 16 slots; whole check 600 s**

| places | 3 % | 6 % | 12 % | 20 % | 31 % | 45 % | 58 % | 70 % |
|---|---|---|---|---|---|---|---|---|
| 100 | 9.4 (22) | 9.5 (22) | 10 (23) | 12 (26) | 18 (36) | 52 (93) | none | none |
| 200 | 5.7 (25) | 5.7 (25) | 6.1 (26) | 7.1 (29) | 10 (39) | 28 (101) | none | none |
| 350 | 4.0 (29) | 4.0 (29) | 4.1 (30) | 4.7 (33) | 6.4 (43) | 18 (111) | none | none |
| 600 | 3.0 (36) | 2.9 (35) | 2.9 (35) | 3.2 (38) | 4.4 (50) | 12 (125) | none | none |
| 1000 | 2.1 (41) | 2.1 (41) | 2.2 (43) | 2.3 (44) | 3.1 (58) | 8.5 (148) | none | none |
| 1500 | 1.6 (46) | 1.6 (46) | 1.6 (46) | 1.7 (48) | 2.4 (66) | 6.6 (171) | none | none |
| 2000 | 1.3 (50) | 1.3 (50) | 1.3 (49) | 1.4 (52) | 2.1 (75) | 5.6 (193) | none | none |
| 3000 | 1.0 (55) | 1.0 (55) | 1.0 (55) | 1.0 (58) | 1.8 (96) | 4.5 (233) | none | none |

**50 lanes, 16 slots; whole check 1300 s**

| places | 3 % | 6 % | 12 % | 20 % | 31 % | 45 % | 58 % | 70 % |
|---|---|---|---|---|---|---|---|---|
| 100 | 17 (34) | 17 (35) | 19 (38) | 24 (45) | 35 (65) | none | none | none |
| 200 | 9.4 (37) | 9.6 (38) | 10 (41) | 13 (48) | 19 (68) | 55 (189) | none | none |
| 350 | 6.2 (42) | 6.2 (42) | 6.7 (45) | 7.8 (52) | 12 (73) | 33 (200) | none | none |
| 600 | 4.3 (49) | 4.3 (49) | 4.4 (50) | 5.1 (57) | 7.4 (80) | 21 (216) | none | none |
| 1000 | 2.9 (55) | 2.9 (55) | 2.9 (55) | 3.4 (63) | 4.9 (88) | 14 (234) | none | none |
| 1500 | 2.1 (59) | 2.1 (59) | 2.1 (59) | 2.4 (67) | 3.7 (99) | 10 (265) | none | none |
| 2000 | 1.7 (63) | 1.7 (63) | 1.7 (63) | 2.0 (71) | 3.0 (107) | 8.4 (287) | none | none |
| 3000 | 1.3 (69) | 1.3 (69) | 1.3 (69) | 1.4 (78) | 2.3 (120) | 6.4 (327) | none | none |


### Code the model recalls (for comparison)

**16 lanes, 4 slots; whole check 300 s**

| places | 3 % | 6 % | 12 % | 20 % | 31 % | 45 % | 58 % | 70 % |
|---|---|---|---|---|---|---|---|---|
| 100 | 7.7 (19) | 7.6 (19) | 7.5 (19) | 8.2 (20) | 12 (25) | 32 (59) | none | none |
| 200 | 6.0 (26) | 5.8 (25) | 5.6 (25) | 5.4 (24) | 6.7 (28) | 18 (66) | none | none |
| 350 | 4.4 (32) | 4.4 (32) | 4.4 (32) | 4.5 (32) | 4.6 (33) | 12 (76) | none | none |
| 600 | 2.8 (34) | 2.8 (34) | 2.8 (34) | 2.9 (35) | 3.7 (43) | 8.3 (89) | none | none |
| 1000 | 1.9 (38) | 1.9 (38) | 1.9 (38) | 2.0 (39) | 2.7 (52) | 6.1 (108) | none | none |
| 1500 | 1.4 (42) | 1.4 (42) | 1.4 (42) | 1.5 (43) | 2.1 (58) | 4.8 (126) | none | none |
| 2000 | 1.2 (46) | 1.2 (46) | 1.2 (46) | 1.2 (46) | 1.7 (64) | 4.2 (147) | none | none |
| 3000 | 0.9 (52) | 0.9 (52) | 0.9 (52) | 0.9 (53) | 1.4 (74) | 3.6 (186) | none | none |

**50 lanes, 16 slots; whole check 300 s**

### What the measured inputs moved (places that need thought): ratio new / old of the pass line

Over 378 cells where both pay: pace new / old 10th 0.74, median 0.91, 90th 1.01; plain minutes at the line new / old 10th 0.86, median 1.00, 90th 1.08. Cells that changed between paying somewhere and nowhere up to 60 s: 3 (16/4 600 s 100 places 45 % now pays; 50/16 600 s 100 places 45 % now pays; 50/16 1300 s 200 places 45 % now pays).

- 100 places: median ratio 0.79 (0.60 to 0.89)
- 350 places: median ratio 0.87 (0.75 to 0.93)
- 1000 places: median ratio 0.96 (0.84 to 0.97)
- 3000 places: median ratio 1.01 (0.91 to 1.03)

## 3. Stop or go 1, computed

The law (notes 5.1, Amdahl with sigma = 1 - w and p = k): the whole gains 1 / ((1 - w) + w / k). For 1.5 overall the
share w side by side needs a speed-up on it of k at least w / (w - 1/3):

| w | 1 | 0.9 | 0.8 | 0.75 | 2/3 | 0.6 | 0.5 | 0.4 | 1/3 or less |
|---|---|---|---|---|---|---|---|---|---|
| k needed | 1.50 | 1.59 | 1.71 | 1.80 | 2.00 | 2.25 | 3.00 | 6.00 | none |

- **The plan's law and figure are right as arithmetic**: at k = 3, w at least 0.5. The law holds as stated when the
  part not split runs before or after the split part and is not changed by it; notes 5.1 call it a bound only for a
  loop where workers queue at a shared station, which this is not.
- **But k = 3 is not what the formula gives at the pass line.** On the places of a job the formula gives k = 1.5 at the
  pass line by its definition, and 3 only at about twice to three times that pace: places that need thought, 16 lanes
  and 4 slots, 3 to 12 % through one hand, check 300 s, k reaches 3 at 7.8 to 9.0 s a place on 600 places, 5.2 to 5.7 on
  1,000, 3.2 to 3.5 on 2,000, 2.4 to 2.7 on 3,000 (`STOPGO.md`). With 31 % through one hand k never reaches 3: the
  formula's own ceiling there is 2.66 (1.87 at 45 %), so w must be at least 0.53 even at an endless pace. The ceiling
  at 12 % is 6.1, so w below 0.40 never pays.
- **So the rule as written joins two conditions that do not fit together**: "pace at least the pass line" gives k = 1.5,
  which pays only when w = 1; "w at least a half" needs k = 3. The computed rule is one condition: **a long task goes
  on if its places, at its plain pace, reach k at least w / (w - 1/3)**, i.e. the pass line at that target
  (`passLine({ ..., target })`). At 3 to 12 % through one hand: w = 1 needs 2.8 s a place on 600 places and 0.9 on
  3,000; w = 2/3 needs 4.2 and 1.3 to 1.4; w = 1/2 needs 7.8 to 9.0 and 2.4 to 2.7.

## 4. What moved: section 4b of the facts file, old beside new (the same 600 draws)

Speed-up against one plain session, median; places moved by commands, many like places, linked places, places that
need thought; trusting reading (12 % through one hand) unless said. All cells, with the 10th to 90th and the route:
`MOVED.md`. The old column reproduces `CARRIED.md` exactly (160 of 160 cells; 0 difference at 80 centre points).

| figure | old | new |
|---|---|---|
| row C, 16/4, one hour | 1.55, 1.98, 2.31, 2.43 (21 to 35 min gained) | **1.41, 1.83, 2.21, 2.32** (17 to 34; 10th to 90th 1.06 to 3.09) |
| row C, 16/4, four hours | 2.57, 3.13, 3.57, 3.71 | **2.41, 2.98, 3.47, 3.66** |
| row C, 16/4, eight hours | 3.01, 3.57, 4.02, 4.12 (319 to 360 min) | **2.87, 3.45, 3.91, 4.09** (309 to 359) |
| row C, 50/16, one hour | 1.66, 2.14, 2.54, 2.83 | **1.50, 2.00, 2.48, 2.94** |
| row C, 50/16, eight hours | 3.11, 3.72, 4.19, 4.33 | **2.96, 3.58, 4.09, 4.17** |
| row B (suite in parts off), 16/4, one hour | 1.46, 1.86, 2.15, 2.24 | **1.33, 1.73, 2.06, 2.24** |
| row B, 16/4, eight hours | 2.99, 3.52, 3.94, 4.03 | **2.84, 3.38, 3.83, 3.98** |
| cautious (58 %), row B, 16/4 | plain at one hour; linked 1.17 to 1.26 and thought 1.19 to 1.28 from two hours; like about 1.2 from six hours | linked unchanged; thought 1.22 to 1.29; **like and commands plain to eight hours** |
| cautious, row C, 16/4 | commands 1.15 at eight hours; thought from two hours | **commands and like plain to eight hours**; thought from one hour (1.21) |
| by structure, four hours, row C, 16/4 | 6 %: 2.89 to 4.38; 31 %: 1.73 to 2.12; 64 %: none | **6 %: 2.63 to 4.31; 31 %: 1.67 to 2.15; 64 %: thought only, 1.18** |

Why: the planner's measured band is wider at the top (to 680 s at 620 places), and the gate leaves the plain session
only in nine draws of ten, so the kinds whose plan is large against their work (many cheap places) lose most; the
longer time to the first edit raises the plain session's time on places that need thought, which offsets it there.
Tokens at the centre (row C, 16/4): a plain hour 36 M for every kind (was 13.5 to 61 M); the coarse grain for places
that need thought at four hours 141 M becomes 161 M, for many like places 290 M becomes 170 M (`MOVED.md`).

## 5. Inputs still assumed

By the program's own marks: of the 40 inputs in the list, 12 measured, 3 counted, 2 fitted, **23 assumed** (z, serve,
vwq, sf, ushare, rhog, G, shard, ga, salt, thard, late, tfirst, F0, pi, mend, xu, t, i0, betah, rel, chi, piU); with the
two new drawn inputs, 42 and 14 measured. The facts file's "20 of 40 assumed" came from the design document's count;
`serve` and `shard` are still marked assumed in the program though section 3b measured single requests. The three
measured inputs did not lower the assumed count: the planner's time was already marked measured (a small job), the
other two were kind constants outside the list. The kinds' own constants (pace, write seconds, writes a place, chain
depth) are outside the list too; the paces by kind remain from small or recalled jobs.

## 6. Findings for the formula (not changed here)

1. **The planner's growth with size is unknown.** No head has planned a job larger than 646 counted places; the line at
   2,000 to 3,000 places rests on an assumed exponent. One plan of a job of about 2,000 counted places would identify it.
2. **Tokens a place should come from the rate and the pace**, as done here by conversion: the kind constants implied
   0.23 to 1.06 M a minute against the measured 0.51 to 0.71.
3. **Every job for stage 2 must be counted in parts of a definition** before its pass line is read; the factor from a
   plan's count (2.0 to 3.6) rests on three jobs.
4. **The stop or go rule** in the plan should be the single condition of section 3.
5. **The pass line in pace falls below the recall paces from about 2,000 counted places** (1.2 s at 2,000, 0.9 at
   3,000): by the formula a large enough job would pay even at the speed of recall. That rests on the planner's assumed
   exponent and on the pipeline's per-place costs for places that need thought, neither measured at that size.

## 7. What this cannot show

- It is a computation on a formula that has not been checked against the pipeline it describes, because the pipeline
  is not built; the earlier formula missed a left-out run by about 1.8 times.
- Two of the three inputs rest on two runs each, the third on three jobs; all on code the models had seen.
- The pass line holds the job's places, split and check as known; the other 37 inputs are drawn from bands, 23 of them
  assumed. A job's places counted from a plan carry the unit factor's spread.
- No job of code a model has not seen has been timed; whether any of his tasks reaches the line is stage 1a's and
  stage 3's question.

## Tokens [counted, once a message id]

This session about 7.5 M of the 8 M cap (most of it its own window); no helpers.

DONE
