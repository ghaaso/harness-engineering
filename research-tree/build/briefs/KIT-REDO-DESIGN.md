# Brief: the kit's new design, from the fields at their strength

Kind analyse, model Fable, effort max. One session, one head.

token limit 30 M (expected about 22 M, basis hc1-0110)

Deliverable: docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md

The expected figure: the kit's two earlier design sessions spent 13.37 M and 11.28 M at lower effort; this one reads
more and runs at the highest effort.

## 1. His words outrank this brief

Read them first, in full: `research-tree/build/KIT-REDO-STATE.md`, the section "His words for this round", and his
first message of 7 December in `docs/program/KIT-V2-DIAGNOSIS-2026-12-07.md`, section 0. Your stage in his words:
"one Fable 5.2 Max session, start a new redesign with none of the mistakes that we had previously made, and actually
do it properly this time and get those extreme results that are in those fields and be able to transfer them into
results from our here fields". And of the design that shipped: "so generic and so simplistic", where he expected
"none of the cons and very extreme high level of pros that we could even have published".

His rulings on what such a design is and how it is reached are in `CLAUDE.md` rules 6 to 10,
`docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`, and `research-tree/build/KIT-ARCH-CURRENT.md` section 4.

## 2. What you stand on

- `research-tree/build/units/kit-redo/TRANSFER.md`, by the session before you: for every mechanism of the fields,
  what the kit's side would have to be for it to hold at its strength, what size it would then reach, what it would
  change in the shipped architecture, and where it does not hold and whose limit that is. Its state file beside it
  says how far it got. It is one session's work of your own model: where a decision of yours leans on a statement
  of it, open the place it cites.
- The fields themselves: the accounts `research-tree/build/units/kit-redo/FIELD-*.md`, their indexes
  `SOURCES-INDEX*.md` (every text on disk, read or not, with what it was got for), and the texts under
  `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\` and the earlier rounds' directories the
  indexes name. About 150 texts were read by nobody in this round. **You are the session that designs: you open the
  text yourself wherever a decision leans on it** (CLAUDE.md rule 9). An account or a transfer note is a map, never
  the ground of a choice.
- What shipped, and what came before it: `harness-kit-v2/ARCHITECTURE.md`; the two decision records it was compiled
  from and the five audits, as its section 17 lists them.
- The mistakes, each of which happened: the diagnosis file, sections 3 and 6; `research-tree/build/KIT-ARCH-CURRENT.md`
  section 5; the shipped document's section 13.3; and the last log entries of the round's state file (this round's
  own mistakes). None is to happen again. Say in your document, for each of the diagnosis' causes, how this design
  was kept clear of it.

## 3. Your method comes from material, not from this brief

You are the same model as the session that wrote this brief. Read the teaching material on engineering a production
pipeline, on carrying a mechanism from one field to another, and on how a settled way of seeing limits a design, and
set your own working method from it before you choose anything: the learning bank
(`docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md` sections 1 to 3),
`research-tree/build/units/kit-redo/FIELD-KIT-learning.md`, and the texts they rest on. The session before you chose
a method for carrying mechanisms over and wrote it down in `TRANSFER.md`: read it, check it at its sources, keep or
change it, and say which.

## 4. What is to be delivered

A design as a reasoned hypothesis, in the form the hypothesis gate checks (`node tools/check-hypothesis.mjs <file>`
must say ok; the memory note `reference-gate-tripwires.md` lists the gate's traps when such a file is written):
every decision with its alternatives, their strengths and weaknesses for our use, why the choice follows, what it
rests on, and what would refute it.

- It takes the fields' machinery at its strength. Where a mechanism needs the kit's side to change, the design
  changes the kit's side, or says whose limit stands in the way and how that was established. A limit is the
  problem's, the platform's or a choice, and a platform limit that nobody has tried is written as not known.
- Every part names the mechanism it came from, the condition under which that mechanism holds, and its size: in its
  own field from the text, and in the kit as a derivation from its law with our numbers. A derivation is never
  called a result. Where one of our numbers is missing, the document says which measurement gives it.
- The seven measures together: throughput, efficiency, token count, token cost, time taken, quality,
  hallucinations. On 2 December he asked for speed, throughput and cost at once.
- The system as a whole: its stocks, flows and loops; where work waits; what sets the pace.
- What is to be measured first, in what order, and what would end the design.
- One picture for him: a draw.io file with a rendered PNG beside it under
  `docs/program/hypotheses/kit-redesign/`, each part of the job a step of a pipeline, plain words, no file paths.

Nothing is built, run, simulated, installed or downloaded. A platform fact that needs trying is listed with how to
try it; trying needs the owner's word.

## 5. Rules

- Write as you go; the gate checks the whole file at every write, so follow the note on how such a file is written
  in pieces. Your state file: `research-tree/build/units/kit-redo/DESIGN-STATE.md`. Near 650 K of window, or at your
  token limit: finish the decision in hand, bring the state file up to date, its done line last, and end with the
  words "a successor is needed".
- No laboratory procedure is read for or written down. A stop by the platform's safety check: write what was being
  read into your state file, do not retry, do not reword.
- Add your own session line to `research-tree/build/KIT-REDO-STATE.md`: `Session <first 8 characters of your id>` and
  a line under it saying who you are.
- Shared checkout, branch `bilal/build`: write only your own files and that line; commit nothing.
- Privacy: no project name, path or code in any outside request.
- Your final message is for the owner, in plain words, the picture first: what the design is, what each field gave
  it, what is expected and how that is known, its weakest points, what you did not read. Under 2 K tokens. He has
  not passed it until he says so.
