# Part P5 of the kit's final design: the record, reuse, the forms, measuring and the proof (D149 to D154)

Written 10 December 2026 by session P5 (Fable, effort max), second wave, on `research-tree/build/briefs/KIT-FINAL-STEP4-DESIGN.md`
section 6 and on the frame (`research-tree/build/units/kit-final/design/FRAME.md`, sections 6 to 8). His words outrank
the brief, the frame and this file.

**Standing. Nothing here is built, run, simulated, tried or tested.** Nothing after kit v1 has run. Every size given
for the kit is a derivation from a law with numbers that are named, or an illustration with assumed inputs; none is a
result.

**How each statement is known.** [opened]: opened by this session at the place named (texts are under
`C:\Users\User\Documents\projects\research-runs\`). [search]: the sentence found by a search, with at most a few lines
around it. [account]: taken from a block of the transfer directory that this session read whole; its source was not
opened here. [index]: taken from a block's row in the index or from another part's note on it; the block was not read
whole. [frame]: a value or a place of the frame. [part]: another part's decision as it is written (their Choice and
Refuted-if paragraphs and their hand-backs were read whole; their Why paragraphs were not). [file]: a file of this
repository opened here. [mine]: this session's own inference or arithmetic.

**Read for this part.** His words at the three places the brief names. The brief and the frame, whole. The eleven
group files of the part, whole (89 blocks). Of `TRANSFER-FINAL.md`: section 3 for groups 8, 12, 14, 16 and 17 to 23,
sections 4 and 5 whole, the rows of section 6 that name this part's blocks. Kit v3's D121, D122, D123 and its section
11. The four hand-backs whole and the Choice and Refuted-if paragraphs of D127 to D148. Eight blocks of other parts'
files whole or nearly (the hand-back names them). The sources at the places marked [opened] or [search].

**Words this part adds** (for the frame's line L2). *Attempt line*: the ledger's line for one request, written before
the request exists. *Request key*: the hash of an attempt line's defining fields. *Maker*: the one line that says which
request or which named step of a program made a text. *Outward text*: P1's outward summary of a place, the part of it
other places can see. *Durability class*: how often a kind of text can change inside a job. *Description, mapping,
run*: what a job is, how it is run this time, what happened. *Released form*: a tested, versioned form of one kind of
request with its parser. *Place record*: the one written form through which every part sees a place. *Adapter*: the
hand-written code that puts one kind of worker or check behind the place record. *Holder*: anything that keeps
something between two requests. *End line*: the window size, set before a session starts, at which it is ended.
*Hand-over record*: the fixed entries a program gives a successor. *Checkpoint*: a place of an island taken into the
ledger by a program while its session runs. *Part of the gap*: one named share of what a job spent above its floor.
*Spread*: the run-to-run variation of one setting on one job. *Held out*: a job or repository nothing was tuned on.
*Running model*: a program that plays the pipeline's stocks and flows with measured distributions.

---

## The decisions of this part (their place in the graph of decisions is the frame's section 6)

### D149. The kept record is written first and the request is made from it; one maker for every text; results cross and replies do not; fields as fine as the borders and no finer than their count of fillings

**Depends on.** D126 (properties 1, 3, 5 and 6); D127 to D148 through L21 (each part's list of facts to keep is in
its hand-back and is taken whole); D146 (the ledger is the controller's only state; one appended, flushed line per
change; texts in files named by content; the spool); D148 (holds lifted only by a ledger entry); D138, point 6 (how
long a job's facts are kept); L21 and L22. It settles place 29, and the record's side of place 28. It replaces v3's
D121.

**Alternatives.** (a) State in the windows of sessions, with notes at a hand-over (a session as it is). Strong:
nothing to build. Weak: a value in a window ends with the window. (b) A ledger with claims, leases, registered reads
and entries written by workers (kit v2). (c) Facts kept by the program per place and generation, "sufficient and
finest at the borders", tested by one long session against short workers (kit v3, D121). (d) The whole transcript as
the record, which is the platform's own: every message in a file, a resumed session reads it all again. Strong:
complete. Weak: it is a path and not a state. (e) A summary in fixed sections written by a model at each hand-over,
or a small shared store or log that models write at fixed points (S3b-38, S3a-20, S5a-38; the platform's
compaction). Strong: short. Weak: a model's account. (f) A shared world model that a model updates between cycles
(S5a-29). (g) The provenance engine's arrangement at its strength (S5b-10, S5b-11, S5b-12, S2-36, S3b-18, S3b-20,
S3b-21, S3b-22): the record is written first and the run is made from it; a stored text never changes and is known by
its content; every text has one maker and an orchestrating step only returns what exists; writes go content first,
pointer second, announcement last; every start reads the record first. Neither v2 nor v3 had it. (h) (g) with what
four other fields add: fineness has two errors and so an optimum (S5a-26); results cross a round and replies do not
(S3b-32); a hand-over record is built from what the incoming side needs and is cross-checked by it (S6b-38); what
comes back is counted on both sides of the reader (S3b-9); a kept thing has a declared life (S2-37, S8b-28) and a
place that outlasts the events around it (S4a-11).

**Ruled out.** (a): the one reversal v2 made; the platform's own table says where a value has to live to last
(mechanism 6). (b): an entry written by a worker is a model's account of itself, and with one request per place
nothing is ever half done, so the entry has no job (v3's ground, D121) [file]. (d): a successor that is given the path
takes it for a requirement: "with history, overwrites rise from 15% to 30% of handoffs and redos from 15% to 39% of
reentrant runs" (the paper on agents in shared codebases, line 330) [search]; and whoever reads a transcript pays its
whole length at every request (R1). (e) and (f): statements a model made by combining several outputs were right
far less often than statements from one task: "82.1% of literature review-based statements were validated with
primary sources, and 57.9% of synthesis statements" (that system's text, line 158) [search]; a report written by one
model over all items missed 24.5 % of them at 20 items a run and none at 3 [account: S5a-40, read whole]; a summary
saved only at the end loses the run at a crash [account: S3b-38, from a partial account]. (c) is kept in substance
and falls short in four places: it asks for sufficiency and does not say how it is obtained; it knows one direction
of fineness only; it does not fix the order of writes or what a restart may assume; and it names no life for what is
kept.

**Choice.** (h). Fixed:
1. *Written first.* For every request the controller first appends the attempt line: one tag for all parts (job,
   generation, wave, place key, variant, try with its class, kind of start, a rising attempt number); the kind of
   request (worker, look, naming, head, warm, keep-alive, proof); the content key of every level and of every part of
   the tail, in order; model, effort, output cap, time limit; the versions of the request's form and of the place's
   row. The request is composed from that line and the texts it names by one function, and from nothing else. So the
   record holds all a worker was given by the order of writing, not by care.
2. *Texts never change.* Every text is stored once under the hash of its content; a line names texts by key. What
   changes (a place's state, a switch, a mark) is a new line, never an edit. The order of every write: the text's
   bytes, then the line that names it, then the event that tells of it; a deletion runs the other way.
3. *One maker.* Every text has exactly one maker line: a request's answer, or a named step of a program (a
   composition, a cut, a reduction, a summary, an assembly). A step that chooses or passes on (the selector, the pick
   among passers, a spare put in, the lander) writes "returned", never "made". A program checks on the ledger:
   made-by at most one; links only from later to earlier. The graph of makers has no ring; it is the graph D150
   walks.
4. *What comes back.* The answer whole as it was returned, with whether the model answered, the reason if not, the
   four counts and the model; then the parser's records, one per part of the fixed form (D151), with the count per
   answer: blocks in = records out + counted drops. A reader that drops without counting ends the attempt as void,
   never as a pass. Then each look's outcome (pass, fail, void) with the check's name and the hash of its message.
5. *States.* A place has a closed list of states in a fixed order (cut, ready, sent, answered, form passed, row
   passed, accepted, assembled, landed) and named side states (held as a need, stale, lost, refused, request-side,
   spare). Every stage begins by reading the stored state and returns what is stored where its work is already
   there.
6. *What crosses.* From one request to the next on the same place: only what programs made (a verdict as the check's
   name and message, cut; the items a need named; the accepted outward text of a place it is ordered after). Never a
   reply, a reasoning, a worker's statement about its work, or a thrown attempt. From one generation to the next: the
   entries with their states, the accepted answers, the held needs, the set that runs again, the counts. A decision
   that more than one place leans on crosses only as a template entry (D129). No line is a model's statement about
   several workers' outputs. Where a model's words are kept (a head's entry, a look's cited sentence) they are that
   request's answer, with its maker, and act only through the tests their owners name.
7. *Fineness.* The fields are those the parts handed over under L21, each read by some rule, and no others. They are
   finest at the borders: every change of a place's state, every text given, every test's outcome. A field acts as a
   figure only once it has been filled 20 times (D138's count); below that the report says "not yet known" and the
   start value stands. What holds across many places is named first, as template entries and the base's conventions,
   and is never obtained later by summarising fine lines.
8. *A holder's hand-over record* has fixed entries per kind of holder (D152 gives them), made by a program from the
   ledger.
9. *Where it lives and how long.* In files, one folder per run, under the kit's own data folder (D151) and never
   inside the person's codebase: the ledger, the text store, the spool. Nothing a later start needs is kept in a
   window, in a session's state or in a mod's store. A run's folder is kept until the job is handed back or given
   up and the standing store has taken its counts (D138, point 6). Inside a run, texts whose every consumer has
   finished and been accepted (copies, variants that did not pass) are removed once per generation, in one sweep.
10. *The account.* The hand-back to the person, the report (D153) and the ledger of proof (D154) are printed from the
    record by a program.
Parameters that a measurement sets: the count at which a field acts; how long a run's folder is kept after the
hand-back. Optional spending: none; the record costs no tokens.

**Why.** Mechanism 1, sufficiency by the order of writing. "if the repository is populated first by the user with
all the information needed to run the simulation, the process of creating the input files and running the
calculation can be automated and easily repeated. The resulting repositories are therefore necessarily consistent"
(the workflow engine's first paper, lines 140 to 144) [opened]. In its later form: "calculations are defined as
processes that create new data"; "workflows are not allowed to generate new data, but can only return existing data";
"a data node can be created by at most one calculation"; content is "immutable once the node is stored, since ...
allowing them to be changed would invalidate the provenance of descendants"; the graph of data and calculations has
no ring "because of the causality principle" (its second paper, lines 158 to 167, 394 to 396, 407 to 410, 418 to 423)
[opened]. Law: if the run is a function of the stored record, the record holds all the run was given. Condition: all
inputs are stored, and the code that ran. The first is a choice, met by D126's property 1 as far as the platform adds
nothing to a bare completion (stated so on the page the frame opened; not tried). The second is the platform's: the
code is a hosted model known by name, which is the field's own weaker case [account: S5b-10], so "can be made again
from the same inputs" carries and "the same output" does not. Size in its field: none measured. In the kit [mine]: a
place makes about ten lines an attempt; 100 places at f = 0.3 with their looks come to a few thousand lines and a
few megabytes of texts a generation. The field's cost of such a store showed at millions of entries [account:
S5b-12]; this limit does not bind for a job.

Mechanism 2, the order of writes and a start that reads first. In the engine's code: "The bytes go in first, so the
attribute never refers to a file that was not written"; outputs and state are set before the change is announced,
because "parent processes may start running again before the state change is completed"; a task for a process
already ended is not run ("not continuing process ... which is already terminated") and a task for a record that is
gone is acknowledged, since rejecting it "would cause the task to be resent and start to ping-pong" (the archive of
the engine's code: `engine/persistence.py` lines 73 to 88, `engine/processes/process.py` lines 578 to 584,
`engine/processes/launcher.py` lines 62 to 75) [opened]. Law: a crash between any two acts leaves at worst a text
nothing names; delivery more than once, with a start that reads the end state first, gives one effect. Condition: one
dispatcher; two live holders are not seen [account: S3b-20]. A choice: D146's single claim holds it.

Mechanism 3, two errors of fineness. "while a fine partitioning will minimize approximation error, the limited
quantity of trajectory data means that fine partitionings will increase statistical error"; estimated slow times
"are always underestimated" with too coarse a basis; "lumping of states will degrade the approximation quality ...
and potentially lead to vastly underestimated timescales" (the review of that method, lines 104, 107, 117) [opened];
merging afterwards "can be dangerous, and we discourage its use" (the second text, line 173) [search]. Condition:
given the state, what follows does not depend on the path. A worker of one request has no path; for a session the
condition is D152's to keep. In the kit [mine]: a share counted on k fillings has a standard error of the root of
q(1 - q)/k: 20 points at k = 5 and q = 0.7, 10 points at k = 20, under 5 at k = 100. A field cut so fine that its
cells hold a handful of cases separates nothing; hence the count in point 7, and the rule that the slow things are
written as entries and not recovered by merging.

Mechanism 4, the record a successor is given. "Miscommunications and misunderstandings are most likely to occur when
the parties communicating have a different understanding of the current state"; the remedy is to "Carefully specify
what key information needs to be communicated", "based on a pre-determined analysis of the information needs of
incoming staff" (the guidance on hand-over, lines 30 to 32, 35, 64 to 67) [opened]; sites that "relied on event-type
logs or unstructured logs" did not specify it, and the standard lists the entries by position, among them "control
systems bypassed", "isolations in force", "trips defeated", and what must "be carried forward across successive
shifts" (the standard for fuel storage sites, lines 2010 to 2036) [opened]. Condition: the field's exchange is
two-way; a worker that has ended cannot be asked, so a program's cross-check against the work stands in (D152). In
the kit: a ledger of events in order is the field's "event-type log"; points 5 and 8 add the state a successor reads.

Mechanism 5, where a value lives. "Where a mod keeps a value decides how long the value lasts": a module variable
until a reload; session state until "The session ends, or the user runs `/clear`, `/resume`, or `/branch`"; the mod's
store until it is deleted or left unused, per machine (the mods page on state, lines 1251 to 1259) [opened]. Law
[mine]: a value outlasts exactly the events its store outlasts; a file in the run's folder is ended by none of these.
Mechanism 6, what fails without a sign. "r.text exists only when the model answered, so check r.isAnswered first"
(the mods page on requests, line 115) [opened]; a start too short for the cache is not cached "and it returns no
error" (the same page's section on cache hits, lines 171 to 175 of the earlier copy) [opened]. So point 4 keeps the
fields that say whether each thing held, and counts both sides of the reader [account: S3b-9].

What speaks against the choice. A vendor's essay asks for the reverse, every worker seeing every other's whole
trace [account: S5b-37]; in the kit's terms that is k squared reads, and its case is parts written at once with
nothing fixed first, which D129 fixes. What no record can hold is a rule nobody wrote down: one field found 5,000
wrong items in 180 billion from an unwritten rule of order, silent in every run [account: S5a-15]. Only a second
making by another route, or a look, finds such a fault. A statement by a model about its own unfinished work
("accepted debt", S3a-17) has no place here; what a job did not do is named by a place's state. What repeats v3, and
the law that puts it there: facts kept by programs and slow things in the template (mechanisms 1 and 3); the test
against one long session (mechanism 3's condition). New against v3: sufficiency by construction, the order of
writes, one maker, the count on both sides of the reader, the count of fillings, the hand-over record, the declared
life. Missing: short workers through the record against one long worker at several lengths (measurement 45); items
missing from a hand-back (48).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/aiida-2015/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/aiida-2020/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/repos/aiida-core/aiida-core.zip` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/msm-chodera-noe-2014/squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/msm-schwantes-2014/squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/ai-kosmos/squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/parallact/2611.00314.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/hse-common3-handover/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/pslg-fuel-storage-lopa/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_interface.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/api.md` ;
record: `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md` ;
the blocks S5b-10, S5b-11, S5b-12, S2-36, S3b-18, S3b-22, S3b-32, S3b-9, S5a-40, S5a-15, S5b-37, S2-37, S8b-28,
S7-18 and S7-26 as accounts: if S5b-10 is wrong about the field's weaker case, nothing changes, since the kit never
claims the same output twice; if S3b-32 is wrong that the field carries results only, point 6 stands on the measured
harm of a path and on D141; if S5a-40's count is wrong, alternative (e) is ruled out by the 57.9 % alone; S3b-38,
S3b-44 and S3b-55 come from partial accounts and nothing rests on them alone; assumption: what a place needs can be
given as text by a program, so that nothing a worker used lies outside what the attempt line names; assumption:
conventions can be written as entries well enough to be followed.

**Refuted if.** On the same places with the same looks one long session makes clearly fewer faults per place than
workers of one request, the faults fall as the worker gets longer, and a fuller template and base level do not close
the gap; or a job whose controller is stopped at arbitrary moments and started again ends with another set of
accepted places, or sends a request for a place already accepted; or requests are found to hold text that no attempt
line names (the platform adds to a bare completion); or the per-kind fields do not reach their count on most jobs, so
that no stored figure ever acts.

### D150. Reuse and invalidation: a key made of everything the request was given; passed results only, the variant in the key; redoing along the graph of makers, cut where the outward text is equal

**Depends on.** D149 (the attempt line is the key's content; the graph of makers); D127 (reach and summaries per
content version); D128, item 3 (a pair's answer is remembered under the content versions of its two places); D129
and D130 (entries, generations, what runs again); D131 (versions tested at acceptance; a stale answer never merged);
D138 with L22 (a stored rule is not a stored result); D142 (variants, spares, bins by the hash of the outward text).
It settles place 48. It replaces the sentence on reuse in v3's D121.

**Alternatives.** (a) No reuse; everything is made again (a session as it is; kit v2 in effect). (b) v3's sentence:
across jobs, by content key, "the reuse is of an attempt, which still meets the looks". (c) A deep key: the request's
words and the base alone, one lookup for a whole place or job, no walk. Strong: the cheapest test. (d) A key on what
was actually read, with the version of the instruction, and several stored values a key (the build systems' traces:
S1-35). (e) Redoing only the reverse closure of what changed, stopped where a remade thing comes out the same, with
revisions and classes of durability (S1-34, S1-38, S5a-34). (f) Likeness in place of equality: a result reused for a
place that is nearly the same (S8b-13, S8b-16). Strong: many more hits where places repeat with small differences.
(g) No second run on the same inputs after a failure (S5b-13's premise; S5b-27). (h) (d) and (e) fitted to a maker
that is not a function: results of programs reused freely; results of requests reused only if they passed, with the
variant's number in the key; the cut-off on the outward text.

**Ruled out.** (c): "Tasks must be deterministic: If the tasks are not deterministic then it is possible to violate
correctness", and "No early cutoff ... since the results of intermediate computations are not considered" (the
paper on build systems, lines 1359 to 1363) [opened]. A model's write is not deterministic: a place copied under a
deep key can disagree with a neighbour written afresh. (g), for requests: its ground is that equal inputs give the
known output [account: S5b-13], which fails for a model; a failed answer under a key says nothing about the next
try, on which D141 counts. It is kept for programs, whose outcome on an equal text is equal. (f), for results: it is
not ruled out by evidence. A wrong reuse lands a fault that looks like a pass, and the share of near-equal places is
not known (measurements 15 and 55). It is kept as the other branch in the form D138 already has: a stored rule, which
is applied anew and passes the looks (L22). (a) gives up what costs nothing to keep. (b) is right in kind; it lacks
the key's contents, what may serve, and the walk.

**Choice.** (h). Fixed:
1. *Two kinds of stored result.* What a program made (a pair's answer of independence, a summary, a read set, a
   form check, a build's or a test's outcome on a given text) is a function of its inputs: it is stored under the
   content keys of those inputs and the program's version, and reused whenever the key is equal, inside a job and
   across jobs. What a request made (a naming answer, a template, an attempt, a look's verdict) is not: rules 2 to 5.
2. *The request key* is the hash of the attempt line's defining fields: the kind of request; the version of its
   form; the content keys of every level and of every part of the tail, in order; model; effort; the output cap; the
   variant's number. Left out: the attempt number, the kind of start, the slot, the time limit, the times, the job.
   So a second start has its first's key and one answer serves both; a second variant never meets the first's.
3. *What may serve.* A stored answer serves an equal key only if it was answered and its line is closed; it passed
   every look of the row in force now (a row with a new look runs only that look on it); the stored hashes of its
   texts still equal the hashes computed now; and it did not end on a failure of carrier or resource. A stored
   failed answer never stands in for a try and never blocks one; it is kept for the counts and as D141's verdict.
4. *Several answers under one key* are chosen among by D142's rule and by nothing new.
5. *Where it acts.* A controller started again, or a job that waited at a line, sends nothing for a place already
   accepted (D149, point 5). In the next generation a place whose request key is unchanged keeps its accepted answer
   with no request. A job run again from its start, after a stop or a fault of the kit, continues where it failed.
   Across jobs only an equal key serves; how often keys repeat is not known, and no size of the design rests on it.
6. *The walk.* When a text changes (the head amends an entry; a spare or a remake replaces an accepted answer; the
   base moves; the map is updated at a generation's end), what is done again is the reverse closure of that text's
   key over "was given", on the graph of makers, cut at every place whose outward text has the same hash before and
   after. Marking too much is allowed and marking too little is not: every text a request was given counts as read,
   used or not, and a read marked "maybe" counts as a read.
7. *Classes of durability.* Three: the base outside the job's reach (it cannot change inside a job unless the person
   edits it: one comparison of its last-changed revision per generation clears every request given only such text);
   the base inside the reach (it changes at a generation's border); the job's own texts (entries, accepted answers).
8. *Versions are in every key.* The versions of the forms, the row, the map's builder and the summariser are fields
   of the key, so a new release of any of them makes every result made under the old one miss, at once.
9. *Reuse against variety.* The variant's number in the key keeps D142's unlike attempts unlike. A spare is the
   reuse of a passing loser; it is picked by the hash of its outward text (L9), which is the cut-off used forward: a
   spare with an equal hash makes nothing downstream stale.
Parameters that a measurement sets: whether results are kept across jobs at all (measurement 15). Optional spending:
none; reuse only saves.

**Why.** Mechanism 1, minimal redoing with a cut-off. "A build system is minimal if it executes tasks at most once
per build, and only if they transitively depend on inputs that changed since the previous build" (the paper, lines
164 to 165) [opened]. What is rebuilt is "the reverse transitive closure of the set of changed input files"; and
"change pruning: if a node is invalidated, but upon rebuild, it is discovered that its new value is the same as its
old value, the nodes that were invalidated due to a change in this node are 'resurrected'", as when a changed
comment gives the same object file (the build tool's page, lines 91 to 93, 116 to 122) [opened]; the same in a
second system: "even though the inputs changed, the output didn't" (its page on the algorithm, the section on
backdating) [opened]. Condition: an equality test on what was remade. A worker's product is not a function of its
inputs, so the kit compares the outward text, which a program makes from the place's text alone: body edit, same
outward text, nothing downstream changes [account: S1-29, read whole]. Whose condition: the language's, where a
file's face follows from syntax; it is broken where the face depends on inference through other files (the same
block). Size in its field: one, on an account: an hour's build in three minutes for a commit that changed no binary
[account: S1-34]. In the kit [mine, an illustration with assumed inputs]: a second generation after the head amends
3 of 30 entries, each bearing on 4 of 100 places, redoes about 12 places; since D131's face test accepts a place only
if its outward text equals its entries, their readers are not redone. That is about a tenth of a first pass, not a
whole one. The shares it needs are measurements 10 and 51.

Mechanism 2, what a key must hold. A trace that stores values returns "a list of possible values ... there may be
more than one, because some build tools are non-deterministic"; it verifies a key "by looking at their immediate
dependencies"; a deep one looks only "at the terminal input keys" and has the two faults named above (the paper,
lines 1313 to 1315, 1341 to 1344, 1359 to 1363) [opened]. Law [account: S1-35]: a finished task may be skipped or
copied if and only if the version of its instruction and the hashes of every text it actually read are equal now.
Condition: the list of what was read is kept with the product. Here the field needs tracing and the kit does not: a
worker of one request reads exactly what the attempt line names (D126, property 1), so its read set is closed by
construction [mine]. A session with tools has no closed read set; its answers are not reused by key.

Mechanism 3, which finished work may serve. In the engine's code a stored result is valid only if `is_finished` and
`is_sealed`; "Matching input hashes do not guarantee the same returned node identities"; and stored hashes are
computed again before they are trusted (the archive, `orm/nodes/process/process.py` lines 60 to 88) [opened]. Its
paper: the hash holds "the immutable node attributes and the file repository contents. In addition, for a
calculation node the hashes of all its inputs", and a failed workflow "can be fixed and simply rerun from scratch:
thanks to the caching mechanism, it will effectively continue from where it previously failed" (lines 995 to 1001,
1024 to 1030) [opened]. A second system states the premise the kit lacks: equal documents give equal results
"provided that the jobs are themselves deterministic" (lines 460 to 463) [opened]. So a hit is a result that passed,
not the result a new run would give; hence rule 3.

Mechanism 4, revisions and durability. "The Salsa database always tracks a single revision. Each time you set an
input, the revision is incremented ... For each input, we also track the revision in which it was last changed";
where a function "only consume[s] values of high durability and, if no high durability input has changed, it can
skip traversing their dependencies" (its two pages) [opened]. Condition: changes are applied by one program at known
moments; D131 has that. In the kit a generation is the revision. Size of a hit [mine]: one request saved, r times
its levels plus its tail and output on its model; the share of hits is not known (measurement 15).

What speaks against the choice. A key from content finds exact repeats only [index: S7-30]; a program's hash is the
far end of separation, and a nearly equal cue finds nothing [index: S8b-13, S8b-16]. So the same edit at fifty call
sites gets no reuse here; it is D132's pattern lane and D138's stored rule. An update that stops where the change
dies needs values whose sameness can be told; a model-written summary has none but equal text [account: S5a-34, from
a partial account]; the kit's summaries are made by programs (D134), so equality is a hash. A wrong product in a
reuse store is copied into every later job [account: S1-36, read whole]: that is why only passed results serve and
why the hashes are computed again. What repeats v3, and the law that puts it there: keys from content, and reuse of
an attempt that still meets the looks (mechanisms 2 and 3). New: the key's contents, the two kinds of result, the
walk with its cut-off, the classes of durability, the variant in the key.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/bsac/paper.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t3-skyframe/skyframe-content.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t3-salsa/algorithm.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t3-salsa/durability.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/aiida-2020/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/repos/aiida-core/aiida-core.zip` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/fireworks-2015/text.txt` ;
the blocks S1-32, S1-34, S1-35, S1-38, S3b-28, S5a-23, S5b-13, S1-29, S1-36 and S2-28 as accounts, and S7-30,
S8b-13, S8b-16, S5b-27, S1-4 and S8b-7 from their index rows: if S1-29 is wrong that a body edit leaves the outward
text unchanged, the cut-off cuts nothing and rule 6 redoes the whole reverse closure, which is safe and dearer; if
S1-35's law is wrong in the direction of too small a key, rule 3's second look at the hashes is the only guard;
S5a-34 comes from a partial account and rule 6 does not need it; assumption: a place's outward text is a function of
its text that a program can compute in the languages the kit serves.

**Refuted if.** Places kept in a later generation on an unchanged key are named at fault by the whole check more
often than places written afresh; or the walk with its cut-off marks most of a job after an ordinary amendment, so
that every generation costs a whole pass; or an answer reused across jobs lands a fault traced to text that was not
in its key; or hits inside a job are near none and restarts are rare (the part is then idle, not wrong).

### D151. The fixed forms: a description that names no worker, a run made once from released forms; one place record between the parts; the kit installed as one unit pinned by its content

**Depends on.** D126 (kind (g) ruled out for jobs, kept for the kit's own stages and forms); D127 to D148 (what each
stage takes and gives; L21); D133, point 2 (the answer's exact syntax is left to this decision); D146 (the order,
the answer in the spool, the reading; the status file); D148, rule 7 (the kit's gates live in the kit's own unit).
It settles the fourth form of place 11 as far as the kit's own stages go. New: v3 has no decision on it.

**Alternatives.** (a) No fixed form: a model writes the plan and the workers' instructions as prose for each job (a
lead with helpers). (b) Forms left to each part, the set-up kept in the repository's own settings folder (kit v2 and
v3 in effect). (c) A released description per kind of job, run by an engine (S6b-41 at full strength). Strong: the
plan is tested once and run many times. (d) The description kept apart from its running, with every item a
requirement or a hint, and settings taken from the nearest level (S2-40). (e) One written form as a narrow waist
between the parts, each kind of worker and check behind an adapter (S5a-12, S5b-17); a place as an environment
behind a reset-and-step contract (S3b-49). (f) (d) and (e), with (c)'s release and once-only run applied to what is
the same in every job: the kit's own forms; and the platform's unit of installation, pinned by content (S4a-41,
S4a-42).

**Ruled out.** (a): a plan in prose cannot be tested by a program before the width, and D128, item 7, and D129, item
3, need exactly that [part]. (c), for jobs: a job's places and borders differ per job (the frame's ground); how alike
jobs of a kind are is not known, so it is not ruled out by evidence. It is kept where it holds already: D132's
pattern lane is a released recipe applied by a program, and the kit's forms are released. (e)'s environment with a
step loop: a worker of one request takes no step; of that block only "done" kept apart from "cut short" is used, and
D141 has it. (b): P4 had to assume the worker's form to write its port (its hand-back, point 6); a fixed form makes
that one adapter.

**Choice.** (f). Fixed:
1. *Three documents for a job.* The description says what: the request's words, the base's key, the places with
   kind, write set, read set and marks, the entries, the order edges, the checks of each place by name, the target,
   what done means. It names no model, effort, width, number of attempts or form of worker. The mapping says how,
   this time: D137's table, D142's M, D143's k, D144's switches and lists, D145's budget and lines, D132's lane.
   Programs write it at run time from the standing store. The run is the ledger (D149). The description is closed
   for a generation; the mapping changes only at declared points; every line of the run names the versions of both.
2. *Requirements and hints.* Every item of the description is a requirement (met, or the job is refused before the
   width with the item named) or a hint (may be ignored; never needed for success). Every setting of the mapping is
   taken from the nearest level that gives one: place, kind, area, job, the kit's default. A value the person gives
   for a run stands above the stored ones.
3. *Released forms.* For each kind of request (a worker per kind of place, a look per kind of cause, each naming
   stage, the head, the warm request) one form: the tail's fixed text, the answer's syntax, its parser, its rule for
   the output cap. For each kind of place its row. A form has a version, the hash of its content. It is released
   when it has passed the standing set of small jobs with known results (D154) and the proofs of its checks. A run
   uses released forms only. A change of job changes the description alone; a change of a form is a new release and,
   by D150's rule 8, a new key.
4. *A run is made once.* A run is the description, the mapping's versions, the forms' versions, the unit's hash and
   the base's key. It gets a random id when it is made, beside its content keys, and is executed once. The same job
   done again is a new run that reuses by key.
5. *A request for a state is not the state.* Between the controller and the port, the check slots and the lander
   only three written things pass (D146): the order, the answer or outcome, the reading. An order asks for a change;
   only the outcome's line in the ledger is the change. "Sending", "checking" and "landing" are states that wait for
   a report, and a silent one is D147's.
6. *The place record is the waist.* Every part reads and writes a place only through one record, which holds its key, kind, state
   (D149's list), reach, entries, the tags of its attempts, each look's outcome with the check's name and the hash
   of its message, its grade where its checks grade, its cost by kind of token and model, its marks. Kinds of worker
   (a bare completion; a workflow agent of one lean definition, D133's other branch; a session in a lane; a stored
   rule; a pattern program) and kinds of check (the checks of form, a build, the reaching tests, a look by a model,
   the whole check) stand behind adapters to that record. Adapters number the kinds of worker plus the kinds of
   check, never their product. An adapter is written by hand.
7. *No shared state between parts.* Parts exchange records and texts by key through the ledger and the stores, and
   nothing else; no part keeps a derived value outside them. Each part is tested alone against the record's schema.
   The schema has its own version, apart from the way it is written to disk.
8. *The answer's syntax* (for D133). Plain text in marked blocks, one kind an answer: change blocks, each with the
   key of a location from the list the request gave and either the location's new text whole (for own text under a
   set length) or an old stretch and its replacement, exact; need-for-text items (the name if known, the kind, where
   it is thought to lie, what for); a need for the template (the entry's key or "missing", and what is wrong); "no
   change needed" for a candidate (P1); "this is larger" with a start set, in lane 1 only (P1). What does not parse
   is counted as dropped and fails the check of form.
9. *The unit of installation* is one plugin folder of the platform: the port (a mod's module), the one hooks file
   with the gates of D148 for sessions in lanes, the agent definitions for the lanes and for D133's other branch,
   the controller and its programs as executables, the released forms as files. Not in it: text that is always
   loaded (the base's level is the kit's own text in the request); state (the runs' folders and the standing store
   go to the unit's data folder, which survives an update); anything in the person's settings files. The unit is
   pinned by its content, states the host versions it was made for, and a program checks that range before a job
   (D148, rule 5).
Parameters that a measurement sets: the length under which own text is returned whole (measurement 37 gives the
share of answers that pass the check of form under each syntax). Optional spending: none.

**Why.** Mechanism 1, the recipe apart from the equipment. "A principal element of Batch Control is to separate the
process control from the equipment control"; equipment loops "know how to control their own hardware, however these
control loops are not linked together into a process"; "the recipe can define any process configuration, within the
maximum design limits of the equipment"; a change of process "requires no change to the equipment design. Only the
recipe needs to be validated"; "Once the Master Recipe has been tested, it can be released ... A Control Recipe is
generated from a released Master Recipe. Each Control recipe can be executed only once, so that each production
batch is traceable to this unique instance"; "The states ending in 'ING' are transient states in the batch engine,
which request a state change"; parameters at three scopes (a vendor's account of the batch standard, lines 63 to 81,
89 to 95, 107 to 109, 186 to 193, 432 to 433) [opened]. Condition: equipment that holds for any recipe inside its
limits. In the kit that is a form that holds for any place of its kind: an assumption until the pass share by kind
is measured (40); the problem's and a choice. Size in its field: none; it is a standard. In the kit [mine]: what has
to be tested again after a change is the form changed and nothing else; a new job tests nothing of the kit.

Mechanism 2, requirements against hints. "A task execution never fails due to the inability of the execution engine
to recognize or satisfy a hint"; "A hint must never be required for successful task execution" (a workflow
language's specification, lines 6317 and 6565) [search]; a second standard speaks of "well-defined hints or
mandatory requirements" (its paper, line 279) [search]. The field's sizes are on an account: the same descriptions
kept over twenty years of machines, 23,405 workflows moved to other sites without change [account: S2-40]. Condition:
a description complete enough to run anywhere; for code it is the cut with its entries and checks, which D128 and
D129 make. In the kit [mine] the gain is not across machines. One description can be run at widths 1, 2, 4 and 8
(measurement 58), under both branches of D133 (45) and by two versions of the kit, without being cut again; without
it each such comparison differs in its cut as well as in what it means to compare, and D153's paired design falls.

Mechanism 3, one waist. "we developed a 'narrow waisted' layering model for building scientific analysis systems"
(a genome stack's report, lines 170 to 171) [search]. A laboratory system keeps its planner "agnostic about actual
scientific procedures" so that it "can thus be applied to different procedures simultaneously", and says of the
adapter: "this programming exercise is the only manual step to the deployment, and cannot be automated" (its paper,
lines 199 to 206) [opened]. Law [account: S5b-17]: with one interface a new part needs one adapter. The price is in
the same block: what the interface hides, the planner cannot use; one number back loses the reason for a failure.
So the place record carries the check's name and the hash of its message, and the cost, not one bit. The condition
for putting together parts that were tested alone is no shared state between them [account: S5a-12, an old account
whose places were not opened]; point 7 makes it hold.

Mechanism 4, the unit. "A plugin is a directory of skills, agents, hooks, and MCP servers, plus a `plugin.json` file
... Claude Code loads the directory as one unit"; the install folder "changes when the plugin updates. Don't write
state there", and the data folder is "a directory that survives updates"; "Without a version constraint, your plugin
accepts any new release of a dependency. If that release renames an MCP tool your plugin calls, your plugin breaks
for everyone who updates"; `engines` gives "The Claude Code versions that the plugin works on" (the plugin pages:
creating, line 9; components, lines 610 to 612; dependencies, line 25; the manifest, line 143) [opened]. Law
[account: S4a-42]: a unit is the same on two machines only when it is pinned by content. The platform's conditions:
which host version runs here (measurement 4); whether a mod's module loads from a plugin in the kind of host D146
needs. Neither was tried.

What speaks against the choice. A fixed form outlives its reasons. The field that named the waist reports layers
merged in practice, and an interface set too low that leaks or set too high that hides what a user needs [account:
S5a-12]. The edit syntax of point 8 is this session's own, with no source behind it: it is a parameter with its
measurement, and the form with the fewest failed answers stands. What repeats v2 (an installed kit) has the law of
mechanism 4; nothing here repeats v3, which has no such decision.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/copadata-batch-control/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/A-labsched/wdl-spec/SPEC.master.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/A-labsched/cwl/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/adam-avocado-2015/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/lab-chemos/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_create.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_components.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_dependencies.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_manifest-reference.md` ;
the blocks S2-40, S5a-12, S5b-17, S4a-41 and S4a-42 as accounts, S3b-49 from a partial account, and S3b-5, S5a-11 and
S3b-26 from their index rows: if S5a-12 is wrong about what makes parts compose, point 7 stands as a choice with no
field behind it; if S2-40's sizes are wrong nothing changes, since none is carried; if S4a-41 is wrong about what a
plugin can hold, the unit is two things (a plugin and a program beside it) and point 9's pin covers both; assumption:
the kinds of place are few and stable enough for one form a kind.

**Refuted if.** One description cannot be run at two widths, or under the two forms of worker, without being cut
again; or the pass share of one form varies across the places of its kind as much as across kinds; or a form's
result on the standing set does not foretell its pass share on real places; or the unit cannot carry the port on
this platform.

### D152. The life of a holder: classed by how fast its worth falls and whether it comes back; a session ends at a line set ahead and is followed from the record; an idle one is not revived; no compaction

**Depends on.** D126, property 4 (an island is one request where it fits, else one session); D132 with L23 (the
lanes and who holds each); D133, point 4 (such a session is a subagent with tools, or the host); D143, point 2 (for
a session the law of a pass gives long runs, handed here); D146 (the host session takes no turn; the controller can
be stopped and started); D147 (a session in a lane has no reserve); D148, rule 3 (a lane's session works in a copy);
D149 (the record, and its point 8). It settles place 28. New: v3 had no session to hand over.

**Alternatives.** (a) The session runs on through the platform's compactions, with or without text a program feeds
into the summary (as shipped; S4a-13, S4b-14). Strong: nothing stops. Weak: a hand-over through a model's summary.
(b) A note written by the session at a threshold (kit v2). (c) No rule: every worker is a request and the lanes are
"a session as it is" (kit v3). (d) Renewal on a fixed count of requests. (e) The field of worn working parts at its
strength (S6b-42, S6b-43, S6b-44): each part classed by how fast it declines and whether the decline can be undone;
renewal as routine where it is fast and reversible; a level of worth, set ahead, at which a slow part is replaced;
grades of renewal weighed by what each costs, gives back and how often it can be repeated; a decline fitted with a
floor. (f) An idle session revived, or a fresh one started (S4b-19). (g) (e) with (f) settled by the platform's own
cost law, the field's law of hand-over (S6b-38), checkpoints inside the unit (S5a-22, S5b-16) and the change of
worker made by a program and not between workers (S6a-40).

**Ruled out.** (b): the note is a model's account of itself (D149). (c): P1 gives the share of places in islands as
unknown between none and all [part]; with that share large the lanes are most of a job and need a rule. (d): a count
of requests sees neither the size of the window nor an idle gap. (a), as the default: a compaction "replaces your
message history with a summary. This invalidates the conversation layer: the next request has a new, shorter history
that doesn't share a prefix with the old one" (the page on the cache, line 179) [opened], and what such a summary
loses is the early, standing instructions [account: S4b-14]; it is the alternative D149 ruled out, with the cache
thrown away as well. It is not ruled out by a measurement: faults per place before and after a compaction, against a
successor from the record, are measurement 45, and (a) stays the other branch for lane 5, where the window is the
person's own conversation.

**Choice.** (g). Fixed:
1. *The classes.* A worker, a look, a naming request and the head are requests: their life is one request, renewed
   every time, and there is nothing to decide. A cached level declines fast and wholly and comes back by a write:
   D136. A session's window grows with every step; it comes back wholly by a fresh start from the record and partly
   by a compaction. An entry of the standing store and a stored rule decline slowly, as the code changes, and come
   back only by being derived again: D138. A released form declines when a model changes: D151, with the standing
   set run on a clock (D154).
2. *Where a session is used* is D132's: an island too large for one request, a search with no clue, work with the
   person, a job that left the width. It runs in a copy (D148) on the model D137 gives it.
3. *No hand-over inside a unit where that can be had.* A session is given one island. An island whose planned text
   (its places and their views) is more than half the end line is not started as one session: it goes back to D128
   as a sign that the cut is wrong, or runs as a chain of sessions with its hand-overs planned at place borders.
4. *Checkpoints by a program.* When the session says a place of its island is done, the kit's program takes that
   place's change from the copy, runs the checks of form and D131's tests, and writes the place's line. The session
   is told the verdict and nothing else. So an end of any kind loses at most the place in hand.
5. *The end line,* set before the session starts, is the least of: the platform's auto-compact window less a margin
   of two of the session's largest steps, so that a compaction never starts; the worth line, which is the fill at
   which the pass share of the session's places has fallen to a set share of its first places' (not applied until
   measurement 45 gives it); and the size line of point 3. The kit's hook also refuses a compaction in its sessions.
6. *Ending.* A session is ended, never compacted, at its end line; when it has been idle past its cache's life and
   its window is larger than a successor's start; and when its process is lost. The controller starts the successor.
   Sessions never hand over to each other.
7. *The hand-over record,* made by a program from the ledger and the copy, and nothing written by the session that
   ends: the job's words and the island's entries, as the first session had them; every place of the island with its
   state and the key of its accepted change; the copy set back to its last checkpoint, with the unfinished work in
   hand thrown away; the verdicts so far for the open places, cut; the needs raised and their state; the guards in
   force and every denial listed (D148); what stands for the whole island (entries, conventions), read from the
   record again and not from the predecessor.
8. *The cross-check,* by a program before the successor's first request: the copy's tree has the hash of the last
   checkpoint; the base's key is the one recorded; the tests stand as the ledger says; the lane's rules are in
   force. A difference stops the lane (D148's hold) and is reported.
9. *A searching session* is short by D132's rule and returns a start set. If it reaches its end line without one, a
   single successor is given the files and ranges it had named so far; after that the job goes to lane 5.
10. *A session with the person* is the person's. The kit writes nothing into it. Its status file says when the
    idle rule of point 6 would make a fresh start cheaper. Keeping it warm while the person is away is optional
    spending, bounded below.
11. *The host and the controller* hold nothing (D146). A lost controller is started and reads the ledger. A lost
    host is started and finds its orders in their folder; what is lost is the requests in flight (D147). The port
    writes a line each minute, and a missing line, not a missing process, tells the controller that the host is gone.
12. *The platform's own hand-overs are not used for a kit session:* a resume, a move to the background, a
    compaction. A fork is used only as D133 has it, for several answers on what a live session has read.
Parameters that a measurement sets: the worth line and its share (45); the margin; the half of point 3. Optional
spending: reads that keep a lane-5 session warm, at most T_L (w / r)(1 - S/W) of waiting.

**Why.** Mechanism 1, the decision by rate and reversibility. "it is inevitable that all catalysts will decay"; a
table classes each cause of decline as fast or slow and as reversible or not (fouling: fast, yes; poisoning: slow,
usually; sintering: slow, sometimes; chemical degradation: varies, no); "The ability to reactivate a catalyst depends
upon the reversibility of the deactivation process"; "The decision to regenerate/recycle or discard the entire
catalyst depends largely on the rate of deactivation. If deactivation is very rapid ... repeated or continuous
regeneration becomes an economic necessity" (the review, lines 32, 1709 to 1722, 2384, 2391 to 2393) [opened]. The
level is set ahead: a part is replaced at "the minimum design activity level (typically 65-75% of fresh activity)",
while one plant ran until "50-60% of the initial activity has been lost"; grades: rejuvenation, where "activity is
partly recovered, but none is added", against regeneration, "complete restoration", at "approximately 60%" of the
price of new (lines 2805 to 2807, 2851 to 2853, 2893 to 2897, 2995 to 2996) [opened]. A decline is fitted with a
floor: the simple power law "is, in general, not valid ... because it assumes that surface area or dispersion
ultimately reaches zero", and the general one adds the limit, with an order "either 1 or 2" (lines 906 to 921)
[opened]. Condition: the rate of decline is known for the part. For a session it is known in cost (R1) and not in
worth; that is the missing number (measurement 45). The field's three factors of activity have no counterpart and
are not carried. In the kit [mine]: every request fresh on a kept prefix is the field's fastest case, renewal as
routine; a fresh start from the record is its regeneration, whole and dearer; a compaction is its rejuvenation,
partial, with a harm of its own, since what it drops is not seen again.

Mechanism 2, what renewal costs on this platform. A session "sends your full conversation with every request", and
"your first message after a break longer than the cache lifetime misses the cache and reprocesses your full context"
(the page on costs, lines 388 to 390) [opened]; "The idle thread re-reads its whole conversation when a follow-up
reaches it, so a fresh thread can use less" (the page on projects, line 519) [opened]; a summary's request "reads
your prefix from the cache" while warm and "reprocesses that history as uncached input" when cold (the page on the
cache, lines 184 to 186) [opened]. A hook can refuse: "If compaction was triggered proactively before the context
limit, Claude Code skips it and the conversation continues uncompacted", and if it was triggered to recover from a
limit error "the current request fails" (the hooks page, lines 3496 to 3497) [opened]; a subagent's window for it can
be set to "a token count of `100000` or more" (the subagents page, line 1227) [opened]. Derivations [mine], with W
the window, S a successor's start (the fixed load, the hand-over record, the texts it must read again), a the tokens
a step adds and m the steps left. Going on costs r m W + r a m(m - 1)/2 in re-reads; a successor costs w S and then
r m S + r a m(m - 1)/2. A successor pays on the charge only if m > w S / (r (W - S)). With S = 105 K, W = 300 K and
w = 1.25 that is 7 steps at r = 0.1 and 67 steps at r = 0.01. So at this plan's one fit the charge gives almost no
reason to end a working session early, which agrees with D143's long runs; the end line is set by the hard limit and
by worth. An idle session is another matter: reviving it costs about W fresh, a successor w S, so the successor is
cheaper whenever S is under W. Bridging k lives of idleness costs k r W and saves w (W - S): it pays while
k < (w / r)(1 - S/W), which is 8 lives at r = 0.1 and 81 at r = 0.01 with the sizes above. These are illustrations
with assumed sizes; the weights are measurement 31.

Mechanism 3, the hand-over. The highest risks are named: "During plant maintenance, particularly when this work
continues over a shift change", "When safety systems have been over-ridden", "Following a lengthy absence from
work"; and the structural remedy: "plan maintenance work to be completed within one shift, thereby eliminating the
risk" (the guidance on hand-over, lines 50 to 53, 60 to 61) [opened]. Those are points 3, 7 and 8: no hand-over
inside a unit, the guards in force listed, a cross-check after an absence. With the path shown, a successor
overwrote twice as often (D149's place) [search]; so the copy is set back to a checkpoint and the unfinished work is
not passed on. A checkpoint inside a unit bounds the loss to the stretch between two of them [account: S5a-22; one
sentence of its text seen: "checkpointing reduces the amount of work that is lost", line 133] [search]; here it is a
program's work and costs no tokens, so it is always taken. The change of worker is made by the part that sets the
hold for the next one, not by two workers agreeing [account: S6a-40].

What speaks against the choice. Starts hold most of a plant's incidents [account: S6b-37], and every successor is a
start; point 8 and D148's list of preconditions are the answer, and the derivation above does not add starts for the
charge's sake. The field's one-at-a-time renewal of layers has no counterpart for levels of a prefix, where a
changed level ends every level after it [account: S6b-44]. Nobody has measured that a summary is worse for a session
than the record; the choice rests on D149's ground and on one study of hand-overs between agents. What repeats v2 is
a hand-over at a threshold; the law that puts it there is the level set ahead (mechanism 1), and the note is now a
program's.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/catalyst-deactivation-review/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/prompt-caching.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/costs.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/hooks.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/claude-projects.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/sub-agents.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/agent-view.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/hse-common3-handover/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/foldingathome-beberg-2009/squeezed.txt` ;
the blocks S4b-14, S4a-13, S4b-18, S4b-19, S4b-20, S5a-22, S5b-16, S6a-40, S6b-37 and S6b-44 as accounts: if S4b-14
is wrong about what a summary loses, alternative (a) is ruled out only by D149's ground and the other branch weighs
more; if S4b-20 is wrong about what carries when the platform moves a session, point 12 loses nothing, since the kit
uses none of those moves; assumption: a session can be made to finish one place of an island before it starts the
next, so that checkpoints fall at place borders.

**Refuted if.** Successors started from the record make clearly more faults per place than sessions that ran on
through a compaction at the same window; or faults per place do not rise with the fill of the window inside its
range (the worth line is then idle, and only the hard line and the idle rule stay); or most island sessions reach
their end line before their island is done; or the cross-check often finds a copy that differs from the last
checkpoint.

### D153. Measuring: the four counts at every request, by the program that sent it; the report as named parts of the gap to the job's floors; guards watched by exception; a gain judged on paired, held-out jobs after the spread is known; settings computed from the store, one change at a time

**Depends on.** D125 (what is reported for every job); D137, point 8 (the floors); D139 (the cover table and the
proofs); D145 (the meter, the trim, the weights); D146 (a stamped line at every change of state); D149; D138 (the
standing store and its read table); D151 (one description run more than one way). It settles place 70. It replaces
the report against floors of v3's D122.

**Alternatives.** (a) Estimates from transcripts afterwards (this repository's present way). (b) The platform's own
meters: a session's usage page, the totals a helper's result carries, the plan's bars. (c) Floors computed after the
cut, the report beside them, paired whole jobs at least twice (kit v3). (d) One score a job: the suite passes; total
tokens. (e) The fields' instruments at their strength: counters on both sides of every wrapper (S3b-9, S3b-56);
overhead as a sum of named parts over an intrinsic cost (S7-15); three figures of a checked process drawn against
the error (S6a-31); the spread of times through a vessel as a diagnosis (S6b-16); indicators that lead and lag,
reported by exception (S6b-36); accuracy as a distribution against a reference, in paired runs (S7-17); held-out
sets and repeated runs (S5a-52, S5a-54, S5b-33); tests ranked by realism (S6b-47); a table of contacts balanced
before any ratio is read (S8a-24), against a null model (S6a-17); a model that runs where formulas stop (S3a-47).
(f) The kit improves itself: a search over its own form (S3a-37) or a model fitted on its passed work (S5b-24,
S5a-35). (g) (e), with every setting computed from the store's counts by its decision's own formula.

**Ruled out.** (a), as the instrument: an estimate from a transcript cannot tell the four kinds of token apart, and
this repository's own note says such estimates run low [file]. It stays the way to count past sessions. (b): a
helper's totals "cover the final request only", "This isn't a total across the whole run" (the hooks page, lines
2044 and 2053) [opened]; the session's cache line "covers the main conversation only, not subagents", and the plan's
shares "can add up to more than 100%" (the page on costs, lines 54 and 64) [opened]. (d): one check on the whole job
is an average over many places, which one large fault hardly moves [account: S7-17], and a total names no stage.
(f): by D126's property 7 and the repository's rules 3 and 9, which forbid a trained part without a hypothesis of
its own and a sweep over forms to find a design. The blocks on it are placed outside, except two laws of measuring
taken from them: one change a round, so that a change in the score belongs to it, and the spread of one change's
score over repeats (0.055 on that field's test set) [account: S3a-39]; and one finding, that a design made on one
model or set carried to another from almost nothing to more than at home [account: S3a-41]. (c) is kept; it lacks
the instrument, the parts, the spread and the read table.

**Choice.** (g). Fixed:
1. *The instrument is the sender.* For every request the kit sends, the port writes the answer with the four counts
   and the model before anything judges it (D146, D149). A request is counted when it is sent (D145's reservation)
   and when it is answered, whatever becomes of it: failed tries, proofs, warm and keep-alive requests, naming and
   head requests stay in the job's count. For a session in a lane, whose requests the kit does not send, the unit's
   mod reads the same four counts at every request of the session and of its helpers and writes the same line. No
   figure a model reports about itself is used, and no total the platform gives for a helper.
2. *Conservation checks,* by a program at every generation's end, a breach reported by exception: per answer, blocks
   in = records out + counted drops; per place, attempts opened = attempts closed; per job and model, tokens by kind
   summed over requests = the job's totals; per reading, the kit's count in points against the plan's (D145 keeps
   the difference); places in work less throughput times mean time = stock that is not moving.
3. *Where each number is read.* The pass share, the need share, tries and times per kind, model and effort: the
   ledger. The fault share of passing work: faults found after acceptance and after the hand-back, per landed place.
   What a look misses: its proofs (D139). The serial share s: the time in steps every piece passes one at a time
   (the head, the template's checks, the warm step, the whole check, the landing) over elapsed time, from the
   ledger's stamps. The weights: D145's slow loop, first measurement 31. The plan's reading: the session's usage
   call. Tokens re-read per token taken in are printed and never used for the charge (the frame, 3.2).
4. *The report of a job* is printed from the record, each measure against the job's floor, and the gap is cut into
   parts that each have an owner. Tokens and charge above the floor: copies (a level read by more than one request,
   and a level written more than once); rework (attempts that did not land: failed tries, variants not kept, second
   starts, stale answers); looks by a model and proofs; locating (naming, candidates that answer "no change
   needed"); the template beyond its first writing; control (warm and keep-alive requests). Time above the floor:
   waiting for a check slot; waiting for the slowest of a wave; the steps of s; waves beyond the first; waits at a
   line. Each part is given as a share of the floor, and the parts have to add up to the gap. For quality, per kind
   of place: wrong places landed over places landed, time per landed place, tokens per landed place, and landed
   right over all places beside landed right over landed (D141). For hallucinations: names refused at the check of
   form per landed place, and statements of the hand-back with no line behind them.
5. *The spread of times as a diagnosis.* Per kind of place, from start to acceptance: the mean, the variance, the
   square of the mean over the variance (the number of stages in a row the times behave like), a second peak (a
   second route: a widening, a remake), a place accepted without a stage of its row (which has to be none), and the
   stock that is not moving. Read for the middle of a large job; for a small job the report says "too few".
6. *Guards by exception.* For every guard (each look of a row, each hold of D148, the trip of D145): one count that
   lags (faults of its claimed kind found later) and counts that lead, chosen by three questions (what has to be
   right on every occasion; what wears; what happens most often): whether it ran on every place it was dealt, its
   voids, whether its proof fell inside its interval, its share of refusals. Only exceptions are raised. What comes
   free (tokens, passes, time) is never read as a sign that a guard works.
7. *How a gain is judged.* The unit is one description (D151) run two ways: paired by job, and inside the kit by
   place. Before two settings are compared, one setting is repeated and its spread is written down; a difference
   under twice the standard error of the paired differences is reported as "not told apart". The jobs are held out:
   no setting, form or store entry was made on them, which a program tests by the content keys the store's entries
   carry (D138); repositories other than the owner's are among them. The baseline is the vendor's session at its
   own best setting on the same jobs, with the same checks and the same later look deciding right and wrong on both
   sides. Every figure says how many runs and jobs it rests on. Small fast tests rank two candidates of one setting
   once measurement 57 has shown that they rank as whole jobs do; a rate (tokens a job, faults a place, s) is taken
   from whole jobs on real repositories only, and kept against the position in the job. The whole distribution over
   places is shown with its outliers, never a mean alone. The value of a width is given as the job's charge over
   its speed-up against the baseline; it is reported and never steered by alone (D125).
8. *The read table.* Rows are requests by place, columns are items; each cell counts given, used (a program finds
   the item's name in the accepted change) and named in a need. Before any ratio is read the counts are corrected
   for each item's own visibility and each place's own appetite, by fitting row and column factors until both sums
   are equal; a link is judged against a base of distance on the map and kind of item; a finding is used only if it
   stands under two corrections (the fitted one, and one with the factors named: length, entry point, given to
   all); a high cell says nothing of how often within one job.
9. *Where formulas stop.* A size inside one loop comes from its decision's formula. A size that hangs on several
   loops at once (the selector with the look buffer, remakes and second starts; areas with their warm reads;
   generations with held needs) comes from a running model: a program that plays the stocks and flows with the
   distributions measured per kind, and in which the real controller's rules run unchanged, since their only inputs
   are events (D146). It is an estimate and is called so; it is used for a setting only after it has given back a
   whole job's stage times within the spread.
10. *How settings change.* Every parameter of D127 to D152 has a start value, the formula that computes it, the
    counts of the store it reads, the count at which the computed value replaces the start value (20), and its
    step (D138, point 5; D144, rule 8). Between jobs one setting a kind changes at a time; the change stays if the
    paired report does not tell it worse. Not changed by this route: the limits of D125, the looks a count
    requires, the forms (a form changes by a release).
11. *Place 70.* A law that a program can hold is held by construction (one writer, own text, the face test), and so
    measures nothing; the measure of error is taken where the law is not forced: the refusals at those tests, the
    reading kind, the faults found later.
Parameters that a measurement sets: the count at which a figure acts; the factor on the standard error; the size of
the held-out set. Optional spending: none inside a job. Repeats and the standing set are experiments with their own
word.

**Why.** Mechanism 1, the instrument. "`result.usage` holds the token counts the Claude API reports for a request,
plus the `model` that answered: `input_tokens`, `output_tokens`, `cache_read_input_tokens`, and
`cache_creation_input_tokens`. The hook runs for subagents' requests too" (the mods page on events, line 339)
[opened]; a bare completion's result "has a `usage` object" with the cache fields (the page on requests, line 167 of
the earlier copy) [opened]; a session's call "returns context window use and plan limits" (line 428) [search]. Law:
counts are exact per request; tokens per landed place need the kit's own tie from a place to its requests, which is
the tag. Condition: the hook needs a mod; where mods do not run, a session in a lane cannot be counted this way.

Mechanism 2, overhead in parts. The tree code's thesis has a section each for the "Complexity overhead", the
"Waiting overhead", the "Communication overhead" and the "Load imbalance overhead", splits the work into "the
intrinsic work, Tintrinsic, associated with calculation and the additional time", and finds: "Most of the overhead
is due to processor synchronization and redundant calculations" (its contents, lines 432 to 438; lines 1169, 6166 to
6169) [search]. Law [account: S7-15]: the overhead over the intrinsic time is the sum of the parts. Condition: a
yardstick that is the same under any cut; here the floors of D137, which take q = 1 and no needs. In the kit [mine,
an illustration with assumed sizes]: 100 places on a level of 20 K, a tail of 4 K and an answer of 1 K at five
times, thinking left out, have a floor near 925 K fresh-input equivalents; copies are 2 % of it at r = 0.01 and 21 %
at r = 0.1; rework at f = 0.3 is 43 % of the places' own charge. On those numbers the large part is rework, not
copies. Nothing says the numbers are ours; the cut into parts is what would show it.

Mechanism 3, the spread of times. "A useful diagnostic tool is the residence time distribution"; its variance
"measures the broadness of the distribution"; for tanks in a row the number of tanks is the square of the mean over
the variance; and "RTD (residence time distribution) are useful for diagnosis, but not for reactor design" (the
course notes, lines 1314 to 1333, 1484 to 1490) [opened]. Condition: steady flow; a job has a start and an end.
Mechanism 4, guards. "Active monitoring provides feedback on performance before an accident or incident, whereas
reactive monitoring involves identifying and reporting on incidents"; injury rates "were not predictive of process
safety performance"; an audit may verify "that the right systems are in place rather than ensuring that systems are
delivering the desired safety outcome"; "As success should be the normal outcome then choosing a negative metric
guards against being swamped by data (reporting by exception)"; and the three questions (the standard for fuel
storage sites, lines 2150 to 2153, 2163 to 2165, 2177 to 2180, 4213 to 4215, 4225 to 4231) [opened].

Mechanism 5, judging a gain. A share counted on n runs has a standard error of the root of q(1 - q)/n; two designs
ten points apart near 0.8 take about 120 jobs each (the frame, D125) [mine]. The difference of two runs on the same
job has the variance of the two less twice their covariance; if a job's outcome goes with how hard the job is, pairs
tell a smaller difference: at a correlation of a half, about half as many jobs [mine; the correlation is not known,
measurement 57]. The fields' own practice: "We used splits that were impossible to have been scraped in training
data"; "The comparisons are not exactly matched between humans and other previous reported results" (an agent
system's paper, lines 634 to 638) [opened]; of comparing two tools on 100 items, the quality of a result "is in our
opinion is an ill-defined metric" and "The only fair way to find out is to synthesize the compounds" (a planning
tool's paper, lines 251 to 258) [opened]; "we calculated a cost ratio metric by dividing the cost of the workflow by
the xSpeedup" (an accelerator study, lines 432 to 434) [opened]. Tests by realism: "the ideal test would require
only a small catalyst sample, a simple, inexpensive apparatus, and a few minutes"; small tests are "especially
useful for screening ... to determine relative strength"; "the more realistic large-scale tests are probably needed
for accurately determining design attrition rates" (the review, lines 1616 to 1617, 1636 to 1639) [opened].

Mechanism 6, the read table. "Oi,j = Bi Bj Ti,j where the sum of all relative contact probabilities Ti,j for each
bin equals 1. The biases are only assumed to be multiplicative. This is solved by matrix balancing, or proportional
fitting by an iterative correction algorithm"; the other way names each bias as a factor (the course text, lines
269 to 281; the signs between the letters are lost in the copy) [opened]; the law of even cover is offered as "a
null model for detecting deviations from random coverage" (the paper on coverage, lines 22 to 24) [opened].
Condition: bias that multiplies per place; assumed in the field and not shown for reads of code. The field's table
is symmetric; the kit's has requests on one side and items on the other, so two sets of factors are fitted [mine].
Mechanism 7, a model that runs. For numbers present and for blocking "we can avoid tracking the time. All we need
to do is to collect the relevant information about the process at PASTA time points" (the queueing text, lines 8269
to 8275) [opened]. Condition: arrivals of the kind that rule is named for; the kit's starts are a dispatcher's own
[account: S3a-47], so the sampling is checked against time averages inside the model.

What speaks against the choice. The discipline of point 7 is dear: at 120 jobs a side, or 60 in pairs, for ten
points, most settings of the design will stand at their start values for a long time. Holding jobs out shrinks what
the store may learn from. A proof loads the look it proves. A quantity kept by construction stops measuring
[account: S7-17], which point 11 answers only in part. The measure of a search against chance (S5a-53) needs a job
whose every outcome is known beforehand and fails for real jobs. What repeats v3: floors as the denominators, and
paired whole jobs at least twice; the laws are mechanisms 2 and 5.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_events.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/hooks.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/costs.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/salmon1991-thesis/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c1-mit-10-37-reaction-engineering/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/pslg-fuel-storage-lopa/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/catalyst-deactivation-review/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/ai-aviary/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/plan-aizynthfinder/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/parabricks-bmc-2023/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/chromatin/mit-6047-compiled/text-ch22-chromatin-interactions.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/arxiv-1004.5587-coverage-statistics/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/D-learning/D1-2-zukerman-queueing/1307.2968.txt` ;
the blocks S7-15, S7-17, S6a-31, S3b-9, S3a-39, S3a-41, S3a-47, S6b-8, S3a-38 and S2-26 as accounts; S3b-56, S5a-52
in part, S5a-53 and S5a-54 from partial accounts; S5a-4, S5a-9, S1-40, S3a-54, S8a-11, S2-15, S3b-53, S3b-54, S6b-5,
S6b-35, S7-10, S8a-6 and S3a-28 from other parts' notes: if S7-15 is wrong about which parts were large in its
field, nothing changes, since no size is carried; if S3a-39's spread is wrong, the rule that the spread is measured
first stands on arithmetic; if S6a-31's three figures are not that paper's, they are still counts a program makes;
assumption: a program can tell from an accepted change which of the given items it used.

**Refuted if.** On a quiet plan the kit's sum of counts differs from the plan's reading by more than the trim
explains (requests the kit does not see); or the parts of a job's gap do not add up to the gap within a few per
cent; or one setting repeated on one job spreads so widely that no setting can be told from its neighbour on the
jobs that can be afforded; or small tests rank settings otherwise than whole jobs do; or the running model, fed the
measured distributions, misses a whole job's stage times by more than the spread; or a finding from the read table
turns round between the two corrections.

### D154. The order of proof: readings first, the whole pipeline built on its record, then one real job read backwards from the hand-back; every decision ended by a named result

**Depends on.** Every decision, through its "Refuted if"; his ruling of 9 December (no review rounds; the whole
pipeline is built, then run and tested backwards); the repository's rule 3 (his word for every experiment, named
with source and size) and rule 9 (the kit has to work where it was not made); the sixty measurements of
`TRANSFER-FINAL.md`, section 5, and those the parts add. It replaces v3's D123.

**Alternatives.** (a) Platform facts first, by how much hangs on each; then the unit; then the template; then
paired jobs; nothing outer built over an inner part that has not held (kit v3, D123). Strong: the cheapest way to
learn that the unit does not pay. (b) The switch at one site, one site with many places, planning, paired runs (kit
v2). (c) Build everything, then compare whole jobs. (d) The whole ladder of sixty measurements, cheapest first,
before anything is built. (e) His ruling at its strength: the pipeline is built whole, with every point of
measurement in it and the open branches behind adapters; before the build only what can be read without a run;
then one real job, read backwards from its result. (f) The order a plant is brought into service (S6b-37, S6b-39,
S6b-47): a review before the start, a first check a few per cent in, small tests to rank and the real test to size.

**Ruled out.** (a) and (b): by his ruling, not by evidence. They are ladders of gated steps, each a round with its
own word; v2 was sent to be built on such a ladder before its design held, and v3's was never run [file]. What they
say about which result ends what is kept. (d): most of the sixty cannot be run before the kit's own programs exist
(the map, the cut, the forms), and a test runs only if its result changes what is done next. (c), as v3 ruled it
out ("the dearest way to learn that the unit does not pay") [file]: answered by (e) in two ways. The first run is
not a comparison, which one job cannot be (mechanism 4). And what v3 feared to lose is one adapter: both forms of
the worker stand behind the place record (D151).

**Choice.** (e), with (f)'s order inside it. Fixed:
1. *Before the build, readings only:* measurements 1, 2 and 4 and the pages behind P4's facts on the usage call and
   on a folder's trust. They fix constants of the forms: the output cap, a hook's time limit, the least length the
   cache takes, the version floors.
2. *The order of building.* First the record, the text store, the place record's schema and the forms' files (D149,
   D151), with the instrument in the sender (D153). Then the programs that need no model: the map, reach, the cut,
   the template's checks, the tests at acceptance, assembly, the lander, the copies, the check slots. Then the port
   and the request forms, with both branches of D133 behind the worker's adapter. Then the controller, its selector
   and the meter. Then the rows of looks and the proofs. Then the lanes and the holders. Then the report and the
   standing store. A part is tested alone against the schema as it is built; that is a builder's test and no round.
3. *What the programs alone show,* on copies of real repositories, with no model and no tokens: measurements 6 to
   13, 17, 27, 28 and 30. They are run as the cut is built, and first of all 7 and 10 (the pairs proved
   independent, the largest island, the pieces a cut gives), because the kind of architecture hangs on them.
4. *The first sitting with a model:* D148's planted faults, then the platform's facts in a few tens of requests:
   32 (a prefix shared between bare completions, and its lapse), 33 (how many at once), 31 (the weights), 35 (how
   late the plan's reading is), 36 (times), 37 (answers that pass the check of form). If 32 or 33 fails, the
   worker's adapter is changed to D133's other branch and the sitting is held once more.
5. *The first job:* one real job on a copy of a held-out repository, at the width the selector allows. It is not a
   comparison. After the first wave (one place of every entry and kind, D143) the report is read once; then the job
   runs to its hand-back. Then it is read backwards. Is the handed-back change right, by the whole check, the job's
   look and a later look? If not: which place, which kind of cause, which look should have caught it. Then the
   report: each measure against its floor, the gap in its parts; the largest part names a stage, and that stage's
   decision is the first whose "Refuted if" is read against the record. Then stage by stage towards the start:
   landing and assembly, the looks, the loop, control, the view and the tree, the template and its generations, the
   cut, locating. The walk does not stop at the first stage that shows a gap; it stops at a stage whose inputs were
   right and whose outputs were not.
6. *Then the measurements on real places,* in the order the first job's gaps give and not in a fixed one, each only
   if its result can change a setting or end a decision. Where the first job gives no order: 40 with 42 (the pass
   share and the cover table), then 41, 46, 45, 43, 44, 39, 47 to 54, and 57 before any two settings are compared.
7. *Then whole jobs:* 58 (one description at widths 1, 2, 4 and 8, each repeated); 59; then the comparison his
   words of 10 December ask for, on held-out jobs, in pairs, each at least twice, the spread first (D153): the
   vendor's session against the kit. Kit v1 can be run beside them; v2 and v3 were never built and are set beside
   the final design as designs only. Then 60, over many jobs.
8. *What ends the design* is the frame's list for D126, each with where it is first read: most jobs one island (3);
   single requests accepted below what four sessions spend (4); most places still answering with a need after one
   widening, the template not settling in three generations, the charge per landed place not under a session's (5
   and 6); s above a half (7).
9. *What ends one decision* is its own "Refuted if". Where each is first read: at 1, D133 and D148 in part; at 3,
   D127, D128, D129, D138 and D146 (the ledger's speed); at 4, D133, D135, D136, D145, D146, D148 and the form
   check of D151; at 5, D130, D131, D144, D149 and D150; at 6, D134, D137, D139 to D143, D147 and D152; at 7, D132,
   D151 (one description run two ways) and D153.
10. *What a result may and may not do.* A result on one repository is a result about one form on one repository. A
    count from transcripts, a replay and the running model are estimates and not tests. No family of methods is
    ruled out by one run.
11. *His word.* Everything from point 3 on is an experiment under rule 3 and is named with its source and size
    before it runs. Nothing of it was tried.
Parameters: none. Optional spending: none.

**Why.** Mechanism 1, the test that fits a modular thing. For a modular artifact the last step "is a checking
activity. The tests are intended to detect unanticipated interactions among the components ... their resolution is
usually localized to changes to one or two components"; for an integral one it is tuning, with changes "to many
components" (the design text, at the places the frame opened) [frame]. Condition: the interfaces are fixed before
the parts; D151 fixes them. So building the whole and then testing it is the order that belongs to the kind D126
chose, and the first refutation of this decision is that the faults do not sit at one or two parts.

Mechanism 2, bringing a plant into service. Among the principles after incidents at start-up: "Conducting and
completing a thorough pre-startup safety review" (the safety board's digest, lines 82 to 83) [opened]. A transfer is
checked early: "initial verification that the fuel movement phase is as expected ... after around 15-20 minutes ...
If 'No' it should be treated as an abnormal situation" (the standard for fuel storage sites, lines 1345 to 1350)
[opened]; that is 2 to 3 % of a transfer of about twelve hours [account: S6b-39]. Small tests rank and the real
test sizes (D153, mechanism 5) [opened]. In the kit: D148's planted faults before the first request; the report
after the first wave; a few places to rank, whole jobs to size.

Mechanism 3, what to try first. A limit that binds has a price and one that does not has none (the frame's method,
part 5) [frame]. The kind hangs on two shares nobody has measured (the frame, 9): the pairs a program proves
independent, which needs no model and so comes at point 3, and how often one request writes a place right, which
heads point 6. Mechanism 4, why the first job is read and not compared [mine]: at about 120 jobs a side, or half
that in pairs, for ten points near 0.8, one job tells two designs apart in nothing; but one job's record names, for
every token and second above the floor, the stage that spent it (D153, points 4 and 5). Size [mine, an illustration
with assumed inputs]: the first sitting is tens of requests, under a million tokens; a first job of 100 places at
L11's charge with f = 0.3 and two thousand tokens of thinking a request is of the order of three to six million
fresh-input equivalents on its model. The cap is his to set.

What speaks against the choice. v3's ground partly stands: if the first sitting shows that neither form of the
worker is accepted at a useful rate, what was built after the port was built for nothing. The order of point 2 puts
the port early, so that the sitting can be held the moment he gives his word; whether the build waits for it is not
decided here, and by his ruling it does not. Reading backwards finds the stage that shows a gap before the stage
that caused it; hence the stopping rule of point 5. What repeats v3 is the list of results that end the design; the
law that puts it there is mechanism 3.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/csb-startup-shutdown/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/pslg-fuel-storage-lopa/text.squeezed.txt` ;
record: `research-tree/build/units/kit-final/transfer/TRANSFER-FINAL.md` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
record: `research-tree/build/units/kit-final/design/PART-1.md` ; record: `research-tree/build/units/kit-final/design/PART-2.md` ;
record: `research-tree/build/units/kit-final/design/PART-3.md` ; record: `research-tree/build/units/kit-final/design/PART-4.md` ;
record: `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md` ;
record: `research-tree/build/KIT-FINAL-DESIGN-STATE.md` ;
the blocks S6b-37, S6b-39 and S6b-47 as accounts beyond the lines opened: if the 2 to 3 % is wrong, the first check
still falls after the first wave by D143; assumption: the stages can be run on copies of real codebases without
touching anyone's files; assumption: a held-out repository with a suite of its own can be had for the first job.

**Refuted if.** A later stage overturns what an earlier one was taken to show; or on the first jobs the largest
parts of the gap cannot be tied to one or two decisions (the design is then integral in fact, and building it whole
before testing was the wrong order); or the first job cannot be run at all for a cause that nothing in points 1 to
4 could have shown.

---

## Consistency across the decisions of this part

- **One tag.** D149's attempt line carries job, generation, wave, place key, variant, try with its class, kind of
  start and attempt number. D150's key takes the first fields that change a result and leaves the rest out. P1, P3
  and P4 each name a shorter tag (their hand-backs); the hand-back of this part lists them for the join.
- **The record is the base of the other five.** D150's key is D149's line. D151's run is D149's ledger and its
  place record is the form of D149's states. D152's hand-over record and checkpoints are lines of it. D153 prints
  from it and D154 reads it backwards. None of the five keeps a fact outside it.
- **Versions.** A form's version (D151) is a field of every key (D150), so a release cannot serve an old result;
  the unit's hash and the forms' versions are in the run (D151), so two runs can be compared only where D153's
  pairing says what differed.
- **One count.** A figure acts at 20 fillings in D149, D153 and D138; D137 fixes a row at 25 results. The two
  numbers stand for one idea and the join should set one.
- **No summary by a model anywhere:** not as the record (D149), not as a session's hand-over (D152), not as a
  measurement (D153). Where the platform makes one (a compaction) the kit ends the session first.
- **Optional spending** of this part is one item: keeping a lane-5 session warm (D152). Everything else here is a
  program's work at no tokens.
- **What is not asked of him:** no parameter of this part is put to him; each has a formula or a measurement.

## What this part's stage takes and gives, and where work waits in it

It takes: from every part the facts its hand-back lists under L21; from P1 the cut, the template and the checks,
which are the description; from P2 the composed request and its levels; from P3 every look's outcome; from P4 the
ledger's events, the spool and the plan's readings. It gives: the ledger, the text store and the place record's
schema; the request key and, after any change, the set to do again; the released forms and the unit; for a session
its end line, its checkpoints and its successor's hand-over record; for every job the report in parts; for the
store the counts that settings are computed from; and the order of proof. Work does not wait in this stage: it is
programs. Three things can hold others up: the ledger's append, which every change of state passes (D146 sizes it);
the start of a successor session, which costs a start; and the report, which is printed at a generation's end and
not before.

## The stage's table of faults

| fault | detected where | contained by | masked or reported | counted |
|---|---|---|---|---|
| a crash between two writes | the next start, which reads first | text before line, line before event: at worst a text nothing names | masked | yes |
| an answer in the spool and not in the ledger | every start of the controller (D147) | taken in or refused by its tag | masked | yes |
| the reader drops part of an answer | the count per answer | the attempt is void | reported by exception | yes |
| two makers for one text, or a link that points forward | the ledger check at a generation's end | the lander's hold | reported | yes |
| a stored result served although its text changed | the hashes computed again; D131's test of versions | the answer is stale, never applied | masked | yes |
| a reused answer at fault | the whole check, D131's naming | a spare or a remake | reported | yes, against its key |
| a released form that fails on real places | the check of form, per form | failed attempts only | reported | yes |
| an order with no outcome | the waiting state's time limit (D147) | the place is fired again | masked | yes |
| a session at its end line, or a compaction about to start | the window's size at each request; the hook | the session is ended, a successor starts | reported | yes |
| a successor's copy differs from the last checkpoint | the cross-check | the lane stops | reported | yes |
| the kit's count and the plan's reading apart | every reading (D145) | the trim; the trip | reported by exception | yes |
| the parts of a gap do not add up | the conservation check | the report is marked incomplete | reported | yes |
| a guard gone dead | its leading counts | it counts as absent (D139) | reported by exception | yes |
| a setting changed for the worse | the paired report | the setting goes back | reported | yes |

## The weakest points of this part

1. Sufficiency by construction holds for requests. For a session in a lane it rests on checkpoints at place borders
   and a cross-check that nobody has tried; if most places lie in islands, the record is mostly hand-over records.
2. D150's cut-off needs the outward text to be a program's function of a place's text. Where a face is inferred
   through other files the summariser over-marks, which is safe, or is wrong, which is not; only the whole check
   then stands behind it.
3. The answer's syntax and the idea of one form a kind (D151) are this session's own, with no text on edit formats
   opened. The form check's failure share decides both.
4. D152's end line has one known term, the platform's window. The worth of a session against its fill is not
   known, and the derivation says the charge gives no reason to end one early on this plan's weights. The rule is
   then close to "run to the hard line, never compact", on the ground that a model's summary is a worse record than
   the ledger, which nobody has measured for a session.
5. D153's discipline needs many runs: at 120 jobs a side, or about 60 in pairs, for ten points, most of the
   design's parameters will stay at start values for a long time. The running model that is to size what formulas
   cannot is itself not built, and its inputs are not measured.
6. D154 reads his ruling as allowing the programs' own measurements during the build and one sitting on the
   platform's facts before the first job. If that sitting fails both forms of the worker, much was built for
   nothing; only the adapter bounds that loss.
7. About fifty places were opened, at five to sixty lines each. Nine blocks from partial accounts are used or
   weighed with a note. Of the other parts only the Choice and Refuted-if paragraphs and the hand-backs were read,
   so a clash between their mechanisms and these would not have been seen here.
8. One session of the same model as every session before it; nobody outside it has read this.
