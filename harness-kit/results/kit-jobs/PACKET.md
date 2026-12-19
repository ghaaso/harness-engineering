# The packet of test jobs in code the models have not seen (12 December 2026)

Stage 2 of `research-tree/build/KIT-PLAN-TO-THE-END-2026-12-11.md`. Session 0609455f (Opus, kind orchestrate) with
four Sonnet helpers; state `research-tree/build/KIT-JOBS-PACKET-STATE.md`. The job folders, their scripts, the key to
commits and every raw list are outside every repository (they hold private code and names):
`C:/Users/User/Documents/projects/research-runs/kit-jobs/packet/` (`HELPER-BRIEF.md`, `B-RESULTS.md`, `A-RESULTS.md`,
`A-AND-REQUESTS.md`, `count/COUNT.md`, `count/passlines.json`, one folder a job). Projects are named here by the
letters of `SOURCES.md`: A, a field-service business app (a Python server and a JavaScript web manager); B, a small-
business inventory and accounts web application (one Python package). **No model was timed; nothing here is a pace.**
Marks: [m] measured in a run here, [c] computed by a program, [mine] this session's reasoning.

## The answer

**Five jobs, all five with a proven judge**: three that the pass line says can pay if a plain session is slow enough
(two stretches of B, one of A), and two that should not (a small single change of B, a mid-size single change of A).
Both repositories are in. Every judge was run in containers with no outside network: the tests fail on the state a
session starts from and pass on the authors' end, and no test fails on the authors' end [m].

| job | structure | counted places (n_s) [c] | tests at the end | judge tests [m] | whole check, s [m] | pace needed to pay, s a place, at 3 to 12 % / 31 % through one hand [c] | plain minutes at that line [c] |
|---|---|---|---|---|---|---|---|
| B-W3 | 20 main-line entries: six separate slices and their follow-ups, each adding new modules to one package | 2,032 | 1,791 | 710 | 436 | 1.3 / 2.0 | 49 / 72 |
| B-W2 | 20 main-line entries: three slices on one posting kernel, with their gates | 1,039 | 1,221 | 445 | 144 | 1.6 / 2.2 | 34 / 44 |
| A-W8 | 20 squashed changes across server and web, two trees that do not import each other | 758 | 1,435 server + 289 web | 688 (584 server, 104 web) | 170 | 2.1 / 2.8 | 33 / 41 |
| A-T1 | one squashed change, server only, most of it in one service (bill revisions, one bill writer, one money chain) | 146 | 1,502 | 332 | 208 (median of 3 runs) | 5.6 to 6.0 / 6.8 | 20 / 22 |
| B-F1 | one merged change of two commits, five code files (opening pay balances, pay-page findings) | 27 | 2,203 | 21 | 290 | 16 to 20 / 37 | 13 to 15 / 22 |

The pace needed is `passLine` of stage 1c (places that need thought, 16 lanes, 4 slots, the gate's 1.5 at the median)
with each job's own places and measured check. The middle of his own long tasks was 21 s a place [record:
`OWN-PACE.md`], far above the three paying lines; whether a plain session is that slow on these jobs is what stage 3
measures, and nothing here says it.

## Why each was chosen (by structure, never by hours)

- **B-W3, should pay**: the widest spread of standing-alone work in his code. Six slices built one after another, each
  a new module of its own; at file level 49 pieces, 48 of them alone [record: `SOURCES.md`]; the count's optimistic
  reading: 1,836 pieces, the largest 3 % of the code lines [c].
- **B-W2, should pay, a second shape**: fewer, larger slices that all post through one shared kernel, so ties run
  through one module; 958 pieces, the largest 8 % [c].
- **A-W8, should pay, the other repository**: two trees in two languages that can be written apart, the server's
  interface settling the web's checks; 456 to 464 pieces, the largest 10 to 11 % [c].
- **A-T1, should not pay**: chosen as one tied piece (one service file carries most of the change). The count does
  not bear that out: its optimistic reading gives 132 to 141 pieces, the largest 6 %, as loose as the stretches. It
  stays out for its size instead: 146 places need 5.6 to 6.8 s a place at a plain session of about 20 minutes.
- **B-F1, should not pay**: a single change a plain session does fast; 27 places need 16 to 37 s a place.

## What was proved for each judge

- **How**: the whole suite twice in the job's image, (1) the base tree with the end's test files laid over it and the
  removed ones deleted (the state a session starts from), (2) the end tree. Judge tests fail or do not run in (1) and
  pass in (2). Most judge tests in the stretches are tests that cannot even load at the base, because the modules they
  test do not exist yet (B-W2 428 of 445, B-W3 698 of 710, A-W8 452 not collected) [m].
- **B**: on the inventory app's own test image already on this PC (packages of 6 November) and its PostgreSQL 17
  image, on an internal Docker network with no route outside. Nothing failed for the packages' date; every base
  failure is a module or name the change adds [m]. B-F1 runs as its end commit's own check does (six workers, then a
  serial pass); B-W2 and B-W3 in one process, as theirs had no parallel runner yet.
- **A**: after the owner's word "Yes, fetch both" (relayed by the coordinating session), two images were built: the
  server's runtime image on this PC plus pytest and pytest-asyncio (1.9 MB fetched), and Node 22 with the web lock's
  packages (46 MB fetched, 191 MB installed). Nothing else was fetched; every test run was network-off.
- **Flaky tests**, run again and left out of the known-failing lists: one test of B-W2 and B-W3 fails when a random
  code contains "40"; one of A-T1 failed once in three runs with an expired token [m].
- **Left out of the judges**: lint, type checks, import rules, A's mobile tests and ops tests. A session that passes
  the judge may still fail the authors' full gate.

## The design documents already in the base (left as they are)

Each job folder's `DESIGN-IN-BASE.md` lists them: B-W3 34, B-W2 27, B-F1 51, A-W8 15, A-T1 16 documents. In B the
implementation plan, the domain and data model and the wave board describe the slices ahead of the code; the slices'
own decision records and task folders are not yet in the base. In A no document in the base states the stretch's
design (its ship plan lived on a branch not in the base); A-T1's base has a skill page with a row for the change. A
session on a B job can read much of what to build before writing; that is part of what its pace will measure.

## What the packet cannot show

- **No pace.** Whether a plain session is slow on these jobs is unmeasured; the lines above say only how slow it
  must be.
- **Through one hand is unsettled.** The count's optimistic reading puts the largest piece at 3 to 11 % of the code
  lines on the three stretches; its safe reading at 81 to 93 % on every job, including the small ones [c]. Neither is
  the ring-or-chain bound of the carried design (D274); the chains program was not run on these jobs. The pass lines
  are given at 3, 12 and 31 %; at the safe reading nothing pays.
- **The count of the three large jobs used a repaired copy** of the rules step (it pruned links as they were made, so
  the heap did not run out at 16 GB). On the two small jobs the repaired copy gave the same records link for link as
  the original [m]; on the large jobs the original cannot run to the end, so their equality rests on the same pruning
  order [mine].
- **The judges hand the session the end's tests**, as the first packet did; the session sees what it must pass.
- **Packages**: B's ends of 3 and 4 November ran on the packages of 6 November; A's server ran on its runtime image's
  packages (built from a later commit), not a reinstall at each end. No failure traced to either [m].
- **Two repositories, one author, models' own style**: most of this code was written by Claude sessions in 2026; the
  code is unseen, its habits are not [record: `SOURCES.md`]. The third repository (co-written with his teammate) is
  not used.
- **Whole checks are one machine's seconds** with the database beside it; B-W3's 436 s is one process.

## Tokens [counted by the hooks]

25.0 M by `kit-tokens` (once a message id) at the writing of this page: the session 12.8 M (its window ran long; a
successor could not be started from a child session), the helpers 4.2 (B judges), 3.3 (count), 2.7 (requests, A
folders, design lists), 2.0 (A judges). The cap of 25 M was reached with this page; work stopped here. Usage meter 84 %
of the week when the last helper started.

DONE
