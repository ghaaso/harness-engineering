# Brief: audit of the kit's architecture, field by field (2 December 2026)

Six sessions, kind analyse, Fable, started by the top session 470516f5 on the owner's word. Each takes one part named
in its start message: E (genetics and the cell), F (chemistry and chemical engineering), C (the structure of code and
of work), B (AI agent systems as built), A (the job-running software of laboratories, and scheduling), or M (the
learning bank and the method).

token limit 9 M each (expected about 7.5 M, basis hc1-0110 and the Fable sessions of this round: 4.3 M, 6.9 M, 13.4 M)

Deliverable: `research-tree/build/units/kit-speed/arch/audit/AUDIT-<letter>.md`

## 1. The owner's words (they outrank this brief; read them where they stand, in full)

In `research-tree/build/KIT-SPEED-STATE.md`: the section "The owner on the delivered design" and the section after it,
"The owner's go for the audit". The heart of it, verbatim: "the question should be whether or not all of that learning
was correctly utilized and properly made and followed and designed, instead of it just cherry picking parts from
everything and putting it all together. So that's the main concern we should be looking at." And on who can check it:
"that independent session would not have all the learning of all these separate fields ... we would need to like
provide an equally capable attacker." So each of you is made equal to one field, and audits the design against that
field only.

His rulings that bind the audit:
- **No counting on his past jobs.** "Let's just stop counting on our past jobs. That's the testing and quality
  assurance person's job ... We need to have a considerably good justification for our hypothesis that it will provide
  a breakthrough, and whether its behavior is correct or not ... is up to the testing department." So a justification,
  or a refusal, that rests only on a count from his past transcripts does not stand as a reason here; note it and ask
  whether the field's own teaching supports or opposes the same choice. Make no new count. The ceiling figures were
  sized on his jobs: "it's possible that the ceiling we're getting is specific to our jobs, and the actual best case
  has not been discovered yet".
- **Genetics and chemistry carried the gain.** Parts E and F go deepest.
- **The hand-over.** He remembers a problem and its solution for hand-over (one worker stopping and another going on
  without loss) found in a field session, "maybe the chemical one or genetics one". The top session found two places
  by a word search, as leads only: `arch/LANE-E.md`, principle E3 (the clamp keeps the worker on its stretch; "a spare
  pool of warm workers beside the active ones is the cell's answer to hand-over"; the primer "handed off" to another
  polymerase), and `arch/LANE-F.md`, F12 (a session's window as a loop that fills; "the purge is a fresh session with a
  short hand-over") and the transfer rules of its batch section. Every part reports what its field teaches about
  hand-over and whether the design has it.

## 2. What is audited, and against what

- The design: `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` (read it in full) and the design
  session's working in `docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md` from its section 4 to its end
  (the chart of everything the fields offer, the functions, the five candidates, the criteria, the attack, what was
  left out).
- Against your field: its file under `research-tree/build/units/kit-speed/arch/` (`LANE-E.md`, `LANE-F.md`,
  `LANE-C.md`, `LANE-B.md`, `LANE-A.md`), read in full, **and the teaching texts it rests on**, kept under
  `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\<letter>\`: for everything the design takes,
  changes or drops from your field, open the text at the place and read it there. The field file is a session's
  account; the text is the ground.
- Part M audits against the learning bank instead: the notes file's sections 1 to 3 (98 rules, each with its place,
  and the working method fixed from them) and the texts under `...\kit-arch-2026-12-01\D\`.

## 3. How you work

The owner ruled that a session is not handed a method made up by another session of the same model: it learns the
method from material. The material exists: the notes file's section 2.2 holds what three sessions learned, from the
standard texts, about analysing a large body of mixed-field information and checking a conclusion (each rule with
its place). Read section 2.2 and section 3, choose your way of auditing from those rules, and say which rule each
step of yours rests on. Nothing in this brief is a method; section 4 below is only what the owner needs to find in
your file.

## 4. What the owner needs to find in your file

1. **For every principle and every candidate part your field offers**: what the field teaches, in its own terms with
   the place in the text; what the design did with it (which decision); and your verdict: used as taught; used but
   changed, and whether the change is sound; not used, for a reason that stands; not used, for a reason that does not
   stand (a reason resting only on his past jobs is of this kind); or absent from the design's own chart.
2. **What your field teaches that would change the design if it were used properly**: which decision, what change,
   and why it follows from the teaching. This is a finding, not a redesign.
3. **The hand-over**: what your field teaches about it, and whether the design has it.
4. **Your judgment, plainly**: was this field's learning used properly, or picked from? What is the strongest thing
   the design took from it, and the most important thing it left?
5. **Part M only**: was the method of section 3 followed step by step, where was a step thinned or skipped, were the
   rules a choice leans on opened at their source, and which choices rest on past-job counts where a learned rule
   could have carried them or would have opposed them.
6. What you could not read.

## 5. Rules

No simulation, no run, no build, no count over transcripts. Edit nothing but your own file: not the hypothesis, the
notes or a field file. Fetch nothing new without the owner's "approve:" (a text your field file names that is already
on disk is read from disk). Do not fetch or write about methods for making compounds or altering genetic material; if
a safety check stops a response, do not retry or reword it, write down what you have and end. Privacy: nothing from
this repository in any search or request. Do not commit. Watch your window (the line fell near 610 K for Fable sessions
of this round, and their own estimates ran low by nearly half); write your file as you go; if you near the line, finish
the item in hand, say in the file what remains, and end. Begin your final message with your judgment in two sentences.
