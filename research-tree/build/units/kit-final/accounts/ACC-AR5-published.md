# ACC-AR5: published, engineered systems, the source archives of three systems (reader AR5, step 2 of the kit's final-design round, 10 December 2026)

Field: published, engineered systems. Existing account `research-tree/build/units/kit-redo/FIELD-PUBLISHED-SYSTEMS.md`:
head read (lines 1 to 60) and searched for `paper-qa`, `paperqa`, `aviary`, `aizynth`: none of the three archives has an
entry; the papers occur only in the list "On disk and not read by this session" (lines 181 to 183) and line 765. The
papers are written up in step 2's own accounts: PaperQA2 in `ACC-P11-published.md` (P11-1 to P11-19), Aviary in
`ACC-P12-published.md` (P12-1 to P12-13), AiZynthFinder in `ACC-P13-published.md` (P13-32 to P13-42); those were read
first, and the entries below give what the code shows beyond them or differently. Where an entry continues a paper
entry it names it. Each system in its own terms; nothing is carried over to any design. Only the software architecture
is read (rule 6 of the brief): how work is cut, searched, run side by side, checked, retried and joined, and what is kept
between steps.

Method (the brief's section "An archive"): members listed with `unzip -Z1`, read with `unzip -p` piped through
`awk 'NF{print NR": "$0}'`, so every place is `<member>` and a line range of that member as it stands in the archive
(blank lines skipped in the print, line numbers unchanged). Archives under
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\repos\<key>\<key>.zip`. Member
names below drop the archive's top folder (`paper-qa-main/`, `aviary-main/`, `aizynthfinder-master/`). Tests, bundled
data, documentation tutorials and the third-party packages are not read.

| id | key | archive members (all) | members read, with lines | entries |
|---|---|---|---|---|
| X-101 | paper-qa | 218 | see the head of the X-101 section | AR5-1 to AR5-20 |
| X-102 | aviary | 163 | see the head of the X-102 section | see below |
| X-104 | aizynthfinder | 212 | see the head of the X-104 section | see below |

---

# X-101. paper-qa (Future-House/paper-qa, branch main), source archive

Members read: `src/paperqa/agents/main.py` (441 lines, all), `src/paperqa/agents/tools.py` (712, all; 443 to 690 are
one further search tool whose docstring is a query-syntax manual, read as such), `src/paperqa/agents/env.py` (387,
all), `src/paperqa/core.py` (400, all), `src/paperqa/docs.py` (721: 156 to 721 read, 156 to 339 by control flow only),
`src/paperqa/settings.py` (1267: 95 to 163, 222 to 245, 508 to 602, 603 to 690, 756 to 822, 846 to 880, 1172 to 1267),
`src/paperqa/agents/search.py` (720: 260 to 436, 487 to 720), `src/paperqa/clients/__init__.py` (263: 20 to 263),
`src/paperqa/types.py` (1383: 1267 to 1345 only), `src/paperqa/prompts.py` (241: 52 to 160). Not read: `readers.py`,
`llms.py`, `utils.py`, `agents/helpers.py`, `agents/models.py`, the provider clients, the reader packages under
`packages/`, `contrib/`, `sources/`. The package depends on aviary (`from aviary.core import ...`, `agents/main.py`
lines 6 to 15) and on a separate package `lmi` for model calls and `gather_with_concurrency` (`docs.py` line 21), whose
code is not in this archive.

## AR5-1. One run: the index built once, then one of three kinds of agent over the same environment (X-101 paper-qa)
- What it is: `run_agent` builds or syncs the local search index once before any agent starts, "and then all tools
  won't need to rebuild it", only if the search tool is among the tools (`agents/main.py` 121 to 124). It then
  dispatches on the agent type: `"fake"` ("No agent, just invoke tools in deterministic order", line 88), an aviary
  `ToolSelector` (a model choosing tool calls), or an `ldp` agent run through a `RolloutManager` (lines 126 to 143). All
  three drive the same `PaperQAEnvironment` and end in the same timeout wrapper (AR5-4). The paper's non-agentic version
  (P11-1, "a hard-coded sequence of actions") is the `"fake"` type here.
- Law: dispatch order fake, then `settings.make_aviary_tool_selector(agent_type)`, then `settings.make_ldp_agent`,
  else `NotImplementedError` (lines 126 to 143). After the run: "if agent_status != AgentStatus.TRUNCATED and
  session.has_successful_answer is False: agent_status = AgentStatus.UNSURE" (lines 145 to 146).
- Sizes: default agent type `"ToolSelector"` (`settings.py` 623 to 624).
- Conditions: `reset` deliberately does not build the index, "as sometimes we asyncio.gather over this method, and our
  current design (as of v5.0.10) could hit race conditions because index building does not use file locks"
  (`agents/env.py` 274 to 277).
- Cannot do: an unknown agent type raises (line 143).
- Depends on: AR5-4, AR5-14.
- Place: `src/paperqa/agents/main.py` 91 to 152; `src/paperqa/agents/env.py` 274 to 290.

## AR5-2. The fixed-order run: three model-proposed searches, one gathering, one answer, a model-chosen completion (X-101 paper-qa)
- What it is: the `"fake"` agent asks the model for search queries, runs one `paper_search` step per query in turn,
  then one `gather_evidence` with the original question, one `gen_answer`, and lets the model fill in the `complete`
  call only (forced tool choice) (`agents/main.py` 235 to 253). The step cap does not apply to it: "Max timesteps ... is
  not applicable with the fake agent, ignoring it" (lines 198 to 202).
- Law: the sequence as coded, lines 240 to 253; status `SUCCESS` unless `has_successful_answer is False`, then `UNSURE`
  (lines 254 to 258).
- Sizes: `count=3` proposed searches (line 240); year ranges not passed ("TODO: make properly support year ranges",
  line 239).
- Conditions: none stated.
- Cannot do: no revision of the search after seeing results (the order is fixed, lines 240 to 253).
- Depends on: AR5-4, AR5-5.
- Place: `src/paperqa/agents/main.py` 186 to 260.

## AR5-3. The model-driven step loop: a step cap, and up to five attempts when the model's tool choice is malformed (X-101 paper-qa)
- What it is: the `ToolSelector` loop appends observations to a message ledger, asks the model for an action, steps the
  environment, and counts steps; at the cap it stops with `TRUNCATED` ("Agent didn't finish within {max_timesteps}
  timesteps, just answering"). A malformed selection is retried (`agents/main.py` 299 to 325).
- Law: `Retrying(stop=stop_after_attempt(5), retry=retry_if_exception_type(MalformedMessageError), ...,
  reraise=True)` (lines 309 to 316); `if max_timesteps is not None and timestep >= max_timesteps: return
  AgentStatus.TRUNCATED` (lines 302 to 307).
- Sizes: 5 attempts (line 310); `max_timesteps` default `None`, "Optional upper limit on the number of environment
  steps" (`settings.py` 669 to 672). The paper's 18-step cap (P12-11) is a run setting, not a code default.
- Conditions: only `MalformedMessageError` is retried (line 311); other errors go to the outer wrapper (AR5-4).
- Cannot do: none stated.
- Depends on: AR5-4.
- Place: `src/paperqa/agents/main.py` 263 to 327; `src/paperqa/settings.py` 669 to 672.

## AR5-4. Time limit and fall-over: a run that times out, fails, or never answered is made to answer once (X-101 paper-qa)
- What it is: every rollout runs inside a time limit. A timeout gives `TRUNCATED`; any other exception gives `FAIL`
  ("Trajectory failed."). Then, if the run was truncated or the answer tool was never called, the wrapper itself calls
  the answer tool once on the current state: "Fail over after truncation (too many steps, timeout): just answer"
  (`agents/main.py` 155 to 183).
- Law: `async with asyncio.timeout(settings.agent.timeout): status = await rollout()`; `if status ==
  AgentStatus.TRUNCATED or not env.state.query_tool_history(GenerateAnswer.TOOL_FN_NAME):` execute `gen_answer` with
  `handle_tool_exc=True` (lines 160 to 182).
- Sizes: `timeout` default 500.0 seconds, "Matches LangChain AgentExecutor.max_execution_time (seconds)" (`settings.py`
  651 to 657).
- Conditions: the fall-over runs after `FAIL` as well, when no answer was generated (lines 171 to 173).
- Cannot do: none stated.
- Depends on: AR5-6 (the tool history it reads).
- Place: `src/paperqa/agents/main.py` 155 to 183; `src/paperqa/settings.py` 651 to 657.

## AR5-5. Tools declare whether they may run side by side; the environment runs a step's calls concurrently (X-101 paper-qa)
- What it is: each tool class carries a flag `CONCURRENCY_SAFE`, default `False` ("Whether the tool can be called
  concurrently with other tools. Be careful when enabling."). The search tools set it `True`: "The only stateful
  operation on the state is docs.aadd_texts, which itself is concurrency safe" (`agents/tools.py` 102 to 114, 446 to
  447). The flag is passed into the tool object (`Tool.from_function(fn, concurrency_safe=...)`, `agents/env.py` 71 to
  72), and the environment executes all tool calls of one model action with `concurrency=True  # We allow tools to
  define their own concurrency` (`agents/env.py` 321 to 329). The rule is also stated to the model in each tool's
  description: search "can be called concurrently"; gather and answer "Feel free to invoke this tool in parallel with
  other tools, but do not call this tool in parallel with itself"; reset "does not make sense to call this tool in
  parallel with other tools"; complete "Do not invoke this tool in parallel with other tools or itself" (`agents/tools.py`
  131, 230, 329, 397, 421).
- Law: as quoted. The reason gather may not run with itself: it swaps the session's question for the sub-question
  during the call ("TODO: remove this swap, as it prevents us from supporting parallel calls", lines 258 to 260). A known
  race left open: "TODO: eliminate race condition here if agent calls 2+ times in parallel with opposite
  has_successful_answer values" (lines 428 to 429).
- Sizes: none stated.
- Conditions: the scheduling of unsafe tools inside `exec_tool_calls` is in aviary (X-102), not here.
- Cannot do: parallel calls of gather with itself, of answer with itself, of complete with anything (as quoted).
- Depends on: AR5-6.
- Place: `src/paperqa/agents/tools.py` 95 to 114, 225 to 275, 323 to 330, 389 to 430; `src/paperqa/agents/env.py` 71 to
  72, 309 to 346.

## AR5-6. One shared state for all tools, and a status line returned by every tool (X-101 paper-qa)
- What it is: the environment state holds the document collection and the session (question, contexts, answer, cost,
  tool history) (`agents/tools.py` 47 to 61). Every tool's return string ends with a computed status: "Status: Paper
  Count={total} | Relevant Papers={relevant} | Current Evidence={evidence} | Current Cost=${cost:.4f}" (lines 27 to 44),
  and the first message of a run carries the same status (`agents/env.py` 280 to 289). Each action is recorded before it
  is checked, "so the cost gets recorded even if the action was the wrong type" (`agents/env.py` 310 to 312;
  `record_action` adds tokens and appends the tool names to `tool_history`, `agents/tools.py` 83 to 88). A status regex is
  kept so that the answer and certainty can be split back out of a tool's message (lines 63 to 66, 376 to 386, 408 to 411).
- Law: relevant evidence = contexts with `score > 0` ("above (exclusive)", lines 75 to 81); relevant papers = distinct
  document keys among them (lines 37 to 44).
- Sizes: cost printed to four decimals (line 33).
- Conditions: with the clinical-trials tool on, a status function with two more counts replaces it (`agents/env.py`
  143 to 205, 250 to 255).
- Cannot do: none stated.
- Depends on: none.
- Place: `src/paperqa/agents/tools.py` 27 to 92; `src/paperqa/agents/env.py` 247 to 290, 309 to 312.

## AR5-7. A search continued by offset: a repeated query returns the next page (X-101 paper-qa)
- What it is: the search tool keeps, per (query, year range), how far it has paged; a repeated call with the same query
  and years starts where the last ended. The model is told: "Repeat previous calls with the same query and years to
  continue a search. Only repeat a maximum of twice." Each result is added to the shared collection with its
  embeddings (`agents/tools.py` 118 to 210).
- Law: `offset = self.previous_searches[search_key]` (0 if new); after the query `self.previous_searches[search_key] +=
  self.settings.agent.search_count` (lines 169 to 173, 204).
- Sizes: `search_count` 8 (`settings.py` 643); "a maximum of twice" (tools.py 130).
- Conditions: the index must exist ("Index ... was empty, please rebuild it", `agents/search.py` 647 to 651).
- Cannot do: none stated.
- Depends on: AR5-14.
- Place: `src/paperqa/agents/tools.py` 109 to 210; `src/paperqa/settings.py` 643.

## AR5-8. Evidence gathering as a bounded parallel map over retrieved chunks, kept only when scored above zero (X-101 paper-qa)
- What it is: continues P11-3 with the code's defaults. Retrieval is a maximal-marginal-relevance search over the
  chunks of the collected papers; chunks are embedded lazily at retrieval time. Each match is summarised and scored by
  the summary model, all matches at once under a concurrency cap; failed results and zero scores are dropped and
  duplicates are not added (`docs.py` 456 to 586). The agent is shown only the top-ranked evidence for its sub-question
  (`agents/tools.py` 279 to 311).
- Law: `_k = k + len(self.deleted_dockeys)`, `fetch_k=2 * _k`, then deleted documents filtered and `matches[:k]`
  (`docs.py` 476 to 490); `results = await gather_with_concurrency(answer_config.max_concurrent_requests, [map_fxn_summary(...)
  for m in matches])` (552 to 571); kept: `c is not None and c.score > 0 and c not in session.contexts` (579 to 585).
- Sizes: `evidence_k` 10 (`settings.py` 98 to 100); `max_concurrent_requests` 4, "Max concurrent requests to LLMs" (141
  to 143); `agent_evidence_n` 1, "Top n ranked evidences shown to the agent" (644 to 650); `evidence_summary_length`
  "about 100 words" (114 to 115); `texts_index_mmr_lambda` 1.0 (814 to 816); reader chunks `{"chunk_chars": 5000,
  "overlap": 250}` (238 to 239). The paper's figures (top-k 30, chunk 2,250 tokens, overlap 750, P11-2, P11-3) are run
  settings, not these defaults.
- Conditions: with no documents gather raises `EmptyDocsError` (`agents/tools.py` 240 to 241); with
  `evidence_retrieval` off every chunk is summarised (`docs.py` 521 to 536); with `evidence_skip_summary` the chunk text is
  kept with a fixed score of 5 (`core.py` 350 to 356).
- Cannot do: the same tool may not run in parallel with itself (AR5-5).
- Depends on: AR5-9, AR5-10.
- Place: `src/paperqa/docs.py` 437 to 586; `src/paperqa/agents/tools.py` 217 to 311; `src/paperqa/settings.py` 95 to 163,
  238 to 239, 814 to 816.

## AR5-9. A failed chunk summary is classified, retried once with the failure shown to the model, or dropped (X-101 paper-qa)
- What it is: errors in making one context are of three kinds: bad JSON (retryable), timeout (not retryable), provider
  failure (not retryable). A retryable failure is retried once with a message appended: "In a prior attempt, we failed
  with this failure message: ...". The model results of the failed attempt are carried on the error "so we can cost
  track across retries". A second failure, or a non-retryable one, returns no context; the help text says "feel free to
  just ignore this message, as many contexts are concurrently made and we're not attached to any one given context"
  (`core.py` 127 to 175, 214 to 225, 383 to 400). Optionally a request refused for its images is resent as text only
  (lines 270 to 288).
- Law: `if not exc.retryable: ... return None, exc.llm_results`; else `return await _map_fxn_summary(**kwargs,
  _prior_attempt=exc)`; on second failure "Failed twice to create a context" and `return None, exc2.llm_results`
  (lines 390 to 400).
- Sizes: one retry (lines 396 to 400).
- Conditions: text-only resend only with `evidence_text_only_fallback` set, default `False` (`settings.py` 120 to 126).
- Cannot do: none stated.
- Depends on: AR5-10.
- Place: `src/paperqa/core.py` 127 to 400.

## AR5-10. Tolerant reading of the model's scored summary (X-101 paper-qa)
- What it is: the summary prompt asks for `{"summary": "...", "relevance_score": 0-10}`, an empty summary and score 0
  when the excerpt is irrelevant (`prompts.py` 108 to 118). The parser repairs common deviations before giving up:
  strips reasoning tags and code fences, converts a fraction score to 0 to 10, escapes newlines in strings, inserts
  missing commas, removes doubled and trailing commas, falls back to regular expressions for summary and score, renames
  any key containing "relevance" or "score" to `relevance_score`, rounds a non-integer score (`core.py` 19 to 124).
- Law: fraction rule `round(int(m.group(1)) / int(m.group(2)) * 10)` (line 30) and `round(numerator / denominator * 10)`
  (line 70); text with no brace becomes `{"summary": text}` (lines 35 to 36).
- Sizes: score scale 0 to 10 (`prompts.py` 114 to 116).
- Conditions: a summary without any score raises `LLMBadContextJSONError`, which AR5-9 retries once (`core.py` 315 to 349).
- Cannot do: none stated.
- Depends on: none.
- Place: `src/paperqa/core.py` 19 to 124, 305 to 349; `src/paperqa/prompts.py` 108 to 119.

## AR5-11. Answer assembly: rank, cut, drop below a score, list the valid keys; no model call when nothing is left (X-101 paper-qa)
- What it is: continues P11-4 and P11-5. Contexts are sorted by score (then name), cut to the source limit, and those
  below the relevance cutoff removed; the context string lists "valid_keys" (`settings.py` 1179 to 1250). If the context
  string is empty the answer is the fixed "cannot answer" phrase with its reason ("having no papers" or "insufficient
  information") and no model is called (`docs.py` 649 to 654). If the answer tool is called before any evidence, evidence
  is gathered first (lines 614 to 624). Optional `pre` and `post` model calls frame the answer (625 to 641, 694 to 711); a
  prior answer can be fed back through `answer_iteration_prompt` (657 to 661). Contexts can be grouped under their
  sub-question headings (`settings.py` 1205 to 1231).
- Law: `sorted(contexts, key=lambda x: (-x.score, x.text.name))[: answer_config.answer_max_sources]`, then `c.score >=
  answer_config.evidence_relevance_score_cutoff` (`settings.py` 1192 to 1201).
- Sizes: `answer_max_sources` 5 (`settings.py` 127 to 129); `evidence_relevance_score_cutoff` 1 (106 to 113);
  `answer_length` "about 200 words, but can be longer" (137 to 139).
- Conditions: `get_evidence_if_no_contexts` default `True` (148 to 154).
- Cannot do: none stated.
- Depends on: AR5-8.
- Place: `src/paperqa/docs.py` 588 to 721; `src/paperqa/settings.py` 106 to 163, 1179 to 1250; `src/paperqa/prompts.py`
  52 to 69.

## AR5-12. How an episode ends: the completion tool, a cap on answer attempts, a reply that is not a tool call (X-101 paper-qa)
- What it is: an episode is done when a `complete` response appears among a step's responses. If the caller set a cap on
  answer attempts and the count of `gen_answer` calls passes it, the episode is also done, with success unknown
  (`has_successful_answer = None`, "we cannot determine success because we're not calling the complete tool"). A model
  reply that is not a tool request gets "You must call tools to proceed." and the episode continues. The step reward is
  always 0.0 (`USE_POST_PROCESSED_REWARD`), and truncation is left to the caller (`agents/env.py` 295 to 346). The
  completion tool records certainty and writes "No answer generated." when no answer exists (`agents/tools.py` 413 to
  440).
- Law: `done = any(isinstance(msg, ToolResponseMessage) and msg.name == Complete.complete.__name__ ...)`; excess when
  `sum(... tn == gen_answer ...) > self._settings.answer.max_answer_attempts` (`agents/env.py` 295 to 340).
- Sizes: `max_answer_attempts` default `None`, "(exclusive) max number (default is no max)" (`settings.py` 130 to 136);
  reward 0.0 (`agents/env.py` 307).
- Conditions: the prompt tells the model to complete "If the answer does not look sufficient, and you have already tried
  to answer several times with different evidence" (`prompts.py` 142 to 150).
- Cannot do: success is not known when the cap ends the episode (env.py 336 to 339).
- Depends on: AR5-6.
- Place: `src/paperqa/agents/env.py` 295 to 346; `src/paperqa/agents/tools.py` 405 to 440; `src/paperqa/prompts.py` 142
  to 150.

## AR5-13. A tool that clears all gathered evidence (X-101 paper-qa)
- What it is: `reset` empties the session's contexts and context string, "useful when repeatedly failing to answer
  because the existing evidence may unsuitable for the question"; it is in the default tool list (`agents/tools.py` 389 to
  402, 702 to 712).
- Law: `state.session.contexts = []`, `state.session.context = ""` (lines 401 to 402).
- Sizes: default tool list of five: search, gather, answer, reset, complete (lines 702 to 712), overridable by an
  environment variable; `complete` is always placed last in the list given to the model (`agents/env.py` 136 to 139).
- Conditions: "Only invoke this tool when the current evidence is above zero" (line 398).
- Cannot do: does not remove documents from the collection (only contexts are cleared, lines 401 to 402).
- Depends on: AR5-6.
- Place: `src/paperqa/agents/tools.py` 389 to 402, 691 to 712; `src/paperqa/agents/env.py` 47 to 140.

## AR5-14. The local index: per-file content hash, failures recorded and saved at once so a crashed build resumes, bounded concurrency, file-lock retries (X-101 paper-qa)
- What it is: the paper folder is indexed file by file under a semaphore. A file already in the index's file list is
  skipped. A file whose parsing fails is marked `"ERROR"` and the index is saved at once, "so we 1. can resume the build
  without rebuilding this file if a separate process_file invocation leads to a segfault or crash. 2. don't have
  deadlock issues after"; parsing failures are not retried, other exception kinds are raised (`agents/search.py` 487 to
  548). Each added document is stored under the hash of its body, and the writer's commit is left to the caller "to
  allow for batching" (275 to 329). With sync on, files no longer in the folder are removed from the index (673 to 688).
  Lock contention on the index is retried (292 to 296, 331 to 374).
- Law: `@retry(stop=stop_after_attempt(lock_acquisition_max_retries), wait=wait_random_exponential(multiplier=0.25,
  max=60), retry=retry_if_exception_type(AsyncRetryError))` (292 to 296); commit when `batched_save_counter ==
  settings.agent.index.batch_size` (568 to 574); `filecheck` true when the file is listed and, if given, its body hash
  matches (263 to 269).
- Sizes: `lock_acquisition_max_retries` 1000, "because lock acquisition can take a while" (279 to 289); wait up to 60 s;
  `concurrency` 5 "low default for folks without S2/Crossref keys", "Number of concurrent filesystem reads for indexing"
  (`settings.py` 550 to 553); `batch_size` 1, "Number of files to process before committing to the index" (554 to 558);
  warning above 999 files (`agents/search.py` 583, 667 to 671); file kinds indexed .txt .pdf .html .md .xlsx .docx
  .pptx (`settings.py` 567 to 572); page limit 1,280,000 characters, "10X larger than a 128k tokens context limit"
  (227 to 234).
- Conditions: `rebuild_index` default `True` "for CLI users to ensure all source PDFs are pulled in" (`settings.py` 676 to
  682); the search tool calls the index with `build=False` (`agents/tools.py` 176).
- Cannot do: index building "does not use file locks" across concurrent resets (AR5-1).
- Depends on: AR5-15.
- Place: `src/paperqa/agents/search.py` 260 to 436, 487 to 720; `src/paperqa/settings.py` 227 to 245, 508 to 602.

## AR5-15. Stored work named by a hash of every setting that changes it (X-101 paper-qa)
- What it is: the index is named by a digest of the settings that change what is stored: "This index is where parsings
  are stored based on parsing/embedding strategy" (`settings.py` 846 to 864). A different chunk size or embedding model
  therefore makes a different index instead of reusing a stale one. Each session records the digest of the full settings
  (`config_md5=self._settings.md5`, `agents/env.py` 268; `docs.py` 506 to 507).
- Law: `f"pqa_index_{hexdigest('|'.join(segments))}"` over paper directory (absolute), absolute-path flag, embedding
  name, PDF parser, `chunk_chars`, `overlap`, `full_page`, multimodal setting (`settings.py` 854 to 864).
- Sizes: none stated.
- Conditions: "we use an absolute path so that where the user locally uses '.', two different folders will make
  different indexes" (848 to 851); `use_absolute_paper_directory` "will make the index user-specific, defeating sharing"
  (539 to 545).
- Cannot do: none stated.
- Depends on: none.
- Place: `src/paperqa/settings.py` 846 to 864, 539 to 545; `src/paperqa/agents/env.py` 257 to 272.

## AR5-16. Every answer stored in a second searchable index (X-101 paper-qa)
- What it is: after each run the answer, the question and the whole response are added to an index named `"answers"`,
  stored as a JSON model dump, and the index saved; `index_search` queries it later and renders a table (`agents/main.py`
  54 to 85, 412 to 441).
- Law: `add_document({"file_location": str(response.session.id), "body": response.session.answer, "question": ...},
  document=response)` then `save_index()` (lines 76 to 84).
- Sizes: none stated.
- Conditions: done in `agent_query`, not in `run_agent` (lines 54 to 85).
- Cannot do: none stated.
- Depends on: AR5-14.
- Place: `src/paperqa/agents/main.py` 54 to 85, 412 to 441.

## AR5-17. Metadata from several providers queried side by side, merged by field rules, tasks in order with an early stop (X-101 paper-qa)
- What it is: a document's metadata is looked up in tasks; within a task all providers are queried concurrently and
  their results summed, then post-processors run concurrently on the sum; tasks run in order and stop once all requested
  fields are present (`clients/__init__.py` 46 to 213). The sum is a field-by-field merge: the record with the later
  publication date is preferred, the longer author list kept, the larger citation count and year kept, source lists
  concatenated (`types.py` 1267 to 1343). If no metadata is found the document is kept as it was, without overwriting
  (`clients/__init__.py` 253 to 263).
- Law: `sum(p for p in await gather_with_concurrency(len(task.providers), task.provider_queries(query_args)) if p)`
  (175 to 184); stop when `not all_doc_details.is_hydration_needed(inclusion=kwargs.get("fields", []))` (201 to 208);
  `PREFER_OTHER = self.publication_date <= other.publication_date` (`types.py` 1274 to 1276); `max(self_value,
  other_value)` for citation count, year, date (1324 to 1337).
- Sizes: default clients two providers and one post-processor (26 to 30); all clients add three
  more (OpenAlex, Unpaywall, retraction data) (31 to 36); HTTP timeout 10.0 s (158 to 162); `bulk_query` concurrency 10
  (215 to 221).
- Conditions: early stop only applies when tasks are given as a nested sequence (lines 97 to 125).
- Cannot do: none stated.
- Depends on: none.
- Place: `src/paperqa/clients/__init__.py` 20 to 263; `src/paperqa/types.py` 1267 to 1343.

## AR5-18. Document identity by content hash, a model-written citation, and filters before anything is stored (X-101 paper-qa)
- What it is: a file's key is the MD5 of its content unless given (`docs.py` 173 to 177). Without a citation the first
  chunk is read text-only and the model writes one, then a structured citation (title, DOI, authors) that feeds the
  metadata lookup of AR5-17 (199 to 293). A document already in the collection is not added again, a document failing a
  filter is short-circuited before embedding, and a repeated document name is made unique (340 to 401). Deleted keys are
  remembered so that retrieval can over-fetch and filter them (403 to 435, 476 to 490).
- Law: `content_hash = md5sum(path)`; `if dockey is None: dockey = content_hash` (173 to 177); `if doc.dockey in
  self.docs: return False` (355 to 356).
- Sizes: validity check over the first two and first five chunks (313 to 328, control flow only).
- Conditions: metadata lookup only when `use_doc_details` (default `True`, `settings.py` 235 to 237).
- Cannot do: none stated.
- Depends on: AR5-17.
- Place: `src/paperqa/docs.py` 156 to 435 (156 to 339 by control flow only).

## AR5-19. The environment can be copied whole to branch a run (X-101 paper-qa)
- What it is: `__deepcopy__` copies the state and settings and re-makes the model objects by value and the tools against
  them, because "We don't know the side effects of deep copying a litellm.Router"; the query is shared "since we read
  only" (`agents/env.py` 362 to 384). An environment can also be made from a task string alone (`from_task`, 231 to 233)
  and gives an identifier for its task only when a question identifier was configured (348 to 360). It is registered by
  name, `ENV_REGISTRY["paperqa"]` (387).
- Law: as quoted.
- Sizes: none stated.
- Conditions: `get_id` raises "No question ID was configured" otherwise (348 to 360).
- Cannot do: none stated.
- Depends on: AR5-6.
- Place: `src/paperqa/agents/env.py` 208 to 245, 348 to 387.

## AR5-20. Three model roles with separate settings: the agent, the answer model, the summary model (X-101 paper-qa)
- What it is: the agent that picks tools (`agent_llm`), the model that writes the answer (`llm`), and the model that
  summarises and scores each chunk (`summary_llm`) are separate settings, each with its own configuration; the embedding
  model is a fourth (`settings.py` 606 to 615, 759 to 760, 784 to 795, 803; `agents/env.py` 47 to 60).
- Law: none stated.
- Sizes: defaults in this archive: `agent_llm` "openai/gpt-6-sol", `llm` "openai/gpt-6.1-sol", `summary_llm`
  "openai/gpt-6-luna", embedding "text-embedding-3-small" (`settings.py` 607, 760, 785, 803); `batch_size` 1 "Batch size
  for calling LLMs" (813); temperature unset by default (810 to 812). The paper's run used one model for the agent
  (P11-1) and found that a weak summary model lowers accuracy (P11-3).
- Conditions: for the default agent model, reasoning effort is set to "none" (`settings.py` 931 to 940, 1005 to 1007).
- Cannot do: none stated.
- Depends on: AR5-8, AR5-11.
- Place: `src/paperqa/settings.py` 603 to 690, 756 to 822, 923 to 1026.

---

# X-102. aviary (Future-House/aviary, branch main), source archive

Members read: `src/aviary/env.py` (662 lines: 45 to 540; 543 to 662 a dummy environment, not read), `src/aviary/utils.py`
(578: 46 to 98, 180 to 256, 319 to 345, 400 to 578), `src/aviary/tools/utils.py` (147: 24 to 147), `src/aviary/tools/base.py`
(500: outline, and 353 to 366), `src/aviary/tools/argref.py` (358: 14 to 300), `src/aviary/dataset_server.py` (277, all),
`src/aviary/env_client.py` (229: outline, and 33 to 126), `src/aviary/functional.py` (188: 13 to 85),
`src/aviary/tools/server.py` (220: 20 to 82 and outline), `packages/labbench/src/aviary/envs/labbench/env.py` (277: 37 to
160 and outline), `packages/labbench/src/aviary/envs/labbench/task.py` (550: outline, 53 to 56, 110 to 166, 208 to 228),
`packages/notebook/src/aviary/envs/notebook/config.py` (all), `packages/notebook/src/aviary/envs/notebook/env.py` (125 to
272 and outline). Not read: `core.py`, `message.py`, `render.py`, `main.py`, the gsm8k, hotpotqa and lfrqa packages. The
training of the paper (behaviour cloning, expert iteration, P12-5 to P12-8) is not in this archive: the labbench package
imports it from a separate package `ldp` (`task.py` line 19). The rollouts with many workers (P12-8) are therefore not
readable here.

## AR5-21. The environment as a reset-and-step contract that holds the tools and the state (X-102 aviary)
- What it is: continues P12-1 and P12-3. "An environment is a stateful place where agents use tools and make observations.
  Tools are housed in the environment because they can interact with the environment. Environments (and their contained
  tools) are not trainable." `reset` returns the first observations and the tools; `step` takes one action message and
  returns observations, an instantaneous reward, a done flag and a truncated flag (`env.py` 94 to 142). A reply with no
  tool calls gets a fixed response: "No tool calls received. Please call one or more tools to proceed.", reward 0.0, not
  done (106 to 117). `get_id` names the task; "Since datasets may not enforce uniqueness in their IDs, we cannot ensure
  the IDs returned from this method are unique either", and it must not change across reset and step (144 to 159). A
  `Frame` is a snapshot of state and metadata at one step, deep-copied by default (52 to 87). Environments are made by
  name from a registry or from a task string alone, "how the environment should be used after training and in
  deployment" (374 to 412).
- Law: `step(action) -> tuple[Messages, float, bool, bool]` "Four-tuple of new observations, instantaneous reward for this
  action, a flag symbolizing if the episode is done, and a flag symbolizing if the episode was truncated (e.g. via early
  stopping)" (120 to 130).
- Sizes: registry of three baseline environments in the core (408 to 412).
- Conditions: `from_task` takes no configuration, "because the default environment config should be general for arbitrary
  tasks" (378 to 382).
- Cannot do: none stated.
- Depends on: AR5-22.
- Place: `src/aviary/env.py` 45 to 159, 358 to 412.

## AR5-22. The calls of one action run side by side under a reader-writer lock: safe tools share, an unsafe tool runs alone (X-102 aviary)
- What it is: `exec_tool_calls` executes all tool calls of one message, concurrently by default. Each call takes a read
  lock if its tool is concurrency-safe and a write lock otherwise; the lock "allows execution of multiple readers or a
  single writer. When a writer is executing, it will block all readers and writers. The main use case here is for
  concurrency-unsafe tools to block execution of other tool calls, while still allowing concurrency-safe tools to execute
  in parallel with each other" (`utils.py` 534 to 578). Calls to tool names that do not exist are answered "Invalid tool
  call: <name>" without running (`env.py` 161 to 193, 336 to 343). A synchronous tool function is run on a thread (277 to
  283). An exception in a tool is either raised or, with `handle_tool_exc`, returned to the model as "Encountered
  exception during tool call: ..." (284 to 307). Each response carries start and end timestamps (327 to 331). Responses
  are returned in the order of the calls, whatever order they finished in (333 to 356). This is the scheduler that
  paper-qa's `CONCURRENCY_SAFE` flags feed (AR5-5).
- Law: `concurrency_lock.read_lock() if tool.concurrency_safe else concurrency_lock.write_lock()` (`env.py` 262 to 266);
  write lock waits `while self._writer or self._readers > 0`; read lock waits `while self._writer` (`utils.py` 553 to
  570); `sorted(invalid_responses + valid_responses, key=lambda x: call_ordering.index(x.tool_call_id))` (`env.py` 353 to
  356); `concurrency=False` runs the calls "in the provided order" one by one (213 to 214, 349 to 352).
- Sizes: `exec_timeout` per tool call, default `None` ("If None, no timeout", 219 to 220). `Tool.concurrency_safe`
  default `True` in aviary: "If set to False (not default), then executing this tool will block all other tool calls
  (including concurrency-safe tools)" (`tools/base.py` 353 to 365, 404); paper-qa's own flag defaults to `False`
  (AR5-5).
- Conditions: the field is excluded from the schema sent to the model; "only Environment.exec_tool_calls uses this field"
  (`tools/base.py` 355 to 359). A timeout raises unless `handle_tool_exc` catches it (`env.py` 219 to 220).
- Cannot do: the lock serialises unsafe tools within one action only; it is created per call of `exec_tool_calls` (`env.py`
  227).
- Depends on: AR5-21.
- Place: `src/aviary/env.py` 161 to 356; `src/aviary/utils.py` 534 to 578; `src/aviary/tools/base.py` 353 to 366, 398 to
  466.

## AR5-23. Tool selection as one checked model call; a malformed reply is an error the caller may retry (X-102 aviary)
- What it is: the `ToolSelector` makes one completion with the tools and `tool_choice` "required" by default ("`required`
  means the model must call one or more tools"), or forces one named tool. It checks the reply: exactly one choice, a
  finish reason in the expected set, a message that converts into a tool request; each failure raises
  `MalformedMessageError` (`tools/utils.py` 24 to 138). It records prompt and completion token counts and the model name
  on the message (116 to 128). It can keep a ledger of all messages (40, 92 to 94, 136 to 147). paper-qa retries this
  error up to five times (AR5-3).
- Law: `if (num_choices := len(model_response.choices)) != 1: raise MalformedMessageError(...)`; `if choice.finish_reason
  not in expected_finish_reason: raise ...` (104 to 115).
- Sizes: default selector model "gpt-4o" (29); expected finish reasons `{"tool_calls"}`, plus "stop" for a forced tool on
  older library versions (below 1.72.0) and for "required" ("in practice 'tool_calls' shows up too") (53 to 58, 77 to 90).
- Conditions: a shared `acompletion` (a router) can be passed "for centralized rate limiting" (37 to 39).
- Cannot do: none stated.
- Depends on: none.
- Place: `src/aviary/tools/utils.py` 24 to 147.

## AR5-24. A task dataset hands out fresh environments, in batches, by split (X-102 aviary)
- What it is: a `TaskDataset` is "a dataset of tasks as environments": each task is a new environment got by index, by
  arguments, or (for an endless dataset) by a plain call (`env.py` 417 to 452). `iter_batches` cuts a finite dataset into
  batches of a given size, optionally shuffled without replacement, the last batch smaller; an endless dataset yields
  batches for ever (454 to 483). A `TaskConfig` makes the train, eval and test datasets from one entry, merging shared
  arguments with each split's own (511 to 540).
- Law: `batch_idcs = idcs[:batch_size]; idcs = idcs[batch_size:]` until empty (480 to 483); `split_kw = self.task_kwargs |
  self.<split>_kwargs` (531 to 539).
- Sizes: none stated.
- Conditions: `len` raises `TypeError` for a dataset that is not finite, which selects the endless branch (429 to 430, 468
  to 473).
- Cannot do: an undeclared split raises (538 to 539).
- Depends on: AR5-21.
- Place: `src/aviary/env.py` 417 to 540.

## AR5-25. Environments served over HTTP: kept by identifier with a last-used time, failures contained per environment, idle ones closed (X-102 aviary)
- What it is: a `TaskDatasetServer` serves a task dataset with endpoints start, reset, step, close, close_old_envs and
  info. Start makes an environment on a thread and keeps it under a new UUID with a timestamp; each access refreshes the
  timestamp; a lock guards the map (`dataset_server.py` 85 to 159, 118 to 126). An exception inside an environment is
  turned into an HTTP 500 with the traceback: "If an environment fails, we don't want to tear down the whole server" (268
  to 277). Close untracks the environment even if its close fails, since "It is more likely that the env crashed" (189 to
  200). Stale environments are popped under the lock and closed outside it, "so the cleanup doesn't block other
  endpoints" (202 to 233). The client side (`TaskEnvironmentClient`) starts a remote environment at reset and posts each
  step; with `catch_http_errors` a timeout, HTTP error or bad JSON becomes a message to the agent and the episode ends
  (`env_client.py` 33 to 40, 96 to 124). A separate tool server, one endpoint per tool, pickles environments to disc; it
  "is only for debugging tools and not intended as a strategy for working with environments" (`tools/server.py` 20 to 82).
- Law: stale when `now - last_used > req.last_used` (`dataset_server.py` 221 to 226); on a caught step error the client
  returns `messages, 0.0, True, False` (`env_client.py` 114 to 123).
- Sizes: default stale age 3600 s (`dataset_server.py` 77 to 78); default port 8041 (81); client request timeout 300.0 s,
  "None means no timeout, which is not a good default" (`env_client.py` 184 to 185); optional API key compared in
  constant time (`dataset_server.py` 141 to 149).
- Conditions: `task_idx` and `task_kwargs` are mutually exclusive (52 to 58).
- Cannot do: the tool server bypasses the step function's side effects ("Most environments have side-effects from using
  tools that occur in the step function. This bypasses that", `tools/server.py` 25 to 27).
- Depends on: AR5-21, AR5-24.
- Place: `src/aviary/dataset_server.py` 35 to 277; `src/aviary/env_client.py` 33 to 126; `src/aviary/tools/server.py` 15
  to 82.

## AR5-26. Results kept in the state under short keys; the model passes keys, not objects (X-102 aviary)
- What it is: a decorator lets a tool's arguments be "a string key into a refs dict instead of the full object. This can
  prevent LLM-powered tool selections from getting confused by full objects, instead it enables them to work using named
  references" (`tools/argref.py` 70 to 82). A tool's result is stored in `state.refs` under a new short identifier and the
  model receives only "<key> (<type>): <value>"; a list result is stored as one key per item (205 to 219). Keyword
  arguments must be keys; a missing key is reported to the agent ("Key is not present in the current key-value store")
  (137 to 172, 188 to 201). The tool's description is rewritten to say "(Pass a string key instead of the full object)"
  (28 to 67). Optional type checking of the dereferenced arguments reports every wrong type at once (247 to 289).
- Law: `new_name = make_pretty_id(prefix); state.refs[new_name] = result` (217 to 219); identifier = optional prefix plus
  the first block of a UUID4, e.g. "ff726cd1" (14 to 25).
- Sizes: identifier of 8 hex characters (example, line 19).
- Conditions: the state must have a `refs` attribute (140 to 144); `return_direct` returns the result without storing it
  (206 to 207).
- Cannot do: none stated.
- Depends on: AR5-21.
- Place: `src/aviary/tools/argref.py` 14 to 289.

## AR5-27. Grading an answer: exact, contained, a model's yes or no, a model's score; multiple choice through extraction of the chosen option (X-102 aviary)
- What it is: continues P11-5 and P12-10. `eval_answer` has four modes: "exact", "contains" ("the correct answer is
  contained in the supplied answer"), "llm" (a model answers only YES or NO), "llm-score" (a model scores against a
  rubric, normalised) (`utils.py` 85 to 96, 180 to 227). A multiple-choice answer is graded by first matching it to an
  option exactly, else asking a model to "GIVE ONLY THE VERBATIM TEXT OF A FIXED OPTION", else none; the evaluation is
  correct (the ideal option), unsure (the unsure option), or incorrect (anything else, including no match) (230 to 254,
  463 to 521). Options are shuffled by a seed that can be taken from the question itself, and not reshuffled on reload
  (400 to 405).
- Law: "accuracy = (num correct) / (num questions) and precision = (num correct) / ((num questions) - (num unsure))"
  (483 to 502); llm-score = `float(response) / max_score`, 0 if not a number (211 to 216).
- Sizes: default grading model "gpt-4o-mini" at temperature 0 (46 to 58); `max_score` 10 (81); default unsure option
  "Insufficient information to answer this question" (327 to 329).
- Conditions: the model modes need the question (193 to 194).
- Cannot do: precision raises `ZeroDivisionError` on an empty input (493 to 494).
- Depends on: none.
- Place: `src/aviary/utils.py` 46 to 98, 180 to 256, 319 to 521.

## AR5-28. Reward only at the end of an episode, and a failed grading fails the trajectory instead of mislabelling it (X-102 aviary)
- What it is: continues P12-3. The graded literature environment adds the grade's reward to the step that ends the
  episode; "paper-qa has no intermediary rewards", so returns are zeros then the final reward (`labbench/env.py` 37 to 51,
  144 to 159). If grading itself fails (the text's example: the grading service is down), the exception is not
  suppressed: marking it incorrect "can negatively reward what otherwise was a good trajectory ... We don't want 'bad'
  offline data"; not suppressing "leads to the trajectory failing, and removes it from the learnable pool. This is the
  only safe default behavior" (130 to 142).
- Law: `discounted_returns([0] * (num_steps - 1) + [rewards[evaluation.value]], terminated=[False] * (num_steps - 1) +
  [True], discount=discount)` (40 to 51).
- Sizes: `DEFAULT_REWARD_MAPPING = {"correct": 1.0, "unsure": 0.1, "incorrect": -1.0}` (37); discount default 1.0 (44).
- Conditions: grading only when done and the query is a multiple-choice question (148 to 149).
- Cannot do: none stated.
- Depends on: AR5-27, AR5-12.
- Place: `packages/labbench/src/aviary/envs/labbench/env.py` 37 to 159.

## AR5-29. Consensus over stored runs: snapshots grouped by question, a vote compared with the ideal (X-102 aviary)
- What it is: continues P12-10. A callback stores a snapshot of each graded environment after a transition; afterwards
  the snapshots are grouped by question, their answers counted, and the consensus compared with the ideal answer to give
  an accuracy; runs with no answer can be left out of the vote (`labbench/task.py` 57 to 166). The counting function is
  imported from `ldp` (19, 118 to 125), not in this archive.
- Law: `bulk_evaluate_consensus(data, grouping_fn=extract_question, extract_answer_fn=extract_answer,
  ideal_answer_fn=extract_ideal, num_samples, seed)` (118 to 125); `exclude_no_answer` keeps `(a, c)` only where `a` is
  set (131 to 134). Storage condition as written: `if transition.done and not transition.failed:  # Only store once`
  `return`, else store the frame (157 to 159).
- Sizes: `num_samples` default 1 (161 to 162).
- Conditions: only for the graded literature environment ("So far only handled", 152 to 156).
- Cannot do: none stated.
- Depends on: AR5-27, AR5-21 (frames).
- Place: `packages/labbench/src/aviary/envs/labbench/task.py` 19, 57 to 166.

## AR5-30. A check before the run that the task's sources are reachable (X-102 aviary)
- What it is: a graded task can name its source documents; before a run they are checked against the index's file list
  or the manifest's DOIs, and a task whose sources are missing raises with the question named (`labbench/env.py` 81 to
  128). This keeps a task from being run against an index that cannot contain its answer (the paper's split design,
  P12-4).
- Law: `not_found = [s for s in self.sources if s not in file_names and s.lower() not in lowercased_dois]`; raise if any
  (114 to 128).
- Sizes: none stated.
- Conditions: an empty file list only warns, "Can't validate sources ... without a correctly specified" index or manifest
  (108 to 113).
- Cannot do: none stated.
- Depends on: AR5-14.
- Place: `packages/labbench/src/aviary/envs/labbench/env.py` 81 to 128.

## AR5-31. An environment made from a start function and tools; the tools set reward and done in the state (X-102 aviary)
- What it is: a `FunctionalEnvironment` is built from a start function returning (observation, state dictionary) and a
  list of tools; extra state variables "persist between steps"; a step runs the tool calls with handled exceptions and
  returns the state's reward and done flag; whether calls run side by side is one flag (`functional.py` 13 to 85).
- Law: `return msgs, self.state.reward, self.state.done, False` (83).
- Sizes: none stated.
- Conditions: the start function must return a two-tuple with a dictionary, else `TypeError` (61 to 66).
- Cannot do: none stated.
- Depends on: AR5-22.
- Place: `src/aviary/functional.py` 13 to 85.

## AR5-32. A code-running environment: an isolated copy of the work folder in a container, calls one at a time, the notebook rerun after each edit, bounded output (X-102 aviary)
- What it is: the notebook environment copies the work folder to a temporary one by default, "an isolated workspace that
  will be mounted in the container"; it offers two tools, edit a cell and list the folder; its step runs the calls with
  `concurrency=False`; after an edit the cell or, in a container, always the whole notebook is rerun; the reward of a
  step is the change in the state's total reward, and the state message is appended to every step's observations
  (`notebook/env.py` 129 to 272).
- Law: "If using docker, we must always run the full notebook": `self.run_notebook_on_edit = run_notebook_on_edit or
  use_docker` (167 to 168); `reward = self.state.total_reward - prev_reward` (195 to 201).
- Sizes: `EXEC_TIMEOUT` 300.0 s (131); `cell_execution_timeout` 600 (143); output limit 3000 characters, "Some R error
  messages can be 100,000 of characters" (`notebook/config.py` 8 to 9); container use on by default (3).
- Conditions: a non-integer cell index from the agent is treated as "append" (224 to 235).
- Cannot do: "ONLY CODE CELLS ARE SUPPORTED" (213).
- Depends on: AR5-22.
- Place: `packages/notebook/src/aviary/envs/notebook/env.py` 129 to 272; `packages/notebook/src/aviary/envs/notebook/config.py`
  1 to 13.

---
