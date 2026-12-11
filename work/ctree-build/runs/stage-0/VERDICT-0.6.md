# Verdict 0.6: stage 0 of the session tree build, count by count

Piece 0.6 (kind analyse; Opus, high). Brief: `~/ctree-build/briefs/0.6-verdict.md`. Bilal's words
(`handover/context-tree-build-2026-12-02/01-plan/CONTEXT-TREE-PIPELINE-BRIEF-2026-12-02.md`) were read; they outrank
this file, and nothing here disagrees with them ("each later piece starts only if the count before it does not refute
its part", brief line 133).

Line references: **plan** = `01-plan/CONTEXT-TREE-BUILD-PLAN.md`; **D** = the second design
`03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`; **A** = the architecture
`03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md` (all under `~/ctree-build/repo/handover/context-tree-build-2026-12-02/`).
Run record: `~/ctree-build/out-run/RUN-0.5.md`, section "Final (all groups)" only. Counts files under
`~/ctree-build/out-run/`: `reader/counts.json` (counts 1, 2, 7, D11, catalog p), `replay/<group>/replay-counts.json`
and `replay-needs.jsonl` (count 3, catalog c), `names/*.json` (counts 4, 5), `routing.json` (count 6).

Marks: **[m]** measured, with file and field; **[c]** computed here, formula shown; **[h]** hypothesis.
Code: the 3 Dec steps (reader, routing, E-nomap, replay A-twin) ran after the review's repairs (`51e0cefe`); later steps on
`bd03bc09` or `2ca29b30`, which differ only by a code move in `maps/core.py` (RUN-0.5 section 6). Nothing was run in
Docker for this verdict; three small read-only tallies over the files above were made in the scratchpad
(`/private/tmp/claude-501/s/667077742420/scratchpad/{sum3,sumdel,needs,cat,selfuse}.py`); what each computes is stated
where it is used.

## 1. The answer

1. **Stage 1 is built, with one cut.** 1.1a, 1.1b, 1.4 and 1.5 are built as planned; 1.2 is built without the check of
   names. No row of the plan's table stops the lookup or the hook.
2. **The lookup stays because reach and shared names find a lot that the file's own path does not.** Of 6,597 things
   sessions fetched again, the path alone would have brought 1,141; the other routes brought at least 2,046 more.
   The share of deliveries never used (0.74 at best) is about what the same rule says of files sessions chose to read
   themselves (0.69), so stage 0 cannot decide that clause; the trial (1.7) must.
3. **The check of names goes because names that did not exist are rare:** 26 to 95 acts in 75,830 calls, while the
   check would have flagged 9,233 acts that worked.
4. **Stage 3 is built, shrunk.** Nearly all calls are made by sessions that are not short workers (0.97) and windows
   are not mostly live (at most 0.39 referred to again). But on the meter the routing test does no better than the
   fixed line in main sessions, so 3a keeps the line and 3b is not built. The lookup brings almost no catalog item
   (c = 0 for 71 of 101 used items), so the catalog cut leaves 3a.2.
5. **Limits:** these are this Mac's 732 transcripts, 92 % of the counted needs from other organisations' repositories,
   not Bilal's 5,545; one commit per transcript; 75 of 357 (repository, commit) pairs unmapped. Every share below is
   given with its unknowns counted both ways.

## 2. Count by count

"Holds" = the refutation condition is not met; "refuted" = it is met; "not decided" = the result lies inside its unknown
band or the instrument cannot tell. The plan's table is plan lines 122-131.

| count | refutation condition (line) | result, with its unknown band | verdict | what it changes (plan line) |
|---|---|---|---|---|
| (3) access path: beyond the place key | "reach and shared identifiers bring little beyond the place key" (D 1139-1140; D 445-446) | place 1,141 of 6,597 counted needs = 0.173, no unknowns; brought by reach, names or a handle where the place key did not: 2,046 true, 2,355 false, 2,196 unknown = 0.310 to 0.643 (rarity 0.03); 0.222 to 0.629 (rarity 0.001); reach alone adds at least 585 (1,726 against 1,141) | **holds** | none: plan 124 is not triggered by this clause |
| (3) access path: unused deliveries | "deliveries go mostly unused at every budget" (D 1140; D5, D 523-524; plan 124) | unused share by count 0.737 to 0.805 for the place key, 0.885 to 0.977 with all routes; by tokens 0.620 to 0.727 and 0.833 to 0.965. The same "used" rule applied to the sessions' own Read results: 0.688 never named again (0.646 by tokens) | **not decided** for the place key (inside the instrument's own floor); **refuted** for shared identifiers as replayed (no score floor, whole items) | plan 124 not triggered as a whole. The identifier route keeps D5 point 1's form: non-binding candidates as headlines only (1.1a, 1.2). Settled by 1.7 (plan 151, 160) |
| (3) needs no route brings | "the share of needs that share neither identifier nor place with their entry is large" (D 447-448) | all routes false 1,214 of 6,597; with unknowns and the outside-store reach counted both ways: 648 to 3,410 = 0.098 to 0.517 | **not decided** | none in the plan's table; it is the ranker slot's ground (J11, stage 4) |
| (3) store handles | "prose, template and intent handles add nothing beyond names" (plan 125) | error template: brings all 787 repeated errors, by construction; command context 109 of 787. Beyond the name routes the handles add 23 to 173 of 787 at rarity 0.001, at most 4 at 0.03. Prose and intent: not replayable | **not decided** (template not "nothing" at the starting rarity; prose and intent not countable) | plan 125 not triggered: 1.4 as planned (plan 148) |
| (1) composition | "most of a full window is referred to again by later calls" (D 192-193); "little dead weight in the windows of sessions that run long" (D 1137-1138) | long sessions: referred to again 0.035, dead 0.162, unsplit `other` 0.358. Counting all of `other` as referred to again: at most 0.393 (main 0.385, helpers 0.396) | **holds** (not mostly live, even at the band's top) | plan 126 not triggered: 1.2 keeps D6's read cut (plan 146) |
| (2) working set | "the working set of an act is close to the whole window for the kinds of session that run long" (D 193-194) | 551 call types, none with any act at or over half the window | **holds** | none |
| D11's share | "nearly all calls are made by short workers whose windows hold little dead weight" (D 969-972; plan 127) | calls made by sessions other than short workers (at most 30 calls): 0.972; at most 10 calls: 0.999; at most 100 calls: 0.738 | **holds** | plan 127 not triggered: stage 3 is built |
| (4) names | "names that did not exist are rare" (plan 128; D5 point 4, D 470-472) | 26 acts flagged and failing as not found (bash 17 of 34,299 checked, file 9 of 2,824); the transcripts' own not-found sign over all acts, no map needed: 95. So 0.034 to 0.125 per 100 calls. Would-be false flags (flagged, yet the call worked): 9,233 | **refuted** for paths; symbols in edits and cited entries not counted | plan 128: the check of names leaves 1.2 |
| (5) reach widths | "reach sets from the map are so wide that nearly every entry is within reach of nearly every act" (D 446-447; plan 129) | 629 known places: none at or over half the map's files, 1 at 0.25, 11 at 0.10, 27 at 0.05; exposed share at 0.10: none. 774 places unknown: with all of them counted wide, at most 0.55 of places | **holds** (narrow; "nearly every" not reached even at the band's top) | plan 129 not triggered: no inner-node filters in 1.1a |
| (6) routing | "a replay of recorded sessions shows the test choosing no better than a fixed line" (D 724; J1's refutation, plan 130) | on the meter, which rules (D8 point 3), main sessions: the test with the meter's cache price is 1.8 % below the line, the test as D8 writes it (0.01) 39 % above. Helpers: 15.8 % below the line in total, but worse in 249 files and better in 203 of 559. Counted: the test is 30 to 34 % below the line | **refuted** for main sessions; **not decided** for helpers | plan 130: stage 3 keeps the line; 3b is not built; kit v2 keeps rule 10 and reports tokens |
| section 7's c | "the counts give c near zero for most items" (A 590-591; plan 131) | 101 of 1,522 catalog items were ever used; of them 71 have c = 0, 79 under 0.1, 8 at 0.5 or more; c over all 16,799 uses 0.139 | **refuted** | plan 131: the catalog stays near today's size; the catalog cut leaves 3a.2 |
| (7) the first design's counts | none of its own; sizes | main sessions: start 40,903 tokens (median), 16 calls to the first state change (p90 27), price of a start 1.76 M; first-call mistakes 4.13 per 100 calls against 2.60 later | sizes only | the line's constants (section 3) |

### The figures behind the table, with their sources

**(3) beyond the place key.** [m] `replay/<group>/replay-counts.json`, `counted.all.routes`, summed over the five groups
(E-nomap, A-twin, B-kit, C-workrc, D-fomi; RUN-0.5 section 3 "Count 3"). `place`: true 1,141, false 5,456, unknown 0.
`beyond_place@0.03`: 2,046 / 2,355 / 2,196; `@0.001`: 1,462 / 2,450 / 2,685. `place+reach`: 1,726 / 1,955 / 2,916.
[c] share = true / 6,597 (low) and (true + unknown) / 6,597 (high). Repeated errors (787) are brought by the
template and by the identifier route by construction (NOTES-0.3a, "Repair of B2-B4", B3), so the same comparison on
reads again only: place 1,091 of 5,810 = 0.188; beyond the place key at rarity 0.001: 725 to 3,410 = 0.125 to 0.587;
reach alone adds at least 576 (1,667 against 1,091). On every variant the routes other than the place key add at least
half as much again as the place key brings, so "little beyond" is not met.

**(3) unused deliveries.** [m] `replay-counts.json`, `deliveries.<config>`, `delivered` and `used` summed over groups
(RUN-0.5 section 3 "unused share per budget"). Place key: 0.805 (500 tokens), 0.766 (1,000), 0.748 (2,500), 0.737 (no
budget); by tokens 0.727, 0.684, 0.676, 0.620. All routes, every rarity and budget: 0.885 to 0.977; by tokens 0.833 to
0.965. Small groups lie below half for the place key with no budget (A-twin 30 used of 59, E-nomap 19 of 35); every
group over 400 deliveries lies above 0.63.
[c] **The instrument's own floor.** The replay calls a delivery used only if a later act of the same window names its
file (NOTES-0.3a, choice 12). Applied to what sessions fetched themselves: for every successful Read act in
`reader/calls.jsonl`, whether a later act of the same transcript file and the same window (0.2's rule: a call under
half the previous window starts a new one) carries the same path in its `keys`. Result: 3,521 own Read results, 1,099
named again, **0.688 never named again** (0.646 by result tokens; main sessions alone 0.598). So by this rule even the
files a session chose to read are mostly "unused". The place key's deliveries (0.737; by tokens 0.620) sit within a few
points of that floor, on either side of it, and the instrument cannot tell an unused delivery from one used without its
path being typed again: not decided. The identifier routes (0.885 to 0.977) lie far above the floor at every rarity and
budget: as replayed, with every positive score a candidate (review S6) and whole items, they are mostly unused beyond
what the rule's bias explains.

**(3) needs no route brings.** [m] `all@0.03` false 1,214, unknown 2,196. The replay files every place it cannot place
in a git work tree in the outside store, where reach is false by rule (`counts/replay.py`, `Maps.place`); this includes
the 51 fomi worktrees that no longer exist, so 1,321 counted needs outside any repository (`in_repo` false) may hide
unknowns. [c] from `replay-needs.jsonl` (counted = scope not `window` and changed not true), with reach false turned
unknown for those 1,321: all routes false 648, unknown 2,762. Band 648 / 6,597 = 0.098 to 3,410 / 6,597 = 0.517.

**(3) store handles.** [m] `counted.error-again.routes`: `tmpl` 787 / 0 / 0; `ctx` 109 / 678 / 0;
`place+reach+ids@0.001` 614 / 23 / 150; `@0.03` 783 / 0 / 4. [c] what handles add beyond names = the needs the name
routes leave false (low) or false or unknown (high): 23 to 173 at 0.001, 0 to 4 at 0.03. `handles.note` in each
`replay-counts.json` states the construction. Prose and intent handles are written by the solving agent and absent
from transcripts (NOTES-0.3a, "Not covered").

**(1) composition.** [m] `reader/counts.json`, `count1_composition.<group>.token_share`. Long sessions (71,321 calls):
catalog 0.137, packet 0.002, again 0.035, dead 0.162, own 0.305, other 0.358; dead per call median 0.147, p90 0.281.
Main: again 0.027, dead 0.129, other 0.358. Helpers: again 0.051, dead 0.222, other 0.345. [c] upper bound of "referred
to again" = again + other (every unattributed token counted live). To pass half the window with all of `other` live,
"again" would have to be four times what the path rule sees (0.142 against 0.035).

**D11.** [m] `reader/counts.json`, `d11_share`, `share_of_calls_by_others`: 0.9718 (at most 30 calls, the headline),
0.9988 (10), 0.7382 (100); 173 jobs.

**(4) names.** [m] `names/*.json` summed (RUN-0.5 section 3 "Count 4"). Read as `missing|notfound` (review S10): bash 17,
file 9. `notfound_by_result` (all acts, no map needed): bash 72, file 23, path 0. `missing|other`: bash 8,941, file 292.
[c] 26 / 75,830 × 100 = 0.034 and 95 / 75,830 × 100 = 0.125 per 100 calls with acts. Acts that had no map or could not
be placed in a repository fall under `outside` or are not checked; the not-found sign needs neither, so 95 bounds them
too. Against all mistakes (4.13 per 100 calls in the first calls, 2.60 later; `count7_mistakes_per_100_calls`), names
that did not exist are at most about one in twenty.

**(5) reach widths.** [m] `names/*.json`, `reach_5` (RUN-0.5 section 3 "Count 5"): `places` distinct 1,403, known 629,
absent from the map 630, unknown language 144; `users_share.ge_0.5` 0, `ge_0.25` 1, `ge_0.1` 11, `ge_0.05` 27;
`exposed_share.ge_0.1` 0. Per folder (p50 / p90 / max users): kit folder (B-kit-1) 224 / 373 / 1,177 with share at most
0.14; work-rc 1 / 17 / 586; fomi 3 / 32 / 356. [c] wide at 0.5 with all unknown places counted wide: (0 + 774) /
1,403 = 0.55, short of "nearly every".
Also measured, with no row of its own in the plan: co-use not adjacent in the map's order 2,016 of 2,732 pairs (0.74),
not adjacent in order or links 967 (0.35); pairs read together again in a later job 4 of 2,732, per folder (5c). [h]
On this corpus what is read together does not repeat across jobs, so a memory of co-reads would have little to go by.

**(6) routing.** [m] `routing.json`, `routing_6.totals` (meter cost) and `paired_files`. Main: line 656.8 M, `test_meter10`
645.0 M, `test_meter` 912.9 M, `test` 774.8 M, `test_est` 749.1 M, stay 1,971.6 M. Helpers: line 955.9 M, `test_meter10`
804.7 M, `test_meter` 1,016.5 M, `test` 967.3 M, `test_est` 922.8 M, stay 1,217.8 M. Counted, main: line 3,232.9 M, test
2,146.9 M; helpers: 4,214.7 M and 2,976.4 M. Paired files on the meter, `test_meter10` against the line: main better 44,
equal 69, worse 21; helpers 203 / 107 / 249. [c] (645.0 − 656.8) / 656.8 = −1.8 %; (912.9 − 656.8) / 656.8 = +39 %;
helpers (804.7 − 955.9) / 955.9 = −15.8 %. The replay reproduces the real meter only to about 1 to 1.5 % (NOTES-0.3b,
count 6), and it favours every replacing policy (the successor is given exactly the working set it needs; `other`
counts as dead weight). The price-corrected test and the line replace about equally often in main sessions (747 and
736 fresh starts), so that bias does not separate them; −1.8 % is "no better" within the replay's error.

**Section 7's c.** [m] `replay/<group>/replay-catalog.jsonl` (`uses`, `brought` per item) merged by kind and name over
the five groups; `replay-counts.json` `catalog` summed: tools c 0.146 (15,867 uses), skills 0.100 (70), agents 0 (454),
MCP servers 0 (407), instruction files 1 use. [m] `reader/counts.json` `catalog_p`: of 2,390 (group, item) rows, 2,254
were never used (p = 0) and 11 have p at 0.5 or more.

## 3. The starting sizes

| size | start | basis |
|---|---|---|
| **delivery budget** (D5 point 6; J6) | the platform's ceiling of 10,000 characters per delivery, about 2,500 tokens at 0.2's characters // 4, held below it only by the hook's own framing; D10 moves it from there. Not the store's 2,000 characters that J6 names as a starting point | [m] budget rows: the place key brings 0.056 of counted needs at 500 tokens and 0.134 at 2,500; all routes (rarity 0.001) 0.189 to 0.760 and 0.316 to 0.779. The unused share does not fall at the smaller budget (place 0.805 at 500, 0.748 at 2,500). Smaller is worse on both readings, so the largest allowed setting is the start |
| **what fills it** (D4 point 5; D5 point 1) | binding entries whole; every other candidate as a headline (one line), the identifier route included | [m] the identifier route as whole items is unused 0.885 to 0.977 against the instrument's floor of 0.688; a headline costs a line when unused. This is D5 point 1 as written, not a new rule |
| **rarity for shared identifiers** (D4 point 2) | 0.001 of the store's entries, with D4's floor of one (an identifier listed by one entry is always rare) | [m] no budget: unused 0.887 at 0.001 against 0.977 at 0.03, while the needs brought (low bound) fall only from 0.463 to 0.376. The score floor of D4 point 2 was not replayed (review S6): it starts as an unset set point under D10, read from 1.7 |
| **reach** (D4 point 2) | one hop: the files that use the entry's file by any of the map's five stored link kinds, as replayed | [m] count 5: no known place has users over half the map's files; 98 % are under a tenth |
| **reach filters** (D4 point 4, the inner-node filters) | none in 1.1a | [m] count 5 above; plan 129 not triggered. Their space is set when they are built, from a measured false-positive rate, not now |
| **catalog items** (A section 7) | today's catalog, unchanged | [m] c = 0 for 71 of 101 used items (plan 131). Membership by section 7's rule cannot be computed: h is only a floor (review S5), and with h at its floor no item ever earns a place. The 2,254 never-used rows are listed in `reader/counts.json` for when h is measured |
| **the line** that 3a keeps (D8 point 6; the first design's W* = F + sqrt(2Rg)) | main 133,532 tokens; helpers 128,708 tokens | [m] `routing.json` `constants`: main F 40,903, R 1,739,525, g 2,466.3; helpers F 41,763, R 1,728,932, g 2,186.1. [c] 40,903 + sqrt(2 × 1,739,525 × 2,466.3) = 133,532 |

## 4. The pieces of stages 1 to 3

| piece (plan line) | decision | why, and what it takes from stage 0 |
|---|---|---|
| 1.0 probe (143) | done (`~/ctree-build/probe-1.0.md`) | |
| **1.1a** lookup, first half (144) | **built as planned** | plan 124 and 129 not triggered. Inputs: reach one hop over the five link kinds; rarity 0.001 with the floor of one; identifier candidates labelled as hints and packed as headlines; no inner-node filters; the check of each candidate as planned |
| **1.1b** lookup, second half (145) | **built as planned** | the outcome log is the instrument that settles the unused-share clause; nothing in stage 0 changes the score, the cut, the pack or the slot |
| **1.2** the hook (146) | **shrunk: no check of names** | plan 128. Left out: the check of names (D5 point 4) and, with it, refusing a call because it names something that does not exist (that part of D5 point 2). Kept: the act's features, delivery, refusal of a binding a program can check, the read cut to the place (D6; plan 126 not triggered), the read-event log, the manifest |
| 1.3 map refresh (147) | done (`ct-map-refresh`, landed `2ca29b30`) | |
| **1.4** store's read side (148) | **built as planned** (word index and abstention included) | plan 125 not triggered: the template adds 23 to 173 of 787 repeated errors beyond names at the starting rarity, and prose and intent could not be counted. The trial is the first place a prose handle can be counted |
| **1.5** the trial's task and hand-made store (149) | **built as planned** | Suggested repository [h]: `harness-engineering-kit`: Bilal's kind of work and the only such repository with every commit mapped (22 of 22 pairs). Its folder holds 119 counted needs (`replay/B-kit/replay-needs.jsonl`, files under `-Users-eash-Repos-harness-engineering-kit`; reach true 15). The `harness-engineering` folder has more (297) but 24 of its 27 commits are absent from the kit clone. Twin-ai has 20 |
| 1.6 trial (150) | as planned (4 sessions) | |
| 1.7 trial counts (151) | as planned, one reading added to its brief | report "deliveries used" beside the same rule's floor on the session's own reads (0.688 here), so the unused-share clause is read like for like |
| 1.8 verdict (152) | as planned | it decides stage 2 (plan 156-161) |
| stage 2 (175-182) | **unchanged by stage 0** | no stage 0 row bears on the write path; its gate is 1.8 |
| **3a.1** routing test, hand-over, backstop (200) | **shrunk: no routing test** | plan 130. Kept: the hand-over to a fresh window with its packet, and the line at the sizes in section 3 as the trigger and backstop, compaction blocked |
| **3a.2** upkeep, set points, catalog, promotion (201) | **shrunk: no catalog cut** | plan 131. Kept: upkeep (D9), set points (D10, S9), promotion |
| 3a.3 to 3a.6 (202-205) | **shrunk: the routing arm goes** | [c] with no routing test built, the arms are stock, an earlier compaction and the line: 2 jobs × 3 arms × 2 runs = 12 sessions in 3a.4 instead of 16 |
| **3b** inside kit v2 (plan 210-214) | **not built** | plan 130, on the main sessions. For kit v2's workers (helpers) count 6 is not decided; 3b's own planned replay of how often the two rules disagree (run, 1.55 M) is what would settle it, once kit v2's dispatcher and ledger exist |

## 5. What the corpus and the counts do not cover

**The corpus.** 732 transcript files on this Mac, read 2026-12-03T17:40:54Z (0.2: 79,567 calls; 173 main sessions by
0.2's count, 559 helper files in count 6), against the 5,545 files of Bilal's PC that the plan names (plan line 39).
Of the 6,597 counted needs, 6,100 come from two other organisations' repositories (work-rc 2,134, fomi 3,966), and
416 from Bilal's kind of work (`harness-engineering` 297, `harness-engineering-kit` 119). Most of the calls are
Sonnet-class helpers doing application work (fomi alone has 377 helper transcripts). So the results describe how
these sessions behaved; they say nothing measured about long Opus research or planning sessions like Bilal's, and
per-group values differ (the place key's unused share with no budget runs from 0.46 in E-nomap and 0.49 in A-twin, both small, to 0.76 in fomi;
the kit folder's reach is wider than the others').

**What each count does not see, and which way that pushes it.**
- **The unsplit `other` share** (0.358 of long windows). Count 1: either way; the "at most 0.393 referred to again"
  bound already counts all of it live. Count 6: counted as dead weight, which favours replacing.
- **References only by exact path or URL.** A file used in reasoning, or named only in the model's text, is not seen.
  This makes the route shares lower bounds, the unused share and the dead share upper bounds. Its size, measured on
  the sessions' own reads: 0.688 never named again. That is why the place key's unused share is not decided.
- **Prose and intent handles** cannot be replayed (no entries exist in transcripts): the handles row stays open.
- **The error template brings repeated errors by construction**, and so does the identifier route (the template's
  words are the act's features once it fails); the reads-again-only figures above leave them out.
- **One commit per transcript** (the user's decision of 4 Dec): count 4 leans high (late-made files show as missing;
  measured on Twin-ai, `exists` 157 to 153, `made` 17 to 21, `missing|notfound` 0 in both); count 5 places a late-made
  file as absent. Neither moves a verdict: count 4's bound comes from the transcripts' own not-found sign.
- **D8's price of dead weight (0.01) against the meter's cache-read price (0.1).** Both were run. The design's figure
  makes the test 39 % worse than the line on the meter in main sessions; the price makes it a tie. The design text
  should read 0.1 (NOTES-0.3b, choice 5).
- **Count 6 gives every policy the same working set** (the oracle S and m): the price of a successor re-learning
  what it lacks is not in the numbers. This favours every replacing policy; it does not separate the test from the
  line where they replace equally often.
- **Unmapped pairs, unknowns never zeros.** 75 of 357 pairs: 51 fomi pairs whose worktree folders are gone, 24
  `harness-engineering` commits absent from the kit clone. Not explained by the files: 4 more `MapUnavailable` in
  B-kit-0 and B-kit-1; fomi's 173 maps opened against 180 mappable pairs. The replay counts every path it cannot place
  in a git work tree as outside all repositories (`resolve:unknown` 31,776 tallies), so gone worktrees show as
  "no reach" rather than unknown; the both-ways bands above (0.098 to 0.517 for needs no route brings) count them.
  Count 4's `outside` holds the same paths; its bound of 95 needs no map.
- **h is a floor**, and unknown for tools, agents and MCP servers (review S5): T0 membership is not read from it.
- **Catalog items are only what attachments list**: built-in tools and the platform's system text are not items.
- **First-call mistakes are already above later ones** on this corpus (4.13 against 2.60 per 100 calls, before any
  cut), so section 7's other clause ("the cut raises first-call mistakes above later calls", A 589-590) can only be
  read as a before-and-after change, not as stated.
- **Identifier route**: every positive score counted, entries listed under all their identifiers (review S6), budget
  per repository consulted (S9), a multi-file read's tokens given to each need (S8). The route shares are upper bounds.
- **Repeats across jobs (5c) are per folder**, not merged; a job is one folder's session and its helpers.
- Transcripts written after the snapshot are in no count.

**What would settle each open count.**
- *(3) unused deliveries, place key and reach:* 1.7's "deliveries used" from the hook's own log, read beside the same
  rule's floor on the session's own reads; or a reader that also sees paths and names in the model's own text (0.2
  keeps none).
- *(3) needs no route brings:* separating "in no work tree because the folder is gone" from "outside every repository"
  in `resolve`, and maps for the 24 `harness-engineering` commits; the share no key reaches is what the ranker slot
  (J11, stage 4) is for.
- *(3) prose and intent handles:* entries written by sessions (the hand-made store of 1.5, then stage 2's write path);
  1.7 counts deliveries the word index alone brought.
- *(4) symbols in edits and cited entries:* a reader that keeps the symbols of an edit's text; until then that part of
  the check is not built either.
- *(6) helpers:* 3b's planned replay of how often rule 10 and the routing test disagree, in kit v2's dispatcher.
- *Section 7's membership:* h beyond its floor, from the record of misses per item (the outcome log from stage 1 on).

DONE 2026-12-05T10:58:37Z
