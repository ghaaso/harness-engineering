# The kit, final design: the architecture for the implementer

10 December 2026. Written by the join of the final-design round from the decision record
`docs/program/hypotheses/KIT-FINAL-HYPOTHESIS-2026-12-10.md` (decisions D125 to D154). It argues nothing again: for
every rule the reasons, the alternatives, the sources and what would refute it are in the decision named.

**Standing. A design, a hypothesis. Nothing here is built, run or tested, and the owner has not passed it.** Every
size is a derivation or a start value. A value marked *start* stands until the measurement named beside it replaces
it; the numbers of measurements are those of the record's section 11.

**The kit in one paragraph.** Programs hold every fact, order and check. A model is called for three kinds of work
only: naming the places a request touches, writing what places must agree on, and writing or looking at one place.
Each call is one request with no tools on text a program prepared. What a model writes is a proposal that programs
check, put together and land; the person's files change once, at the end.

**Words.** *Place*: the smallest unit of text one writer changes. *Piece*: one place, or an *island* (places a
program cannot prove independent, written by one hand). *Template*: what several places must agree on, as keyed
*entries*. *Generation*: one closed version of the template on one base. *Wave*: the number of the pass of a place
inside a generation (a count, not a barrier). *Group*: the places that share one cached level of their own (the
record's "area"). *Level*: one cached stretch at the start of a request. *Tail*: a request's own text after the
levels. *Row*: the looks a place gets, in order. *Look*: one independent chance to reject an attempt. *Tag*: job,
generation, wave, place key, variant, try with its class, kind of start, attempt number. *Ledger*: the appended
record of every change of state. *Controller*: the deciding program. *Port*: the kit's code inside one host session
that sends requests. *Point of control*: the end of a wave or a border of a generation. *Counted*: resting on 20
cases.

**Three limits that no setting loosens** (D125): the person's files stay untouched until the whole check has passed
on exactly the result that is landed; the job's budget and the plan's lines; one writer per text.

---

## 1. Before any job: the unit, the map, the stores (D151, D138, D136)

- **Does.** Installs the kit as one plugin folder pinned by its content: the port, one hooks file for sessions in
  lanes, agent definitions for the lanes and for the worker's other branch, the controller and its programs, the
  released forms. State (run folders, the standing store) lives in the unit's data folder, never in the person's
  codebase or settings.
- **The map** (per codebase): nodes for files, symbols, tests, accumulating lists, keys of non-code files, outside
  libraries; edges marked proved or maybe (contains, calls, uses-type, reads or writes a field, instantiates,
  inherits, imports, registers-in, reads a key, test-reaches, changed-with). Over it a tree with added levels where
  a node has more than about eight children, and for every node a summary a program makes from the node alone: all
  children by name, and within a budget the items most used from outside. A summary never says "not here" of
  something that is there.
- **Rule.** Everything a program makes is prepared ahead for every node, in idle time; nothing a model reads is
  prepared in excess. The map is frozen inside a generation, updated at its end, and rebuilt from the code beside the
  whole check; a difference is counted and the rebuilt map taken.
- **The standing store** (per codebase, written by programs, exact keys): figures per kind of request, model and
  effort; counts of needs per kind of place, kind of item and distance; stored rules; faults per kind of place; the
  read table. A case moves a figure by one over its count, after 20 cases by a twentieth; an entry weighs as the
  share of its cases whose code still exists.
- **Released forms**: per kind of request the tail's fixed text, the answer's syntax, its parser, its output cap;
  per kind of place its row. A form is released when it has passed a standing set of small jobs; a run uses released
  forms only; a form's version is in every key.
- **Parameters.** The summary's budget and the tree's shape (measurement 11); the fault per increment of the map's
  updater (28).

## 2. A job arrives: preconditions, proofs, the lane (D148, D132, D125)

- **Takes.** The person's words; the codebase at one base version; settings given before the job (the quality
  target as an allowed share of faulty jobs, lower lines on the meter, what to do when a job does not fit).
- **Before the first request** a program checks: the platform's version against the floors, the port loaded, the
  models allowed, the plan readable, a copy makeable, the base recorded and its whole check passing. Then it plants
  one fault for every guard of the three limits and requires the refusal: a landing with no pass entry, an order
  with no ledger line, a reading above the line fed to the trip, a change with a proof's tag offered to the lander,
  and where a lane will run a write outside its copy. A guard that does not refuse stops the job.
- **The lane**, computed by a program, never by a model's turn: (1) *one request* when the request's names resolve
  to code that fits one request; its answer may be "this is larger" with a start set; (2) *one hand* for an island:
  one request where its text fits, else one session; (3) *a pattern*: one transformation at many sites is written
  once by the head and applied by a program, and only the sites it does not fit become places; (4) *a searching
  session* when naming returns nothing or two samples disagree; it returns a start set; (5) *a session with the
  person* for work no check can judge; (6) *leaving the width* after three generations or when more than a third of
  the places raised held needs: one island session, given a hand-over record.
- **Law.** The width is the shorter way when the places number more than (1 + depth) + (2 + depth) times the fixed
  part of a request's time over the time to write one place: 5 places when the two are equal and the depth is one.
- **Parameters.** The size that fits one request; the two times (36); per kind of job the width at which a measured
  curve stops falling (58).

## 3. Locating (D127)

- **Does.** Finds the places the job touches. Two kinds of answer are never mixed: *may-affect* (a program's
  superset by reachability; it can prove "not affected" only) feeds reach and the test of independence;
  *likely-changes* (a model's naming, history, a recorded run) only adds candidates.
- **The start set**: model requests in stages on program-made text of falling size: the tree of names; then, one
  request per file or area at once, its skeleton; the answer is rows of symbol, touched, kind of change, why, what
  else. Joined with the places a test run executed with the named behaviour and not without it, and with loose
  co-change rules of the repository's history (*start*: support 1, confidence 0.1).
- **The candidate set** is a program's, made after the template (part 4) by a rule table from the kind of each
  entry: a body edit, no users unless its contract changes; a face, its callers and overriders; a shape, the users of
  the field, constructors, sub- and super-classes; a deletion, all users. Where a build exists the template is
  applied as stubs and the failing sites are certain places. A candidate is fired in the width as a place of kind
  adapt; "no change needed" is a legal answer.
- **A missed place gets in by four doors**: a worker's need; the guard at acceptance; a failed check, mapped to the
  producer of the face as well as the site; the strict co-change rule at the hand-back.
- **Size.** A false candidate costs 12 to 22 % of a written place; with S the share of fired candidates that change,
  they add (1/S - 1) times that. Candidates are sorted certain, proved-edge, maybe-edge; the last is optional.
- **Counted per job:** the start, candidate, actual, discovered and false-positive sets.
- **Parameters.** S and the sets on past changes (10); the share of maybe edges (8); the naming model (*start*: the
  middle model, low effort).

## 4. The head writes the template (D129, D140)

- **Does.** One request on the strongest model (by levels above one request's reach) writes what more than one
  place must agree on, from the request, the start set with kinds, the skeletons of those places and their users,
  and the base's conventions.
- **An entry** has a kind (face, shape, name, list, convention, order), a key that does not move with the text,
  its content (for a face: the new signature as a stub the build accepts, a contract line, old and new name, a
  forwarding form where the language has one; about 0.13 K tokens), the places it bears on, the entries it leans
  on, and a state (open, contested, final).
- **Checked by programs before any worker starts:** every name resolves or is reserved once; the entries' graph
  has no ring; applied as stubs the template builds; every written location has one owner. A failing template goes
  back to the head.
- **The neighbour's side of a read, by its last writer:** nobody in this job writes it: the base text; another
  place changes its face: the entry; another place rewrites a body this place must read: an order (the reader starts
  after acceptance) or, if each needs the other, one island.
- **Reductions.** An accumulating list (imports, a registry, routes) is declared reduced: each place returns its own
  entries, a program combines them after acceptance, no place reads the combined list meanwhile.
- **Forwarding.** A spanning rename in a language with aliases: the alias by a program, the users in any order, the
  removal by a program before the whole check.
- **The check made from the request** (where the count of part 9 asks for cover of the reading kind and the request
  names a behaviour a test can run): one request of its own, beside the first wave, given the person's words and the
  template's faces; kept only if it fails on the base; never in any writer's view.
- **Size.** 10 entries are 1.3 K to 2 K, 100 entries 13 K to 20 K; the writing lies in the serial share.

## 5. The cut (D128)

- **Does.** A program makes places and pieces. A *location* is the body of a symbol, its face, the shape of a type
  field by field, one entry of an accumulating list, a key of a non-code file, or a name that does not exist yet. A
  place is one unit of own text of one kind (body, face, shape, new, delete, entry, conf, test, adapt, text), never
  cut inside a body. Its write set is its own text; its read set is its reach on the map.
- **The test.** Two places are independent if and only if neither writes what the other reads or writes. The
  program answers "independent (proved)" or "may depend" by a ladder, cheapest first (no file or symbol in common;
  no path on the map; the same over matched calls where built), never wrong towards "independent".
- **Removal before grouping.** A dependence on an accumulating list becomes a reduction; on a new name, a reserved
  private name; a read of a face another place changes, a read of the entry; a spanning rename, a forwarding form.
- **Pieces** are the connected components of what remains. Several places are an island unless every edge among
  them is a one-way order the head declares; a ring is always an island. A plan in which a location has two writers
  is refused.
- **Gives.** The graph of pieces with its greatest width and depth, computed and reported before the run.
- **Law.** A job whose largest island holds a share h of the writing is at most 1/h times faster than one line.
- **Parameters.** The largest own text of a place (*start* 8 K tokens); the share of pairs proved (7); the largest
  island (10).

## 6. The plan of the job (D137, D139, D135, D145, D144)

Computed by programs after the cut, before the width.
- **The floors** for this job: the distinct text once, plus the edits and the looks; per model the text it reads
  written once plus the answers at the least thinking; the depth times one request plus the warm steps and one whole
  check. Reported beside what was spent.
- **The table of model and effort by kind of request**: whichever has the least expected charge per landed place,
  its looks included. The weaker model first only where a program's check or a test reaches the place and its pass
  share there is above the ratio of the two charges; a failed place is raised one model, once. *Start*: the lowest
  effort for places a template entry fixes, the middle for other writing, high for the head, low for naming and
  looks; the head and an island's session on the strongest model. Fixed inside a generation.
- **The row per kind of place**, by the count of part 9, and the report of any kind of cause no claimable look
  covers.
- **The groups and levels** (part 7).
- **The budget**: twice the planned needed spending (*start*; later the ratio nineteen of twenty jobs stayed under)
  plus the planned optional spending, reserved against the free room of the five-hour window, the weekly window and
  each model family. The plan counts candidates, tries, looks with their proofs, the head and naming. A job whose
  needed part does not fit is not started wide.
- **The order of giving up**: every optional spending has a price in tokens, a price in slot-seconds and a gain in
  seconds; they are sorted by gain per unit of each resource, and the lists stand for a generation.

## 7. What a request holds (D133, D134, D135, D136)

- **Form.** One bare completion sent by the port: a model and effort, the text as blocks with up to four cache
  breakpoints, an output cap per kind that covers thinking and answer, a time limit. No system text. No tools.
- **Levels, most shared first.** The base's level (the answer's form and rules, the codebase's conventions, the
  coarse page of the map): the same for every job on this base and model. The job's level (the request, entries that
  are final or bear on every place under it, signatures changed since the coarse page). The group's level (the union
  of the group's read sets, summaries of what is far for the group, its final entries). The fourth breakpoint serves
  one of: a sub-group, an island's shared text, the earlier text of a chained place, a second view. Then the tail:
  the role, the place's open entries each with the change it follows as before and after, its own opened items, and
  the place's own text last, inside a sketch of what encloses it.
- **The view.** Every item of the read set as its signature; a body only by the price rule: an item is given
  beforehand when its chance of being needed times the charge of a second request exceeds what giving it costs.
  *Start*: bodies of direct neighbours up to 400 tokens; signatures to distance 2, bodies to distance 1; a far node
  as its summary. Once the store holds 20 cases the chance is read from its counts. Guards before sending: the
  place's own text whole; its node and every direct neighbour open at least as signatures; each level byte-equal to
  its registered text.
- **A level is made only where it pays.** With x the extra length of the shared text over what one place needs, a
  level pays for more than w (1 + x)/(1 - r (1 + x)) places: 2 at x = 0.2, 4 at x = 1, 9 at x = 3. Groups are
  computed per job, twice, by nearness and by kind, and each place takes the chain that charges less. A group under
  the count goes to tails. *Start*: caps of 8 K for the base's level and 24 K for a group's.
- **Charge of a request**, in fresh-input tokens of its model: the cached-read weight times its levels, plus the
  tail, plus the output weight times thinking and answer. Each level is charged the write weight times its length
  once per model and per unbroken stretch of use.
- **Written just in time.** A warm request (output cut at a few tokens) writes the base's and job's levels, then the
  groups' levels at once, one step before the group's first place; a level whose cache counts are both zero was not
  cached and is merged into the next, before any place of the group is sent. If a capped request does not write the
  cache, the first place of each level goes alone.
- **Kept warm.** A level under which a place is queued or awaited is read every 4 minutes 45 seconds; one with
  nothing queued is dropped, or kept on a chance no longer than the cache's life times the write weight over the
  read weight (about an hour at 12.5). Groups in work at once: at most the requests in flight times the cache's life
  over one request's time (13 at four in flight and 90 s).
- **A second draw of a view** (for a look or a variant): the place's chain under the other organiser, one step
  wider, with its own id.
- **Parameters.** The two weights (31); sharing between bare completions, the lapse, a capped request's write (32);
  the least cacheable length (2); needs and failures against the width of the view (46).
- **The other branch.** If bare completions are refused or too slow (33): a workflow agent of one lean definition,
  one turn, no tools, behind the same adapter; each place then reads its group's text fresh.

## 8. Admission, sending, the meter, the reserve (D144, D145, D146, D147)

- **Two programs.** The *controller*, one process per job, holds the map, the cut, the copies, the check slots, the
  selector and the ledger; everything it knows is rebuilt by reading the ledger, and one claim keeps a second
  controller out (the holder writes a line each minute). The *port* inside one host session that takes no turns:
  it sends the orders, writes each answer whole with its usage into a spool before telling the controller, reads the
  plan on a timer, carries the gates. Between them local files, an event, and a poll of 60 s behind the event.
- **Admission.** One rule per limit, each answering "how many more starts": the budget; the three lines of the
  plan; the platform's count; the look rule (answers waiting for a check slot under twice the slots, 8 at four); one
  writer per text; what is ready. The starts allowed are the least of these; the rule that gives the least is the
  *active limit*, and its name is kept at every change.
- **Order inside the allowed total.** Keep-alive reads that are due; remakes and widenings; looks by a model;
  fresh places (islands first, then the longest first by a count from the map, *start*: the place's own text);
  second starts; early starts. Fresh starts may fall to nothing; if they stand at nothing for a whole wave while
  tries remain, one alarm is raised and no new group is opened.
- **Groups are the valve.** Opened in order (groups that hold an island first, then by their longest place); none is
  opened that the allowed total cannot feed once per cache life, and none while a token rule is the active limit.
- **Giving up**, when a token rule is active: optional spendings are switched off from the bottom of the token
  list, one per point of control, in groups not yet opened first; after the last, the width falls with the rule
  itself. Variants and places per request change by one step; the table of models changes only at a generation's
  border; the tries of a kind are never the controller's to change.
- **The meter.** Tokens are counted at every answer (four kinds and the model) and reserved at the start (input as
  built, output at its cap). Under every line three levels: shedding when the forecast passes the set point; the set
  point, the line less the bias of the weights less the outside draw times the reading's age plus the longest
  request's time limit; the trip, on the plan's own reading. Each fresh reading trims the weights. At a line the job
  waits with its state in the ledger, the person is told once with the reset time and what the wait costs, and it
  goes on at the reset.
- **The reserve.** Every unit that is one request has a second start prepared. It fires when 0.9 of its kind in the
  wave has answered, its time has passed 3 times the median of those answers, and a slot is free behind remakes and
  fresh places; the first to pass is kept and the other is a spare. Per kind it is sized from the measured spread of
  times and switched off where it does not pay (it pays at a spread of about one, not at a half). A request silent
  for 10 medians is closed as lost and fired again; a passing failure of the platform is retried on its own counter
  with doubling waits (20 s first, five attempts).
- **The ledger's speed**: six times the changes of state a second (measurement 17).
- **Parameters.** The count of single requests at once and a minute (33); the reading's age (35); the weights (31);
  the times (36); the spread of times (39); the pass share against the number in flight (44).

## 9. The answer, the row of looks, failure, variants (D151, D139, D140, D141, D142, D143)

- **The answer** is plain text in marked blocks of one kind: change blocks (the key of a location and its new text,
  or an old stretch and its replacement); need-for-text items; a need for the template; "no change needed" from a
  candidate; "this is larger" in lane 1. The parser counts blocks in against records out; what does not parse fails
  the check of form.
- **One place a request.** Packing several places is for tiny places only, when the meter is the active limit.
- **The row, by position.** The request is tested before sending. At the answer, checks of form (it parses; every
  name is in the map, the given text or the edit; nothing outside its own text; the template kept): no slot. In a
  slot: the build or type check, then the tests that reach the place. Then, where the count asks, a look by a
  model. At the generation's end the whole check; for the job one look at the assembled change against the person's
  words. Every look only rejects; outcomes are pass, fail and void, and a void is never a pass. A place carries a
  hold from the moment the cut makes it, lifted only by a pass from every look of its row.
- **The count.** Kinds of cause: form, name, template, slip, reading, border, view. A cover table holds for every
  look and kind the share of faults it misses (known by construction, measured by planted faults, or 1) and the share
  of sound work it refuses. A cell is struck out where the look stands on that kind's cause. The fault share that
  lands, summed over the kinds, has to be at most the allowed share of faulty jobs over the number of places; looks
  are added to the largest term first, and a row that cannot meet the target is reported before the width.
- **A look by a model**: one request, no tools, another model than the writer's where independence is needed; given
  the person's words or the entries, the place before and after, and a view by another draw; never the writer's
  reasoning. One question: name a requirement this change does not meet, with the sentence and the lines, or answer
  none. A verdict that cites what is not in its text is void. It counts for nothing before its proofs, never for
  better than one miss in ten, and it cannot fail a place alone.
- **Proofs.** Planted faults, made by a program from accepted changes, at two to five times the rate of the look's
  rarest claimed kind; each carries a tag that the landing refuses. A look with no proof inside its interval counts
  as absent.
- **A place that fails**, by class, told by a program: a carrier's failure is no try; a failure of resource: cut
  finer, once; a fault of form: one more request told exactly what was found; a failure of rightness: thrown away
  whole and made again by a fresh request told the verdict and nothing of the thrown attempt (*start*: two tries).
  Out of tries: worker-side places go to the stronger model or to unlike variants; request-side places (failing
  alike, by a hash of the check's name and message) are not tried again and go back to the head, to locating or to
  the person.
- **Needs.** A need for text is answered once by a program (the named items appended to the tail, one more wave); a
  second sends the place to lane 2. A need for the template is held to the close.
- **Variants** (optional): one attempt where first attempts mostly pass; two where the pass share is low and the
  budget slack, the second on another model and another draw of the view. All pass the programs; the kept one is
  chosen by grade, then by agreement, then by the smaller change; the others are spares.
- **The first results.** The first starts hold one place of every entry and kind, and their rows get the slots
  first; when two of the first three answers on an entry fail alike, its other places are held and the entry goes to
  the head. Only when the meter binds are the other places of an entry (or of a kind a stored rule could serve) held
  for the first.
- **Law.** With four slots, the slots set the pace when places times variants times a row's slot time over four
  exceeds one request's time. When slots are full, raise the pass share before the width.
- **Parameters.** Pass and fault shares by kind, model and try (40); how alike attempts fail (41); what each look
  misses and refuses (42); places per request (43); a remake shown the failed attempt against one shown nothing (47).

## 10. Acceptance, and work found while working (D131, D130)

- **Four tests at acceptance**, by a program, the first failure deciding: the tag (current generation, attempt
  open); the versions (every text given still has the version given, else stale); own text (what lies outside the
  write set is cut off and becomes a need); the face (the place's outward summary equals the base's as amended by
  its entries, else a need for the template).
- **Inside a generation there is no barrier.** A place is released when its entries are closed and every place it
  is ordered after is accepted.
- **Declared points.** A need for text: answered inside the generation. A found place that asks no shared
  decision: admitted at once if its write set meets no read or write set of a place fired or accepted and it needs
  no new entry; else held. A need for the template: held; the entry is contested, places that bear on it are not
  fired, answers in flight on it are neither applied nor thrown away.
- **An entry is final** once every place it bears on has answered with no need against it and every entry it leans
  on is final.
- **A stale answer is never merged or mended**: it is discarded and made again from the present texts.

## 11. The close, the whole check, the landing (D130, D150, D131, D148)

- **A generation ends** when every place is accepted, finally refused or held. Then the reductions, the forwarding
  removals, and the whole check once, on one copy to which a program applied the accepted edits in any order. It
  reports test by test.
- **A failed whole check.** Tests that failed on the base are set aside. The suspects of a failing test are the
  changed places it reaches. One suspect: a spare goes in, or the place is made again with the failure shown.
  Several: the test is rerun with half the suspects put back to their base text (about log2 of the suspects in
  runs). No single place explains it: the set becomes one island in the next generation. Too many failing tests:
  the template is the suspect. After any repair the whole check runs again.
- **Held needs go to the head together.** The head amends entries or lets them stand; a program lists what runs
  again by a walk: every place whose request was given a text that changed, cut where a remade place's outward text
  is unchanged. Every other accepted answer stands. Three generations at most.
- **The landing.** The lander writes the person's files only if the ledger holds "the whole check passed" for the
  hash of the result in hand and the person's tree still has the base's hash. If the base moved, the places given
  the changed file are stale and the whole check runs again first.
- **The hand-back and the report** are printed from the ledger by a program (part 14).

## 12. Sessions: the lanes' holders (D152, D148)

- A session is used only for an island too large for one request, a search with no clue, work with the person, and
  a job that left the width. It is a subagent started through the platform's fan-out or a run the controller starts
  (not known which serves unattended); never the host.
- It works in a copy the kit made, with deny rules outside the copy, and a program scans the person's tree against
  the base's hash before anything of the lane is taken. Its result returns as proposals that pass the same tests.
- **Checkpoints by a program**: when the session says a place is done, the program takes that place's change from
  the copy, runs the checks, writes the place's line and tells the session the verdict only.
- **The end line**, set before the start: the platform's auto-compact window less two of the session's largest
  steps. A session is ended, never compacted, at its end line, when idle past the cache's life, or when its process
  is lost. The controller starts the successor with a hand-over record a program makes from the ledger and the copy
  (the job's words, the island's entries, every place with its state, the copy set back to its last checkpoint, the
  verdicts so far, the needs, the guards in force); a program cross-checks the copy, the base and the tests first.
- **Parameters.** Faults per place against the fill of the window, and a successor against a compaction (45).

## 13. Under every part: the record, reuse, enforcement (D149, D150, D148)

- **Written first.** For every request the controller first appends the attempt line (the tag, the kind of request,
  the content key of every level and every part of the tail, model, effort, cap, time limit, the versions of the
  form and the row); the request is composed from that line by one function. Texts never change and are stored once
  under the hash of their content; the order of every write is text, line, event.
- **One maker** for every text: a request's answer or a named step of a program. No line is a model's statement
  about several workers' outputs.
- **A place's states**: cut, ready, sent, answered, form passed, row passed, accepted, assembled, landed; side
  states: held as a need, stale, lost, refused, request-side, spare. Every stage begins by reading the stored state.
- **Reuse.** What a program made is reused whenever its inputs' keys are equal. What a request made is reused only
  under an equal request key (kind, form version, level and tail keys, model, effort, cap, variant) and only if it
  was answered and passed every look of the row now in force. A controller started again sends nothing for a place
  already accepted.
- **Where a rule is held**, strongest carrier first: by construction (the action does not exist: a worker has no
  tools); a program's check on the proposal before any model looks; a hold lifted only by a line of the ledger; for
  a session, the copy, the rules and the scan. The record's section 7.6 gives the carrier of each of the 33 rules.
- **Raised to the person**, by a status file and nothing else: the budget cannot cover the needed part; the job
  waits at a line until a stated time; a precondition is missing; the job has left the width.

## 14. Measuring, and how settings change (D153)

- **The instrument is the sender**: the four counts and the model of every request, written by the port before
  anything judges the answer. Failed tries, proofs, warm and keep-alive requests stay in the job's count.
- **The report of a job**: each measure against the job's floor, and the gap cut into parts that add up. Tokens and
  charge: copies; rework; looks and proofs; locating; the template beyond its first writing; control. Time: waiting
  for a check slot; the slowest of a wave; the serial steps; waves beyond the first; waits at a line. Quality per
  kind of place: wrong places landed over places landed. Hallucinations: names refused at the check of form per
  landed place; statements of the hand-back with no line behind them.
- **Guards are watched by exception**: whether each ran on every place it was dealt, its voids, its proofs, its
  refusals.
- **A gain is judged** on one description run two ways, on held-out jobs, after the spread of one setting has been
  written down; a difference under twice the standard error is "not told apart".
- **Settings.** Every parameter has a start value, a formula, the counts it reads, and the count (20) at which the
  computed value replaces the start value. Between jobs one setting a kind changes at a time. Never changed this
  way: the three limits, the looks a count requires, the forms.
- **A stored rule** acts in place of a request when the template entry's key equals the one it was made under, its
  pattern matches exactly and a loud look reaches the place; its output is a proposal (*start*: tried after three
  landed places of a kind).

---

## 15. The order of building, with what is measured first (D154)

Everything from step 3 on is an experiment that needs the owner's word, named with source and size.

1. **Read before building** (no run): whether a sent request can be stopped (1); the reference page for mods and
   the API's pages: output cap, a hook's time limit, the least cacheable length, the write rates (2); the running
   version against the floors (4). These fix constants of the forms.
2. **Build**, each part tested alone against the place record's schema: (a) the ledger, the text store, the place
   record and the forms, with the instrument in the sender; (b) the programs that need no model: the map, reach,
   the cut, the template's checks, the tests at acceptance, assembly, the lander, the copies, the check slots;
   (c) the port and the request forms, both branches of the worker behind one adapter; (d) the controller, the
   selector, the meter; (e) the rows of looks and the proofs; (f) the lanes and the holders; (g) the report and the
   standing store.
3. **While (b) is built, on copies of real repositories, no model:** first the pairs of places a program proves
   independent (7) and the sets and pieces of past changes with the largest island (10); then 6, 8, 9, 11, 12, 13,
   17, 27, 28, 30. If most jobs are one island, the design is its lanes.
4. **The first sitting with a model** (tens of requests): the planted faults of part 2; a level shared between bare
   completions, its lapse, a capped request's write (32); how many at once (33); the weights (31); the reading's age
   (35); times (36); answers that pass the check of form (37). If 32 or 33 fails, switch the adapter and sit again.
5. **The first job**, one real job on a copy of a held-out repository: read the report after the first wave, run to
   the hand-back, then read backwards from the hand-back to locating, stopping at the stage whose inputs were right
   and whose outputs were not. It is not a comparison.
6. **On real places**, in the order the first job's gaps give: else 40 with 42, 41, 46, 45, 43, 44, 39, 47 to 54,
   and 57 before any two settings are compared.
7. **Whole jobs**: one description at widths 1, 2, 4 and 8, each repeated (58); a binding window (59); the paired
   comparison with the vendor's session on held-out jobs, each at least twice; then 60.

**What ends the design:** most jobs one island; single requests accepted below what four sessions spend, in both
forms; most places still needing text after one widening; the template not settling in three generations; the charge
per landed place not below a session's; the serial share above a half; more faults after the hand-back than the
vendor's session leaves. **What ends one decision** is its own "Refuted if" in the record.
