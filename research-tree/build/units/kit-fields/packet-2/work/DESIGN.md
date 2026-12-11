# Packet 2: the design decisions behind it (11 December 2026)

Written by the packing session (9261fc41) before the packet's pages, from MEASUREMENTS.md, the five field files,
FORM section 10, PLAN stages C3 to C5, C1-LOGS.md and her branch (read only). For reference; she need not read it.

## Facts that fixed the choices

- Her build (`harness-kit-v3/rust/crates/kit3`, branch `work/kit-v3-build`) sends a request as `claude -p` with no
  tools (decision 3-worker-form); its readers of code (`lang4.rs`) know Go and Python; its unit stage (`unit3.rs`,
  `kit3 unit`) runs on Go only (`spec.lang != Lang::Go`). Fomi, her codebase, is private.
- The first packet's pool is Hono and Vue core (TypeScript) and Black (Python). Places checked by their reaching
  tests (REACH.md, stand-in times): Hono median 12.6 s, Vue core 166.6 s, Black 337.8 s.
- Her unit stage (UNIT.md) is the form of C4: a function or method a real commit changed or added, set back to the
  parent's text in a copy of the reference tree, one request with a shared prefix, one remake told the verdict,
  one widening after a need; graded by the reference's tests. Sonnet: 92 told, 72 landed (20 left, 22 %).

## Decisions

1. **Codebases.** C4, M8, M29, M30, M9 on Hono and Black (one TypeScript, one Python; Hono the quickest checks of the
   pool, Black the slowest: both ends of the check term). Vue core joins only M1 and M3 (no tokens). C5 on Black
   only, because the scan and plan request run through her build's own reader, which reads Python and not
   TypeScript; eight Black jobs reach 795 places (n), past the 352 the plan law was fitted on, not 2,000.
2. **Places are shipped as data**, so no reader is needed for C4: for each place the file, qualified name, kind,
   line span at the end commit and at the base, the sha256 of the end text; for each job a template (headers of the
   new and changed functions and methods, changed types, constants and variables whole, as her 3-U template) in an
   order of leaning; for each place its counted reach. Made here by `tools/places.mjs` from the local clones and
   the count's records.
3. **Jobs for places:** hono-w1-3, hono-w5, hono-pr02, black-w2-4, black-pr11, black-pr01 (C2's jobs: their
   folders, request texts and fetch commands are the first packet's). 100 places a codebase, a third a job, drawn
   stratified by place kind (function or method; changed or new), seed 20261211; the rest of each job's shuffled
   order is the top-up pool. Vue core: 25 places each of core-w2-4 and core-pr09 for M1 and M3.
4. **Checks of a try.** In the reference copy with the place set back and the answer spliced in: the fast check
   (M1's tool), then the place's reaching test cases. Each place's reaching test cases are split by a seeded hash
   into a check half (decides acceptance and the remake) and a held-out half (M8's grade, which the writers and the
   check never see). Both halves run at every try and are logged, so tries against all tests can be recomputed.
5. **Writer and looks.** Writes on her build's write model, Sonnet 5.5, at the shipped effort, as 3-U's one-request
   arm, the answer carrying D201's trace. Looks on Opus 5.5 as built: the open question and the witness check, two
   looks on every accepted place; plants: 57 a job kind (171), each looked at in both forms.
6. **M6 arms.** One effort lower for writes and looks on 50 of the places; 50 places written again behind the
   short shared part (half the template's entries, keeping the place's own and those it reads).
7. **M7.** The template's order of leaning stands for the plan's order. A place is eligible at a fraction f of the
   template (1/4, 1/2, all) when its own entry and the entries it reads lie inside it; its f is drawn among those it
   is eligible for, in equal thirds where it can be.
8. **M29.** The places one request and one remake leave (acceptance by the check half). Fewer than 40: top up from
   the pool, in order, until 40 or 120 more places. Each gets a plain Claude Code session (the first packet's set-up)
   in the reference copy with the place set back, told the place, its entry and the two verdicts, its write set the
   place; and beside it one Opus request on the remake's view. Session limit 30 minutes (1.5 times D207's 20-minute
   line, so a breach can be seen).
9. **M30.** On M29's places: the authors' text of the place with every other place of its job set back; its check
   run; fails, and whether the failure names another place.
10. **M9.** 19 plants on each of the six jobs' reference trees (57 a codebase), each through the job's judge with the
    job's own new tests.
11. **C5 (M19, M20).** Eight Black jobs: black-pr08 (22 places), black-pr07 (68), black-pr04 (102), black-pr06 (147),
    black-pr10 (217), black-pr11 (485), black-pr01 (493), black-w2-4 (795). For each: the scan as built; the scan
    packed ten questions a request; the plan request at standard output twice and at fast output once, all three
    on the as-built scan's answer; every entry's arrival time.

## What this choice cannot show

- TypeScript in C5; plan sizes above 795 places; a Go codebase; Vue core in C4.
- D197's clustering by entry (one place an entry in the template).
- The plan as a model writes it in C4 (the template stands for it in M7).
