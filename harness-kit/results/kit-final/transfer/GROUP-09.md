# Group 9

68 blocks, from: S1 S2 S3a S3b S4a S4b S5a S5b S7 S8a S8b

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

### S2-38. Instructions and tools disclosed on demand; large results passed as a handle
- From: ACC-P39: P39-14, P39-15, P39-17; ACC-C37: C37-13.
- In the field: a model worker is shown names and short descriptions first and opens the rest by its own call. "The
  model sees each skill's name and description up front, reads the body through activate_skill, and bundled files
  through read_skill_resource. Skills do not execute code" (X-245 ag:281, 304); skills count in the task's key up
  to "64 files / 256 KB" (ag:490). "An agent only receives the tools it declares"; it "cannot invent a tool outside
  the declared set. Enforced by the language, not by prompt discipline" (ag:219; ap:132). A tool result larger than
  32 KB is not put into the conversation: "bigger ones become path handles" (ag:385). Outside models the same cap by
  a placeholder: fields beyond 25 are "dropped and replaced by a '... N more fields' placeholder"; plan strings are
  cut "if plan strings are taking up too much memory" (X-261 3757-3761, 4333-4343).
- In the kit: `TRANSFER.md` group 9 (a), where a summary stands for what is not opened. There a program's rule opens
  a node before the request is sent; here the worker opens it during its own loop.
- Law carried: shown at the start = the names and a line each; opened = at the worker's call; anything over a set
  size enters as a handle. Tokens taken in = the names + what was opened, in place of everything.
- Condition carried: opening on demand needs a worker of more than one request (a tool loop), and every later
  request of that loop reads again what was opened (Q6): the saving is real against loading everything, and it is
  paid for in requests. For a worker of one request the opening has to be decided before sending, which is group 9
  (a)'s rule. The rule of declared tools is met wherever a program builds the request.
- Size carried [mine, at four characters a token]: 32 KB is about 8 K tokens, 256 KB about 64 K; 20 iterations by
  default (S2-9).
- Group: 9.
- Competes with, depends on: `TRANSFER.md` group 9 (a) (a program's opening rule); R1 (the worker of one request);
  S2-7.
- Opened: account only.

### S3a-23. A helper called as a tool, in a clean window, returning its last message
- From: `ACC-P48` P48-20 (LangChain subagents l.5-73), P48-22 (l.177-319), P48-26 (l.775-783).
- In the field: a main agent "coordinates subagents by calling them as tools"; by default they are stateless, so
  "each subagent invocation works in a clean context window, preventing context bloat in the main conversation";
  "the main agent can invoke multiple subagents in a single turn"; what returns is the helper's last message. Either
  one tool per helper, or "a single parameterized tool" that takes the task as its message; where the helper has
  the main agent's own abilities, "invoking a sub-agent is really about context isolation ... returns only a
  concise summary". State: fresh at each call, which "runs safely in parallel", or a history kept across calls; a
  helper called from inside a tool cannot have its state read from outside. "For simpler cases with just a few
  tools, use a single agent." Product pages; no measured size.
- In the kit: `TRANSFER.md` group 9 (what a worker is given) and R1: a clean window per call.
- Law carried: none.
- Condition carried: nothing measured. The main agent keeps the whole conversation: it is the long window of R1.
- Size carried: [mine, by R1] a helper spends the sum of its own windows; the caller's window grows by the summary.
- Group: 9
- Competes with, depends on: S3a-11 (what the helper is given and returns); S3a-8 (the orchestrator form measured).
- Opened: account only.

### S3a-25. How a caller learns which helpers exist
- From: `ACC-P48` P48-23 (LangChain subagents l.333-699).
- In the field: names and descriptions are "the primary way the main agent knows which subagents to invoke". The
  list is put in the system prompt, or in the tool's parameter type, for "small, static agent lists (< 10 agents)";
  for "many agents (> 10) or a growing registry" a separate list or search tool is called on demand: "progressive
  disclosure", to "reduce prompt size and token usage". A stated rule of thumb; no measurement.
- In the kit: `TRANSFER.md` group 9 (a): a summary stands for what is far and is opened by a rule.
- Law carried: none; the threshold of ten is the page's.
- Condition carried: a lookup is one more request; whether it saves tokens depends on how prefix reads weigh (Q3).
- Size carried: none.
- Group: 9
- Competes with, depends on: `TRANSFER.md` group 9 (a) (the opening rule).
- Opened: account only.

### S3a-34. Fast provisional actions under a slow authority; two windows of unlike content
- From: `ACC-P46` P46-25 (speculative actions l.500-568, 984-1117), P46-26 (l.1008-1085, 1195-1253).
- In the field: where waiting itself does harm and a later action can overwrite an earlier one, the fast model
  acts at once ("each second") and the slow one, deciding every 10 to 15 s, "simply overwrites any speculative
  action"; its decision "resets the Speculator's context, preventing drift from the validated narrative". The slow
  model's prompt holds "a fully compressed summary of all actions taken during its deliberation window", each "a
  concise (parameter, result) pair"; the fast one sees that summary and "the full, verbose replies from its own
  most recent actions". Sizes (tuning one setting of an operating system): 95th-percentile latency 102.97 ms
  untuned, 54.00 with the slow model alone, 37.93 with both; the best setting reached in 13 s with both, 200 s
  with the slow one alone; the fast one alone ends at a worse setting: it "cannot escape local minima". Tokens
  summed to 200 s (the pairing of rows and times read from a flattened table): slow alone 63,376; fast alone with
  its whole history 2,099,894; both, with the compressed record, 607,877.
- In the kit: `TRANSFER.md` group 9 (what goes into a window): a record of what was tried and what came of it, in
  place of raw replies; and group 6, point 1 (b): a weaker model doing, a stronger one correcting.
- Law carried: the last write wins. No closed form.
- Condition carried: an action that can be overwritten without harm. In the kit that is a proposal in a copy, not a
  landed change.
- Size carried: [mine] from 20 s to 200 s (ten times the time) the tokens of the fast model with its whole history
  grew 76-fold (27,654 to 2,099,894), those of the pair with the compressed record 30-fold (20,504 to 607,877):
  between in step with time (10) and with its square (100), which is R1's sum of growing windows.
- Group: 9
- Competes with, depends on: S3a-22 (a model per role); S3a-11 (state against history).
- Opened: account only.

### S3b-13. Inside a piece the tools are told to work only where the data lie
- From: `ACC-AR1` AR1-16 (X-094 `S/utils/SAMRecordIterator.java` 20 to 113; `S/hadoop/mapreduce/GATKReducer.java` 119
  to 365; `DnaGATKReducer.java` 25 to 83).
- In the field: the task walks its piece's sorted records once and builds, as they pass, the list of covered
  stretches: a record that starts within a set distance of the current stretch's end extends it, otherwise the
  stretch is closed. The list is given to every later tool of the task as the only place to work; if nothing is left
  after an optional filter the task produces nothing. Law: `if(... sam.getAlignmentStart() <= currentEnd +
  INTERVAL_OVERLAP){ extend } else { r.addRange(...); start new }`; `if(region == null) return;`. Conditions: a second
  list can be cut to the stretches, widened, which the documentation says "can improve performance in some cases but
  typically the overhead of converting is too big". Sizes: `INTERVAL_OVERLAP = 51`; `BED_OVERLAP = 301` [all account].
- In the kit: within a piece, the text a request is given is narrowed to the stretches that hold the job's items,
  two stretches being merged when closer than a gap; a piece with nothing in it is not run. A rule the kit could
  follow: the narrowing is made by a program in one pass over the piece's items.
- Law carried: extend if next.start <= end + g, else close; empty list, no run. g: the merging gap. No counterpart:
  the field's tools need nothing outside a stretch by their own law; a change in code can need a line outside it
  (the record's limit for group 1 and group 9 (a)).
- Condition carried: met: the items' positions are known before the request. Broken: sufficiency of the stretch.
  Not known: g, and the share of reads outside what was given (the record's measurement 14).
- Size carried: [mine] g = 51 is a third of the field's item length of 151 (S3b-8), and the widening of 301 is two
  item lengths.
- Group: 9 (a) (what a worker is given to see). Also 6.
- Competes with, depends on: S5b-25 (narrowing before the work); S3b-41; S3b-45; the record's opening rule of 9 (a).
- Opened: account only.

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

### S3b-41. A long text read by a map over blocks with a cheaper model, each block's finding scored against the question, the zeros dropped, the top few kept, one call to join
- From: `ACC-AR3` AR3-16 (X-097 `tools.py` 94 to 136; `get_lit_review.py` 86 to 118), AR3-23 (`get_gene_summary.py` 1
  to 101), AR3-34 (X-096 `biomni/agent/env_collection.py` 12 to 313); `ACC-AR4` AR4-8 (X-098
  `src/virtual_lab/utils.py` 22 to 158; `run_meeting.py` 200 to 232); `ACC-AR5` AR5-8 (X-101 `src/paperqa/docs.py`
  437 to 586; `settings.py` 95 to 163), AR5-11 (`docs.py` 588 to 721; `settings.py` 1179 to 1250).
- In the field: (a) A text too long for one call is cut into fixed blocks; each block goes out with the reader's
  question and the rule "Only describe what is objectively confirmed by the file content. Do not include guessed
  numbers. If you cannot find the answer to certain parts of the request, you should say "In this segment, I cannot
  find ..."."; a last call merges the block findings. (b) Another code cuts into overlapping chunks, sends them one
  after another with "it's better to return NO tasks than to include tasks that aren't extremely common", and asks
  for one consolidated object, with fallbacks when the reply is not in form. (c) The literature system retrieves
  chunks by a diversity-weighted search, fetching twice what it keeps; each match is summarised and scored 0 to 10
  by the summary model, all matches at once under a cap (`gather_with_concurrency(answer_config.
  max_concurrent_requests, [...])`); kept are those with `c.score > 0` that are not already held. The agent that
  chooses tools is shown only the top-ranked evidence; for the answer the contexts are sorted `(-x.score,
  x.text.name)`, cut to a number of sources and to those at or above a cutoff; if nothing is left the answer is a
  fixed "cannot answer" and no model is called. (d) A search tool asks for twice the wanted number of sources, skips
  those that fail, stops at the number, and keeps named sections only; a turn holds at most one round of tool use.
  (e) One code makes per-item summaries in a pool of threads with a cache of fetched pages; it is not called by its
  loop. Conditions: in (a) the block label is the literal text `{idx}` as the code stands. Sizes: (a) 200 lines or
  2,000 characters a block; (b) 4,000 characters with 400 of overlap; (c) 10 chunks retrieved, 4 calls at once, the
  top 1 shown to the agent, 5 sources at most in the answer, cutoff 1, a summary of "about 100 words", chunks of
  5,000 characters with 250 of overlap; the paper's own runs used other settings (S5a's account) [all account].
- In the kit: what a worker is given of text far from its place. A rule the kit could follow: a cheaper model reads
  each chunk against the place's question, in parallel and bounded; a program drops the zeros, ranks, and puts only
  the top few into the dearer model's window; where nothing scores, the dearer model is not called.
- Law carried: map over k chunks at width c; keep score > 0; rank; give the top n at or above the cutoff; none
  left, no call. Fetch 2k to end with k after filtering. What becomes what: the summary model, the model of the
  repository's "extract into a fixed schema" route (CLAUDE.md rule 5); the score, a stand-in for the record's
  estimated error of leaving a node unopened (group 9 (a)).
- Condition carried: met in form. Broken where the record says it is: one far line can matter wholly, and a summary
  of about 100 words can drop it. Not known: the share of misses at a given n (the record's measurement 14).
- Size carried: [mine, from (c)'s defaults] 10 chunks of 5,000 characters are 50,000 characters read by the cheaper
  model in 10 calls; at most 5 summaries of about 100 words, some 3,000 characters, reach the answer's window:
  about a seventeenth of the text. The model that chooses the next step sees one.
- Group: 9 (a). Also 4 (the funnel) and `new: locating` (S1's group).
- Competes with, depends on: S3b-13; S3b-33; S3b-45; S5b-25 (a funnel of filters, precision before recall); S3a-38;
  S2-9. Depends on S3b-42 and S3b-46.
- Opened: account only.

### S3b-45. The resources for a task are chosen before the run by one model call over numbered lists, told to err towards including
- From: `ACC-AR3` AR3-27 (X-096 `biomni/agent/a1.py` 898 to 1378; `biomni/utils.py` 807 to 876), AR3-28
  (`biomni/model/retriever.py` 1 to 203; `a1.py` 1646 to 1757).
- In the field: the system prompt lists every tool (name, description, parameters, by module), every data item and
  every library, custom ones first; or, with retrieval on, only those chosen for the query. The choosing is one
  call to the agent's own model with the query and four numbered lists, answered by the indices to keep per list:
  "Be generous in your selection - include resources that might be useful for the task, even if they're not
  explicitly mentioned in the query. It's better to include slightly more resources than to miss potentially useful
  ones." [opened]. The prompt also asks for a numbered checklist plan shown again after each step, and says of tool
  calls: "YOU MUST SAVE THE OUTPUT and PRINT OUT the result ... Otherwise the system will not be able to know what
  has been done" [account]. Conditions: an index past the end of a list is dropped and a list that does not parse
  stays empty; retrieval is on by default; beside it, every know-how document goes into the prompt in full at set-up
  [account]. Sizes: 22 tool modules and about 224 tool entries (the account's count by pattern, not parsed);
  descriptions wrapped at 80 characters, know-how descriptions cut to 200; one choosing call per task [account].
- In the kit: what goes into a worker's prefix out of a large stock (areas, symbols, checks). A rule the kit could
  follow: one cheap request over a numbered list of short descriptions picks what is given in full, leaning towards
  including.
- Law carried: one call; the kept set; a stated lean, on the ground that a miss costs more than an extra. The record
  has the same lean for the over-report of a program's cut (line 1417: "An over-report is safe and a miss is not").
- Condition carried: the record's opening rule of 9 (a) opens a node at a set share of estimated need; here the
  rule is a model's pick. Its error can be measured in the record's way: a registered read of something not given
  is a miss. Not known: the miss share and the over-inclusion at any lean.
- Size carried: none for the kit; the field's stock is 224 entries.
- Group: 9 (a) and 9 (b) (what is loaded). Also `new: locating` (S1's group).
- Competes with, depends on: S5b-25 (precision before recall in what a worker is given: the opposite lean); S3b-41
  (scored chunks, top n); S3b-36 (a lookup on demand); S3a-25.
- Opened: `biomni/model/retriever.py` 28 to 40.

### S4a-4. What a worker of the session kind carries on every request before any work
- From: `ACC-P42`: P42-9 (`E\features-overview.md`:215-233), P42-4 (:95-142, 247-251), P42-10 (:253-269), P42-75
  (`E\plugins_mods_api.md`:49-78). `ACC-P43`: P43-59 (`E\plugins_overview.md`:47-59). `ACC-O7a`: O7a-32 (H:1486-1521).
- In the field: the table of what loads and how often it is paid: CLAUDE.md, at session start, "Every request"; the
  output style, "Every request"; skills, "Descriptions at start, full content when used", "Low (descriptions every
  request)"; MCP servers, "Tool names; full schemas on demand", "Low until a tool is used"; code intelligence, "Low;
  reduces file reads elsewhere"; subagents, "Isolated from main session"; hooks, "Zero, unless hook returns
  additional context" (:223-231). "Too much can fill up your context window, but it can also add noise that makes
  Claude less effective; skills may not trigger correctly, or Claude may lose track of your conventions" (:217)
  [opened]. The rule of thumb: "Keep CLAUDE.md under 200 lines"; rules with `paths` frontmatter "only load when
  Claude works with matching files" (P42-4). An enabled plugin puts each invocable skill's and agent's name and
  description "in Claude's context on every turn ... even in sessions where nothing from the plugin runs" (P43-59).
  A skill is chosen by matching the task to descriptions, and "If descriptions are vague or overlap, Claude may load
  the wrong skill or miss one" (P42-10). A deferred tool shows "its name but not its description until it searches
  for it" (P42-75). `InstructionsLoaded` reports every instruction file loaded, with the reason (`session_start`,
  `nested_traversal`, `path_glob_match`, `include`, `compact`) (O7a-32) [account].
- In the kit: R1 and Q6: the part of every window of a session-kind worker that is there before the place's own
  text. As a rule: what every worker needs sits once in the cached prefix; what some need is opened by a rule on the
  files in hand or on demand.
- Law carried: over n requests a session-kind worker pays its always-loaded set n times (at weight r while the start
  is unchanged), where the single request of S4a-1 pays none of it [mine, from the table and R1]. `paths` rules are
  an opening rule by file match made by a program (group 9 (a)'s opening rule in the platform's form); the on-demand
  skill is an opening by the model's judgment of a description, whose error (the wrong one, or none) the page names
  and does not size.
- Condition carried: the set is the kit's to keep small (a choice); the description match is the model's. To be
  measured: the always-loaded tokens of a worker in this repository (the first request's usage, S4a-7).
- Size carried: 200 lines for the always-loaded file. No token figure is on the page.
- Group: 9.
- Competes with, depends on: S4a-3; S4a-14; group 9 (b) (a fixed budget spread over what is kept loaded).
- Opened: `E\features-overview.md`:215-233.

### S4a-8. The subagent: its own window, a summary back, and what it starts with
- From: `ACC-P42`: P42-3 (`E\features-overview.md`:75-93), P42-11 (:295-312), P42-37 (`E\plugins_components.md`:78-88,
  284-318). `ACC-O7a`: O7a-58 (H:2737-2777), O7a-42 (H:2033-2062), O7a-59 (H:2779-2816).
- In the field: a subagent is an "isolated worker with its own context" that "Uses a separate window with its own
  input and output tokens"; "Work happens separately, only summary returns"; it "might read dozens of files ... but
  your main conversation only receives a summary" (P42-3). It starts with: its own system prompt ("not the Claude
  Code system prompt"), the full content of the skills its file lists, CLAUDE.md and git status, and "Whatever
  context the lead agent passes in the prompt"; the built-in Explore and Plan agents start with neither CLAUDE.md nor
  git status, and `omitClaudeMd` drops the instruction files (P42-11). An agent file's body "is its system prompt";
  its fields include `model`, `effort`, `maxTurns`, `autoCompactWindow`, `tools`, `disallowedTools`, `skills`,
  `background`, `isolation` (only `"worktree"`); a plugin's agent file "can't add hooks or MCP servers on its own"
  (P42-37). A `SubagentStart` hook "can't block subagent creation, but [it] can inject context" at the start of the
  conversation, again "only when the subagent's context doesn't already hold the copy" (O7a-58). What comes back is
  the final text blocks, or with `SubagentHandback` the `message` of that call; to add to the parent after a return,
  "a `PostToolUse` hook on the `Agent` tool" (O7a-42, O7a-59) [all account; H:2044-2062 opened].
- In the kit: group 9 (what a worker is given to see) and group 8 (D92: the worker holds nothing afterwards). The
  start text of a session-kind worker has three writers: files (the system prompt, the skills), a program (the
  start hook), and the lead (the prompt).
- Law carried: the lead's window grows by the summary only; the subagent's own spend is separate and is the sum of
  its n windows (R1). The parts written by files and by a program are the same for every worker of one type, so
  they can form a shared start; the lead's prompt is the part that differs per place [mine]. The summary is written
  by a model: by group 8, point 6, the weakest kind of statement in a record.
- Condition carried: `maxTurns` bounds n (a choice). Not stated here: whether two subagents of one type read one
  cached start (S4b's pages, or a measurement by S4a-7's fields).
- Size carried: none stated (a `name` over 256 characters is ignored).
- Group: 9.
- Competes with, depends on: S4a-1 (no tools, one request) against this (tools, n requests): list (d), 2; S4a-14.
- Opened: H:2044-2062.

### S4a-14. Text a program puts into a window: where it lands, its cap, its wording, its staleness
- From: `ACC-O7a`: O7a-24 (H:1088-1124), O7a-26 (H:1167-1206), O7a-27 (H:1208-1281), O7a-33 (H:1523-1607), O7a-29
  (H:1350-1393), O7a-T12 (H:4261-4369). `ACC-P42`: P42-23 (`E\hooks-guide.md`:548-598, 954), P42-24 (:600-650).
  `ACC-P43`: P43-23 (`E\plugins_mods_events.md`:263-309).
- In the field: `additionalContext` is wrapped "in a system reminder" and inserted "at the point where the hook
  fired. Claude reads the reminder on the next model request" (H:1169). By event: at a session's or subagent's
  start, "before the first prompt"; "alongside the submitted prompt"; "next to the tool result"; "at the end of the
  turn" (H:1184-1188). "When several hooks return `additionalContext` for the same event, Claude receives all of the
  values" (H:1190). **The cap:** each string, and plain stdout, "capped at 10,000 characters", each "measured on its
  own"; over it the text goes to a file and the model gets the path "and a preview of up to the first 2,000
  characters"; "Claude Code doesn't ask Claude to read the file"; "this cap has no setting or environment variable
  to raise it" (H:1098-1102). **The wording:** "Write the text as factual statements rather than imperative system
  instructions ... Text framed as out-of-band system commands can trigger Claude's prompt-injection defenses"
  (H:1204). **Staleness:** the text is saved in the transcript; on resume, for mid-session events, it is replayed and
  the hook is not run again, "so values like timestamps or commit SHAs become stale" (H:1206) [all opened]. Plain
  stdout counts as context on four events only (P42-23); a field at the wrong level is ignored without an error
  (P42-24). A hook on a prompt cannot replace it (O7a-27); a mod can rewrite it, add text "only Claude reads", or
  drop it, and has events for each system-prompt section, the first message's context and a skill's text (P43-23).
  `initialUserMessage` is "the first user message of the session" in a `-p` run (O7a-29). A background hook's text
  arrives "on the next conversation turn" (O7a-T12) [account, T12 opened].
- In the kit: group 9 (what goes into a prefix and into the record) and group 1 (the neighbour's side "as fixed,
  read-only text"). The routes by which a program, not a model, puts text before a worker, each with where the text
  lands against the cached start.
- Law carried: text injected at a hook lands after everything already in the conversation, so it leaves the cached
  start as it was; it is fresh once and is then part of the conversation, re-read at every later request. For a
  string of c tokens in a worker with k requests still to come: about c + k r c [mine, from R1]. Text put into the
  system prompt or a tool's description in mid-conversation restarts the cache instead (S4a-3).
- Condition carried: 10,000 characters is the platform's and cannot be raised: a longer margin or place text does
  not arrive whole by this route, and the file route costs a read the model has to choose to make. The wording
  condition is the platform's too. Values that change (a commit, a time) are stale after a resume unless the
  session-start hook refreshes them.
- Size carried: 10,000 characters, about 2,500 tokens at four characters a token [mine; a rule of thumb]. The
  record's margin (a description "averaging about 130 tokens", B4) fits about nineteen times [mine].
- Group: 9.
- Competes with, depends on: S4a-3 and S4a-4 (the same text in the cached start): list (d), 7.
- Opened: H:1088-1124, 1167-1206, 4261-4369.

### S4a-15. A tool's result cut or replaced by a program before the model reads it
- From: `ACC-O7a`: O7a-52 (H:2373-2436), O7a-27 (H:1208-1281). `ACC-P43`: P43-19 (`E\plugins_mods_events.md`:110-155).
  `ACC-P42`: P42-31 (`E\hooks-guide.md`:948-963).
- In the field: a PostToolUse hook's `updatedToolOutput` "replaces the output before it is sent to Claude"; it "must
  match the tool's output shape", and a value that does not "is ignored and the original output is used". It "only
  changes what Claude sees. The tool has already run"; telemetry keeps the original. "Stripping error details that
  Claude needs can cause it to proceed on a false assumption" (O7a-52) [account]. In a mod, a `tool.call` hook that
  awaits `next(e)` can return a changed result, or `{ deny }` so that "Claude reads your reason in place of what
  `next` returned" (events:148-153) [opened]. Nothing done by the tool is undone (P42-31).
- In the kit: Q6 and group 9 (a). What enters a worker's window from a tool is a program's to cut: a file read
  reduced to the part a place needs, a test run reduced to its failures.
- Law carried: a token taken out of a result is saved once as fresh input and again at every later request of that
  worker, about (1 + k r) per token [mine, from R1]. The cut's error is the record's "miss": a needed line removed.
  It does not show at the cut; it shows as a later fault, in the direction the page names (a false assumption).
- Condition carried: the program has to know what the place needs (the map), and keep the tool's shape. Not known:
  the share of a coding worker's window that is tool results (S4a-7 with S4a-10 gives it).
- Size carried: none stated.
- Group: 9.
- Competes with, depends on: group 9 (a)'s summaries (the cut made before the read) against the cut made after it.
- Opened: `E\plugins_mods_events.md`:132-153.

### S4a-16. The reads and writes a program can register, and the ones it cannot
- From: `ACC-O7a`: O7a-41 (H:1960-2031), O7a-38 (H:1882-1907), O7a-37 (H:1861-1880), O7a-39 (H:1909-1940), O7a-51
  (H:2350-2371), O7a-68 (H:3270-3345). `ACC-P42`: P42-14 (`E\hooks-guide.md`:209-241), P42-25 (:652-769).
- In the field: a hook on a tool call receives the tool's input: for `Read` the `file_path` ("always absolute") with
  `offset` and `limit`; for `Grep` the `pattern`, `path`, `glob`; for `Glob` the `pattern`; for `Edit` and `Write` the
  path and the text (O7a-41, O7a-38). **Not seen as reads:** files named with `@` in a prompt, whose contents are
  inserted "while building the prompt, so no PreToolUse hook fires for them, including hooks matching `Read`"
  (O7a-37). **Writes:** a hook on `Edit|Write` "doesn't see" a file rewritten by a shell command (P42-14, O7a-51);
  for every change, "a `Stop` hook that scans the working tree once per turn", or `git status --porcelain` per call
  (P42-25); a `FileChanged` hook is "a filesystem watcher, not ... inspecting tool calls", for files named ahead
  (O7a-68). A shell command's changed files can be listed for the hook that follows it (`bashEditDiff`): at most 200
  paths, diffs of 5 files, "best effort ... Use the list to find what to review, not to enforce a policy", and
  marked `shared` when "another Bash tool call, such as a subagent's, ran in the same repository at the same time,
  so some listed changes may be that command's" (O7a-39) [all account].
- In the kit: v2's D98 and group 9 (a) ("a registered read of something not given is a miss"); group 1 (whether a
  margin was wide enough); group 10 (a write outside a worker's own text).
- Law carried: the misses a program registers are at most the true misses; the two are equal only where reads by
  shell command and by `@` are closed off or counted as well [mine]. For writes there are two routes with opposite
  faults: the tool-call route names the writer and misses shell writes; the file-system route sees every write and,
  where two workers share one tree, cannot say whose it was (`shared`).
- Condition carried: a tree per worker (S4a-18) makes the file-system route say whose a write was. The single
  request of S4a-1 makes no reads at all: its misses are not registered anywhere and have to be told from its
  answers.
- Size carried: 200 paths; 5 diffs.
- Group: 9.
- Competes with, depends on: S4a-18; S4a-24 (the same holes seen as a gate's cover).
- Opened: account only.

### S4a-17. A language server as the program that answers where a symbol is and whether an edit type-checks
- From: `ACC-P42`: P42-40 (`E\plugins_components.md`:193-205, 428-459), P42-66 (`E\plugins_manifest-reference.md`:319-358),
  P42-9 (`E\features-overview.md`:215-233), P42-2 (:53-69).
- In the field: code intelligence connects a language server "for symbol-level navigation and live type errors"; it
  loads "Diagnostics after edits; symbol locations on lookup", at a cost "Low; reduces file reads elsewhere"
  (features-overview:229) [opened]; "Symbol lookups often replace broad file reads, so net context use can go down"
  (P42-9); the page's trigger for adding it is "reading many files to find a symbol" (P42-2). One server per file
  extension ("the first registered handles those files"); the plugin "doesn't install the server binary"; pushing
  diagnostics into context after edits is on by default; "a request the server never answers fails after 60
  seconds"; a server writing anything but protocol messages is disconnected, which counts as a crash (P42-40, P42-66)
  [account].
- In the kit: group 9 (a), where distance "has to be counted along the map's edges (who uses what)", and group 3,
  point 2 (a check by a program placed directly behind the write).
- Law carried: no number is stated ("often", "can go down"). In the kit's terms: a lookup returns locations, a
  search with reads returns files [mine; the sizes of both are a measurement]. The diagnostics are a look by a
  program: by group 3, point 2, it misses nothing a type checker tests and everything else.
- Condition carried: a server exists for the language and its binary is installed; the code is typed enough for the
  checker to speak (the record's section 9, question 3, is this same condition).
- Size carried: 60 seconds a request; message headers up to 64 KiB and bodies up to 32 MiB.
- Group: 9.
- Competes with, depends on: the map made from syntax (v2, part 1) for the same question; the carry of the structure
  of code (`CARRY-S1.md`).
- Opened: `E\features-overview.md`:223-231.

### S4b-11. A name first, the body on use
- From: `ACC-O7c`: O7c-11 (`how-claude-code-works.md` line 140), O7c-12 (lines 142 to 146), O7c-46 (`sub-agents.md`
  line 27), O7c-63 (lines 556 to 613), O7c-70 (lines 869 to 938). `ACC-O7d`: O7d-1 (`api.md` lines 13 to 74),
  O7d-30 (`costs.md` lines 280 to 285), O7d-33 (lines 341 to 345).
- In the field: "MCP tool definitions are deferred by default and loaded on demand via tool search, so only tool
  names and server instructions consume context until Claude uses a specific tool" (O7c-11); "Claude sees skill
  descriptions at session start, but the full content only loads when a skill is used" (O7c-12); a subagent's
  system prompt "only loads when that subagent runs" (O7c-46); a tool a mod registers may be deferred: "Claude sees
  its name but not its description until it searches for it" (O7d-1) [account]. **Law:** text that is always
  loaded is paid "even when you're doing unrelated work"; text loaded on demand is paid from the request that
  opens it (`costs.md` line 345) [opened]. Command-line tools "don't add any per-tool listing" at all (O7d-30). A
  server defined inside one subagent keeps "its tool descriptions" out of the main conversation (O7c-63). **Sizes:**
  "Aim to keep CLAUDE.md under 200 lines" (line 345) [opened]; subagent descriptions over 15,000 tokens together
  raise a warning, and Claude Code "still loads every subagent" (O7c-70). **Against the cache:** with tools
  deferred, "Claude Code keeps the tool list from the conversation's first request for the whole conversation"
  (`prompt-caching.md` line 116) [opened]; skills "inject their instructions as user messages at the point of
  invocation. Nothing earlier in the conversation changes" (line 245) [opened].
- In the kit: group 9 (a): a summary stands for a node and is opened by a rule. The platform's form has two levels
  (a name or description; the body) and its opening rule is the model's own choice.
- Law carried: a closed item costs its description at every request; an opened item costs its body from that
  request on, appended, so that the start before it stays cached. **What has no counterpart on the platform's
  side:** a count of the rule's errors. An item the model did not open when it was needed is recorded nowhere. The
  record's rule has one ("a registered read of something not given is a miss").
- Condition carried: met: opening by appending keeps the shared start (S4b-8, law 7). Broken for a worker of one
  request: it can open nothing; what is open is settled before the request by a program (S4b-12). Cannot be known
  yet: how often the model leaves closed what it needs; for delegation a tool exists that "runs each prompt with
  and without the plugin and scores the results" (O7c-70), not exercised.
- Size carried: 15,000 tokens of descriptions is the platform's own line for too much closed text. Against the
  record's derivation (about 40 summaries for 10,000 symbols) that line would be 375 tokens a summary [mine].
- Group: 9.
- Competes with, depends on: S4b-10 (in the start, for all) and S4b-12 (settled by a program).
- Opened: `costs.md` line 345; `prompt-caching.md` lines 112 to 140, 243 to 245.

### S4b-12. A program between a tool and the window: output cut before it enters, context added by a rule
- From: `ACC-O7d`: O7d-32 (`costs.md` lines 291 to 339), O7d-89 (`events.md` lines 263 to 309).
- In the field: "Custom hooks can preprocess data before Claude sees it. Instead of Claude reading a 10,000-line
  log file to find errors, a hook can grep for `ERROR` and return only matching lines, reducing context from tens
  of thousands of tokens to hundreds"; the example rewrites a test command so that only its last 100 lines come
  back (O7d-32). A hook on the prompt can add `context` that only Claude reads, by a rule on the prompt's text: the
  example adds the current branch only when the prompt mentions a pull request; otherwise the lookup does not run
  (O7d-89). All [account].
- In the kit: group 9 (a)'s opening rule held by a program, at both doors of a request: what is added going in,
  and what a tool's result may bring in.
- Law carried: tokens entering = the filtered result, not the result; and since what enters is re-read at every
  later request of that worker (S4b-1), the saving is (size - filtered size) x (1 + r x requests remaining)
  [mine].
- Condition carried: the filter's own miss: a line the worker needed and did not get. The example keeps the last
  100 lines whatever the rest holds, and gives no rate of miss. Of a text pattern the pages say elsewhere that it
  misses other spellings (O7d-86).
- Size carried: 10,000 lines to "hundreds" of tokens; 100 lines.
- Group: 9.
- Competes with, depends on: S4b-11 (the model opens) for the same door.
- Opened: account only.

### S5a-14. Read only what the computation needs
- From: C4: A5-010, A5-022; C4 added: A6-040 (adam-2013 lines 294 to 322, 609 to 665; nothaft-sigmod-2015 lines 683
  to 716; nothaft-thesis-2017 lines 3111 to 3160).
- In the field: [all account; these lines were not opened here] two devices: projection (read some fields only) and
  predicate pushdown (read the fields the filter needs, then the whole record only if it passes). Sizes: 8 times
  faster with the smallest projection and 2 with a modest one; 1.7 by leaving out the one field that holds 60 % of
  the bytes; 1.3 by a filter that passes half; up to 4.4 combined; pushdown against filtering afterwards 1.0 when
  nothing is filtered and about 1.6 when 87.5 % is. Where it does not pay: when very little is wanted "accessing
  the data as a flat file with a predicate is likely not the most efficient access pattern": an index is. Storage
  20 % to 25 % smaller than the standard compressed form.
- In the kit: what of a node enters a prefix: its signature without its body (projection), and its body only if a
  test on the signature passes (pushdown): the record's opening rule of group 9 (a) in two steps.
- Law carried: the saving is the share of bytes not read; the gain of pushdown grows with the share filtered out,
  from nothing at none. When nearly all is filtered out, finding by an index replaces reading with a filter: in the
  kit, locating by the map in place of summaries read in a prefix.
- Condition carried: needs fields that can be read apart: a program can split a symbol's signature from its body.
- Size carried: none for the kit; the field's are its own and not opened.
- Group: 9 (a); also `new: locating`.
- Competes with, depends on: S5a-13; S5a-48 (a summary per text made by a request).
- Opened: account only (old-account entries: to be opened before a choice leans on them).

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

### S5b-9. A kind of content is left out before items are filtered
- From: `ACC-P08` P08-9 (X-074 lines 673 to 676, 408 to 410), P08-22 (lines 1919 to 1956).
- In the field: "all fields in the schema are nullable; by enforcing this requirement, we enable arbitrary user
  specified projections"; one common query "touches fewer than 10 fields, which account for less than 10% of space on
  disk" [account]. Table 4.4 [opened], speed-up by projection (columns: the full schema; sequence and flags, 40 % of
  the data; flags only, 10 %) and by predicate (rows: none; one keeping 99.06 % of records; 50 %; 0.94 %): --, 1.7,
  1.9; 1.0, 1.7, 1.7; 1.3, 2.2, 2.6; 1.8, 3.3, 4.4. "We achieve a 1.7 speedup by moving to a projection that eliminates
  the deserialization of our most complex field (the quality scores that consume 60% of space on disk), while we only
  get a 1.3 performance improvement when running a predicate that filters 50% of records. This variation can be
  partially attributed to overhead from predicate pushdown; we must first deserialize a column, process the filter,
  and then read all records who passed the pushdown filter" [opened].
- In the kit: what a worker is given (the record's group 9). Kinds of content (bodies, signatures, comments, tests,
  history) are the columns; items (files, symbols) are the rows. A rule the kit could follow: a request names the kinds
  of content it needs and is given those only; items are filtered by a program on a field already extracted, not by a
  model that reads them to decide.
- Law carried: tokens given = (the kept kinds' share of the text) x (the kept items). A filter that has to read an
  item to judge it pays for that read, so filtering a share f of the items saves less than f. What becomes what:
  field, kind of content; record, item; deserialising, a model's read (tokens) or a program's parse (none).
- Condition carried: met: a map made from syntax separates signatures from bodies (S1-29). Broken: the field's records
  do not depend on one another; an item filtered out of a worker's text may hold the one far line that matters (the
  record's limit of 9 a). Not known: the shares of the kinds in the repository's text; a program counts them.
- Size carried: field: leaving out 60 % of the bytes gave 1.7, not 2.5; filtering half the records gave 1.3, not 2.0;
  both at the extreme (10 % of the fields, 0.94 % of the records) 4.4. Kit [mine]: tokens have no fixed cost per
  record scanned, so the saving in tokens lies nearer to proportional than the field's times; the field's ratios are
  not an estimate for the kit.
- Group: 9 (a) (read only what the computation needs).
- Competes with, depends on: S1-27 and S1-28 (the place whole, its surroundings as signatures; a map in a fixed
  budget); S7-4 (opening by the error each use would add); S2-38 (disclosed on demand); S5b-25 (precision before
  recall in what a worker is given).
- Opened: `P\adam-avocado-2015\text.txt` lines 1939 to 1956.

---

### S7-1. A summary stands for a far group, to an accuracy that is stated first
- From: `FIELD-TREE-barnes-hut.md`: A9-064. `ACC-P14`: P14-5, P14-16, P14-26, P14-28, P14-30, P14-31. `ACC-P17`:
  P17-1, P17-2, P17-3, P17-4, P17-10, P17-17, P17-55, P17-56, P17-65, P17-66, P17-69, P17-79, P17-84.
- In the field: the sources of a region are replaced, for every target far enough away, by a short series of p
  terms made once from the sources alone; the target brings only its own position. Work: P(M + N) in place of M N
  (P17-56, lines 64 to 93) [account]. **Law of the error:** after p terms about (b/d)^(p+1), b the region's radius
  and d the distance; (1/2)^p at a separation of one diameter (P17-10, line 1045); "completely unreliable for
  b/d > 1" (P14-32, eq. 6.2) [account]. **Its conditions, each stated by the field:** (i) an accuracy is stated
  first: "Once it is admitted that the result of a calculation is needed only to a certain accuracy, then
  approximations can be used", called "absolutely crucial" (P17-3, lines 184 to 191); (ii) contributions add: the
  potential is linear in the density, so space is cut into disjoint regions and their parts summed (P14-16,
  eq. 3.4); (iii) source and target separate: a form in which one variable "depends on both the source and the
  target locations" cannot "expand the field due to a large number of sources" (P17-17, line 1562); (iv) the
  kernel is smooth away from its source (P17-56); (v) the number of terms needed does not grow with the region:
  for oscillatory kernels "the interaction ranks ... depend on the size of the boxes involved and get prohibitively
  large at the higher levels of the tree", and the scheme "breaks down" past "a few dozen wave-lengths" (P17-65,
  lines 1176 to 1180) [account]. **What a guaranteed bound hides:** the worst case sits in one direction and "the
  typical value ... is much less than the maximum" (P14-29); for points drawn from a density the expected term is
  the density's own and the scatter falls as 1/N_eff (P14-30); a bound on the potential is not one on its
  gradient: the acceleration's carries a further (1 - b/d)^-1 and a factor near n, and for a uniform cube the
  first mean term is 7/480 for the potential and 7/96 for the acceleration: "analysis of the potential only can be
  misleading" (P14-28, P14-31) [account]. Where no series is at hand, a box's outside effect is carried by "a
  point distribution on [its] bounding circle. Distribution becomes expansion", for "smooth enough kernels"
  (P17-84, lines 216 to 228); such forms exist because re-deriving the operators for each kernel is "quite labor
  intense" (P17-66) [account].
- In the kit: the summary at a node of the tree over the code (group 9 (a)): a short text made once from the node
  alone, given in place of the node to every place far from it. As a rule: a node far from a place is given as its
  summary, and the place adds nothing to it.
- Law carried: the work law carries as a count: summaries are made once per node and read by every place that is
  far, in place of each place reading each far node. In the error law b becomes what lies under the node, d the
  place's distance from it along the map's edges, p the size of the summary. **The power law itself has no
  counterpart:** no entry says that what a place needs from far code falls as a power of distance. The shape of
  misses against distance is a measurement (list e, 2).
- Condition carried: (i) met by choice (the record's 9 (a) has "a set share"). (ii) broken: what a place needs of
  two far modules is not the sum of what it needs of each; one far item can be needed wholly. The problem's.
  (iii) met when the summary is made from the node alone (a program's list of what the node offers outward);
  broken for a summary written for one reader. (iv) not known. (v) not known, and it is the field's own failure
  case: if what far places can need from a node grows with the node's size, summaries grow without limit at the
  top of the tree and the scheme fails there first. Countable from the map: items used from outside, per node,
  against the node's size. The point-distribution form carries as a summary made of the node's real border items
  (the signatures other nodes use), which the map can list, and not of a description. The warning on bounds
  carries as stated: a bound on a quantity that is easy to bound says little about the quantity that is used.
- Size carried: the field's: (1/2)^p at one diameter. In the kit: none can be computed. To be measured: the share
  of misses against distance and against the size of the summary.
- Group: 9 (a).
- Competes with, depends on: depends on S7-2 (when a summary may be used) and S7-7 (the tree). Competes with
  S7-13's uniform coarse page for the far part.
- Opened: account only. (A9-064 names the round-2 mechanism; its added sentence was not opened and is not used.)

### S7-2. The opening rule: size over distance; where it fails without bound; the forms that cannot fail
- From: `FIELD-TREE-barnes-hut.md`: A9-050, A9-066, A9-067. `ACC-P14`: P14-29, P14-32, P14-34, P14-36, P14-37.
  `ACC-P16`: P16-3, P16-39. `ACC-P17`: P17-45, P17-70, P17-73, P17-82. `ACC-O6`: O6-7.
- In the field: a cell of size l at distance d is used unopened if d > l/theta. The critical radius is stored per
  cell when the cell is summarised, in one of four forms (`text-treeload.c.txt` lines 229 to 256) [opened]:
  theta = 0, always open; the 1986 rule, (l/theta)^2; Salmon and Warren's, (b_max/theta)^2 with b_max the largest
  distance from the centre of mass to a corner; the default, (l/theta + delta)^2 with delta the offset of the
  centre of mass from the geometric centre. **Law of the failure:** the error bound carries (d - b)^-1 for the
  potential and (d - b)^-2 for the acceleration: "the maximum possible error increases as an inverse power of the
  distance from the point to the boundary" (P14-34, eqs. 6.5 and 6.6). With distance taken to the centre of mass,
  "for any value of theta > 1/sqrt(3) ~ 0.58, there may be no distance at all between a test point and the
  boundary of a multipole approximated cell"; the errors "can completely destroy a simulation"; the case "actually
  arose in a 'real' simulation before we were aware of its existence, so it may not be 'solved' by asserting that
  it will not occur in practice" (P14-34, p. 149 to 154) [account]. The two published tests that had confirmed
  the rule's accuracy used galaxies colliding along an axis and one sphere, in which "the pathology does not
  arise" (same entry). **The forms that cannot fail** (Salmon 6.6, lines 5085 to 5129) [opened]: distance to the
  cell's edge, where the separation is "by construction, always greater than zero"; distance to the centre under
  the L-infinity metric with theta < 1; under the Cartesian metric with theta < 1/sqrt(3). The default rule above
  opens every cell holding the body for theta < 2/sqrt(3) ~ 1.16 (P16-3, line 261) [account]. For two nodes: well
  separated when |R| > (r_A,max + r_B,max)/theta, r_max a bound on any member's distance from the centre (P16-39,
  eqs. 9 and 10) [account]. **What safety costs**, in the field's unit F_oc (S7-3): at the safe bound F_oc is
  above 28 pi sqrt(3) (about 152) for the Cartesian centre rule, above 252 for Manhattan, above 56 for L-infinity,
  and 56 is "approximately the same overall speed as a BH OpeningCriterion with theta_BH ~ 0.8. Values of theta_BH
  that large exhibit the detonating galaxy pathology" [opened]. The regions of equal error "are not at all round.
  They follow, more-or-less, the shape of the cubical volume" (P14-29). The test runs about as often as the pair
  force, so it is a compare of squared distances with an early exit (P14-37). A rule that uses the cell's geometry
  and not its contents "is advantageous for parallelization" (P14-37, p. 166; S7-14). Typical accuracy: about 1 %
  on average at theta = 1 with quadrupoles, and "certain pathological configurations can give much larger errors"
  (P17-73); a review's wording: it "works well to keep the average force error low, but ... unbound errors can
  arise for rare, but astrophysically reasonable configurations" (P17-45, lines 167 to 169) [account]. The rule
  "can ... produce rather large worst-case force errors ... When getting very close or within the node, the error
  can even become unbounded" (`gadget2-springel2005/text.txt` lines 540 to 542) [opened].
- In the kit: the rule of 9 (a) that says, for a place and a node, summary or full text. As a rule the kit could
  follow: the node is opened when the distance from the place to the nearest member of the node is under the
  node's extent over theta; the distance is taken to the nearest member, never to where the node's weight sits.
- Law carried: l becomes the node's extent (the longest way from its border to a member, or its size in tokens),
  d the edge distance from the place to the node's nearest member, theta the one setting. The (d - b)^-2 law
  reads: what a miss costs grows without bound as the place nears the node's border, and no average shows it.
  No counterpart: the constants 1/sqrt(3), 2/sqrt(3) and 1, which are the geometry of a cube.
- Condition carried: the failure's condition is met in code: a large node whose used part sits at one corner next
  to the place (a big module of which one function is the place's direct neighbour) is the field's case. The
  remedy's condition is met if a program measures distance to the nearest member; the map holds the edges. Not
  known: theta for a given share of misses. The field's warning on tests carries: a test set in which the
  failing arrangement cannot occur confirms nothing about it.
- Size carried: the field's: the safe boxy rule at F_oc 56 runs at the speed at which the centre rule fails, and
  the centre rule made safe costs F_oc 152. In the kit: the list per level under the edge distance is a count
  from the map (S7-3).
- Group: 9 (a).
- Competes with, depends on: competes with S7-4 (opening by estimated error). Depends on S7-5 (guards). Feeds
  S7-14 (a rule on fixed attributes can be applied before the round).
- Opened: `text-treeload.c.txt` 229 to 256; Salmon 5085 to 5129; `gadget2-springel2005/text.txt` 540 to 551. The
  rest account only.

### S7-3. What the walk costs: the list at each level times the number of levels
- From: `ACC-P14`: P14-24, P14-25, P14-35. `ACC-P16`: P16-6. `ACC-P17`: P17-5, P17-6, P17-71. `ACC-O6`: O6-9.
- In the field: at each level a body uses the cells that lie where the cell itself need not be opened and its
  parent must be: the volume V_mid. F_oc = V_mid/V_cell "is the only characteristic of the OpeningCriterion which
  influences the total number of interactions computed" (P14-35) [account]. **Law:** body-cell uses
  <= F_oc N log_8(d_(m+1) N/(m+1)); body-body uses ~ b_m F_oc N m, b_1 = 0.52 to b_20 = 0.79 (P14-24, eqs. 4.63
  and 4.74; the second a conjecture) [account]. F_oc for the 1986 rule is (4 pi/3)(2/theta)^3 - (4 pi/3)(1/theta)^3
  (eq. 6.7), that is 29.3/theta^3 [mine]: 29 at theta 1, 57 at 0.8, 150 at 0.58. "Nint is approximately
  proportional to log8 N, with a constant of proportionality roughly of order 100, i.e., Foc" (Salmon line 6848)
  [opened]. Counted: 15 to 35 N log_2 N pair uses a step at theta 0.8 (P14-10); 200 to 4,000 uses a particle in
  the GADGET-2 tests (A9-066) [account]; time as theta^-2.5; time against N with slope 1.13 at theta 1.0 and 1.25
  at 0.4, where N log N alone gives 1.08 (P16-6) [account]. The guide's code sizes its lists ahead as
  0.75 x 216 x depth x theta^-2.5 and stops the run on overflow (O6-9) [account]. With a fixed separation of one
  box: at most 3 far panels a level in one dimension (P17-6, line 660), 27 in two and 189 in three (S7-10), which
  is 6^d - 3^d [mine]. Always the largest admissible panel: two series of the level above in place of four halve
  that part (P17-5). **Counter-example:** bodies clumped "exponentially closely" on a line force N(N - 1)/2 uses
  under any rule; "clearly contrived" (P14-24, p. 84); "Pathological particle distributions can generate much
  deeper trees" (P16-6, line 141). In d dimensions the counts keep their form with other constants, not given
  (P14-25) [account].
- In the kit: the number of summaries in a place's prefix, which is the size of 9 (a).
- Law carried: summaries for a place = (the list at each level) x (levels). Levels: S7-7. The list at a level is
  the set of nodes whose parent is opened for the place and which are not opened themselves. In space it is
  F_oc(theta, d). For code it has no geometric counterpart: it is the number of nodes at each level within the
  opening distance of the place along the map's edges, and a program counts it from the map.
- Condition carried: the bound holds for items "drawn independently from an underlying distribution", without
  clumping beyond limit. Code has clumps (one file used by half the repository). The counter-example's form in
  code is a chain of ever smaller nodes each next to the place. Cannot be known without the count.
- Size carried: the record's figure (`TRANSFER.md` lines 903 to 905), "five levels, about 40 summaries" for 10,000
  symbols at a fan-out of 8, is (fan-out - 1) x levels: the list of a pure tree distance, in which a place meets
  only the siblings of its ancestors. The depth agrees with the field's law: log_8(5.2 x 10,000) = 5.2 [mine,
  with d_1 of Salmon's Table 2.1]. The list per level does not: in a space with neighbours on every side the
  field's list is 29 to 150 a level (theta 1 to 0.58), which at 5.2 levels is 150 to 780 summaries [mine], 4 to
  20 times the record's 40. Which of the two a codebase is nearer to is the count of list e, 1.
- Group: 9 (a).
- Competes with, depends on: depends on S7-2 (theta) and S7-7 (levels).
- Opened: Salmon 6846 to 6856. The rest account only.

### S7-4. Opening by the error each use would add, set against the answer's own size
- From: `FIELD-TREE-barnes-hut.md`: A9-053. `ACC-P16`: P16-25, P16-26, P16-28, P16-29, P16-33, P16-40, P16-45.
  `ACC-P17`: P17-48.
- In the field: a geometric rule holds each node's relative error; the total is the sum of absolute errors, so
  the nodes of much mass rule it: "these interactions will dominate the total error of any body's acceleration"
  (P16-40). Under the simple rule (theta 0.4, p 8, N 10^7) the error is "monomodal, but very wide", with tails
  "containing only 1% of the particles but reaching up to 1000 times the median error" (P16-26, lines 977 to 981)
  [account]. Three remedies. (a) GADGET-2: a node of mass M and extent l at distance r is used if
  G M/r^2 x (l/r)^2 <= alpha |a|, "where |a| is the size of the total acceleration obtained in the last timestep";
  it "tries to limit the absolute force error introduced in each particle-node interaction by comparing a rough
  estimate of the truncation error with the size of the total expected force" (lines 482 to 486) [opened].
  Tolerances 0.0005 to 0.02 were set against angles 0.3 to 0.8: "At the same computational cost, the relative
  criterion always delivers somewhat more accurate forces", at the 99.9th and the 50th percentile, in one
  galaxy-collision model (lines 530 to 533) [opened]. At the first step there is no last value: the angle rule is
  used and the forces are computed again (lines 537 to 539) [opened]. (b) Dehnen 2002: the tolerance by mass,
  theta^(p+2)/(1 - theta)^2 = theta_min^(p+2)/(1 - theta_min)^2 x (M/M_tot)^(-1/3), so "theta propto M^(-1/15)
  for d = 3, p = 3": "a very weak decrease"; fewer errors at equal uses for N > 10^4, more so as N grows (P16-40,
  P16-45) [account]. (c) Dehnen 2014: accept if theta < 1 and E M_A/r^2 < eps x min_b{a_b}, E an estimate in O(p)
  steps from the source's multipole power and the sink's radius, which over-states by more than ten for "hardly
  any" use (P16-25, P16-28). **Result:** "remarkably narrow with a median error ~ eps as targeted, a steep
  truncation towards large errors, and a maximum error ~ 10 eps"; against the simple rule "maximum errors are more
  than 2 orders of magnitude smaller", "achieved without increasing the overall computational effort" (lines 1012
  to 1021) [account]. **Where the scale comes from:** the last step (free; needs a starter; brings "an artificial
  arrow of time"), or a first pass at the lowest order whose values have "rms relative errors of ~ 15%" at an
  effort "much smaller" than the main pass, after which the errors are "only very slightly worse" than with exact
  scales: "rough estimates should suffice" (P16-29) [account]. Named and not measured: an accuracy per sink; the
  lowest order that meets the rule, use by use (P16-33). The same form on meshes: a coarse solution first, then
  refinement where the estimated truncation error is highest (P17-48) [account].
- In the kit: 9 (a)'s opening rule made per place. As a rule: each place has an allowed share of misses; a node
  is opened where (what its summary leaves out) x (how much this place's work bears on it) passes that share of
  the place's whole outside need.
- Law carried: M becomes how much of the node the place's work uses (references from the place's area into the
  node); (l/r)^2 or E becomes what the summary leaves out, less with distance; |a| becomes the place's whole
  outside need; eps the allowed share of misses for the place. The two passes carry: a cheap pass that scores
  need to about 15 %, then the rule. No counterpart: the estimator's formula.
- Condition carried: the rule needs, per node, a number that bounds what its summary leaves out. For a summary
  made by a program this is countable (members not in it, references from outside to them). Force adds over
  nodes; need does not always (S7-1, ii): not met in general. A scale from the last job needs the place to have
  a past; a new place is the field's first step, where the fixed rule is used and the work done again.
- Size carried: the field's: tails of 1,000 times the median for 1 % of bodies under the fixed rule; the maximum
  cut more than 100-fold at equal cost; a scale good to 15 % is enough. In the kit: none can be computed. To be
  measured: misses per place under a fixed-distance rule, and their top 1 % (list e, 2).
- Group: 9 (a); 3 (group 3's point 1 gives the accuracy a place needs, which is this rule's eps).
- Competes with, depends on: competes with S7-2 (a fixed rule can be applied before anything of the round is
  known, S7-14; this one cannot without a scale) and with the record's allocation law in 9 (b).
- Opened: `gadget2-springel2005/text.txt` 482 to 486 and 530 to 551. The Dehnen entries account only.

### S7-5. Guards and self-checks of the walk
- From: `FIELD-TREE-barnes-hut.md`: A9-054. `ACC-P16`: P16-4. `ACC-O6`: O6-6, O6-11.
- In the field: (a) the node that holds the body is always opened: the error rule "may suffer such errors since
  one may in principle encounter a situation where a particle falls inside a node while still satisfying the
  cell-acceptance criterion"; so the body must lie outside "a box about 20% larger than the tree node",
  |r_k - c_k| > 0.6 l on an axis, which "robustly protects against ... pathologically large force errors while
  incurring an acceptably small increase in the average cost" (GADGET-2, lines 540 to 551) [opened]. (b) No
  touching: the guide's test also asks that the cell not adjoin the node being walked, the largest axis distance
  over 1.5 of its side (O6-11, lines 157 to 158) [account]. (c) Self-visit: "Any tree scan which correctly opens
  every cell containing particle p will necessarily visit p itself"; a flag is set when it does, and "a tree scan
  which fails this test triggers a fatal error" by default (P16-4) [account]. (d) At summary time: a centre of
  mass that lies outside its cell stops the run with "tree structure error" (O6-6) [account].
- In the kit: checks a program makes on every prefix before a request goes out: the place's own node is open;
  what adjoins the area is open; the prefix holds the place's own text (the self-visit); every item of a summary
  belongs to its node.
- Law carried: no law. 0.6 l becomes a margin of a fifth of the node's extent around it; 1.5 of a side becomes
  "direct neighbours are never given as summaries".
- Condition carried: all met: they are a program's checks on fixed data.
- Size carried: the field's: 20 %; 1.5; cost "acceptably small". In the kit: no tokens.
- Group: 9 (a); also 8 (its point 4: preconditions checked before every start).
- Competes with, depends on: depends on S7-2 and S7-4, whose failures these catch.
- Opened: `gadget2-springel2005/text.txt` 540 to 551. The rest account only.

### S7-6. One walk for a group of neighbours: the shared list, with its sizes
- From: `FIELD-TREE-barnes-hut.md`: A9-052. `ACC-P14`: P14-33. `ACC-P16`: P16-18, P16-19. `ACC-O6`: O6-10, O6-12.
- In the field: "neighboring bodies have similar interaction lists" (`text-treeguide.txt` line 52) [opened]. One
  scan of the tree keeps a list at each level; "the cost of this winnowing is spread over all bodies within" the
  cell (lines 58 to 71) [opened]. **The guide's account of the gain, in full:** codes "spend about half their time
  searching the tree ...; thus one might hope that a factor of two could be gained ... In practice, since the
  interaction lists so generated are not precisely tailor-made for individual bodies, they must be somewhat longer
  for a given accuracy. Thus to obtain the expected speed-up requires faster evaluation of interactions, achieved
  largely via tighter coding. Preliminary timing tests show that treecode is indeed about a factor of two faster
  than the BH86 code at a fixed level of accuracy"; it is "significantly more robust when presented with
  'perverse' mass distributions"; it "spends 90% to 95% of the time summing up interaction lists" (lines 73 to
  92) [opened]. **Barnes's 2026 form, with its sizes** (`barnes2026-treecode2/text.txt` lines 2240 to 2252 and
  2329 to 2385) [opened]: a group is a cell of at most N_share particles, N_share about 10^2; one scan finds what
  every member may use, a cell being opened if d < l/theta + delta + r_max (A1), r_max the group's radius. This
  "typically increases the number of particle-cell interactions computed by ~ 20 per cent, and the number of
  particle-particle interactions by a factor of a few". The particles that share a list average 0.28 N_share,
  "with little sensitivity" for N_share from 16 to 256. The total cost "has a broad minimum for intermediate
  values"; N_share about 64 "is a good choice" on one CPU, and "if the force summation is accelerated ..., the
  minimum CPU time will be reached for a larger" N_share. Speed: always faster for the spherical model; for the
  disc slower at theta above about 0.7. Accuracy: "about twice as accurate as the standard one" at any theta,
  from "better treatment of interactions on relatively short scales", the gain shrinking as theta grows. At equal
  accuracy the gain is "never much more than a factor of two" (P16-18, line 2515) [account]. **Its failure and
  the catch:** (A1) opens every cell within r_max of the group's centre; in "a steep, large-scale density
  gradient" this can "enclose an absurdly large number of particles"; the scan is aborted past a fixed list size
  (20,000 by default, "generous") and "simply processes the immediate descendents" of the group instead; aborts
  are likelier at small theta [opened]. The group test is one test for all members, from the group's boundary
  (P14-33) [account]. In the guide's code the list built at a level is inherited by everything below, and a
  subtree with nothing due is skipped (O6-10, O6-12) [account]. With S7-16's averaging the shared-list code is
  "consistently better" (P16-19) [account].
- In the kit: one prefix for all the places of an area (the record's 9 (a): "one walk per area gives the prefix
  that all places of the area share"; group 1's point 4).
- Law carried: the shared list is the tailor-made list times (1 + x), x about 0.2 for far items and a few for
  near ones, made by one walk in place of n. In the kit's cost: one prefix of L(1 + x) tokens written once and
  read n times from the cache costs w L(1 + x) + n r L(1 + x); n prefixes of L, each read fresh, cost n L. The
  shared one is cheaper when n > w(1 + x)/(1 - r(1 + x)) [mine]. N_share becomes the places per prefix; r_max the
  area's own spread on the map; the abort a cap on a prefix's tokens, at which the area is replaced by its
  children.
- Condition carried: "similar lists" becomes: the places of one area read nearly the same outside text. Not
  known; countable from past transcripts as the overlap of registered reads between places of one area (list e,
  2). "Summation accelerated, larger groups" becomes: the less a cached read weighs, the larger the area that
  pays. The guide's own caveat carries whole: the longer list is paid at every use, and the field's factor of two
  needed the summing made cheaper as well; in the kit the longer prefix is read at every request, so there is a
  gain in tokens only while r(1 + x) stays under 1.
- Size carried: the field's: 64 with a broad minimum; 0.28 N_share; +20 % far and a few times near; the cap at
  20,000; at most about 2 at equal accuracy; slower for flat systems at large theta. In the kit, for illustration
  only (w = 1.25 and r = 0.1 are numbers chosen to show the shape; Q3 is not measured): x = 0.2 gives n > 1.7;
  x = 1 gives n > 3.1; with r = 1 a shared prefix never pays in tokens.
- Group: 9 (a); 6 (its point 1 (a)); 1 (its point 4).
- Competes with, depends on: competes with a view per place (S7-4), with a new cut per variant (S7-16) and with
  the levels of S7-10. Group 4's variants over one prefix raise n.
- Opened: `text-treeguide.txt` 48 to 104; `barnes2026-treecode2/text.txt` 2240 to 2252 and 2329 to 2385.

### S7-8. The walk handed over as a flat list (threading)
- From: `FIELD-TREE-barnes-hut.md`: A9-055. `ACC-P16`: P16-5. `ACC-O6`: O6-1, O6-8.
- In the field: after the build "all that is needed for each internal node is the information which node would be
  the next one to look at in case the node needs to be opened, or alternatively, which is the next node in line";
  the eight child links are written over by these two and by the summary (`gadget2-springel2005/text.txt` lines
  462 to 468) [opened]. The walk is then a loop without a stack, on two links called More and Next (P16-5,
  Algorithm 1; O6-1, O6-8) [account], likened to a document whose page links "to a page which discusses the next
  topic" and optionally to "the present topic in more detail" (P16-5). **Its limit:** "Even with threading,
  scanning the tree is expensive ... these nodes are scattered in memory and are accessed in random order.
  Moreover, the sequence of operations is hard to predict, thwarting many of the optimizations attempted by
  modern compilers"; the remedy is S7-6's list, in which "everything is in a linear format" and fit for vector
  units, threads and special hardware (`barnes2026-treecode2/text.txt` lines 2241 to 2248) [opened].
- In the kit: the walk is done by a program and its result is a flat text in walk order. A model does not walk.
  Each summary carries the name under which its node is opened (More), and the order of the prefix is the order
  of Next.
- Law carried: the cost of reaching nodes one at a time in no foreseeable order. For a worker that is a model
  each opening is a request that reads its window again (R1), so a walk by a model costs about (nodes visited) x
  (window). The field gives no formula.
- Condition carried: met by choice.
- Size carried: the field's: half the time went to searching before, 90 to 95 % to summing after (S7-6). In the
  kit: Q6's ratio (13 to 39 tokens paid for each token taken in, measured on reading sessions) is the price of
  walking by requests [mine].
- Group: 9 (a), with R1.
- Competes with, depends on: depends on S7-6.
- Opened: `gadget2-springel2005/text.txt` 462 to 468; `barnes2026-treecode2/text.txt` 2240 to 2248.

### S7-9. Thin summaries at many nodes against thick summaries at few
- From: `FIELD-TREE-barnes-hut.md`: A9-051, A9-057, A9-068. `ACC-P14`: P14-22. `ACC-P16`: P16-2, P16-9, P16-22,
  P16-30, P16-48. `ACC-P17`: P17-62, P17-64.
- In the field: "Higher order typically allows larger cell-opening angles, i.e. for a desired accuracy fewer
  interactions need to be evaluated. This advantage is partially compensated by the increased complexity per
  evaluation and the higher tree construction and tree storage overhead, such that the performance as a function
  of multipole order forms a broad maximum, where the precise location of the optimum may depend sensitively on
  fine details of the software implementation" (`gadget2-springel2005/text.txt` lines 456 to 458) [opened]. The
  same page records three authors at three orders and this code going "deliberately ... back to monopole moments"
  for memory and for updates [opened]. **Costs:** a use costs p^4, or p^3 with reduced moments (P14-22); measured
  p^2.3 for p up to 10 (P16-22) [account]. **Laws:** error as theta^(3.3 +- 0.3) with quadrupoles and
  theta^(2.4 +- 0.3) without; time as theta^-2.5; so error as time^-1.4 (P16-9, with P16-6) [account]. Dropping
  quadrupoles: "the saving in computing time is relatively modest, while the additional errors incurred are quite
  large" (P16-2); the guide's sentence that quadrupoles improve accuracy "at a fairly modest computational cost"
  (A9-051) was not opened. With cost as p^2.3/theta^3 and each use aimed at one error, the cheapest angle is
  e^(-2.3/3) ~ 0.46, "independent of p" (P16-26, carried in S7-4). "maximal efficiency at given accuracy is
  obtained at a unique choice of (p, theta) ... low orders p are optimal for low accuracies, while high
  accuracies are most efficiently obtained with high orders, instead of an increasing number of interactions"
  (P16-48, line 712). At the best order "when reducing the error by a factor ten, the computational costs rise
  only by a factor ~ 1.5" (P16-30). "At theta ~ 1, the expansion order has little effect on the errors" (P16-25,
  carried in S7-4). Truncation: the error goes as alpha^P with alpha = 0.5469 in two dimensions, and "the global
  error is in most cases similar to the (worst case) local truncation error" (P17-62). In three dimensions the
  list grows from 27 to 189 and the terms from log(1/eps) to its square: the plain extension "performs quite
  poorly (especially at high accuracies)" (P17-64) [account].
- In the kit: the tokens in one summary (p) against the number of nodes opened (theta).
- Law carried: tokens of a prefix = (list per level x levels) x (tokens per summary) + the opened text; for a
  wanted share of misses there is one cheapest pair. Loose targets: thin summaries. Tight targets: thicker
  summaries, not more opening. This needs two curves the kit does not have: misses against the size of a summary,
  and misses against openness. No counterpart: the exponents.
- Condition carried: "near theta = 1 the order has little effect" becomes: where nodes are used close to their
  border a thicker summary does not help and only opening does. The broad maximum carries as it stands: in the
  field the best order moved with details of the code, and three authors stood at three orders.
- Size carried: the field's: 1.5 times the cost for a tenth of the error at the best order; cheapest angle 0.46.
  In the kit: none. To be measured (list e, 6).
- Group: 9 (a).
- Competes with, depends on: competes with S7-2 and S7-4 (more opening) and with S7-16 (repeats); depends on
  S7-3.
- Opened: `gadget2-springel2005/text.txt` 454 to 459. The rest account only.

### S7-13. A part with another law of distance gets a method of its own
- From: `FIELD-TREE-barnes-hut.md`: A9-060, A9-062, A9-063, A9-070. `ACC-P14`: P14-1, P14-2, P14-3. `ACC-P15`:
  P15-24, P15-29. `ACC-P17`: P17-9, P17-39, P17-40, P17-41, P17-44, P17-47, P17-49, P17-50, P17-77, P17-78.
- In the field: "Lots of problems can be partitioned as: A 'coarse' problem that captures long-range effects; A
  'fine' problem that handles local effects" (P17-78) [account]. **The forms.** The far force on a mesh costs as
  N and is blind below "a few mesh spacings" (P14-2, P17-47; "excellent agreement on large scales, but not on
  small scales", P15-29). The near part summed directly: under strong clustering it slows "significantly ... to
  O(N^2)" (P17-50; P14-3). The far part on a long step for all and the near part on short steps of its own
  (A9-060, A9-070) [account]. A correction that is "negligibly small" near and large far: done inside the main
  walk it led "to roughly a doubling of the computational cost"; it is now done "in a separate tree walk", opened
  coarsely where it is small (`gadget2-springel2005/text.txt` lines 577 to 581) [opened]. The same tree answers
  another question under another test: for neighbour search a node is opened on "any geometric overlap" with the
  search region, and each node stores "the maximum SPH smoothing length occuring among all particles represented
  by the node" so that no pair is lost (lines 554 to 560) [opened]. **By regime:** exact sums for N under a few
  times 10^4 or where exactness is the point: about 1 s per force evaluation at N = 10^4 and "more than a week"
  at 10^7 on one core (P17-39; P14-1), and in parallel "load imbalances may saturate the gain" (P17-44); a
  statistical description where relaxation is slow, 6N + 1 dimensions to 6 + 1 (P17-41); a fitted basis, the most
  accurate at fixed resources "provided that the set of basis function is appropriately selected. This limits in
  practice a general application" (P17-49); "the most appropriate technique to use depends on the specific
  context" (P17-40) [account]. Where the kernel dies off fast no tree is used: one even mesh and the nearest
  (2n + 1)^2 boxes, error about e^(-n^2/4); it "performs worst when sources are uniformly distributed" (P17-9).
  Two methods in sequence, handed over at the point where the first stops being valid (P15-24) [account].
- In the kit: text whose bearing does not fall with distance (conventions, build rules, the request) does not go
  through the opening rule; it has a pass and a place of its own, the root of the prefix. And the reverse: one
  even, coarse page of the whole codebase serves the far part for every place at one cost.
- Law carried: a part with another law of distance that is handled inside the main rule doubles the cost; apart,
  it is opened only where it is large. The coarse page's limit: nothing finer than a few of its cells can be read
  from it. The near part grows toward the square where the code is clumped (a hub next to everything): there the
  near list itself needs the tree.
- Condition carried: a program can tell the two kinds of text apart (rule files, configuration, the request):
  met. Clumping is counted from the map (items with very many users).
- Size carried: the field's: a doubling avoided. In the kit: none.
- Group: 9 (a) (the record's "own pass") and 6 (point 1 (a): the root).
- Competes with, depends on: competes with S7-1 for the far part.
- Opened: `gadget2-springel2005/text.txt` 553 to 560 and 571 to 581. The rest account only.

### S7-20. Keeping by temperature: the Five Minute Rule
- From: `FIELD-TREE-database.md`: A9-038. `ACC-P19`: P19-1, P19-10.
- In the field: data of size S read at H pages a second costs the dearer of its disk space and its disk arms; in
  memory it costs memory: COST-TOT = min(max(S COSTd, H COSTP), S COSTm + S COSTd). Temperature is H/S; freezing
  at COSTd/COSTP and boiling at T_b = COSTm/COSTP; a page earns its place in memory if it is read again within
  tau = 1/(page size x T_b) (P19-1) [account]. The interval is a ratio of prices and moved with them: five
  minutes when stated in 1987; "an interarrival time ... of about 100 seconds" for a 4 Kbyte page in 1993 (LK
  lines 440 to 441) [opened]; 62.5 s at the prices of 1995 (P19-1). "The temperature that is relevant involves
  the actual disk access rate, not the logical insert rate": batching cools data (P19-1, P19-10). A planner's own
  weights, memory 400 times faster than disk a tuple, come with the warning "that there is no well-defined method
  for determining ideal values for these constants" (N16 lines 91 to 93) [opened].
- In the kit: Q4's lapse, and which prefixes are kept alive.
- Law carried: a prefix of P tokens kept alive costs r P for each interval T_L (one hit); let go, it costs w P at
  its next use. Keeping it alive pays when its next real use comes within tau* = T_L x w/r [mine]. Three
  temperatures of text: in a live prefix (r a read); prepared by a program and not cached (1 or w at use); not
  prepared, found by a model's reading (Q6's 13 to 39 tokens for each token taken in).
- Condition carried: needs w and r (Q3), and that a hit renews the entry (Q4: read, not exercised). The rule is a
  ratio of prices, which in its own field moved five-fold in eight years.
- Size carried: for illustration (numbers chosen): w/r = 12.5 and T_L = 5 minutes give tau* = 62 minutes. With r
  near 1, tau* is near T_L and nothing is worth keeping alive without real use.
- Group: 9 (b); the record's section 5, row 2.
- Competes with, depends on: depends on Q3. Feeds S7-21 (the length of history kept) and S7-23.
- Opened: LK 438 to 444; N16 91 to 93. The rest account only.

### S7-21. Frequent from rare: the last use but one; and the future where it is known
- From: `FIELD-TREE-database.md`: A9-023, A9-024, A9-025, A9-026, A9-039, A9-040, A9-041.
- In the field: a policy that looks at the last use keeps what was used once. LRU-K drops the page whose K-th
  last use is oldest; with K = 2 this is a measured interval between uses. Two constants. (i) Uses within a
  correlated period count as one: for those "we do not want to penalize or credit the page" (LK lines 399 to 404)
  [opened]; the old account's "about 5 s" was not found at the places opened and is not carried. (ii) History is
  kept for pages no longer held: "about twice" the Five Minute interval, "about 200 seconds ... a reasonable rule
  of thumb", to be raised where more memory is given (LK lines 440 to 446) [opened]. **Law:** its expected cost
  "with m memory buffers is less than that resulting from any other algorithm acting with m-1 buffers" (LK line
  618) [opened], for independent uses of fixed chance. **Sizes:** "LRU-1 requires approximately 140 pages ..., and
  so 2.3 = 140/60"; on a bank's trace "only about 1400 pages satisfy the criterion of the Five Minute Rule", and
  LRU-2 holds them "at a memory cost of only two thirds" of plain LRU's (LK lines 744 and 868 to 871) [opened].
  K above 2 adapts more slowly; the policy that knows the future (MIN) bounds every other (A9-026, A9-039)
  [account].
- In the kit: which prefixes stay loaded, and which entries a record keeps.
- Law carried: the prefix to drop is the one whose last use but one, by distinct places, is oldest; several
  requests of one place's attempts count as one use; the history of a lapsed prefix is kept for 2 tau* (S7-20).
  And where the future is known the bound itself applies: with the round's places fixed at its start (group 2,
  point 5) the ledger holds the coming uses of every prefix, so the one to drop is the one whose next queued use
  is farthest off [mine].
- Condition carried: independent uses: inside a round the kit knows more than the law assumes (the queue); across
  jobs it is not known.
- Size carried: the field's: 2.3 times; two thirds. In the kit: by replaying a past job's uses of prefixes, which
  is an estimate and not a test (list e, 4).
- Group: 9 (b).
- Competes with, depends on: competes with the record's allocation law (9 (b), from the immune field) and with
  S7-22 (list d, 8).
- Opened: LK 399 to 404, 438 to 446, 618, 744, 868 to 871.

### S7-22. The split between recent and frequent, moved by what was dropped
- From: `FIELD-TREE-database.md`: A9-027, A9-028, A9-029, A9-030.
- In the field: the directory holds twice the cache: pages seen once lately and pages seen twice or more; the
  cache holds the newest of each, and the rest are remembered without their data ("ghost" entries, ARC line 1224)
  [opened]. A request for a ghost of the first kind raises the share of the first kind by max(1, |B2|/|B1|); for
  a ghost of the second kind lowers it by max(1, |B1|/|B2|) (A9-027) [account]. A page reaches the frequent part
  only on a second request, so the policy "is scan-resistant: it allows one-time se[quential requests]" to pass
  without flushing it (ARC lines 78 and 291) [opened]; the share does "a 'random walk'" (line 211) [opened].
  **Why it adapts:** a fixed setting of LRU-2 that is best at one size is worst at another: 0.87 % against
  4.07 % with 1,024 pages, 15.95 % against 9.03 % with 32,768 (ARC Table II, lines 575 to 615) [opened]. **Size:**
  with 1,048,576 pages on a trace that mixes scans with random reads: LRU 9.19 %, MQ 14.96 %, 2Q 17.88 %, ARC
  20.00 % (lines 4157 to 4160; the table is run together in the copy and the columns are read by their order)
  [opened]. Not: on steady loads it stays a little under the best fixed split, and there is no proof that it
  settles (A9-030) [account].
- In the kit: a fixed number of live prefixes, split between those used by one place so far and those used by
  several. The ledger remembers the prefixes it dropped, and a request for one of them moves the split. A job
  that touches every area once (a rename across the codebase) is the scan: it does not push out the areas in
  steady use.
- Law carried: as stated; the cache size becomes the number of live prefixes the meter carries.
- Condition carried: the same thing asked for again within two caches' worth of requests: met inside a job;
  broken across jobs once the code has changed, since the prefix is then another text.
- Size carried: the field's: 2.2 times plain LRU and 12 % over the best of the tuned fixed policies at that size
  [mine, from the table's row]. In the kit: by replay (list e, 4).
- Group: 9 (b).
- Competes with, depends on: competes with S7-21 and the record's allocation law (list d, 8).
- Opened: ARC lines 78, 211, 291, 575 to 615, 1224, 4154 to 4160.

### S7-23. The working set, admission, thrashing
- From: `FIELD-TREE-database.md`: A9-031, A9-032, A9-033, A9-034, A9-035, A9-036, A9-042.
- In the field: the working set is the pages a process used in the last tau of its own time; its size rises with
  tau and is "concave downward" (WS line 285) [opened]. A page whose interval between uses is just over tau is in
  memory tau/(tau + 2T) of the time, T the time of a transfer: "should we wish to limit the drop to 50 percent,
  we should have to choose tau >= 2T" (WS lines 436 to 447; the signs are damaged in the copy and read from the
  sentence) [opened]. **Admission:** "a program will not be run unless there is space in memory for its working
  set" (line 520) [opened]. **Overcommitted:** "This phenomenon, known as 'thrashing,' can easily result in a
  large number of programs stalled in the page-wait state" (line 791) [opened]. "Paging is no substitute for real
  core" (line 208) [opened]. Loading ahead "could be futile" (lines 116 and 524) [opened]. A timer on each frame
  or sampled use bits find the set (A9-033) [account].
- In the kit: the record's 9 (b) has the sentence on admission. What is added: the law of tau, and what thrashing
  is on the meter.
- Law carried: tau becomes the lapse T_L, which the platform sets; T the time to write a prefix again. In time,
  tau >= 2T holds by two orders. The form that binds is in requests: the job's working set is the prefixes that
  get a hit within T_L; with p slots and t seconds a request at most p T_L/t requests fall in one lapse, so no
  more than that many prefixes can be kept alive by real work, and an area's prefix stays alive only while one
  of its places is served in each T_L [mine]. Past that, prefixes lapse and are written again, and the meter goes
  on writes to the cache: the page-wait state.
- Condition carried: met as arithmetic once Q4 is exercised.
- Size carried: for illustration (numbers chosen): p = 4, t = 30 s and T_L = 300 s give 40 requests a lapse:
  fewer than 40 live prefixes if each is read once, and 4 if each is to serve ten requests.
- Group: 9 (b); also 5 (its point 7: stop starting first).
- Competes with, depends on: competes with group 2's "load every named area ahead" (section 5, row 2). Depends on
  Q4.
- Opened: WS lines 116, 208, 285, 436 to 447, 520, 524, 791.

### S7-29. One tree, four functions: what a summary has to guarantee
- From: `ACC-P19`: P19-40, P19-41.
- In the field ([account]): these trees are one tree of pairs (a predicate, a pointer), the predicate true of
  everything under the pointer. Four functions make an instance: Consistent(entry, query), "true if an object
  satisfying query might be found under entry"; Union(entries), a predicate that holds for all of them;
  Penalty, the cost of putting one entry under another; PickSplit. A search follows every pointer whose
  Consistent is true. Keys may be squeezed with loss so long as the predicate still holds for all below; control
  of concurrent use and recovery are written once for all instances.
- In the kit: the record's 9 (a) stated as requirements on a summary: it is a predicate true of all under its
  node; the opening test may wrongly say "might be here" and may never wrongly say "not here"; a parent's summary
  is the Union of its children's.
- Law carried: no numbers. The two requirements are the conditions under which a walk by summaries misses
  nothing.
- Condition carried: met by a list made by a program that over-reports; not guaranteed for a summary written by a
  model, which can leave something out.
- Size carried: none.
- Group: 9 (a).
- Competes with, depends on: depends on S7-7 (Union is its bottom-up rule) and S7-14 (the one-sided test).
- Opened: account only.

### S8a-17. The base fold: contact falls as a power of the distance along the thread, and the power tells how the scales share
- From: `FIELD-TREE-chromatin.md`: A9-084 (CR-E, lines 59 to 64), A9-085 (CR-E, lines 64 to 66), A9-088 (CH1, line
  80). `ACC-P18`: P18-31 (lines 214 to 240), P18-41 (lines 153 to 169).
- In the field: where strands cannot pass through one another, a chain mixes "exceedingly" slowly and stays in "a
  non-equilibrium and long-lived hierarchically organized and unknotted, state", in which "continuous regions of the
  chromosome form compact spatial blobs", "at the scale below ~10 Mb". **Law:** "P(s)~s^−a" for contact and
  "R(s)∼s^v" for distance in space; "Interphase animal chromosomes typically yield a≈1-1.2 and v≈0.25-0.3, for
  s≈0.5-10Mb"; with the loop motor removed "P(s)~s−1.1 scaling from 10 Kb to 10Mb"; a chain free of the constraint
  gives "a≈1.5 and v≈0.5" (`dekker-mirny-2024` lines 342 to 351, 373 to 383) [opened; the decimal points of lines
  349 to 351 are damaged and are read by lines 375 and 379]. Dynamics: "a displacement of ~1 micron during ~24h";
  "about 40 minutes for a chromosomal region of 0.5 Mb to sample its conformations", while a region of about 2 Mb
  "didn't equilibrate in 40 minutes"; the measured exponent of motion, 0.35 to 0.5, is "hard to reconcile" with the
  0.2 to 0.4 this state should give; and "It remains to be seen whether such ... folding and chromosomal territories
  have any specific functional roles or simply represent a memory of the unentangled telophase state" (lines 353 to
  354, 388 to 404) [opened]. From the course notes: "A strong diagonal ... indicates that regions that are close
  together in 1D are also likely to interact in 3D" (P18-31); "the frequency decays with the inverse of the
  distance", put with the question "But is this true?", and a chain that bends freely beyond about 150 base pairs
  (P18-41) [account; the opened text answers the question with a between 1 and 1.2]. The old account's round-2
  figures (one cell in 100 at 100 kb; one in 1,000 to 10,000 at 1 Mb) come from texts that are not in this round's
  folder: looked for, not found, not carried.
- In the kit: how a worker's need for another place falls with the distance between the two along an ordering of the
  code (tokens along the file tree, or steps on the map). As a rule: the need falls as a power of the distance, and
  the power is measured, not assumed.
- Law carried: P(s) = K s^(-a). The share of all needs that falls between s and 2s goes as s^(1-a) [mine]. At a = 1
  every doubling of distance holds an equal share; at a = 1.5 each doubling holds 0.71 of the one before. For a tree
  over the code with fan-out b the share at level k goes as b^(k(1-a)). The field's two values are reference
  points: an order kept from a compact start and never mixed gives a near 1; a free chain gives 1.5.
- Condition carried: strands that cannot pass through each other: no counterpart; code can be moved anywhere, so the
  kit's power is whatever the code's history left. The law's range, below about 10 Mb, is the
  field's. The field's own caution carries: a contact is not a working interaction (S8a-19, S8a-24).
- Size carried: for illustration at b = 8: a = 1.1 gives each level up 0.81 of the level below; a = 1.5 gives 0.35
  [mine]. The power for code is the record's measurement 14 with a fit added (list e, 2).
- Group: 9 (d).
- Competes with, depends on: the record's group 9 (a) (a node opened by its estimated error) and S7-1, which notes
  that no entry gives a power law of need against distance for code: this field has one for its own thread, with
  two reference values; S8a-19; S8a-24.
- Opened: `tree\chromatin\dekker-mirny-2024\text.txt` lines 340 to 406.

### S8a-18. Packing by levels: a first level that takes any content at an even spacing; the middle levels are not fixed structures
- From: `ACC-P18`: P18-17 (lines 291 to 306, 487 to 493, 657 to 658), P18-21 (lines 485 to 520, 541 to 543), P18-22
  (lines 522 to 526, 672 to 673), P18-23 (lines 536 to 547, 599), P18-28 (lines 45 to 88), P18-29 (lines 49 to 55,
  124 to 127, 239 to 240), P18-37 (lines 1 to 5, 47 to 69), P18-48 (lines 264 to 305), P18-49 (lines 307 to 313).
- In the field: 2 m of thread in a nucleus about 6 micrometres across (P18-37); "a length-to-width ratio of more
  than 10 million to 1" (P18-17); "20 km of 20 μm thick thread in something the size of a tennis ball" (P18-28).
  First level: about 146 or 147 base pairs wound 1.65 or 1.67 times round a core of eight proteins, with a linker
  of about 50 base pairs (another text has about 80); the cores "can bind to virtually any sequence" (P18-21,
  P18-28, P18-48). Tails reach from one bead to the next, and marks on them change the fold above (P18-22). Second
  level: a coil of 30 nm seen in extracted material, which has "not yet been confirmed in vivo"; "the intermediate
  structures of DNA are not yet well characterized" (P18-23, P18-28). Above: units of about 1 Mb; each chromosome
  in its own territory, with "far more intra-chromosomal rather than inter-chromosomal interactions" (P18-23,
  P18-29). With the beads taken off, the thread loops out from a scaffold along the axis (P18-49) [account]. No law
  is stated. Conditions: the levels were found in extracted material; two of the texts' summaries are marked on the
  page as written by a language model, and figures from them are marked in the account.
- In the kit: the cutting and packing of the code or the record into what a worker is given. As a rule: the first
  level is a unit that takes any content at an even spacing and leaves a short open stretch between units.
- Law carried: none; the texts state none. What carries with its sizes is the make-up: a first level that is
  regular and blind to content (the record's group 1: "a rule that cuts without reading the content"); a top level
  that is firm (each thread apart from the others); and between them no fixed structure, only the odds of S8a-17,
  S8a-19 and S8a-22.
- Condition carried: a unit that binds anything: a program's cut does. The field's first level leaves the content
  readable only after unwinding; the record's summaries are made to be read as they are: no counterpart there.
- Size carried: of each repeat about three quarters is wound and a quarter open (146 of 196), or about two thirds
  by the other text's linker (147 of 227) [mine].
- Group: 9 (d) (touches 1).
- Competes with, depends on: S7's group on the shape of the tree over the code; S8a-21 (the same thread cut into a
  gapless row of loops); the record's group 1, point 2.
- Opened: account only.

### S8a-19. A border made by contact added inside it, not by a wall
- From: `FIELD-TREE-chromatin.md`: A9-078 (CR-B, lines 38 to 43), A9-090 (CH3, line 82), A9-091 (CH4, line 83).
  `ACC-P18`: P18-2 (lines 77 to 116), P18-4 (lines 136 to 153, 281 to 286), P18-5 (lines 155 to 162), P18-6 (lines
  164 to 172), P18-38 (lines 72 to 89).
- In the field: "By forming ∼100–200 kb loops, extrusion ... increases the contact frequency between all regions on
  the same chromosome", most "for loci separated by <3 Mb"; "Because loops are unlikely to get formed across TAD
  borders (depending on the permeability of CTCF barriers ...), the contact frequency within TADs is increased more
  than between TADs". The raised contact inside a domain "is caused by different positions of individual extruded
  loops in different cells and at different times, rather than caused by a fixed loop between two CTCF borders.
  Simulations show that a fixed loop does not increase contact frequency within a loop interior, nor insulates"
  (`mirny-dekker-2021` lines 206 to 216) [opened]. Sizes: "around 2–4-fold" more contact inside than between
  neighbouring domains (P18-2) [account]; the old account has two to three times from the 2021 text, a phrase
  looked for at the lines opened and not found there. The two ends of a "loop" seen in the map are "in detectable
  proximity (<200–300 nm) in merely 10% of cells" (line 173) [opened]; two barrier sites 0.5 Mb apart "form a
  stable interaction only about once per day" (`dekker-mirny-2024` line 402) [opened]. In single cells there are
  "widespread 'violations'" of the borders, which are the base contacts that the motor "does little to prevent"
  (P18-4). Barriers stop a motor coming from one side only, and let some through; that alone gives stripes, corner
  peaks and "the often-noted nested appearance ... without hierarchical spatial folding" (P18-5). What does not
  make a domain, each with its counterexample: attraction between kinds (it must also give a pattern far from the
  diagonal); a bond between the two border sites (a stable loop, no gain inside); borders that are stiffer or
  thicker (no insulation beyond their own size) (P18-6). Domains and the groups by kind "span comparable length
  scales, overlap, and coexist" (P18-2); they line up with one-dimensional marks (P18-38) [account]. The old
  account's round-2 figures for A9-090 and A9-091 (75.9 % of borders kept between two species; 2 or 370 genes
  changed on sudden loss; a loop cutting outside contact by about 30 %) were not opened and are not carried.
- In the kit: the border of a box, as it shows in what workers read. As a rule: a border is the edge of where a walk
  that assembles a worker's view adds reads; reads across it are fewer, not none.
- Law carried: reads(i, j) = base(s) + added(i, j), where the added part crosses a barrier only by the barrier's
  leak q; inside over across = (base + added) / (base + q added) [mine: the field's account written as a sum]. The
  record's 9 (d) has the border as odds and the ratio as a thing to measure; this gives how such a border is made,
  what does not make one, and that a table summed over runs shows a border which single runs cross often.
- Condition carried: a walk with turnover that stops at marked points from one side (S8a-20): a choice. That a
  nested look in the table needs no tree: carries as a caution on reading the table.
- Size carried: with q small, the field's 2 to 4 means the added part is 1 to 3 times the base [mine]. The ratio for
  code is the record's measurement 14, after the correction of S8a-24.
- Group: 9 (d).
- Competes with, depends on: the record's group 1 (fixed borders with a margin; a read across a border as "the
  measure of whether the margin was wide enough"): a border of this kind leaves the base reads across it standing
  (list c); S8a-20; S8a-22 (the other organiser, on the same scales).
- Opened: `tree\chromatin\mirny-dekker-2021\text.txt` lines 165 to 232; `tree\chromatin\dekker-mirny-2024\text.txt`
  lines 340 to 406.

### S8a-20. The scanner: a walker that takes in the thread from where it lands until it lets go or is stopped; reach is speed times stay
- From: `FIELD-TREE-chromatin.md`: A9-077 (CR-B, lines 34 to 38), A9-079 (CR-B, lines 43 to 44), A9-080 (CR-B, lines
  44 to 45), A9-081 (CR-B, lines 45 to 46). `ACC-P18`: P18-3 (lines 126 to 134), P18-7 (lines 174 to 184, 545 to
  551), P18-10 (lines 211 to 217), P18-39 (lines 92 to 111).
- In the field: "a molecular motor binds the chromatin fiber ... and reels it in from one or both sides forming a
  progressively larger loop" (`mirny-dekker-2021` line 182) [opened]; when it lets go, "the loop is left to
  diffusively fall apart" (P18-3). **Sizes:** "loop extrusion is fast: ~1–3 Kb/sec", on bare DNA and "in live
  cells"; "forces of 0.1-1pN suffice to stop extrusion"; it is blocked by other machines on the thread and by one
  protein that stops it from one side; "~50% of chromatin is located in extruded loops at any moment"; single
  barriers "are permeable and loops that bridge two CTCF sites are rare and transient" (`dekker-mirny-2024` lines
  274 to 289) [opened]. The motor "exchanges every 5–20 min"; loops of "∼100–200 kb" are inferred from the contact
  curve and "have not been directly observed in vivo"; contact is raised most below 3 Mb; stripes run "up to ∼1–3
  Mb" (`mirny-dekker-2021` lines 165 to 167, 206 to 212) [opened]. Two texts differ on speed: the 2019 review has
  "~10–50 kb/min" (P18-7) [account], the 2024 text 1 to 3 kb a second, which is 60 to 180 kb a minute; bacteria 25
  to 50 kb a minute in one and about 1 kb a second in the other [opened]. **Law:** a loop grows at the speed for
  as long as the motor stays, so its reach is at most speed times stay: 50 to 1,000 kb on the 2019 figures, 300 to
  3,600 kb on the 2024 ones, against the inferred 100 to 200 kb [mine]; what ends a loop sooner is named by the
  texts: barriers, other machines, other motors. **When two motors meet** "they can block each other ..., one
  triggering unloading of the other ..., or they can bypass each other and thus forming more complex overlapping
  loops" (`dekker-mirny-2024` lines 292 to 295) [opened]. **What it is for:** "the dynamic process of extrusion ...
  can be more important than the loops it produces"; it brings distant elements together "more reliably than 3D
  search alone because it acts strictly in cis"; contacts "can be controlled by placing CTCF barriers between
  elements that should not interact"; a motor held on one side "can continue reeling DNA in on the other side, thus
  scanning long genomic regions", so that one place meets many in turn and one is chosen; barriers "can direct
  scanning in a particular direction", which attraction and search in space cannot (`mirny-dekker-2021` lines 223
  to 232) [opened]. It is needed for the answer to a new signal: the motor "is necessary for the expression of
  inducible genes" and has "limited effects on steady-state transcription" (P18-10) [account; the old account's
  wording "dispensable for the maintenance" was looked for at the lines opened and not found there]. A loop brings
  a far switch to its gene, and the anchors of loops that differ between cell types are often at the genes that
  differ (P18-39). Conditions: single loops cannot be told from other contacts in one cell; the molecular working
  "remains enigmatic".
- In the kit: a walk that starts at a place and takes in the code on both sides of it, to assemble what a worker
  sees or to find the partner of a place. As rules: its reach is its rate times its stay, less what stops it; a
  stop acts on a walk coming from one side; two walks that meet block, pass, or one ends the other.
- Law carried: reach is at most rate times stay, in tokens or map nodes [mine: speed as the rate of intake, the stay
  as the walk's budget]. The three outcomes of a meeting carry as three makes of view: blocked walks give
  consecutive pieces with a common edge; passing walks give overlapping views; unloading leaves one view. The
  record's 9 (d) has the scanning and its use for the new; added here are the reach with what bounds it, the
  meeting rules, and "strictly in cis": a walk along the thread meets only what the structure connects, which is
  the stated reason it is more reliable than search in space.
- Condition carried: stops placed on the map, acting from one side: a choice of the kit. Paid for when the need is
  new: carries with the record's 9 (f) (what is planned and what has become habit). The stall force has no
  counterpart.
- Size carried: the field's speed, stay, loop size and the half of the thread in loops are its own. For the kit the
  rate and the budget of a walk are not measured; the misses of a view made so are a measurement (list e, 6).
- Group: 9 (d) (touches 9 (a)).
- Competes with, depends on: the record's 9 (a) (a view made by opening nodes of a tree of summaries by a rule of
  error) and 9 (c) (finding like cases by tags, a search in space): list d, 6; S8a-19 (the border such a walk
  makes); S8a-21; S8a-22 (which it blurs).
- Opened: `tree\chromatin\mirny-dekker-2021\text.txt` lines 165 to 232; `tree\chromatin\dekker-mirny-2024\text.txt`
  lines 262 to 301.

### S8a-21. One mechanism, two states, one setting: passing loops for reading, a row of loops without gaps for moving
- From: `FIELD-TREE-chromatin.md`: A9-083 (CR-D, lines 53 to 57). `ACC-P18`: P18-8 (lines 186 to 191), P18-9 (lines
  195 to 209, 589 to 591), P18-35 (lines 356 to 366, 433 to 442).
- In the field: "the residence time of condensin II on chromatin is much longer ..., leading to more stable
  extruded loops. Tightly packed arrays of stable loops lead to rod-shaped mitotic chromosomes"; the other motor's
  "more transient" loops "and their lower density along the chromosome" give an open chromosome in which the
  grouping by kind can form again; with the unloading factor removed, resting chromosomes "form so-called
  vermicelli chromosomes that resemble prophase threads", so "similar mechanisms are at play in interphase and
  mitosis but ... implemented in quantitatively different ways"; one cell type lowers the unloading factor to get
  "larger and more stable loops genome-wide" for contacts across "the 2.8-Mb-long" stretch (`mirny-dekker-2021`
  lines 395 to 405, 442 to 445) [opened]. **Sizes:** "a gapless array of consecutive loops, achieving ~1000-fold
  lengthwise compaction"; loops grow through the entry into division, then loops inside loops; the groups by kind
  and the domains are lost on the way (P18-9) [account]. The pattern of kinds is gone in "<15 min" and returns over
  "∼2–4 h" (`mirny-dekker-2021` lines 98 to 99) [opened]. A requirement from theory: such compaction "requires
  two-sided extrusion" (P18-8) [account]; motors are "either one-sided or two-sided" (`dekker-mirny-2024` line 275)
  [opened]. In the packed state the fold is "a locus and tissue-independent folding state"; shapes special to a
  cell type are "almost entirely limited to interphase"; after division about 30 % of the edge domains lie at the
  edge and which ones is "stochastically inherited" (P18-35); in the dense state the loops are at no repeatable
  place (A9-083) [account]. Conditions: the two-sided requirement is one preprint's result; whether grouping by
  kind is switched off at division or only overridden "is not known".
- In the kit: two states of one store of code or record. Reading: views made by passing walks, borders at marked
  places, groups by kind present. Moving: the whole taken up in consecutive pieces with no gaps, at no particular
  places, with every order special to the job gone. As a rule: one setting, how long a walker stays, moves the
  store from one state to the other.
- Law carried: cover without gaps needs walkers that extend to both sides and stay long. The cost of the switch
  carries in its direction: what the reading state holds is lost in minutes and regained in hours, 8 to 16 times
  longer [mine: 2 to 4 h over 15 min]. The kit has the same direction by another cause: a cached prefix lapses
  five minutes after its last hit (Q4) and is regained by writing it again (Q3) [mine]. The moving state's nearest
  counterpart is the record's cut by rule into consecutive pieces (group 1).
- Condition carried: in the field the gapless pieces lie at arbitrary places because nothing reads the thread in
  that state. The record's cut by rule is read by workers: that condition is broken, and S8a-19 says what follows
  (reads across an arbitrary border stay at the base rate). One mechanism for both states is the field's economy,
  not a requirement.
- Size carried: about 1,000-fold in length; under 15 minutes to lose and 2 to 4 hours to regain; a change of stay
  alone reaching 2.8 Mb. For the kit the cost of writing prefixes again after a new cut is a measurement (list e,
  8).
- Group: 9 (d) (touches 1).
- Competes with, depends on: the record's group 1, point 2 (the cut by fixed borders into more pieces than slots):
  list d, 7; S8a-20; S8a-22.
- Opened: `tree\chromatin\mirny-dekker-2021\text.txt` lines 76 to 101 and 390 to 446;
  `tree\chromatin\dekker-mirny-2024\text.txt` lines 262 to 301.

### S8a-22. Grouping by kind: like meets like wherever it lies; a weak pull is enough, a short block does not hold, and the scanner blurs it
- From: `FIELD-TREE-chromatin.md`: A9-076 (CR-A, lines 23 to 32), A9-082 (CR-C, lines 48 to 51), A9-087 (CR-G, lines
  72 to 74), A9-089 (CH2, line 81), A9-095 (CH8, line 87), A9-099 (CH12, line 91), A9-100 (CH13, line 92).
  `ACC-P18`: P18-11 (lines 221 to 234), P18-13 (lines 240 to 242), P18-14 (lines 244 to 251), P18-45 (lines 306 to
  320).
- In the field: "active and open chromatin interacts with other active and open loci, along the same chromosome
  (cis), and between chromosomes (trans). Similarly, inactive loci interact with each other". **Law:** "a
  phenomenon of microphase separation i.e. ... a polymer ... made of blocks of A and B monomers (or more types)
  forms spatially separated domains, sizes of which depend on the sizes of blocks in the sequence"; the pull is
  mostly among the closed kind, "affinities between euchromatic regions being much weaker" (`dekker-mirny-2024`
  lines 183 to 213) [opened]; "Even weak attraction between monomers of the same type is sufficient" (P18-11).
  **Sizes:** squares of "∼0.1–2 Mb"; sub-kinds "as small as several kilobases"; the grouping holds "even when
  chromatin is fragmented to an average size of 10–20 kilobases", and below 6 kilobases the pieces "dissociate
  within tens of minutes", the closed kind more slowly; there are more kinds than two, "not necessarily
  universally present", each with "a characteristic combination" of marks (lines 187 to 220; `mirny-dekker-2021`
  line 97) [opened]; one silent kind is "almost universally marked by four of the 53 mapped proteins" (P18-45). It
  is slow, "as [it] involve[s] all nuclear chromatin", and in fast-dividing cells partly set by where things lie
  after division (P18-13). It cannot be steered: such contacts "can be hardly controlled by insulators or
  established in a specific direction" (`mirny-dekker-2021` lines 230 to 231) [opened]. **The two organisers pull
  against each other:** with the motor removed the grouping "gets stronger and finer, and better follows patterns
  of histone modifications"; "Longer compartment regions got split into shorter regions"; a longer stay of the
  motor weakens it; "short compartmental regions are more sensitive to extrusion than long ones"; the cause is
  "not owing to loops per se, but rather owing to the active process of extrusion that 'stirs' and mixes" (lines
  80, 329 to 346) [opened]; the effect is strongest "on short (<100Kb)" stretches and holds "irrespective of
  extrusion barriers" (P18-14) [account]. A stretch's kind is one number, best predicted from the marks along the
  thread where the motor is absent (A9-099); stopping the reading of genes "has only minor effects" on the fold
  (A9-087, A9-100) [account, not opened]. Conditions: the molecules that make the pull "are not known in detail";
  whether grouping drives activity or follows it is open in both reviews. The old account's "in each cell a
  different configuration" and its round-2 figures for A9-089 were not opened.
- In the kit: a second way of putting places together, by kind, wherever they lie in the tree. As rules: places of
  one kind are given what their kind shares; the pull may be weak; a group below a certain size does not hold; the
  grouping cannot pick one partner or take a direction.
- Law carried: the sizes of groups follow the sizes of the runs of one kind in the ordering. The competition
  carries with its size relation: where a walk (S8a-20) and a grouping by kind both act, the groups shorter than
  the walk's reach are the ones washed out, the more the longer the walk stays. **One thing has no direct
  counterpart:** in the field the two organisers overlap on the same scales (S8a-19); the kit's cache is by exact
  prefix (Q4), so a request has one chain of prefix, and a place can have its neighbourhood's text and its kind's
  text both cached only if one lies inside the other [mine]. For the kit's own threshold of a group that pays:
  from S8a-2, P (w + n r) is below n P when n is above w / (1 - r) [mine]; that is a count of members, where the
  field's threshold is a length.
- Condition carried: kinds marked on the thread itself: in the kit a program would have to mark them (the field
  needs few marks for a kind: four of 53). Not driven by current use: carries as the field states it.
- Size carried: the field's 6 against 10 to 20 kilobases is 30 against 50 to 100 of its repeating units of about
  200 base pairs [mine, with S8a-18's unit]; no counterpart. For illustration with r = 0.1 and w = 1.25 (not
  measured), a shared prefix pays from two members up [mine].
- Group: 9 (d) (touches 6 and 9 (c)).
- Competes with, depends on: S8a-19 and S8a-20 for the same place, what a place shares its prefix with (list d, 1);
  the record's group 6, point 1 (a) (one tree of prefixes) and 9 (c) (tags that keep likeness); S8a-23.
- Opened: `tree\chromatin\dekker-mirny-2024\text.txt` lines 180 to 229; `tree\chromatin\mirny-dekker-2021\text.txt`
  lines 76 to 101, 165 to 232 and 326 to 346.

### S8a-23. Where the closed part is kept is separate from whether it groups; a core that is the same everywhere and a part re-dealt by state
- From: `FIELD-TREE-chromatin.md`: A9-086 (CR-F, lines 68 to 70), A9-093 (CH6, line 85), A9-094 (CH7, line 86),
  A9-097 (CH10, line 89). `ACC-P18`: P18-12 (lines 234 to 240, 653 to 655), P18-24 (lines 549 to 553), P18-25
  (lines 562 to 574), P18-30 (lines 92 to 105, 160 to 212, 395 to 401), P18-34 (lines 303 to 342), P18-36 (lines
  413 to 455), P18-47 (lines 254 to 262).
- In the field: in cells whose closed material has lost its hold on the edge it lies in the centre, and "despite
  their inversion such nuclei are perfectly compartmentalized, demonstrating that compartmentalization is driven by
  interactions within chromatin rather than anchoring ... to the lamina" (`dekker-mirny-2024` lines 209 to 212)
  [opened]; the hold on the edge is "important for the peripheral positioning" only (P18-12). **Sizes:** about
  1,300 domains at the edge, 0.1 to 10 Mb, with borders "very sharply defined" and marked (P18-30); "about 70% ...
  constitutive ... and 30% ... facultative"; between two species "83% concordance ... (91% for the constitutive
  regions; 67% for the facultative regions)"; within the core the letter content of the thread is "a strong
  predictor" of what lies at the edge (P18-34) [account]. What lies at the edge is "poor in genes, and mostly
  transcriptionally silent" (`dekker-mirny-2024` line 182) [opened]; the course notes say both that and its
  opposite (their lines 104 and 192), and the second agrees with the text opened. Placing and closing are two
  steps: "some regions will localize to the lamina in the first differentiation but won't become repressed until
  the second"; a region tied to the edge by force became silent "in half of the cases" (P18-36). Closed means not
  reachable: active genes lie in the open form "so that enzymes of replication and transcription have easier
  access", the others "obscured by additional chromatin proteins" (P18-47); how the closed groups silence is "not
  known" (A9-097) [account]. In one model the work is done in a layer "<200 nm" thick at a territory's surface
  (P18-25); a gene switched on may move inward on an opened loop, "in other cases ... in the opposite direction or
  remain in place" (P18-24) [account]. Edge position is not handed on exactly from one cycle to the next, and what
  the hold on the edge is for is "largely unknown" (A9-086) [account]. Conditions: neither review gives what
  opening or closing a stretch costs, or a rule for which stretch is closed (the old account's section 4). The old
  account's round-2 share for A9-094 (64 % of the thread in silent states) was not opened.
- In the kit: three things that the field keeps apart: whether a stretch of code or record is open to a worker or
  closed; which like stretches go together; where the closed part is kept. As rules: placing is separate from
  grouping; of what is kept closed, a core is the same for every kind of job and a part changes with the kind.
- Law carried: none; the texts state shares, not a law. The shares carry as a make-up: a core that is fixed and
  can be told from a static feature of the text, and a part set by the state. That placing comes before closing
  and by itself closes half carries as a caution: where a stretch is kept does not settle whether it is needed.
- Condition carried: a feature of the text that predicts the core: not known for code. No law of the field says
  how much to keep closed; the record's 9 (b) has allocation laws from other fields.
- Size carried: 70 % core and 30 % variable; the core kept 91 % and the variable part 67 % between two species.
  For the kit the share of places that no job reads, against those read by some kinds of job only, comes from the
  registered reads over several jobs (list e, 3).
- Group: 9 (b).
- Competes with, depends on: the record's 9 (b) (a fixed store allocated by frequency, nothing for the rare) and
  group 2 (what is loaded ahead); S8a-22.
- Opened: `tree\chromatin\dekker-mirny-2024\text.txt` lines 180 to 229; `tree\chromatin\mirny-dekker-2021\text.txt`
  lines 76 to 101.

### S8b-1. A large range named by a few periodic parts: what the code holds and what it gives away
- From: A10-019 (GC-A; the supplement of Sreenivasan and Fiete 2011, section 4.3.1), A10-029 (G7), A10-032 (G10),
  P22-64 (`touretzky-cmu15883-hc-gridcells` lines 316 to 334), O6g-10 (Wei 2015, appendix 1, lines 1 to 38).
- In the field: N networks each hold the phase of the position inside their own period; no network knows the
  whole. **Law:** the phases together could name a range R = period x (1/Delta)^N, "which grows exponentially with
  N", Delta the phase uncertainty of one network, scaling as M^(-1/2D) for M neurons a network
  (`sreenivasan-fiete-2011-SI` lines 410 to 416) [opened]. Only R_l = period x (1/Delta)^(kN), 0 < k < 1, is used;
  the information against a single-peaked code of the same neurons is then (R_l/period)^2 = (1/Delta)^(2kN)
  (equations 17, 18, lines 405 to 425) and the error ratio Delta^(kN) x sqrt(N/N_l), N_l about kN (equation 21,
  lines 453 to 465) [opened; the symbols are lost in the copy and are read as the account reads them]. "Some of
  the potential for local coding precision is given away for global error-correction" (line 452) [opened].
  **Condition:** "the exponential advantage of the GPC holds strictly for" R_l far above the period; at R_l near
  the period it is a set of single-peaked curves with a classical code's information (lines 430 to 441) [opened];
  several different periods; noise independent per network. **Sizes:** k about 1/2 in the paper's first figure
  (line 429) [opened]; twelve lattices of 30 to 74 cm separate about 2,000 m at 6 cm (A10-029, round 2) [account];
  "room for at least a dozen" grids (P22-64) [account]. The range can be pushed past the largest period at a price
  in cells: with four modules at ratio 2.7, period over bump width 9.1 leaves "substantial ambiguity" over three
  largest periods either side, 30 resolves it, and cells per module grow with that quotient (O6g-10) [account]:
  3.3 times the cells for a range six times the largest period [mine: 30/9.1].
- In the kit: a key that picks one of R items out of N_parts independent parts, each with 1/Delta values that can
  be told apart. As a rule: where a part is made by a program it has no noise, 1/Delta is 2 to the number of its
  bits and the law is ordinary place-value capacity; the record's 9 (e) says so. Where a part is a model's answer
  to a coarse question (which area, which file, which kind of change), the law says how many independent coarse
  answers single out one item, and that using only a share k of what they could name leaves the rest for
  correcting wrong answers (S8b-2).
- Law carried: N_parts = ln R / (k ln(1/Delta)). N becomes the number of independent parts or looks; 1/Delta the
  answers one look tells apart reliably (for a model: not measured); k the share of the code's room that is used;
  M, the neurons of one network, becomes the repeats of one look, whose precision grows only as the square root of
  their number. No counterpart: a position on a line with a local precision; items of code have no metric.
- Condition carried: independence of the parts: met by programs; for a model's looks it is Q9, not known. R far
  above the values of one part: met (thousands of places against a handful of answers).
- Size carried: for illustration [mine]: R = 10,000 symbols and 8 answers a look: 4.4 looks at k = 1 (no room for
  correction; this is the five levels of the record's 9 (a)), 8.9 looks at k = 1/2.
- Group: 9 (e) (touches 3 and 9 (a))
- Competes with, depends on: S8b-8 (a place-value tree: order is visible, no correction), S8b-10, the tags of 9 (c)
  (S8b-11); depends on S8b-3 for the price of reading the key back.
- Opened: `sreenivasan-fiete-2011-SI` lines 399 to 473.

### S8b-3. Reading the code back needs a table as long as the range, and that table bounds the gain
- From: A10-022 (GC-D; supplement sections 5, 6, 8), A10-023 (GC-E; sections 9.1, 9.2), A10-033 (G11), A10-024
  (GC-F; sections 10, 12, 13).
- In the field: read-out cells, each tied by learning to the phases of one location, sum the networks' agreement;
  the most active one is the best estimate up to the spacing of the cells, and it resets the phases (A10-022)
  [account]. **Law:** with one read-out cell per h of range, N_r = R_l/h, and those cells counted on the other
  side, the error ratio is about period x (N M + N_r)/(R_l x M) (equation 46) and at a fixed information rate
  tends to period/(M h) (equation 48): the code "does not now display an exponential advantage" (lines 982 to 1014)
  [opened]. I checked the reading of equation 46 against the text's own figures: 50 x 3,600/(30,000 x 50) = 0.12
  and 50 x 15,000/(30,000 x 1,000) = 0.025 [mine]. **Sizes:** range 300 m, 12 networks of 30 to 74 cm, 3,000
  read-out cells at 10 cm: 1/10 at M = 50, 1/40 to 1/50 at M = 1,000 to 10,000, 1/100 with the read-out not counted
  (lines 1023 to 1039) [opened]. The authors hold the read-out to be "a common cost to both" codes, since it also
  carries the priors (lines 1093 to 1103), and say the one-cell-per-place read-out "is likely not the optimal
  decoder in terms of number of neurons" (lines 1105 to 1109) [opened]. **How it degrades:** read-out cells that
  each stand for several places (4 cells per 10 cm bin drawn from a pool of 3,000; 549 in use): "significantly
  worse" with 12 networks, "attributable to the decline in the uniqueness of the ensemble code", restored with 15
  networks and periods spaced 8 cm (lines 1165 to 1196) [opened]; 5 % of the weights deleted and 2 % jitter: median
  error 34 cm after 900 cm, "virtually identical" (lines 1364 to 1377) [opened]; in two dimensions 9 networks are
  right at every read-out for 36 s, 5 networks are worse and are restored by a prior (lines 1401 to 1413) [opened].
- In the kit: whatever makes keys short, turning a key back into its item needs an index with one entry per item
  at the grain wanted: the map's table of places, the ledger. As a rule: the index is held by a program, which
  pays no tokens for its length; where a model holds it (an index laid out in a prefix) the cost is linear in the
  number of items and the compactness of the key buys nothing.
- Law carried: entries = R/h, R the items and h the grain; gain of the compact key bounded by (precision of one
  part x grain) once the index is counted. An entry that stands for several items lowers uniqueness and is paid
  for in more parts (the field: 15 for 12, a quarter more).
- Condition carried: an index entry per item: met by the map for what syntax can name; not met for what the map
  cannot name (links made at run time; the record's section 9, question 1).
- Size carried: for illustration [mine]: 10,000 symbols at one line each of about 12 tokens are 120,000 tokens in
  a prefix: more than the windows the record measured readers at (Q6). Robustness: the field's loop loses nothing
  at 5 % of entries missing, because each item is supported by many parts; whether a kit index has that support
  is a property of how many independent parts name an item (S8b-1).
- Group: 9 (e) (touches 9 (a) and 6)
- Competes with, depends on: S8b-8 (a tree needs no table of length R in front of the reader); *locating* (S1, S4b,
  S5b).
- Opened: `sreenivasan-fiete-2011-SI` lines 940 to 1050, 1075 to 1112, 1162 to 1200, 1360 to 1413.

### S8b-9. Levels pooled as noisy evidence: a smaller step, and what the loss of each level does
- From: O6g-5 (Wei 2015, methods, lines 183 to 206), O6g-7 (lines 208 to 210), O6g-8 (lines 212 to 230), O6g-11
  (appendix 1, lines 38 to 91), P22-30 (`moser-2015` lines 215 to 246).
- In the field: a decoder that pools all levels instead of picking winners. Each level alone is a row of bumps of
  width sigma at spacing lambda, the same answer at every repeat; the coarser levels have to kill the repeats.
  **Law:** each level sharpens the estimate by a factor rho, which rises with a narrower bump and falls with the
  weight of the neighbouring repeats: "the second factor describes the ambiguity from multiple peaks" (O6g-8);
  cells are c x the sum of lambda/sigma, at a fixed product of the rho; the best step is 2.3 in one dimension and
  the best spacing 9.1 bump widths; in two dimensions cells go as (lambda/sigma)^2 and the best spacing is about
  5.3 (O6g-5, O6g-7). It is smaller than e "in order to suppress side lobes"; at the optimum the nearest repeat
  has 1.3 x 10^-3 of the weight of the true peak (O6g-8). The width of one level's bump falls as one over the
  square root of the density of cells "where the grid cells have independent noise"; with correlated noise it
  "may scale substantially slower" (O6g-5; the root signs are lost in the copy and restored from the words by the
  account's reader). **Loss of a level** (a simple model, not tested): in the tree of scales losing the finest
  level widens the answer and losing the coarsest adds answers at other places (the appendix's closing sentence
  says the opposite of its own earlier one for the coarsest; both as printed); with levels of like size "lesioning
  any grid module leads to ... several place fields" (O6g-11). A place is singled out because the levels "cancel
  each other except at the central peak"; two kinds of input that are "coherent and redundant" can stand in for
  each other (P22-30) [all account].
- In the kit: finding an item from several cues of unlike grain, each of which alone fits many places (a name
  that occurs in forty files; an area that holds two hundred symbols), where the cues come from a score or from a
  model and are not exact. As a rule: a fine cue is used only after a coarser one has cut the candidates to fewer
  than the fine cue's repeats; the step between successive cues is taken smaller when the cues are noisy; which
  cue is missing tells how the search fails: without the fine one the answer is near and wide, without the coarse
  one it is sharp and in the wrong place.
- Law carried: a cue of repeat distance lambda helps only where the candidates left by the cues before it span
  less than lambda (the field: lambda^2 far above sigma^2 plus the earlier spread squared). Precision from
  repeated independent looks grows as the square root of their number, slower if they err alike. No counterpart:
  bumps on a line; the best step 2.3 and the spacing 9.1 belong to that geometry and are not carried as numbers.
- Condition carried: independent noise between cues and between repeats: Q9, not known.
- Size carried: the direction only: noisier cues, smaller step, more levels than S8b-8 gives. The field's pair is
  2.3 against 2.7 at the cost ratio of S8b-8 (r/(e ln r) = 1.016 at 2.3 [mine]).
- Group: 9 (c) (touches 9 (a); *locating*)
- Competes with, depends on: S8b-8 (one winner per level); S8b-11 (the tag that keeps likeness: one look, no
  levels).
- Opened: account only.

### S8b-11. The tag that keeps likeness: widen at random, keep the strongest few
- From: A10-084 (MB-A; the 2017 supplement of Dasgupta, Stevens and Navlakha; the 2026 connectome test), A10-094
  (M5), A10-089 (M1), A10-091 (M2, the hash side), A10-098 (M9).
- In the field: d input channels x; m cells in a wide layer, each summing a random tenth of the channels (y = Mx,
  M of zeros and ones with a share p of ones); one inhibitory neuron leaves the k largest and silences the rest;
  the tag is those k cells. **Law** (Lemma 1): the expected squared distance between two tags is
  m p [(1 - p)|x - x'|^2 + p (sum of (x - x'))^2] (`dasgupta-2017-supp-caltech` lines 124 to 136) [opened]. "In
  the fly, the second (bias) term ... [is about] 0, because x and x' have roughly the same total activation
  level"; then the projection "preserves" distances (lines 138 to 143) [opened]. How tight: "it is always
  sufficient to take m = O(d), and ... this upper bound is also necessary for sparse x. For x closer to uniform,
  m = O(1) is sufficient"; the governing quotient of norms runs from 1/d (spread evenly) to 1 (one channel) and
  is about 6/d for inputs drawn from one exponential distribution (lines 172 to 205) [opened; Lemma 2's bound is
  garbled in the copy]. The keeping of the top k has no proof in the text [account]. **Sizes:** about 50
  channels, about 2,000 cells (1,761 to 2,406 measured), 5.0 to 6.05 inputs a cell, 5 % active (92 of 1,886)
  [account]; "each KC samples from roughly 10% of the PNs (6 out of 50)"; with 1 % "likely more sensitive to
  noise", with 50 % "no improvement" (lines 347 to 352) [opened]. **What it reaches and where it stops:** it
  "beats k Gaussian projections at short hash lengths (3.1x in AP@200 on MNIST at k = 4)"; "that advantage is per
  active cell, not per operation: Gaussian projections given the same projection arithmetic retrieve better on
  every dataset and at every input dimension tested" (`connectome-test-2610.09114` lines 15 to 20) [opened]; the
  lead shrinks as k grows and on two of four data sets is gone from k of 8 to 16 [account]. It gives near
  neighbours, not exact ones; it does not learn; it makes the tag and no bucket: the binning that turns tags into
  a quick look-up is outside the paper, and without it a million items gave about 860,000 distinct codes (A10-098)
  [account].
- In the kit: a tag made by a program for each place, each entry of the record and each earlier job, from its
  features (the symbols it uses, the files it touches, the kind of change), so that like cases can be found. As a
  rule: every feature vector is brought to the same total before it is tagged; the wide layer has about as many
  units as there are features, or more; a short list of the strongest units is kept.
- Law carried: expected squared distance of two tags = m p (1 - p) x squared distance of the two normalised
  feature vectors. m becomes the width of the tag layer, p the share of features one unit draws on, k the units
  kept. The second term is zero only when all vectors have the same total: without the normalising step a longer
  place reads as a more distant one.
- Condition carried: equal totals: met by a program's normalising. A wide layer of order d: needed here, since a
  place uses few of the many possible features (the sparse case). The lead per active unit: it counts in the kit
  only where the kept units are what is paid for (a tag written into a prompt, at tokens a unit; a tag stored per
  item under a fixed budget); where a program compares tags and nothing is paid per unit, the texts' dense
  projections retrieve better. A bucket step: not needed while a program can scan every tag, which holds at the
  kit's sizes (thousands to hundreds of thousands of items) [mine].
- Size carried: the field's 3.1 times at four kept units, falling with the number kept. For the kit nothing is
  measured; this repository's one embeddings test gave a null for one form (the record's line 931).
- Group: 9 (c) (touches *locating*)
- Competes with, depends on: S8b-13 (a key that separates destroys the likeness this tag keeps); S8b-9; the map's
  exact edges. Depends on S8b-12 for what the tag can tell apart at all.
- Opened: `dasgupta-2017-supp-caltech` lines 120 to 215, 344 to 357; `connectome-test-2610.09114` lines 8 to 36.

### S8b-12. What a widened layer can tell apart: bounded by the independent inputs, lowered by what cells share
- From: A10-090 (M2), A10-085 (MB-B), A10-086 (MB-C), A10-092 (M3), A10-093 (M4), A10-097 (M8), O6m-1
  (Litwin-Kumar 2017, methods, `text.full.txt` lines 1147 to 1158), O6m-2 (lines 1160 to 1204), O6m-3 (lines 1206
  to 1236), O6m-5 (lines 1319 to 1359), O6m-6 (lines 1361 to 1391), O6m-7 (lines 1393 to 1472), O6m-8 (lines 1474
  to 1500), O6m-9 (lines 1502 to 1537), O6m-10 (lines 1539 to 1571), O6m-11 (lines 1573 to 1604), O6m-12 (lines
  1606 to 1664).
- In the field: what the wide layer buys is dimension: the number of independent directions in its activity,
  (trace of the covariance)^2 over the trace of its square (O6m-3). **Laws:** with N channels, M cells and K
  inputs a cell of equal weight, two cells share on average K^2/N inputs and that correlates them:
  dim = 1/(1/M + (1/N)(1 + (K - 1)^2/N)), and for M far above N it is N/(1 + (K - 1)^2/N) (O6m-7). One inhibitory
  term in proportion to the summed input, at the balance point alpha = K/N, removes the shared mean:
  dim = 1/(1/M + 1/N) (O6m-8). Weights of unequal size lower it through the term
  (1/M)(1 + (1/K)(<w^4>/<w^2>^2 - 1)) (O6m-9, O6m-10); unequal weights onto the inhibitory neuron leave a
  correlation that no setting removes (O6m-11). The chance that all M cells draw different sets of inputs is
  R!/((R - M)! R^M) with R the number of ways to choose K of N (O6m-1). **Sizes:** the gain in dimension stops
  growing at 10 to 50 times as many cells as inputs (the fly about 40); best 4 to 8 inputs a cell at a fixed
  total of connections (A10-090, round 2) [account]. **Conditions:** inputs of zero mean and uncorrelated, "the
  case we analyze"; input wiring not trained (with supervised learning of the input weights the best number of
  inputs changes: A10-090; O6m-6 is that comparison's method). Before measuring, each connection is scaled by the
  inverse of its channel's running standard deviation and each cell's threshold is moved until the cell is
  active a target tenth of the time (1,000 presentations, rates 0.01; O6m-5). **In the animal:** the measured
  pairing of channels to cells "gives no consistent retrieval advantage over degree-preserving rewiring:
  retrieval is slightly lower (median -1.6%)" (`connectome-test-2610.09114` lines 21 to 23) [opened]; fan-out is
  skewed (up to 473 cells for one channel "against a mean near 195"), and at equal connections "even fan-out
  raises AP in all 7 hemispheres (+3.9% to +6.4% ...), whereas even inputs per cell lowers it in all 7 (-4.2% to
  -1.1% ...)"; this shows "that more even fan-out would retrieve better at equal cost in this model, not that the
  skew is a biological cost" (lines 346 to 354) [opened]. **The brake:** one neuron excited by all the cells and
  inhibiting them in proportion holds the active share at 5 to 10 %; under about a tenth, the response varies
  more from trial to trial (A10-093); the share returns after four days of forced inhibition, and not after a
  total loss of inhibition (A10-097) [account].
- In the kit: how many kinds a set of program-made tags can separate. As a rule: that number is at most the
  number of independent raw features; widening the tag layer past a few tens of times that number adds nothing;
  what all items share is subtracted before tagging; features are scaled to equal spread; each unit draws on a
  few features; every feature feeds the same number of units.
- Law carried: after the common part is removed, dim = 1/(1/M + 1/N): 0.5 N at M = N, 0.91 N at M = 10 N,
  0.976 N at M = 40 N [mine]. Without removing it, at the fly's N = 50 and K = 6: N/(1 + 25/50) = 0.67 N [mine].
  All sets distinct at N = 50, K = 6, M = 2,000: about 0.88 [mine: exp(-M^2/2R), R = 15,890,700]. N becomes the
  raw features of a place, M the tag units, K the features one unit draws on.
- Condition carried: independent, zero-mean features: not met as code stands (names occur together), so N is the
  count after decorrelating, smaller than the count of features and not known. Untrained wiring: met.
- Size carried: the arithmetic above; the field's 10 to 50 times as the width past which nothing is gained.
- Group: 9 (c)
- Competes with, depends on: S8b-18 (how many stored lessons a read-out over these tags can hold); S8b-15.
- Opened: `connectome-test-2610.09114` lines 8 to 36, 336 to 356; the new account's derivations account only.

### S8b-13. Separation: a wide, sparse recoding makes like inputs unlike, and stages multiply it
- From: A10-001 (DC-A; O'Reilly and McClelland 1994), A10-002 (DC-B), A10-007 (DG1), A10-013 (DG9), P22-21
  (`moser-2015` lines 86 to 106).
- In the field: each unit of the next layer counts its hits from the active inputs; only the units in the upper
  tail of that count stay active. For a second, overlapping input the count shifts in proportion to the overlap
  while the cut sits in the thin tail, so the two outputs overlap less than the two inputs did. **Law:** the
  sparser the output, the more it separates. **Sizes:** activity 6.25 % in the entorhinal cortex (200,000 units),
  0.39 % in the dentate gyrus (850,000 units, fan-in 4,006), 2.42 % in CA3 (160,000 units, fan-in 4,003 from the
  cortex and 64 from the dentate) (`oreilly-mcclelland-1994`, Table 1, lines 311 to 317) [opened]; fan-in matters
  little once large ("not much difference between 4,000 and 20,000", line 637) [opened]. **Stages compound:** an
  input overlap of 90 % becomes 50 %, then 8 %, then 0.45 % over successive such layers (A10-002) [account].
  **Cannot:** a cue that is slightly wrong is treated as another item: "90% signal and only 10% noise" comes out
  under 50 % like the original (line 798, A10-001) [account]. Completion does not compound over stages; it
  worsens (S8b-14). In the store downstream "the combination of cells that were active at each location ... was
  unique", and neighbouring cells are no more alike than distant ones (P22-21) [account]. Conditions: activity
  held down by inhibition; wiring diffuse and random.
- In the kit: the key under which an entry is stored (a result kept for reuse, a record entry, a prepared start).
  A program's hash is the far end of this law: any difference gives an unrelated key, and a cue that is slightly
  off finds nothing. As a rule the field gives a setting between the tag of S8b-11 (likeness kept) and the hash
  (likeness destroyed): the thinner the active share and the more stages, the less of the inputs' likeness is
  left: one stage halves a nine-tenths likeness, two leave a twelfth, three leave a two-hundredth.
- Law carried: output likeness as a falling function of input likeness, steeper with a thinner active share; n
  stages apply it n times. The active share becomes the k of the tag over its width; stages become tagging the
  tag. No counterpart for the hit count's exact distribution unless the tag is built the same way (random draws,
  top k).
- Condition carried: random diffuse wiring and a fixed active share: met by construction in a program.
- Size carried: the field's chain 90, 50, 8, 0.45 % [account]. For the record's group 6, point 6 (a place equal
  to one already done is not run): equality by hash reuses nothing at 99 % likeness; a key with one stage of
  this kind would still show such a pair as like. What share of a job's places are near-equal and not equal is
  not measured.
- Group: 9 (c) (touches 6, point 6, and *invalidation and reuse*)
- Competes with, depends on: S8b-11 (the same input, the opposite aim); S8b-7; S8b-14.
- Opened: `oreilly-mcclelland-1994` lines 309 to 326, 637 to 642.

### S8b-14. Two paths: separate when storing, complete when recalling
- From: A10-005 (DC-E), A10-009 (DG3), A10-002 (DC-B, the direct path).
- In the field: the store gets its input twice: through the separating stage and straight from the cortex.
  "Without this [direct] input, the gains in pattern separation from the two layers of processing could be lost
  in worse pattern completion performance" (`oreilly-mcclelland-1994` lines 1098 to 1103) [opened]. The two uses
  differ in their input, "completion is driven by a partial cue, while separation works on full input patterns",
  so the balance can set itself: a partial input fails to drive the sparse, strongly inhibited separating stage
  at all, and recall then runs on the direct path alone ("Mossy For Separation Only", lines 1114 to 1166)
  [opened]. A second variant holds the separating path's weights fixed: "since learning reduces pattern
  separation, fixing the mossy weights should have the effect of increasing pattern separation", at no cost to
  completion (lines 1168 to 1178) [opened]. **Sizes:** the purely two-stage system gives the best trade between
  the two but needs a learning rate of "around 2.6" against "around .1" with the direct path alone, and "the more
  weights are changed in the system, the more likely it is that existing memories will experience interference";
  the two variants together trade best, and separation-only-through-the-first-stage needs the lower rates (lines
  1182 to 1195) [opened]. Standing: an analytical model of the feed-forward paths; no recording.
- In the kit: writing to a store and reading from it go by different paths. As a rule: at storing the whole item
  is there, and it is filed under a separating key that a program computes and never changes; at recall only a
  part is there (a cue from the work in hand), and the look-up goes by likeness over the raw features, not
  through the key; whether an input is whole or a part decides the path, with no controller.
- Law carried: recall through a separating stage fails in proportion to how much that stage separates (S8b-13:
  a cue 90 % right arrives under 50 % like); a key function that changes with use moves the stored keys, which
  is the field's interference. The learning rate has no counterpart where nothing is learned.
- Condition carried: a whole item at storing and a part at recall: met by how the kit's stores are used (a
  finished place is stored; an unfinished one asks).
- Size carried: the field's 26 times more learning for a system with no direct path [mine: 2.6/0.1]; in the
  kit's terms that is the extra work recall takes when it has to pass the separating key, which a program's
  exact key makes not larger but impossible (a part of an item has another hash).
- Group: 9 (c) (touches 8: how the record is found again)
- Competes with, depends on: S8b-13, S8b-11, S8b-16.
- Opened: `oreilly-mcclelland-1994` lines 1098 to 1195.

### S8b-15. In a top-few selection the input with the larger spread decides, not the one with the larger mean
- From: A10-003 (DC-C), A10-008 (DG2).
- In the field: a CA3 cell sums a broad input (thousands of weak connections) and a narrow one (a few dozen
  strong ones); only the cells in the upper tail of the sum fire. **Law:** "the distribution that has the
  greatest variance will be the one that contributes the most to the tails of the summed distribution,
  regardless of its mean relative to the other distribution" (`oreilly-mcclelland-1994` lines 678 to 682)
  [opened]. **Sizes:** mean hits about 244 from the broad input against 0.23 from the narrow one, "over 1,000
  times"; standard deviations 15 against 0.76 at an input overlap of a quarter; "a mossy fiber strength of
  around 20 would equalize the variances"; a strength of 10 already acts, above about 15 the result is more
  separated than the first stage itself, and 50 "gives the same degree of pattern separation as a system having
  only mossy fiber inputs" although the mean still favours the broad input (lines 663 to 708) [opened]. 52 to 87
  strong connections a cell (line 685) [opened]. A narrow input drawn from a pool of about 1,000 units or more
  behaves like a diffuse one (A10-003) [account].
- In the kit: any choice of the top few from a score that adds two sources: which places are opened, which
  stored cases are shown to a worker, which variants go round again. As a rule: a rare, exact signal (the map
  says this symbol is used here) decides who is in the top few over a broad, weak one (the texts are alike) as
  soon as its weight times its spread reaches the other's spread; the two means do not enter.
- Law carried: say in the top few goes as weight x standard deviation of each source over the candidates; equal
  say at weight = (spread of the broad source)/(spread of the rare one). The field's quotient was 15/0.76, about
  20.
- Condition carried: a hard cut that keeps a fixed few: met wherever a prefix has room for k items. Independent
  sources: not known.
- Size carried: none before the two spreads are computed over real candidates; a program can compute them from
  the scores with no model call.
- Group: 9 (c) (touches *locating*)
- Competes with, depends on: S8b-11, S8b-9; the opening rule of 9 (a).
- Opened: `oreilly-mcclelland-1994` lines 643 to 720.

### S8b-16. Recall from a part is bought with separation; a weakening term sets the likeness at which one turns into the other
- From: A10-004 (DC-D), A10-010 (DG4), A10-012 (DG6).
- In the field: strengthening the connections of an item's active inputs makes a part of it recall the whole,
  and by the same step makes a like item fall onto it: with strengthening alone, completion gained is separation
  lost, one for one (A10-004) [account]. If the connections from the inputs that were silent are weakened at the
  same time, "separation occurs for patterns with overlap lower than the threshold, and completion occurs above
  the threshold. When both increase and decrease learning have the same rate parameter, the threshold is at
  around 50% input overlap, but it is possible to move this threshold up or down by using different" rates
  (`oreilly-mcclelland-1994` lines 986 to 996) [opened]. A sparser layer loses more in completion than it gains
  in separation (A10-012) [account]. **Cannot:** repeated strengthening and weakening with sparse activity
  "would go to zero" for all weights unless bounded above zero; remedies untested (lines 1380 to 1389 by the
  account) [account]. It needs a weakening of connections whose own input was silent, "still the subject of some
  debate" (lines 1000 to 1003) [opened].
- In the kit: the decision, for a cue that resembles a stored item, between "this is that item" (the stored
  answer is used) and "this is a new item" (it is worked and stored anew): the reuse of a finished place, the
  recall of an earlier job's lesson. As a rule: there is one threshold of likeness; shared features count for,
  unshared features count against, and the two weights place the threshold.
- Law carried: with equal weight for and against, the switch is at half the features shared; the quotient of the
  two weights moves it. Every gain in recall from smaller parts is paid in distinct items being taken for one
  another. No counterpart for the collapse of all weights: a program's threshold does not learn.
- Condition carried: a likeness that can be counted between a cue and a stored item: met for features a program
  extracts.
- Size carried: the field's one figure, a half. Where the kit's threshold lies is a quantity to measure: the
  share of wrong reuses against the share of missed reuses at each setting.
- Group: 9 (c) (touches *invalidation and reuse* and 6, point 6)
- Competes with, depends on: the exact-equality rule of the record's group 6, point 6 (a threshold of one);
  S8b-13; S8b-17.
- Opened: `oreilly-mcclelland-1994` lines 984 to 1010.

### S8b-17. A store recalled by likeness holds a bounded number of items; past it recalls blend into what was never stored
- From: A10-006 (DC-F; Krotov and Hopfield 2016; Scholarpedia, "Hopfield network"), A10-011 (DG5).
- In the field: a memory that settles from a cue onto the nearest stored pattern. **Law:** with pairwise
  interactions and random patterns the most it holds is "of the order of" 0.14 N for N units; "if one tries to
  store more patterns, several neighboring memories in the configuration space will merge together producing a
  ground state ... which has nothing to do with any of the stored memories"; with the correlations between the
  stored patterns removed, N (`krotov-hopfield-2016` lines 97 to 104) [opened]. With a sharper energy, each
  memory's pull rising as the n-th power of its match: capacity alpha_n N^(n-1), and for recall with no errors
  N^(n-1)/(2 (2n - 3)!! ln N) (lines 178 to 194) [opened]; with an exponential energy, exponential in N
  [account]. **Sizes:** at N = 100 the error-free formula gives 11, 360 and 7,240 for n = 2, 3, 4, and a store of
  2,000 fails at the first two and works at the third (A10-006) [account; the three figures follow from the
  formula: 100/9.2, 10^4/27.6, 10^6/138, mine]. A sharp energy makes each memory a whole-item prototype; a soft
  one makes memories of shared features. **Cannot:** the count for correlated patterns "might be different" and
  is not given. In CA3: 10,000 recurrent connections a cell (A10-011) [account].
- In the kit: a look-up that answers with a weighted mix of the stored items near the cue (an averaged vector, a
  learned index, a summary made from several recalled cases). As a rule: such a look-up over N independent
  features holds about 0.14 N items before its answers are blends; the sharper the match is weighted toward the
  single best item, the more it holds; a program that returns the one nearest stored item, unmixed, is the sharp
  end, where this limit does not bind.
- Law carried: items held = 0.14 N (soft, pairwise) rising to the order of N^(n-1) with the sharpness n. N is
  the number of independent features (S8b-12). No text read says that a model reading several recalled cases
  side by side mixes them by this law; that is not carried.
- Condition carried: random, uncorrelated items: not met (places of one code are alike), and for that case the
  texts give no count.
- Size carried: for illustration [mine]: 50 independent features, soft match: 7 items; 100: 14.
- Group: 9 (c) (touches 9 (b): how many entries a store keeps)
- Competes with, depends on: S8b-16; S8b-25 and S8b-33 (what is kept at all).
- Opened: `krotov-hopfield-2016` lines 96 to 106, 178 to 196.

### S8b-18. A sparse tag lets one case be learned without changing the others; how many lessons one read-out holds
- From: A10-087 (MB-D), A10-095 (M6), O6m-4 (Litwin-Kumar 2017, methods, lines 1238 to 1317).
- In the field: learning changes only the connections that are active. The input channels fire for most odours,
  so learning there would change most other odours' answers; "only" the tag cells' connections "can be modified",
  and tags that barely overlap let one odour's change stand alone (A10-087; `dasgupta-2017-supp-caltech` line
  380) [account]. **Laws:** Marr's rule: stored events x active share of the input layer x active share of the
  output layer stays under 1 (A10-095) [account]. For a read-out that adds up what it has stored (Hebbian), the
  noise is the overlap between the stored patterns' tags, and signal to noise = dimension x (1 - Delta)^2 / P,
  with P the stored patterns and Delta the distance of the test pattern from the stored one, scaled (O6m-4)
  [account]. **Sizes:** one output cell with 200,000 inputs learned 60 to 70 patterns at 1 % false alarms, in a
  course's simulation (A10-095) [account]. Conditions: random, uncorrelated patterns; P large; the same active
  share in training and test.
- In the kit: lessons kept between jobs and filed under tags (what went wrong at places of this kind; which
  check caught it). As a rule: a new lesson changes only what is filed under the units active for its case, so
  tags of unlike cases share few units; the number of lessons one adding read-out holds at a given reliability
  is the dimension of the tags over the signal to noise wanted.
- Law carried: P_max = dim x (1 - Delta)^2 / (signal to noise wanted), dim at most the independent features
  (S8b-12); and Marr's bound P < 1/(a_in x a_out).
- Condition carried: uncorrelated cases: not met; the count is then lower by an amount the texts do not give.
- Size carried: for illustration [mine]: 50 independent features and a signal to noise of 9 (three standard
  deviations): about 5 lessons a read-out; active shares of 5 % on both sides: under 400 by Marr's rule.
- Group: 9 (c) (touches 4, point 9)
- Competes with, depends on: S8b-17; S8b-33 (lessons that grow less the more is held); an exact key per lesson
  (no overlap, no interference, and no carrying over to like cases).
- Opened: account only.

### S8b-19. A read-out of newness from counts on the tag
- From: A10-088 (MB-E), A10-096 (M7).
- In the field: an output cell whose connections from the tag cells are weakened by every stored item answers
  less to what is like the stored. **Law** (the test's stand-in for it): "after storing n items, cell j's output
  weight is w_j = 1 - c_j/n with c_j the number of stored items that activated it, and a query's novelty is the
  mean w_j over its k active cells" (`connectome-test-2610.09114` lines 387 to 391) [opened]. **Sizes:** 4,000
  stored images, 94 active cells (5 %): area under the curve 0.741; 3,000 stored odour mixtures, 92 active cells:
  0.560; one such filter per class as a ten-class classifier: 0.700; "this analysis is exploratory" (lines 393
  to 406) [opened]. In the animal's circuit one output cell reads about 350 cells of which a stimulus activates
  about 20, and familiarity wears off in about an hour (A10-096) [account]. **Cannot:** tell "similar and long
  ago" from "dissimilar and recent" (A10-088) [account].
- In the kit: a count, kept by a program on each tag unit, of the stored cases that activated it; the newness of
  a place or of a join is one minus the mean count share over its tag. As a rule it says whether a case is of a
  kind seen before.
- Law carried: newness = mean over the k kept units of (1 - c_j/n). n becomes the cases stored, c_j the cases
  that lit unit j.
- Condition carried: tags as in S8b-11. A decay with time, if added, brings the field's confusion of old with
  unlike.
- Size carried: the field's 0.741 and 0.560: a new item scores above a familiar one in 74 % and 56 % of pairs
  [mine: what the area means]. The record's 9 (c) already holds these two figures; nothing is added to them.
- Group: 9 (c)
- Competes with, depends on: S8b-11; the surprise signal of S8b-29 (a check that fails where a pass was expected
  is another read-out of newness, exact and late).
- Opened: `connectome-test-2610.09114` lines 382 to 412.

---

### S8b-20. Two stores with opposite settings: one takes an item whole at once, the other learns it by small interleaved steps
- From: A10-060 (HC1), A10-061 (HC2), A10-047 (HP-A), A10-054 (HP-H), A10-053 (HP-G), A10-073 (HC14), P29-1
  (`pmc10710481` lines 26 to 43), P29-15 (lines 27 to 33), P29-25 (`squire-2015-memory-consolidation` lines 66 to
  103, 357 to 361, 506 to 514), P29-26 (lines 97 to 103, 346 to 351), P29-39 (lines 447 to 461), P29-43 (lines 477
  to 504), P22-22 (`moser-2015` lines 108 to 120), P22-27 (lines 166 to 176).
- In the field: an episode is taken in once by the fast store, which binds its parts (the place together with
  "events that take place or took place there", P22-22); in rest and sleep it is run again, compressed, and each
  run changes the slow store a little. "Training of the neocortex by the hippocampus (termed 'interleaved'
  training) allows new information to be assimilated into neocortical networks with a minimum of interference";
  in the simulations "rapid learning of new information, which was inconsistent with prior knowledge, was shown to
  cause interference and disrupt previously established representations ('catastrophic interference')" (P29-26)
  [account]. **Law** (one unit, an outcome that comes two times in three): a step size of 1 holds only the last
  outcome, 0.005 settles on the rate, 0.1 wavers between (A10-060, round 2) [account]. **Sizes:** a replay event
  lasts 100 to 300 ms; "firing patterns observed during waking are replayed at a much faster (10–20 times) rate"
  (`rasch-born-2013` line 590) [opened], 7 to 10 times (P29-39), 6 to 7 times in the prefrontal cortex, which
  follows the hippocampus by about 40 ms (lines 600 to 603) [opened]; "30% of hippocampal neurons increase their
  firing rate" in a ripple (P29-39). The slow store's own change is "slow, occurring across weeks, months, or
  even longer" (P29-25). **It is not a transfer:** "information is encoded in the neocortex as well as in
  hippocampus at the time of learning"; the fast store "guides a process by which cortical modules are gradually
  bound together" (P29-25); the cortex also replays with no hippocampal part (A10-073); a cortical trace switched
  on from outside is enough to express the memory (P29-43, a proof of principle). **The bottleneck:**
  consolidation "is a time-limited process", so items are ranked and some are left to be forgotten (P29-1).
  Conditions: stillness, no movement rhythm; the causal evidence is the loss of learning when ripples are
  interrupted (P29-15, A10-054); "direct disruption of memory reactivations ... has not yet been demonstrated"
  (`rasch-born-2013` lines 634 to 635) [opened].
- In the kit: the record of one job against the standing store. As a rule: a finding of one job is written whole
  and at once into the job's record and is not written at full weight into the standing store; it reaches the
  standing store by repeated small updates in idle time, taken together with what is already there; the standing
  store is also written directly during the job, weakly (S8b-22: the mark).
- Law carried: estimate <- estimate + a (case - estimate): a = 1 for the job's record, a small a for a standing
  figure (a pass share per kind of place, a habit's confidence); the standing figure settles over about 1/a
  cases (200 at 0.005) [mine]. Interference: a store that is rewritten as a whole at each update (a text of
  conventions that a model re-summarises) is in the field's sense a learner with a large step, and loses old
  items when a new one is added without the old ones being presented again; a table of separate entries kept by a
  program has no such loss, and there the interleaving is not needed.
- Condition carried: idle time in which the record can be gone over: met between jobs; its cost is tokens where a
  model does the going over (S8b-25). An offline period inside the cache's life (Q4): not met for anything a
  model has to re-read after five minutes or an hour.
- Size carried: the three step sizes; compression of 7 to 20 as the field's quotient of doing against re-running.
  For the kit, a program's re-run of a record costs no tokens and has no such quotient; a model's re-run costs
  its window again (Q6).
- Group: 9 (f) (touches 8)
- Competes with, depends on: the record's group 8 (state outside the worker: one record, sufficient); S8b-23
  (when the slow store may be fast); S8b-28.
- Opened: `rasch-born-2013` lines 586 to 609, 624 to 635.

### S8b-21. What is gone over again: the count of re-runs made while still at work, raised by newness
- From: A10-050 (HP-D), A10-062 (HC3), A10-069 (HC10), A10-070 (HC11), P29-2 (`pmc10710481` lines 89 to 108),
  P29-3 (lines 109 to 128), P29-5 (lines 137 to 160, 436 to 455), P29-6 (lines 162 to 181), P29-7 (lines 182 to
  223, 457 to 467), P29-8 (lines 225 to 235), P29-9 (lines 251 to 258), P29-11 (lines 266 to 273).
- In the field: not every trace is replayed alike. **Sizes** (four rats, 19 sessions, two new tracks a day): more
  laps, more sleep replay of that track: 0.0310 against 0.0185 events a second for 16 laps against 1 to 8
  (P29-2); more familiar, less: 0.0265 against 0.0366 on re-exposure (P29-3). **Law, as found:** the one
  quantity that follows both is the cumulative number of replay events of that track made awake, during pauses
  on it: it explains 0.554 of the variance of the later sleep replay rate (n = 76), against 0.347 for time on
  the track, 0.390 for the number of theta sequences and 0.219 for the rate of awake replay (P29-7); it holds
  cell by cell in 18 of 19 and 16 of 19 sessions (P29-8). The count is rate times time: the rate rises with
  newness (it follows how much the map of the track changed between visits, R2 = 0.273, P29-6), the time with
  repetition; so "longer duration or more repetitive experiences can still lead to more sleep replay" where
  newness or reward is lower (P29-9). Which trace runs at a given moment "is likely a stochastic process" whose
  odds the slow store shifts: what the cortex is doing just before predicts what the hippocampus replays
  (P29-11, a proposal with cited evidence). A formal rule exists only by simulation in small worlds: priority =
  gain x need (A10-069, round 2) [account]. **Counter-cases:** replay also "preferentially represented portions
  of the maze that were not currently in use and which had not been recently visited", and paths the animals
  "were incentivised to avoid" (`olafsdottir-2018` lines 276 to 280) [opened]. **Cannot:** repetition, total time
  and time at rest "were largely interdependent" in the design and reward came with every lap (P29-2); "the
  mechanisms underlying this selection process are unclear" (`rasch-born-2013` line 515) [opened]; no text gives
  a count of traces replayed against traces dropped.
- In the kit: which entries of a job's record are gone over in idle time (checked again, summarised, moved into
  the standing store). As a rule: an entry's priority is the number of times it was read or used again while
  the job ran; that count is higher for an entry that changed the map and for one that stayed in use long; the
  standing store's own state (what the next jobs are expected to touch) shifts the odds.
- Law carried: priority_i = (re-reads a minute) x (minutes in use), counted during the job. The kit already
  counts registered reads (the record's v2 D98); the count costs no tokens. No counterpart: gain x need as a
  computed worth; no text gives it in numbers outside small worlds.
- Condition carried: a count kept per entry while the job runs: a choice of the kit. That the count predicts
  what is worth keeping: in the field a correlation over 19 sessions; in the kit not known.
- Size carried: the field's 0.554: the count explains a little over half of what is replayed. Nothing for the
  kit.
- Group: 9 (f) (touches 9 (b))
- Competes with, depends on: S8b-22 (a mark set by word or by result); S8b-32 (shares by frequency of need);
  S8b-25.
- Opened: `olafsdottir-2018` lines 274 to 302; `rasch-born-2013` lines 484 to 523.

### S8b-22. The mark for keeping: apart from the item, set at the time or afterwards, and gone within a day
- From: A10-052 (HP-F), A10-068 (HC9), P29-1 (`pmc10710481` lines 26 to 43), P29-10 (lines 258 to 265), P29-16
  (`pmc4721959` lines 86 to 91, 181 to 190, 226 to 228), P29-17 (lines 186 to 190, 282 to 289), P29-19 (lines 173
  to 179), P29-22 (lines 357 to 361, 1017 to 1032), P29-23 (lines 886 to 889, 906 to 909, 992 to 1009), P29-37
  (`squire-2015-memory-consolidation` lines 408 to 418, 430 to 435), P22-25 (`moser-2015` lines 148 to 155).
- In the field: what is consolidated is decided by a mark that is not the item. It can be set afterwards: a
  reward promised "after learning (and before sleep)" for one of two equally trained sequences gave that one the
  larger gain; being told of a later test gave the larger benefit, and only then did recall follow slow-wave
  activity; "in all of these experiments, the expectancy about the later relevance of the memories was induced
  after the encoding phase" (`rasch-born-2013` lines 503 to 510) [opened]. It can be set at the time: cell groups
  that fired while two regions' rhythms were coupled "showed a distinctly increased probability to be
  reactivated" (lines 517 to 518) [opened]; a reward signal at learning "would seal a 'relevance tag'" that sleep
  then uses (P29-22, "a descriptive model"); marks in the cortex set at encoding "direct" the later rewiring, and
  their size "was related to how readily the new information would later be expressed" (P29-37). Attention, "and
  not merely general arousal", decides which new maps are kept stable (P22-25). **Sizes:** in people the
  selection by reward shows only late: no interaction the same afternoon, an interaction at three months (the
  sleep group remembered high-reward items better, p = 0.006; the wake group did not, p = 0.80) (P29-16); the
  gain for rewarded items followed the count of slow spindles in a 90-minute nap, R = 0.69, and not for the
  others (P29-17). **The mark fades:** it degrades over 24 hours faster than the item (A10-068, round 2); "if
  sleep does not occur within the 24-h period ... any saliency bias in memory is permanently lost, even with two
  nights of recovery sleep" (P29-1) [account]. **Cannot:** whether a late mark works as an early one "remains to
  be investigated" (lines 519 to 521) [opened]; a rival reading, that keeping simply follows how strongly an
  item was first taken in, is answered in one study by a split that found no effect of strength (P29-23); the
  proposed route for a late mark, a waking re-run of the old task when the news arrives, is untested (P29-10).
- In the kit: a field on a record entry that says "keep" or "move into the standing store", separate from the
  entry's content. As a rule: it can be written when the entry is made (by the result that came with it: the
  check it helped to pass) or later (by the owner's word, by a later job that needed it); a mark that is not
  acted on in the next idle period lapses; the entry itself outlives its mark.
- Law carried: none in numbers. The rule's three parts (separate, settable after the event, shorter-lived than
  the item) are carried as conditions on the form of the record.
- Condition carried: an idle period soon after the mark: in the field within 24 hours; in the kit the period
  after a job. Whether late marks select as well as early ones: open in the field, not known in the kit.
- Size carried: the field's 24 hours as the life of a mark against months for the item; in people the effect of
  the mark is seen at three months and not the same day, so a test of the kit's marks made at once would in the
  field's terms show nothing.
- Group: 9 (f)
- Competes with, depends on: S8b-21 (priority from counts needs no mark); S8b-29 (a surprise is a mark made by
  a result).
- Opened: `rasch-born-2013` lines 484 to 523.

### S8b-23. How fast the slow store takes a new item is set by how well it fits what is already there
- From: A10-064 (HC5), P29-33 (`squire-2015-memory-consolidation` lines 324 to 361, 511 to 512), P29-26 (lines 97
  to 103), P22-23 (`moser-2015` lines 122 to 136).
- In the field: rats first learned a frame of what food is where; "schema learning [was] slow, ∼6 weeks"; after
  it, new pairs seen once needed the fast store for hours, not weeks: a lesion three hours after left memory
  poor, one two days after left it good (P29-33). **Law**, as the model's authors revised it: "neocortical
  learning is characterized, not so much as fast or slow, but as dependent on prior knowledge. If the information
  to be learned is consistent with prior knowledge, neocortical learning can be more rapid" (P29-26); "the time
  course of consolidation is not fixed" (P29-33). In the fast store itself a new surrounding is first laid onto
  a frame "drawn from a set of preexisting maps": 10 of 12 cells had their place at once, others "took several
  minutes" (P22-23) [all account]. Conditions: the frame was itself learned with the fast store; consistent items
  only; the usual animal studies use animals with no prior learning, and their time courses may mislead (P29-33).
- In the kit: a finding that fits a frame the standing store already has (a convention recorded, a known kind of
  place with its rule) against one that fits none. As a rule: the first is filed in the standing store after one
  or two cases; the second stays in the job's record, whole, until enough like cases have come to make a frame;
  nothing that contradicts the standing store is written into it quickly (S8b-20's interference).
- Law carried: cases needed before filing falls with fit: from about 1/a (S8b-20) with no frame to one or two
  with a frame.
- Condition carried: a measure of fit a program can compute (the case matches a stored kind above the threshold
  of S8b-16): a choice of the kit; its error is that threshold's.
- Size carried: the field's six weeks against two days, 21 times [mine: 42/2]. In jobs: not known.
- Group: 9 (f)
- Competes with, depends on: S8b-16, S8b-24, S8b-36 (a remembered frame applied to a case it no longer fits).
- Opened: account only.

### S8b-24. What the slow store keeps is the spread of the cases, not the last case; the general form can state a false particular
- From: A10-063 (HC4), A10-072 (HC13), P29-34 (`squire-2015-memory-consolidation` lines 362 to 381), P29-35
  (lines 383 to 400).
- In the field: mice learned a goal that moved each day. Tested 1 day after 8 days of training they searched
  the most recent location; tested after 30 days they searched by the "cumulative statistical distribution of
  training experience across days": the quadrant used twice as often was searched twice as often (P29-35).
  The power to tell the training setting from a new one "diminishes over the course of a month" (P29-34). After
  sleep more than twice as many people found a hidden rule (A10-063, round 2). The price: the general form
  asserts particulars that are false (A10-072, round 2; no size) [all account]. **Two readings, undecided:** an
  active drawing-out of the pattern, or many fading traces whose leftovers add up "even in the absence of a
  specific pattern extraction process" (P29-35); whether detail too consolidates, only more slowly, is the
  text's own untested question (P29-34).
- In the kit: what a standing entry holds about a kind of place after many jobs. As a rule: it holds rates over
  the cases (how often this kind passed at the first try, which fault came how often), and the job's record
  holds the last case in full; a worker that needs the particular is given the record, and one that needs the
  expectation is given the standing entry.
- Law carried: by the second reading no mechanism of drawing-out is needed: a sum of decaying traces already
  gives the spread: entry <- entry x (decay) + case. This is the step law of S8b-20 seen over many cases.
- Condition carried: cases that recur by kind: the same condition as memory across jobs (S8b-33: few kinds at a
  time).
- Size carried: the field's 1 day against 30 days for the turn from the last case to the spread.
- Group: 9 (f)
- Competes with, depends on: S8b-23; the record's group 8, point 1 (what a too coarse record loses is what
  holds across many places).
- Opened: account only.

### S8b-25. Going over the record is a fixed amount: a cue moves it and does not add to it; each pass lowers an item's turn
- From: A10-051 (HP-E), A10-071 (HC12), A10-049 (HP-C), A10-056 (HP-J), A10-074 (HC15), P29-4 (`pmc10710481`
  lines 114 to 124), P29-12 (lines 274 to 279), P29-24 (`pmc4721959` lines 119 to 133), P29-38
  (`squire-2015-memory-consolidation` lines 437 to 445), P29-39 (lines 447 to 461), P29-40 (lines 463 to 465).
- In the field: "global and unselective strengthening would inevitably produce a system overflow"
  (`rasch-born-2013` line 488) [opened]. Sounds tied to one side of a track, played in sleep, biased which cells
  replayed; "cueing did not increase the overall number of reactivations, suggesting a capacity-limiting
  mechanism" (line 657) [opened]; it "biased replay toward the cued content at the cost of the noncued content"
  (P29-40) [account]. **Time course:** "most prominent within the first 20–40 min of sleep or rest after learning
  and decays later" (lines 590 to 591) [opened]; between two tracks the difference in replay stays constant
  while both rates fall with a like slope (P29-4). **Self-limiting, as proposed:** "the more a memory replays,
  the more its replay rate is decreased, effectively de-prioritizing a memory that has sufficiently replayed"
  (P29-12). **Push and pull:** replay strengthens the traces that matter; a general scaling-down weakens the rest
  "to improve the signal-to-noise ratio" (P29-38, P29-24). The amount is regulated: more ripples follow their
  disruption only "after a significant learning period" (P29-39) [account]. For what has become familiar, one
  reading is that another sleep stage "may help erasing episodic memory information once it becomes familiar"
  (lines 615 to 616) [opened]; what becomes of the fast trace is otherwise open (A10-074). **Cannot:** the size
  of the budget is in no text read.
- In the kit: the work done on a job's record in idle time (re-checking, summarising, moving into the standing
  store) and, wider, the store of the record's 9 (b). As a rule: it has a fixed budget per idle period; a cue
  (the owner's word, a failed check, a mark) changes the split and not the total; an entry's turn falls with
  every pass it has had, so the budget moves on by itself; all entries not gone over are weakened a little each
  period; an entry that has reached the standing store is dropped from the fast one.
- Law carried: sum of b_i = B, fixed; a cue to i moves an amount to it from the others; the turn of i falls with
  the passes it has had; all weights x (1 - d) each period. B has no value in the field.
- Condition carried: a budget that can be held fixed: met (it is tokens, and R3's width says what a period
  affords). The record's 9 (b) has the first clause; the falling turn and the general weakening are added here.
- Size carried: the field's 20 to 40 minutes of strongest replay after two hours or less of learning. B in
  tokens: a choice inside the meter; nothing to compute.
- Group: 9 (b) (touches 9 (f))
- Competes with, depends on: S8b-32 (how a fixed budget is shared by frequency of need); S8b-17 (how many items
  a store holds); S8b-21.
- Opened: `rasch-born-2013` lines 484 to 490, 586 to 660.

### S8b-26. Re-running while at work serves the choice in hand; re-running at rest serves the store
- From: A10-055 (HP-I), A10-066 (HC7), A10-067 (HC8), P29-18 (`pmc4721959` lines 217 to 230, 291 to 295), P29-30
  (`squire-2015-memory-consolidation` lines 226 to 248), P29-41 (lines 467 to 471), P22-28 (`moser-2015` lines 178
  to 192).
- In the field: "when animals actively engage in a task, such as at a decision point, replay becomes task
  focused": forward paths from where the animal is; "accurate spatial choices tended to be preceded by forward
  replay focused on the animal's current position"; when the animal lingers, replay turns to paths "in both
  forward and reverse directions that were distributed across the apparatus ... suggestive of consolidation";
  "'Offline replay' ... is likely to consist almost entirely of consolidative replay. 'Online replay' ... will
  be mixed" (`olafsdottir-2018` lines 285 to 300) [opened]. Many replay events ran from the present place to the
  goal, and the animal then took that path; this needs "previous experience with the environment and the rules
  of the task" (P22-28). Replay-like activity runs "whenever the hippocampus is not otherwise engaged in encoding
  activity" (P29-30). Replay joins parts that were met apart and shows a part seen but not walked (A10-066); in
  people a nap raised the linking of items never shown together, with the reaction times of direct recall
  (P29-18) [account]. Standing: a hypothesis; the same review says the distinction "is not particularly useful"
  where replay simply fetches what the present choice needs (lines 297 to 298) [opened].
- In the kit: reading the record again at two moments. As a rule: at a decision in the job (which place next,
  which variant) what is fetched is local and forward (what this choice touches and what follows from it); in
  idle time what is gone over is spread over the whole record and serves the standing store; whenever a worker
  or a slot is not taking in new work it falls to the second; going over joins entries that were made apart
  into one that no single step produced.
- Law carried: none in numbers. The switch is the state of engagement, not a controller.
- Condition carried: a record already built and rules already known (the field: the forward kind needs an
  established map): met after the map is made, not in the first minutes of a job on unknown code.
- Size carried: none.
- Group: 9 (f)
- Competes with, depends on: the record's group 8, point 6 (what a model derives from several workers' outputs
  is the weakest kind of statement: the joining of entries is of that kind); S8b-25.
- Opened: `olafsdottir-2018` lines 274 to 302.

### S8b-27. The planner and the habit: which of two ways of deciding acts, and what the habit cannot see
- From: A10-057 (HP-K), A10-077 (section 6, the finisher's question).
- In the field: one way of deciding chains a learned model of what leads to what; the other has stored what to
  do in each state and changes only by meeting that state again, "possibly many times" (A10-057) [account].
  **Law** (Daw, Niv and Dayan, as the textbook gives it): "Each process proposes an action, and the action chosen
  for execution is the one proposed by the process judged to be the more trustworthy of the two as determined by
  measures of confidence that are maintained throughout learning. Early in learning the planning process ... is
  more trustworthy because it chains together short-term predictions which can become accurate with less
  experience ... But with continued experience, the model-free process becomes more trustworthy because planning
  is prone to making mistakes due to model inaccuracies and short-cuts necessary to make planning feasible, such
  as various forms of 'tree-pruning'" (`sutton-barto-cmu`, chapter 14, lines 1474 to 1485) [opened]. **Sizes:**
  rats trained to 100 rewarded presses stopped pressing when the reward was made worthless; rats trained to 500
  did not: "devaluation had little effect on their lever-pressing; in fact, if anything, it made it more
  vigorous" (lines 1450 to 1466) [opened]. The model can be learned with no reward at all (A10-057). "Other ideas
  have been proposed for how animals arbitrate" (lines 1485 to 1488) [opened].
- In the kit: for a kind of place, either a worker plans the change from the map (a model request) or a program
  applies a stored rule (a habit: a codemod, a template, a kept answer). As a rule: both are scored on the same
  cases; the one with the higher measured confidence for that kind acts; a habit is blind to a change in what is
  wanted, so a change of the request or of the code under it sends its kinds back to planning (S8b-29 is the
  signal).
- Law carried: act by the larger of two confidences, each kept per kind and updated by outcomes; planning's
  errors grow with the depth of the chain and with pruning, the habit's fall with the number of cases met. The
  count at which they cross is per kind and is measured, not read.
- Condition carried: enough repeats of a kind for a habit to be scored: the same sparsity condition as S8b-33.
  A confidence that is calibrated: not known for a model's plan.
- Size carried: the field's 100 against 500 repeats for the turn to habit, in one task. The record's 9 (f) holds
  this pair; the arbitration law above is given here in the text's own words.
- Group: 9 (f)
- Competes with, depends on: the record's published-systems A3 (a model's steps that come out the same every
  time are a program); group 6, 1 (b) (the cascade of model strength: a habit is the cheapest level of it).
- Opened: `sutton-barto-cmu/text-ch14.txt` lines 1440 to 1492.

### S8b-29. The surprise signal: one broadcast number, the outcome against what was expected
- From: A10-058 (HP-L).
- In the field: a reinforcement signal is not the reward: "the reinforcement signal at time t is the TD error":
  the reward plus the (discounted) value of the new state minus the value of the old (`sutton-barto-cmu`,
  chapter 15, lines 177 to 182) [opened; the Greek letters are lost in the copy]. Such errors "signal
  discrepancies between current and earlier expectations of reward over the long-term" (lines 195 to 200)
  [opened]. The cells that carry it answer an unexpected reward, stop answering a reward once it is predicted,
  answer instead "the earliest predictors of" it, and fall "below baseline if a reward ... is omitted" (lines
  637 to 638, by the search) [opened in part]. **Sizes:** one such cell "makes roughly 500,000 synaptic contacts"
  (line 414), 100 to 1,000 times a typical cell's (A10-058) [account]. **Cannot:** "it is unlikely that a unitary
  master reward signal ... exists" (lines 172 to 175) [opened]; when a reward comes early the predicted dip does
  not follow; the signal may be a vector (A10-058) [account].
- In the kit: one number per checked place: the check's result minus the pass share expected for that kind of
  place (Q8). As a rule: nothing is updated where the result is as expected; where a pass was expected and the
  check failed, the number is negative and it is sent to every part that keeps an expectation about that kind
  (the habit's confidence of S8b-27, the standing entry of S8b-24, the allocation of S8b-32); the signal moves
  to the earliest step that predicts the result, so that a kind known to fail is caught where it is recognised
  and not where it fails.
- Law carried: delta = result + expected worth of what follows - expected worth before. The result becomes pass
  or fail; the worths become the expected pass shares held per kind. No counterpart is needed for the discount.
- Condition carried: an expectation held per kind before the check runs: not met until Q8 is measured per kind.
  One signal for all receivers: met by a program that writes it once to the record.
- Size carried: none; the field's width of broadcast (one sender, half a million receivers) is its own.
- Group: 9 (f) (touches 5, point 8: a setting that returns to its base)
- Competes with, depends on: S8b-19 (newness read from the tag, early and inexact); S8b-22; S8b-27.
- Opened: `sutton-barto-cmu/text-ch15.txt` lines 172 to 204.

---

### S8b-30. One entry answers many cases: the law of count, and what breadth costs
- From: A9-106 (IR-A, a match rests on a few positions), A9-107 (IR-A, breadth and strength), A9-108 (IR-A, the
  law of count), A9-109 (IR-A, not predictable), A9-129 (IM1).
- In the field: there are far more possible targets than cells. **Law:** T(p) x N = P(t) x T, "because both
  sides describe the total number of recognition specificities", so F(p) = P(t)/N: "the frequency of T cell
  clones responding to a particular peptide equals the frequency of presented peptides stimulating a particular
  T cell clone" (`frank2002-book` lines 2128 to 2143) [opened]. **Sizes:** N about 20^9 x 10^-2 = 5 x 10^9
  presentable pieces; with 10^8 cells, each unique and each piece met by one cell, a receptor must still bind
  at least 50 pieces, "a gross underestimate": "the magnitude of the recognition problem demands some
  degeneracy"; with the measured F(p) of about 10^-4, one receptor binds about 5 x 10^5 pieces, and binds "a
  second, randomly chosen epitope" with that same chance (lines 2156 to 2181) [opened]. A match rests on about
  5 of the 15 positions in contact; one change among them cuts binding by 10^2 to 10^3 (A9-106). How many
  targets an entry is seen to match depends on its strength and on how demanding the conditions are; under
  demanding conditions the weak binder is the more selective, and the order can reverse (A9-107). A match
  cannot be predicted from structure (A9-109) [account].
- In the kit: a standing store of E entries (lessons, rules, checks) against N kinds of case, each case to be
  met by c entries. As a rule: breadth is not a defect of an entry but what the count forces; an entry matches
  on a few features; the same breadth makes it match cases it was not made for at the rate P/N.
- Law carried: E x P = c x N: P the kinds one entry matches. The chance that an entry fires on a kind it has no
  bearing on is the same P/N that makes it cover its own.
- Condition carried: matching by a few features: a choice of the kit. A count of N: not known for kinds of place
  or of fault in a real repository.
- Size carried: for illustration [mine]: 10,000 kinds, 200 entries, 2 entries wanted per kind: each entry has to
  match 100 kinds, and on any one kind 2 entries fire, wanted or not.
- Group: 9 (b) (touches 4)
- Competes with, depends on: S8b-13 (a separating key makes P = 1); S8b-32 (how the E entries are shared out);
  S8b-34 (a second signal is what tells a wanted firing from an unwanted one).
- Opened: `frank2002-book` lines 2128 to 2185.

### S8b-32. Sharing out a fixed store: equal marginal saving, a share flatter than the need, nothing for the rare, and a local rule that gets there
- From: A9-120 (IR-F, equal marginal saving), A9-121 (IR-F, no cross-reactivity), A9-122 (IR-F, with
  cross-reactivity), A9-123 (IR-F, the Gaussian case), A9-124 (IR-G), A9-130 (IM2), A9-131 (IM3), A9-132 (IM4).
- In the field: (a model) the wait for the first recognition of a target is exponential in how well it is
  covered (`mayer2015-arxiv`, appendix A, lines 482 to 513) [opened]; the cost is convex in the repertoire, so
  there is one best one (appendix B). **Laws:** at the best one, "all partial derivatives of the cost with
  respect to the receptor probabilities should thus be equal to the same value", and for a type that is absent
  the derivative is the smaller gain (appendix D, lines 612 to 631) [opened]; with no overlap between types the
  solution is P_r = max{h_r(-lambda/Q_r), 0} (lines 672 to 685) [opened]; for harm growing as the wait to the
  power alpha the share goes as the need to the power 1/(1 + alpha) (main text, lines 162 to 165) [opened]:
  "steeper cost functions imply more flattened distributions"; for harm that levels off, "a square root as for
  linear cost, but with a cut-off at low probabilities ... because there is little benefit to having receptors
  recognizing rare" targets (lines 195 to 205) [opened]. With overlap between types it is the coverage that
  follows the formula, and the store itself comes out as separate peaks about one match-width apart, for every
  shape of match tried and with correlated need (captions of figures 6, 8, 9, lines 507 to 515, 653 to 662, 707
  to 715) [opened]. In the Gaussian case the store's spread squared is (1 + alpha) x (spread of need)^2 - (match
  width)^2, and past a match width of (spread of need) x sqrt(1 + alpha) a single type is best (A9-123)
  [account]. **No planner:** each type growing in proportion to the stimulation it gets and dying at one common
  rate, dN_r/dt = N_r [sum over targets of need x availability x match - d], has the best store as its stable
  state provided the availability falls with coverage as the marginal saving does; for scale-free availability
  the cost "always decreases with time" and the end is "the global minimum" (appendices F and G, lines 922 to
  974) [opened]. **Conditions:** a fixed need; no forbidden set; independent meetings; alpha is a quotient of two
  growth rates and is not measured; the time to get there is not given.
- In the kit: every fixed budget spent on being ready: which prefixes are kept loaded, which lessons and checks
  are kept, how idle-time work is split (S8b-25). As a rule: budget goes where the last unit saves most, until
  the savings are equal; shares are flatter than the frequency of need when waiting gets costlier the longer it
  lasts; when a miss costs a bounded amount, kinds under a cut-off get none; entries that answer like cases are
  kept about one match-width apart; and a rule per entry, with no computation over the whole, reaches the same
  split: each entry's weight grows by (need it answers x how unmet that need is) and all shrink at one rate.
- Law carried: b_i proportional to f_i^(1/(1 + alpha)) above the cut-off; b_i = 0 below it. Per entry:
  w_r <- w_r + w_r (sum over kinds of f x unmet x match - d). f is how often a kind is needed; alpha how the
  cost of a miss grows with the wait; d the common shrink rate, which fixes the common marginal value.
- Condition carried: a fixed need: not met across changes of the code (S8b-33 is the changing case). The form
  of the cost of a miss: for a prefix it is one cold read, bounded, so the cut-off form applies (the record's
  9 (b) says so); for a lesson whose absence lets a fault through it grows with the size of the job (group 3,
  point 1), and the flatter form applies.
- Size carried: for illustration [mine]: needs of 64, 25, 9 and 2 % at alpha = 1 get 46, 29, 17 and 8 % of the
  budget. The cut-off's place depends on the cost function and is not computed.
- Group: 9 (b) (touches 4, point 7)
- Competes with, depends on: the record's section 5, row 2 (how much is prepared ahead); S8b-25; S8b-21
  (priority by counts of use).
- Opened: `mayer2015-arxiv` lines 155 to 205, 479 to 515, 606 to 717, 922 to 975.

