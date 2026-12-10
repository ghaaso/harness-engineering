
---

## C. Locating as a measured step: by rules, by history, by models

### S1-20. The impact sets and their measures: starting, candidate, actual, discovered, false-positive
- From: P52-1, P52-2, P52-3, P52-4, P52-5, P52-6, P52-21 (impact-analysis lecture after Tripathy and Naik ch. 6,
  `kit-arch-2026-12-01/C/t4-impact-lecture/lecture4.txt` 17-67, 138-140); P50-31 (CodePlan 4.3, `codeplan/paper.txt`
  898-946); P50-41 (Agentless, `agentless/paper.txt` 637-645, 763-779).
- In the field: from the request a starting set (SIS); from analysing it a candidate set (CIS); after the change the
  actual set (AIS), which "is not unique" since "one can implement a CR in many ways"; found only while implementing:
  the discovered set (DIS, "an underestimation"); candidates not touched: the false-positive set (FPIS). "The error in
  impact estimation can be computed as (|DIS| + |FPIS|)/|CIS|." Recall = |CIS ∩ AIS|/|AIS|; precision = |CIS ∩
  AIS|/|CIS|. Adequacy: inclusiveness = 1 if AIS ⊆ CIS and 0 otherwise, and "An inadequate approach is in fact
  useless ... the actual modification will be certainly affected by errors". Sharpness: ChangeRate = |CIS|/|System|,
  wanted ≪ 1. Adherence: S-Ratio = |AIS|/|CIS|. Amplification = |indirectly impacted|/|directly impacted|, expected
  near 1. The trade: "For a larger CIS, the probability of identifying all actual impacts is higher; the down side is
  that many false positives are encountered" (lines 20-67 [opened]). For a tool that suggests: low precision "will
  waste software maintainers' time, and maintainers will stop using them"; low recall means they "will miss to change
  some entities, thereby introducing defects" [account]. The same counts on model systems: matched, missed and
  spurious blocks; a patch is in the right place if it "edits a superset of all locations in the ground truth patch"
  [account].
- In the kit: CIS is the set of places a round is opened with; AIS is what was landed; DIS is every place written or
  needed that was not in the round (the "work found while working" of the record's section 5, row 3); FPIS is every
  prepared place that was not used.
- Law carried: the six formulas as they stand, per job. They put a number on two things the record leaves as words:
  the record's group 2 (prepare three to five times more places than are used) is a chosen S-Ratio of 0.2 to 0.33
  [mine]; closing preparation during a round is safe exactly when DIS is empty (inclusiveness 1).
- Condition carried: AIS not unique carries in full: two workers given one request touch different places, so recall
  against one landed change understates. Costs differ in the kit as in the field: a false positive made by a program
  costs nothing (the record's group 2, kind (a)); a miss costs a round's delay or a fault.
- Size carried: none in the teaching text. Sizes for the kit come from S1-23, S1-26, S1-30 and S1-31. To be
  measured: DIS and FPIS per job (list (e) 5); this is the record's measurement 15 with its two halves named.
- Group: `new: locating`; 2 (how much is prepared).
- Competes with, depends on: gives the scale on which S1-9 to S1-31 are compared; it does not choose between them.
- Opened: `lecture4.txt` 17-67.

### S1-21. The ripple of a module as a number: how many of its definitions leave it, weighted by where they land
- From: P52-18, P52-19 (lecture, section 4, `lecture4.txt` 101-135).
- In the field: inside a module a 0-1 matrix Zm says which occurrence of a variable passes its value to which (it is
  reflexive and transitive); Xm says which occurrence passes to which other module (through a global, an input
  parameter, an output parameter); Vm marks the definitions; C holds each module's cyclomatic complexity. "Logical
  ripple effect" of m = (Vm Zm Xm C)/|Vm|; stability is its reciprocal. Example: three definitions, one reaching one
  module and three another, arbitrary complexities: 4/3 = 1.33, stability 0.75. Condition: the matrices and the
  general formula are pictures missing from the copy; the example's complexities are "arbitrary". [account]
- In the kit: a number per place, computable by a program from def-use facts: the more of a place's definitions
  escape, and the heavier the receivers, the more a change there spreads.
- Law carried: ripple(place) = Σ over its definitions that reach other places of the weight of each receiving place,
  divided by its number of definitions. C → any stated weight of a receiver (its size; its number of dependants).
- Condition carried: needs def-use inside a place and across places; a map from syntax alone may not hold Zm.
- Size carried: none beyond the worked example.
- Group: `new: locating`; 1 (a ranking of candidates for the spanning piece).
- Competes with, depends on: against out-degree in the map (S1-11) and against change frequency (S1-30) as the
  ranking of "where a change spreads".
- Opened: account only; the formula in general form was not seen by anyone.

### S1-22. From the request to the first places: no program does it alone
- From: P52-7, P52-9 (lecture 2.1, `lecture4.txt` 69); P52-105, P52-111 (aider's blog, `t5-aider/repomap-blog.txt`
  53-102, 277-301); P50-42 (Agentless 6.1-6.2, `agentless/paper.txt` 1083-1279).
- In the field: mapping a request's concepts onto code is the concept assignment problem: "difficult to fully
  automate ... because programs and concepts do not occur at identical levels of abstractions, thereby necessitating
  human interactions". Search by name "often fails when the concepts are hidden in the source code, or when the
  programmer fails to guess the program identifiers" (line 69 [opened]). A tool built on models, in 2023: "relies on
  the user to specify which source files will need to be modified". On 300 benchmark issues classified by hand: about
  half give the file; exact lines in fewer than 10 %; 10 % lack the information needed; 5 % carry a misleading
  suggestion; solve rates are highest where the location is given in words and lowest with no clue, and there a fixed
  pipeline does worse than agents that search. [account]
- In the kit: the starting set comes from the request by a model turn, by the owner, or by execution (S1-16) where
  the behaviour can be run. Everything after it (S1-9 to S1-21) is a program's.
- Law carried: none as a formula. The carried statement is a limit and whose it is: the problem's (the request does
  not name code).
- Condition carried: holds for requests in words. Does not arise for a job that starts from a failing check or from
  a named symbol.
- Size carried: from the benchmark: half of requests name the file [account]; for the owner's jobs not counted.
- Group: `new: locating`; the record's "what stays the problem's" (its section 0, point 5).
- Competes with, depends on: S1-23, S1-28 and S1-31 are the model-side and learned-side ways of making this step.
- Opened: `lecture4.txt` 69.

### S1-23. Narrowing by a model in fixed stages, each on a shorter text: files from the tree, elements from skeletons, lines from code
- From: P50-34, P50-35, P50-36, P50-37 (Agentless, sections 3.1, 4, 5.2.1, `agentless/paper.txt` 321-452, 602-613,
  806-921).
- In the field: (1) the repository as an indented tree of names plus the issue go to a model, which lists files;
  embedding retrieval over chunks (after the model names irrelevant folders) adds files; the two lists are combined.
  (2) For those files a skeleton (class and function headers, fields, signatures, comments) goes in one request; the
  model names classes and functions. (3) Their full code goes in; the model names edit locations; this is sampled
  four times and the four sets are kept apart. Sizes (share of 300 issues whose true edit locations remain; mean
  lines kept): files by the tree 78.67 %; by embedding 67.67 % without and 70.33 % with the folder filter; combined
  81.67 % at 3,424 lines. Elements from skeletons 58.33 % at 698 lines; from complete files 53.67 % at 778 lines.
  Edit locations: greedy 50.67 % at 189 lines; straight from files 47.00 % at 208; four samples merged 56.33 % at
  342; four samples apart 48.33 to 49.67 % at 165 to 213 each (`agentless/paper.txt` 810-921 [opened]; the table's
  rows are told apart by the cost column: the unfiltered embedding row is the dearer and the worse one, as the body
  says). The body's reason for the whole-file loss: "LLMs cannot handle long context very well, so providing the
  entire file contents can confuse the model". Limit: with no location clue in the issue, searching agents do better.
- In the kit: a locator made of a few model requests on program-made summaries, with a known loss at each stage.
- Law carried: recall at the end is the product of what each stage keeps: here 0.82, then 0.58, then about 0.50 of
  all issues; text shown falls 3,424 → 698 → about 190 lines. More text per stage lowered recall in both comparisons
  (whole files against skeletons; files straight to lines). Two unlike locators kept more than either alone (78.67
  and 70.33 → 81.67). Sampling the last stage and merging raises recall (50.67 → 56.33) and text (189 → 342 lines).
- Condition carried: one benchmark of Python issues, one model, single-issue jobs; measured against one known
  patch, which understates (S1-20: the actual set is not unique). Whether a job of many places behaves so is unknown.
- Size carried: as a ceiling for a model-made starting set on that benchmark: the true places survive to line level
  in about half of the cases, to file level in about four fifths. Inclusiveness (S1-20) is therefore far from 1: a
  round opened on such a set alone needs a way for discovered places to enter.
- Group: `new: locating`; 9 (a) (summaries opened by level).
- Competes with, depends on: against S1-9 (a program's superset) and S1-31 (a ranker). Supports the record's group
  9 (a) with a measured case of "a summary first, the full text only below it".
- Opened: `agentless/paper.txt` 806-921.

### S1-24. A rule table from the kind of change to the relation to follow: body, signature, field, class, import
- From: P50-27, P50-28, P50-29 (CodePlan 2.2, `codeplan/paper.txt` 402-552); P52-32 (the audit's copy); P52-23
  (lecture 5.2: call, use, define relations and file layout).
- In the field: a dependency graph over code blocks with seven relation pairs (parent/child and construct; imports;
  base/derived class; overrides; calls; instantiates; uses a field), built from syntax trees; each merged edit is
  classified (method body, method signature, field, class declaration, constructor signature, import; added,
  modified, deleted) and the graph is updated at the change site only. Then: "When the body of a method M is edited,
  we perform escape analysis ... to identify if any object accessible in the callers of M ... has been affected ...
  If yes, the callers of M ... are identified as affected blocks. Otherwise, the change is localized to the method
  and there are no affected blocks. If the signature of a method is edited, the callers and methods related to it
  through method-override relation ... are affected", in the graph before and after; a field: "the statements that
  use F, the constructors of C and sub/super-classes of C"; a class: "the methods that instantiate it and its
  sub/super-classes"; an import: "the statements that use the imported module". Assumed: "there is no use of a newly
  added class or an import"; "we have found the rules in Table 1 to be adequate" (`codeplan/paper.txt` 526-552
  [opened]). Whether a flagged site really needs an edit is left to the model. Limits: S1-15's list; and "It trusts
  the LLM's response for change-may-impact analysis" (lines 1572-1576 [opened]).
- In the kit: the program-made step that turns "this place will be changed in this way" into the places to add to
  the round, and the test of v2's D98: a body-only change that does not escape adds nothing.
- Law carried: affected(change) = Rel(D, B, r(kind)) ∪ Rel(D', B, r(kind)), r being the table; for a body change,
  ∅ unless escape. To use it before the work, the kind of change must be known before the work: for a place where
  the request fixes the kind (a rename, a new parameter, a moved field) the affected set is computable beforehand;
  where the kind is only known after the write, the set is computable only after it (S1-25).
- Condition carried: typed code, static relations. Unknown: how often the kind of change at a place is known from
  the request.
- Size carried: on its six repositories (2 to 97 files changed), rules plus model left 2 of 672 target blocks
  unedited (all in one Python task) [mine, summed from P50-32's rows, which are read from a scrambled table]. Two of
  the six repositories are not public.
- Group: `new: locating`; 1 (which items span borders: every signature, field, class and import change does; a body
  change does only if it escapes).
- Competes with, depends on: against S1-9 (follow every edge) as the narrower, kind-aware walk; depends on S1-15 for
  "escapes"; feeds S1-8 (the write sets).
- Opened: `codeplan/paper.txt` 526-552, 1542-1582.

### S1-25. The plan grows with the work: obligations are added after each edit, and a check closes the loop
- From: P50-23, P50-24 (CodePlan 1, 2.1, 7, `codeplan/paper.txt` 131-392, 1602-1611); P52-20, P52-25 (lecture 5,
  `lecture4.txt` 137, 337-433); C50-17 (learning file R 2.1, through LANE-C line 397).
- In the field: seed edits trigger derived edits; a plan graph of obligations (block, instruction, pending or done)
  is extended after every merge with the blocks S1-24 names, until none is pending; then the oracle runs and its
  errors seed the next pass. Why online: "the edit actions are carried out by an LLM whose results cannot be predicted
  before-hand and the state-space is unbounded". The textbook's loop is the same with a person: change, find related,
  change; "A Guru is consulted when the maintenance engineer cannot identify more entities"; and "Gurus rarely exist
  and comprehensive test suites are generally incomplete". The learning file: "A plan fixed before the run cannot
  adapt to what is found". Limit of the built system: "it currently focuses on updating one block at a time"
  (`codeplan/paper.txt` 1578-1582 [opened]). Sizes: tasks of 2 to 97 files; a second pass was needed "due to the
  inherent variability" of the model, with no block added or lost between passes. [account]
- In the kit: the open form of a round: the set of places is not closed; each landed place can add places.
- Law carried: places(t+1) = places(t) ∪ affected(edit at t) by S1-24; stop when no place is pending and the check
  passes. In this form the derived places are a function of the edits made, not of the request.
- Condition carried: the field's own built form is serial (one block at a time); nothing in it says how the loop
  behaves with many writers at once. A place added while its neighbours are being written is the record's case of
  two pictures of one state (its group 8).
- Size carried: none for how many places are derived per seed (the table that holds it is scrambled in the copy).
  For the owner's jobs: files per job median 3, mean 7 (C50-24; `MEASUREMENTS.md` line 409 [opened]).
- Group: 2 and the record's section 5, row 3 (work found while working); `new: locating`.
- Competes with, depends on: against closure during a round (the record's group 2, point 5) and against S1-32's
  static case. What decides between them is S1-24's condition: how much of the kind of each change is known before
  it is made: list (d) 5.
- Opened: `codeplan/paper.txt` 1542-1582; `MEASUREMENTS.md` line 409.

### S1-26. A check that fails says where a rule is broken, not where the change belongs
- From: P50-30, P50-32 (CodePlan 4.2, 5.1, 5.3, `codeplan/paper.txt` 845-884, 960-1248).
- In the field: applying the seed and then repairing whatever the build or the type checker reports fails in two
  named ways. Changes of behaviour that break no rule are not flagged (a return value changed; a new parameter with a
  default; a body that now expects a new key; a missing initialisation). And the error sits at the wrong end: "an
  error may manifest in a derived class's overridden function signature mismatch, but the fix is necessitated in the
  base class's virtual function signature"; the build also "may obscure subsequent errors, only displaying selected
  errors at a given time" (`codeplan/paper.txt` 1121-1137 [opened]). "Oracles ... aim to detect errors and hence will
  only flag code that violates certain rules. This is not aligned with the task of propagating changes" [account].
  Sizes: with the same context given, repair by the oracle alone left unedited 69 of 151 target blocks on one
  repository and 101 of 438 on another (the table's 337 matched; the body's "437" does not add up to 438 with 101
  missed, lines 1113-1114 [opened]), 6 of 58, 5 of 10, 3 of 4 and 10 of 11 on the others: 194 of 672 [mine, summed];
  and it added blocks the target does not have (13 and 25 on the first two).
- In the kit: a failed check is a selector (the record's group 4) and a look (group 3); used as the locator of what
  to change next it misses silent places and points at the dependant, whose "repair" undoes the intended change.
- Law carried: places-found-by-check ⊆ places that violate a checked rule; derived places that violate none are
  outside it at any number of passes.
- Condition carried: met by any check that tests rules of form (compiler, type checker, linter) and by tests that
  predate the change. A check written from the request for the new behaviour is another thing (S1-49).
- Size carried: the field's 29 % unfound is for migrations and small edits on six repositories; not carried as a
  rate. It bounds from below what a repair loop without a locator leaves undone there.
- Group: 3 and 7 (the loop through the check); `new: locating`.
- Competes with, depends on: against the record's group 7 read as "the check sorts, the rest goes round" where the
  round's places were never complete: the loop converges on the checked rules, not on the request.
- Opened: `codeplan/paper.txt` 1106-1137.

### S1-27. What an edit request is given: the place whole, its surroundings as signatures, and the earlier changes that caused it
- From: P50-25, P50-26, P50-33 (CodePlan 2.1, 2.3, 5.2, `codeplan/paper.txt` 361-373, 572-646, 1254-1368); P50-38
  (Agentless 3.2, `agentless/paper.txt` 459-484, the window and the edit form).
- In the field: the block to edit in full inside a sketch of its class (other members as declarations, bodies
  folded), so that the output goes back "without ambiguity"; spatial context (related code reached over the graph);
  temporal context (every earlier edit on the path from the plan's roots to this node, as before and after, with the
  cause stated: "B calls A"); the order: task, earlier changes, causes, related code, code to change. Without both
  contexts on one repository: missed blocks 0 → 39, then 30; spurious 0 → 4, then 52 and 54 over three passes
  (without spatial context the model "may incorrectly perceive missing code elements and attempt to create them").
  The other system: a window of ±10 lines round each location, joined with "...", and the answer as search-and-replace
  edits, "more cost-efficient ... more reliable and accurate" than whole code. Sizes: prompt templates of 75 to 81
  lines; one repository for the ablation; the two contexts were removed together. [account]
- In the kit: the content of one request for one place, and so of the margin: signatures of what it uses; and for a
  place that exists because another place changed, that change as before and after with its relation.
- Law carried: no formula. Two directions with one measured case each: no causal context → misses; no surrounding
  signatures → invented places. The second is a source of spurious writes that a margin prevents.
- Condition carried: the temporal part exists only for derived places, and only after the causing change is made:
  inside one closed round it is available for the spanning piece's changes (done first) and for nothing else.
- Size carried: agrees in kind with the record's B4 (a description of the neighbour's finished change, about 130
  tokens, removed 98 % of meet-only failures in one constructed setting); here: one repository, 151 blocks.
- Group: 9 (a) and 1 (the margin).
- Competes with, depends on: depends on S1-24 (which earlier change is the cause) and S1-29 (signatures as the
  stable summary). Competes with giving whole files (S1-23's measured loss; S1-28).
- Opened: account only.

### S1-28. A map of the whole repository in a fixed budget: definitions with their signatures, ranked by how often they are referenced
- From: P52-106, P52-107, P52-108, P52-109, P52-110 (aider's documentation and blog, `t5-aider/repomap-docs.txt`
  53-151, `repomap-blog.txt` 108-273).
- In the field: sending everything "won't work for even moderately sized repos"; hand-picked whole files are "a bulky
  way to send code context": the model "doesn't need to see the entire implementation ... it just needs to understand
  it well enough to use it". The map lists files with their key symbols and "the critical lines of code for each
  definition", from syntax trees (definitions and references by tree-sitter, 17 grammars), and is cut to a budget by
  "a graph ranking algorithm, computed on a graph where each source file is a node and edges connect files which have
  dependencies"; what is kept is "the ones which are most often referenced by other portions of the code". If the
  model needs more it names files and they are added. Sizes: the budget "defaults to 1k tokens" and grows "when no
  files have been added to the chat". Limits: "This alone may give it enough context" is worded "may"; the ranking
  algorithm is not specified; no measurement is given. [account]
- In the kit: a candidate for the root of the record's tree of prefixes (group 6): one program-made text every
  worker of a job reads, the same for all, so cacheable once.
- Law carried: content = top of the symbols by reference count that fits B tokens. No law of what B buys.
- Condition carried: the field's form relies on a second turn ("ask for more files"); a worker that is one request
  has none, so what the map lacks has to be in its margin beforehand (S1-9) or the place is discarded and reopened.
- Size carried: 1k tokens is the product's default, not a result.
- Group: 9 (a) and 6.
- Competes with, depends on: ranking by global reference count (this) against opening by distance from the place
  (the record's group 9 (a); S1-12) against ranking by the request (S1-31): three rules for which summaries a worker
  sees: list (d) 6.
- Opened: account only.

### S1-29. Facts made per file from syntax alone and joined on demand; an edit inside a body never changes them
- From: P51-71, P51-72, P51-73, P51-74, P51-75, P51-76 (GitHub's stack graphs, `t5-stackgraphs/blog.txt` 97-268);
  P52-39 (the audit's note of its limits); P52-61, P52-62, P52-64, P52-65 (rust-analyzer's architecture,
  `t3-rustanalyzer/architecture.md` 72-200).
- In the field: "at index time ... we look at each file completely in isolation"; "At query time ... We can load the
  graphs for each of the files"; a name binding is a path from reference to definition that a symbol stack admits.
  Why: a binding can change because "it was an intermediate file that changed"; without per-file facts every change
  means re-analysing everything, "quadratic in the number of changed files, rather than linear". No build and no
  repository configuration are needed. In the analyzer: "syntax tree is built for a single file. This is to enable
  parallel parsing of all files"; parsing never fails (a tree plus a list of errors); a per-file summary "stable over
  modifications to function bodies"; and the stated invariant: "typing inside a function's body never invalidates
  global derived data". Limits: the per-file scheme stops before data flow through parameters, inheritance and
  generic types (left open in the post). Sizes: none. [account]
- In the kit: the map's unit is the file and its outward summary; margins are made of summaries. A piece that edits
  bodies only leaves every other piece's margin true for the whole round; a piece that changes a summary is, by that
  fact, a spanning item.
- Law carried: summary(file) is a function of that file's text only; body edit ⇒ summary unchanged ⇒ no other
  piece's inputs change. Map build cost is linear in changed files and parallel over files.
- Condition carried: holds for languages where the outward face of a file is syntactic. Broken where the face
  depends on inference through other files (inferred return types, re-exports, macros, decorators that register).
- Size carried: none.
- Group: 1 (the test for "spans a border") and `new: invalidation and reuse`.
- Competes with, depends on: gives S1-34 its comparison (summary before and after). The cheap, syntactic counterpart
  of S1-15's escape question; where they disagree S1-15 is the safer.
- Opened: account only.

### S1-30. What changed together before is likely to change together again: rules mined from history, with their measured hit rates
- From: P51-1, P51-2, P51-3, P51-4, P51-5, P51-6, P51-7, P51-8, P51-9, P51-10, P51-11, P51-12, P51-13, P51-14,
  P51-15, P51-16 (Zimmermann and others 2005, `zimmermann/paper.txt` 21-850); P52-35 (the audit's copy); P52-22,
  P52-24, P52-26 (lecture 5.2: co-change records, same developer, similar names).
- In the field: commits are regrouped into transactions (same author and message, at most 200 s apart; changes of
  more than 30 entities dropped as merges); a rule x1 ⇒ x2 has a support count (transactions holding both) and a
  confidence (that count over the transactions holding x1); rules are mined on demand for the current change only
  (about 0.5 s a query, against "several days" for all rules). It finds coupling "that cannot be detected by program
  analysis": across languages, to documentation, to data files. Sizes over eight projects (`zimmermann/paper.txt`
  554-659 [opened]): given one changed entity, at loose thresholds (support 1, confidence 0.1), suggestions come in
  66 % of queries, hold 33 % of what was changed with it, are right 29 % of the time, and the top three hold a right
  one in 70 %; at file level 82 %, 25 % and 72 %; for changes to existing entities only, recall 44 %. As a warning of
  a forgotten change at strict thresholds (confidence above 0.9, support 3): it fires for 3 % of missing items (one
  in 33), is right in more than two of three, and raises a false alarm on 2 % of finished transactions. "One can
  either have precise suggestions or many suggestions, but not both." Conditions [account]: under a month of history
  to reach its level; very old history lowers it; weighting recent changes lifted recall 0.24 → 0.28 on one project
  and nothing on another; new entities "cannot be predicted from history"; renames are not followed; rules reflect
  "good practices as well as bad practices". The lecture's other sources (same developer; similar names, with "False
  positives: Similar names may be unrelated") come with no sizes.
- In the kit: two separate uses, at the two ends of the threshold. Loose: a source of candidate places that syntax
  cannot see (S1-15's list), feeding S1-20's candidate set. Strict: a look at hand-back that says "this job usually
  also touched X".
- Law carried: conf(x1 ⇒ x2) = count(x1 ∪ x2)/count(x1), mined for the job's places only; candidates = consequents
  above (support, confidence). As a look, its miss share m (the record's Q10) on forgotten places is 0.97 by the
  field's count, with 2 % false alarms: a layer that almost never fires and is mostly right when it does.
- Condition carried: needs the repository's own history in logically separate commits; the kit's own landings
  become that history afterwards. Broken on a new repository and for new code.
- Size carried: as above; by the record's group 3 law, a layer with m = 0.97 lowers a fault share by 3 % [mine].
  As a locator, recall about a third at precision under a third: inclusiveness (S1-20) is not approached.
- Group: `new: locating`; 3 (a layer with a measured m).
- Competes with, depends on: complements S1-9 (different links). Gives likelihoods, so by S1-3 it can add places to
  a round and can never remove a dependence: list (d) 2.
- Opened: `zimmermann/paper.txt` 554-659.

### S1-31. A learned ranker of the files a job will touch: what this repository measured, and what any such model is bound by
- From: C50-21, C50-22, C50-23 (the owner's file-prediction track, through LANE-C lines 405-417); C50-8, C50-9,
  C50-10, C50-11, C50-15, C50-16 (his learning files, through LANE-C lines 373-396).
- In the field: this repository's own record, second-hand through the earlier field file. Files are ranked from history
  counts (joint change weighted by one over the commit's size), imports and folders. Sizes: about one right file in
  seven among the top ten (precision at 10 about 0.14); the top 200 hold 79 to 99 % of the right files; every learned
  form ended within about 0.015 of plain counting; 86 to 95 % of right files are tied to another right file, yet "a
  file tied to some top-10 file is right only 1.7 to 2.7 times as often as other" files
  (`docs/program/hypotheses/GRAPH-TRANSFORMER-HYBRID-2026-11-30.md` lines 86, 108, 111 [opened]; the other figures
  [account]); right files with no history and no link that it cannot reach: 30, 66 and 21 % by repository; three
  repositories, all in training. Another system (86 Python repositories): "a right node outside the extracted
  subgraph cannot be recovered". Bounds on any such model: a model with one vector per file cannot tell apart two
  files with the same surroundings, so the prediction must be a relation between the request and each file; "a mean
  or a softmax cannot count"; a table per file "says nothing about a file or a repository it has not seen"; transfer
  is shown only inside one family of graphs; "All of the data is still a sample" (one person's 564 jobs); "a
  predictor used before the work may read only what exists before the work".
- In the kit: a ranked list of files as a candidate set, wide (top 200) or narrow (top 10).
- Law carried: none; sizes only. At 200 files the list is near a superset and proves nothing; at 10 files most
  entries are wrong.
- Condition carried: the account gives "79 to 99 % in the top 200" and "30, 66 and 21 % unreachable" side by side;
  the two are not reconciled there and the source was opened at three lines only. Not shown on a repository outside
  training (his ruling: the model is to work on one it was not trained on).
- Size carried: ChangeRate (S1-20) of a 200-file candidate set is 200 over the repository's files; S-Ratio at the
  measured median of 3 files a job is 3/200 [mine].
- Group: `new: locating`.
- Competes with, depends on: against S1-23 (a model on summaries) and S1-9 (a program's walk) for the candidate set;
  same standing as S1-30 under S1-3.
- Opened: `GRAPH-TRANSFORMER-HYBRID-2026-11-30.md` lines 86, 108, 111 (by search); LANE-C not opened beyond its
  ledger lines.
