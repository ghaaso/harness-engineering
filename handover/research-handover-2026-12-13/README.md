# Research hand-over, 6 to 13 December 2026: what was tried, why, how, and what was found

For Eashah, from Bilal. Written on 13 December 2026, when the work stopped at the weekly usage limit (the Fable
allowance used up, all models at 90 % until 17 December).

## Why this folder exists (his words, as he said them)

> So what I want you to do here is, since the fable limit has been reached, we can't work further on this. I want to
> give all of my results and the detail of all of my work to my teammate so that they can carry onwards in their own
> way. Not give them a plan or anything of that sort. Give them what we tried, what the results came out, how we tried
> it, why we tried it, and the things that we discovered. Like you mentioned previously, things like that Claude Code
> has memorized open source repos. That is why it is so fast. Whether that's true or not, regardless of that, things
> we've discovered, all of the detail that we have been working on for the past week. I want everything in one folder
> and have it sent to uh, my teammate.

So this is an account and its records. **It is not a plan.** Nothing here says what you should do next; the work is
yours to take on in your own way. Some records contain plans (briefs, a plan with stages, the packet prepared for
your test): they are kept as the record of what was intended at the time and why each step was taken, not as
instructions.

## The question the week worked on

How to make AI coding agents faster, cheaper and more right than one plain Claude Code session. Three lines of work:

1. **The kit**: one coding job cut into pieces that model requests or sessions do side by side, meant to finish
   faster than one plain session. Most of the week went here.
2. **The session tree**: keeping a session's output good as its window fills (a fresh window started at the right
   point, against compaction). Judged on quality, with cost no higher than a regular session.
3. **The session tool**: the program that shows the owner his running sessions, reviewed and repaired.

## The short answer

- **Nothing built this week beat one plain Claude Code session.** The one real test of the kit (kit v3, your build,
  8 pairs on 5 Go jobs) lost: 454.8 minutes against 102.3, 98.5 M tokens against 29.9 M; 5 of 8 jobs handed back
  against 8 of 8 [m].
- **A plain session is far faster than every design assumed**: 1.3 to 2.2 seconds a counted place on long jobs,
  measured on four jobs; the designs had assumed about 180 seconds a place; every prediction of its pace made before
  measuring was refuted [m].
- **Memorised open-source code.** On well-known open-source repositories the sessions did write partly from memory
  of the finished code, and one refused to reproduce code as a safety stop [m]. But the first run on code no model can
  have seen (one of the owner's private repositories) was just as fast: 1.50 seconds a place [m, one run]. So recall
  was real but did not explain the speed on that job. One run; not settled.
- **Plain Claude Code already splits big jobs by itself**: on both jobs in unseen code it started three helper
  sessions of its own [m], at 1.4 to 1.9 M tokens a minute against 0.6 M without them [m].
- **On the owner's real long tasks the time is not in writing code**: writing edits 9 % of the active time, the
  model's own work 38 %, shell commands about half [c]. Splitting the writing could give at most about 1.4 to 1.6
  times there [estimate].
- **How jobs cut**: a typical small change is one connected piece [c]; large jobs can cut into many pieces under real
  plans, but reads of shared state with no declared type may tie them together, and the two readings (0.8 % or 28 to
  43 % of the work through one hand) were never reconciled [m, c].
- **The formula and the emulator** that predicted speed-ups miss by about 1.8 and 2.4 times [c]. The final design
  (1.4 to 4.1 times on paper) was never built or tested.
- **Session tree**: the trial's "+48 % tokens against compaction" was partly faults of the build and the test (an
  estimated 12 to 37 points) and was judged on the wrong measure; a tester that judges quality was designed, built
  and shaken down; its comparison (stage 1) never ran [m, c].
- **Session tool**: an outside review found it not useful (easier than Claude Code for 2 of 14 everyday jobs); it was
  repaired over three days; the closing run held 70 of 119 automatic checks, and the fifteen picture checks are not
  settled [m].

## How each fact is marked

[m] measured on real runs; [c] counted or computed by a program from records (an estimate, not a test); [r] our
reading or reasoning; [q] quoted from a source. "One run" means one run. A figure without a mark is a count of
things in the records.

## The folder

| file | what it holds |
|---|---|
| `1-WHAT-WE-TRIED.md` | every piece of work in order, each with why, how, and what came out |
| `2-WHAT-WE-FOUND.md` | the findings one by one, each with how it is known and what it cannot show; then what went wrong in how we worked; then what is not known |
| `3-HOW-WE-MEASURED.md` | the methods: counted places, judges, the pass line, sealed predictions, the runner, how tokens were counted, the tester |
| `4-THE-FORMULAS.md` | the mathematics written out: the plain session's pace, the first speed-up formula with every term and what overturned it, queueing for the checks, the final pipeline's formula, the pass line, the Amdahl rule for tasks, how a change cuts (pieces, chains, bounds), the emulator, and what the mathematics can and cannot say |
| `5-THE-EXPERIMENTS.md` | all 19 experiments of the week, each with its question, its prediction (sealed or not), set-up, what was measured, the result against the prediction, its limits and records |
| `records/` | copies of the records behind all of it (state files, designs, results, tools, briefs, the packet prepared for your test), by line of work; `records/INDEX.md` lists every copy with its path in the repository |
| `make-records.mjs` | rebuilds `records/` from the repository (run it from the repository's root) |

Reading order: this file, then `2-WHAT-WE-FOUND.md`, then `5-THE-EXPERIMENTS.md` and `4-THE-FORMULAS.md` (the
experiments and the mathematics, a large part of the work), then `1-WHAT-WE-TRIED.md` where you want the story in
order, then the records they point to. For the kit, `records/kit/1-current-facts-and-plan/KIT-CURRENT-FACTS.md` is the single file of
current facts: where an older record says something else, that file is the later word.

## What is not in this folder, and where it is

- **The owner's private code.** The jobs in unseen code come from two of his own repositories, named A and B
  everywhere. Their code, their commits and the key from letters to repositories stay on his machine.
- **Raw run logs and transcripts** (the runs on A and B, the tester's run folders, the logs of your kit v3 runs that
  were measured here): on his machine, outside every repository. Every figure taken from them is in the results files.
- **Downloaded teaching material** (course notes, documentation): third-party texts are not copied into the
  repository, which is public. Each state file that used them gives the source address.
- **Nine files left out because they carry private paths or data taken from his own session logs**:
  two state files of the timed runs on unseen code (`KIT-PLAIN-UNSEEN-STATE.md`, `KIT-PLAIN-UNSEEN-B-W2-STATE.md`;
  their results are in `records/kit/4-results-and-tools/kit-plain/PACE-UNSEEN.md`), the judge script for A and B,
  two job lists, a table of constants and a measurement file built from his session logs, and two data files of the
  session tool's first page. Data files (`.json`, `.jsonl`) were not copied at all; the results files give their
  figures. None of these is needed to follow any result here.
- **Earlier hand-overs to you** are in the repository beside this folder: `handover/context-tree-build-2026-12-02/`,
  `handover/model-build-2026-12-02/`, and `handover/kit-v3-build-2026-12-10/` (the last is also copied into
  `records/kit/7-kit-v3-build-plan/`).

## The repository

`https://github.com/ghaaso/harness-engineering`, branch `bilal/build` (everything of the week pushed on 13 December
2026). In the repository this folder holds the account, the index and the script; the zip you were given holds the
copies as well.

DONE
