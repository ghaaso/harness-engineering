# Group new: selection turned into training

2 blocks, from: S5a S5b

### S5a-35. The estimate learned beforehand from solved plans, and what it buys in costly calls
- From: `ACC-O4`: O4-7, O4-10, O4-11 (plan-retro-star lines 289 to 469).
- In the field: [account; the table opened] the estimate of what an item will still cost is learned before any
  search from plans built out of past records (299,202 training plans), by two losses: fit the known best cost, and
  keep the way actually used ahead of the other proposed ways by a margin, "to ensure [it] has higher priority for
  expansion than its alternatives even if the value estimates have tolerable noise". The test set keeps only plans
  whose every step is within the proposer's first 50 and drops the targets an easy planner solves in a fixed time:
  189 plans. **What it buys:** 86.84 % against 79.47 % solved, at 156.58 against 208.58 calls (lines 352 to 354)
  [opened]: a quarter fewer calls [mine]; put into the other tree search in place of its rollout: 35.79 % against
  33.68 %; into the leaf-counting search: no gain. The table's row of plans cheaper than the expert's holds six
  figures for seven searches in the plain copy (line 357) [opened]: its assignment is not known.
- In the kit: an estimate of what a piece will still cost, learned from the records of earlier jobs.
- Law carried: the margin loss: what was used is kept ahead of what was not by a fixed amount, so that noise in the
  estimate does not reorder them.
- Condition carried: broken twice. The kit has no store of solved plans yet. And fitting a model is training,
  which under CLAUDE.md rules 3 and 9 needs the owner's word and a written hypothesis first. The counterpart that
  needs no training is a table of measured tokens per kind of place, kept by a program.
- Size carried: the field's: a quarter fewer costly calls and 7 points of success.
- Group: new: selection turned into training; also 6 and new: measuring the result (the way the test set is cut).
- Competes with, depends on: S5a-33; S5a-54.
- Opened: plan-retro-star lines 350 to 358.

### S5b-24. Selection turned into training: keep the runs that passed, fit on them, repeat; seed from a stronger model when the start rejects nearly all; sample the hard tasks more
- From: `ACC-P12` P12-5 (X-068 lines 267 to 272, 468 to 497), P12-6 (lines 274 to 294), P12-7 (lines 484 to 497),
  P12-8 (lines 499 to 503), P12-9 (lines 505 to 509, 519 to 522).
- In the field: Algorithm 1 [opened; two symbols are lost in the plain copy]: from a first policy, for N rounds: roll
  out a batch of B runs; add to a buffer those whose return is above a threshold; fit the model on the whole buffer. A
  small model "initially rejects the majority of trajectories, leading to very slow learning", so training starts by
  copying "high-quality trajectories collected by rejection-sampling from a larger LLM" and changes over "Once the
  language agent can solve a reasonable fraction of training problems"; no threshold is given. Hard tasks are sampled
  more [opened]: P(task k) = w_k / sum of w_j, w_k = M x (1 - f_k), f_k "a moving average of task k's pass rate as the
  agent is trained and M is a scaling factor (set to 20)". Several workers gather runs and train without waiting for
  one another. What it does to behaviour: the trained agent's runs "are generally shorter and less diverse, suggesting
  that self-training tends to converge on a subset of possible paths". Sizes: an 8-billion-parameter model; seeded
  with 2,841 runs, then 8 rounds: "a large initial jump" and 14 points more; unfitted, 1 % on that task set; on the
  other, 30 % unfitted, copied from 430 runs, then "up to 72% on the test set"; "a gap in performance on train and test
  set tasks, indicating some degree of overfitting". No batch size and no threshold value. [account, but for the two
  places]
- In the kit: the kit's own passed work as material for a small model that may be fitted, a local one; not the hosted
  workers. A rule the kit could follow: attempts that passed are kept with their returns; a small model is fitted on
  them in rounds; kinds of place with a low pass share are sampled more.
- Law carried: the loop: buffer_i = buffer_(i-1) plus the runs with return above the threshold; policy_i = fit on
  buffer_i. The sampling law as a spread of attempts over kinds of place: in proportion to (1 - q_k). [mine] at q of
  0.3, 0.6 and 0.9 that is 7 : 4 : 1, against 4.5 : 2 : 1 from the record's M = ln(1 - P)/ln(1 - q) (9, 4, 2). No
  counterpart in the hosted part of the kit: the fit.
- Condition carried: broken for hosted workers: their weights cannot be fitted. For a local small model it needs the
  owner's word and a written hypothesis first (CLAUDE.md rules 3 and 9), returns from checks that run (Q10), and
  tasks of one kind in the hundreds (the field used 500 and 149); and by rule 9 such a model is tested on a repository
  it was not trained on, where the field itself reports a gap between training and test tasks. Not known: whether
  places of one kind come again often enough across jobs.
- Size carried: field: 1 % unfitted, then the jump, then 14 points; 30 % to 72 %; M = 20. Kit: none computable.
- Group: new: selection turned into training.
- Competes with, depends on: the record's group 4, point 9 (what is remembered across jobs) and 9 (f) (a habit against
  a planner): convergence on "a subset of possible paths" is the habit's mark. Group 4, point 7 (the allocation law)
  and the square-root law of 9 (b): with this one, three laws for one place (list d). S1-31 (a learned ranker of
  files: what this repository measured); S5b-22.
- Opened: `P\ai-aviary\text.txt` lines 283 to 294 and 486 to 497.

