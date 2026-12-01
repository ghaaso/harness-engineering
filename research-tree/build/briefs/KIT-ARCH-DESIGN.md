# Brief D: the kit's architecture as a pipeline, written as a finished hypothesis (kit architecture round)

One session, kind analyse, Opus, started by the top session 470516f5 after the field sessions A, B and C have handed
back. Read `research-tree/build/briefs/KIT-ARCH-COMMON.md` first; it holds the owner's words, which outrank this
brief, and the rules of reading.

token limit 20 M (expected about 18 M, basis hc1-0110)

Deliverable: `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` (a new file; the earlier hypothesis
stays as the record), its notes file beside it, and a diagram of the pipeline for the owner.

## What the owner asked for

"Let me know when the design is done, it's finished. We'll get on to testing it properly later. We just have to be
confident enough that that there is ample justification for the hypothesis we've made, and it is expected to generate
a breakthrough." And: "you don't need a single architecture that does absolutely everything ... build pipelines where
different architectures, different nodes in the pipeline make up for each other's trade-offs". And his worry: a
ceiling that "isn't the problem's nature itself" but "the architecture and the design or system dynamic we've built".

## Do

1. **Read in full yourself**: `research-tree/build/units/kit-speed/arch/LANE-A.md`, `LANE-B.md`, `LANE-C.md` (the
   three fields); the counted facts and the list of assumptions that are not facts (common brief, section 2); the
   learning files under `docs/program/learning/` (the hypothesis gate needs the two MECHANISMS files read in full
   before you write under `docs/program/hypotheses/`); and, for every choice you make, the source it leans on, at the
   source: the texts the field sessions fetched are under
   `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\`. A field session's account of a source is
   where to look, never the ground of a choice.
2. **Say what limits a job, as a property of the problem and as a property of an architecture, apart.** Start from
   the job as a graph of work with dependencies, not from the earlier model (a front, equal file-sized pieces, a
   check). Name which limits are the problem's (what truly must happen in order) and which are made by a design.
3. **Lay candidate architectures side by side**, at least three that differ in kind (not variants of one), each as a
   pipeline of nodes: what each node does, what it must know and when, what it is weak at, which node covers that
   weakness, what the largest part is that runs alone, and what caps the whole. The present design is one of them.
4. **Choose by a chain of reasoning** from the mechanisms and the counted facts, and commit. No hedged "worth testing
   later"; where a fact is missing, name the measurement that supplies it and what each outcome would change.
5. **Write it as the hypothesis**, in the form the gate checks (`tools/check-hypothesis.mjs`; see how the earlier
   hypothesis is laid out): for each decision the alternatives, their strengths and weaknesses for our use, why the
   choice follows, what it rests on (counted here; read in a source, with the place; or uncounted), and what would
   refute it. Then: why a breakthrough is expected (the argument, with any figure called what it is: a count, or a
   calculation from counts; nothing is "tested"); what in the design is new against the published systems and what is
   borrowed whole, each with its source; which of the earlier assumptions the design still depends on; how it is to
   be tested later, in real runs, and what result would end it. The seven measures each get a line; tokens are
   reported, not judged; fast output is out.
6. **The complexity**: the owner asked for less of it. Count the nodes and the rules; for every node say what breaks
   without it; drop what cannot answer that.
7. **For the owner**: one diagram of the pipeline, as a diagram file, each stage a named step that connects to the
   next with the small parts folded under it, plain professional words, no paths or internal labels
   (`feedback-diagrams-pipelines-not-flat-boxes.md` and `feedback-plain-wording.md` in the memory folder named in the
   common brief), and a rendered picture of it beside the file. No page is published by you.
8. No simulation, no run, no build, no model trained. Arithmetic on counted figures is allowed and is called a
   calculation. Run `node tools/check-hypothesis.mjs` on your file once at the end.

## Hand-back

Under twelve lines, beginning with the files delivered: the architecture in three sentences; what is new against
published work; the expected gain and what it rests on; the three weakest points of the argument; what must be
measured first when testing starts.

## Added 1 December, after the owner's warning (it outranks the text above where they differ)

Read section 6 of the common brief and `research-tree/build/improve/WHY-RESEARCH-FAILED-2026-11-25.md` first. The
second cause of that failure was reading and deciding in different heads. So: **you read the teaching material
yourself, end to end**, the texts each field file lists first as kept for you (course decks, textbook chapters,
systems' own design documents), before you weigh any architecture; the three field files are maps to it. Your choices
rest on principles and limits you can state and derive, on the counted facts, and on how systems in real use are
engineered; never on a paper's reported result, and never on a field session's sentence about a source you did not
open. If the kept teaching texts are more than your window can hold, say which you read in full and which not, and
rest nothing on the latter.

## Added 1 December, on the owner's word about lane A (it outranks the text above where they differ)

Read the state file's section "The owner on what the genetics and chemistry field was meant to be". Lane A read the
software that genetics and chemistry laboratories run their computations with; he meant the fields themselves. He
ruled that this is judged by its result. So your hypothesis carries a short section, in plain words, "What each field
gave": for each of the three field files, the ideas the chosen design takes from it, which of them carry the expected
gain, and what the field did not give. Do not inflate lane A's share to justify the reading that was done; if it is
thin, say so, because that is what tells him whether to re-evaluate. Also read lane A's one open question yourself
(`arch/LANE-A-STATE.md`: workers that keep their state between tasks) from the systems' own concepts documents.

## Added 1 December: two more fields (it outranks the text above where they differ)

There are five field files, not three: `arch/LANE-E.md` (how genetics and the cell do massive parallel work) and
`arch/LANE-F.md` (chemistry and chemical engineering) were added on the owner's word; he judges these the more likely
source of ideas that give a breakthrough. Read both in full, and their kept teaching texts, before you weigh any
architecture. The section "What each field gave" covers all five.

## Added 1 December, state of the field files when you start (check `arch/` for what exists)

- `LANE-B-STATE.md` lists design documents and pages that were fetched and not read (in the B folder of the texts):
  read from them yourself whatever a choice of yours leans on; they are not summarised in the lane file.
- The chemistry field (`LANE-F.md`) may be missing or narrow: its first session was stopped by the model's safety
  check before it wrote anything. Use only what exists; do not fetch or write about methods for making compounds or
  altering genetic material; if a safety check stops a response of yours, do not retry or reword it, write down what
  you have and end.

## Added 1 December, on the owner's word about this session (it outranks everything above where they differ)

The owner, verbatim: "this is a lot of context to process since there are so many subsessions with so much work and
research. I would recommend starting that design session in Fable, and it should be fine-tuned in such a way that it
is able to accurately process and utilize all that information. It should, I think, even that session itself should be
educated on how to engineer a good, efficient pipeline for production."

So this session runs on Fable (kind analyse; the route was opened on his approve: of this day), with a limit of
48 M tokens (expected about 42 M).

[A working method the top session wrote from no material stood here (the questions under step 0, the kinds of source,
the ledger of step 1, the order of reading, the sentence on stocks and flows). Withdrawn on the owner's word in the
next section: see KIT-ARCH-CURRENT.md, section 3, item 8; the method in force is section 3 of the notes file.]

**Step 2. Chemistry is read before anything is chosen.** `arch/LANE-F.md` is being written by a session the owner
restarted. If it does not exist when you have finished the other four fields, write `arch/DESIGN-STATE.md` (done,
remaining), end your turn and say you are waiting for it; the top session will tell you when it lands. Choose nothing
before it is read.

**Step 3. Then the brief above**: limits of the problem against limits of an architecture; at least three candidate
architectures of different kinds as pipelines; the choice by reasoning; the hypothesis. [A sentence tying this step
to the withdrawn ledger stood here: item 8.]

Fable's window is large, not free: read a text once, write to your notes as you go, and do not re-read what your
notes already hold.

## Added 1 December, the owner's correction of the addition just above (it outranks that addition)

The owner, verbatim: "Don't just add it yourself, the engineering and working method, unless you actually have gone
through learning material on this. So, like, because if you feed that into it, if you're already running Fable and
you're Fable as well, it's like me talking to myself since it's the same model. So, yeah, I think you should give it
the task to first go through actual learning materials on like proper production pipeline engineering and analysis
with so many and so much information and mixed fields, and then it moves onward to actually implement those with the
information tools, all of that which it has."

So: **the working method in the addition above was the top session's own invention, read from no material.** That is
the list of questions under step 0, the kinds of source named there, the ledger of step 1, the order of reading and
the sentence on stocks, flows and loops. None of it has any standing. Do not adopt a part of it because it is written
there; if what you learn leads you to something like it, it stands on what you learned, with the place named.

What stays in force: you run on Fable with the limit named; nothing is chosen before the chemistry file is read (his
ruling on waiting); the hard rules of the common brief; the deliverable and the form of the hypothesis.

**Your first task, before any field file**: go through actual learning material, end to end, on two things:
1. how a production pipeline is properly engineered;
2. how to analyse and put to use a very large body of information drawn from mixed fields.
Teaching material: courses, textbooks, practitioners' guides, from the fields that do each of these for a living. You
find it yourself; keep the texts under `research-runs/kit-arch-2026-12-01/D/` with a manifest; write what you learned
in your notes file as rules, each with the place it comes from. **Then choose your own working method from what you
learned**, say which rule each part of it rests on, and move on to carry it out with the field files, the teaching
texts and the tools you have. Where the material contradicts anything in this brief about how to work, the material
wins; say where.

## Added 1 December, the owner's bar for the learning material (it outranks everything above where they differ)

The owner, verbatim: "Just to be sure and confirm, that session will first of all look into how the production
pipeline is properly engineered, how to analyze and make use of a very large body of information from mixed fields
for that production pipeline and engineer it, etc., etc. Then it will use what it has learned to actually implement
that learning. And the material that it has gone through is good quality and intensive enough and not too simple,
such that the materials level should justify the scope of this and not be under scope, so that the session actually
has a very good learning bank to get through it, to get the job done properly."

This is his bar, not a method: the level and the amount of your learning material must match the scope of the job.
Introductory overviews, short articles and summaries are under scope. So that he can see the bar was met, your notes
file lists every learning source with what it is, its level and how much of it you read, and says plainly whether
this bank is enough for a job of this scope and what is still missing. If material of that level cannot be reached
in the open, say so before you move on; do not go on from a thin bank.

The chemistry field file now exists: `research-tree/build/units/kit-speed/arch/LANE-F.md` (71 KB; 16 principles, 5
pipelines, 14 candidate nodes; 17 teaching texts read end to end).

## Added 1 December: the learning is finished; this is where the design session starts (it outranks the working order above)

The learning step took three sessions (each filled its window on reading) and is closed:
`research-tree/build/units/kit-speed/arch/DESIGN-LEARN-STATE.md` says what is complete. Its product is
`docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md`: the learning bank with every source, its level and how
much was read (section 1; 1.4 says what the bank is and is not enough for), 98 rules each with its place (section 2),
and **the working method fixed from those rules (section 3)**. The texts, and the course's graph slides as pictures
with an index, are under `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\D\`.

You are the session that designs. You did not read the learning material yourself and one window cannot hold it with
the five fields (measured: `arch/DESIGN-STATE.md`, "For the successor"). So: read the notes file in full; **work by
its section 3**, not by anything in this brief about how to work; where a choice of yours leans on a rule, open the
rule's place in the source and read it there before the choice stands; say in the hypothesis which rules were
re-opened at their source and which were taken from the notes. Things the learning sessions read and did not make
into rules are kept only in `arch/DESIGN-LEARN-NEXT-STATE.md` sections 3 and 4: read them. The bank is complete for
designing the architecture as a reasoned hypothesis and saying what would refute it, not for computing its numbers;
one gap is open (work sent back after a check is analysed in no text read): a claim about it is reasoning to be
tested, and is marked so.

Then the five field files under `research-tree/build/units/kit-speed/arch/` (`LANE-A.md`, `-B.md`, `-C.md`, `-E.md`,
`-F.md`; all complete), and the deliverable of this brief: the limits of the problem against the limits of an
architecture, candidate architectures of different kinds as pipelines of nodes that cover each other's weaknesses, one
chosen by reasoning, written as `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` in the gate's form,
with "What each field gave" and the diagram. Watch your window (the line fell near 610 K for the sessions before you;
their estimates of their own window ran low by nearly half): write the hypothesis as you go, and if you near the line
write `arch/DESIGN-STATE-2.md` (done, remaining, pending writes with their full text) and say a successor is needed.
