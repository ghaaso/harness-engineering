# Lists (a), all files

## S1

### (a) Entries not carried, by reason (18)

1. **Analyses whose objects the kit's map does not hold** (the shapes of heap structures; control flow between
   statements; nets of concurrent processes; slices made by rewriting the program): P50-10, P51-22, P49-69, P49-71,
   P49-78, P50-19 (which states no mechanism). They would carry only to a map with one node per statement.
2. **Generating loop code, and loop optimisations for memory locality**, which act on an index space places do not
   have: P52-55, P52-78.
3. **Uses outside the subject** (security of message protocols, attribute grammars, formal-language problems):
   P50-22.
4. **How a tool shows advice to a person, and how one tool's own code is organised, tested and released**: P49-26,
   P52-70, P52-71, P52-73, P52-76, P52-77. No quantity or part of the kit answers to them.
5. **A way of working for whoever designs**, not a part of the kit (writing the model as a running prototype): P49-50.
   It is for the designer to take or leave.
6. **Laws about tables whose terms have no counterpart, which the earlier field file itself marked "as analogy, not
   as a result of the source"**: C50-13 (a split is lossless exactly when the shared columns determine all of one
   part; `MECHANISMS-DATA.md` lines 198-201 [opened]), C50-14 (facts known at different times in different tables).
   They would carry if each invariant of the code were listed with the places it mentions: then "a rule that can no
   longer be checked inside one part" (lines 210-211 [opened]) is computable for a cut.


## S2

## (a) Entries not carried

67 entries, in seven groups, each with its reason. An entry listed here appears in no "From" line above.

1. **Coupling between running tasks and placement inside one machine** (analysis beside a running simulation,
   channels through memory, tasks that must start in step). The kit has no talk between running workers
   (`TRANSFER.md` group 10) and no layers of one machine to place a manager in. Six: P38-9 (a sub-graph run in situ
   over MPI), P38-76 (barrier stages), P41-2 (where the manager sits relative to the machine), P41-3 (the methods
   of data access a manager must place data for), P41-4 (in situ and in transit analysis), P41-5 (hybrid workflows
   on unlike infrastructures).
2. **Faults, settings and hardware of one system with no counterpart on the kit's side.** Fourteen: P38-13
   (inheritance of catalogues), P38-15 (a transfer end-point's failure case), P38-21 (slot partitioning and CPU
   affinity), P38-47 (a container's memory overhead), P38-58 (regions of the heap), P38-59 (re-replication of cached
   blocks), P38-69 (resource profiles meeting in one stage), P38-78 (sizes of thread pools), C37-39 (custom hardware
   resources assigned by address), C37-45 (memory caps for Python at the driver), O2b-37 (replication of data by a
   tree copy), O2b-38 (rebalancing of memory), O2b-39 (named data sets shared between clients), O2b-41 (restarting
   and retiring workers).
3. **Query planning inside one engine** (join strategies, pushdown, statistics, stream semantics). The field is that
   of the database engines (group S7); the laws and sizes stay in the account. Fifteen: C37-17, C37-18, C37-19,
   C37-20, C37-23, C37-24, C37-25, C37-26, C37-27, C37-31, C37-34, C37-41, C37-43, C37-48, P39-51. For the join
   with S7, three of them hold rules of its kind: C37-17 and C37-19 (an approximate filter decides what is read,
   and the exact test is always kept after it); C37-26 (a better estimate costs one more scan).
4. **The storage engine of a record.** Three: O2-15 (a table of attributes against one JSON column), O2-16
   (reachability stored against computed on demand), O2-17 (query builder, programming interface, plug-ins,
   migrations, tests). O2-16's sizes are in table (b) and are used in S2-36; they bear on `TRANSFER.md` section 9
   question 4 (what reachability over the map costs).
5. **Surveys of products, and statements with no law or size of a mechanism.** Thirteen: P38-44 (other systems named
   in related work), P39-57 (portals of the life sciences), P39-61 (what a workflow abstraction gives), P39-77 (the
   principles of a standards project), P41-7 (steering by a person: "still a major challenge"), P41-8 (service
   catalogues), P41-25 (why systems multiply), P41-30 (the timing of adoption), P41-39 (monoliths accrete), P41-41
   (what a workflow system is for), P41-42 (kinds of workflow), P41-43 (a facility's answer to proliferation), O2b-1
   (the authors' frame of properties).
6. **Updates of one platform and facts about its community.** Ten: P39-74 (versions of a standard), P39-78 (job
   destinations; the rules are not given), P39-79 (the layout of one public server), P39-80 (workflows scheduled in
   the background), P39-84 (versioned tool profiles), P39-85 (exploratory work turned into a workflow), P39-87
   (scale of use), P41-48 (a federation of servers and reserved capacity), P41-51 (a linear history view), P41-52
   (governance).
7. **Written for human readers and authors; the authors' own hypotheses, not measured.** Six: O2b-5 (statements
   classed by the knowledge a reader needs), O2b-6 (technical parts moved behind a name), O2b-9 (scripts and
   notebooks), O2b-13 (containers made at publication), O2-42 (handlers at start, success and error), O2-45 (the
   languages of rule bodies).


## S3a

## (a) Entries not carried

27 entries, in five groups, each with its reason.

1. **The map's "not read" rows of the two old accounts (12): A8-073 to A8-084.** They record what an account's
   reader did not read, or how the account was written; none holds a mechanism. Three of the unread parts have been
   read since (A8-080 the STORM appendices, A8-082 the CAID appendices, A8-083 the ParallACT appendices: by the new
   account `ACC-O3` and, for the last text's lines 1895 to 2913, by this session) and are carried from there. Still
   unread: A8-081 (Claim Plane's section 9 on neighbouring systems), A8-073 (the paper on re-entrant lines, not
   had), A8-074 and A8-075 (the rest of one book; another's reference lists), A8-077 (the recommender's model
   pages, not on disk). A8-076 says that the fixation review gives no way to tell a limit of the framing from a
   limit of the problem. A8-078, A8-079 and A8-084 are notes on lost Greek letters, items owed and unchecked figures.
2. **Laws of linear loops stated in the frequency domain (6): A8-028 (the conservation of sensitivity), A8-030
   (the maximum-modulus limits), A8-031 (rules for placing poles), A8-035 (how large a perturbation a loop
   survives), A8-036 (how model error reaches performance), A8-037 (trade-offs among six transfer functions).**
   Each is a law of a loop written as a transfer function, with sensitivity, poles and zeros defined. The kit has
   no loop written so; to carry them now would be a likeness. They become usable the day a controller on the meter
   is modelled as such a loop; their laws and sizes stand in `FIELD-KIT-learning.md` lines 384 to 501.
3. **Steps and lists for the designer, without law or size (3): A8-018 (twenty concepts related to fixation, whose
   relations "have not been investigated"), A8-024 (the core of design literacy: "few if any immutable and
   agreed-upon laws of design" [opened ulrich l.1101]), A8-039 (the six-step design spiral and how to phrase a
   design question).** They are the designer's method, used in `TRANSFER.md` section 1; nothing in them is a part
   or a quantity of the kit.
4. **Descriptions and proposals the text itself did not test (2): P45-16 (how three systems of the data set are
   built; no law or size beyond what S3a-13 carries), P45-17 (remedies "named but not tested": clearer prompts,
   voting, confidence thresholds, memory management; the tested ones are in S3a-14).**
5. **Set-up details of one product (4): P48-32 (its two operating modes), P48-38 (where execution approval is
   asked), P48-41 (how a worker's instruction files are layered), P48-42 (its own test suite).** A project's
   README; no law, condition or size for the kit.

Outside the count, not read by anyone: GPTSwarm (X-277: the PDF on disk is cut short and gives no text); lines 4909
to 5303 of the Darwin Godel Machine text (code of two editors); the reference lists of the five agent papers.


## S3b

### (a) Entries not carried, with the reason

Eight entries of the 127.

1. **Records of a system's own trials, with no arrangement of work in them** (2): AR3-7 (a justification stored with
   every choice and sorted into fixed kinds), AR3-8 (five attempts per model and target, each graded on five steps).
   Their figures are in list (b); list (e), item 1, says what a count over the same files on disk would give.
2. **The scoring of a system's own benchmark, and a baseline for it** (3): AR3-20 (the share of a stored hit list
   found; as the code stands every trial reads the same file), AR3-21 (a baseline without a model, grown round by
   round from an outside lookup), AR3-32 (exact match per kind of task, 0 or 1). They say how those authors measured
   themselves on their own task and hold no mechanism for many pieces of work at once.
3. **Code that is present and does not run in the system's loop** (2): AR3-17 (a table of fifteen tools and its
   parser, carried over from a general agent; the loop parses one section only and uses two of the tools), AR3-19
   (a nested loop for a subtask and three memory functions; the calls are commented out or sit in a string, and one
   refers to a name defined nowhere). A mechanism that never ran in its field has no law or size to carry.
4. **A store with no law** (1): AR5-16 (every answer added to a second searchable index). The entry gives no rule
   for what is kept, how it is read back into a run, or any size.

Left out of entries that are carried (not counted above): the comparisons with another toolkit and the storage
shares in S3b-17's second source (list (b)); the domain content of that source's three stages, which S5b-6 and S5b-7
carry from the thesis; the two items the workflow engine's account lists as "also seen and not written".

Never written, so not carried by anyone (not entries): the third system announced in `ACC-AR5`'s table
(aizynthfinder, X-104), for which the account holds no entry; two of the three systems of `ACC-AR4` (chemcrow,
robin), and for its first system everything outside the core library (the notebooks, the scripts and some 1,600
saved discussions), so that how its meetings are composed into a run, in parallel or not, is unknown; in `ACC-AR1`,
703 of the 721 members of the adam archive, among them the code of its three preparation stages and its
partitioners; in `ACC-AR2`, the members its head lists as not read (the daemon client, the execution manager, the
outline and state machine of work chains, most of the static-graph package); in `ACC-AR3`, the domain tool modules
of its third system. Two packages that the literature system and the agent framework import (`lmi`, `ldp`) are not
in their archives, so the bounded gather, the trained agents and the counting of the vote were not readable.


## S4a

## (a) Entries not carried

Fifteen entries, in five groups, each with its reason. Every other entry of the three accounts, and all fifteen
items O7a-T1 to O7a-T15, are in the "From" line of at least one mechanism above.

1. **Drawing in the application's interface** (8): P43-29, P43-30, P43-32, P43-33, P43-34, P43-35, P43-51, P43-56.
   How an extension draws panes, themes and trees of elements, takes keys, fits a drawing to its place, and how a
   drawing is tested. No quantity or part of the kit's side is touched. The two entries of those pages that bear on
   telling the owner (P43-31, P43-36) are carried in S4a-43.
2. **Display only** (2): O7a-25 (escape sequences the host writes for a hook: titles, bells, desktop notices),
   O7a-36 (text replaced on the screen as it streams; "Claude never sees the replacement"). Nothing a worker reads
   or does changes.
3. **Marketplaces and accounts** (3): P42-54 (a plugin that is only a list of dependencies), P42-60 (the
   dependencies of a plugin synced from an account), P42-71 (a marketplace's entry against a plugin's own
   manifest). How a catalog or an account delivers a unit; the rules of the unit itself are carried in S4a-41 and
   S4a-42.
4. **A detail inside the mods API** (1): P43-49 (a namespace one mod adds runs in its caller's context, with a
   10-second limit). Nothing in the kit's side as the record describes it calls another extension's namespace.
5. **An event the kit's work does not raise** (1): O7a-67 (a directory added to a session by command: a hook runs
   in the background after the fact and decides nothing).

**Not in this group's texts at all** (named by these pages, not opened by me; some belong to group S4b): the pages
on workflows, on subagents, on prompt caching (the minimum prefix length, the lifetimes), on headless runs and
permission hosts, on the precedence among rules, hooks and mods, on the built-in guard (the mods admin page), on
the Agent SDK's callback hooks, on the token and cost counters, on Code Mode, and the settings reference.


## S4b

## (a) Entries not carried

Thirty-seven entries, in seven groups, each with its reason. Cross-references here are to blocks, not to entries.

1. **The screen and keys of a person at a terminal.** O7b-17, O7b-18, O7b-23, O7b-25, O7b-27, O7b-28, O7b-29,
   O7b-31, O7d-20, O7d-23: the footer's count of waiting sessions; the grouping, order and age of the list; the
   label and colour of a pull request; attaching and detaching; deleting from the list and bringing a past session
   back; filters; the keyboard; choosing a directory by hand; a key that applies the usage page's
   recommendations; a report on past sessions. The kit's quantities hold no person at a terminal. What these
   pages hold of mechanism (state read by a program, restart, a copy per writer, the meters) is carried from the
   entries that state it: S4b-19, S4b-22, S4b-27, S4b-38.
2. **The spelling of commands and options.** O7b-2, O7b-12, O7d-54, O7d-66, O7d-84: the loop command's forms, the
   five cron fields, which commands work in a headless run, a worktree made at a pull request's head, the
   matchers of a hook. Syntax; the laws of timing, of the copy's base and of the hook chain that they serve are
   in S4b-9, S4b-22, S4b-25 and S4b-31. One rule among them is kept here as a note and not as a mechanism: a
   scheduled fire runs only what the model may invoke on its own.
3. **Where settings, credentials and transports come from.** O7b-42, O7b-44, O7b-46, O7b-56, O7c-50, O7d-15,
   O7d-68, O7d-76, O7d-91, O7d-92: the sources of a background session's settings and their order; defaults and
   flags passed through; a gateway withheld; the scopes and priority of definitions; reading and intercepting
   settings from a mod; settings hooks under their old names; a hook that replaces git for other version control;
   the transport of a message by socket or by server. Plumbing of configuration: no law of cost, width, accuracy
   or state. The one fact that bears on this machine is in list (b) (a container and its host cannot message each
   other).
4. **Switches that turn a feature off.** O7b-13, O7c-48, O7c-68: the scheduler, the built-in subagents, one named
   subagent. A switch is not a mechanism.
5. **Access and administration.** O7c-21, O7c-22, O7c-35, O7c-36, O7c-40: plans and GitHub set-up; creating a
   project; upload limits; which threads skip a repository's skills; an organisation's switches. Conditions of
   having the product. The limits' values are in list (b).
6. **Repair by a person.** O7b-55, O7b-57, O7d-82: a stalled supervisor; the operating system's permissions for the
   host process; telling a missing feature from a narrower block. Procedures, not mechanisms.
7. **Money per developer.** O7d-16: averages in dollars across enterprise deployments. The repository reports
   tokens, and the page gives no token figure with them. The values are in list (b) as facts.


## S5a

## (a) Entries not carried

Forty entries, in two groups. Every other entry of the accounts stands in the "From" line of one mechanism.

**1. Notes of what had not been read, or was not on disk (37 rows of the old account).** They say what a reader
left out; none is a mechanism. Where the reading has since been made, the place is given.
- Parts of texts that the old account's readers left unread: A4-067 (the first research system's other sections),
  A4-068 (the second system's seven case studies), A4-069 and A4-070 (laboratory results and tables of results,
  passed over), A4-071 (the planner's algorithm section and appendices: read since by `ACC-O4`, S5a-33 to S5a-35),
  A4-082 (supplementary figures not on disk), A4-083 (the screening platform's later Methods: read since, the old
  account's "C3, added", S5a-8 and S5a-27), A4-084 (laboratory results, passed over on purpose), A5-091, A5-092,
  A5-093, A5-094, A5-095, A5-096 (reference lists, appendices, supplementary notes, figures, and the sections on
  conditions and outcomes left out on purpose), A6-049 (four parts of the dissertation), A6-073, A6-085, A6-094,
  A6-101 (the parts of the four archives not opened; session S3b carries the new readings of the archives).
- Texts on disk that the old account did not read: A4-072 and A4-078, A4-080, A4-081 (four texts read since for
  session S5b's accounts), A4-073 (read since: the old account's B3, S5a-36), A4-074 and A4-075 (two texts whose
  readers in this round were stopped by the platform's safety check before an entry was written: still unread),
  A4-076 (read since by `ACC-P07`: S5a-31, S5a-41, S5a-45, S5a-46, S5a-52, S5a-53), A4-077 (read since by
  `ACC-P05` and `ACC-P06`: S5a-37 to S5a-44, S5a-52), A4-079 (read since by `ACC-P11`: S5a-47 to S5a-51, S5a-54),
  A6-020 (a second copy of the accelerator study).
- Texts sought and not on disk when the first reader closed: A4-085, A4-086, A4-088, A4-089 (had since: the old
  account's C8, C4, C5 and C6), A4-090 (two workflow systems: one is C12, S5a-16 to S5a-18; the other is among
  the texts of sessions S2 and S5b), A4-087 (the joint-calling paper: not had), A4-091 (a table of repositories
  with sizes: in no account).

**2. The course of one project, not a mechanism for doing one job (3 rows; not opened).** A6-043 (the author's own
judgment of what went wrong: the scope was widened before the first parts were hardened, "the biggest barrier to
adoption ... was that we failed to deliver concrete wins that users could deploy early on"), A6-045 (over 90,000
lines from more than 75 contributors, 3 to 5 at any time), A6-047 (a planned hardware library, "a 2-10x
performance improvement", stated with no conditions).

Inside carried entries, what was left where it stands: the chemistry in three entries of `ACC-P06` beyond the size
of a check or a spread; the version numbers in one entry of `ACC-P05`; the tables that `ACC-P05` says are
extracted out of line; the closing notes of `ACC-P07` and `ACC-P11` that are not entries (the withheld code; the
production servers).


## S5b

### (a) Entries not carried, grouped, each group with its reason

64 entries. The lead files' lists of "Others" and "Not found" are not entries of the account and nothing is taken
from them.

1. **Computations of the field whose law has no quantity to stand on in the kit (3).** P08-14 (a realignment is
   accepted only above a log-odds threshold of 5.0 against the reference: the law is a ratio of likelihoods built from
   base qualities, and the kit has no graded likelihood for a variant; only the shape "the winner has to beat no
   change by a margin" is left, and a shape is not carried). P08-15 (among duplicates the best-scored is kept; the
   score is a sum of base qualities). P08-21 (likelihoods kept as logarithms and sorted before they are summed: the
   numerical care of a long product).
2. **How the system's own code and project are kept; no mechanism of organising work at width (6).** P08-48 (data
   migrated across versions, each migration tested), P08-49 (review and a test suite on every commit), P08-50 (design
   proposals argued in a kept record), P13-36 (two user interfaces, a batch command line and a notebook), P13-41 (the
   code measured by statement counts, branching complexity and Halstead effort: the text joins none of these to
   faults or to time), P13-42 (tests on every commit; the release rhythm). Their figures are in list (b).
3. **Leads whose source is not on disk (28).** Not opened, and so by the brief not carried; nothing was fetched.
   From the lead file P1: P12-31, P12-37, P12-38, P12-39, P12-40, P12-44. From P2: P12-58, P12-59. From P3: P12-61
   (the folder `kit-arch-2026-12-01\A\nextflow-docs` holds three design records, not the page on arrays), P12-71.
   From S1: P12-74, P12-75, P12-78, P12-79 (only model cards are on disk), P12-80 (no primary source exists; the lead
   itself says so), P12-82, P12-83. From S2: P12-84, P12-85, P12-86, P12-87, P12-88, P12-89, P12-90, P12-91 (one
   sentence on effort and the cache was met in another page and is in S5b-38), P12-92, P12-95, P12-96.
4. **Leads whose source is on disk and is read whole in another account of this round (26).** The reading is carried
   by that account's session; the lead is a summary of an abstract or a page and holds nothing the reading lacks.
   Session S3a (`ACC-O3-agents`, `ACC-P46-agents`, `ACC-P48-agents`, the old `FIELD-KIT-agents.md`): P12-32, P12-33,
   P12-34, P12-35, P12-36, P12-41, P12-42, P12-43, P12-56, P12-57, P12-81, P12-97 (of its five sources the one on disk
   is the second of these). Session S4b (`ACC-O7c-agents`): P12-46. Session S2, done, in its blocks on clustering
   (S2-4), the second copy of a slow task (S2-11), the placeholder (S2-12), state set up once (S2-10), the nested
   scheduler (S2-19), the pool's size (S2-22), reuse by a key made from content (S2-28), work placed where its inputs
   are (S2-29) and the lost worker's task (S2-34): P12-60, P12-62, P12-63, P12-64, P12-65, P12-66, P12-67, P12-68,
   P12-69, P12-70, P12-72. Session S1, done, in S1-23, S1-28 and S1-49: P12-76, P12-77.
5. **A lead whose source is on disk, is read by no account, and was not read here (1).** P12-55: the file
   `kit-arch-2026-12-01\B\agent-orchestrator\architecture.md` has 1,451 lines; a search opened eight of them and did
   not meet the lead's statements (failed checks and review comments sent back to the worker that owns the branch).


## S6a

## (a) Entries not carried

Eighteen entries, in four groups. No other entry id is named in this list.

1. **Notes of what was not read or not got; they are not mechanisms** (11). Each with its present state.
   - A1-014: `courtot2018-dormant-origins` lines 300 to 602 (the active mechanism, the checkpoint's part) are still
     unread by anyone. The second hypothesis of S6a-2 is there.
   - A1-030: lines 300 to 590 of the germinal-centre review (the end of the section on self-binding, the
     conclusion): still unread.
   - A1-036: the helper-cell page has since been read (the second text of `ACC-P01`; carried in S6a-27 and in
     group 3 below); the second assembly course page (`assembly-nekrut`) is still unread.
   - A1-042: the constructions, the proofs and the second storage paper have since been read (`ACC-O5`, `ACC-P01`)
     and are carried in S6a-11 to S6a-17.
   - A1-043: the engineered methods themselves were not sought, by the round's limit. Nothing to carry.
   - A1-049: lines 170 to 727 of the proofreading paper have since been read (`ACC-O5`) and are carried in S6a-28,
     S6a-30 and S6a-31.
   - A1-118: the table of texts on disk and not read: its rows were read afterwards as B6 to B11 and are carried
     above.
   - A1-119, A1-120, A1-121: not got (the fidelity of copying with its sizes per layer; the founding papers of
     proofreading and a graduate biophysics text; the standard graduate cell-biology texts). Still not had: a
     sign-in notice and two bot checks. The sizes per layer of copying fidelity are what S6a-28's count of looks
     would be set against in its own field.
   - A1-122: the sizes owed for the earlier round's E2 to E9 and E12 to E16: still not collected.
2. **Corrections to an earlier note; not mechanisms** (2). A1-116 (the bound 1/(1 − share) on control is the
   earlier note's own derivation; the text gives control coefficients for small changes only) and A1-117 (the
   enzyme model built from isolated measurements could not reach a steady state without the branches and matched
   half the fluxes). I opened neither text. The record does not use the bound.
3. **Descriptions of roles with no law and no size in the text** (4). P01-21 (one cell, one specificity, fixed
   during development), P01-23 (the coordinating cell does not act itself; five kinds, each named for what it
   coordinates), P01-24 (the two main kinds hold each other down; a suppressing kind; imbalance named as the fault,
   in the page's words "appears to" and "seems to"), P01-25 (the setting of the suppressors comes from resident
   microbes; "may"). The account marks each "Law: none stated" and gives no size beyond "five". Carried at that
   strength they would be likenesses. What they describe, for a reader who wants to open the page: a coordinator
   that works only through signals, two modes of response that shut each other out, and a brake set from outside.
4. **A construction with no counterpart** (1). O5-7 (codes made "recovery complete" by choosing exponents from
   sets with no additive coincidences, and the size of the number field this needs). It is a way of building
   S6a-16's codes; the kit has no sums of pieces and no number field.


## S6b

### (a) Entries not carried (64), by group, each group with its reason

1. **Notes of what was not read; they hold no mechanism (30).** A2-018 (the second paper on the blocked channel:
   since read, S6b-8); A2-024 (the other lectures: since read as K14, S6b-9 to S6b-16); A2-032 (the optimisation
   sub-step and the case results: since read, S6b-27); A2-041 (the comparison of methods and two texts: since
   read, S6b-28 to S6b-35); A2-051 (a sequencing method for start-up: not found by the fetch); A2-056 (the
   hand-over page and the vendor paper: since read, S6b-38, S6b-41; the literature review: not fetched); A2-061
   (the rest of the catalyst review: since read as ACC-O1); A2-073 (the design textbook: not had); A3-026 (civil
   and firefighting sections of the report: outside the purpose); A3-055 (lectures 23 and 24: not in the file);
   A3-067 (figures and equations of the three control texts: not in the copy); A3-073 (lists and references);
   A3-095 (a product's features; no sizes); A3-096 (a scanned chapter, needs rendering); A3-097 (the founder's
   lecture on a chain built on a support, needs rendering); A3-098, A3-099, A3-100, A3-101, A3-102, A3-103 (texts
   still lost); A3-104, A3-105, A3-106, A3-107, A3-108, A3-109, A3-110, A3-111, A3-112 (sizes still owed for the
   earlier round's F1 to F16: yield arithmetic of linear against convergent plans, stepwise yield on a support,
   library sizes, cycle times, counts of alternatives per design level, the recycle law with purge, the
   snowball's gain as a formula, the count of separation sequences). None of these sizes is in any text opened.
2. **Laws of the old account with no counterpart (2).** A3-045 (feeding at an exponentially rising rate to hold
   a growth rate: it needs a population that multiplies itself); A3-050 (binding times of molecular pairs:
   constants of matter).
3. **The surface chemistry of poisons (6).** O1-2, O1-3, O1-6, O1-7, O1-8, O1-10: how a poison atom blocks and
   alters sites, toxicity by bonding state, adsorption energies and coverages, structures, doses. Constants and
   structures of matter; the kit has no quantity they would size.
4. **The chemistry of deposits (7).** O1-11, O1-12, O1-15, O1-16, O1-17, O1-18, O1-19: forms of carbon and coke,
   their temperatures, which are reversible, yields by pore size. One general caution in them is kept in table (b).
5. **Thermal and solid-state change (9).** O1-21, O1-22, O1-25, O1-26, O1-27, O1-28, O1-30, O1-31, O1-47: growth of
   crystallites, thresholds of mobility, phase changes, loss as vapour, restructuring by adsorbates, and
   prevention by temperature. O1-28's replacement at a fixed interval is held in table (b).
6. **Mechanics of the catalyst body (5).** O1-33, O1-34, O1-35, O1-38, O1-48: stress, fracture, the strength of
   agglomerates, routes to resistance.
7. **The chemistry of regeneration (3).** O1-50, O1-51, O1-59: rates of removal by agent, the shrinking shell,
   redispersion. Treatment steps were passed over by the account and are not written here.
8. **Notes of ACC-O6 that are not entries (2).** O6-8 (it says the old account holds the lines whole), O6-31 (a
   note on a boundary of lines).


## S7

## (a) Entries not carried

Thirty-four entries, in six groups, each with its reason.

1. **Notes of what the old accounts had not read; not mechanisms.** A9-045, A9-046, A9-047, A9-048, A9-049,
   A9-072, A9-073, A9-074, A9-075. What became of each gap: the Salmon thesis, Dehnen 2002 and 2014, Barnes 2026,
   the short course, the block-step paper, the review, the two lecture sets and the guide's three C sources are
   now read (the five new tree-code accounts) and carried above; the ten database texts on disk are read
   (`ACC-P19-database.md`) and carried in S7-19 and S7-25 to S7-30. **Still not read by anyone:** how a tree is
   updated in place (GADGET-2's procedure; no new account gives it); GADGET-2's other sections (TreePM, its
   Peano-Hilbert division of work, its timings); control by page-fault frequency; the 1980 working-set paper (a
   scan with no text layer); the sizes of the round-2 database set (DB0 to DB8), which no account of this group
   holds. **Not had:** the 1986 paper and Salmon and Warren 1994.
2. **The form of the series itself.** P14-17, P14-18, P14-21, P14-27, P17-20, P17-21, O6-13: how the terms are
   written (traces, reduced tensors, softened forms), where a series is centred, how its translation is made
   cheaper (rotation, plane waves), and the arithmetic of the force sum. The kit's summaries are not series; what
   carries of these (a thicker summary costs more and errs less) is in S7-9 from the entries that state it.
3. **The field's own physics, and notes on its use.** P17-38 (softening the force at short range), P17-42 (a
   collision operator), P17-43 (moment equations that do not close), P17-51 (few bodies at very high precision),
   P17-52 (a grid in six dimensions), P17-53 (relativity), P16-36 (why collisional codes have not taken the
   method up), P17-22 (a list of applications). No counterpart was found, and a likeness is not carried.
4. **The machine's shape.** P14-42 (which processor goes on which side of a cut, by a Gray code), P17-54 (a
   hard-wired pipeline for the one simple kernel), P17-85 (message passing above, accelerators below). The kit's
   workers reach one dispatcher at one cost; the limit these relieve (distance between processors, the speed of
   one kernel) is the platform's and is not set by the kit.
5. **Structure beyond the product.** P17-67, P17-88: the same low rank used for inverses and factorisations. The
   kit asks for the product only (what a place needs of far code).
6. **Hash tables: growth and collisions.** P19-50, P19-52, P19-53, P19-55, P19-56: a full rebuild against growth
   by one bucket, and three ways of settling collisions. The limit they relieve (a pause to rebuild a table too
   large to rebuild) does not bind: a program's table at the kit's size is rebuilt in a time not worth counting
   [mine]. What carries of hashing is S7-30.


## S8a

## (a) Entries not carried

38 entries in seven groups, each with its reason.

1. **Notes of what was not read, not mechanisms** (4): A9-102, A9-103, A9-104, A9-105. They record what no text
   read holds, and what is unread or not had. Still so after this session: of `dekker-mirny-2024` I opened lines
   180 to 229, 262 to 301 and 340 to 406; the rest of its unread two thirds stays unread (a line found in passing,
   502, gives the motors' speed as 1 to 2 kb a second and belongs to that part). Not had: a chapter of a standard
   cell-biology textbook.
2. **Rows of the old account for which the texts hold nothing** (2): A9-096 (how a stretch changes its state:
   "neither text treats" it) and A9-101 (the order of the thread rearranged in domains over evolutionary time:
   "nothing"). There is no law, condition or size to carry.
3. **The physics of the fluid and of the wall** (19): P35-4 (shear stress across a tube), P35-5 (the viscosity of
   blood), P35-9 (Reynolds number), P35-10 (wall tension), P35-11 (the wall's real mechanics), P35-13 (the pulse
   wave), P35-14 (reflection at a branching), P35-15 (the store's decay from many reflections), P35-16 (pulsing
   flow), P35-17 (entrance length), P35-18 (flow at curves and forks), P35-19 (turbulence), P35-21 (the cell-free
   layer), P35-22 and P35-23 (hematocrit and apparent viscosity in narrow tubes), P35-24 (the uneven split of cells
   at a fork), P35-26 (the continuum equations), P36-15 (Reynolds number by tier), P36-16 (blood as two phases).
   Their quantities (viscosity, shear rate, the numbers of Reynolds and Womersley, wall tension, wave speed,
   hematocrit) have no counterpart in the kit, and a likeness is not carried. Two notes. The one consequence of
   reflection at a branching that is used here, the ratio that keeps area, is taken from the entry carried in
   S8a-4. The uneven split of cells at a fork is a law of how a mixture divides by flow; the kit hands out by list.
4. **Exchange across the wall of the end unit, and the separate return for what is left over** (5): P36-8, P36-10,
   P36-23, P36-24, P36-25. The laws are of pressures on two sides of a wall and of diffusion by the size of a
   molecule. The likeness is plain (a small remainder of two large opposite flows, taken back by its own one-way
   path with filters to one point of re-entry) and stands near the record's section 5, row 3 (work found while
   working); it has no law in the kit's quantities and is not carried. The sizes are in list (b).
5. **The field's molecules, tools and open questions** (4): P35-67 (which molecules sense the flow), P35-68 (how
   single cells and segments are looked at), P36-53 (three open questions; that a part studied apart "lacks the
   integrity of the vascular network"), P36-70 (a mechanism changed by degrees in a model, where its removal "leads
   in some cases to extreme and unspecific reactions"). Statements about the field's own actors and methods, with
   no law or size for the kit.
6. **Chromatin: the strain of winding and the cut that relieves it** (3): P18-18, P18-19, P18-20. The law is the
   keeping of a count of windings that only a cut can change, by one a cycle; the kit has no such count. The
   likeness stands near the record's "fault that belongs to two places". The formula itself appears only in parts
   of the page that the page marks as written by a language model.
7. **Chromatin: rival pictures of how territories meet** (1): P18-26. The text gives them as hypotheses: "Given the
   lack of experimental evidence supporting these models". No law, no size.


## S8b

## (a) Entries not carried

Sixty-six entries, in seven groups, each with its reason.

1. **Notes of what an old account did not read or did not have** (27 rows): A10-015 to A10-018; A10-038 to
   A10-046; A10-078 to A10-083; A10-099 to A10-102; A9-144 to A9-147. Reason: they are notes, not mechanisms. Of
   what they name as unread, this has since been read and is carried above from the new accounts: the five
   grid-cell texts, the methods and appendix of Wei 2015, the three hippocampus texts, the methods of
   Litwin-Kumar 2017, the preprint on diversity against self-reactivity (S8b-39), one of the seven immunology
   lectures. Still unread or not had by anyone: Rolls chapter 9, Kumaran 2016 box 10, the 2007 index paper;
   Stensola 2012, Mathis 2012; the rest of Rasch and Born 2013 and of the Sutton and Barto chapters; a course
   chapter on the fly circuit; the rest of Frank's book, the two immunodominance reviews, six of the seven
   lecture files, the supporting appendix of Mayer 2019, the scan of Perelson and Weisbuch.
2. **Round-2 mechanisms for which no text read in either round of accounts gives a law or a size** (6 rows):
   A10-014 (DG7, DG8, DG10 to DG14), A10-034 (G12), A10-065 (HC6), A10-075 (HC16), A9-138 (IM10: these texts hold
   "nothing on the chain"; a resetting chain is in the record's group 3 from the genetics accounts), A9-141
   (IM13). Reason: they stand only in the round-2 field files, which are not among this group's accounts; by the
   brief's rule 2 a mechanism without its law and size is listed, not carried.
3. **Methods of measuring in the field** (6 entries): A10-048 (HP-B), P29-13, P22-11, P22-19, P22-61, O6m-14.
   Reason: how a replay event is told from chance, how spike trains were re-analysed, how a network was
   simulated, how results were averaged; P22-61's results are in a figure the copy does not hold. One caution
   they carry is in list (b): every count of replay depends on the null it was tested against.
4. **Findings that are evidence for a mechanism carried above and set no quantity of the kit** (8 entries):
   A10-059 (HP-M), P29-14, P29-20, P29-21, P29-28, P29-29, P29-36, P29-42. Reason: recordings in people, imaging
   of which region is active when, lesion and inhibition studies with two undecided readings, ratings of
   confidence, markers of gene activity. They bear on whether S8b-20, S8b-23 and S8b-28 are true of brains.
5. **How the pattern forms in tissue, how it develops, and the rival models of its formation** (11 entries):
   P22-1, P22-17, P22-37, P22-38, P22-39, P22-41, P22-44, P22-59, P22-62, P22-63, P22-65. Reason: surround
   inhibition, tonic drive, interfering oscillators, a teacher network in development. The kit's stores are made
   by programs; nothing in it forms as a lattice forms. What these texts say of drift and of resetting is
   carried in S8b-4 and S8b-5.
6. **Descriptions without a law** (6 entries): P22-24, P22-26, P22-29, P22-35, P22-58, O6m-13. Reason: a shift
   of fields by sequence learning, channels of frequency, where the cells lie, gating by rhythms, a list of
   properties, the sizes of a wiring model of another brain region.
7. **No counterpart in the kit** (2 entries): A9-143 (IM15, the target changes to escape the store: the code and
   the request do not react to the kit; the model of S8b-33 assumes the same), P32-10 (two-armed antibodies and a
   removal step: extensions of the chemistry of the model that leave its law as S8b-31 and S8b-39 have it).


