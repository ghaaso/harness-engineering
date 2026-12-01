# Brief E and F: how genetics and chemistry themselves do massive parallel work (kit architecture round)

Two sessions, kind analyse, Opus; each takes one part named in its start message. Read
`research-tree/build/briefs/KIT-ARCH-COMMON.md` first (its section 6 governs: teaching material first and mainly); it
holds the owner's words, which outrank this brief.

token limit 15 M each (expected about 13 M, basis hc1-0110)

Deliverable: `research-tree/build/units/kit-speed/arch/LANE-E.md` (part E) and `arch/LANE-F.md` (part F)

## The owner's words for these two fields (verbatim; in full in the state file's last sections)

"The genetics and chemistry workflow engines, it basically analyze the softwares they use instead of the genetic and
chemistry actual engines themselves ... I don't think the main intention here was to research what software they use
and how the software operates." Then: "evaluate whether genetics and chemistry doing massive parallel work is worth
studying more than AI research harnesses that are published for genetic engineering and chemistry. I think the first
one is more suitable for us to get ideas that we can test that would provide us breakthroughs." And his principle for
the design: "build pipelines where different architectures, different nodes in the pipeline make up for each other's
trade-offs, such that if something struggles with one specific thing, another node behind it will fix that before it
reaches that node."

So the subject is the fields themselves: how living cells and genetic methods, and how chemical synthesis and chemical
plants, get a very large amount of work done at once and get it right. Not the software these laboratories run (lane A
read that), and not AI tools built for these fields.

## What the kit's problem is, in terms these fields can answer

Many workers must produce one coherent thing (a change to a codebase) fast and correctly. The estimates say the present
design is capped by the shape of the work, not by scheduling: (1) the work starts in one place, with one worker alone,
before anything can be handed out; (2) the smallest piece handed out is a whole file, and a job cannot finish before
its largest piece; (3) errors are found late and redone; (4) joining the pieces is a single step at the end. Nothing
here has been built or run; counted facts are in `units/kit-speed/MEASUREMENTS.md` (counts 13 to 15) and
`units/kit-speed/start/ceiling.txt`. Read them so you know what a mechanism would have to change.

## Read (teaching material: textbook chapters and course notes, end to end; find open copies)

- **Part E, genetics and the cell.** A cell biology or molecular biology textbook's chapters, and a university
  course's notes, on: how DNA is copied (many starting points at once, the rule that each stretch is copied once and
  only once, the two strands copied differently, short fragments made and joined); how accuracy is reached in layers
  (selection, proofreading, repair after the fact, and what each layer costs in time and energy; kinetic proofreading);
  making protein (many machines on one template at once; the next stage starting before the previous one has
  finished; what happens to faulty products: repaired or destroyed); checkpoints that hold the next phase until checks
  pass; control without a central controller (feedback inhibition of a pathway by its end product, the rate-limiting
  step, cascades that amplify, compartments that keep reactions apart, hand-over of an intermediate from one enzyme to
  the next); producing many variants at once and keeping what works (the immune system's selection; evolution). Then
  the methods of genetic engineering as engineering: breaking a genome into many overlapping fragments read at once
  and assembled by their overlaps; many samples pooled and told apart by labels; standard parts with agreed joins
  assembled in one step; long DNA built from short pieces with error correction; pooled screens.
- **Part F, chemistry and chemical engineering.** An organic chemistry textbook's chapters and a course's notes on
  planning a synthesis: working backwards from the target by disconnections, how the place to cut is chosen, linear
  against convergent synthesis and why the longest linear sequence sets time and yield, protecting groups and parts
  that do not interfere with each other, one-pot and cascade reactions, synthesis on a solid support, making many
  compounds at once (parallel and split-and-pool synthesis); catalysis and the rate-determining step. Then a chemical
  engineering text or course on process design: reactors in series and in parallel, recycle of what did not react,
  separation behind a reactor (a later unit making up for an earlier unit's imperfect result), the order in which a
  process is designed, bottlenecks and how they are removed, batch against continuous flow, control loops.

## What to bring back (the common form, section 6: what governs first)

1. **What governs**: the field's principles of fast, parallel, correct production, in the field's own terms with the
   place in the text, each with what it rules out or forces. For example, as questions to answer from the texts, not
   as answers: how many places can work start at once, and what must exist for that to be safe; what sets the time of
   the whole when parts are made side by side; where accuracy is bought and at what price; when a faulty product is
   repaired and when it is thrown away and made again; what keeps parallel work from interfering.
2. **The pipelines**: for each major process, its stages, what each stage is weak at, and which later stage makes up
   for it (the owner's principle; give the actual pairings, with error rates or yields where the text gives them as
   properties of the mechanism).
3. **The mapping to the kit, mechanism by mechanism**: what in a coding job done by model sessions would play each
   role (the origin, the fragment, the join, the proofreader, the repair, the label, the protecting group, the
   recycle); what the mechanism needs in order to work; **which of its assumptions fails for sessions** (molecules are
   cheap, identical and without memory; a cell wastes freely; chemistry has no shared text that two workers edit); and
   so whether it carries over, carries over changed, or does not. An analogy that cannot be made into something a
   session can do is said to be one and dropped.
4. **Candidate nodes and patterns for the kit's pipeline**, each with how it would change the shape of a job (where
   work starts, how small a piece is, where errors are caught, how pieces are joined), what it would cost, and what
   would have to be measured to know if it works.
5. Ledger, kept teaching texts (listed first, for the design session to read itself), not read.
No design of the whole kit, no simulation, no run, no build.
