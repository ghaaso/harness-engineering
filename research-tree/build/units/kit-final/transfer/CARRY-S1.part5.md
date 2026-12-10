
---

## F. Several writers, and changes too large for one hand

### S1-43. Two lines of work that merge cleanly as text still fail together at a measured rate, and the longer they stay apart the more often
- From: P49-15, P49-16, P49-17, P49-18, P49-19, P49-20, P49-25, P49-27, P49-28 (Brun, Holmes, Ernst and Notkin 2011,
  `kit-arch-2026-12-01/C/crystal/paper.txt` 36-812); P52-34 (the audit's copy).
- In the field: two repositories stand in one of seven relations: same, ahead, behind; and, once diverged: textual
  conflict, merges but fails to build, builds but fails its tests, or clean. A tool performs the merge, the build and
  the tests in the background on clones and reports what it found: "pending conflicts ... are guaranteed to occur",
  not guessed. Sizes: over nine open projects (3.4 M lines, 550,000 versions) 17 % of merges had a textual conflict
  [account]. In the three with runnable tests, at each of 5,355 merges: "76% of merges completed cleanly, 16% ...
  textual conflict, 1% ... build failure, and 6% ... test failure"; "The 266 textual conflicts ... only represent 67%
  of all conflicts" (`crystal/paper.txt` 259-276 [opened]). The next sentence there ("33% of the 399 merges that the
  version control system reported as being a clean merge, actually were a build or test conflict") does not agree
  with those percentages: by them, 7 points of the 83 that merged as text, about 8 %, failed the build or the tests,
  and such failures are about a third of all conflicts [mine]. Persistence: a textual conflict lasted 9.8 days on
  average (median 1.6) and a cleanly mergeable divergence 11 days (median 1.9). Growth: "of all conflict
  relationships ... 93% developed from" the cleanly mergeable state, and "20%" of those states "devolved into a
  conflict"; "Every TEXTUAL relationship could have been prevented by earlier incorporation of others' changes"
  (lines 293-297, 375-390 [opened]). Two cases: a merge clean as text broke a test through a configuration file; a
  merge clean as text failed to compile on a missing type. Conditions: committed work only; a look-ahead of two
  operations; for long builds the report is late; open-source teams of people; the histories do not say what the
  developers knew. [account]
- In the kit: (1) a rate, from people's work, for the fault that belongs to two places: pieces whose texts do not
  meet still fail together. (2) A law of drift: the time two finished pieces stay unjoined is itself a cause of
  conflict. (3) A program step: join every pair of finished, unlanded pieces in a copy in the background and run the
  checks, before either lands.
- Law carried: P(fail together | clean as text) > 0, about 0.08 in that record; P(conflict) rises with the time
  apart (a fifth of clean divergences ended in conflict). "Do not meet" has to be read over build and test
  dependence, not over text.
- Condition carried: people over days, not workers over minutes within one closed round on one base; the drift law
  bears on rounds that stay open while other rounds land, and on the owner's own edits beside a job.
- Size carried: the 0.08 and the third are the field's; for the kit they are the record's Q-less unknown "the share
  of faults that belong to two places" (its section 5, row 6) with a first outside figure.
- Group: 10.
- Competes with, depends on: sharpens the record's group 1, point 3: list (c) 3. The background join competes with
  S1-18 (no run) and S1-46 (one run for many): list (d) 8.
- Opened: `crystal/paper.txt` 252-300, 372-392.

### S1-44. The state of two lines of work is classified by the first of a fixed list that holds, and the state fixes what may be done
- From: P49-21, P49-22, P49-23, P49-24 (`crystal/paper.txt` 404-535).
- In the field: a developer's copy is in the first that holds of: uncommitted, in conflict, build failure, test
  failure, OK; "This is all the information about state that is needed to provide the generally best advice". Each
  relation of S1-43 with each state fixes the possible actions and their results (in conflict: "all operations except
  'merge' are discouraged"). Five kinds of guidance: who made the change; whether the action can be done now or must
  wait; what it will change elsewhere; who is able to do it; and whether someone has already done the fix, so that
  waiting is cheaper. Found by enumerating all situations of three developers over two operations. Sizes: none.
  [account]
- In the kit: a table for the landing program: for each pair of pieces (finished, unlanded) its relation, and from
  it one of: join now, wait for the other to land, discard and regenerate one.
- Law carried: decision = table[relation, state], relation ∈ the seven, state by first match. No rates.
- Condition carried: the field's table is for people who can choose; the kit's actors are programs, so "who is
  capable" and "ease" become "which piece is cheaper to regenerate".
- Size carried: none.
- Group: 10 and 5.
- Competes with, depends on: against v2's split of a failed batch; depends on S1-43 for the relation.
- Opened: account only.

### S1-45. A change too large to land at once is cut by ownership into pieces that can each land alone, with dependent edits grouped
- From: P51-58, P51-59, P51-65, P51-70 (Software Engineering at Google, ch. 22, `t4-swegoogle/ch22.txt` 13-81,
  176-264, 304-312); P52-31 (the audit's copy).
- In the field: "as a codebase and the number of engineers working in it grows, the largest atomic change possible
  counterintuitively decreases"; the chance of a merge conflict grows with the files in a change and "is compounded by
  the number of engineers". So a master change is sharded "based upon project boundaries and ownership rules into
  changes that can be submitted atomically", each through its own test and submit line; "individual shards should be
  committable independently. This means that they don't have any interdependence or that the sharding mechanism can
  group dependent changes (such as to a header file and its implementation) together" (line 286 [opened]). The tool
  "caps the number of outstanding shards" and runs at low priority. One team does it for all: its "errors generally
  fall into a small set of categories" and it "can have a playbook". Before starting, the author states the "estimated
  impact ... (i.e., how many smaller shards the large change would generate)". Sizes: "more than 700 independent
  changes, touching more than 15,000 files per day", later ten times that; "more than 500,000 references" in one
  migration; 10 to 20 % of a project's changes. [account, except where marked]
- In the kit: the cut by rule for a repeated edit (S1-2's loop): borders by folder or owner, dependent pairs kept in
  one piece, a cap on pieces outstanding.
- Law carried: a shard is legal iff it can land alone: no dependence across shards, or the dependent edits in one
  shard. That is S1-1 on write and read sets, with the grouping as the remedy. The cap is the record's "one flow in
  the loop is fixed" (group 7, point 5) from another field.
- Condition carried: the field's changes are "pure refactorings ... preserving local semantics", made by a tool from
  one pattern. A feature job is not that; the law carries to its repeated part only.
- Size carried: the field's widths are for mechanical changes and are not carried. The estimate before the start
  (the number of shards) is S1-20's |CIS| stated up front.
- Group: 1.
- Competes with, depends on: borders by owner against borders by slice (S1-17) or by a planner: list (d) 4.
- Opened: `ch22.txt` 276-286.

### S1-46. Many independent changes are tested as one batch; a failing test is rerun against each change to name the culprit
- From: P51-60, P51-61, P51-62, P51-63, P51-64 (`ch22.txt` 83-152, 202-206, 276-294).
- In the field: "they rarely interact with one another, and most affected tests are going to pass ... As a result,
  we can test more than one change at a time". Two stated facts under it: the changes are "very narrow in scope,
  preserving local semantics", and "correct more often than not". Steps, "started fresh every three hours": per
  change "a sample of 1,000 randomly-selected tests"; those that pass are gathered into one; "Run the union of all
  tests directly affected"; "For each nonflaky test that fails, rerun it individually against each change"; a report
  per change. For shards: the union of affected tests once, then per shard "just the intersection of its affected
  tests with those that failed the first run"; "Most of these unions cause almost every test in the codebase to be
  run, so adding additional changes to that batch of shards is nearly free" (`ch22.txt` 125-152, 276-286 [opened]).
  Sizes: most shards affect "fewer than one thousand tests, out of the millions"; the union run "can take more than
  six hours". Against it: "independent low-probability events are almost certainties at large enough scale", so
  recently flaky tests are ignored on submit; failures that were there before the change are ignored. Diagnosis: one
  cause in 25 files "is pretty straightforward"; in 10,000 files "the proverbial needle". Tests are what let anything
  be changed at all ("no haunted graveyards").
- In the kit: one way of joining passed pieces (the record's section 5, row 6): a small sampled check per piece;
  the affected checks once on the union; each failing check rerun per piece.
- Law carried: checks run = (sample × pieces) + |union of affected| + (failed × pieces), against Σ |affected(piece)|
  when each is checked alone; it wins when failures are few and the affected sets overlap. A check that fails
  without cause at rate f makes a clean batch of T checks fail with chance 1 − (1 − f)^T [mine]: 0.1 % a check over
  1,000 checks is 63 %.
- Condition carried: both stated facts are conditions: pieces narrow and independent, and each more likely right
  than wrong (the record's Q8). The rerun names one culprit per failing check; a fault that needs two pieces
  together is named by neither (S1-43).
- Size carried: none carries; the kit's check counts and times are not in the record.
- Group: 3; the record's section 5, row 6.
- Competes with, depends on: against pairs (the record's F3), any order (group 1), the interference test without a
  run (S1-18) and slices (S1-19): list (d) 8.
- Opened: `ch22.txt` 125-152, 276-286.

### S1-47. A generated change is made again, not mended; an old name is kept alive beside the new one so that users move one at a time
- From: P51-66, P51-67, P51-68, P51-69 (`ch22.txt` 55-63, 156-170, 188-222, 252-274, 290-302).
- In the field: changes are "cattle: nameless and faceless commits that might be rolled back or otherwise rejected
  at any given time with little cost"; "tooling can be updated and new changes generated at very low cost, so losing
  a few cattle now and then isn't a problem"; generation is automated "so that the parent change can be updated as
  users backslide into old uses or textual merge conflicts occur". For a shared interface: "type aliasing and
  forwarding functions are invaluable for allowing existing users to continue to function while we ... migrate users
  to them non-atomically": first the alias, then the substitution user by user, then removing the old. Typed
  languages "reject invalid transformations before they even get to the testing phase"; dynamically typed ones are
  "extra difficult". The formatter runs "as a separate pass so that the change-specific tooling does not need to
  concern itself with formatting". Review: pattern tools "automatically approve ones that meet their expectations";
  people see "only a small subset that are anomalous". Sizes: above about 500 edits a tool is cheaper than hands; one
  migration of 500,000 references took "several months". Limit: uses "in generated code" and behaviour that others
  lean on form a long manual tail. [account]
- In the kit: (1) a piece that conflicts or is stale is regenerated from the present base. (2) A spanning change is
  turned into three steps: add the new beside the old (small, first), move each user (a DoAll), remove the old
  (last); during the middle step every piece is correct against either name. (3) Workers are not asked for
  formatting; a program formats. (4) A program passes the products that match the expected pattern; a model or a
  person sees the rest.
- Law carried: with a forwarding form in place, a user's piece depends on neither the order nor the timing of the
  other users' pieces: the spanning item's dependence is removed for the round, as S1-5 removes a false one.
- Condition carried: the language must have a forwarding form; holds for names and types, not for a change of
  behaviour. The removing step is a second spanning change, at the end.
- Size carried: none carries.
- Group: 1 (the spanning item), 3 (the look by pattern), 7 (the way out).
- Competes with, depends on: the alias against the record's spanning piece "with both ends together": list (d) 7.
  Regeneration against v2's merger session: list (d) 9.
- Opened: account only.

---

## G. Checks and selection

### S1-48. A generator is kept honest only by checks that are sound; a model judging its own kind adds no soundness
- From: P51-40, P51-41, P51-42, P51-43, P51-44, P51-45, P51-46, P51-47, P51-48, P51-49, P51-50 (Kambhampati and
  others 2024, a position paper, `kit-arch-2026-12-01/C/llmmodulo/paper.txt` 7-508); P52-36 (the audit's copy);
  C50-19, C50-20 (learning files R 7.4, R 5.4, through LANE-C lines 399-401).
- In the field: a loop of generate, test, critique: "If at least all the hard critics sign off on the current
  candidate, then that is considered a valid solution"; "the soundness ... is inherited from the soundness of the
  correctness (hard) critics"; "The completeness of the system depends on the LLM's ability to generate all
  potentially relevant candidates". Models "cannot take on the role of hard critics with soundness guarantees"; with
  self-critique "the performance is in fact worse because the system can't recognize a correct" answer and passes
  over it. Critiques range from "No, try again" to all the faults; a controller pools them and may ask for a
  candidate "from a different part of the implicit search space". People act once per domain and once per problem,
  not inside the loop. Sizes, all from the authors' other studies and called preliminary: about 12 % of a model's
  plans run and reach the goal unaided; with a sound verifier in the loop 82 % and 70 % on two domains within 15
  rounds, about 10 % on an obfuscated one; on a travel benchmark a rise of six times within 10 rounds from 0.7 %.
  From the learning files: "planning plus execution with no verification lets errors compound"; "a judge of the same
  kind as the generator is a self-judge". [account]
- In the kit: what a check must be to count as a gate, and what the loop round it does.
- Law carried: valid ⇔ every sound check passes; the kit's soundness is that of its checks; its completeness is the
  generator's. A check made of model turns is, in this field's terms, a soft critic.
- Condition carried: "sound" needs a model of what right is (a verifier, a simulator, tests); "someone has to write
  that simulator too". Where the request does not fix what right is there is no hard critic (the record's group 4
  limit).
- Size carried: the field's rounds (10 to 15) and shares are for planning puzzles and are not carried.
- Group: 3.
- Competes with, depends on: bears on the record's section 5, row 10 (a look by a model: never a gate, or a layer if
  independent and proof-tested): this field denies it soundness and reports self-critique lowering results; what
  would settle it is the same measured miss share: list (c) 9. Many rounds against a sound critic compete with "few
  tries, then discard": list (d) 10.
- Opened: account only.

### S1-49. Many sampled attempts, filtered by tests and chosen by agreement: the gain stops where the selector can no longer use them
- From: P50-38, P50-39, P50-40 (Agentless 3.2, 3.3, 5.2.2, 5.2.3, `kit-arch-2026-12-01/C/agentless/paper.txt`
  459-577, 923-1048).
- In the field: per issue 4 sets of edit locations × 10 patches (1 greedy, 9 at temperature 0.8); regression tests
  drop patches that break what passed; a reproduction test (written by the model from the issue, sampled 40 times,
  kept only if it fails on the unfixed code, the most frequent chosen) drops patches that do not fix it; the most
  frequent patch after normalising syntax is submitted. Sizes on 300 issues (`agentless/paper.txt` 923-975 [opened]):
  one sample per location set fixes 80; 40 samples fix 96; "the performance plateaus at around 40 samples ... because
  we perform majority voting after test filtering ... later samples may be ignored"; counting any sample at all, "the
  total number of possible issues ... is 126". Location sets kept apart: 96; merged: 85; one greedy set: 88.
  Selection [account]: voting alone 77; with regression tests 81; with reproduction tests 96. The written tests:
  213 of 300 fail on the unfixed code as they should; with the true patch applied "only 94 tests correctly output"
  that it is fixed.
- In the kit: sizes for two things the record's group 4 leaves open: how far variants pay, and what selection loses.
- Law carried: fixed = selected ≤ reachable by some variant; here 96 ≤ 126: selection lost 30 of 126, about a
  quarter of the cases in which a right variant existed [mine]. Variants made different by their inputs (location
  sets apart) gave more than the same number made by sampling alone (96 against 88). A check written by a model and
  confirmed only on the unfixed code was right for 94 of 213, 44 % [mine].
- Condition carried: one benchmark, one model, single-issue jobs, a selector made of agreement plus tests. The
  record's condition "a check that exists before the variants and that they cannot fit themselves to" is met by the
  old tests and not by the written one.
- Size carried: not carried as rates. The form is: M beyond what the selector separates buys nothing (the plateau).
- Group: 4.
- Competes with, depends on: against M from the pass share alone (the record's group 4, point 2): list (d) 11; and
  bears on the record's section 5, row 1 (which passing attempt is kept: here the most frequent among the passing).
- Opened: `agentless/paper.txt` 923-975.

### S1-50. A request carries all it needs; a result comes with the list of what failed; one failure stays inside its request
- From: P52-67, P52-74, P52-75 (rust-analyzer, `t3-rustanalyzer/architecture.md` 227-251, 451-495).
- In the field: "the server is stateless, a-la HTTP ... the second request should include enough info to re-create
  the context from scratch"; analyses return "(T, Vec<Error>)" because broken code "is not an error condition"; "Each
  LSP-request is protected by a catch_unwind" so that "a panic in an isolated feature should not bring down the whole
  process"; the loop accepts "an enum of possible events (closed)", so that "It's easy to see all the things that
  trigger ... processing, together with their performance"; a profiler logs what takes longer than a set time.
  Sizes: none that carry. [account]
- In the kit: three rules of form for a worker of one request, each already in the record without this source: the
  request is sufficient by itself (group 8); the product comes with what was not done, named (group 7, point 1); a
  crash is contained (group 8, point 5). And one for the dispatcher: a closed list of events (group 5, point 9).
- Law carried: none beyond the rules.
- Condition carried: met by a worker that is one request on a prefix.
- Size carried: none.
- Group: 8, 7 and 5.
- Competes with, depends on: none wants its place.
- Opened: account only.

---

## Lists

### (a) Entries not carried, by reason (18)

1. **Analyses whose objects the kit's map does not hold** (the shapes of heap structures; control flow between
   statements; nets of concurrent processes; slices made by rewriting the program): P50-10, P51-22, P49-69, P49-71,
   P49-78, P50-19 (which states no mechanism). They would carry only to a map with one node per statement.
2. **Generating loop code, and loop optimisations for memory locality**, which act on an index space places do not
   have: P52-55, P52-78.
3. **Uses outside the subject** (security of message protocols, attribute grammars, formal-language problems):
   P50-22.
4. **How a tool shows advice to a person, and how one tool's own code is organised, tested and released**: P49-26,
   P52-70, P52-71, P52-73, P52-76, P52-77. No quantity or part of the kit answers to them.
5. **A way of working for whoever designs**, not a part of the kit (writing the model as a running prototype): P49-50.
   It is for the designer to take or leave.
6. **Laws about tables whose terms have no counterpart, which the earlier field file itself marked "as analogy, not
   as a result of the source"**: C50-13 (a split is lossless exactly when the shared columns determine all of one
   part; `MECHANISMS-DATA.md` lines 198-201 [opened]), C50-14 (facts known at different times in different tables).
   They would carry if each invariant of the code were listed with the places it mentions: then "a rule that can no
   longer be checked inside one part" (lines 210-211 [opened]) is computable for a cut.

### (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| one-file jobs among the owner's past jobs | 191 of 564 (33.9 %), 13.9 % of the hours | `units/kit-speed/MEASUREMENTS.md` line 437 [opened] |
| files per job | median 3, mean 7 | same, line 409 [opened] |
| files written once; by more than one thread | 78.6 %; 1.7 % | same, line 436 [opened] |
| largest piece of a job | 2.1 times the mean piece (median); 28 % of the work after the front (median), 21 % pooled | same, line 436 [opened] |
| commands over 60 s; a thread waiting alone on one | 21.6 % of work time; 15.8 % | same, line 434 [opened] |
| write turns; whole-file writes among them | 16.4 % of work time; 62 % | same, line 270 [opened] |
| a helper's time to its first write; launch | median 209 s (13 turns); 3.8 s | same, line 214 [opened]; C50-24 [account] |
| never counted on past jobs | which pieces were independent; read and write sets; the true span; start cost apart from own work | C50-24 [account] |
| turns of an agent on one issue | "upwards of 30 or 40" | P50-34 [account] |
| text shown per stage of a staged locator | 3,424, 698, about 190 lines | `agentless/paper.txt` 810-838 [opened] |
| default budget of a repository map | 1k tokens | P52-108 [account] |
| largest program sliced by the summary method | 51,000 lines of C | P50-14, P51-25 [account] |
| regrouping commits: window; size dropped as a merge | 200 s; more than 30 entities | P51-2 [account] |
| co-change query; all rules beforehand | about 0.5 s; several days | P51-6 [account] |
| batch test train | every 3 h; 1,000 sampled tests a change; union run over 6 h | `ch22.txt` 137-146 [opened] |
| edits above which a generating tool beats hands | about 500 | P51-68 [account] |
| bound on passes of a fixed-point loop in a spreadsheet | 100 by default | P49-55 [account] |
| a hash against a key in a build trace | 32 bytes against 4 | P49-41 [account] |
| cost of one thread start; chosen beat | 1.2 to 1.9 µs; 30 µs | P51-34 [account] |
| hand-parallelised reference set | 13 programs, 50,000 lines | `L9.txt` 484-486 [opened] |
| the conflict study's base | 9 projects, 3.4 M lines, 550,000 versions; tool of 5,200 lines | P49-17, P49-28 [account] |
| tables of other tools' and models' scores | not transcribed by the readers or here (CLAUDE.md rule 9) | P50-34 to P50-42, P51-40 |

### (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

1. Lines 63-64, 1216-1219, 1376-1377 ("the field on the structure of code has no account"; "Nothing is carried"):
   no longer so. 340 entries; this file.
2. Lines 295-296 (the margin as "the neighbour's side as fixed, read-only text"): sharpened by S1-8. A margin cut
   from the base text is valid only for reads whose last writer in the round is no one.
3. Lines 304-306 ("Pieces whose reach does not meet are landed in any order") and line 1297: sharpened by S1-43
   (clean as text is not clean: about 8 % of such merges failed build or tests in one record of teams), by S1-17 and
   S1-6 (what "do not meet" can mean and prove), and by S1-18 (a test for it without a run).
4. Lines 297-303 and 1302, and section 9, lines 1414-1427 (the five questions). In kind: (1) a program finds a
   superset where names resolve statically (S1-9, S1-10, S1-24); the links it cannot see are named (S1-15); (2) the
   size of the over-report is in no text; the texts' own examples reach the whole program; three numbers that give
   it are computable from the code alone (list (e) 1, 3, 4); (3) D98 is a rule with a named condition (S1-24) and a
   computable but imprecise test (S1-15), with a syntactic stand-in (S1-29); (4) the edges are S1-24's relation
   pairs with calls matched to returns (S1-10), at the costs of S1-10 and S1-14; (5) rings are one piece or a bounded
   number of passes (S1-32).
5. Lines 741-742 (reuse of a finished place by equal prefix, text and joins): sharpened by S1-35. The key has to
   hold the instruction's version and the hash of every text actually read; a key of the terminal inputs alone is
   unsound for a writer that is not deterministic.
6. Lines 395-396 and 1294 (preparation closed during a round): S1-32 gives the class for which closure loses
   nothing (static reads, kind of change known beforehand); S1-25 is a built system that extends its plan after
   every edit for the stated reason that the edit cannot be predicted; S1-20 names the measure (the discovered set).
7. Lines 311-315 (s "is the designer's to cut"): S1-14 puts a floor under s (precise locating does not
   parallelise); S1-39 gives a ceiling on useful width from what was counted (W/S ≤ 4.8 as jobs were then cut);
   S1-40 says a wider run is not guaranteed faster.
8. Lines 273-281 and 1298 (the size of a piece; "more pieces than workers"): two further rules for the same place,
   S1-7 (the outermost independent level) and S1-41 (split after k start costs, no estimate); S1-41's source reports
   fixed cut-offs failing on other inputs.
9. Lines 497-498 and 1301 (a look by a model as a claimable layer): S1-48's field denies such a look soundness and
   reports self-critique lowering results; S1-49 gives one measured case of a model-written check (right for 44 %).
10. Lines 477-483 and 1295 (few tries, then discard): supported by S1-37 and S1-47 (redo whole; regenerate);
    opposed under another condition by S1-48 (10 to 15 rounds against a sound critic raised the pass share).
11. Lines 898-908 (the opening rule of group 9 (a); "The share of misses at a given openness is not known"): S1-12
    has the rule in three forms and no threshold; S1-23 has one measured case of summaries first; S1-28 one product's
    budget.
12. Lines 563-567 (M from the pass share): S1-49 adds a bound from the selector (a plateau; a quarter of reachable
    cases lost at selection).
13. Lines 999-1000 (the merger session as the weak path): S1-47 gives the field's alternative (regenerate from the
    present base) and S1-44 a table for when.

### (d) New places where two or more mechanisms compete (the record has eleven)

| # | the place | the mechanisms | what would settle it |
|---|---|---|---|
| 1 | the size of a piece and when it is cut | one block per slot (S1-2); more pieces than slots, cut beforehand (record, group 1); the outermost independent level (S1-7); split on demand after k start costs (S1-41); a measured order (record, group 7) | the start cost of each kind of worker in tokens and seconds (Q3, Q13) and the spread of place times |
| 2 | what kind of answer the locator gives | a proved superset (S1-9 to S1-11, S1-24); a ranking by likelihood (S1-12, S1-23, S1-30, S1-31) | the discovered set per job for each, on the same jobs; whether a round may admit discovered places |
| 3 | a shared accumulating location | in the spanning piece, first (record); as a reduction, last (S1-5); behind a forwarding form (S1-47) | whether any piece reads the combined result during the round; how many such locations a job has |
| 4 | who draws the borders (adds to the record's row 11) | own places of output slices (S1-17); owner or folder (S1-45); the file and its summary (S1-29); a planner (S1-42) | the share of places in exactly one slice; the share of a job's edits that are body-only |
| 5 | a closed set of places or a growing one (adds to row 3) | static: ordered beforehand (S1-32); dynamic: extended after each edit (S1-25) | the share of places whose kind of change is fixed by the request; the discovered set |
| 6 | which summaries a worker sees | by global reference count (S1-28); by distance from its place (S1-12; record 9 (a)); by rank against the request (S1-31); by cause (S1-27) | reads of what was not given, per rule, on the same places |
| 7 | a change that spans borders | one piece with both sides, first (record, device (i)); a forwarding form so both names hold during the round (S1-47) | whether the code admits a forwarding form; the cost of the removing step |
| 8 | finding the fault of a join (adds to row 6) | a whole check per join; a batch, then each failing check per piece (S1-46); interference by slices, no run (S1-18); suspects by slices (S1-19); every pair joined in the background (S1-43) | a check's time against the number of pieces; the share of faults that need two pieces |
| 9 | a piece that is stale or conflicts | merged by a model (v2); regenerated (S1-47); cancelled on a new revision (S1-38); restarted or suspended (S1-33) | the cost of one piece against the cost of holding or merging |
| 10 | the loop through a check (adds to row 4) | many rounds against a sound critic (S1-48); few tries, then discard (record, group 3) | the miss share of the check for that kind of place; faults found later by number of tries |
| 11 | how many variants | from the pass share (record, group 4); up to what the selector separates (S1-49) | the cases in which a right variant existed and was not chosen |

### (e) What would have to be measured, cheapest first

By a program on code and history already on disk (no model, no tokens; each still needs his word as an experiment):
1. The share of places that lie in exactly one output's slice, per repository (S1-17).
2. For the places of past multi-file changes: the pairs a ladder of cheap tests proves independent (S1-3, S1-4).
3. The share of call edges, and of changed places, that the map must mark "maybe": dynamic dispatch, names from
   strings, files that are not code (S1-15).
4. |affected(W)| over the map's size for the written places of past changes, by plain and by matched reachability
   (S1-9, S1-10), and the places missed at distance 1, 2, 3 (S1-12).
5. From past changes' diffs: the share of edits that are body-only against signature, field, class or import
   (S1-24, S1-29); the candidate, discovered and false-positive sets where a plan was recorded (S1-20).
6. Reads by last writer in three classes, on past multi-file changes (S1-8); shared accumulating locations per
   change (S1-5).
7. Co-change rules on the repository's own history: recall and precision at loose and strict thresholds (S1-30).
8. The time of the summary stage and of one query on the map (S1-10, S1-14).

By running code in a container (no model):
9. Places that no test executes; the tests that reach each place (S1-16, S1-19).

With model requests (tokens; the record's own list, section 6, with these added):
10. The start cost of a worker of one request and of a session, in tokens and seconds (S1-41; Q3, Q13).
11. Inclusiveness and S-Ratio of a model-made starting set on our jobs (S1-23, S1-20).
12. What selection loses among passing variants; how often a model-written check is right (S1-49).
13. The miss share of a look by a model on planted faults (S1-48; the record's Q10).
