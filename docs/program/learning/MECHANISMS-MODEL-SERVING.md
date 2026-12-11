# What the mechanisms of model serving can and cannot do, as the caller sees them: a request's time, the shared beginning, batching, rate limits, flow control

Compiled 2026-12-11 by session bd2f9cc4 (field session F5 of the round that takes the kit's bottlenecks through their
fields; brief `research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`), from teaching material it read
itself. The lens is the owner's (CLAUDE.md rule 9): what a mechanism can and cannot do, the law or bound it obeys with
its conditions and sizes, and the counterexample. No leaderboard figures. This file holds no choice about the kit; the
hypothesis does (`docs/program/hypotheses/KIT-FIELD-5-REQUESTS-HYPOTHESIS-2026-12-11.md`). Entries marked "derived
here" are short arguments of this session's own that rest on the entries beside them. Facts about the provider's
service are quoted from its public pages as fetched on 11 December 2026; they can change, and the pages say so.
Line numbers are those of the plain copies under
`C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F5/` (the state file
`research-tree/build/KIT-FIELD-5-STATE.md` gives each source's address, size and why its scope fits).

## Sources

| short | source | read |
|---|---|---|
| **CS** | Stanford CS336 (Language Modeling from Scratch), spring 2025, lecture 10, "Inference" (the lecture's own file) | whole |
| **O21** | "Site Reliability Engineering" (Google; O'Reilly 2017), chapter 21, "Handling Overload" | whole |
| **O22** | the same book, chapter 22, "Addressing Cascading Failures" | whole |
| **PD1** | Peterson and Davie, "Computer Networks: A Systems Approach", 6.1 "Issues in Resource Allocation" | whole |
| **PD3** | the same, 6.3 "TCP Congestion Control" | whole |
| **PD5** | the same, 6.5 "Quality of Service": the parts "Flowspecs" and "Admission Control" only | lines 360 to 489 |
| **LG** | another provider's public guide "Latency optimization" (a teaching guide of principles; no fact about our provider is taken from it) | whole |
| **RL, PC, FM, RD, ST** | the provider's pages "Rate limits", "Prompt caching", "Fast mode", "Reducing latency", "Service tiers" | whole, code samples left out |
| **MO, BP, ER, EF, HL, WF, CF, CP, SA** | the provider's pages "Models overview", "Batch processing", "Errors", "Effort", and Claude Code's "Run Claude Code programmatically", "Dynamic workflows", "Fast mode", "Prompt caching", "Subagents" | the passages cited only |

---

## 1. What one request's time is made of

**1.1 Two stages with different laws.** "Prefill: given a prompt, encode into vectors (parallelizable like in
training)"; "Generation: generate new response tokens (sequential)". Prefill is limited by compute and can be made
efficient; generation produces one token at a time and is limited by memory traffic: "you have to generate
sequentially, can't parallelize". (CS lines 77 to 79, 154 to 156, 191 to 195, 228 to 230)
- Can: read a long prompt at little time a token. "Time-to-first-token (TTFT) is essentially a function of prefill."
  (CS line 297)
- Cannot: write faster by being given less to do at once. The time of the answer grows with every token written.
- "Checking is faster than generation": a model reads and scores given tokens in parallel, and writes them one by
  one. (CS lines 453 to 456) Derived here: a request that reads much and answers in a few tokens is short; one that
  must write its reasoning before its verdict has lost that advantage.

**1.2 The sum (derived here from 1.1, O21 and LG).** As the caller sees it, one request takes: the client's own
start (a process, a connection, a sign-in), plus any wait for admission, plus the reading of what is not already
held from an earlier request, plus the output tokens times the time of one token.
- The measures the field uses: the time to the first token, and the time to the whole answer; "record input, cached
  input, and output tokens alongside the timings", at the median and at a high percentile. (LG lines 872 to 876; RD
  lines 19 to 20)
- Cannot: be read from one total. Two requests of the same total can have opposite remedies (one all start, one all
  output).

**1.3 Seven things a caller can do, in the guide's own order.** "Process tokens faster. Generate fewer tokens. Use
fewer input tokens. Make fewer requests. Parallelize. Make your users wait less. Don't default to an LLM." (LG lines
880 to 892) The provider's own page has three: choose the model, "optimize prompt and output length", stream. (RD
lines 28 to 88)
- Generate fewer: "If an answer starts quickly but takes too long to finish, inspect what the model generates":
  visible text, reasoning, and fields nobody reads. (LG lines 906 to 912) "The fewer tokens the model has to process
  and generate, the faster the response will be." (RD line 58)
- Cannot (the cap): a cap on output tokens "cuts it off, perhaps mid-sentence"; it "is a blunt technique", fit for
  answers whose point comes first. A cap that covers reasoning and answer together "can leave the response
  incomplete, even before it produces visible text". (RD lines 71 to 78; LG line 914)
- Fewer requests: "Each sequential model or tool call adds another wait. Combine steps when one request has all the
  information it needs." (LG lines 922 to 924)
- Not a model at all: "Use application code when you already know the answer." (LG lines 940 to 942)
- A warning on order: "It's always better to first engineer a prompt that works well without model or prompt
  constraints, and then try latency reduction strategies afterward." (RD lines 9 to 11)

**1.4 The server trades one caller's time against everyone's throughput.** Each step of generation reads the model's
parameters and, for every request in the batch, what is stored of its context. "Smaller batch sizes yields better
latency but worse throughput; larger batch sizes yields better throughput but worse latency." (CS lines 243 to 252,
290 to 292)
- Cannot, for the caller: choose the batch. The time of one token depends on how many other requests the provider
  runs beside it, which the caller does not see.
- Derived here from the lecture's formula (memory read a step = parameters + batch x stored context; CS lines 245 to
  250, with its example shape at line 263): the stored context of one request of 1,024 tokens is about 0.8 GB beside
  about 26 GB of parameters; at 30,000 tokens it is about as large as the parameters. So on that shape a token takes
  about twice as long to write behind a 30,000-token context as behind a short one. The provider's models' shapes are
  not public: whether a long shared beginning slows the writing on them is a measurement, not a text.
- "Easy parallelism: if you launch M copies of the model, latency is the same, throughput increases by M." (CS line
  294) Requests side by side do not slow one another by this law; whether they do in fact is the provider's capacity.

**1.5 Requests join a running batch.** With iteration-level scheduling the server decodes step by step and adds "new
requests to the batch as they arrive (so don't have to wait until generation completes)". (CS lines 498 to 508)
- Can: spare a request the wait for a batch to form.
- Cannot: remove 1.4's trade.

---

## 2. A shared beginning

**2.1 The mechanism.** What a model has computed for a prefix can be kept and used again by any request that starts
with the same prefix: "a lot of the work can be shared across prefixes"; servers share the stored prefix between
requests, "sharing the system prompt". (CS lines 149 to 152, 536 to 545)

**2.2 The provider's form of it (quoted).**
- "The system checks if a prompt prefix, up to a specified cache breakpoint, is already cached from a recent query.
  If found, it uses the cached version, reducing processing time and costs. Otherwise, it processes the full prompt
  and caches the prefix once the response starts." (PC lines 80 to 82)
- Order and extent: "Prompt caching covers the full prefix: tools, system, and messages (in that order), up to and
  including the block designated". Up to 4 breakpoints. (PC lines 97, 264)
- Exact: "Cache hits require 100 percent identical prompt segments." (PC line 428)
- Writes happen only at a breakpoint; a read looks back at most 20 blocks for an entry "that prior requests wrote".
  (PC lines 237 to 241)
- Smallest length: 512 tokens on the current models (Fable 5.2, Opus 5.5, Sonnet 5.5, Haiku 5.5), more on older ones;
  shorter prompts "are processed without caching, and no error is returned". (PC lines 292 to 299)
- Life: "By default, the cache has a 5-minute lifetime. The cache is refreshed for no additional cost each time the
  cached content is used." It "is measured from the start of the request"; a one-hour life costs twice the base
  input price to write, against 1.25 times for five minutes. A read costs 0.1 of the base input price, 0.05 on Opus
  5.5 and Sonnet 5.5, 0.025 on Fable 5.2. (PC lines 91 to 95, 130 to 141)
- Side by side: "a cache entry only becomes available after the first response starts. If you need cache hits for
  parallel requests, wait for the first response before sending subsequent requests." (PC line 307)
- Warming: a request with a zero output limit "reads your prompt into the model and writes the cache at any
  breakpoint, then returns immediately without generating any output". (PC lines 590 to 600)
- What breaks it: a change of the speed setting, of the thinking configuration or of the effort value can make a
  new entry; different speeds "do not share cached prefixes". (PC lines 343 to 354; FM line 142)
- It does not change the answer: "Prompt caching has no effect on output token generation." (PC line 430)
- **Counterexample (the breakpoint on what changes).** A large fixed context followed by a block holding a time
  stamp, with the breakpoint on that block: every request writes a new entry and none is ever read. "The lookback
  does not find stable content behind your breakpoint and cache it." (PC lines 251 to 258)
- In Claude Code: a workflow agent's cache "holds for five minutes by default, including on a Claude subscription";
  when several like agents start at once it "holds all but the first until the first agent's response begins", for
  5 seconds at most by default. (WF lines 321 to 323) Only the main conversation gets the one-hour life, and only
  within a plan's included usage. (CP lines 273 to 285)
- Cannot: hold across models, or without traffic beyond its life; be forced or cleared by the caller.

**2.3 A cache that saves time and a cache the load depends on.** "When a latency cache is employed, the service can
sustain its expected load with an empty cache, but a service using a capacity cache cannot sustain its expected load
under an empty cache." Caches added for speed "actually wind up being hard dependencies". (O22 line 555)
- Why it applies here (quoted): "The API's default ITPM rate limits count only uncached input tokens"; "cached tokens
  don't count toward your rate limit". (RL lines 87 to 107) So the number of requests a minute that a limit allows
  depends on whether the beginning was read from the cache: by 4.5 the cache is a capacity cache.
- With a cold cache, "slowly increase the load. The initially small request rate warms up the cache; once the cache
  is warm, more traffic can be added." (O22 line 559)

---

## 3. Batching, in three senses

**3.1 The server's own** (1.4, 1.5): not the caller's to set.

**3.2 A service that answers later.** The provider's batch service charges "50 percent of the standard API prices";
"most batches completing within 1 hour"; results after all have completed "or after 24 hours, whichever comes
first"; "processing might be slowed down based on current demand". It has no ramp limit; fast output and the zero
output warm request are not available in it; cache hits are "best-effort". (BP lines 68 to 71, 106; RL line 186; FM
line 167; PC lines 941 to 950)
- Can: halve the price of work nobody waits for.
- Cannot: bound the time of any one answer. A stage that waits for an answer cannot be built on it.

**3.3 Several pieces in one request (derived here from 1.2).** Let a request's time be a fixed part f (start, wait,
reading) and a written part g for one piece. k pieces in one request take f + k g: the lane seconds a piece fall
from f + g to f/k + g, and the request itself takes k times longer to finish.
- Can: remove most of the fixed part where the written part is small (a yes or no: nearly everything is fixed part).
- Cannot: shorten the writing, which is sequential (1.1); help whatever waits for the answer; keep one piece's
  failure from costing the others their request.

---

## 4. Limits on rate

**4.1 The token bucket.** A filter with "a token rate r, and a bucket depth B": "I can send a burst of as many as B
bytes into the network as fast as I want, but over a sufficiently long interval I can't send more than r bytes per
second." (PD5 lines 398 to 408)
- **Counterexample in the text.** Two flows with the same average rate: one steady, one sending at half the rate for
  two seconds and twice the rate for one. The second needs a deep bucket; the average alone does not tell them
  apart. (PD5 lines 413 to 433)
- Derived here: over any interval t the most that passes is B + r t. A test shorter than B / (send rate - r) sees
  the burst allowance only and says nothing about r.

**4.2 The provider's limits (quoted).** "The rate limits for the Messages API are measured in requests per minute
(RPM), input tokens per minute (ITPM), and output tokens per minute (OTPM) for each model class." "The API uses the
token bucket algorithm ... your capacity is continuously replenished up to your maximum limit." "A rate of 60
requests per minute (RPM) might be enforced as 1 request per second. Short bursts of requests can exceed the limit."
"All limits described here represent maximum allowed usage, not guaranteed minimums." (RL lines 24 to 27, 79)
- Sizes for Sonnet 5.5, Opus 5.5 and Haiku 5.5 alike: Start tier 4,000 requests, 2,000,000 input and 400,000 output
  tokens a minute; Build 10,000, 5,000,000 and 1,000,000; Scale 13,000, 10,000,000 and 2,000,000. Fable 5.2: 4,000,
  500,000 and 100,000 at Start. (RL lines 121 to 163)
- Output is counted "in real time as output tokens are produced"; the output limit of a request "does not factor
  into" it. (RL line 111)
- Feedback: a refusal is a 429 "describing which rate limit was exceeded", with a `retry-after` header in seconds;
  every answer carries headers with the limit, what remains and when it is full again. A 529 says the service as a
  whole is overloaded. (RL lines 79, 296 to 310; ER lines 37 to 48)
- No number of requests in flight is stated on the page: the limits are rates.

**4.3 The provider limits how fast usage may grow (quoted).** "A ramp limit caps how fast your organization's token
usage on a model can grow. After a sharp increase in usage, requests can return a 429 error even while you're under
your ITPM and OTPM rate limits. A burst of requests within a few seconds can also count as a sharp increase." "Each
minute you can go up to a step above that peak." Advice: "Hold your traffic at a level where requests succeed, then
increase it by at most one step per minute"; "start scheduled or bulk jobs at a low rate and spread requests evenly,
rather than sending everything at once". The step is not published; "the error message usually states your current
ramp limit, the step, and your rate limit". Tokens read from the cache do not count toward it. (RL lines 174 to 192)

**4.4 A plan's windows.** Under a subscription the limits are a five-hour window that starts at the first message and
resets in full, and weekly windows; sizes are not published (the record's a1-0323 to a1-0330, pages fetched 19
November 2026). A workflow's "runs count toward your plan's usage and rate limits". (WF line 420) Read as a bucket:
depth one window, refilled in full at the reset, no steady rate between.

**4.5 The lanes a rate allows (derived here from the utilisation law, performance notes 1.1).** p requests always in
flight, each taking t seconds, send p x 60 / t requests a minute. A limit of R a minute on a quantity of which one
request uses q therefore allows p = R t / (60 q) lanes; the lanes allowed are the least over the limits. A shorter
request needs fewer lanes for the same throughput and is allowed fewer by the same limit: the limit is on
throughput.

**4.6 Limits of the sending program (quoted).** Claude Code runs "up to 16 concurrent agents by default, fewer when
Claude Code has fewer CPUs available", settable from 1 to 256; the reason given is "bounds local resource use". A
session runs at least 20 subagents at once by default. (WF line 334; SA lines 1124 to 1128) A one-shot run of the
command line loads hooks, skills, servers and instruction files unless told not to; the bare mode "reduce[s] startup
time by skipping" them, does not use the subscription's sign-in, and "will become the default". (HL lines 39 to 77)

---

## 5. Finding a capacity that nobody states

**5.1 The kinds of mechanism.** Allocation is done from inside the service or from the hosts at its edge; by
reservation or by feedback; with a window (how much may be outstanding) or a rate. "A best-effort service model
usually implies that feedback is being used"; then "most of the responsibility for congestion control falls to the
end hosts". Feedback is explicit (the service says "please slow down") or implicit (the host watches what gets
through). (PD1 lines 213 to 326)

**5.2 What a good setting is.** More load raises throughput and delay together; the ratio "power = throughput /
delay" has a peak, and past it "increases in delay due to queuing are starting to dominate any small gains in
throughput". A mechanism must also be stable: under heavy load the work must still get through, or there is
"congestion collapse". The same curve is drawn for a time-sharing computer that thrashes. (PD1 lines 337 to 408)
- Cannot: be found without loading the system. The peak is a property of the service at that moment.

**5.3 Additive increase, multiplicative decrease.** The sender keeps a window, the most it may have outstanding. On a
sign of congestion it halves the window; when a whole window has been answered it adds one. "The source is willing
to reduce its congestion window at a much faster rate than it is willing to increase" it, because "the consequences
of having too large a window are compounding": what is dropped is sent again and adds to the load. "It has been
shown that AIMD is a necessary condition for a congestion-control mechanism to be stable." (PD3 lines 65 to 163)

**5.4 Slow start.** From a cold start additive increase "takes too long"; the window starts at one and doubles every
round trip until the first loss, then halves. The point is to avoid the opposite: sending a whole window at once
into a path whose capacity is unknown. (PD3 lines 175 to 222)
- Cannot: avoid losing work at the top. If the path holds 16 and the window doubles from 16 to 32, "16 of the 32
  packets sent under the new congestion window will be dropped": up to half a window is lost when the limit is
  found. A target remembered from the last loss lets the next start double only up to it. (PD3 lines 237 to 254, 322
  to 345)

**5.5 Self-clocking.** The sender "uses the arrival of an ACK as a signal that one of its packets has left the
network and that it is therefore safe to insert a new packet": the answers pace the sending. (PD3 lines 41 to 48)

**5.6 Reservation.** With reservations the service says no before the work starts (a busy signal); it needs the
sender's traffic described in advance (4.1) and wastes what is reserved and not used. (PD1 lines 237 to 268; PD5
lines 446 to 466) The provider's form of it, a paid commitment that is served first, "is no longer available for
purchase" and does not cover the current models. (ST lines 23 to 25, 129)

---

## 6. Overload, seen from the side that sends

**6.1 A request is not a unit of load.** "Different queries can have vastly different resource requirements";
capacity counted in requests a second "makes for a poor metric"; "a better solution is to measure capacity directly
in available resources". (O21 lines 224 to 234)

**6.2 The sender throttles itself.** Each client keeps, over its last two minutes, the requests it tried and the
requests the service accepted, and starts refusing its own requests locally once the first exceeds K times the
second (K = 2 preferred). "The decision is made by the client task based entirely on local information."
- Cannot: work for a client that sends rarely: its view of the service "is reduced drastically". (O21 lines 271 to
  303)

**6.3 Retries multiply.** A request is retried at most three times; a client retries at most one request in ten;
"requests should only be retried at the layer immediately above the layer that is rejecting them".
- **Counterexample.** Three layers each making four attempts turn one action into 64 attempts on the lowest layer.
  (O22 line 457)
- "Always use randomized exponential backoff when scheduling retries"; without the randomness "a small perturbation
  ... can cause retry ripples to schedule at the same time". (O22 lines 451 to 459; O21 lines 363 to 397)
- The provider's own client library is such a layer: it "retries connection errors, timeouts, and the statuses 408,
  409, 429, and 500 and above", twice by default, waiting the stated delay. (ER line 61; FM line 135)

**6.4 Time limits, and requests that never answer.** "Having deadlines several orders of magnitude longer than the
mean request latency is usually bad."
- **Worked case.** 1,000 threads, requests of 0.1 s at 1,000 a second: 100 threads busy. Then 5 % of requests never
  complete under a limit of 100 s: they alone want 5,000 threads, and "most requests receive an error". An average
  does not show it: "try to look at the distribution of latencies". (O22 lines 511 to 529)
- Derived here: with a share h of requests hanging until a limit D, and the rest taking t, the share of the lanes
  held by hung requests is h D / (h D + (1 - h) t).

**6.5 Starting is load.** "The CPU and memory costs of maintaining a large pool of connections or the cost of a fast
rate of churn of connections" are "negligible in small systems"; large batch jobs "that create a very large number
of worker client tasks all at once" overload by connecting. One remedy is a proxy between the batch clients and the
service, which "acts like a fuse" and holds fewer connections. (O21 lines 399 to 411) A process is "often slower at
responding to requests immediately after starting". (O22 lines 531 to 538)

**6.6 The breaking point is measured, not reasoned.** "Unless you test in a realistic environment, it's very hard to
predict exactly which resource will be exhausted and how that resource exhaustion will manifest." "Because of
caching effects, gradually ramping up load may yield different results than immediately increasing to expected load
levels. Therefore, consider testing both gradual and impulse load patterns." Test what happens on the way back
down too. (O22 lines 329 to 330, 624 to 642)

**6.7 What to give up first.** Requests carry a criticality; under a limit the least critical are refused first.
(O21 lines 305 to 327)

---

## 7. The model, the effort and the speed for a piece

**7.1 The provider's descriptions (quoted).** Comparative latency: Fable 5.2 and Opus 5.5 "Moderate", Sonnet 5.5
"Fast", Haiku 5.5 "Fastest". (MO line 31) Effort levels from low to max; "Claude Opus 5.5 and Claude Haiku 5.5
default to medium", the others to high; low gives "significant token savings with some capability reduction". On
Fable 5.2 "adaptive thinking is always on, so effort is your main control for thinking depth, latency, and cost".
A model can be told to answer without thinking first. (EF lines 75 to 143; RD line 32)

**7.2 The same model, written faster (quoted).** "Fast mode delivers up to 2.5x higher output tokens per second at
premium pricing"; "speed benefits are focused on output tokens per second (OTPS), not time to first token"; "no
change to intelligence or capabilities". On Fable 5.2, Opus 5.5 and (preview) Opus 5 only; input and output priced
at twice the standard rate; its own rate limits and ramp limits; its own cache entries; not in the batch service.
(FM lines 31 to 39, 77 to 94, 142, 167 to 179) Under a subscription it "is available via usage credits only and not
included in the subscription rate limits". (CF lines 39, 151)
- Can: shorten a request whose time is its output.
- Cannot: shorten the start, the wait or the reading; be had on Sonnet or Haiku.

**7.3 How to choose.** "Choose a model using examples from your workload ... Keep the fastest configuration that
meets your quality target, including on difficult cases." (LG line 896)

**7.4 A faster request is not a lighter demand (derived here from performance notes 1.2).** A piece's demand on a
resource is its visits times the service of one visit. A model or setting that answers sooner and lands less often
makes more visits, each of which also costs a check; the choice is by the product.

---

## 8. What the material read does not cover

How many requests the provider serves at once for one account, and the sizes of a plan's windows (not published;
measurements); the size of the ramp step; whether the time of one output token rises with the length of the context
on the provider's models; how thinking tokens divide a request's output for a given effort; queueing models of a
server behind a rate limit beyond the bucket's own bound (no queueing text was read by this session: the performance
notes hold the bounds used); the same book's chapter on load balancing among backends and the networking text's
section on queuing disciplines (fetched, not read: the caller here chooses neither the backend nor the discipline);
hedged second requests for slow answers (named in O22 line 507; left to the field of scheduling).
