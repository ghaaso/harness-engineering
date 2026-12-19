
---

## Part 4. Width on accelerators (X-080), a planning tool (X-063), how the systems measured themselves, and the leads whose sources were opened

### S5b-31. The best width is a property of the kind of job; a dearer resource pays only above its price ratio; the supporting resource has a plateau of its own
- From: `ACC-P13` P13-24 (X-080 Table 1, lines 127 to 565, and lines 570, 581), P13-25 (lines 574 to 579, 590, 593,
  613), P13-26 (lines 570, 582, 588, 594, 609 to 615), P13-29 (lines 581, 590, 599, 615).
- In the field: six programs, each run on processors only and on 2, 4 and 8 accelerators, on two clouds and one
  on-site system. Minutes at 2, 4 and 8 on the first cloud [account, from the table read whole]: 131.99, 88.27, 41.51
  and 145.16, 97.07, 42.19 (the two germline programs); 28.4, 21.54, 28.6 and 83.7, 134.12, 144.48 (two of the somatic
  ones); 145.14, 109.23, 57.18 (the least fitted, 180.2 on processors only). "Although the two germline workflows
  scaled linearly with the number of GPUs ..., somatic callers ran faster with 4 versus 8 GPUs" for some [opened; text
  and table differ in places as printed, and the account lists where]. "results varied between variant callers on
  which numbers of GPUs were the fastest (ranging from 2 to 8); subsequently cost savings reflect a balance between
  speed and cost of a particular machine type that is not consistent between algorithms or cloud providers"; "Adding
  additional GPUs to the somatic runs resulted in minor improvements in runtimes (if any), but substantial increases
  in costs/hour" [opened]. Law: a run costs its machine's hourly price times its time; "we calculated a cost ratio
  metric by dividing the cost of the workflow by the xSpeedup" [opened] (the figure's caption words it "the ratio
  between cost per hour and fold speed-up"). Savings in the table run from 80 % to minus 747 %. The supporting
  resource: accelerator machines are fixed "with 12 CPUs/1 GPU"; on site "adding CPUs does decrease runtimes ..., but
  that reduction of runtimes plateaued after 48 CPUs" (one program at 8 accelerators) [opened]. Two unchecked guesses
  for 4 beating 8: "(1) the algorithm is hard coded to only use up to 4 GPUs, or (2) the MPI used is overloaded by
  adding additional GPUs" [opened]. The software runs on one system only, so 8 is its ceiling; on site the germline
  programs ran 8 and 15 minutes faster than on the clouds, which the authors put down to the closer coupling of
  processors and accelerators. Conditions: the somatic data are synthetic; one recorded run per configuration on the
  clouds [account].
- In the kit: workers at once (p) for each kind of place; a tier of model as the dearer machine; check slots as the
  supporting resource. A rule the kit could follow: the width for a kind of place is read from a measured curve of
  time against width on a small sample of that kind, and ends where the time stops falling; a dearer tier is used for
  a kind of place only where it cuts the work by more than its weight ratio.
- Law carried: cost(p) = rate(p) x T(p). More of the same worker never lowers tokens per job, since its speed-up is at
  most p; only a resource of another kind does, and it pays if and only if its fold is above its price ratio. [mine,
  from the table's own figures] on the first cloud the 8-accelerator machine stands at about 23 to 1 against the
  processor machine (a fold of 52.42 with 56.21 % saved, and a fold of 3.15 with 628.55 % lost, both give 23): a
  program above 23-fold saves and one below loses. What becomes what: the accelerator machine, a stronger or faster
  tier; the price ratio, the tiers' weight ratio on the meter (Q3); the fold, the factor by which the tier cuts tokens
  or time per landed place (Q7, Q8). Host processors per accelerator become check slots per writing worker, with a
  plateau (there at 6 per accelerator, 48 over 8 [mine]).
- Condition carried: met: kinds of place differ, as the six programs do. Not known: every one of the kit's curves.
  The field's own curves rest on single runs and, for the somatic programs, on synthetic data.
- Size carried: field [mine, from the table]: from 2 to 8 accelerators, four times the width, the well-fitted
  programs gain 3.2 to 3.7 (79 to 92 % of linear); one gains 2.5; one is fastest at 4 and one is slower at 4 and at 8
  than at 2. Kit: none computable.
- Group: 1 (its limits); also 6 (point 1 b).
- Competes with, depends on: S5a's C10 (this is its table whole) and C9 (try on a reduced job before widening); S5b-1;
  S5b-22; the record's group 7, point 4 (check slots sized for 1/(1 - f)); S2-5; S7-15.
- Opened: `P\parabricks-pmc10230726\text.txt` lines 570, 579, 582 and 590.

### S5b-32. A backward search that stops at a fixed set of things that count as done: a first answer early, the full search later; its score is not a measure of quality
- From: `ACC-P13` P13-32 (X-063 lines 15 to 19, 94 to 111, 58 to 65), P13-34 (lines 63 to 68, 120 to 136, 166 to 172,
  197 to 208), P13-37 (lines 138 to 149), P13-38 (lines 161 to 170, 275 to 277), P13-39 (lines 197 to 237, 287 to
  288).
- In the field: "a Monte Carlo tree search that recursively breaks down a molecule to purchasable precursors ...
  guided by an artificial neural network policy that suggests possible precursors by utilizing a library of known
  reaction templates". A node is "a set of molecules that can or cannot be broken down further"; a leaf is chosen
  "using upper confidence bound statistics" and expanded from the ranked proposals, "until a terminal state has been
  reached, i.e., a precursor that is purchasable has been found, or the tree has reached a maximum depth"; then the
  score goes back up to the root. It ends "after a fixed number of iterations or a time-limit". Unlike its forerunner
  (S5a's B1) it has no fast filter and one proposer for both phases. The stop set is an abstraction: "a list of
  purchasable compounds, but could also be an abstract collection based on some rules"; it is held in memory, in a
  database, or as a rule. What bounds the result: "route finding capability depends on the stock"; "The other factor
  ... is the template library"; and how hard the target is [account]. One search is serial: "We have not attempted to
  parallelize the code, as the serial execution time is sufficient for our purposes ... For the prediction of multiple
  compounds at the same time, the code can of course be embarrassingly parallelized"; the dear calls are the network
  and the resolving of a template [opened]. The score "reflects the fraction of solved precursors and the number of
  reactions"; it "was designed to support the tree search and is rather indiscriminate with regard to the quality of
  the route" [account]. Sizes: "a solution in less than 10 s and ... a complete search in less than 1 min"; over 100
  targets a first solution after 7.1 s on average and the whole search after 38.7 s [opened; the table's second column
  is shifted in the plain copy]; a stop set of 17,422,831 items; 55 of 100 solved; one more supplier's items gave
  "routes for an additional 10 compounds"; a solved route scores "close to 1.0", an unsolved one "typically less than
  0.8" [account].
- In the kit: planning a job backwards, from the request down to pieces that count as done: places one request can be
  trusted to write, or that a program can make. A rule the kit could follow: the search for a plan gives its first
  whole plan as soon as it has one and goes on only while budget is left; "counts as done" is a set fixed before the
  search and asked through one question; one job's planning runs serially and the planning of many jobs or areas side
  by side; the search's own score orders nodes and is not used as a check of the plan.
- Law carried: the stop set is the terminal test; the budget is in iterations or time; the choice of leaf is by an
  upper confidence rule (no formula is in the text). The first answer comes at 7.1 of 38.7 s, 18 % of the search
  [mine]. A larger stop set raises the share solved (10 more of 100); in the kit the stop set grows with what one
  request can be trusted to write (Q8 by kind of place) and with what programs can make.
- Condition carried: met only after Q8 is measured: before that, which kinds of place count as done is a guess.
  Broken: the field's steps come from a library of known steps; the ways of cutting a coding job are not such a list
  (S1-24's rule table is the nearest thing). The field's limit on its score carries whole.
- Size carried: field: as above. Kit: none computable.
- Group: 4 (a search made small by a proposer that ranks); also 6 (what counts as done is fixed before the search).
- Competes with, depends on: S5a's B1 to B3 (the search with a filter and a look ahead, which this tool leaves out);
  S1-7 (parallelism at the outermost independent level); S1-42; S2-41 (a plan made by levels); the record's
  competition 11 (who draws the borders); S5b-25; S5b-33 (the two tools' overlap).
- Opened: `P\plan-aizynthfinder\text.txt` lines 138 to 149 and 251 to 281.

### S5b-33. How these systems measured their own gain, and what each measurement cannot show
- From: `ACC-P12` P12-13 (X-068 lines 375 to 377, 513 to 515, 634 to 644, 461 to 466); `ACC-P13` P13-12 (X-071 lines
  51 to 53, 471 to 475, 558 to 584), P13-27 (X-080 lines 126, 587 to 588, 604 to 611), P13-28 (lines 606, 615), P13-31
  (lines 119 to 123), P13-40 (X-063 lines 182 to 263, 283 to 285, 251 to 281).
- In the field: (a) Items the system cannot have seen: test questions that "have not been previously released"; "We
  used splits that were impossible to have been scraped in training data. One reason we took this precaution is that
  websites have re-hosted the LitQA2 benchmark without the canary string"; the laboratory's targets were "not present
  in the training data for the algorithms it uses", though earlier reports of nearby compositions existed and "were
  not included". (b) The baseline: a workflow "exactly matching the workflows used by" the fast version, each tool at
  its own thread setting: some on all processors, two "with single threading", one of them because "of version
  conflicts"; the folds of those two are against one thread. The thesis of part 1 adds up the fastest old tool for
  each stage (S5b-1). (c) Runs: "After initial algorithmic exploration we recorded the time of our final workflow run.
  We observed very minor variation"; on site "at least three iterations of each run ... and present the time of the
  final run". (d) Agreement of the fast program with the original is taken from earlier studies ("~ 99.5%"); the
  study itself measures time and cost. (e) Two tools side by side on 100 items: "not necessarily a representative
  part"; "an illustration of the capacity of the software rather than a go-to benchmarking set"; one tool ran on a
  local machine and the other on a public server; the quality of a route "is in our opinion ... an ill-defined
  metric"; "The only fair way to find out is to synthesize the compounds" [account]. Its counts: 55 and 62 solved; 47
  by both, 8 and 15 by one alone, 30 by neither [account]; 38.7 s against 151.0 s for a search and 7.1 s against
  14.3 s to a first solution [opened]. (f) Limits the authors name: "The comparisons are not exactly matched between
  humans and other previous reported results"; on one benchmark the agents with tools did not better the plain model.
  (g) An emulator of the experiment for comparing strategies over 200 runs (S5b-30); an outside review that does not
  feed decisions (S5b-21).
- In the kit: the comparison of the kit's versions with one another and with the plain tool (his words of 10 December
  ask for v1, v2, v3 and the final design side by side; this repository judges by seven measures). A rule the kit
  could follow: the jobs of a comparison are ones no part of the kit was tuned on; the baseline is the plain tool at
  its own best setting on the same jobs; each figure says how many runs it rests on; rightness is measured by the same
  checks on both sides.
- Law carried: fold = the baseline's time over the new time; value = cost over fold (S5b-31). Two unlike tools on the
  same items: together 70 of 100 against 55 and 62 alone; were their successes independent, 34 would be solved by
  both, and 47 were [mine]. Success goes with how hard the item is, so a comparison on few items measures the items
  for a large part.
- Condition carried: met: this repository can hold repositories out (CLAUDE.md rule 9 asks it for a model). Broken:
  run-to-run variation is not "very minor" for work done by a model, so one run carries less than in the field. Not
  known: the spread of the kit's own runs on one job.
- Size carried: field: 100 items; one to three runs per configuration; 200 emulated runs; agreement of about 99.5 %,
  quoted from elsewhere. Kit: none.
- Group: new: measuring the result.
- Competes with, depends on: S7-15 and S7-17 (S7's group of the same name); S1-20 (the impact sets and their
  measures); S2-15 (tests made from checked runs); S2-26.
- Opened: `P\plan-aizynthfinder\text.txt` lines 251 to 281.

### S5b-34. Many agents on one code base for weeks: the forms that failed, the form kept, and what joined the pieces
- From: the leads `ACC-P12` P12-48 and P12-49, from their sources opened here: `B\cursor-scaling\scaling-agents.txt`
  (144 lines; lines 56 to 122), `B\cursor-selfdriving\self-driving-codebases.txt` (266 lines; lines 60 to 166),
  `B\cursor-swarm-econ\agent-swarm-model-economics.txt` (240 lines; lines 50 to 214). Opened by search at those lines;
  the texts were not read whole. They are a vendor's account of its own system, with no repeated runs.
- In the field: [opened] equal agents with a shared file and locks: "Agents would hold locks for too long, or forget
  to release them entirely. Even when locking worked correctly, it became a bottleneck. Twenty agents would slow down
  to the effective throughput of two or three" (the second text: "the throughput of 1-3"); agents "could fail while
  holding locks". Optimistic control, where "writes would fail if the state had changed since they last read it",
  "was simpler and more robust, but there were still deeper problems": "With no hierarchy, agents became risk-averse.
  They avoided difficult tasks and made small, safe changes instead." A planner, an executor and workers in a fixed
  line were "bottlenecked by the slowest worker. It was too rigid." The form kept: planners that "continuously explore
  the codebase and create tasks" and "can spawn sub-planners"; workers that "don't coordinate with other workers",
  work "on their own copy of the repo" and write "a single handoff" to the planner that asked, which "continues to
  receive updates". An integrator role "created more bottlenecks than it solved". "When we required 100% correctness
  before every single commit, it caused major serialization ... Many agents would pile on and trample each other
  trying to fix the same issue"; with slack, "The error rate remains small and constant, perhaps rarely completely
  clean but steady". The later text: "a planner never implements, so its context never fills with low-level detail,
  and a worker never plans"; "The problem is two pictures of reality, and merge tooling can't fix a disagreement.
  Instead, we have agents record decisions in shared design docs. Code that depends on a decision carries a
  compile-checked reference back to its doc"; "a neutral third-party agent intervenes on merge conflicts"; reviewers
  given "the worker's full transcript, or only its output, or nothing but the codebase", and on other models; a guide
  folder "whose index.md is automatically injected into every agent at start", its "only constraint is a line budget".
  Sizes: "Hundreds of workers run concurrently, pushing to the same branch with minimal conflicts"; "~1,000 commits
  per hour across 10M tool calls over a period of one week"; the older swarm "accumulated more than 70,000 conflicts
  before we paused it, accelerating rather than stabilizing, while the new run logged fewer than a thousand over its
  full four hours"; 54 packages against nine. Not solved: planners are not yet woken when their tasks end; "Agents
  occasionally run for far too long. We still need periodic fresh starts".
- In the kit: the record's group 10, which rests on four preprints; this is a source of another kind: practice at
  hundreds of writers, not measured in the papers' sense. A rule the kit could follow: a worker has one task, its own
  copy and no talk with other workers, and gives one report to what asked; a decision several pieces lean on is a
  recorded text that the pieces point at through a reference a program checks; nothing that every piece passes one at
  a time stands in the line (no lock file, no integrator, no gate of full correctness before each landing).
- Law carried: no formula. As cases: a lock shared by 20 gave the throughput of 1 to 3, 5 to 15 % [mine]; a gate of
  full correctness made the work serial; decisions recorded with checked references went with conflicts under 1,000
  in four hours where the older system had passed 70,000: two systems on one task, not a controlled pair.
- Condition carried: against the kit's side in two places. The field accepts "a steady low error rate" inside the run
  and a clean-up at the end; the record's group 3 computes a needed accuracy per place from the job's size. And its
  agents own a whole new code base, where the kit works in a user's repository. Met: workers that propose on a copy;
  one hand-back. Not known: whether the checked reference needs a compiled, typed language (the source's case is one).
- Size carried: as above. Kit: none computable.
- Group: 10.
- Competes with, depends on: the record's group 10, point 1 (every remedy measured to work acts before the write): a
  recorded decision with checked references is of that kind. The record's group 1, point 3; its group 3, point 1,
  against slack (list d). S1-43, S1-45, S2-39, S7-25 (versions in place of locks); S5b-11; S5b-37. S3a carries the
  papers of this field.
- Opened: the three files at the lines named, by search.

### S5b-35. Sixteen sessions with no coordinator: a file as the lock, a sampled test run that differs by worker, a known-good reference that gives each worker a different failure
- From: the lead `ACC-P12` P12-50, from its source opened here: `B\anth-c-compiler\building-c-compiler.txt` (143
  lines; lines 40, 76 to 83, 99 to 104, 115), by search. One engineer's account of one project.
- In the field: [opened] "Claude takes a "lock" on a task by writing a text file to current_tasks/ ... If two agents
  try to claim the same task, git's synchronization forces the second agent to pick a different one"; each "works on
  the task, then pulls from upstream, merges changes from other agents, pushes its changes, and removes the lock.
  Merge conflicts are frequent"; there is no coordinating agent, each "picks up the "next most obvious" problem".
  Tests: the model "can't tell time and, left alone, will happily spend hours running tests instead of making
  progress"; a default option "runs a 1% or 10% random sample. This subsample is deterministic per-agent but random
  across VMs, so Claude still covers all files". The limit: "Unlike a test suite with hundreds of independent tests,
  compiling the Linux kernel is one giant task. Every agent would hit the same bug, fix that bug, and then overwrite
  each other's changes. Having 16 agents running didn't help because each was stuck solving the same task." The cure:
  an existing compiler "as an online known-good compiler oracle": most files are compiled by it and the rest by the
  new compiler; "If the kernel worked, then the problem wasn't in Claude's subset of the files. If it broke, then it
  could further refine by re-compiling some of these files with GCC"; this let each agent work on a failure of its
  own. Sizes: 16 agents; "nearly 2,000 Claude Code sessions across two weeks"; "2 billion input tokens and ... 140
  million output tokens, a total cost just under $20,000"; a result of 100,000 lines.
- In the kit: the record's group 1 (independence is made, not found) and group 10. A rule the kit could follow: work
  is as wide as the number of checks that fail independently; where one check covers the whole, a reference known to
  be good is used to cut the whole into parts that fail separately; each worker runs a fixed sample of the checks
  that is its own, and the samples together cover all.
- Law carried: the oracle is a search by substitution: put the known-good version in for a subset; a pass clears that
  subset; halving finds one fault among n parts in about log2 n builds [mine]. The sample: each worker runs a share f
  of the checks; with w workers a given check is run by at least one with chance 1 - (1 - f)^w [mine].
- Condition carried: met where a known-good reference exists: the base text before the job is one, and a job's
  changes can be put back place by place, which is the swap of kept variants of the record's group 4, point 6. Broken
  where the new behaviour has no reference. A lock by file served 16 here and failed at 20 equal agents in S5b-34;
  the grain differs (a task held for a whole session against a shared file touched often), and neither text measures
  that difference.
- Size carried: field [mine, from the totals]: 14 input tokens to one output token; about 1 M input and 70 K output
  tokens a session; about 20,000 input and 1,400 output tokens per line kept. For the sample: 16 workers at 10 %
  cover a given check with chance 0.81, at 1 % with 0.15. These are the only token totals for a coding job in this
  group's accounts, and they are another system's on a new code base.
- Group: 10; also 1.
- Competes with, depends on: S1-46 (a failing test rerun against each change to name the culprit); S1-19 (slices
  narrow the search for a fault); the record's competition 6; S5b-8; S5b-34.
- Opened: the file at the lines named, by search.

### S5b-36. A lead that starts helpers in batches and waits for each batch; the tokens spent as the main factor of the result
- From: the leads `ACC-P12` P12-51 and P12-53, from their sources opened here:
  `B\anth-research-system\multi-agent-research-system.txt` (113 lines; lines 37 to 90) and
  `B\codex-subagents\subagents.txt` (1,940 lines; lines 1425, 1479, 1502, 1522 to 1528), by search. Vendors' accounts.
- In the field: [opened] a research feature on read-only search tasks: "Subagents facilitate compression by operating
  in parallel with their own context windows, exploring different aspects of the question simultaneously before
  condensing the most important tokens for the lead research agent". "Multi-agent systems work mainly because they
  help spend enough tokens to solve the problem ... three factors explained 95% of the performance variance in the
  BrowseComp evaluation ... token usage by itself explains 80% of the variance". "agents typically use about 4× more
  tokens than chat interactions, and multi-agent systems use about 15× more tokens than chats". A lead on a stronger
  model with helpers on a weaker one "outperformed single-agent Claude Opus 4 by 90.2% on our internal research eval".
  The effort is set by rules in the prompt: "Simple fact-finding requires just 1 agent with 3-10 tool calls, direct
  comparisons might need 2-4 subagents with 10-15 calls each, and complex research might use more than 10 subagents".
  "the lead agent spins up 3-5 subagents in parallel rather than serially; (2) the subagents use 3+ tools in parallel.
  These changes cut research time by up to 90%". The limit: "our lead agents execute subagents synchronously, waiting
  for each set of subagents to complete before proceeding ... the lead agent can't steer subagents, subagents can't
  coordinate, and the entire system can be blocked while waiting for a single" helper. A second vendor's pages on
  helpers: such workflows "consume more tokens than comparable single-agent runs"; parallel writes bring "conflicts
  and increase coordination overhead"; a helper "inherits the parent agent's model and reasoning effort".
- In the kit: the record's R1 to R3 (width is a rate of tokens). A rule the kit could follow: the number of helpers
  for a job is set by a stated rule from the job's size, not left to the lead; what a helper gives back to the lead is
  condensed.
- Law carried: in tokens a system of helpers at about 15 against one agent's 4 is about 3.75 times the tokens for one
  question [mine]; by R2 that is 3.75 times fewer jobs a window, unless the result could not be had otherwise. A batch
  of k helpers ends with its slowest (S5b-16).
- Condition carried: the field's tasks are read-only and broad ("pursuing multiple independent directions"); for
  writing the second vendor names conflicts. The 80 % is variance explained on one search benchmark: it says tokens go
  with success there, not that more tokens on a coding place raise its pass share. Not known: the same break-down for
  coding jobs.
- Size carried: field: 4 and 15 times; 80 % and 95 %; 90.2 %; up to 90 % of the time; 3 to 5 helpers. Kit: by R3 the
  window carries about four one-request workers sustained (the record, lines 316 to 319); a price of 3.75 times the
  tokens for width runs the other way from the record's one-request worker, whose aim is fewer tokens a job.
- Group: 1 (width for independent reading); also 6 (what a job costs in tokens).
- Competes with, depends on: the record's R1 to R3 and its group 6, point 2 (a target per job); S5b-3 (a hand-over
  through a window); S5b-16 (the barrier); S2-8; S2-9 (a model step as an ordinary task of the graph).
- Opened: the two files at the lines named, by search.

### S5b-37. Actions carry decisions nobody stated; two workers given the same task text still decide differently
- From: the lead `ACC-P12` P12-52, from its source opened here: `B\cognition-dont-build\dont-build-multi-agents.txt`
  (121 lines; lines 32 to 37 and 62 to 67), by search. A vendor's essay with no measurement.
- In the field: [opened] "Principle 1: Share context, and share full agent traces, not just individual messages";
  "The actions subagent 1 took and the actions subagent 2 took were based on conflicting assumptions not prescribed
  upfront"; among its principles, "Actions carry implicit decisions". (The lead adds that copying the original task to
  each helper does not mend it, and that the alternative offered is one agent in a line with a second model
  compressing its history; those lines were not opened.) Law: none. Sizes: none.
- In the kit: the record's group 8, point 1: the slow things that hold across many places ("a naming, a convention, an
  approach once taken"), v2's failure mode A2. A rule the kit could follow: a decision that more than one place leans
  on is taken once, before those places are written, and stands as text in their shared prefix.
- Law carried: none. The essay's own remedy, every worker seeing every other's whole trace, is the reverse of the
  record's one-request worker; in the kit's quantities k workers each reading k traces is k squared reads (R1) [mine].
- Condition carried: the essay's case is parts of one whole written at the same time; it does not speak of places
  whose reaches do not meet (group 1). Not known: how many of a job's decisions are of the shared kind.
- Size carried: none.
- Group: 8 (what the record has to hold at the borders); also 10.
- Competes with, depends on: the record's group 10, point 2 (talk between running workers does not carry): whole
  traces are more than talk and are not what those papers measured. S5b-34's recorded decisions with checked
  references, a third way beside traces and messages. S5b-4; the margins as fixed text of the record's group 1.
- Opened: the file at lines 32 to 37 and 62 to 67, by search.

### S5b-38. The platform's own fan-out: results kept outside the window, a held start so that helpers read one cached prefix, a restart that keeps what was changed; a shared task list claimed by file lock
- From: the leads `ACC-P12` P12-45, P12-47 and P12-94, from their sources opened here: `B\cc-docs\workflows.md` (515
  lines; lines 25, 340, 354, 365 to 368, 427 to 433), `B\cc-docs\agent-teams.md` (525 lines; lines 60, 208 to 217),
  `B\cc-docs\prompt-caching.md` (384 lines; lines 17, 29, 101, 114), by search. No account of this round reads these
  three pages (searched by file name); S4b carries `sub-agents.md` and `costs.md`. The vendor's documentation: read,
  not exercised.
- In the field: [opened] workflows: "The workflow runtime executes the script in an isolated environment, separate
  from your conversation. Intermediate results stay in script variables instead of landing in Claude's context."
  "When a fan-out starts several matching agents at once, Claude Code holds all but the first until the first agent's
  response begins, then releases the held agents together so their first requests read the shared prefix instead of
  each processing it uncached. Claude Code caps the hold at [a setting] milliseconds, `5000` by default." Limits: "Up
  to 16 concurrent agents by default, fewer when Claude Code has fewer CPUs available ... set ... to a value from 1 to
  256"; "Up to 4,096 items in a single `parallel()` or `pipeline()` call"; "1,000 agents total per run". A stalled
  agent "starts over from the same prompt"; "The new attempt starts without the stalled attempt's transcript. Files
  the stalled attempt already changed stay changed, and the tokens it spent stay in the run's total"; a message reads
  "agent stalled on all 6 attempts". Agent teams: "Tasks have three states: pending, in progress, and completed. A
  task can also depend on other tasks and shows as blocked"; "after finishing a task, a teammate picks up the next
  unassigned, unblocked task on its own"; "Task claiming uses file locking to prevent race conditions"; teammates are
  not started in non-interactive sessions. The cache: "The API caches by matching the start of each request, called
  the prefix ... The match is exact, so a change anywhere in the prefix recomputes everything after it. There is no
  per-file or per-segment caching"; "A change to the system prompt invalidates everything"; tool definitions "sit in
  the system prompt layer"; on one model, before one version, a change of effort also invalidated the cache. Not among
  the lines opened, and so left as the lead has them: replay "by prompt text and start order"; "5-6 tasks per
  teammate"; "about 7 times the tokens"; what makes two helpers "matching".
- In the kit: Q1, Q4 and Q5 of the record's table. A rule the kit could follow: the helpers of one fan-out are made
  to match so that the platform's hold applies, and a script outside the conversation keeps the intermediate results.
- Law carried: the hold is the platform's own statement that a request reads a prefix another request wrote once the
  first's response has begun. That is the record's Q5 ("assumed yes"; "the switch hangs on it"), here stated by the
  documentation for workflow agents and still not exercised. The hold's price: up to 5 s on the start of all but the
  first. Width: 16 by default, 1 to 256 by a setting (the record's Q1 has these). A stalled restart pays its tokens
  twice and leaves its file changes in place: where helpers write files themselves, a restart is not a clean second
  try.
- Condition carried: the exact match (line 17) is the record's group 6 condition. Not known: whether the hold applies
  to helpers started otherwise than by a workflow script; how the tokens of a held start weigh (Q3); what "matching"
  requires.
- Size carried: 5,000 ms; 16 (1 to 256); 4,096 items a call; 1,000 agents a run; 6 attempts.
- Group: 6 (point 1 a: text already paid for); also 2 (starts prepared).
- Competes with, depends on: the record's section 6, item 2 (v2's test step 1), which this sharpens: the mechanism is
  documented for one way of starting helpers. S5b-5; S5b-23; S5b-34 and S5b-35 (a file as the lock: it failed at 20
  equal agents and served at 16 with whole tasks); S4a's and S4b's blocks on the platform.
- Opened: the three files at the lines named, by search.
