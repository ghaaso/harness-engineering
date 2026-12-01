# Harness kit v2: the architecture

Compiled 2 December 2026 for the person who implements and tests it. It is one architecture. It was reached in two
design rounds whose decision records stay as they are; this document puts them together and adds nothing of its own
except where a line says "compiler's note".

**Standing. Nothing here is built. Nothing was run, simulated or tested.** It is a design with its reasons: a
hypothesis. Every part taken from another field is new in this setting and its standing is "worth testing". Section
11 says what would prove it wrong, and section 10 what to measure first.

Contents: 1 what it is · 2 words used · 3 the pipeline in one page · 4 the eleven parts · 5 the three lanes ·
6 the record of the work · 7 the rules · 8 where risk is taken and what keeps the user's code safe · 9 a worker that
stops · 10 expectations and how it is to be tested · 11 what would prove it wrong · 12 what the platform must provide ·
13 failure modes · 14 the decisions · 15 not in v2 · 16 kit v1 · 17 where the records are

---

## 1. What it is

**The goal.** Claude Code finishes a job sooner with the kit than stock Claude Code as shipped does, on any person's
codebase, with the result at least as good at the hand-back. Speed comes first; tokens are reported, not judged, until
speed is shown. The vendor's fast output mode is out of every comparison.

**The kit is the decision layer.** Claude Code gives the parts (sessions, helpers, copies of the code, background
commands, a cache). It leaves every decision about how a job is run to the model's turn. The kit makes those decisions
by programs and by a fixed arrangement of short model sessions.

**The idea, in seven sentences.**
1. The state of the work is kept with the work, by programs. A worker is a short session that takes one place, proposes
   its change, answers its check and ends. It holds nothing afterwards.
2. Starting a worker is paid for ahead of need and in excess: every area of the code that may be needed is read once
   while the plan is being made, so that a start is a switch and not a search.
3. Planning is divided by levels: one planner fixes the areas and what crosses their borders; a large area gets a
   planner of its own; a program lists the places wherever a rule can list them.
4. A program outside the sessions decides what starts next and uses every free slot: ready work first, then a second
   attempt, an early start, loading ahead, a fresh review.
5. Strictness sits at three gates only: the shared decisions, the kit's own line of landed work, and the hand-back.
   Before a gate, work may be started in excess, raced, wasted or thrown away.
6. No worker can write to the user's files. The user's code changes once, in one step, after the whole check has
   passed on exactly that result, and the earlier state is kept.
7. Where this does not fit (a chain of steps that depend on each other, a small job, a job whose worth is judgment),
   one long-lived session does the work, and the gate chooses that per job.

The picture: `diagram/harness-kit-v2.png` (editable: `diagram/harness-kit-v2.drawio`).

---

## 2. Words used

| word | meaning |
|---|---|
| job | one request from the person, from the request to the hand-back |
| place | the unit of writing: one location in the code that one worker can write in one straightforward go |
| join | a decision that more than one place shares, written exactly: a signature, a schema, a name, a test, and the check each place must pass. Also called a seam or a shared decision |
| box | a part of the job with a border. Everything that crosses the border is a join |
| rule | where the places of a join are a set a program can list (every user of a name), the planner writes the rule and a program lists the places |
| area, site | a part of the code the map names as belonging together. A site is an area prepared for work |
| site record | what programs keep per area: the joins that bear on it, the exact text of its places, the signatures of what those places use (cut out by a program), its conventions, its checks, and the running account of what was changed and decided there |
| loaded prefix | the window of a short session that has read a site record once. A worker is a copy of it with its place appended |
| worker | a short session started from a loaded prefix for one place |
| chain | steps of which each needs the body of the one before, not only a summary. A chain stays with one worker |
| planner, loader, lens, specialist, merger | sessions with one job each: write joins and rules; read a site record once; read landed work from one angle with a clean window; repair a place that left the retry loop; merge a true conflict that is too large to make again |
| proposal | what a worker returns: a change to apply, never a write of its own |
| ledger | the record of the work, kept by a program outside the sessions (section 6) |
| dispatcher | the program that reads the ledger and starts, stops and moves work |
| claim, lease, generation | who owns a place now; until when; and a number that goes up at every change of owner |
| slot | room for one session, or for one heavy command of a kind |
| the kit's line | the kit's own copy of the code where passed places are joined. Never the user's files |
| snapshot | an unchanging copy of the state that a worker or a check reads |
| gate | one of three places where work is held until a check passes (section 8) |
| escaping change | a landed change whose effect reaches outside its own body (a signature, a shared name), as the map classifies it |
| entry, account | the short fixed-form note a worker adds per place; all entries and facts of a place together |
| stock | Claude Code as shipped, without the kit |

---

## 3. The pipeline in one page

One job in the main lane, from left to right in the picture.

1. **Before the job** a program has a map of the code and what earlier jobs here left behind.
2. **The gate** looks at size and kind and picks a lane (section 5). The rest of this page is lane 2.
3. **While the plan is made**, loaders read every area that may be needed, more than will be used.
4. **The top planner** names all boxes and what crosses their borders, marks doubtful joins, and writes rules. A box
   too large for one write gets its own planner at the same time as the other boxes.
5. **Gate 1** checks the shared decisions before work spreads on them: a program builds the seams against their
   users and runs the existing tests; doubtful joins are tried small, first; acceptance checks are written from the
   request by a session that writes nothing else.
6. **The dispatcher** gives each ready place to the loaded site where it will finish soonest. A worker is switched
   on there, proposes its change and ends.
7. **The sorter** applies the proposal in the site's copy, runs the cheap checks in order, keeps the first attempt
   that passes and sends a failure back in a few lines.
8. **The landing line** joins passed places into the kit's line in batches, on checks sized to what each change can
   reach (**gate 2**), classifies each landed change, and tells or stops whoever read something that changed.
9. **Beside the work**, the whole check runs on snapshots of the line in as many slots as the machine carries, and
   lenses read landed work. A fault found there re-opens its place.
10. **The hand-back (gate 3)**: the whole check on exactly the result; facts only; the user's code changed in one
    step with the earlier state kept.

Loops, nested by speed: propose, check, fix inside one place (seconds); land, classify, tell readers (seconds to
minutes); the whole check finds a fault and its place is re-opened (minutes); a border changes and its box is
re-opened (the dear one). Each outer loop sees what the inner ones cannot.

Work waits in two places by design: ready places in front of free slots, and landed work in front of the whole-check
runners. Loaded sites are a stock held ahead on purpose.

---

## 4. The eleven parts

"Program" means no model in it. Seven of the eleven are programs.

| # | part | kind | does | must know, and when | weak at | covered by | without it |
|---|---|---|---|---|---|---|---|
| 1 | Map and memory | program, before the job, kept per codebase | what is defined where, who uses it, which tests touch it, what changed together in the repository's history; what earlier jobs here left (joins that held, checks tied to places, figures per kind of place) | the repository only | links made at run time; new code has no history | it over-reports to programs; the checks catch a miss | structure is found by model turns; nothing can be loaded ahead |
| 2 | Gate | program and the first turn; looked at again per planning level | sends the job to one of three lanes by size and kind | places and groups from the map; whether a check runs; whether the target is known | a first reading can be wrong | the dispatcher widens or narrows later | small jobs and jobs of judgment are made slower |
| 3 | Loader | programs and short sessions, ahead of need | for every area the map names: builds the site record and reads it once so a loaded prefix stands ready; keeps it alive or lets it lapse; loads again after landings | the map's areas; later the joins | a prefix lapses and goes stale; an area nobody named | the clock; re-loading at the new end of the work; a cold start still works | every start pays its reading on the path |
| 4 | Planners by levels | sessions, strongest model | the top one fixes boxes, what crosses their borders, the rules that make places, which joins are doubtful and the second route; a box too large for one write gets its own planner | the request; a ranked part of the map | a wrong join is inherited; boxes leak | gate 1; probes; registered reads | writers decide shared things two ways; one planner on every job's path |
| 5 | Ledger and dispatcher | program outside the sessions | holds the state of the work; uses every free slot; moves ownership; watches for stalls | ready places, free slots, check results, the clock | cannot judge content | planners and lenses | a model's turn decides each start; state lives in windows |
| 6 | Workers | short sessions, a model chosen per part | one place, or one chain of dependent places: propose the change, answer the check, write the entry | the loaded prefix, the joins for the place, what changed since loading | silent small decisions; one model errs alike | the site's conventions and entries; lenses; one hand along a chain | long windows, starts on the path, nothing exchangeable |
| 7 | Sorter and selector | program, at each proposal, in the site's copy | applies the proposal, runs the cheap checks in measured order, keeps the first attempt that passes, sends a failure back in a few lines | the checks of the place and its seams | wrong work that passes weak checks | gate 2, the whole check, lenses | errors found late; no way to choose among attempts |
| 8 | Landing line | program; a merger session only on a true conflict | joins passed places into the kit's line in batches, on checks sized to what the change can reach; classifies each landed change; tells or stops readers of a change that escapes | which change belongs to which place; registered reads | a fault that belongs to two places | the whole check beside the work | one join at the end; stale work finished and redone |
| 9 | Whole-check runners | programs, as many slots as the machine carries | run the whole check on snapshots of the line beside the work; split a failure to its place; hold a baseline of what failed before the job | the line's snapshots | slow checks; flaky tests | exposure is bounded; flaky and earlier failures set aside | the whole check on the path of every landing, or faults found only at the end |
| 10 | Lenses | sessions with a clean window, beside the work | read landed work against the request and the conventions, each from one angle; findings go to the box's planner, which filters | the landed change, not the worker's history | an opinion, not a proof | never a gate; programs gate | decisions that are not seams are seen only at the end |
| 11 | Hand-back gate | program | the whole check on exactly the result; a marker left behind fails it; states facts; changes the user's code in one step with the earlier state kept | the line; the baseline | no check exists on some codebases | says so; brings what checks it can | the user's code is exposed to unverified work |

Details an implementer needs, part by part.

**1. Map and memory.** Built from syntax alone, per file, with no build needed, kept between jobs and updated per
change. It is built to over-report: a structure estimate is safe when it over-reports and useless when it misses. A
full index that needs the build is a later layer where the build exists. The map has **two outlets**: programs get
the whole over-reporting set, with the repository's history of joint change as a second source; a model is shown a
ranked, bounded part with the rest on request. Memory is plain kept facts, not a trained part.

**3. Loader.** A start place is loaded, not listed. The joins are appended after the prefix, never put inside it, so
a join that changes cancels the places built on it and leaves the loaded sites as they are. Reads a program cannot
choose are made side by side in one turn of the loader. A clock keeps a prefix alive while its area is likely to be
used and lets it lapse otherwise. The workers of a site run from one fixed directory and reach code through
snapshots (section 12 says why). A lapsed or stale site is still a start in one request, dearer and slower.

**4. Planners.** All boxes and borders are named coarsely before any box is given away. A box goes early only where
its border is checked (its seams built as stubs against their users) and where registered reads would report a read
across it. A side as hard as the whole is cut again; where no good cut exists, a preparatory change that creates one
is planned first. Cutting stops where a piece exists already or is one straightforward write. A join that changes an
existing interface is staged: add the new, move the users, remove the old. Matters that touch every box are a last
level, in one hand. What stays in series is the coarse level, then one planner's step per level of depth.

**4a. Doubtful joins.** The planner marks each join as of a standard kind or doubtful (no precedent in this codebase;
an obstacle the map shows; a step applied to a large assembled change). Doubtful joins are tried first and small, in
scratch copies, before anything is built against them, and the second route is written down.

**6. Workers.** Size is set by dependence, never by nearness: independent places behind fixed joins get one worker
each; a chain stays with one worker in one window up to a computed length, and is then handed on with its account.
The strongest model plans, probes, repairs what left the loop and reads as a lens; a faster model writes places
whose decisions the joins have fixed; a place where the judgment is the deliverable stays with the strongest. A
worker is handed exact text made by programs (locations, signatures, the place's text), never a summary of code.
The same edit at many places is written once as an operation and applied by a program; each instance is given its
unique context, and an ambiguous or failing one goes to a worker and is reported, not applied.

**7. Sorter.** The check order from the first design is kept: syntax; format and automatic fixes; build or types of
the touched unit; the tests the map ties to the place; the seam's check from the joins. A failure goes back to its
worker with the failing place. After a number of passes computed from the measured pass share, the place leaves the
loop: to a specialist on the strongest model that starts from the failed attempts and the failing check, then to the
box's planner. A fault seen at several sites is told to all of them at once. Where a codebase has no tests the
sorter's checks are what the kit brings (syntax, build or types where the language has them, the seam checks written
with the joins), and the hand-back says so.

**8. Landing line.** A program flags a new name that is near a valid one. On a true conflict a small place is made again from the site; a large one goes to a neutral
merger session. A shared file is classed as a true dependence, a last-writer case, or a list that combines (entries
added to a shared list are combined). A failed batch is split to name the place at fault.

**9. Whole-check runners.** New starts are never held for the whole check. What is bounded is the number of landings
stacked on the last checked snapshot. A baseline run is started ahead, during planning, so that failures which
existed before the job and flaky tests are set aside. When the check is overloaded: more capacity at the check
first, then shedding, then stopping.

**10. Lenses.** A second look differs only when it shares no context with the writer. A lens is never a gate.

**11. Hand-back.** It states what is done and what is not, from the ledger's facts. A marker left in the code fails
it; a marker is cleared by the place's owner.

---

## 5. The three lanes

The gate asks about **size** and about **kind**: is there a check that tells right from wrong without judgment, or
can the kit bring one; can the shared decisions be written before the split; is the target known.

| lane | for | how it runs |
|---|---|---|
| 1. One session | a small job; a job whose worth is judgment | one long-lived session does the work. Long commands run in the background and the session goes on with the next ready work; a session blocked on an open question goes on past it with a marker. It gets a packet made by a program. Helpers only read, review and advise |
| 2. The site pipeline | a job whose shared decisions can be written first and whose places can be checked | sections 3 and 4 |
| 3. Search | a job whose target is found while working and that has a signal from the target itself, such as a failing case | variants are started from different areas; the signal selects; the winner is expanded and refined near itself; then the job re-enters at the gate with its target known |

Lanes 1 and 3 use the same parts; they add none. The gate is looked at again at each planning level, and the
dispatcher widens or narrows a job later by its own rule. A job in lane 3 with neither a failing case nor a check has
no selector and runs in lane 1.

Compiler's note: the records do not spell out the lane for a job on a codebase with no check where the kit can bring
none either. By the gate's first question, and because the records name such codebases as the long-lived worker's
strong case, it is lane 1, and the hand-back says that nothing checked the result.

---

## 6. The record of the work (the ledger)

Kept by the dispatcher's program, outside every session. A session's window is never the place where state lives.
The state is observed facts only (writes, check results, exits, free slots, the clock). An unknown stays unknown.

**Per site:** the site record (section 2); its loaded prefix, with when it was written and when it lapses; its copy
of the code.

**Per place:** its joins and their version; its claim, with a lease and a generation number; its registered reads,
at file grain (the site record's sources and whatever the worker asked for); its change so far; its check results;
its entry.

**The entry**, in a fixed form, written by the worker per place: what it decided that the joins do not say; what it
found about neighbouring places; what is half done. Checkable items only. An entry written by a model is its own
account and can mislead: anything in it that a program cannot check is treated as a hint.

**Per planner:** its product, kept current on the work: joins, rules, the reasons, the open findings.

**Ownership moves in one commit on the ledger.** The old worker is fenced first. A late result from an old generation
is refused. A check result goes to whoever owns the place now.

**Every commit to the kit's line passes four guards:** a currently valid lease; a uniquely named output; the current
version of the joins; the identity of the dispatcher. The lease and the generation here are the same ones as in the
hand-over. One mechanism, not two.

**Registration.** Each landed change is classified by the map as staying inside its body or escaping it. Work in
flight whose registered reads meet an escaping change is told, stopped or brought up to the landed state at once.
Work whose reads meet only changes that stay inside is released. The same classification decides who is told,
whether a found place touches a join, and what a check has to reach.

**Found work.** A place found while working that touches no join is added by the dispatcher (add; insert before my
dependants; cancel what follows). Only a finding that touches a join goes to that box's planner.

**Every size is computed from rates measured on the job, never set by hand:** attempts per place; passes before a
place leaves the loop; how many landings may stack on the last checked snapshot; the length of a chain before it is
handed on; how many sites are loaded; the clock; what counts as a long command; slots per kind of heavy command.
The first places of a job have no rates yet: they take the figures per kind that memory kept from earlier jobs.

---

## 7. The rules

The design's eighteen rules, in its own order.

1. Lane by size and kind, looked at per level.
2. Load every named area ahead; keep or let lapse by the clock; load again after landings.
3. Name all boxes and borders before any box is given away; give a box away when its border is checked.
4. A box too large for one write gets its own planner; cut the largest side again; stop at one straightforward
   write.
5. Planners write joins and rules; the program lists places; a found place that touches no join is added by the
   program.
6. Doubtful joins first, small, with a second route.
7. One worker per place; one worker along a dependent chain; a model per part.
8. Workers propose; programs apply, check in measured order and keep the first attempt that passes.
9. A failure goes back to its worker; after the computed passes to a specialist that starts from the failed work; a
   fault seen at several sites is told to all.
10. A ready place goes where it finishes soonest, counting what must still be read.
11. Idle slots go to second attempts on the longest chain, then early starts, then loading, then lenses.
12. Attempts in excess only with a selector that runs, and made different on purpose.
13. Every claim has a lease and a generation; ownership moves in one commit; late results are refused.
14. A stopped place returns to the ready set with its account.
15. Readers of an escaping change are told, stopped or brought up; others are released.
16. Land in batches on checks sized to reach; a true conflict is remade if small, merged if not; a failed batch is
    split.
17. The whole check runs beside the work in all check slots; unchecked landings are bounded; the pace is set where
    it binds.
18. The hand-back: the whole check on exactly the result, facts only, one step, the earlier state kept.

What three of them mean in full.

**Rule 11, idle slots.** Nothing in excess may take a slot that ready work could use. When ready places are fewer
than free slots, the free slots are spent in this order: a second attempt on a place of the longest remaining chain;
a dependent on its expected result; loading ahead; a lens. The width to aim for is the job's work over its longest
chain, from the places known. The pace is set at whichever stage binds in the job at hand, found from where work
piles up.

**Rule 12, attempts in excess.** Only when three things hold together: the step is inherited by others or lies on
the longest remaining chain; a check that runs is its selector, made before the attempts and from the target; slots
are idle. Attempts are made different on purpose (another model, another loaded context, another stated approach).
The first to pass is kept and the others are stopped. The selector's order: it must fit the shared seams; it must
harm nothing on the base, tested without the new work's own tests; it must pass a check written from the request by
a session that wrote no attempt. For a step whose failure would travel and that no check can sort, the excess is the
strongest model, not a second attempt. Never two writers on one text.

**Early starts.** A dependent of a pending step starts as soon as the join between them is fixed: that is no bet.
Before the join is confirmed a start is a bet, allowed only on a slot that would otherwise stand idle, thrown away
on a mismatch, and switched off by its own measured discard share.

---

## 8. Where risk is taken, and what keeps the user's code safe

The three gates are placed by who inherits the result.

| gate | guards | inherited by | what passes it |
|---|---|---|---|
| 1 | the shared decisions | every place | a program builds the seams against their users and runs the existing tests; doubtful joins are probed; acceptance checks are written from the request by a session that writes nothing else |
| 2 | the kit's own line | later work | checks sized to what the change can reach, results remembered, in batches; the four guards |
| 3 | the hand-back | the user | the whole check on exactly the result |

Between gates everything is disposable.

| may be started in excess, raced, wasted or thrown away | what must never happen | which part holds the line |
|---|---|---|
| loaded sites (most are never used); loaders | a worker writes to the user's files | workers have no write access there; they return proposals |
| attempts beside each other; the losers are stopped | an unchecked change reaches the user's code | gate 3: the whole check on exactly the result, then one step |
| work started on an expected result; probes of doubtful joins | a stale or orphaned worker overwrites good work | lease, generation, unique output name, joins version |
| a worker and its window, at any moment | the user's own uncommitted state is lost | it is saved before the one step; the earlier state is kept |
| a place's partial work, when a successor cannot build on it | a wrong shared decision spreads unseen | gate 1; probes; cancel at once on a changed join |
| landings between gate 2 and gate 3, up to the bound | work is built without limit on an unchecked line | the bound on unchecked landings |

Nothing in the left column is checked for its own sake. It is checked only when it is about to be inherited.

---

## 9. A worker that stops (the hand-over)

Every start in this design is a start from the work. So the recovery path is the ordinary path, used at every
place; a path that runs only in an emergency does not work in one.

| case | what happens | what the successor starts from |
|---|---|---|
| a worker finishes its place | the ordinary case: it ends | the next place is started from the site, by anyone |
| a worker stalls or loops in the middle of a place | a program sees it, fences it, ends it; the place returns to the ready set | the site's prefix, the partial change, the last check result, the entry so far |
| a chain worker's window reaches its length | at the next finished step it writes its entry and ends | the site, loaded again at the new end of the work, plus the account |
| a place leaves the retry loop | it goes to a specialist on the strongest model | the failed attempts and the failing check, not a blank start |
| a check result arrives after its worker has gone | the ledger routes it to whoever owns the place now, or re-opens the place | as the stalled case |
| a planner's window nears its line | at a level boundary a successor planner is started | the joins, rules, reasons and open findings kept current on the work |
| a spare is needed | none has to be made | every loaded site is one; unused areas stay loaded as backups |
| the planning outgrows one window | it does not sit in one window: levels, a planner per box, rules in place of lists, found places added by the program | each planner's own kept product |
| the dispatcher itself stops | it is a program with its state in the ledger | the ledger; sessions it started are fenced by generation |

The limit, said plainly: no field read gives a way to move understanding from one worker to another. The design
moves facts a program can record, has the reading already done in a second place, and keeps a chain in one hand.
That takes the cost of a change of worker off the path; it does not make it free.

---

## 10. Expectations, and how it is to be tested

**What is expected.** A change of kind, not a tuning: the limit on a job is no longer set by the design.
- For a job that is wide under this cut (many places behind few shared decisions), the limit becomes the platform's:
  how many sessions run at once.
- For a job that is one chain of dependent decisions, no arrangement helps, and the gain is what one session gains
  (smaller windows, reads side by side, a model per part, commands beside the work).
- Between the two the limit is the textbook bound. With p sessions and s the share of the job's work on its longest
  chain under this cut, the speed against one line of the same work lies between 1/(1/p + s) and the smaller of p
  and 1/s. **This is arithmetic of a bound, not a forecast.** Nobody has measured s for any real job, and p is the
  platform's. Two further factors multiply it and are not known either: how much faster one line runs under the kit,
  and how much work the kit adds (redo, a start per place).

**No gain figure is given, because none can be derived.** Every speed and ceiling figure of the earlier rounds is
withdrawn, the first design's own "3.6 to 4.8" among them: they were arithmetic in an earlier picture of a job, on
one person's past jobs. Do not bring them back, and do not rest a choice on counts of his past jobs.

**The seven measures** (how each is read in a test):
1. **Time taken.** Elapsed time from the request to a passing whole check, paired with stock on the same job.
2. **Throughput.** Per job it follows time. Across jobs it is bounded by the plan's token windows: more jobs a week
   come only if tokens per job fall.
3. **Efficiency.** Work kept over work paid: per job, the share of attempts, loaded sites and early starts that
   were used.
4. **Token count.** Not known which way the sum goes. It spends more on sites loaded and never used, second
   attempts, discarded early starts, lenses, probes. It may spend less on the re-reading of long windows, since
   workers have small windows and few turns and most of what they read is a cached prefix. Settled by: tokens per
   landed place, with fresh, cache-written and cache-read tokens counted apart, against the long-lived worker and
   stock on the same jobs.
5. **Token cost.** Reported in tokens and as a share of the plan's windows.
6. **Quality.** Expected not lower at the hand-back. Between gates it is lower by design. Read as faults found after
   the hand-back and faults per landed place before it.
7. **Hallucinations.** Statements or code that the codebase or a run does not support, counted at the gates and
   after the hand-back.

**The test steps, inner loops first.** Each step is judged before the next is paid for. This is also the order of
building: no outer part is built over an inner one that has not held.
1. **The switch, at one site.** On real places of a real codebase: time to a first correct write and to a passed
   place for (a) a worker copied from a loaded prefix, (b) a cold worker handed joins and locations, (c) a
   long-lived worker's next place. With the cache warm and lapsed. Several starts per arm.
2. **One site, many places.** Small workers against one worker along the same work: faults per place found by the
   checks and by a lens; tokens per landed place, by kind.
3. **Planning by levels on real jobs.** Borders changed after release; found places that touched a join; the share
   of the work on the longest chain of dependent decisions.
4. **Paired real runs.** Stock as shipped, the first design's long-lived worker, and the whole pipeline, on the same
   jobs in copies, each job at least twice per arm, on the owner's repositories and on at least three that are not
   his, one without tests and one in a dynamic language. Judged per kind and size of job, always against stock,
   never on a pooled figure alone.

Compiler's note, the parts each step needs: step 1 needs the site record, the loader and a worker started from a
copied prefix; step 2 adds the sorter, the ledger with claims, and a lens; step 3 adds planners, rules that list
places, and registration; step 4 adds the landing line, the whole-check runners, the hand-back gate, the full
dispatcher and the lanes.

**What would end it.** After step 1: no gain from the loaded prefix; then the short worker and the loading ahead
fall, and what is built is the first design's long-lived worker with the audits' findings. After step 2: coherence
faults that the lenses and checks do not catch. After step 3: borders that do not hold, or a chain share that stays
large on most jobs. After step 4: no faster than the first design on wide jobs, or more faults after the hand-back
than stock.

---

## 11. What would prove each decision wrong

| decision | proved wrong if |
|---|---|
| D92 the unit: state on the work, a worker holds nothing | a worker started from a loaded prefix needs clearly more time to a correct place than a long-lived worker needs for its next place in the same area, on the same places, several starts per arm |
| D93 a start paid ahead and in excess | a worker copied from a loaded prefix reaches its first correct write no sooner than a cold worker handed the same joins and locations; or loaded prefixes lapse or go stale before use so often that most starts re-read everything |
| D94 planning by levels and boxes | borders change after their boxes were given away so often that re-opened boxes cost more than dividing gained; or most found places touch a join, so everything queues at planners again |
| D95 the doubtful step first; early starts | joins marked standard fail as often as joins marked doubtful; or work started on an expected result is discarded so often that it gains nothing (that rule then switches itself off) |
| D96 several attempts and selection | attempts made different still fail on the same faults; or first attempts pass so often that second ones rarely change the outcome (the rule then switches itself off) |
| D97 three gates; the whole check beside the work | faults found by the whole check, per landed place, cost more to repair than the waiting they replaced; or the bound on unchecked landings is reached so often that it stops starts |
| D98 registered reads; the map's two outlets | notices of escaping changes stop most work in flight on real jobs; or the reads that matter are ones no program sees |
| D99 the hand-over as the ordinary case | successors given the account start no sooner and no more correctly than successors given only the site (a stopped place is then simply made again from the site) |
| D100 size by dependence; a model per part | places written by the faster model fail their checks so much more often that the extra passes take back the gain; or most real work turns out to be chains |
| D101 the dispatcher's rules | the platform cannot let an outside process start, copy and stop sessions at the rate this needs; or spending idle slots lengthens jobs, through the machine's load or the token windows |
| D102 the gate by size and kind | in real runs the share of jobs slower than stock is larger than the share by which two stock runs of the same job differ |
| D103 one pipeline with parts of both designs | in paired real runs the whole pipeline is no faster than the first design on wide jobs, or slower than it on chain jobs by more than two runs of one arm differ |

Assumptions the design names as not shown: most of a cold start is reading that can be done beforehand; attempts
made different on purpose fail differently often enough to matter; boxes of real code keep most decisions inside
their borders; a planner's own marking of a join as doubtful tells more than chance; "escapes its body or not" can be
told sharply on typed code and roughly on dynamic code; a successor handed the account builds on half-done work more
often than it has to redo it; faults that belong to two places are rare enough that finding them minutes later costs
less than holding every landing; the three questions of the gate can be answered well enough in the first turn.

---

## 12. What the platform must provide

Each line says how it is known. **None of the lines marked "not exercised" was tried by us. Try each before
building on it; test step 1 is the first place to do so.**

| the design needs | how it is known |
|---|---|
| What a session knows while it works is fixed by the text of its window: the whole window is re-sent with every request | read in the product's documentation; not exercised |
| A copy or fork of a session reads the cache its original wrote | read in the documentation; not exercised. The switch (D92, D93) hangs on it |
| The cache is by prefix. A cached prefix lapses after five minutes without a hit for helpers, forks and workflow agents, after an hour for a main conversation on a subscription; each hit resets the timer | read in the kept copy of the product's page on the cache; not exercised |
| The cache is scoped to one machine and one directory | read in the same page. Hence: the workers of a site run from one fixed directory and reach code through snapshots |
| An outside process can start, copy, stop and wake sessions at the rate the dispatcher needs | the pieces are in the documentation; none was exercised |
| Sessions at once: 20 helpers per session by default, settable; 16 workflow agents at once by default, settable from 1 to 256, fewer on a machine with fewer processors | the field file's account of the documentation; not exercised. Seen in this work: the desktop app refused a sixth working session started by a session |
| A session can be kept from writing to the user's files | not exercised in this form. Kit v1 notes that writes made through a shell command are not seen by its hooks, so "no write access" has to be made by where the worker runs, not by watching its tools |
| The plan's token windows: a five-hour period and a week; ten agents side by side use the allowance about ten times as fast | the windows: the product's pages as quoted in this repository's record book on 19 November; the rate: the product's own page |
| Builds and tests side by side compete for processors and disk | kit v1 measured it on one machine: four heavy runs at once ran at 3.67 of a perfect 4 |

What the kit does not relieve: the number of sessions at once and the token windows. It reports them, and a job stops
cleanly at a window line with its kept results.

---

## 13. Failure modes

Three groups: of this design; of model sessions and the platform, each seen in our own work; and of how a design or a
result gets misread. Each line says what the implementation or the test has to do about it.

### 13.1 Of the design itself

| # | what can go wrong | what to do |
|---|---|---|
| A1 | **The switch is not cheap.** Everything hangs on a worker from a loaded prefix being clearly sooner, and nothing measured supports it yet | measure it first (test step 1); if it fails, build the long-lived worker instead |
| A2 | **Many small workers make many small silent decisions** and the result stops being coherent | four things stand against it and all four must exist: the area's code and conventions in every prefix; each worker's entry reaching the next start at that site; a new shared helper treated as a join and sent to the box's planner; lenses on landed work. Measure faults per place (step 2) |
| A3 | **A lot of machinery, none of it exercised** (eleven parts, eighteen rules); complexity is itself a source of faults | bring the parts up from the inside in the order of section 10; build no outer part over an inner one that has not held |
| A4 | A loaded prefix lapses (minutes) or goes stale as work lands; what that costs is not known | the clock and re-loading are part of the loader, not an extra; record how many starts met a lapsed or stale site |
| A5 | A wrong shared decision is inherited by every place | gate 1 before work spreads; probes of doubtful joins; a changed join cancels its places at once, they are not finished |
| A6 | Boxes leak: a border changes after its box was given away | registered reads report a read across a border; count borders changed after release (step 3) |
| A7 | Attempts beside each other fail alike, because sessions of one model err alike | make attempts different on purpose; never count a same-model re-reading as a check; checks that count are programs |
| A8 | Work in excess takes slots or machine load from ready work and lengthens the job | one ordering rule in the dispatcher; excess only on idle slots; heavy commands have slots per kind |
| A9 | A stale or orphaned worker overwrites good work | the four guards at every commit to the kit's line; they must refuse when in doubt |
| A10 | An entry written by a model misleads its successor | fixed form, checkable items only; the rest is a hint |
| A11 | Faults that belong to two places pass every per-place check | the whole check beside the work; the bound on unchecked landings; a failed batch is split |
| A12 | The scripted edit applies smoothly at a look-alike place where it is wrong. The dangerous case is the one that does not fail | each instance gets its unique context; an ambiguous one is reported, not applied |
| A13 | A codebase has no tests | the kit brings what checks it can (syntax, build or types, the seam checks) and the hand-back says so; where it can bring none, lane 1 (compiler's note in section 5) |
| A14 | A job whose target is found while working has no shared decisions to write at its start | lane 3 where a signal selects; otherwise lane 1. How large this share of jobs is has not been measured |
| A15 | One copy of the code per site costs disk and build time on a large codebase; how much is not known | measure before fixing how many sites are loaded |
| A16 | The gate's first reading is wrong | it is looked at again per planning level; the dispatcher widens or narrows later |
| A17 | The platform's limits (sessions at once, token windows) or the machine bind before the design's own limit does | report which one binds per job; do not tune the design against it |

### 13.2 Of model sessions and the platform, seen in our own work

Seen on 1 and 2 December in the sessions that produced this design, or earlier in this repository where a record is
named. They are the conditions the kit runs under.

| # | what happened | what to do |
|---|---|---|
| B1 | **A session fills its window on reading alone.** Told in writing to write as it reads, every one of five sessions still read everything first and went past its line | never rely on an instruction to bound a session; bound what a worker is given (the site record) and end it by program |
| B2 | **A session's own estimate of its window ran low by about half**, in every case checked | read the window from the platform, never from the model |
| B3 | **Information is lost at a hand-over that is left to a note at the end**, and a note left to the last moment may not get written | the account is kept while working, by programs from the acts themselves (section 6) |
| B4 | **A message to a running session waits until its turn ends.** Interrupting it costs its work, and once an interrupted fetch made the app refuse that session's next fetch | do not steer a running worker; fence it, end it, start a successor from the work |
| B5 | **A session started by another session could not start sessions**, and the desktop app refused a sixth working session | the dispatcher is a process outside the sessions; the width is the platform's |
| B6 | A helper that died without the app marking it finished stayed counted until ended by hand (kit v1) | leases expire by the clock; nothing waits for a worker to say it is done |
| B7 | A helper's foreground command over about 180 seconds was moved to the background and the helper stalled waiting | long commands are run by programs in slots, with a timeout that ends the whole process tree |
| B8 | A hung job of ours sat for over four hours while nobody stopped it | every long step has a watchdog; the dispatcher stops its own hung work at once and reports after |
| B9 | A coordinating session ran to 404 K tokens instead of handing over (r57-0604); most tokens of a long session are re-reads of a window already there (t1-0108) | small windows by construction; no long-lived coordinator session in the pipeline |
| B10 | Token limits guessed for helpers ran low by half; caps were underestimated seven times in one day | limits from measured costs per kind of worker; count from the transcripts, once per message id |
| B11 | The model's safety check stopped a session mid-task | a worker stopped by the platform is a stopped worker: return its place with its account; never retry or reword the same request |
| B12 | Writes made through a shell command are not seen by hooks that watch edit tools (kit v1) | workers propose and programs apply; "no write access" is made by where the worker runs |
| B13 | A web fetch returned a small model's summary of the page, and it was taken for the page | a worker is handed exact text made by programs, never a summary |
| B14 | A shell command over about 8 KB was cut; a configuration file rewritten whole lost its layout | programs write files through a file interface; change only the lines |
| B15 | The PC went to sleep after 15 idle minutes; program starts were refused by the system and looked like freezes (the cause was never proven) | keep the machine awake while a job runs; a refused start is an error to report, not a wait |
| B16 | A resumed workflow re-ran finished agents once the order of calls shifted | key every piece of work by its place, never by its position in a run |
| B17 | This repository's gate on helper starts is written to fail open: an error inside it is logged and the start passes | the four guards and gate 3 must fail closed |
| B18 | Agents that kept locks themselves: one builder reports twenty running at the pace of two or three | claims are kept by a program, with a lease |

### 13.3 Of reading a design or a result: mistakes made on the way here

| # | what happened | what to do |
|---|---|---|
| C1 | **An estimate was called a test.** Simulations over the sizes of past jobs were reported as "passed" | nothing is tested until it has run for real; lead every figure with what produced it |
| C2 | **An assumption was stated as fact**, five times in one day ("helper start-up is the limit": the launch is seconds, the rest is the helper doing its task; "looking around is the bottleneck": about a tenth of a job) | say how a thing is known; "not sure" is an answer |
| C3 | **A limit of the design was taken for a limit of the problem.** The first design listed one serial planner and a session's writing rate among the problem's own limits; three fields divide planning, and the rate is four things a design sets (which model writes, how many turns in series, whether the window is read from cache, how large the window is) | before accepting a limit, ask whose it is |
| C4 | **Bold parts were dropped one at a time for small reasons** ("dear", "no count asks for it", "nothing tells beforehand"). One mechanism offered under four headings was weighed as four small rows and lost four times | weigh the mechanism, not the row; a hypothesis honestly labelled is not an overclaim |
| C5 | **A source was carried over backwards.** The field notes said a session's "clamp is its context"; the text says the hold is on the work, not in the worker. "4 to 8 model calls" for a scoped piece were whole agent runs. "Warm" on this platform is the prompt cache, not a live session | open the source at its place before building on a sentence about it; exercise a platform fact before relying on it |
| C6 | **Parts were listed as "used" that were not in the design** (a neutral merger, a clean-context review, a result returned to its planner) | check each part of this document against what is built; the table in section 4 is the list |
| C7 | **Only writes were tracked.** Disjoint writes settle one kind of dependence of three; a read of something another place changes is a dependence too | registered reads (section 6) |
| C8 | **A null was read as a fact about the problem**, and sizes were varied inside a class that could not hold the answer | a null says: this form, on this input, with this target. One null is not a verdict |
| C9 | **Figures from one person's jobs were treated as general** | test on repositories that are not his (step 4); judge per kind and size of job |
| C10 | **A checker on the same model was taken as independent.** Both designs were written by sessions of one model, and nobody else has attacked the second | the real runs are the check; say so in every report until they exist |

---

## 14. The decisions

Full text, with alternatives, reasons and sources: D80 to D91 in the first decision record, D92 to D103 in the
second (section 17).

| | decision | standing in v2 |
|---|---|---|
| D80 | a job is work ordered by true dependence only | kept |
| D81 | shared decisions first and many writers, with the one-session line inside | kept as the frame; the unit is changed by D92 |
| D82 | the code's structure comes from a program, before the job | kept; extended by D98 (history, memory, two outlets) and D93 (areas are loaded, not listed) |
| D83 | the size gate | replaced by D102 (size and kind, three lanes); its one-session lane is lane 1 |
| D84 | shared decisions written first as exact joins; a place given away when its borders are fixed | kept: exact joins, a program's check of the seams, cancel at once on a change, the staged change of an interface. Changed: planning by levels (D94); doubtful joins probed (D95); acceptance checks that run in place of a reader's opinion (D97) |
| D85 | long-lived writers on own copies over runs of nearby places; claims kept by a program | changed: the unit is a short worker per place (D92, D100). Kept: claims by a program, now with lease and generation (D99); one operation applied at many places, now with a guard; no two hands on one object. The long-lived writer stays for a dependent chain and for lane 1 |
| D86 | a writer is handed its joins and exact locations | kept as what is handed in (never a summary of code); replaced as the way a worker starts by D93 |
| D87 | a sorter behind every writer, a program, with a way back and a computed way out | kept; the specialist starts from the failed work; the first passing attempt is kept (D96) |
| D88 | landing in batches through one whole check | changed by D97: batches land on checks sized to reach; the whole check runs beside the work; no start is held for it; unchecked landings are bounded. The split of a failed batch is kept |
| D89 | the run-time decisions are a program's | kept; its rules are replaced by D101 |
| D90 | commands run beside the work | kept for lane 1 and chain workers; in the pipeline, programs run commands in slots |
| D91 | no trained part | kept |
| D92 | the state of the work is kept on the work; a worker holds nothing between places | in force |
| D93 | a start is paid ahead of need and in excess; the go is a switch | in force |
| D94 | planning is divided by levels and boxes; a program makes the places | in force |
| D95 | the doubtful step first, small, with a second route; a dependent starts on the expected result | in force |
| D96 | several attempts and selection, where a check that runs can choose, on idle slots | in force |
| D97 | strictness at three gates; the whole check beside the work; the user's code changed once | in force |
| D98 | registered reads; classified changes; the map's two outlets | in force |
| D99 | the hand-over is the ordinary case | in force |
| D100 | a worker's size is set by dependence; a model per part | in force |
| D101 | the dispatcher's rules | in force |
| D102 | the gate asks about size and kind, and chooses the lane | in force |
| D103 | one pipeline with parts of both designs | in force: this document |

Two points the audits left open are settled in the second record's section 10: new starts are never held for the
whole check (what is bounded is the stack of unchecked landings); and the map has two outlets, with start places
loaded, not listed.

---

## 15. Not in v2

- **No trained part.** A graph is in the kit as the code map and the record of the work, read by programs. A trained
  part comes in only if it beats counting plus retrieval on repositories it never trained on, where a measurement
  shows the kit bounded by what the first list holds (D91, D98). The owner's idea of a graph transformer for a
  long-lived worker's context is set aside by him for now (2 December); it is recorded for testing after the kit
  runs.
- **No saving of tokens as a goal yet.** Speed first; tokens are counted and reported.
- **The vendor's fast output mode.**
- Declined for a reason from a field: a race of whole attempts as the general form; a vote of two writers on one
  seam; a tree of pairwise joins; a mixture of variants in one pot; attempts in excess where no check runs or where
  slots are the limit; a streamed hand-out with no fixed decisions; a script frozen before the run.

---

## 16. Kit v1, and what of it v2 can stand on

Kit v1 is in `../harness-kit/` (its `README.md` first). It is a set of rules, six hooks and five commands, all Rust
programs, that hold sessions to routes and limits and land several writers through the tests. It does not run a job.
v2 is the design of how a job is run. Nothing of v2 is wired to v1 yet.

Compiler's note, where a v1 part does a job that a v2 part needs. To be confirmed by whoever built v1.

| v2 needs | v1 has |
|---|---|
| own copies of the code, and landing with an undo on a failing check | `kit-unit` (start, land, list, report): git worktrees, one landing at a time, undo on a failing check. Built and tested, never used on a real project |
| the whole check side by side | `kit-check`: test files through a queue, several at once, slow files cut into shards. Measured on one machine |
| slots per kind of heavy command, with a timeout that ends the process tree | `kit-queue` |
| tokens counted per session, once per message | `kit-tokens` |
| a model per kind of work | `kit-tier-hook` and its routes |
| a session ended before its window grows dear | `kit-window-ceiling` |

What v1 does not have and v2 needs from nothing: the map, the site record and loader, the ledger with lease and
generation, the dispatcher as an outside process, the sorter, registration, the gates.

---

## 17. Where the records are

| what | where |
|---|---|
| the second decision record, D92 to D103 (the unit, the start, the gates, the hand-over, the commitment) | `../docs/program/hypotheses/KIT-ARCHITECTURE-B-HYPOTHESIS-2026-12-02.md`, notes beside it |
| the first decision record, D80 to D91. Its gain figures and its section 6 are withdrawn | `../docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md`, notes beside it |
| five audits of the first design, field by field, and the supervisor's closing check | `../research-tree/build/units/kit-speed/arch/audit/` |
| what each field teaches, from teaching material: genetics and the cell (E), chemistry (F), code structure (C), agent systems (B), laboratory job software (A) | `../research-tree/build/units/kit-speed/arch/LANE-*.md` |
| what is true now, what was withdrawn, the owner's rulings, the failure modes of the work | `../research-tree/build/KIT-ARCH-CURRENT.md` |
| the log, with the owner's words verbatim | `../research-tree/build/KIT-SPEED-STATE.md` |

Who wrote what: both decision records were written by sessions of one model, each from the field files, the audits
and the teaching texts at the passages it relied on. This document was compiled by the coordinating session after
reading both records' decisions in full. No one outside that model has checked any of it. The real runs are the
check.
