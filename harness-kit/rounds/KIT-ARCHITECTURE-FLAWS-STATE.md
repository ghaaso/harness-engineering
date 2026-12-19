Session c4442c64

> **Correction, 11 December 2026, 13:00 UTC.** Where this file says the failed rounds failed on errors between places that had each passed their own check, the logs read failing check by failing check say otherwise: each failed round failed on one place left without an accepted change, and no two accepted places misfitted (0 of 1,005). Source: `research-tree/build/KIT-ROUNDS-REDO-STATE.md`. Current facts: `research-tree/build/KIT-CURRENT-FACTS.md`.
Cap 20 M tokens

# The kit's flaws by their nature, and the architecture: state file (11 December 2026)

Kind analyse, model Fable, no helper and no session of its own. Brief:
`research-tree/build/briefs/KIT-ARCHITECTURE-FLAWS-2026-12-11.md` (the owner's words are its section 1 and section 1
of `research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`; they outrank everything here).

**Status: done.** Nothing was built, run, installed or committed. No journal record. No question was put to him.

## What exists

| what | where |
|---|---|
| the hypothesis, D234 to D249 (the form check answers "ok") | `docs/program/hypotheses/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md` |
| the method notes | `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` |
| the page's source | `docs/program/hypotheses/kit-architecture-flaws/page.html` |
| the page, published privately | https://claude.ai/artifact/NmjP5FWyepUWa3cYXcapnB |
| the program (formula only; imports `formula-v2.mjs` unchanged) | `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/fields/ARCH/arch.mjs` |
| its output | `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/ARCH/arch.md`, `arch.json` |
| the teaching texts | `C:/Users/User/Documents/projects/research-runs/kit-architecture-flaws-2026-12-11/` (one folder a text; `_tools/strip.mjs` made the `*.clean.txt` files) |
| hand-over note for the sessions of this group | the shared notes folder, `ARCH-FLAWS-HANDOVER.md` |

## The answer, in six lines

1. 29 issues sorted by the smallest change that removes each: 5 test, 5 build, 4 settings, 3 rules, 5 structural,
   5 architectural, 2 of the aim.
2. Root: the worker that holds nothing and runs nothing (the redesign's D111), chosen on an unmeasured premise
   about the plain session (180 s a place assumed; 1.5 to 10 s measured), not caught because every end line was
   inside the system.
3. The five field designs remove four structural causes and four faults of the build and none of the five
   architectural causes; they are the best form of the present architecture and by the formula they pay.
4. The repair at the cause: units that are sessions with tools on connected pieces; shared decisions fixed first
   only at the seams between units; checks in the unit, at the seam, at the landing, once on the whole; a gate
   that keeps a job in one session. In kind this is the architecture of 2 December with its grain set from the
   measured figures.
5. Figure (computed, not run): a one-hour job in about 30 to 34 minutes, a six-hour job in about 74 to 87, with up
   to 16 units and 4 check slots. Level with the joined field designs on three kinds of job, ahead on like places,
   at 16 requests in flight and not 50.
6. Measured first: a count on recorded changes of how many independent pieces a job gives once the seams are fixed
   (no tokens); then the head, units as plain sessions (how often a unit session fails), the join, and a plain
   session past an hour.

## What was read

In full: both briefs; `research-tree/build/KIT-RESULTS-2026-12-10.md`; the audit of kit v3; the raw-log tables
(`C1-LOGS.md`); `REPAIR.md`; the method rules; the five field hypotheses and their five hand-over notes; the
hypothesis of 2 December and sections 1 to 3 of its notes (the bank of 98 rules); the redesign's sections 3 to 6
up to D113; both gate learning files; `formula-v2.mjs` from its line 56.

Not read: the final design's long file; the positions hypothesis and recheck; the redesign's D114 to D124; the
stress report; the five field notes files; the teammate's raw logs and branch.

## Teaching material (source, bytes as fetched, what was read, why the scope fits)

All public, fetched with curl on 11 December 2026; no project name, path or code went into any request or search.
Four searches were made, by the fields' own words only.

| text | source | bytes | read |
|---|---|---|---|
| Kazman, Klein, Clements, ATAM: Method for Architecture Evaluation (CMU/SEI-2000-TR-004) | insights.sei.cmu.edu/documents/629/2000_005_001_13706.pdf | 245,552 | sections 1 to 7 |
| Suh, Axiomatic Design, chapter 1 (MIT 2.882 course text) | web.mit.edu/2.882/www/chapter1/chapter1.htm | 170,639 | 1.7.1 to 1.7.6; 1.8 to the corollaries |
| Garlan, Allen, Ockerbloom, Architectural Mismatch | www.cs.cmu.edu/afs/cs.cmu.edu/project/able/ftp/archmismatch-icse17/archmismatch-icse17.pdf | 58,071 | whole |
| Meadows, Leverage Points | donellameadows.org/archives/leverage-points-places-to-intervene-in-a-system | 127,304 | whole |
| Kim, Systems Archetypes I | thesystemsthinker.com/wp-content/uploads/2016/03/Systems-Archetypes-I-TRSA01_pk.pdf | 506,932 | the overview; drifting goals; fixes that fail; shifting the burden |
| Foote and Yoder, Big Ball of Mud | www.laputan.org/mud/mud.html | 159,144 | the overview; sweeping it under the rug; reconstruction |
| WIPO, Tool 13: TRIZ | www.wipo.int/documents/d/tisc/docs-en-tisc-toolkit-triz-description.pdf | 857,038 | whole |
| Alfano, Separation Principles (teaching poster) | adue.engin.umich.edu/crlte//wp-content/uploads/sites/5/2020/06/2-Alfano.pdf | 391,921 | whole |
| Lampson, Hints and Principles for Computer System Design (short version) | www.microsoft.com/en-us/research/uploads/prod/2019/09/Hints-137-short.pdf | 781,687 | section 1 |
| Saltzer, Incommensurate Scaling (6.033 note) | web.mit.edu/Saltzer/www/publications/recguides/scaling.html | 2,193 | whole |

About 290 K bytes of text were read, about 75 K tokens (the brief allowed 400 K tokens).

Fetched and not read: the IEEE list of software design flaws (2,026,813 bytes); MIT ESD.33 lecture 6 (3,387,049).
Fetched and useless (an error or index page came back): the first address tried for Lampson (4,410), Parnas on
decomposition (9,641), an SEI report on tactics (47,173), the page of the paper on orthogonal defect
classification (20,979). Not reachable: Smith and Williams on the performance assessment of architectures.

Why the scope fits: the task is to tell kinds of flaw apart, establish a cause, repair at the cause and recognise
a workaround, for one pipeline. The texts cover the judging of software architectures against quality
requirements, design theory on coupling and on contradictions, system dynamics on levels of change and on fixes
that treat a symptom, mismatched assumptions, and decay and rebuilding: each wider than the task's part it serves.
What is thin (the contradiction idea rests on two short texts; the best-case test is this session's formulation)
is said in the notes' section 7.

## Tokens

Counted with `sum-session.mjs`: 2.18 M after the record was read; 4.55 M after the reading, the notes, the program
and the hypothesis (16 messages, largest window 568 K). No later count exists: after the page, this file and the
hand-over note were written, the window-ceiling hook stopped every further command at a window of 622 K. By the
size of the window the session ended at about 6.5 M [estimate, four more messages of about 0.6 M each]; the cap of
20 M was not approached.

## Not done, said plainly

- The rendered page was not looked at by this session: the one screenshot planned was refused by the same hook.
  The page was published at the first try and its source is plain HTML; whether it reads well at his screen width
  is unchecked. A fresh session should take one look and repair what it shows.
- No final token count (above).
- The positions session (098f62e2) then asked this session for that one look: a headless Edge screenshot of
  `docs/program/hypotheses/kit-architecture-flaws/page.html` at 1870 px wide, light; repair only what is cut,
  overlapping or unreadable on the first screen and in the pipeline drawing; publish again to the same page
  (https://claude.ai/artifact/NmjP5FWyepUWa3cYXcapnB, by its address from another session); close the browser by
  its profile folder afterwards. This session could not do it: the window-ceiling hook refuses every command
  here. It is owed by a fresh session. The page file is a fragment (no doctype or charset): a screenshot needs a
  wrapped copy.

## Second request of the positions session: section 7 again with the measured inputs

Asked: read `C1-LOGS.md`, compute section 7 again (units, the kit as designed, the kit with the five designs
joined), say what moved, bring the hypothesis and the page in line.

What happened, exactly. `C1-LOGS.md` had been read in full before the hypothesis; the units' terms already rest
on its table (a) and on the measured cause of the failed rounds. Twelve corrections were sent in one message. The
window-ceiling hook let ONE through and refused the rest (the window crossed its hard line of 638 K):
- **Applied**: hypothesis, answer 2: the worker's serial work a place is "about 29 to 36 s" [m: a write 4.4 s of
  model time, 11.3 s with the build's process start; a check 17.3 s; a look 7.6 s], not 54 s.
- **Not applied, still to be made in the hypothesis** (each is a sentence no longer true):
  1. section 3.2, issue A1: "one pass of a place 54 s against 1.5 to 10 s [m, fit]" becomes "about 29 to 36 s
     against 1.5 to 10 s [m]".
  2. issue A2: "a write 7 to 11 s, a check 15 s, a look 6 to 30 s ... [m, fit]" becomes "a write 4 to 11 s, a
     check 15 to 17 s, a look 6 to 8 s ... [m]".
  3. section 3.3: "out of reach at any setting, because the limit is the session's seconds a place over the kit's
     lane seconds a place, times the lanes, and the first ratio is 0.09 there" is wrong: at the design's widths the
     like-places limit is set by the slots (a check of 15 to 17 s a try over 16 slots is about what the session
     needs for the whole place). Write "at the design's widths", and add that with the look at 7.6 s only the
     quick-check kind moves (2.36 to 2.95 at 3,000 places).
  4. answer 6 and section 7 ("Read plainly"): say that the joined column holds the fitted look of 30 s, that 7.6 s
     was measured, that this would raise it where lanes bind, and that the kit's own columns use the fitted inputs
     (the measured ones lower them by 5 to 20 %). "On time the two are level" becomes "as computed".
  5. section 8, efficiency: "5 to 36 for the kit [m, fit] and about 2 to 11 after the field designs" becomes "3 to
     24 for the kit as built [m: 29 to 36 s a place] and about 2 to 14 after the field designs [14 to 21 lane
     seconds a place]".
- **Not applied, still to be made on the page** (the published page is unchanged): the cause strip's "54 seconds
  a place" becomes "About 30 seconds a place"; under the chart, a line that the middle bars were computed with a
  look of 30 seconds where about 8 was measured; in "How the sorting was done", "at any setting" becomes "at the
  widths the design asks for". Then publish to the same address.

Owed by a fresh session (needs commands):
1. Section 7 computed again: the kit's own columns with the raw-log tables' kind (a) inputs (they fall 5 to 20 %),
   and the joined column with the look at 7.6 s. The joined sampler is in the lanes session's program
   (`kit-sandbox/scripts/v2/formula/fields/F4/f4-lanes-plan.mjs`, `bandU`, which prints and writes when imported:
   copy its functions, do not import it) or the requests session's `bandJ`. Expected direction: the joined kit
   rises where lanes bind and may pass units on three kinds of job at both lengths; units stay as they are.
2. Then the hypothesis's section 7 tables, answer 6, D241's "Why" (it does not rest on computed time, and should be
   read again against the new column), and the page's chart (its bars are typed in by hand).
3. The form check after any change, and the one look at the rendered page.

## Told by the positions session afterwards (information)

- The count of D249's first row has been started there as a helper; its file will be
  `research-tree/build/units/kit-fields/PIECES-COUNT.md`.

- The measured logs are in `research-tree/build/units/formula-paper/C1-LOGS.md` (read here before the hypothesis:
  a plain session's turn does not slow as its window fills to about 200 K; one CLI start triples above 16
  requests in flight on that machine).
- A count of how real large jobs cut into pieces, D249's first measurement, is being started by that session.

## Open, for whoever goes on

- He has not seen or passed the hypothesis. Nothing runs before his word (D249's five measurements, the first one
  free of tokens).
- The page's figures are the program's; if a term's band is changed, `arch.mjs` is run again and the page's
  numbers edited by hand (they are typed in, not read from the output).
- The comparison column "kit with the five designs" is the lanes session's joint reading, quoted, not recomputed.

## Redone with the measured logs and the count (11 December 2026, session 938c14cc)

The owed items of "Owed by a fresh session" and the not-applied corrections above, done by session 938c14cc (Opus,
analyse, no helper). Program `kit-sandbox/scripts/v2/formula/fields/ARCH/arch-logs.mjs` (new; `arch.mjs` and every
other program unchanged; the joined sampler copied from `fields/F4/f4-lanes-plan.mjs`); output
`kit-sandbox/runs2/formula/fields/ARCH/arch-logs.md`, `.json`. Five self-checks reproduce the old printed cells.
Its own state file: `research-tree/build/KIT-ARCH-FIGURES-STATE.md`. Every figure is a formula's estimate [c].

Every changed figure, before and after:

| what | before | after |
|---|---|---|
| kit 50/16 at 3,000, by kind | 0.54, 1.35, 2.49, 2.00 | 0.45, 1.10, 2.36, 1.71 (table (a) inputs) |
| kit 16/4 at 3,000 | 0.24, 0.58, 1.33, 0.81 | 0.21, 0.47, 1.23, 0.70 |
| joined at 3,000 | 1.47, 3.75, 5.98, 5.76 (look 30 s) | 1.73, 3.89, 7.65, 6.28 (look 7.6 s); 1.22, 2.88, 5.36, 4.65 (look 30 s, table (a)) |
| units 16/4 at 3,000 | 2.17, 3.80, 4.62, 4.43 | 1.83, 2.60, 3.03, 2.87 trusting; 0.97, 1.10, 1.12, 1.10 cautious |
| kit 50/16, minutes saved, 1 h / 6 h | -53, -1, 22, 16 / -136, 122, 207, 177 | -74, -16, 20, 6 / -205, 76, 190, 138 |
| joined, minutes saved, 1 h / 6 h | 18, 37, 40, 38 / 148, 277, 291, 289 | 22, 33, 42, 35 / 218, 283, 302, 292 (look 7.6 s); 8, 28, 39, 32 / 120, 247, 283, 274 (look 30 s) |
| units 16/4, minutes saved, 1 h / 6 h | 25, 27, 27, 25 / 265, 278, 265, 261 | trusting 23, 25, 25, 23 / 211, 221, 213, 214; cautious -3, -3, -1, -3 / 32, 46, 38, 39 |
| units, whole job | 30 to 34 min (1 h), 74 to 87 min (6 h) | trusting 30 to 35 and 113 to 131; cautious 54 to 61 and 279 to 301 |
| the units' limit (largest unit) | 7.6 to 14 at 16 units [assumed imbalance 1.15 to 2.1] | the job's lines over its largest piece: median 5 trusting, 1.5 cautious [counted] |
| hour-job places, like / linked | 2,300 / 822 (6 h: 14,300 / 5,108) | 2,336 / 855 (6 h: 14,581 / 5,377), from the measured start and seconds a place |
| the worker's serial work a place (answer 2, A1) | 54 s [m, fit] | 29 to 36 s [m] |
| A2's request times | write 7 to 11 s, check 15 s, look 6 to 30 s | write 4 to 11 s, check 15 to 17 s, look 6 to 8 s [m] |
| 3.3, like places out of reach | "at any setting" | "at the design's widths" (set by the slots); with the look at 7.6 s only quick checks move, 2.36 to 2.95 |
| answer 4, the field designs joined | 1.5 to 6 at 3,000 | 1.7 to 7.7 |
| section 8, efficiency | 5 to 36 for the kit; 2 to 11 after the field designs | 3 to 24 as built; 2 to 14 after the field designs |
| D241 | (g) chosen | open for the owner: the paragraph "Read again" says what the figures say for each and which sentence of the method decides |
| D243, D249 | the count first | the count done: four units or more possible on 36 of 57 large jobs (trusting) and 8 of 57 (cautious); a piece over half on 4 and 39 of 57; the nine hour-long jobs 0 and 9 of 9 |

What the figures now say: the joined kit computes ahead of units on three kinds at both lengths and level on like
places; units pay only under the trusting reading. By notes 2.3 with section 5 against 4.2 the choice no longer
follows on the figures; it turns on which reading a head's seams make true (D249 row 2) and whether 50 requests are
served as 50. The hypothesis's form check prints ok after the change.
