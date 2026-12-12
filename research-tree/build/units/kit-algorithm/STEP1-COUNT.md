# Step 1: which of the owner's jobs can speed up at all under the kit (1 December 2026)

Measured from his Claude Code transcripts on this PC (221 sessions, 4,978 helper transcripts, 72 project folders;
October to 1 December 2026). No run, no model, no network. Scripts and outputs in this folder: `count-jobs.mjs`
(per-job facts, `jobs.jsonl`, `constants.json`), `classify.mjs` (the classes, `classify.txt`,
`jobs-classified.jsonl`). The Mac projects of the kit's evaluation are not on this PC and are not counted.

## What is counted

- **A job** is one prompt the owner typed (`turnOrigin` human, or a plain prompt in the older format) and everything
  the session and its helpers (linked by tool id, else by prompt id or time) did until his next typed prompt. Messages
  from helpers, other sessions and the app belong to the job they arrive in. 972 jobs.
- **Active time**: the time covered by events of the session or any helper, a silence over 30 minutes not counted.
  **Work after the first write** (W): the same, summed over the session and each helper, from the first file write
  on. **Front** (F): active time before the first file write.
- **Files written**: distinct paths of Edit, Write, MultiEdit and NotebookEdit calls (writes made through the shell
  are not seen). **Code**: a file with a programming-language extension. **Research projects**: this repository,
  the research runs, the scratch and Codex folders; the rest are product projects.
- **Constants, measured here**: a helper's start s = 4.2 s (median of 908: spawn to its first reply); a landing check
  S = the median test command of that project (all projects 0.96 s, 2,182 commands; the clinic 10.9 s).

## The class (Fable F1, made countable)

F1 says a job speeds up only if it splits into units that are independent, each large enough to pay the split, with
a check that can judge each one. From transcripts the independence of the parts is not a fact, so every assumption is
taken in the kit's favour, which makes each share an **upper bound**: all work after the first write divides into
p equal independent units, p at most the number of files written and at most 16; a unit costs only s to start (no
re-reading, no clash, no token price); one landing check S. Solo = F + W + S. Kit = F + W/p + s + S (landings
overlap the work: "loose") or + p·S (landings one at a time). A job "can speed up at all" if some p gives kit < solo.

Two observed classes beside it: the job ran tests (a check existed), and the job already ran two or more helpers or
sessions at the same time (the parallel parts existed and were run by hand).

## Result

| | all jobs (972; 407 h; 17.5 B tokens) | product jobs that wrote code (210; 247 h) |
|---|---|---|
| wrote no file (questions, reading, reviews) | 48 % of jobs, 12 % of time | none by definition |
| wrote one file | 14 %, 10 % of time | 8 %, 2 % of time |
| could speed up at all (upper bound) | 38 % of jobs, 78 % of time, 90 % of tokens | 92 %, 98 % of time |
| 1.5 times or more (upper bound) | 30 %, 75 % of time | 82 %, 96 % of time |
| 1.5 times or more and ran tests | 10 %, 40 % of time | 31 %, 55 % of time |
| already ran 2+ helpers or sessions at once | 26 %, 69 % of time | 61 %, 78 % of time |

Among the jobs that could reach 1.5 times: the median share of time before the first write is 5 %, the median number
of files written 9. Research projects alone: 73 % of jobs wrote at most one file (48 % of their time).

## What it says

1. **By count of requests the speed-up class is narrow; by time it is where the work is.** About six in ten of his
   requests write at most one file: no design can speed them up, so for them the only right result is no cost added
   (the analysis, section 1). They hold about a fifth of his active time. The rest of the time sits in large jobs that
   write many files, and most of that time is in jobs where the model already ran helpers or sessions side by side.
2. **The check is the narrow part.** Only one job in ten is both large and has tests that a landing check could use
   (four in ten of the time). For the rest, a unit's acceptance has no fact behind it: this is Codex's finding 3 and
   Fable's F11 on the ground. The algorithm must treat "no check" as a state of its own, not as a pass.
3. **Upper bounds only.** The independence of the parts, the true fixed cost of a unit (about 59,000 tokens and its
   own reading, hc1-0104, against the 4.2 s start counted here), full-suite landings (120 to 596 s on this
   repository, against the 1 s median test command) and clashes all lower these shares. A job's real speed-up needs
   a run; this count only says where it cannot come from.

Not counted: writes made through the shell; the Mac projects; whether two units of a job would clash; time waiting
on a person inside a job (permission prompts) is counted as active when under 30 minutes.
