# Hand-back of part P2: the worker, the text it is given, the models (D133 to D138)

Session P2 (Fable, effort max), 10 December 2026. Files: `PART-2.md` (six decisions in the frame's form, then the
stage as a whole and the weakest points), `PART-2-BLOCKS.jsonl` (115 lines), this file. Nothing was built, run,
simulated, tried or fetched. No id was taken from the reserve (D160 to D164 are unused).

## 1. The frame's assumptions this part could not keep as written

None is broken outright. Six are refined or strained, and the join should set them against the other parts.

1. **L11, the charge of a request.** The frame has w P + t + 5 o for the first request of an area and
   r P + t + 5 o after. With levels (D135) and warm requests (D136) no place's request writes anything: every
   request is r (P0 + P1 + P2) + t + g (th + a), and each level is charged w times its length once per model and
   per unbroken stretch of use. L11's form stays valid as the upper form when warm requests are switched off.
2. **L12, a second prefix.** A look or a variant that wants its own view costs one more write of the level that
   differs (the group's), not of the whole chain. The fourth breakpoint is the only free one: a place cannot have
   at once a sub-group level, a chained tail and a second view.
3. **L16, "areas in work at once number 1 to 40".** What real work keeps alive is at most p T_L / t groups: 13 at
   p = 4 and 90 s a request. At small widths P4 should take the smaller of the two.
4. **L3, T_L.** Kept as five minutes. The one-hour life is a setting of the person's program; D136 keeps it as the
   other branch (measurement 31).
5. **D126, mechanism 5 (an illustration).** It puts the shared text into the caller's system field. The page
   advises the prompt's blocks for a program other people run, and a different system text misses the cache; D135
   point 2 keeps shared text out of the system field. No value of the frame changes.
6. **Section 7.2.** S2-31 and S5b-22 lie in GROUP-06 (this part's own file), not in GROUP-07 and GROUP-03; both
   are placed in this part's block file under D137. S5a-33 (GROUP-06) is about the plan and is handed to P1.

## 2. What this part hands over, by line

**L7 (to P1).** The map, the tree over it and the summaries are true for the base at the start of a generation,
frozen inside it, updated and rebuilt at its end beside the whole check (D138). A need for text is answered inside
the generation by one widening: the named items, found through the map's index, are appended to the place's tail
with their direct signatures and the place is sent once more; it costs the place one wave. One widening a place a
generation (a parameter); a second need goes to D141. The share of places that need a widening is nu, not known.
A need for the template goes to D130 untouched.

**L11 (to P3 and P4).** Per request, in fresh-input tokens of its model: r (P0 + P1 + P2) + t + g (th + a), with g
between 1 and 5. Levels: P0 2 K to 10 K (the base's: form, conventions, coarse page); P1 0.5 K to 22 K (the job's:
request, template entries of many groups, changed signatures); P2 2 K to 30 K (the group's); all together 2 K to
60 K; tail 0.3 K to 12 K. Each level: w times its length once per model and stretch of use. The order of a
request: L0, L1, L2, the free fourth breakpoint, then the tail (role and order; the place's opened items; the
place's text last). With k places a request the levels' read is divided by k. Effort: per kind of request, the
lowest level at which the charge per landed place is least; start values in D137 point 5. Output cap: per kind,
covering thinking and answer.

**L13 (with P3).** v(x): the share of places whose view of width x lacks something they need; u: the share that
fail for any other cause; q = (1 - v)(1 - u); A(x) the charge of one attempt. (1) The view pays while
-v'(x)/(1 - v(x)) > A'(x)/A(x). (2) M attempts on one view pass with chance (1 - v)(1 - u^M) at best; v is their
ceiling. Attempts lower v only on views drawn by different rules (a second level, L12). Neither curve is
measured (46, 40).

**L14 (to P3).** The rule that assigns: per kind of request, the model and effort with the least
C = W_m [r (levels) + t + g (th + a)] / q plus the looks that model's passing work needs. Weak first only where a
program's check, a build or type check, or a test reaches the place, and when q on the weak model is above the
charge ratio (0.15 to 0.51 for the middle before the strong model, 0.18 to 0.37 for the strong before the
strongest, on the frame's weights); raised one model, once. A second model in a group costs one more write of
its levels. It needs measurements 31, 36, 40 and 42.

**L16 (to P4).** Keep-warm: a level under which a place is queued or awaited is read every T_L less a twentieth;
a level with nothing queued is dropped at once if no use can come, kept while (chance of a use) w > (gap in
lives) r if one may, and never longer than T_L w / r; the base's level at most T_L w / r after a hand-back.
Groups are worked depth first; at most p T_L / t in work at once; under an active limit no new group is started
and those in work are finished. Warm requests (an output cap of a few tokens) write the base's and job's levels,
then all groups' levels at once. P per group: P2 above.

**L20 (to P4), the rules that have to hold without a model's goodwill.**
1. A worker's request holds only text the kit's program composed, and no other program rewrites its start.
2. Every level sent is byte-equal to its registered text, or the request is not sent.
3. Shared text never stands in the system field; the role stands in the tail only.
4. An edit changes only the text of its own place.
5. Every name an edit introduces exists in the map, the given text, the template or the edit itself.
6. Summaries, the index and the standing store are written by programs only; no model-written text enters a
   shared level.
7. A place is widened at most once a generation.
8. The table of model and effort by kind is fixed inside a generation, except for raising a failed place.
9. A stored rule's output is a proposal: it passes the same looks and never reaches the person's files directly.
10. A keep-alive or warm request has an output cap of a few tokens.

**L21 (to P5), the facts D149 has to keep for this part.** Per request: the key of each level and of the tail;
the four token counts with the cache's write and read counts; model, effort, output cap; whether it was answered
and the reason if not; its kind (worker, look, naming, head, warm, keep-alive); the generation; the items it was
given and the items its needs named; whether it was a widening. Per level: tokens, members, x, which request
wrote it, when it was last read. Per generation: the table of model and effort by kind; the floors (count,
charge, time); the differences between the kept map and the rebuilt one. Per stored rule: uses and passes. The
form this stage takes: the cut, the template, the map. The form it gives: a request (blocks with breakpoints,
model, effort, cap, time limit) and an answer of three kinds. What would end each decision is its "Refuted if".

**L22 (with P5).** The standing store's kinds of entry, all under exact keys with the content keys of their
cases: (i) figures per kind of request, model and effort; (ii) counts of needs per kind of place, kind of item
and distance; (iii) stored rules per kind of place and template-entry key; (iv) faults per kind of place; (v) the
read table. Reuse of a stored result is D150's; a stored rule is not a stored result (it is applied anew and
passes the looks).

**To P3 beside the lines.** D142: inside a lane's session M variants can be fork requests at M r W, on the
session's model only. D143: for a kind with many places a small first wave lets a rule be made and replayed
before the rest are fired; the saving is (places left) times the rule's pass share times the charge of a place,
the price one wave for that kind. D141: a second need after a widening is a failure of the view; a remake's
tail is built by the reset form.

## 3. Blocks of other parts' files this part used (for the join to set)

Read whole, by id: S4a-1 (D133), S5a-8 (D133), S7-14 (D134), S7-16 (D134), S4b-9 (D136), S2-25 (D137), S5b-31
(D137), S7-19 (D138; its lot-size law also behind D135's caps), S8b-33 (D138). From their index rows only, and
marked [index] where a sentence leans on them: S4a-10, S5a-20, S5a-21, S5a-22, S2-33, S3b-29, S3b-43 (D133);
S1-11, S1-12, S5a-11, S5b-25 (D134); S3b-12, S3b-16, S5a-2 (D135); S6a-8, S2-10, S2-12, S4b-15, S3b-11, S8a-14,
S2-22 (D136); S4b-7 (D137, through the frame); S8b-28, S5b-14 (D138). Listed by the frame for these decisions
and not used at all: S4a-2, S5a-6, S5a-7, S5a-37 (D133); S1-31, S5a-47 (D134).

## 4. What this part did not open

- Opened at chosen lines, by this session: six platform pages (`plugins_mods_api.md`, `prompt-caching.md`,
  `workflows.md`, `headless.md`, `sub-agents.md`, `costs.md`); the galaxy code's paper, Salmon's thesis, the tree
  code's guide and its 2026 form; CodePlan; PaperQA2; the LRU-K paper; the working-set paper; Sutton and Barto,
  chapter 14. Everything else behind the 115 blocks stands as [account].
- Extracted and then not read, for the window's sake: the chromatin reviews, the repertoire paper (mayer2015),
  the pinch text, `research-tree/build/ROUTER.md` (the weights are taken from the frame), Rasch and Born, Burak
  and Fiete, O'Reilly and McClelland. So S8a-17 to S8a-23, S8b-32, S6b-1 to S6b-4, S8b-4 and the dentate blocks
  are accounts here, though their carriers opened them.
- Not opened at all: the reference page for mods (output cap, hook time limit), the API's pages (least cacheable
  length, the two write rates), Wei 2015 and Comer 1979 (S8b-8, S7-27: account only by their carriers too), the
  eight partial accounts, `docs/program/learning/` (no decision here designs or judges a trained model),
  `harness-kit-v2/ARCHITECTURE.md`, `T/LISTS-*.md`, the carrying sessions' hand-backs, `TRANSFER.md` itself.
- Of v3: the blocks D111, D112, D114, D121 and D122 were read whole; its sections 7 to 15 were not.

## 5. This part's measurements, by their numbers in the transfer record's section 5

- 2: the output cap's default and ceiling, a hook's time limit, the least cacheable length. Decides whether a
  head fits one answer and which levels are too short to cache.
- 11: the tree over the map as it stands (fan-outs, the list per level, items used from outside per node, items
  with very many users). Decides the added levels and the budget of a summary.
- 14: the shares of the kinds of content. Sizes D134's opening by kind.
- 21: the read table: need against distance as a power, reads inside against across a group, the overlap of read
  sets, the share explained by kind. Decides the budget per level and nearness against kind.
- 23, 60: whether kinds recur and counted use forecasts later use; where a stored rule and a request cross.
- 24: a replay of a past job's uses of levels against the keep-alive rule (an estimate, not a test).
- 28: the fault per increment of the map's updater, by planted changes.
- 31: the weights of the four kinds of token and of the two writes, per model. Every threshold of D134 to D137.
- 32, with one case added: sharing between bare completions; the lapse; several first requests at once; and
  whether a request cut at its output cap writes the cache. Decides D133's form and D136's warm requests.
- 33: how many bare completions run at once and in a minute. Decides between D133's choice and its other branch.
- 34: the instrument (four counts per request), which D133 point 3 builds in.
- 36: request time per kind; thinking tokens and time per effort level; the time to read a level.
- 38: the tokens of a lean subagent's start (the other branch).
- 40, 42: pass share per kind, model, effort and try; what each look misses. The whole table of D137.
- 45: single requests against a subagent on the same places.
- 46: needs and failures traced to the view against its width; tokens given and never read; the least strength
  for a judging step. The two curves of L13.
- 59: what a new cut costs in levels written again.

## 6. Count of blocks by state

used 78; weighed 29; fails 4; waits 4; outside 0; all 115. Of the weighed, 6 are another part's matter and carry
its decision's id (S4a-17 for D127; S5a-33 for D130; S8b-13, S8b-16, S2-28, S7-30 for D150) or are noted "also
for" another part beside this part's own id.

## 7. Weakest points (the full list closes PART-2.md)

Two weights and the thinking tokens per effort level are unmeasured, and every break-even here moves with them.
Cache sharing between bare completions, their number at once, and a capped request's write are read or inferred,
never tried. The view's first rule opens widely without the curve that would bound it from above. A worker's
silent misses are invisible to this stage. The stored rule rests on one textbook passage, one exported workflow
and the looks.

DONE P2 decisions=6 blocks=115
