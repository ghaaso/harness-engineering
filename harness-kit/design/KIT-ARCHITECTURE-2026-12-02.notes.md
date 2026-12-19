# Notes of the design session: the kit's architecture (session D, Fable, 1 to 2 December 2026)

Working notes behind `KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` (not written yet). Briefs:
`research-tree/build/briefs/KIT-ARCH-COMMON.md`, `KIT-ARCH-DESIGN.md` (its last three sections govern: the owner's
correction on method, and his bar for the learning material). State: `research-tree/build/units/kit-speed/arch/DESIGN-STATE.md`.

**Where this file stands since the finishing session (62b14e44, Fable, 1 December 2026): the learning step is
finished.** The eleven writes the successor could not place are applied. The two course files the owner approved
(assembly and disassembly systems; loops) are fetched and read. Every lecture slide that carries a graph or a
drawing was rendered as a picture and looked at by this session (210 pages on 38 sheets; what each shows and the
rule it bears on: `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\D\sheets\INDEX.md`). The rest
of Ulrich's chapter 6 is read. The rules that rested on unseen curves are checked: three corrected, the others
confirmed (note at the head of section 2). New rules P65 to P72. 1.4 says what the bank covers and what is still
missing. Section 3 is changed in three parts and says where. No field file was opened and no architecture chosen.

**The successor's status, superseded where the paragraph above differs (ae6b640c, Fable, 1 December 2026): the learning bank is
completed (1.4 says what it covers, how it was read and what is still missing); the rules are extended to P64 and
A26 and corrected (the note at the head of section 2); the working method is fixed (section 3). No field file was
opened and no architecture chosen: that is the next session's work, under section 3.**

**The first session's status, superseded: part 1 (the learning bank) is incomplete and says so. Nothing has been chosen. No field
file has been opened.** The owner's order: learning material first, at a level that matches the job; no going on
from a thin bank.

## 1. The learning bank

Texts are kept in `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\D\` (`raw/` as fetched,
`text/` as read, `MANIFEST.md`). "Read" means read by this session itself, in its own window.

### 1.1 How a production pipeline is engineered

| id | source | what it is | level | read |
|---|---|---|---|---|
| SRE-W | Google, Site Reliability Workbook, ch. 13 "Data Processing Pipelines" | practitioners' guide by the people who run Google's and Spotify's pipelines | professional | whole chapter, with the Spotify case |
| SRE-B | Google, Site Reliability Engineering, ch. 25 "Data Processing Pipelines" | the same field's account of what breaks periodic pipelines and of the Workflow system | professional | whole chapter |
| LLVM | Lattner, "LLVM", The Architecture of Open Source Applications vol. 1 | the designer's own account of a compiler built as a pipeline of passes | professional, design account | whole chapter |
| RML | Zinkevich, "Rules of Machine Learning" (Google) | 43 rules for building and growing a learned pipeline in production | professional | all 43 rules |
| OTP | Erlang/OTP system documentation: design principles, supervisor behaviour | a system's own design document for containing and restarting failed workers | professional | both pages whole |
| MEAD | Meadows, "Leverage Points: Places to Intervene in a System" | essay by a system-dynamics teacher: stocks, flows, delays, feedback | essay (short; counted as supplement) | whole |
| TOC | Theory of Constraints, a practitioner's summary page | five focusing steps, drum-buffer-rope | introductory (below the bar; supplement only) | whole |
| TPS | Toyota, "Toyota Production System" (company page) | the two pillars: stop on abnormality, make only what the next step takes | introductory (below the bar; supplement only) | whole |

Added by the successor session (read in its own window, 1 December 2026; files and addresses in `MANIFEST.md`):

| id | source | what it is | level | read |
|---|---|---|---|---|
| G-I, G-TL, G-LL, G-QQ, G-C | Gershwin, MIT 2.852 Manufacturing Systems Analysis, lecture notes: introduction; transfer lines; long lines; quality and quantity; real-time control | the slides of a graduate course on how lines of unreliable stages with buffers behave | graduate course | all five whole (44, 166, 92, 53 and 108 slides) as extracted text by the successor; every slide of them that carries a graph or a drawing (111 slides) seen as a picture by the finishing session |
| G-AD, G-L | Gershwin, MIT 2.852, lecture notes: assembly/disassembly systems; loops (added by the finishing session on the owner's word) | the same course on work that forks and joins, and on closed loops with a fixed number of pieces | graduate course | both whole (41 and 46 slides): the text, and every slide as a picture |
| PCSD | Saltzer and Kaashoek, Principles of Computer System Design, ch. 8 "Fault Tolerance" | the MIT textbook chapter on building reliable systems from unreliable parts | university textbook | the whole chapter, 8.1 to 8.8 with sidebars |
| IIR | Manning, Raghavan, Schütze, Introduction to Information Retrieval, ch. 7 | the textbook chapter on a complete search system: cheap selection before costly scoring | university textbook | the whole chapter |
| FBS | Åström and Murray, Feedback Systems, 2nd edition, ch. 1 and 2 | the opening chapters of a standard control textbook: feedback, feedforward, their properties and limits | university textbook | both chapters whole |
| ESL | Hastie, Tibshirani, Friedman, The Elements of Statistical Learning, 2nd edition | the standard textbook's sections on combining models | graduate textbook | 8.7, 8.8, 10.1, 10.2, 10.3 to equation 10.6, 15.1, 15.2, 15.4, and chapter 16 to the start of 16.3.2 |
| STER | Sterman, "System Dynamics: Systems Thinking and Modeling for a Complex World" (MIT working paper, 2002) | a teaching paper by the field's textbook author, with a worked industrial case | teaching paper | whole |

### 1.2 How to analyse and put to use a large body of information from mixed fields

| id | source | what it is | level | read |
|---|---|---|---|---|
| HEU | Heuer, Psychology of Intelligence Analysis (CIA, 1999; 214 pages) | the standard text of the profession that judges from large, mixed, incomplete information | professional textbook | chapters 1 to 10 and 14 of 14 (not read: 11 cause and effect, 12 probabilities, 13 hindsight) |
| PRI | US Government, A Tradecraft Primer: Structured Analytic Techniques (2009) | the field manual: twelve techniques with when and how | professional manual | whole |
| NASA | NASA Systems Engineering Handbook, sections 4.3 (logical decomposition), 4.4 (design solution definition), 6.8 (decision analysis) | the agency's manual for turning requirements into alternative designs and choosing one | professional manual | the three sections whole (of a handbook of about 300 pages) |
| GALE | Gale et al., "Using the framework method for the analysis of qualitative data in multi-disciplinary health research" (2013) | a teaching article: charting many sources into one matrix, for mixed teams | methods tutorial | whole body |
| BIO | Biomimicry Institute, Biomimicry Toolbox: "Biologize", "Abstract", "Evaluate" | the practitioners' steps for carrying a mechanism from biology into a design | short practitioner pages (supplement) | three pages |

Added by the successor session (read in its own window, 1 December 2026):

| id | source | what it is | level | read |
|---|---|---|---|---|
| SEP | Bartha, "Analogy and Analogical Reasoning", Stanford Encyclopedia of Philosophy | the reference survey of when an argument from one field to another holds | rigorous survey, graduate level | the whole body, sections 1 to 5 |
| RAM | Wong, Westhorp, Pawson, Greenhalgh, Realist Synthesis: RAMESES Training Materials (2013) | the training text of a synthesis method that takes the mechanism, not the study, as its unit | professional training material | whole, sections 1 to 9 |
| ULR | Ulrich, Design: Creation of Artifacts in Society (2011) | a university text on design as problem definition, exploration and architecture | university textbook | chapters 1 to 6 whole (the rest of chapter 6 by the finishing session; its exhibits as extracted text, the summary table 6-14 among them); not read: chapters 7 to 9 |

### 1.3 The first session's statement, superseded by 1.4: is the bank enough? Plainly: not yet.

- **Pipeline engineering: under scope.** What is read is strong on how computing pipelines are run and kept correct,
  and on one compiler's pass design. It holds **no textbook-level text** on: how a line of stages is designed around
  its bottleneck, buffers and variability (only an introductory page); fault tolerance as a discipline; a cheap broad
  stage in front of a precise one (cascades); feedback control. Rules on these below rest only on SRE-W, SRE-B, OTP
  and the two introductory pages, and are marked so.
- **Analysis of mixed-field information: adequate for choosing among alternatives, thin for carrying ideas between
  fields.** HEU, PRI and NASA are at the level of the job. For transfer between fields only three short practitioner
  pages are read; no rigorous text on when an analogy holds; no synthesis method centred on mechanisms; no
  engineering-design text on building concepts function by function.
- **Named to close the gap; fetched: none; waiting on the owner's yes to download** (an earlier fetch of these was
  stopped; the list with sizes is in `arch/DESIGN-STATE.md`): MIT 2.852 Manufacturing Systems Analysis lecture notes
  (graduate); Saltzer and Kaashoek, Principles of Computer System Design, ch. 8 fault tolerance (MIT textbook, open
  part); Manning, Raghavan, Schütze, Introduction to Information Retrieval, ch. 7; Åström and Murray, Feedback
  Systems, ch. 1 to 2; Hastie, Tibshirani, Friedman, Elements of Statistical Learning, the sections on combining
  models; Sterman on system dynamics; Stanford Encyclopedia of Philosophy, "Analogy and Analogical Reasoning"; the
  RAMESES training materials on realist synthesis; Ulrich, Design: Creation of Artifacts in Society.
- **Not reachable in the open** (said, not worked around): Hopp and Spearman, Factory Physics, and Hopp, Supply
  Chain Science (the standard line-design texts); Menken and Keestra, An Introduction to Interdisciplinary Research;
  Repko, Interdisciplinary Research; Pahl and Beitz, Engineering Design.

### 1.4 Is the bank enough now? (successor session; brought up to date by the finishing session, 1 December 2026)

**Plainly: yes for designing the architecture as a reasoned hypothesis and saying what would refute it; no for
computing its numbers. The two gaps the successor named are closed. One gap is newly named: work sent back after a
check is drawn in the course and analysed nowhere in the bank.**

- **What it now holds at the level of the job.** Line design from a graduate course (bottleneck, buffers,
  disruptions, quality against quantity, control rules); fault tolerance from a whole textbook chapter; the cheap
  broad stage before the precise one from a whole textbook chapter; feedback and feedforward from the first two
  chapters of a standard textbook; stocks, flows and delays from a teaching paper with a worked case; combining
  stages from the standard statistics textbook; transfer between fields from a rigorous survey; a synthesis method
  built on mechanisms; a design text on problem definition, exploration and what a modular and an integral
  architecture are each good for; and, from the same graduate course, work that forks and joins and closed loops.
  98 rules, each with its place.
- **Limits of how it was read, said so the rules are not over-trusted.** The lecture notes are slides: their
  text, and since the finishing session every graph and drawing seen as a picture. A figure read off a curve is
  read by eye from a picture 520 to 1,100 px wide and is given as "about". The curves are those of the course's
  worked models (two stages exact, long lines approximate, some simulated): direction and mechanism, not figures
  to carry over. The course's book (Gershwin, Manufacturing Systems Engineering) is not open and was
  not read. The feedback chapters are the principles, not the later analysis chapters (stability tests, fundamental
  limits). System dynamics is one paper, not the textbook. P29 rests on one simulation.
- **Closed by the finishing session.** The two gaps the successor named here: the course's notes on assembly and
  disassembly systems and on loops (now P65 to P68), and the rest of Ulrich's chapter 6 (now P71, P72).
- **Still missing, in order of weight for this job.** (1) Work sent back after a check (a rework loop) and work
  that passes the same stages several times: both are drawn in the course's introduction and analysed in none of
  the files read; the loop notes treat only loops with a constant number of pieces. So the bank holds no source on
  what rework does to the rate of a line: a claim about it in the design is reasoning to be tested, not a rule.
  The assembly notes also name, and do not give, "instability of A/D systems with infinite buffers". Where the
  course treats these this session does not know (its book is not open), and nothing was searched for. (2) The
  same course's notes on line optimisation, its guest lectures and its probability notes: public, not covered by
  the owner's word, not fetched; by its title the first bears on sizes of buffers, which are to be measured, not
  on the shape. (3) Heuer chapters 11 to 13 (cause and effect, probabilities, hindsight): on disk, unread.
  (4) Ulrich chapters 7 to 9: on disk, unread. (5) Not reachable in the open, as before: Hopp and Spearman; Pahl
  and Beitz; Menken and Keestra; Repko.
- **What needs measurement, not reading.** Buffer and hedge sizes, loop limits, the number in circulation at which
  output goes flat, how alike side-by-side sessions'
  errors are: the texts give the form of each answer and say it must be computed from rates measured on the system.

## 2. What was learned, as rules (each with its place)

Standing: every rule is "read in a source", none is tested here. A rule from an introductory source is marked (intro).

Corrections by the successor session, from the nine further texts. Rewritten because a text contradicts it: P21
(one constraint holds only for decoupled stages). Given its proper ground: P20, P22, A6, A15. Qualified, to be read
with the rule named: P14 (a stored queue separates failures only for disruptions shorter than what it holds, and
everything in it is bad once the stage before it has gone bad: P25, P28); P15 (a retry masks only a passing fault;
count retries and report a lasting one: P44); P17 (a loop also needs a limit on what its actuator can do, and
stays stable only within what its model covers: P58, P59); P19 (restart is repair, and its speed is where the
leverage is: P46, P47); A11 (a chart of themes is not an analysis; chart by mechanism, context and outcome: A17,
A19); A7 (conflicting items are reconciled by context first: A22). Not contradicted by anything read: the rest.

Checked against the graphs by the finishing session (the pictures and what each shows: `D\sheets\INDEX.md` in the
folder named in section 1; each rule below carries a sentence "Seen in the graphs"). Confirmed as written, each
with an addition from the picture: P24, P27, P28, P29, P31, P33. Corrected: P25 (a buffer sits at empty or at full
nearly all the time only while it is small against a stoppage), P26 (a better neighbour is worth something where
room is small and nothing where room is ample), P32 (output against the number of tokens rises, stays flat and
then falls). New: P65 to P68 (the two further course files), P69 and P70 (from the graphs), P71 and P72 (the rest
of Ulrich's chapter 6); the closing note of P64 is brought up to date. No rule now rests on an unseen curve.

### 2.1 Engineering a pipeline

- **P1. One complete, well-specified form between stages, and it is the only interface.** LLVM's intermediate form is
  "both well specified and the only interface to the optimizer"; the older compiler's stages reach into each other's
  private structures and cannot be reused, tested alone or reordered. (LLVM 11.3, 11.4.1, 11.2)
- **P2. Stages stand alone and declare what they depend on; a manager orders them from the declarations; which stages
  run is chosen per case.** "If everything is defined as a single big function, it doesn't make sense to waste time on
  inlining"; at the lowest level no pass runs at all. (LLVM 11.4.2)
- **P3. Mechanism apart from policy; build so a stage can be thrown away.** The libraries give capability, the client
  decides its use; the modular pipeline exists "to make it easier to isolate passes so that they can be discarded".
  (LLVM 11.6, 11.7)
- **P4. Decide where the information is.** Because the form between stages is self-contained, part of the work can be
  done, saved and finished later, when more is known (link time, install time). (LLVM 11.6.1)
- **P5. Every stage can be run and checked alone on the common form; a fault is localised by cutting the input and the
  stage list in halves.** (LLVM 11.6.2, 11.6.3)
- **P6. A change is: find the pattern, verify it is safe for this instance, then change.** (LLVM 11.3.1)
- **P7. Judge the pipeline end to end; measure cost per stage.** Each stage can report "all is well" while the result
  is wrong (one stage adds what the next silently drops). Effectiveness is measured on the whole; efficiency and
  resource use at each stage. (SRE-W, "End-to-end measurement", "Implement autoscaling and resource planning")
- **P8. Late is better than wrong; release work portion by portion.** A stage that starts on incomplete input spreads
  the error downstream and the repair costs more than the wait. A batch stage waits for all of its predecessor; a
  streaming stage "can start a portion of work as soon as the corresponding upstream portion completes". (SRE-W,
  "Delayed data")
- **P9. Work units that can be repeated safely; change in two phases.** The change is written to a temporary place, a
  separate step verifies it there, a third applies only what passed. (SRE-W, "Idempotent and two-phase mutations")
- **P10. Long work saves its state.** Without it the "sensible" answer to a stuck piece (stop and restart) restarts
  everything. (SRE-B, "Trouble caused by uneven work distribution"; SRE-W, "Checkpointing")
- **P11. The largest piece that cannot be divided caps the whole run.** "Because the customer is the point of
  indivisibility, end-to-end runtime is thus capped to the runtime of the largest customer"; a step that waits for
  all pieces is "blocked on the worst-case performance". The mature answer is to re-cut work while it runs ("breaking
  the work into smaller pieces"). (SRE-B, same section; SRE-W, "Reduce hotspotting", maturity matrix)
- **P12. Many workers started together strike shared services together; adding workers to a late job makes it worse;
  naive retry multiplies the load.** (SRE-B, "Thundering herd", "Moiré load pattern")
- **P13. A coordinator that holds pointers, not the work; workers that can be thrown away; four guards at the commit.**
  A worker commits only while it holds the lease on its unit; every output has its own unique name, so a stray worker
  cannot destroy a valid one's result; work made under an old configuration cannot be committed; both sides check
  which coordinator they talk to. (SRE-B, "Workflow correctness guarantees")
- **P14. A stored queue between stages makes them separate failure domains; one responsibility per component.**
  (SRE-W, Spotify, "Event delivery system design and architecture")
- **P15. A bad unit is retried, then set aside so the rest goes on.** (SRE-W, maturity matrix "failed task
  management"; "Reduce hotspotting")
- **P16. Roll a change out in steps of rising exposure** (a 1 % dry run, staging, a canary, a part), and compare
  against known good output before the whole is committed. (SRE-W, "Map your development lifecycle")
- **P17. A scaling loop needs a signal tied to work done, and a ceiling.** Driven by a proxy that stopped tracking
  work, the autoscaler "will scale indefinitely". (SRE-W, Spotify, "Capacity planning")
- **P18. Do one thing; limit functions; use what exists.** (SRE-W, Spotify, "Customer integration"; maturity matrix)
- **P19. Supervision is its own role, and the restart scope follows dependence.** Workers work; supervisors only
  start, watch, stop, restart. Restart one (independent), the failed one and those started after it (they depend on
  it), or all (mutually dependent). Restarts are bounded in a time window; past the bound the supervisor gives up
  and the level above acts. Bounds multiply down the tree (10 above 10 is 100 restarts). (OTP, supervisor
  behaviour: restart strategy, maximum restart intensity)
- **P20. Stop at the abnormality; do not pass a defect on; automate only what is first done right by hand; make only
  what the next step takes.** (TPS, jidoka and just-in-time: an introductory page.) Proper ground
  since the successor's reading: against a lasting fault every piece after the first bad one is bad until the stage
  is repaired, so the check acts on the stage (P28); an error not reported at once spreads (P41); "only what the
  next step takes" is a token rule (P32). Still resting on the company page alone: automate only what is first done
  right by hand.
- **P21 (rewritten). A single constraint sets the throughput only where stages are decoupled by ample room between
  them; only then does work elsewhere change nothing.** In a tightly coupled line there is no single constraint: all
  stoppages add (P24). With limited room the slowest stage dominates, and improving another buys little and moves
  the stock (P26). The constraint is found where work piles up: full before it, empty after it (P26). Keep it fed,
  with room in front sized by how long upstream stoppages last (P25), and do not feed it bad work (P28). Release
  work at its pace (P32). When it is relieved, the next slowest stage becomes the limit (G-TL 21). The course's own
  cautions stand: the bottleneck may not be well defined, and no ranking of control rules is derived from first
  principles (P32). (G-TL 16-24, 108; G-LL 63-65; G-C 106-107.) The first session's wording, from an introductory
  page, kept for the record and superseded where it differs ("policies are the commonest constraint" still rests on
  that page alone): One constraint sets the throughput; work on anything else changes nothing. Find it (the queue in front,
  the longest cycle once starved and blocked time is taken out); use it fully (never idle, **check quality in front
  of it** so it only works on good input, move work off it); subordinate the rest (others keep spare capacity; work
  is released at the constraint's pace); raise it; then find where it moved. Buffers sit in front of the constraint
  and before delivery and grow with variation. Policies are the commonest constraint. (TOC) (intro)
- **P22. Structure outranks numbers.** In rising order of leverage: parameters; buffer sizes; the layout of stocks
  and flows (get it right first, afterwards learn its bottlenecks); the length of delays against the rate of change
  (a slow feedback oscillates); the strength of correcting loops against the disturbance; the gain of reinforcing
  loops; **who has which information** (a missing feedback is among the commonest faults); the rules; the power to
  change structure; the goal. (MEAD, the list and items 12 to 3.) Proper ground since the successor's reading, for stocks and flows,
  delays, loops and who has which information: P51 to P54 (Sterman) and P56 to P60 (Åström and Murray). The order
  of leverage as a ranking still rests on the essay alone.
- **P23. From the practice of learned pipelines.** Make the whole pipeline solid with the simplest stage first, add
  complexity only when simple means are used up (RML overview, rule 4). Measures before mechanism (rule 2). Test the
  plumbing apart from the learned part (rule 5). A rule of thumb enters as a pre-filter, a feature, its raw inputs or
  a changed label (rule 7). Watch for silent failure (rule 10). Things with different dynamics get separate layers
  (rule 15). Measure the difference between two versions before anyone sees it (rule 24). Find patterns in measured
  errors and add what fixes them (rule 26). The path that is measured must be the path that runs (rules 29 to 37).
  A combining stage takes only other stages' outputs, never raw inputs as well, and must be monotone in them (rule
  40). At a plateau add a new kind of information, do not refine the old signals (rule 41).

#### Added by the successor session: how a line of stages behaves (MIT 2.852, graduate lecture notes)

Places: G-I introduction, G-TL transfer lines, G-LL long lines, G-QQ quality and quantity, G-C real-time control;
the number is the slide. These are results of worked models (exact for two stages, approximate for long lines, some
by simulation): they give the direction and the mechanism, not figures to carry over.

- **P24. One line has three regimes, and "the bottleneck" describes only one of them.** With unlimited room between
  stages the line runs at the average rate of its slowest stage (speed times the share of time it works, r/(r+p));
  work piles up without limit in front of that stage, and improving any other stage changes nothing. With no room
  between stages a stop or a slow piece anywhere stops every stage at once: the rate is the nominal rate divided by
  (1 + the sum over all stages of p/r), which is below the slowest stage; every stage's stoppages subtract and each
  added stage lowers the rate. With limited room the line lies between the two and there is "no simple formula".
  (G-TL 16-24, 25-39, 40-42) **Seen in the graphs, confirmed.** With unlimited room the stock in front of a
  slow stage climbs in a straight line, one such pile for each slow stage (G-TL 20, 22, 23). With no room the rate
  of a line of like stages falls from 0.9 at one stage to about 0.1 at a hundred; the slide names the gap to the
  unlimited-room rate "capacity loss": it is what room between stages can win back (G-TL 38, 39). Added: with some
  room the loss from more stages has a floor (buffers of 10: 0.35 at three stages, about 0.29 at twenty; buffers
  of 5: 0.31 to about 0.22); without room it has none (G-LL 68).
- **P25. A buffer delays the spread of a disruption; that is all it does, and it costs.** No room: the disruption
  spreads at once; limited room: later; and two new states appear, blocked (no room after) and starved (nothing
  before). The gain from more room rises and flattens at the slower neighbour's own rate. The room needed to absorb
  a stoppage grows with how long the stoppage lasts, so at the same lost time many short stoppages cost less
  throughput than a few long ones, and against very long stoppages no practical buffer helps. A line is more often at
  either end of a buffer (empty, full) than at any one level between; a buffer small against a stoppage is at an
  end nearly all the time, one ten times larger wanders over its whole range (corrected from the graphs: G-TL 96,
  99, 100; the earlier wording said "most of its time" for every buffer). The cost is work in progress, lead time,
  and late detection (P28). (G-TL 5, 40-41, 96, 103-106, 111-116; G-I 39, "shock absorbers") **Seen in the
  graphs.** Confirmed: output against buffer size rises steeply and flattens at the slower neighbour's own rate
  (G-TL 103, 104); the same lost time costs less as many short stoppages than as few long ones (about 0.89 against
  0.83 in the worked pair, G-TL 111). Added: the room that helps is counted in stoppage lengths. For stoppages of
  mean 10, 100 and 1,000 steps the curve is one curve stretched: a buffer holding a fifth of a mean stoppage gains
  almost nothing, and nearly all the gain is reached at ten to twenty mean stoppages (G-TL 112 to 116; one pair of
  stages, so the multiples are that pair's; in another pair, G-TL 103, it was about five).
- **P26. A faster non-limiting stage buys little and moves the stock.** In a pair, improving the stage that does not
  limit raises the rate where room is small and not at all where room is ample (corrected from the graphs, below;
  the earlier wording was "raises the rate slightly"); if it is the upstream one the buffer fills, if the downstream one it empties. In a
  long line of equal stages the early buffers run fuller and the late ones emptier; around a slow stage they are
  full before it and empty after it (this is how the limiting stage is found); one very large buffer cuts the line
  into two lines that behave separately. (G-TL 108-110; G-LL 55-65) **Seen in the graphs.** Corrected: the
  three curves of output against buffer size (stages alike; one improved; improved more) end at one ceiling, the
  other stage's rate; the improved pairs reach it with a buffer of 20 to 40 where the like pair needs over 200. A
  better neighbour does the work of room; it does not raise the ceiling (G-TL 108). Confirmed: the stock climbs
  towards the whole buffer when the earlier stage is the better one and levels off low when the later one is (G-TL
  101, 102, 109, 110); fifty like stages hold about three quarters of a buffer at the first, half through the
  middle, a quarter at the last (G-LL 55); a huge buffer in the middle gives two such pictures side by side (G-LL
  57, 58); a limiting stage shows as a sharp step, 80 to 85 % full before it and 15 to 20 % after, whether it is
  slow by slower work, by more frequent stoppages or by longer repair (G-LL 63 to 65). Added: near balance the
  stock swings from full to empty over a narrow range of speed, and the output lost to randomness is largest
  exactly where neighbouring stages are evenly matched (G-TL 159, 160, 162); where one stage is far the worst the
  others hardly matter, where the stages are alike each one does (G-LL 53).
- **P27. What a stage sees of its supplier is the whole upstream.** Seen from one buffer, "my supplier is down"
  means: that stage is down, or its own input is empty because the one before it is down, and so on back; the same
  forward through full buffers. So a stage's observed behaviour is not its own property. A long line is analysed
  only as pieces fitted to each other until the flows agree (the same flow through every stage; a repair for every
  failure), and that fit is an approximation which is poor where neighbouring speeds differ much. (G-LL 4-9, 20-30,
  41-47, 52, 88; G-TL 67-78) **Seen in the graphs, confirmed.** The drawings of the observer in each buffer (G-LL
  8, 20, 25, 30); the whole later half of a line replaced by one stand-in stage gives the same stock picture (G-LL
  62). Added: enlarging one buffer of seven lowers the stock in all five before it, the nearest most, and raises
  the one after it a little: a local change of room is felt along the whole line (G-LL 69, 70).
- **P28. Quantity and quality cannot be designed apart: "in reality, both affect both".** Two kinds of defect source:
  independent (each piece bad by chance) and persistent (once the stage has gone bad every piece is bad until it is
  repaired, and "the operator does not know ... until it has been detected"). Against the persistent kind a check
  exists to act on the stage, not only on the piece. Everything made between the moment the stage goes bad and the
  moment a check notices is bad: more room between maker and check means more bad work per event. Where the making
  stage is the faster one the buffer is nearly always full and a bigger one lowers good output; where it is the
  slower one the buffer is nearly empty and a bigger one helps. "Yield is a system attribute", set by policy, buffer
  sizes and where the checks sit; it is not the product of the stages' own yields. (G-QQ 5, 9-11, 19-21, 33-43, 52) **Seen in the
  graphs, confirmed.** The stage is drawn with three states: working well; working badly (a failure nobody sees,
  the stage keeps running); down (a failure everybody sees). From "badly" the only way out is detection (G-QQ 12,
  13). Good output against buffer size is drawn for three cases: a slow rise that flattens (0.70 to 0.715); a fall
  from about 0.58 to about 0.12; a rise to a peak at a buffer of about 10 followed by a fall to below the start
  (G-QQ 39, 40, 43). Added: both effects can act in one pair, so there can be a best size with loss on either
  side; in these cases the gain from room is small and the loss from too much is large (three different cases:
  the direction carries, the sizes do not). A stage can also go bad by degrees, each step shifting what is
  measured a little; then detection is a matter of chance at each step (G-QQ 15 to 18).
- **P29. Where the checks sit matters more than how many there are.** One simulated line of 15 stages, all 16,384
  placements: the best three checks give more good output than the worst seven; the best eight nearly equal a check
  after every stage; "increasing inspection can actually reduce quality, if it is not done intelligently". (G-QQ
  44-47; one simulation: the mechanism, not the numbers) **Seen in the graph, confirmed:** at every number of
  checks the placements spread widely; the best three (about 0.345) lie above the worst seven (about 0.333); the
  best eight (about 0.368) are close to a check after every stage (0.373) (G-QQ 46). Three layouts of who is told
  what a check finds are drawn: each stage by its own check; one early stage by a check at the end; every stage by
  a check at the end (G-QQ 49).
- **P30. Scheduling is a running decision from the present state, not a plan made once.** Events are controllable or
  not, predictable or not. Because random events recur, choosing times "is an on-going process, and not a one-time
  calculation". The right form of the decision is a rule from the current state to the next action; the state is
  all the information that determines the future, and "the only thing that matters is the present state and the
  future". The exact best rule can almost never be computed; what is gained from the theory is the shape of the
  rule. Three levels: design (long term), planning (medium), response to events with release and dispatch (short).
  Some control rules are unstable. (G-C 2-5, 17, 20, 33-34, 42, 59)
- **P31. Demand below long-run capacity, and a hedge whose size is computed.** The work asked of a stage must fit its
  average working share, or the backlog grows without end. For one unreliable stage the best rule has one number Z:
  below Z work at full rate, at Z work at the demand rate, above Z stop. Z comes from demand, speed, failure and
  repair rates and the two costs (being ahead, being behind); it can be zero; it rises steeply as demand nears
  capacity and as failures become more frequent. (G-C 23-24, 69-83) **Seen in the graphs, confirmed.** The rule drawn
  against time: full speed until production is Z ahead, then at the demand rate, the surplus eaten during a
  stoppage and rebuilt after it (G-C 71); from different starts the surplus runs into one band and wanders there
  (G-C 60). Added, the shape of Z: zero over a wide range, then a climb that steepens without limit. In the example
  (capacity 0.9) Z is zero up to a demand of 0.7, about 8 at 0.8, about 20 at 0.85 and about 100 at 0.89; against
  the failure rate it is the same cliff, where failures bring capacity down to the demand; it falls as being ahead
  gets dearer and rises as being behind gets dearer, and is zero over part of each range (G-C 80 to 83). The graphs
  do not agree at their shared base values (two give zero there, one about 14): they are read for shape only.
- **P32. Work in progress is limited by tokens.** "An operation cannot take place unless there is a token
  available"; a token rule, a finite buffer and the hedging rule are the same thing. A fixed population with open
  buffers, finite buffers with an open population, or both. With a fixed population the rate rises with the
  population, stays flat over a range and falls again when the population nears what the buffers can hold
  (corrected from the graphs, below, and P67; the earlier wording was "rises with the population and flattens").
  Drum-buffer-rope is a fixed population between the entrance and the bottleneck: "But:
  What if bottleneck is not well-defined?" Simple dispatch rules (first in first out, earliest due date, shortest
  remaining time, least slack) each leave information out. The course's verdict on all of them: "No simple statement
  telling which is better", because they "are not derived from first principles. Instead, they are tested and
  compared." (G-C 90-107) **Seen in the graphs.** Corrected: in the course's token loop around a line, output
  rises steeply up to about 20 tokens, is nearly flat from 20 to 100 and falls steeply above 100. Over that whole
  range output moves by under 5 % (0.835 to 0.874) while the stock in the three buffers goes from about 3 pieces to
  about 85, the buffers filling one after another from the last (G-C 98, 99). Confirmed: the hedging rule redrawn
  as a join of the stage's finished work with tokens sent by demand, the finite store being Z (G-C 90, 91); demand
  told to every stage at once, as a second network beside the line, instead of passed back stage by stage (G-C 93,
  94, 100).
- **P33. Nothing happens until everything is present; whatever does not arrive last waits.** An operation needs
  piece, machine, operator and supplies together; lower or more variable availability of any one makes the others
  wait (stock is pieces waiting, idle capacity is machines waiting). Every action costs time twice: as delay to the
  piece and to every piece behind it, and as capacity taken from a limited resource. Design so that less
  variability is created and so that it does not spread; operate the same way. (G-I 16, 20-22, 31-34, 39) **Seen in the pictures, confirmed:** the
  operation drawn as a box that needs machine, operator, part and supplies together, and the words "whatever does
  not arrive last must wait" (G-I 20 to 22).
- **P34. Rules multiply where the system is not understood.** A rule is added to regulate behaviour, produces
  unexpected behaviour, and a new rule is added for that. The example: a factory whose rules all ignored changeover
  time and which stayed late whatever was added. A rule that leaves out the dominant cost performs badly however it
  is patched. And for the model behind a design: too simple leaves out what matters; too complex is hard to
  analyse, needs more data and has errors of its own. (G-I 9-11; G-TL 2)

#### Added by the successor session: a cheap broad stage before a precise costly one (IIR ch. 7, textbook)

- **P35. The first stage cuts the field, the second orders what is left, and what the first drops is gone.** Step 1
  finds a set of contenders far smaller than the whole and larger than what is wanted; step 2 scores only those. The
  second stage cannot bring back what the first left out. So the first is built and judged for not losing the right
  items, the second for ranking. (IIR 7.1.1, 7.2.4; exercise 7.8 shows the wrong answer it can give)
- **P36. The breadth of the first stage is fixed before the need is known, so it gets a fallback.** The list length
  is chosen when the index is built, the number wanted arrives with the request, and the result may be too few. The
  remedy in use is tiers: if the first tier does not yield enough, fall back to the next; start from the strictest
  reading of the request and loosen step by step on a countable sign of shortfall ("fewer than ten documents").
  Costly helpers are "invoked only when the original query fails to retrieve enough results". (IIR 7.1.2, 7.1.3,
  7.2.1, 7.2.3, 7.2.4)
- **P37. Before the run, everything that does not depend on the request; in the run, in order of expected yield,
  stopping when more adds little.** Indexes, best-per-term lists, a request-independent quality score and clusters
  are computed ahead. At run time items are taken in decreasing order of expected contribution, and the scan ends
  early when the scores stop changing. (IIR 7.1.3 to 7.1.6)
- **P38. Exactness against a proxy is not worth its price; and every such shortcut is tuned to its collection.** The
  exact top by the score is "not necessarily the K best", because the score "is only a proxy". The shortcuts
  "require parameters to be tuned to the collection and application at hand" and suit one kind of request, not
  others. A form built for one kind of question cannot answer another (the vector form has lost word order, so it
  cannot answer an exact-phrase request). (IIR 7.1.1, 7.3)
- **P39. Many signals into one decision need a stated combining rule.** Set by hand while the factors are few and
  the collection changes rarely; learned when the factors run to hundreds and the collection keeps changing. (IIR
  7.2.3)

#### Added by the successor session: containing a fault (Saltzer and Kaashoek, ch. 8, MIT textbook)

- **P40. Fault, error and failure are three things, and a failure below is a fault above.** A fault is a defect that
  may lie latent; an error is a wrong value while the fault is active; a failure is a module not producing the
  intended result at its interface. "The failure of a subsystem is a fault from the point of view of the larger
  subsystem that contains it." Building reliably has three steps: detect (needs redundancy, extra information that
  can verify), contain (needs module boundaries; the module is the unit that fails on its own and the unit of
  repair), mask (needs more redundancy). (PCSD overview, 8.1.1)
- **P41. Detection and containment happen where the error happens; where to mask is a choice.** "Error detection and
  containment must be performed where the error happens, so that the error does not propagate wildly"; masking can
  be done there or left to the layer above by reporting at the interface. A module that reports its own error
  (fail-fast) has met its specification. One that only stops needs a timer above it and cannot be told from a slow
  one. One that does nothing contaminates everything at its interface. The longer an error stays undetected, the
  further it spreads; a spread error raises the cost of masking and can make it impossible. The lower layer masks
  when that is cheap or when it knows the nature of the error best. (PCSD 8.1.1, 8.3.1, 8.6.2)
- **P42. Only anticipated and detected errors are handled, so the list of what can fail is written down and reviewed
  apart from the handling.** "One can design algorithms and procedures to cope only with specific, anticipated
  faults", and only with those "actually detected". The method: list every potential fault; estimate its risk; make
  the risky ones detectable; contain by module boundaries; decide for each whether to mask it or to leave it
  untolerated and say so; observe in use and revise. Two separate review questions: is the list complete and are the
  likelihoods realistic (a matter of experience, where "a new technology, or an old technology placed in a new
  environment, is likely to create surprises"); and do the procedures detect and mask what they claim (a matter an
  argument can settle). A masking procedure needs a well-defined boundary around the state that may be wrong, and
  restores it from information the error has not touched. (PCSD 8.1.2, 8.3.1, 8.3.2, 8.7)
- **P43. Every masked error is reported and counted.** "A fault tolerant module design should always include some way
  to report that the module masked an error." Systems built to tolerate faults fail "because the number of failures
  grew unnoticed until the fault tolerance of the design was exceeded". The tolerance that remains is watched while
  the system runs. (PCSD 8.1.1, 8.1.2, 8.2.3, 8.4.2, 8.6.2, lesson 8.8.1c)
- **P44. Redundancy in time for passing faults, in space for lasting ones; a known location is far cheaper to
  repair.** A retry masks a passing error; a lasting one needs another component. Retries are counted, and past a
  limit the error is declared lasting and reported. If the part that failed is identified, much less redundancy
  restores it than if any part may be wrong (one parity unit is enough where the parts are fail-fast). So fail-fast
  parts make everything above them cheaper. (PCSD 8.1.1, 8.4, 8.4.1, 8.5.4.5)
- **P45. Replicas help only as far as their failures are independent, and copies of one design fail alike.** Three
  replicas and a vote turn one failure in a thousand into three in a million, if the failures are independent. "If
  two replicas fail in exactly the same way, the voter will accept the erroneous result" and call for repair of the
  correct one; the arithmetic assumes independence of being right and "assumes nothing about the probability of
  producing specific wrong answers". "Simply running three copies of the same buggy program is likely to produce
  three identical incorrect results." Independence has to be put in on purpose (different implementations, different
  teams) and is hard to get: the same training, the same language, the same ambiguity in the specification read the
  same way. What is redundant at one level may share one conduit a level below. (PCSD 8.4.3, 8.5.1, 8.8.3)
- **P46. Replication buys reliability for a short task, not a long life; repair buys the long life.** A voted triple
  is far more reliable over a time short against one replica's life, and has a shorter mean life than a single
  replica. Without repair, mean life grows with the logarithm of the number of replicas. With repair it grows with
  the ratio of time-to-failure to time-to-repair: quick replacement, diagnosis afterwards, is where the leverage is.
  Down time is cut as much by faster repair as by rarer failure. The leverage runs both ways: errors twenty times as
  frequent as assumed shrink the margin four hundredfold. A pair with a comparator makes a fail-fast unit out of
  ordinary parts; with fail-fast replicas and repair "it is unusual to find examples for which N is greater than 2".
  (PCSD 8.2.1, 8.4.3, 8.4.4)
- **P47. State is divided into what may be thrown away and what must be kept, with a narrow gate between.** The
  state of running work is spread widely, so repairing it in place "is usually unrealistic". The discipline: class
  the state of running work as abandonable; on a failure abandon it, start clean, verify the kept data, go on. The
  gate to the kept state is narrow on purpose, "a bottleneck on the rate of spread" of corruption: "detect failures
  and stop the system before it reaches the next PUT". Every item of state has a stated durability (the life of the
  task, a short time, a long time and then replicas on independent media). (PCSD 8.5.2, 8.5.3)
- **P48. Layers, each with its own table of errors.** The disk system is four layers; each takes what the layer
  below reports and masks it or reports it upward: raw; fail-fast (a check on every unit, a read-back after every
  write); careful (bounded retry); durable (replicas). For each layer the design states which errors are tolerated,
  which detected, which untolerated; the same event has a different class at each layer. (PCSD 8.5.4, table 8.1)
- **P49. No rarely used parts: a recovery path that runs only in an emergency will not work in one.** "Deterioration
  and corruption accumulate unnoticed until the next use." Recovery procedures seldom run collect faults as the rest
  changes; drills are "a band-aid that rarely works well"; better that every component is "exposed to day-to-day
  use". The cases: backups that were never made, a log switched off for speed, a generator that burned under its
  first real load. "It is harder than it looks to test the fault tolerance features." "Just because it seems to be
  working doesn't mean that it actually is." A masking mechanism "can cause a bigger failure than the one it is
  intended to mask". (PCSD 8.6.1, 8.8.1, 8.8.2, 8.8.4)
- **P50. How much tolerance, and which kind, the application decides; and complexity is itself a source of faults.**
  A therapy machine should detect and stop ("masking faults may actually be a mistake"); a space probe must mask; a
  wristwatch needs neither. The five principles: be explicit about assumptions; design for iteration (real error
  rates from use go back into the model); keep a safety margin and watch it; keep digging (a careful system fails
  for several reasons at once, operators' mistakes "typically a bigger threat ... than trees falling on power
  lines"); adopt sweeping simplifications. "There is no such thing as a small change in a large system."
  Centralising creates a single point of failure. A reliability figure is no better than its inputs: a rough figure
  is enough and a formula breeds false confidence. A timer that waits for a heartbeat detects a stop, not wrong
  work; its interval trades wasted effort against time to repair. (PCSD 8.1.2, 8.6.1, 8.6.3, 8.8.1, 8.8.4 to 8.8.6,
  sidebar 8.4)

#### Added by the successor session: the system seen as stocks, flows, loops and delays (Sterman, MIT teaching paper)

- **P51. Look for the loops, not the chain of events.** The usual account is a line: situation, problem, decision,
  result. In a real system the result changes the situation, sets off side effects and the reactions of others, and
  an intervention is "defeated by the response of the system to the intervention itself". Complex behaviour does not
  need many parts: one product, one customer and one supplier each are enough for wild swings and ten times the best
  cost. (Sterman, "Dynamic complexity", "Feedback", exhibits 2 to 4)
- **P52. Delay in a correcting loop gives overshoot and swings, and slows learning.** People "continue to intervene
  ... long after sufficient corrective actions have been taken", even when they know of the delay. The pace at which
  a process improves follows its cycle time: months where the cycle is short, years where it is long. A change with
  real leverage often looks worse before better; a weak one looks better before worse. (Sterman, "Time delays",
  exhibit 2)
- **P53. Draw the stocks and their flows first; ask of each stock where it fills from and whether that inflow can be
  shut.** Trained people misjudge even one stock with one inflow and one outflow. The turning question of the worked
  case was where a stock came from; the damage came from an inflow that could not be turned off when demand fell.
  Conservation is a test of a design: nothing is made without its inputs, nothing leaves an empty stock. (Sterman,
  "Stocks and flows", exhibits 5, 6, 9; "System dynamics tools and process")
- **P54. Draw the boundary wide; leave nothing out for lack of a number; give each decision only the information its
  maker really has.** A narrow boundary was the fault in the industry's own picture. Leaving out a factor that has
  no data gives it zero effect, "probably the only value that is known to be wrong". Decision rules use only what is
  available at that point, with the delays and distortions of how it is measured and reported. Begin with little
  detail and add it only where a sensitivity test asks for it. Seek the policy that holds across the range of
  conditions, not the best for one. (Sterman, "System dynamics tools and process"; the leasing case)
- **P55. Blame the structure before the part.** "Different people placed in the same structure tend to behave in
  similar ways"; causes are looked for near the symptom in time and place, where in a system with loops and delays
  they are not. A success that arrives before the delayed loop closes teaches the wrong lesson. (Sterman,
  "Attribution errors and false learning"; the leasing case)

#### Added by the successor session: correcting loops and plans (Åström and Murray, Feedback Systems, ch. 1 and 2)

- **P56. Feedback acts on the deviation and forgives a poor model; feedforward acts on the plan and needs a good one;
  use both.** "Feedback is reactive: there must be an error before corrective actions are taken"; it is robust to
  uncertainty about the process and carries a risk of instability. Feedforward measures the disturbance or the
  command before it has had its effect and acts first; it has no risk of instability and is "sensitive to model
  uncertainty": with a poor model "the corrections may have the wrong size or may be badly timed". "It is often
  advantageous to combine" them: the plan for what is known ahead, the loop for what was not foreseen. The response
  to a command and the response to a disturbance can then be shaped separately. (FBS 1.2, table 1.1, 2.4)
- **P57. A correcting loop makes a good whole out of imprecise parts, and pays for it in gain; close it around the
  part that varies.** A correcting loop of gain k cuts the effect of a disturbance, and of a change in the part
  itself, by the factor k + 1, and widens the range in which the whole behaves regularly; the overall gain falls by
  the same factor. The recipe: "localize the nonlinearities and the source of process variations, and ... close
  feedback loops around them". A reinforcing loop does the opposite: more gain, more sensitivity, and beyond a
  critical point a switch that sticks. (FBS 1.4, 1.5, 2.1, 2.5)
- **P58. What limits a loop is what its model left out, and delay.** On paper more gain always gives a faster,
  tighter loop. In fact the actuator reaches its limit, and whatever the model neglected (the time the sensor, the
  actuator or a step takes) sets a ceiling on how fast the loop may act before it oscillates or runs away: "the
  largest admissible ... gain is determined by the unmodeled dynamics". A loop must stay stable "under all possible
  perturbations", not only at the planned operating point. Lags in observing and in acting, and decisions taken from
  local information only, make stability harder. (FBS 1.4 on networks, 1.5 "Challenges of feedback", 2.3 "Unmodeled
  dynamics", 2.5)
- **P59. The form of the correction matters.** All-or-nothing correction is simple, has no parameter, and
  "overreacts": the controlled quantity oscillates (a dead zone or hysteresis tames it). Correction in proportion to
  the error leaves a standing error under a constant load. Correction in proportion to the accumulated error brings
  a constant disturbance to zero error, and overshoots badly if it goes on accumulating while the actuator is
  already at its limit. Looking at the rate of change adds anticipation. Most industrial loops are of the simple
  proportional-plus-accumulating kind. (FBS 1.6, 2.3)
- **P60. Loops nested by speed make modules; logic sits around loops; layers run at different time scales.** A fast
  inner loop makes its part follow a setpoint, so the next loop out sees a simple part: design proceeds stage by
  stage from the inside, and a part can be replaced by redoing its own loop only. Continuous correction is combined
  with logic for modes, protection and limits (a state machine; selectors that take the larger or the smaller of two
  demands so that a safety condition holds in both directions; three sensors of which two must agree). Above the
  regulators sit sequencing, then optimisation at a slower time scale that gives them their setpoints, then a
  person. (FBS 1.5 "Creating modularity", 1.7, 1.8)

#### Added by the successor session: when combined stages gain (Hastie, Tibshirani, Friedman, ESL 8.7, 8.8, 10.1 to 10.3, 15, 16)

- **P61. Averaging parallel attempts removes scatter, not a shared lean, and the gain is capped by how alike the
  attempts are.** The average of B attempts, each of variance s2 and with pairwise correlation rho, has variance
  rho x s2 + (1 - rho) x s2 / B: more attempts shrink only the second term; "the size of the correlation ... limits
  the benefits of averaging". The bias of the average is the bias of one attempt: "the only hope of improvement is
  through variance reduction". Stable procedures gain almost nothing, unstable ones the most. Under a right-or-wrong
  score a vote makes a member that is better than chance better, and one that is worse than chance worse (an error
  rate of 0.6 becomes 1.0). The crowd is wise only if its members are "independent". The gain is bought by making
  the members less alike (different data, different inputs offered), at some cost to each member. (ESL 8.7, 15.2,
  15.4.1, 15.4.2; compare P45)
- **P62. Stages in sequence, each working on what the earlier ones got wrong, remove the lean that averaging
  cannot.** Each new member is fitted to the cases the present combination misses and is added without changing the
  earlier ones. In the book's simulated example a rule barely better than chance (45.8 % wrong) becomes 5.8 % wrong
  after 400 such steps, where one large model gives 24.7 %. Averaging fails where no single member of the family can
  express the answer; correcting in sequence enlarges what can be expressed. The price: run to the end it fits its
  training cases too closely, so small steps and an early stop judged on cases held back belong to the method. (ESL
  8.7 with figure 8.12, 10.1 to 10.3, 15.1, 16.2.3)
- **P63. Weights for combining are set on cases the members did not see; and a few different members do the work of
  many alike.** With the true best weights a combination is never worse than its best member. With weights set on
  the cases the members were fitted to, all weight goes to the most complex member. Stacking sets the weights from
  each member's predictions on held-out cases, nonnegative and summing to one; choosing one member by the same
  held-out score is its special case. Afterwards a sparse selection keeps about 40 of 1,000 members with the same
  result. A good set "covers the space well in places where they are needed, and are sufficiently different from
  each other": too narrow and all look like the single best, too wide and many are irrelevant. A combination loses
  the readable structure of a single member. (ESL 8.8, 16.3, 16.3.1)

#### Added by the finishing session: work that forks and joins, closed loops, and what the graphs added (MIT 2.852: assembly/disassembly systems; loops; the pictures of all seven files)

Places: G-AD assembly/disassembly systems, G-L loops; the number is the slide (the PDF page). Both files were read
as text and every slide of them was seen as a picture. As for P24 to P34: results of worked models, giving
direction and mechanism, not figures to carry over.

- **P65. A join waits for its slowest input, and every other input waits with it, full.** Where lines join (or
  split), a stage takes one piece from each of its inputs and puts one into each of its outputs: it is "starved if
  any of its upstream buffers is empty" and "blocked if any of its downstream buffers is full". A long stoppage of
  one stage therefore reaches the whole tree: everything after it runs empty, everything before it fills, and so
  does every other branch that meets its stream at a later join, back to that branch's first stage. In the worked
  tree of eight stages, making one source worse lowered its own buffer (7.3 to 4.6 of 10) and raised the buffers
  of all its sibling branches (to 7.7 and 6.5). In the four layouts of three sub-lines the branches that do not
  hold the slow stage stand full behind the join; the slides mark the join "effective bottleneck" and the slow
  stage "bottleneck": the pile shows where the wait is, and the cause sits in another branch, to be found by
  following the empty input back. The later the branches join, and the later in its own branch the slow stage
  sits, the more finished work stands waiting (two whole sub-lines full where all three join at the end). The
  slides show where work piles up in each layout, not what each layout yields. A system without loops is analysed
  as a line is, in fitted pieces (P27). (G-AD 2-7, 10-20; G-QQ 22-25; G-I 24; compare P33)
- **P66. A join is a line seen from the other side: forking and joining do not escape the laws of the line.** Two
  networks with the same stages and buffers that differ only in the direction of flow through some buffers have
  the same output; the reversed buffers hold in the one as many pieces as the other has free places. Three stages
  as a line, as two feeding one, as one feeding two, or as the line reversed: one output. A stage waiting for a
  piece in the one is a stage waiting for room in the other. So what P24 to P27 say of a line (coupling, room, the
  slowest stage, where stock sits) holds for branching work, and side-by-side branches that must join yield what
  the equivalent line yields, not a multiple of it. (Stated on the slides for the model with random work, failure
  and repair times, worked through for three reliable stages; G-AD 21-39.) A network where work splits and meets
  again is in this sense a loop: the slides set a fork followed by a join next to the closed loop it is equivalent
  to, and say of systems with loops that their long-run behaviour depends on the starting state (G-AD 3, 8, 40).
  Read off the equivalence by this session, one line of arithmetic and not on a slide: between the fork and the
  join the two branches cannot drift apart, since the stage that forks adds one piece to each and the stage that
  joins takes one from each. Named on the last slide and given in neither file: "instability of A/D systems with
  infinite buffers" (G-AD 41).
- **P67. A closed loop keeps the number it was started with, and that number has a flat best range: too many is as
  bad as too few.** "If the system ... has K pallets at time 0, it will have K pallets for all t": the number is
  set by whoever starts the loop, not found by the system, and the loop's long-run behaviour depends on it. For
  two stages the loop equals a line whose buffer is min(n, N1) - max(0, n - N2), n being the population: output
  rises with the population until it equals the smaller buffer, stays flat until it equals the larger, and falls
  as steeply as it rose; the height of the flat part is set by the smaller buffer. A longer loop gives a smooth
  hump with a broad top, as low when nearly full as when nearly empty. A population below the smallest buffer
  means no blocking at all; room beyond the population is never used and can be cut with no "change [in]
  performance". Because the number is fixed, a pile in front of the slow stage is taken from everywhere else: in
  the worked loop of four stages the buffer before the slow stage held 10 of the 15 pieces, the next one back the
  other 5, and the rest ran empty. The course's summary: "By limiting population, we reduce production rate, but
  we also reduce inventory." Tokens "take up no space and cost nothing"; pallets take room and cost money. (G-AD
  8-9; G-L 2-5, 10, 39, 42-46; G-I 25-26; G-C 98-99; corrects P32)
- **P68. In a loop, who can stop whom depends on how many are in it, and prediction gets hard.** In a line every
  later stage can block a given stage and every earlier one can starve it, and along a line or a tree of joins
  these sets are nested. In a loop every stage is before and after every other; which stages can block or starve a
  given one "if they stayed down for a long enough time" follows from the population and the buffer sizes (six
  stages, buffers of 10, 37 pieces: three stages can block the first, two can starve it), and neighbours' sets are
  not nested (one stage can block the second and cannot block the first). The level of a single buffer then tells
  which distant stages can still be the cause of a stop (with 5 pieces four of them, with 8 only three), and "if
  we know that a buffer is almost full, we know that there are fewer parts in the rest of the network". The
  course's method for loops has to keep each real stage's failures apart, is within 1 to 4 % on output and off by
  up to 44 % on buffer levels, and stops at 18 stages ("execution time increases rapidly with loop size"). **Not
  covered by any file read:** work sent back after a check (a rework loop: "Routes are random. The number of parts
  in the loop varies.") and work that passes the same stages several times are drawn in the introduction and
  analysed nowhere in the bank. (G-L 10-19, 30-35, 40-41; G-I 27-28)
- **P69. Room between every pair of stages decouples them; the same room in a few places leaves coupled groups;
  and where room is scarce its placement hardly matters.** Nine stages with one total of room, as eight equal
  buffers or as two: with ample room the eight reach one stage's own rate (0.95) and the two only 0.86, the rate
  of three stages run with no room between them; below a total of about a hundred pieces (two mean stoppages) the
  two curves are the same. "Is 8 buffers always faster? Perhaps not, but difference is not significant in systems
  with very small buffers." (G-LL 71-73; with P24 on added stages and P26 on one very large buffer)
- **P70. Output and stock are random quantities: a short look misleads, and stock is harder to read than
  output.** One simulated line's weekly output scatters between about 2,000 and 4,000 over a hundred weeks. Stock
  levels simulated over 10,000 steps are far from those over 200,000, while output is settled within about 1 %
  (0.740, 0.751, 0.750); the course's own methods predict output within a few per cent and buffer levels much
  worse (P68). Capacity itself has two readings, "determined by the resources available right now" and "determined
  by the average resource availability", and for more than one kind of work "it is hard to define" and "very hard
  to calculate". So a change is judged on a run long enough for the stocks to settle, and on output before stock.
  (G-TL 7; G-LL 56; G-L 40; G-I 36)

### 2.2 Analysing a large body of mixed-field information and choosing from it

- **A1. Hold judgment while taking material in, then look at all of it at once.** An impression forms on little and
  resists much; material that arrives in small parts is fitted to the view already held. (HEU ch. 2; ch. 14,
  "Collecting information", "re-examine key problems from the ground up")
- **A2. A frame is unavoidable; make it explicit.** "Objectivity is achieved by making basic assumptions and reasoning
  as explicit as possible". Immersion in data is absorbing, not analysing. (HEU ch. 2; ch. 4, "Data immersion")
- **A3. Get it out of the head: decompose, write down in a structure.** About seven things can be held at once; a
  list, a tree or a matrix carries the rest and shows the whole while one part is worked. (HEU ch. 3, ch. 7)
- **A4. More material raises confidence, not accuracy.** Judgments rest on a few variables. Accuracy comes from a
  better model of which variables matter and how they connect, and from the true values of those few. So read to
  separate alternatives, not for volume. (HEU ch. 5)
- **A5. All alternatives on the table before any is weighed.** The first ideas are the usual ones; produce many, from
  three sources (theory, the logic of this case, comparison with other cases); an alternative with no support yet is
  unproven, not disproved, and stays. (HEU ch. 4, ch. 6 "Deferred judgment", ch. 8 step 1; PRI, brainstorming)
- **A6 (given its ground). A comparison between fields gives a reason to look, not a result, and no count of
  likenesses makes it stronger.** There is no valid rule of inference by analogy: a rule that counts similarities
  "justifies too much", since "not every similarity increases the probability of the conclusion and not every
  difference decreases it". What an analogy can establish is that an idea is worth investigating, rarely a degree of
  probability. Whoever presents an analogy is partisan and lists the likenesses; a guiding analogy can entrench
  itself until people "construct ... data that conform to it". The test for a transfer is A23. (SEP 1, 2.3, 2.4,
  4.2.2.) The first session's text: People take the first analogy
  and do not test its fit. It bears a conclusion only when both sides are analysed and shown alike in the respects
  that matter. (HEU ch. 4, "Comparison with historical situations")
- **A7. The matrix of alternatives against evidence.** Fill it row by row (one item against every alternative): an
  item that fits all alternatives tells nothing. Then read it column by column and rank by the evidence **against**.
  The few items that carry the result are re-checked at their source and varied to see whether the result holds.
  Report every alternative with why it fell; write down beforehand what would change the conclusion. (HEU ch. 8;
  PRI, ACH)
- **A8. List the assumptions the conclusion needs, and for each: how sure, why, what would undo it.** (PRI, key
  assumptions check)
- **A9. Know how each item is known.** Many reports from one origin count once; a small consistent set misleads;
  what is absent is noted; a vivid case outweighs nothing; a caveat must travel with its item. (HEU ch. 10; PRI,
  quality of information check)
- **A10. Attack the chosen line.** Build the best case against it; assume it failed and reason backwards to how.
  (HEU ch. 6; PRI, devil's advocacy, "what if")
- **A11. Chart, then interpret.** Read first; code a few sources openly; fix the categories; put every source through
  them into a matrix whose cells are short summaries with a pointer back; keep an "other" column; empty cells and
  odd cases are findings. The matrix does not analyse; and it only works when the sources can be put under common
  headings. (GALE, stages 2 to 7, discussion)
- **A12. Function before form.** State what must be done as functions, each with inputs, outputs, failure modes,
  consequence of failure and interfaces, traceable end to end; then several concept architectures, each a set of
  functional elements, their interfaces and how the whole operates. (NASA 4.3.1.2.1, 4.3.1.2.2)
- **A13. Keep the range wide and stay outside the designs.** Each concept is described by the parameters one can
  set, so that it stands for a class; designers "become fond of the designs they create"; the trade study comes
  before the decision; fixing one design comes last. A part borrowed from elsewhere and used in a new setting is new
  development, not proven. (NASA 4.4.1.2.1 to 4.4.1.2.4, 4.4.1.2.10)
- **A14. Criteria first, then scores.** Mandatory criteria screen; the others must tell the options apart and have
  stated scales; uncertainty matters only where reducing it could change the ranking; if the recommended option is
  not the top score, the criteria were wrong and are corrected in the open. (NASA 6.8.1.2.1 to 6.8.1.2.5)
- **A15. Carry a mechanism across fields by abstraction.** Ask what function it serves there; summarise how it works;
  restate function and mechanism without that field's words, true to the source; treat the result as a starting
  point for design, not a design; then test fit and constraints. (BIO, biologize, abstract, evaluate: short pages.) Proper ground
  since the successor's reading: the level at which to restate a mechanism is A18, the test of whether it may be
  carried over is A23.

#### Added by the successor session: a synthesis built on mechanisms (RAMESES training materials for realist synthesis)

- **A16. The unit of analysis is the idea of how something works, not the source and not the system it was seen
  in.** "'Theories' rather than 'programs' are thus the basic unit of analysis"; findings attached to a theory can be
  used wherever that theory applies again. A mechanism is what generates the result: it is usually hidden and has to
  be inferred, it depends on context, and it is not the activity. What a system does or provides is not its
  mechanism; the response to what is provided is. Confusing the two is the commonest error. (RAM 2.1, 2.2, 2.3, 7.3
  case study 1)
- **A17. Every finding is written as: in this context, this mechanism gives this outcome.** Context is not the list
  of surroundings; it is "any condition that triggers and/or modifies the behavior of a mechanism". The same measure
  sets off different mechanisms in different settings, wanted and unwanted, some working against each other. Expect
  patterns that hold in part ("for whom, in what circumstances and in what respects"), neither a cure-all nor
  noise. The outcome of one link becomes the context of the next. (RAM 2.1, 2.3, 7.1, 7.3 case study 4)
- **A18. State a mechanism at middle range.** Abstract enough to apply to a family of cases and to another field,
  close enough to the data to give statements that can be tested; "not tied unnecessarily to particular people,
  places or things". This is what links what was found in one case to the next case. (RAM 2.1, 2.2, 2.3)
- **A19. Start from a rough theory; align each piece of evidence against the part of the theory it bears on; ask of
  each: does it support, refute or refine?** The rough theory says what is supposed to happen and why that should
  work. The product is a refined theory: the context-mechanism-outcome statements, and an explanation of why their
  pattern looks as it does. Work backwards and outwards from the outcome of interest, as a detective does; keep
  asking "why" and "how" until the account is coherent and plausible; read neither uncritically nor cynically; look
  for the opposing account. A table of themes, or of what fits with what, that stops short of the causal account is
  the usual failure. (RAM 2.2, 4.1, 7.1, 7.3 case study 3)
- **A20. Focus on purpose, in steps, and record what was left out.** The questions that could be asked are without
  end and no review covers everything. The scope should widen first and then be narrowed step by step, each
  narrowing recorded together with the avenues left open. Three ways to choose the focus: work back from one
  outcome; find the point on which everything hinges and whose failure brings the whole down; take the part not yet
  understood. (RAM 3.1, 3.2, 4.1)
- **A21. Evidence is chosen by its relevance to the theory and judged piece by piece.** Two criteria: relevance (can
  this piece help build or test a part of the theory) and rigour (is the way this piece was produced credible for
  the use made of it). Rejecting a whole document on an overall quality score "is illogical". Building a theory
  needs less rigour than testing it. Search also where the same mechanism can be expected to operate outside the
  kind of system under study (how one hard-to-enforce rule fared, to learn about another). Stop when the theory is
  coherent and supported, not when every document has been found. (RAM 5.1, 5.3 case study 5, 6.1)
- **A22. Compare one idea across contexts, and treat conflicting findings as material.** The comparison is within
  one idea, across settings chosen from the theory. For findings that conflict: juxtapose (one source explains the
  pattern in another), reconcile (find the difference of context that explains the contradiction), adjudicate (by
  the quality of each), consolidate (a many-sided explanation), situate ("this mechanism in context A, that one in
  context B"). (RAM 7.1)

#### Added by the successor session: when an idea may be carried from one field to another (Stanford Encyclopedia, "Analogy and Analogical Reasoning")

- **A23. What makes a transfer acceptable lies inside the source field, not in the likeness between the fields.**
  Lay the two fields side by side: known likenesses, known differences, what is not yet known. Then, in this order:
  (1) write out the connection, in the source field, between the likenesses and the result to be carried over (a
  cause, a proof, a function): the "prior association"; (2) from that connection name the features it depends on,
  the critical ones; (3) check whether any critical feature is known to be missing in the target, or whether the
  target holds something that works against the result (a "critical disanalogy"; a preventing cause counts even
  when the structures match); (4) if none, the idea is worth investigating, no more. Which differences matter
  depends on the conclusion drawn: the same pair of fields supports one transfer and not another. The fluid picture
  of heat failed once heat was found not to be conserved, because conservation was what the fluid results rested
  on. A richer structural match is "at best a fallible marker": "there is no short-cut via syntax". The strongest
  case is deductive: it is known that the outcome is fixed by a set of factors, and source and target agree on all
  of them. An analogy of moderate strength gains by being combined with other kinds of evidence. (SEP 2.2, 2.4, 3.3,
  3.4, 3.5.2, 3.6, 4.1)

#### Added by the successor session: defining a design problem and exploring its space (Ulrich, Design, ch. 1 to 5 and the start of 6)

- **A24. Define the problem as function plus wanted qualities, and choose its level on purpose.** The definition is
  the what, not the how; yet every statement of function sits at some level of abstraction and carries assumptions
  about the solution. Asking "why" up to five times gives the ladder of more abstract statements: higher opens more
  avenues, too high gives a problem the designer cannot close. The wanted qualities are a causal model of what makes
  the result good; they are tied to an assumed direction; make them measurable (a metric and a target). Four defects
  to check a design effort for: the gap was misdiagnosed; the problem was framed so that good designs are excluded;
  only a corner of the space was explored; the thing built is not the plan. Kinds of problem differ in method: a new
  design (exploration is central), a selection among known alternatives, the improvement of an existing system
  (step by step, forensic, rich in data), the tuning of parameters. A deliberate process pays where a better answer
  is worth much; building and trying suits high uncertainty without theory and "can be detrimental" where data and
  analysis are strong. (ULR ch. 1 "What is good design?", ch. 2, ch. 3)
- **A25. Four means of exploring a design space, and concept before detail.** (1) Decide in a hierarchy: first the
  decision that shrinks the space most and can be taken reliably without the others; it is a rule of thumb, so go
  back and try other orders. (2) Explore in parallel, then select: order decisions by falling importance and rising
  cost; follow several directions only far enough to judge them; detail cannot rescue a poor concept, and putting
  everything into one direction first is the novice's fault. (3) Use causal knowledge that ties a choice to the
  quality of the result: it removes whole regions at once (640 candidates to 12 in the worked case), need not be
  exact, and where it is missing design "is very, very difficult". (4) Start from existing artifacts: someone has
  already paid to build and test them. The first judgment of a concept is quick and uncertain, later ones go
  attribute by attribute; a prototype is an instrument for learning whether the problem was understood. Estimating
  the quality of a half-finished design is the hard part. (ULR ch. 3 "Spiral model", ch. 4)
- **A26. A representation makes exploration possible and limits what can be found.** A good abstraction leaves out
  what does not bear on the decisions at hand and makes explicit what has a large effect on quality; it is also the
  outside memory for the alternatives. Designs outside its grammar cannot be discovered in it, so explore under more
  than one representation. (ULR ch. 4 "Representation and abstraction", "Shed world and the real world")
- **P64. An architecture is three things: the arrangement of functions, the mapping of functions to components, and
  the interfaces between components.** Modular: one function per component and decoupled interfaces. Integral:
  functions shared across components, or coupled interfaces. Two components are coupled when a useful change to one
  forces a change to the other. A function diagram drawn in more detail already assumes a working principle. (ULR
  ch. 6, opening sections. What each kind is good for and how to choose between them: P71 and P72, read by the
  finishing session. Joins P1 and P2.)

#### Added by the finishing session: what each kind of architecture is good for, and how to choose (Ulrich, Design, the rest of ch. 6)

- **P71. Modular buys change, variety, reuse and parallel work; integral buys performance of the whole; each pays
  with the other.** Modular: a functional element can "be changed independently by changing only the corresponding
  component"; fully integral: a change to one function requires "changes to every component". What changes in use
  (upgrade, add-on, adaptation, wear, consumption) is best given a component of its own. Variety comes by
  combination, and at the last step: 108 variants from 12 kinds of component where the integral design needs 73. A
  part can be standard only if its function is commonly useful and its interface the same everywhere; a standard
  part is "a known entity", and it can also be "an inertial force". In development the modular way puts more work
  first (the interfaces; "performance targets and acceptance criteria are set for each component"), after which
  parts are designed "almost independently and in parallel" and tested alone, and the final test is "a checking
  activity" for "unanticipated interactions", each repaired in one or two parts; it "requires the top-down creation
  of a global artifact architecture". The integral way sets targets for the whole; whether a part is good "depends
  on their interaction and not on whether they meet some prespecified criteria"; testing of parts "cannot be
  completed in isolation"; the final test is "a tuning activity" and takes longer. What the integral way buys:
  measures that belong to the whole (size, mass, drag, noise; for software the text names memory and lines of
  code), by letting one component serve several functions and by fitting parts closely; and low unit cost at
  volume. What the modular way costs there: "one-to-one mapping prevents function sharing", and decoupled or
  standard interfaces add "redundancy and physical 'overhead'". Three modular kinds: slot (every interface
  different, parts not interchangeable), bus (one common element that all others attach to through one kind of
  interface), sectional (one kind of interface and no common element, so the overall structure can vary too). A
  named risk of the modular way: groups specialised by component become "barriers to architectural innovation".
  (ULR ch. 6, "Types of modular architectures" to "Organizational implications", exhibit 6-14)
- **P72. The architecture is chosen function by function; no kind is best everywhere, and no procedure finds the
  best.** "No single architecture is optimal in all cases"; "there are currently no deterministic approaches to
  choosing an optimal architecture"; the choice is "which functional elements should be treated in a modular way
  and which should be treated in an integral way". Most artifacts are hybrids whose designers "avoided modularity
  only where the performance penalties are most severe"; a part can be integral inside and used as a module
  outside. The questions to put to each function: will it need upgrade, add-ons, adaptation, replacement; must it
  "change rapidly" or can it "remain identical" across versions; is there an existing component for it; does a
  measure of the whole depend on it; how specialised and how dispersed are those who will build it; is the whole
  "inherently large and complex". The author's own weighting: "In most cases the system-level performance penalties
  of a modular architecture are dwarfed by the benefits of a reduction in project management complexity", and
  software is named as a domain where that drives the choice. The architecture is set after the working principles
  are known and before the parts are designed; left alone it "evolves in an ad hoc way". A flexible way of making
  the parts can stand in for a modular product: variety from an integral design is feasible only then. (ULR ch. 6,
  "Artifact variety", "How to establish the architecture", "Concluding remarks")

## 3. Working method (fixed by the successor session, 1 December 2026)

Each part names the rules it rests on. The first session's proposal (state file, point 4, parts a to h) was input;
where this differs, the last paragraph says how and why. The method is for the session that designs; it opens the
field files, this session did not.

**M0. Frame the problem and budget the reading before any field file.** (a) Write the problem as function plus
wanted qualities at a chosen level, with the ladder of "why" above it; the owner's seven measures are the wanted
qualities, each with how it will be read (A24, A14, P7). The owner's own conditions in the briefs are taken as
mandatory, in his words. (b) Treat the designer's window as the limiting resource of this work and plan to it: the
field files are read whole; a kept teaching text is opened only where a choice leans on it; reading stops when the
account is coherent and supported; every narrowing is recorded with what was left out (P31, P33, A4, A20, A21).

**M1. Model the job as it runs today, from the counted facts, before any solution.** Stocks (work waiting, and
where), flows, loops with their delays, and what each decision knows when it is taken; the boundary drawn wide (the
person, the token windows and the check are inside) (P51 to P54). State which regime of a line the present system
is in and what follows for "the bottleneck" (P24, P21); where time goes as delay and where as capacity (P33);
where work forks and joins, where it circulates or returns, and what is conserved there (P65 to P68);
whether the work asked fits the capacity (P31). This is the explicit frame (A2) and the rough theory to be refined
(A19). It is a model of the problem, not a sketch of a solution: no architecture is drawn before M3 is complete
(A1, A5).

**M2. Take in all five field files with judgment on solutions held, charting every offer by its mechanism.** One
matrix, columns fixed beforehand (A3, A11), one row per principle or candidate part, nothing a field offers left
out. Columns: the function it serves (A12, A15); the mechanism restated at middle range without the field's words
(A16, A18); the context that sets it off or changes it (A17); the outcome, and on which of the seven measures; the
connection in its home field that produces the outcome, and the features that connection depends on (A23, steps 1
and 2); which of those are known to be absent or opposed in a coding session (A23 step 3, A13); what it must know
and when (P54, P56); how it fails and what covers that (P42); how it is known and how rigorous that is for this use
(A9, A21); what it does to the model of M1: supports, refutes or refines (A19); other. Empty cells and odd cases
are findings (A11).

**M3. Functions before forms.** From M1 and the chart, the kit's function diagram: what must be done to a job, each
function with inputs, outputs, what it must know and when, how it fails and what failure costs (A12, P42, P64).

**M4. At least three architectures of different kinds, each a class with its settable parameters.** Sources:
theory, the logic of this case (M1), the fields (A5, A13). Explored by the four means: the most space-cutting
decision first and other orders tried; several directions followed only far enough to judge; the P rules and the
chart used to strike out regions; existing systems as starting points (A25). Under more than one representation: a
pipeline of stages with one form between them, stocks and flows with loops, functions mapped to components with
their interfaces (A26, P1, P2, P53, P64). Every candidate is described on the same sheet: stages and the form
between them (P1 to P5); what is fixed before the run and what is decided in it (P30, P37, P56); where a cheap
broad stage feeds a precise one, and its fallback (P35, P36, P38); where defects arise, where they are caught and
what lies between (P28, P29, P41); where work waits and what limits work in progress (P25, P32); where
branches join, what waits there and which branch sets the pace (P65, P66); what circulates, how many, and whether
that number lies in its flat range (P67, P68); how room is spread (P69); each loop with its
delay, its limit and its form of correction (P52, P57 to P60); its table of faults: detected where, contained by
which boundary, masked or reported, counted (P40 to P48); what is kept and what is thrown away on failure (P47, P9,
P10); what runs side by side and how independent it really is (P45, P61); what corrects in sequence and where it
stops (P62, P63); what supervises and how far a restart reaches (P19); no part that runs only in an emergency
(P49); which functions get a component of their own behind a fixed interface and which are deliberately shared,
and what each choice costs in change, in testing alone and in the performance of the whole (P64, P71, P72).

**M5. Criteria before scores.** Mandatory criteria screen first; the others must tell the candidates apart and
have stated scales; uncertainty is pursued only where it could change the ranking (A14).

**M6. The matrix of candidates against evidence, read for what speaks against.** Rows are the items (counted
facts, chart rows, rules); filled row by row; an item that fits every candidate tells nothing; candidates ranked
by the evidence against them; the few items that carry the result re-opened at their source and varied (A7, A9,
A21, P54). Conflicting items are first reconciled by context before one is preferred (A22). Every part of the
leading candidate that comes from another field passes the four steps of A23 in writing; its standing afterwards
is "worth testing", and a borrowed part in a new setting counts as new development (A6, A13).

**M7. Review the chosen pipeline as a system.** How the system answers the change itself: what fills, what
starves, where the limit moves when the present one is relieved, what a faster stage does to the stock in front of
the check, what more side-by-side work does to bad work per detection (P21, P24 to P28, P51); what a
slow branch does to the branches it joins, and whether a join is being taken for the limit when the cause lies in
another branch (P65). Sizes of hedges and
buffers are to be computed from measured rates, never guessed (P25, P31); a change is judged on a run long enough
for the stocks to settle, and on output before stock (P70). For each loop: what its model leaves out
(P58). Simplicity counted as a property (P18, P34, P50).

**M8. Attack it.** The assumptions the choice needs, each with how sure, why, and what would undo it; then suppose
it failed and reason back to how, looking past the first cause (A8, A10, P50). These become the "Refuted if"
paragraphs.

**M9. Write.** The hypothesis in the gate's form; every candidate reported with why it fell; every chart row ends
with a verdict, used (where) or not used (why); what was left unread is listed (A7, A20). One planned return from
M6 to M3 or M4 if the matrix shows a gap; a further return only for a finding that breaks the choice (A24 on
iteration, P50 "design for iteration"; the repository's rule against procedural creep bounds it).

**How this differs from the first session's proposal.** Kept: all fields in before a view (a), functions before
architecture (c), three architectures from three sources (d), criteria first (e), the matrix read for the evidence
against (f), assumptions and "suppose it failed" (g), the check against the P rules (h). Changed: (1) the chart's
columns are built on mechanism, context and outcome and on the home-field connection with its critical features,
because a chart of themes without the causal account is the named failure (A19) and likeness between fields is no
guide (A6, A23); (2) a model of the problem is written first, from the counted facts (M1): A1 forbids an early view
of the answer, A2 and A19 ask for an explicit frame, and the two are reconciled by framing the problem and holding
the solution; (3) the reading is budgeted as the limiting resource (M0), which the first session's plan did not do
and which stopped it; (4) candidates are explored under more than one representation and described on one common
sheet (M4); (5) the review in M7 asks how the system responds to the change, not only whether each rule is met.

**Changed by the finishing session (1 December 2026), each change because of a new rule; no other part changed.**
M1: forks, joins and loops are named in the model of the job (P65 to P68). M4: the candidate sheet gains four
lines: what happens at joins, what circulates and how many, how room is spread, which functions are modular and
which integral (P65 to P69, P64 with P71 and P72). M7: the review asks what a slow branch does to the branches it
joins, and judges on a long enough run (P65, P70).

**What the method does not settle.** Which architecture; the numbers; what rework does to a line's rate (no source
in the bank: 1.4). Rules marked as resting on one simulation,
or on an introductory page keep that mark when they are used. (The mark "graphs not seen" is gone: since the
finishing session no rule rests on an unseen curve.)

The first session's placeholder, superseded:

To be fixed when the bank is complete; each part will name the rule it rests on. Nothing of the withdrawn method in
the brief is taken over because it was written there.

---

# Part two: the design session's working notes (session c65465d5, Fable, 1 December 2026)

Written by the session that designs, working by section 3. It read: the briefs, the owner's words in the state file,
the two method records, both learning files in full, sections 1 to 3 above in full, the three learning state files,
`MEASUREMENTS.md` whole and `start/ceiling.txt`. Sections 4 and 5 below were written **before any field file was
opened** (M0, M1).

## 4. M0: the problem framed, and the reading budgeted

**4.1 The problem, as function plus wanted qualities (A24).** Level chosen: *take one person's job on a codebase
from the request to a result that passes its check, in less elapsed time than stock Claude Code as shipped takes on
the same job, on any codebase, at no lower quality.* The ladder of "why" above it: so the person has finished work
sooner; so more of the person's jobs are finished in a day inside the same token windows; so the person's own goals
are reached with less waiting. One step below it (already a "how", so not taken as the problem): decide which work
exists, in which order, in which session and on which model, where it is checked and how the parts are joined. The
earlier rounds framed the problem one step lower still ("schedule a lead's helpers"), which is defect 2 of A24: a
frame that excludes good designs.

**4.2 The wanted qualities: the owner's seven measures, each with how it is read (A14, P7).** All read end to end
on whole jobs, cost per stage beside them.
1. Time taken: elapsed seconds from the request to the result passing its check, against stock on the same job.
2. Throughput: jobs brought to a passing result per hour of the person's clock, over a set of jobs.
3. Efficiency: the job's work (active session seconds, as count 7 counts W) over the session seconds paid for.
4. Token count: tokens per job, once per message id. Reported, not judged (his ruling of the speed-first round).
5. Token cost: reported in tokens and as share of the plan's windows, never money (the repository's rule).
6. Quality: the final check passes; share of pieces redone; faults found after the result was handed over.
7. Hallucinations: statements or code in the result that the codebase or a run does not support (a call to
   something that does not exist, a claimed pass that did not run), counted at each check and at the end.

**4.3 Mandatory, in the owner's words (they screen before any scoring, A14).** "finish a job sooner than stock
Claude Code as shipped, on any person's codebase"; "We're not considering the fast output case"; "you don't need a
single architecture that does absolutely everything ... build pipelines where different architectures, different
nodes in the pipeline make up for each other's trade-offs"; a ceiling that is "the problem's nature itself", not
"the architecture and the design or system dynamic we've built"; "ample justification for the hypothesis ... expected
to generate a breakthrough"; less complexity ("reducing complexity"); nothing is called tested; no run, no build.

**4.4 The reading budget (P31, P33, A4, A20, A21).** This session's window is the limiting resource. Start-up took
about 215 K. The five field files are read whole (about 100 K). A kept teaching text is opened only where a choice
leans on it. Reading stops when the account is coherent and supported. Every narrowing is recorded in section 12.

## 5. M1: the job as it runs today, from the counted facts (a model of the problem, no solution)

All figures are counts of one person's 564 writing jobs (327 hours) on one machine (`MEASUREMENTS.md`, counts 1 to
15). They describe his history, not jobs in general (assumption 3 of the state file's list).

**5.1 Stocks (P53): where work waits, and what fills each.**
- *Unknown work*: the parts of the job nobody has named yet. Filled by the request; drained only by reading and
  thinking (look 11 % of W; the front, median 126 s and 3 turns, is 12 % of W pooled and 51 % in jobs under 7 minutes).
- *Named work not started*; *work in progress* (one per open thread); *written and unchecked work*; *checked work
  in the tree*.
- *Understanding held in a window*: built by turns of reading and thinking, lost at a hand-off, a compaction (101 s
  each, 0.4 to 0.7 per active hour) or the end of a session. It is not conserved and is paid for again wherever it
  is missing: a fresh helper needs a median 208 s, 13 turns and 17 calls to its first write and typically writes one
  file, 65 % of the way through its life (count 13); a thread already at work reaches its next new file in 44 to
  60 s over 1 to 2 calls. The launch itself is 3.8 s. So the dear thing in a hand-off is rebuilding understanding.
- *Tokens in the plan's windows*: every call re-reads the whole window (cache reads 96 to 98 %), so tokens drain in
  proportion to window size times calls.
- *The person's attention*: turns that wait for him.

**5.2 Flows and loops (P51, P52).** Discover, name, write, run, check, land. A fast correcting loop inside a thread:
write, run a test, fix (a single test 1.0 s median, a full run 3.1 s, p90 58 s). A slow correcting loop: the final
check sends work back (9.6 % of helpers redone, at 0.52 of the first run: both proxies); its delay is the rest of
the job. A reinforcing loop: a larger window makes every call dearer and brings the next compaction nearer. Work sent
back after a check is a loop the bank holds no analysis of (1.4).

**5.3 Which regime of a line this is (P24, P21).** Stock is one thread: plan, look, write, run and check share one
server with no room between them. That is the no-room regime, where every stoppage anywhere stops everything and
all stoppages add: 15.8 % of W is a thread waiting on one command with no other call of its own, and 8.7 % with the
whole job idle; after a foreground helper returns, the lead's next message comes at a median 83 s with 3.9 s of
model time, the batch waiting for its slowest member (the join of P65). In this regime "the bottleneck" names no
single stage. What the rules predict for such a line: room between stages wins back the "capacity loss" (P24), and
a join yields what the equivalent line yields (P66).

**5.4 Time as capacity and time as delay (P33).** Capacity: a session is a serial server that emits tokens at a
rate the kit cannot change (fast output is out). Model time is 69 % of W; the turn that writes a file is a median
34 s and 5.7 K output tokens; 62 % of write turns write a whole file. Delay: waits on commands (21.6 % of W in calls
over 60 s), waits at joins, turns that wait for the person, and a fixed 1.3 to 2.6 s per turn. More sessions add
capacity up to the platform's limits; they do not remove a delay that sits on the path.

**5.5 What each decision knows when it is taken (P54).** Whether to split, into what, in which order and how to
check is decided today by the model at that moment, from what one window has read. A piece's size is not known
before it is done. Which files depend on which is knowable from the code without a model turn (count 3: jobs
writing 5 or more code files fall into at least as many import-connected groups as the width in 80 %); today it is
found by look turns or not at all.

**5.6 The limits, kept apart (the brief's step 2).**
*The problem's own* (they hold for any architecture):
(a) true dependence: some work needs another work's result (a shared decision before its users; a thing before its
test); the longest chain of such dependence is the least time with unlimited sessions;
(b) discovery: the job's parts are not given, and part of finding them needs the result of earlier parts;
(c) the token rate: a chain of dependent generation cannot be emitted faster than one session's rate;
(d) commands have their own run time; the longest dependent chain of them is on the path, their sum is not;
(e) acceptance: the parts must meet at least once, in one check of the whole;
(f) the person's turns; (g) the platform: sessions at once, token windows.
*Made by an architecture* (each is a choice somebody made):
one thread for everything (stock); a lead that works alone before anything is handed out; a piece equal to a file
and not divisible; one flat layer; a batch awaited as a whole; helpers that start from nothing; the check only at
the end, so unchecked work piles up between maker and check (P28); whole-file output for a small change; facts
about the code's structure gathered by model turns that a program could supply.

**5.7 Where the hours are.** Jobs over 40 minutes hold 76 % of all hours (over 240 minutes: 33 %); in jobs over 98
minutes 25 to 35 % of W is commands over 60 s and `run` is the largest class. One-file jobs are 34 % of jobs and
14 % of hours. A design that only helps many-file jobs leaves a third of jobs untouched; one that only helps short
jobs leaves most hours untouched.

<!-- design-notes: end of section 5 -->

## 6. M2: the chart of everything the five fields offer (one row per principle or candidate part)

Columns, fixed before the first field file was opened (A3, A11): **id**; **what it is, restated without the field's
words** (function and mechanism at middle range: A12, A15, A16, A18); **home connection and what it depends on** (the
link in its own field that produces the outcome, and the features that link needs: A23 steps 1 and 2); **in a coding
session** (which of those features are absent or opposed: A23 step 3; what it must know and when: P54; how it fails:
P42); **effect on the model of section 5** (supports, refutes, refines: A19; which measure); **verdict** (filled at
M9: used where, or not used why). How each is known: a field file's account of teaching texts its session read; a
row marked "re-opened" was read by this session at the source.

<!-- design-notes: chart starts -->

### 6.1 Genetics and the cell (`arch/LANE-E.md`, read whole; 16 principles E1 to E16, 19 candidate parts E-N1 to E-N19)

| id | restated without the field's words | home connection, and what it depends on | in a coding session: what is absent or opposed; what it must know and when; how it fails | effect on the model of section 5 |
|---|---|---|---|---|
| E1 (parts E-N1, E-N3) | Work begins at many places at once with no planner dividing it: every possible start place is marked in a phase where no work runs; none is added while work runs; finished work cannot be started again; workers advance until they meet; spare start places take over a stalled stretch | "Once and only once" follows from marking and starting being apart in time, and from each stretch needing nothing but itself (a template fixes content and seam). Depends on: a template; locality; a done-state every worker sees | Absent: the template. Code not yet written depends on decisions elsewhere. Holds only for the part of a job left after the shared decisions are fixed. Places form a graph, not a line. Must know the start places before writing (a program can list many). Fails by a place not marked | Refines 5.6: "the lead works alone first" is the one-start form; only making the shared decisions is serial by nature. Time, throughput |
| E2 (E-N5) | Each small piece pays a start and a join; the join is made per piece, between neighbours, while work goes on, and is cheap only because the seam was fixed beforehand | Piece size is set by start-plus-join cost against waiting. Depends on: seams fixed by the template; a uniform join | Opposed: a code seam needs agreement in meaning. Counted: a new helper 209 s to a first write, a working thread 44 to 60 s to its next file: a start is about 150 s dearer than a continue. Fails where a seam was not named | Supports 5.1 (understanding is the dear stock). Refines 5.6(e): one join at the end is a design choice |
| E3 (E-N4) | A worker kept on its stretch does long runs fast; the same worker goes to the next piece nearby instead of a new one starting | Speed comes from not re-attaching. Depends on: workers that do not degrade along a run | Opposed: a session slows and errs as its window grows (median 111 K per turn); a run has a natural length. Must know: which places are near each other | Supports 5.1. Time, tokens |
| E4, E8 (E-N6) | Accuracy is bought in layers whose miss rates multiply only if each layer is an independent chance to reject; each layer costs time and some good product; layers are spent where an error is inherited by many products | A weak discrimination repeated after an irreversible step is an independent second look. Depends on: independence; a discriminable error | Absent: independence. A model re-reading its own output is the same draw. A layer counts only if of another kind (a program's check, a session that did not write it). With 9.6 % redo per piece, N pieces pass clean with about e^(-0.096 N): checks per piece, the dear ones on shared decisions | Refines 5.2: the slow loop's delay is the fault. Quality, hallucinations |
| E5 (E-N9) | Hold work only before a step that cannot be undone; each hold watches one named condition; finished phases cannot be re-entered | Whole-system checks sit only where a local fault would become permanent. Depends on: waiting being cheap | Opposed: a waiting session pays re-reads. So a hold stops only what depends on it. The steps that cannot be undone: freezing shared decisions, landing, handing back | Refines 5.6(e). Time, quality |
| E6 (E-N7, E-N8) | Repair after the fact needs a mark on new work and a right copy to repair from; a repairer cannot act where nothing is wrong; repair is per kind of fault and goes first where work is blocked; where a stall would cost more than an error, go on past with a marker and repair later | The mark tells which side to change; the block on correct material protects good work. Depends on: the mark; a located fault | The mark is the diff (version control). A design fault has no local signal: it goes back to the shared decisions. A marker left at the end must fail the hand-back. Counted: 15.8 % of W is a thread waiting alone on one command | Supports 5.3 (stalls add). Time, quality |
| E7 (E-N11) | Detecting and remaking are separate parts: many narrow detectors, one remake path that alone may discard work; the next stage starts on the front of a product still being made; a checker that accepts everything does harm | Narrow detectors are cheap and specific; one gated destroyer protects good work. Depends on: remaking being cheap | Opposed: a remake costs minutes (0.52 of a piece, a proxy). Pays only where detectors are cheaper than a redo and fire before others build on the fault. Half-written code may not run: "the front" is a finished function | Refines 5.2. Quality, time |
| E9 (E-N10) | Flow is set at the first step that commits work, by the amount of finished product waiting, with no controller in the loop; opposed work never runs at once | End product inhibits the first committed step. Depends on: a backlog that can be read | Carries: backlog of landed, unchecked work throttles hand-out. Two speeds: change what running workers do before starting more. Counted proxy for opposed work: 9.6 % of files re-edited by another thread | Supports P32, P21 for this system. Throughput |
| E10 (E-N12) | New information is made fast by making several whole candidates before they are needed, keeping the one that fits the real target, refining it near itself, and remembering the winner | All knowledge of the problem enters through the selector. Depends on: variants cheap, many and independent; the target present | Opposed: sessions are few, dear and alike (P45, P61). Diversity has to be made on purpose; the selector must exist before the candidates and come from the request and the code, not from a model's opinion. Never joins parts of two candidates. Not counted: how often one set of shared decisions is wrong | Refines 5.6(b): the one step that is serial by nature can be raced, not divided. Time, tokens |
| E11 (E-N13) | Selection in layers by selectors independent of the candidates and of each other: fits the shared interface; harms nothing already there (run where only the old is present); confirmed by a second selector made from the same target; edit before discard; a last catch for escapes | Each layer removes a different kind of wrong candidate. Depends on: a complete set of "what is already there" | Opposed: tests cover part of what must not change; some codebases have none: say which per job, or snapshot behaviour first | Quality, hallucinations |
| E12 (E-N14) | Pieces made with overlap carry their own join; agreement on the overlap is the check; places that look alike over more than a piece can see make joins ambiguous whatever the method; leave such a join open and report it | The join is found in the pieces. Depends on: overlap present in both; unique context | Code places carry their own address, so only look-alike places remain (pattern edits, near names). Coverage above one is affordable only at seams. A vote needs one right answer | Quality (the clean-but-wrong join) |
| E13 (E-N15, E-N18) | Marks on work from many sources let it pass one shared stage together and be sorted back; marks are spaced so a damaged one is caught, not misread | Sharing a fixed-cost stage. Depends on: a failure belonging to one piece | Fails where a failure belongs to a combination: split the pool. Marks allow ownership below the file. Spacing matters only for names a model writes from memory | Refines 5.6: a piece need not be a file. Time (the check), quality |
| E14 (E-N16) | Control of the rate is shared by all steps, the shares sum to one, they belong to the whole and move when any step changes; at a branch more capacity on one side can lower the whole; make every stage answer its queue except one chosen valve | Summation theorem. Depends on: steady state, small changes | A job is a transient: use the serial-chain form (share of time on the path; this is Amdahl's law; checked against `ceiling.txt`). More helpers draw on shared things (the check, the lead's wakes, the landing line) | Supports 5.3 and P21, P24. All measures |
| E15 (E-N17) | When one round cannot be shortened, start the next before this one ends; stages run coupled only at matched rates; a stage pushed faster than the next can absorb makes errors | Overlap of rounds on a fixed template. Depends on: the next round not needing this round's result | Opposed: a job's phases often depend on each other; then the overlap is a bet with a redo price | Refines 5.6(a). Time |
| E16 (E-N19) | Help in tiers of rising cost, each taking only what the cheaper left; unfinished work must not get mixed into other work; overload is met by more capacity, then shedding, then stopping | Most work needs no help; the permanent fault is the tangle. Depends on: cheap tiers | A tier costs minutes: few tiers. Unfinished work stays out of the shared tree until it passes | Quality, time |

Where the field stops, in its own file's words: the cell parallelises copying, not designing; variants are never joined into one product; molecules are cheap, alike, memoryless and wait for free; independence and marks come free there and not here. Dropped by the field file itself as not runnable by a session: three analogies (its section 3, end).

### 6.2 Chemistry and chemical engineering (`arch/LANE-F.md`, read whole; 16 principles F1 to F16, 14 candidate parts F-N1 to F-N14)

| id | restated without the field's words | home connection, and what it depends on | in a coding session: what is absent or opposed; what it must know and when; how it fails | effect on the model of section 5 |
|---|---|---|---|---|
| F1 (F-N1) | Plan backwards from the finished thing, as a tree of cuts, assuming no starting point; the plan is the list of joins (where separately made parts will meet, each with a known way to make them fit), details of the parts left open; the two sides of a fixed join are independent | A cut is allowed only where a join of known scope exists. Depends on: the target fully known; a catalogue of joins | Absent: the target is partly found while working; a join fits only if written exactly (a signature, a schema, a test). Applies from the moment the shape of the change is fixed. A piece is what lies between joins, not a file. Stop cutting when a piece exists already or is one write | Refines 5.6: "a piece is a file" is a design choice. Refutes "the plan must be complete before anything starts". Time |
| F2 | Cut where a reliable join exists and both sides come out clearly simpler than the whole; a cut that leaves one side as hard as the whole is no cut | Balance shortens the longest chain. Depends on: size visible on the target | Absent: the size of code not yet written is not visible. Counted: the largest piece is 2.1 times the mean and holds 21 % of the work after the front. Count first whether edit sites, callers or tests predict piece time | Supports 5.6 (largest piece). Time |
| F3 (F-N4) | Loss and time compound along the longest chain of dependent steps, not over the number of steps; pairwise joins in a tree give depth about log2 n; each part must be exactly right before it is joined, or the join multiplies the ambiguity | Depth, not count, carries the loss. Depends on: fragments exact; two-partner joins | Changed: a failed step is a whole redo, not a lost fraction. An n-way end join that fails can have its cause in any pair; a failed pairwise join names its pair. Price: a check per level. Not counted: how often the single end join fails | Refines 5.6(e): one check of the whole is needed; one join of everything at once is not. Quality, time |
| F4 (F-N12) | Keep the assembled thing simple until late; take the doubtful step first, small, on cheap material; hold a second way for each step | Loss is put where it is cheapest. Depends on: knowing which step is doubtful | Not known beforehand which piece is the doubtful one (not counted) | Refines 5.2. Time, quality |
| F5 (F-N8) | Interference inside one object is met first by the order of work, then by a tool that can only touch its own place, and only last by a guard; a guard costs two steps a place, so one kind on many places, put on once and lifted once; chosen after the plan | Guards are overhead. Depends on: guards whose behaviour is known | A session leaves a guarded place alone only if a hook or tool enforces it. The field has no two hands on one object: its answer is separate vessels | Supports own copies per piece. Quality |
| F6 (F-N5) | The hand-over between steps costs more than the steps; steps that depend on each other are run by one worker with no hand-over; the price is no checkpoint inside the run | The fixed cost per hand-over is removed. Depends on: a vessel that does not fill | Opposed: a window fills and its turns slow (1.3 s under 100 K, 2.6 s over 200 K). Counted: 209 s against 44 to 60 s. A check must stand at the end of each such run | Supports 5.1. Time, tokens |
| F7 (F-N7, F-N13) | Put every piece in the same frame so that one mechanical clean-and-filter fits all, with no judgment; where nothing can be checked between steps, spend more than one attempt's worth to get each step right | Sameness makes the filter mechanical and many runs at once possible. Depends on: the filter separating right from wrong physically | The filter is only as sharp as a codebase's checks; without tests the kit brings them (build, types, a check written with each join). "More than one attempt" means separate attempts and a selection, never two writers on one copy | Refines 5.2 (the fast loop without a model turn). Quality, time |
| F8 (F-N9) | One operation valid on every member of a set is applied to all at once: operations grow as a sum, results as a product; products are kept apart by place, or by a mark made alongside | Depends on: the same operation valid everywhere | Carries: one scripted edit over many sites; an own copy per piece. Sites differ in small ways: failures go back to a writer. Dropped by the field file: a mixture of variants in one pot. Not counted: the share of a job that is one edit repeated | Refines 5.6: output tokens for repeated edits are not a limit of the problem. Time, tokens |
| F9 (F-N14) | Where one step is far the slowest, everything before it waits and nothing after it matters; a helper that works through a fixed number of places saturates: once they are occupied, more input adds nothing | Depends on: one step far slower; many events | The lead is one such place: its next message comes 83 s after a helper returns with 3.9 s of its own model time. Remedies: more such places; hand-out and taking-in by a program. Fits long jobs only | Supports 5.3 (the join). Throughput |
| F10 (F-N2, F-N3) | Invent level by level, coarse first, each finer level hidden inside a box; a box whose border is fixed can be worked on without the rest; the estimate of the gain can only fall as detail is added, so stop at the first level where it is too low; what touches every box is a last level of its own | A level can be boxed exactly when its inside does not touch the rest. Depends on: independence known | Opposed: code has hidden couplings; the border must be checked, and going back costs the same currency as doing. A box can be given away while the lead goes on. A small job stays in one session, decided first | Refines 5.6: the front is not one serial block. Time |
| F11 (F-N6) | No part is asked to be complete: the maker is run where it does only right things, a sorter behind it tells done from not done, and only what did not pass goes back | Accuracy is put on the sorter. Depends on: what did not pass being unchanged | Opposed: a failed attempt leaves partial edits (revert or report); a session's errors include wrong work that passes a weak sorter. The loop carries 1/p of the work (about 1.11 at the redo proxy). Back to the same worker while it holds the context | Refines 5.2: the missing fast loop per piece. Quality, time |
| F12 | Whatever enters a loop and has no way out builds up: every loop back needs an exit | Conservation. Depends on nothing field-specific | Carries whole: a piece that failed a computed number of passes leaves by another path; a window is such a loop and a fresh session is its exit | Supports P53. Quality, time |
| F13 (F-N10) | Near capacity a loop back snowballs; set the pace at the place that limits, let it pull from a small stock in front, fix how much is in the loop back | The rate-setting point decides every other stock. Depends on: steady flow of many like units | Fits long jobs. Which place limits must be found per job | Supports P21, P32, P67. Throughput |
| F14 | Control in layers by speed: a fast local loop under a slow one; correction after an error needs no model, action before it needs a good one | As P56, P60 | The check nearest the write is the inner loop; the whole-job check should see only what no inner loop can | Supports P56 to P60 (same statement) |
| F15 | The cycle is the slowest stage over its parallel units; a stock between stages lets each run at its own pace; short neighbours are merged; small output stays in one vessel | Depends on: stage times known from a recipe | Not known beforehand: use the job's own running medians. Gives the grouping rule (short neighbouring pieces to one worker) and the size gate | Supports P24, P25, P69. Time, efficiency |
| F16 (F-N11) | Checks in order: the cheap one that rejects most first, the hard one last on what is left; as few as possible inside a loop; clean the input only of what would spoil everything | Depends on: each check's reject share and time known | Measured on the first pieces of a job | Supports P35 to P37. Time |

Where the field stops, in its own file's words: it plans against a target fully drawn and a catalogue of joins; its numbers are fractions of very many molecules; plants are designed for steady state; planning is nearly free there; the planning itself is not parallel; no object is worked on by two hands; people decide the plan before anything runs.

### 6.3 The structure of code and of work (`arch/LANE-C.md`, read whole; 18 principles, here C1 to C18 for its A1 to A18; 6 candidate parts C-D1 to C-D6; its section E on a learned part)

| id | restated | home connection, and what it depends on | in a coding session | effect on the model of section 5 |
|---|---|---|---|---|
| C1 (C-D5) | A dispatcher that never leaves a worker idle while a ready piece exists finishes within work/p + span, at most twice the best, knowing only which pieces are ready; this holds for a graph that unfolds while it runs | The chain argument: whenever a worker idles, another is on a chain. Depends on: precedence known for ready pieces; no start cost, no wrong precedence, no redo in the model | A wrong "independent" is a conflict with a redo, not a relaxed order. Anomalies: more workers or fewer dependencies can lengthen the finish | Supports 5.6(a). Rules out waiting for sizes or a full plan |
| C2 | No schedule beats max(work/p, span); the span belongs to how the work is decomposed, not to the job: restructuring the dependences lowers it | A chain of sums becomes a tree of depth log n; a serial loop nest becomes parallel by reordering. Depends on: the freedom to restructure | The 3.08 ceiling is the span of the earlier model of a job. Not counted: the true span of any past job | Supports 5.6 (limits made by an architecture). Time |
| C3, C7 (C-D1) | Dependencies found while working are the normal case; systems in use run without a full plan: over-approximate before, restart, or suspend, by redo cost against wait cost; work whose inputs changed is cancelled at once; the plan grows from each landed change | Registered requests: a missing input stops the function and it runs again. Depends on: every input requested through the system | Pieces handed out as named; a planning phase that must finish first is ruled out, except closure-over-a-graph jobs with known seeds | Supports 5.6(b). Time |
| C4 (C-D6) | Independence can be proved by analysis where the accesses are known; data can only refute it; outside that, assume dependent | A dependence needs two accesses to one place, one a write. Depends on: accesses registered | A session's writes by tool are seen exactly, shell writes are not (10.2 % of W); reads are seen at file grain; unregistered: shell reads, the brief's content, the model's memory. Forces: write sets declared and enforced so that disjointness is proved | Refines 5.5. Quality |
| C5, C16 (C-D2) | Pieces depend on summaries (signatures, schemas, shared decisions), not on bodies; a fixed shared part lets pieces run apart; when a shared part must change, change it as add-new, move users, remove-old, so users move independently; group edits that depend on each other into one piece that lands alone | The summary layer is stable over body edits. Depends on: the summary really fixed | An interface step before parallel writing; a check at the join. Rules out splitting on file borders alone | Supports E1, F1 (the same statement from code's own field). Time |
| C6 | A dependency or impact estimate is safe when it over-reports and useless when it misses; adequacy first, sharpness second; prune by checking, not by a distance cut-off | Depends on: the cost of over-reporting being bounded | A part that predicts structure is biased to over-report shared parts; the part behind catches misses | Quality |
| C8 | Split at the coarsest level that is independent, and no finer than the start cost; keep the unit of redo small; hand out the oldest unstarted piece after work worth k times the start cost | Fine splits "can even lead to slowdowns"; the outer split needs a whole-program view. Depends on: a known start cost | The whole-repository view is what the lead lacks at its start: a code graph gives it. A helper's start cost is not separable from the piece's own work (count 13) | Supports 5.1. Time, efficiency |
| C9 | When a redone thing comes out unchanged in what others see, release what waits on it; this is engineered by the summary layer; mark what the job does not touch as stable | Depends on: a diff of summaries, which a program can do | A syntax-tree diff per landing says whether a signature moved. Misses behaviour changes that keep the signature | Time (fewer false waits) |
| C10, C13 | Parallel and incremental schemes are correct only for pure, registered work; a model's plan and output are neither: so a checker that is not a model behind every model-made thing, and a slower judge for what the checker cannot settle; never cache a model's output | Depends on: determinism, which sessions lack | Forces an oracle at the end and the cheapest check per piece where one exists | Quality, hallucinations |
| C11, C15 (C-D3) | Facts about code come in layers of rising cost: syntax per file (needs no build, runs side by side), names bound across files, full analysis (needs the build), tests; each covers the cheaper one's blind spot; cheap exact test first, exact one behind, results kept | Depends on: language (strong for typed code, weak for dynamic) | Trust measured per repository; an oracle behind. None sees behavioural dependence | Refines 5.5: structure can be supplied by a program. Time, quality |
| C12 (C-D4) | Finding what a request touches is two problems: the starting set needs understanding; growing it is mechanical (dependencies, history); the "right" set is not unique | Depends on: concept names findable | The model supplies the start; graph and history expand it. A predicted file set is never a declared write set | Supports 5.1 |
| C14 | Only "B needs what A writes" orders work; two writers of one place who do not read each other get own copies and a merge; adding entries to a shared list is own copies and a combine step | Private copies remove false order. Depends on: classifying each shared file | "Two pieces edit the same file" is not a dependence by itself | Refines 5.6(a): the path holds true dependence only. Time |
| C17 | Where pieces rarely interact and are mostly right, check several together and find the culprit after | Depends on: narrow, mostly right changes | As E13. Applies to long jobs with many pieces | Time (the check) |
| C18 | Regenerate rather than merge where generation is cheap | Depends on: a script generating the change | Only for pieces a script or a short brief can redo | Time |
| C-E (learned part) | A trained predictor is not justified as the decider of independence or of the pieces; the starting set is the language model's with retrieval and a map; the expansion is the graph's, untrained; a trained part earns a place only if a count shows decisions bounded by the starting set's recall | The owner's record: learned forms within about 0.015 of counting; transfer across repositories not proved (N 8.4) | Refuted if it does not beat counting plus retrieval on repositories never trained on (D 7.2) | None on speed |

Where the field stops, in its own file's words: none of its systems decides, while a model-made job runs, how to stage and split it so that true dependences alone order its pieces.

### 6.4 The job-running software of genetics and chemistry laboratories, and scheduling theory (`arch/LANE-A.md`, read whole; 9 principles, here W1 to W9 for its 1.1 to 1.9; 9 candidate parts W-N1 to W-N9)

| id | restated | home connection, and what it depends on | in a coding session | effect on the model of section 5 |
|---|---|---|---|---|
| W1 | Two numbers bound every schedule: total work over workers, and the longest chain of dependent work; a dispatcher that never idles while something is ready is within twice the best, online; only three things lower the chain: remove an edge that was no real dependence, split a node on it, make its nodes faster | As C1, C2 (one statement, two fields). Depends on: ready nodes exposed at once | "The front before every piece" is an edge the earlier model put in. Not counted: the real dependence graph of any past job | Supports 5.6. Time |
| W2 | Idle workers take unstarted work themselves, the oldest and largest piece; each take pays a reload of what the piece needs | Depends on: reload small against the remaining work | The reload is the dear part for a session (209 s, 17 calls). Only unstarted work moves; never a small piece | Supports 5.1 |
| W3 (W-N4) | A task must be long against its own overhead; every engine merges short tasks; none splits a task: where to cut is the author's knowledge | Fixed overhead per task. Depends on: run times known for merging | The overhead of one more session is its own reading. The median piece is 43 s, far below it: most past "pieces" are below the grain of a separate session unless the reading is removed. Splitting needs a part that reasons | Supports 5.1; refines 5.6 ("a piece is a file"). Time, efficiency |
| W4 (W-N1) | Work starts the moment its inputs exist; there is no plan phase; needs every dependence to be a declared value; one wrongly placed wait makes the whole serial | Depends on: declared inputs and outputs; no side effects | Opposed at the root: every piece reads and may write one repository. What survives: start when the needed facts exist; no wait between handing out independent pieces; make a piece's needs explicit | Supports 5.3 (a wait on the path). Time |
| W5 (W-N2, W-N3) | A graph not known at the start is handled three ways: re-plan at a marked point; a step returns an edit to the graph (add, insert before my dependents, cancel); plan a sub-job only when reached. What lies below an unresolved finding cannot start | Depends on: the step that finds work being able to describe it | A session that finds three more places can write their briefs; a finding that returns prose, not a list, cannot be expanded by a program. Resolve findings early and several at once | Supports 5.6(b). Time |
| W6 (W-N7) | Finished work is kept under a key of everything it depended on; a failure reruns one step | Depends on: deterministic steps, complete keys | A session is not deterministic and reads state outside any key: keep the result, never re-run to rebuild; a kept result can go stale after another piece's write | Quality, time after failure |
| W7 (W-N5) | Of the ready work start what has the longest chain behind it; a finished task's dependants go first; open new work only as running work finishes; never take over a running task | Depends on: an estimate of length (else a count of descendants) | Start the longest command or piece first and fill its wait with the rest | Supports P32, P31. Time |
| W8 (W-N6, W-N9) | The part that decides and the part that runs are separate; the runner starts, watches, collects and retries with no judgment; the decider sees results as they complete; reasoning parts sit inside a graph of deterministic parts ("put agents where reasoning is required; everything else is deterministic") | Each side replaceable and trusted with different things | Stock gives the lead both roles at every turn. The lead's per-result turns (3.9 s of model time, 83 s to the next message) leave the path when a program collects | Supports 5.3, 5.5. Time |
| W9 (W-N8) | Learning inside the engine: the light form is a running estimate of run time per kind of task; a learned scheduler needs the graph, durations and a faithful simulator | Depends on: many like tasks | A coding job has neither graph nor durations at its start, and no simulator of sessions exists. Only the light form carries | None on the shape |

Where the field stops, in its own file's words: none splits a task; none has a worker whose start is mostly its own reading; none lets a task's inputs be the whole shared state other tasks write; none moves work in flight; none learns from the work what the graph is. Its one open question (warm workers that keep state) is taken up in section 12.

### 6.5 AI agent systems as built (`arch/LANE-B.md`, read whole; 15 principles G1 to G15, 14 candidate parts K1 to K14)

| id | restated | home connection, and what it depends on | for the kit | effect on the model of section 5 |
|---|---|---|---|---|
| G1 (K1) | In every shipped system the decisions (split, size, width, order, slow part, take-in) are the model's judgment at the moment, or code fixed before the run; at run time code only counts and caps | The builders' own tables and pages. Depends on nothing | The kit's schedule runs as a program at fixed points (hooks, the workflow runtime); the model is asked only for what a program cannot know: the content of the split and of each piece. Counted: a helper ran before the lead's first write in 10.5 % of jobs | Supports 5.5. All measures |
| G2 | A group awaited as a whole runs at its slowest member; results must come back one at a time and the next hand-out must not need a model turn | Three builders hit it and changed design | As P65. Counted: 83 s to the lead's next message, 3.9 s of it model time | Supports 5.3. Time |
| G3 (K13) | Sessions cannot be asked to coordinate through state they keep themselves (locks, status): claims, order and completion are kept by a program from observed facts; unknown stays unknown | "20 agents ... throughput of 1-3"; status computed at read time from durable facts | Carries whole | Quality, throughput |
| G4 | One part, one role: a part that plans, hands out, checks, merges and judges degrades | Builders' failures. Depends on nothing | Planning, dispatch (a program), integration and checking are separate parts; the planner's window holds decisions only | Supports P18, P64 |
| G5 (K2) | Actions carry unstated decisions; writers side by side clash unless every shared decision has one owner fixed before the split; a compiler or type check is the cheapest way to tell everyone | Builders' failures and fixes | As E1, F1, C5: four fields, one statement. Not counted: how often pieces share a decision | Supports 5.6(a). Quality |
| G6 (K4) | A central integrator is a queue everything waits at; integrate on conflict only; reshape a place many must write | Builders' failures | As F9 (one occupied place). An integrator off the path | Supports 5.3 |
| G7 (K5, K11) | The check sets both quality and how many can work: a full gate on every piece serialises; no check lets faults spread; one indivisible failing check cannot be shared out (a fault localiser makes it many) | Builders' failures | The check is designed with the schedule: what each piece is checked against as it lands, what runs once at the end | Supports P28, P29. Quality, time |
| G8 (K3, K8) | A fresh worker pays an orientation cost in model turns; systems pay it down by carrying context in: verifiable locations (files, lines, symbols), never a summary; a fork where the parent holds the context | "A fast model summary can ... mislead the smart model" | Counted: 13 turns, 17 calls, 92 % model time; the fork measurement here showed fewer calls and no faster first write (one start per arm) | Supports 5.1. Time, tokens |
| G9 (K7) | With many workers the machine sets the pace: builds, tests, disk and locks need slots beside session slots | Builders' accounts | Counted: `run` 25 % of W; 8.7 % of W the whole job idle on one long call | Supports 5.4. Time |
| G10 (K6, K10) | A check is strongest from a separate part with a clean window and other inputs; the writer filters its findings | As P45, E4 | A fresh checker beside the writers; a learned critic is a prediction and never replaces a real check | Quality, hallucinations |
| G11 | Scope stated in numbers changes behaviour; constraints work better than instructions | Builders' accounts | Each brief carries objective, boundary and output form; sizes are computed numbers | Quality |
| G12 (K9) | Loops and stalls are caught by a program watching the event stream; none copies a slow but progressing piece | Builders' detectors | A watch part in code; the slow-but-progressing piece stays open | Time (the tail) |
| G13 | The unit of work is the unit of checkpoint and retry; finished work must not run again | As P9, P10, W6 | Pieces keyed, results kept as they land | Time after failure |
| G14 (K14) | A pipeline found by search is fitted offline to one score on one class of tasks; thousands of whole-job runs; the searched system games a check it can reach | The systems' own pages | Not a run-time part; last, after the kit runs and a corpus exists | None on the shape |
| G15 (K12) | Failure is answered at the smallest scope that can fix it, each level with a counted budget: retry the piece, change or split it, re-plan what is left | As P19, E16, F12 | Splits happen on failure only in every system read | Quality, time |

Where the field stops, in its own file's words: none computes split size, width and order from measurements; none starts coding pieces while the plan is still written with the next hand-out in code; none backs up a slow piece; none schedules build and test slots with sessions; none localises faults without a hand-built oracle; no shipped system learns its own orchestration.

**The chart read as a whole (findings, A11; no solution yet).** (1) One statement arrives from four fields that did not read each other: parallel work is safe only after the shared decisions are fixed in one place, and what is serial by nature is only that step (E1, F1, C5, G5). (2) A second from four: the dear thing in a hand-off is the reload of understanding, so work is kept with a warm worker along a dependent chain and split only between independent branches (E3, F6, W2, W3, G8); the counts agree (209 s against 44 to 60 s). (3) A third from five: a sorter directly behind each writer, cheap and of another kind than the writer, with the dear checks on what is inherited (E4, E7, F7, F11, F16, C10, G7, G10). (4) A fourth: nothing awaited as a group, and the run-time decisions in a program (W4, W8, G1, G2, F9). (5) Offered by one field only: the race of several whole candidates for the shared decisions with a selector built beforehand (E10, E11); one operation over many sites (F8); the falling estimate with an early stop (F10); proof of independence from declared write sets and the removal of false order by own copies (C4, C14); marks for a shared check (E13, also C17). (6) Empty cells: no field analyses work sent back after a check as a rate (as 1.4 said); no field has two hands in one text; no field decides the split of one job from measurement while it runs.

<!-- design-notes: chart ends -->

## 7. M3: what must be done to a job (functions before forms; A12, P42, P64)

| function | input | output | must know, and when | how it fails; what the failure costs |
|---|---|---|---|---|
| know the code's structure | the repository | facts with locations: what is defined where, who uses it, which tests touch it | nothing about the request: can exist before the job (P37) | stale or blind (dynamic code): a place is missed; cost: found late as a failed check |
| size the job | the request, the facts | one session, or the full line | a first estimate, in the first turn | small job sent wide: slower than stock; large job kept narrow: no gain |
| find what the request touches | request, facts | candidate places | the request | misses; the rest is found during the work (the discovered set) |
| fix the shared decisions | request, places | the written joins: what each place must do, the exact form of every seam, the check each piece must pass | enough reading to decide; serial by nature | a wrong decision is inherited by every piece: the dearest failure |
| cut and hand out | the joins, the facts | pieces with their write sets and needs | which places are ready | a hidden coupling: clash or wrong clean merge |
| write | a piece, its locations | a change in its own copy | its part of the joins | wrong work; stuck; slow |
| sort each piece | the change, the checks | passed, or not passed with the failing place | the checks | a weak check passes wrong work |
| send back, repair, give up | a located failure | a repaired piece, or an exit | how many passes are worth it | endless retries; a tangle |
| join | passed pieces | the tree with all of them | which failures belong to which piece | clean but wrong joins |
| check the whole | the joined tree | pass, or faults named by piece | the acceptance checks | faults found only here cost the most |
| run commands | a command | its result | nothing | a session waiting on it |
| decide what starts next | observed facts | starts, wakes | ready places, free slots | idle workers; too much open work |
| carry understanding | the joins, locations | a worker able to write at once | what the piece needs | the worker re-derives it: 208 s |
| hand back | facts | done and not done | the facts | claims the facts do not support |

## 8. M4: five architectures of different kinds, on one sheet

Sources (A5): theory (work and span; the regimes of a line), the logic of this case (section 5), the fields. Each is
a class with parameters, not one design (A13). Representations used (A26): stages with the form between them; stocks
and loops; functions mapped to parts.

| | I. Lead and helpers (the present design) | II. One warm line, everything else off its path | III. Shared decisions first, then many writers | IV. Race of whole attempts | V. Streamed hand-out with no fixed decisions |
|---|---|---|---|---|---|
| kind | fork and join around a model lead | a single line with room put between its stages; one writer | plan backwards as joins, then start at many places; a sorter behind each writer | redundancy: k sessions each do the whole job, a selector keeps one | the graph unrolls while it runs; conflicts repaired afterwards |
| stages | lead's front; file-sized pieces to fresh helpers; one check | one session; commands beside it; structure facts from a program; repeated edits by script; read-only helpers | map; gate; joins; writers on own copies; sorter per write; landing in batches; one whole check | k attempts; selection | planner names pieces as it reads; a program hands out; results return one at a time; merger on conflict; final repair pass |
| fixed before the run / decided in it (P30, P37, P56) | nothing before; everything by the lead's turns | the map before; the rest by the one session | the map before; the joins as a plan; pace, claims and wakes by a program from the present state | the selector before | nothing before; hand-out by a program |
| cheap broad stage before a dear one (P35) | none | the map before look-ups | the map (over-reports) before the planner (decides); cheap checks before dear ones | none | none |
| where defects arise, where caught, what lies between (P28, P41) | in each helper; caught at the end; a whole job between | in the one session; caught in its own loop | at each write; caught at that write; the shared decisions get the dear check | per attempt; at selection | at each write; at merge or in the final pass; many pieces between |
| where work waits (P25, P32) | at the lead (join), at the largest piece | on commands, unless filled | before the landing check; pace set there | nowhere | at the merger and the final pass |
| joins (P65, P66) | one, of everything, awaited as a group | none | one per batch as pieces arrive; one whole check at the end | none | on conflict only |
| side by side, and how alike (P45, P61) | helpers, alike | none | writers alike, so every check is of another kind | attempts alike: one design, one model | workers alike |
| largest part that runs alone | the front, then the largest file-piece | the whole job | the shared decisions; then the longest run of dependent places | the whole job | the planner's stream |
| what caps the whole | front + largest file-piece + check + a reload per helper: made by the design | one session's token rate on the whole job: made by the design | shared decisions + longest true chain + one check + the platform: the problem's own, plus the worker's start | the fastest of k alike attempts: one session's rate | clashes of unstated decisions and their repair |
| weak at, and what covers it | the front (nothing); late errors (nothing) | jobs with many independent parts (nothing inside it) | small jobs (the gate sends them to II); targets found while working (V's growth: pieces added through the planner); wrong shared decisions (dear check; IV at that one point) | alike failures (nothing) | split decisions (nothing but III's first step) |

Followed only far enough to judge (A25): II, IV, V. Carried to detail: III with II inside it.

## 9. M5 and M6: criteria first, then the candidates against the evidence, read for what speaks against

**Mandatory (screen).** m1 a small job is not made slower (a gate exists); m2 any codebase: nothing trained on the
repository, and it still works, weaker, where there are no tests; m3 no fast output; m4 a session can run it with what
the platform gives today; m5 one check of the whole before the hand-back. All five candidates pass m3 to m5; I and V
have no gate of their own (m1); IV passes all.
**Telling apart (scales stated).** c1 what caps the whole: the problem's limits only, or limits made by the design
(named); c2 share of hours it can act on, by size class; c3 pieces written between a wrong write and its detection;
c4 what it must know before it can start, and whether that is knowable then; c5 parts and rules; c6 what happens when
a shared decision is wrong or the target is found while working; c7 tokens, reported.

| evidence (how known) | I | II | III | IV | V |
|---|---|---|---|---|---|
| jobs over 40 minutes hold 76 % of hours (count 15, ceiling table) | fits | **against**: its ceiling from counts is about 1.2 to 1.4 | fits | **against**: about 1.2 at most (count 11's spread) | fits |
| one-file jobs are 34 % of jobs, 14 % of hours (count 15) | against | fits | against, alone | neutral | against |
| a fresh helper needs 208 s and writes one file; a warm thread 44 to 60 s (count 13) | **against** | fits | fits (runs) | neutral | against |
| the lead's next message comes 83 s after a return, 3.9 s of it model time (count 15); P65 | **against** | neutral | fits | neutral | fits |
| 9.6 % of pieces redone; with n pieces a clean job has chance e^(-0.096 n) (count 2; calculation) | **against** | fits | fits | neutral | **against** |
| writers side by side clash on unstated decisions (lane B: three builders' accounts, re-opened) | **against** | fits | fits | fits | **against** |
| copies of one design fail alike (P45, P61, re-opened) | neutral | neutral | forces checks of another kind | **against** | neutral |
| 15.8 % of W is a thread waiting alone on a command (count 15) | neutral | fits | fits only with II inside | neutral | neutral |
| the largest piece is 2.1 times the mean and holds 21 % of the work after the front (count 15) | **against** | neutral | fits (places, unstarted work taken over) | neutral | neutral |
| the front is 12 % of W and 38 % of the present limit (ceiling table) | **against** | neutral | partly: the shared decisions stay on the path | neutral | fits |
| the target of some jobs is found while working (lane F's own limit; assumption 3) | neutral | fits | **against** for those jobs | fits | fits |
| independence is proved only from declared write sets; shell writes are unseen (lane C; count 1) | against (one checkout) | fits | fits (own copies) | fits | against |
| jobs with 5 or more code files fall into at least as many import groups as the width in 80 % (count 3) | fits | neutral | fits | neutral | fits |

An item that fits all tells nothing and is left out (A7). Ranked by the evidence against: IV falls (two decisive
items); I falls (six items, each a limit its own design makes); V falls as a whole (three), its hand-out by a program
survives; II falls as a whole on one decisive item (most hours are out of its reach) and survives as the line every
session runs and as the whole pipeline for a small job; III has two items against, each covered by another candidate.
So the choice is a pipeline, chosen function by function (P72): III as the spine, II inside every session and alone
below the gate, V's event-driven hand-out as III's dispatcher, IV only at the one inherited step and only on a count.
Conflicts reconciled by context (A22): "plan first" (lane F, lane B's SWE-AF) against "no plan phase" (lanes A, C,
Cursor's account): the first holds for the shared decisions, the second for everything else.

**The items that carry the result, re-opened at their source by this session (A7, A9).** P24 (transfer-line notes,
slides 16 to 24 and 36 to 42); P65, P66 (assembly notes, slides 6, 21 to 24, 36 to 40); P28 (quality notes, slides 9
to 13, 52); P41, P45 (fault-tolerance chapter, the two passages); P61 (the variance formula 15.1 and its sentence);
P71 (Ulrich chapter 6, system-level design, detailed design, test and refinement); A23 (the two conditions, in
Bartha's words). From the fields' kept texts: licensing and firing and the spare origins (replication chapter); the
squared error of a proofreading step (the course notes); the bond-set (synthesis notes 1); linear against convergent
and its stipulation (the efficiency chapter); recycle and purge (the recycle slides); the black box and the weak
coupling (Douglas); privatisation (the compiler lecture, slides 36 to 40); "to prove independence but not dependence"
(the parallelisation lecture); Cursor's "bottlenecked by the slowest worker", the hand-off as a follow-up message and
the 100 % correctness passage; SWE-AF's "4-8 LLM calls"; the pilot definition (one paper's abstract and first page,
for the definition only); the `pipeline()` passage of the workflow page. All confirmed the notes' and the field
files' wording. Taken from the notes and the field files without re-opening: every other rule and principle used.

**The transfer test, in writing, for each part that comes from another field (A23; standing after it: worth testing,
and new development, A13).**

| part | the connection in its home field | what that connection depends on | missing or opposed here | what is carried |
|---|---|---|---|---|
| mark start places, then start at many; open borders (E1) | once-only and safe many-starts follow from marking and starting being apart and from a template fixing each stretch | a template; no new start places during work; a visible done-state | no template for unwritten code; places are found mid-job | only after the shared decisions exist; once-only comes from a ledger a program keeps, not from the phases; new places enter through the planner |
| warm runs, no hand-over along a chain (E3, F6) | the fixed cost of re-attaching or of a work-up is removed | a worker or vessel that does not degrade | a window fills and slows | runs of bounded length; the direction is also counted here (209 s against 44 to 60 s), which is the stronger ground |
| layers by inheritance (E4, E8) | miss rates multiply because an irreversible step makes each look independent | independence | a model's second look is the same draw | only layers of another kind count; the dear ones on the shared decisions |
| the plan as joins, parts exact before joining (F1, F3) | both sides of a cut are independent because the join is of a known kind | the target fully known; a catalogue of joins; yield as a fraction | the target partly found while working; a failed join loses nothing (it is refused) | joins written exactly; exact before joining; not carried: the tree of pairwise joins |
| sorter, way back, exit (F11, F12) | a low yield per pass becomes a high one because what did not pass returns unchanged; what cannot pass must leave | unchanged return; a sorter that tells done from not done | a failed attempt leaves edits; a weak sorter passes wrong work | own copies, back to the same worker, an independent check after the loop; the exit carries whole (conservation) |
| pace set at the limiting place (F13) | near capacity a loop back feeds itself | steady flow of many units | a job is short and has few events | long jobs only; the same rule stands in the bank from a line of stages (P32, P67) |
| marks through a shared check (E13) | one fixed-cost stage serves many sources | a failure belongs to one source | interactions belong to none | split the batch on such a failure |
| one operation over many sites (F8) | results grow as a product while operations grow as a sum | the operation valid on every member | sites differ in small ways | failures go back to a writer |
| level by level with an estimate that only falls (F10) | added detail adds cost, never value | a bound that is monotone | finding more places can raise the bound | decided at two fixed points, cheapest first; a job kept narrow can be widened later by the dispatcher's own rule |
| several whole candidates and a selector (E10, E11) | all knowledge of the problem enters through the selector | variants cheap, many, independent | sessions dear, few, alike | only at the one inherited step, only if a count shows a single attempt is often wrong, with made diversity |

## 10. M7: the chosen pipeline reviewed as a system

- **Stocks.** Places marked and not claimed; places in work (at most one per worker: the tokens of P32); written and
  not sorted (none by design: the sorter runs at the write); passed and not joined (the one buffer, in front of the
  landing check); joined. Understanding is held in the written joins (kept) and in each worker's window (thrown away
  at the end of a run: P47).
- **Loops, each with its delay and what its model leaves out (P52, P58).** Inner: write, sort, fix; seconds; leaves
  out faults no cheap check sees. Middle: landing check, the piece at fault, back to its worker or up the ladder;
  minutes; leaves out faults that belong to two pieces (answered by splitting the batch). Outer: a shared decision
  changes, its places are re-opened; the dear loop; it leaves out how many places a change touches. Pace: the count
  of passed-and-not-joined pieces throttles new starts; it leaves out that check time varies.
- **How the system answers the change (P21, P51).** Relieve the writing and the pile moves to the landing check
  (answer: batches, P69's room in one place); relieve that and it moves to the planner's naming of places (answer:
  the map and finders), then to the platform's session limit and the plan's token windows, which are not the kit's
  to relieve. More writers do not raise bad work per detection while the sorter stands at the write (P28). The only
  place every branch waits is the last whole check (the problem's limit e); the longest run sets the end, so idle
  workers take a slow run's unstarted places (P65: follow the empty input back).
- **Sizes are computed from measured rates, never guessed (P25, P31, P70).** Run length; workers at once (a flat best
  range, P67: too many is as bad as too few); the buffer before the landing check; passes before the exit.
- **Simplicity (P18, P34, P50).** Eight parts; each answers "what breaks without it" in the hypothesis.

## 11. M8: the choice attacked

Assumptions the choice needs (A8): each with how sure, why, and what would undo it.
1. *A worker handed its part of the joins and exact locations writes far sooner than 208 s.* Unsure. For: helpers
   with 1 to 3 calls before their first write took a median 26 s (count 13); a builder reports 4 to 8 model calls for
   a fully scoped piece. Against: the fork run here showed no faster first write (one start per arm). Undone by: a
   median above about half the fresh figure.
2. *The shared decisions of a many-piece job can be written early and are a small part of its work.* Moderately sure:
   builders do it; not counted here. Undone by: a step as long as the stock front, or changed after work started in
   a large share of jobs.
3. *A planner can name places finer than files.* Not counted. Undone by: places per job no more than files per job.
4. *A cheap check per write exists or can be brought.* Sure for typed, tested code; unsure elsewhere.
5. *Own copies mostly join clean.* Weak evidence (his own splits). Undone by: batches that fail on joins often.
6. *His jobs stand for others'.* An assumption (it stays one).
7. *The platform lets a program take the run-time decisions.* Read in its documentation; not exercised here.
Suppose it failed, and reason back (A10): the first causes would be a slow start of every worker (1), a long or
wrong first step (2) or coarse pieces (3); behind all three stands one thing, the planner's knowledge at the start
of a job whose target is found while working. That is why the share of such jobs is measured first.

## 12. Narrowings, and what was left out (A20)

- Read whole: the five field files. Not read: their kept teaching texts, except the passages listed in section 9.
- Lane A's open question (workers that keep their state between tasks): only the definition of a pilot was read (a
  placeholder that holds a resource and is given tasks late). The concepts documents on workers that keep state were
  never fetched. So nothing here rests on that field for warm workers; the choice rests on the counts and on E3, F6.
- Left out of the design, with the reason, in the hypothesis's list of chart rows not used.
- Window at this point about 420 K of a line near 610 K by this session's own estimate; the transcript later
  showed that estimate low again (531 K at the close).

## 13. M9: written, and where each thing is (close of the design session, 1 December 2026)

- The hypothesis: `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` (twelve decisions, D80 to D91).
  `node tools/check-hypothesis.mjs` on it, run once after the last change: `ok`. Not passed by the owner.
- The verdict for every row of the chart of section 6 (used, with the decision; or not used, with the reason) is
  the hypothesis's section 13; "what each field gave" is read off it in its section 8.
- Every candidate with why it fell: the hypothesis's section 2; the matrix: section 9 above.
- The diagram: `docs/program/hypotheses/kit-architecture/` (draw.io file, SVG, PNG, the generator, a README). The
  PNG was looked at after the last build. The draw.io file was not opened in draw.io (not on this PC).
- One planned return (M9) was not needed: the matrix showed no gap that sent the work back to M3 or M4.
- Not done, said plainly: no independent checker attacked the design; no journal record (the top session adds
  records); nothing committed.
- Tokens of this session, once per message id from its transcript: 10.69 M at this point, largest window 531 K
  (limit 30 M; line near 610 K). No successor is needed for the deliverable.
