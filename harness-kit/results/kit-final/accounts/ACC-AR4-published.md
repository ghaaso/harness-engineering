# ACC-AR4: three published AI research systems, read in their source archives (step 2, reader AR4)

Reader AR4, 10 December 2026. Field: published, engineered systems (existing account `kit-redo/FIELD-PUBLISHED-SYSTEMS.md`).
Archives under `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\repos\`, read
member by member with `unzip -p`, never unpacked. A place is `<member>` plus the member's own line numbers (as `cat -n`
prints them). Only the software architecture was read: how agents share and divide work, how meetings or rounds run,
how tools are called, how results are checked, retried and joined, and what is kept between steps. No laboratory
procedure and nothing of the science is written (brief rule 6). The field account holds no entry for virtual-lab or
chemcrow; it holds A3 for the robin paper (`ai-robin`), whose code it did not read.

| id | key | members in archive | members read (lines) | entries |
|---|---|---|---|---|
| X-098 | virtual-lab | 2154 | README.md (54), src/virtual_lab/agent.py (64), constants.py (77), prompts.py (331), run_meeting.py (270), utils.py (340), __init__.py (12); nanobody_design/run_nanobody_design.ipynb read in part and then stopped by the platform's safety check (see the note below) | 11 |

**Note on X-098.** While the notebook `virtual-lab-main/nanobody_design/run_nanobody_design.ipynb` was being read, the
platform's safety check stopped the reader's response. Under brief rule 6 that part was stopped and not retried or
reworded. Nothing below is taken from that notebook or from anything else in the `nanobody_design/` folder: the other
notebooks, the scripts, the slurm files, `workflow.md`, or the 1,600-odd saved discussion files. Every X-098 entry
comes from the package's core library, `src/virtual_lab/`, which was read whole before the stop. How the library's
meetings are composed into a run (how many meetings, in parallel or not, in which order) is therefore not written here.

## X-098 virtual-lab (zou-group/virtual-lab, main): the meeting engine in `src/virtual_lab/`

The package exports two things, `Agent` and `run_meeting` (`src/virtual_lab/__init__.py` 1-12). The README calls the
system "an AI-human collaboration": a human researcher works with LLM agents through "team meetings, where all the
LLM agents discuss a scientific agenda posed by the human researcher, and individual meetings, where the human
researcher interacts with a single LLM agent" (`README.md` 10).

## AR4-1. An agent is a four-field persona sent as the system message (X-098 virtual-lab)
- What it is: an `Agent` holds `title`, `expertise`, `goal`, `role` and `model`. Its prompt is one sentence built from
  the four fields and goes to the model as the `system` message. There is no other agent state: no memory, no tools of
  its own, no history.
- Law: `f"You are a {self.title}. Your expertise is in {self.expertise}. Your goal is to {self.goal}. Your role is to {self.role}."` (`agent.py` 26-31); `{"role": "system", "content": self.prompt}` (`agent.py` 36-39). The hash is on the title alone (`agent.py` 41-43); equality needs all five fields to match (`agent.py` 45-56).
- Sizes: two agents are built into the library: `PRINCIPAL_INVESTIGATOR` and `SCIENTIFIC_CRITIC` (`prompts.py` 9-23), both on `DEFAULT_MODEL = "gpt-5.2"` (`constants.py` 3).
- Conditions: the model is set per agent (`agent.py` 9, 21) and each call uses `agent.model` (`run_meeting.py` 190-191).
- Cannot do: none stated.
- Depends on: none.
- Place: `src/virtual_lab/agent.py` 1-64; `prompts.py` 9-23; `constants.py` 3.

## AR4-2. Team meeting: a lead and members in fixed order over a set number of rounds, one shared transcript (X-098 virtual-lab)
- What it is: `run_meeting(meeting_type="team", ...)` checks its inputs. It needs a lead and at least one member, the
  lead may not be a member, and members must be unique; anything else raises `ValueError` (`run_meeting.py` 70-86).
  The team is `[team_lead] + list(team_members)` (97). A start message gives the agenda, the questions, the rules, any
  earlier summaries and contexts, and the procedure (`prompts.py` 160-195). The loop then runs `num_rounds + 1` times.
  In each pass every agent speaks in list order (`run_meeting.py` 135-139). In the first pass the lead gives "initial
  thoughts ... as well as any questions" (`prompts.py` 198-204). Each member is asked for its "thoughts on the
  discussion (round r of R)" and may answer "pass" (`prompts.py` 207-221). In later passes the lead "synthesize[s] the
  points raised by each team member, make[s] decisions ... and ask[s] follow-up questions" (`prompts.py` 25, 224-234).
  In the last pass only the lead speaks and writes the summary (`run_meeting.py` 241-243; `prompts.py` 237-258).
- Law: one list `messages` is shared by all agents. Before each call the speaking agent's own system message is put
  in front of the whole list: `agent_messages = [agent.message] + messages` (`run_meeting.py` 187). Each turn's
  prompt is added as a `user` message and the reply as an `assistant` message (183, 238). Every agent therefore sees
  every earlier turn in full. The start prompt states the procedure: "each team member will provide their thoughts
  on the discussion one-by-one in the order above. After all team members have given their input, {lead} will
  {SYNTHESIS_PROMPT}. This will continue for {num_rounds} rounds" (`prompts.py` 191-194). Members are told they "can
  and should (politely) disagree" (`prompts.py` 220).
- Sizes: `num_rounds` defaults to 0 in `run_meeting` (`run_meeting.py` 46) and to 1 in `team_meeting_start_prompt`
  (`prompts.py` 168). Calls per meeting without tools: (1 + members) x num_rounds + 1. The calls within a meeting run
  one after another (`for agent in tqdm(team)`, `run_meeting.py` 139); the function holds no concurrency.
- Conditions: the API call has no retry, timeout or error handling: `client.chat.completions.create(...)` is called
  directly (`run_meeting.py` 190-195, 227-231), so a failed call raises out of the meeting, and the save at 260-264 is
  reached only at the end. The cost is printed for the lead's model only: "TODO: handle different models for
  different agents" (252-257).
- Cannot do: the code has no check that a member answered the agenda, and no vote. The lead's final summary is the
  meeting's output.
- Depends on: AR4-1, AR4-4, AR4-9, AR4-10.
- Place: `src/virtual_lab/run_meeting.py` 34-270; `prompts.py` 159-258.

## AR4-3. Individual meeting: one agent and a built-in critic alternate (X-098 virtual-lab)
- What it is: `meeting_type="individual"` needs exactly one `team_member` and no lead or members (`run_meeting.py`
  80-84). The team is `[team_member, SCIENTIFIC_CRITIC]` (101). In the first pass the agent answers the agenda
  (`prompts.py` 262-288). The critic then critiques. In each later pass the agent revises "to address {critic}'s most
  recent feedback" (`prompts.py` 309-321) and the critic critiques again. In the last pass only the agent speaks
  (`run_meeting.py` 241-243), so the meeting ends on the agent's answer.
- Law: the critic's instruction: "please critique {agent}'s most recent answer ... suggest improvements that directly
  address the agenda and any agenda questions. Prioritize simple solutions over unnecessarily complex ones, but demand
  more detail where detail is lacking. Additionally, validate whether the answer strictly adheres to the agenda and any
  agenda questions and provide corrective feedback if it does not. Only provide feedback; do not implement the answer
  yourself." (`prompts.py` 300-306). The critic's persona: "ensure that proposed research projects and implementations
  are rigorous, detailed, feasible, and scientifically sound" and "demand that scientific answers ... [be] maximally
  complete and detailed but simple and not overly complex" (`prompts.py` 17-23).
- Sizes: with `num_rounds = R` there are 2R + 1 calls: R critiques and R + 1 answers (from the loop, `run_meeting.py`
  135-243). With the default R = 0 there is one answer and no critique.
- Conditions: the critic and the agent share one transcript, as in AR4-2 (`run_meeting.py` 187). The critic gives
  feedback only; it does not decide when the meeting stops. The round count fixes the number of revisions.
- Cannot do: the code has no acceptance test. The loop ends by count, not when the critic is satisfied.
- Depends on: AR4-1, AR4-2.
- Place: `src/virtual_lab/run_meeting.py` 80-84, 99-102, 164-180, 241-243; `prompts.py` 17-23, 261-321.

## AR4-4. The summary is the only hand-off between meetings, kept as a file (X-098 virtual-lab)
- What it is: a meeting's output is its last message (`get_summary`, `utils.py` 299-305). In a team meeting the
  lead's final prompt fixes the summary's form: "### Agenda" (restated), "### Team Member Input" ("Summarize all of the
  important points raised by each team member. This is to ensure that key details are preserved for future
  meetings."), "### Recommendation" (one choice, which "can conflict with the input of some team members as long as it
  is well justified"), "### Answers" (per question "Answer:" and "Justification:"), and "### Next Steps" (`prompts.py`
  54-84). A later meeting gets earlier results through the parameters `summaries` and `contexts`. Each is wrapped
  `[begin summary i] ... [end summary i]` and placed before the agenda in the start prompt (`prompts.py` 138-156,
  186-187, 282-283). `load_summaries` reads the last entry of each saved discussion JSON file (`utils.py` 308-320).
- Law: "summarize the meeting in detail for future discussions, provide a specific recommendation regarding the agenda,
  and answer the agenda questions (if any) based on the discussion while strictly adhering to the agenda rules (if
  any)" (`prompts.py` 27). The final prompt repeats the agenda, the questions and the rules "As a reminder" (251-258).
- Sizes: none stated (no length limit on a summary or on the number of summaries passed in).
- Conditions: nothing else carries over. A new `run_meeting` starts with an empty `messages` list (`run_meeting.py`
  116), so the full transcript of an earlier meeting reaches a later one only through its summary or as a context.
- Cannot do: none stated.
- Depends on: AR4-2, AR4-3, AR4-11.
- Place: `src/virtual_lab/prompts.py` 27, 54-84, 138-156, 160-195, 237-288; `utils.py` 299-320; `run_meeting.py` 113-116.

## AR4-5. Merge prompt: one answer from the summaries of several separate meetings on the same agenda (X-098 virtual-lab)
- What it is: the library defines a prompt that takes the summaries of several meetings on the same agenda and asks
  for one answer that keeps the best parts of each, with each part attributed to its source.
- Law: `MERGE_PROMPT = "Please read the summaries of multiple separate meetings about the same agenda. Based on the summaries, provide a single answer that merges the best components of each individual answer. Please use the same format as the individual answers. Additionally, please explain what components of your answer came from each individual answer and why you chose to include them in your answer."` (`prompts.py` 29). `create_merge_prompt` adds the original agenda, questions and rules: "which must be addressed here as well", "must be answered here as well", "must be followed here as well" (`prompts.py` 34-51). The summaries go in through the `summaries` parameter of AR4-4.
- Sizes: none stated in the library.
- Conditions: the merge is itself an ordinary meeting call. The library does not say how the separate meetings are
  run or how many there are. That lives in the notebook, which was not read (see the note on X-098).
- Cannot do: none stated.
- Depends on: AR4-4.
- Place: `src/virtual_lab/prompts.py` 29, 34-51.

## AR4-6. Agenda, questions and rules as three separate inputs; fixed coding rules; a rewrite prompt (X-098 virtual-lab)
- What it is: each meeting takes an `agenda` (text), `agenda_questions` ("must be answered") and `agenda_rules` ("must
  be followed"). Each is formatted as its own numbered block (`prompts.py` 96-135) and placed in the start prompt and
  again in the final prompt. The library ships one set of rules for meetings that write code, and one prompt for a
  revision that must leave everything else unchanged.
- Law: `REWRITE_PROMPT = "This script needs to be improved. Please rewrite the script to make the following improvements without changing anything else."` (`prompts.py` 31). `CODING_RULES`: code "must be self-contained (with appropriate imports) and complete"; "may not include any undefined or unimplemented variables or functions"; "may not include any pseudocode; it must be fully functioning code"; "may not include any hard-coded examples"; "If your code needs user-provided values, write code to parse those values from the command line"; "must be high quality, well-engineered, efficient, and well-documented" (`prompts.py` 324-331).
- Sizes: 6 coding rules (`prompts.py` 324-331).
- Conditions: the rules are checked only by the critic's prompt ("validate whether the answer strictly adheres", AR4-3)
  and by the model. The library does not run the code.
- Cannot do: the library does not run, test or lint the code the agents write.
- Depends on: AR4-3, AR4-4.
- Place: `src/virtual_lab/prompts.py` 31, 87-135, 324-331.

## AR4-7. Two sampling temperatures (X-098 virtual-lab)
- What it is: two named temperatures are defined. A meeting uses the "consistent" one unless the caller passes
  another.
- Law: `CONSISTENT_TEMPERATURE = 0.2`, `CREATIVE_TEMPERATURE = 0.8` (`constants.py` 49-50); `temperature: float = CONSISTENT_TEMPERATURE` (`run_meeting.py` 47), passed to every call in the meeting (193, 230).
- Sizes: 0.2 and 0.8.
- Conditions: one temperature per meeting, the same for every agent in it.
- Cannot do: none stated.
- Depends on: AR4-2.
- Place: `src/virtual_lab/constants.py` 49-50; `run_meeting.py` 47, 190-231.

## AR4-8. Tool call: one optional search tool and one tool round per turn (X-098 virtual-lab)
- What it is: a meeting may switch on one tool, a literature search (`pubmed_search=True`, `run_meeting.py` 48,
  105-107). If a reply asks for tools, every requested call is run in order (`utils.py` 127-158). The assistant
  message with its tool calls and the tool results are appended to the shared transcript, and the model is called once
  more, this time without tools, so a turn holds at most one round of tool use (`run_meeting.py` 200-232). The tool
  output is also written to the saved discussion as an agent `"Tool"` (220-222).
- Law: a name the code does not know raises: `raise ValueError(f"Unknown tool: ...")` (`utils.py` 155-156). The search
  asks the index for `retmax={2 * num_articles}` hits (82), fetches them in order, skips one that returns no title,
  and stops at `num_articles` (92-107). A full text keeps only sections "ABSTRACT", "INTRO", "RESULTS", "DISCUSS",
  "CONCL", "METHODS". "This only returns main text, ignoring tables, figures, and references" (25, 52-60). With no hit
  it returns the sentence "No articles found ..." (115-116). Results are wrapped `[begin paper i] ... [end paper i]`
  (118-122).
- Sizes: `num_articles` defaults to 3 in the function (`utils.py` 68). In the tool schema it is required and set by
  the model (`constants.py` 52-77). The over-fetch factor is 2.
- Conditions: HTTP errors raise (`raise_for_status`, `utils.py` 35, 84). There is no retry. A reply that cannot be
  parsed as JSON returns `(None, None)` and that article is skipped (38-41, 102-103).
- Cannot do: tables, figures and references are not returned (`utils.py` 25).
- Depends on: AR4-2.
- Place: `src/virtual_lab/run_meeting.py` 104-110, 200-232; `utils.py` 22-158; `constants.py` 52-77.

## AR4-9. Token and cost accounting per meeting, computed from the saved transcript (X-098 virtual-lab)
- What it is: after a meeting the library counts tokens again from the transcript. For each agent turn, input is the
  tokens of every earlier turn and output is the tokens of that turn. It also keeps the longest single call (input
  plus output) and the tool tokens. It then prints the counts, the cost and the minutes:seconds taken.
- Law: `new_input_token_count = sum(count_tokens(turn["message"]) for turn in discussion)` over `discussion[:index]`; `token_counts["max"] = max(token_counts["max"], new_input_token_count + new_output_token_count)` (`utils.py` 185-191, 208-214). Tool tokens are summed from the tool outputs (`run_meeting.py` 206) and added to input for cost (`utils.py` 272-276). Cost = input x input price + output x output price; the price is found by exact name, then by longest prefix; an unknown model prints a warning (`utils.py` 219-256, 277-279). Fine-tuning cost = tokens x training price x epochs (`utils.py` 285-296).
- Sizes: encoding `cl100k_base` (`utils.py` 161). Prices per token, "as of December 30, 2025", for example gpt-5.2
  input 1.75/10^6 and output 14/10^6, gpt-5.2-pro 21/10^6 and 168/10^6, gpt-5-nano 0.05/10^6 and 0.4/10^6
  (`constants.py` 5-30). `DEFAULT_FINETUNING_EPOCHS = 4` (`constants.py` 47).
- Conditions: the count is an estimate from the transcript with one encoding. It is not read from the API response.
  Because each agent gets the whole earlier transcript (AR4-2), a turn's input is the sum of all earlier turns, so the
  input over a meeting grows with the square of its turns. The count leaves out the agents' system messages (they are
  not in `discussion`). It prices the whole meeting at the lead's model (`run_meeting.py` 252-257).
- Cannot do: "TODO: handle different models for different agents" (`run_meeting.py` 252).
- Depends on: AR4-2, AR4-8.
- Place: `src/virtual_lab/utils.py` 161-296; `run_meeting.py` 88-89, 245-257; `constants.py` 5-47.

## AR4-10. Every meeting saved as JSON and Markdown under a name chosen by the caller (X-098 virtual-lab)
- What it is: at the end of a meeting the transcript (a list of `{"agent", "message"}`; the prompts appear as agent
  `"User"`, the tool outputs as `"Tool"`) is written to `save_dir/save_name.json` and `save_dir/save_name.md`. The
  folder is created if it is missing. The JSON file is what `load_summaries` reads back (AR4-4). If asked, the
  function also returns the summary (`return_summary`).
- Law: `json.dump(discussion, f, indent=4)`; the Markdown is `## {agent}\n\n{message}\n\n` per turn (`utils.py` 323-340).
- Sizes: `save_name` defaults to "discussion" (`run_meeting.py` 38).
- Conditions: the save happens once, after the last turn (`run_meeting.py` 259-264). A meeting that fails part-way
  saves nothing.
- Cannot do: none stated.
- Depends on: AR4-2, AR4-4.
- Place: `src/virtual_lab/utils.py` 323-340; `run_meeting.py` 37-38, 259-270.

## AR4-11. Input checks on the meeting's shape (X-098 virtual-lab)
- What it is: before any call, `run_meeting` refuses inputs that do not fit the meeting type: a team meeting without a
  lead or members, with an individual member set, with the lead among the members, or with duplicate members; an
  individual meeting without its member or with a lead or members set; an unknown type.
- Law: each case raises `ValueError` with its message (`run_meeting.py` 70-86). Duplicates are found with `set(team_members)`, which uses the title hash and full equality (`agent.py` 41-56).
- Sizes: none stated.
- Conditions: these are the only checks the meeting engine makes. Outputs are not checked (AR4-2, AR4-3).
- Cannot do: none stated.
- Depends on: AR4-1.
- Place: `src/virtual_lab/run_meeting.py` 70-86.
