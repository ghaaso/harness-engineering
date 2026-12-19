# Packet 2: single requests, the scan and plan request, and the checks (index)

> **Not sent, and not to be run on her machine (note added 11 December 2026).** The owner: "we dont have her machine". What is written here for the teammate's machine is open again; a measurement from it runs on this PC or not at all. Current facts: `research-tree/build/KIT-CURRENT-FACTS.md`.

Thirteen measurements the kit's designs need before any pipeline is rebuilt, run on your machine with your build's
request code, on public codebases (Hono, Vue core, Black). None needs the pipeline. Everything you need is in this
folder and in the first packet's job folders (`c2-packet/jobs/`); the points that are open are yours (`PROTOCOL.md`
section 9).

## Files, in the order you use them

1. `PROTOCOL.md`: set-up, the checks of a place, the four stages step by step, when each stops.
2. `places/`: `places.json` (1,076 places of eight jobs with their line spans, kinds, samples and counted reach),
   `templates/<job>.json` (the shared part of each of the six Hono and Black jobs), `c5-jobs.json` (the eight Black
   jobs of stage B with fetch commands and request texts), `session-request.md` (the request of stage D),
   `SUMMARY.md` (counts).
3. `tools/`: `places.mjs` (`--verify <clone> <job>` checks your clone against the list), `plant.mjs`,
   `fastcheck-ts.mjs`, `fastcheck-py.py`, `reach.mjs`; the first packet's `c2-tokens.mjs` for session tokens.
4. `LOGGING.md`: every field to log, and where to push.
5. `work/DESIGN.md`, `work/BUILD-REPORT.md`: why these choices, how the lists were made (for reference).
6. `PREDICTIONS.md`: written before any run (for reference; you need not read it).

## The measurements, their size, what each settles

Ids are the owner's table's. Tokens are estimates from your logs and unit stage; the stop is where the stage halts.

| stage | id | what is run | on what | tokens | machine time | settles |
|---|---|---|---|---|---|---|
| A | M1 | the warm fast check of one place's unit, warm and cold | 50 places of each of Hono, Vue core, Black | 0 | about 1 h | the check seconds a place, which set the check slots |
| A | M3 | every test file alone, with coverage, then the reaching tests of 50 places a codebase alone, 4 and 16 at once | the end trees of the first packet's eight jobs | 0 | about 13 h (stops at 24) | check seconds, reach, whether checks slow one another |
| A | M9 | 114 planted faults through the job's judge with its own new tests | six Hono and Black jobs | 0 | about 3 h | whether the whole check already catches what a look would |
| B | M19 | the scan and the plan request alone, each plan entry timed | eight Black jobs of 22 to 795 places | about 22 M (with M20) | about 3 h | the time before the first place, against job size |
| B | M20 | the scan packed ten questions a request; the plan request at fast output | the same eight | within M19's, plus 2 plan requests a job: about 25 M in all (20 to 40; stop 40) | in M19's | whether fast output and packing pay |
| C | M4 | one request a place, a remake, two looks | 200 places, 100 Hono and 100 Black, six jobs | about 14 M (with M5, M7, M8) | about 9 h for C | tries a place, places left, how tries fail together, the look's time |
| C | M5 | 171 planted faults given to both forms of look | accepted places of C | inside M4 | inside C | which form of look catches, and how much |
| C | M6 | the four parts of every request; one effort lower on 50 places; 50 places behind half the shared part | places of C | about 3.5 M | inside C | the request's time by part, effort, the shared part's size |
| C | M7 | places written with a quarter, a half or all of the template out | inside the 200 | 0 extra | inside C | whether releasing places early costs tries |
| C | M8 | accepted changes graded by held-out tests | the 200 | 0 extra | inside C | the share of accepted changes that carry a fault |
| — | | stage C in all | | about 17 M (12 to 21; stop 21) | | |
| D | M29 | a full session on each place one request and one remake leave; one Opus request beside it | 40 to 60 places, both codebases | about 9 M (6 to 14; stop 14) | about 10 h | how often the last session also fails (g), its time, the order of the alternates |
| D | M30 | the same places with every other place of the job set back | the same places | 0 | about 2.5 h | how often a check's path holds another place of the job |

**Total asked of your account:** about 55 M tokens (38 to 75 M; the whole packet stops at 80 M), about 0.9 of a weekly
meter point at about 62 M a point. **Machine time:** about 40 hours (30 to 55), most of it Black's test suite.

Not in this packet: the plain-session runs (first packet), the requests-in-flight tests (run on the owner's account),
and the measurements that need a built pipeline or wait for the architecture to be settled.

## Steps

1. Set up once (`PROTOCOL.md` section 0), including your build's four additions.
2. Stage A, B and C in the order you choose; stage D after C.
3. Push each stage's logs as `LOGGING.md` says before the next stage starts.

## Where you push

Your own branch `work/kit-packet-2-runs`, made from `main`, folder `packet-2-runs/`.

## What you settle yourself

How your build is called for each request and how its additions are made; the prompt wording, the same for every
place and arm; the order of stages A, B and C and their hours; runtimes and install problems of old commits;
isolation; anything these pages do not list.

The predictions file is to be sealed by a commit on the owner's line before the packet is sent.

DONE
