# Account O4: published, engineered systems (unread parts of X-058, X-061, X-060)

Reader O4, step 2 of the kit's final-design round, 10 December 2026. Places are line numbers of `squeezed.txt` in each
text's folder under `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\` (the same
copy the field account `FIELD-PUBLISHED-SYSTEMS.md` and `STEP2-PARTLY-READ.jsonl` number by). Only the parts not read
before were read. Search mechanics only; no reaction or laboratory content is written.

| id | key | lines in plain copy | lines read (this step) | entries |
|---|---|---|---|---|
| X-058 | ai-robin | 1275 | 1-79, 120-517, 723-1275 (references 518-722 not read) | 0: stopped by the platform's safety check (rule 6) |
| X-061 | plan-retro-star | 937 | see its section | see its section |
| X-060 | plan-segler-mcts | 880 | see its section | see its section |

## X-058 (ai-robin)

The platform's safety check stopped this part after the reading of lines 723 to 1275. Under rule 6 of the brief the
part was stopped there and nothing of it is written; it was not retried or reworded. No entry for X-058.

## X-061 (plan-retro-star): Retro*, best-first search over an AND-OR tree (Chen and others, ICML 2020)

Lines read in this step: 61-469 (the part 95-111 and 398-420 read before was re-crossed for context), 524-635.
References 470-523 not read. Lines 636-937 are the drawn search trees of Figures 7 and 8 (node labels and edge
probabilities; captions at the end): one line, no entry. The field account's entry is B2; entries below add what it
lacks. The two-column text comes through interleaved: places are the lines where both columns share the range.

## O4-1. The one-step proposer as the unit of expansion (X-061 plan-retro-star)
- What it is: the planner does not know how to make a target; it calls a learned one-step model that, for one item,
  returns a short list of ways to make it, each with the inputs it needs and a cost. The whole plan is built by
  calling it again on every input not yet available ("backward chaining that starts from the molecule t, and perform
  a series of one-step retrosynthesis prediction until all the reactants required are from I").
- Law: "B(·) : t → {Ri, Si, c(Ri)} i=1..k (1) which outputs at most k reactions Ri, the corresponding reactant sets
  Si and costs c(Ri)"; the cost "can be the actual price of the reaction Ri, or simply the negative log-likelihood of
  this reaction under model B" (lines 82-93). Goal: a plan whose leaves are all in the given set I.
- Sizes: k = top-50 templates per call, out of 380K distinct templates (lines 378-381); one call ~0.3 s and "> 99% of
  running time" (lines 393-395).
- Conditions: the plan should be "chemically sound with high probability", of "as low cost as possible", and with the
  "number of retrosynthesis steps ... limited" (lines 121-129); quality "can be measured by the reaction cost, where
  such cost is known to our model" (lines 132-135).
- Cannot do: reagents and reaction conditions are ignored "for simplicity" (footnote 2, lines 118-119).
- Depends on: none of this text's other mechanisms.
- Place: section 2.1, lines 63-135.

## O4-2. Proof-number search: prove or disprove the root by counting leaves (X-061 plan-retro-star)
- What it is: the earlier AND-OR search the paper sets itself against. Each node carries the least number of leaves
  that must be proved to prove it (pn) and to disprove it (dn); search walks from the root choosing the child with
  the least pn at OR nodes and least dn at AND nodes, expands a leaf, and updates the numbers back to the root.
- Law: AND node: "pn(u) = Σ v∈ch(u) pn(v), dn(u) = min v∈ch(u) dn(v)"; proved node "pn(u) = 0, dn(u) = +∞" (eq 2);
  OR node: "pn(u) = min pn(v), dn(u) = Σ dn(v)"; disproved "pn(u) = +∞, dn(u) = 0" (eq 3). Variant DFPN-E adds a cost:
  "pn(u) = min v∈ch(u) (h(u, v) + pn(v))" (eq 4) "together with manually defined thresholds" (lines 121-206).
- Sizes: none stated.
- Conditions: designed "for the speed of a proof, not necessarily the overall solution quality"; pn, dn and
  thresholds are designed by hand, "time-consuming to tune, but also hard to generalize well when solving new target
  molecule t or dealing with new one-step model or reaction data" (lines 208-215).
- Cannot do: as above; DFPN-E's gain from a learned value was nil "because we dont have a good initialization of the
  disproof number" (lines 441-443).
- Depends on: O4-1.
- Place: section 2.3, lines 121-215.

## O4-3. Why the set-of-items tree with rollouts was replaced (X-061 plan-retro-star, on the MCTS planner of X-060)
- What it is: in the earlier tree search each node is the set of items still to be made; a child takes one item m out
  of the set and puts in its inputs. Two faults named: the rollout is slow and, in a one-player search, its return
  "could be highly inaccurate"; and the set-per-node form "brings the sparsity in the variance estimation" and stops
  the search from using the structure of sub-problems; it also cannot reuse earlier plans.
- Law: child set "Mv = (Suv ∪ Mu) \ {m} \ I" (lines 160-164).
- Sizes: none stated.
- Conditions: the paper's argument; MCTS "has achieved ground breaking successes in two player games" (lines 152-155).
- Cannot do: none stated.
- Depends on: O4-1.
- Place: section 2.2, lines 152-174; lines 55-61.

## O4-4. The search loop: select one frontier item, expand once, update (X-061 plan-retro-star)
- What it is: the tree starts with the target alone. Each step picks the unexpanded item on the frontier whose best
  whole plan is estimated cheapest, calls the proposer on it once, hangs the returned ways and their inputs under it
  ("one AND-OR stump"), and updates the estimates of the items that depend on it. "Unlike in MCTS ... where multiple
  calls to B(·) is needed till a terminal state during rollout, here the expansion only requires a single call to the
  one-step model."
- Law: Algorithm 1 "while route not found do mnext ← argmin m∈F(T) Vt(m); {Ri, Si, c(Ri)} ← B(mnext); add Ri under
  mnext; add Sij under Ri; Update Vt(m) for m in F(T)" (lines 178-193); selection "mnext = argmin m∈F(T) Vt(m|T)"
  (eq 5, line 215). F(T): "all the molecule nodes in T that haven't been expanded before" (lines 202-204).
- Sizes: one proposer call per iteration; budget counted in calls, hard limit 500 (line 358).
- Conditions: OR node = item, AND node = way of making it (lines 183-186). In practice "we prefer the algorithm to
  return once a solution is found" (Remark 2, lines 321-322).
- Cannot do: none stated.
- Depends on: O4-1, O4-5, O4-6.
- Place: section 3.1, lines 178-235; Figure 2, lines 238-245.

## O4-5. The estimate of a whole plan through an item: cost so far plus cost to come (X-061 plan-retro-star)
- What it is: borrowed from A*: the value of an item is the exact cost of the steps already in the tree on the plan
  that would contain it, plus the estimated cost of the items on that plan still to be made. A "reaction number"
  carries, for each node, the least estimated cost for it to happen in the present tree.
- Law: "Vt(m|T) = gt(m|T) + ht(m|T)" (eq 6, line 257). "rn(R|T) = c(R) + Σ m∈ch(R) rn(m|T); rn(m|T) = Vm, m ∈ F(T);
  min R∈ch(m) rn(R|T), otherwise" (eq 7, lines 274-279). "Vt(m|T) = Σ r∈A(m|T)∩Vr(T) c(r) + Σ m'∈Vm(T),
  pr(m')∈A(m|T) rn(m'|T)" (eq 8, lines 246-252): the first sum the steps on the path to the root, the second the
  sibling inputs every AND node on that path still needs. Example: "Vt(f|T) = gt(f|T) + ht(f|T), where gt(f|T) =
  c(P) + c(R), and ht(f|T) = Va + Vc + Vf + Vk" (line 245).
- Sizes: none stated.
- Conditions: gt is computed from what is in the tree; ht "can only" be estimated "since the required reactions are not
  in the search tree yet" (lines 264-268).
- Cannot do: none stated.
- Depends on: O4-7 (the estimate Vm).
- Place: section 3.2, lines 246-268.

## O4-6. The update: bottom-up, cached, stopping where the change dies (X-061 plan-retro-star)
- What it is: after an expansion, the new nodes get values, then the change (delta) is carried up the ancestor path
  and into sibling sub-trees; the walk stops at the first ancestor whose value does not change. Because siblings
  share one value, it is stored once in their common parent.
- Law: naive cost "O(depth(T))" (lines 280-283). "Vt(ma|T) = Vt(mb|T) if pr(ma|T) = pr(mb|T)", so Vt is cached per
  reaction node and rn per node, which "would allow us to visit each related node only once for minimal update"
  (lines 531-536). Algorithm 2: new values for the k ways, "delta ← new rn − rn(mnext)"; "while delta ≠ 0 and
  mcurrent is not root" add delta to the parent way and its Vt, call UpdateSibling on the other inputs, move up only
  if the parent item's minimum changed (lines 537-558). Algorithm 3 adds delta through a sibling's whole sub-tree
  (lines 565-569). "it immediately stops when the influence of the expansion vanishes"; "a O(1) delta update ...
  avoiding a direct computation which may require O(k) or O(depth(T)) summations" (lines 570-572). A frontier item's
  Vt is recomputed only if an ancestor's child set meets the updated set (lines 291-295).
- Sizes: none stated beyond the orders above.
- Conditions: "The expansion of a node m can potentially affect all other nodes in F(T) in the worst case. However
  ... will only affect another node v in the frontier when it is on the current best synthesis solution that composes
  Vt(v|T)"; "efficient caching and lazy propagate mechanism" (lines 297-305).
- Cannot do: none stated.
- Depends on: O4-5.
- Place: section 3.3, lines 270-305; Appendix A, lines 524-572.

## O4-7. Learning the cost-to-go offline from solved plans (X-061 plan-retro-star)
- What it is: the estimate Vm of what an item will still cost is learned before search from plans built out of past
  records, not by rollouts during search nor by hand rules. Two losses: fit the known best cost, and keep the way
  actually used ranked ahead of the other proposed ways by a margin.
- Law: "Rtrain = {rti = (mi, vi, Ri, B(mi))}" (lines 312-317); "Lreg(rti) = (Vmi − vi)²" (line 320); "Lcon(rti, Rj) =
  max{0, vi + ε − c(Rj) − Σ m∈Sj Vm}" (eq 9), "ε is a positive constant margin to ensure ri has higher priority for
  expansion than its alternatives even if the value estimates have tolerable noise"; objective "min E[Lreg] + λ E
  Rj∈B(mi)\{Ri} [Lcon]" (eq 10) (lines 319-342).
- Sizes: input a fingerprint "of radius 2 with 2048 bits" into "a single-layer fully connected neural network of
  hidden dimension 128", output one scalar (lines 295-299); λ = 1 by default (lines 344-345).
- Conditions: needs the set of available items "given beforehand" for constructing the training plans (lines 309-312).
- Cannot do: "it is impossible to obtain the exact value of Vm for every molecule m" (lines 289-290).
- Depends on: O4-9 (the plan data).
- Place: sections 4, 4.1, 4.2, lines 289-345.

## O4-8. The guarantee and its halting rule (X-061 plan-retro-star)
- What it is: if the cost-to-go never overestimates, the search is A* and returns a best plan, provided it does not
  stop at the first plan found but when no frontier item could lead to a cheaper one.
- Law: "Theorem 1 Assuming Vm or its lowerbound is known for all encountered molecules m, Algorithm 1 is guaranteed
  to return an optimal solution, if the halting condition is changed to 'the total costs of a found route is no larger
  than argmin m∈F(T) Vt(m)'" (lines 308-314; 585-588). "Remark 1: If we define the cost of a reaction to be its
  negative log-likelihood, then 0 is the lowerbound of Vm" (lines 316-319). Lemma 2: the estimated future cost with a
  lower bound is "a lowerbound of true ht(m|T)" (lines 578-583). Proof: "Combine Lemma 2 and Theorem 1 in the original
  A* paper (Hart et al., 1968)" (line 588).
- Sizes: none stated.
- Conditions: the learned Vm of O4-7 is not proved to be a lower bound; in practice the search returns at the first
  solution (Remark 2, lines 321-322), so the guarantee holds for the halting rule above and for Vm = 0 (Retro*-0).
- Cannot do: none stated.
- Depends on: O4-4, O4-5.
- Place: section 3.4, lines 307-322; Appendix B, lines 573-588.

## O4-9. Graph instead of tree (X-061 plan-retro-star)
- What it is: the true space is a directed graph (intermediates can share inputs); the update of eq 7 can be done on
  the bipartite graph with a shortest-path algorithm; searched as a tree, repeated states may give a worse plan.
- Law: "the calculation of Eq (7) will be performed using shortest path algorithm instead. As there will be no negative
  loops, shortest path algorithm will still converge" (lines 330-333).
- Sizes: none stated.
- Conditions: "as loopy synthesis is rare in real world, we mainly focus on the tree structured search"; the graph
  form is left to "future work" (lines 334-339).
- Cannot do: the tree form "may possibly find sub-optimal solution due to the repetition in state representation"
  (lines 334-336).
- Depends on: O4-5.
- Place: section 3.5, lines 323-339.

## O4-10. Building a benchmark and training plans from a record of past steps (X-061 plan-retro-star)
- What it is: from a public record of single steps and a catalogue of available items, every item that can be made
  from the record's steps is given its shortest plan ending in available items; these plans train the estimate and
  score plans without human experts. The test set keeps only plans whose steps are all within the proposer's top 50,
  and drops the targets an easy heuristic breadth-first planner solves in a fixed time.
- Law: none stated as formula; procedure lines 360-374, 386-403.
- Sizes: 3.8M records to September 2016; 1.3M after cleaning; split 80%/10%/10% (lines 360-370); catalogue of 231M
  available items (lines 386-390); 299202 training plans, 65274 validation plans, 189 test plans (lines 372-374).
- Conditions: test and training/validation have "no overlap" (lines 364-365).
- Cannot do: the field's open problem is "the ambiguous definition of 'good synthesis routes'" (field account B2).
- Depends on: O4-1.
- Place: sections 5.1.1 and 5.1.2, lines 346-403.

## O4-11. What the learned estimate buys, measured by proposer calls (X-061 plan-retro-star)
- What it is: the paper's own measures. Time is the count of proposer calls; success is a plan found within 500.
  Removing the learned estimate (Vm = 0, "Retro*-0") and adding it to the other two searches separate the estimate's
  effect from the search's.
- Law: none stated.
- Sizes (Table 1, line 352-358, columns Retro*, Retro*-0, DFPN-E+, DFPN-E, MCTS+, MCTS, Greedy DFS): success 86.84%,
  79.47%, 53.68%, 55.26%, 35.79%, 33.68%, 22.63%; calls 156.58, 208.58, 289.42, 279.67, 365.21, 370.51, 388.15; shorter
  than expert 50, 52, 59, 59, 18, 14, 26; better cost than expert "112 102 22 25 46 41" with one figure lost in
  extraction (line 357). Retro*-0 "outperformed by Retro* by 6% in terms of success rate" (lines 428-433). The learned
  Vm in MCTS in place of rollout "helps MCTS as expected due to having a value estimate with less variance than
  rollout"; DFPN-E not improved (lines 435-443). Counting best plans per target among all methods, Retro* gives "4×
  more best routes than the second best method" by cost, and about the same by length, which it does not optimise
  (lines 430-439). Success against calls (Figure 4): the gap "enlarging ... as the time limit increases" (lines
  463-469).
- Conditions: 500-call hard limit; 189 test targets.
- Cannot do: none stated.
- Depends on: O4-4, O4-7, O4-10.
- Place: section 5.2, lines 376-469.

## O4-12. The same search on hierarchical task planning (X-061 plan-retro-star)
- What it is: tasks as OR nodes that can be done by several methods, methods as AND nodes needing a sequence of
  sub-tasks, each method with a nonnegative cost; decompose recursively until every leaf is a primitive task; find
  the least total cost in limited time, measured "by the number of expansions of task nodes", with the optimal
  halting rule of Theorem 1. A synthetic experiment.
- Law: approximation ratio "= solution cost / ground truth best solution cost" (lines 620-621).
- Sizes: success rate against time limit 15, 20, 25, 30, 35 expansions: Retro* .67 .91 .96 .98 1.; Retro*-0 .50 .86
  .95 .98 .99; DFPN-E .02 .33 .74 .93 .97 (Table 2, lines 615-619). At limit 35: average ratio 1, 1, 1.5; maximum 1,
  1, 3.9 for Retro*, Retro*-0, DFPN-E (Table 3, lines 623-626).
- Conditions: synthetic; the size of the task space is not stated in the part read.
- Cannot do: none stated.
- Depends on: O4-4, O4-8.
- Place: Appendix D, lines 602-627.

