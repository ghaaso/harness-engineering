---

## Part 3. Agent loops, rounds, critics, meetings and hand-offs (X-100 coscientist, X-097 BioDiscoveryAgent, X-096 Biomni, X-098 virtual-lab, X-101 paper-qa)

These archives hold systems built round one model session or a few. Read for how they organise work, they show
mostly the arrangement the record measures the kit against ("a session as it is", its method part 7), with its
bounds, and a few devices that take work out of the session. Entries of `ACC-AR4` and `ACC-AR5` are carried as
written; nothing in their archives was opened.

### S3b-29. One agent in a bounded loop over a transcript that is sent whole at every call
- From: `ACC-AR3` AR3-1 (X-100 `simple_implementation/coscientist.py` 41 to 91; `run.py` 14 to 33), AR3-3
  (`coscientist.py` 8, 25 to 39, 87 to 88), AR3-24 (X-096 `biomni/agent/a1.py` 1098 to 1143, 1380 to 1470, 1555 to
  1644), AR3-33 (`biomni/agent/react.py` 31 to 445).
- In the field: one list holds every message; each call sends the whole list (`messages=self.history`); every reply,
  tool output and error message is appended [opened]. The loop is `for i in range(max_steps)`; a message has to hold
  exactly one command; a message with none or several gets a fixed error text and the loop goes on, the error turn
  taking one of the steps [opened]. The second system is a graph of two nodes, generate and execute: each turn holds
  either a block of code or a solution; the code is run and its output appended as an observation; the model is
  called again with `[SystemMessage(content=system_prompt)] + state["messages"]`; "Code is the only way tools are
  called: the model imports and calls functions inside the code it writes" [account]. Its older form binds each tool
  as a native call and runs each in a process of its own [account]. Law: none stated; the bound is a count of steps.
  Conditions: the first archive calls itself a "simple implementation" [account]. Sizes: 10 steps; 500 graph steps
  in the second system, 50 in its older form; replies of up to 8,192 tokens; nothing limits the length of the
  history in either [account].
- In the kit: this is the worker of the record's R1, n requests on a window that grows. A rule the kit could follow
  is not in these entries; what they give is the arrangement's law and two levers on it: a cap on what each step
  adds (S3b-40), and several calls written as one piece of code, which lowers n for the same tool work.
- Law carried: [mine] with a first window w0 and a tokens added per step, input over n steps = n x w0 + a x n(n -
  1) / 2. The field bounds n and nothing else.
- Condition carried: met as a description of a held session. Not known for the kit: n and a per landed place (Q6,
  Q7).
- Size carried: [mine, for illustration] with the second system's cap of 10,000 characters per observation (about
  2.5 K tokens at four characters a token) a window of 200 K is full after about 80 steps, far short of its limit of
  500, and the input summed to that point is 80 x w0 + 2.5 K x 80 x 79 / 2, about 80 x w0 + 7.9 M. At the first
  system's 10 steps and 1 K a step: 10 x w0 + 45 K.
- Group: 7 (point 3, where a pass ends). It is R1 of the record's section 2.2.
- Competes with, depends on: S3b-32 (the prompt rebuilt from results); S3b-31 (the order fixed by the harness);
  S3a-30 (the step-by-step loop's two failures); S5b-23 (a cap on steps and time).
- Opened: `simple_implementation/coscientist.py` 25 to 91.

### S3b-30. A reply is checked by a program against a form and closed lists, a named error goes back, and each rejected reply takes a turn of a fixed budget
- From: `ACC-AR3` AR3-2 (X-100 `simple_implementation/tools.py` 1 to 55), AR3-4 and AR3-5 (the three recorded
  optimisation logs, columns `role` and `message`), AR3-25 (X-096 `biomni/agent/a1.py` 1444 to 1469), AR3-29
  (`biomni/tool/tool_registry.py` 1 to 89; `biomni/utils.py` 245 to 315); `ACC-AR5` AR5-3 (X-101
  `src/paperqa/agents/main.py` 263 to 327), AR5-10 (`src/paperqa/core.py` 19 to 124, 305 to 349), AR5-23 (X-102
  `src/aviary/tools/utils.py` 24 to 147).
- In the field: (a) A tool is a name, a usage text and a call from string to string; a tool's failure comes back as
  a string and not as an exception, and an added tool is wrapped to return a result or an error [account]. (b) In
  the recorded runs the reply is fixed to one object: a free-text field, and fields whose values have to come from
  closed lists given in the prompt. The harness checks every reply before acting on it: a reply not in the form gets
  the form back; a value outside its list gets "This <field> is not available. Please choose one of the following:
  <list>"; a combination that cannot be run gets a refusal. Every run has exactly 42 messages, 20 replies whatever
  they hold, so a rejected reply takes a turn of the budget; the order of the options in the prompt differs between
  runs (8, 12 and 14 different orders) [account]. (c) A reply without the required tags gets a fixed correcting
  message; the code means to end the run after two such corrections, but it counts model messages that contain
  "There are no tags", while the correction is added as a user message that reads "But there are no tags" [opened]:
  neither the kind nor the letter case matches, so that stop does not fire on the corrections and the graph's step
  limit is the stop that remains. (d) A malformed choice of tool is one named error: exactly one choice, an expected
  finish reason, a message that converts; the caller retries that error alone, up to five attempts [account]. (e)
  Before a reply is given up, a parser repairs common deviations: code fences, a score written as a fraction,
  missing or doubled commas, a key that only resembles the wanted one [account]. Sizes: the counts under "Size
  carried"; caps of 2, 5, 7 and 20 tries in four of these codes.
- In the kit: a worker's reply has a fixed form whose values come from lists the prompt gives (place ids, file
  names, symbol names), and a program checks it whole. A rule the kit could follow: repair by program first; then
  the named error with the valid list, and one more request; then a cap.
- Law carried: the order of remedies by cost: a program's repair (no tokens), a named error and another turn (one
  more request on the same window), a stop. With a share f of replies rejected and a budget fixed in turns, the
  accepted work per budget is (1 - f) and the requests per accepted reply are 1 / (1 - f): the record's law of a
  station to which work returns (group 7, point 4), at the level of single replies.
- Condition carried: met: the kit's values are closed lists a program holds. Where the platform enforces the form
  of a reply (S4a's and S4b's field, not read here) the form's share of f is zero by construction and the check of
  the lists remains. Not known: f for the kit's forms and models.
- Size carried: [mine, from the account's counts; each model's counts sum to 20 per run] accepted replies of the
  stronger model: 2,806 of 2,820, 3,289 of 3,300, 2,976 of 3,000, that is 99.5, 99.7 and 99.2 %. Of the weaker
  model: 702 of 860, 206 of 1,400, 428 of 1,560, that is 81.6, 14.7 and 27.4 %, or 1.2, 6.8 and 3.6 requests per
  accepted reply. These are models of 2023 on another task: they show that the share lost to form differs between
  two models by two orders and between two prompts for one model five-fold; they are not figures for the kit.
- Group: new: enforcement outside the model. Also 3 (a check by a program) and 7 (point 4).
- Competes with, depends on: S3b-34 (the valid part kept); S3b-42 (a failed member dropped); S2-13 (errors raised
  at the earliest stage a program can see them); S3a-40; the record's section 5, row 4.
- Opened: `biomni/agent/a1.py` 1444 to 1469; `simple_implementation/coscientist.py` 62 to 91.

### S3b-31. Where the order of steps is known, the harness runs them in that order and the model only fills in arguments
- From: `ACC-AR5` AR5-1 (X-101 `src/paperqa/agents/main.py` 91 to 152; `agents/env.py` 274 to 290), AR5-2
  (`agents/main.py` 186 to 260); `ACC-AR3` AR3-15 (X-097 `tools.py` 716 to 839; `get_lit_review.py` 121 to 226).
- In the field: one system offers three kinds of agent over the same environment; the first is "No agent, just
  invoke tools in deterministic order": the model is asked for search queries, the harness runs one search per
  query, then one gathering of evidence with the original question, then one answer, and the model fills in only
  the closing call. The step cap "is not applicable" to it. The index is built once before any agent starts, "and
  then all tools won't need to rebuild it"; a reset deliberately does not build it, "as sometimes we asyncio.gather
  over this method, and our current design ... could hit race conditions because index building does not use file
  locks". In another system two kinds of outside lookup are run by the loop itself on fixed rounds, not chosen by
  the model: in the first rounds the model writes a one-line query, a few sources are fetched and each is summarised,
  and the summaries, growing over the rounds, go into every later prompt; from the second round a second lookup is
  run on the successes so far. Conditions: the fixed order allows "no revision of the search after seeing results";
  a run that produced no successful answer is marked unsure. Sizes: 3 proposed searches; 4 sources a query; the
  first lookup in rounds 0 to 4 only [all account].
- In the kit: the steps of a place whose order does not depend on what is found (gather the place's text, its
  margins and its checks; write; check) are run by the harness. A rule the kit could follow: a model request supplies
  only what a program cannot (a query, the change), and what all workers need is prepared once before any starts
  and not again during the round.
- Law carried: [mine, by R1] a fixed sequence of k steps costs at most k requests, each on a small window of its
  own, and none where a step is a program's; a loop pays its growing window at every step (S3b-29). The record reads
  another system the same way from the other side: where a model's steps come out the same every time they are a
  program (lines 1139 to 1141).
- Condition carried: met where the order is fixed. Broken where what is found changes what is done next: the
  field's own limit. The closing of preparation during a run is the record's group 2, point 5, and the field's
  reason for it is the same (two builders at once).
- Size carried: none.
- Group: new: when the plan is made. Also 2 (point 5) and 5 (point 2: the centre made of model turns is taken off
  the default path).
- Competes with, depends on: S3b-29; S2-25 (a plan fixed before the run, a greedy queue, or assignment that follows
  the run); S2-9; S3a-29. Depends on S3b-50 (the index).
- Opened: account only.

### S3b-32. Rounds whose only state is a file that grows by one batch; the prompt is rebuilt whole from the results and no earlier reply is carried
- From: `ACC-AR3` AR3-9 (X-097 `tools.py` 628 to 697, 922 to 926; `research_assistant.py` 133 to 168), AR3-10
  (`tools.py` 683 to 808; `research_assistant.py` 34 to 45), AR3-6 (X-100 `optimization/Suzuki/prior_information.csv`,
  message 0).
- In the field: each round the agent proposes a batch from a fixed pool; each item's result is read from a stored
  table. Between rounds the only state is one file per round that holds every item tested so far: the next round
  loads it (`np.load(log_dir + '/sampled_genes_'+str(curr_step)+'.npy')`), looks the results up and counts the
  successes; the round ends by saving the file of the next round as the old content plus the batch [opened]. Each
  round's prompt is built anew: `prompt = 'Step {}\n '.format(curr_step)`, the fixed opening, then "All tested
  genes and their measured log fold change are", then the successes with their count, then the round's instruction
  [opened]. The model's earlier replies (its reflection, its plan, its choices) are not put back; the code that
  would have appended them "sits inside a string literal and does not run" [account]. In the other system one
  variant of the recorded runs puts earlier results into the first message as a table [account]. Sizes: 6 rounds and
  32 items a round by default, 5 and 128 in the documented runs, from a pool of 18,939; the plan section "at most 5
  sentences"; the table of the other system 10 rows, in 228 runs against 235 without [account].
- In the kit: a round's request is built by a program from the ledger, with nothing of the earlier worker's words in
  it; the state between rounds is a file that only grows. A rule the kit could follow: results cross a round, replies
  do not.
- Law carried: file(r + 1) = file(r) + batch(r). [mine] The window of round r is the fixed opening plus the results
  of the rounds before it, so input over R rounds is R x w0 + b x R(R - 1) / 2 with b the tokens of one round's
  results: the form of S3b-29's law, with b in place of a, where a also holds every prompt and reply.
- Condition carried: met: v2's "the worker holds nothing" (D92). The field does it where a result is a number in a
  table; whether what a coding job has to pass on can be put as results alone is the question of the record's group
  8 (a sufficient record), and this entry does not answer it. What the field gives up is plain: the earlier
  reasoning.
- Size carried: [mine] at 128 items a round the table holds 640 rows before the last of 5 rounds, under the 1,500 of
  S3b-33.
- Group: 8. Also 4 (rounds) and 3 (point 3: the writer's history is not shown).
- Competes with, depends on: S3b-29; S3b-38 (a summary as the hand-off); S3a-11 (what a successor is given); S5b-18
  (the worker as a function).
- Opened: X-097 `tools.py` 689 to 707, 762 to 774, 922 to 926.

### S3b-33. Past a set size the results are replaced by summaries from a cheaper model, a count of progress per round, and an instruction to change approach when the count stops rising
- From: `ACC-AR3` AR3-11 (X-097 `tools.py` 764 to 806).
- In the field: `if len(gene_readout) < 1500:` the table goes into the prompt whole; otherwise a cheaper model
  writes one summary of the failures and one of the successes ("Summarize this in a few lines to find some common
  pattern in these which will aid in the next steps"), and the prompt gets the two summaries, "the progression of
  the number of cumulative hits", and "If you see the number of hits not increasing a lot over the past few rounds,
  rethink your design strategy ... you are exploiting only one mode in the distribution" [opened]. Condition: the
  same branch also tells the model "You will not be shown the results until the end of all the rounds", in the
  prompt that carries the summaries [opened]. Sizes: 1,500 rows; two summarising calls a round above it, by the model
  named `claude-1` [opened].
- In the kit: what a later round is shown of earlier results once they outgrow a size. A rule the kit could follow:
  below the size the results whole; above it, summaries by a cheaper model, with the series of the round-by-round
  count kept exact.
- Law carried: if size < theta: the table; else (summary of failures, summary of successes, the series of the
  cumulative count). The field has no law for theta and none for what a summary may lose.
- Condition carried: the record's group 8 names the risk in its own terms: a record that is too coarse loses the
  slow things, and a summary "in a few lines" of 1,500 rows is such a coarsening; the field offers no measure of the
  loss. Met: the series of counts is a program's and stays exact.
- Size carried: theta = 1,500 rows in the field. For the kit theta is a number of tokens to be set from the window's
  good range, which these entries do not give.
- Group: 9 (a) (a summary stands for a far group). Also 8.
- Competes with, depends on: S3b-32; S3b-41; the record's opening rule of 9 (a), which opens by estimated error and
  not by size; S2-18 (rounds that stop unproductive runs). Depends on S3b-46 (the cheaper model).
- Opened: X-097 `tools.py` 762 to 806.

### S3b-34. The valid part of a reply is kept and only the remainder is asked for; in the last tries the model chooses from a closed list
- From: `ACC-AR3` AR3-12 (X-097 `tools.py` 520 to 606, 841 to 945).
- In the field: a reply counts only if its solution section is found. Its items are kept only if they are in the
  pool, not tested before and not already held for this round: `new_genes_pred = list(set(gene_next_sample) -
  set(gene_sampled) - set(curr_sample))`. If the batch is still short the next try's prompt adds: "You have so far
  predicted {} out of the required {} genes for this round ... Please add {} more genes to this list". In the last
  four tries (`if itr >= args.prompt_tries - 4:`) the model is given a shortened list of what is still untested to
  choose from; if every try fails the round's file is saved unchanged [opened]. Conditions: the list the prompt
  calls "previously tested" is in fact the proposed names that were not in the pool [opened; the account notes it].
  Sizes: 20 tries; the switch at the last 4; the shortened list made by a cheaper model in blocks of 1,000, 20 kept
  per block [account].
- In the kit: a reply that is right in part is neither thrown away nor sent back whole. A rule the kit could follow:
  a program keeps what passes its check and asks only for what is missing; after a set number of tries the request
  changes from an open proposal to a choice from a list a program made.
- Law carried: held = held + (proposed and in the pool, less done, less held); ask for n - |held|; at try T - 4 the
  form of the request changes. This is the record's group 7, point 1 (a worker does what it does right and the rest
  goes round), with the sorting done by the harness.
- Condition carried: met where the parts of a reply can each be checked alone by a program (here, membership of a
  set). Broken for a code change whose parts are not independent as list items are. Not known: which of the kit's
  replies have parts of that kind (a list of places found, a list of tests named).
- Size carried: T = 20 with the switch at try 16. The record's group 3, point 4 (few tries) is about tries at a
  check of rightness; these are tries at completeness of a list.
- Group: 7 (point 1). Also new: enforcement outside the model.
- Competes with, depends on: S3b-30; S5b-19 (the hand-back as an output with a value); the record's section 5, row
  4.
- Opened: X-097 `tools.py` 583 to 606, 905 to 945.

### S3b-35. A critic of the same model, over the same record, whose reply replaces the work or sends the run back
- From: `ACC-AR3` AR3-13 (X-097 `tools.py` 947 to 1036), AR3-30 (X-096 `biomni/agent/a1.py` 1289, 1568 to 1629);
  `ACC-AR4` AR4-3 (X-098 `src/virtual_lab/run_meeting.py` 80 to 84, 99 to 102, 164 to 180, 241 to 243; `prompts.py`
  17 to 23, 261 to 321).
- In the field: three codes, one form. (a) After the batch is filled a second prompt shows the results and the
  planned batch: "As an advisor, please critique this plan and suggest some changes to it ... Give an updated
  selection ... Please do not critique/make changes if there is no need to make a change"; its reply goes through
  the same filling loop and overwrites the round's file. It is called with `model = args.model`, the proposer's
  model [opened]; the old account has "A second model, the critic" (`FIELD-PUBLISHED-SYSTEMS.md` line 116 [opened]).
  Its prompt lacks the outside lookups the proposer saw [account]. (b) After a solution, "feedback =
  self.llm.invoke(messages + [HumanMessage(content=feedback_prompt)])" with "Critic harshly on what could be
  improved?"; the reply is added as a user message that begins "Wait... this is not enough to solve the task", and
  the run goes back to generating [opened]. (c) One agent and a built-in critic alternate on one shared transcript;
  the critic is told "Only provide feedback; do not implement the answer yourself"; the exchange ends by count, and
  "The code has no acceptance test" [account]. Sizes: 2R + 1 calls for R rounds in (c); in all three the default is
  no critic (a flag that is false, 0 rounds, 0 rounds) [account].
- In the kit: a look by a model (v2's part 10). What these entries give is the form such a look has in three
  published codes, to set beside the record's list of what makes a look independent (group 3, point 3).
- Law carried: none; the field states no miss share for any of the three. Against the record's list: the same model
  in all three; the writer's whole history in view in (b) and (c), the results and the plan in (a); a failed product
  mended in the same window in (b) and (c) and overwritten by the critic's own in (a), never discarded and made
  again; no statement that the critic looks for another kind of fault.
- Condition carried: by the record's own conditions none of the three counts as a layer; each is a second writer
  (a) or a prompt to continue (b, c). Not known: what such a critic misses (the record's Q10 for this form).
- Size carried: 2R + 1 calls; in (b) and (c) each call re-reads the whole transcript (S3b-29).
- Group: 3 (point 3).
- Competes with, depends on: the record's section 5, row 10 (a look by a model: never a gate, or a layer if made
  independent and proof-tested); S3a-14; S3a-55 (a judge that knows the outcome); S5b-21.
- Opened: X-097 `tools.py` 960 to 986; X-096 `biomni/agent/a1.py` 1576 to 1600. The third system: account only.

### S3b-36. A lookup named in a fixed slot of the reply: the harness cuts the reply there, runs the lookup, and has the same reply continued
- From: `ACC-AR3` AR3-14 (X-097 `tools.py` 848 to 890, 284 to 298; `research_assistant.py` 47 to 101, 381 to 390).
- In the field: the reply format has a slot between the plan and the solution where the model may name one thing to
  look up. When the slot is filled the harness keeps the reply up to the solution, runs the lookup, appends its
  output, and calls the model again with the prompt plus that partial reply, so that the solution is written after
  the lookup's result: `completion_pre = completion.split("4. Solution:")[0]`, `completion_pre = completion_pre +
  "Gene Search Result:" + gene_search_f(...)`, `completion_post = complete_text(prompt_try + anthropic.AI_PROMPT +
  completion_pre + "\n\n3. Solution:", ...)` [opened]. Conditions: one kind of lookup per run, set by a flag; the
  continuation is asked for under the number 3 where the format has 4 [opened]. Sizes: 10 items returned by the
  lookup [account].
- In the kit: a request's reply has a slot in which the worker names what it needs to see (a symbol across a
  border); the harness cuts the reply there, a program fetches the text, and the reply is finished in a second
  request that carries the prompt, the partial reply and the fetched text. A rule the kit could follow: one lookup
  per reply, served by a program, the request being its own record of what was read.
- Law carried: two requests for a place with a lookup, the second = prompt + partial reply + result. [mine] Its cost
  is one more read of the prompt (a cached read if Q5 holds) plus the partial reply, against a further turn of a
  growing window.
- Condition carried: needs a reply that can be continued from a given beginning, a platform fact these entries do
  not settle. Met in purpose: v2's registered read across a border (D98) is this read with its record. Not known:
  how many lookups a place needs (one in the field, by construction).
- Size carried: 1 lookup; 10 items.
- Group: 9 (a) (a node opened on demand). Also 1 (the margin and its registered read).
- Competes with, depends on: S3b-45 (everything chosen before the run); S3b-13; S2-38 (disclosure on demand).
- Opened: X-097 `tools.py` 855 to 866.

### S3b-37. A meeting: a lead and members speak in fixed order over a set number of rounds on one shared transcript, each behind its own persona
- From: `ACC-AR4` AR4-1 (X-098 `src/virtual_lab/agent.py` 1 to 64; `prompts.py` 9 to 23), AR4-2
  (`src/virtual_lab/run_meeting.py` 34 to 270; `prompts.py` 159 to 258).
- In the field: an agent is four fields (title, expertise, goal, role) made into one sentence that goes to the model
  as the system message; it has no other state. A team meeting is the list of the lead and the members; the loop
  runs rounds + 1 times and in each pass every agent speaks in list order; before each call the speaker's own
  system message is put in front of the whole shared list (`agent_messages = [agent.message] + messages`), so every
  agent sees every earlier turn in full. The lead opens, "synthesize[s] the points raised by each team member,
  make[s] decisions", and alone writes the closing summary; members "can and should (politely) disagree" and may
  pass. Law: calls per meeting = (1 + members) x rounds + 1. Conditions: the calls run one after another; there is
  no retry, time limit or error handling, so a failed call ends the meeting with nothing saved; no check that a
  member answered, and no vote. Sizes: two agents built in; rounds default 0 in the function and 1 in the opening
  prompt [all account].
- In the kit: several model voices on one question. These entries give the form and its count; no rule for the kit
  follows from them beyond the two statements below.
- Law carried: calls = (1 + m)R + 1, in one line (the share s of the record's group 1 is the whole), with input
  growing as the square of the turns (S3b-56). [mine] Each call begins with a different system message, so under the
  cache's exact-prefix rule (Q4) the shared transcript behind it is not a shared prefix: the field's order, persona
  first and shared text after, is the reverse of the record's group 6 order (most shared first).
- Condition carried: every later speaker has read every earlier turn, so the voices are not independent looks in
  the sense of the record's group 3, point 3. The record's group 10 finding (talk between running workers does not
  carry) is about workers that write at the same time; a meeting is a single line and is not that case.
- Size carried: [mine] three members and three rounds: 13 calls.
- Group: 10. Also 3 and 6.
- Competes with, depends on: S3a-10 (talk between workers at work); S3b-35; S5b-36. Depends on S3b-38 for what
  leaves the meeting.
- Opened: account only (a partial account; its archive was not opened).

### S3b-38. What passes from one run to the next: a summary with fixed sections, saved once at the end; several runs merged by one more call; the result taken from the record by a second call
- From: `ACC-AR4` AR4-4 (X-098 `src/virtual_lab/prompts.py` 27, 54 to 84, 138 to 156; `utils.py` 299 to 320), AR4-5
  (`prompts.py` 29, 34 to 51), AR4-10 (`utils.py` 323 to 340; `run_meeting.py` 259 to 270); `ACC-AR3` AR3-31 (X-096
  `biomni/agent/a1.py` 1942 to 1960).
- In the field: a meeting's output is its last message. The lead's closing prompt fixes its sections: the agenda
  restated; the members' input ("This is to ensure that key details are preserved for future meetings"); one
  recommendation, which "can conflict with the input of some team members as long as it is well justified"; an
  answer and a justification per question; next steps. A later meeting receives earlier ones only as such summaries,
  each wrapped in begin and end marks and placed before the agenda; "A new `run_meeting` starts with an empty
  `messages` list". The transcript is saved once, after the last turn: "A meeting that fails part-way saves
  nothing". A merge prompt asks for "a single answer that merges the best components of each individual answer" out
  of the summaries of "multiple separate meetings about the same agenda", with each component traced to its source;
  how many such meetings are run, and how, is in a notebook the account's reader did not finish. In another system
  the result in its required form is not parsed from the reply: one more call reads the whole log and answers in a
  given structure. Sizes: none; no limit on a summary's length or on the number passed in [all account].
- In the kit: what crosses from one worker or round to the next. The entries give three forms: a summary in fixed
  sections written by the last speaker; a merge of parallel runs by one unchecked model call; an extraction by a
  further call over the whole record.
- Law carried: none in numbers. The forms, with the agenda and the rules repeated in the closing prompt.
- Condition carried: the record's group 8 asks for a sufficient record made of facts from programs (its point 6:
  statements a model derives from several workers' outputs were right 57.9 % of the time, lines 842 to 844). Here
  the record is a model's summary, and the merge is a model's statement over several summaries: the weakest kind by
  that point. Saving only at the end loses the whole run at a crash; S3b-21 is the opposite arrangement.
- Size carried: none. [mine] The extraction by a second call re-reads the whole log once more (S3b-29).
- Group: 8. Also 4 (variants in parallel, then merged).
- Competes with, depends on: S3b-32 (results only); S3b-21; S3a-11; S3a-12 (joining after the fact: concatenate,
  merge, a model that reconciles); S3a-23; the record's group 4, point 6 (losers kept as spares, where the merge
  blends them).
- Opened: account only.

### S3b-39. A request made of three separate blocks (the task, questions that must be answered, rules that must be followed), given at the start and again at the end
- From: `ACC-AR4` AR4-6 (X-098 `src/virtual_lab/prompts.py` 31, 87 to 135, 324 to 331).
- In the field: each meeting takes an agenda, questions that "must be answered" and rules that "must be followed";
  each is its own numbered block, placed in the opening prompt and again in the closing one "As a reminder". One
  fixed set of rules is shipped for meetings that write code (self-contained and complete; nothing undefined; no
  pseudocode; no hard-coded examples; values read from the command line; well documented), and one prompt for a
  revision "without changing anything else". Condition: the rules are checked only by the critic's prompt and by the
  model; "The library does not run, test or lint the code the agents write". Sizes: 6 rules [all account].
- In the kit: the form of a work order. A rule the kit could follow: the three kinds of content kept as three
  blocks, so that a program can check the reply block by block (an answer for every question, a check for every
  rule).
- Law carried: none. No counterpart for the repetition in a one-request worker: with a short prompt nothing lies
  between its start and its end [mine].
- Condition carried: met in form. The field leaves the rules unchecked; in the kit rules of this kind (nothing
  undefined, no stub) are checks a program can run (S3b-30).
- Size carried: none.
- Group: 9 (what a worker is given: the form of the order).
- Competes with, depends on: S3b-30; S3a-9 (a runnable check of "done" in the worker's hands); S2-14 (done means the
  declared outputs pass their declared checks).
- Opened: account only.

### S3b-40. Where a worker's effects live: one namespace kept across steps, an isolated copy rerun whole, or a backup with undo; and a cap on what comes back
- From: `ACC-AR3` AR3-26 (X-096 `biomni/agent/a1.py` 1471 to 1553; `biomni/tool/support_tools.py` 1 to 138;
  `biomni/utils.py` 25 to 243), AR3-18 (X-097 `tools.py` 161 to 267); `ACC-AR5` AR5-32 (X-102
  `packages/notebook/src/aviary/envs/notebook/env.py` 129 to 272; `config.py` 1 to 13).
- In the field: (a) Code written by the model runs in one dictionary kept across all steps, so that variables
  persist; each run is a thread joined with a time limit, and stopping a thread by force "is a bit dangerous and not
  100% reliable"; threads are used, not processes, so that the variables persist [account]. (b) Another system
  copies the work folder to a temporary one, "an isolated workspace that will be mounted in the container", runs the
  agent's calls one at a time, and after an edit reruns the whole notebook [account]. (c) A third copies a file to a
  backup named with the time before every edit, returns the difference to the model ("please check if the edit is
  correct and desirable"), and undoes by restoring the newest backup; the edit itself is another model rewriting the
  whole file, with "#TODO: handle long file editing" [account]. A cap on what returns: `if len(result) > 10000:` the
  first 10,000 characters with a note [opened]; 3,000 characters in (b), since "Some R error messages can be 100,000
  of characters" [account]. Sizes: time limits of 600 s in (a), 300 s and 600 s in (b); backup names to the second
  [account].
- In the kit: v2's workers propose and a program applies the proposal in a copy. These entries set three forms
  beside it, each with what it allows.
- Law carried: (a) state carries between steps; no clean stop; not two at once. (b) Any step can be made again from
  clean; one at a time; the cost of a rerun grows with the work done so far. (c) One step back, by the newest
  backup. Cap: returned text = the first C characters, with a note that it was cut.
- Condition carried: the kit meets (b)'s isolation by v2 (the record, group 7: with proposals applied in a copy
  "the undoing is exact"). (a)'s persistence is what a one-request worker gives up. Not known: nothing here.
- Size carried: C = 10,000 and 3,000 characters. [mine] A cap in characters bounds the a of S3b-29's law.
- Group: 7 (undoing; the way back). Also 8 and 9.
- Competes with, depends on: S2-6 (a unit works in a place of its own); S3b-47; S3b-43 (one at a time); S5b-23.
- Opened: X-096 `biomni/agent/a1.py` 1519 to 1526.

