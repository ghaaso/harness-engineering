# Part 2 of the kit's final design: the worker, the text it is given, and the models (D133 to D138)

Written 10 December 2026 by session P2 (Fable, effort max) on `research-tree/build/briefs/KIT-FINAL-STEP4-DESIGN.md`,
section 6, inside the frame `research-tree/build/units/kit-final/design/FRAME.md`. His words (the frame's section 1)
outrank the brief, the frame and this file.

**Standing. Nothing here is built, run, simulated, tried or tested.** Nothing after kit v1 has run. Every size given
for the kit is a derivation from a law with numbers that are named, or an illustration with assumed inputs; none is a
result. Every platform fact below was read on the vendor's pages and not exercised.

**How each statement is known.** [opened]: opened by this session at the place named (texts under
`C:\Users\User\Documents\projects\research-runs\`). [account]: from a block of the transfer directory that this
session read whole; the source was not opened here. [index]: from the block's row in `T/INDEX.md` only; the block
was not read. [frame]: a quantity, relation or line of the frame. [mine]: this session's own inference or arithmetic.

**Read for this part.** Whole: the five group files of the frame's section 7.1 (115 blocks); the frame; the brief;
v3's decisions that these replace; sections 2 to 6 of the transfer record at the paragraphs and rows of these
groups. Nine blocks of other parts' files whole, by id: S4a-1, S5a-8, S7-14, S5b-31, S7-16, S8b-33, S4b-9, S2-25,
S7-19. The other blocks the frame's section 7.2 lists for these decisions were taken from their index rows and are
marked [index]. What was not opened is in the hand-back.

**Words added to the frame's.** Level: one cached stretch of a request's start, closed by a breakpoint; a request
has at most four. Group: the places that share one level (an area by nearness, or the places of one kind). Warm
request: a request sent only to write a level to the cache, with an output cap of a few tokens. Widening: a second
request for a place, with the text its need named appended. Standing store: what programs keep per codebase from job
to job. Symbols added: nu, the share of places whose first answer is a need for text; x, the extra length of a
shared list over what one place needs of it; g, the weight of an output token against fresh input (1 to 5 by the
frame's line L3); th and a, the thinking and the answer tokens of one request; W_m, a model's weight per fresh token.

## The decisions of part 2

### D133. The unit's form on the platform: one bare completion sent by a program on a start a program wrote; a session only where a lane needs one

**Depends on.** D125; D126, properties 1, 3, 5 and 6; lines L1 to L3 and L12 of the frame's section 7.3; Q1, Q4, Q5
and Q14 of its section 3.2. It settles places 25, 26 and 27 of the transfer record's section 4 and feeds D134 to
D137, D141, D142, D145, D146 and D148.

**Alternatives.** For what carries a worker, a look by a model, a naming request and the head: (a) a bare
completion: a program loaded into a session sends one request that holds a model it names, one user message and no
tools; strong: the request holds exactly what was put in it, any model per request, on the plan; weak: it can look
nothing up, and its rate and number at once are stated on no page read. (b) A fork request from that program: the
host's conversation with the prompt at the end; strong: reads the host's cache; weak: the host's model only, and
everything the host has read rides along at every request. (c) A fork subagent; as (b), with tools and several
requests. (d) A fresh subagent from a lean definition, one turn, no tools: the nearest thing to the short session
kit v2 shipped. (e) A workflow agent: the platform's own fan-out, which holds later starts so that they read what
the first wrote. (f) A headless run, plain or bare. (g) A whole session: a background session, a teammate, a cloud
thread (the helper of kit v1 and v2). v3 chose (a) in one sentence and left its form open. For a chain of steps on
one place: (h) one held session; (i) a fresh start from the kept facts at every step; (j) separate requests chained
on one cached start. For several lookups by one worker: (k) one a message; (l) several at once inside a loop; (m)
all named in one answer and served together by a program.

**Ruled out.** (g) and (c) as the worker: anything that keeps a conversation pays R1, and a helper session here
carries 56,000 to 59,000 tokens before any work [frame]; a team of sessions spends "approximately 7x more tokens"
than one session in plan mode [account: S4b-6]. (f): "bare mode doesn't use your subscription login"
(`headless.md` line 43) [opened], so its bare form is outside the plan's meter, which D125 never trades; its plain
form "runs the hooks in a project's `.claude/settings.json` and connects the servers in its `.mcp.json`, even in a
folder you've never trusted" (line 41) [opened] and is a loop with tools. (b) as the worker: its model is "The
session's model" and its messages "The conversation so far, then your `prompt`" (`plugins_mods_api.md` lines 88 to
90) [opened], so a place would be charged r times the host's whole window and could go to no other model. (h): R1.
(k) and (l): each lookup, or each batch of lookups, is a further request that reads its window again [index:
S4a-10]. Not ruled out, because only a measurement can: (d) and (e). They are the other branch if bare completions
are accepted too slowly (measurement 33), and the choice says what that branch costs. (i) against (j) is no choice
in the kit: a program writes every request and answer to the kept facts at no tokens (L21), so both are had.

**Choice.** (a), (j) and (m), with (b) kept for the lanes.
1. *The worker, the look by a model and the naming request are each one bare completion* sent by the kit's program
   from inside a host session. The program passes: the model and effort D137 gives; the request text as blocks, the
   shared levels first, each closed by a breakpoint, the tail last (D135); an output cap per kind of request that
   covers thinking and answer; a time limit per request, which is the lap D147 sets. Shared text is never put into
   the system field (D135 gives the reason).
2. *The answer is text in a fixed form of three kinds* (D126, property 1): a change to the place's own text, as
   edits a program applies to the text it gave; a need for text, as a list of items, each with its name if known,
   its kind, where it is thought to lie and what it is wanted for; a need for the template, naming the entry that
   is wrong or silent. A program checks the form block by block. The exact syntax is D151's.
3. *After every answer the program reads four things*: whether the model answered, the reason if not, the answer,
   and the four token counts with the two cache counts. The cache counts are the proof that a level was read and
   not written; a level whose counts are both zero was not cached and is merged into the next level.
4. *The head* is carried by the same form: one request where the template's inputs fit one window, otherwise one
   request per group and one that reconciles their entries. Where D129 or D132 send the head, an island or a lane's
   work to a session, that session is a subagent with tools or the host itself, and its life is D152's. Inside such
   a session several answers on what it has already read are fork requests, each charged r times the session's
   window plus its prompt and output.
5. *A chain of steps on one place is a row of separate requests.* The program builds the next request in one of two
   ways. Append: the earlier request's text, then the new material; the fourth breakpoint is kept for the end of
   the earlier text, so the step reads it at r if it comes inside the cache's life. Reset: the tail is built again
   without the earlier attempt (what a remake is given is D141's). Nothing is ever held in a worker.
6. *Lookups are a batch.* A worker names all its needs in one answer and a program serves them together, so a
   place with needs costs two requests whatever their number.
7. *Parameters a measurement sets:* the output cap per kind of request (thinking tokens per effort level,
   measurement 36); how many requests the program keeps in flight (measurement 33; D146 and D144 own the number);
   whether (d) or (e) replaces (a). *Optional spending:* none in this decision.
8. *The other branch.* If bare completions are refused or slowed below what the width needs, the worker is a
   workflow agent of one lean definition (no project instructions, no skills, no tools, one turn), started through
   the platform's fan-out. What it costs against (a) is under "Why".

**Why.** Mechanism 1, a request that holds only what was put into it. "`$.model.complete` sends your prompt on its
own"; the request contains "The `model` you pass", "A short attribution block, then your `system` if you pass one",
"One user message, your `prompt`", project context "Not included", tools "None"; "Both calls use the session's
credentials, so they bill to the user's plan" (`plugins_mods_api.md` lines 82 to 96) [opened]. Law: the request's
tokens are its start, the place's text and its output, once; nothing is discovered and nothing rides along.
Condition, the platform's: a session hosts the program, at version 2.1.287 or later for the call and 2.1.292 or
later for text in blocks (line 135) [opened; the first version from the frame]; the output cap is 1,024 tokens
unless set, up to 64,000 or the model's limit, and a hook's own running time is 10 seconds an event, not counting
time inside the call [account: S4a-1, whose carrier opened the reference page]. The rate, the number at once, and
whether such calls count against the 20 running subagents are stated nowhere: not known, and tried by measurement
33. "A Claude API failure doesn't reject the call, so check `r.isAnswered`, and read `r.reason`" (line 123)
[opened]: a failed request is an answer the program has to read, which is point 3. Size in its field: the page's
example is a label of 20 tokens; no size of use is given. Size in the kit [mine, an illustration at the frame's
values]: one request for a place is charged r (P0 + P1 + P2) + t + g (th + a) in fresh-input tokens of its model
once its levels are written. With 20 K of levels, a tail of 4 K and 4 K of thinking and answer this is 8.2 K to
10 K at g = 1 and 24.2 K to 26 K at g = 5, for r of 0.01 and 0.1. A helper session for the same place writes or
reads its 56 K to 59 K before any work.

Mechanism 2, the cache as this form has it. "The API caches the start of a request, called the prefix, up to a
cache breakpoint that you set"; blocks are passed as an array with `cache: true` on the last block of the static
content; "a cache entry lasts five minutes after its last use. The TTL comes from the user's Claude Code settings,
not from the call"; "Breakpoints per request: the API accepts up to four"; "`usage.cache_creation_input_tokens`
counts the tokens the call wrote to the cache, and `usage.cache_read_input_tokens` counts the tokens it read"; and
four ways it fails with no error: a prefix "under the model's minimum length", caching disabled by a variable, a
gateway that strips the field, another program that "rewrites the start of the text" (lines 129 to 180) [opened].
"Each model has its own cache" (`prompt-caching.md` line 79) [opened]. Condition: the starts are byte-equal, on one
model, inside the life; the program holds the first, D137 the second, D136 the third. Whether two bare completions
of one host, or of two hosts, read each other's writes follows from the rule of matching prefixes and was never
exercised (measurement 32). The minimum length is on a page nobody read (measurement 2).

Mechanism 3, the platform's own fan-out does what the kit's program has to do. "Two agents that run with the same
model, effort level, agent type, tools, output schema, and working directory build the same
tools-and-system-prompt prefix, so an agent that starts after a matching sibling's response has begun reads that
sibling's cache on its first request"; "Claude Code holds all but the first until the first agent's response
begins, then releases the held agents together", for at most 5,000 ms by default; "Up to 16 concurrent agents by
default", settable from 1 to 256 (`workflows.md` lines 350 to 365) [opened]. For the choice this is evidence that a
later request reads what an earlier one wrote once the earlier response has begun. For the other branch it is the
limit: what such agents share is the tools-and-system start of one agent type, so a group's list could not be
shared between them as far as the page says, and each place would read its group's level fresh. In the kit [mine]:
with a group level of 12 K that adds about (1 - r) 12 K, 11 K to 12 K fresh tokens a place, and the definition's
own start on top (measurement 38). A fresh subagent's start holds its own prompt "plus environment details that
Claude Code appends", the task message, the instruction files unless the definition omits them, and a git snapshot
(`sub-agents.md` lines 1130 to 1135) [opened].

Mechanism 4, steps run with nothing isolated between them are one design. In a three-step flow line "all reaction
steps have to be designed to be compatible with the whole sequence"; a step fed straight from the one before gave
poorer results than alone because something that used to happen while the material waited no longer happened, and
an element was added for it [account: S6b-6]. Law: none in numbers; the rule is that when a wait is removed, what
happened during the wait is listed and given an element. In the kit [mine]: a session's loop did four things
between its requests that a worker of one request loses. Searching: replaced by the view and the need (D134).
Running its own check: replaced by the looks (D139, D140). Reading its own earlier steps: replaced by the append
form of point 5, and only where a step needs them. Noticing that the task is wrong: replaced by the need for the
template. A fifth, mending in the window that made the fault, is dropped on purpose (D141). The field's other half
holds too: for one place k steps through fresh starts cost k times the start, and chained on one cached start
w + (k - 1) r times the start plus what each step appends [account: S5a-8, law mine there]; keeping every step's
output costs the kit nothing, since a program writes it.

What speaks against the choice. A worker that cannot read while it writes fails where the needed text cannot be
listed beforehand; that share is the problem's and is not known (measurement 46 gives it as nu and as failures
traced to the view). A request cannot be continued from a partial answer on any page read, so the field's cheaper
lookup, in which the same reply is finished after the lookup [account: S3b-36], is not available: a widening pays
its thinking and its answer again. The host session is one more thing that can stop; D146 and D148 own it. A fork
"can't spawn further forks" and takes the parent's model (`sub-agents.md` lines 1298 to 1303) [opened], so the
lanes' variants cannot go to a weaker model.

What repeats v3: the unit of one request without tools (the law is mechanism 1; v3's block D111). New against v3:
the form is named with its fields, limits and silent failures; the head, the look and the naming request have a
form; the chain and the batch of needs are decided; the other branch has a price.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/prompt-caching.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/workflows.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/headless.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/sub-agents.md` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
the blocks S4a-1, S4b-1 to S4b-6, S5b-38, S6b-6, S5a-8 and S3b-36 as accounts, and S4a-10, S5a-20, S5a-21, S5a-22,
S2-33, S3b-29 and S3b-43 from their index rows: if S4a-1 is wrong about the output cap of 64,000, a head's
template or a large place does not fit one answer and is cut by D128 or sent to a session; if it is wrong about the
10 seconds, the program has to send from a timer and not from a hook, which is D146's matter; if S6b-6 is wrong,
the list of what the loop did stands as this session's own. assumption: the host session can keep several bare
completions in flight at once; assumption: a level written by one bare completion is read by the next one whose
start is byte-equal, as the page's rule of matching prefixes says.

**Refuted if.** The cache counts of the second and later requests of a group show its levels written and not read,
with starts byte-equal, on one model, inside five minutes; or a host session cannot keep more requests in flight
than four sessions make; or an output cap that covers thinking leaves too little for a place's answer at every
effort level; or, on the same real places, the charge per landed place of bare completions with all widenings
counted is not below that of one-turn subagents of a lean definition.

### D134. The view: everything a program can prove or suspect the place reads, as signatures; bodies and far text by a price rule; a need that a program answers once

**Depends on.** D126 (properties 1 to 3); D127 and D129 through lines L4 to L6; D133; lines L7 and L13. It settles
places 17, 18, 19 and 40 and feeds D135 and D141.

**Alternatives.** For what is given out of what may matter: (a) everything that may matter, an over-report being
safe (the structure of code); (b) a pick by one model request told to lean towards including; (c) chunks scored by
a cheaper model, the top few kept; (d) chosen for precision, a short ranked list; (e) a lookup on demand. For who
opens: (f) a program's rule before the request; (g) the worker's own calls in a loop. For the rule: (h) by global
reference count inside a fixed budget (a product's map; 1,000 tokens by default); (i) by distance from the place on
the map; (j) by rank against the request (v2 gave its planner such a list); (k) by cause: the earlier change that
makes this place change; (l) a fixed rule of size over distance on fixed attributes, applied before the round, with
distance taken to the node's nearest member (the tree code); (m) opening by the error each use would add, set
against the answer's own size (the later tree codes); (n) by likeness; (o) a walk from the place along the
structure, with stops (the chromatin scanner). v3: one list per area of exact signatures, a need that puts text
into the tail, no bound on misses. For where accuracy is bought: (p) a wider or thicker view; (q) more attempts.

**Ruled out.** (g) and (e) in their field's form: a worker of one request has no second step (D133). (d): its
ground is that a worker who lacks something searches again; here that ground is broken [frame, from S5b-25]. (c)
and model-made summaries in general as the default: a summary of about 100 words "can drop" the one far line
[account: S3b-41]; for the judging step the smaller models "decrease overall accuracy ... relative to not using a
model at all" [account: S5a-48; opened for D137]; and each chunk is a paid request. (h) and (j) as the rule: both
rank by something other than what this place reads, and (h)'s own form relies on the model asking for more files
in a second turn [account: S1-28]; (h) is kept for one thing, cutting the coarse page to its budget. (n): this
repository's one test of likeness for this purpose was a null for one form [account: S8b-11], and the exact edge
outranks a broad likeness in any top-few cut (mechanism 5). (b): a model's pick costs a request and its misses are
no better known than a program's; its lean is kept and given a number. (m) alone: it needs a scale that does not
exist before the first round. Not ruled out by any reading: how wide the view should be. That is (p) against (q),
and only the kit's own two curves settle it (measurement 46).

**Choice.** (a), (f), (i), (k), (l) and (o) together, then (m) once the kit has counts.
1. *The layers of a view*, in the order they stand in the request (D135 says which level holds which):
   text whose bearing does not fall with distance (the answer's form, the conventions, the request, the template's
   entries); the far part, as summaries of the nodes of the tree over the map; the near part, the place's read set
   from the map (L6), both the proved and the maybe reads; the entries of the template that bear on this place,
   each with the change it follows, as before and after; the place's own text, whole and last, inside a sketch of
   what encloses it (the other members as declarations).
2. *Kinds of content are opened apart.* Every item of the read set is given as its signature. Its body is given
   only when the price rule of point 4 passes. Call sites of the place are given as stretches around each site,
   two stretches closer than a gap being merged; they are given when the place's entry of the template changes what
   callers see, otherwise only their count.
3. *Summaries are made by a program from the node alone and are one-sided.* A summary lists every child of its
   node by name and, within its budget, the items other nodes use most. It may be coarse; it never says "not
   here" of something that is there, so every item can be addressed through it (D138). No model writes one.
4. *The price rule.* An item of s tokens whose chance of being needed is pi is given beforehand when pi times the
   charge of a second request for that place exceeds what giving it costs: s in a tail, or s (r + w/n) in a level
   shared by n places. With no counts yet, pi is not known and the first rule is fixed: signatures of the whole
   read set; bodies of direct neighbours up to a body cap; a node is given as its children when any place of the
   group lies within the opening distance of its nearest member, else as its summary. When the standing store
   holds counts of needs by kind of place, kind of item and distance (D138), pi is read from them and the same
   rule opens by estimated need. That is (m).
5. *Guards a program runs on every request before it is sent:* the place's own text is there, whole; the node that
   holds the place and every direct neighbour are open at least as signatures, whatever point 4 says; every item of
   a summary belongs to its node; each level is byte-equal to its registered text.
6. *The need.* A first answer that is a need for text is answered by a program inside the generation: each named
   item is found through the map's index (D138) and appended to the place's tail with its own direct signatures,
   and the place is sent again (D133, the append form). One widening a place a generation; a second need is a
   failure of the view and goes to D141. A need for the template goes to D130.
7. *Where accuracy is bought:* in the view first, as far as the first curve below pays; attempts after. Attempts on
   one view repeat that view's miss.
8. *Parameters a measurement sets:* the body cap, the opening distance and the gap (start values from the price
   rule with the frame's numbers: a body cap of 400 tokens, distance 2 for signatures and 1 for bodies, a gap of
   20 lines); the budget of a summary; the widenings allowed. *Optional spending, with a switch per group:* opening
   beyond the price rule. While the job's budget is slack it buys time (a miss costs a wave); when the budget
   binds it is the first thing of this decision to go.

**Why.** Mechanism 1, a summary stands for a far group to a stated accuracy, and the rule that opens it. A node
"of mass M and extension l at distance r" is used unopened by a fixed rule of size over distance, or by one that
"tries to limit the absolute force error introduced in each particle-node interaction by comparing a rough estimate
of the truncation error with the size of the total expected force"; "At the same computational cost, the relative
criterion always delivers somewhat more accurate forces"; and "for the first force computation, an estimate of the
size of the force from the previous timestep is not yet available. We then use the ordinary BH opening criterion to
obtain such estimates, followed by a recomputation of the forces" (`gadget2-springel2005`, lines 482 to 486, 532
to 539) [opened]. Where the fixed rule fails: the errors "originate in situations where the distance to the nearest
particle in the node becomes very small. When getting very close or within the node, the error can even become
unbounded"; the guard is that the body "lies outside a box about 20% larger than the tree node", which "robustly
protects against the occurrence of pathologically large force errors while incurring an acceptably small increase
in the average cost" (lines 540 to 551) [opened]. The forms that cannot fail measure to the cell's edge: there "the
separation is, by construction, always greater than zero", and the safe rule runs at the speed at which the centre
rule already fails (Salmon, lines 5086 to 5088, 5108 to 5129) [opened]. Conditions of the field's error law
[account: S7-1]: an accuracy stated first (a choice: held); contributions that add (broken, and it is the
problem's: one far line can be needed wholly); a summary made from the source alone (held by point 3); a need that
is smooth away from its source, and summaries that do not grow with the node (not known; the second is counted
from the map, measurement 11). So no bound on misses carries, and the design takes from the field what does not
need the broken condition: the distance to the nearest member (point 4), the guard (point 5), the first round on
the fixed rule with the work done again where it missed (point 6), and the rule by estimated error once a scale
exists (point 4). Size in the field: the guard's box is a fifth larger; the relative rule was better at equal cost
in one model of two galaxies. In the kit: none can be derived; the share of first answers that are needs is nu.

Mechanism 2, a one-sided test on fixed attributes can be settled before the round. "the correctness of the
algorithm is assured if the DomainOpeningCriterion returns 'false-positives,' but no 'false-negatives'"; under an
edge rule "there are no false-positive returns", because the test that hands a worker its tree uses the same
distance as the walk [account: S7-14, whose carrier opened Salmon 5989 to 6067]. A search by summaries misses
nothing when each summary is a predicate true of all below it and the test may wrongly say "might be here" and
never "not here" [account: S7-29, on an account only]. In the kit: points 3 and 4, and the rule that a summary
handed out is not altered inside a generation (L7). If S7-29's account is wrong the guarantee of point 3 is this
session's own requirement and loses its field.

Mechanism 3, what an edit request needs to hold. For a block inside a class "we sketch the enclosing class ... we
also keep declarations of the enclosing class and its members"; the context is "(a) spatial context, which contains
related code such as methods called from the block, and (b) temporal context, which contains the previous edits
that caused the need to edit the block"; without the second, the model "does not possess information about the
derived class's method, leading it to believe that no changes are necessary", and where a signature changed it
"fails to recognize the need for updates to all the callers" (`codeplan/paper.txt`, lines 361 to 373, 1287 to 1305)
[opened]. Size there, one repository, both contexts removed together: missed blocks from 0 to 39 and spurious ones
from 0 to as many as 54 [account: S1-27; the table was not opened here]. Condition: the cause exists only after
the causing change is made. In the kit the causing change is the template's entry, written before the width, so
the cause is given as before and after to every place it bears on (point 1); that is the kit's side changed to
meet the condition. The two directions carry: no cause, missed places; no surrounding signatures, invented names.
The second is the hallucination measure, and a program tests it (every name an edit uses is in the map, the given
text, the template or the edit itself).

Mechanism 4, read only what the computation needs, by kind of content first. Leaving out the one field that held
60 % of the bytes gave 1.7 and filtering half the items 1.3, because a filter "must first deserialize a column,
process the filter, and then read all records who passed" [account: S5b-9, opened by its carrier]. Law: tokens
given are the kept kinds' share times the kept items, and a filter that must read an item to judge it pays for the
read. In the kit a program's parse separates signature from body at no tokens, so point 2 costs nothing to apply;
the shares of the kinds in a codebase's text are counted (measurement 14).

Mechanism 5, the lean, with its number. One built system picks resources by a model told "It's better to include
slightly more resources than to miss potentially useful ones" [account: S3b-45]; the structure of code has the same
lean for a program's cut, a coarser analysis being a superset [index: S1-11]. In a top-few cut the source with the
larger spread decides and not the one with the larger mean [account: S8b-15], which is why exact edges are ranked
before any likeness. The kit's number [mine]: a second request for a place costs r (P + t) + g (th + a) and one
wave. With 20 K of levels, a tail of 4 K, 4 K of output and r of 0.1 that is 6.4 K to 22.4 K fresh-input tokens
for g of 1 to 5. A signature of 40 tokens in a tail therefore pays from a need chance of 0.2 % to 0.6 %, a body of
800 tokens from 3.6 % to 12.5 %, and in a level shared by ten places about four times sooner. So signatures of
the whole read set clear the rule at any chance worth the name, and bodies need a few per cent: the first rule of
point 4. What bounds the view from above is not tokens. Text that is not needed "can also add noise that makes
Claude less effective" [account: S4a-4, the platform's page], and in one system 5 summaries in the last request
gave the highest accuracy and 15 the highest precision [account: S5a-48]. That bound is a fall of the pass share
with width, and nobody has measured it for a place.

Mechanism 6, where accuracy is bought. For the tree code "CPU time is proportional to the number of averages, so
errors scale like tcpu^(-1/2) at best. In contrast, changing theta yields errors which scale roughly as
tcpu^(-1.4)"; the error "may be split into two parts: a random part which depends on the tree ... and a systematic
part"; averaging over cuts drawn anew lowers the first and "has no effect on the systematic part" [account: S7-16,
on an account only]. In the kit, as the two curves of line L13 [mine]. Let v(x) be the share of places whose view
of width x lacks something they need, and u the share that fail for any other cause; the pass share of one attempt
is q = (1 - v)(1 - u), and its charge is A(x). (1) The view: the charge per landed place, A/q, falls with x while
-v'(x)/(1 - v(x)) is above A'(x)/A(x); with A near 20 K, a further 1,000 tokens of view pay if they lower the
view's misses by more than about a twentieth of what passes. (2) Attempts: M attempts on one view pass with chance
(1 - v)(1 - u^M) at best, so they buy against u only, never above 1/q in tries (P3's law), and the view's v is
their ceiling. Attempts lower v only if each has a view drawn by another rule, which is a second level written
apart (L12). The field's order and the kit's arithmetic agree: opening first, repeats after. If S7-16's account is
wrong, the order rests on the arithmetic alone. Missing: v(x) and u per kind of place (measurements 46 and 40).

What speaks against the choice. One far line can matter wholly, so nu has a floor no rule removes. The read set
is a superset only where names resolve by syntax and types (L6); for names built at run time the "maybe" marks
over-report or miss, and the misses of a worker with no tools are registered nowhere except in its own answers
[account: S4a-16], so nu counts the needs a worker knew it had and nothing else. A lookup through the reply cost
one continued reply in its field and costs a whole second request here (D133). A power law of need against
distance along the code would say how thick each level of summaries should be; the chromatin field has such a law
for its own thread, with an exponent between 1 and 1.5 that decides whether every doubling of distance holds an
equal share of contacts [account: S8a-17]; for code the exponent is a fit on the read table (measurement 21), and
until then every level gets the same budget.

What repeats v3: exact signatures and no model's prose about code (mechanism 2's one-sidedness); a need that puts
text into the place's tail (mechanism 1's recomputation). New against v3: the layers with the cause; kinds of
content opened apart; the nearest-member distance and the guards; the price rule and its switch; opening by
estimated need from the kit's own counts; the two curves; the limit of one widening.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/gadget2-springel2005/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/salmon1991-thesis/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/codeplan/paper.txt` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
the blocks S7-1 to S7-5, S7-8, S7-9, S7-14, S7-16, S7-29, S1-27, S1-28, S3b-13, S3b-36, S3b-39, S3b-41, S3b-45,
S4a-4, S4a-16, S5a-14, S5a-48, S5b-9, S8a-17, S8a-20 and S8b-15 as accounts, and S1-11, S1-12, S5a-11 and S5b-25
from their index rows or the frame: if S1-27's figures are wrong, the cause and the sketch rest on the opened
examples without a size; if S5b-9 is wrong, opening by kind of content still follows from the price rule; if
S4a-16 is wrong and a single request's misses can be registered, nu can be measured more fully and nothing else
changes. assumption: a worker that lacks something says so in a need more often than it invents; assumption: the
read set of L6 holds most of what a place needs, so that nu is well under a half.

**Refuted if.** With the first rule, more than about half the places answer with a need, or still fail for a cause
traced to the view after one widening; or the pass share falls as the view is widened inside the range the price
rule opens, so that the rule's optimum lies below signatures of the read set; or failures traced to the view do
not fall when the standing store's counts replace the fixed rule; or invented names per landed place are no fewer
with the far summaries than without them.

### D135. The tree of shared text: at most four cached levels, computed for each job by a program; a level only where its members pass a break-even count; nearness or kind as the outer organiser, whichever charges less

**Depends on.** D128 and D129 through lines L4 and L5; D133; D134; lines L3, L11 and L12; the relation R4. It
settles places 20, 21, 22 and 23 and feeds D136, D137, D142 and D144.

**Alternatives.** For the shape: (a) every place its own tailored text, read fresh (the tree code's walk per body).
(b) One start for the whole job. (c) A root and one list per area (v3; the tree code's shared list, without
levels). (d) Levels, each inherited by all below it: what all need at the top, a group's far summaries at the
group's level, the near text at the leaf (the fast multipole form). (e) A fixed tree of areas over the codebase,
the same for every job, with a start as a path from root to leaf (the balanced index). (f) Sessions that read an
area and are kept alive by a clock (v2). For what a place shares its start with: (g) its neighbours along the code;
(h) its kind, wherever it lies; (i) both at once. For what many places need: (j) sent whole to all; (k) the needed
part in each place's own text; (l) placed by a count. For the fan-out of the tree of summaries: (m) the code's own;
(n) about three, with levels a program adds.

**Ruled out.** (a) as the rule: every token is fresh at every worker; it is kept for groups under the break-even,
where it is the cheaper. (b): each place reads every other area's list, the extra length x grows with the job, and
past r (1 + x) = 1 sharing loses even in tokens. (f): what a model has read lapses five minutes after its last use
and is paid for by R1 [frame]. (e): a job that touches every area once would write a level for each place, and a
level read once costs w where fresh text costs 1. (i) side by side: the cache matches "the start of each request
... The match is exact ... There is no per-file or per-segment caching" [account: S5b-38], so two organisers can
only be nested. (j) for everything: a level is read by every request under it whether or not the place uses it.
(m) where a node has many children: fifty summaries read flat cost fifty, two levels of about seven cost fourteen
[account: S8b-8].

**Choice.** (d) inside the platform's four levels, with the groups of (c) computed per job, (l) for single items,
and (g) or (h) by computed charge.
1. *The order of a request, most shared first.* L0, the base's level: the answer's form and rules, the codebase's
   conventions, and the coarse page (the top of the tree of summaries, with the items that have very many users);
   the same bytes for every request of every job on this base and model. L1, the job's level: the request, the
   template's entries that bear on places in many groups, and the signatures changed since the coarse page was
   made (D138); the same for every request of one generation. L2, the group's level: the union of the group's read
   sets as D134 gives them, the summaries of the nodes that are far for this group and not already in L0, and the
   template's entries that bear on the group. The fourth breakpoint is kept free for one of: a sub-group, when a
   group is split at its cap; an island's shared text; the earlier text of a chained place (D133); a second view
   for a look or a variant (L12). Then the tail: the role and the order (worker, look and naming request differ
   here and nowhere before), the place's own opened items, the place's text last.
2. *All shared text stands in the prompt's blocks, never in the system field,* and every request begins with the
   same first block.
3. *A level is made only for a group that passes the break-even count.* With U the tokens of the shared text and x
   its extra length over what one place needs of it, a level pays when the group has more than
   w (1 + x)/(1 - r (1 + x)) places. A program computes U and x from the read sets (L6) before the round.
4. *The groups are computed, not fixed.* Along the tree over the map, sibling places are merged while the merged
   group's computed charge is below that of its parts; a group over its cap is replaced by its children; a group
   under the break-even goes to tails. For each job this is done twice, by nearness and by kind of place, and each
   place takes the chain that charges less by R4. The two can be mixed in one job, since every request has its own
   chain under the common L0 and L1.
5. *A single item that several places need* stands in a level when more than w + r n of the n places under that
   level need it, and otherwise in the tails of those that do. An item with users in many groups is counted over
   the job and stands in L1.
6. *The tree of summaries* gets added levels wherever a node of the map has more than about eight children, so
   that fan-outs lie near three to four. A group's far list is the siblings of its ancestors.
7. *What this hands to the other parts* (L11, L12). P0 2 K to 10 K; P1 0.5 K to 22 K; P2 2 K to 30 K; all levels
   together 2 K to 60 K; the tail 0.3 K to 12 K. A worker request is charged r (P0 + P1 + P2) + t + g (th + a) in
   fresh-input tokens of its model; each level is charged w times its length once per model and per unbroken
   stretch of use; with k places a request the levels' read is divided by k. A second view for a look or a variant
   is one more write of the level that differs, not of the chain.
8. *Parameters a measurement sets:* w and r (measurement 31; until then w = 1.25 and r = 0.1, the dear end for
   reads, so that the first trees err towards tails); the caps of L0 and of a group (start 8 K and 24 K); the least
   length the cache accepts (measurement 2). *Optional spending:* none here.

**Why.** Mechanism 1, the cache's own law. R4 [frame]: a start of P tokens read by n requests, none further than
the life after the one before, is charged w P + (n - 1) r P. "Breakpoints per request: the API accepts up to four";
"`system` comes before `prompt` in the prefix, so a breakpoint in `prompt` covers `system` too, and a call with a
different `system` misses the cache"; "Put the static content that your calls share at the start of `prompt`
unless you know that your requests go directly to the Claude API", because elsewhere the system text begins with
a block "whose fingerprint comes from the start of the user message", and "In a mod that other people run: use
`prompt`, because you don't choose their provider" (`plugins_mods_api.md` lines 157 to 167) [opened]. Condition: a
byte-equal start on one model; a program holds it. So the tree has at most four cached levels on any one request
(point 1), the kit, which is for any person's codebase and provider, keeps the system field out of it (point 2),
and the role of a request stands in the tail, or a look could not read the level its writer's group wrote. Size in
the kit: the formulas of point 7.

Mechanism 2, one list for neighbours. The tree code "reduces the overhead of tree search by using the fact that
neighboring bodies have similar interaction lists"; "since the interaction lists so generated are not precisely
tailor-made for individual bodies, they must be somewhat longer for a given accuracy. Thus to obtain the expected
speed-up requires faster evaluation of interactions" (`text-treeguide.txt` lines 51 to 80) [opened]. Its later
form with sizes: a shared list "typically increases the number of particle-cell interactions computed by [about]
20 per cent, and the number of particle-particle interactions by a factor of a few"; the total cost "has a broad
minimum for intermediate values" of the group's size, about 64 on one processor, and "if the force summation is
accelerated ..., the minimum CPU time will be reached for a larger" group; where a group's list grows absurdly
the scan "aborts ... [and] simply processes the immediate descendents" (`barnes2026-treecode2`, lines 2335 to
2347, 2376 to 2378; the symbols are lost in the copy) [opened]. Law carried: the shared list is the tailor-made
one times (1 + x), made once for n. Condition: neighbours need nearly the same outside text. In the field that is
a fact of space; in the kit it was "not known" until now, and the design changes the kit's side: the read sets
exist before the round (L6), so x is computed for every candidate group and the level is made only where the
count says it pays (points 3 and 4). The abort is the cap of point 4. Size in the kit [mine, from R4]: the
break-even count is 2 places at x = 0.2; 4 at x = 1 (3 if r is 0.01); 9 at x = 3 (6 if r is 0.01); at x = 9 a
level never pays in tokens with r = 0.1 and pays from 14 places with r = 0.01. "Summation accelerated, larger
groups" reads here: the less a cached read weighs, the larger the group that pays.

Mechanism 3, levels, and the field's warning about them. Between groups the fast multipole form holds a far
summary once, at the highest level whose whole group may use it unopened, and everything below inherits it, so
that the total goes as the number of items and not as that number times its logarithm; it "is beneficial only if
the forces for a large fraction of the sinks within a cell are to be computed simultaneously" [account: S7-10].
The warning: "The asymptotic rates, O(N log N) vs. O(N), do not tell the whole story ... the exact value of the
crossover point depends exponentially on the precise constants ... The turnover point can be changed by many
orders of magnitude by relatively small adjustments in parameters or algorithms" (Salmon, lines 1149 to 1155)
[opened]. In the kit: what is far for every group stands in L0 and what is far for one group in its L2 (point 1);
the condition is a job with many places a group, and where it fails (a job of a handful of places) the walk per
place is the form, which is what the break-even gives. And the warning is taken as a rule: the crossover is
computed for each job from the kit's own constants (w, r, x, n), never assumed from the asymptotic form.

Mechanism 4, the sum over the levels. A supply tree holds, per leaf, the sum of what each level holds over the
leaves it serves, and what one leaf draws is its path [account: S8a-3]; a unit's flow is the leaves in its crown
times one leaf's flow, which is conservation [account: S8a-6]; exchange happens only at end units of one size
[account: S8a-2]. In the kit [mine]: the tokens held are H = P0 + P1 + the sum of the groups' P2, the path of a
place is its three levels, and a job on one model is charged w H + r n (path) + the tails + g times the outputs.
An illustration at the frame's values, n = 100 places in 10 groups, P0 + P1 = 8 K, P2 = 12 K, tails of 3 K, 4 K
of thinking and answer: the levels are written for 160 K, read for 20 K to 200 K (r of 0.01 and 0.1), the tails
are 300 K; the input side is 4.8 K to 6.6 K a place, against 17 K if each place read its own tailored text fresh
(x = 1). The output side is 4 K to 20 K a place (g of 1 to 5), which is 38 % to 81 % of the place's charge. So the
tree cuts the input side about threefold and the whole charge by 1.4 to 2.4, and what is left is mostly output:
the reason D137 sets effort per kind. The count moves the other way: a place reads 27 K where tailored text would
be 21 K. The two measures are reported apart [frame]. With n = 10 in two groups the input side is 7.2 K to 9 K a
place against 17 K.

Mechanism 5, where a shared fact stands. A fact copied into every unit is free only where repeats are stored
once, and ruinous where every copy is paid: 200 GB on disk became more than 5 TB in memory [account: S5a-13,
S5b-5]. Sending a table to every worker "introduces a serial step that runs for several minutes" [account:
S3b-17]. What every worker of a project starts with is paid by all, "whether or not the task touches it" [account:
S4b-10]. Law in the kit [mine]: a fact of f tokens needed by m of the n places under a level costs m f in tails
and f (w + n r) in the level; that is point 5. The serial step is the write of a level, which every request under
it waits for; D136 makes it short.

Mechanism 6, two organisers on the same scales. In the chromatin fold, nearness along the thread and likeness of
kind both set what meets what; they "span comparable length scales, overlap, and coexist"; a border is made by
contact added inside it and is crossed often in single cells; the first level of packing takes any content at an
even spacing, the top is firm, and between them the texts give no fixed structure [account: S8a-22, S8a-19,
S8a-18]. No law of the field sizes the kit's choice. What carries is the arrangement and one consequence the
block draws: a cache by exact start lets only one organiser be the outer. The design therefore fixes neither: it
computes both for each job (point 4), leaves the middle levels unfixed between a firm L0 and the place, and puts
reads across a group's border into tails instead of forbidding them. Which organiser explains more of what
places read is a fit on the read table (measurement 21).

Mechanism 7, the fan-out. With equal summaries, a way down through a tree of fan-out b reads b ln R / ln b of
them, least at b = e; against the best this is 1.06 at 2, 1.005 at 3, 1.06 at 4, 1.42 at 8 and 4.70 at 50
[account: S8b-8, on an account only; the arithmetic checked here]. An index keeps its nodes between half full and
full and its root is read most [account: S7-27, on an account only]. Condition: levels that cost nothing in
themselves; met, since a program walks the tree and adds the levels. If the two accounts are wrong, point 6 loses
its field and stands as arithmetic.

What speaks against the choice. A shared list holds text a given place does not need, and whether that lowers
the pass share is not measured (measurement 46). The groups are recomputed for every generation, and a level
whose text changed is written again; the field next door loses its reading state in minutes and regains it in
hours [account: S8a-21]. The guard is that a program keeps a level byte-equal whenever its content did not
change and orders each level so that what changes least stands first; what a new cut costs in rewrites is
measurement 59. Every model used writes its own levels (D137 counts it). The rule at a branching of the vessel
field [account: S8a-4] has exponents with no counterpart here and waits on the same measurement.

What repeats v3: a root and one list per area, exact text only (mechanisms 1 and 2). New against v3: the four
levels with what stands in each; the system field kept out; the break-even count computed from the read sets;
groups by nearness or by kind per job; the count for a single item; the cap as the field's abort; the added levels
of the tree of summaries; the sizes of point 7.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/barnes-treecode-guide/text-treeguide.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/barnes2026-treecode2/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/salmon1991-thesis/text.txt` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
the blocks S7-6, S7-10, S7-13, S7-27, S7-28, S8a-2, S8a-3, S8a-6, S8a-18, S8a-19, S8a-21, S8a-22, S8b-7, S8b-8,
S5a-13, S5b-5, S3b-17, S4b-8, S4a-3, S4b-10 and S5b-38 as accounts, and S3b-12, S3b-16 and S5a-2 from their index
rows: if S7-10 is wrong about what stands at which level, L0 and L2 are still sized by the break-even count; if
S8a-22 is wrong, the two organisers are still both computed, since the count needs no field; if S5b-38's sentence
on exact matching is wrong and parts of a request are cached apart, the nesting rule is too strict and the tree
could hold both organisers. assumption: the places of a group read enough of the same text for x to stay small
on most jobs; assumption: the cache accepts each level at the sizes of point 7.

**Refuted if.** The cache counts show a group's level written again for most of its places although the starts
are byte-equal; or on real jobs the break-even count is passed by so few groups that nearly all text goes to
tails, so that the tree is a root and nothing else; or the pass share of places on a shared level is lower than
on tailored text by more than the level saves; or levels written again after a new cut cost more than sharing
saved in the generation before.

### D136. Prepared ahead: everything a program makes, for every place, and nothing a model reads. Kept warm: a level while a place under it is queued, and for one break-even interval after

**Depends on.** D130 through lines L5 and L10; D135; lines L3, L16 and L17; Q3 and Q4. It settles place 2 and
feeds D144 and D147.

**Alternatives.** (a) Every place and area prepared three to five times over (the genome's licences; the transfer
record). (b) A share by the root of the need and nothing for the rare (the immune repertoire's allocation). (c) A
level kept alive by idle reads, or left to lapse. (d) The five-minute life, or the one-hour life at a dearer
write. (e) The entry with the farthest next queued use dropped, where the queue is known; or estimates from past
use (the last use but one; a split moved by what was dropped). (f) Wait a bounded time for a warm start, or start
cold. (g) Paths started in excess where need passes a threshold and then tested for redundancy (the vessels).
(h) v3: licences in excess and no lists in excess, the first worker of an area writes its list and the others are
held; v2: loader sessions on a clock.

**Ruled out.** (a) for anything in the cache: an unused write is charged w times its length, and the genome's law
holds only where an unused prepared start costs nothing more. (g): every start is a paid request [index:
S8a-14]. The estimates of (e) inside a generation: the places are fixed at its start, so the next use of every
level is known and the bound itself applies [account: S7-21]; a split that adapts answers a question a job does
not have [account: S7-22]. v3's hold in (h): the first place of every level runs alone, which is a whole
request-time in series for each level; it is kept as the fall-back. v2's clock [frame]. Not ruled out, because
only measurement 31 can: the one-hour life.

**Choice.**
1. *What programs make is prepared ahead, in excess, for everything:* the map, the tree over it, the summaries,
   every node's read set, sketch and content key, at set-up and after every landing, in idle time; for a job, the
   tail of every candidate place. It costs no tokens, so excess is free.
2. *What the cache holds is written just in time and never in excess.* A level is written only for a group with a
   place queued, by a warm request sent one step before the group's first place: the base's and the job's levels
   first, then the groups' levels at once. If measurement 32 shows that a request cut off at its cap does not
   write the cache, the first place of each level goes alone and the rest are released when it has answered.
3. *Depth first.* The places of a group are sent together and the group is finished before its slots go to a new
   one. A group is started only if its places can be served inside the life: the groups in work at once number at
   most p T_L / t, with t the time of one request.
4. *Idle gaps.* A level under which a place is still queued or awaited (a widening, a remake, a look's verdict)
   is read by a keep-alive request every T_L less a twentieth. A level with nothing queued is dropped at once if
   no use can come; if one may come (the whole check can send a place back, L9) it is kept while the chance of
   that use times w is above the gap in lives times r, and never longer than T_L w / r after its last real use.
5. *Between jobs* the base's level is kept alive for at most T_L w / r after a hand-back.
6. *The five-minute life is the default.* The one-hour life is a setting of the person's program; it replaces the
   keep-alive reads if measurement 31 shows its dearer write below what those reads cost.
7. *Under an active limit* no new group is started and the groups in work are finished (for D144).
8. *Needed and optional.* Needed: the keep-alive reads of point 4 under queued places (each avoids a write).
   Optional, each with a switch per group: the warm requests (they buy time); keep-alive on a chance; point 5.
   *Parameters a measurement sets:* w / r and the two write weights (31); whether a capped request writes, and
   how soon a second request can read (32); t (36).

**Why.** Mechanism 1, excess is free where an unused start costs nothing more. v3 opened the genome's case (far
more starting points prepared than used, the excess what gives robustness) and drew the line this decision keeps:
free for what programs prepare, not for what is paid when written [v3's block D114, read here; its source not
opened again]. An unused level costs w times its length. Preparing a round costs the same however few places are
due once fewer than about a hundredth of the items are [account: S7-11], which is why the program-made part is
made for every node and not per job.

Mechanism 2, the life restarts at each use. "Cached prefixes expire after a period of inactivity. Each request
that hits the cache resets the timer"; "Every turn since then has read through that prefix, which kept the entry
warm"; the one-hour life "charges a higher rate for cache writes" and "costs more on short bursts of work that
never idle past five minutes"; requests outside a main conversation get "Five minutes" on a subscription unless
`subagentPromptCacheTtl` is set (`prompt-caching.md` lines 253 to 290) [opened]; for a bare completion "The TTL
comes from the user's Claude Code settings, not from the call" (`plugins_mods_api.md` line 156) [opened]. Law
[mine, from these]: a level of P tokens read every interval under the life through an idle time T costs about
(T / T_L) r P; left to lapse it costs w P at its next use; reading is the cheaper while T is under T_L w / r. A
read through a group's level also reads the levels above it, so the base's level lives while any group is worked.
Size in the kit: T_L w / r is 62 minutes at w / r = 12.5 and about ten hours at 125; a chain of 20 K kept for an
hour costs 2.5 K to 25 K in reads against 25 K for writing it again. The platform spaces its own five-minute
tasks at 4 minutes 45 seconds for this reason [account: S4b-9]. Condition: a keep-alive is itself a request and
counts against whatever rate the platform allows (measurement 33).

Mechanism 3, the interval is a ratio of prices, and what is kept after the last use. "The cost/benefit tradeoff
for keeping a 4 Kbyte page p in memory buffers is an interarrival time ... of about 100 seconds"; the period for
which history is kept "should be about twice this period" (`oneil1993-lruk`, lines 440 to 445) [opened]. The
field's number moved with its prices [account: S7-20]; the kit carries the form and computes its own. For a level
whose next use is not known [mine]: paying r P a life until the reads add up to one write, and then stopping,
never costs more than twice the best choice in hindsight; that is the bound T_L w / r in points 4 and 5. Where the
next use is known (the generation's queue), no estimate is needed: keep it if that use comes inside T_L w / r,
drop it otherwise.

Mechanism 4, admission and thrashing. "The basic assumption in memory allocation is that a program will not be
run unless there is space in memory for its working set"; look-ahead was avoided for "the strong possibility that
preloading could be futile"; "when too many working sets occupy main memory, each is displacing another's pages
... 'thrashing' ... a large number of programs stalled in the page-wait state"; "first to balance memory, then to
balance processor" (`denning1968-working-set`, lines 520 to 524, 790 to 792) [opened]. Law in the kit [account:
S7-23, law mine there]: a level stays alive by real work only while a request under it falls in every life; with
p slots and t seconds a request at most p T_L / t requests fall in one life. Size: 13 groups at p = 4 and t = 90 s,
40 at p = 4 and t = 30 s, 160 at p = 16 and t = 30 s. Past it levels lapse and are written again: the meter goes
on writes while no place lands, which is thrashing in the kit's terms. Points 3 and 7 are the field's two rules.

Mechanism 5, a share with a cut-off. Where the cost of a miss is bounded, the best split of a fixed store gives
the rare kinds nothing [account: S8b-32, opened by its carrier]. For a level the miss is one write, bounded; so a
level is not written on a chance (point 2), and the only chance paid for is the short one of point 4.

Mechanism 6, the serial step. Sending the small side to every worker is a serial step, T(p) = t_send + t_work / p
[account: S3b-17]; one costly opening is shared by all who ask within an interval [account: S3b-24]; the platform
holds its own fan-out's later starts "until the first agent's response begins", for at most 5,000 ms
(`workflows.md` line 354) [opened]. A bare completion returns only when it is complete, so the kit's program
cannot see a response begin. The warm request makes beginning and end nearly one: its output is cut at a few
tokens. Size in the kit [mine]: with the illustration of D135 (levels of 8 K and ten times 12 K) the warm requests
add r times 208 K, 2 K to 21 K tokens, about 3 % of the input side at most, and take two short steps where v3's hold
took about two request-times (60 s to 180 s at 30 s and 90 s a request). Not known, and tried by measurement 32:
whether a request cut at its cap writes the cache, on models that always think.

The one-hour life, as arithmetic on the provider's list ratios (2 against 1.25 for the two writes) [frame, Q3]:
it pays when the idle lives bridged per level exceed 0.75 / r, which is 37 minutes of gaps at r = 0.1 and about 6
hours at r = 0.01. How the plan's meter weighs the two writes is not known, so the default needs no change to
the person's settings and the other branch waits for measurement 31.

What speaks against the choice. Keep-alive requests are spending that lands nothing; under a binding budget the
optional ones go first (D144's order). Depth first makes a generation's last groups start late; D147's reserve
and D144's sharing of capacity may break it for a slow place, at the price of mechanism 4. A level written by a
warm request and then never read (its group's places all refused before starting) is a write lost; the queue
makes that rare, not impossible.

What repeats v3: excess for what programs prepare and none for lists (mechanism 1). New against v3: warm requests
in place of the hold; depth first with a count of groups in work; the keep-alive rule with its interval and its
bound; the known queue in place of any estimate; the one-hour life as a branch with its break-even.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/prompt-caching.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/workflows.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/database/oneil1993-lruk/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/database/denning1968-working-set/text.txt` ;
record: `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md` ;
the blocks S7-20 to S7-23, S7-11, S8b-32, S3b-17, S3b-24, S2-29, S4b-8, S4a-3, S4b-9 and S8a-23 as
accounts, and S6a-8, S2-10, S2-12, S4b-15, S3b-11, S8a-14 and S2-22 from their index rows: if S8b-32 is wrong
about the cut-off, a small share of levels written on a chance could pay and point 2 is too strict; if S4b-9's
4 minutes 45 seconds is wrong, the keep-alive interval is still T_L less a margin. assumption: a request that
reads a level renews every level above it, as the page's sentence on reading through a prefix says; assumption:
a keep-alive request with an output cap of a few tokens is charged its read and little else.

**Refuted if.** With reads spaced under the life the cache counts still show levels written again; or more than
about a tenth of a job's input-side charge goes on levels written a second time; or the warm requests do not
shorten the wait before a group's places start; or keep-alive reads over real jobs cost more than the writes they
avoided.

### D137. The model and the effort of every request: by kind, whichever lands a place inside the job's fault target at the least charge; the weaker first only where a failure is loud; the floors computed after the cut

**Depends on.** D125 (the fault share per place that the job's target implies; the budget); D135 (the levels each
model writes); D139 and D141 through lines L14 and L15; line L3; Q2 and Q3. It settles place 50 and feeds D144,
D145 and D153.

**Alternatives.** For the model: (a) one model for every place under a shared start (what the tree of shared text
would wish). (b) Each place on the weakest model that passes it, found by a cascade from the strongest tier down,
with a pinch (v3). (c) A table by role: planner, writer, summariser (v2; several built systems). (d) Fixed before
the job from estimates. (e) An assignment that follows what the run measures. (f) The cheap class first, raised at
a retry, the class of a kind fixed by its first results (the laboratory schedulers). (g) The cheaper tier with
several variants and a selector in place of the dearer tier once. (h) A fast weak model that acts at once and a
slow strong one that overwrites it. (i) A route fixed by kind of job. For effort: (j) the platform's default;
(k) one level for a job; (l) a level per kind of request. For the floors: (m) none (v2); (n) two cascades, each
with a pinch (v3); (o) a count per model and, where a family's limit binds, a transport rule.

**Ruled out.** (a): on the frame's numbers the levels are the small part of a place's charge and output the large
part (D135), so holding a place on a dearer model to save one write loses (mechanism 1 has the count). (n) and
(b) as v3 had them: a cached start is not used up by being read, so for text nothing cascades; and for strength a
cascade needs a supply per tier, where the plan's windows are "shared across all models" with a family limit
beside them [frame, Q2; account: S6b-1]. A pinch exists only where a family's limit binds. (c) and (i): a table is
not a measured pass share per kind of place [account: S3a-22, S3b-46], and a route that rests on this
repository's habits says nothing for another person's codebase. (h): the strong model runs for every place, so
both are always paid [account: S3a-34]. (j): the default thinking "can be tens of thousands of tokens per
request" (`costs.md` line 349) [opened]. (d) alone: estimates stacked by multiplying shares err low (mechanism 7).
Not ruled out: (g). It is D142's, and point 1 holds its place.

**Choice.** (e), (f), (l) and (o).
1. *The rule.* For every kind of request the standing store (D138) holds, per model and effort, the pass share q,
   the thinking and answer tokens and the time. The expected charge of a landed place is
   C = W_m [r (levels) + t + g (th + a)] / q, plus the looks that this model's passing work needs to stay inside
   the fault share per place (P3's formula, L14). The kind goes to the model and effort with the least C. Where
   D142 runs M attempts, q is replaced by the chance that one of M passes and the charge by M attempts. The table
   is set for a generation before its width starts, so that each model's levels are known and written once; it is
   fixed inside the generation and revised between generations and jobs from the outcomes.
2. *The weaker model first, only where a failure is loud.* A place that a program's check, a build or type check,
   or a test reaches goes first to the weaker model when its pass share there is above the ratio of the two
   charges; a place that fails is raised one model, once. A place no such look reaches is given the model whose
   passing work meets the target with the looks it has, never the weaker one for its price.
3. *A second model in a group* is allowed where the places moved save more than w times the levels that model
   has to write for them.
4. *A family's limit.* While a model family's limit is the active one (D144's reading), kinds move off that
   family in the order of least added charge per token freed, and no token of the short family goes to a kind
   that another family lands inside the target. At most (families + kinds - 1) routes carry anything.
5. *Effort is set per kind of request:* the lowest level at which C is least. Until measured: the lowest level
   for places whose change a template entry fixes, the middle one for other writing, a high one for the head, a
   low one for naming requests and for looks by a model. Where a change of effort does not keep the cache, effort
   counts with the model as part of what a level is written for.
6. *The head and an island's session* take the strongest model the plan offers at the start: a fault in the
   template costs a generation.
7. *Requests that judge relevance* (naming; any scoring of candidates) are not assumed to be the weakest model's
   work. They start on the middle model and are measured.
8. *The floors,* computed by a program for each generation after the cut. Count: the distinct text given, once,
   plus the edits and the looks' text. Charge: for each model the distinct text it reads, written once, plus the
   answers at the least thinking, plus the looks, each on the weakest model and effort that passes. Time: the
   depth times one request-time, the warm steps and one whole check. The floors take q = 1 and nu = 0; they are
   reported beside what was spent (D125), and a forecast is given as a range above the floor, never as a point.
9. *Parameters a measurement sets:* every entry of point 1 (measurements 31, 36, 40, 42); how many results fix a
   kind's row inside a job (start 25, one scheduler's number). *Optional spending, with a switch per group:* a
   stronger model or a higher effort than point 1 gives, to buy pass share while the budget is slack.

**Why.** Mechanism 1, the cache belongs to the model, and what crossing costs. "Each model has its own cache";
"With an API key or a Claude subscription, changing effort keeps the cache on Fable 5.1 and later, Opus 5.5,
Sonnet 5.5, and Haiku 5.5", and on other providers a change of effort reads everything with no hits
(`prompt-caching.md` lines 79, 97 to 99) [opened]; a bare completion runs on "The `model` you pass" and takes
`effort` as an option (`plugins_mods_api.md` lines 88, 125) [opened]. Law: a model used for a group writes that
group's levels once more. Size in the kit [mine]: levels of 20 K written for a second model cost 25 K of its
tokens. A place that costs 10 K to 26 K on the stronger of two models (D133's sizes) and moves to one that weighs
0.15 to 0.51 of it [frame, Q3] saves 4.9 K to 22 K if it passes alike, and the write costs 3.8 K to 12.8 K on the
same scale. One to three places pay for it. That is point 3, and it is why (a) falls: the two wishes of the
transfer record cross, and on these numbers strength wins wherever a kind has a handful of places in a group.

Mechanism 2, the cascade and the one condition it needs. In the field's table each interval's surplus is passed
downward and the largest shortfall added at the top; it holds for a quantity that is used up when used and moves
one way along a scale, and a pinch divides the problem in two [account: S6b-1, S6b-2, opened by their carrier;
v3 opened the same text]. On one meter with weights there is one supply and no pinch: the floor is then each
place on the tier whose weighted tokens per landed place are least, which is point 1. The plan has both forms at
once, so the cascade's rules are kept for the case they fit, a family's limit that binds (point 4): no transfer
across the pinch, and a least-cost transport plan uses at most (sources + sinks - 1) routes [account: S6b-3]. The
field's free parameter, the least approach, becomes the pass share below which a tier is not given a kind;
attempts per landed place are 1/q as area is one over the approach [account: S6b-4]. Whether a family's limit
ever binds before the shared windows on this plan is not known (measurement 31 and the plan's reading).

Mechanism 3, the cheap class first. Schedulers give a task a small class by default and a larger one at a retry
(1 GB at the first try and 4 GB "for remaining tries"; memory as the attempt number times a step); one measures
the first tasks of a category and then fixes the allocation, a new maximum counting after 25 successes [account:
S2-31, on an account only]. Law [mine there]: weak first costs c_w + (1 - q_w) c_s against c_s, so it is the
cheaper when q_w is above c_w / c_s. With the frame's weights that is a pass share above 0.15 to 0.51 for the
middle model before the strong one, and above 0.18 to 0.37 for the strong one before the strongest. Condition,
and it is the block's own: in the field a class that is too small fails loudly and the retry is safe; a weak
model can fail silently. The design changes the kit's side to meet it: weak first only where a program's look
reaches the place (point 2). If the account is wrong about the schedulers, the inequality still stands as
arithmetic.

Mechanism 4, assignment that follows the run. On one survey's worked example with estimates that turn out wrong,
a fixed plan took 34 units, a queue 30 and the adaptive rule 25; "The accuracy of task runtime estimates is known
to largely affect scheduling"; one system keeps for each resource "a score which increases with each successful
task execution and decreases with each failed attempt" [account: S2-25, opened by its carrier]. The example's
units are arbitrary and no gain is carried. Condition: kinds that repeat, inside a job or across jobs. In the
kit the table follows the outcomes between generations; inside one it is fixed, for a reason the field does not
have: a level is written per model.

Mechanism 5, a dearer resource pays only above its price ratio. Six programs on 2, 4 and 8 accelerators: the best
width ran from 2 to 8 by program, and the cost ratio is "the cost of the workflow [divided] by the xSpeedup"; one
program saved 56 % at 52-fold and another lost 629 % at 3-fold, which puts that machine's break-even near 23-fold
[account: S5b-31, opened by its carrier]. In the kit: the strongest model in place of the strong one pays for a
kind only where it cuts the charge per landed place more than 2.7 to 5.6 times [frame, Q3], through fewer tries
and fewer looks. For the head the fold is a whole generation, which is point 6.

Mechanism 6, a judging step has a threshold of strength. "smaller models ... decrease overall accuracy when used
for RCS, relative to not using a model at all. This indicated there is a comprehension threshold that must be met
for effective summarization and relevance evaluation"; the authors came "to utilize the best performing model for
the RCS operation. This differs from the intuition in prior work, which utilized a cheaper model"; and accuracy
rose significantly with the depth of the ranked list "from 1 to 10 ... and a long tail of diminishing performance
gains from 10 to 30" (`ai-paperqa2/text.txt`, lines 173 to 185, 731 to 734) [opened]. Condition: their task, the
scoring of passages against a question. v3 gave its scan to the cheapest model on an assumption; here the least
strength for such a step is measured (point 7; measurement 46 has the row).

Mechanism 7, thinking is output, and estimates err low. "Thinking tokens are billed as output tokens"; "You can't
turn off thinking on Opus 5.5, Sonnet 5.5, Haiku 5.5, or the Fable models"; "Adaptive-reasoning models ignore
nonzero budgets, so use effort levels there instead" (`costs.md` lines 349 to 353) [opened]. Size in the kit
[mine]: for a place with an answer of 2 K, thinking of 2 K against 20 K is 20 K against 110 K of output charge at
g = 5, beside an input side of 5 K to 7 K: about fourfold on the whole place. After sharing, effort is the
largest single lever on the charge. Not known: thinking tokens per level and model, and what a lower level does
to q (measurements 36 and 40). On estimates: a product of shares taken as independent "shrinks quickly", and
errors grow with every factor, "usually underestimates that can be off by several orders of magnitude" [account:
S7-24, opened by its carrier]; so the floors are bounds with q = 1 and forecasts are ranges (point 8). Targets are
set before the design they judge [account: S6b-5]; here that is after the cut and the template, when the duties
are known, as v3 had it.

What speaks against the choice. With a vote, a cheaper and specially fitted model did the dearer model's
single-attempt work on one kind of task at a hundredth of the price and could not on another [account: S5b-22];
its cheap worker was trained, which D126 excludes, so only the arrangement carries, and point 1 lets a weaker
model with M attempts win a kind where the count says so. Nothing here assumes that a stronger model passes what
a weaker one passes: q is per kind and model. Every figure of point 1 is missing today; until they exist the
table is the start values of points 5 to 7, which are a judgment and are marked so.

What repeats v3: a model by measured pass share per kind, and floors before the writing (mechanism 3's
inequality; mechanism 2). New against v3: one rule in the charge per landed place; the loud-failure condition;
the count for a second model in a group; the pinch only under a family's limit; effort per kind; judging steps
not assumed cheap; floors as bounds.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/prompt-caching.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/costs.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/ai-paperqa2/text.txt` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
the blocks S6b-1 to S6b-5, S2-31, S2-25, S5b-31, S5b-22, S4a-5, S4b-16, S4b-17, S3a-22, S3b-46, S3a-28, S3a-34,
S7-24 and S5a-48 as accounts, and S4b-7 from the frame: if S6b-1 is wrong and text or strength does cascade on
this plan, v3's two floors come back beside point 8; if the frame's weights are wrong, every threshold of this
block moves with them and its form stays; if S5b-31 is wrong, point 6 rests on the cost of a lost generation
alone. assumption: a kind of place has a pass share stable enough to choose by; assumption: the looks make a
weak model's failure loud where a program's check or a test reaches the place.

**Refuted if.** Places written by the weaker model fail their looks so often that raising them costs more than
the stronger model first; or, at equal looks, faults found after the hand-back are more frequent among places the
weaker model landed; or the pass share falls so fast with effort that the default level has the least C for most
kinds; or a kind's pass share moves so much from one generation to the next that the table chosen from it does no
better than one model for all.

### D138. The map kept true by rebuilding; a program holds the index; a standing store of separate counted entries; a stored rule acts first where its failure is loud

**Depends on.** D127 through line L6 (the map's kinds of node and edge); D131 through line L19 (accepted changes
are applied to a copy by a program); lines L7 and L22. It settles places 24, 69 and 72 to 75 and feeds D127,
D134, D137 and D150.

**Alternatives.** For the upkeep of the map and its summaries: (a) made again at once after every landing; (b)
computed on need, with a bit per node; (c) updated in place by increments; (d) changes held as a delta and merged
every k landings; (e) rebuilt from the code at an interval the drift law gives. For addressing a large store: (f)
a place-value tree walked down; (g) several independent coarse parts, with room for correction; (h) a tag that
keeps likeness; (i) an exact index held by a program. For what is remembered across jobs: (j) nothing (v1, v2);
(k) kept facts by content key and measured shares, in one sentence (v3); (l) a text of lessons that a model
summarises again; (m) two stores: the job's facts taken whole at once, and a standing store of separate entries
moved in small steps; (n) lessons under sparse tags with an adding read-out, recalled by likeness. For how an
entry grows: (o) a fixed step whose effect falls with what is held, and a discount; (p) a constant factor with a
cap. For idle time: (q) priority by counted use; (r) a mark; (s) shares by frequency; (t) the surprise signal.
For who acts on a kind of place: (u) a request always; (v) a stored rule where its measured confidence is higher.

**Ruled out.** (c) alone: a state kept up by increments drifts, and a kind of change the updater never registers
grows with the count, not with its root [account: S8b-4]. (a) inside a generation: the levels have to stay
byte-equal (L7). (f) walked by a model: a request for every level [account: S8b-8]. (h) as the main path: the one
test here was a null for one form, and where a program compares tags the sparse form retrieves worse than a
dense one [account: S8b-11]. (l): a store rewritten whole at each update is a learner with a large step and loses
old items [account: S8b-20], and a model's summary is the weakest kind of statement in a store. (n): its laws
need uncorrelated cases, which places of one codebase are not, and past its capacity a recall by likeness blends
into what was never stored [account: S8b-17, S8b-18]. (p): growth by a constant factor "quickly leads to very
suboptimal repertoire compositions", and that "persists, even if ... some global regulation caps" it [account:
S8b-33]. (j): every job would start from the start values.

**Choice.** (b) and (e) together; (i); (m) with (o); (q) and (t) by programs; (v) under a condition.
1. *Upkeep.* Inside a generation the map, the tree and the summaries are frozen. At its end a program updates the
   map for the changed files, clears the bit of every node above a change and computes those summaries again when
   they are next needed. During the whole check it also rebuilds the map from the code and compares the two. A
   difference is a fault of the updater: it is counted, and the rebuilt map is taken. No text a model wrote is
   kept up anywhere.
2. *The cached coarse page is not rewritten for a change.* Changed signatures go into L1 as a list. L0 is made
   again from the present base whenever it has to be written anyway, and otherwise when its stale share passes a
   cap (start: a quarter).
3. *Addressing.* A program holds the index, one entry per item of the map; it is never laid out in a request. A
   need is resolved by the exact name; failing that, by its coarse cues first (the kind of item, the area or
   file) and its fine cue after (a part of the name, the purpose), with exact edges ranked before any likeness;
   the top few are opened.
4. *The standing store,* one per codebase, written by programs only, as separate entries under exact keys:
   (i) figures per kind of request, model and effort: pass share, need share, thinking, answer, time, catches per
   look; (ii) counts of needs per kind of place, kind of item and distance (D134's scale); (iii) stored rules per
   kind of place and template-entry key: a rewrite a program applies, with its uses and passes; (iv) faults per
   kind of place: the class, the look that caught it, the count; (v) the read table: what every request was
   given and what its needs named. Every entry carries the content keys of the code its cases came from.
5. *Growth.* A case moves a figure by one over its count; after 20 cases by a fixed step of a twentieth. Nothing
   grows by a factor. The discount is by key and not by the clock: an entry weighs as the share of its cases
   whose content keys still exist in the base.
6. *Where a finding is written.* At once and whole into the job's kept facts (D149); into the standing store by a
   program when the job ends. The job's facts are kept until the entries they fed have 20 cases.
7. *Idle time* is spent by programs, at no tokens: the rebuild of point 1, the figures, the read table, and the
   replay of every stored rule on the present base (one that no longer reproduces its cases is retired). Going
   over by a model has a fixed budget per idle period, which is zero until a measurement shows a gain.
8. *What reaches a request.* The figures go to D134 and D137 and cost no tokens. Of the faults, the few most
   counted lines for the kind stand in the group's level, inside a fixed budget (start 300 tokens).
9. *Who acts.* A stored rule acts in place of a request for a place when the template entry's key equals the one
   the rule was made under, its pattern matches the place exactly, and a loud look reaches the place. Its output
   is a proposal and passes the same looks; where it fails, the request follows. A rule is made inside a job when
   the first landed places of a kind are instances of one rewrite: by a program that generalises the pairs of
   before and after, or by one request that writes the rewrite, taken only if a replay reproduces every pair.
   Whether a small first wave is run so that a rule exists for the rest is D143's.
10. *Parameters a measurement sets:* the steps and budgets above; the landed places before a rule is tried (start
    3); measurements 23, 28 and 60. *Optional spending:* the lines of point 8; any model work in idle time.

**Why.** Mechanism 1, a state kept up by increments, and the landmark. In the field's network the drift is
diffusive, the state is lost when it has moved half a spacing, a biased input does not average out, and the
correction has to arrive before that [account: S8b-4, opened by its carrier]. In counts [mine there]: with a
chance eps that one increment leaves the state wrong it is clean after n increments with chance (1 - eps)^n,
37 % after 100 at eps of 1 %. Condition: a landmark at hand. For state a program makes from the code the rebuild
costs no tokens, so the interval is one generation and the limit does not bind; the field's test, holding and
incrementing tried apart, is the comparison of point 1 (measurement 28 plants the changes). For the update in
place: single moments "allow simple dynamical tree updates", the forerunner that left a thicker part stale had
"a time asymmetry, which had the potential to introduce secular integration errors", and without updates "the
tree construction overhead would become dominant" (`gadget2-springel2005`, lines 478 to 481) [opened]. In the kit
a summary is a list (D134), which composes simply and can be updated exactly; nothing thicker is kept.

Mechanism 2, changes held and moved in batches. "batching messages divides the insertion cost by the batch
size", and reads pay for it, since a query must look at every level [account: S7-19, opened by its carrier]. Law
[mine there]: if each landing adds d tokens that later requests read and a rewrite costs w P, the tokens per
landing are least for a rewrite every sqrt(2 w P / (r d)) landings. Size in the kit: for a coarse page of 6 K and
60 tokens a landing that is 50 landings at w / r = 12.5 and about 160 at 125. Point 2 follows it in a simpler
form: the list rides in a level that is written every generation anyway, and the page is made again when it is
cold.

Mechanism 3, reading a compact code back needs a table as long as the range. With one read-out entry per unit of
range the compact code "does not now display an exponential advantage" [account: S8b-3, opened by its carrier].
In the kit the table is the map's index; held by a program its length costs no tokens, and laid out in a request
10,000 symbols at about 12 tokens are 120 K. A fine cue helps only after coarser ones have cut the candidates
below its repeats [account: S8b-9, on an account only]; in a top-few cut the exact signal decides over the broad
one [account: S8b-15]; several independent coarse answers single out an item, and using only a share of what
they could name leaves room to correct a wrong one: for 10,000 items and 8 answers a cue, 4.4 cues with no room
and 8.9 with half [account: S8b-1]. That is the form of a need (D133) and the order of point 3. If S8b-9 is
wrong, the order of cues loses its field and the over-report carries the load.

Mechanism 4, two stores with opposite steps, and how an entry grows. An item is taken whole at once by the fast
store and reaches the slow one by small interleaved steps; a step of 1 holds the last case only and a small step
settles on the rate [account: S8b-20]; what the slow store keeps is the spread of the cases [account: S8b-24, on
an account only]. In the model of the repertoire "each pathogen encounter leads to a fixed increment", the effect
of a hit falls with what is already held, "negative feedback ... is very important", "the precise levels of
updating do not need to be finely tuned", and a change limited to the entries that match "comes within 1%" of the
best global update [account: S8b-33, opened by its carrier]. Condition: few kinds present at a time, which is
the share of a job's places of a kind met before; not known (measurement 23). In the kit: a mean is exactly a
fixed increment whose effect falls with the count (point 5), entries are separate so an update is local, and the
field's discount by time becomes a discount by key, because a program knows exactly which code changed [mine].

Mechanism 5, the planner and the habit. "Each process proposes an action, and the action chosen for execution is
the one proposed by the process judged to be the more trustworthy of the two as determined by measures of
confidence that are maintained throughout learning. Early in learning the planning process ... is more
trustworthy ... But with continued experience, the model-free process becomes more trustworthy because planning
is prone to making mistakes" (`sutton-barto-cmu/text-ch14.txt`, lines 1475 to 1483) [opened]. A habit is blind to
a change in what is wanted: animals trained to 500 presses went on pressing for a reward made worthless, those
trained to 100 stopped [account: S8b-27]. A run that came out the same was exported as a fixed workflow "without
agentic decision-making" for high-throughput use [account: S5a-44]. In the kit: the confidence of a rule and of
a request are counts per kind (point 4); the habit's blindness is met by the first condition of point 9, the
equal key of the template's entry; and since a rule's attempt costs no tokens, it goes first wherever its
failure is loud [mine]: the expected charge is then (1 - h) C in place of C, h being the rule's share of passes.
Size, an illustration: a kind of 60 call sites, a rule after 3, h = 0.9 and C of 10 K to 26 K save 0.5 M to
1.3 M tokens and 51 request-times. The count at which rule and request cross per kind is measurement 60.

Mechanism 6, what is gone over. The count of re-runs made while still at work explained 0.554 of what was
replayed later; going over is a fixed amount that a cue moves and does not add to; a surprise is the outcome
against what was expected [account: S8b-21, S8b-25, S8b-29; S8b-22 for the mark]. The limit all four relieve is a
fixed budget. In the kit the going over is a program's and costs no tokens, so that limit binds only for work by
a model, whose budget is zero (point 7); the counted use and the surprise are kept as what ranks the lines of
point 8.

What speaks against the choice. Exact keys carry nothing over to a case that is like and not equal; that is the
price of no blends, and the store that would carry it over fails its own conditions here (the law of count: an
entry broad enough to cover like cases fires as often on cases it has no bearing on [account: S8b-30]). A rule
written by a request is program text nobody proved; a replay shows that it reproduces its cases, not that it is
right elsewhere, so it rests wholly on the looks. A language server could answer where a symbol is and whether
an edit type-checks [account: S4a-17]; whether the map uses one is D127's.

What repeats v3: content keys and measured shares per kind (one sentence there; mechanism 4). New against v3:
the rebuild as landmark with the comparison; the list in L1; the index and the order of cues; the five kinds of
entry; growth and the discount by key; programs only in idle time; the stored rule and its three conditions.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/gadget2-springel2005/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/hippocampus-cortex/sutton-barto-cmu/text-ch14.txt` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
the blocks S8b-4, S7-11, S7-19, S7-7, S8b-1, S8b-3, S8b-9, S8b-11 to S8b-15, S8b-17 to S8b-27, S8b-29, S8b-30,
S8b-33, S5a-44 and S4a-17 as accounts, and S8b-28 and S5b-14 from their index rows: if S8b-4 is wrong about
drift, the rebuild is still free and the comparison only costs program time; if S8b-33 is wrong about growth by a
factor, the mean of point 5 stands as ordinary counting; if S8b-27's account of the habit is wrong, the first
condition of point 9 is stricter than needed and nothing else changes. assumption: kinds of place recur within a
codebase often enough for an entry to reach 20 cases; assumption: the accepted edits of a mechanical kind are
instances of one rewrite that a program can apply.

**Refuted if.** The rebuilt map differs from the kept one in most generations, so that the updater is not worth
having; or needs resolved through the index open a wrong item more often than the right one; or a kind's figures
from earlier jobs forecast the next job's no better than the start values; or the outputs of stored rules fail
their looks more often than requests do, or faults found after a hand-back trace to them.

## After the decisions: the stage as a whole, and this part's weakest points

**What this stage takes and gives.** It takes the cut (places, kinds, reach, pieces), the template and the map
from P1, and the model work is sent as D133's requests. It gives every request its text (D134, D135), its model
and effort (D137), keeps the levels written and alive (D136), and keeps the map and the standing store (D138).
**Where work waits in front of it:** for the write of a level (D136 makes that two short steps); for a widening,
one wave (D134); for the levels of a second model (D137); for the rebuild of the map, which runs beside the whole
check (D138).

**Faults of this stage.** A level not cached, or written where it should be read: detected by the cache counts
of every answer; contained by the request; reported; counted per level. A view that lacks what the place needs:
detected as a need, or as a failure traced to the view; contained by the place; reported; counted as nu. A
silent miss of the view: not detected here; it reaches the looks. An invented name: detected by a program
against the map and the given text; contained by the attempt; counted. A lapse: detected by a write count where
a read was due; counted. A wrong row of the model table: detected as a pass share below the stored one; masked
by raising the place; counted. A map that drifted: detected by the comparison with the rebuilt one; contained by
the generation; counted. A stored rule that is wrong: detected by the looks only.

**Weakest points.**
1. Every number of D134 to D137 hangs on two weights nobody has measured apart (a cached read and an output token
   against fresh input) and on thinking tokens per effort level. The formulas stand; which side of each
   break-even a real job falls on is not known.
2. Whether bare completions share a cache, how many run at once, and whether a request cut at its cap writes the
   cache are read from pages or inferred, never tried. D133 and D136 stand or change on measurements 32 and 33.
3. The first rule of D134 opens widely on the argument that a second request is dear. The fall of the pass share
   with a wider view is not in that argument because nobody has measured it; if it is steep, the rule opens too
   much.
4. A worker's silent misses are invisible to this stage. nu counts only the needs a worker knew it had.
5. The stored rule of D138 is this part's largest claim on throughput and its least supported: its field is one
   textbook passage and one exported workflow, and its safety is the looks.
6. Of the sources behind 115 blocks this session opened fifteen texts at chosen lines; the rest stand as
   accounts, each named with what changes if it is wrong.
