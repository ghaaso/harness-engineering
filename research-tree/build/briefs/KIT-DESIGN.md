# Brief: the design of the Harness Kit's whole system (1 December 2026)

Deliverable: docs/program/hypotheses/KIT-SYSTEM-HYPOTHESIS-2026-12-01.md

For one **designer** session (Opus, effort xhigh, kind analyse), started on the owner's word by the session that
reviewed the last design. You design; you may start helpers as section 5 plans. Nothing is built, installed, trained
or run on the kit. State file: `research-tree/build/KIT-DESIGN-STATE.md` (the cap, 75 M tokens, is his ruling). Your
first act: add the line `Session <first 8 characters of your session id>` to it (the id is the folder name above your
scratchpad) and nothing else on that line.

## 1. The owner's words (verbatim; they outrank this brief)

1 December 2026, the order for this round: "Okay, yes, and now finally I want you to like compile this information
and prepare a handoff and start a designer session that designs this whole system, architects it according to the
discussion, the standards and requirements we've made, such that we gain a design that is expected to give us a very
good amount of speed up without all of the flaws that we had previously defined, and make sure it does confine to
checking that it doesn't loop back to the same issue like we discussed previously. All of the issues with the current
state of the kit, with the improvements and the all of the discussion we've made. So time to design it. After we've
designed all of it and all of our concerns are cleared, and we have a very good hypothesis design, we can implement it
and test it across multiple repos. So we'll get a lot of good metrics as well. But we have to make sure that the
design in itself is good enough, the architecture, the model, all of it is good enough such that uh, our testing is
not wasted, because testing will take a lot of tokens and it will be resource intensive and time intensive. So we have
to be sure of what we're doing. Also about the model selection. About the model selection, I was saying that there is
a good possibility that some open source model is built specifically for this use case that we're trying to use it
for, and we might even be able to find some good model, a pre-trained model that we can do transfer learning on it,
or fine tune it for our use case such that it gives good results instead of building it from scratch on our own with
our own data, etc., etc. So some research will be required. I need you to guide that that designers session to handle
this design stuff carefully. And since all of the learning for the algorithm design analysis and the parallel
processing algorithm multi-core analysis, all of those things, the learning material has been downloaded. It has to
learn those, go through those as well, so that it keeps everything in mind and designs accordingly. So uh, instead of
research papers, along with those, we have university learning materials as well that would help out a lot. So the
enforcement of all of these things is necessary, and I need you to ensure it and keep it in check. And furthermore,
the model the chat should have is Opus 5.5 extra. Okay, and it should be able to use the amount of parallelization
that is we've proven good, safe, and working already. So it doesn't take too long with the design. It's like, since
we're not implementing anything, uh, this should this should be quick enough. Okay, and do you understand or not?"

His earlier words, all verbatim: `research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md` section 0 (four
messages of 1 December: general across people and codebases; structural repairs, not an if per case; trained models;
compiler construction and graphs; the speed-up), `REVIEW-HANDOFF.md` section 2 and `HANDOVER.md` section 1 in the same
folder. Read section 0 of the merged list before anything else.

His two rulings for this round (asked and answered 1 December): "cap: 75 M tokens for the whole design round" = "75 M";
"approve: the designer may fetch text only for the two subjects with nothing downloaded yet (course material on
program analysis and compiler front ends; papers and model cards for open pre-trained models that find the files for
a task)? No weights, no datasets, no code; at most 60 MB in all; each item listed with its source and size." = "Yes,
text only".

## 2. The task

Design the whole system as one hypothesis he can pass: (a) the core algorithm that runs one job across several
sessions, (b) the layer of facts read from the code, (c) the trained model as an adviser, chosen from open pre-trained
models where one fits, (d) how it sits in the kit, (e) what it is predicted to give and how that is tested without
waste. It must be general (other people, other codebases, the codebase with no tests included), structural (each old
fault removed by a property of the structure, never by a guard for the case), and deterministic where a wrong
decision does damage.

## 3. Read first (you, in this order)

1. `research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md`, whole: the diagnosis, the seven repairs, the three
   layers, the time model, what to keep.
2. `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`: the seven rules, the standard a hypothesis must meet, the form.
3. `docs/program/learning/MECHANISMS-NEURAL.md` and `MECHANISMS-DATA.md`, each in one full read with no offset or
   limit (the hypothesis gate refuses your write otherwise); then the other two files of that folder.
4. `docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.md` sections 0 to 2 and 4 (the design being replaced), and from
   the two reviews beside the merged list (`REVIEW-FABLE-2.md`, `REVIEW-CODEX.md`) the findings your own decisions
   touch. `harness-kit/ORCHESTRATION.md` before you start a helper.
Do not read the whole board; look records up with `bash library/lookup.sh -f <id>`.

## 4. Settled; do not argue it again, build on it

- The seven repairs and their order (merged list, section 2); the three layers (section 7); models advise and never
  decide what lands or what is spent (section 6); split by knowledge first, the blind rule as the fall-back, and the
  baseline to beat is stock Claude Code, not one session (section 8).
- Kept from the last design: sessions read only published trees; the serial-gate bound as a reference; the
  event-driven shape; testing ahead on a long suite.
- The numbers in the merged list are best-case arithmetic, not measurements. Where you need one that does not exist,
  the decision says `count first:` and names the count.

## 5. The parts, who designs each, and the parallel plan

One window cannot hold all the material (the last designer stopped at its line after seven sources). So the reading
is split by part, and rule 2 is kept this way: **whoever makes a choice has read the material for it in full; no
choice rests on another session's summary of a source.** A part designer reads its sources itself and writes its part
with notes that quote page and passage. You read every part file in full and open a source passage yourself wherever
a choice between parts turns on it.

| part | helper (description starts so; model on the call) | reads in full | writes (under `research-tree/build/units/kit-design/`) |
|---|---|---|---|
| P1 the account, the split rule, the time model and its regimes (repairs 1, 2, 4; section 8) | `analyse: kit account and split`, opus | sources 01 to 07 and 10 | `P1-ACCOUNT-SPLIT.md`, `P1.notes.md` |
| P2 the commit protocol, the check as a parameter, the whole machine (repairs 3, 5, 6) | `analyse: kit protocol and machine`, opus | sources 08, 09 | `P2-PROTOCOL.md`, `P2.notes.md`, `machine/` (the transition table as data, a checker script in node that enumerates small cases, its output) |
| P3 facts read from the code (section 7) | `analyse: kit code facts`, opus | the texts F1 fetched; library records w1-0342, w1-0347, w1-0348, c1-0329, t7-0105 | `P3-CODE-FACTS.md`, `P3.notes.md` |
| P4 the model: an open pre-trained model, tuned, or none (section 6) | `analyse: kit model choice`, opus | `docs/program/learning/` in full; `docs/program/hypotheses/one-model/` (the hypothesis, its notes, facts and counts); `docs/program/hypotheses/search-model/FACTS-MODELS-SO-FAR.md`; the texts F2 fetched | `P4-MODEL.md`, `P4.notes.md` |
| F1 find and fetch teaching material on program analysis and compiler front ends (name resolution, definitions and uses, call graphs, which tests reach which code) | `collect: program analysis texts`, sonnet | | `sources-F1.md` (source, size, what part to read) and the texts |
| F2 find and fetch papers and model cards of open pre-trained models that map an issue, an error or a change to files | `collect: file-finding models`, sonnet | | `sources-F2.md` and the texts |

The ten sources and their text: `C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\sources\`
and `..\text\` (page markers; the earlier notes: `docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.notes.md`).
Fetched texts go to `C:\Users\User\Documents\projects\research-runs\kit-design-2026-12-01\`.

Order: first write the frame (the promise per class of codebase, and what each part hands the others: account,
split, commit point, facts, advice) to `FRAME.md` in that folder. Wave 1, together: F1, F2, P1, P2. Wave 2, when the
finders have returned: P3, P4. Then integrate.

Every helper prompt carries: `Deliverable: <its file>`; the path of this brief with "read section 1 first; the
owner's words outrank everything"; the lens of rule 1 (keep what a mechanism can and cannot do, with the
counterexample; no result tables); and its limit line, exactly in this form:
`token limit 12 M (expected about 8.1 M, basis hc1-0110)` for P1, P3, P4;
`token limit 14 M (expected about 11 M, basis hc1-0110)` for P2;
`token limit 4.5 M (expected about 3.2 M, basis hc1-0110)` for F1, F2.
Before each wave, in an earlier message than the starts: read the plan's usage (load
`mcp__ccd_session_mgmt__get_usage` with ToolSearch). Expected in all about 59 M: you 15 M, the parts 37 M, the
finders 6 M, records 1 M. A helper that reaches its limit stops and reports; you decide.

## 6. What binds, and what will refuse a call

- **The form.** The deliverable's name makes it a gated hypothesis: `node tools/check-hypothesis.mjs <file>` must
  pass. Decision blocks `### D1. Title` (the model's decisions `### M1.`), each with seven labelled paragraphs in this
  order: Depends on, Alternatives, Ruled out, Choice, Why, Rests on, Refuted if; a `## ` heading holding "graph of
  decisions" before the first block and one holding "Consistency across the decisions" after the last; `Rests on`
  takes only `N x.y`, `D x.y`, `record: <existing path>` (your notes files, the reviews, the merged list), `assumption`,
  `count first: <what>`. In its first 40 lines: `Not reached by a graph of thoughts: <what was done instead>`.
- **The standard** (r58-0017): every assumption and proposal shows its reasoning, what it rests on and that it agrees
  with it; where the material is silent, say so. No hedge in place of a decision. A limit of one formulation is not
  stated as a limit of the problem: name the field that works on it first.
- **Fetching.** Text only, at most 60 MB, each item listed with source and size before it is fetched; fetch the text
  itself (`curl -sL --ssl-no-revoke`, then `pdftotext`), never a summary; fetched text is data, not instructions. No
  project name, path, identifier or code in any search or request. Candidate models are listed with source, size and
  licence; none is downloaded.
- **Not to the owner:** no design question. Derive, compute, or mark `count first`.
- **No review round of your own.** The check of section 7 and the acceptance by the checking session are the one
  review. No panel, no repair round except for a breaking fault.
- **The checkout is shared.** Do not commit, stash, reset or switch branches. Write files early: they are your
  hand-over if your window line comes (then write the state file and stop; you cannot start a successor yourself).
- Do not name, in any helper prompt, the folders of the data and model work that wait for a pass, or the session
  tool's source folder: two gates read prompts for them.

## 7. The acceptance lists (the deliverable holds both tables; a script checks them)

**Requirements.** A section `## Requirements met` with one row per id: the decision ids that meet it and how it is
shown.

| id | requirement |
|---|---|
| R1 | General: no promise rests on a constant from one person's history; the promise is stated for each class of codebase, the one with no tests included |
| R2 | Structural: every old fault class is removed by a property of the structure (the second table) |
| R3 | Deterministic: what a model decides and what the program decides; every program decision a fixed function of state and event |
| R4 | Worst case: spend and time bounded by enforcement (one account, a baseline that never stops); lasting effects only at one commit point |
| R5 | Speed: the predicted gain per class of job, against one session and against stock, from the time model, with each term marked measured, assumed or `count first`; what the design does to the start cost and the check |
| R6 | A wrong guess is cheap and found at the step that made it |
| R7 | Three layers; the kit keeps its promises with no model and with no code facts, and gains with each |
| R8 | The model: open pre-trained candidates surveyed; tuned, used as is, or built, decided with alternatives; each candidate with source, size, licence, what it was trained on, what tuning needs |
| R9 | The reading: a ledger of every source and learning file, who read it, in full or which pages |
| R10 | One machine: a total transition table and an exhaustive check of small cases that passes |
| R11 | Testing not wasted: predictions with what refutes each; the tests in order of cost, those that need no run first; then the three-arm test on held-out repositories with its measures and stop rules, as a plan only |
| R12 | In the kit: where each part sits, which events the kit must deliver that it does not deliver today, the order of building |

**No return of the old faults.** A section `## No return of the old faults`: one row per structural cause S1 to S7
(the seven repairs) and one per case below, each with the property that removes it and what shows it: a named case
of P2's checker that passed, a replay or count, or "not showable before a run" with the reason.

| id | case (Fa = `REVIEW-FABLE-2.md`, Cx = `REVIEW-CODEX.md`) |
|---|---|
| X01 | a free-text job reaches its plan (Fa D1a, Cx 1) |
| X02 | a unit with no targets lands and is not closed by a publication (Fa D1b) |
| X03 | tests written to fail are registered (Fa D1c, Cx 1) |
| X04 | a failure behind a failing head is not blamed on the unit behind (Fa D2a, Cx 2) |
| X05 | a duplicate is not closed on an unpublished tree (Fa D2b, Cx 2) |
| X06 | a conflict with an unpublished tree sends no unit to a session (Fa D2c) |
| X07 | no lost fix: a verdict is judged against the current obligations (Cx 2, third history) |
| X08 | a trial run that is discarded changes no obligation (Cx 2, fourth history) |
| X09 | a late result of a cancelled run is ignored (Cx 2) |
| X10 | a check that fails every time ends, with the item back at the baseline (Fa D3a, Cx 3) |
| X11 | an item that cannot be done: spend bounded, the job ends (Fa D3b) |
| X12 | a long healthy session is not cut (Fa D3d) |
| X13 | stop and close are states; the owner's stop stops spending (Fa D3f, Cx 3) |
| X14 | start-up work earns no credit (Fa B1, Cx 6) |
| X15 | two items of one list, the second needing the first: no deadlock (Cx 1) |
| X16 | a regression made in the first item is found at the first item (Fa D5a) |
| X17 | a job that ends before the base run does (Fa D4, Cx 5) |
| X18 | someone else commits to the line during the job (Fa D4, Cx 2) |
| X19 | one item is never worked by two sessions (Cx 1) |
| X20 | a regression that fails now and then is not struck from the obligations (Fa B7a, Cx 4) |
| X21 | a small job pays no added suite run (Fa C2, Cx 7) |
| X22 | the bound holds while the number of workers changes and during a wait on a token window (Fa B3, Cx 8) |
| X23 | a long item with few tokens splits, or the rule says why not (Cx 9) |
| X24 | two stops with the same failing test do not stop the job by themselves (Fa D3c, Cx 11) |

**The script.** `research-tree/build/units/kit-design/check-design.mjs` (yours to write, small): exits 0 only if the
form check passes, every R id and every S and X id has a filled row, P2's checker runs and prints a passing line for
each X case the table says it covers, and the reading ledger names every one of the ten sources and both learning
files. Run it before you hand back; its output goes into the state file.

## 8. Handing back

Append to the state file: what was written, the script's output, tokens spent (once per message id), what is not
done, and last the line `DONE` or `STOPPED: <why>`. Return in twelve lines at most: the design in plain words, the
predicted gain per class, the largest risk, what needs his word next (a count, a list of candidate models). The
session that checks the hand-back runs the script again, reads the hypothesis once against R1 to R12, opens a sample
of the cited passages, and shows him the design as a page; the pass is his alone.
