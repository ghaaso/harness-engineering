# Group new: measuring the result

14 blocks, from: S3b S4a S4b S5a S5b S6a S6b S7

### S3b-9. An unmodified program wrapped by the task as a stream, with counters on both sides of the wrapper
- From: `ACC-AR1` AR1-11 (X-094 `S/tools/BWAMemInstance.java` 32 to 123; `S/tools/AlignerInstance.java` 67 to 106;
  `S/utils/SAMStreamHandler.java` 37 to 111), AR1-20 (`S/hadoop/mapreduce/HalvadeCounters.java` 23 to 69).
- In the field: each first-phase task starts one instance of the external program; every input line is written to
  its standard input; a second thread reads its output, parses each line into a record and writes it on under its
  piece keys; at the end the input is closed, the task waits for the program and joins the reader. Law: writing to an
  instance that is not running raises (`if (proc.getState() != 1) { ... throw new IOException(...)`) [opened]; a
  non-zero exit raises; the program's output has to be drained while it is fed, "otherwise the process blocks"
  [account]. Counters, summed by the framework over all tasks: input items, records sent on, unaligned records, pairs
  on different units, wall time per tool, bytes of deleted temporary files: 24 of time, 2 of input, 5 of output, 5 of
  file size [account]. Its holes, as the account states them: an exception in the reading thread "is logged and the
  thread ends" and does not fail the task by itself; the parser is lenient and goes on "even if bad line"; the thread
  that would report liveness around tool calls is commented out [account].
- In the kit: the model request is the program that cannot be changed; the harness feeds it and reads it. A rule the
  kit could follow: the harness, not the worker, turns a reply into keyed records; per piece it counts what went in,
  what came out and what was dropped, and the counts are summed over the round; a reader that fails fails the unit.
- Law carried: [mine, from the counters the field keeps] conservation per piece: items in = records out + counted
  drops. The field keeps the counters and does not state the equation as a check.
- Condition carried: met: the harness parses every reply. The field's hole carries as a warning: a lenient reader
  that skips what it cannot parse loses work silently unless the counts are compared.
- Size carried: none.
- Group: new: measuring the result. Also 8 (point 4).
- Competes with, depends on: S5b-3 (a manager laid over tools not built for it); S3b-56 (accounting); S3b-10 (what a
  failure then does).
- Opened: `S/tools/AlignerInstance.java` 98 to 106.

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

---

### S4a-7. Where each of the kit's numbers can be read by a program
- From: `ACC-P43`: P43-24 (`E\plugins_mods_events.md`:311-347), P43-7 (`E\plugins_mods_api.md`:416-444), P43-48
  (`E\plugins_mods_reference.md`:71-92). `ACC-O7a`: O7a-42 (H:2033-2062), O7a-14 (H:751-801), O7a-52 (H:2373-2436),
  O7a-54 (H:2469-2529), O7a-28 (H:1287-1348), O7a-T15 (H:4437-4452).
- In the field: per request, to a `turn.step` hook: "`result.usage` holds the token counts the Claude API reports
  for a request, plus the `model` that answered: `input_tokens`, `output_tokens`, `cache_read_input_tokens`, and
  `cache_creation_input_tokens`", for subagents' requests too (`e.agentId`); per turn, `turn.complete` gives
  `e.usage` ("the turn's token totals"), `e.durationMs` and the reason (`answer`, `aborted`, `refusal`, `error`)
  (events:317-339) [opened]. `$.session.usage()` "returns context window use and plan limits" (api:428) [opened].
  **A trap:** the Agent tool's `totalTokens` is the "Token count from the subagent's final API request ... This
  isn't a total across the whole run", and `usage` the same; whole-run rollups come from "the token and cost
  counters filtered to `query_source` `"subagent"`"; a background launch returns no usage at all (H:2044-2060)
  [opened]. Time: `totalDurationMs` of a subagent; a tool's `duration_ms`, which "Excludes time spent in permission
  prompts and PreToolUse hooks" (O7a-52, O7a-54) [account]; each gate's own run time in the debug log's `Hooks:`
  lines (H:4448) [opened]. Ties: `prompt_id` equals the telemetry `prompt.id`; `transcript_path` "may lag the
  in-memory conversation" (O7a-14) [account]. On resume, `context_tokens` and `seconds_since_last_response`
  (O7a-28). Where the built-in guard is loaded, only an organisation's mod sees the host's own model requests as
  `http.fetch` events (P43-48).
- In the kit: Q2, Q3, Q6, Q7 and Q13, and the record's section 6, items 6 and 7.
- Law carried: Q6 for a worker is the sum over its requests of (input + cache read + cache written) over the tokens
  it took in; all terms are reported per request, with the model, to a program in the session. Q7 needs the kit's
  own tie from a place to a turn or agent id. The Agent tool's `totalTokens` is one request of n, so it understates
  a worker's spend by about the factor Q6 itself [mine]. The record's item 6, "whether a program can read" the
  meter, is answered by the page for a program inside a session (`$.session.usage()`); how late that reading is, and
  in what unit the "plan limits" come, is in the type declarations and not in these pages.
- Condition carried: `turn.step`, `turn.complete` and `$.session.usage()` need a mod (S4a-38); the debug lines need
  v2.1.296 and a debug run.
- Size carried: none stated.
- Group: new: measuring the result.
- Competes with, depends on: counting from transcripts per message id, this repository's present way [record]; the
  transcript "may lag", the per-request event does not.
- Opened: `E\plugins_mods_events.md`:311-347; `E\plugins_mods_api.md`:416-428; H:2044-2062, 4437-4450.

---

### S4b-38. The platform's meters: what each counts and what it leaves out
- From: `ACC-O7d`: O7d-13 (`api.md` line 424), O7d-17 (`costs.md` lines 15 to 38), O7d-18 (lines 40 to 56), O7d-19
  (lines 58 to 72), O7d-21 (lines 93 to 106), O7d-22 (lines 108 to 117), O7d-24 (line 157), O7d-45 (`headless.md`
  line 136), O7d-48, O7d-49 (lines 251 to 266), O7d-90 (`events.md` lines 311 to 347).
- In the field: **Per request:** `result.usage` "holds the token counts the Claude API reports for a request,
  plus the `model` that answered: `input_tokens`, `output_tokens`, `cache_read_input_tokens`, and
  `cache_creation_input_tokens`. The hook runs for subagents' requests too" (`events.md` line 339) [opened].
  **Per session:** the four kinds per model, and a dollar figure computed "locally from token counts at list
  price", which for subscribers "isn't relevant for billing purposes" (`costs.md` lines 21 to 25); a cache line
  with requests, share from cache, misses and their likely cause, covering "the main conversation only, not
  subagents" (line 54) [opened]. **Per plan:** bars; shares by skill, subagent, plugin and server that "can add up
  to more than 100%"; "approximate and computed from local session history on this machine" (lines 62 to 70)
  [opened]; from a program, `usage()` "returns context window use and plan limits" (`api.md` line 424) [opened].
  When the limits request fails, "most often because the usage endpoint is rate limited", the last reading
  "within the past 60 minutes" is shown (O7d-21). The count beside the spinner is "the output the current turn
  has produced so far" and nothing sent to the model (O7d-22). A headless result carries a total and a breakdown
  by model, "client-side estimates" (O7d-45); one-hour and five-minute cache writes are reported apart
  (`prompt-caching.md` line 305) [opened]. A retry is an event with its cause, `rate_limit` and `overloaded`
  among them (O7d-49). An export "streams per-user token and cost metrics into your own observability stack in
  near real time" (O7d-24). The tree of workers can be rebuilt from ids in the stream (O7d-48). Unmarked
  statements [account].
- In the kit: the instruments for Q2, Q3, Q6 and Q7, and for group 5, point 4 (the set point is "the limit less
  the reading error and less the largest rise between two readings").
- Law carried: tokens by kind are exact per request and can be had for every worker through one hook; the plan's
  meter is a reading that may be up to 60 minutes old, from an endpoint that refuses frequent reads. Q3 is (the
  rise of the plan's reading) over (the tokens of one kind spent between two readings); both sides now have a
  named source.
- Condition carried: the per-request hook runs only where mods run (not in bare mode, S4b-5). Shares in the plan's
  breakdown are of local history only.
- Size carried: a reading 60 minutes old at R3's 1.1 M tokens a minute for one reader is 66 M tokens behind, more
  than the record's lower bound of 50 M for the whole window [mine]: at that rate a stale reading is no reading.
- Group: new: measuring the result.
- Competes with, depends on: S4b-7; list (e), 1, 4, 7 and 11.
- Opened: `costs.md` lines 15 to 72; `events.md` lines 311 to 347; `api.md` lines 412 to 440; `prompt-caching.md`
  lines 305, 324 to 339.

---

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

---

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

### S6a-31. Three measures of a checked process, and the share of the spend that ends in the product
- From: `ACC-O5-genetics.md` O5-12, O5-13; X-008 lines 193 to 281.
- In the field [account]: the process is a jump process on the worker's states that settles to "a unique steady
  state" (lines 200 to 201). The error rate is the flow into wrong product over the whole flow, ξ = Jw/(Jw + Jr)
  (equation 3, lines 211 to 214); the mean time per step is τ = 1/(Jw + Jr) (equation 4, lines 215 to 220). The
  cost per step has three parts: what is lost for good, what is exchanged with the surroundings, and the order
  gained in the product: "the fewer errors occur, the more ordered is the final state" (lines 262 to 263). The
  efficiency is the third over the second, "a value lying between 0 and 1" (equation 11, lines 267 to 272). The
  last, one-way step is left out of the cost because such steps "do not take part in the discrimination itself"
  (lines 223 to 227). Every scheme is then drawn with the error as the free variable: time against error, cost
  against error, efficiency against error (lines 338 to 344) [opened]. Condition: the steady state only; "the
  transient initial" behaviour is not described (lines 201 to 203). Sizes: none.
- In the kit: per kind of place, three figures and one ratio: the share of landed places that are wrong; the
  time per landed place; the tokens per landed place; and, of the tokens spent on checking, the share that ended
  in fewer faults.
- Law carried [mine]: ξ becomes wrong places landed over places landed; τ becomes one over the rate of landing;
  the cost per step becomes tokens per landed place (Q7). The efficiency has a counterpart only as a ratio of
  counts the kit can make: faults removed per token of checking, against the same for the best scheme known.
  Entropy has none. The field's way of showing a scheme carries: the three curves against the error.
- Condition carried: a steady state: the long middle of a large job (the record's group 5 says the same of its
  laws). A job of a handful of places has none.
- Size carried: none.
- Group: new: measuring the result (the group named by S4a, S4b, S5b and S7; touches 3 and 6, point 2).
- Competes with, depends on: the record's target per job (group 6, point 2) is a floor per job; this is a rate in
  the steady state.
- Opened: X-008 lines 313 to 372; the definitions by the account only.

### S6b-16. The spread of times through a vessel as a diagnosis of how it is really mixed
- From: FIELD-CHEMISTRY: A3-040, A3-041 (K14 item 6; MIT lines 1293 to 1501).
- In the field: E(t)dt is the "Probability that a fluid element entering the vessel at t=0 exits between time t
  and t+dt"; its mean is the residence time and its variance "measures the broadness of the distribution" (1316
  to 1333). An ideal tube returns a pulse as a pulse, an ideal tank as "a sharp peak with a tail" (1298 to 1302).
  A real tank has "bypassing", "recirculation eddies" and "stagnant volumes" (1303 to 1311); channelling shows
  "peaks for each channel as well as the one for the main portion" (1445 to 1446); bypass adds an early spike and
  dead volume makes the measured mean shorter than volume over flow [account]. Tanks in series: E(t) =
  t^(n-1) e^(-t/ti)/((n-1)! ti^n) with ti the mean over n; variance = mean^2/n, so n = mean^2/variance, both
  measured (1464 to 1487). Limit: "useful for diagnosis, but not for reactor design. To calculate conversion,
  the most straightforward tactic is to model the non-ideal system as compartmental combinations of ideal
  reactors" (1488 to 1490).
- In the kit: the time of every place from its start to its landing, stamped by the dispatcher at no cost. A rule
  the kit could follow: after a round, read the spread of those times for four signatures before any rate is
  believed.
- Law carried: mean time = places in work / places landed per minute. If the measured mean of landed places is
  shorter, part of the stock is not flowing: dead stock = places in work - throughput x mean time [mine, the
  same identity]. An early spike is a bypass (places that landed without passing a stage). A second peak is a
  second route. n = mean^2/variance is the number of stages in series the times behave like: far below the real
  number of stages, one stage holds most of the time or work mixes back (rework).
- Condition carried: steady flow; a round has a start and an end, so the reading is of its middle. Places are
  not alike, so their spread adds to the variance and lowers n; like kinds are read apart.
- Size carried: none in the notes. The limit carries whole: the spread diagnoses the flow and does not give the
  fault rate.
- Group: new: measuring the result (touches 5, point 9).
- Competes with, depends on: S6b-36 (indicators) and S6b-47 (tests by realism) are in the same group; S6b-8's
  dead worker shows here as dead stock.
- Opened: MIT 1293 to 1335, 1440 to 1501.

### S6b-36. Whether the guards are still alive: counts of what they depend on, reported by exception
- From: FIELD-CHEMISTRY: A3-024, A3-025 (K13 item 8; report lines 2143 to 2186, 4107 to 4487).
- In the field: "Active monitoring provides feedback on performance before an accident or incident, whereas
  reactive monitoring involves identifying and reporting on incidents" (report 2150 to 2153); sites develop
  "leading and lagging performance indicators" (2158 to 2159). Why: injury rates "were not predictive of process
  safety performance" (2163 to 2165); audit intervals "can be too infrequent to detect rapid change", or verify
  "that the right systems are in place rather than ensuring that systems are delivering" (2177 to 2180); failures
  "frequently surprise senior managers, who believed the controls were functioning as designed" (2183 to 2186).
  For each control: its outcome and one lagging indicator; then its critical elements, chosen by "Which
  activities or operations must be undertaken correctly on each and every occasion? Which aspects of the system
  are liable to deterioration over time? Which activities are undertaken most frequently?" (4225 to 4231), with
  leading indicators on those. "As success should be the normal outcome then choosing a negative metric guards
  against being swamped by data (reporting by exception)" (4213 to 4215). Sizes: none.
- In the kit: per guard, a lagging count (faults of its kind found later) and leading counts (was it run on
  every place; was its planted-fault proof done on time). A rule the kit could follow: the counts that come free
  (tokens, passes, time) are not taken as signs that the guards work; only exceptions are reported.
- Law carried: none numeric; the three questions as the test of which elements to count.
- Condition carried: met; all of it is a program's work.
- Size carried: none.
- Group: new: measuring the result (touches 3, point 6).
- Competes with, depends on: depends on S6b-29 (the proof it counts).
- Opened: report 2143 to 2186, 4205 to 4235.

### S6b-47. Tests ranked by realism, size and time: small fast ones rank, the real one sizes, and a short test sees only the start
- From: ACC-O1: O1-9, O1-24, O1-29, O1-32, O1-36, O1-37 (catalyst lines 383 to 406, 940 to 955, 1186 to 1192, 1395 to
  1411, 1557 to 1654).
- In the field: "realistic ... test methods should attempt to model reactor operation as closely as possible.
  In addition, the ideal test would require only a small catalyst sample, a simple, inexpensive apparatus, and a
  few minutes" (catalyst 1615 to 1617). Tests of one particle are quick, but "properties of a single particle
  are rarely representative of those for the bed" (1618 to 1619). The realistic test "requires a large quantity
  (e.g., 50 g) ..., an expensive apparatus, and about 20 h"; a newer one "requires only a 5-g sample and about
  1 h" and gives "comparable results", though "the mechanisms for the two tests are different"; a third takes 10 g
  and 30 minutes (1622 to 1630). The small ones agree with each other and "are especially useful for screening
  ... to determine relative strength" (1633 to 1637). "Nevertheless, the more realistic large-scale tests are
  probably needed for accurately determining design ... rates"; since wear in service starts by one mechanism
  and goes on by another, results are collected "as a function of time in order to define which mechanism ...
  operates at startup as well as in the steady-state process. Because the mechanism may be time dependent,
  rapid, small-scale tests may produce misleading results" (1638 to 1644). For one kind of large reactor no
  small test exists (1645 to 1647). From the account: studies of model systems give mechanisms and "cannot be
  quantitatively extrapolated"; a test at levels outside those of the process brings in another phase and is
  invalid; one probe removes the thing it measures and another is used in its place; a rise in pressure drop is
  the shared sign of three causes; strength alone does not say which mechanism of wear will act [account].
- In the kit: tests of the kit itself. Rules it could follow: small fast tests (a few places, minutes) are used
  to rank variants; the rates a design is sized on (tokens per job, faults per place) are taken only from a
  whole job on a real repository; results are kept against time into the job, since a job's start differs from
  its middle (the record's limit of group 5); a test at unreal conditions (a toy repository, faults planted at
  unreal rates) is not read as a rate; a probe that changes what it measures is not used as a measure.
- Law carried: none numeric. The field's split: agreement among small tests supports order, not size.
- Condition carried: small tests that rank as the real one does: shown in the field for one class of reactor
  at laboratory scale, not in general; for the kit to be shown (list (e), 11).
- Size carried: the field's screen takes a tenth of the material and a twentieth of the time of the realistic
  test. For the kit: none.
- Group: new: measuring the result.
- Competes with, depends on: competes with sizing a design from small trials; S6b-5 (a model on paper before a
  run) and S6b-35 (a screen before the exact method) have the same two-stage form.
- Opened: catalyst 1610 to 1647.

---

### S7-15. Overhead as a sum of parts, and the grain a worker needs
- From: `ACC-P15`: P15-10, P15-11, P15-12, P15-13, P15-15, P15-16, P15-17, P15-18, P15-19, P15-20, P15-30.
  `ACC-P16`: P16-32. `ACC-O6`: O6-14.
- In the field: the time of a step is that of the slowest processor. The overhead f = 1/E - 1 is a sum,
  f = f_imbal + f_cplx + f_comm + f_wait, each part a time over T_intrinsic = T_oneproc/N_proc (P15-10, eqs. 8.1
  to 8.16) [account]. T_oneproc cannot be run at the large sizes; it is built from a phase that is the same in
  parallel (the force evaluation after the build: "exactly identical" interactions and "absolutely no
  synchronization or communication") plus e N, e about 0.006 s (P15-12). Memory is split the same way: copies of
  the code, copied data, imbalance (P15-11). **Findings.** "Most of the overhead is due to processor
  synchronization and redundant calculations" (P14-10); communication is "about a factor of 10 smaller than
  other overheads" (P15-18) [account]. The cost of the parallel form is the copied data: "Tcplx = c Mcopy,
  c ~ 0.2 (sec/kbyte)", the three kinds of model falling on one line; "adding more processors of a fixed size
  will lead to a degradation of performance which grows very slowly (logarithmically) ... overhead decreases
  rapidly (as the -2/3 power) as a function of grain size" (Salmon, lines 7055 to 7113) [opened]. Waiting: "fwait
  will increase as the square of the logarithm of Nproc, but if the grain size increases with the number of
  processors fixed, then fwait will drop as the inverse of Ngrain", "if that trend continues to hold" (lines 7255
  to 7294) [opened]. Imbalance: "within a factor of a few times" a power of N_grain, "the best that one can hope
  for", since "Load balance can only be achieved by transferring discrete bodies"; the exponent is not legible in
  the copy and -1/2, the counting error of N_grain whole items, is the reading (lines 7413 to 7421) [opened];
  small above a grain of 100. **The natural grain:** a body uses N_int others, "approximately proportional to
  log8 N, with a constant of proportionality roughly of order 100"; memory M = m_a N_grain (1 + (N_int/N_grain)^(1/3))^3;
  "the 'natural' grain size for the algorithm is simply the value of Nint"; and of this model: its assumptions
  "are grossly inaccurate", it "is a very poor model", "Its sole utility is to motivate the existence of a
  natural grain-size" (lines 6846 to 6913) [opened]. Fitted instead: copied memory per body falls with a
  logarithmic slope of -2/3 in N_grain/(N_int log2 N_proc), "must be regarded as conjecture" (lines 6920 to 6930)
  [opened]. **The whole:** on 512 processors overhead under 35 % and a speed-up over 380; taking all overhead
  away would make the program "only ... about 35% faster"; the algorithm "has probably reached the point of
  diminishing returns" (P15-13, P15-20). Elsewhere: 25 of 32 (P15-30); 80 % at 16 cores, from synchronisation
  points "Most of [which] are not algorithmically required, but allow for a much easier implementation" (P16-32).
  "Testing on 8 or 64 processors often failed to illustrate the difficulties" of several hundred (P15-13). The
  guide's code counts its own phases, lists and interactions (O6-14) [account].
- In the kit: the measures efficiency and token count given parts. Per job, what is spent beyond one worker
  doing the same work once, split into: slots idle while the slowest finishes; work that exists only because of
  the cut (copies of prefixes, summaries, what is read again); what is moved between workers; waiting at shared
  steps.
- Law carried: f is the sum of the parts over T_intrinsic. T_intrinsic becomes the job's fresh tokens and output
  under no cut, which is the floor of group 6, point 2. M_copy becomes the tokens a worker reads that another
  worker also reads. The field found copied data and waiting to be the overhead and messages a tenth of either;
  R1 and Q6 say the same of sessions, where the window read again is the copied data. N_grain becomes the items
  of an area; N_int the outside items one place needs. The memory law reads: prefix ~ (the area's own text) x
  (1 + (N_int/N_grain)^(1/3))^3.
- Condition carried: a yardstick that is the same under any cut: the kit has one in the output tokens of landed
  places. The cube-root law is for three dimensions and, by its author, a poor model; it carries only as the
  existence of a natural grain and its meaning: an area smaller than what one of its places needs from outside
  is mostly copies. The imbalance law is for blocks dealt ahead, not for places pulled one at a time.
- Size carried: with the law as it stands [mine]: an area the size of N_int holds 8 times its own text; 8 N_int,
  3.4 times; 64 N_int, 1.95 times. The floor of imbalance for n places dealt to a slot, n^(-1/2): 50 % at 4, 10 %
  at 100 [mine]. N_int for code is not known (list e, 2).
- Group: new: measuring the result. It touches group 1 (the share s of its speed formula is these four parts)
  and group 6, point 2.
- Competes with, depends on: "larger grain lowers every overhead" competes with group 1's "more pieces than
  slots" and group 7's small pieces (list d, 4).
- Opened: Salmon 6846 to 6930, 7055 to 7113, 7255 to 7294, 7412 to 7421. The rest account only.

### S7-17. How the field measures accuracy
- From: `ACC-P15`: P15-23, P15-25, P15-26, P15-27, P15-28. `ACC-P16`: P16-12, P16-23, P16-24, P16-27, P16-44.
- In the field (all [account]): (a) A reference by the exact method: direct sums in double precision, and on a
  part where the whole is too dear (2^18 of 2^22 bodies), over five realisations of each case (P16-12). (b) The
  whole distribution and not a mean: "a single large force error has hardly any effect on the energy conservation
  but may seriously affect the validity of the simulation ... it is certainly better to consider the whole
  distribution of acceleration errors and pay particular attention to large-error outliers, than merely monitor
  an average"; the energy error is "an average over many force errors", about eta eps/sqrt(N) (P16-23). (c) The
  level to aim at is read off accepted practice by measuring it: rms of a few 10^-7 and a maximum ten times that
  (P16-24). (d) Two errors, of estimation (the bodies are a sample) and of approximation: "it is sufficient to
  reduce [the approximation error] well below the level of the estimation error"; at theta = 0.9 it adds "less
  than one per cent"; yet "the distribution of approximation errors is not normal, and the rms error ... may well
  underestimate the danger of using large theta", so no more than 0.7 is advised (P16-44). (e) A quantity kept by
  construction stops measuring: with forces that obey the third law exactly, momentum "does not reflect the true
  accumulated force errors", while otherwise its drift "is somewhat indicative of the accumulated effect"
  (P16-27; the entry's other part, where a series is centred, has no counterpart). (f) Paired runs: "the same
  set" of random numbers for every model, so that "systematic changes which would otherwise be overwhelmed by the
  random nature of the initial perturbations" show, and the same object is compared one to one (P15-23). (g) One
  thing at three resolutions, with agreement "on the scales on which all three resolutions are expected to be
  accurate"; contaminated objects left out by a stated rule (P15-25). (h) Errors sorted into kinds, each
  estimated "by varying each of these separately"; only the difference between realisations "causes a
  significant change"; the largest and smallest over all runs are drawn, and "The true value is expected to lie
  between these curves" (P15-28). (i) A trend given with its chance of arising from nothing (77 % from 43
  unrelated points) and read as "not to claim that such correlations do not exist" (P15-26). (j) Two tests "not
  completely independent", where "passing of the first test does not automatically guarantee passing of the
  second" (P15-27).
- In the kit: group 3's proof test and the counts of Q8 and Q10; and the comparison of the kit's versions that
  his words of 10 December name.
- Law carried: (d) carries as a rule of size: the misses caused by what a worker was not given are brought well
  under the fault share of a worker given everything (e0 of Q8) and no further, since below that the tokens buy
  nothing; and the mean of the misses understates the danger when their distribution has a tail (S7-4). (b): a
  check on the whole job (the suite passes) is the field's energy: one large fault at one place hardly moves it.
  (a): the reference is a worker with the whole context, on a sample of places. (f): two forms of the kit are
  compared on the same jobs and the same places.
- Condition carried: (f) is broken in part: a model's draw cannot be held fixed (the record's group 1: "a model's
  output differs from run to run"); the job, the places and the checks can be. (d) needs e0 measured. (e) is met
  wherever a check is satisfied by construction (a test the writer saw and fitted); the record's group 3, point
  3, says the same from another field.
- Size carried: the field's: under 1 % of the total at theta 0.9; the 99.99th percentile about ten times the rms
  where there are no tails (P16-30). In the kit: none before Q8.
- Group: new: measuring the result. It touches group 3.
- Competes with, depends on: (e) competes with S7-10's mutual pairs, which keep a law by construction (list d,
  7).
- Opened: account only.

