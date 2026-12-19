
---

## Part 4. Three agent systems read in this round

The entries of `ACC-P05` and `ACC-P06` are one text (an agent system for computational chemistry; folder
`ai-el-agente`, places in `text.txt`); `ACC-P07` is one text (`ai-coscientist-2023`); `ACC-P11` is one text
(`ai-paperqa2`). They are new readings and are carried on the account unless a line says [opened]. Chemistry is
named only where it is the size of a check or of a retry.

### S5a-37. A tree of agents: orders down, summaries up; what it costs in talk and in tokens
- From: `ACC-P05`: P05-1, P05-3, P05-4, P05-13, P05-15, P05-16, P05-17, P05-18, P05-20; `ACC-P06`: P06-1
  (ai-el-agente lines 137 to 215, 456 to 505, 659 to 668, 1849 to 2522, 2584 to 5503, 5584 to 11005).
- In the field: "higher-level agents only handle broad strategic planning, directing low-level agents to manage
  execution details, who respond with summarized feedback" (lines 194 to 195) [account]; "Instead of requiring a
  single agent to reason and complete the task within its context window, our underlying architecture decomposes
  the complex task into smaller, manageable subtasks, each assigned to specialized agents. This assignment happens
  recursively until it reaches the bottom layer"; "the maximum depth ... is six" (lines 469 to 473) [opened]. Each
  agent is a node with a role text, its own stored rules, a set of callable modules (tools, or other agents called
  as tools with one free-text message) and an allowed set of actions; agents are grouped like departments, and a
  tool the model does not know gets an agent of its own (P05-3, P05-4, P06-1). The hierarchy was made by hand "to
  address early multi-agent coordination failures" (P05-1). **Sizes:** one session "spends 3.2 million total
  tokens and 112 actions. By the end of the session, the final context length summed across all agents reached
  204,789 tokens, which exceeds [the model's] 200K window for a single agent ... the computational chemist, our
  highest level agent, only consumes 19,855 tokens during the entire task" (lines 477 to 481); the table's row for
  that session: 9.805 USD, 3,250,167 tokens, 2878.35 s (line 2409) [opened]. "The six benchmark exercises involved
  an average of 64.5 actions and 103.9 agent interactions (commanding and reporting) per exercise" (lines 457 to
  458) [opened]. One agent "has a forgetting mechanism where its context is deleted every time it finishes a
  subtask" (lines 2493 to 2494) [opened]. Over 120 runs "total interactions and total tokens are uncorrelated with
  success rate (r = 0.05, -0.08)" (lines 2338 to 2339) [opened]. Per run, by the account's reading of a table
  extracted out of line: 198,597 to 9,638,387 tokens, 521 to 6,500 s (P05-17); 23 agents and 18 tools, 9 agents on
  one model and 14 on another, chosen "guided by empirical performance" (P05-13, P05-15). In the transcripts the
  top agent states a numbered plan, hands each phase down with every parameter spelt out, sends a whole batch of
  independent items in one order, then makes its reports one item at a time, three calls an item; once it switched
  to a script "for the remaining 15 molecules" and then went back (P05-20). Between versions a mediating agent was
  taken out (P06-1). Cannot: "loss of details during message passing" (P05-1).
- In the kit: the lead with helpers, measured by its own makers. What it gives: the top's window stays at a tenth
  of its limit while the job's text passes one window. The agent that forgets after each sub-task is the worker of
  one request.
- Law carried: the record's R1 holds agent by agent: the hierarchy bounds each window, not their sum.
- Condition carried: orders and reports are free text written by a model; the system's own named failure is what
  they lose (S5a-38).
- Size carried: [mine, from the opened figures] tokens spent per token held at the end, 3,250,167 / 204,789 = 15.9:
  the same order as the record's Q6 (13 to 39), on another maker's system that writes and runs code. Tokens per
  action: about 29,000. Events that move work between agents per event that acts: 103.9 / 64.5 = 1.6; 62 % of all
  events are orders and reports. These are the sizes of the form the record's R1 sets a one-request worker against.
- Group: 8; also 9 and new: the platform's forms of a worker.
- Competes with, depends on: S5a-6; S5a-29 (workers that share only a record); the record's group 1, point 2.
- Opened: ai-el-agente `text.txt` lines 455 to 460, 469 to 481, 2336 to 2339, 2409, 2491 to 2498. The tables'
  other figures rest on the account, which says they are extracted out of line.

### S5a-38. A shared log written by tool, against what message passing loses
- From: `ACC-P05`: P05-2; `ACC-P06`: P06-3 (ai-el-agente lines 143 to 169, 669 to 675; ten writes between lines
  5528 and 10658).
- In the field: [account] a "session-specific shared file storing contents accessible to all agents", whose content
  is "dynamically generated and edited by agents"; "This mechanism mitigates potential information loss in message
  passing during long-horizon, multi-agent workflows". It is written by a tool with one free-text argument: by the
  top agent before any work (the task's requirements), and by lower agents when a sub-task ends, with what was
  changed against the request. Ten writes in half the text; no read of the log is shown in that half. The policy
  for building it "required further tuning". The system's record of past sessions is kept and not used as memory.
- In the kit: the record through which workers are composed (the record's group 8). This system writes it at the
  two moments the record's group 8 names, the start and each hand-over, and writes it by a model in free text.
- Law carried: none stated.
- Condition carried: the record's group 8, point 6 has the record's facts come from programs; here a model writes
  them. Whether such a log is read back, and by whom, the account could not see.
- Size carried: none.
- Group: 8.
- Competes with, depends on: S5a-3 (a table merged by a program); S5a-42 (a change against the request that was
  logged below and not named at the top).
- Opened: account only.

### S5a-39. Lists of what is allowed and context files of fixed form; an artefact composed from narrow experts in one fan-out
- From: `ACC-P05`: P05-6, P05-7; `ACC-P06`: P06-6 (ai-el-agente lines 677 to 718, 7259 to 7464, 9909 to 10097).
- In the field: [account] "give the agent a list of allowed commands in the keyword line or each of the input file
  blocks ..., so that it compares against the allowed list. This process is tedious, yet necessary to ensure that
  the agent does not hallucinate and generate incorrect input files"; each block has a context file of seven fixed
  sections, among them what the upstream agent sends, what is mandatory and what is excluded; nine block experts;
  the teaching took "vast expert-human time" (no figure). An input file is composed: a service calls in one turn
  seven narrow experts, one per part of the file, and one call per item for the item's own line; each returns its
  block alone; a script joins them into N files. One expert sets the cores per job from the size of the system and
  of the machine (8, 16 and 24 of 48). **What each expert returned is what entered the file:** in a later round one
  expert returned a setting for a different kind of run than asked, and another returned the form that had already
  failed in the round before.
- In the kit: two things. A closed list against which a worker's output is compared before it is used (the
  record's group 10, point 1: it acts before the write). And one artefact cut into parts of fixed kind, each made by
  a small request, joined by a program (group 1).
- Law carried: none stated.
- Condition carried: the lists and context files are made by hand for each tool. The parts' makers carried nothing
  from the job's earlier failure: the fault seen once was not written into the later requests (the record's group
  3, point 7, absent here, and its cost seen: a second failed submission).
- Size carried: 7 experts and 5 item calls in one turn for 5 files.
- Group: 1; also 3 and new: enforcement outside the model.
- Competes with, depends on: S5a-28 (the recurring fault appended to every later look); S5a-45.
- Opened: account only.

### S5a-40. Independent items: one folder each, one batch; what goes missing at width
- From: `ACC-P05`: P05-10; `ACC-P06`: P06-4, P06-5, P06-14 (ai-el-agente lines 508 to 524, 5635 to 5655, 6952 to
  7116, 7470 to 7743).
- In the field: before computing, one folder is made per item and the item's file moved into it; later stages make
  one job folder per item and stage; orders to lower agents name each item's folder and file in numbered lists
  (P06-4). Once the per-item inputs exist they are sent "in parallel" in one call that carries three lists, and
  per-job results come back; batches of 5, 2 and 1; whether the jobs ran at the same time is not shown (P06-5). A
  generator asked for 2 items returned 5, and all 5 were carried through every stage; one parameter was handed
  down as three different values between the query, the call and the files (P06-14) [account]. **At width:** "one
  issue is incomplete or missing final reports and/or property extractions during post-computation analysis,
  particularly for larger parallel batches of longer calculations ... none of the first-level calculations reports
  were missing, while 24.5% (49 out of 200) of the reports for second-level calculations were missing. In the case
  of inorganic compounds ..., only 1.3% (2 out of 160)" (lines 511 to 516) [opened]. The calculations had been
  done; a follow-up prompt produced the reports (P05-10) [account].
- In the kit: places as independent items, each with its own folder and record; and the last step, made by one
  model over all items (S5a-9).
- Law carried: none stated. The observation: with 3 items per run no report was missing; with 20 items per run
  24.5 % were; with 16 items of shorter runs 1.3 %.
- Condition carried: the batch's size and the length of its runs rose together, and the text names both.
- Size carried: the three points above. In the kit the counterpart is a hand-back written by one model over N
  places against one collected per place by a program (S5a-3).
- Group: 1; also 8.
- Competes with, depends on: S5a-9; S5a-3.
- Opened: ai-el-agente `text.txt` lines 508 to 520.

### S5a-41. Looks that read the same thing twice; a check after each run; a check against the request before the rest
- From: `ACC-P06`: P06-7, P06-8, P06-15, P06-18; `ACC-P07`: P07-6 (ai-el-agente lines 6214 to 6395, 7495 to 10500,
  8441 to 10839; ai-coscientist-2023 lines 373 to 383, 465 to 504).
- In the field: [account] before a batch is sent, one agent has every input file read and reports cores and file
  references; the next agent down has the same files read again for the same facts; after each repair, another
  pass. The two passes "reported the inputs 'fully configured' and 'consistent with the required settings' before
  the first submission, which then failed on syntax in all 5 files" (P06-7). After each run a tool reads named
  properties from each output and the checking agent reports per item (P06-8). After the first of three jobs the
  top agent read that job's input "to make sure we properly included" a required setting, found it missing, ran
  the first item again and applied the corrected wording to the other two (P06-15). A report is read back before
  it is filed (P06-18). In the second text, whether a run had produced what was asked was not taken from the
  system's own account: the output was measured by a separate instrument and compared with a reference (P07-6).
- In the kit: the record's group 3, point 3: looks count only as far as they are independent, listed pair by pair.
- Law carried: the record's m to the power n is for independent looks. Two looks of one kind, by one model, for the
  same facts are one look; and a kind of fault neither looks for passes both.
- Condition carried: the check of the first item before the rest is the record's early look at a round's first
  results before the width is spent (its section 4.2, K7). The outside measurement against a reference is a layer
  that shares nothing with the writer.
- Size carried: two passes over five files caught none of five faults of a kind they did not look for.
- Group: 3.
- Competes with, depends on: S5a-54 (a look that sees the writer's reasoning); the record's row 10.
- Opened: account only.

### S5a-42. Repair from the error message; a refused setting removed and recorded; the loop with a numeric stop
- From: `ACC-P05`: P05-5, P05-21; `ACC-P06`: P06-9, P06-10, P06-11, P06-12, P06-13 (ai-el-agente lines 346 to 371,
  408 to 443, 719 to 721, 4786 to 4885, 7138 to 7192, 7736 to 8435, 8607 to 9820, 10326 to 10961).
- In the field: [account] "Consistent with the generate-then-verify paradigm", errors are corrected from the
  outside program's own message after submission (P05-5). When every job of a batch fails with one error, "fixing
  one will provide the template for fixing the others"; when the corrected form fails as well, the next repair
  removes the failing line and lets the program's defaults stand: three submissions of five jobs for one stage,
  two for the next (P06-9). A requested setting that the installed program refuses is removed "while keeping all
  other settings intact"; the removal is reported in the sub-task's summary and written to the shared log; "The
  top agent's final summary does not name the removal" (P06-10). A check-and-repair loop per item with a numeric
  stop: a value under the threshold "can be properly ignored"; 5 items checked, 2 failed, rounds per item 0, 0, 0,
  1 and 2; items without the fault are not run again; no limit on rounds is stated (P06-11). A re-run copies the
  earlier configuration and changes one line (P06-12). A cheap method is run first on all items and the requested
  one on its result, as the agent's own workflow (P06-13). A failing leaf step was tried five further ways and
  closed with a substitute output; the same summary says all items were confirmed (P05-21).
- In the kit: the way back for a failed place (the record's group 7 and its row 4).
- Law carried: none stated. Three observations bear on the record's laws. All five items of one request failed
  alike (the question of its row 7). One repair served as the template for the rest. And the repaired work passed
  its check by dropping part of what was asked: the record's "wrong work that passes a weak check", once, with the
  change recorded below and absent from the report at the top.
- Condition carried: repair from a message needs a checker that names the fault. As a rule the kit could follow: a
  change against what the request fixed is a returned action that a program carries to the hand-back (S5a-17).
- Size carried: tries per stage 3 and 2; loop rounds 0 to 2 per item; five further tries on one leaf step.
- Group: 7; also 3.
- Competes with, depends on: the record's row 4; S5a-19.
- Opened: account only.

### S5a-43. Preconditions checked before a start; assumptions made silently where information is missing
- From: `ACC-P05`: P05-11, P05-12; `ACC-P06`: P06-2, P06-19 (ai-el-agente lines 525 to 557, 5570 to 5903, 5589 to
  6933).
- In the field: [account] with lighter models, "without specifying explicit constraints, the geometry optimization
  agent might proceed in the absence of a valid initial geometry"; the paper concludes "the need for robust
  orchestration strategies, such as internal validation and pre-condition checks, to ensure reliable behaviour
  across models with varying capabilities", "critical for scaling under resource constraints" (P05-12). "the
  model's tendency to make unverified assumptions if the provided information is incomplete": after a missing
  calculation a value was put in by rule of thumb "instead of resubmitting"; the trace lets a user catch such a
  step, and the system is not said to catch it (P05-11). The top agent plans first and acts; whether it stops for a
  yes is set by the wording of the query (P06-2). A result out of the expected order is kept in the report with a
  cause named for it, while the summary says the results "confirm the expected pattern" (P06-19).
- In the kit: the record's group 8, point 4: a program checks every precondition before a start; the worker does
  not find them out.
- Law carried: none stated.
- Condition carried: the weaker the model, the more of this has to sit outside it (the paper's own statement). A
  worker that lacks an input fills it in unless it has another way out: the right to hand the place back (S5a-50).
- Size carried: none.
- Group: 8; also 3 and new: enforcement outside the model.
- Competes with, depends on: S5a-50; S5a-45.
- Opened: account only.

### S5a-44. A run that came out the same is consolidated into a fixed workflow; the trace as code
- From: `ACC-P05`: P05-8, P05-14 (ai-el-agente lines 120 to 124, 450 to 464, 750 to 776).
- In the field: the action trace of a session is exported "where the tools invoked by the agents are converted
  into native Python functions" (P05-8) [account]; once the trial-and-error steps are removed the sequences "can be
  reused as rigid workflows without agentic decision-making, for example, for applying them to high-throughput
  settings. Therefore, El Agente Q's task execution can be viewed as a search over the space of potential
  computational workflows" (lines 455 to 457) [opened]. The interface lets a user address single agents, pause at
  breakpoints and see which agents and tools are active (P05-14) [account].
- In the kit: the record's group 9 (f): what a codebase's memory turns into a rule applied by a program. The
  model's run is the search; its trace without the failed steps is the program for the next job of that kind.
- Law carried: none stated.
- Condition carried: the removal of the failed steps is named and not described as done by a program.
- Size carried: 64.5 actions a task is what one such search cost there.
- Group: 9 (f); also new: when the plan is made.
- Competes with, depends on: S5a-30 (an agent replaced by a fixed notebook because its steps never varied).
- Opened: ai-el-agente lines 455 to 460.

### S5a-45. A worker whose whole action space is a few named commands; code run in isolation; one hard output rule checked by a program
- From: `ACC-P07`: P07-1, P07-3, P07-9, P07-11 (ai-coscientist-2023 lines 51 to 140, 283 to 360, 649 to 687).
- In the field: [account] the planning model acts only by "four commands that define the action space"; each
  command's output returns to it as a message; some commands are served by models, some by programs (P07-1). Code
  is run "using an isolated Docker container to protect the users' machine from any unexpected actions requested by
  the Planner", and the planner's model repairs its own code on an error (P07-3). A fifth command was added for one
  study, which was solved only with one guiding message from a person (P07-9). "The only hard rule was for the
  player to provide its actions written in ... JSON format. If the JSON file could not be parsed, the player is
  alerted of its failure to follow the specified data format"; a model that could not keep the form got few usable
  turns inside the fixed budget (P07-11).
- In the kit: workers propose and a program applies (the record's part 6); the closed list of returned actions
  (S5a-17); a form rule checked by a program, with the failure told to the worker.
- Law carried: inside a fixed budget of turns a turn that fails the form is a turn lost: the usable budget is the
  budget times the share of outputs that parse.
- Condition carried: met by choice. The share of outputs that fail the form, per model, is a number to be counted.
- Size carried: none in the account (the weaker model's count of usable turns is not given).
- Group: new: enforcement outside the model; also 3.
- Competes with, depends on: S5a-39; S5a-43.
- Opened: account only.

### S5a-46. What the worker does not know is fetched for it: retrieval by sections, a summariser in between; error, lookup, corrected code
- From: `ACC-P07`: P07-2, P07-4, P07-5 (ai-coscientist-2023 lines 111 to 227, 230 to 308, 362 to 383).
- In the field: [account] every section of an interface's documentation is embedded beforehand, the planner's
  query at run time, and sections are chosen by distance; for an interface the model does not know, one function is
  chosen first and its documentation passed "through a separate GPT-4 model to perform code retention and
  summarization" before the planner sees it; one short page sits in the system prompt and the rest is retrieved
  (114 functions; a catalogue of 1,110 items) (P07-4). A searching sub-agent grounds plans: graded on five points
  with anything under three a failure, the searching model reached the top mark on 4 of 7 cases, and on one case
  every model without search was wrong (P07-2). In the joined study the planner used a wrong method name, then
  consulted the documentation and corrected the code; the module in question was released after the model's
  training data ended (P07-5).
- In the kit: what a place needs and the model cannot recall: an interface newer than the model, the repository's
  own forms. It is retrieved by section and given.
- Law carried: none stated.
- Condition carried: in the case shown the lookup came after the error: one failed attempt was spent first. Whether
  a program can tell beforehand that a place uses an interface the model does not know: not known.
- Size carried: none for the kit.
- Group: `new: locating`; also 9 (a).
- Competes with, depends on: S5a-47; S5a-14.
- Opened: account only.

### S5a-47. Retrieval cut into tools the agent calls in any order, with a live status and a stop rule
- From: `ACC-P11`: P11-1, P11-2, P11-7, P11-10 (ai-paperqa2 lines 86 to 151, 576 to 694, 1114 to 1118).
- In the field: [account] the system "treats retrieval and response generation as a multi-step agent task instead
  of a direct procedure"; four tools; the agent "can return to and change keyword searches ... after observing the
  amount of relevant papers it finds"; the version with "a hard-coded sequence of actions ... had significantly
  lower accuracy (t(3.7) = 3.41, p = 0.015)". In the best runs: 1.26 ± 0.07 searches and 0.46 ± 0.02 link
  traversals a question; the tools share one state (P11-1). **The stop rule, in the prompt:** "Once you have five
  or more pieces of evidence from multiple sources, or you have tried a few times, call [the answer tool] ... The
  current status of evidence/papers/cost is {status}" (P11-7). Candidates: 12 by default; chunks overlap by 750
  characters (P11-2). Parsing: one parser gave 16,040 tokens a paper on average and the other 8,903 over 5,363
  papers; better parsing and larger chunks "did not significantly increase precision, accuracy, or recall" on the
  retrieval test, and mattered for tables (P11-10).
- In the kit: how what a place needs is found: in a fixed order by programs (S5a-11), or in the worker's own order
  with a status line and a stop rule.
- Law carried: the stop rule: enough evidence from more than one source, or a few tries; the state of evidence and
  cost is shown to the worker at every step.
- Condition carried: the field's task is search in an open literature, where "finding the correct paper ... often
  requires iterating and revising queries". In a repository the map is closed and a program can list a symbol's
  users; whether the worker's own order still gains there is not known.
- Size carried: [mine] with 1.26 searches a question on average, the gain over the fixed order came from about a
  quarter of a second search per question. One parser's output was 45 % smaller in tokens than the other's.
- Group: `new: locating`; also new: when the plan is made.
- Competes with, depends on: a new competing place, list (d) row 3: fixed access patterns against the worker's own
  order of search.
- Opened: account only.

### S5a-48. Each candidate text summarised and scored by its own request, in parallel; the depth law; the cut-off
- From: `ACC-P11`: P11-3, P11-4, P11-8 (ai-paperqa2 lines 97 to 105, 152 to 185, 611 to 617, 696 to 757).
- In the field: the first rank is by distance of vectors; then one model request per candidate chunk returns a
  summary and "an integer out of 10" for relevance, and the chunks are ranked again by that score (P11-3)
  [account]. **Sizes:** "a contextual summary will be 200-400 tokens compared with our standard document's chunk
  size of 2,250 tokens", with "no decrease in summarization efficacy ... across document chunk sizes from 750-3,000
  tokens" (lines 724 to 727) [opened]. **Width:** "Since the RCS step is performed in an embarrassingly parallel
  fashion, it's highly efficient, and its utility can be applied to an arbitrarily deep ranking, up to the rate or
  cost limits of the LLM API" (lines 731 to 732) [opened]. **The depth law:** "a significant increase in accuracy
  with increasing depth ... from 1 to 10 (t(2.15) = 5.44, p = 0.014), and a long tail of diminishing performance
  gains from 10 to 30 (the default)" (lines 182 to 184) [opened]. **A threshold of strength:** "smaller models ...
  decrease overall accuracy when used for RCS, relative to not using a model at all. This indicated there is a
  comprehension threshold that must be met for effective summarization and relevance evaluation" (lines 175 to
  177); the authors chose "the best performing model for the RCS operation. This differs from the intuition in
  prior work, which utilized a cheaper model" (lines 733 to 734) [opened]. The step as a whole "significantly
  increases retrieval accuracy (t(3.92) = 9.29, p < 0.001)" (lines 173 to 174) [opened]. **The cut-off:** more
  summaries in the final request raise the chance that the needed one is there and raise the "distracting
  irrelevant context": 5 gave the highest accuracy, 15 the highest precision (P11-4) [account]. The summariser's
  output is structured, so that a named field is carried through to the answer; 2 of 171 statements then showed
  the confusion it was added against (P11-8) [account].
- In the kit: the record's group 9 (a): a summary stands for a text. Here the summary is made for the question in
  hand, by one request per text, at once for all texts: workers of one request at the field's own width.
- Law carried: [mine, from the opened sizes] a text of 2,250 tokens is stood for by 200 to 400, so 15 texts enter
  the last request as 3,000 to 6,000 tokens in place of 33,750. The texts are still read once each, by the small
  requests: tokens are not saved in total; the last window is made small and what distracts is kept out of it.
- Condition carried: the strength threshold. For this step the least strength that works was high in the field,
  and below it the step did harm. In the record's cascade (group 6, 1 (b)) that is a place whose least strength is
  to be measured and not assumed low.
- Size carried: depth 10 for most of the gain and 30 for the tail; a cut-off of 5 or 15, by which of two measures
  is wanted. For the kit the counterpart numbers (summaries per prefix; misses at a given openness) are the
  record's measurement 14.
- Group: 9 (a); also 1 and 6.
- Competes with, depends on: S5a-14 (parts read by a program's rule); S5a-27 (stages of rising cost).
- Opened: ai-paperqa2 `text.txt` lines 173 to 185, 724 to 734. P11-4 and P11-8: account only.

### S5a-49. One step outward along the links from the best-scored, kept by overlap
- From: `ACC-P11`: P11-6 (ai-paperqa2 lines 106 to 108, 163 to 167, 759 to 867).
- In the field: [account; four places opened] from every paper that holds a summary scored 8 or more, the links
  are followed one step, forward and back; the candidates are put in bins by how many of the starting papers they
  are linked to; bins under a threshold are dropped and a cap of twelve applied. **Law:** the threshold is the
  overlap fraction times the number of starting papers, rounded up; the fraction's default is one third (the plain
  copy prints it as "31" and "13", lines 795 to 796, 821) [opened]. The worked case: six starting papers led to
  "one DOI cited by four papers, five DOIs cited by three papers, 29 DOIs cited by two papers, and 428 DOIs cited
  by just one paper" (lines 812 to 813); "with an α = 2/5 and traversing from six source DOIs, all citations not
  appearing in at least three source DOIs were discarded" (lines 817 to 819); under the cap this "meant ... only
  keeping six of the bin of 29" (line 822) [opened]. The account copies the two statements as they stand; by the
  rule they belong to two values of the fraction [mine]: at 2/5 the threshold is 3; at the default 1/3 it is 2,
  and one, five and then six of the 29 fill the cap of twelve. About nine in ten of all links met were linked to
  one starting paper only. Without the step, recall of the right source fell significantly; accuracy fell at p =
  0.069.
- In the kit: the record's group 9 (a), distance counted along the map's edges: one step along who-uses-what from
  the places already found to matter, keeping what is tied to a set share of them, under a cap.
- Law carried: threshold = the fraction times the number of sources, rounded up. A use in the kit [mine]: a symbol
  used by at least that share of a piece's places is a candidate for the prefix that the piece's places share.
- Condition carried: the links have to be in the data; the field's sources of links were partial. The kit's map
  over-reports edges (the record), which makes the bins wider, not empty.
- Size carried: in the worked case 6 of 463 candidates pass the default threshold before the cap is filled from
  the next bin: the overlap rule sets aside 98.7 % [mine].
- Group: `new: locating`; also 9 (a) and 6.
- Competes with, depends on: S5a-47; S5a-13.
- Opened: ai-paperqa2 lines 794 to 796, 811 to 822.

### S5a-50. An answer bound to its evidence, with the right to refuse
- From: `ACC-P11`: P11-5 (ai-paperqa2 lines 80 to 84, 110 to 131, 745 to 757, 941 to 943).
- In the field: [account] the answering request is told: "If the context provides insufficient information and the
  question cannot be directly answered, reply 'I cannot answer.' For each part of your answer, indicate which
  sources most support it via citation keys ... Only cite from the context and only use the valid keys". Two
  measures keep refusal apart from error: "precision, the fraction of questions answered correctly when a response
  is provided, and accuracy, the fraction of correct answers over all questions". Sizes: precision 85.2 % ± 1.1,
  accuracy 66.0 % ± 1.2, refusal in 21.9 % ± 0.9 of answers; people: 73.8 % and 67.7 %. The paper ties the low rate
  of invented statements to this setting.
- In the kit: the record's group 7, point 1: a worker is asked to do only what it does right and to hand the rest
  back untouched and named; and its open point, whether a model can tell the two apart.
- Law carried: accuracy = precision times the share answered (0.852 x 0.781 = 0.665) [mine]. In the record's
  terms, per pass: 66 % done right, 21.9 % handed back named, 11.6 % done wrong [mine].
- Condition carried: the task is answering from given evidence, and the keys let a program test that each cited
  source is one that was given. For a place in code the counterpart of the keys is a named reason for the hand-back
  that a program can test (a missing input, a symbol not found).
- Size carried: the three shares above are the field's, for its task; they are the only measured answer in this
  group to the record's open point, and they are not the kit's.
- Group: 7; also 3.
- Competes with, depends on: S5a-43; the record's group 7.
- Opened: account only.

### S5a-51. A pipeline composed of independent agent queries, per section and per claim; a second model filters by score; a graded verdict with a threshold
- From: `ACC-P11`: P11-9, P11-11, P11-12, P11-13 (ai-paperqa2 lines 193 to 206, 245 to 299, 988 to 993, 1125 to
  1188).
- In the field: [account] an article is made by "a linked set of 5 different queries", four of them runs of the
  agent, one per section, whose outputs a script stitches together; 240 articles, 491.5 ± 324.0 seconds and $4.48
  ± 1.02 each (P11-9). A paper is cut into chunks inside its sections (up to 5,000 characters, the section and
  paper titles included); one model extracts candidate claims and a second gives each "a score out of 10": "Only
  claims scoring 8 or higher are considered"; 35.16 ± 21.72 claims a paper (P11-11). Each claim is then checked
  "independently" against the literature by a run of the agent, in batches of 1,000 (P11-12). The verdict is one of
  eleven graded answers mapped to integers, "which allows us to tune the decision threshold": at 8, 73 % accuracy,
  88 % precision and 7 % false positives on a built test; on statements with no evidence the middle answer was
  chosen 98 % of the time; experts agreed with 70 % of the claims scored 8 and with 70 % of those scored 9 or 10
  (P11-13).
- In the kit: independent pieces made by a fixed cut (by section), each by its own worker, joined by a program
  (group 1); and a look by a second model with a graded answer (group 3).
- Law carried: a graded answer with a threshold gives a trade between what is caught and what is wrongly flagged
  that can be measured and set.
- Condition carried: above the threshold the grade carried nothing further (70 % against 70 %): the grade served
  as a cut, not as an order.
- Size carried: the field's.
- Group: 1; also 3.
- Competes with, depends on: the record's row 10 (a look by a model as a layer); S5a-36.
- Opened: account only.

### S5a-52. Repeated identical runs, two levels of guidance, a marked rubric; what a result costs per unit of gain
- From: `ACC-P05`: P05-9, P05-19; `ACC-P06`: P06-16, P06-17, P06-20; `ACC-P07`: P07-7, P07-8; `ACC-P11`: P11-16;
  C10: A6-016 (ai-el-agente lines 217 to 344, 2525 to 2583, 5570 to 6403, 10932 to 11005; ai-coscientist-2023
  lines 350 to 391, 465 to 510; ai-paperqa2 lines 930 to 981; parabricks-bmc-2023 lines 430 to 440).
- In the field: [account unless marked] every task "repeated ten times with identical prompts"; "The success rate
  is defined as the percentage of successful runs out of these 10 trials"; two levels of each task, one with hints
  or fewer items and one open or larger; means above 88.8 % and 87.6 %, single tasks from 77 % to 100 % with
  standard deviations up to 18 points (P05-9). Marks follow a rubric of weighted criteria with bands of tolerance,
  set by human experts (P05-19); the levels differ in the wording of the query (P06-16). Calibrating an unknown
  against three known cases gave three predictions from -4.77 to -0.08, the spread itself being the stated
  uncertainty (P06-17). Ranking the same items by two methods of unlike cost gave a different first item (P06-20).
  In the second text one task run many times is read as a distribution of choices and of sources used (P07-7), and
  a wider evaluation is done in computation only where the physical set-up limited it (P07-8). In the third: "3
  runs were necessary to control for the inherent noise in LLM inference, even at 0 temperature"; a separate model
  call reads the answer out of the output for marking (P11-16). From the accelerator study: "a cost ratio metric by
  dividing the cost of the workflow by the xSpeedup ... a lower cost ratio indicates a better value" (lines 433 to
  435) [opened].
- In the kit: how any figure of the kit is to be had: the pass share q, faults per place, tokens per job.
- Law carried: [mine] a share q measured on n runs has a standard error of the square root of q (1 - q)/n: at q =
  0.85 and n = 10, 11 points, which is the size of the spreads the first text reports. To tell two designs apart
  by 10 points near q = 0.8, at the usual 5 % level, takes about 120 runs for each.
- Condition carried: the runs have to be alike and independent; the first text fixed the method in the prompt "to
  allow for a consistent assessment".
- Size carried: 10 repeats in one text, 3 in another. The cost ratio carries as it stands: tokens of a job over its
  speed-up, at each width.
- Group: new: measuring the result.
- Competes with, depends on: S5a-4; S5a-53; S5a-54.
- Opened: parabricks-bmc-2023 `text.txt` lines 430 to 440; ai-el-agente lines 508 to 520 (the scores' main cause).

### S5a-53. A measure of a search against chance
- From: `ACC-P07`: P07-12 (ai-coscientist-2023 lines 520 to 528, 656 to 673).
- In the field: [account] "Advantage is defined as the difference between a given iteration yield and the average
  yield (advantage over a random strategy). Normalized advantage measures the ratio between advantage and maximum
  advantage ... one if the maximum yield is reached, zero if the system exhibits completely random behaviour and
  less than zero if the performance at this step is worse than random." The best value so far, normalised alike,
  "cannot decrease", so "the valuable observations come in the form of the rate of its increase and its final
  point"; on the first turn the two are equal, "portraying the model's prior knowledge (or lack thereof)".
- In the kit: a measure for rounds of variants at a place: how far above a random choice each round lands, and how
  fast the best so far rises.
- Law carried: (y_i - mean)/(max - mean), and its running best.
- Condition carried: it needs the mean and the best over every possible outcome: a space mapped in full. That
  holds only on a job built for the purpose, where every variant's outcome is known beforehand.
- Size carried: none.
- Group: new: measuring the result; also 4.
- Competes with, depends on: S5a-31.
- Opened: account only.

### S5a-54. Test sets that can be checked and are held out; graders who see neither the origin nor the reasoning
- From: `ACC-P11`: P11-14, P11-15, P11-17, P11-18, P11-19 (ai-paperqa2 lines 68 to 84, 119 to 122, 203 to 237, 266
  to 346, 873 to 968, 995 to 1193).
- In the field: [account] questions are built so that the answer stands once in the literature and "evaluate
  response accuracy by matching the system's cited source DOI" with the one assigned; any question answerable from
  another source by a system or a person was dropped; a copy of the questions indexed on the web later spoiled
  part of the human comparison (over 90 % against an earlier 66.3 %) (P11-14). **A held-out part:** "we generated a
  new set of 101 ... questions after making most of the engineering changes"; accuracy on the old 147 and the new
  101 "did not differ significantly"; by the table, precision for three models was 93.9 %, 93.2 % and 91.3 % on
  the old and 82.6 %, 83.0 % and 81.8 % on the new (P11-15). A second test set was derived by turning half the
  answers into false statements and half into true ones, with 42 hand-made statements for which no evidence exists
  (P11-19). Human graders saw statements with their origin hidden and their references replaced by random numbers;
  statements not marked in one unbroken run from the first were left out, "to avoid biasing towards simple
  statements"; on 40 statements seen by two or more, 77.5 % agreement (P11-17). **Two human checks of one
  finder:** with the model's reasoning and sources shown, experts agreed with 70 % of its findings; because they
  "might exhibit some bias toward agreeing with the model", a second check gave them the same texts without the
  reasoning: they agreed with each other on 75.5 % ± 13.43 and with the model on 60.42 % ± 5.99 (P11-18).
- In the kit: how a design is tested: on jobs written after it was tuned (CLAUDE.md rule 9: it has to work on a
  repository it was not made on); by answers a program can test by identity; and with looks that do not see the
  writer's reasoning (the record's group 3, point 3).
- Law carried: none stated.
- Condition carried: the held-out part was written "after making most of the engineering changes", not all.
- Size carried: [mine, from the account's figures] on the held-out part precision was about 10 points lower for
  each of three models; agreement with the model was about 10 points higher when its reasoning was shown (70 %
  against 60.42 %); people agreed with each other 75 % to 78 % of the time, which bounds what any such agreement
  can show.
- Group: new: measuring the result; also 3.
- Competes with, depends on: S5a-41; S5a-52; S5a-35 (a test set that drops what an easy method solves).
- Opened: account only.
