# A model inside the session tool: yes or no (2026-12-07)

Session tool-assist (Opus 5.5, kind analyse). Written for the owner; nothing built, nothing changed in the tool.

## The answer

**Build part of it, and not first.** Of the 19 jobs below, a model truly changes two, and only a little; plain code
on the records the tool already reads does the other seventeen as well or better, or nothing helps. The trial's
shortfalls are not missing intelligence. They are data the tool already holds and does not show (each waiting
question, tokens per session, plan steps, helper labels), a one-folder scope, codes in place of names, and no way into
the session. Model help built on top of those faults would summarise a screen that is already wrong.

The two forms kept, both after the plain-code work and both small:

1. **"Done, left, or stuck" for a quiet session that left no record of its state** (Haiku, extract). It reads the
   session's last message and returns one of a fixed set of states with the sentence it rests on. It is needed for
   about one main session in nine (measured: 45 of 425 left neither a plan nor a wrap-up record), about 5 a day.
2. **A hand-over note written from evidence the person picked** (Sonnet, read). Plain code assembles the evidence;
   the model turns it into a short note in which every sentence carries a quote that plain code checks.

Everything else, including the usual picture of "an assistant" (a chat box in the tool, a summary of every session,
a model judging whether finished work is right), is a **no**, with the reasons in section 4.

Cost if both were built: about 0.3 to 0.8 M tokens a working day, mostly cached re-reads, against tens of millions a
day that his sessions spend (one coordinator alone showed 76.8 M on the live screen today). Tokens are not the
reason to say no to more; truth and duplication of Claude Code are.

## 1. What this rests on

Read in full by me: the trial report of today and the job table in it; the outside study (lines 1 to 443); his words
of 1, 3 and 7 December in the three files named in the brief; `harness-kit/RESULTS.md`; the tier routes; library
records hc1-0104, hc1-0110, r57-0175, r58-0102, t7-0100, t7-0102, lb6-0104, lb7-0125, r58-1000, r58-1001.

Looked at (after loading `ux-audit` and `design-review`, no walk): the live screen at 19:13 on his real sessions, and
the data it is drawn from (`/data.json`). Pressed nothing.

Measured here today, by two scripts over every transcript on this PC (all projects), 30 Nov to 6 Dec (UTC):

| day | main sessions active | started | helpers active | his typed turns | turns sent by sessions or the app | questions to him (AskUserQuestion) | hook refusals seen | turn ends |
|---|---|---|---|---|---|---|---|---|
| Mon 30 Nov | 36 | 34 | 127 | 81 | 271 | 8 | 119 | 617 |
| Tue 1 Dec | 70 | 62 | 135 | 60 | 375 | 29 | 246 | 788 |
| Wed 2 Dec | 53 | 40 | 232 | 102 | 371 | 23 | 125 | 773 |
| Thu 3 Dec | 9 | 5 | 20 | 30 | 38 | 1 | 0 | 88 |
| Fri 4 Dec | 44 | 40 | 517 | 41 | 119 | 2 | 62 | 266 |
| Sat 5 Dec | 88 | 82 | 721 | 68 | 229 | 2 | 75 | 448 |
| median of the six working days | about 48 | | | about 64 | | about 5 | about 97 | about 530 |

- The text a session's last message holds at a turn end: median 330 to 1,500 characters a day, 90th percentile 1,950
  to 3,500 (about 100 to 900 tokens).
- The text of a whole session without tool output: median 12,490 characters, 90th percentile 60,435 (265 sessions).
- Of 425 main session files written since 29 Nov: 370 called the app's plan tool, 348 its wrap-up (which carries a
  two-or-three-sentence recap and, when something waits on him, the question), 380 at least one of the two, **45 neither**.
- The live data at 19:13 already holds, per session: tokens over time and in total, each helper's kind, model, times
  and tokens, the plan steps with their states, the step titles, and each wait with the session's report and its
  question. The screen shows none of the tokens, waits' questions or plan states. (Seen in passing, not pursued: one
  session's status read "waits for you" while the header said "0 sessions wait for you".)

Costs of a model call, from records measured here: a fresh helper's fixed load is 56 to 60 K tokens before any work
(hc1-0104: a Haiku helper with no tool used 56,120); a cached re-read weighs about 1 % of a fresh Opus token on the
weekly meter, a fresh Haiku token 0.15 to 0.8, Sonnet 0.15 to 0.5 (r57-0175); lean Sonnet readers took 4 to 6 minutes
for 14 to 19 messages, about 15 to 25 seconds a message with tool time (r58-0102). No record measures a single bare
model call's wait; the waits below are reasoned from r58-0102 and say so.

Public material (search results only; I read the summaries the search returned, not the pages, so these are leads,
not readings): incident tools that write summaries (Rootly, Grafana, IBM Instana, Cisco XDR) build them from the
structured incident record, link each moment back to its source, regenerate as the record grows, and either say "not
enough context" (Rootly's stated rule) or tell the user to verify because the output can be wrong (Grafana, Cisco).
Overseeing tools for coding agents (OpenLit's session view and the observability guides found) show plain counts
— tool calls, code changed, commits, pull requests, tokens, outcome — from traces and diffs, with no model in the
loop; one guide puts deterministic checks (does it build, do tests pass) first. I found no published measure of how
often such summaries are wrong. Mechanisms borrowed below: summary only from structured records, a source on every
claim, regeneration keyed to the record, and an explicit "cannot tell".

## 2. Job by job

"Plain code" means rules over records the tool reads or could read (transcripts, the app's records, hook logs, git).
The verdict column says whether a **model** is worth building in for that job.

| # | Job | Strongest form with a model | Strongest form without one | Verdict |
|---|---|---|---|---|
| 1 | Come back after hours away | A digest of everything since the last look | A list since the last look, newest first: finished, failed, refused, started, now waiting; one line per top tree, each with that tree's own wrap-up recap quoted | **No.** The coordinators already write the summary of their children (82 % of sessions leave a recap); a second model summarising summaries can only lose or invent (lb6-0104, reasoned) and inherits their overclaims (t7-0100: 35 % of build units' done claims were contradicted later). |
| 2 | See what needs me now | A model ranking waits by urgency | Waits from the records, ranked by how long and by how many children wait behind each | **No.** Both inputs are counts; about 5 questions a day. |
| 3 | Read exactly what is asked | A model restating the question with context | The question and the report before it, quoted from the wait record the tool already holds | **No.** The text exists; the trial and the outside study both found it was not shown or was the wrong text (a plain-code join). |
| 4 | Answer or steer a session | A model drafting his answer | A box that sends through the relay, with a receipt that says saved, delivered or applied; or a link that opens the session in the app | **No.** A model writing his decisions is the session talking to itself (his ruling of 1 Dec); the faults found are delivery and receipts. |
| 5 | Follow a coordinator and its children | A model summary of the tree | Children with their current step, helper labels from the hook log, and each child's hand-back quoted | **No.** All recorded. |
| 6 | Find a session by what it does | Search by meaning | Text search over title, the app's name, steps, plan items and last recap, across every folder | **No.** The trial's two misses were the app's name not indexed and another folder not read: scope, not meaning. |
| 7 | See why something stalled | A model reading the end of the transcript | Rules: an open question or permission = on him; children or helpers running = on them; a call with no result for N minutes = a long command; a limit message = the limit; no process and no end = stopped | **No**, except the case in job 8 below. |
| 8 | Finished, left unfinished, or idle (his point 3 of 1 Dec) | Read the last message and judge | The wrap-up record (its recap and whether it asks him something) and the plan's states | **Yes, small:** plain code for the 89 % with a record; a model only for the 11 % without, shown as worked out with its quote (form 1). |
| 9 | See why a call was refused | A model explaining the refusal | The hook's own message (already shown), plus the session's next call and whether the same call later passed | **No.** |
| 10 | Judge what finished and whether it is right | A model reviewing the work | What changed (files written, commits, pull request, checks run) and a flag when a session said done with no passing check after its last edit | **No model.** That flag found 84 of 183 such reports by script (t7-0102); a model judge is a refuter at a median 8.7 M tokens (hc1-0110), and a reviewer without the code found 2 of 17 overstatements (t7-0108). Judging rightness is a session started on purpose, not a viewer feature. |
| 11 | Tokens and limits | — | Tokens per session and per tree (already in the data), the plan's meter and reset | **No.** Neither needs a model. |
| 12 | Stop something going wrong | A model spotting a runaway | Signs from records: the same call repeated, refusals repeating, tokens a minute far above the session's own median; Stop that says what it stops | **No.** |
| 13 | Open the full session | — | A link into the app | **Neither** (plain plumbing). |
| 14 | The day's whole picture | A model saying how far along the work is | Counts per tree of running, done, failed; plan steps done of planned | **No.** "How far along" against the overall goal is not in any record in a form either side can read; the state files sessions write already answer it in prose. |
| 15 | Hand over to the next person | A note written from the evidence | A hand-over list: what runs, what waits on whom with the question, his last instructions, open plan steps, each recap quoted, links | **Yes, as a second step (form 2).** The outside study's operator wrote a wrong hand-over because the failure was not surfaced (retrieval, which plain code fixes); prose over the right evidence is the model's only addition. |
| 16 *(added)* | Names a person can read (his words of 7 Dec) | A model naming each session | The app's title or short name, which already exist (written by the app's own model) | **No.** |
| 17 *(added)* | Ask the tool a question in plain words | A chat box in the tool | A Claude Code session, which already reads sessions and transcripts with the app's tools (the trial did all its "worked out" jobs that way) | **No.** It would duplicate Claude Code. A "ask about this in Claude Code" link that hands a session the tool's snapshot is plain code. |
| 18 *(added)* | Notice that a live alert happened | — | An alert that stays until seen, one count everywhere | **No.** |
| 19 *(added)* | Read a refused hook as a newcomer | A model explaining the gate | A fixed one-line description per hook, written once | **No.** Seven or so hooks; a table. |

Count: model **yes** on 2 (8 and 15), both partial; plain code as good or better on 15; neither needed on 2 (13, 18 is
plain plumbing). Every "no" rests on the same two facts: the text a model would read was already written by a model
inside the session, and the records needed are already read by the tool.

## 3. The two forms kept

### Form 1: "done, left, or stuck" for a quiet session with no state record

- **Reads:** the session's last assistant message (median 100 to 400 tokens, 90th percentile about 900) and, if the
  session asked nothing, its last plan step. Only for a main session quiet past the tool's quiet threshold that has
  neither a wrap-up record nor a plan.
- **Writes:** one word from a fixed set (finished; left with work open; waiting on something named; cannot tell) and
  the sentence it rests on, quoted. Drawn in the tool's "worked out" style with "read by a model from its last message".
- **Tier:** Haiku, kind extract (one text into a fixed schema, no inference across files).
- **Tokens:** through Claude Code's headless mode about 57 to 61 K a use, almost all the fixed load (hc1-0104), most of
  it a cached re-read after the first call (about 1 % weight, r57-0175); through the bare API about 1.2 K a use.
  Uses: 11 % of about 48 active main sessions a day, about 5; at most about 0.3 M tokens a day, under 10 K by the API.
- **Wait:** none for the person: it runs when the session goes quiet and is cached against that message's id, so it
  does not change on refresh (the instability seen on 1 Dec, lb7-0125). The call itself: about 15 to 25 s, reasoned
  from r58-0102.
- **Rests on:** measured (45 of 425 sessions have no state record; the rest can be read by plain code); his point 3 of
  1 Dec asks for exactly this distinction.
- **What would show it wrong:** after the plain-code rule is built, if fewer than about two sessions a day remain "not
  known", the form is not worth its plumbing; or if, on a sample he checks, the model's word disagrees with what the
  session did more often than "cannot tell" would have misled him.

### Form 2: hand-over note from picked evidence

- **Reads:** the plain-code hand-over list (job 15) for the sessions he picks: per session the title, state, recap,
  open question, open plan steps and his last instruction; about 400 tokens a session, about 8 K for 20.
- **Writes:** a short note (what runs, what waits on whom, what was decided, what is next), every sentence ending in a
  link to its session and carrying the words it rests on.
- **Tier:** Sonnet, kind read (light reasoning across several records).
- **Tokens:** about 67 K a use by headless mode (fixed load plus about 8 K), about 9 K by the API; one to three uses a
  day, about 0.07 to 0.2 M.
- **Wait:** on demand, about 15 to 60 s (reasoned from r58-0102); shown as "writing" with the plain list visible meanwhile.
- **Rests on:** reasoned, and the outside study's observed hand-over failure (whose cause was missing evidence, which
  is why the plain list comes first).
- **What would show it wrong:** if he finds the plain list enough to hand over from, the prose adds nothing; or if
  the quote check drops more than a few sentences a note, the model is filling gaps rather than compressing.

### Where a model would run (the tool calls none today), and what it needs from him

Three ways, each needing his word before anything is built:

1. **Claude Code's headless mode on his own plan.** No new key or service; the calls count against his five-hour and
   weekly windows; each carries the 56 to 60 K fixed load; it must run outside this repository's folder so the
   repository's hooks do not refuse or reshape it. It is the tool spending his plan without a session he started:
   his word.
2. **The provider's API with a key.** About fifty times fewer tokens a use, billed apart from his plan; the tool would
   hold a secret and send transcript text to the API: his word, and a key he creates himself.
3. **No model in the tool.** The tool writes the evidence list to a file and offers "write the note in Claude Code",
   which opens a session he then drives. Cheapest to build, nothing standing; it needs the link into the app that
   job 13 needs anyway.

For form 1 only way 1 or 2 works (it runs unattended). For form 2, way 3 gives most of the value with no standing spend.

### How it stays truthful (his tenth point of 1 Dec, r58-1000)

- A model's output only ever fills a "worked out" field, labelled as read by a model, never a "recorded" one.
- Every model sentence carries a quote; plain code checks each quote word for word against its record, and a sentence
  whose quote is not found is dropped, not shown.
- "Cannot tell" is one of the allowed answers and is drawn as not known (the incident tools' "not enough context" rule).
- Output is keyed to the record it was made from and is remade only when that record changes.
- What a model cannot do even with these: say whether a session's claim of done is true. The quote check proves the
  session said it, not that it holds (t7-0100). The tool says "the session says".

## 4. Rejected forms, and why

- **A chat assistant inside the tool.** Claude Code already is one, with the app's own session tools; building a second
  one inside a viewer duplicates it and adds a surface whose answers are not tied to records.
- **A model summary of every session or of the day.** The sessions write their own recaps (82 %); a second hop over
  them adds the risk of invented particulars (lb6-0104, reasoned) and cannot remove the first hop's overclaims.
- **A model judging finished work.** Measured as a refuter's job at about 8.7 M tokens a use; the plain-code flag (done
  with no passing check after the last edit) already catches the measured fault by script.
- **Search by meaning.** The misses observed were scope and indexing; no record here shows text search failing on
  session titles or steps.
- **Model-made session names.** The app already gives titles and short names; the codes are the tool's own rule.

## 5. By the seven measures

| measure | plain-code work first | the two model forms on top |
|---|---|---|
| throughput (his work done per day) | the main gain: what waits, what changed and what to answer, without opening sessions | small: the hand-over |
| efficiency | removes per-session opening and scrolling (trial: 1 click per unread session in the app) | small |
| token count | none | about 0.1 to 0.5 M a day by headless mode; under 0.05 M by the API |
| token cost (meter) | none | mostly cached re-reads at about 1 % weight; Haiku and Sonnet fresh tokens at 0.15 to 0.8 of Opus |
| time taken | screen reads in under a second | form 1 none for him; form 2 about 15 to 60 s on demand (reasoned) |
| quality | carries the sessions' own words unchanged | form 1 fills the 11 % gap; form 2 depends on the evidence picked |
| hallucinations | none added | added; bounded by the quote check to wrong readings of real sentences, never invented ones |

## 6. What this does not cover

- No model call was run; tokens per use are computed from records, waits are reasoned.
- One PC, one week of one person's sessions; the share of sessions without a state record depends on the app's plan
  and wrap-up tools, which other setups may not have (then form 1 matters more).
- The public material was read through search summaries only.
- Whether he would use a hand-over note at all is not measured; the outside study's operator wrote one by hand.
- The order of plain-code repairs and the language of the tool's parts are the other study's and the next design's.
