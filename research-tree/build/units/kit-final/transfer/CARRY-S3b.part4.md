---

## Part 4. Parallel maps, tools side by side, environments, limits, grading and accounting (X-101 paper-qa, X-102 aviary, with entries of the other archives)

Nothing in the paper-qa, aviary or virtual-lab archives was opened here (the brief's note on `ACC-AR4` and
`ACC-AR5`); blocks that rest on them alone say "account only".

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

### S3b-42. In a parallel map with more members than are needed, a failed member is classified, retried once with its failure shown, or dropped
- From: `ACC-AR5` AR5-9 (X-101 `src/paperqa/core.py` 127 to 400).
- In the field: an error in making one context is of three kinds: a reply not in form (retryable), a timeout (not),
  a failure of the provider (not). A retryable failure is tried once more with "In a prior attempt, we failed with
  this failure message: ..." added; a second failure, or one that is not retryable, returns no context: "feel free
  to just ignore this message, as many contexts are concurrently made and we're not attached to any one given
  context". The failed attempt's usage travels on the error "so we can cost track across retries". Law: `if not
  exc.retryable: ... return None`; else one more call; "Failed twice to create a context". Sizes: one retry [all
  account].
- In the kit: among the M variants of a place, or the k chunks of S3b-41, a member that fails is not mended. A rule
  the kit could follow: classify the failure by a program; one more try, with the failure shown, for a fault of
  form only; then the member is dropped and its tokens stay in the count.
- Law carried: tries at most 2 for a fault of form and 1 for any other; the map goes on with the members that
  remain. It holds because there are more members than are needed.
- Condition carried: met wherever the kit runs in excess (the record's group 4: M variants from the pass share;
  group 2: places prepared in excess). Broken for a place that has one attempt and no spare, where a dropped member
  is a hole. Not known: the share of members lost at the kit's widths.
- Size carried: one retry.
- Group: 4 (excess as the routine). Also 3 (point 4, few tries).
- Competes with, depends on: S3b-27; S3b-10; S3b-30; S5b-23 (a cut attempt is dropped, not mended). Depends on
  S3b-56 for the count.
- Opened: account only.

### S3b-43. Tools declare whether they may run side by side; one action's calls run under a reader-writer lock; the replies come back in the order of the calls
- From: `ACC-AR5` AR5-5 (X-101 `src/paperqa/agents/tools.py` 95 to 114, 225 to 275, 389 to 430; `agents/env.py` 309 to
  346), AR5-22 (X-102 `src/aviary/env.py` 161 to 356; `src/aviary/utils.py` 534 to 578; `src/aviary/tools/base.py`
  353 to 366).
- In the field: each tool carries a flag that says whether it may run at the same time as other tools. The
  environment runs all tool calls of one model action together; a call takes a read lock if its tool is safe and a
  write lock otherwise; the lock "allows execution of multiple readers or a single writer. When a writer is
  executing, it will block all readers and writers". Law: `concurrency_lock.read_lock() if tool.concurrency_safe
  else concurrency_lock.write_lock()`; a writer waits `while self._writer or self._readers > 0`, a reader `while
  self._writer`; the replies are returned `sorted(..., key=lambda x: call_ordering.index(x.tool_call_id))`,
  whatever order they finished in. Conditions: a call to a tool that does not exist is answered without running; an
  exception in a tool is raised or, if so set, returned to the model as text; the flag's default is "safe" in the
  framework and "not safe" in the system built on it ("Be careful when enabling"), whose search tools set it with
  the reason "The only stateful operation on the state is docs.aadd_texts, which itself is concurrency safe"; the
  rule is also written into each tool's description for the model ("do not call this tool in parallel with
  itself"); the lock is made anew for each action, so it orders calls within one action only; two races are left
  open in comments ("TODO: eliminate race condition here if agent calls 2+ times in parallel with opposite ...
  values"). Sizes: a time limit per tool call, none by default [all account].
- In the kit: the operations of a round sorted into those that only read (reads, searches, checks that write
  nothing) and those that write (a landing, a rebuild of the map). A rule the kit could follow: readers run
  together, a writer runs alone, and each kind of operation carries its class with the reason for it.
- Law carried: readers together; a writer alone, after the readers in flight. [mine] The time spent under the write
  lock is part of the share s of the record's group 1. Replies in the order of the calls: S3b-26's slot rule again.
- Condition carried: met by v2's shape: workers propose and never write, so all of a worker's operations are
  readers and the landing is the one writer. A wrong "safe" is a race, and the field lists two it has not closed.
  The lock's reach is one action of one agent; between workers it gives nothing, and there the record's group 10
  (an owner for every text before the work; version checks as the guard) is the mechanism.
- Size carried: none.
- Group: 10 (several acting on one state). Also 1 (point 3: no step that every piece passes one at a time, the
  writers excepted).
- Competes with, depends on: S3a-1 (every write checked against the versions read); S3a-6 (declared reach admitted
  by a program); S3a-29 (independent calls run at once); S2-39 (one writer for each item); the record's section 5,
  row 6.
- Opened: account only.

### S3b-44. Results stay in the environment under short keys and the model passes keys; every return carries a status line a program computed
- From: `ACC-AR5` AR5-26 (X-102 `src/aviary/tools/argref.py` 14 to 289), AR5-6 (X-101 `src/paperqa/agents/tools.py`
  27 to 92; `agents/env.py` 247 to 290, 309 to 312), AR5-7 (`agents/tools.py` 109 to 210).
- In the field: a tool's arguments can be "a string key into a refs dict instead of the full object. This can
  prevent LLM-powered tool selections from getting confused by full objects". A result is stored in the state under
  a new short identifier and the model receives only "<key> (<type>): <value>"; a list is stored as one key per
  item; a key that is not in the store is reported back. One state is shared by all tools, and every tool's return
  ends with a computed line: "Status: Paper Count={total} | Relevant Papers={relevant} | Current Evidence={evidence}
  | Current Cost=${cost:.4f}". A repeated search is continued by the environment: per query it keeps how far it has
  paged (`self.previous_searches[search_key] += self.settings.agent.search_count`), and the model is told to repeat
  "a maximum of twice". Law: relevant evidence = contexts with a score above zero. Sizes: an identifier of 8 hex
  characters; a page of 8 [all account].
- In the kit: a worker handles the ids of places, proposals and findings, not their content; the harness keeps the
  content and the cursor; each reply to a worker ends with a status a program computed from the ledger. A rule the
  kit could follow: nothing a program can hold or compute is asked of the worker's window.
- Law carried: [mine, by R1] an object costs the window its key and a short form, not its length, at every later
  request. Status = a function of the state, computed at each return. cursor(query) = cursor(query) + page.
- Condition carried: met by v2's state on the work. Not known: nothing here.
- Size carried: 8 characters a key.
- Group: 8. Also 9 (what a worker is given to see).
- Competes with, depends on: S2-38 (large results passed as a handle); S2-7; S5b-38 (results kept outside the
  window); S3b-18.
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

### S3b-46. A model per role, the cheaper one on the map and summary steps; a temperature per kind of run
- From: `ACC-AR5` AR5-20 (X-101 `src/paperqa/settings.py` 603 to 690, 756 to 822); `ACC-AR3` AR3-22 (X-097 `LLM.py` 1
  to 187); `ACC-AR4` AR4-7 (X-098 `src/virtual_lab/constants.py` 49 to 50; `run_meeting.py` 47).
- In the field: one system has three model roles with separate settings: the agent that picks tools, the model that
  writes the answer, the model that summarises and scores each chunk; the embedding model is a fourth. Another
  sends every call through one entry point that routes by the model's name, logs each call with its prompt, its
  reply and both token counts, and sends summarising work to a named older, cheaper model at low temperature. A
  third sets the model per agent and has two named temperatures, one per run. Law: none stated. Sizes: temperatures
  0.01 for summaries, 0.5 by default in the second system; 0.2 "consistent" and 0.8 "creative" in the third; a
  reply limit of 2,000 tokens in the second [all account].
- In the kit: the record's group 6, 1 (b): each kind of work at the least model strength that passes it. The entries
  give the roles three codes separate (choose the next step; write; summarise and score), not a law.
- Law carried: none in numbers.
- Condition carried: met by the repository's routes by kind of job (CLAUDE.md rule 5). Not known: the pass share per
  model and kind of place (Q8), without which the record's cascade cannot be computed.
- Size carried: none.
- Group: 6 (1 (b)).
- Competes with, depends on: S3a-22 (a model per role); S5b-22 (a cheaper worker makes width affordable); the
  record's group 4, point 3 (variants made different on purpose: a higher temperature is one named source of
  difference).
- Opened: account only.

### S3b-47. A time limit on every unit, and what is done at the limit: fail and run again, keep the partial output, answer once from what there is, or kill
- From: `ACC-AR1` AR1-24 (X-093 `G/ds/OutFormatter.scala` 25 to 96; `G/ds/GenomicDataset.scala` 775 to 778);
  `ACC-AR5` AR5-4 (X-101 `src/paperqa/agents/main.py` 155 to 183; `settings.py` 651 to 657).
- In the field: (a) A piped program that exits with an error fails the task: `throw new RuntimeException("Piped
  command %s exited with error code %d."...)`. With a time limit set, a partition that runs past it is destroyed
  and what it has given so far is kept: "If the partition times out, the partial results will be returned, and no
  exception will be logged" [opened]. As the lines stand, the wait after the output has ended is
  `process.waitFor(timeLeft(timeout), ...)` with `timeLeft` = `(timeout * 1000L) - currTime`, where `currTime` is
  the clock's time and not the time elapsed [opened]: the value is negative, so a program that has not yet exited
  at that moment is destroyed and counted as exit code 0. (b) Every run of the literature agent is inside a time
  limit; a timeout gives the status truncated and any other exception the status failed; then, if the run was
  truncated or never called the answer tool, the wrapper calls the answer tool once on the state as it is: "Fail
  over after truncation (too many steps, timeout): just answer" [account]. In the blocks above: a task limit of 30
  minutes followed by a rerun (S3b-10); 600 s on a thread that cannot be stopped cleanly, and in the same system's
  older form a process that is terminated and, one second later, killed (S3b-29, S3b-40); 300 s per call and 600 s
  per cell (S3b-40). Sizes: 500 s by default in (b), "Matches LangChain AgentExecutor.max_execution_time"; none by
  default in (a).
- In the kit: the lap of time of a place (the record's group 2, point 4). The record's rule says what fires at the
  lap (a second start, the first to pass kept); these entries say four things that are done to the first.
- Law carried: at t > L: (fail, run again) or (keep what there is, no error) or (one forced finish on the state as
  it is) or (kill). No law says which; each has a condition.
- Condition carried: "keep what there is" holds where a part of the output is itself a valid, shorter output (the
  field's records are independent); a part of a code change is not (the record's group 7: a failed attempt leaves
  half-made edits). "Answer once from what there is" has a counterpart only where a unit may answer "unsure"
  (S3b-53). A clean kill needs a unit in a process of its own (S3b-40). Not known: L, a multiple of Q13.
- Size carried: the field's limits are 300 s, 500 s, 600 s and 30 minutes, with one second of grace.
- Group: 2 (the lap of time). Also 7 (the way out), and new: running unattended.
- Competes with, depends on: S5b-23 (a cut attempt is dropped, not mended); S2-11 (a second copy of a slow task);
  S3b-25; S3b-23.
- Opened: `G/ds/OutFormatter.scala` 36 to 72; `G/ds/GenomicDataset.scala` 770 to 779.

### S3b-48. How an episode ends: a completion call, a cap on answer attempts after which success is unknown, and a call by which the worker clears all it has gathered
- From: `ACC-AR5` AR5-12 (X-101 `src/paperqa/agents/env.py` 295 to 346; `agents/tools.py` 405 to 440), AR5-13
  (`agents/tools.py` 389 to 402, 691 to 712).
- In the field: an episode is done when a completion call appears among a step's replies. If a cap on answer
  attempts is set and passed, the episode is also done, with success marked unknown: "we cannot determine success
  because we're not calling the complete tool". A reply that is no tool request gets "You must call tools to
  proceed." and the episode goes on. The completion call records the worker's certainty. A further tool empties the
  gathered contexts, "useful when repeatedly failing to answer because the existing evidence may unsuitable for the
  question", "Only invoke this tool when the current evidence is above zero"; it does not remove the documents.
  Sizes: no cap by default; five tools by default (search, gather, answer, reset, complete), the last always placed
  last [all account].
- In the kit: who ends a worker's run, and what a worker may throw away. The entries give three endings with three
  states, and one discard that the worker itself decides.
- Law carried: completed (success stated by the worker); capped (success unknown); truncated (by the caller).
  Reset: gathered context becomes empty, sources stay.
- Condition carried: the record's group 3 has a reset between looks and a discard decided by the harness after one
  or two tries; here the worker decides, and the account shows the session's contexts cleared and says nothing of
  the agent's own list of messages, where the old evidence may still stand [mine]. Not known: whether a model
  resets when it would help.
- Size carried: none.
- Group: 7 (the end of a pass; the way out). Also 3.
- Competes with, depends on: S3a-14 (who may end a run); S3b-47; the record's group 3, point 4. Depends on S3b-44.
- Opened: account only.

### S3b-49. Each task is a fresh environment behind a reset-and-step contract; a failure stays inside its environment; idle ones are closed
- From: `ACC-AR5` AR5-21 (X-102 `src/aviary/env.py` 45 to 159, 358 to 412), AR5-24 (`env.py` 417 to 540), AR5-25
  (`src/aviary/dataset_server.py` 35 to 277; `env_client.py` 33 to 126), AR5-31 (`src/aviary/functional.py` 13 to 85).
- In the field: "An environment is a stateful place where agents use tools and make observations. Tools are housed
  in the environment because they can interact with the environment." A reset returns the first observations and
  the tools; a step takes one action and returns "new observations, instantaneous reward for this action, a flag
  symbolizing if the episode is done, and a flag symbolizing if the episode was truncated". An environment can be
  made from a start function and a list of tools that set reward and done in the state. A dataset hands out a new
  environment per task, in batches of a set size, by split. Served over a network, each environment is kept under
  a fresh identifier with the time of its last use; an exception inside one becomes an error reply with the trace:
  "If an environment fails, we don't want to tear down the whole server"; closing untracks it even if the close
  fails; stale ones are taken out under the lock and closed outside it, "so the cleanup doesn't block other
  endpoints"; on the client's side a timeout or a bad reply becomes a message to the agent and ends the episode.
  Law: stale when `now - last_used > req.last_used`. Sizes: stale after 3,600 s by default; client time limit 300
  s, "None means no timeout, which is not a good default" [all account].
- In the kit: a place as an environment: it holds its state and its tools, and any worker can step it. A rule the
  kit could follow: a new one per place; "done" kept apart from "cut short"; a fault in one never ends the
  dispatcher; one unused for a set time is closed by a program.
- Law carried: step: action to (observations, reward, done, truncated). Stale if now - last_used > A.
- Condition carried: met by v2's state on the work. S5b-17 and S5b-18 carry the paper's side (one interface; the
  worker as a function); the code adds the containment and the reaping.
- Size carried: A = 3,600 s in the field.
- Group: new: one narrow interface between the parts. Also 8, and 5 (partitions against one failure taking the
  rest).
- Competes with, depends on: S5b-17; S5b-18; S3a-53; S5b-29 (a fault stays in its station).
- Opened: account only.

### S3b-50. An index built by a program before the run: a content hash per file, a failure recorded and saved at once, bounded width, commits in batches
- From: `ACC-AR5` AR5-14 (X-101 `src/paperqa/agents/search.py` 260 to 436, 487 to 720; `settings.py` 508 to 602).
- In the field: the source folder is indexed file by file under a semaphore. A file already listed, with an equal
  hash of its body, is skipped. A file whose parsing fails is marked as an error and the index is saved at once,
  "so we 1. can resume the build without rebuilding this file if a separate process_file invocation leads to a
  segfault or crash. 2. don't have deadlock issues after"; such failures are not retried. The commit is left to the
  caller "to allow for batching". Files gone from the folder are removed from the index. Contention for the index's
  lock is retried with random, growing waits. Sizes: 5 files at once; a commit every file by default; up to 1,000
  tries for the lock, each wait at most 60 s; a warning above 999 files; a page limit of 1,280,000 characters, "10X
  larger than a 128k tokens context limit" [all account].
- In the kit: v2's part 1 (the map), built before a round. A rule the kit could follow: per file, skip on an equal
  hash; on a failure mark the file and save; commit every B files.
- Law carried: build(file) unless listed with an equal hash; a failure is a stored state of the file, not a reason
  to stop or to try again; w files at once.
- Condition carried: met; all of it is a program's work. It is the preparation of the record's group 2 made by a
  program (no tokens), which that group says holds in excess.
- Size carried: w = 5, B = 1 in the field.
- Group: 2 (preparation finished before the work). Also `new: invalidation and reuse` (S1's group) and 8.
- Competes with, depends on: S3b-28; S2-28. S3b-31 and S3b-55 depend on it.
- Opened: account only.

### S3b-51. Several sources asked at once for the same facts and merged field by field by fixed rules; stages in order, with a stop as soon as enough is known
- From: `ACC-AR5` AR5-17 (X-101 `src/paperqa/clients/__init__.py` 20 to 263; `src/paperqa/types.py` 1267 to 1343).
- In the field: a document's facts are looked up in stages. Within a stage all providers are asked at the same
  time and their results summed, the sum being a merge field by field: the record with the later date preferred,
  the longer list of authors kept, the larger count kept, lists of sources joined. Stages run in order and stop
  once every field asked for is present. If nothing is found the document is kept as it was. Law: `max(self_value,
  other_value)` for counts and dates; stop when `not all_doc_details.is_hydration_needed(...)`. Sizes: two
  providers and one post-processor by default, five providers with all; a request limit of 10.0 s [all account].
- In the kit: a fact asked of several sources at once (two analysers; the map and a search) and joined by a
  program's rule per field. A rule the kit could follow: where findings are records with fields, the join is a
  fixed function of two records that gives the same result in either order.
- Law carried: merge(a, b) = merge(b, a) field by field (larger, longer, union), so results can be joined in any
  order and at any width: the record's "table plus table" (group 1, point 3). Stop when the need is met.
- Condition carried: met for findings that are records. Broken for findings that are edits of text, which have no
  such per-field rule.
- Size carried: none.
- Group: 1 (point 3, a join with no order). Also 4 (proposers of unlike kinds).
- Competes with, depends on: S3b-6 (the best by score at a position); S3b-38 (a merge by a model); S3b-53 (a
  vote); S3a-12.
- Opened: account only.

### S3b-52. A run is branched by copying its whole environment
- From: `ACC-AR5` AR5-19 (X-101 `src/paperqa/agents/env.py` 208 to 245, 348 to 387).
- In the field: the environment can be copied whole: the state and the settings are copied, the model objects are
  made anew by value and the tools made against them, because "We don't know the side effects of deep copying a
  litellm.Router"; the question is shared, "since we read only". Law: none. Sizes: none [all account].
- In the kit: M variants started from one state of a place. A rule the kit could follow: the state is copied by a
  program and each copy goes its own way; what only reads is shared.
- Law carried: none from the entry. The record's law for this arrangement is C6's coupled form (when the first run
  crosses, "we restart all of the simulations from that intermediate state", lines 526 to 529) [record].
- Condition carried: met: a state kept on the work can be copied; on the platform a fork reads its parent's cached
  prefix (Q4 names forks). Not known: Q5.
- Size carried: [mine, by the record's group 4, point 1] M branches cost M times one cached read of the shared state
  plus one output each.
- Group: 4.
- Competes with, depends on: S3b-38 (branches merged afterwards); S2-18 (rounds restarted from chosen points).
- Opened: account only.

### S3b-53. Grading with a third outcome, "unsure": two measures, a worth for each outcome, and a vote over stored runs
- From: `ACC-AR5` AR5-27 (X-102 `src/aviary/utils.py` 46 to 98, 180 to 256, 319 to 521), AR5-29
  (`packages/labbench/src/aviary/envs/labbench/task.py` 19, 57 to 166).
- In the field: an answer is graded in one of four ways: exact, contained, a model's yes or no, a model's score
  over a maximum. A multiple-choice answer is first matched to an option exactly, else a model is asked for "ONLY
  THE VERBATIM TEXT OF A FIXED OPTION"; the outcome is correct, unsure (the option provided for it) or incorrect.
  Law: "accuracy = (num correct) / (num questions) and precision = (num correct) / ((num questions) - (num
  unsure))". Over stored snapshots of graded runs, grouped by question, the answers are counted and the consensus
  compared with the right answer; runs with no answer can be left out of the vote. Conditions: the options are
  shuffled by a seed and not shuffled again on reload; the counting function is in a package outside the archive;
  the line that decides which snapshots are stored reads, as written, `if transition.done and not
  transition.failed: return`. Sizes: the grading model at temperature 0; a maximum score of 10; the worths of the
  three outcomes are 1.0, 0.1 and -1.0 (S3b-54) [all account].
- In the kit: the record's group 7, point 1 (a worker hands back, named, what it does not do right) needs a place
  for the hand-back in the count. A rule the kit could follow: two measures side by side, places right over all
  places, and places right over places landed.
- Law carried: accuracy = c / N; precision = c / (N - u). In the kit: N places, u handed back, c landed right; 1 -
  precision is the record's e (the share of landed places still wrong). [mine] Under the worths 1 : 0.1 : -1 an
  answer is worth more than "unsure" only when its chance p of being right has p - (1 - p) > 0.1, that is p > 0.55.
- Condition carried: S5b-19 carries the paper's statement that "unsure" has a worth; the code gives the two
  measures and the vote. For the vote the record's condition stands (group 4, point 4: agreement among variants
  counts only where the request fixes one right answer), and S5b-20 has its measured ceiling. Not known: whether a
  model's "unsure" follows its being wrong on code (the record's group 7, last line).
- Size carried: the break-even of 0.55 under the field's worths [mine].
- Group: 7 (point 1). Also 3, and new: measuring the result.
- Competes with, depends on: S5b-19; S5b-20; S3b-47 (the forced answer); S3b-51.
- Opened: account only.

### S3b-54. A check that could not run fails the unit instead of marking it wrong
- From: `ACC-AR5` AR5-28 (X-102 `packages/labbench/src/aviary/envs/labbench/env.py` 37 to 159).
- In the field: the worth of an episode is given at its end, zeros before. If the grading itself fails (the
  account's example: the grading service is down), the exception is not suppressed: marking the run incorrect "can
  negatively reward what otherwise was a good trajectory ... We don't want 'bad' offline data"; letting it raise
  "leads to the trajectory failing, and removes it from the learnable pool. This is the only safe default
  behavior". Law: returns are zeros and then the final worth. Sizes: worths `{"correct": 1.0, "unsure": 0.1,
  "incorrect": -1.0}`; discount 1.0 [all account].
- In the kit: a place whose check did not run is neither passed nor failed. A rule the kit could follow: it is void,
  goes back to the queue, and is counted in neither the pass share nor the fault share.
- Law carried: a check has three outcomes, pass, fail and did-not-run, and the third is never turned into either of
  the others.
- Condition carried: met: the kit's checks are programs whose exit says which of the three it was. Of the same
  family in the record: a layer that has not fired is taken as dead until tested (group 3, point 6).
- Size carried: none.
- Group: 3 (point 6). Also new: measuring the result.
- Competes with, depends on: S2-14; S3b-28 (work that ended on a failure of a resource never serves for reuse);
  S3b-23.
- Opened: account only.

### S3b-55. Preconditions checked by a program before any start
- From: `ACC-AR1` AR1-17 (X-094 `S/tools/QualityEncoding.java` 18 to 52; `S/utils/SAMRecordIterator.java` 47 to 98);
  `ACC-AR4` AR4-11 (X-098 `src/virtual_lab/run_meeting.py` 70 to 86); `ACC-AR5` AR5-30 (X-102
  `packages/labbench/src/aviary/envs/labbench/env.py` 81 to 128).
- In the field: (a) Before any call a meeting's shape is checked (a lead, at least one member, no duplicates, the
  lead not a member) and anything else raises; "these are the only checks the meeting engine makes. Outputs are not
  checked". (b) A task that names its sources is checked against the index's list of files before the run, and a
  task whose sources are missing raises with the question named; an empty list only warns. (c) Each piece's task
  guesses the encoding of its input from its first record (a value above 60 means the old encoding and every record
  is shifted by 31) and stops hard on a value that falls below zero; the guess rests on one record per piece, and
  an exception raised later in the piece "is logged and ends the iteration". In the blocks above: required files
  are checked before the job and the run stops with the list of those missing (S3b-11); a job refuses to start on
  an existing output (S3b-12); what cannot be submitted is refused before its record is stored (S3b-18). Sizes: 60
  and 31 [all account].
- In the kit: the record's group 8, point 4: every start is a start-up, and a program checks every precondition
  before it. The entries add cases and one weak form.
- Law carried: every input of a unit is checked before its first request, so a failed precondition costs no tokens.
  The weak form: a property guessed from the first item, with a hard stop only on an impossible value; what it
  cannot see is a wrong guess that never produces an impossible value.
- Condition carried: met: the preconditions of a place (its text exists at the version read, its checks exist, its
  prefix is live) are facts a program holds.
- Size carried: none.
- Group: 8 (point 4). Also new: enforcement outside the model.
- Competes with, depends on: S2-13 (errors raised at the earliest stage a program can see them); S3b-50; S3b-20.
- Opened: account only.

### S3b-56. Every call is counted when it is made, before its result is judged, and failed tries stay in the count; what a shared transcript costs
- From: `ACC-AR4` AR4-9 (X-098 `src/virtual_lab/utils.py` 161 to 296; `run_meeting.py` 245 to 257; `constants.py` 5
  to 47); `ACC-AR5` AR5-6 (X-101 `src/paperqa/agents/env.py` 309 to 312; `agents/tools.py` 83 to 88).
- In the field: after a meeting the tokens are counted again from the saved transcript: for each turn the input is
  the tokens of every earlier turn and the output the tokens of that turn; the longest single call is kept; the
  cost is input times its price plus output times its price. Conditions: it is an estimate with one tokenizer, not
  read from the service's reply; it leaves out the agents' system messages; it prices the whole meeting at the
  lead's model ("TODO: handle different models for different agents"). The account's reader adds: since each agent
  receives the whole earlier transcript, the input over a meeting grows with the square of its turns. In another
  system each action is recorded before it is checked, "so the cost gets recorded even if the action was the wrong
  type", and a failed attempt's usage is kept "so we can cost track across retries" (S3b-42); a third logs every
  call with its prompt and reply counts (S3b-46). Sizes: prices per token by model in a table dated in the code; 4
  epochs as a default for another cost [all account].
- In the kit: the measurements behind the record's Q6 and Q7. A rule the kit could follow: a call is added to the
  count at the moment it is made, whatever becomes of its reply, and a place's cost holds every try at it.
- Law carried: input(turn t) = the sum of the lengths of turns before t; over T turns of equal length l the input
  is l x T(T - 1) / 2. It is S3b-29's law with w0 = 0.
- Condition carried: the kit can do better than the field at one point: the reply's own usage figures give the
  tokens by kind (fresh, written to the cache, read from it, output), which an estimate from the transcript cannot.
  The repository's own note says such estimates run low and that counting is per message id.
- Size carried: [mine, for illustration] the 13 calls of S3b-37, each adding a prompt and a reply of 1 K together:
  1 K x 13 x 12 / 2 = 78 K of input beyond the openings; at 50 calls 1.2 M.
- Group: new: measuring the result. It is R1 of the record's section 2.2.
- Competes with, depends on: S3a-28 (tokens counted by kind, by model, at three levels); S3a-54; S3b-9.
- Opened: account only.

