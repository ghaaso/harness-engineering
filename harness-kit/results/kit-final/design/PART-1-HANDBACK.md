# Hand-back of part P1 (decisions D127 to D132)

Session P1, 10 December 2026. Files: `design/PART-1.md` (six decisions in the frame's form, then the stage as a
whole), `design/PART-1-BLOCKS.jsonl` (120 lines, one per block of P1's four group files). Nothing was built, run,
simulated, fetched or tried. No decision was taken from the reserve D155 to D159.

## 1. The frame's assumptions this part could not keep, or keeps only on a reading

1. **L4 and L6, the number of requests in the width.** D127 has no separate confirming pass: a candidate the rule
   table names is fired in the width as a place of kind adapt, and "no change needed" is a legal answer. So the
   requests of the first wave number n/S, not n, where S is the share of fired candidates that do change (not known;
   measurement 10). P3's and P4's loads (L15) should be read with n/S for that wave. L6's "1 to 50 candidates per
   place" then lies inside the width; at 50 the candidates cost six to eleven times the writing (D127), which is why
   candidates over "maybe" edges are optional spending.
2. **L5, the template's size.** At 0.13 K to 0.2 K an entry, 20 K is reached at about 100 entries. A job with more
   face entries than that has a larger template in total; it is then written by levels, and no place is given more
   than its own entries and those its reads touch.
3. **L17 against L7.** "A place is fired once per generation" and "a need for text costs the place one more wave"
   are both kept by reading the first as once per generation and wave; the tag is (job, generation, wave, place key,
   variant).
4. **L8.** Kept as written (the whole check once per generation). D131 adds reruns of the failing tests only, on a
   failed whole check: about log2 of the suspects.
5. **The answer form of D126, property 1.** Two legal answers are added to the worker's three: "no change needed"
   (a candidate) and, in lane 1 only, "this is larger" with a start set. Both are fixed forms a program reads.

## 2. What is handed over, by line

- **L4.** The cutting rule: D128, items 1 to 7 (write and read sets over typed locations; a ladder with two
  answers; removal before grouping; pieces are the connected components). Kinds of place, closed: body, face, shape,
  new, delete, entry, conf, test, adapt, text. An island: places joined by a "may depend" that cannot be removed (a
  read of a body another place rewrites; a place that exists only if another's decision goes one way; a "maybe" from
  a name that does not resolve; any ring), and any pair written down after a failed whole check. Measurements 6, 7,
  8, 10. A place's own text: any size up to S (D143's); never cut inside a body.
- **L5.** An entry: kind (face, shape, name, list, convention, order); a key that does not move with the text; its
  content (for a face: the new signature as a stub, a contract line, old and new name, a forwarding form where the
  language has one; about 0.13 K); the places it bears on; the entries it leans on; its state (open, contested,
  final). Written by the head, one request (by levels above one request's reach), from the request, the start set
  with kinds, the skeletons of those places and of their users, and the base's conventions. Fixed inside a
  generation; 1 to 3 generations.
- **L6.** Map nodes: file, symbol (function, method, type, field, constant), test, accumulating list, key of a
  non-code file, outside library. Edges, each marked proved or maybe: contains; calls (with the call site);
  uses-type; reads or writes a field; instantiates; inherits or overrides; imports; registers-in; reads a key;
  test-reaches (from a recorded run); changed-with (history; never used to prove). The naming request: stage 1 is
  given the request and the tree of names and answers with files or areas, told to over-report; stage 2, one request
  per file or area at once, is given the request and that file's skeleton and answers with rows {symbol, touched,
  kind, why in one line, what else}. A candidate is asked with the worker's own request.
- **L8.** Checks of form a program runs on every answer: the answer has the fixed form; the edit parses; every name
  it uses exists in the map, in an entry or in the edit; the edit lies inside the place's write set; the place's
  outward summary equals the base's as amended by its entries; a reduced list is not written. The tests that reach
  a place: from a recorded run of the existing tests made during locating (exact for that run, an under-report),
  else the map's reverse reach from the tests (an over-report); places no test reaches are listed (measurement 27).
  A look for P3 to place: the strict co-change rule at the hand-back (it fires for about one of 33 missing items in
  its field and raises a false alarm in 2 % of finished changes).
- **L10.** Final: an entry is final once every place it bears on has answered with no need against it and every
  entry it leans on is final; declared by a program at that moment. Entries that restate the base or that the
  request fixes are final from the start.
- **L18.** Declared points and what the controller does. Generation start (template checks passed, base version
  read): release every ready place. A need for text: fire the place again in the next wave with the wider view. A
  found place: run the admission test (its write set meets no read or write set of a place fired or accepted in
  this generation, and it needs no new entry); fire it or hold it. A need for the template: hold it; mark the entry
  contested; fire no further place that bears on it; keep answers in flight on it unapplied. Generation end (every
  place accepted, finally refused or held): reductions, forwarding removals, the whole check; then the hand-back,
  D131's ladder, or the head and the next generation. After three generations: lane 6.
- **L20.** Rules that have to hold without a model's goodwill: (1) an answer is applied only inside its place's
  write set; (2) an edit changes no face that no entry lists; (3) no location has two writers, and a plan with two
  is refused; (4) an answer with an old tag or a stale given text is never applied; (5) a reduced list is written
  only by the combining program; (6) the template does not change inside a generation; (7) a found place is admitted
  only by the admission test; (8) the whole check runs on exactly the copy that is handed back, and the person's
  files change once, after it; (9) an island's or a lane's session returns proposals that pass the same tests;
  (10) a naming answer may add candidates and never removes a "may depend"; (11) text from the repository or the
  request enters a request as quoted data, never as instruction.
- **L21.** Facts to keep. Per job: the start, candidate, actual, discovered and false-positive sets; the lane, with
  the predicted and the actual time; the base version at each generation's start and at the hand-back. Per place:
  kind named and kind landed; write set; read set with marks; entries; tag; the outcome of each of the four tests;
  the door by which a discovered place came in. Per pair tested: the answer, the rung, the content versions. Per
  entry: versions, the places it bears on, needs against it, when it became final. Per generation: start, end,
  needs held, the set run again. Per failed whole check: the failing tests, the suspects, the substitution runs,
  the place or set named. The stage takes and gives what the last section of `PART-1.md` lists. Measurements: 6, 7,
  8, 9, 10, 12, 13, 27, 36, 50, 51, 54, 58, and the five of section 5 below. What would end each decision: its
  "Refuted if".
- **L23.** Lanes and holders: one request (a worker request); one hand for an island (a request, else a session);
  a pattern (the head and programs); a searching session that returns a start set; a session with the person;
  leaving the width (one island session given the record so far). D152 has the life of the three kinds of session.

## 3. New words (L2)

location; face (name, signature, type, visibility, registering marks and the contract line of a symbol); kind (of a
place); entry kinds (face, shape, name, list, convention, order); start set, candidate set, discovered set,
false-positive set; candidate (a fired place that may answer "no change needed"); door; declared point; contested
and final (of an entry); reduction; forwarding form; suspect; S (the largest own text of a place); S_one; n*.

## 4. Blocks of other parts' files (for the join)

Used: S1-25 (D130: the plan that grows, as what speaks against), S1-26 (D127: a check as a door and never the only
one), S5b-25 (D127, D132: against, and the searching session's shape), S6a-3 (D130: closure and its two-sided
fault), S3b-20 (D130: a start reads the record first; for P4 and P5), S1-19 (D131: suspects, valid for one fault),
S1-46 (D131: the train), S1-33 (D130, D131: restart against suspend), S1-38 (D131: a stale answer by versions),
S5b-37 (D129: decisions nobody stated), S1-41 (D128: weighed, kept inside an island's session), S4b-6 (D132: teams
of sessions). Read whole and not used: S5a-14, S3b-41, S3b-45, S8b-9, S8b-11, S8b-15 (ways of ranking or choosing
what is shown: a ranking adds candidates only; they are P2's), S7-15 and S8a-21 (the grain of an area and borders at
arbitrary places: P2's areas), S8a-19 (kept as a caution: a read across a border does not by itself show a margin
too narrow), S7-28, S4a-14, S3a-27, S5a-29, S5b-16, S5b-8, S5b-30.

## 5. Measurements this part adds (none has a number in the transfer record)

(a) S and the discovered set by class of candidate (certain, proved-edge, maybe-edge) on past changes, as part of
measurement 10. (b) Kind named against kind landed, per place. (c) Workers of one request with the shared part
fixed in a template, on pairs of coupled requirements (place 63's fourth form). (d) The share of answers each of
the four acceptance tests refuses. (e) The head's writing time against the number of entries.

## 6. Not opened by this session

Of the texts behind blocks marked used: the slicing survey outside lines 2661 to 2764; the dependence lecture of
the second compiler course (S1-6); the heartbeat paper (S1-41); the tree-code texts (S7-14, S7-15); the stack-graphs
and incremental-computation pages; the read-processing thesis (S5b-1, S5b-7); the workflow engines' own documents
and the survey of them (S2-1 to S2-9, S2-39, S2-41), except one article at line 1131, one paper at lines 185 and
430 and one at lines 322 to 324; the genome system's code (S3b-1 to S3b-16); the function-calling paper outside
lines 430 to 440; the second system's code for inserts (S5a-17); the platform's pages (all S4a and S4b blocks); this
repository's own counts of past jobs. Found by search only, nothing around them read: seven sentences, each marked
[search]. Not read: `TRANSFER-FINAL.md` sections 1, 2 and 7, and section 6 except the rows a search for this part's
main blocks returned; v2's architecture; the learning bank for trained models (no decision here designs or judges
one). The texts behind the eight partial accounts were opened by nobody; the ten blocks of this part that come from
them are marked so in the block file.

## 7. Weakest points

1. Everything rests on a place's write set following from a kind that a model names from skeletons before anything
   is written. Nobody has measured how often that kind is right.
2. The face includes a contract line. A change of behaviour that breaks no rule is in the template only if the head
   or a worker says so; otherwise only a test sees it.
3. Over-reported reaches can chain a whole job into one island. The four kinds of removal cut only edges of those
   kinds; the largest island on real jobs is not known, and with it large most of the design is lane 2.
4. The formula for n* and the time of a generation use constants nobody has measured, and the whole check's 120 s
   in the illustration is assumed.
5. The admission test for a found place is sound only as far as reach is a superset.
6. D127 and D129 depend on each other (candidates come from the template's entries; the template is written on the
   start set). The order chosen is: start set, template, candidates into the width. A wrong start set costs a
   generation.
7. About thirty texts were opened at the places named; the rest of what the choices cite is account, and is marked.
8. This session's window stood near the brief's line of 450 K when the files were written (an estimate, not a
   reading); the six decisions and the three files are complete, so no successor is asked for.

DONE P1 decisions=6 blocks=120
