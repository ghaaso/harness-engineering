# How the fields are combined: the method, as learned (refuter session b4b0f003, 2026-12-02)

No method was handed to me. This file says what I read, what I took from each place, and how the field files and the
refutation are worked by it.

## 1. The material, its scope, and what I read of it

The texts are those of the kit architecture round, in
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\D\text\` (manifest: `..\MANIFEST.md`; another
session's rules drawn from them: `docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md`, sections 1.2, 2.2
and 3). They are there. **Scope test** against this task (combine database engineering with eight fields of natural
science into a judgment of a design): the bank holds a rigorous survey of when an idea may be carried from one field
to another (wider than the task: every kind of argument by analogy), the practitioners' steps for carrying a
biological mechanism into a design, a synthesis method whose unit is the mechanism, and texts on judging from mixed
evidence and on defining and evaluating a design. Together that is as wide as the task. One gap: nothing in the bank
teaches the review of a finished design as a discipline of its own; I judge by the transfer test below and by the
design's own stated purpose.

| text | what it is | what I read myself |
|---|---|---|
| Bartha, "Analogy and Analogical Reasoning", Stanford Encyclopedia of Philosophy (`R-sep.1.txt`, `R-sep.2.txt`) | the reference survey | sections 1, 2 and 3 whole (to 3.6.2), and 4.1; not 4.2 to 5 |
| Biomimicry Institute, Toolbox: "Biologize", "Abstract", "Evaluate" | practitioners' pages | the three pages whole; not "Define", "Emulate", "Process" |
| Wong and others, Realist Synthesis: RAMESES Training Materials | training text of a synthesis by mechanism | 2.1 (mechanism), the passage on middle-range theory in 2.2, and 7.1 (the logic of analysis) with the head of table 5; not the rest |
| Heuer; the Tradecraft Primer; the NASA handbook sections; Gale; Ulrich | judging from mixed evidence; design | **not opened by me.** Where I use a rule from them it is taken from the notes file's section 2.2 (another session's reading) and marked "notes A-number" |

## 2. What I took, with its place

1. **Likeness between fields proves nothing; it gives a reason to look.** "Nobody has ever formulated an acceptable
   rule ... for valid analogical inferences"; a rule that counts likenesses "justifies too much", because "not every
   similarity increases the probability of the conclusion and not every difference decreases it" (the swans and the
   line segments). What a good analogy gives is that an idea has "sufficient initial grounds for taking \(p\)
   seriously, i.e., for further investigation". (SEP 2.3, 2.4.) So nothing in the field files shows the first design
   wrong, and nothing in them shows a replacement right. They show functions served in a field by a mechanism, and
   the refutation says where the design leaves that function unserved or serves it by a weaker one: worth
   investigating, no more.
2. **The test of a transfer is inside the source field.** "Prior association": state the connection, in the source,
   between what is alike and the result one wants to carry; it "determines which features of the source are
   critical". "Potential for generalization": "there must be no critical disanalogy between the domains". (SEP 3.5.2.)
   The fluid picture of heat was dropped when heat turned out not to be conserved, "because conservation was so
   central to the theory of fluid flow"; and what counts as essential "should vary with the analogical argument"
   (SEP 3.3.3). A cause that works against the result weakens a transfer even when the structures match better (life
   in frozen lakes and on a frozen planet: "there is no short-cut via syntax", SEP 3.4). A richer structural match is
   "at best a fallible marker".
3. **The strongest transfer is the one that can be put as a determination.** If it is known that an outcome is fixed
   by a set of factors, and source and target agree on those factors, the conclusion follows; the work then lies in
   showing the determination holds (SEP 4.1). Two systems under laws of the same form (current in a wire, fluid in a
   pipe) are a formal analogy (SEP 3.3.1). Used here for cost formulas: where a field's optimum follows from a cost
   function, the question for sessions is whether the same cost terms exist, not whether sessions "resemble" the
   field.
4. **Function first, then the mechanism restated without the field's words, true to the source, and stopping before
   a design.** Ask "How does nature ...?" for a function in a context; "flip the question" to widen it. Restate the
   strategy "without using biological terms but staying true to the science"; the restatement "is not a statement
   about your design or solution; it's a launching pad"; "don't jump to conclusions about what your design will be".
   Check the original where a summary was read. (Biomimicry: Biologize tips 1, 4; Abstract tips 1, 4, the hint.)
5. **The unit is the mechanism in its context, not the activity.** "In this context, that mechanism generates this
   outcome." Mechanisms "are not 'visible', but must be inferred"; "a mechanism is not inherent to the intervention,
   but is a function of the participants and the context"; the named commonest fault is that "activities or
   strategies are confused with mechanisms". Evidence is aligned "against the element of ... theory to which" it
   refers, asking: support, disprove, amend? Findings that conflict are first reconciled by the difference of context
   ("this mechanism in context A, that one in context B"). State a mechanism at middle range: "close enough to the
   data" to be tested, "abstracted enough to apply to other situations". (RAMESES 2.1, 2.2, 7.1, table 5.)
6. **Whose limit.** Before a limit is accepted, ask whether it is the problem's, the platform's or the design's own
   (`harness-kit-v2/ARCHITECTURE.md` 13.3, C3; the brief).

## 3. How the files are worked by it

- **Every field file** (the database one and the eight) lists mechanisms, each with: the function it serves there;
  how it works, which is the prior association; what it **rests on**, which are the critical features a transfer
  must check; what it **cannot** do, with the field's own counterexample; and the place in the text. The eight
  science files add, per mechanism, a restatement without the field's words and one line "for sessions, this needs":
  the features that would have to hold on the session side. That line is a question for the designer, not an answer.
- **The first design is itself a transfer** (from B-tree engineering to session windows) and is judged by the same
  test: for each thing it carries over, is the prior association in the database field stated, and is a critical
  feature missing on the session side?
- **The design's acts are activities.** For each of the owner's outcomes (fewer hallucinations, fewer tokens, never
  compacting) the refutation asks which mechanism is supposed to produce it in a session, and whether the session
  context sets that mechanism off.
- **Each point of the refutation says whose limit it is** and names the place in the hypothesis and the passage it
  rests on.

## 4. Narrowings, recorded (notes A20)

- The window was at 372 K after the database material alone (the distributed slides are thousands of short lines).
  So the method texts were read at the passages above, not whole, and the design was read **before** the eight
  fields, so that each field's text could be read at the passages that bear on it. The risk of that order is that
  the fields get read through the design's frame; against it, each field file is written from the field's own
  function first.
- The eight fields are read at chosen passages of the texts fetched (about 50 KB a field), listed per file.
- I do not rank the eight fields against each other and I design nothing.
