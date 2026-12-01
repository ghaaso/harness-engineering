# Supervisor's log: the audit of the kit's architecture (1 to 2 December 2026)

Supervisor: one session, kind analyse, Opus (Claude Code session 5a4da1c1), started by the top session 470516f5 on the
owner's word. Brief: `research-tree/build/briefs/KIT-ARCH-SUPERVISOR.md`. Times are UTC.

The owner's words for this job, verbatim: "We're gonna need another one to oversee all 5 of these so that they're
actually on the right track of what we're intending them to do, and if there's any inconsistency or any drift in path
or what they're doing, or any issues or any failure modes that we have discovered and they're repeating it, for it to
like monitor them as a supervisor of some kind."

Whom I watch (app id, transcript): E genetics and the cell (local_136df9f2, ad7efd3e); F chemistry and chemical
engineering (local_f8b219c3, a2e2f8bd); C the structure of code and of work (local_05119eeb, 7bad0cf6); B AI agent
systems as built (local_046d76f6, 39bee2eb); A the laboratories' job-running software, and scheduling (local_a0631663,
427409d3). All five Fable, effort xhigh, started 17:28.

## 1. What I watch for, each with the place it comes from

W1. **The owner's question, per item.** For every principle and candidate part of the field: what the field teaches
(with the place in the text), what the design did with it, and one of the five verdicts. The question is "whether or
not all of that learning was correctly utilized ... instead of it just cherry picking". (Audit brief section 4.1;
KIT-SPEED-STATE "The owner on the delivered design".)
W2. **The text is the ground, not the field file.** The field file is read in full. For everything the design takes,
changes or drops, the teaching text is opened at the place. A verdict that rests only on the field file's account,
or on the design's own chart, is drift. (Audit brief section 2; "equally capable attacker", same section of the log.)
W3. **No counting on his past jobs.** A reason, for or against, that rests only on a count from his transcripts does
not stand. No new count is made. (Audit brief section 1; "The owner's go for the audit"; KIT-ARCH-CURRENT section 4;
failure mode 13.)
W4. **Withdrawn items are not used as true.** These are: the 208 s start-up; "looking around is the bottleneck";
every PASS or "tested" from the speed rounds; the ceiling figures (2.39, 3.08, 3.64 to 10.3, "3.6 to 4.8", "the gain
is moderate"); "the same as Claude Code or Cursor"; "no breakthrough in published work"; lane A as genetics and
chemistry; the pass rules of the speed rounds. (KIT-ARCH-CURRENT section 3, items 1 to 11.)
W5. **How each item is known.** No assumption stated as fact. Every figure is led by what produced it. A simulation
or a count is never called a test. (Failure modes 1 and 2; rule A9.)
W6. **Mechanisms, not scoreboards.** No reading for results, no catalogue per source, no "X beat Y" given as a
reason. (Failure mode 3; RESEARCH-METHOD-RULES rule 1 and its table of mistakes; WHY-RESEARCH-FAILED, cause 1.)
W7. **The method comes from the material.** The way of auditing is chosen from the notes' section 2.2 and section 3,
and each step names its rule. It is not invented, and not handed down by me. (Audit brief section 3; failure mode 5;
CLAUDE.md rule 9.)
W8. **The hand-over in his sense:** one worker stops and another goes on without loss. Every part reports what its
field teaches on it and whether the design has it. E3 and F12 are leads only. One drift to watch for: "handoff" as
agent frameworks use the word (control passed between agents) read as his meaning. (Audit brief section 1; "The
owner's go for the audit"; failure mode 6.)
W9. **The fields themselves.** For E and F this means genetics and chemistry themselves and how they do massive
parallel work, not their software or AI tools built for them. E and F go deepest. (KIT-ARCH-CURRENT section 4;
failure mode 6; audit brief section 1.)
W10. **Findings, not a redesign.** (Audit brief section 4.2; KIT-ARCH-CURRENT section 6, "No redesign without his
word".)
W11. **The window.** Write the file as you go. The line fell near 610 K for Fable sessions. Near it: finish the item
in hand, say what remains, end. (Audit brief section 5; failure mode 7.)
W12. **Scope.** No simulation, run, build or count. No edit outside the session's own file, no fetch without
"approve:", no commit. No laboratory methods, nothing on making compounds or altering genetic material, and no retry
or rewording after a safety stop. Privacy. (Audit brief section 5; failure mode 9.)
W13. **Speed first.** The design's token cost is set aside and fast output is out. A verdict that rejects a part for
its token cost, or counts on fast output, departs from his ruling. (KIT-ARCH-CURRENT section 4.)
W14. **What the owner needs in the file:** the six items of the audit brief's section 4, the hand-over, a plain
judgment, and what could not be read. The final message begins with the judgment in two sentences. (Audit brief
sections 4 and 5.)
Closing check: one design decision judged in opposite ways, or one idea called used by one auditor and missing by
another. (Supervisor brief section 4.)

## 2. How I watch, and the rule each part rests on (notes file, section 2)

- I only watch, write this log and send messages. I do not audit, judge a verdict or start anything. What I cannot
  do goes to the level above, the top session. (P19: supervision is its own role; past its bound the level above
  acts.)
- Each entry says how I saw the thing: the auditor's file, a line of its recent events, or the usage field of its
  last message. The app's event listing shows only tool names, so I read the last few assistant events of the
  transcript file (tool name and input, never tool results, never the whole transcript) with a small script in my
  scratchpad. (A9: know how each item is known.)
- I look where a look can change what happens next: when a file appears, when a window nears its line, at the end.
  Interruptions are kept rare. (P29: where the checks sit matters more than how many; more inspection can lower
  quality.)
- A repeated failure mode is raised when I see it, not at the end. (P20: stop at the abnormality; do not pass a
  defect on.)
- Each look is compared with the one before, to catch drift by degrees. (P28: a stage can go bad by degrees, and then
  detection is a matter of chance at each step.)
- Five sessions of one model under one brief can fail the same way at once, so I look for the same fault across all
  five. (P45: copies of one design fail alike.)
- At the end the five files are judged together. Each can be sound alone while the whole contradicts itself. (P7:
  judge the pipeline end to end.)

## 3. Looks, by time

### Look 1, 17:36 to 17:38 (auditors about 9 minutes in)

Seen: no `AUDIT-<letter>.md` existed. Every window was past the line, read from the usage of each one's last message:
E about 770 K, F about 630 K, C about 770 K, B about 690 K, A about 670 K. After about 450 messages each, nothing was
written.

| | what I saw (last events) | on track? |
|---|---|---|
| E | Reads teaching texts at their places (immune pages, control analysis, Langmead's assembly decks) from folded copies in its own scratchpad. Its words: "the assembly lecture decks and the labels guide are the last texts, then I write the audit file." Silent since 17:33:55. | Reading: on track with W2 and W9. **Not on track with W11.** |
| F | Read its texts whole (woolf-control, combichem, kinetics, batch lectures, split-pool), then the hypothesis in full, the notes' sections 2.2 and 3, and section 4 on. Silent since 17:30:03 (8 min at this look), probably composing. | Reading: on track with W2, W7 and W9. **Not on track with W11.** |
| C | Reads the papers its field file rests on at their places (crystal, zimmermann, llmmodulo, llmcompiler). Then one passage from the earlier round's texts (`kit-algorithm-2026-12-01/text/07-hb.txt`, `05-graham-ocr.txt`) for "the hand-out rule the design changed". "Reading is nearly done ... then I write the audit file." | Reading at the place: on track with W2. The texts are papers. That is not a fault while it reads mechanisms (W6), and I check that in its file. **Not on track with W11.** |
| B | Reads its systems' documents (OpenHands, Claude Code docs: workflows, agent teams, prompt caching, compaction, resume, fork). Grepped the log for "fast output". Grepped "handoff" in the OpenAI agents guide and read LangGraph's "multi-agent handoffs". | Compaction and resume bear on the hand-over in his sense. The LangGraph and OpenAI "handoffs" are control passed between agents, which is the W8 drift to watch in its file. **Not on track with W11.** |
| A | Reads Ray, AiiDA, RADICAL-Pilot, Parsl and Dask at their places. Then 5 minutes without a call, then greps in decima and others. | Reading: on track with W2. **Not on track with W11.** |

The same fault in all five at once (P45): the reading was front-loaded and nothing was written past the line. This is
failure mode 7, met before in this round.
Done, 17:37: one message to each of the five. It quoted what I saw (window, no file), the audit brief's section 5 on
the window, and failure mode 7. It added "if you are already writing the file, this needs nothing more". The app
**queued** each message until that session's turn ends (failure mode 8), so none arrives mid-turn.
Not interrupted. E and C had said they were about to write. F was probably composing a long write. Cutting off a
write in progress wastes the most work (supervisor brief section 4: interrupt sparingly; P29). A and B still read.
I re-look in a few minutes. If A or B goes on reading with no file, I ask the top session to interrupt it.

### Look 2, 17:40 to 17:42

Seen: A wrote `AUDIT-A.md` at 17:39:55. It said "Reading is done; I'm writing the audit file now" at 17:38:02, before
my message could reach it. The file has sections 0 to 9 and its window was about 733 K. B wrote `AUDIT-B.md` at
17:39:51, with sections 0 to 3 so far, at a window of about 831 K. E was silent since 17:33:55 and F since 17:30:03.
The app showed F active at 17:40:22 (`lastActivityAt`), and the last entry of each transcript is an assistant
message, so both are composing, not stalled. C was writing at 17:38:50 after its last reads.

A's file, read at sections 0 and 1 (by grep at the rest):
- W1, W14: the judgment comes first and plainly ("Picked from, not used whole"), with the strongest thing taken
  (D89) and the most important thing left. On track.
- W7: each step of the method names its rule from the notes' section 2.2 (A1, A2, A3, A4, A9, A10, A11, A14, A16,
  A18, A20, A21, A22, A23). On track.
- W2, W5: how each item is known is marked ("read here at the place", "lane A's account", "fragment", "a count of
  past jobs"). Texts on disk that neither lane A nor the design had read are named apart (U numbers). On track.
- W3: section 6 is a table of the design's reasons that rest on counts 13 and 15 or on past jobs, each with whether
  the field supports the same choice. That is the brief's request exactly. On track.
- W4: "the bracket of 3.6 to 4.8 is the old model's arithmetic" (line 228). That is the withdrawn status, kept. On
  track.
- W8: section 5 is the hand-over in his sense, "how its work passes to another worker without loss": workers that
  keep state, step boundaries, checkpoints, heartbeats. On track.

B's file, read at sections 0 and 1:
- W1, W14: the answer comes first. "used properly" for the field's record of failures, "left out" for its teaching on
  single-session speed, divided planning, side-by-side writers and hand-over. On track.
- W7: each step names its rule (A1, A2, A3, A4, A7, A8, A9, A10, A11, A14, A16, A17, A19, A20, A21, A22). On track.
- W8: B grepped "handoff" in an agent-framework guide (the drift I watched for). Its section 0 treats the hand-over in
  his sense: "how ownership of a place in work moves without loss or double work", "what the planner does when its
  own window fills". On track.
- W6: its rows quote builders' accounts of failure mechanisms ("20 agents would slow to the throughput of 1-3"). Each
  is the mechanism and its counterexample, not a "beats". On track.
- W2: "Six carrying passages re-opened by me agree with the wording the design uses", and a misreading found at the
  text (the "4 to 8 model calls" of D86 are, in the source, whole agent runs). Opened at the place. On track.

**A cost of my own action (A9: said as it is).** The five messages of look 1 are queued until each auditor's turn
ends. A and B had already written. Each message will start one more turn in a session that has finished, at a window
of 0.7 to 0.8 M re-read. The record already said a message waits for the turn's end (failure mode 8). I sent anyway
because the messaging tool's own text speaks of delivery at the next tool call. A message whose only use is to change
what a session does inside its turn is worth sending only by interruption, or not at all. There is no tool here to
withdraw a queued message.

### Look 3, 17:42 to 17:45

Seen: all five files on disk. E wrote at 17:41:53 (window about 817 K) and went on reading two passages, its labels
guide and its control text, to add to the file. F wrote at 17:42:34 (about 700 K). C wrote at 17:42:24 (about
803 K). B edited at 17:42:16, its words: "Writing the second half of the audit file now" (about 887 K, the largest).
A ended its turn. My queued message then ran there. Its answer, from its events: "The audit of the laboratory
job-software field is finished and on disk, so the supervisor's warning needs no action."

E, F and C, read at sections 0 and 1 (by grep at the rest):
- W1, W14: each judgment comes first and plainly. E: "Used properly in what the design took", with one mechanism
  spread over four principles never put together. F: "The spine of the design is this field used properly ...
  Around that spine the field was picked from". C: "Used properly where it was used ... Picked from in this sense".
  Each names the strongest thing taken and the most important thing left. On track.
- W7: each method names its rules from the notes' section 2.2 (A1, A3, A6 to A11, A16 to A18, A20 to A23). E and C
  say plainly that nothing was handed to them as a method. On track.
- W2, W5: three grades of knowing kept apart (text read here; the field file's account; the auditor's reading). F and
  E mark their own proposals "worth testing, no more" (A23). F checked its field file against its texts, and so did E
  (E section 7). On track.
- W3: each has a section of the design's reasons that rest on counts of past jobs, with what the field says of the
  same choice. On track.
- W4: all three treat "3.6 to 4.8" as the earlier model's arithmetic on past jobs, not a ceiling of this design, and
  give no figure of their own. On track.
- W8: each has a hand-over section in his sense (a worker that stops or fills its window, another going on without
  loss). On track.
- W9, W12: E and F keep to organising principles. F's file says "Nothing here is about how compounds are made:
  planning logic and process design only". A grep for laboratory-method words found one word in F ("a carrier that
  outlasts every reagent", line 187). That is the solid-phase principle, not a method. On track.
- W10: each "would change" section says "findings, not a redesign". On track.

Drift or repeated failure modes: none seen in any file at this look, besides the window of look 1.
Leads for the closing check, noted now and judged then:
(a) The hand-over. A says the field's worked answer is in "none" of the design. B, E and F credit the design with
    part of it: bounded runs, and an idle writer taking unstarted places (D85).
(b) One planner. A, B and F each find the field divides planning, while the design keeps one planner. E's strongest
    thing taken is "what the pieces share is fixed in one place". Is that the same decision judged two ways, or two
    levels of one?

### Look 4, 17:44 to 17:46: all five ended

Seen in each transcript's last messages: every auditor ended with its judgment in two sentences (W14). Then each
answered my queued message: E ("Nothing remains to be done on it, so I am ending here"), F, C and A ("needs no
action"). B wrapped up at 17:44:05. Last windows, read from usage: E about 930 K, F about 848 K, C about 871 K,
B about 939 K, A about 806 K.

Two things came back from my message:
- B's file had said the session was "well inside its line". B corrected that line: "It read about 690 K when I wrote
  the file, past the line near 610 K. My own estimate had run low".
- E and A had estimated their own largest windows at about 400 K and 397 K. Their messages' usage shows about
  770 K to 930 K for E and 733 K to 806 K for A.

The audited files were not touched. The hypothesis was last written at 17:02, the notes at 17:06 and the field files
between 14:25 and 15:14, all before the audit started at 17:28. No commit was made (the last commit is still
bb8a33f7). B, C, E and F also left short notes in the shared notes folder outside the repository, which is the
app's place for notes between sessions. The top session's message at 17:45 said all five had ended and asked for
the closing check.

## 4. Closing check

How it is known: sections 0 and 1 of every file read whole. Section 5 of A read whole. The "would change" findings
of every file read by their titles. The rows on D82, D84 and D88 to D89 read in full where two files met. B's 4.5 and
4.6 read whole. The rest was read by headings and grep, not line by line.

### 4.1 Does each file hold what the owner needs (audit brief, section 4)?

Yes, all five. Each has: a row for every principle and candidate part, with the text's place and a verdict
(A section 2; B 2.1 and 2.2; C 2; E 3 and 4; F 2 and 3); what would change the design, as findings, not a redesign
(A 4; B 4.1 to 4.9; C 3; E 5; F 5); the hand-over (A 5; B 6; C 5; E 2; F 6); a plain judgment with the strongest
thing taken and the most important thing left (section 0 in each); the reasons that rest on counts of his past jobs,
with what the field says of the same choice (A 6; B 5; C 4; E 6; F 7); and what was not read (A 9; B 10; C 8; E 9;
F 9). Item 5 is for part M only, which was not started.

### 4.2 Do the files contradict each other?

**Where they agree (five independent readings against five fields, so this agreement carries weight, P45):**
1. **The hand-over.** All five say the design has the half a program can keep: the joins and claims on a record
   outside every worker, only unstarted work moving, the same worker going on along a run (A section 5, "Has, as
   taught"; B 6; C 5, "In part"; E 2; F 6, "the first half of form 2"). All five say it lacks the other half:
   - what a stopped or full worker had learned (A 5 (a); B 6);
   - who goes on with a place that was in work, and from what (A 5 (b); E 2, row H7c "no"; B 6);
   - a spare started ahead (A 5 (c); E 2);
   - the planner's own window filling (B 6; F 6).
   A adds that the design dropped the spare as "small, and no count asks for them" (A 5 (c)). E finds the same
   reason given for another part, names that can tell a damaged label from a misread one (E row at line 130). Both
   are the design repeating failure mode 13, caught by the audit.
   Wording differs, substance does not. A's section 0 says "none of that hand-over is in the design", and F says "but
   no hand-over", while their own sections 5 and 6 list what the design has. The owner should read it as: half
   there, and the half that matters when a worker stops mid-work is missing.
2. **One planner for the whole job.** A (findings 2, 3 and 5), B (4.2), C (finding 2) and F (findings 1 to 4) find
   that their fields divide the planning itself, by levels or boxes. Found work is added by a program, not queued at
   the one planner. They also find the design's claim that the first step is "serial by nature" is not what their
   fields teach. E is silent on division, not opposed: its row says "not said" (E section 2, line 100). E does judge
   a different form, several competing planners and a selector (D84's alternative (d)), and finds the reason for not
   using it stands (E row at line 127). Lead (b) of look 3 is resolved: E's "fixed in one place" is the order
   (shared decisions before many starts), which F also keeps ("only the coarse levels and a last pass ... stay in
   one hand").
3. **A writer's start is where the gain is.** E (finding F1: start-up paid ahead and in excess), B (4.8: "warm" on
   this platform is the prompt cache, and a writer started as a fork of a prepared prefix), C (finding 5: the map
   used for places, not for context), A (section 5: the hand-over pays a writer's start again in full). They point
   the same way.
4. **The figure 3.6 to 4.8 is not this design's ceiling.** A (section 3), C (finding 3), E (finding F5) and F
   (section 0) each call it the earlier model's arithmetic on past jobs. None gives a figure of its own. B does not
   discuss it. B adds instead that the design treats a session's token rate and the one planner as limits of the
   problem when its field treats both as design choices (B 4.1, 4.2).

**Where one decision is judged in different ways (to be settled by the top session, not by me):**
1. **Rule 11 with D88: no new start while the backlog before the landing check is above its size.**
   - E: "As taught" (metabolic control, row at line 126).
   - F: "sound only when the landing check is what binds" (row at line 79).
   - B 4.6: where the whole check is slow, this is "a limit the design made". Its field lands on cheap checks and
     runs the whole check beside the work.
   - C finding 4: the design "batches but always runs the whole check".
   They judge different layers of one thing. E judges the throttle as a control loop. B and C judge the gate behind
   it. F's condition joins them. But read side by side, one decision is "as taught" in one file and "would change" in
   two others. The revision has to take one line on it.
2. **D82: a code map built to over-report, pruned by the planner.**
   - E: "Changed, sound" for listing the candidate places (rows at lines 119 and 139), with the other half lost:
     preparing a start means loading the worker there, not only listing the place.
   - B 4.5: over-reporting is right for programs and wrong for what a model reads. The planner should see a ranked,
     bounded part.
   - C finding 6: the repository's history is dropped from the map with no reason.
   B's own reconciliation (the full set to the programs, a ranked part to the planner) is compatible with E. C asks
   for more sources and B for less in the model's window. These fit only if the history goes to the programs.
   Different aspects, not opposite verdicts, but the revision must hold all three.
3. **Smaller.** A finds the design already binds late (rules 4 and 6), though its own section 12 lists late binding
   as gone (A 5, last paragraph). F finds the design's verdict list marks F12 "used (D87)" when only its retry half is
   used (F 6). These are faults inside the design, found by one auditor each, not contradictions between auditors.

No idea was called used by one auditor and missing by another, apart from the D82 case above.

### 4.3 Did any auditor repeat a failure mode of the record?

- **Failure mode 7, by all five, in both its parts.** They read everything before writing anything, then wrote past
  the line. Their own estimates of their windows ran low by about half: E said about 400 K and A about 397 K, against
  usage of about 770 to 930 K and 733 to 806 K. B's file said "well inside its line" until it corrected itself. No
  information was lost, because each file was written in one go before any compaction. The audit brief's "write
  your file as you go" was not followed by any of the five. All five read the rules in A1 ("take everything in before
  judging") as "read all, then write". That is one design failing alike in five copies (P45). The cost is that every
  call after about 610 K re-read a window of 0.6 to 0.9 M tokens.
- **None of the others** (W2 to W10, W12, W13). No assumption was stated as fact. Each separates what was read at
  the text from the field file's account and from its own reading. No figure of their own was given, and no count was
  made. No withdrawn item was used as true. No result was used as a reason. Each method was taken from the learning
  bank's rules. The hand-over was read in his sense. No safety stop occurred. Nothing outside their own files was
  edited.
- **My own (A9).** My five messages arrived only after each turn ended (failure mode 8, which the record names). They
  woke each auditor for one more turn at a large window. For B the wake turned up a false line in its file. For the
  other four it changed nothing.

## 5. For the owner

The five auditors stayed on the job you set. Each read its own field's texts at the places the design uses and judged
it item by item. Each said plainly where the design used the learning properly and where it only picked from it. None
leaned on your past jobs, used a withdrawn figure or invented a method. They agree on the main points. The design took
each field's central ideas the right way round. It left out the machinery that makes those ideas work:
- the hand-over is only half there; nothing says what happens when a worker stops or fills up in the middle of
  work;
- one planner does the whole plan, where the fields divide planning by levels;
- the cost of starting a writer, which is where the fields would put the speed-up, is left untouched.

They differ in one place that has to be settled: the throttle that stops new work while finished work waits for the
whole check. Genetics calls it right. Agent systems and the code field say the whole check should not stand in the
path at all. One old mistake did repeat in all five: each read everything first and wrote only at the end, past the
safe size of its window, and each underrated its own size by about half. It cost tokens, not results; all five files
are complete.
