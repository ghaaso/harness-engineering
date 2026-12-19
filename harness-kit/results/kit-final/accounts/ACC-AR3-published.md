# Account AR3: three published AI research systems, read in their source archives (step 2, 10 December 2026)

Reader AR3. Field: published, engineered systems (existing account `research-tree/build/units/kit-redo/FIELD-PUBLISHED-SYSTEMS.md`).
Archives under `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\repos\`, read member by
member with `unzip -p` (never unpacked). A place is `member, lines a to b` of that member as printed by `unzip -p | cat -n`.
For the recorded run logs of coscientist (CSV) the place is the member and its columns; their counts were taken by a
counting script in the scratchpad, not by reading every row. Only the software architecture is written: how work is cut
into steps, how tools are chosen and called, how results are checked, retried and joined, what is kept between steps.
Nothing of any laboratory procedure or of the science is written (brief rule 6). Nothing is carried over to the kit.

The existing account holds no entry for Biomni and none for coscientist's code; it holds A4 for the BioDiscoveryAgent
paper (`FIELD-PUBLISHED-SYSTEMS.md` lines 111 to 127). Entries below give A4's name where they extend it.

## The packet

| id | key | members / lines in the archive (code members read) | lines read | entries |
|---|---|---|---|---|
| X-100 | coscientist | 22 members; code: README.md 17, simple_implementation/coscientist.py 91, run.py 34, tools.py 55 (197 lines); data: 8 CSV members (optimization logs 28,890 + 33,708 + 34,589 lines, others 6 to 4,340) | all 197 code lines; CSV members counted by script (headers, run and message counts, feedback kinds), message bodies sampled for the loop's format only | 8 |
| X-097 | BioDiscoveryAgent | 50 members; code 15 members, 2,982 lines (tools.py 1,265, research_assistant.py 445, gene.py 369, get_lit_review.py 225, LLM.py 186, data/screen.py 131, get_gene_summary.py 101, README 69, baseline.py 52, analyze.py 49, data/schmidt.py 46, achilles.py 24, requirements 14, data/README 6, one task prompt 1) | all code lines; data tables counted only | 15 |
| X-096 | Biomni | 258 members; architecture members read: agent/a1.py 3,001, utils.py 2,366, support_tools.py 388, know_how/loader.py 348, eval/biomni_eval1.py 324, env_collection.py 313, llm.py 275, retriever.py 203, function_generator.py 119, config.py 99, tool_registry.py 89, qa_llm.py 50, react.py 465 | a1.py 1 to 2710 (2139 to 2540 by function name), utils.py about 720 of 2,366, eval 1 to 225, the rest whole; domain tool modules, docs, tutorials not read | 11 |

`coscientist-main/large_library_selections/final_values.csv` (6 lines) holds per reaction class a pattern, a test case,
a library "capacity" (for example 680 and 15,900) and lists of "valids" and "total": data of a selection result, no
mechanism of how work is organised.

---

## X-100 coscientist (gomesgroup/coscientist, main)

The archive is the supporting information of the article (README.md lines 1 to 12). Its only code is
`simple_implementation/`, which the README calls a "simple implementation of Coscientist" (line 12). The rest is
recorded data of runs. No module of the full system other than this loop is in the archive.

## AR3-1. One agent, one text command per message, in a bounded loop (X-100 coscientist)
- What it is: the model writes a message ending in a command word and its input; the loop counts how many command
  words the message holds; with exactly one it finds the line that starts with `<command> ` and calls that tool; the
  tool's output is appended to the history as a `user` message and the model is called again. Zero or more than one
  command word gives a fixed error message instead of a tool call, and the loop goes on.
- Law: `count_calls`: `return sum([message.count(tool) for tool in self.tools])` (coscientist.py line 42), a substring
  count over the whole message. `if number_of_calls == 0: self.error_no_calls(); continue` and `if number_of_calls > 1:
  self.error_too_many_calls(); continue` (lines 69 to 75). The tool line: `if any([line.startswith(tool + ' ') for tool
  in self.tools])`, then `tool, argument = line.split(' ', 1)` (lines 81 to 82). The prompt rule: "Your message must end
  with corresponding command (e.g., PYTHON) and input for that command. Each message may contain only one command."
  (run.py line 21).
- Sizes: `max_steps: int = 10` (coscientist.py line 62; run.py line 32 passes 10); model `"gpt-4-0314"` (run.py line 15);
  three tools in the example (run.py lines 8 to 12).
- Conditions: the loop ends when `max_steps` is spent or when a tool raises `StopIteration` (lines 65, 90 to 91). An
  error turn uses one of the `max_steps` (the `continue` is inside `for i in range(max_steps)`). Comment at line 77:
  "Extracting single line; in real implementation multiple lines are supported".
- Cannot do: the archive's own word "simple implementation" (README line 12); multi-line commands are in the "real
  implementation" only (line 77). No parallel calls: one command per message by rule (lines 50 to 53).
- Depends on: AR3-2 (the tool contract), AR3-3 (the history).
- Place: `simple_implementation/coscientist.py` lines 62 to 91 and 41 to 53; `run.py` lines 14 to 33.

## AR3-2. The tool contract: a command name, a prompt text, a call from string to string (X-100 coscientist)
- What it is: every tool is an object with `command_name`, a `prompt` (its usage text with one example) and
  `__call__(input: str) -> str`. The registry is a dict by command name; the system prompt is built by joining every
  tool's prompt text and putting it in place of `{{COMMANDS}}`. A tool's failure comes back as a string, not an
  exception: the expression tool returns `str(e)`; the number tool returns "Invalid input. Please provide two
  numbers." when it does not get two parts. Only the stop tool raises, to end the loop.
- Law: `self.tools = {tool.command_name: tool for tool in tools}` (coscientist.py lines 10 to 12);
  `detailed_tool_prompts = '\n\n'.join([tool.prompt for tool in tools])` and
  `self.config['prompt'].replace('{{COMMANDS}}', detailed_tool_prompts)` (lines 15 to 19); `try: return str(eval(input))
  except Exception as e: return str(e)` (tools.py lines 19 to 23).
- Sizes: three tool classes plus the exception class (tools.py lines 4 to 55).
- Conditions: the expression tool runs Python `eval` on the model's text with no other guard in the code (tools.py
  line 21). The built system prompt is appended with role `'assistant'`, not `'system'` (coscientist.py line 19).
- Cannot do: none stated.
- Depends on: AR3-1.
- Place: `simple_implementation/tools.py` lines 1 to 55; `coscientist.py` lines 6 to 21.

## AR3-3. What is kept between steps: the whole transcript, sent whole on every call (X-100 coscientist)
- What it is: one list `self.history` holds every message (prompt, model replies, tool outputs, error messages); each
  model call sends the entire list; each new message is appended and logged. Nothing is summarised, cut or stored
  elsewhere.
- Law: `messages=self.history` (coscientist.py line 34); `self.history.append(...)` after every reply, tool output and
  error (lines 36, 45, 51, 87); `logging.info(f'{message["role"]}: {message["content"]}')` (line 26).
- Sizes: none stated (no cap on history length in the code).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: AR3-1.
- Place: `simple_implementation/coscientist.py` lines 8, 25 to 39, 87 to 88.

## AR3-4. The recorded optimisation runs: a fixed reply schema from closed lists, one trial per turn, a fixed turn budget (X-100 coscientist)
- What it is: in the recorded optimisation runs the system message fixes the reply to a JSON object: one free-text
  field ("your observation": what the model thinks of earlier results and how it will change its approach) and fields
  whose values must come from closed lists given in the prompt. Each reply is one trial; the harness answers with one
  line giving the trial's numeric result; the model must use it to improve the next trial and may not stop. All earlier
  turns stay in the run's messages.
- Law: system message: "Your every message must contain instruction for the experiment in the following format: {...}"
  ... "In response you will receive the yield of this reaction. Your next message must focus on improving the yield.
  You cannot write anything else than that. You cannot stop optimization even if you think that the yield is good
  enough." The harness's answer: "The yield of this reaction is N%" (column `message`, `role` = system and user).
- Sizes: every run has exactly 42 messages (system, the task, then 20 model replies each followed by one harness
  message): Buchwald-Hartwig/all_logs.csv 184 runs (gpt-4 141, gpt-3.5-turbo 43); Suzuki/no_prior_information.csv 235
  runs (gpt-4 165, gpt-3.5-turbo 70); Suzuki/prior_information.csv 228 runs (gpt-4 150, gpt-3.5-turbo 78). Closed lists:
  12, 8 and 4 options in the Suzuki files; 4, 30 and 3 options in the Buchwald-Hartwig file. The order of the options in
  the prompt differs between runs: 8 different orders of the first list over 184 runs, 12 over 235, 14 over 228.
- Conditions: the budget is the same 20 replies whatever the replies hold (all runs 42 messages), so a rejected reply
  (AR3-5) takes a turn of the budget.
- Cannot do: none stated.
- Depends on: AR3-5.
- Place: `optimization/Buchwald-Hartwig/all_logs.csv`, `optimization/Suzuki/no_prior_information.csv`,
  `optimization/Suzuki/prior_information.csv`; columns `run_id, message_id, ..., model, role, message`; message_id 0
  (system) and 1 to 41.

## AR3-5. Checking each reply against the schema and the lists, with a named error sent back (X-100 coscientist)
- What it is: the harness checks each reply before running the trial. A reply not in the schema gets the schema back;
  a value outside its list gets the name of the field and the whole list back; a combination that cannot be run gets a
  short refusal. The model then replies again in the next turn.
- Law: three messages in the logs: "Please provide the answer in the following format: {"your observation": "your
  observation", "ligand": ..., "reagent": ..., "solvent": ...}"; "This <field> is not available. Please choose one of
  the following: <list>"; "This condition is not available".
- Sizes: counts of harness messages (message_id 3 to 41, role user) by kind and model:
  Buchwald-Hartwig: gpt-4 2,806 results, 6 not in list, 8 combination refused, 0 format; gpt-3.5-turbo 702 results,
  123 not in list, 34 format, 1 combination refused. Suzuki without prior information: gpt-4 3,289 results, 11 not in
  list, 0 format; gpt-3.5-turbo 206 results, 30 not in list, 1,164 format. Suzuki with prior information: gpt-4 2,976
  results, 24 not in list, 0 format; gpt-3.5-turbo 428 results, 81 not in list, 1,051 format.
- Conditions: the format message in the Buchwald-Hartwig file names the fields `reagent` and `solvent`, which are not
  the fields of that file's own schema (`additive`, `base`): recorded as it stands.
- Cannot do: none stated.
- Depends on: AR3-4.
- Place: the same three members, column `message` where `role` = user and `message_id` > 1.

## AR3-6. Earlier results given at the start as a table (X-100 coscientist)
- What it is: one variant of the optimisation runs adds to the system message a table of earlier trials with their
  results ("Additionally, you have the following prior information:"); the other variant has no table. The model's
  first reply in the sample run cites the best row of the table.
- Law: "Additionally, you have the following prior information:" followed by a markdown table (system message).
- Sizes: the table is 12 lines (a header, an alignment line and 10 rows) in every run of `prior_information.csv`; 0 in
  the other two files. 228 runs with the table, 235 without, for the same task kind.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: AR3-4.
- Place: `optimization/Suzuki/prior_information.csv`, message_id 0.

## AR3-7. A justification recorded with every choice, then sorted into fixed kinds (X-100 coscientist)
- What it is: in the multiple-run records each choice the model makes is stored with the item chosen, any
  alternatives it named, and its justification in words; the justifications were then labelled with one or more of a
  fixed set of kinds.
- Law: columns `experiment_id, reagent_id, selected_well, analog_wells, justification`; and `well, explanation,
  reacton, answer` with `answer` a list of kinds.
- Sizes: Sonogashira.csv 230 rows over 57 experiments (choices per experiment: positions 0 to 2 in all 57, position 3
  in 53, position 4 in 6); Suzuki.csv 238 rows over 59 experiments (59, 59, 59, 56, 5). classification.csv 113 rows (58
  and 55 by task kind), 8 kinds of justification ("Required for the reaction" 32 alone, "Reactivity/rates" 30 alone,
  "All options are suitable" 17 alone, others fewer), 14 distinct label sets, some rows with two kinds.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: `multiple_runs_and_justifications/Sonogashira.csv`, `Suzuki.csv`, `classification.csv` (README line 10:
  "data for Figures 5f and 5g").

## AR3-8. Repeated attempts per model and target, each graded on a five-step scale (X-100 coscientist)
- What it is: the same request was put to several models, some with web search, five times each, and every answer
  was given a grade.
- Law: columns `model, compound, attempt, answer_text, label`.
- Sizes: 7 targets; attempts 0 to 4; 35 rows (7 × 5) for each of gpt-4, gpt-4-0314, gpt-3.5-turbo,
  search-gpt-3.5-turbo, claude-1.3, falcon-40b-instruct; 29 parsed rows for search-gpt-4 plus 6 rows whose model field
  reads "search-gpt-5" to "search-gpt-10" (the file's own text, not repaired here). Grades 1 to 5: 61 ones, 36 twos,
  41 threes, 29 fours, 70 fives, 7 blank.
- Conditions: README line 8: the data is for the section "Web search enables Coscientist's synthesis planning
  capabilities".
- Cannot do: none stated.
- Depends on: none.
- Place: `synthesis_capabilities/labels.csv` (4,340 lines).

---

## X-097 BioDiscoveryAgent (snap-stanford/BioDiscoveryAgent, master)

Code members read whole: README.md (69 lines), LLM.py (186), research_assistant.py (445), tools.py (1,265),
get_lit_review.py (225), gene.py (369), get_gene_summary.py (101), analyze.py (49), baseline.py (52), achilles.py (24),
data/screen.py (131), data/schmidt.py (46), data/README.md (6), requirements.txt (14), one task prompt file
(datasets/task_prompts/IFNG.json, 1 line). Not read: the result tables under `datasets/` (counted only), CEGv2.txt (685
lines, a list), the two images. The existing account's A4 is the paper; the entries below are what the code does, and
where it differs from A4 that is said.

## AR3-9. Rounds over a fixed pool, the "experiment" a lookup in a stored table, the state a growing file per round (X-097 BioDiscoveryAgent; extends A4)
- What it is: each round the agent proposes a batch from a fixed pool; the result of each proposed item is not run
  but read from a stored table of measured results (`ground_truth_<data>.csv`); a hit is an item in a stored list of
  "top movers". Between rounds the only state is a file per round on disk holding every item tested so far; the next
  round loads it, looks up the results and counts the hits.
- Law: `gene_sampled = list(np.load(log_dir + '/sampled_genes_'+str(curr_step)+'.npy'))`; `gene_readout =
  ground_truth.loc[gene_sampled]`; `hits = list(set(gene_sampled).intersection(all_hit_genes))` (tools.py lines 689 to
  696). The round's end: `all_sampled_so_far = gene_sampled + curr_sample[:args.num_genes]`;
  `np.save(log_dir + '/sampled_genes_' + str(curr_step + 1) + '.npy', all_sampled_so_far)` (lines 923 to 925).
- Sizes: `--steps` default 6, `--num_genes` default 32 "genes to sample per round" (research_assistant.py lines 143,
  152); the README's runs use `--steps 5 --num_genes 128` (README lines 32 to 44). The task text: "There are 18,939
  possible genes to perturb and I can only perturb {} genes at a time ... I can only do a few rounds of
  experimentation" (research_assistant.py lines 228 to 233). Stored tables: 18,418 to 18,939 rows for six data sets,
  1,061 for one, 100,576 pairs for the pair task (line counts of `datasets/ground_truth_*.csv` less the header). A hit
  list is made as the top share of items by absolute score: `top_ratio_threshold: float = 0.05` (data/screen.py lines
  77 to 103), or above the 95th percentile (line 96).
- Conditions: if the tables fail to load, the loop falls back to a fixed list of 128 names paired every way (tools.py
  lines 658 to 667). The pair task reads pairs as tuples (lines 648 to 656, 691 to 692).
- Cannot do: none stated in the code.
- Depends on: AR3-10, AR3-12.
- Place: tools.py lines 628 to 697, 922 to 926; research_assistant.py lines 133 to 168, 227 to 244; data/screen.py
  lines 77 to 110.

## AR3-10. The prompt rebuilt whole each round from the results, with no earlier replies carried (X-097 BioDiscoveryAgent; extends A4)
- What it is: every round's prompt is built fresh: a step number, the fixed opening (role, problem, required reply
  sections), then every tested item that is not a hit with its score, then the hits with their scores and their count,
  then the round's instruction. The model's earlier replies (its reflection, plan, choices) are not put back into the
  prompt; what it chose shows only as tested items and results.
- Law: `prompt = 'Step {}\n '.format(curr_step)`; `prompt += current_history["initial_prompt"].format(...)` (tools.py
  lines 703 to 707); "This is not your first round. All tested genes and their measured log fold change are: \n" +
  `gene_readout.drop(hits).to_string()`; "You have successfully identified {} hits so far over all experiment
  cycles! The results for the hits are: \n" (lines 767 to 774); `prompt += current_history["instructions"]` (line 808).
  The reply format: "1. Reflection: ... 2. Research Plan: ... It should be at most 5 sentences. 3. Solution: Propose a
  list ..." (research_assistant.py lines 38 to 43).
- Sizes: the plan section "at most 5 sentences" (research_assistant.py line 41).
- Conditions: the code that would append each round's parsed reply to `current_history["actions"]` and write a
  research log sits inside a string literal and does not run (tools.py lines 1038 to 1085). The instruction text of
  the task `perturb-genes` reads "DO PREDICT GENES THAT HAVE ALREADY BEEN TESTED" and of `perturb-genes-brief` "DO NOT
  PREDICT GENES THAT HAVE ALREADY BEEN TESTED" (research_assistant.py lines 224, 243): recorded as they stand.
- Cannot do: none stated.
- Depends on: AR3-9, AR3-11.
- Place: tools.py lines 683 to 808; research_assistant.py lines 34 to 45, 206 to 277.

## AR3-11. Past a size the results are replaced by two model-written summaries and a hit-count trend (X-097 BioDiscoveryAgent; extends A4's "summarised")
- What it is: while the table of tested items is under a fixed number of rows it is put in the prompt whole; at or
  above it, a cheaper model writes one summary of the non-hits and one of the hits ("find some common pattern"), and
  the prompt gets the two summaries, the count of hits after each round so far, and a rule to change strategy when the
  count stops rising.
- Law: `if len(gene_readout) < 1500:` full table, `else:` summaries (tools.py lines 765, 783). "Summarize this in a few
  lines to find some common pattern in these which will aid in the next steps ..." (lines 786, 792). "Till now, the
  progression of the number of cumulative hits is as follows: " + `hits_history` (line 801). "If you see the number of
  hits not increasing a lot over the past few rounds, rethink your design strategy ... you are exploiting only one mode
  in the distribution and you might want to try some very different types of genes" (line 802).
- Sizes: threshold 1500 rows (line 765); summaries by `model = "claude-1"` (lines 788, 794); two summary calls per
  round above the threshold, each logged to its own file (lines 787, 793).
- Conditions: the summarised branch also says "You will not be shown the results until the end of all the rounds"
  (lines 803 to 805), in the same prompt that carries the summaries.
- Cannot do: none stated.
- Depends on: AR3-10, AR3-22.
- Place: tools.py lines 764 to 806.

## AR3-12. Filling the batch: parse one section, keep only valid new items, ask for the rest, up to 20 tries (X-097 BioDiscoveryAgent)
- What it is: the reply is accepted only if a `Solution:` section can be found. Its items are split on commas, list
  numbers removed, and kept only if they are in the pool, not tested before and not already chosen this round. If the
  batch is still short, the next try's prompt adds how many are held, which they are, and how many more are wanted. In
  the last four tries the model is given a shortened list of the untested pool to choose from, made by a cheaper model
  from blocks of the pool. If every try fails, the round adds nothing.
- Law: `parse_entries` regex `f"{e}:([\s\S]*)"` with entries `["Solution"]`; on failure `valid_format = False` and
  `prompt_update = ''` (tools.py lines 520 to 530, 629, 892 to 902). `gene_next_sample =
  list(set(pred_genes).intersection(set(measured_genes)))` (lines 913 to 914); `new_genes_pred = list(set(gene_next_sample)
  - set(gene_sampled) - set(curr_sample))` (lines 586 to 588); "You have so far predicted {} out of the required {}
  genes for this round ... Please add {} more genes to this list. Remember not to include previously tested genes
  including: \n " + `str(list(dropped_genes))` (lines 593 to 603). `if itr >= args.prompt_tries - 4:` then
  `summarize_remaining_genes(genes_remain)` and "Please add {} more genes to this list from {}." (lines 928 to 939, 568
  to 581). `if itr == args.prompt_tries-1: np.save(... gene_sampled)` (lines 941 to 943).
- Sizes: `--prompt_tries` default 20 (research_assistant.py line 155); the switch at the last 4 tries (tools.py line
  928); pool shortening in blocks `bs=1000`, `summary_size=20` items per block, `model="claude-1"` (lines 536 to 559).
  The batch is cut to `curr_sample[:args.num_genes]` (line 923).
- Conditions: the list shown as "previously tested genes" is `dropped_genes`, the proposed names that were not in the
  pool (lines 917, 602): recorded as it stands. `num_genes_pick` is set only on the first entry into the last-four
  branch (lines 930 to 934). A failed format resets the update so the next try repeats the round's base prompt (line
  902, 945).
- Cannot do: none stated.
- Depends on: AR3-9.
- Place: tools.py lines 520 to 606, 841 to 945.

## AR3-13. The critic stage: the same model, as "advisor", may replace the whole batch (X-097 BioDiscoveryAgent; differs from A4)
- What it is: when switched on, after the batch is filled a second prompt shows the results so far and the planned
  batch and asks for a critique and an updated selection of the same size, with "do not critique/make changes if there
  is no need". Its reply goes through the same parse and filling loop and its batch overwrites the round's file.
- Law: "Now for the next round of experiment your students are planning on testing the following genes: " +
  `str(curr_sample[:args.num_genes])`; "As an advisor, please critique this plan and suggest some changes to it. Use
  this format: 1. Critique: ... 2. Updated Solution: Give an updated selection of {args.num_genes} genes ..." "Please
  do not critique/make changes if there is no need to make a change." (tools.py lines 966 to 971). `curr_sample = []`
  before its loop (line 976); `np.save(... 'sampled_genes_' + str(curr_step + 1) ...)` again (lines 1013 to 1016).
- Sizes: same `prompt_tries` (20) and last-4 switch (lines 978, 1019); `--critique` default False
  (research_assistant.py line 156).
- Conditions: the critic is called with `model = args.model` (tools.py line 984), the same model as the proposer; the
  existing account's A4 says "a second model, the critic" (FIELD-PUBLISHED-SYSTEMS.md line 116). The critic's prompt
  does not carry the literature or enrichment text the proposer saw (lines 950 to 973).
- Cannot do: none stated.
- Depends on: AR3-12.
- Place: tools.py lines 947 to 1036.

## AR3-14. A tool called from a fixed slot in the reply: the harness cuts the reply, runs the tool, asks again (X-097 BioDiscoveryAgent)
- What it is: in the tool variants the reply format has a slot between the plan and the solution ("Gene Search: Name
  a gene ..."). When the reply holds that slot, the harness keeps the reply up to the solution, runs the named lookup
  on the slot's text, appends the lookup's output, and calls the model again with the prompt plus that partial reply
  so that the solution is written after the tool output. One variant, so one tool kind, per run, chosen by a flag.
- Law: `if "Gene Search:" in completion: completion_pre = completion.split("4. Solution:")[0]`; `completion_pre =
  completion_pre + "Gene Search Result:" + gene_search_f(...)`; `completion_post = complete_text(prompt_try +
  anthropic.AI_PROMPT + completion_pre + "\n\n3. Solution:", ...)`; `completion = completion_pre + "\n\n4. Solution:" +
  completion_post` (tools.py lines 857 to 864; the same for "Correlated Genes:", "Active Tissues:", "Reactome
  Pathways:", lines 865 to 890). The variant: successive `if args.gene_search / combinatorial / topk / rna / pathways:
  initial_prompt = ...` so the last flag set wins (research_assistant.py lines 381 to 390).
- Sizes: similarity search returns 10 items (cosine similarity, top 11 less the item itself) or, in the "diverse" form,
  the 50 least similar (tools.py lines 295 to 298); correlated items K=10 (gene.py line 166); tissues K=10 (gene.py
  line 127). The feature file for the similarity search needs "at least 300MB of free space" (README line 42).
- Conditions: the second call is told "3. Solution:" while the format numbers it 4 (tools.py line 863 against
  research_assistant.py line 56): recorded as it stands. The opening prompts hold only `{research_problem}`; the
  `tools_prompt` built from the tool table (tools.py line 676) is passed to `.format` but has no place in them
  (research_assistant.py lines 34 to 101).
- Cannot do: none stated.
- Depends on: AR3-10.
- Place: tools.py lines 848 to 890, 284 to 298; research_assistant.py lines 47 to 101, 381 to 390; gene.py lines 126
  to 195.

## AR3-15. Lookups the harness runs itself each round and puts in the prompt: literature and pathway enrichment (X-097 BioDiscoveryAgent)
- What it is: two kinds of outside lookup are not chosen by the model but run by the loop on fixed rounds. Literature:
  in the first rounds the model writes a one-line search query from the current state; a few papers are fetched and
  each is summarised; the summaries accumulate across rounds and the whole accumulated text goes into every later
  prompt, with an instruction to look for what is not yet there. Enrichment: from the second round, the hits so far
  are run through an enrichment service; the items occurring most often across the top pathways, less those tested,
  are listed in the prompt.
- Law: `if curr_step < 5 and args.lit_review:` ... `lit_review_summary += get_lit_review(str(lit_review_prompt),
  model=args.model, max_number=4)` (tools.py lines 815 to 820); "Try to gather information which is not repititive to
  what you have" (line 817). `what_to_query`: "come up with a one-line very focussed query" (get_lit_review.py lines
  121 to 131). `if curr_step > 0 and args.reactome:` `get_enrichment(hits, database="Reactome_2022")` then
  `get_topk_genes_in_reactome(path_ids, gene_sampled)` (tools.py lines 830 to 839); `gene_counter.most_common(K)`
  (gene.py lines 315 to 327).
- Sizes: literature in rounds 0 to 4 (`curr_step < 5`), 4 papers per query (tools.py lines 815, 818); PubMed
  `_rateLimit = 11`; on any error "Rate limit reached. Waiting for 10 seconds" and retry without limit; the outer loop
  repeats until the review is longer than 10 characters (get_lit_review.py lines 200 to 224). Enrichment top_k=10
  pathways (gene.py line 199), K=30 candidate items (gene.py lines 301, 315).
- Conditions: the literature summary for each paper is made from title, abstract, methods, conclusions and results
  (get_lit_review.py line 220). The enrichment runs on the hits, so it needs at least one round of results (`curr_step
  > 0`).
- Cannot do: comment at get_lit_review.py line 137: "implement some logic here to let the LLM choose which papers it
  wants to read from a huge set of just titles" (not done).
- Depends on: AR3-16.
- Place: tools.py lines 716 to 839; get_lit_review.py lines 121 to 226; gene.py lines 199 to 327.

## AR3-16. Reading a long text by blocks, one description per block, then one merging call (X-097 BioDiscoveryAgent)
- What it is: a text too long for one call is cut into fixed blocks; each block is sent with the reader's question and
  a rule to state only what the block confirms and to say what it cannot find; if there is more than one block, a
  last call merges the block descriptions into one answer.
- Law: `blocks = ["".join(lines[i:i+200]) for i in range(0, len(lines), 200)]` (tools.py line 106); "Only describe
  what is objectively confirmed by the file content. Do not include guessed numbers. If you cannot find the answer to
  certain parts of the request, you should say "In this segment, I cannot find ..."." (line 120); merge: "Given the
  relevant observations for each segments of a file, summarize to get a cohesive description of the entire file"
  (line 129). The same in get_lit_review.py with 2000 (lines 86 to 118).
- Sizes: 200 lines per block (tools.py lines 106 to 111); 2000 per block (get_lit_review.py lines 88 to 93).
- Conditions: in get_lit_review.py the argument is a string (line 220 to 221), so `lines[i:i+2000]` cuts it into
  2000-character blocks, not lines. The merge header `"Segment {idx}: \n\n"` is a plain string, not a formatted one
  (tools.py line 128; get_lit_review.py line 110), so each block is labelled with the literal text `{idx}`. Both as
  they stand.
- Cannot do: none stated.
- Depends on: AR3-22.
- Place: tools.py lines 94 to 136; get_lit_review.py lines 86 to 118.

## AR3-17. The action-tool table and its parser, carried from a general research agent (X-097 BioDiscoveryAgent)
- What it is: a table of fifteen named tools, each with a description, a usage block (`Action:` and `Action Input:`
  with a JSON-like object of named fields), a text saying what the observation will be, and a function. The parser
  takes the text between the first `{` and `}` and pulls the named fields in order by one regular expression; a
  failure returns the caller's `invalid_action_error`. Errors inside tools come back as text ("Error: cannot find
  script ...").
- Law: `s = s.split("{")[1].split("}")[0].strip()`; `pattern += f'"{e}":([\s\S]*),\s*'` per field; `if result is None:
  raise Exception("Invalid: " + s)` (tools.py lines 24 to 34). `construct_tools_prompt` writes "- {tool_name}:
  {description} Usage: ``` {usage} Observation: [{return}] ```" per tool (lines 504 to 518).
- Sizes: 15 entries in `ALL_TOOLS` (tools.py lines 1091 to 1259): Research Log, List Files, Read File, Inspect Script
  Lines, Edit Script (AI), Edit Script (Direct), Undo Edit Script, Execute Script, Request Help, Reflection, Final
  Answer, Work On Subtask, Copy File, Arxiv Search, Gene Search. Research Log content "within 500 character limit"
  (line 1098); Inspect Script Lines and Edit Script (Direct) "limited to 100 lines" (lines 149 to 150, 1125, 1149).
  The run sets `all_tools = ['Reflection', 'Arxiv Search']`, plus 'Request Help' with `--enable_help`
  (research_assistant.py lines 178 to 186).
- Conditions: the gene-task loop does not parse `Action:` replies; its only parsed entry is `Solution` (tools.py line
  629); the code that would do so is commented out (line 630). Leftover tasks of the general agent are in the task
  switch (`debug`, `cifar10-training`, `speed-up`, `add-metric`, `literature-review`, `bibtex-generation`,
  research_assistant.py lines 198 to 307). The Arxiv Search usage names the field `query` while its function parses
  `script_name` (tools.py lines 1236 against 303); Final Answer has `"function": None # should link to evaluation`
  (line 1208). Recorded as they stand.
- Cannot do: none stated.
- Depends on: none.
- Place: tools.py lines 24 to 52, 56 to 400, 504 to 518, 1091 to 1265.

## AR3-18. Edits with a timestamped backup, a diff shown back, and undo from the latest backup (X-097 BioDiscoveryAgent)
- What it is: the two edit tools copy the file to a `backup/` folder under a name with the time before writing; the
  instruction-driven edit has another model rewrite the whole file, saves it under a given name and returns the
  unified diff with "please check if the edit is correct and desirable"; the direct edit replaces a line range. Undo
  copies back the newest backup of that file and deletes the backup.
- Law: `backup_name = os.path.join(folder_name,"backup", f"{script_name}_{datetime.datetime.now().strftime('%Y-%m-%d_%H-%M-%S')}")`
  (tools.py lines 183, 234); `difflib.unified_diff(...)` (line 243); undo: `backup_files.sort(); backup_file =
  backup_files[-1]`, copy, `os.remove(backup_file)` (lines 255 to 262). The edit prompt: "Provide the full code after
  the edit, making no other changes." (line 215).
- Sizes: backup names to the second (line 183); direct edit up to 100 lines by its description (line 1149).
- Conditions: "#TODO: handle long file editing" (line 194); the whole file is sent to the editing model (lines 206 to
  217).
- Cannot do: long files (the TODO, line 194).
- Depends on: AR3-17.
- Place: tools.py lines 161 to 267.

## AR3-19. A nested loop for a subtask, and memory by log, summary and plan update, present but not wired (X-097 BioDiscoveryAgent)
- What it is: "Work On Subtask" copies the agent's history, empties its actions and observations, adds the subtask to
  the problem text and runs a fresh agent loop on it with the low-level tools. Three more functions keep memory between
  steps by model calls: one summarises an action and its observation into fixed sections, one pulls what is relevant
  from the research log for the current plan, one rewrites the plan and status from the last step's summary. A run can
  be continued from a saved `current_history.json`, research log and folder backup.
- Law: `current_history = copy.deepcopy(kwargs["current_history"])`; `current_history["actions"] = []`; `return
  agent_loop(current_history, steps = 20, ...)` (tools.py lines 494 to 501). "[Reasoning]: ... [Action]: ...
  [Observation]: ... Do not include additional information or suggestions." (lines 411 to 416). "Do not include any
  result that is guessed rather than directly confirmed by the observation." (line 462). Restore: research_assistant.py
  lines 354 to 370.
- Sizes: subtask loop `steps = 20` (tools.py line 501); `last_steps = 3` (line 678), and the commented text "Here are
  the exact several steps you have done most recently (up to 3 steps)" (line 741).
- Conditions: in the gene loop the retrieval call and its prompt text are commented out (`prompt += ''`, lines 732 to
  743); the summary and plan-update calls appear only inside the string literal of lines 1038 to 1085 or not at all;
  `work_on_subtask` refers to `low_evel_instructions`, a name defined nowhere in the member (line 499; the commented
  block at lines 471 to 485 is `low_level_instructions`). As they stand.
- Cannot do: "# TODO: sliding window/ vector retrieval" (line 425).
- Depends on: AR3-17.
- Place: tools.py lines 402 to 501, 678, 723 to 743; research_assistant.py lines 320 to 371.

## AR3-20. Scoring a run: share of the hit list found in the cumulative file of the last round (X-097 BioDiscoveryAgent; extends A4's measure)
- What it is: the score reads the file of everything tested up to the named round and counts how many of the stored
  hits it holds, as a share of all hits (as a raw count for the pair task); optionally a list of common essential items
  is removed from both sides first.
- Law: `hits = list(set(pred).intersection(topmovers))`; `accuracies.append(len(hits)/len(topmovers))` (analyze.py
  lines 32 to 36); with `essential == 0`: `topmovers = list(set(topmovers) - set(essential))`, `pred = list(set(pred) -
  set(essential))` (lines 28 to 31).
- Sizes: `--rounds` default 5, `--trials` default 1 (analyze.py lines 44 to 45); the essential list CEGv2.txt, 685
  lines.
- Conditions: the path read inside the trials loop does not depend on the trial number (analyze.py lines 17 to 19),
  so each trial reads the same file. As it stands.
- Cannot do: none stated.
- Depends on: AR3-9.
- Place: analyze.py lines 7 to 48.

## AR3-21. A baseline without a model: grow each round from the pathways of what was sampled (X-097 BioDiscoveryAgent)
- What it is: the baseline starts from named pathways, takes the items occurring most often in them, and each later
  round runs enrichment on everything sampled so far and adds the most frequent untested items; when one database
  gives too few it fills from a second.
- Law: `genes = get_topk_genes_in_reactome(path_ids, gene_sampled, K=sample_size)`; `if len(genes) < sample_size:`
  "trying KEGG enrichment" (baseline.py lines 21 to 27); `all_sampled = gene_sampled + genes` saved as round i+1 (lines
  29 to 31).
- Sizes: `sample_size = 128` (32 for one data set) (lines 38, 49); rounds 1 to 5 (`for i in range(1, 5)` after round
  1, line 15); two or three starting pathways per data set (lines 39 to 51).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: AR3-15 (the same enrichment functions).
- Place: baseline.py lines 6 to 52.

## AR3-22. Model calls: routed by model name, one stop word, every call logged with its token counts (X-097 BioDiscoveryAgent)
- What it is: one entry point sends a prompt to one of three services by the model's name; every call is written to a
  per-step log file with the prompt, the reply and the prompt and reply token counts; summarising jobs are sent to a
  named older, cheaper model at low temperature.
- Law: `if model.startswith("claude"):` Anthropic; `elif "/" in model:` CRFM; `else:` OpenAI; stop sequences
  `[anthropic.HUMAN_PROMPT, "Observation:"]` or `["Observation:"]` (LLM.py lines 170 to 182). `num_prompt_tokens =
  len(enc.encode(...))` with `tiktoken.get_encoding("cl100k_base")` (lines 8, 42 to 54). `FAST_MODEL = "claude-v1"`;
  `complete_text_fast(...)` at `temperature =0.01` (lines 185 to 187).
- Sizes: `max_tokens_to_sample = 2000`, `temperature=0.5` defaults (LLM.py lines 57, 106, 148); log files per round
  `step_{t}_log.log`, `step_{t}_critique_log.log`, `step_{t}_log_neg_sum.log`, `step_{t}_log_pos_sum.log` (tools.py
  lines 787, 793, 841, 949).
- Conditions: a service error ends the program: `exit()` before the `raise` (LLM.py lines 87 to 93, 133 to 137). Token
  counts for every model use the one tokenizer named (line 8).
- Cannot do: none stated.
- Depends on: none.
- Place: LLM.py lines 1 to 187.

## AR3-23. Per-item summaries made in parallel threads, with a page cache (X-097 BioDiscoveryAgent)
- What it is: for a table of items, one summary per item is made in a thread pool: the item's reference page is
  fetched once and kept in a module-level dictionary; the model is asked for a summary of "strictly less than 1-2
  lines" useful to the problem; results are joined back into the table as they finish.
- Law: `with concurrent.futures.ThreadPoolExecutor() as executor: futures = [executor.submit(summarize_gene,
  gene_name) for gene_name in data.index]`; `for future in concurrent.futures.as_completed(futures):` (get_gene_summary.py
  lines 94 to 99); cache `gene_name_to_summary_page = {}` (line 62).
- Sizes: page fetch `timeout=30` seconds (line 27); thread count the library default (line 94, no argument).
- Conditions: the member is not imported by the loop members read (no reference to `summarize_gene_table` or
  `get_gene_summary` in tools.py, research_assistant.py, LLM.py, get_lit_review.py, baseline.py, analyze.py).
- Cannot do: none stated.
- Depends on: none.
- Place: get_gene_summary.py lines 1 to 101.

---

## X-096 Biomni (snap-stanford/Biomni, main)

Members read whole: biomni/agent/a1.py lines 1 to 2710 (of 3,001; lines 2139 to 2540 by function name only, they render
the transcript to markdown and PDF; lines 2711 to 3,001, the Gradio demo, not read), biomni/agent/react.py (465),
biomni/agent/env_collection.py (313), biomni/agent/function_generator.py (119), biomni/agent/qa_llm.py (50),
biomni/model/retriever.py (203), biomni/tool/tool_registry.py (89), biomni/tool/support_tools.py (388), biomni/llm.py
(275), biomni/config.py (99), biomni/know_how/loader.py (348), biomni/eval/biomni_eval1.py lines 1 to 225 (of 324).
biomni/utils.py (2,366): lines 25 to 319, 807 to 936, 1,021 to 1,320 read; the rest by function name only (display,
gene-name lookups, PDF). Not read: the domain tool modules under biomni/tool/ (about 1.4 MB), the tool description
modules (counted only), env_desc*.py, the know-how documents, task/*.py, biorxiv_scripts/, DETAILS.md, README.md,
docs/, tutorials/, biomni_env/ (environment install). The existing account has no entry for Biomni.

## AR3-24. One agent as a two-node graph: generate, then execute the code block, until a solution tag (X-096 Biomni)
- What it is: the agent is a state graph with a `generate` node and an `execute` node. Each model turn must hold either
  an `<execute>` block of code or a `<solution>` block. A solution ends the run; an execute block is run and its output
  is appended as an `<observation>`; then the model is called again with the whole message list. Code is the only way
  tools are called: the model imports and calls functions inside the code it writes.
- Law: "In each response, you must include EITHER <execute> or <solution> tag. Not both at the same time." (a1.py line
  1142). Routing: `if answer_match: state["next_step"] = "end"` / `elif execute_match: ... "execute"` / `elif
  think_match: ... "generate"` (lines 1438 to 1443); `workflow.add_edge("execute", "generate")` (line 1637). Stop
  sequences `["</execute>", "</solution>"]` (line 199). The model call: `messages = [SystemMessage(content=system_prompt)]
  + state["messages"]` (line 1389).
- Sizes: `"recursion_limit": 500`, `thread_id` 42 (lines 1774, 1811); a checkpointer in memory (`MemorySaver`, lines
  1642 to 1643). Default model `"claude-sonnet-4-5"`, temperature 0.7 (config.py lines 36 to 37); Anthropic and custom
  models `max_tokens=8192` (llm.py lines 187, 265).
- Conditions: a missing closing tag is added before parsing (a1.py lines 1415 to 1420, 1474 to 1475); when there is
  no execute tag, a fenced code block with no solution is taken as one (lines 1428 to 1433); for GPT models a reminder
  to use the tags is added to the system prompt (lines 1384 to 1387).
- Cannot do: none stated.
- Depends on: AR3-25, AR3-26, AR3-27.
- Place: a1.py lines 51 to 54, 1098 to 1143, 1380 to 1470, 1555 to 1644, 1759 to 1789.

## AR3-25. A reply without tags: corrected twice, then the run ends (X-096 Biomni)
- What it is: when a reply holds none of the tags, a fixed correcting message is added and the model is called again;
  when two such corrections are already in the history, the run is ended with a fixed message instead.
- Law: `error_count = sum(1 for m in state["messages"] if isinstance(m, AIMessage) and "There are no tags" in
  m.content)`; `if error_count >= 2:` end with "Execution terminated due to repeated parsing errors." (a1.py lines 1447
  to 1460); otherwise `HumanMessage("Each response must include thinking process followed by either <execute> or
  <solution> tag. But there are no tags in the current response. Please follow the instruction, fix and regenerate the
  response again.")` (lines 1463 to 1468).
- Sizes: the limit 2 (line 1451).
- Conditions: the count looks for the phrase in `AIMessage` objects, while the correction is added as a
  `HumanMessage` (lines 1448, 1464): as the code stands the counted number does not include the corrections. Recorded
  as it stands; no run was made.
- Cannot do: none stated.
- Depends on: AR3-24.
- Place: a1.py lines 1444 to 1469.

## AR3-26. Running the code: Python in one shared namespace, R and Bash by marker, each under a time limit, output cut at 10,000 characters (X-096 Biomni)
- What it is: the code in an execute block runs as R if it starts with `#!R`, as a Bash script with `#!BASH`, as one
  command line with `#!CLI`, otherwise as Python. Python runs with `exec` in one module-level dictionary kept across all
  steps, so variables persist from step to step. Each run is in a thread joined with a time limit; on timeout an
  exception is raised into the thread and an error text is returned. An output over 10,000 characters is cut to its
  first 10,000 with a note. Every execution is also stored with the message that caused it and any captured plots.
- Law: `_persistent_namespace = {}` ... `exec(command, _persistent_namespace)`; on exception `output = f"Error:
  {str(e)}"` (support_tools.py lines 7, 31, 37 to 38). `thread.join(timeout)`; `if thread.is_alive():` ...
  `ctypes.pythonapi.PyThreadState_SetAsyncExc(..., SystemExit)`; return "ERROR: Code execution timed out after
  {timeout} seconds. Please try with simpler inputs or break your task into smaller steps." (utils.py lines 183 to
  235). `if len(result) > 10000:` "The output is too long to be added to context. Here are the first 10K
  characters..." (a1.py lines 1521 to 1525). Bash scripts get `#!/bin/bash` and `set -e` if absent (utils.py lines 104
  to 111).
- Sizes: `timeout_seconds: int = 600` (config.py line 33; a1.py line 1481 comment "10 minutes = 600 seconds"); output
  cap 10,000 characters (a1.py line 1521); plots saved at `dpi=150` (support_tools.py line 60).
- Conditions: the code's own comment: forcing a thread to stop "is a bit dangerous and not 100% reliable" (utils.py
  lines 219 to 228). Threads, not processes, are used so that "variables persist in the global namespace between
  function calls" (utils.py lines 184 to 186). Custom tools are put into the same namespace and into `builtins` before
  each Python run (a1.py line 1516; utils.py lines 1284 to 1313).
- Cannot do: a clean forced stop of a running thread (utils.py lines 219 to 221).
- Depends on: AR3-24.
- Place: a1.py lines 1471 to 1553; support_tools.py lines 1 to 138; utils.py lines 25 to 243, 1284 to 1313.

## AR3-27. The system prompt: a checklist plan and every resource listed, or only those a model picked (X-096 Biomni)
- What it is: the system prompt tells the model to make a numbered checklist plan first and to show it updated after
  each step (done, failed with reason, modified); then lists the function dictionary (every tool's name, description,
  required and optional parameters, grouped by module), the data lake files with descriptions, the software libraries
  with descriptions, and, highlighted first, any custom tools, data, software and know-how documents. Without retrieval
  all of them are listed; with retrieval only those selected for the query (AR3-28).
- Law: "Given a task, make a plan first. The plan should be a numbered list of steps ... Format your plan as a
  checklist ... If a step fails or needs modification, mark it with an X and explain why ... Always show the updated
  plan after each step" (a1.py lines 1102 to 1119). "When calling the existing python functions in the function
  dictionary, YOU MUST SAVE THE OUTPUT and PRINT OUT the result ... Otherwise the system will not be able to know what
  has been done." (lines 1135 to 1137). Tool text: `textify_api_dict` writes "Import file:", "Method:", "Description:",
  "Required Parameters:", "Optional Parameters:" with "[Default: ...]" (utils.py lines 807 to 842). Custom resources:
  "PRIORITIZE using these resources ... Always consider these FIRST" (a1.py lines 1165 to 1169).
- Sizes: 22 tool modules read into `module2api` (utils.py lines 846 to 869); about 224 tool entries in the description
  modules (a count of `"name":` keys by pattern, not parsed); descriptions wrapped at 80 characters (a1.py line 939);
  know-how descriptions cut to 200 characters (loader.py lines 160 to 161); 2 know-how documents in the archive
  (members `know_how/*.md`).
- Conditions: at `configure` time ALL know-how documents go into the system prompt in full, without their metadata
  section: "Load ALL know-how documents into initial system prompt" (a1.py lines 1351 to 1366). `configure` is run
  again after every `add_tool`, `add_mcp`, `add_data`, `add_software` (lines 340, 587, 712, 812). With `self_critic`
  a line about feedback is added (lines 1146 to 1149).
- Cannot do: none stated.
- Depends on: AR3-28, AR3-29.
- Place: a1.py lines 898 to 1287, 1289 to 1378; utils.py lines 807 to 876; know_how/loader.py lines 28 to 163.

## AR3-28. Choosing the resources for a task: one model call over numbered lists, "be generous" (X-096 Biomni)
- What it is: before the run, if retrieval is on, one call to the agent's own model gets the user's query and four
  numbered lists (tools, data lake items, libraries, know-how summaries) and returns, per list, the indices to keep.
  The kept items replace the full lists in the system prompt; know-how documents chosen go in with their full text.
- Law: "Be generous in your selection - include resources that might be useful for the task ... It's better to include
  slightly more resources than to miss potentially useful ones." (retriever.py lines 35 to 36); guidelines "ALWAYS
  prioritize database tools for general queries - include as many database tools as possible", "Include all literature
  search tools", "When in doubt ... include it rather than exclude it" (lines 77 to 86). Reply form "TOOLS: [list of
  indices] DATA_LAKE: [...] LIBRARIES: [...] KNOW_HOW: [...]" parsed by `re.search(r"TOOLS:\s*\[(.*?)\]", ...)`
  (lines 54 to 61, 176 to 201); indices past the list end are dropped (lines 109 to 130).
- Sizes: one model call per task (a1.py line 1702); `use_tool_retriever: bool = True` by default (config.py line 40);
  fallback model `ChatOpenAI(model="gpt-4o")` if none is given (retriever.py lines 92 to 93).
- Conditions: a list whose indices do not parse stays empty (`contextlib.suppress(ValueError)`, retriever.py lines 178
  to 201). A chosen tool without a known module is put under `"biomni.tool.scRNA_tools"` as a fallback (a1.py lines
  1851 to 1853, 1871 to 1873). In the older `react` agent the code tool is always added to the chosen tools
  (react.py lines 428 to 431).
- Cannot do: none stated.
- Depends on: AR3-29.
- Place: model/retriever.py lines 1 to 203; a1.py lines 1646 to 1757, 1769 to 1771, 1829 to 1935.

## AR3-29. Tools as described functions in a registry; new tools added from code, from MCP servers, or exposed as one (X-096 Biomni)
- What it is: every tool is a dictionary with name, description and required parameters (optional parameters and module
  where known), kept in a registry with numeric ids. A user's Python function is turned into such a dictionary by the
  model reading its source; tools of an MCP server are read from a configuration file or discovered by listing the
  server's tools, and each is wrapped as a synchronous function that opens a session for each call. The agent's own
  tools can also be served out as an MCP server, each wrapped to return a dictionary with "result" or "error".
- Law: `required_keys = ["name", "description", "required_parameters"]` (tool_registry.py lines 32 to 34);
  `function_to_api_schema`: the model writes the schema with structured output, `for _ in range(7): try: ...
  ast.literal_eval(api)`, else "Error: Could not parse the API schema" (utils.py lines 251 to 289); "Strictly follow
  the input from the function - don't create fake optional parameters." (line 269). MCP: `session.list_tools()` (a1.py
  line 392); `session.call_tool(tool_name, kwargs)` per call (lines 418 to 437). Serving: `mcp.tool()(wrapper_func)`
  (line 2047); the wrapper returns `{"result": result}` or `{"error": str(e)}` (lines 2550 to 2587).
- Sizes: up to 7 tries to get a parsable schema (utils.py line 279).
- Conditions: an added tool with an existing name updates the old entry (a1.py lines 284 to 294); each change rebuilds
  the registry's document table (lines 300 to 314). Environment values written `${NAME}` in the MCP file are read from
  the environment (lines 478 to 487).
- Cannot do: none stated.
- Depends on: AR3-27.
- Place: tool/tool_registry.py lines 1 to 89; a1.py lines 225 to 588, 1995 to 2059, 2541 to 2625; utils.py lines 245
  to 315.

## AR3-30. Self-critique rounds: after a solution, the same model criticises the whole history and the run goes on (X-096 Biomni)
- What it is: in self-critic mode a solution does not end the run; it goes to a critic node that, for a set number of
  rounds, asks the model (with all messages) to criticise "harshly" what is missing, adds the critique as a user
  message beginning "Wait... this is not enough", and sends the run back to generate. After the set number of rounds a
  solution ends the run.
- Law: `if self.critic_count < test_time_scale_round:` ... "Examine the previous executions, reaosning, and solutions.
  Critic harshly on what could be improved? Be specific and constructive. Think hard what are missing to solve the
  task. No question asked, just feedbacks." (a1.py lines 1579 to 1590); `"Wait... this is not enough to solve the
  task. Here are some feedbacks for improvement:\n{feedback.content}"` (lines 1594 to 1597). Edge `"end":
  "self_critic"` (lines 1613 to 1629).
- Sizes: `test_time_scale_round=0` by default (a1.py line 1289), so no critique rounds unless set; `critic_count`
  reset to 0 at each `go` (line 1766).
- Conditions: the critique is asked of the same model object (`self.llm.invoke`, line 1591).
- Cannot do: none stated.
- Depends on: AR3-24.
- Place: a1.py lines 1289, 1568 to 1629.

## AR3-31. The answer taken from the transcript by a second, structured call (X-096 Biomni)
- What it is: after a run, the result in a required form is not parsed from the solution tag but extracted by one more
  model call: a system message names the output requirement and the whole log is given as one user message; the model
  answers in a given structured class.
- Law: "You are evaluateGPT, tasked with extract and parse the task output based on the history of an agent. Review
  the entire history of messages provided. Here is the task output requirement: ..."; `checker_llm =
  self.format_check_prompt | self.llm.with_structured_output(output_class)`; `checker_llm.invoke({"messages": [("user",
  str(self.log))]})` (a1.py lines 1942 to 1960; the same in react.py lines 447 to 465 and qa_llm.py lines 32 to 50).
- Sizes: one call per result.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: AR3-24.
- Place: a1.py lines 1942 to 1960.

## AR3-32. Scoring against a fixed benchmark: exact match per task kind, reward 0 or 1 (X-096 Biomni)
- What it is: an evaluation loader keys each benchmark item by task name and instance number and scores an answer by a
  rule chosen by task name: exact string match (case folded for some), equality of one field of a parsed answer, or any
  overlap between predicted and true sets.
- Law: "Reward score (0.0 to 1.0)" (biomni_eval1.py line 51); e.g. `return 1.0 if user_answer.strip().upper() ==
  ground_truth.strip().upper() else 0.0` (line 80); `if predicted_genes and set(true_genes) & set(predicted_genes):
  return 1.0` (line 149); an unknown task raises (line 158); a parse failure of a structured answer gives 0.0 (lines
  116 to 117, 154 to 155).
- Sizes: 9 task-name rules (lines 74 to 156); splits "train" and "val" counted (lines 208 to 212).
- Conditions: the data set is read from a fixed remote parquet path (line 31).
- Cannot do: none stated.
- Depends on: none.
- Place: eval/biomni_eval1.py lines 14 to 225.

## AR3-33. The older ReAct form: native tool calls, each tool in its own process under a time limit (X-096 Biomni)
- What it is: a second agent class binds every described tool to the model as a native tool call; a tool node runs
  each requested call and returns its result as JSON in a tool message; the run ends when a reply asks for no tool.
  Each tool function is wrapped to run in a separate process that is terminated, then killed, after the time limit.
  Optional prompt variants add a "Research Plan and Status" rule and a "reflection" step after each tool use.
- Law: `llm_with_tools = llm.bind_tools(tools)` (react.py line 274); `for tool_call in state["messages"][-1].tool_calls:`
  ... `ToolMessage(content=json.dumps(tool_result), ...)`, on error `json.dumps({"error": str(e)})` (lines 285 to 307);
  `if not hasattr(last_message, "tool_calls") or not last_message.tool_calls: return "end"` (lines 310 to 319).
  Timeout: `proc.join(timeout)`; `proc.terminate()`; `proc.join(1)`; `os.kill(proc.pid, signal.SIGKILL)` (lines 112 to
  132). "Research Plan and Status must only include progress that has been made by previous steps. It should not
  include results not directly confirmed by the previous observation." (line 200).
- Sizes: `"recursion_limit": 50` (react.py line 438), against 500 in the A1 agent; timeout from config, 600 s; 1 s
  grace before the kill (line 126).
- Conditions: with `react_code_search` only two tools are bound, the code runner and a web search (lines 178 to 189).
- Cannot do: none stated.
- Depends on: AR3-28, AR3-29.
- Place: agent/react.py lines 31 to 445.

## AR3-34. Reading a long paper by overlapping chunks, then one consolidating call to JSON (X-096 Biomni)
- What it is: a separate agent cuts a paper's text into overlapping chunks by a recursive splitter, sends each chunk
  with a strict selection prompt, joins all chunk answers with a separator, and asks for one consolidated JSON object
  with three lists; if the reply is not JSON it tries a fenced block, else returns an error object holding the raw
  reply.
- Law: `RecursiveCharacterTextSplitter(chunk_size=self.chunk_size, chunk_overlap=self.chunk_overlap, ...,
  separators=["\n\n", "\n", ". ", " ", ""])` (env_collection.py lines 147 to 153); `"\n\n===== CHUNK SEPARATOR
  =====\n\n".join(chunk_results)` (line 191); "it's better to return NO tasks than to include tasks that aren't
  extremely common" (line 78); fallbacks (lines 198 to 230); missing keys filled with empty lists (lines 241 to 243).
- Sizes: `chunk_size=4000`, `chunk_overlap=400` characters (lines 22 to 23); chunks processed one after another (lines
  157 to 160); model `"claude-3-7-sonnet-20250219"` (line 19).
- Conditions: the member imports `biomni.agent.base_agent`, which is not a member of the archive (line 9; the class
  `base_agent` is defined in function_generator.py lines 6 to 19). As it stands.
- Cannot do: none stated.
- Depends on: none.
- Place: agent/env_collection.py lines 12 to 313.

