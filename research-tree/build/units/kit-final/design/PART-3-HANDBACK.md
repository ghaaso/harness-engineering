# Hand-back of part P3 (accuracy, variants and the loop: D139 to D143)

Written 10 December 2026 by session P3. Files: `PART-3.md` (five decisions, 83 KB), `PART-3-BLOCKS.jsonl` (123
lines), this file. Nothing was built, run on the kit, simulated, installed, downloaded or fetched. Two programs that
only read were run: the block check, and `node tools/check-hypothesis.mjs` on `PART-3.md`, which says ok.

## 1. The frame's assumptions this part could not keep

1. **L17, "a place is fired once per generation".** D141 makes a place again inside a generation (two tries of
   rightness until measured, one further step for a fault of form, one for a failure of resource, a carrier's
   failure uncounted), and D142 starts M variants of it at once. As worded the line cannot hold. What this part
   needs of P4: every start of a place carries generation, try by class and variant in its tag; an answer of an old
   generation is refused; "once" means once per such tag.
2. **L15, "tries are 1 to 3".** Tries of rightness are 2 until measured and computed afterwards (D141, mechanism 1);
   beside them stand one step of form and one of resource. A place can take four requests on one model before tier
   two, carriers apart. Where a job brings a check that is sound for a place, the computed tries rise above 3.
3. **L15, "a place has 2 to 6 looks, of which the programs take slots and no tokens".** The row has up to seven
   positions (the request tested before sending; form; build or type check; reaching tests; a look by a model; the
   whole check; the job's look). The checks of form take no slot. Proofs (planted faults) are a load L15 does not
   name: slots for program looks, requests for a model's look.
4. **L8, "the whole check runs once per generation".** Kept; but D139 (point 11) needs from it, for every place,
   which tests reached it and how they ended, and the places no test reaches. If D131 gives only pass or fail for
   the job, the cells handed under L9 shrink to one cell for the whole job.
5. **L3, four check slots.** Kept as given. D143's count says that with four slots and rows of tens of seconds the
   slots, not the width or the meter, set the pace of a round from about a dozen places on (assumed times). The
   frame's lines size the controller by tokens; the join and P4 should see this.
6. **Frame 7.2.** It names S2-31 as lying in GROUP-07 and S5b-22 in GROUP-03. Neither id is in this part's files.
7. **A matter with no owner in the frame's lines.** D140 (point 10) needs a check made from the request by another
   request than any writer's, kept out of every writer's view and confirmed only if it fails on the base. Who
   writes it, and when, is in no line of 7.3. Proposal: beside the template (D129, D130), by a request of its own.

Kept without change: L4, L10, L11, L12 (k = 1), L13, L14, and M inside L15's range (1 to 3).

## 2. What this part hands over, by line

**L9 (to P1).** Spares: 0 to M − 1 a place, M at most 3; each with the hash of its outward text and its bin. The
rule that picks one, after D131 names a place: (1) a spare whose outward text has the failed attempt's hash and
whose bin differs; (2) else any other spare, and the reaching tests of the places that read it run again; (3) none
left: a remake (a try, D141). Never a merge. Where the place's row has a look by a model, the spare passes it before
it goes in. The whole check as a look, cells by kind: border m_W,b (not known); slip m_W,s for places a test
reaches and 1 for places none reaches; reading 1, unless the job has a check made from the request; form, name and
template are caught before it. Its refusal share: 1 − (1 − f_t)^T for T tests that each fail without cause at f_t.

**L10 (with P1).** The early start inside a generation: a reader of a place written in the same generation may
start when the writer's answer has passed the checks of form; it is accepted only if the writer's accepted outward
text has the hash the reader was given; one step ahead; optional (switch "early readers"). Cost: (1 − q)/(1 + q)
wasted writes a step. Gain: q/(1 + q) × a_c/(w + a_c) of a chain's time, a_c the row's time and w a write's. Across
generations: only on entries D130 has declared final. For this stage a generation is at its end when every place is
accepted, or held with a class (request-side, or waiting on a need), or finally refused after tier two.

**L12 (to P2).** k = 1. k above 1 only if the meter is the active limit, r P ≥ t + 5 o for the kind, and measurement
43 is not against it; then k = the least of 8, what fits the output cap, and ceil(10 r P/(t + 5 o)); per place
r P/k + t + 5 o. A prefix of their own is wanted by: a look by a model on another model than the writer's (assumed 5
K: the person's words or the entries, no text of the writer); variant 2 on another model, as a second draw of the
view. A look may be given: the person's words or the template entries for the place; the place before and after;
the texts of a view by a draw P2 makes. It may not be given: the writer's reasoning or thinking, any statement of
the writer, another look's verdict, the check made from the request, the count of tries. A writer may be given the
checks of form as rules and the base's tests that reach its place as text; never the check made from the request. A
remake's tail holds the failing check's name and message, cut to a set length, and nothing of the thrown attempt.
Asked of D134: at least two draws of a view per place on request, each with an id.

**L13 (with P2).** The law of M attempts: at least one of M passes with chance 1 − (1 − q)^M_e, M_e the independent
tries they are worth (2 to 2.5 for ten of one maker in two fields); gain in waves (1 − (1 − q)^M_e)/q, never above
1/q. The split of misses: e = e_view(x) + e_rest, x the width of the view. A miss belongs to the view when the same
place made again with the missing text given passes where it failed. Variants on one view leave e_view as it is;
variants over fresh draws lower only the part that changes with the draw; widening lowers e_view itself, at r times
the added tokens a request. Order: widen until e_view is well under e_rest, then variants. Asked of P2: e_view
against x per kind (measurement 46).

**L15 (to P4).** Optional spendings, each with a switch per area: (1) "variants": price per place (M − 1) × (one
write on the variant's model by L11, and its slot row) plus w P'/n' for the second prefix per T_L; gain: the waves
beyond the first divided by M_e. (2) "looks at once": price f_s × the look's charge per place (f_s the share the
slot checks reject); gain the shorter of the look's and the slot checks' time on the place's path. (3) "early
readers": as under L10. (4) a second sample on the writer's own prefix: off until measurement 41. Savings switched
on when the meter binds: (5) "packing" for tiny places: saves r P (1 − 1/k) a place; (6) "held first wave": saves
π × (places on the entry − 1) × a place's charge when an entry is wrong, costs one request and one row on the path;
(7) switch 2 off. Needed spending, never switched off while the target stands: the row the count asks for; the
proofs of every counted look (2 to 5 times the rate at which real faults of its rarest claimed kind reach it); tier
two for places the target needs; the job's look. Loads, with n places in work, f the share failing a wave, n_t
tries: writer requests n × M × (1 − f^n_t)/(1 − f), plus one step for the share failing form; slot rows the same,
less what form rejects; slot seconds a wave n M t_c (four slots: n M t_c/4 of time); looks by a model: the places
whose row has one, times the share that passed the programs; tier two: n × f^n_t places; the whole check once per
generation and once more per spare or remake put in. What the controller must not do: change a kind's tries as the
budget runs down; make slots scarce on purpose. Proposed order among the optional, for D144: early readers, then
variants where slots are free, then looks at once.

**L20 (to P4): rules that have to hold without a model's goodwill.** (1) An answer changes nothing outside its
place's own text. (2) Every name in an answer is in the map or in the given text. (3) A look's request is put
together by a program from a fixed list of fields and never holds the writer's reasoning, the writer's statement or
another look's verdict. (4) A look's verdict cites text that stands word for word in what it was given, or it is
void. (5) A look's answer has no field for a change. (6) A place is accepted only on a pass from every look of its
row; a void is never read as a pass; the hold is made with the place. (7) The count of tries is kept on the place
by a program; no worker sees or sets it. (8) A remake's tail holds the verdict, cut, and never the thrown attempt.
(9) No worker can write a check, a test or the cover table; the check made from the request is in no writer's view.
(10) A reader started early is accepted only on an equal hash of the writer's accepted outward text. (11) A spare
is put in by a program; no model merges two attempts. (12) A planted fault carries a tag that the landing refuses.

**L21 (to P5).** Facts to keep. Per attempt: place, generation, try by class, variant, model, effort, prefix key,
the id of the view's draw, the form of the answer (change, need for text, need for the template), the hash of its
outward text, each look's outcome (pass, fail, void) with the check's name and the hash of its message, and the
times. Per look: proofs put and caught by kind, real catches by kind, refusals later shown false. Per place: its
coarse score, its class on leaving the loop, its marks, its spares with hash and bin. Per packed request: k, its
places, whether it was cut. Per early reader: hit or miss. Faults found after acceptance and after the hand-back,
with place and kind of cause. The form the stage takes and gives is in `PART-3.md`, "What this stage takes and
gives". What would end each decision is its "Refuted if" paragraph.

## 3. Measurements this part waits on (numbers of `TRANSFER-FINAL.md`, section 5)

| # | what it decides here |
|---|---|
| 1 | whether a running request can be watched or stopped (S3b-25) |
| 19 | which kind of step holds the time and the faults (S6a-33) |
| 20 | whether a program can tell a failure's class; the test of "alike" (D141) |
| 22, 40 | the pass share by kind, model and try; the two shares and the prior of D141's law; the tries; the margin of D142; the pass share below which M is 2 |
| 26 | the share of failures common to one entry: the held first wave (D143) |
| 27 | the tests that reach each place and the places none reaches: cells, coarse score (D139) |
| 36, 39 | a request's time, a row's slot time, a look's time; the spread: when slots bind, the caps of a pass (D143) |
| 37 | replies that pass form: the step of form and its load (D141) |
| 41 | how alike attempts fail: M_e, a second sample on one prefix, pools apart, early readers along a chain |
| 42 | what each look misses and refuses by kind; one model twice against another once; two criteria in one look; told against not told; false marks; looks gone dead: the cover table and D140's claims |
| 43 | the order, and whether places of one request fail together; second attempts that change the outward text: k, spares |
| 44 | the pass share and the check's throughput against load: D143, point 3 |
| 47 | a remake shown the failed attempt against one shown nothing; partial undoing; what tier one leaves: D141, point 4 |
| 48 | a need against being wrong; the shares right, handed back, wrong: D141, point 8 |
| 49 | the piece's own check in the writer's view or not: D140, point 10 |
| 50 | faults that belong to two places: the border kind |
| 53 | whether checks grade: the rounds for hard places (D142, point 7) |
| 54 | what selection loses among passers; how often a check written by a model is right |

Not in the list of 60 as such: the raw fault shares split by kind of cause (a labelled sample of failed attempts and
of landed faults; it extends 40 and 42); planted against real catch rates of one look (inside 42).

## 4. What was not opened

- The eleven other blocks the frame's 7.2 lists for these decisions: S4a-24, S6a-11, S6a-12, S6a-13, S3a-35,
  S3a-37, S5b-13, S4b-3, S3b-6, S3b-51, S3b-38. No choice leans on them; the three forms of joining results on one
  thing (place 1) were weighed from the place table's line only. Read whole, in other parts' files: S5a-54, S7-17
  (measuring), S3a-32, S3a-33 (GROUP-02), S6b-15 (GROUP-05), S6b-39 (GROUP-08), S5b-34 (GROUP-10), S4a-25 (to its
  line 170). The decisions use S5a-54, S7-17, S3a-33, S6b-15, S6b-39, S5b-34 and S4a-25: for the join to set.
- Sources behind blocks marked [account] in the decisions and "account" in the block file, among them: the slicing
  survey (S1-19); the large-scale-changes chapter (S1-46); the engines' documents (S2-13 to S2-16, S2-30, S2-32);
  the texts of S3a-13 to S3a-18, S3a-40 and S3a-30 beyond two searched lines of one; the codes behind S3b-10,
  S3b-27 (file not found at the path tried), S3b-34 and S3b-40; the hooks pages behind S4a-27, S4a-29, S4a-30,
  S4a-36, S4a-37; the catalyst review; the report's lines for S6b-39 and S6b-40; the paper's lines for S6b-35; the
  queueing texts (S3a-43, S3a-45); the vessel, telomere, grid-cell and repertoire texts (S8a-15, S8a-25, S8b-2,
  S8b-5, S8b-33, S8b-36); and everything behind the partial accounts (S6a-14, S5a-50, S5a-54, S3b-42, S3b-48,
  S3b-52, S3b-53, S3b-54, S8b-31, S8b-37, S8b-38, S8b-39), which nobody opens in this step.
- Of the texts that were opened, only the lines named in the decisions; "[search]" marks a sentence seen with at
  most a few lines around it. `restart.py` was looked for at one path and not found.
- `harness-kit-v2/ARCHITECTURE.md`; the accounts themselves; the record book; `docs/program/learning/` (no decision
  here designs or judges a trained model); kit v3's record outside D116, D117, D119, D120; `KIT-REDO-STATE.md`
  beyond his words; `TRANSFER-FINAL.md` sections 1, 2 and 7 and the other groups of section 3.

## 5. Other things the join should know

- Words added (defined at the head of `PART-3.md`): kind of cause, row, cover table, void, proof, mark, class, tier
  two, bin, draw.
- No id of the reserve (D165 to D169) was taken.
- `PART-3.md` has two headings that exist so that the part passes the form check alone ("The decisions of this
  part ... graph of decisions ...", "Consistency across the decisions of this part"). For the record the five blocks
  run from the line `### D139.` to the line before the `---` that follows D143.
- The block check: 123 ids in the four group files, each once in the block file. By state: used 74, weighed 38,
  waits 8, fails 3, outside 0. Of the weighed, 18 are another part's matter and begin "for P<k>:".
- The finding the join should weigh first (D139's illustration; weakest point 2): with shares assumed, the reading
  kind is nine tenths of what lands, and no row of looks that may be claimed meets 5 % of jobs over 100 places. If
  real shares are like that, accuracy is decided by the template, the view and a check brought with the request,
  and D125's quality limit binds on jobs without such a check.

DONE P3 decisions=5 blocks=123
