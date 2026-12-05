# Piece 1.1b: the lookup, second half (J9 step 5)

Code: `lookup/deliver.py`. Tests run in `ctree-counts:1`, network off, on hand-made fixtures only. Line references:
**A** = the architecture `03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md`, **D** = the second design, **KS** = the
knowledge store design, **V** = `~/ctree-build/VERDICT-0.6.md`, **PD** = the ranker's `PIPELINE-DETAIL-2026-12-01.md`.

## The call (what 1.2 calls and gets)

`deliver(lookup, *, budget_chars=10000, slot=None, log=None, session=None, scrubber=None, calls_left=None) -> Pack`
(the first four fixed by the brief; the last three added).
- `lookup`: 1.1a's `Lookup`. `slot`: J11's slot (below) or None. `log`: a path; the record is appended as one JSON line.
  `session`: the session's id, kept in the record. `scrubber`: pass the one given to `lookup` (default: from the process
  environment only; the root's `.env` files are not known here). `calls_left`: J10's m (unknown: 1).
- `Pack(text, items, outcome, overflow, left)`. `text`: what enters the window, at most `budget_chars`, "" when nothing
  fits or nothing was found. `items`: `Item(id, what, form, chars)` per delivered id in the text's order, `form` 'whole'
  or 'headline', `chars` its lines plus the newline before them; ids are raw (they match the manifest). `outcome`: the
  record. `overflow`: `(id, text)` of binding entries that did not fit whole, for the hook's next delivery. `left`: ids
  of other candidates the budget left out.
- `Slot`: `slot(question, candidates) -> [chance] | None`, one chance in [0, 1] per candidate in order; None = not
  admitted for this kind of question. Also exported: `untrained(cands)`, `worth(p, tokens, calls_left)`, `whole(c)`,
  `headline(c)`, `BUDGET_CHARS`, `MISS_TOKENS`.

## The score (J9 step 5; J11 "the untrained path fills the same interface with its score")

The untrained score of a non-binding candidate is rank fusion over its features taken as channels, each ranked among
this lookup's non-binding candidates, summed 1 / (60 + rank): entries by `exact` (1 when brought by place, area, reach,
met before or an exact handle other than `tmpl`), `ident_score` and `coverage`; spans by `E, L, H, G, P`. The fusion is
mb-CHAN's own (`filefind.channels.channel_ranks`, `rrf`; RRF_K 60, ties share the mean rank, 0 is not in a channel),
so entries and spans share one scale. It orders and is logged; it is not a chance (KS T-03: rank scores are no
confidence). Binding entries get no score (`score: null` in the record).

## The cut (J10)

- Binding entries: whole and first, in 1.1a's order, never scored, never sent to the slot, never cut. One that does
  not fit whole goes to `overflow` whole, and no headline is sent while one waits.
- Others: one headline each (V section 3, D5 point 1), in order of distance (place, neighbour, beyond; D4 point 5,
  D5 point 5) and then of value (the slot's chance when admitted, else the untrained score), while the budget holds.
  A headline that does not fit is left and the next is tried. The last line counts what was left, per distance.
- J10's rule p·M ≥ t·w is applied only where p is a chance, that is when the slot is admitted (A J10 choice: with the
  slot empty "the untrained path keeps D4's floor and budget as set points"). M = `MISS_TOKENS` = 1,908 (C, P count 3;
  an entry's h is unmeasured, so C, its floor), t = the headline's characters // 4, w = m counted (`calls_left`, 1 when
  unknown: P7's form). A candidate it rejects is logged as `cut`.
- The score floor is D4 point 2's floor, which 1.1a applies to the identifier score (`iface.SCORE_FLOOR`). **Starting
  value: unset** (None: every candidate passes). **Step** (D10 point 4, written down, not built): moved only between
  jobs, from 1.7's and later outcome logs, by one decile of the logged scores of offered candidates per move, toward
  where unused deliveries (size × calls left) and misses (read or worked out again) cost the same; no move while the
  two differ by less than the spread of two runs of the untrained path on the same task (dead band, J11's bound reused
  so that no number is chosen). The budget is the same pair's other set point: starts at 10,000 (V section 3), moves by
  the same rule. D10 point 5's brake is the budget filled in order: the record's `brake` is the value of the last
  headline sent when something was left.

## The pack's form

```
[session tree] <kind> at <path>
## <kind> <id>: <claim> [labels]          (binding, whole: claim, body, "not when:" lines)
- <kind> <id>: <claim> [labels] (<file>)  (an entry's headline)
- code <path#kind:symbol> [labels]        (a span's headline: its stable id)
+ N more not shown (place a, neighbour b, beyond c); ask the store by place or id
+ N binding entries continue in the next delivery
```
Every line passes the scrubber before it is measured (a scrubbed line can be longer: `api_key=ab01` becomes
`api_key=<secret>`). Room for the last line is kept from the start.

## The slot (J11)

Empty in stage 1 (no trained ranker). It gets the question and the non-binding candidates only. Its answer is used only
when it is one finite chance in [0, 1] per candidate; otherwise the untrained path serves and the record says why:
`not admitted` (it returned None: admission is per kind, J11), `failed: <error class>`, `bad output`. The untrained
score is computed and logged in every case, so the log can score both paths (J11 "at use, per repository").

## The outcome log's record (one JSON line per delivery)

`v` (1), `id` (sha256 of the record, 16 hex), `time` (the act's, UTC), `session`, `kind`, `path`, `range`, `places`,
`budget_chars`, `chars` (of the text), `text_sha256`, `set_points` (`budget_chars`, `score_floor`, `rarity`),
`scorer` (`untrained` or `slot`), `slot` (why not, or null), `calls_left`, `margin` (KS 4.1 step 4c: top coverage minus
the second among non-binding entries), `brake`, `dropped` ([id, reason] from the check), and `offered`: one row per
binding and other candidate with `id`, `what`, `file`, `hash` (a span's content hash), `routes`, `distance`, `labels`,
`features`, `score`, `chance`, `form` (`whole`, `headline`, `overflow`, `left`, `cut`) and `chars`. Enough to tell later
whether a delivery was used: the session, the act's time, and each item's file, id and span hash, matched against the
session's later acts (1.7). Ids, files, labels and reasons are scrubbed in the record. The query text is not kept.

## Tests (24 new, 49 in `lookup/`, in `ctree-counts:1`, network off)

`test_deliver_iface.py` 5 (ct-deliver-iface), `test_deliver.py` 18 and `test_deliver_lookup.py` 1 (ct-lookup-b, the
last over a real `lookup()` on 1.1a's hand-made repository). Each failed first (collection error: module or names
missing); the budget test also caught a real overrun in the first draft (the last line's room was too small when every
binding entry fitted and no headline did). Plausible wrong versions, one mutation each of `deliver.py`, failures of
`test_deliver.py` out of 18: a binding entry that does not fit sent as a headline 2; a binding entry truncated to fit 2;
a headline measured before it is scrubbed 2; no scrub at pack time 2; the slot's chances not range-checked 3; the slot's
errors not caught 1; the slot shown binding entries 1; order without distance 1; J10's rule without residence 1;
headlines stopping at the first that does not fit 1.

## Choices (where the design is silent)

1. *One scale for entries and spans* (D5 point 1 "in order of score"; J10 "one cost rule for entries and code"): rank
   fusion over features, as above. KS 4.1 step 3's lexicographic order for entries is approximated, not kept: an exact
   hit and coverage are separate channels.
2. *KS θ_lead, θ_cand, μ* (KS 4.2; left to 1.1b by 1.1a): not applied as cuts. They were to be calibrated on a seed
   (KS-4) that does not exist here; V section 3 puts every non-binding candidate on as a headline, and the floor is
   unset. The margin is logged so 1.7 can read it.
3. *Distance before score* (D4 point 5 "whole at the act's place, headlines at the map's neighbours, counts beyond",
   read with V section 3's "every other candidate as a headline"): beyond-distance candidates are headlines too, after
   the nearer ones; only what does not fit is counted.
4. *Binding over the budget* (J9 step 4 "nothing ranks them away" against the platform's 10,000-character cap, PD P8):
   neither is broken; the excess goes to `overflow`, whole, for the hook. A single binding entry longer than the budget
   can never be delivered in one text: the hook must split or refuse; 1.2 decides.
5. *Skip, not stop*: a headline that does not fit is left and later shorter ones still go (the budget is filled in
   order; one long claim does not block the rest).
6. *The scrub at pack time* (KS 5.4, return time): 1.1a scrubs claim, body and discriminators, but a label's text (a
   `not_when:` or `stale:` path) and paths and span ids are raw, so every line and every record field is scrubbed again.
7. *M for entries*: C (1,908 tokens), J10's floor for h, since h is not measured.
8. *w when m is unknown*: 1 (P7's form, "about right in a short worker"); the hook passes `calls_left` when it can.
9. *Item.chars* counts the newline before the item's lines; the header is not an item.

## Not yet known

- Whether the untrained order puts used items first: only 1.7's outcome log can say (V: the unused-share clause).
- The floor's and the budget's moves need 1.7's counts of unused deliveries and misses; the step above is written, not
  built.
- `overflow` depends on 1.2 delivering it; a binding entry larger than the budget is not handled here.
- Seen while testing (1.1a's, not changed): a `not_when` discriminator that holds a live secret never matches, since
  the act's text is scrubbed before the comparison and the discriminator is not.
- Nothing was run on real data, a real store or a real session.

DONE 2026-12-05T11:26:29Z
