# The kit's requests: one request's own time, what it is given, how many are served at once. A reasoned hypothesis from the field of model serving and flow control (11 December 2026)

> **Read with `research-tree/build/KIT-CURRENT-FACTS.md` (note added 11 December 2026).** The figures in this file were worked out before the teammate's raw logs were measured, and were not computed again. Measured since on kit v3: the second model's look takes 5.7 s at the median and 7.6 s at the mean, not the fitted 33 s; a wave's own time is 84 s, not 29 s; each failed round failed on one place left without an accepted change, whose old text no longer built against the plan; accepted places always fitted (0 misfits in 1,005). Where this file and that one differ, that one is the later.

Written by session bd2f9cc4 (field session F5, kind analyse, Fable) on the brief
`research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`. The owner's words are in that file's section 1 and
outrank this file.

**Standing. On paper. No model was called, no pipeline built or run, nothing installed, and he has not passed it.**
Every number is marked: [m] measured by the teammate's build and report; [fit] fitted by the formula's session; [c]
computed by a program of this session; [quoted] from the provider's public pages as fetched on 11 December 2026;
[assumed]; [mine] this session's reasoning. A figure of the formula is an estimate, not a test.

Not reached by a graph of thoughts: one session read the teaching material and the provider's pages itself, wrote the mechanisms, derived the decisions in the order of section 4 and computed the gain with one program on the repaired formula; no separate thoughts were generated or scored.

The notes behind every decision: `docs/program/learning/MECHANISMS-MODEL-SERVING.md` ("the notes", with entry
numbers). Program and output: `kit-sandbox/scripts/v2/formula/fields/F5/f5-requests.mjs`,
`runs2/formula/fields/F5/f5-requests.md`.

## 1. The bottleneck

Every write and every look is one model request. The formula holds three things about it: the seconds of a write
(7.2 at the median, 13.8 at the 90th [m]) and of a look (30 s [fit, a remainder]); the tokens (32 to 38 K a place,
2.1 M fixed a job [fit]); and the assumption that 50 requests in flight are served as 50, each as fast as one alone
(never measured).

## 2. The answer in short

1. **A write's or a look's own time is not where the kit's time is.** A request's time is its start, its wait, the
   reading of what is new, and its output at so much a token (notes 1.2). The build started a new process for every
   request: 1.4 s at one at once, 4.6 s at 16, 5.9 s at 32 [m]. One sender that stays up removes that. By the formula
   it is worth little on the baseline cells (0.54, 1.35, 2.49, 2.00 become 0.55, 1.37, 2.61, 2.03 at 50 lanes and 16
   slots, 3,000 places [c]) and 2 to 6 minutes on jobs of one to six hours, because lanes absorb short requests.
2. **One request is different: the plan request.** It is a single long answer on every job's path (10, 18 and 32
   minutes of plan requests before the first place at 350, 1,000 and 3,000 places [fit]) and its time is its output.
   The provider sells the same model at "up to 2.5x higher output tokens per second" [quoted]. At twice the rate the
   cells become 0.73, 1.77, 3.58, 2.60 [c], and 11 to 49 minutes come off jobs of one to six hours (30 and 101 on
   one and six hours of like places). That request then costs twice its tokens and, under a subscription, is billed outside the plan
   [quoted]. The plan request is field F4's term: this is what serving adds to it, and the joining session settles it.
3. **Fifty lanes are fifty only on three conditions, none of them free.** (a) No process a request: at 50 at once the
   built client is worth about 40 lanes, about 31 once the look is short [c from m]. (b) The shared beginning of every
   request is read from the provider's cache: the published limits count only what is not read from it, so the same
   limit allows 64 to 77 lanes with the cache and 8 to 9 without [c from quoted]. (c) The width is reached by a ramp
   and kept by feedback: the provider refuses a sharp rise even under its limits [quoted]. So the lanes are a window
   that the kit sets from the provider's answers, with a ceiling computed from the published limits; not the number
   50.
4. **What a request is given stays as it is.** The view held (14 of 810 places asked for more [m]). What changes is
   where the cache's mark sits: at the end of the shared part, not on the place's own text; that is 11 % of a
   request's weighed tokens [c]. Counted tokens do not fall by anything this field can promise.
5. **With F1, F2 and F3 in place** (3,000 places, 50 lanes, 4 slots): 0.84, 2.19, 3.50, 3.32 become 0.88, 2.27, 3.65,
   3.43 with the sender and the scan, and 1.27, 3.19, 5.22, 4.85 with the plan request at twice the rate [c]. After
   them the lanes and the four slots are level, and the plan requests are the largest single piece of the kit's time.
6. **Not known.** How many requests the provider serves at once for one account under a plan, and the size of a
   plan's windows (not published); what a look's own time is; how a request's output divides into thinking and
   answer; whether a long shared part slows the writing. Section 10 says how each is measured; none needs the
   pipeline.

## 3. The field, and the classical problems

The brief's pointer (serving systems for large models as the caller sees them) held. The reading added one field:
congestion control, the part of networking that asks how a sender finds and keeps to a capacity nobody tells it. The
bottleneck is two classical problems. First, a service time taken apart: a visit's seconds are a sum of parts with
different laws, and a remedy belongs to one part (notes 1.1, 1.2). Second, flow control by feedback against a shared
server behind token buckets: how much may be outstanding at once, found by loading and by reading refusals (notes 4.1,
5.1 to 5.5), with the sender's own overload rules (notes 6.2 to 6.5).

## 4. The graph of decisions, and the decisions

D224 (the request taken apart) decides D225 (the sender), D226 (what is given, and the cache), D227 (the output) and
D228 (the model for a piece). D227 and D228 decide D229 (output bought faster). D224 and D225 decide D230 (requests
of a few output tokens). D225 and D226 decide D231 (the lanes as a window) and D232 (the ceiling: buckets, windows,
the cache as capacity). All decide D233 (the terms, the gain, what is measured). The numbers continue the kit's own.

### D224. One request's time is a sum of four parts, and each change is made to one part

**Depends on.** The brief's sizes; her platform facts 2 and 4 and her unit stage; notes 1.1, 1.2.

**Alternatives.** (a) One number a kind of request (the formula's t_w and t_r). (b) A curve fitted to total time
against tokens. (c) The sum: the client's start, the wait for admission, the reading of what is not held from an
earlier request, the output tokens times the time of one token; each part measured where it arises.

**Ruled out.** (a): two requests of one total can need opposite remedies (notes 1.2); the 30 s of a look is a
remainder of a fit, not a time. (b): no per-request log exists; a fit to nothing.

**Choice.** (c). What the record gives for the parts [m unless said]: a request with a 4-token answer through the
built client at one at once: start 1.4 s, answer 2.8 s; at 16 at once 4.6 and 6.4 s; at 32, 5.9 and 8.1 s. A write:
7.2 s median, the same on three models (6.95, 7.50, 7.17 s). A write on the chain job: about 24,000 tokens read from
the cache, 3,500 not, 520 output [c from her note 39]. So a write is about 2.8 s of fixed part and 4.4 s for its
output, about 8.5 ms a token [c, the split assumed].

**Why.** Reading is parallel and writing is one token at a time (notes 1.1); the first token waits on the reading,
the rest on the output. The parts are owned by different things: the start by the person's machine, the wait by the
limits, the reading by the cache, the token time by the provider's load, which the caller does not set (notes 1.4).
The law says what the missing log will show for the look: a request that reads about what a write reads and answers
"none" or one sentence takes 3 to 5.5 s here unless it thinks long; 30 s would be about 3,200 output tokens of
thinking, or it is not the look's own time [c, mine]. How the 7.2 s were obtained (at what number at once) is not in
her report, and a number is only as good as the knowledge of how it was obtained (D 1.1).

**Rests on.** record: `docs/program/learning/MECHANISMS-MODEL-SERVING.md` ; D 1.1 ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F5/f5-requests.md` ;
assumption: the 2.8 s of a 4-token request is the fixed part of a write as well (the write reads about ten times as
much, nearly all of it from the cache).

**Refuted if.** With the four parts logged for each request, their sum misses the request's time by more than a
tenth; or a write's time does not move with its output tokens (a correlation under 0.5 over 200 writes).

### D225. One sender that stays up; no process for a request

**Depends on.** D224; her fact 4; her note 51; the final design's part 8 (the port); notes 6.5, 4.6.

**Alternatives.** (a) A command-line process a request (as built). (b) The same in the bare mode. (c) Workers inside
one host session (workflow agents). (d) One long-lived sender that holds its connections and sends every request of
the job: the final design's port.

**Ruled out.** (a): its start is load on the person's machine that grows with the number at once, 1.12 s for each
doubling [c from m]; at 50 at once it would be about 6.4 s [fit beyond 32], which makes 50 lanes worth about 40, and
about 31 once looks are as short as writes [c]. (b): quoted as starting faster, by how much is not stated, and it
"doesn't use your subscription login" [quoted]. (c): a default of 16 at once, "fewer when Claude Code has fewer
CPUs" [quoted], and each agent is still a session with its own beginning.

**Choice.** (d). Every request of a job goes through one process that is started once. Where the platform allows
only (a) or (c), the start is measured at the width in use and counted in the request's time, and the width is the
one at which lanes times one request's time at one at once, over its time at that width, stops rising.

**Why.** "The cost of a fast rate of churn of connections" is negligible when small and an overload when a batch job
starts many clients at once; the remedy named is one proxy in front that holds few connections (notes 6.5). The
formula's one assumption is that a visit's time does not depend on how many run (performance notes 2.1); fact 4
shows the built client breaks it on the person's own machine before any provider limit is met.

**Rests on.** record: `docs/program/learning/MECHANISMS-MODEL-SERVING.md` ;
record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ; record: `harness-kit-final/ARCHITECTURE.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F5/f5-requests.md` ;
assumption: a request through a sender that is already up has a start near zero; assumption: the measured write held
the start at one at once (1.4 s), the least the record supports; if it held the start at 16 at once the term is
4.6 s.

**Refuted if.** A process a request shows the same request time at 4 and at 50 at once on a quiet machine; or the
long-lived sender's own share of a request is above 0.5 s.

### D226. What a request is given: the view kept, the shared part first and exact, the mark at its end

**Depends on.** D224; the final design's part 7; her fact 1, her notes 15, 23 and 39; notes 2.1 to 2.3.

**Alternatives.** (a) A smaller view, to cut tokens. (b) Several places in one request, sharing one beginning.
(c) The view as designed (the price rule of part 7), and the provider's cache used by its stated rules.

**Ruled out.** (a): the splitting held with this view (14 of 810 places asked for more [m]); the shared part weighs
1,200 of a request's 7,300 fresh-input tokens when it is read from the cache [c from quoted prices], and it is the
part the one measured strength of the split rests on. (b): k places in one request take the fixed part once and the
writing k times (notes 3.3); lane seconds a place fall by at most the fixed part, which D225 removes at its cause;
the request that the chain and the tail wait for becomes k times longer; and one place a request is the only form
measured. It stays where the final design has it: tiny places, when the meter is the limit.

**Choice.** (c), with these rules from the provider's pages [quoted]: the shared levels first, most shared first,
byte for byte the same; the cache's mark on the last shared block and never on the place's own text (as built about
3,500 tokens a request were written to the cache for nobody to read [c]); each level warmed by one request with a
zero output limit before its places are sent, and the places sent when that request has answered; a level kept alive
by its own traffic (a read renews five minutes at no charge) and by the one-hour life where gaps are longer; one
speed, one effort and one thinking setting for a level, since a change of any makes a new entry.

**Why.** A cache "only becomes available after the first response starts", writes happen only at the mark, and a hit
needs an identical prefix (notes 2.2): the three faults the build met (notes 15 and 23 of her build, fact 1) are
these three rules. Moving the mark takes a request from 8,175 to 7,300 weighed tokens, 11 % [c]; counted tokens stay
at about 28,000.

**Rests on.** record: `docs/program/learning/MECHANISMS-MODEL-SERVING.md` ; record: `harness-kit-final/ARCHITECTURE.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F5/provider-docs/prompt-caching.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F5/f5-requests.md` ;
assumption: the token shape of a request on one job (24,000, 3,500, 520) is typical; count first: tokens read,
written and output for each request of a run, which the plan's logging already asks for.

**Refuted if.** With the mark at the end of the shared part, the share of input tokens read from the cache over a
job is under 80 %; or a job with half the shared part has no more places asking for text and no more tries.

### D227. The output: only the change is written; effort is set by demand for a landed place, never by the shortest request

**Depends on.** D224; the final design's part 9 (the answer's form); her unit stage; notes 1.3, 7.1, 7.4.

**Alternatives.** (a) The lowest effort and a low output limit everywhere. (b) The model's default everywhere.
(c) The answer holds change blocks and nothing else; for each kind of request the effort is the one at which
visits times (request seconds, plus check seconds times lanes over slots when slots bind) is least, measured on the
same places.

**Ruled out.** (a): a low limit cuts an answer off, and one that covers thinking can leave no answer at all (notes
1.3); a try that fails costs a write, a check and a look, so a shorter request that lands less often is a heavier
demand (notes 7.4). (b): a default is a decision and needs its reason; no measurement of effort exists for this use.

**Choice.** (c). Until it is measured, the effort stays as built and no gain is claimed. For the look the measure is
its catch share on the planted faults that field F2 keeps as a meter: the lowest effort whose catch share stays
inside that meter's interval.

**Why.** The time of an answer is its tokens (notes 1.1); "inspect what the model generates: visible text, reasoning"
(notes 1.3). The provider's own order: first a form that works, then latency (notes 1.3). The provider names effort
the "main control for thinking depth, latency, and cost" (notes 7.1), so it is the setting to measure; a fit is
refuted by data and never proved by it (D 4.2).

**Rests on.** record: `docs/program/learning/MECHANISMS-MODEL-SERVING.md` ; D 4.2 ;
record: `docs/program/hypotheses/KIT-FIELD-2-LOOK-HYPOTHESIS-2026-12-11.md` ;
assumption: thinking is the larger part of a look's output as built; count first: output tokens of writes and looks
with thinking counted apart.

**Refuted if.** Writes at one effort lower land as often on the same 200 places (then the lower effort is taken); or
the log shows writes and looks with no thinking tokens (then this decision has nothing to set).

### D228. The model for a piece: by seconds for a landed place, not by the speed of one request

**Depends on.** D224; D227; her unit stage; notes 7.1, 7.3, 7.4.

**Alternatives.** (a) The model the provider calls fastest, for every piece. (b) The strongest. (c) The model whose
request seconds over its landed share are least, from a table measured for each kind of piece.

**Ruled out.** (a): on 105 places the three models took the same time a request (6.95, 7.50, 7.17 s) and landed
0.64, 0.77 and 0.81: 10.9, 9.7 and 8.9 s for a landed place [m, c]; "fastest" bought nothing and cost tries.
(b): no measured gain in landing, and a heavier weight on the meter.

**Choice.** (c). Today that is the middle model for writes. The table is made again when a model changes.

**Why.** Demand is visits times service (performance notes 1.2). "Keep the fastest configuration that meets your
quality target, including on difficult cases" (notes 7.3). The equal times also say that a write's time here is not
mostly the model's token rate, which agrees with D224's fixed part.

**Rests on.** record: `docs/program/learning/MECHANISMS-MODEL-SERVING.md` ;
record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F5/f5-requests.md` ;
assumption: one codebase and one language; the order of the models may differ elsewhere.

**Refuted if.** On another codebase the model called fastest has the least seconds for a landed place by more than
the spread between two runs.

### D229. Output bought faster only where a request is long and alone on the job's path: the plan request

**Depends on.** D224; D228; the formula's front; notes 7.2.

**Alternatives.** (a) Fast output for every request. (b) For none. (c) For the plan request and its later
amendments. (d) For the places of the longest chain.

**Ruled out.** (a): writes run on a model that has no fast output; fast and standard requests share no cache entry
and no rate limit, so every level would be held twice (notes 7.2); and lanes already absorb short requests (the
formula moves 0.04 per cent for one per cent of a write's time). (b): it leaves 10 to 32 minutes of a single
request on the path of every job from 350 to 3,000 places [fit]. (d): the chain is short after F2 (the look off the
path) and its places are short requests.

**Choice.** (c). The plan request, and each later round's, is sent at the fast output setting where the head's model
has it (Fable 5.2 and Opus 5.5 have [quoted]). Its time is divided by a factor taken as 2 [assumed; the provider says
"up to 2.5x" for output tokens a second and nothing for the first token]. Its tokens are priced at twice the
standard rate [quoted]; under a subscription they are billed to usage credits, outside the plan's included usage
[quoted]. This changes a term of field F4, which may shorten or split the plan request itself; the two multiply only
on what F4 leaves as one answer.

**Why.** On the one job with counts, three plan tries took 1,053 s and about 50,000 output tokens [m, her note 23,
two runs of the same job]: about 21 ms a token, so a try is nearly all output [c]. Fast output acts on exactly that
part (notes 7.2). A request that is serial on the path is worth its whole time to the job, where a lane's request is
worth its time over the lanes.

**Rests on.** record: `docs/program/learning/MECHANISMS-MODEL-SERVING.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F5/provider-docs/fast-mode.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F5/f5-requests.md` ;
assumption: a factor of 2 on the plan request's whole time; assumption: the plan's quality is unchanged, which the
provider states and nothing here measures.

**Refuted if.** Measured on the same job, the plan request at fast output takes more than three quarters of its
standard time; or more than a third of a plan try's time is not output.

### D230. Requests whose answer is a few tokens: sent through the same sender with no barrier, and packed only if a count allows it

**Depends on.** D224; D225; her fact 4; the scan as built (187 requests on the job of 352 places); notes 1.3, 3.3.

**Alternatives.** (a) As built: waves of processes with a barrier. (b) The same requests through the long-lived
sender, all in flight under D231's window. (c) Several of the scan's questions in one request.

**Ruled out.** (a): a request of 4 output tokens took 6.4 s at 16 at once, of which 4.6 s was the process's start
[m]; twelve such waves are about 76 of that scan's 112 s [c, the width assumed].

**Choice.** (b) now: the scan goes from 145 s to about 61 s [assumed: its programs kept, 187 requests of about 1.8 s
at 50 in flight with a ramp]. (c) is the form the law favours for requests that are all fixed part (notes 3.3) and
would also cut the job's fixed 2.1 M counted tokens, most of which are the scan's shared part read 187 times; it is
taken only if a count shows the packed answers agree with the single ones.

**Why.** "Each sequential model or tool call adds another wait. Combine steps when one request has all the
information it needs" (notes 1.3); a yes or no is nearly all start and reading. But what a packed answer does to
each question's verdict is not in the material, so it is counted first.

**Rests on.** record: `docs/program/learning/MECHANISMS-MODEL-SERVING.md` ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
assumption: the scan ran 16 requests at once in waves; count first: on the candidates of eight jobs, the verdicts of
ten questions in one request against one question a request.

**Refuted if.** The scan through the long-lived sender still takes more than 100 s on a job of 350 places; or packed
verdicts differ from single ones on more than 2 % of candidates.

### D231. The lanes are a window set by the provider's answers: a ramp, halving on a refusal, one layer that retries, a time limit that is computed

**Depends on.** D225; D226; the final design's part 8 (admission, the reserve); notes 4.2, 4.3, 5.1 to 5.5, 6.2 to 6.4.

**Alternatives.** (a) A fixed number (50). (b) The largest number a test once passed. (c) A reservation.
(d) A window: the most requests outstanding, started small, doubled each request-time while every answer comes and
the request time does not rise, halved at a refusal, then raised by one each request-time; a refusal's stated wait
obeyed; a new request sent when an answer arrives.

**Ruled out.** (a) and (b): the capacity is the provider's at that moment, "not guaranteed minimums" [quoted], shared
with the person's other sessions; and a sharp rise is itself refused: "a burst of requests within a few seconds can
also count as a sharp increase" [quoted]. (c): the provider's paid commitment is no longer sold and does not cover the
current models [quoted].

**Choice.** (d), with four rules. The ceiling of the window is D232's computed number. Refusals are retried by one
layer only: the sender (the client library's own two retries are switched off or counted), at most three attempts a
request and one request in ten, with a random wait that doubles. A refusal for rate is a carrier's failure and never
a try of the place. A request's time limit D is the largest for which h D / (h D + (1 - h) t) stays under the share
of lanes the job may lose, with h the measured share of requests that hang: at ten medians (72 s) and h = 1 % that
is 8 % of the lanes; at 600 s it is 43 % [c].

**Why.** A best-effort service implies feedback and puts the burden on the sender (notes 5.1). Halving fast and
adding slowly is the stable form because what is refused is sent again (notes 5.3); doubling from a small start is
the answer to an unknown capacity and costs up to half a window of refusals when the limit is found (notes 5.4),
which the provider's stated ramp and its headers (what remains, when it refills) make smaller than in a network.
Retries at two layers multiply (notes 6.3). A limit far above the mean lets a few hung requests hold most lanes
(notes 6.4); the build saw requests of 57 to 92 s beside a median of 7 [m].

**Rests on.** record: `docs/program/learning/MECHANISMS-MODEL-SERVING.md` ; record: `harness-kit-final/ARCHITECTURE.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F5/provider-docs/api-rate-limits.md` ;
assumption: under a plan the refusals carry the same kind of message as on the provider's pay-as-you-go service;
count first: the share of requests that pass ten medians, from the per-request log.

**Refuted if.** Sent as one burst at the full width on a cold account, no request is refused and none slows, at 50
in flight for two minutes (then a fixed number does as well); or the window oscillates so that its mean is under
three quarters of the largest width the service holds.

### D232. The ceiling of the window is computed from every bucket, in weighed tokens; the cache is counted as capacity; a job is checked against its window before it starts

**Depends on.** D226; D231; the record's a1 series on the plan's windows; notes 2.3, 4.1, 4.4, 4.5, 6.1.

**Alternatives.** (a) Count requests. (b) Take the dearest single limit. (c) For each limit R a minute on a quantity
of which a request uses q: lanes = R t / (60 q); the ceiling is the least over all limits, with q read from the
requests as they are (tokens not read from the cache, output tokens); and over the job, its weighed tokens against
each window that resets.

**Ruled out.** (a): "different queries can have vastly different resource requirements" (notes 6.1); the provider's
limits are in tokens. (b): the record's own ruling is fit in every bucket (a1-0403).

**Choice.** (c). For the write request as built on the provider's published limits for the middle model [c from
quoted]: 64 to 77 lanes at the first paid tier, 161 to 194 at the second, 323 to 389 at the third, each bound by
input tokens not read from the cache; with the shared part not read: 8 to 9, 20 to 24, 41 to 49. So a cold or
broken cache is not a slower job but a job at a sixth of its lanes; a level whose first answers show no cache read
stops the opening of its group. Under a plan no rate is published; the documented local limit is 16 agents at once
by default, settable to 256 [quoted], and the window's size is not published: until it is measured the ceiling is
the largest width at which D231's window has held, and the job's estimated weighed tokens (the fixed part plus
places times a place's requests) are set against what is left of the window before the first request; a job that
does not fit is told so with the reset time, as the final design's meter already does at a line.

**Why.** A bucket passes at most its depth plus its rate times the time (notes 4.1), so lanes beyond R t / (60 q) buy
nothing (notes 4.5); a plan's window is a bucket with no rate between resets (notes 4.4), so over one window the
kit's speed-up is capped by the tokens, not the lanes. "A service using a capacity cache cannot sustain its expected
load under an empty cache" (notes 2.3).

**Rests on.** record: `docs/program/learning/MECHANISMS-MODEL-SERVING.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F5/provider-docs/api-rate-limits.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F5/f5-requests.md` ;
assumption: a plan's limits behave as buckets of weighed tokens; count first: the size of the five-hour and weekly
windows in weighed tokens (the record's open measurement a1-0501; her blocker on the meter).

**Refuted if.** Held for two minutes or more with the cache read, the service refuses at a width well under the
computed ceiling for the account's tier; or with the cache not read it serves the full width.

### D233. The terms, the gain, and what is measured first

**Depends on.** D224 to D232; the repaired formula; the brief's cells; the plan's stages C4 to C6.

**Alternatives.** (a) Claim the lanes above 50 that the published limits allow. (b) Change only what a measured or
quoted fact supports, show each term apart, and show the lanes as a risk, not a gain.

**Ruled out.** (a): the formula's own run shows lanes above 50 add nothing on three kinds of four while the slots
bind, and under a plan the ceiling is unknown.

**Choice.** (b). Terms, from what to what: t_w 8.18 to 6.78 s mean and t_r less 1.4 s [m for the 1.4 s; assumed that
it is the part removed]; the scan 145 to 61 s [assumed]; the plan request's time halved [assumed on a quoted "up to
2.5x"; F4's term]; p unchanged at the lanes set, with a computed ceiling and the three conditions of D225, D226 and
D231; tokens a place counted unchanged, weighed 11 % less a request [c]. The cells and the minutes are in section 8.
The first measurement is the plan's C6, changed as section 10 says.

**Why.** Only the bottleneck moves the heavy-load line (performance notes 2.3): a write's seconds are not it, the
plan request is on every path, and the lanes are it only below the width the slots can feed. The textbook's rule for
a capacity is to load it until it gives, gradually and at once, since "it's very hard to predict exactly which
resource will be exhausted" (notes 6.6).

**Rests on.** record: `research-tree/build/units/formula-paper/REPAIR.md` ;
record: `research-tree/build/FORMULA-PAPER-PLAN.md` ;
record: `docs/program/learning/MECHANISMS-MODEL-SERVING.md` ;
record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F5/f5-requests.md`

**Refuted if.** With the requests logged part by part, the start is under 0.5 s of a write at the width in use (then
D225's term is nothing); or C6 as changed shows 50 in flight served as 50 from a burst with a process a request.

## 5. Consistency across the decisions

- D224's parts are each changed once: the start by D225 and D230, the wait by D231 and D232, the reading by D226,
  the output by D227 and D229. D228 chooses among whole requests and changes no part.
- D226 keeps what D227 and D228 need: one speed, one effort and one model for a level, or the level's cache is
  written again. D229's fast plan request has its own entries and shares none with the places, which run at
  standard speed; nothing is held twice.
- D231's window and D232's ceiling do not conflict: the ceiling is the top of the window where limits are published,
  and the window finds the top where they are not. D225 comes before both: with a process a request the window would
  find the person's machine, not the provider.
- D230's packing and D226's refusal to pack places follow one law (notes 3.3): pack where the output is a few
  tokens, not where the output is the work.
- With the other fields. The look's time is shared with F2: F2 sets its form, this file takes the start off whatever
  it is and says what it should cost (D224), and D227 tunes its effort on F2's planted faults. With this file's
  term the lane seconds a place after F2 fall from 17 to 21 to 14 to 17, and the slots F1 leaves (four) then feed 42
  to 49 lanes [c]: at 50 lanes and 4 slots the two are level, and a wider window needs more slots from F1. A refusal
  for rate is no try of a place (F3's classes). The plan request, the scan's waves, the second start for a slow
  request and the order of sending are F4's; this file changes the plan request's rate (D229), the scan's waves
  (D230) and how many may be outstanding (D231), and nothing of the order.
- The final design already has the port, the levels, the warm request, the keep-alive and admission by "the
  platform's count". This file adds the laws under them: the parts of a request and what the look should cost
  (D224), the mark's place and the zero-output warm request (D226), the rule for effort and model by demand (D227,
  D228), fast output for the one long serial request (D229), the window with a ramp where the design had a count
  (D231), and the cache counted as capacity with the ceiling computed from the buckets (D232).

## 6. The rule in the pipeline's own terms

1. One sender is started with the job and sends every request: scan, plan, warm, write, look.
2. Each level of shared text is registered byte for byte; the cache's mark is its last block. One request with a
   zero output limit warms a level; its places wait for that answer. A level whose first answers report no tokens
   read from the cache is stopped and merged into the next, and its group is not opened.
3. The window starts at 4, doubles each request-time while every answer arrives and the median request time stays
   within a quarter of its first value, halves at a refusal and waits the stated seconds, then rises by one each
   request-time. Its ceiling: the least over the limits of the limit a minute times a request's seconds over 60 times
   what a request uses, from the requests of the last two minutes; under a plan, the largest width that has held.
4. A request that passes its time limit (start: ten medians of its kind) is closed and sent again by the sender, at
   most three attempts, and never counted as a try of its place.
5. The plan request and each amendment go at the fast output setting; everything else at standard speed.
6. Before the first request the job's weighed tokens are set against what is left of every window; the person is
   told once if it does not fit.
7. Effort and model for each kind of request come from a table of seconds for a landed place; a row changes only on
   a measurement on the same places.

## 7. The floor

- **A request's time.** Not under the reading of its own new part plus its output tokens at the provider's token
  time, which the caller cannot set (notes 1.1, 1.4). Through the built client a request with almost no output took
  1.2 to 1.4 s beyond its start at one at once [m]: with about 520 output tokens a write is about 5.8 s at standard
  speed [c, the split assumed]. Fewer output tokens is the only lever left, and it is the writer's work.
- **The plan request.** Its output tokens over the output rate; the provider offers at most 2.5 times [quoted].
- **Tokens.** A place cannot be given less than its writing needs. Weighed, a request cannot go under its own part
  plus its output plus a twentieth of the shared part: 7,300 as built [c]. Counted, not under the shared part read
  once for each request.
- **Lanes.** Not above the least bucket (64 to 77 at the first paid tier for this request [c from quoted]); under a
  plan not above what one window holds between resets. Neither is this field's to raise.

## 8. The gain through the formula

Made by `f5-requests.mjs`: the repaired formula's own band, 1,500 draws a cell, every scenario on the same draws.
With every change off it returns formula-v2's cells exactly and the brief's cells (0.24, 0.58, 1.33, 0.81; 0.54, 1.35,
2.49, 2.00; 1.32, 3.05, 6.48, 4.18). All figures are estimates. Kinds: like places, linked, need thought with quick
checks, need thought with slow checks. "Sender and scan": D225 and D230. "Plan fast": also D229.

**The baseline cells, only this field's terms changed** (speed-up, median (10th to 90th)) [c].

| lanes/slots | places | baseline | sender and scan | + plan fast |
|---|---|---|---|---|
| 16/4 | 350 | 0.23, 0.49, 1.00, 0.68 | 0.24, 0.50, 1.09, 0.70 | 0.28, 0.58, 1.35, 0.80 |
| 16/4 | 1,000 | 0.23, 0.53, 1.15, 0.75 | 0.23, 0.54, 1.23, 0.76 | 0.27, 0.61, 1.50, 0.85 |
| 16/4 | 3,000 | 0.24, 0.58, 1.33, 0.81 | 0.25 (0.18 to 0.35), 0.58 (0.42 to 0.83), 1.42 (0.97 to 2.18), 0.82 (0.59 to 1.17) | 0.28 (0.20 to 0.39), 0.64 (0.46 to 0.91), 1.69 (1.13 to 2.58), 0.89 (0.64 to 1.27) |
| 50/16 | 350 | 0.37, 0.80, 1.40, 1.23 | 0.39, 0.85, 1.52, 1.30 | 0.54, 1.11, 2.11, 1.73 |
| 50/16 | 1,000 | 0.44, 1.05, 1.90, 1.60 | 0.45, 1.08, 2.01, 1.64 | 0.62, 1.42, 2.82, 2.16 |
| 50/16 | 3,000 | 0.54, 1.35, 2.49, 2.00 | 0.55 (0.38 to 0.81), 1.37 (0.94 to 2.06), 2.61 (1.71 to 4.07), 2.03 (1.39 to 3.03) | 0.73 (0.52 to 1.06), 1.77 (1.25 to 2.60), 3.58 (2.41 to 5.50), 2.60 (1.83 to 3.77) |

With the front and the extra rounds out at 50/16 and 3,000 places: 1.32, 3.05, 6.48, 4.18 become 1.34, 3.06, 7.09,
4.18 with the sender (8.93 on the third kind if the measured write held the start at 16 at once). The 10th to 90th
of every cell at 350 and 1,000 places is in the program's output.

**Minutes on a job that takes the plain session one hour and one that takes six** (the kit's median minutes; minutes
off, median (10th to 90th) of paired draws) [c].

| kind, job | lanes/slots | kit, baseline | sender and scan: minutes off | + plan fast: kit | minutes off |
|---|---|---|---|---|---|
| like, 1 h (2,300 places) | 50/16 | 113 | 2.0 | 83 | 30 (20 to 48) |
| like, 6 h (14,300) | 50/16 | 492 | 2.0 | 392 | 101 (64 to 158) |
| linked, 1 h (822) | 50/16 | 62 | 1.9 | 45 | 16 (11 to 24) |
| linked, 6 h (5,108) | 50/16 | 231 | 2.0 | 182 | 49 (31 to 80) |
| thought, quick, 1 h (493) | 16/4 | 57 | 4.0 | 43 | 14 (10 to 21) |
| thought, quick, 6 h (3,065) | 16/4 | 253 | 16 (15 to 18) | 201 | 50 (37 to 72) |
| thought, quick, 1 h | 50/16 | 37 | 2.4 | 25 | 12 (8 to 18) |
| thought, quick, 6 h | 50/16 | 135 | 6.3 | 94 | 41 (27 to 62) |
| thought, slow, 1 h | 50/16 | 43 | 1.7 | 32 | 11 (7 to 18) |
| thought, slow, 6 h | 50/16 | 165 | 1.7 | 129 | 36 (23 to 58) |

Against the session at 50/16 the six-hour jobs go from 136 minutes lost to 37 lost (like places), and from 122, 207
and 177 saved to 173, 248 and 213 saved, with all three terms.

**The second line: the changed terms of F1, F2 and F3 in place** (F1's fast check and tests once; F2's look beside
the path, as the check of a witness, about one a place; F3's last alternate at three places in four; joined as this
session reads their files, which the joining session settles; my copies come within 4 % of each field's own cells)
[c].

| lanes/slots | places | baseline | F1 + F2 + F3 | + sender and scan | + plan fast |
|---|---|---|---|---|---|
| 50/4 | 350 | 0.22, 0.46, 1.36, 0.65 | 0.50, 1.12, 1.79, 1.68 | 0.55, 1.23, 1.96, 1.83 | 0.75, 1.66, 2.70, 2.45 |
| 50/4 | 1,000 | 0.23, 0.53, 1.89, 0.75 | 0.63, 1.59, 2.58, 2.43 | 0.67, 1.67, 2.73, 2.55 | 0.97, 2.36, 3.93, 3.60 |
| 50/4 | 3,000 | 0.25, 0.58, 2.47, 0.82 | 0.84, 2.19, 3.50, 3.32 | 0.88 (0.56 to 1.37), 2.27 (1.44 to 3.57), 3.65 (2.32 to 5.72), 3.43 (2.19 to 5.47) | 1.27 (0.83 to 1.96), 3.19 (2.08 to 4.99), 5.22 (3.37 to 8.01), 4.85 (3.09 to 7.55) |
| 50/16 | 3,000 | 0.54, 1.35, 2.49, 2.00 | 0.91, 2.39, 3.79, 3.69 | 0.96, 2.53, 4.03, 3.93 | 1.46 (0.98 to 2.16), 3.74 (2.49 to 5.53), 6.01 (3.99 to 8.91), 5.78 (3.85 to 8.55) |

With F2's look kept at 30 s (its sure part only), 50/4 and 3,000 places: 0.72, 1.89, 3.02, 2.88, and 0.75, 1.97,
3.16, 3.00 with the sender and the scan. On the one-hour and six-hour jobs at 50/4 with their terms in place, the
sender and the scan take 2 to 3 and 4 to 15 minutes off, the plan request at twice the rate 10 to 25 and 31 to 82
(six hours of like places: the kit from 282 to 193 minutes; of thought with quick checks: 99 to 66).

**Which demand binds after them.** One round of 3,000 places at 50/4, central inputs: lanes 16.9 to 20.6 minutes,
slots 14.3 to 20.2, the chain 0.8 to 2.1, the tail 2.5 to 2.8: the lanes, by a little; the four slots feed 51 to 59
lanes. With this file's sender term the lanes fall to 14.0 to 17.1 minutes and the slots bind; they feed 42 to 49
lanes. Beside one round's 17 to 21 minutes stand 32 minutes of plan requests before the first place and 23 more for
each later round: after F1, F2 and F3 the plan request is the largest piece, which is why its rate moves the cells
by 40 to 45 %.

**What the lanes really served are worth** (3,000 places, the same draws) [c].

| pipeline | 9 lanes | 16 | 32 | 39 | 50 | 65 | 100 |
|---|---|---|---|---|---|---|---|
| baseline, 16 slots | 0.22, 0.58, 0.88, 0.88 | 0.33, 0.87, 1.34, 1.34 | 0.49, 1.27, 2.02, 1.92 | 0.51, 1.32, 2.24, 1.98 | 0.54, 1.35, 2.49, 2.00 | 0.54, 1.35, 2.73, 2.00 | 0.54, 1.35, 3.11, 2.00 |
| F1 + F2 + F3, sender and scan, 4 slots | 0.49, 1.25, 1.87, 1.85 | 0.67, 1.71, 2.62, 2.57 | 0.83, 2.15, 3.41, 3.26 | 0.85, 2.21, 3.53, 3.36 | 0.88, 2.27, 3.65, 3.43 | 0.90, 2.31, 3.74, 3.51 | 0.91, 2.35, 3.82, 3.56 |

Nine lanes is the first paid tier with the cache not read; 16 the documented default of the workflow runner; 32 the
most her probe ran; 39 what 50 processes at once are worth. So the loss from lanes not served is 7 % at 32, a
quarter at 16 and a half at 9; lanes above 50 add under 5 % until F1's slots rise.

## 9. What it costs elsewhere

- **Tries, the share left, rounds.** Unchanged by the sender, the cache rules, the window and the fast plan request.
  D227 and D228 can change tries and are taken only on a measurement of landed places. A refusal or a time limit is
  no try.
- **Checks.** Unchanged. Fewer lane seconds a place bring the slots forward: at 50 lanes and 4 slots they become the
  larger demand (section 8).
- **The look.** No look is removed or shortened by this file; its start is.
- **Tokens.** Counted tokens a place unchanged (32 to 38 K); weighed tokens 11 % less a request [c]. The fast plan
  request's tokens (about 17,000 output tokens a try at 352 places [c from m]) count twice and fall outside a
  plan's included usage [quoted]. A cold cache multiplies a request's weighed tokens by 4.5 [c]: the cache rules are
  a token measure as much as a time one.
- **The seven measures.** Throughput and time: section 8. Efficiency: lane seconds a place 49.8 to 46.2 on the
  baseline, 19 to 16 after F2 [c]. Token count: unchanged. Token cost: as above. Quality: nothing written, checked
  or looked at changes; the cache does not change an answer [quoted]. Hallucinations: the checks of form are
  untouched.
- **Nothing faulty handed back.** Unchanged: every place still passes the same row of checks and looks. Two things
  in this file could touch it and are held behind measurements for that reason: a lower effort (D227) and packed
  scan questions (D230).
- **The person's machine.** One process in place of one a request: the build's load of 190 % of a processor for its
  16 workers [m] goes.

## 10. What must be measured before this is believed

None needs the pipeline built; each needs his word. Token figures are estimates.

| | measurement | size | covered by the plan? |
|---|---|---|---|
| 1 | Requests in flight, with the four parts of every request logged (start, first token, output tokens with thinking apart, end), tokens read from and written to the cache, every refusal with its code and stated wait, the plan's meter before and after. Widths 4, 16, 32, 50, each held two minutes or more; once from a ramp and once as a burst; with a process a request and with one sender; small requests | about 1,800 requests, 11 M counted tokens | C6 changed: as planned (50 requests a width) it is one wave, which tests a bucket's burst and not its rate (notes 4.1) |
| 2 | The same at 50 in flight for two minutes with requests of the real size, cache read; then 16 in flight with the shared part changed (not read) | about 900 and 280 requests, 25 M and 8 M counted | not in the plan; decides D232; needs the account alone |
| 3 | In C4's one request a place: the log split as in 1; one arm at one effort lower for writes and for looks on the same places; 50 pairs of one place written behind a short and a long shared part | within C4's 8 to 17 M, plus about 3 M | C4 with added fields and two small arms; settles the look's own time |
| 4 | In C5: the plan request at standard and at fast output on the same jobs; the scan's questions one a request and ten a request | within C5's 20 to 40 M, plus 2 plan requests a job | C5 with two arms; decides D229 and D230 |
| 5 | The size of the plan's five-hour and weekly windows and the weight of cached, fresh and output tokens: one known workload alone, the meter read before and after | the workload of 1 serves | the record's a1-0501 and her blocker on the meter; not in C2 to C6 |

In the order of what each decides: 1 (whether 50 are 50 and what a start costs), 4 (the largest gain here), 2 and 5
(the ceiling under the owner's own plan), 3 (the look and the effort).

## 11. What was read, what was not, and the limits

Read in full by this session: the teaching material and the provider's pages listed in the state file
(`research-tree/build/KIT-FIELD-5-STATE.md`); the brief; the rules and both gate learning files; the results page;
the formula hypothesis, its repair and its notes; the plan of stages C to F; the final design's parts 7 to 9; her
platform facts, needs, template, report, unit, blockers and notes files; the hand-over notes and formula sections of
F1, F2 and F3 and their programs.

Not read or not had: any per-request log (lost, by the plan's own words); the audit; the count of large jobs; a
queueing text beyond the bounds already in the performance notes; the provider's pages on thinking and on pricing
beyond the passages cited. No fact about the provider comes from memory; each is a quoted line of a page fetched on
11 December 2026, and the provider says its limits and prices can change.

Limits. One build on one machine, one language, eight runs. The token shape of a request is one job's. The start of
a process was measured on a busy machine up to 32 at once; 50 is a fit beyond it. The provider's published rates are
for its pay-as-you-go service; the owner's work runs under a plan whose rates and window sizes are not published, so
for the plan this file gives a rule and a measurement, not a number. The factor 2 for the plan request is half-way
inside a quoted "up to". The second line joins three fields by this session's reading of their files. Nothing here
rules out a family of methods: it says which part of a request each remedy belongs to and what would have to be
measured for the answer to change.

DONE
