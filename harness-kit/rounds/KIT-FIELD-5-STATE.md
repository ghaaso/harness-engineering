Session bd2f9cc4
Cap 16 M tokens

# Field session F5: one request's own time, what it is given, how many are served at once (state file)

Kind analyse, model Fable. No helper, no session of its own. Started 11 December 2026 by the positions session
(098f62e2). The owner's words are in `research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`, section 1,
verbatim; they outrank the brief and everything here.

**Finished.** Nothing was built, run on a model, installed or committed. Tokens, once per message id
(`sum-session.mjs`): 3.30 M after the reading and before the notes and the hypothesis; 4.93 M after the form check;
about 6 M at the end (two more messages), under the cap.

## Deliverables (all written)

- `docs/program/learning/MECHANISMS-MODEL-SERVING.md`: the notes (eight parts).
- `docs/program/hypotheses/KIT-FIELD-5-REQUESTS-HYPOTHESIS-2026-12-11.md`: D224 to D233;
  `node tools/check-hypothesis.mjs` answers "ok".
- Program `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/fields/F5/f5-requests.mjs`; outputs
  `runs2/formula/fields/F5/f5-requests.md` and `.json`. It imports formula-v2 and changes nothing there; with every
  change off it returns formula-v2's cells exactly and the brief's baseline cells; the terms of F1, F2 and F3 as
  copied there come within 4 % of their published cells. Two small text tools beside it (`html2text.mjs`,
  `strip-code.mjs`) made the fetched pages readable.
- This file. A hand-over note for the joining session is in the shared notes folder (`F5-requests-handover.md`).

## The field, and the classical problem

The brief's pointer held, with one field added by the reading: congestion control (how an end host finds and keeps
to a capacity nobody tells it). The bottleneck is two classical problems: a service time taken apart into its parts
(start, wait, reading, writing), and flow control by feedback against a shared server limited by token buckets.

## The answer in six lines

1. A write's or a look's own time is not where the kit's time is. One sender that stays up (no process a request)
   takes 1.4 s off each [m]; by the formula 2 to 6 minutes on jobs of one to six hours at 50 lanes.
2. The plan request is the one request whose time is its output and that sits on every job's path. Sent at the
   provider's fast output (quoted "up to 2.5x"; 2 taken), 11 to 49 minutes come off those jobs (101 on six hours of
   like places). It is field F4's term; that request costs twice its tokens and falls outside a plan's included usage.
3. Fifty lanes are fifty only with no process a request (else about 40, or 31 once looks are short), with the shared
   beginning read from the cache (the published limits then allow 64 to 77 lanes at the first paid tier, 8 to 9
   without), and with a ramp. The lanes become a window set by the provider's answers, under a computed ceiling.
4. What a request is given stays; the cache's mark moves to the end of the shared part (11 % of a request's weighed
   tokens). Counted tokens a place do not change.
5. With F1, F2 and F3 in place (3,000 places, 50 lanes, 4 slots): 0.84, 2.19, 3.50, 3.32 become 0.88, 2.27, 3.65,
   3.43, and 1.27, 3.19, 5.22, 4.85 with the plan request at twice the rate. After them the lanes and the four slots
   are level and the plan requests are the largest piece.
6. Not known: how many requests a plan serves at once and the size of its windows; the look's own time; how output
   divides into thinking and answer. The plan's C6 as written (one wave a width) cannot tell a bucket's rate from its
   burst: it has to hold each width for two minutes or more.

## Teaching material (rule 9: source, bytes, what was read, why the scope fits)

All under `C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F5/`, each in its own folder;
public addresses, no sign-in, fetched 11 December 2026 with `curl --ssl-no-revoke`. The task: what sets the time of
one model request as its caller sees it, what the request should carry, and how many requests a caller can keep in
flight against a service with limits it does not publish in full.

| folder | source | bytes | read | why the scope fits |
|---|---|---|---|---|
| `cs336-inference/` | Stanford CS336, spring 2025, lecture 10 "Inference" (raw.githubusercontent.com/stanford-cs336/spring2025-lectures/main/lecture_10.py) | 30,126 | whole | a course lecture on the whole of inference: the two stages, the stored prefix, throughput against latency, batching on live traffic; wider than the caller's side |
| `sre-book/` | "Site Reliability Engineering", chapters 21 "Handling Overload" and 22 "Addressing Cascading Failures" (sre.google/sre-book/) | 71,785 and 104,870 (pages) | whole | a textbook's two chapters on a client against a limited service: quotas, throttling by the client, retries, time limits, caches the load depends on, load tests; the scale is far above ours |
| `systems-approach/` | Peterson and Davie, "Computer Networks: A Systems Approach", 6.1 and 6.3 whole, 6.5 in part (book.systemsapproach.org/congestion/) | 39,517; 46,614; 72,662 (pages) | 6.1 and 6.3 whole; of 6.5 the parts on flowspecs (the token bucket) and admission control | the textbook chapter on allocating a shared resource whose capacity the sender does not know: the kinds of mechanism, the measure, AIMD, slow start, the token bucket |
| `latency-guide/` | another provider's public guide "Latency optimization" (platform.openai.com/docs/guides/latency-optimization) | 420,122 (page; 21,068 as text) | whole | a teaching guide to every lever a caller has on a request's time; used for principles only, never for a fact about our provider |
| `provider-docs/` | the provider's public pages, as markdown (platform.claude.com/docs/en/... and code.claude.com/docs/en/...): rate limits 27,926; prompt caching 156,927; fast mode 29,945; reducing latency 11,539; service tiers 10,389 read whole without their code samples; models overview, batch processing, errors, effort, and Claude Code's headless, workflows, fast mode, prompt caching, subagents pages read in the passages the notes cite | see left | as said | the facts of the service; dated 11 December 2026 and quoted |

Fetched and not read: `sre-book/load-balancing-datacenter` (chapter 20; the caller here does not choose the backend);
`systems-approach/queuing` (6.2; queuing disciplines inside the service); the rest of 6.5; Claude Code's costs page
beyond the lines on rate limits; the two documentation indexes (`llms.txt`). Searches: none (the addresses were
known); nothing of the project went into any request.

## The record read

The brief (sections 1 to 6, F5 of 7); `CLAUDE.md`; the method rules; the library board and the a1 records on the
plan's windows; `KIT-RESULTS-2026-12-10.md`; the formula hypothesis; `REPAIR.md`; `STRESS.md` sections 3 and 4;
`FORMULA-PAPER-PLAN.md`; `formula-v2.mjs`; `MECHANISMS-PERFORMANCE-MODELS.md`; `harness-kit-final/ARCHITECTURE.md`
parts 7 to 9; her `PLATFORM-FACTS.md`, `NEEDS.md`, `TEMPLATE.md`, `REPORT.md`, `UNIT.md`, `BLOCKERS.md` and `NOTES.md`
in full (by `git show`, read only); the hand-over notes of F1 and F2; F1's sections 6 to 8, F2's D201 to section 9,
F3's D212, and the three fields' programs; `MECHANISMS-NEURAL.md` and `MECHANISMS-DATA.md` in full (the gate). Not
read: the audit; `COUNT-LARGE.md`; the positions hypotheses; the final decision record; F1 to F3 outside the parts
named; `MECHANISMS-CALIBRATION.md`, `-INTERVALS.md` and the other notes.

## Open points for the joining session

- The plan request's rate (D229) changes field F4's term; the two multiply only on what F4 leaves as one answer.
- The look's time is shared with F2: this file takes the start off whatever the look is and gives the law for what
  it should cost; its effort is tuned on F2's planted faults (D227).
- With this file's sender term the four slots F1 leaves feed 42 to 49 lanes: at 50 lanes and 4 slots the lanes and
  the slots are level, and a wider window needs more slots.
- The second line joins F1, F2 and F3 by this session's own reading (`f5-requests.mjs`, `writingJ` and `sampleJ`).
- Under the owner's plan the ceiling on the lanes and the size of the windows are not published: D231 and D232 give
  a rule and section 10 of the hypothesis the measurements (C6 changed, and the record's a1-0501).
