# Kit v2: why the two fields do not show in the shipped architecture (diagnosis, 7 December 2026)

Written by the session the owner opened on 7 December 2026 (Fable). A reading of the record. **Nothing was run,
counted, fetched or built.** No design is proposed here: he asked where it is lacking, what went wrong and why.
The page shown to him is the picture of this file (https://claude.ai/artifact/2zY96bJEo5yPXWuue4oB4W); this file is
the record behind it.

## 0. The owner's words (verbatim, 7 December 2026)

"I looked at the final architecture of the harness v2 design we shipped, and I'm seeing that it is not up to what I
expected. I went through the genetic engineering, DNA and protein synthesis, and the extreme, very high level research
we did, chemical engineering on a lot of fields. The results that they have in their domains and that we studied were
not properly utilized in the architecture, is the impression I got in the harness architecture v2. Although I've
already sent the harness architecture v2 for testing and building, but I've just realized that there's a big chance
that we haven't actually utilized all that valuable information. Do you understand where I'm getting at? So I need you
to actually look into where it's lacking, where did we go wrong, what mistake did we make when designing it, and why
did the design come out so generic and so simplistic and generic, when it should have been the complete opposite, with
none of the cons and very extreme high level of pros that we could even have published. I was expecting very good
results because the cross domain knowledge was very extremely valuable. Although I've archived a lot of sessions, if
you can access archived sessions, let me know, and if not, give me the option and I'll unarchive them for you. Do you
understand where I'm getting at?"

## 1. How this is known

Read whole by this session: `harness-kit-v2/ARCHITECTURE.md` and its picture; `arch/LANE-E.md` (genetics and the cell)
and `arch/LANE-F.md` (chemistry) under `research-tree/build/units/kit-speed/`; `arch/audit/AUDIT-E.md`; the briefs
`KIT-ARCH-COMMON.md` and `KIT-ARCH-LANE-EF.md`; `research-tree/build/KIT-ARCH-CURRENT.md`; the log
`research-tree/build/KIT-SPEED-STATE.md` from "The start round" to its end (every section with his words).
Read in part: the second decision record `docs/program/hypotheses/KIT-ARCHITECTURE-B-HYPOTHESIS-2026-12-02.md`
(sections 0 to 3, 8 to 15); `AUDIT-F.md` (its judgment and method); the notes file's rules A6 and A23.
Not read: the teaching texts themselves; the first decision record (taken from the audits' account and the log); the
field files for code structure, agent systems and laboratory software; the audits C, B and A; the supervisor's log.
Archived sessions: searchable and readable from this session (tested on the second design session). Every session
that mentions these fields belongs to the round of 1 and 2 December; no earlier research on them was found.

## 2. The verdict

His impression is right, with one correction. The field principles are not missing from kit v2: by this session's own
trace, nearly all of the 32 principles of the two field files (E1 to E16, F1 to F16) appear in it in some form; two
are declined outright (a tree of pairwise joins, F3; many variants in one pot, F8). They are there **flattened**: each
in the form that fits a model session as it is today, which is in every case a thing software engineering already has
a name for. What made each mechanism extreme in its own field (very many workers, cheap enough to waste, independent
of each other, working from a complete template, with known sizes) was written down as "does not hold for sessions"
and left out. And the body of research was narrower and more elementary than he remembers.

## 3. What went wrong, in the order it happened

**1. What was read is not what he first asked for, nor what he now remembers.**
- His first words (log, "The start round"): this "parallel performance engineering has been already done and published
  for genetic engineering ... find them, download their repos, and actually compare their work with ours ... adopt the
  better ideas".
- First reading by the top session: the job-running software of genetics laboratories (lane A). He: "I don't think
  the main intention here was to research what software they use".
- He was then offered two readings and chose "genetics and chemistry doing massive parallel work" over "AI research
  harnesses that are published for genetic engineering and chemistry", on the top session's view "from general
  knowledge, not from reading". The second reading was never done; the log marks its dismissal as "a guess ... none
  of them was read". No repository was downloaded in the whole round.
- What was read: how a cell copies DNA, makes protein, selects immune cells and controls a pathway; how a chemist
  plans a synthesis and how a plant is designed. Course texts only: 16 teaching sources for genetics (mostly pages of
  one undergraduate biochemistry text, a microbiology text, three computing-course decks), 24 for chemistry (17 end to
  end), papers opened: 0 (`LANE-E.md` section 7, `LANE-F.md` section 7).
- The engineered half was cut. The brief asked for "the methods of genetic engineering as engineering" (standard parts
  with agreed joins, long DNA built from short pieces with error correction, pooled screens). After the model's safety
  check stopped the chemistry session, the successor was held to "organising principles only", and laboratory method
  of every kind was "left out on purpose" (`LANE-E.md` section 6). Chemistry did not read: flow chemistry and many
  small reactors side by side, heat integration, start-up, debottlenecking, selectivity in series and parallel
  reactions (`LANE-F.md` section 6: fetch failures, sign-in pages, or left out).
- Results were not collected, by our own rule (rule 9; common brief section 3: "no headline gains"). The field files
  hold figures only as "properties of mechanisms".

**2. The fields were asked a software question.** `KIT-ARCH-LANE-EF.md` states the kit's problem as four caps of the
lead-and-helpers design (work starts in one place; a piece is a whole file; errors are found late; one join at the
end) and asks for candidate parts that change those four. Both field files close their section 4 with "how these
change the four limits the brief names". Kit v2 is that design with the four caps relieved: loading ahead and
planning by levels (1), places as the unit (2), a check at every proposal (3), landing in batches (4). The skeleton
(plan, hand out, write, check, join, hand back) was never in question.

**3. Each mechanism was turned into software while it was being read, and its strength was filed as an assumption that
fails.** The same brief asks, per mechanism, "which of its assumptions fails for sessions (molecules are cheap,
identical and without memory; a cell wastes freely ...)" and "an analogy that cannot be made into something a session
can do is ... dropped". The readers did this one principle at a time, without the other fields and without the design
problem in hand. `LANE-E.md` section 5: "Every mechanism above that relies on waste ... or on waiting ... must be
re-priced for sessions". The designers then worked from these files, not from the texts.

**4. The rule for carrying an idea between fields passes only what fits the target as it is.** Notes, A23: find the
features the result depends on in the home field; if one is missing in the target, the transfer fails. With the
session held fixed, everything that needs cheap, numerous, independent workers fails the test. Once, the target was
changed instead: the genetics audit found that the grip is on the work and not in the worker (`AUDIT-E.md` section 2,
H1 and H8), and the second design made the worker hold nothing (D92). That single reversal is the most original part
of kit v2. It was done for one feature. The others were written down as limits: "The platform's (not the kit's to
relieve)" (sessions at once, token windows) and "the problem's own" (second record, section 2). No field was named
for those limits and the platform was not tried: every platform line of the shipped document is "not exercised"; the
only width seen was the app refusing a sixth working session.

**5. Nobody who designed had read the material.** Rule 9 asks the designer to read the texts in full. One window
could not hold them (log, "Session D stopped at its window": "weaker than one head for everything; said to the
owner"). The path: texts, then field files, then a chart of one row per principle, then the first design, then five
audits (each read one field's texts), then the second design (one session, one window, 11.28 M tokens; texts "opened
... short passages, found by search, not whole texts"; three field files in part), then the compile by the top
session from the two decision records. Five hand-overs. The second design was never audited; the sixth audit (the
method and the learning bank) never ran.

**6. No sizes.** Results were banned by rule; every figure of the earlier rounds was withdrawn; counting on past jobs
was stopped by him on 1 December. The field files hold laws with sizes (error falls with each independent look, KP
9.2; 10 to 20 % of prepared starts are used, E1; a loop carries one over the pass share, F11; depth log n in place of
n, F3; products k to the n for n times k steps, F8). The design uses one law, the scheduling bound, and defers every
size to "rates measured on the job". It gives no gain figure "because none can be derived".

**7. One measure of seven.** His ruling of 1 December put speed first and set token cost aside. The shipped document
says tokens are "reported, not judged", that it is "not known which way the sum goes", and that throughput across
jobs rises "only if tokens per job fall". His words of 2 December asked for "speed, throughput, and cost" together.
The design was not re-aimed.

**8. One pass, then compiled into plain function words.** The second design was merged with the first the same
evening and compiled that night on his word to document it for the implementer. The compile "adds nothing of its
own". The shipped document names no field mechanism: a word count over it finds replication, proofreading, immune,
recycle, purge, synthesis, reactor each zero times; "genetics" and "chemistry" once each, in the table of where the
records are. The conditions that make a part more than its generic form are not in it.

## 4. Mechanism by mechanism (the strongest cases)

| in the field (place in the field file) | in kit v2 | what did not come across |
|---|---|---|
| The grip is on the DNA, not on the enzyme, so workers change about once a second and nothing is lost (E3; audit E, H1 to H8) | state kept with the work; a worker holds nothing | came across: the one case where our side was changed to fit the field |
| Start machines loaded at 5 to 10 times as many places as are used; thousands start at once; no planner divides the work; forks stop where they meet (E1) | areas read ahead; a start from a prepared read | the scale (workers at once are whatever the app allows); planners still name every border first |
| Each further independent look multiplies accuracy; the law says how many looks a product of a given length needs (E4) | cheap checks in order; three gates | the law sizes nothing |
| 10^11 variants made beforehand; the target selects; winners multiplied and refined (E10) | a second attempt only on an idle slot; a search lane when a failing case exists | excess as the routine |
| The next copy started before this one ends: more than ten forks at once (E15) | an early start only on a slot that would stand idle | started as routine |
| No controller: the end product throttles the first step; control is measured (E9, E14) | one dispatcher program; pace set where work piles up | the absence of a centre; a control map |
| Split and pool: a hundred steps, millions of products (F8) | one scripted edit applied at many places | the multiplying: "dropped" |
| Convergent synthesis: depth of joining falls from n to log n (F3) | batches; a failed batch is split | the tree of joins: declined |
| A reactor at 10 % a pass gives 96 % overall with a separator and recycle; the loop's size is known (F11) | a check behind every worker, a way back, a way out | the sizes |

What each became has a name in software already (the names are this session's, from general knowledge, not from the
record): a warm pool; stateless workers over shared state; staged checks; release gates; backpressure; racing
attempts against tests; a merge queue that splits a failed batch; speculative execution; escalation and load
shedding; interface-first decomposition; a scripted edit. That is why it reads generic.

## 5. What this does not say

- Not that kit v2 is slow or wrong. Nothing has run. Its parts are sound engineering by the audits' account.
- Not that the fields' strength can be had for sessions. Whether many, cheap, independent workers are within reach on
  this platform is not known: it was never tried.
- Not a count: "nearly all of 32" is this session's trace by reading, not a script.
- The partner's first test step (a worker started from a prepared read against a cold and a warm one) measures the
  one platform fact every version of this design hangs on. Nothing found here speaks against running it.

## 6. What a corrected round would have to do differently (consequences of section 3, not a plan)

1. Read what he first named: the published, engineered systems for massive parallel work in genetics and chemistry,
   and the engineered methods at the level a safety check allows (computing-course material, as was done for
   assembly). Downloads need his word.
2. The designing session reads in full itself, in pieces small enough for one window, before any choice.
3. Carry each mechanism with its law and its sizes, and state what our side would have to become for it to hold,
   before asking what fails.
4. Treat "many", "cheap", "independent" and "a complete template" as things to engineer, each with the field that
   works on it named, and try the platform's limits before writing them down.
5. Aim at the measures together, as he said on 2 December.
6. The final document carries, per part, the mechanism it came from, its condition and its size.

## 7. Added the same day: the fields this file does not cover (his correction)

His words after reading the above: "so we fucked up pretty bad, and genetic and chemical engieering werent the only
fields we researched." He is right: sections 2 to 4 trace two fields. The record holds these others.

- **The kit round**: the structure of code and of work (lane C), AI agent systems as built (lane B), the job-running
  software of laboratories with scheduling (lane A), and the learning bank of the design sessions (how a production
  line is engineered; how mixed-field information is analysed).
- **The session tree's round of 2 December**: database engine engineering (the first design's one source) and the
  eight fields he named for the second design: grid cells, hippocampus and cortex, dentate gyrus and CA3, the
  mushroom body, chromatin, the immune repertoire, blood-vessel branching, the Barnes-Hut tree code
  (`research-tree/build/units/context-tree-2/FIELD-*.md`), with two method texts.

What was read of these for this section, and what it shows:
- The independent refutation of the first session-tree design (`units/context-tree-2/REFUTATION.md`, its short
  version and its table "His eight fields against H"): the first design had no counterpart for three of the eight
  fields and only a part for the other five.
- The second design (`docs/program/hypotheses/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`, sections 1 to 3 and 6 to 8) is
  built around "an access method" taken from those fields. By its own limits: one session wrote it from field files
  written by sessions of the same model family; the first refuter read the fields "at passages or not at all"; the
  designer did not read the method texts in full; four sources were still not had (how replay in sleep selects; the
  fly's circuit read as likeness-keeping hashing; a standard textbook chapter on chromatin; immunodominance).
- **Not done here**: the mechanism-by-mechanism trace of these fields into the shipped pipeline, and a reading of the
  audits of lanes C, B and A. Whether those fields were flattened as genetics and chemistry were is therefore not
  known from this file. It is owed to the round he ordered the same day: `research-tree/build/KIT-REDO-STATE.md`.
