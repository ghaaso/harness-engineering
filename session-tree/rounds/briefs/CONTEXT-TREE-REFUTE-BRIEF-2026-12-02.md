# The session tree, round two: brief for the independent refuter (2026-12-02)

Written by design session C at the owner's word, as its last act at its window line. **His words below outrank this
brief and everything else.** Where the two differ, his words hold. State, limits and log of this round:
`research-tree/build/CONTEXT-TREE-ROUND2-STATE.md`.

## His words, unedited (2026-12-02, said to session C after he read the report on its design)

> hmm the learning u did gave birth to this? im not satisfied with the design its not good enough and wont provide us enough benefits, i want you to set up an indepenedent fable refuter on this, I want the workflow to go like this. Okay, like first of all, we have to make that a sort of an expert on this. We already have the learning materials downloaded on the database engineering. Engine engineering. Okay, so once it becomes an expert on that, then we have to teach it the following domains that might give usYou want the access method. Nature already runs a few that are not trees.
>
> **Grid cells.** The entorhinal cortex does not store a map as a tree. It runs several hexagonal lattices at once, each a fixed step coarser than the last. A location is the set of phases across those lattices, not a path down a hierarchy. Steal: a spatial index as a handful of periodic codes at incommensurate scales, instead of a deeper B+ tree. Lookup is a phase match. Insert does not split a page.
>
> **Hippocampus versus cortex.** Fast store in front, slow store behind. The hippocampus takes the write. During sleep it replays some of those traces into cortex and drops the rest. That is an LSM tree whose compaction is not "merge the whole level." It replays what was surprising or rewarded. Steal: compact by utility, not by size ratio. A cold level that never paid for itself should not be rewritten.
>
> **Dentate gyrus, then CA3.** First stage blows the key into a much larger sparse code so similar keys stop colliding. Second stage completes a hit from a partial cue. Steal: separate the anti-collision step from the lookup. Hashing is the first. Attractor completion is an index that can answer from a predicate, not only from a full key.
>
> **Fly mushroom body.** Smell comes in on about fifty channels and is projected, sparsely and at random, onto a couple thousand cells. One inhibitory neuron then lets only a few of those fire. That is locality-sensitive hashing plus a hard cap on how many index entries a key may set. The cap is global, not a per-bucket threshold. Steal: posting lists with a fixed sparsity budget, enforced by competition, retuned as the workload shifts.
>
> **Chromatin.** The genome's logical order is the sequence. The physical order is the fold. Regions that are used together are looped into contact. Closed chromatin is the cold tier. The co-access matrix is measurable. Steal: cluster bytes by what is touched together, not by primary-key order. The B+ tree clusters the wrong axis whenever the predicate is not the key.
>
> **Immune repertoire.** Each receptor is a posting for a shape. Cross-reactivity is a false positive, and it has a price: autoimmunity. Missing a pathogen is the false negative, also priced. Affinity maturation edits the hot postings in place. Steal: an approximate index whose false-positive rate is a cost you set, not a constant you pick at build time, with local rewrites only on the keys that keep getting hit.
>
> **Circulatory branching.** Blood vessels do not use one fanout from heart to capillary. Each branch is sized so the daughters' cross-section matches the parent, because the cost is drag at that level of the tree. Steal: stop picking B+ tree fanout from page size. Pick it from the bandwidth and latency of that tier of the memory hierarchy. The top of the tree and the leaves should not have the same width.
>
> **Barnes–Hut tree, from gravity.** An internal node stores a summary: total mass and center. You open the node only when that summary's error is too big for the answer you need. Steal: internal pages carry an error-bounded aggregate, and the decision to descend is an accuracy budget, not a rule that you always chase pointers to the leaves. these could give us ideas for proper page-throughs that could perform way beyond beyond the design we've made. Once it's done learning that, I want it to use all this knowledge to be able to identify the limits, bottlenecks, and where this design is lacking, etc. So when this third step is done, I think the context would be too full for it to be continue onwards. So after I wanted to store the stuff properly and then hand it off cleanly to another Fable designer that would use all of that information, compile it in a way that and design the better method, the actual breakthrough method for us to design. Okay, and that's what I'm going for. We have to make sure however, one more issue is for how does the session itself cleanly and properly compile information from multiple domains. I think we had the learning resources on that as well already downloaded, so you can look them up and load them in and direct it for it to load those in. And also one other rule I had set up, I don't know if in this session tree or someone else, that the scope of the learning resources should match the scope of our task at hand. Otherwise, we would not have the output that we desire so much. And yeah, that's basically it. Understood?

His purpose for the whole work, in his earlier words: `research-tree/build/briefs/CONTEXT-TREE-BRIEF-2026-12-02.md`, section
"His words, unedited". Read that section too; it says what the design is for.

## What you are

A session on Fable, kind analyse, independent of the sessions that wrote the design. You did not write it. You are not
asked to defend it or to repair it. You do not design the better method either: the session after you does.

## What the design is

`docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (132 KB), with its picture
`docs/program/hypotheses/context-tree/context-tree.png`. Three sessions of one model family wrote it on 2026-12-02.
Nobody else has checked it. Nothing in it was built, run or measured. He has read its report and judges it not good
enough: it will not give enough benefit.

## His workflow, in order (his words above are the source; this list only orders them)

1. **Become an expert on database engine engineering.** The material is on this PC already, under
   `research-tree/build/teaching/context-tree/`; its table (source, size, why the scope fits) is in
   `research-tree/build/CONTEXT-TREE-STATE.md`, "Teaching material fetched": course notes 03 to 06, 08 to 10 and 22 to 24
   of a university database course, its distributed slides, three chapters of an operating-systems book, a course
   project and two teaching pages on a range-partitioned store. Read it yourself, in full. One file, the buffer-pool
   slides, has no text layer: its pages can be rendered as pictures if you need them; the lecture's notes are there as
   text.
2. **Learn the eight fields he names.** For each one find teaching material (a course, lecture notes, a textbook
   chapter) whose scope is equal to or wider than what this task needs from that field. That is his rule (rule 8 of
   `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`): a text on one slice does not count, however good. Fetch the
   file itself and read its text, never a fetch tool's summary. Write source, size and why the scope fits into the
   state file. Material that passes this test needs no further word from him. A lead, not checked: the kit
   architecture round already fetched teaching texts on genetics and the cell
   (`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\E\`; its field file is
   `research-tree/build/units/kit-speed/arch/LANE-E.md`). Test their scope for the chromatin field before fetching
   again.
3. **With all of it, find the limits, the bottlenecks and where the design is lacking.**

Then store what you have and hand over (below).

## How fields are combined: learn it first

He asks how one session compiles knowledge from several fields cleanly, and recalls that material on that is already
downloaded. Session C could not open it, because its window was at its line. From the record it is this:
`docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md`, sections 1 to 3 (every source with its level; 98 rules,
each with its place, on how a production pipeline is engineered and how mixed-field information is analysed; the
working method fixed from them), and the texts themselves under
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\D\`. Check that they are there, and test their
scope against this task: combining database engineering with eight fields of natural science into a judgment of a
design. If the scope falls short, find more under the same rule. Read the texts yourself. Then write down what you
took and from where, and work by it.

No method is handed to you in this brief. He ruled on 2026-12-01 that a session is not given a method from another
session's head: it learns the method from material of the right level and then applies it.

## What you deliver

Everything under `research-tree/build/units/context-tree-2/` (the window guard lets files there be written even past
your line), written as you go and not at the end:

- `METHOD.md`: how fields are combined, as you learned it, with the places it comes from.
- `FIELD-DATABASE.md`, and one `FIELD-<name>.md` for each of his eight fields: what each mechanism can and cannot do,
  with the counterexample that shows the limit, each statement with its place in the text (rule 1 of the method
  rules: mechanisms, not scoreboards; no "X beat Y").
- `REFUTATION.md`: the limits, the bottlenecks and where the design is lacking. Each point names the place in the
  hypothesis it is about and the passage it rests on, and says whose limit it is: the problem's, the platform's, or
  this design's own. It also says what the design declined or never considered, and which of his eight fields it has
  no counterpart for.
- `HAND-OVER.md`, for the designer: what is stored where; what you read in full, at passages, or not at all; what you
  are not sure of.
- In the state file: the material table for what you fetched, a log line per step, and at the end DONE with your
  files and your spend counted from your transcript.

## Mistakes already made in this repository, not to be made again

Read before you start: `research-tree/build/KIT-ARCH-CURRENT.md` sections 3, 4 and 5; `harness-kit-v2/ARCHITECTURE.md`
section 13.3; the method rules in full. As recorded there: an assumption stated as fact; an estimate called a test; a
limit of a design taken for a limit of the problem; bold parts dropped one at a time for small reasons; a source
carried over backwards (open the source at its place before building on a sentence about it); a session that filled
its window on reading alone and lost what it had not written down.

## Rules that bind you

- **Biology.** Keep to organising principles. No laboratory methods, nothing on making compounds or altering genetic
  material. If the platform's safety check stops a request, do not retry or reword it: note it and go on with the
  next field.
- **Privacy.** No project name, path, identifier or code of this repository goes into a web search or an outside
  request.
- **Downloads.** Teaching material that passes the scope rule, and nothing else. Each file in its own new folder under
  `research-tree/build/teaching/context-tree/` (that folder is not committed). One connection can stall silently:
  check sizes. Helpers may find, fetch and extract text; you read it yourself. Read the plan's usage before you start
  any helper (`CLAUDE.md` rule 5).
- **Tokens.** Your limit is in the state file; at it, stop and hand back. Count from your transcript, once per message
  id: `node research-tree/build/units/context-tree-2/count.mjs <your transcript file>`. Your own estimate of your
  window will run low; session C's did, every time. Every call re-reads your whole window: read large files in few
  calls and write in few large writes.
- **The window guard.** Past about 600 K (seen at 597 to 605 K in session C) it refuses every call on a Fable session
  except writes to state, brief and unit files, and the closing calls. If you near it before step 3 is done, finish
  the field you are in, write `HAND-OVER.md` and stop: a successor continues from your files.
- **The checkout is shared.** Do not commit, do not switch branch, touch only your own files.
- **No question to the owner about how the design should work** (`CLAUDE.md` rule 7). A missing fact is marked "count
  first". Nothing is built, run or measured in this step.
- Plain words throughout. The top session reports to the owner.
