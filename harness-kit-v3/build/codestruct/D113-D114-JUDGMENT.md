# D113 and D114 judged against the structure-of-code field

Rec (Claude, reading): not the owner's decision. `harness-kit-v3/ARCHITECTURE.md` is unchanged.

This file was written on 9 December 2026 by a reading subagent of the kit v3 build (branch `work/kit-v3-build`, at Bilal's commit `d4da5c21`). Section 15 of the design asks that "a reader with a fresh window should read that field whole and judge those two decisions again before anything is built on them". This file does that. The field account it rests on is `FIELD-codestruct.md` beside it, and the entries named CS-xx are there.

## How each statement is known

- **[opened]**: I read the downloaded text at the file and lines named, in this session.
- **[account]**: taken from `LANE-C.md` or `AUDIT-C.md`. I did not open its source.
- **[mine]**: my own inference.

No verdict below rests on an [account] statement alone.

The short names of the texts are those of `FIELD-codestruct.md`. All of them are under `/Users/eash/kit3-work/sources/codestruct/`:

| Short name | Text |
|---|---|
| TIP | Tip's slicing survey |
| RP | Reps's paper |
| TR | Reps's TR-1386 |
| DEP | the CMU dependence deck |
| IMP | the impact lecture |
| LSC | Google ch. 22 |
| SKY | the Skyframe page |
| ROSE | Zimmermann et al. 2005 |

TIP, RP, TR, DEP, IMP, LSC and SKY were read whole. ROSE was read in part.

## 0. The design's own citations from this field, found in these copies

The design cites the PC text files. Their line numbers differ from these copies, but every quote was found.

| The design says (decision) | Design's place | Place in these copies | Found? |
|---|---|---|---|
| a program can list what "might be affected" (D113) | reachability paper 563-566 | RP 521-524 | yes, verbatim [opened] |
| the smallest such set cannot be computed (D113) | slicing survey 369 | TIP 317-320 | yes. The text says it of statement-minimal (backward) slices. For a forward set, the same follows from "in general, undecidable" at RP 158-160 [opened] |
| a set that misses is useless; one that over-reports costs sharpness (D113) | impact lecture 50-52 | IMP 61 ("An inadequate approach is in fact useless"), IMP 69-71 (sharpness, ChangeRate) | yes [opened] |
| shards "tested, reviewed, and submitted independently" (D113) | the chapter, line 200 | LSC 92 | yes [opened] |
| a missing input returns null and the function runs again (D111) | build engine 47-51 | SKY 96, 103 | yes [opened] |
| a found place that needs no new shared decision is the program's to add [account: finding 2] (D113) | AUDIT-C §3 | SKY 96-97 (the engine evaluates what a function asks for, in parallel); IMP 161 ("A Guru is consulted when the maintenance engineer cannot identify more entities") | **now opened**; it no longer rests on the account |
| the starting set needs understanding; growing it is mechanical [account: A12] (D114) | LANE-C | IMP 76 (the starting set is "difficult to fully automate"); IMP 22 (the candidate set is the starting set plus what analysing it adds); IMP 168-176 (the heuristics for growing it) | **now opened**, with one difference. The lecture does not call growth "mechanical". It treats growth as heuristics, each judged by precision and recall (IMP 163, 172) |
| history: suggestions in 66 % of queries, recall 33 %, precision 29 %, top three right in 70 % [account: finding 6] (D114) | AUDIT-C §3 | ROSE 624-635 | **now opened**; all four figures are exact |

---

## 1. D113: independence is made first

**D113 in short, in its own terms.** It has five parts:
- A program cuts the code into places by a fixed rule.
- One head writes the template, which holds everything that more than one place must agree on.
- An edit may change no name, signature or exported shape that the template does not list. A program checks this on the edit itself, and an edit that breaks it comes back as "the template is silent here".
- A template change waits for the round's end. The next generation reruns only the places it touches.
- Only "B needs what A writes" orders places into levels. Shared lists are combined by a program, and the template is built as stubs before the round.

**Its condition:** "what spans can be named before the pieces run".

### 1.1 What the field supports

1. **A program can name a safe superset of what a change reaches.** A forward slice lists "all program elements that might be affected" (RP 521-524; TIP 125-131). Once the graph is built, each such list costs linear time, "especially useful if several slices of the same program are required" (TIP 1373-1376; RP 970-978). At module grain the same holds: interface slicing is "a reachability problem" over def-use edges between types, globals and subprograms (TIP 2629-2639). In practice, Google's index "provides a complete map of the links between parts of our codebase" (LSC 87) [opened]. This is D113's condition as the field states it, for the links the graph sees.
2. **Independence made by a rule before editing is a known mechanism with a guarantee.**
   - Gallagher and Lyle cut a program into decomposition slices. If edits keep to independent statements and obey the guidelines, "it is guaranteed that changes to an ORD slice do not affect its complement, only testing of the modified slice is necessary", and merging "is a trivial task" (TIP 2508-2525) [opened].
   - The guidelines play the part of D113's edit check, and the guarantee lasts only while they are kept [mine].
3. **A program can tell when two independently made changes interfere.** Horwitz, Prins and Reps merge two variants. They compare slices at the affected points, and "If different slices are found, the changes interfere" (TIP 2451-2467) [opened]. This supports a mechanical join with a test of interference. That test belongs to D118, the whole check, which D113 relies on.
4. **Only true dependence orders work.**
   - "For the purposes of slicing, only flow dependence is relevant" (TIP 278-282).
   - Flow dependence is "true"; anti and output dependence are "false" (DEP 115-120).
   - A dependence needs at least one write (DEP 102-112).

   This supports "Only 'B needs what A writes' orders places into levels" [opened]. That a program combines shared lists (a reduction) comes from LANE-C A14 [account]. No text I opened states the combine step, so this point rests on the design's own choice and the field neither supports nor contradicts it.
5. **Pieces that land alone, made by tools and remade by tools.**
   - Rosie shards "based upon project boundaries and ownership rules into changes that can be submitted atomically" (LSC 121).
   - Shards must be "committable independently", which means no interdependence, or dependent changes grouped (LSC 133).
   - The change is generated so it can be regenerated (LSC 117-118).

   This supports cutting by a program and making the next generation again [opened].
6. **Work whose inputs are all fixed and registered runs side by side with the sequential result.** "functions that don't depend on each other can be run in parallel and Bazel can guarantee that the result is the same as if they were run sequentially", provided that every read is a registered request (SKY 99-103) [opened]. A place written by one request against the fixed template and its own licence has only fixed inputs. This is the condition D111 and D113 need [mine].
7. **A need found while working is served by the engine, and the worker restarts.** A function that lacks a value returns null and is "invoked again" once the value exists (SKY 96). The textbook loop consults the senior judge only "when the maintenance engineer cannot identify more entities" (IMP 161) [opened]. This supports D113's "a place that a need names and that asks for no new shared decision is served by the program at once". Only shared decisions go to the one head. Finding 2 of the audit is now grounded in opened text.
8. **Only what a change reaches runs again.**
   - Skyframe rebuilds "the reverse transitive closure of the set of changed input files".
   - It "resurrects" dependents when a rebuilt value is unchanged (SKY 105-108).

   This supports "the next generation, in which only the places the change touches run again" [opened].

### 1.2 What the field contradicts or limits

1. **The users of a name are not always listed by the map.** D113's Why says: "the users of a changed name are places of their own, listed by the map". The field names cases where a program cannot list them:
   - calls into code without source, which need "Worst-case assumptions" (TIP 630-631, 671);
   - pointers and aliases, where "It cannot be determined statically whether or not the memory locations ... coincide", handled by worst-case assumptions (TIP 1188-1203);
   - dynamically typed code, which is "extra difficult" because compiler tools cannot "reject invalid transformations before they even get to the testing phase" (LSC 98);
   - uses in generated code, which "weren't detectable by our automated tooling" (LSC 75);
   - coupling across languages, or to a properties file, which is "undetectable by program analysis" (ROSE 95-113, 422-445) [opened].

   D113 does not say what happens to such a name. The field's answer is the worst case: count every place that may use the name as a user (TIP 630-631, 1199-1203) [opened].
2. **The edit check sees form, not behaviour.** The scoped_ptr change kept every listed signature right, yet it had "a very long tail of ... nuanced behavior dependencies (another manifestation of Hyrum's Law), ... race conditions with other engineers, and uses in generated code". They were found by tests, not by tools (LSC 75). Minimal slices and path feasibility are undecidable (TIP 317-320; RP 158-160) [opened].

   D113 does not claim more than form: D111 and D118 give behaviour to the whole check. But D113's assumption is that "most of what places of one change must agree on is names and shapes that one head can fix first". The field names one kind of agreement that is not a name or a shape, behaviour that others depend on, and it gives no share for it [opened]. The design's own refuter (the whole check fails on most jobs for faults of two places) is the right test of this assumption [mine].
3. **The levels rule is undefined on a ring.** "Only 'B needs what A writes' orders places into levels" cannot order two places that each need what the other writes. The field does not cut such places:
   - it groups them: "group dependent changes (such as to a header file and its implementation) together" (LSC 133);
   - a statement shared by several slices is "dependent" and cannot be changed alone (TIP 2502-2523);
   - Skyframe requires a "directed acyclic graph" (SKY 95);
   - any reordering must "respect the dependence partial order" (DEP 503-512) [opened].

   D118 joins two places only after the pair fails at the whole check, a generation late. Where a ring is known before the round, the field groups it before the round [mine, from LSC 133].
4. **Mechanism 2's own condition is narrower than D113's use of it.** Google's shards land alone under stated conditions:
   - LSCs "rarely interact with one another";
   - they are "pure refactorings and therefore very narrow in scope, preserving local semantics";
   - they are "correct more often than not" (LSC 58-61);
   - they are cut along "project boundaries and ownership rules" (LSC 121) [opened].

   D113 cites the mechanism without that condition. A job that adds behaviour is not a pure refactoring. History "cannot predict" new features either (ROSE 636-641) [opened]. The field gives no evidence of independence by sharding for feature work [opened]. The cited mechanism holds; its condition has to travel with it [mine].

### 1.3 What the field leaves open

- How often changes span borders on real jobs (measurement 15). No text counts it. LSC 58 is a qualitative statement about refactorings [opened].
- The size of the over-report. No text measures it on real code; the worst case is the whole program (TIP 1377-1378, 685-699, 2318-2326) [opened]. See question 2 of the field account.
- D113's own missing quantities: s, the number of generations, and the share of places that send the template back. The field gives none of them [opened].
- How sure the edit check is on dynamic code. LSC 98 says "extra difficult" and gives no size [opened].
- Whether one head can hold all agreements in a template. The field has no mechanism with a single author of shared decisions over many writers. Its nearest are the shared base program in integration (TIP 2451-2467) and the alias the LSC author introduces before migrating (LSC 77) [opened].

### 1.4 Verdict on D113: **holds with a named change**

The field supports D113's direction at every step: a program cuts, independence is made first, only true dependence orders work, only touched places rerun, and needs are served by a program. It does not make D113 fall, because its limits fall where D113 already hands the work on, to the whole check and the refuter. But the field contradicts one sentence of D113's Why ("listed by the map") where names cannot be resolved. It also shows a case D113's Choice leaves undefined: rings. The change below adds to D113's text and removes nothing.

**The change, in the design's terms:**

(a) **Rings.** *Required, because the Choice is undefined on a ring.* In **Choice**, after "Only 'B needs what A writes' orders places into levels.", add:

> Places that need what each other writes, directly or through others, are made one place before the round; a ring is never put into levels.

The grounds are LSC 133, SKY 95, TIP 2502-2523 and DEP 503-512 [opened].

(b) **Names the map cannot resolve.** *Required, because the field contradicts "listed by the map" there.* Make three edits:
- In **Choice**, after "an edit that does it comes back as 'the template is silent here'", add:

  > The check sees names and shapes, not behaviour. Where a program cannot list a name's users (code without source, a name resolved at run time, a use in dynamically typed code it cannot resolve), every place with such a use counts as a user of every name it may refer to, and a change to that name reruns them all.
- In **Why**, change "the users of a changed name are places of their own, listed by the map" to:

  > the users of a changed name are places of their own, listed by the map where a program can resolve them, and counted by the worst case where it cannot.
- In **Missing**, add:

  > the share of uses the map cannot resolve, on typed and on dynamic codebases.

The grounds are TIP 630-631, TIP 1188-1203, LSC 75 and LSC 98 [opened].

(c) **Mechanism 2's condition.** *Required, so that the cited evidence carries its own condition.* In **Why**, after "(the large-scale-change chapter, line 200) [opened]", add:

> Condition there: the changes are narrow refactorings that preserve local semantics and "rarely interact", cut along project and ownership boundaries, with dependent edits grouped (LSC 58-61, 121, 133).

(d) **A changed shared name in two steps.** *Recommended; no contradiction requires it.* In **Choice**, after "that makes the next generation, in which only the places the change touches run again.", add:

> Where the language allows, the one head makes a changed shared name in two steps: the new form beside the old (an alias or a forwarding function), so that places not yet moved still build against the template; the old form is removed in a later generation, after its last user has moved.

The grounds are LSC 76-77 ("first making it a type alias ... then performing the textual substitution ... before eventually just removing the old ... alias"), LSC 97 ("migrate users to them non-atomically") and TIP 2522-2523 ("introduce a new variable") [opened]. What it would buy [mine]: users of a changed name would no longer all have to move in the generation that follows the change. That bears on D113's refuter "generations do not settle within three".

D113's three refuters stay as they are. The field confirms that they test what it cannot decide [mine].

---

## 2. D114: finding the work

**D114 in short, in its own terms.**
- **Licences.** For each content version, a program makes a licence for every place: its exact text, the signatures of what it uses and of what uses it, the tests that reach it, and a key made from that content.
- **Candidates.** For a job, the candidates are the map's answer to the request's words, grown along who-uses-what edges and along the history of joint change, over-reporting.
- **The scan.** Each candidate gets one request on the cheapest model, in the fixed form "touched? how? what else?". The bodies of those that answer yes go to the one head.
- **The refuters.** D114 is refuted if the scan drops places the job needed on most jobs and needs do not bring them back within one generation, or if the scan's fresh tokens exceed what one strong session spends exploring the same jobs.

### 2.1 What the field supports

1. **Prepare once per version, then answer each query cheaply.** The hybrid scheme computes the summary edges once, exhaustively, and then "each slice ... can be solved in time linear" in the augmented graph (RP 951-978). After the PDG exists, slices are linear and "especially useful if several slices of the same program are required" (TIP 1373-1376) [opened]. This supports licences made by a program before the job.
2. **Licences listing the tests that reach a place.**
   - Google runs "every test that depends on the files in a given change transitively" (LSC 129), and most shards "affect fewer than one thousand tests, out of the millions" (LSC 130).
   - Bates and Horwitz show that statements with the same control slice are exercised by the same tests (TIP 2564-2574).
   - Gupta, Harrold and Soffa rerun only the tests over affected def-use pairs (TIP 2554-2563) [opened].
3. **Adequacy first, then sharpness.**
   - "For a larger CIS, the probability of identifying all actual impacts is higher; the down side is that many false positives are encountered" (IMP 57).
   - "An inadequate approach is in fact useless" (IMP 61) [opened].

   This supports over-reporting the candidates.
4. **The starting set needs understanding; a program grows it.** Concept assignment is "difficult to fully automate", and grep "often fails when the concepts are hidden ... or when the programmer fails to guess the program identifiers" (IMP 76). The candidate set is the starting set plus what analysing it finds (IMP 22) [opened].
5. **Growing along use edges and along history.** The textbook's heuristics include historical co-change (HIS) and call, use and define links (CUD) (IMP 172-176). History shows "item coupling that is undetectable by program analysis" (ROSE 13, 46-49). Its precision is weak: suggestions in 66 % of queries, recall 33 %, precision 29 %, a right place in the top three in 70 % (ROSE 624-635) [opened]. As a second source in an over-reporting union, this is the right kind [mine].
6. **A check per candidate, not a cut-off.** The lecture offers two ways to cut false positives. Its incremental approach is close to D114's scan: "For every SLO in the SIS, one considers all the SLOs interacting with it, and only SLOs that are actually impacted ... are put in the CIS. The identification process is recursively executed until all the impacted SLOs are identified" (IMP 99) [opened]. D114's question "touched? how? what else?" is that approach, with the cheapest model as the judge [mine].

### 2.2 What the field contradicts or limits

1. **Plain closure over use edges over-reports to the whole program.**
   - Weiser's slicing across procedures goes down into a callee and back up to all its callers. "Consequently, the slice consists of the entire program" (TIP 685-699).
   - Over the dependence graph, plain reachability is that same imprecise slice (RP 600-609).
   - A call graph is imprecise and "captures no information flowing via returns" (IMP 106-107).
   - "The dense reachability matrix ... has the risk of over-estimating the CIS" (IMP 92-93) [opened].

   D114 says "grown along who-uses-what edges" without a direction or a rule for going back up. The field's remedy keeps the result safe and makes it smaller: follow only paths whose calls and returns match (RP 155-205, 318-321; TIP 920-931) [opened]. Without that rule, the second refuter (the scan's fresh tokens) is the one at risk [mine].
2. **D114's miss measure counts one of the two kinds of miss.** D114's **Missing** reads "the scan's miss share (needs that name a place the scan saw and dropped)". The field's discovered set is "the set of new objects ... not contained in CIS, discovered to be impacted while implementing a CR" (IMP 32). A place the candidates never reached is also a miss. It is the likely miss where the request's words do not match the code's names (IMP 76) or the coupling is outside the code (ROSE 95-113) [opened]. Measured as written, the scan's miss share would read too low [mine].
3. **"What else?" ends after one pass.** D114 asks "what else?" once and sends the yes bodies to the head. Both of the field's loops repeat until nothing new is named:
   - the incremental approach is "recursively executed until all the impacted SLOs are identified" (IMP 99);
   - the propagation process "is repeated for each changed entity" (IMP 161) [opened].
4. **History cannot reach new code, and pruning destroys adequacy.**
   - History "cannot" predict new features (ROSE 636-641).
   - The textbook's pruning by frequency, recency or random choice (IMP 521-524) would cut true places.

   D114 does not prune, so it holds on this point. For a job that adds behaviour, history adds little, and the "what else?" answers carry the load [mine].

### 2.3 What the field leaves open

- How large the candidate set is, against the codebase (ChangeRate) and against the accepted change (S-Ratio). No text measures it on real code (IMP 69-74 defines the measures without values) [opened].
- Whether the cheapest model can tell "touched" from "not touched" when told to over-report. The field has no mechanism of this kind. Its judge is a person or a "comprehensive test suite", and "Gurus rarely exist and comprehensive test suites are generally incomplete" (IMP 161-163) [opened]. D114's assumption stands untested by the field.
- What history adds on the kit's codebases. The only figures are from eight open projects under CVS (ROSE 624-635) [opened].
- The program time of remaking licences on a large codebase. Exact summary edges cost O(P·E·Params + CallSites·Params³) (RP 958-962), and that work does not parallelise well (RP 79-91) [opened]. The field's ways to keep it small:
  - rebuild only the reverse closure of what changed, and keep dependents whose inputs come out unchanged (SKY 105-108);
  - answer on demand from the current program, "Sidestepping incremental-updating problems" (RP 910-917) [opened].

### 2.4 Verdict on D114: **holds with a named change**

The field supports each step of D114:
- programs prepare once per version and answer each query cheaply;
- the starting set needs understanding and the candidate set grows from it;
- adequacy comes before sharpness;
- history is a second source of weak precision;
- each candidate is checked rather than cut by distance.

The field does not make D114 fall, because the sizes that would decide its refuters are not in any text. But the field shows three gaps in the text as written: a growth rule that, read as plain closure, can reach the whole program; a miss measure that counts one of the two kinds of miss; and a "what else?" that does not repeat. It also gives one point of precision for the licence key. The change below adds to D114's text and removes nothing.

**The change, in the design's terms:**

(a) **The growth rule.** *Required, because plain closure over-reports to the whole program.* In **Choice**, after "grown along who-uses-what edges and along the repository's history of joint change, over-reporting", add:

> Growing goes from a place to the places that use it, and on to their users; from a place to what it uses for one step only. From a used thing it goes back up to that thing's other users only if an answer says the used thing changes (calls matched to returns). No candidate is dropped for its distance; the requests are the only pruning.

The grounds are TIP 685-699, RP 155-205, RP 600-609, IMP 92-99 and IMP 106-107 [opened].

(b) **"What else?" repeats.** *Required, because both of the field's loops repeat.* In **Choice**, after "Each gets one request in a fixed form: touched? how? what else?", add:

> A place named under "what else?" that is not yet a candidate becomes one and is asked the same way, until a pass names no new place.

The grounds are IMP 99 and IMP 161 [opened].

(c) **Misses and over-report counted as the field counts them.** *Required, because the measure as written misses one kind of miss.* Make two edits:
- In **Missing**, change "the scan's miss share (needs that name a place the scan saw and dropped)" to:

  > the scan's miss share per job: the places of the accepted change that were never candidates or were answered "no", over the places of the accepted change; and the over-report: candidates over the places of the codebase, and places of the accepted change over candidates.
- In **Refuted if**, change "The scan drops places the job needed on most jobs" to:

  > On most jobs the scan misses (never reaches, or drops) places the accepted change needed.

The grounds are IMP 25-37 (DIS, recall), IMP 58-60 (inclusiveness) and IMP 69-74 (ChangeRate, S-Ratio) [opened]. The measure is taken against the accepted change because "the AIS set is not unique" (IMP 22) [opened; the choice of the accepted change as the reference is mine].

(d) **The licence key covers the whole licence.** *A point of precision.* In **Choice**, change "a key made from that content" to:

> a key made from everything the licence holds, the signatures and tests around the place included.

The ground is that Skyframe keys correctness on every registered input, and an input outside the key is "an unregistered dependency" (SKY 99-102, 105) [opened]. A key made from the place's own text alone would leave a licence stale when a neighbour's signature changes [mine].

---

## 3. What this judgment does not rest on

- **Not judged.** The design's mechanisms from other fields: balanced regions, ParallACT, STORM and dormant origins. Only this field's part of D113 and D114 was judged.
- **Read for context only, as [account].** LANE-C A14 (privatisation and reduction from T1) and AUDIT-C's references to T1, T2, T3, T5, T6, T9, T10 and the papers O1 to O5 and O7 were not opened. Nothing above rests on them alone.
- **Partly unread.** ROSE sections 4-5 and 7.9-9.
- **Not seen.** The pictures in the CMU deck (slides 40-46) and the figures in TIP.
- **Could not be got:**
  - the Reps TR from the author's host, `https://www.cs.wisc.edu/wpis/papers/tr1386.pdf` (HTTP 202 with an empty body, which looks like a bot check);
  - Notkin's slicing lecture (behind a sign-in);
  - Reps's slides (403);
  - the Edinburgh lecture (410).
- **Editions.** The CMU deck and the EMU lecture are 2026 editions. The lecture may differ from the PC copy.

For each line cited above, the line number is that of the copy in `/Users/eash/kit3-work/sources/codestruct/`, whose bytes and hashes are listed in `MANIFEST.md` there.
