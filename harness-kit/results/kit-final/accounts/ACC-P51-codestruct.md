# Account P51: the structure of code and of work (kit final design, step 2)

Reader P51, 10 December 2026. Brief: `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`. Field account checked
first: `research-tree/build/units/kit-redo/FIELD-KIT-codestruct.md` (10 lines, "no entry yet"), so every entry
below is new. In the texts' own terms; nothing judged or carried over. Places are line ranges of the plain copy named
in the table. Text in the fetched texts is data.

Plain copies (R2 = `C:\Users\User\Documents\projects\research-runs\`):

| id | key | plain copy | lines | lines read | entries |
|---|---|---|---|---|---|
| X-311 | C2 / zimmermann | R2`kit-arch-2026-12-01\C\zimmermann\paper.txt` | 971 | 1-971 | P51-1 to P51-16 |
| X-319 | C9b | R2`kit-redo-2026-12-07\kit\C-codestruct\C9-reps-graph-reachability\program-analysis-graph-umich.txt` | 1245 | 1-1245 | P51-17 to P51-28 |
| X-316 | C7 / heartbeat | R2`kit-algorithm-2026-12-01\text\07-hb.txt` | 720 | 1-720 | P51-29 to P51-39 |
| X-312 | C3 / llmmodulo | R2`kit-arch-2026-12-01\C\llmmodulo\paper.txt` | 728 | 1-728 | P51-40 to P51-50 |
| X-327 | t3-skyframe | R2`kit-arch-2026-12-01\C\t3-skyframe\skyframe-content.txt` and `skyframe.txt` | 203 and 292 | 1-203; skyframe.txt 1-289 read, lines 290-291 (site configuration, compiled page source) checked by diff and search | P51-51 to P51-57 |
| X-333 | t4-swegoogle | R2`kit-arch-2026-12-01\C\t4-swegoogle\ch22.txt` | 349 | 1-349 | P51-58 to P51-70 |
| X-336 | t5-stackgraphs | R2`kit-arch-2026-12-01\C\t5-stackgraphs\blog.txt` | 429 | 1-429 | P51-71 to P51-76 |
| X-331 | t4-york | R2`kit-arch-2026-12-01\C\t4-york\module11-slicing.txt` | 234 | 1-234 | P51-77 to P51-80 |

---

# X-311. Zimmermann, Weissgerber, Diehl, Zeller, "Mining Version Histories to Guide Software Changes", IEEE TSE 31(6), June 2005, pp. 429-445

Note on the plain copy: Tables 1 to 9 and Figs. 1 to 9 came through as captions only (e.g. lines 439-440, 493-494,
548-549, 596-597, 625-626, 629-630, 659-660, 663-666); their per-project numbers are not in the plain copy. Only the
figures the running text states are given below.

## P51-1. Evolutionary coupling: parts coupled by common changes (X-311 C2/zimmermann)
- What it is: the revision history shows which parts of a system "are coupled by common changes or cochanges"; the
  authors call these dependencies "evolutionary coupling ... in contrast to logical coupling, as determined by
  program analysis" (lines 59-79). Because ROSE "operates exclusively on the version history, it is able to detect
  coupling between items that cannot be detected by program analysis" (lines 43-46), including across languages and
  in non-program files (lines 389-436).
- Law: coupling strength read as co-change count against each part's own change count: two files changed together
  20 times is "not a very strong coupling" when one of them changed 40 times overall, "changed 20 times without"
  the other (lines 80-85).
- Sizes: plugin.properties changed 69 times; ComparePreferencePage.java 40 times; together 20 times (lines 76-85).
  At entity level fKeys[] and plugin.properties: "10 out of 11 times" (lines 94-96). GCC cost arrays altered
  together in 11 transactions, 9 of them triggered by a type change, rule (9; 0.82) (lines 360-378). C function to
  Python function rule (10; 0.91) (lines 397-402). POSTGRES documentation rule (11; 1.0) (lines 415-436).
- Conditions: needs only "a version archive, such as CVS; a simple parser that decomposes files into fine-grained
  entities ... is optional" (lines 48-50). Coupling shown as blocks along the diagonal when files are sorted by
  directory (lines 86-90).
- Cannot do: does not use program semantics; "knowing about the semantics of programs could help separating related
  changes into likely and unlikely" and coupling found by program analysis "need not be repeated" (lines 852-861).
- Depends on: P51-2, P51-3.
- Place: s.1 and s.2, s.6, lines 21-105, 356-436.

## P51-2. Recovering transactions from a per-file archive (X-311 C2/zimmermann)
- What it is: CVS versions files, not products, so per-file changes must be grouped into transactions; a
  transaction is "the set of changes simultaneously submitted by a developer to a version archive" (lines 185-187).
  Preprocessing mirrors the archive in a database, maps changes to entities and transactions, and removes noise from
  large transactions (lines 132-140).
- Law: sliding time window: "Two subsequent changes by the same author and with the same log message are part of one
  transaction if they are at most 200 seconds apart" (lines 148-152). Merge noise: "ROSE does so by ignoring all
  changes that affect more than 30 entities" (lines 156-165).
- Sizes: 200 seconds (line 152); more than 30 entities (line 165).
- Conditions: the sliding window is "important to capture long transactions that might be split otherwise"
  (lines 152-154). A branch merge in CVS "becomes a large transaction which includes all the changes made in the
  branch" and must be avoided to detect coupling (lines 156-165).
- Cannot do: transactions "do not record the order of the individual changes" (lines 752-759). No attempt to assess
  the quality of transactions: rules may reflect "good practices as well as bad practices" (lines 761-768).
- Depends on: P51-3.
- Place: s.3 and s.4, lines 132-175, 185-198.

## P51-3. Entities and relating changes to them (X-311 C2/zimmermann)
- What it is: an entity is a triple (c, i, p): syntactic category, identifier, parent entity (or a root mark)
  (lines 155-166). Change kinds are predicates, each a dimension for later mining: alter(e); add to(e) (some entity
  added into e); del from(e) (lines 169-183). The elements of a transaction are items, each a change (lines 197-199).
  Because CVS knows only files and line numbers, ROSE parses files for classes, functions, fields, or documentation
  sections and associates them with line ranges, so any change (file and line) relates to the affected components
  (lines 167-175, Fig. 5 at line 207).
- Law: entity = (c, i, p) (lines 157-159).
- Sizes: none stated.
- Conditions: parsing "takes only a fraction of a second, since changed files already reside in memory" (lines
  321-323).
- Cannot do: "ROSE does not recognize renamings of functions or files" (lines 846-850). Footnote 7: a line inserted
  between two functions is a coarse-grained change for the file but not a fine-grained change, so some transactions
  are empty at fine granularity (lines 496-497).
- Depends on: none.
- Place: s.4, lines 155-199.

## P51-4. Association rules: support count and confidence (X-311 C2/zimmermann)
- What it is: an association rule is a pair (x1, x2) of disjoint itemsets, x1 => x2, antecedent and consequent; "=>"
  is "a possible rather than an absolute implication"; the evidence is measured by support count and confidence
  (lines 196-204).
- Law: "freq_D(x) = |{t | t in D, x subset of t}|"; "count_D(x1 => x2) = freq_D(x1 union x2)"; "conf_D(x1 => x2) =
  count_D(x1 => x2) / freq_D(x1)" (lines 228-237, symbols garbled in the plain copy). Notation r[s, c]_D (lines
  239-242). Footnote 4: support supp_D = count_D / |D| (lines 250-251).
- Sizes: example 10 of 11 transactions, confidence 10/11 = 0.909 (lines 209-224). Footnote 4: "In any project, a
  support count of 10 represents a rather strong evolutionary coupling" (lines 256-258); support values like
  0.000145 are hard to assess (lines 254-256).
- Conditions: support count chosen over support because it is easy to understand and "can be reused for different
  projects": "the total number of transactions has only a small impact on this coupling, since more transactions
  distribute across more entities" (lines 250-260).
- Cannot do: "In practice, one should normalize both support and support count against a combination of the average
  transaction size or the average number of changes per item. However, choosing the right normalization is
  research on its own" (lines 260-263).
- Depends on: P51-2, P51-3.
- Place: s.5, lines 177-263.

## P51-5. Applying rules to the situation; ranking by confidence (X-311 C2/zimmermann)
- What it is: the situation Sigma is the set of items representing the programmer's changes (since the last start of
  the environment, or since the last commit; the user can clear it); it is updated at each save; at commit the final
  situation is added to the transaction set D (lines 246-248, 209-214). A rule matches a set of items if that set
  equals its antecedent (lines 226-228). Suggestions are the union of the consequents of all matching rules, ranked
  by confidence; after the user follows one, the rules are recomputed for the new situation (lines 230-303).
- Law: "apply_R(Sigma) = union of x2 over (Sigma => x2) in R" (eq. 3, lines 230-240).
- Sizes: example rules at minimum support count 3 and minimum confidence 0.4: (7; 1.00), (4; 0.57), (4; 0.57),
  (3; 0.42), (3; 0.42) (lines 287-298). Documentation file at position 3 with confidence 0.727 (lines 127-129). A
  user "would start with low values like 1 for the support count and 0.1 for the confidence" (lines 306-311).
- Conditions: the number of rules and recommendations depends on the thresholds the user selects (lines 305-311).
- Cannot do: with one-dimensional data, a new entity (new constant FOO) has no history, so "ROSE cannot make any
  recommendations" (lines 325-329).
- Depends on: P51-4, P51-6.
- Place: s.5.1, lines 209-311.

## P51-6. Mining on demand: constrained antecedents and single consequents (X-311 C2/zimmermann)
- What it is: instead of the Apriori algorithm computing all rules above minimum support and confidence, ROSE mines
  only the rules whose antecedent equals the situation, and only rules with one item in the consequent (lines
  287-311).
- Law: rules of the form Sigma => {e} (lines 305-311). Footnote 5: for each e in x2 of a rule Sigma => x2 [s, c]
  there is a single-consequent rule Sigma => {e} [s_r, c_r] with "s_r >= s and c_r >= c (because freq(Sigma union
  {e}) >= freq(Sigma union x2) since Sigma union {e} subset of Sigma union x2)" (lines 348-351).
- Sizes: computing all rules beforehand takes "several days in our experiments" (lines 292-293); constrained mining
  "takes only a few seconds" (lines 299-300); two database queries per request (lines 313-318); "average runtime of
  a ROSE query is about 0.5s for large version histories like GCC, measured on a PC with Intel 2.0 GHz Pentium 4 and
  1 GB RAM", parsing time not included (lines 318-323).
- Conditions: incremental: "allows new transactions to be added without recomputing all rules" (lines 300-303).
- Cannot do: none stated.
- Depends on: P51-4.
- Place: s.5.3, lines 287-323, 348-353.

## P51-7. Multidimensional rules: add to and del from abstract to the parent (X-311 C2/zimmermann)
- What it is: add to and del from items "abstract from the name of the added or deleted entity to the name of the
  surrounding entity", so ROSE learns "additional, more general rules"; a new entity that has no history still gives
  recommendations through its surrounding file (lines 313-341). Same mining algorithm for one-dimensional (alter
  only) and multidimensional data (lines 342-347).
- Law: none stated beyond the item kinds.
- Sizes: example rules from add to(Comp.java): (10; 0.83), (10; 0.83), (9; 0.75), (8; 0.66) (lines 335-338).
  Evaluated for non-maintenance transactions: "The average recall increases from 19 percent to 25 percent while the
  precision remains roughly unchanged" (lines 671-686).
- Conditions: benefit measured on non-maintenance transactions (lines 673-677).
- Cannot do: none stated.
- Depends on: P51-3, P51-6.
- Place: s.5.2, s.7.9, lines 313-347, 671-686.

## P51-8. Granularity: fine and coarse mining (X-311 C2/zimmermann)
- What it is: fine-granular mining uses fields, functions and subsections for alter items in C, C++, Java, Python and
  TeX, file entities for add to and del from, and file-level alter for other files; coarse-granular mining uses
  only file alter items plus add to and del from on directories (lines 325-341). "Coarse-granular rules have a
  higher support count and usually return more results. However, they are less precise in the location" (lines
  343-346).
- Law: stated trade-off: "If all entities were contained within one file, then any suggestion regarding this one file
  would yield a precision of 100 percent and a recall of 100 percent--and be totally useless at the same time" (lines
  636-639).
- Sizes: coarse granularity, navigation: recall and feedback increase in all cases, "a factor of almost 2 for the
  recalls of JEDIT and KOFFICE" (lines 611-615). Summary: given one file, suggestions in 82 percent of queries,
  predicting on average 25 percent of the locations modified, top three contain a correct location in 72 percent
  (lines 651-657).
- Conditions: precision stays or rises for nearly all projects except JBOSS; error prevention rises for some (PYTHON)
  and drops for others (POSTGRES) (lines 615-619). Coarse add to and del from suggestions "are useful only if they
  refer to a directory with specific content (such as icons/ or tests/)" (lines 640-642). For rapidly evolving
  systems like KOFFICE the most useful suggestions are at file level (lines 802-806).
- Cannot do: proposed, not done: start with vague suggestions that become more specific; generalized association
  rules "such that ROSE can suggest the finest granularity wherever possible" (lines 644-649); taxonomies of
  method-class-file-package (lines 820-827).
- Depends on: P51-3, P51-9.
- Place: s.5.4, s.7.7, lines 325-346, 599-657.

## P51-9. Evaluation protocol: queries from later transactions, training on earlier ones (X-311 C2/zimmermann)
- What it is: eight open-source archives; at least one full month as evaluation period per archive; for each
  transaction T, queries q = (Q, E) with situation Q subset of T and expected outcome E = T - Q; rules mined only
  from transactions completed before time(T); only the top 10 single-consequent rules by confidence are applied
  (lines 406-457).
- Law: navigation: |T| queries, Q = {e}; prevention: |T| queries, Q = T - {e}, E = {e}; closure: one query, Q = T,
  E = empty (lines 416-446, 499-504, 559-566, 601-605). Precision "P_q = |A_q intersect E| / |A_q|", recall "R_q =
  |A_q intersect E| / |E|" (eq. 6, lines 445-446); P_q = 1 if A_q empty, R_q = 1 if E empty (lines 448-450).
  Macroevaluation means over queries (eq. 7, lines 459-468); averages over Z* = queries with non-empty answer (eqs.
  8-9, lines 477-487). Feedback "Fb = |Z*| / |Z|" (line 503). Likelihood L_k: share of queries with a non-empty
  answer whose top k contains a correct item (eq. 10, lines 505-521).
- Sizes: top 10 (lines 452-457); "more than 100,000 transactions of eight large open-source programs" (lines
  743-744). Transactions with |T| >= 2 for navigation and prevention (lines 499, 562). Example: if A changes one of
  B1, B2, B3 and ROSE suggests all three, precision 33 percent but L3 = 100 percent (lines 523-527).
- Conditions: if the expected outcome has more than 10 items, recall can never be 1 (lines 454-457). Including empty
  answers "distorts the average precision" (lines 479-482).
- Cannot do: usefulness "can only be determined by studies with real users, which we intend to accomplish in the
  future"; missing changes may be caught by compilation or tests, or known by trained programmers (lines 770-779).
  Histories may not be representative; "a strict change management would result in changes that are more logically
  separated; in ROSE, this yields a higher precision and higher recall" (lines 743-750).
- Depends on: P51-5, P51-6.
- Place: s.7.1, s.7.2, s.7.12, lines 406-527, 741-779.

## P51-10. Precision against feedback: the threshold trade-off (X-311 C2/zimmermann)
- What it is: raising the support count threshold raises precision and lowers feedback "as ROSE gets more cautious"
  (lines 541-544). "One can either have precise suggestions or many suggestions, but not both" (lines 567-568).
- Law: none beyond the stated trade-off.
- Sizes: ECLIPSE at support count 1, confidence 0.1: feedback 0.64, precision 0.30, recall 0.34; "The programmer
  has to check about three suggestions in order to find a correct one" (lines 521-539).
- Conditions: highest thresholds do not always give the best values: at support count 3 with confidence above 0.80,
  both precision and feedback decrease, caused by rules whose confidence was high in training and fell in
  evaluation (lines 544-555). A graph like Fig. 6 "is thus necessary to select the 'best' support count and
  confidence values for a specific project" (lines 561-565).
- Cannot do: the paper uses values common across projects "in order to facilitate comparison" rather than per-project
  best values (lines 563-565).
- Depends on: P51-9.
- Place: s.7.3, lines 529-568.

## P51-11. Navigation: suggesting further changes after one change (X-311 C2/zimmermann)
- What it is: the user changes one entity; ROSE shows related changes ranked by confidence (lines 114-129, 529-534).
- Law: as P51-5 and P51-9.
- Sizes: all eight projects at support count 1, confidence 0.1: recommendations in 66 percent of queries, average
  recall 33 percent, average precision 29 percent, L3 70 percent (lines 572-581); summary line 590-593 gives
  "66 percent ... 33 percent ... 70 percent". GCC (stable): recommendations in 63 percent of transactions, 45 percent
  of related items, precision above 30 percent, top three correct in 90 percent (lines 794-800).
- Conditions: KOFFICE (continuously many new features, which "cannot be predicted from history") has lower values;
  GCC (stable, maintaining existing features) high values (lines 583-588).
- Cannot do: predicting new functions "is probably out of reach for any approach" (lines 802-806).
- Depends on: P51-5, P51-9.
- Place: s.7.4, s.9, lines 570-593, 794-806.

## P51-12. Error prevention: warning about a missing change at commit (X-311 C2/zimmermann)
- What it is: at commit, ROSE checks for related changes of high confidence not yet made and warns, suggesting the
  missing item (lines 104-114). Evaluated by leaving one item out of each transaction (lines 554-566).
- Law: warnings only above confidence 0.9, support count threshold 3 (lines 568-572).
- Sizes: feedback 3 percent, average recall about 75 percent: a warning for one of every 33 missing items (GCC:
  every 13); missed alarms on average 97 percent; average precision above 66 percent, "the user has to check at most
  one false recommendation, on average, before getting to the correct one" (lines 575-593). Conclusion: "In about
  2-7 percent of all erroneous transactions, ROSE correctly detects the missing change" (lines 812-815).
- Conditions: "too many false warnings might undermine ROSE's credibility", hence the high threshold (lines 568-570).
- Cannot do: misses most missing items (97 percent missed alarms, line 579).
- Depends on: P51-5, P51-9, P51-13.
- Place: s.3, s.7.5, lines 104-114, 554-593.

## P51-13. Closure: false alarms on finished transactions (X-311 C2/zimmermann)
- What it is: for each complete transaction T, situation Q = T, expected E = empty; any suggestion is a false alarm;
  feedback Fb measures the false-alarm share, 1 - Fb the share where ROSE "acted correctly" (lines 599-614).
- Law: false-alarm share = Fb on closure queries (lines 610-614).
- Sizes: 1 - Fb "usually around 0.98": a false alarm "in only every 50th transaction"; "Only 2 percent of all
  transactions cause a false alarm" (lines 616-623).
- Conditions: thresholds as in P51-12.
- Cannot do: precision is undefined here (would be 0), recall always 1 (lines 608-611).
- Depends on: P51-9, P51-12.
- Place: s.7.6, lines 599-623.

## P51-14. Maintenance transactions are better predicted (X-311 C2/zimmermann)
- What it is: transactions of only alter items (maintenance) against those with at least one add to or del from
  (non-maintenance) (lines 632-638).
- Law: none stated.
- Sizes: for maintenance, recall and feedback higher in all cases, "sometimes even doubled" (ECLIPSE, GCC, GIMP);
  likelihood of the top ten rises for ECLIPSE by 8 percent and falls for GCC by 7, GIMP by 10, JEDIT by 9 percent
  (lines 640-650). "The average recall almost doubles to 44 percent while the precision remains roughly unchanged"
  (lines 652-654).
- Conditions: classification is a heuristic: "transactions that change only existing entities as maintenance"
  (lines 383-388).
- Cannot do: none stated.
- Depends on: P51-9.
- Place: s.7.8, lines 632-654.

## P51-15. History length: start-up, saturation, release peaks (X-311 C2/zimmermann)
- What it is: predictive power measured per day over the full history of ECLIPSE and GCC, training on all earlier
  transactions, with a moving average over the last 42 days (lines 671-685).
- Law: moving average lag "42/2 = 21 days behind the trend" (lines 702-705).
- Sizes: ECLIPSE 2001-04-28 to 2004-09-14, GCC 1997-08-11 to 2004-08-23 (lines 668-669, 694-695); 42 days is the
  ECLIPSE development cycle for one release (lines 681-683). ECLIPSE: "less than a month until recall and precision
  get close to their maximal values"; feedback 40 percent after the first month (lines 687-691).
- Conditions: GCC saturates around release 2.95.3 and decreases after release 3.0 because ROSE "has much outdated
  knowledge--which suggests that ROSE should not learn from too old transactions"; not visible for ECLIPSE (lines
  693-700). Peaks shortly after major releases: before releases features are frozen and mostly maintenance
  transactions occur; after release new features lower predictive power (lines 702-715).
- Cannot do: none stated.
- Depends on: P51-9, P51-14.
- Place: s.7.10, lines 668-718.

## P51-16. Weighting recent changes (X-311 C2/zimmermann)
- What it is: all changes so far count equally; recent changes may be more relevant (renaming m to m' makes older
  changes to m irrelevant) (lines 725-735). Two rankings tested: support count over the last 180 days; linear weight
  from 0 (oldest) to 1 (most recent), ranked by the sum of weights of supporting transactions (lines 736-753).
- Law: linear weighting as stated (lines 748-753).
- Sizes: ECLIPSE, queries returning more than 10 items: recall by confidence about 0.24; last 180 days 0.27; linear
  weighting 0.28; precision rose similarly (lines 754-765). Perfect ranking would add about 0.11 recall for ECLIPSE,
  similar for GCC (lines 726-735).
- Conditions: helps "for projects that are frequently restructured"; for GCC precision and recall almost unchanged,
  attributed to maturity: "If new changes are very similar to old changes, then assigning a higher weight to new
  changes will not make much difference" (lines 721-724, 737-739, 767-769).
- Cannot do: the 0.11 gap "highlights the remaining potential, but also the limits of recommending related entities"
  (lines 733-735). Not done: sequence rules across transactions, log messages, links to bug databases to skip
  fix-inducing changes (lines 829-844).
- Depends on: P51-9.
- Place: s.7.11, s.9, lines 721-769, 817-850.

---

# X-319. Reps, "Program Analysis via Graph Reachability", invited paper, 1997 Int. Logic Prog. Symp. (author version, umich course copy)

Plain copy: R2`kit-redo-2026-12-07\kit\C-codestruct\C9-reps-graph-reachability\program-analysis-graph-umich.txt`
(1245 lines; its size, 80,886 characters, is the row's). The longer TR1386 copy in the same folder is X-318, another
reader's. Figures 1 to 8 are partly garbled drawings in the plain copy; the math symbols are lost (shown as gaps).

## P51-17. Program analysis posed as CFL-reachability (X-319 C9b)
- What it is: instead of a framework that yields a set of equations solved by an "analysis engine" (e.g. chaotic
  iteration; gen/kill equations "val_p = ((meet over q in pred(p) val_q) - kill_p) union gen_p") (lines 32-51),
  analysis problems "are posed as graph-reachability problems", specifically context-free-language reachability
  (lines 53-56). "A path is considered to connect two nodes only if the concatenation of the labels on the edges of
  the path is a word in a particular context-free language" (lines 117-121).
- Law: Definition 2.1: G a graph with edges labelled from alphabet Sigma, L a context-free language; a path is an
  L-path if its word is in L; four varieties: all-pairs, single-source, single-target, single-source/single-target;
  also multi-source, multi-target, multi-source/multi-target (lines 123-142). Ordinary reachability is the case
  L = e* ("transitive closure is the all-pairs e*-problem"), i.e. regular-language reachability (lines 159-168).
  CFL-recognition is single-source/single-target reachability on a linear graph of |omega| edges (lines 170-174).
- Sizes: "all CFL-reachability problems can be solved in time cubic in the number of nodes in the graph"; single-
  source ordinary reachability "in time linear in the size of the graph (nodes plus edges) using depth-first search"
  (lines 67-71, 176-182). Valiant: CFL-recognition "in less than cubic time", which "does not seem to generalize"
  (lines 183-184).
- Conditions: the CFL constraint is "a tool that can be employed to filter out paths that are irrelevant": not all
  paths in a program graph are execution paths; feasibility is "in general, undecidable", but paths with
  "mismatched calls and returns" can be identified as infeasible (lines 186-193).
- Cannot do: the general cubic method; other CFLs than partially balanced parentheses are needed for some problems
  (lines 306-312).
- Depends on: P51-23.
- Place: s.1 and s.2, lines 14-193.

## P51-18. Approximate but safe: solving a CFL problem as ordinary reachability (X-319 C9b)
- What it is: "Because a CFL-reachability problem can be solved in an approximate fashion by treating it as an
  ordinary reachability problem, this provides an automatic way to obtain an approximate (but safe) solution, via a
  method that is asymptotically faster" (lines 72-77). Weiser's interprocedural slicing algorithm is equivalent to
  ordinary reachability on the SDG and "may report effects that are transmitted through paths that have mismatched
  calls and returns"; "The slices obtained in this way may include unwanted components" (lines 641-650).
- Law: linear (ordinary) against cubic (CFL) running time, as P51-17.
- Sizes: example: "sum = 0" reaches "printf i" in the SDG of Fig. 4 only through a path calling add from the first
  call site and returning to the second (lines 645-650).
- Conditions: the extra results are over-approximation (safe), not omissions.
- Cannot do: excludes no infeasible call/return paths.
- Depends on: P51-17, P51-21.
- Place: s.1, s.3.2, lines 72-77, 641-650.

## P51-19. Realizable paths in the supergraph (X-319 C9b)
- What it is: a supergraph G* is a collection of control-flow graphs, one per procedure; each call is a call node and
  a return-site node, with three edges: call-to-return-site, call-to-start, exit-to-return-site (lines 200-207).
  Call-to-start edges of call site c_i are labelled "(i" and exit-to-return-site edges ")i"; others e (lines
  209-212). Only paths whose returns match their calls can be feasible (lines 195-198).
- Law: "matched -> matched matched | (i matched )i | e | epsilon"; "realizable -> matched realizable | (i realizable
  | epsilon", for 1 <= i <= CallSites; L(realizable) is "a language of partially balanced parentheses: Every right
  parenthesis ')i' is balanced by a preceding left parenthesis '(i', but the converse need not hold" (lines
  212-228). A matched path from m to n in one procedure: the call stack "may temporarily grow deeper ... but never
  shallower than its original depth"; a realizable path from the start ends with unmatched "(i" = activation
  records on the stack (lines 232-245).
- Sizes: none stated.
- Conditions: "some realizable paths may also be impossible execution paths, [but] none of the non-realizable paths
  are possible execution paths" (lines 360-365).
- Cannot do: does not exclude all infeasible paths (lines 360-365).
- Depends on: P51-17.
- Place: s.2, lines 195-245, Fig. 1 lines 248-302.

## P51-20. IFDS problems by the exploded supergraph (X-319 C9b)
- What it is: a dataflow problem needs a control-flow graph, a domain V, a meet operator and dataflow functions on
  edges (lines 316-324). The usual goal is meet-over-all-paths; interprocedurally the goal is the "more precise"
  meet-over-all-realizable-paths (lines 342-365). IFDS problems ("interprocedural, finite, distributive, subset")
  have a finite fact set D and functions 2^D -> 2^D that distribute over the meet (union) (lines 367-381). Each
  supergraph node is exploded into D+1 nodes, each edge into the representation relation of its function; "a path
  in the exploded supergraph from node <m,d1> to node <n,d2> means that if dataflow fact d1 holds at supergraph node
  m, then dataflow fact d2 holds at node n" (lines 400-491).
- Law: "MOP_n = meet over q in Paths(start, n) of pf_q(top)"; "MRP_n = meet over q in RPaths(start_main, n) of
  pf_q(top)" (lines 347-357). A distributive function is represented by a graph of 2D+2 nodes (lines 405-412);
  edge rules (i)-(v) of G# (lines 473-482). "d is in MRP_n iff there is a realizable path in G# from node
  <start_main, 0> to node <n, d>" (lines 490-491). Footnote 1: computable when "f(a meet b) = f(a) meet f(b)"
  (lines 422-426). Composition of functions = pasting representation relations; the 0 -> 0 edge is needed for
  composition (lines 453-467).
- Sizes: nodes of G# = N D; IFDS solvable "in time O(E D^3), which is asymptotically better than the general-case
  time bound of O(N^3 D^3)" (lines 916-920). Example: two variables give six-node representation relations (lines
  414-417).
- Conditions: includes gen/kill problems (reaching definitions, available expressions, live variables) and non-
  gen/kill ones (possibly-uninitialized variables, truly-live variables, copy-constant propagation) (lines 389-393);
  intersection meets can be converted to union (lines 380-381).
- Cannot do: "Expressing a problem so that it falls within the IFDS framework may, in some cases, involve a loss of
  precision", e.g. aliasing; after that, no further loss (lines 395-398). Constant propagation's MOP is uncomputable
  in general (lines 422-424).
- Depends on: P51-19, P51-23.
- Place: s.3.1, lines 314-553, Figs. 2 and 3.

## P51-21. Slicing by reachability on dependence graphs (X-319 C9b)
- What it is: slicing "identifies semantically meaningful decompositions of programs, where the decompositions
  consist of elements that are not necessarily textually contiguous" (lines 557-561). Backward slice w.r.t. S: all
  elements that might affect the values used at S; forward slice: all elements that might be affected by S (lines
  563-567). A slice follows chains of the directly-affects relation; the PDG's nodes are statements and predicates,
  edges control and flow dependences (lines 569-578, 616). The SDG joins per-procedure PDGs with call edges and
  parameter-in and parameter-out edges, with actual-in/actual-out and formal-in/formal-out nodes; globals become extra
  value-result parameters (lines 622-639).
- Law: intraprocedural: "slices can be obtained in time linear in the size of the PDG by solving an ordinary
  reachability problem ... find all PDG nodes from which there is a path to v along control and/or flow edges" (lines
  616-620). Interprocedural: parameter-in and call edges of call site c_i labelled "(i", parameter-out ")i" (lines
  654-658); "slice -> unbalanced-right realizable", "unbalanced-right -> unbalanced-right matched | unbalanced-right
  )i | epsilon"; the backward slice is the solution of the single-target L(slice)-path problem for t (lines 660-685).
- Sizes: none stated beyond the linear bound.
- Conditions: the L(slice) reduction holds "as long as t is located within a procedure that is transitively callable
  from main" (lines 664-666, 682-685). Feasibility of an SDG path is undecidable (line 652).
- Cannot do: see P51-18 for the imprecision of ordinary reachability.
- Depends on: P51-17, P51-19, P51-25.
- Place: s.3.2, lines 555-685, Fig. 4 lines 580-614.

## P51-22. Shape analysis as three CFL problems (X-319 C9b)
- What it is: approximates the "shapes" of heap structures for a language with cons, car, cdr and no rplaca/rplacd
  (so no circular structures; dags and trees) (lines 689-704). Dataflow variables v_{p,x} per program point and
  variable; equations per edge (Fig. 6) (lines 757-769, 823-833). An equation dependence graph with nodes atom and
  empty and edges labelled id, hd, tl, hd^-1, tl^-1 (lines 820-848).
- Law: "L1: id_path -> id_path id_path | hd id_path hd^-1 | tl id_path tl^-1 | id | epsilon"; "L2: hd_path ->
  id_path hd id_path"; "L3: tl_path -> id_path tl id_path" (lines 851-861); L1 rules are the analogue of
  "car(cons(x, y)) = x" and "cdr(cons(x, y)) = y" (lines 863-868). Domain "Shape = 2^L((hd + tl)*(at + nil))"
  (line 760); cons on Shape given at line 789.
- Sizes: example answers: single-target L1 for <n12,y> = {<n12,y>, <n8,y>, <n11,y>, empty}; L2 = {<n10,temp>,
  <n5,z>, <n4,z>, atom}; L3 = {<n10,y>, <n9,y>, <n8,y>, <n11,y>, empty} (lines 877-886).
- Conditions: solutions are "in general, infinite"; reported indirectly as a regular-tree grammar (lines 791-795,
  888-891).
- Cannot do: "The use of domain Shape in place of 2^Shape does involve some loss of precision": the link between
  branches of different cons alternatives is broken (grammar (ii) against (i)) (lines 797-815).
- Depends on: P51-17, P51-23.
- Place: s.3.3, lines 687-891.

## P51-23. Solving CFL-reachability by adding edges until none can be added (X-319 C9b)
- What it is: a dynamic-programming algorithm: normalise the grammar so each right-hand side has at most two symbols;
  add edges by the patterns of Fig. 7 (A -> epsilon; A -> B; A -> B C) until no more can be added; read the answer
  from the edges labelled with the root symbol (lines 895-909).
- Law: worklist version is "cubic in the number of nodes in the graph"; "a generalization of the CYK algorithm"
  (lines 900-912).
- Sizes: cubic general bound; IFDS structure gives O(E D^3) against O(N^3 D^3); a similar improvement for slicing
  (lines 913-921).
- Conditions: better bounds come "by taking advantage of the structure of the graph that arises in a program-analysis
  problem" (lines 913-916).
- Cannot do: "it is not known how to solve single-source/single-target (or single-source/multi-target)
  CFL-reachability problems any faster than single-source CFL-reachability problems" (lines 981-983).
- Depends on: none.
- Place: s.4, lines 893-921.

## P51-24. Demand analysis: answer one fact at one point (X-319 C9b)
- What it is: an exhaustive algorithm gives every point its full set of facts; a demand algorithm "determines whether
  a single given dataflow fact holds at a single given point" (lines 925-928). Five reasons given: narrowing to
  points of interest (hot spots, innermost loops; tools needing a few points); narrowing to facts of interest (only
  the variables used at p); reducing work in preliminary phases (MayMod = DMod + alias, "propagating only relevant
  demands"); sidestepping incremental updating ("demand only the dataflow information needed to validate a proposed
  transformation; each demand would be solved using the current program, so the answer would be up-to-date");
  demand as a user-level operation (lines 929-963).
- Law: "demand algorithms are obtained for free, by solving a single-target or multi-target graph-reachability
  problem"; such an algorithm "focuses on the nodes that reach the specific target(s)" and so "minimizes the amount
  of extraneous information computed" (lines 970-975). One IFDS demand = single-source/single-target L(realizable)
  problem; exhaustive = single-source (lines 977-981).
- Sizes: none numeric; see P51-28 for measured factors.
- Conditions: demand runs faster than exhaustive "in situations when only a small number of demands are made, or
  when most demands are answered yes" (lines 983-989). A fact may require "other, related facts" at other points,
  which a demand algorithm should minimise (lines 965-968).
- Cannot do: no known asymptotic gain of single-target over single-source CFL-reachability (lines 981-983).
- Depends on: P51-17, P51-20.
- Place: s.1 lines 80-88; s.5 lines 923-989.

## P51-25. Hybrid: exhaustive summary edges, then demand regular reachability (X-319 C9b)
- What it is: partially balanced parenthesis problems split into two stages: an exhaustive first stage, then queries
  answered on demand (lines 990-997). For backward slicing, preprocessing adds summary edges to the SDG, each a
  matched path between an actual-in and an actual-out node of the same call site (lines 999-1006). The second stage
  needs only regular reachability on the augmented SDG: single-target L(realizable) from n gives S; the slice is S
  plus the multi-target L(unbalanced-right) solution from the actual-out nodes in S (lines 1008-1019).
- Law: two linear grammars (lines 1011-1014). Summary edges at most "CallSites x Params^2"; found in "O((P x E x
  Params) + (CallSites x Params^3))"; each slice in "O((P x E) + (CallSites x Params^2))", linear in the augmented
  SDG (lines 1001-1024). P = procedures, E = maximum control and flow edges in any PDG, Params = maximum actual-in
  vertices in any PDG (lines 1001-1003).
- Sizes: Wisconsin Program-Slicing Tool, "essentially the full C language", "successfully applied to slice programs
  as large as 51,000 lines" (lines 1026-1030).
- Conditions: applies to partially balanced parenthesis problems; "A similar technique also applies in the case of
  IFDS problems" (lines 990-997).
- Cannot do: none stated.
- Depends on: P51-21, P51-24.
- Place: s.5, lines 990-1030.

## P51-26. Limits on parallel interprocedural analysis (X-319 C9b)
- What it is: the CFL-reachability connection was used to show results that "very likely imply that there are
  limitations on the ability to create efficient parallel algorithms" (lines 89-93).
- Law: "Interprocedural slicing is log-space complete for P. Interprocedural dataflow analysis is P-hard.
  Interprocedural dataflow-analysis problems that involve finite sets of dataflow facts ... are log-space complete
  for P"; hence "unless P = NC, there do not exist algorithms ... in which (i) the number of processors is bounded by
  a polynomial in the input size, and (ii) the running time is bounded by a polynomial in the log of the input size"
  (lines 95-104).
- Sizes: none stated.
- Conditions: conditional on P != NC (line 101).
- Cannot do: the paper states the result; the proof is in ref. [29] (lines 93, 1215-1216).
- Depends on: P51-17.
- Place: s.1, lines 89-104.

## P51-27. CFL-reachability as Datalog chain programs (X-319 C9b)
- What it is: "Each edge m -> n labeled e is represented by a fact 'e(m,n).'; each production A -> B C is encoded as a
  chain rule 'a(X,Z) :- b(X,Y), c(Y,Z).'" and solved by "bottom-up semi-naive evaluation" (lines 1038-1042). Methods
  of deductive databases then apply: tabulation, the Magic-sets transformation; "algorithms for demand versions ...
  can be obtained from their exhaustive counterparts essentially for free by specifying the problem with Horn clauses
  and then applying the 'Magic-sets' transformation" (lines 1042-1048).
- Law: as quoted.
- Sizes: none stated.
- Conditions: CFL-reachability corresponds to "a restricted class of Datalog programs"; more powerful algorithms
  suggested "by going outside the class of pure chain programs" (lines 1038-1051).
- Cannot do: none stated.
- Depends on: P51-17, P51-24.
- Place: s.6, lines 1032-1051.

## P51-28. Environment transformers exploded into micro-functions (X-319 C9b)
- What it is: for facts that are finite environments (finite symbols to a finite-height value domain) and distributive
  environment-transformer functions, an explosion turns the problem into MRP on a larger graph "in which every edge
  is labeled with a much simpler edge function (a so-called 'micro-function')", each giving the effect of symbol d1
  on symbol d2 (lines 1053-1069). Covers copy-constant propagation (x = 7, y = x) and linear-constant propagation
  (y = -2*x + 5) (lines 1057-1061). Exhaustive and demand algorithms both by dynamic programming (lines 1079-1082).
- Law: functions env.env, env.env[x|7], env.env[y|env(x)], env.env[y|-2*env(x)+5] with a Lambda -> Lambda edge for
  composition (lines 1069-1077, Fig. 8).
- Sizes: experiment on "38 C programs, which ranged in size from 300 lines to 6,000 lines": linear-constant found
  more constants than copy-constant "in 6 of the 38 programs"; "The demand algorithm, when used to demand values for
  all uses of scalar integer variables, was faster than the exhaustive algorithm by a factor ranging from 1.14 to
  about 6" (lines 1082-1089).
- Conditions: finite-height domain, distributive transformers (lines 1055-1057).
- Cannot do: none stated.
- Depends on: P51-20, P51-24.
- Place: s.6, lines 1053-1089.

---

# X-316. Acar, Chargueraud, Guatto, Rainey, Sieczkowski, "Heartbeat Scheduling: Provable Efficiency for Nested Parallelism", PLDI 2018

Plain copy: R2`kit-algorithm-2026-12-01\text\07-hb.txt` (720 lines). The plain copy drops the Greek letters: the cost
of one promotion (fork-join) is a blank in it; it is written here as "tau" (the text defines it at lines 56, 121,
174, 404). Fig. 8's table (lines 423-528) came through with its columns scrambled; only the figures the running text
states are given.

## P51-29. Heartbeat promotion: threads created only at a beat (X-316 C7/heartbeat)
- What it is: "the runtime takes, at every N steps, the top-most stack frame corresponding to a parallel call and
  promotes it into a proper thread that may be subject to load balancing"; parallel calls are otherwise evaluated
  "using conventional stack frames, essentially sequentially" (lines 41). The decision is "processor-local ...
  based on the number of cycles elapsed since the previous promotion, and is thus never too lazy nor too eager"
  (lines 46-51). Promotion takes "the oldest PAIRL frame", i.e. the outermost parallel pair; it spawns the right
  branch on a separate machine and creates another for the join continuation (lines 290-304).
- Law: rule HBStep fires while "n < N or not promotable(k)", incrementing credits n to n+1; HBPromote fires when
  n >= N and the frame is the oldest promotable one ("not promotable(k2)"); credits reset to 0; cost graph
  "((g1 || g2) . g3)" (Fig. 6, lines 273-304).
- Sizes: N is "a system-dependent parameter that is chosen once for the system" (line 41); see P51-34 for its value.
- Conditions: applies "to all fork-join programs--we make no additional assumptions"; "permits arbitrary nesting"
  (line 34). Independent of load and agnostic to the load-balancing algorithm (lines 46-51, 69-72, 351).
- Cannot do: the bounds rest "upon promoting the oldest possible frame"; "Promoting the oldest pair is necessary to
  minimize the span degradation, similarly to how one should steal the oldest frame in work-stealing" (lines 60-62,
  297-301).
- Depends on: P51-31.
- Place: s.2 lines 40-51; s.3.4 lines 265-304.

## P51-30. Cost graphs with a weighted fork: work and span bounds (X-316 C7/heartbeat)
- What it is: executions are instrumented to produce series-parallel cost graphs; every vertex has unit cost except
  fork-join operations, weighted tau "to reflect the overhead of thread management"; work = weight of the graph,
  span = weight of the critical path (lines 117-123, 152-175). Three semantics: fully sequential, fully parallel,
  heartbeat (lines 99-101, 239-304).
- Law: Fig. 1: work(0) = 0, work(1) = 1, work(g1 . g2) = work(g1) + work(g2), work(g1 || g2) = tau + work(g1) +
  work(g2); span(g1 || g2) = tau + max(span(g1), span(g2)) (lines 105-111). Theorem 1: the three semantics give the
  same values (lines 306-307). Theorem 2: "work(g_h) <= (1 + tau/N) . work(g_s)" (lines 309-311); generalised with
  credits: "+ (n/N) . tau" term (lines 312-322). Theorem 3: "span(g_h) <= (1 + N/tau) . span(g_p)" (lines 336-338);
  generalised: "- (if promotable(k) then min(n, N) else 0)" (lines 339-345). Summary bounds: "W <= (1 + tau/N) . w",
  "S <= (1 + N/tau) . s", w = raw work, s = span of the fully parallel execution (lines 52-62).
- Sizes: none beyond the bounds.
- Conditions: "For increased confidence, we have formalized in the Coq proof assistant all the technical contents
  of this section" (lines 150-151). The span proof "critically relies on the fact that we systematically promote
  the oldest promotable frame" (line 349).
- Cannot do: span grows by a multiplicative factor; the bounds are upper bounds; "In practice, overheads may be less
  than the theoretical upper bound", e.g. long sequential strands with no promotable frames (lines 566-568).
- Depends on: P51-29.
- Place: s.2 lines 52-68; s.3.1-3.5 lines 97-349.

## P51-31. Run time with work stealing; choosing N as a multiple of tau (X-316 C7/heartbeat)
- What it is: heartbeat is combined with work stealing, which guarantees "T <= W/P + O(S)"; substituting the bounds
  gives the P-processor run time (lines 69-80). Setting N = k tau trades overhead for span (lines 81-90).
- Law: "T <= (1 + tau/N) . w/P + O((N/tau) . s)"; with N = k tau: "T <= (1 + 1/k) . w/P + O(k s)" (lines 78-82).
  Near optimal "for all programs with sufficient parallel slackness, where w/s >> kP" (lines 85-88).
- Sizes: "bounded overheads (e.g., 5% for k = 20), while increasing the span by k" (lines 83-85).
- Conditions: the slackness assumption "is met by all algorithms featuring a logarithmic (or polylogarithmic) span"
  (lines 89-90).
- Cannot do: none stated.
- Depends on: P51-30, P51-38.
- Place: s.2, lines 69-90.

## P51-32. Granularity control by cut-offs and cost estimation, and where it breaks (X-316 C7/heartbeat)
- What it is: granularity control "aims at coarsening the leaf-level subcomputations to avoid the creation of
  threads involving little work" (line 31): manual cut-offs, batching iterations of cilk_for, static synthesis of
  cut-offs (Iwasaki et al.), runtime profiling (Duran et al.), recursion height or depth, asymptotic cost annotations
  evaluated online (Lopez et al.), oracle-guided scheduling (cost function per parallel call plus runtime
  measurement of constant factors) (lines 33, 601-605).
- Law: none stated as a formula.
- Sizes: overheads of creating, scheduling and destroying a thread "may amount to thousands of cycles"; poor
  management "sometimes as much as 50x, in our experience" (line 30). PBBS loop heuristics: fixed blocks of 2048
  items; Cilk for-loops split into "min(8P, 2048) blocks"; some loops forced to grain size 1 (lines 374-380).
- Conditions: static granularity control "is necessarily brittle in the presence of irregular control-flow" (line
  601). Asymptotic cost alone fails because execution time "depends also on constant factors ... caching,
  pipelining" (line 604). Oracle-guided scheduling "breaks down when confronted with parallel functions whose
  complexity cannot be predicted reasonably precisely", e.g. data-dependent string comparison and search algorithms
  (lines 33, 605). min(8P, 2048) "in an already-parallel context ... might end up creating an overwhelming number
  of threads" (line 375). Tuned codes give "no guarantee that good performance will be achieved ... on different
  input data, or on a different hardware system" (line 32).
- Cannot do: (as above).
- Depends on: none.
- Place: s.1 lines 30-33; s.5 lines 373-381; s.6 lines 597-605.

## P51-33. Lazy splitting and irrevocable sequentialisation (X-316 C7/heartbeat)
- What it is: lazy splitting "aims at creating threads on demand, postponing the creation of threads until other
  workers are in need" (line 31); promotion triggered by steal requests or by local deque occupancy (lines 42,
  599). Any approach that makes "irrevocable sequentialization decisions could increase span significantly" (line
  600).
- Law: none stated as a formula. Mechanism of the failure: a processor sequentialises a large task at high load;
  the others run out of work; "only one is processor working"; "The work of the sequentialized task, which is large,
  now directly factors into the span" (line 600).
- Sizes: none stated.
- Conditions: "numerous steal requests may lead to a large number of promotions"; "a burst of steal requests might
  all have to wait for a few processors to create parallelism (and hence blow past span bounds) because the system
  has been 'too lazy'" (lines 42-46). Tzannes et al.'s bound holds "for the case of a single parallel loop taken in
  isolation, not for the whole program" (line 599). Under nested parallelism many approaches "fail to control
  overheads for certain classes of programs" (line 32).
- Cannot do: (as above).
- Depends on: none.
- Place: s.2 lines 42-46; s.6 lines 597-600.

## P51-34. Setting the beat: the sweet spot of N and measuring tau (X-316 C7/heartbeat)
- What it is: N "controls the pace at which promotions are performed" (line 386); too small over-parallelises, too
  large under-uses the cores; N is set once, system-wide, to a multiple of tau (lines 394-405). Tau is measured by a
  single-core protocol (lines 405-417).
- Law: "tau ~ (T' - T) / C", where T = single-core time with very large N (zero or few threads), T' = time with a
  small N where overheads are significant, C = number of threads created (lines 408-417). Overheads below 5%
  "suffices to set the value of N to 20 tau" (lines 403-405).
- Sizes: "values of N below 10us are suboptimal due to significant parallelism overheads (overparallelization)";
  "above 100us are also suboptimal, due to poor utilization (underparallelization)"; sweet spot "close to 30us"
  (lines 395-399); Fig. 7 axis 2 us to 10^5 us on remove-duplicates and suffix-array, 40 cores (lines 388-393).
  Protocol values: large N "e.g., 10^7 us", small N "e.g., 1 us" (lines 409-412). Measured tau "between 1.2us and
  1.9us, with an average close to 1.5us. Hence, to target overheads below 5%, we set N = 30us" (lines 418-419).
- Conditions: "The exact point at which performance degrades for large values of N depends on the benchmark
  considered, but all programs ultimately suffer from too-large values of N" (lines 397-398). "Although this
  protocol requires performing measures on one particular benchmark program, all benchmark programs should yield
  similar estimates" (lines 405-407). Promotion happens "a fraction more" than every 30 us because it waits for the
  first polling event past the interval (lines 557-559).
- Cannot do: none stated.
- Depends on: P51-31.
- Place: s.5.1, lines 386-419.

## P51-35. Cactus stack with a doubly linked list of promotable frames (X-316 C7/heartbeat)
- What it is: a cactus stack is "a tree representation of the call stack of the program in which branching points
  correspond to parallel forks"; it addresses worst-case stack space lost to suspended computations (lines 91-93,
  352). Stacklets (small contiguous memory regions) allow cheap frame allocation off the heap (line 352). Promotable
  frames (parallel calls or loops) carry prev and next pointers: constant-time access to the oldest promotable
  frame, and removal when a promotable frame is popped before promotion (lines 93, 353-354). Each cactus-stack
  instance holds a pointer to the bottommost frame, the next free byte, and head and tail of the promotable list
  (line 359).
- Law: none stated as a formula; "constant-time access to the next promotable frame" (line 93); stack split on
  promotion "can indeed be implemented in constant time" (line 98).
- Sizes: stacklets "e.g., of size 4k bytes" (line 352). Setting the two pointers "adds a minor overhead" (line 354).
- Conditions: on promotion, the right branch gets a fresh stack; what remains of the left branch keeps the current
  stack with the parent-frame pointer nulled; the running thread becomes the join continuation (lines 365-366).
- Cannot do: "it requires a modified calling convention, which breaks interoperability with legacy third-party
  binaries"; alternatives seem to require sacrificing "binary interoperability, time bounds, or space bounds" (line
  352).
- Depends on: P51-29.
- Place: s.2 lines 91-93; s.4 lines 352-366.

## P51-36. Ready threads, join counters and polling for the beat (X-316 C7/heartbeat)
- What it is: one pthread per core; each worker alternates between running a lightweight thread and load balancing
  (line 351). "Each thread stores a join counter to count the number of pending dependencies and a pointer to its
  join thread. When it terminates, a thread decrements the join counter of its join thread. In the case that the
  join counter reaches zero, the join thread becomes ready and gets added to a pool of ready threads" (line 356).
  The beat is realised by software polling plus reading the hardware cycle counter (line 357).
- Law: as quoted; the join continuation's counter is set to 2 at a fork (line 365).
- Sizes: interrupt-based hardware polling "is delicate to implement at the resolution of the order of 10us" (line
  357).
- Conditions: in the interpreter, checks are inserted "(1) in between every sequential block being interpreted, (2)
  in between a fixed number of iterations for an innermost loop whose body does not trigger any parallel call, (3)
  after every iteration in other loops" (line 358).
- Cannot do: the reference system is an interpreter over an AST whose leaves are C++ sequential blocks; "for use in
  production, compiler support would be desirable" (line 355).
- Depends on: P51-29.
- Place: s.4, lines 351-358.

## P51-37. Parallel loops by loop descriptors split in half (X-316 C7/heartbeat)
- What it is: parallel loops as a binary tree of fork-join threads ("Eager Binary Splitting") need manual tuning and
  port poorly; one frame per parallel loop can still cost too much when an inner parallel loop runs only a couple of
  iterations per outer iteration (lines 367-368). Heartbeat makes frames for function calls only; a loop descriptor
  holds "(1) a code pointer, (2) for each loop enclosing that code pointer, the range of remaining iterations ...
  and (3) a pointer to the frame storing the local variables" (line 369). On promotion, "the outermost parallel loop
  with remaining iterations" is split in half; the upper half becomes an independent descriptor; one join thread
  per loop instance, created only at the first promotion (line 370).
- Law: split range in half at the outermost loop with remaining iterations (line 370).
- Sizes: none stated.
- Conditions: "The exact implementation details are specific to Heartbeat and the fact that it is an interpreter"
  (line 370).
- Cannot do: none stated beyond the condition.
- Depends on: P51-29, P51-35.
- Place: s.4, lines 367-370.

## P51-38. Brent's bound, greedy schedules and work stealing (X-316 C7/heartbeat)
- What it is: related-work account: Brent gives the first bound for work W and span S on P processors by a
  level-by-level schedule; generalised to greedy schedulers "which do not allow a processor to idle if there is work
  that can be performed"; randomized work stealing generates greedy schedules for fork-join programs, including
  certain costs such as steals (lines 572-590).
- Law: "W/P + S" (lines 573-578); work stealing "T <= W/P + O(S)" (lines 72-76).
- Sizes: none stated.
- Conditions: "Nearly all of the aforementioned work assumes that spawning a thread has unit or asymptotically
  constant cost" (lines 591-592); likewise most formal analyses (line 26).
- Cannot do: constant factors of scheduling operations are "usually treated as a purely empirical question" (line
  26).
- Depends on: none.
- Place: s.1 line 26; s.2 lines 69-76; s.6 lines 572-592.

## P51-39. Measured overheads, threads and run time against hand-tuned code (X-316 C7/heartbeat)
- What it is: ten PBBS benchmarks (sequences, strings, graphs, geometry, graphics) whose Cilk Plus versions use
  hand-tuned granularity control; all such loops replaced by Heartbeat's single parallel-loop construct (lines
  372-381). Overheads estimated by comparing the sequential elision with the single-core parallel run (lines
  529-565). Mixed work-stealing variant used (concurrent top cell plus private deque) (lines 385-387).
- Law: overhead = single-core parallel time relative to sequential elision (lines 537-559).
- Sizes: machine: 40 cores (four 10-core Intel E7-4870, 2.4 GHz), 32 GB RAM, GCC 6.3 -O2; noise "standard deviation
  usually around 3% to 5%"; "average over 30 runs"; a 48-core AMD machine gave "very similar" results (lines
  383-384). PBBS thread-creation overheads "in 10 cases (out of 28) over 25%, and in 2 cases over 100%" (lines
  548-551); Heartbeat "systematically below 5%" with tau/N <= 5%, above 3% "in only 6 cases" (lines 559-568).
  Interpretive overhead below 20% for most benchmarks (line 536). At 40 cores Heartbeat matches or beats PBBS (line
  569). Idle time "of the same order of magnitude"; Heartbeat creates fewer threads, "in many cases at least one
  order magnitude fewer" (line 570), "sometimes by 90%" (lines 614-616). Footnote 2: utilization "generally between
  80% and 99%", so a 20% change in idle time changes run time by "less than 4%" (line 593). Abstract-level summary:
  PBBS overheads "sometimes over 25%"; heartbeat "always less than 5%" (line 96). Inputs: mostly 10^8 items; graphs
  with 33 M vertices / 99 M edges and 16 M vertices / 119 M edges (lines 705-719).
- Conditions: Cilk's overhead estimate "may be incomplete" (lower bound) because Cilk detects a single active worker
  at run time (lines 544-548). Interpretive overheads vary with input, e.g. sample-sort (line 535).
- Cannot do: the evaluated system is a proof-of-concept interpreter (lines 94-95, 569).
- Depends on: P51-34, P51-36, P51-37.
- Place: s.5, lines 371-570, 593; appendix A lines 704-719; Fig. 8 lines 423-528 (scrambled).

---

# X-312. Kambhampati, Valmeekam, Guan, Verma, Stechly, Bhambri, Saldyt, Murthy, "Position: LLMs Can't Plan, But Can Help Planning in LLM-Modulo Frameworks", ICML 2024 (arXiv 2402.01817v3)

Plain copy: R2`kit-arch-2026-12-01\C\llmmodulo\paper.txt` (728 lines, two columns interleaved). Table 1 (lines 115-133)
came through with its layout broken; the cell-to-model reading below follows the column order and is marked as such.
Figs. 1 to 5 are captions only. A position paper: most of it is argument; the measured figures are cited from the
authors' other papers.

## P51-40. Autonomous plan generation by LLMs fails; approximate retrieval (X-312 C3/llmmodulo)
- What it is: in autonomous mode LLMs "are not actually able to generate executable plans"; evaluation on IPC-style
  domains is automated with planning tools to remove subjective judgment (lines 87-104). Obfuscating action and
  object names lowers performance further, "a change that doesn't in any way affect the performance of the standard
  AI planners", which "suggests that LLMs are more likely doing approximate retrieval of plans than actual planning"
  (lines 139-144). Footnote 1: "a system that takes constant time to produce the next token cannot possibly be doing
  principled reasoning on its own" (lines 11-12, 42-48).
- Law: none stated as a formula.
- Sizes: "only about 12% of the plans that the best LLM (GPT-4) generates are actually executable without errors and
  goal-reaching" (lines 106-109). Table 1 (PlanBench, 600 instances; Gemini 500 in Mystery rows), read by column
  order from the broken layout: Blocksworld one-shot GPT-4o 170/600 (28.33%), GPT-4-Turbo 138/600 (23%),
  Claude-3-Opus 289/600 (48.17%), LLaMA-3 70B 76/600 (12.6%), Gemini Pro 68/600 (11.3%), GPT-4 206/600 (34.3%);
  zero-shot 213/600 (35.5%), 241/600 (40.1%), 356/600 (59.3%), 205/600 (34.16%), 3/600 (0.5%), 210/600 (34.6%);
  Mystery BW (deceptive) one-shot 5/600 (0.83%), 5/600 (0.83%), 8/600 (1.3%), 15/600 (2.5%), 2/500 (0.4%), 26/600
  (4.3%); zero-shot 0/600, 1/600 (0.16%), 0/600, 0/600, 0/500, 1/600 (0.16%) (lines 115-133).
- Conditions: "the choice of LLM doesn't have much bearing on this"; fine-tuning "does not seem to have a major
  effect"; chain-of-thought and ReAct-style prompting "largely ineffective" (lines 109-110, 135-139, 152-156).
- Cannot do: (the text's claim is itself a limit).
- Depends on: none.
- Place: s.1 lines 7-48; s.2.1 lines 87-156.

## P51-41. LLMs cannot verify, so self-critique does not improve them (X-312 C3/llmmodulo)
- What it is: iterative self-critique rests on the assumption "that verification of correctness should be easier
  than generation"; "the complexity of the reasoning task should be irrelevant to LLM performance if what they are
  doing is approximate retrieval" (lines 161-173, 135-138). Graph colouring with GPT-4, direct and iterative modes,
  with LLM critique and with "an external, guaranteed correct reasoner" (lines 140-159).
- Law: none stated as a formula. Stated cause: "unless LLMs are trained not just on 'correct data,' but also on
  'corrections data,' there is no a priori reason to believe that their critiques would even be approximately
  relevant" (lines 135-138).
- Sizes: none numeric in this text.
- Conditions: LLMs "are no better at verifying solutions" than at solving; with self-critique "the performance is in
  fact worse because the system can't recognize a correct coloring and thus merrily passes over fortuitously correct
  colorings it has generated, ending up with a wrong one" (lines 161-172). Same for planning (line 172).
- Cannot do: corollary: they "can't self-improve by generating synthetic data" through self-generated, self-critiqued
  plans; footnote 3: such works depend on external seed examples and filtering critics (lines 178-184, 225-227).
- Depends on: P51-40.
- Place: s.2.2, lines 158-184.

## P51-42. Where planning and self-verification claims come from (X-312 C3/llmmodulo)
- What it is: planning needs (a) domain knowledge (actions, preconditions, effects, HTN recipes, past cases) =
  knowledge acquisition and (b) assembling it into an executable plan that handles "subgoal/resource interactions"
  = reasoning/planning; claims confuse the two (lines 195-209). Claimed successes work where subgoal interactions can
  be ignored (single subgoal; "forgiving and ergodic" world) or delegate interaction resolution to humans who
  re-prompt (lines 210-218). Self-verification claims are made on tacit tasks with no verifier (essay writing), or
  the verification is done externally by simulators or the operating system (lines 194-203). Tree of Thoughts' tree
  is "a way to generate diverse priming prompts"; "The guarantees--if any--are coming in terms of soundness of the
  external verifier" (lines 205-222).
- Law: none stated.
- Sizes: none stated.
- Conditions: relaxing world models (removing action interactions) improves LLMs' ability to guess executable plans
  (lines 222-223, 189-190). The 24 puzzle's verifier is "simple arithmetic operations"; "In general though, the
  verifier may be more complex and can involve substantial work (you can substitute a simulator for the
  verifier--but someone has to write that simulator too!)" (lines 242-247).
- Cannot do: without these mitigations, LLM plans "may look reasonable to the lay user, and yet lead to execution
  time interactions and errors" (lines 190-192).
- Depends on: P51-40, P51-41.
- Place: s.2.3, lines 186-247.

## P51-43. The Generate-Test-Critique loop with a bank of critics (X-312 C3/llmmodulo)
- What it is: the LLM-Modulo framework (named after SAT Modulo Theories) is "a Generate-Test-Critique loop, with the
  LLM generating candidate plans and a bank of critics critiquing the candidate"; the loop starts with the problem
  specification and a first candidate; replanning can start from a supplied candidate (lines 283-289, 328-330). It is
  "Generate-Test" rather than LLMs as front-ends to solvers, so the LLM "guess[es] candidates to satisfy the critics,
  as against dealing with the expressiveness and search complexity issues of the solvers"; critics "are also more
  naturally composable than solvers/planners" (lines 298-311).
- Law: "If at least all the hard critics sign off on the current candidate, then that is considered a valid solution"
  (lines 317-320). "the soundness of the LLM-modulo framework is inherited from the soundness of the correctness
  (hard) critics" (lines 311-313). "The completeness of the system depends on the LLM's ability to generate all
  potentially relevant candidates" (lines 294-296).
- Sizes: none here; see P51-49.
- Conditions: plans coming out have soundness guarantees "because of the external sound critics", so they form "a
  better corpus of synthetic data for any fine tuning phase" (lines 289-294).
- Cannot do: completeness is not guaranteed (lines 294-296).
- Depends on: P51-44, P51-46.
- Place: s.3, lines 274-311, Fig. 3 caption lines 239-240.

## P51-44. Hard and soft critics, levels of feedback, constructive critics (X-312 C3/llmmodulo)
- What it is: hard constraints = correctness verification: "causal correctness, timeline correctness, resource
  constraint correctness as well as unit tests"; for PDDL a hard critic can be VAL working off a model, itself
  acquirable with LLM help; critics can be simulators, which LLMs can help write (lines 283-296). Soft constraints =
  style, explicability, preference conformance; LLMs "cannot take on the role of hard critics with soundness
  guarantees" but can simulate some soft critics, e.g. as human proxy, or VLMs critiquing robot behaviour style
  (lines 298-311). Feedback ranges from "No, try again" to "here is one thing wrong" to "here are all the things
  wrong"; critics "can be constructive, and offer alternatives plan/subplan suggestions", e.g. from partial planners
  on the models or their relaxations (lines 320-339).
- Law: as quoted.
- Sizes: none stated.
- Conditions: footnote 9: "If we don't insist on soundness guarantees, then it is, in principle, possible to train
  LLMs discriminatively to learn to verify plans" (lines 327-329).
- Cannot do: LLM-based critics give no soundness guarantee (lines 300-303).
- Depends on: P51-43.
- Place: s.3.1, lines 281-339.

## P51-45. Reformulators attached to critics (X-312 C3/llmmodulo)
- What it is: symbolic verifiers work on specialised formal representations, so each critic has a reformulator that
  translates the central candidate plan into its representation; LLMs support these well, being "very good at format
  change across different syntactic representations" (lines 341-350). "the syntax conversion itself can be helped
  with a nested LLM-Modulo framework--where the syntactic correctness of the conversion is checked by syntax critics"
  (lines 353-356).
- Law: none stated.
- Sizes: none stated.
- Conditions: in travel planning, LLMs "reliably play the role of reformatter", converting free-form plans into
  structured plans parseable by critics (lines 435-438).
- Cannot do: "syntax reformulation alone is a severely limited role for LLMs!" (lines 359-361).
- Depends on: P51-43.
- Place: s.3.1, lines 341-361.

## P51-46. The Meta (Backprompt) Controller pools critiques (X-312 C3/llmmodulo)
- What it is: critiques "are pooled together by the Meta (Backprompt) Controller, which passes a processed version of
  them to the LLM as the next iterative prompt"; needed especially with mixed soft and hard critics, to compile them
  "into a consistent feedback" (lines 363-371).
- Law: processing ranges "(i) simple round-robin selection of prompts to (ii) generating a summarized prompt (with LLM
  help) to (iii) employing a prompt diversification strategy to elicit the next candidate from a different part of the
  implicit search space" (lines 373-377).
- Sizes: none stated.
- Conditions: diversification "helps increase the completeness of the LLM candidate generation, and may involve
  domain/task-specific knowledge" (lines 377-380).
- Cannot do: none stated.
- Depends on: P51-43, P51-44.
- Place: s.3.2, lines 363-380.

## P51-47. Human roles kept outside the inner loop (X-312 C3/llmmodulo)
- What it is: "A notable, and deliberate, absence is human's involvement in the inner loop of planning", because of
  "an infeasible burden on the human's time" and the "Clever Hans effect" of iterative prompting (lines 274-279,
  385-389). Humans act "once per domain" (experts tease out and sign off domain models, e.g. PDDL, with the LLM;
  models then used by verifiers such as VAL) and "once per problem" (end users refine incomplete specifications with
  the LLM) (lines 389-390, 335-354). The LLM can also help enumerate the critics needed, with a human in the loop
  (lines 375-377).
- Law: none stated.
- Sizes: none stated.
- Conditions: humans "need only be present when the dynamics/preference model is being teased out and refined", the
  planning then left to sound frameworks (lines 249-261).
- Cannot do: none stated.
- Depends on: P51-43.
- Place: s.2.3 lines 249-261; s.3 lines 274-279; s.3.3-3.4 lines 382-390, 335-377.

## P51-48. When the framework pays its way against combinatorial solvers (X-312 C3/llmmodulo)
- What it is: "when the underlying problem is actually solvable by such combinatorial solvers, it can be orders of
  magnitue more resource efficient to use them"; LLMs may give plausible but unguaranteed suggestions "in many more
  scenarios"; unlike planners that put a priori limits on expressiveness (PDDL levels), "the LLM-Modulo architecture
  puts no such restrictions" (lines 381-408). Real-world analogue: NASA mission planning where critics, human and
  automated, "are at best able to give 'no objection' certificates", via "a collective human blackboard" (lines
  408-416). Footnote 10: automated programming, lacking a ready-made solver, has "stuck to LLM-Modulo style
  approaches" (lines 425-427).
- Law: none stated.
- Sizes: "orders of magnitue" (line 387-399), not quantified.
- Conditions: "starkly different from just sending an unvetted plan out to execution" (lines 416-418).
- Cannot do: none stated.
- Depends on: P51-43.
- Place: s.3.5, lines 379-427.

## P51-49. Two case studies: back-prompting rounds and pass rates (X-312 C3/llmmodulo)
- What it is: classical planning with VAL as external verifier and critic; travel planning (TravelPlanner benchmark)
  with its hard constraints (e.g. budget) and common-sense constraints (e.g. diverse attractions) operationalised as
  critics (lines 397-441).
- Law: as P51-43; any returned plan "must have passed muster with VAL, and is thus guaranteed correct by its model"
  (lines 410-412).
- Sizes: "Blocks World improves to 82% within 15 back prompting rounds, while in Logistics, it improves to 70%";
  Mystery BW "about 10% accuracy" (lines 402-408). Travel: benchmark authors report "a startlingly low 0.7%
  performance rate" on GPT-3.5-Turbo with CoT and ReAct; LLM-Modulo "significantly improves the performance (6x of
  baselines) even with a limit of 10 back prompting cycles, and weaker models such as GPT-3.5-turbo" (lines
  419-433).
- Conditions: Mystery BW low "because the LLMs have difficulty generating plausible candidate plans for this domain"
  (lines 406-410). LLMs "can successfully implement functions corresponding to hard critics and several common-sense
  critics" and enumerate the critics needed "(with light human supervision)" (lines 433-441).
- Cannot do: results are "preliminary" (lines 417-419, 427-428).
- Depends on: P51-43, P51-44, P51-45.
- Place: s.4, lines 395-441, Figs. 4-5 captions lines 395-397.

## P51-50. Generate-test with external evaluators in other systems (X-312 C3/llmmodulo)
- What it is: FunSearch: generate-test loop between a fine-tuned LLM and an external symbolic evaluator; "the
  external verifier is critical for avoiding falling prey to hallucinations"; AlphaGeometry likewise; both fine-tune
  on synthetic data "the correctness of which is vetted with external simulators" (lines 449-463). In RL with
  simulators, simulators take the role of critics, "often not explicitly recognized" (AlfWorld, Minecraft); LLMs also
  design or shape reward models; SayCan "explicitly filters the action choices suggested by the LLM" (lines
  465-508). "the mere ability to invoke an action doesn't, in any way, guarantee that the course of actions thus
  invoked will achieve a desired state of affairs" ("acting" against "planning") (lines 465-477).
- Law: none stated.
- Sizes: none stated.
- Conditions: RL approaches dependent on LLMs "will encounter the same issues regarding subgoal interactions" (lines
  499-505).
- Cannot do: multi-modality "increases the coverage of their System 1 imagination" but "it is not clear that this
  gives them System 2 competence" (lines 456-463).
- Depends on: P51-43.
- Place: s.5, lines 443-508.

---

# X-327. Bazel documentation, "Skyframe" (reference/skyframe)

Plain copies: R2`kit-arch-2026-12-01\C\t3-skyframe\skyframe.txt` (292 lines) and `skyframe-content.txt` (203 lines).
Lines 69-271 of skyframe.txt are byte-identical to lines 1-203 of skyframe-content.txt (checked by diff); the rest of
skyframe.txt is site navigation (lines 1-68, 274-289), the site's configuration (line 290, 9,066 characters) and the
compiled page source repeating the same text (line 291, 35,833 characters), whose one addition is the diagram's
alt text, "A graph of SkyFunction implementation relationships", 3271 x 1691 pixels. Places below are lines of
skyframe-content.txt. No numbers of performance are in the page.

## P51-51. Nodes, keys and functions: the evaluation data model (X-327 t3-skyframe)
- What it is: SkyValues ("Also called nodes") are "immutable objects that contain all the data built over the course
  of the build and the inputs of the build"; a SkyKey is "A short immutable name to reference a SkyValue" (e.g.
  FILECONTENTS:/tmp/foo, PACKAGE://foo); a SkyFunction "Builds nodes based on their keys and dependent nodes"; the
  node graph holds "the dependency relationship between nodes"; Skyframe is "the incremental evaluation framework
  Bazel is based on" (lines 1-23).
- Law: none stated as a formula.
- Sizes: none stated.
- Conditions: SkyKeys "should be small"; ActionExecutionValue breaks this by containing the action in its key (lines
  197-201).
- Cannot do: none stated.
- Depends on: none.
- Place: "Data model", lines 5-23.

## P51-52. Evaluation by demand from the top node, with restarts (X-327 t3-skyframe)
- What it is: "A build is achieved by evaluating the node that represents the build request": the SkyFunction of
  the top-level key requests the nodes it needs, which call other SkyFunctions "until the leaf nodes are reached",
  usually input files; the result is the top-level value, side effects such as output files, "and a directed acyclic
  graph of the dependencies between the nodes involved in the build" (lines 25-35).
- Law: env.getValue: "If the node is available, its value is returned, otherwise, null is returned and the function
  itself is expected to return null. In the latter case, the dependent node is evaluated, and then the original node
  builder is invoked again, but this time the same env.getValue call will return a non-null value" (lines 46-51).
  env.getValues(): "the dependent nodes are evaluated in parallel" (lines 53-55). "Once a function has enough data
  to do its job, it should return a non-null value indicating completion" (lines 70-71).
- Sizes: none stated.
- Conditions: a function "can request SkyKeys in multiple passes if it cannot tell in advance all of the nodes it
  needs"; example: a symlink whose target is itself a symlink (lines 36-41).
- Cannot do: none stated.
- Depends on: P51-51, P51-53.
- Place: "Evaluation", lines 25-71.

## P51-53. Data only through registered dependencies: hermeticity, incrementality, parallelism (X-327 t3-skyframe)
- What it is: functions may request nodes, compute, and have side effects; "write side effects (where data flows
  outwards from Bazel) are okay, read side effects (where data flows inwards into Bazel without a registered
  dependency) are not, because they are an unregistered dependency and as such, can cause incorrect incremental
  builds" (lines 57-64). Well-behaved functions avoid "directly reading the file system" (lines 66-69).
- Law: three stated consequences: "Hermeticity. If functions only request input data by way of depending on other
  nodes, Bazel can guarantee that if the input state is the same, the same data is returned. If all sky functions are
  deterministic, this means that the whole build will also be deterministic"; "Correct and perfect incrementality. If
  all the input data of all functions is recorded, Bazel can invalidate only the exact set of nodes that need to be
  invalidated"; "Parallelism. Since functions can only interact with each other by way of requesting dependencies,
  functions that don't depend on each other can be run in parallel and Bazel can guarantee that the result is the
  same as if they were run sequentially" (lines 72-86).
- Sizes: none stated.
- Conditions: "Care needs to be taken that two different functions avoid stepping on each other's toes" with write
  side effects (lines 59-61). Each guarantee holds only under its "if" (all inputs requested as dependencies; all
  functions deterministic).
- Cannot do: an unregistered read gives incorrect incremental builds (lines 62-69).
- Depends on: P51-52.
- Place: "Evaluation", lines 42-86.

## P51-54. Invalidation: the reverse transitive closure, bottom-up or top-down (X-327 t3-skyframe)
- What it is: from the complete data-flow graph Bazel rebuilds only "the reverse transitive closure of the set of
  changed input files" (lines 90-93). Bottom-up: after the set of changed inputs is known, invalidate "all the nodes
  ... that transitively depend on changed files"; top-down: check the transitive closure of the top-level node and
  keep "only those nodes ... whose transitive closure is clean" (lines 98-113).
- Law: as quoted. "Bazel only does bottom-up invalidation" (line 115).
- Sizes: none stated.
- Conditions: bottom-up "is optimal if the same top-level node will be built again" and "requires running stat() on
  all input files of the previous build", improvable "by using inotify or a similar mechanism" (lines 101-105).
  Top-down "is better if the node graph is large, but the next build only needs a small subset of it" (lines
  110-113). "Which one is optimal depends on how the dependency graph looks like" (lines 95-96).
- Cannot do: none stated.
- Depends on: P51-53.
- Place: "Incrementality", lines 88-115.

## P51-55. Change pruning: resurrecting nodes whose dependency rebuilt to the same value (X-327 t3-skyframe)
- What it is: "if a node is invalidated, but upon rebuild, it is discovered that its new value is the same as its old
  value, the nodes that were invalidated due to a change in this node are 'resurrected'" (lines 116-119).
- Law: as quoted.
- Sizes: none stated.
- Conditions: example: a changed comment in a C++ file gives the same .o file, "thus, it is unnecessary to call the
  linker again" (lines 120-122).
- Cannot do: none stated.
- Depends on: P51-54.
- Place: "Incrementality", lines 116-122.

## P51-56. All-or-nothing rebuild of a node; decomposing an expensive step instead (X-327 t3-skyframe)
- What it is: "The main limitation of this model is that the invalidation of a node is an all-or-nothing affair: when
  a dependency changes, the dependent node is always rebuilt from scratch, even if a better algorithm would exist that
  would mutate the old value" (lines 126-129); examples: incremental linking, in-place JAR update (lines 132-135).
  Partial re-evaluation is obtained instead "by decomposing an expensive build step": e.g. split an Android app's
  classes into groups and dex them separately, so unchanged groups are not redone (lines 146-150).
- Law: none stated.
- Sizes: none stated.
- Conditions: reasons for not supporting mutation: "limited performance gains" and "Difficulty to validate that the
  result of the mutation is the same as that of a clean rebuild would be, and Google values builds that are
  bit-for-bit repeatable" (lines 137-144).
- Cannot do: incremental mutation of a node's old value is not supported "in a principled way" (lines 137-138).
- Depends on: P51-54.
- Place: "Incremental Linking / Compilation", lines 124-150.

## P51-57. Node granularity: splitting state from content (X-327 t3-skyframe)
- What it is: the main node kinds and their edges: FileStateValue (result of lstat(); lowest level, no
  dependencies); FileValue (contents or resolved path; depends on FileStateValue and symlink resolution);
  DirectoryListingStateValue (readdir(); no dependencies); DirectoryListingValue (depends on the listing state and
  the directory's FileValue); PackageValue (parsed BUILD file; depends on its FileValue and transitively on the
  listings used for globs); ConfiguredTargetValue (actions from analysis plus information for dependants; depends on
  its PackageValue, the ConfiguredTargetValues of direct dependencies, and a build-configuration node); ArtifactValue
  (source depends on FileValue, output on the generating ActionExecutionValue); ActionExecutionValue (depends on the
  ArtifactValues of its inputs) (lines 152-201).
- Law: "The distinction between FileValue and FileStateValue is important because the latter can be used in cases
  where the contents of the file are not actually needed", e.g. evaluating globs (lines 166-169).
- Sizes: the diagram of SkyFunction relationships after a build of Bazel itself (image 3271 x 1691 px; skyframe.txt
  line 291) is not in the plain copy.
- Conditions: ActionExecutionValue and ArtifactValue "are unused if the execution phase does not run" (lines
  200-201).
- Cannot do: none stated.
- Depends on: P51-51, P51-55.
- Place: "Mapping to Bazel concepts", lines 152-203.

---

# X-333. Wright (ed. Carey), "Large-Scale Changes", chapter 22 of Software Engineering at Google (O'Reilly, 2020; CC BY-NC-ND 4.0)

Plain copy: R2`kit-arch-2026-12-01\C\t4-swegoogle\ch22.txt` (349 lines; long paragraphs, one per line). Footnotes at
lines 331-346.

## P51-58. The largest possible atomic change shrinks as the codebase grows (X-333 t4-swegoogle)
- What it is: an LSC is "any set of changes that are logically related but cannot practically be submitted as a
  single atomic unit", because tooling cannot commit so many files at once, merge conflicts are certain, or
  repositories are federated (line 21). "as a codebase and the number of engineers working in it grows, the largest
  atomic change possible counterintuitively decreases--running all affected presubmit checks and tests becomes
  difficult, to say nothing of even ensuring that every file in the change is up to date before submission" (line
  15).
- Law: none stated as a formula. Technical: "most Version Control Systems (VCSs) have operations that scale linearly
  with the size of a change"; in centralised VCSs large commits "block other writers (and in older systems,
  readers)" (line 71). Merge conflicts: "As the number of files in a change increases, the probability of
  encountering a merge conflict also grows and is compounded by the number of engineers working in the repository"
  (line 77); "With few files in a change, the probability of merge conflicts shrinks" (line 81).
- Sizes: small commits "on the order of tens of files" handled, thousands possibly not (line 71). Infrastructure
  teams "routinely need to change hundreds of thousands of individual references", the largest "millions of
  references" (line 41). Footnote 7: the largest series of LSCs "removed more than one billion lines of code ...
  over the course of three days" (line 337).
- Conditions: in a small company a whole-repository change may be sneaked in at a weekend or under a passed-around
  lock token; "At a large, global company like Google, these approaches are just not feasible" (line 79). Across
  federated repositories atomic changes "might not even be technically possible"; committing to each repo fast
  "really doesn't scale" (lines 21, 332).
- Cannot do: "it might simply be impossible with a given infrastructure"; splitting into independent chunks "makes
  the execution of the change more complex" (line 73).
- Depends on: P51-65.
- Place: intro, "What Is a Large-Scale Change?", "Technical Limitations", "Merge Conflicts", lines 13-41, 65-81.

## P51-59. Centralised migration by the owning infrastructure team (X-333 t4-swegoogle)
- What it is: infrastructure teams that build the systems carry out the LSCs, rather than dictating that every user
  move (lines 45-53). Reasons: they hold the domain knowledge; "errors generally fall into a small set of categories,
  and the team running the migration can have a playbook"; repeating the learning per team "greatly increases the
  overall cost of execution" (lines 47-49); "nobody likes unfunded mandates": benefits are diffused, so teams do not
  migrate on their own (line 51); "organic migrations are unlikely to fully succeed, in part because engineers tend
  to use existing code as examples when writing new code" (line 53).
- Law: "Centralizing the migration and accounting for its costs is almost always faster and cheaper than depending on
  individual teams to organically migrate" (line 51); it is "internalizing the externalities that an unfunded mandate
  creates, with the additional benefits of economies of scale" (line 53).
- Sizes: "a double-digit percentage (10% to 20%) of the changes in a project" result from LSCs (line 117). "only a
  few dozen engineers supporting tens of thousands of others" (line 316).
- Conditions: tools "easily scale down to teams making only a few dozen related changes"; "The same tools that make
  changing thousands of files efficient also scale down to tens of files reasonably well" (lines 37, 41). Footnote
  16: "the systems we most want to organically decompose are those that are the most resilient to doing so" (line
  346).
- Cannot do: none stated.
- Depends on: none.
- Place: "Who Deals with LSCs?", lines 43-53; lines 117, 316.

## P51-60. Thorough tests remove "haunted graveyards" (X-333 t4-swegoogle)
- What it is: a haunted graveyard is "a system that is so ancient, obtuse, or complex that no one dares enter it",
  frozen because change could fail "in incomprehensible ways"; in codebases they block migrations, decommissioning
  and compiler or library upgrades (lines 85-89). "When software is thoroughly tested, we can make arbitrary changes
  to it and know with confidence whether those changes are breaking, no matter the age or complexity of the system"
  (line 91).
- Law: as quoted.
- Sizes: none stated.
- Conditions: "Writing those tests takes a lot of effort" (line 91). Without good tests, LSC work "would be
  impossible" (line 117).
- Cannot do: none stated.
- Depends on: none.
- Place: "No Haunted Graveyards", lines 83-91.

## P51-61. Consistency of the environment so machines can do the work (X-333 t4-swegoogle)
- What it is: "LSCs really work only when the bulk of the effort for them can be done by computers, not humans";
  computers "rely upon consistent environments"; many VCSs, CI systems, project tooling or formatting guidelines make
  sweeping changes difficult (line 95). Some complexity (presubmit tests) is made standard; for other per-project
  checks teams are asked to omit them for LSC shards (lines 97-99). Rosie selectively disables checks such as
  nonstandard change-description formatting: "such checks are a source of heterogeneity ... LSC tools and authors
  can't be expected to understand special policies for each team" (line 292). Pre-existing presubmit failures are
  "aggressively" ignored; owners are responsible for having none (line 294).
- Law: none stated.
- Sizes: none stated.
- Conditions: shards "must also pass project-specific checks before being reviewed and committed" (line 286).
- Cannot do: none stated.
- Depends on: P51-65.
- Place: "Heterogeneity", lines 93-103; "Mailing reviewers", lines 292-294.

## P51-62. Testing the transitive closure; small changes for diagnosis (X-333 t4-swegoogle)
- What it is: CI runs "not only the tests immediately impacted by a change, but also any tests that transitively
  depend on the changed files" (line 107). "the farther away in the dependency graph a test is from the impacted
  files, the more unlikely a failure is to have been caused by the change itself" (line 107). Small independent
  changes are easier to validate: fewer tests, and failures easier to diagnose (line 109).
- Law: as quoted.
- Sizes: "Finding the root cause of a test failure in a change of 25 files is pretty straightforward; finding 1 in a
  10,000-file change is like the proverbial needle in a haystack" (line 109). A good-sized LSC "could trigger a rerun
  of every single test at Google" (line 119).
- Conditions: the trade-off: smaller changes run the same tests several times; "Because engineer time spent tracking
  down test failures is much more expensive than the compute time required to run these extra tests", accepted; "That
  same trade-off might not hold for all organizations" (line 111). Footnote 6: transitive testing "probably sounds
  like overkill, and it likely is"; research on the right set of tests continues (line 336). Large changes leave the
  local environment "permanently out of sync with head"; flaky tests or missing coverage need manual intervention
  (line 121). LSCs must "plan time to catch downstream clients whose code backslides" (line 119).
- Cannot do: (footnote 6 as above).
- Depends on: none.
- Place: "Testing", lines 105-121.

## P51-63. The TAP train: batch-testing many changes at once (X-333 t4-swegoogle)
- What it is: "The core insight to LSCs is that they rarely interact with one another, and most affected tests are
  going to pass for most LSCs. As a result, we can test more than one change at a time and reduce the total number of
  tests executed" (line 125). Based on two facts: LSCs are "pure refactorings and therefore very narrow in scope,
  preserving local semantics", and individual changes "are correct more often than not" (lines 127-133).
- Law: five steps, "started fresh every three hours": (1) per change, "a sample of 1,000 randomly-selected tests";
  (2) gather changes that passed into one uber-change, "the train"; (3) "Run the union of all tests directly affected
  by the group of changes"; (4) "For each nonflaky test that fails, rerun it individually against each change that
  made it into the train to determine which changes caused it to fail"; (5) a per-change report of passing and
  failing targets, "evidence that an LSC is safe to submit" (lines 137-152).
- Sizes: every three hours; 1,000 tests per change; step 3 "can take more than six hours" and may mean every test in
  the repository (lines 137-146). Footnote 9: single-change isolated runs "are very expensive and are performed only
  during off-peak hours" (line 339).
- Conditions: holds while changes rarely interact and mostly pass (line 125).
- Cannot do: none stated.
- Depends on: P51-62.
- Place: "Riding the TAP Train", lines 123-152.

## P51-64. Shard testing by union, then intersection with failures; flaky tests ignored (X-333 t4-swegoogle)
- What it is: each shard runs through TAP over "every test that depends on the files in a given change transitively"
  (line 278). For shards affecting many tests: "first running the union of all affected tests for all shards, and
  then for each individual shard running just the intersection of its affected tests with those that failed the
  first run" (line 280). Each shard is tested for safe independent submission, not only the master change; standard
  project presubmits are not used because a shard can hold arbitrary files (line 206).
- Law: "Most of these unions cause almost every test in the codebase to be run, so adding additional changes to that
  batch of shards is nearly free" (line 280).
- Sizes: "the vast majority of shards affect fewer than one thousand tests, out of the millions across our codebase"
  (line 280).
- Conditions: "independent low-probability events are almost certainties at large enough scale"; flaky tests
  "seriously affect the throughput of an LSC system" (line 282). "recently flaky tests are now ignored when submitting
  via our automated tooling" because confidence in a single semantic-preserving machine-generated change exceeds that
  in a recently flaky test (line 284).
- Cannot do: "a single shard can cause a regression that is detected only by a flaky test going from flaky to
  failing"; seen "so rarely" that it is handled by human communication (line 284).
- Depends on: P51-62, P51-65.
- Place: "Testing" (infrastructure) lines 202-206; "Testing" (process) lines 276-286.

## P51-65. Rosie: sharding a master change and running each shard through test-mail-submit (X-333 t4-swegoogle)
- What it is: "the set of tooling that shards a master change into smaller pieces and manages the process of testing,
  mailing, reviewing, and committing them independently" (line 200). "Rosie takes a large change and shards it based
  upon project boundaries and ownership rules into changes that can be submitted atomically. It then puts each
  individually sharded change through an independent test-mail-submit pipeline" (line 262).
- Law: "individual shards should be committable independently. This means that they don't have any interdependence or
  that the sharding mechanism can group dependent changes (such as to a header file and its implementation) together"
  (line 286).
- Sizes: Rosie "caps the number of outstanding shards for any given LSC, runs at lower priority, and communicates with
  the rest of the infrastructure about how much load it is acceptable to generate on our shared testing
  infrastructure" (line 262); no cap value given. "thousands of changes per day" (line 308). scoped_ptr migration at
  its height: "more than 700 independent changes, touching more than 15,000 files per day"; "Today, we sometimes
  manage 10 times that throughput" (line 164).
- Conditions: usually the change is too large for a single global change because of VCS limits (line 254).
- Cannot do: none stated.
- Depends on: P51-58.
- Place: "Change Management" line 200; "Sharding and Submitting" lines 260-264; "Submitting" lines 304-308.

## P51-66. Changes as cattle, not pets (X-333 t4-swegoogle)
- What it is: handcrafted changes are "pets"; LSC changes are treated as "cattle: nameless and faceless commits that
  might be rolled back or otherwise rejected at any given time with little cost unless the entire herd is affected"
  (lines 266-272).
- Law: "Having automation means that tooling can be updated and new changes generated at very low cost, so losing a
  few cattle now and then isn't a problem" (line 274).
- Sizes: pets take "days or weeks" (line 270).
- Conditions: rejection often from "an unforeseen problem not caught by tests, or even something as simple as a merge
  conflict" (line 272).
- Cannot do: none stated.
- Depends on: P51-68.
- Place: "Cattle Versus Pets", lines 266-274.

## P51-67. Review routing: weighted owners, added reviewers, a global approver with pattern tools (X-333 t4-swegoogle)
- What it is: after testing, Rosie mails each change; reviewer discovery uses an owners detection service that reads
  OWNERS files and "weights each owner based upon their expected ability to review the specific shard"; "If a
  particular owner proves to be unresponsive, Rosie adds additional reviewers automatically" (line 290). Local owners
  gave LSCs only cursory review; so only changes needing local context go to them, and all others to "a 'global
  approver': someone who has ownership rights to approve any change throughout the repository" (line 298). Global
  approvers "use a separate set of pattern-based tooling to review each of the changes and automatically approve ones
  that meet their expectations", examining manually "only a small subset that are anomalous because of merge conflicts
  or tooling malfunctions" (lines 300-302).
- Law: as quoted.
- Sizes: none stated.
- Conditions: for most mechanical LSCs "it's cheaper to have a single expert understand the nature of the change and
  build automation around reviewing it properly" (line 246). Footnote 10: human review time costs "far outweigh the
  technical ones" (line 340). Breaking an LSC into shards makes human verification "much easier" (line 156).
- Cannot do: local owners "trust the engineers generating LSCs too much" (line 298).
- Depends on: P51-65.
- Place: "Code Review" line 156; "Mailing reviewers" line 290; "Reviewing" lines 296-302.

## P51-68. Change creation tools whose human effort is sublinear in the codebase (X-333 t4-swegoogle)
- What it is: textual and semantic analysis of the codebase: Kythe gives "a complete map of the links between parts of
  our codebase" (callers of a function, derived classes) with programmatic access; compiler-based indices drive AST
  transformations (ClangMR, JavacFlume, Refaster) "in a highly parallelizable way"; small changes use sed, regular
  expressions or scripts (lines 190-192). Generation "should be as automated as possible so that the parent change can
  be updated as users backslide into old uses or textual merge conflicts occur" (line 256).
- Law: "its human effort scale sublinearly with the codebase; in other words, it should take roughly the same amount
  of human time to generate the collection of all required changes, no matter the size of the repository"; tooling
  "comprehensive across the codebase" (line 194).
- Sizes: "if a change requires more than 500 edits, it's usually more efficient for an engineer to learn and execute
  our change-generation tools rather than manually execute that edit. For experienced 'code janitors,' that number is
  often much smaller" (line 196). Fixing the stl_util.h/map-util.h separator took "a couple weeks' worth of
  background-task effort" (line 61).
- Conditions: when tools cannot generate the global change, generation is sharded across humans: Operation RoseHub,
  "more than 2,600 patches" by "more than 50 humans", "much more labor intensive" but quicker for time-sensitive cases
  (lines 220-222, 256). Footnote 14: backsliding comes from copy-paste, long-running changes and habit (line 344).
- Cannot do: uses "in generated code that weren't detectable by our automated tooling" and nuanced behaviour
  dependencies ("Hyrum's Law") form a long manual tail (line 166).
- Depends on: none.
- Place: "Codebase Insight" lines 188-196; "Change Creation" lines 252-258; case studies lines 55-63, 216-222.

## P51-69. Language features for non-atomic migration; formatter as a separate pass (X-333 t4-swegoogle)
- What it is: LSCs are done per language; "type aliasing and forwarding functions are invaluable for allowing existing
  users to continue to function while we introduce new systems and migrate users to them non-atomically" (line 210).
  scoped_ptr was removed by "first making it a type alias of std::unique_ptr and then performing the textual
  substitution between the old alias and the new, before eventually just removing the old scoped_ptr alias" (line
  170). Statically typed languages are easier: compiler tools and static analysis "reject invalid transformations
  before they even get to the testing phase" (line 212). All generators run the language's automatic formatter "as a
  separate pass so that the change-specific tooling does not need to concern itself with formatting specifics" (line
  214).
- Law: as quoted.
- Sizes: "more than 500,000 references to scoped_ptr scattered among millions of source files"; "several months",
  "several engineers ... in parallel" (lines 162-164).
- Conditions: languages lacking these features are "often difficult to migrate ... incrementally" (line 210);
  footnote 12: Go added such features for refactoring (line 342). A widely used API taking scoped_ptr as a parameter
  "made small independent changes difficult"; a call-graph tool changing an API and its callers transitively in one
  commit was rejected for fear "the resulting changes would themselves be too large to commit atomically" (line 168).
  "Without automated formatting, large-scale automated changes would never have become the accepted status quo"
  (line 214).
- Cannot do: dynamically typed languages (Python, Ruby, JavaScript) "are extra difficult for maintainers" (line 212).
- Depends on: P51-68.
- Place: "Language Support" lines 208-214; scoped_ptr case lines 158-170.

## P51-70. Authorisation by a small committee; cleanup against backsliding (X-333 t4-swegoogle)
- What it is: four phases with "very nebulous boundaries": authorization, change creation, shard management, cleanup
  (lines 226-238). Authors write a brief document: reason, "estimated impact across the codebase (i.e., how many
  smaller shards the large change would generate)", FAQ and change description; "domain review" from the API's owners
  (line 244). A list of "about a dozen people" oversees; often directs reviews to a global approver; approves broad
  sets of related changes; may fast-track; arbitrates conflicts, "rarely" needed (lines 246-250). Cleanup: a system
  "that prevents additional introductions of the symbol or system"; Tricorder flags new uses of deprecated objects at
  review time (line 312).
- Law: "The goal of this process is not to prohibit LSCs, but to help change authors produce the best possible
  changes" (line 182).
- Sizes: about a dozen people (line 246). Footnote 13: rejected outright only "dangerous" changes (NULL to nullptr) or
  "extremely low-value" ones (British to American spelling); "the threshold for approval has" dropped as LSC cost
  fell (line 343).
- Conditions: tooling made generating changes cheap, so "it became equally easy for a single engineer to impose a
  burden on a large number of reviewers" (line 180). A cleanup may not be worth it, e.g. "a common typo without any
  way of preventing recurrence" (line 182). Owners "don't hold a veto over the broader LSC" (line 186). "done" varies
  from removing the old system entirely to migrating only high-value references (line 312). Successor systems are
  designed "with a migration path from older systems in mind" (line 240).
- Cannot do: none stated.
- Depends on: P51-67, P51-68.
- Place: "Policies and Culture" lines 176-186; "The LSC Process", "Authorization", "Cleanup" lines 224-250, 310-312.

---

# X-336. Creager, "Introducing stack graphs", The GitHub Blog, 9 December 2021 (updated 23 July 2024)

Plain copy: R2`kit-arch-2026-12-01\C\t5-stackgraphs\blog.txt` (429 lines). Lines 1-66 and 270-429 are page navigation,
tags, related posts and footer; the post is lines 67-268. All of the post's figures (code samples drawn as pictures
and the graphs) are absent from the plain copy; only the text around them remains. No measured numbers are given.

## P51-71. Why name binding is hard at hosting scale (X-336 t5-stackgraphs)
- What it is: code navigation ("jump to definition", "find all references") must map each reference to its
  definitions for all hosted code (lines 97-105). Difficulties: shadowing rules are language-specific (Python later
  definition wins; Rust forbids shadowing of top-level definitions but allows it for locals; navigation may still want
  a result for erroneous code) (lines 111-113); references cross files, packages and repositories by language-specific
  import rules (lines 115-117); "it was an intermediate file that changed--not the file containing the reference, nor
  the file containing the original definition" (line 119); no per-repository configuration or CI job (line 121);
  every language must be describable "as easy as possible" (line 125).
- Law: "If we're not careful, we'll have to reanalyze every file in the repository, and in all its dependencies,
  whenever any file changes! This makes the amount of work we must do quadratic in the number of changed files, rather
  than linear" (line 119).
- Sizes: none numeric; "in each commit that we receive, it's very likely that only a small number of files have been
  modified" (line 123).
- Conditions: summary list, lines 127-137: different binding rules per language; some complex; "The result might
  depend on intermediate files"; no manual per-repository configuration; "We need incremental processing to handle our
  scale".
- Cannot do: none stated here.
- Depends on: none.
- Place: "What is code navigation?", "Why is this hard?", lines 97-137.

## P51-72. Per-file facts at index time, merged graph at query time (X-336 t5-stackgraphs)
- What it is: based on the scope graphs framework of Eelco Visser's group at TU Delft (line 141). "at index time ...
  we look at each file completely in isolation", extracting facts "that describe the definitions and references in
  the file, and all possible things that each reference could resolve to" (line 143). In kitchen.py the broil
  reference is left unresolved: "we must ignore that while extracting incremental facts" (lines 151-153). "At query
  time ... We can load the graphs for each of the files, producing a single 'merged' graph for the entire commit"
  (line 155).
- Law: "Within this merged graph, every valid name binding is represented by a path from a reference node to a
  definition node" (line 157).
- Sizes: none stated.
- Conditions: incremental reuse "for the files that haven't changed" (line 123); definitions (including the module)
  are definition nodes, references are reference nodes; an import is "a gadget of nodes" (lines 149-151).
- Cannot do: see P51-73: not every path is a valid binding (line 159).
- Depends on: P51-73, P51-76.
- Place: "Stack graphs", lines 139-157.

## P51-73. The symbol stack rules out invalid paths (X-336 t5-stackgraphs)
- What it is: graph paths exist from the broil reference to the saute and bake definitions as well; "To rule out those
  paths, we also maintain a symbol stack while searching for paths" (line 159).
- Law: "Each blue node pushes a symbol onto the stack, and each red node pops a symbol from the stack. Importantly, we
  are not allowed to move into a 'pop' node if its symbol does not match the top of the stack" (line 159). At the
  definitions the stack holds <broil>, "ensuring that the only valid path that we discover is the one that ends at the
  broil definition" (line 161).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P51-72.
- Place: "Stack graphs", lines 159-161.

## P51-74. Edge precedences encode shadowing and conflict rules (X-336 t5-stackgraphs)
- What it is: "we annotate some of the graph edges with a precedence value. Paths that include edges with a higher
  precedence value are preferred over those with lower precedences", which handles Python's shadowing (line 165).
  Rust's rule that same-named top-level definitions conflict is modelled by "a single node that all definitions hang
  off of" (line 169).
- Law: higher precedence preferred (line 165). For conflicts: show all conflicting definitions "by giving them all
  the same precedence value", or "just the first one (by assigning precedences sequentially)" (line 169).
- Sizes: none stated.
- Conditions: each language uses "a different pattern of edges" (lines 149, 167).
- Cannot do: none stated.
- Depends on: P51-73.
- Place: "Stack graphs", lines 163-169.

## P51-75. Jump to definition as a path search (X-336 t5-stackgraphs)
- What it is: the query procedure: the user clicks a reference; the stack graphs of each file in the commit are
  loaded and merged; "a path-finding search starting from the reference node ... considering symbol stacks and
  precedences to ensure that we don't create any invalid paths"; valid paths are the definitions, shown in a hover
  card (lines 171-189).
- Law: as listed.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: "Performing a full path-finding search for every 'jump to definition' query seems wasteful. Can we
  precalculate more information at index time while still being incremental?" is raised and left to the talk and the
  crate (lines 241, 268).
- Depends on: P51-72, P51-73, P51-74.
- Place: "Stack graphs", lines 171-189.

## P51-76. Graph construction from parse trees by declarative per-language rules (X-336 t5-stackgraphs)
- What it is: Tree-sitter parsers give a concrete syntax tree (example at lines 199-215); its query language finds
  patterns, e.g. "(function_definition name: (identifier) @name) @function" (lines 217-222). A new graph construction
  language uses "stanzas to define the gadget of graph nodes and edges that should be created for each occurrence of a
  Tree-sitter query, and how the newly created nodes and edges should connect to graph content that you've already
  created elsewhere" (line 224); example stanza creating a definition node with kind, symbol and an edge from the
  containing scope (lines 226-233).
- Law: "This approach lets us create stack graphs incrementally for each source file ... while only having to analyze
  the source code content, and without having to invoke any language-specific tooling or build systems. (The only
  language-specific part is the set of graph construction rules for that language!)" (line 235).
- Sizes: none stated.
- Conditions: no repository configuration and no build or CI job (line 93); first released for all public and private
  Python repositories (line 93).
- Cannot do: open questions left unanswered in the post: dataflow through a parameter (passthrough(A).one), tracing
  inheritance and generic type parameters (Java String.length via HashMap<String, String>), and why not LSP or LSIF
  (lines 239-266).
- Depends on: P51-72.
- Place: "Creating stack graphs using Tree-sitter" and "But wait, there's more!", lines 191-268.

---

# X-331. York University EECS 4313, module 11, "Slicing" (lecture slides SL-1 to SL-18; "Chapter 9" of the course text)

Plain copy: R2`kit-arch-2026-12-01\C\t4-york\module11-slicing.txt` (234 lines). Slide numbers SL-n are printed at
each slide's foot. Figures 9.9 and 9.10 of the course text are referred to, not included (line 232). Teaching
material; no measured sizes.

## P51-77. A slice S(V, n): the statements before n that contribute to V at n (X-331 t4-york)
- What it is: informally, "a set of program statements that contributes to or affects the value of a variable at some
  point in a program" (lines 13-15). Its point: "separate a program into components that have a useful functional
  meaning", ignoring parts that do not contribute (lines 36-43).
- Law: "Given a program P and a set of variables V in P and a statement or statement fragment n", S(V, n) is "A set of
  node numbers in a program graph", "The set of all statements and statement fragments in P prior to the node n that
  contribute to the values of variables in V at node n"; "Prior to is a dynamic execution time notion" (lines 20-31).
- Sizes: none stated.
- Conditions: "Cannot do this with du-paths, as slices are not simply sequences of statements or statement fragments"
  (lines 45-46).
- Cannot do: none stated.
- Depends on: P51-78.
- Place: SL-2 to SL-5, lines 1-46.

## P51-78. What "contributes to" includes: kinds of use and definition (X-331 t4-york)
- What it is: uses and definitions are refined: P-use (decision predicate), C-use (computation), O-use (output), L-use
  (location: pointers, subscripts), I-use (iteration: loop counters, indices), I-def (defined by input), A-def
  (defined by assignment) (lines 51-61).
- Law: for one variable v: "Include all I-def, A-def"; "Include any C-use, P-use of v, if excluding it would change the
  value of v"; "Include any P-use or C-use of another variable, if excluding it would change the value of v" (lines
  71-76). L-use and I-use: "Inclusion is a judgment call"; exclude non-executable nodes such as declarations "If a
  slice is not to be compilable"; "Exclude O-use, as does not change the value of v" (lines 83-94).
- Sizes: example: program of 9 lines; S(sum, 8) = lines {1, 2, 4, 5, 7, 8} (lines 97-117). A 19-line class exercise
  is given without its answer (lines 120-158).
- Conditions: "Textbook excludes all non-executable statements such as variable declarations" (lines 63-64); the
  example slice keeps the declaration on line 1 and drops the product lines 3, 6, 9.
- Cannot do: none stated.
- Depends on: none.
- Place: SL-6 to SL-11, lines 49-158.

## P51-79. Which slices to make (X-331 t4-york)
- What it is: course rules for choosing slices (lines 159-192).
- Law: "Make slices on one variable": "Slices with more variables are super sets of a one variable case"; "Do not make
  a slice S(V, n) where the variables of interest are not in node n" (lines 161-167). "Make slices for all A-def nodes";
  "Make slices for all P-use nodes", "Very useful in decision intensive programs" (lines 172-175). "Try to make slices
  compilable": include declarations and directives; "Such slices become executable and more easily tested" (lines
  177-180). "Avoid slices on C-use": "They tend to be redundant"; "Avoid slices on O-use": "They are the union of all
  the A-def and I-def slices", which "Dramatically increases test effort" (lines 185-192).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P51-77, P51-78.
- Place: SL-12 to SL-14, lines 159-192.

## P51-80. Relative complements and the lattice of slices (X-331 t4-york)
- What it is: "Relative complement of slices can have diagnostic value": divide the program into two parts; "If the
  error does not lie in one part, then it must be in the relative complement" (lines 197-203). "Slices and DD-paths
  have a many-to-many relationship"; "Sometimes well-chosen relative complement slices can be identical to DD-paths"
  (lines 208-214). "Developing a lattice of slices can improve insight in potential trouble spots"; a lattice is "A
  directed acyclic graph" that "Shows 'contained-in' relationships" (lines 216-232).
- Law: as quoted.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P51-77, P51-79.
- Place: SL-15 to SL-18, lines 195-234.
