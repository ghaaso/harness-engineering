# Testing the kit's design on your own code: start here

**What this is.** The kit does one coding job as many model calls or sessions at once, to finish faster than one
plain Claude Code session. Since your kit v3 test (which lost to a plain session, for reasons found in its build), the
design was redone from the ground up: it is on paper, with a formula that says when it pays. Nothing of it is built.
On 11 December the sessions on well-known open code turned out to write largely from recall, so every further test is
on code the models have never seen. Your projects are such code. This folder lets you run the test on them, on your
machine and your account, without anything outside the folder and without asking anyone.

**What you get from it.** On one machine: how fast a plain session is on well-known code beside code the models have
not seen (the anchor against your jobs); whether your jobs split the way the design needs; whether any of them is slow
enough for the design to pay, by the formula's sealed figure; and, if two pay, the design's route run by hand against
a plain session. Your numbers join the owner's (his own code is being tested the same way), so the test jobs come from
more than one person's code.

## Read in this order

| file | what it is |
|---|---|
| `README.md` | this page |
| `DESIGN.md` | the design in plain words for the person who built kit v3: stages, gate, formula, what changed since v3 and why; the full documents and the picture in `design/` |
| `FINDINGS.md` | what was found, each with how it is known, on what code, which machine and when; what has not run at all; figures no longer to be used |
| `ROAD.md` | your steps: the anchor, your jobs, the plain pace, the split, the seal, the route by hand; when to stop after each, what each costs in tokens, and whether it has ever run |
| `FAULTS.md` | the faults already made in this work, what each cost, and what in this folder guards against it |
| `PROTOCOL.md` | how every timed run goes: machine, Claude Code set-up, model, isolation, one run step by step |
| `LOGGING.md` | what you keep on your machine, what you push (numbers and run sheets only), where, and the run sheet |
| `PREDICTIONS.md` | the numbers written before any of your runs, each with the measure it is read by |
| `MESSAGE.md` | the message that brought you here, with the commands that fetch this folder |
| `tools/run/README.md` | the run tools: image, reference, prepare, container wrapper, judge, session runner, snapshots, tokens, numbers |
| `tools/split/README.md` | the planning session's prompt and its checker, for the split |
| `tools/route/README.md` | the route by hand: the unit's prompt and the landing |
| `tools/count/README.md` | the counting programs: counted places of a job, and which languages they read |
| `tools/formula/README.md` | the formula's program: the pass line and the speed-up for any job; the counts on a plan |
| `anchor/hono-w1-3/JOB.md` | the well-known job for the anchor, with its run on the owner's PC |
| `jobs/TEMPLATE/README.md` | how to turn a stretch of merged changes in your repository into a job |

## The order of the steps

1. Set up once (`PROTOCOL.md` sections 1 to 3): Claude Code's own configuration folder, the model id, isolation,
   Docker, node 18 or later. The tools need node and Docker only.
2. The anchor: the Hono job, one plain run (`ROAD.md` step 0).
3. Your jobs: four to six, each with a judge proved by a run, counted (step 1). Stop if fewer than three.
4. One plain run a job (step 2). A job is out when even 1.83 times its pace is under its pass line.
5. Three plans a job that passed (step 3).
6. The seal: each job's figure from its pace and split, pushed before anything else runs (step 4). Stop unless two
   jobs pay.
7. The route by hand on one job that pays and one that should not, two runs a side (step 5).

Push after every run (`LOGGING.md`). Stop at your cap at any point and push what you have: a stop is a result.

## What is yours to settle

Your repositories and which jobs; the isolation of the sessions; the hours; your images and runtimes; your token caps
(prices are in `ROAD.md`); your branch's name; whether to read `PREDICTIONS.md` before your runs (better after); how
to provide a parser if the counting programs do not read your language (`tools/count/README.md` says what they read);
and anything these pages do not list. Nothing here waits for anyone: decide and write down why in the run sheet.

## Where you push, and what

Your own branch of this repository, made from `main`, with one folder per run under `unseen-code-results/`
(`LOGGING.md`). You push numbers and run sheets: the tools compute them on your machine from your transcripts, so the
code, names and logs of your projects never leave it.

## The seal

The SHA-256 of `PREDICTIONS.md` is 0f3a09030f956bfbfefdb12de5be8983cc8814ca888f22168ffc1413fe2baca5; the commit on
the owner's line that carries it is the seal (`MESSAGE.md` shows how to find it).

DONE
