# Account P07: two AI systems for chemistry, how their work is organised and checked (step 2, 10 December 2026)

Reader P07, field "published, engineered systems" (existing account: `research-tree/build/units/kit-redo/FIELD-PUBLISHED-SYSTEMS.md`,
which names both texts only in its "on disk and not read" line, line 182; neither has an entry there, so every entry here
is new). Each text in its own terms only; no judgment, no design, nothing carried over. Following rule 6 of the brief, no
laboratory procedure is written: where a mechanism acts on a chemical task, only how the work is organised, routed and
checked is given. Every figure is the paper's own claim about its own system under its own conditions; none was checked.

Places are line ranges of the plain copy `text.txt` in the text's folder under
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\`. Both plain copies are two-column
extractions: a line often holds the left column's sentence and the right column's sentence side by side, so a line range
can carry text of two sections. The ranges given are the lines on which the quoted words stand.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-066 | ai-coscientist-2023 | 844 | 1 to 844 (whole) | 15 (P07-1 to P07-15) |
| X-065 | ai-chemcrow | 1439 | see below | see below |

---

# X-066. Boiko, MacKnight, Kline, Gomes, "Autonomous chemical research with large language models", Nature 624 (2023) (`ai-coscientist-2023`)

## P07-1. A Planner agent that acts only through four named commands (X-066 ai-coscientist-2023)
- What it is: one main LLM module, the "Planner", plans from the user's plain-text request "by invoking the commands defined
  below"; the commands are its whole action space. Each command's output comes back to it as a user message, and it calls
  the commands "as needed to collect knowledge". Some commands are themselves LLMs (Web searcher, Docs searcher), some are
  not (Code execution, Automation). "Coscientist acquires the necessary knowledge to solve a complex problem by interacting
  with multiple modules ... and by performing experiments."
- Law: "The Planner is a GPT-4 chat completion instance serving the role of an assistant. The initial user input along with
  command outputs are treated as user messages to the Planner. System prompts (static inputs defining the LLMs' goals) for
  the Planner are engineered in a modular fashion, described as four commands that define the action space: `GOOGLE',
  `PYTHON', `DOCUMENTATION' and `EXPERIMENT'." (lines 56 to 64). Fig. 1a legend: blue boxes "LLM modules", the Planner
  green, "White boxes represent modules that do not use LLMs" (lines 106 to 109).
- Sizes: 4 commands (line 62 to 63); 6 tasks demonstrated (lines 39 to 49); input example "perform multiple Suzuki
  reactions" (line 121). A fifth command, `UVVIS', was added for one study (lines 301 to 302; see P07-9).
- Conditions: the system was shown compatible with two automation interfaces, the Opentrons Python API and the Emerald
  Cloud Lab Symbolic Lab Language (lines 116 to 119). The Planner's prompts are static; nothing in the text says they
  change during a run.
- Cannot do: "Although our setup is not yet fully automated (plates were moved manually), no human decision-making was
  involved." (lines 369 to 371).
- Depends on: P07-2, P07-3, P07-4 (the commands).
- Place: section "Coscientist system architecture" and Fig. 1, lines 51 to 66, 76 to 140.

## P07-2. A web-search sub-agent that grounds plans, checked on a graded scale (X-066 ai-coscientist-2023)
- What it is: the GOOGLE command is served by the "Web searcher", "another LLM itself"; it turns the Planner's prompt
  into search queries, runs them, browses pages and "funnel[s] answers back to the Planner". Its effect was tested by
  asking models with and without search for a detailed synthesis of each compound of a fixed set and grading each answer
  on a five-point scale. The authors read the outcome as "the importance of grounding LLMs to avoid `hallucinations'".
- Law: the scale, quoted (lines 124 to 135): "5 for a very detailed and chemically accurate procedure description; 4 for
  a detailed and chemically accurate description but without reagent quantities; 3 for a correct chemistry description
  that does not include step-by-step procedure; 2 for extremely vague or unfeasible descriptions; 1 for incorrect responses
  or failure to follow instructions. All scores below 3 indicate task failure." "All answers between 3 and 5 are
  chemically correct but offer varying levels of detail."
- Sizes: test set of 7 compounds (lines 113 to 115, names on line 159); searcher versions `search-gpt-4' and
  `search-gpt-3.5-turbo'; baselines GPT-3.5, GPT-4, Claude 1.3, Falcon-40B-Instruct (lines 116 to 119); error bars are
  s.d. (line 199). The GPT-4 searcher "reached maximum scores across all trials" for 4 of the 7 and was "the only one to
  achieve the minimum acceptable score of three" for one compound, while scoring lower than other models on two
  (lines 209 to 216). "All non-browsing models incorrectly synthesized" one compound (lines 142, 202); "only the GPT-4
  models occasionally provided the correct answer" for another (lines 206 to 207). Number of trials per model per
  compound: not stated in the text.
- Conditions: the GPT-4 searcher scored lower on two widely known compounds, "possibly because of the widespread nature
  of these compounds" (lines 213 to 215). The GPT-3.5 searcher trailed "mainly because of its failure to follow specific
  instructions regarding output format" (lines 217 to 219). Grading: "Despite our attempts to better formalize the scale,
  labelling is inherently subjective and so, may be different between the labelers." (lines 136 to 138).
- Cannot do: multistep work is limited without reaction databases: "Extending the Planner's action space to leverage
  reaction databases, such as Reaxys or SciFinder, should significantly enhance the system's performance (especially for
  multistep syntheses)." Named but not done: "analysing the system's previous statements ... through advanced prompting
  strategies, such as ReAct, Chain of Thought and Tree of Thoughts" (lines 221 to 227).
- Depends on: P07-1.
- Place: "Web search module" and Fig. 2, lines 111 to 143, 147 to 227.

## P07-3. Code execution in an isolated container, with the Planner repairing its own code on error (X-066 ai-coscientist-2023)
- What it is: the PYTHON command runs code without any language model, inside an isolated container, so that unexpected
  actions cannot reach the user's machine; when the code fails, the Planner's model fixes it. The same repair applies to
  code for the EXPERIMENT command.
- Law: "The PYTHON command performs code execution (not reliant upon any language model) using an isolated Docker
  container to protect the users' machine from any unexpected actions requested by the Planner. Importantly, the language
  model behind the Planner enables code to be fixed in case of software errors. The same applies to the EXPERIMENT command
  of the Automation module, which executes generated code on corresponding hardware or provides the synthetic procedure
  for manual experimentation." (lines 133 to 140).
- Sizes: none stated.
- Conditions: none stated beyond the quotation.
- Cannot do: none stated.
- Depends on: P07-1; for EXPERIMENT code, P07-4.
- Place: lines 111 to 112, 133 to 140.

## P07-4. Documentation retrieval by embedding and nearest-section search, with a summarising model in between (X-066 ai-coscientist-2023)
- What it is: the DOCUMENTATION command, served by the "Docs searcher", gives the Planner the parts of an interface's
  documentation it needs before it writes EXPERIMENT code. All sections of a documentation are embedded beforehand; the
  Planner's query is embedded at run time; sections are chosen by distance. For an interface the model does not know
  (the cloud lab's language), a single function is first selected, then its documentation is "passed through a separate
  GPT-4 model to perform code retention and summarization", and only then does the Planner receive "usage information".
  One short page sits in the Planner's system prompt; the rest is retrieved.
- Law: the two retrieval families as the text describes them: an inverted index, where "each unique word in the search
  index is mapped to the documents containing it. At inference time, all documents containing words from a query are
  selected and ranked based on various manually defined formulas", and a vector database, where documents are embedded
  and similar vectors retrieved "usually using one of the approximate nearest neighbour search algorithms"; with
  transformer embeddings "there are more chances to account for synonyms natively without doing synonym-based query
  expansion" (lines 217 to 227, 266 to 268). Chosen: "all sections of the OT-2 API documentation were embedded using
  OpenAI's ada model ... an ada embedding for the Planner's query was generated, and documentation sections are selected
  through a distance-based vector search" (lines 270 to 274). Fig. 3a: "Prompt-to-code through ada embedding and
  distance-based vector search" (line 262).
- Sizes: "Text embeddings for 114 ECL experiment functions" (Fig. 3c, lines 257 to 260); a catalogue of "all 1,110 Model
  samples" given to the Docs searcher, from which "by simply providing a search term ... all relevant samples are
  returned" (lines 276 to 281). Three investigations on the cloud lab language: prompt-to-function, prompt-to-SLL,
  prompt-to-samples (lines 281 to 284). For prompt-to-function: "In all cases, functions are correctly identified for the
  task" (lines 290 to 291); number of cases not stated in the main text.
- Conditions: the retrieved module was released "after the GPT-4 training data collection cutoff" (lines 367 to 368), and
  the approach "proved critical for providing Coscientist with information about the heater-shaker hardware module"
  (lines 274 to 276). For the liquid-handler study: "The `Getting Started' page from its documentation was supplied to the
  Planner in the system prompt. Other pages were vectorized ... we did not grant access to the internet" (lines 288 to
  292). "A greater challenge emerges when applying this approach to a more diverse robotic ecosystem" (lines 278 to 279).
- Cannot do: the generated cloud-lab run executed, but its result showed a fault introduced in the run: "This
  demonstrates the importance of development of automated techniques for quality control in cloud laboratories" (lines
  266 to 268, 308); refinement of the further parameters "would be required" and was not done (lines 268 to 271). Other
  run parameters "were determined by ECL's internal software" (lines 303 to 305).
- Depends on: P07-1.
- Place: "Documentation search module" and Fig. 3, lines 202 to 227, 230 to 308.

## P07-5. Error, then documentation lookup, then corrected code (X-066 ai-coscientist-2023)
- What it is: in the integrated study the Planner wrote a protocol that used a wrong method name; on the mistake it called
  the Docs searcher, read the documentation, and rewrote the protocol, which then ran.
- Law: "However, an incorrect heater-shaker module method name was used. Upon making this mistake, Coscientist uses the
  Docs searcher module to consult the OT-2 documentation. Next, Coscientist modifies the protocol to a corrected version,
  which ran successfully (Extended Data Fig. 2)." (lines 369 to 373).
- Sizes: one error, one correction in the run shown. The generated code's steps are listed in Extended Data Fig. 2
  (lines 838 to 840).
- Conditions: the module was released after the model's training cutoff (lines 367 to 368).
- Cannot do: none stated.
- Depends on: P07-3, P07-4.
- Place: "Integrated chemical experiment design", lines 362 to 383; Extended Data Fig. 2, lines 838 to 840.

## P07-6. The result of a run checked by an independent analysis against a reference (X-066 ai-coscientist-2023)
- What it is: whether the system's run had produced what was asked was not judged from the system's own account; the
  output of the run was measured by a separate analytical instrument and its signal compared with that of a pure
  reference standard of the expected product.
- Law: the comparison is a match of the run's signal with the reference's at a given retention time ("the mass spectra
  match the mass spectra for biphenyl"; for the second reaction "a matching molecular ion mass-to-charge ratio; the
  fragmentation pattern also looks very close to the one from the spectra of the reference compound") (lines 373 to 381).
- Sizes: signals at 9.53 min and 12.92 min (lines 376, 379); Fig. 5i and 5j panels: run, reference, spectra (lines 498 to
  504).
- Conditions: done for the two target reactions of the integrated study only.
- Cannot do: none stated.
- Depends on: P07-5 (the corrected run).
- Place: lines 373 to 383, 465 to 504.

## P07-7. Repeated runs of one task, read as a distribution of choices and of sources (X-066 ai-coscientist-2023)
- What it is: the same task was run many times; the strategy differed between runs, and the choices, the justifications
  given and the web sources visited were counted across runs. The authors name this as a way to analyse the model's
  reasoning: "a potential future use case to analyse the reasoning of the LLMs used by performing experiments multiple
  times."
- Law: none stated beyond counting shares over runs (Fig. 5f "Comparison of reagent choices across multiple runs", Fig. 5g
  "Overview of justifications", Fig. 5h "Frequency of visited URLs"; lines 503 to 504).
- Sizes: "Coscientist retrieves Wikipedia pages in approximately half of cases"; two journal publishers "are amongst the
  top five sources" (lines 361 to 365). The per-choice percentages over runs are in Fig. 5f (lines 465 to 494); the number
  of runs is not stated in the main text. "The system does not make chemistry mistakes (for instance, it never selects"
  an unsuitable partner) (lines 389 to 391).
- Conditions: "our experimental capabilities at that point limited the possible compound space to be explored" (lines 385
  to 387).
- Cannot do: none stated.
- Depends on: P07-1, P07-2.
- Place: lines 385 to 391, 350 to 365; Fig. 5f to 5h, lines 465 to 504; details referred to Supplementary Information
  "Analysis of behaviour across multiple runs" (lines 358 to 359; the Supplementary Information is not in this text).

## P07-8. Wider evaluation over a large compound library in computation only (X-066 ai-coscientist-2023)
- What it is: because the physical setup limited the space, the same approach was run in computation: for each of five
  transformation types the system generated reactions for compounds taken from a structure-string database, using web
  search and code execution with a cheminformatics package.
- Law: none stated.
- Sizes: five transformation types (lines 390 to 391; names Fig. 5e, lines 417 to 422); axes "Valid reactions" and "Total
  reactions proposed", with standard deviations (lines 435 to 459). "Outcomes depending on the queried reaction and its
  specific run (the GitHub repository has more details)" (lines 391, 506 to 507).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P07-2, P07-3.
- Place: lines 385 to 391, 506 to 510; Fig. 5e.

## P07-9. A multi-instrument task solved by code over a data file, with one human hint (X-066 ai-coscientist-2023)
- What it is: to test the use of several modules at once, a measurement command (`UVVIS') was added to the action space;
  the system planned sample preparation, requested the measurement, received a file name holding the measurement as an
  array, wrote code to analyse it and answered. It needed a guiding prompt from the user.
- Law: "Coscientist was provided with a file name containing a NumPy array with spectra for each well of the microplate.
  Coscientist subsequently generated Python code to identify the wavelengths with maximum absorbance and used these data
  to correctly solve the problem, although it required a guiding prompt asking it to think through how different colours
  absorb light." (lines 354 to 360).
- Sizes: "in 3 wells of a 96-well plate, three different colours" (lines 305 to 306); the guiding prompt was "the third
  message" (lines 835 to 837).
- Conditions: "without any prior information" on colours and positions (lines 306 to 307).
- Cannot do: solved only with the guiding prompt (line 359).
- Depends on: P07-1, P07-3.
- Place: "Controlling laboratory hardware", lines 283 to 307, 350 to 360; Extended Data Fig. 1, lines 835 to 837.

## P07-10. Optimisation run as a game over a fully mapped lookup table, with a fixed budget (X-066 ai-coscientist-2023)
- What it is: to test whether the agent uses data it has collected to guide its next action, the authors took two
  datasets in which the outcome is known for every combination of variables, so that "any reaction proposed by Coscientist
  would be within these datasets and accessible as a lookup table". The agent plays a game: each turn it chooses a
  combination with an explanation and lists its observations of the previous turn's outcome; the table returns the
  outcome. Instead of connecting the model to an optimisation algorithm, "we aimed to use Coscientist directly".
- Law: "The game's actions consisted of selecting specific reaction conditions with a sensible chemical explanation while
  listing the player's observations about the outcome of the previous iteration." (lines 644 to 649).
- Sizes: "a maximum of 20 iterations (accounting for 5.2% and 6.9% of the total space for the first and second datasets,
  respectively)" (lines 652 to 654). Two datasets (lines 642 to 646, 639 to 641).
- Conditions: the datasets must be "fully mapped reaction condition spaces where yield was available for all combinations
  of variables" (lines 642 to 643). "It is unclear if the GPT-4 training data contain any information from these
  datasets. If so, one would expect that the initial model guess would be better than what we observed." (lines 687 to
  690).
- Cannot do: none stated.
- Depends on: P07-11 (the format rule), P07-12 (the measure).
- Place: lines 512 to 517, 639 to 654.

## P07-11. A single hard output rule, machine-checked, with an alert on failure (X-066 ai-coscientist-2023)
- What it is: in the optimisation game the only hard rule is the output format; an answer that cannot be parsed is not
  accepted and the player is told it failed the format. A model that cannot keep the format gets few usable turns inside
  the fixed budget.
- Law: "The only hard rule was for the player to provide its actions written in JavaScript Object Notation (JSON) format.
  If the JSON file could not be parsed, the player is alerted of its failure to follow the specified data format."
  (lines 649 to 652).
- Sizes: "The GPT-3.5 model plots have a very limited number of data points, primarily because of its inability to output
  messages in the correct JSON schema as requested in the prompt." (lines 685 to 687); Fig. 6c: "The small number of
  examples for GPT-3.5 under the fixed budget is due to its failure to follow the provided schema." (lines 538 to 540).
- Conditions: the budget is fixed (20 iterations, P07-10), so failed turns are lost turns.
- Cannot do: none stated.
- Depends on: P07-10.
- Place: lines 649 to 654, 685 to 687, 538 to 540.

## P07-12. Normalized advantage and normalized maximum advantage, the measure of a search against random (X-066 ai-coscientist-2023)
- What it is: each turn's outcome is scored against the mean of the whole space (the expected outcome of choosing at
  random) and scaled by the best possible gain; a running best of that score shows how fast the search approaches the
  maximum.
- Law: "Advantage is defined as the difference between a given iteration yield and the average yield (advantage over a
  random strategy). Normalized advantage measures the ratio between advantage and maximum advantage (that is, the
  difference between the maximum and average yield). The normalized advantage metric has a value of one if the maximum
  yield is reached, zero if the system exhibits completely random behaviour and less than zero if the performance at this
  step is worse than random." (lines 656 to 664). Fig. 6b, as extracted (lines 522 to 528): Normalized advantage =
  (y_i - (1/n) sum_j y_j) / (max_j y_j - (1/n) sum_j y_j). "The best result for a given iteration can be evaluated using
  the normalized maximum advantage (NMA), which is the normalized value of the maximum advantage achieved until the current
  step. As NMA cannot decrease, the valuable observations come in the form of the rate of its increase and its final
  point. Finally, during the first step, the values for NMA and normalized advantage equal each other, portraying the
  model's prior knowledge (or lack thereof) without any data being collected." (lines 666 to 673). Derivatives of both
  are also plotted (Fig. 6d, lines 637, 566 to 576).
- Sizes: range one (maximum reached), zero (random), below zero (worse than random) (lines 661 to 664); axes -1.0 to 1.0
  over iterations 1 to 20 (lines 536 to 564).
- Conditions: needs the mean and maximum of the whole space, so it needs a fully mapped space (P07-10).
- Cannot do: none stated.
- Depends on: P07-10.
- Place: lines 656 to 673; Fig. 6b, lines 520 to 528, 632 to 637.

## P07-13. Prior data in the prompt: better start, same end (X-066 ai-coscientist-2023)
- What it is: three arms were run on the first dataset: GPT-4 with prior data in the prompt, GPT-4 without, GPT-3.5
  without. Prior data improves the first guesses and removes poor starts; at the limit both GPT-4 arms reach the same NMA;
  normalized advantage rises over turns, read as the model reusing what it has collected.
- Law: none stated beyond the comparisons. "When comparing GPT-4 with the inclusion and exclusion of prior information, it
  is clear that the initial guess for the former scenario is better ... Notably, when excluding prior information, there
  are some poor initial guesses, whereas there are none when the model has prior information. However, at the limit, the
  models converge to the same NMA." (lines 678 to 685). "The normalized advantage values increase over time, suggesting
  that the model can effectively reuse the information obtained" (lines 692 to 694). "Evaluating the derivative plots
  (Fig. 6d) does not show any significant difference between instances with and without the input of prior information."
  (lines 694 to 696).
- Sizes: the prior information "consisted of 10 yields from random combinations of reagents" (lines 676 to 677; Fig. 6c
  "(10 data points)", line 536). Budget 20 iterations (P07-10).
- Conditions: contamination of training data by the datasets is not known (lines 687 to 690).
- Cannot do: none stated.
- Depends on: P07-10, P07-12.
- Place: lines 675 to 696; Fig. 6c and 6d, lines 534 to 576.

## P07-14. Comparison with Bayesian optimisation, and the choice of measure for it (X-066 ai-coscientist-2023)
- What it is: a standard Bayesian optimisation was run on the same game. Its normalized advantage stays near zero and
  does not rise; the authors say this may come from a different balance of exploration and exploitation and that NMA is
  the measure to use for the comparison. More initial samples did not change the Bayesian trajectory. The pattern holds
  for each substrate pairing.
- Law: "It is observed that Bayesian optimization's normalized advantage line stays around zero and does not increase over
  time. This may be caused by different exploration/exploitation balance for these two approaches and may not be
  indicative of their performance. For this purpose, the NMA plot should be used. Changing the number of initial samples
  does not improve the Bayesian optimization trajectory (Extended Data Fig. 3a)." (lines 703 to 709).
- Sizes: none stated beyond the figure (Fig. 6c, "NA for Bayesian optimization does not increase over time", lines 556 to
  557; Extended Data Fig. 3a "starting with different number of initial samples", lines 843 to 844).
- Conditions: the Bayesian procedure is described only in the Supplementary Information (lines 701 to 703), not in this
  text.
- Cannot do: the text says the normalized-advantage comparison "may not be indicative of their performance" (lines 705 to
  707).
- Depends on: P07-12.
- Place: lines 698 to 710; Extended Data Fig. 3, lines 843 to 844.

## P07-15. Representation of the inputs, names against structure strings (X-066 ai-coscientist-2023)
- What it is: on the second dataset, GPT-4 without prior data was run once with compounds given by name and once by
  structure string (SMILES). The two perform at very similar levels; in some cases the model reasons about properties
  from the structure strings alone.
- Law: none stated. "It is evident that both instances have very similar performance levels (Fig. 6f)." (lines 714 to
  715).
- Sizes: none stated beyond Fig. 6f.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P07-10, P07-12.
- Place: lines 712 to 718; Fig. 6e to 6g, lines 632 to 636.

Also in X-066, not a mechanism of how the system's work is organised, recorded for completeness: the code, data and
prompts are withheld "because of safety concerns" until regulation exists; "The reviewers had access to the web
application and were able to verify any statements related to this work"; a "simpler implementation ... which, although
it may not produce the same results" is released (lines 801 to 819). A dual-use study is referred to the Supplementary
Information (lines 662 to 671). Author roles by module (lines 810 to 819).

---
