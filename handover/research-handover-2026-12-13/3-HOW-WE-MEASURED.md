# How we measured (6 to 13 December 2026)

The methods behind the figures in this folder, so that each can be read, checked or done again. The programs named are
in `records/` (see `records/INDEX.md`) or in the repository at the path given there.

## What every piece of work was judged by

Seven measures, the repository's own: throughput, efficiency, token count, token cost, time taken, quality,
hallucinations. Tokens are reported, not money. A result on one repository is a result about one form on one
repository: what was not tested is said, and no family of methods is ruled out after one experiment
(`records/method/CLAUDE.md`).

For the session tree the owner set the measure on 11 December: output quality (rot, hallucinations, repeated
mistakes, finished work) is the pass rule; cost is a guard, no higher than a regular session's. The kit's part is
speed; saving tokens is a separate part of the pipeline. A part is judged on its own purpose.

## Places, counted places, and pace

- **A place** is one part of a definition that a change touches outside tests. A counting program finds the
  **counted places** of a finished change from the diff and the code's structure (`records/kit/4-results-and-tools/kit-positions/`,
  `kit-jobs/`). A plan's places are whole definitions; a plan's count times about 2.7 (2.0 to 3.6) gives counted
  places [c].
- **Pace**: b = (T − 150) / n seconds a counted place, where T is the plain session's wall time from start to its
  last action and n the counted places; 150 s is the formula's assumed time before the first edit (measured: 98 to
  488 s). Written into each run's brief before the run.
- **Through one hand**: the share of the work on the heaviest chain of places that depend on each other (a ring goes
  to one hand). Read two ways: with the outlines of definitions trusted (only declared dependencies count), and
  cautiously (reads of shared state count as links).

## Judges

A job's judge is the end's own tests laid over the start. It counts only if proved: it must fail on the start and pass
on the end, run in a container with the network off, before any model touches the job. A run is scored by the judge
on the tree the session leaves. The session is given the end's tests as part of the request (a strong guide; a known
limit). For the session tree's tester the judge is programs only, on checks no session sees, each check proved to pass
on the reference and fail on a changed version (mutants).

## The pass line

For a job to pay, the split must beat the plain path with every term at its upper value. `passLine`
(`records/kit/8-formula-programs/scripts/final/measured/passline.mjs`; the formula programs live outside the
repository in a sandbox folder on the owner's machine and are copied here with their written tables; its outputs are
quoted in `records/kit/1-current-facts-and-plan/KIT-CURRENT-FACTS.md`, section 4c) gives, from the counted places,
the share through one hand and the whole check's seconds, the pace a plain session must be slower than. "Pays" means
the gate leaves the plain session and the median speed-up is at least 1.5.

## Predictions sealed before runs

Before a timed run the coordinating session wrote its prediction and the verdict rule into the brief and took the
SHA-256 of the brief (or of a predictions file); after the run the hash was checked unchanged. The predictions made
this way were refuted three times out of three (`1-WHAT-WE-TRIED.md`, 1.12 and 1.16). The packet prepared for your
test has its own sealed predictions (`records/kit/6-unseen-code-test-packet/PREDICTIONS.md`, its hash in that
folder's `README.md`).

## The runner of a plain session

`records/kit/6-unseen-code-test-packet/tools/run/run-session.mjs` is the form given to you; the owner's runs used the
same form. Claude Code in non-interactive mode (`claude -p`), the request on standard input, `--output-format
stream-json`, permission mode acceptEdits, Bash, Edit and Write allowed, web tools denied, no outside tool servers.
Environment variables beginning CLAUDE, ANTHROPIC_ or AI_AGENT are removed (so the session inherits nothing from the
session that starts it), then `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0` is set (since 13 December; see
`2-WHAT-WE-FOUND.md`, A6). Each run is cut at a set time and at a set token count by a watcher that sums the run's
transcripts each minute, helpers included. The job's start is a one-commit history of the start state, so the
session cannot read the end from history.

## Counting tokens

Tokens are counted from the transcripts, once per message id (a message written several times in a transcript counts
once): input + cache creation + cache read + output, helpers' transcripts included. Helpers' own estimates of their
spend ran at about half of this count and were not used. The weekly meter was read before every fan-out; 32.4 M counted
tokens moved the all-models meter by 2 to 3 points on 11 December.

## Counting from records, without a model

- **The positions count**: 900 ordinary changes of Black, Hono and Vue core; which code places each touches and which
  depend on which; the bound on speed-up by lines and by places (`records/kit/4-results-and-tools/kit-positions/`).
- **The large jobs**: 57 whole large pull requests and early history; how each cuts on both readings
  (`formula-paper/COUNT-LARGE.md`, `kit-fields/PIECES-COUNT.md`).
- **The cut under real plans**: nine blind plans of three long stretches, counted against the authors' change; the
  method sealed before any plan (`kit-cut/CUT.md`).
- **His own long tasks**: transcripts of his projects split into writing, model work, commands, tests and waits
  (`kit-own-pace/OWN-PACE.md`).
- **The logs of your kit v3 runs**: every request, check, look and wave timed; each failing whole check re-read from
  its own output (`formula-paper/C1-LOGS.md`, `records/kit/2-state-files/KIT-ROUNDS-REDO-STATE.md`).

## Formula and emulator

The speed-up formula takes the places, the largest connected piece's share, the longest chain, what a place costs the
plain session and the split, the widths served, and the fixed parts; it has no input of time (a job's length is
never a cause of a speed-up; hours are a result). Of its 40 inputs 23 are assumed. The emulator replays a design's
stages with a run's counts. Both are estimates: checked against left-out runs they miss by about 1.8 and 2.4 times.

## The session tree's tester

A donor session does a long job a step at a time. At step boundaries it is copied; from each copy point the same next
step is done four ways (the session itself, a copy summarised first, a fresh window started by the tree, a fresh
window with nothing). The judge scores every step on hidden checks. A job must grow the window about 30 K a step to
reach compaction. The plan, its protocol (frozen before the shake-down) and its departures list are in
`records/session-tree/`.

## How the work was run and recorded

- One state file a session (where it stands, its cap, what it read), a results file a piece ending with the line
  DONE, designs written as hypotheses with the alternatives for each decision and what would refute it, passed by the
  owner before any build (`records/method/RESEARCH-METHOD-RULES-2026-11-25.md`).
- A mechanism is carried from the field that solved the problem, learned from that field's teaching material first;
  the session that designs reads the material in full itself (`records/method/learning-notes/`).
- Models by kind of job: Haiku to locate and extract, Sonnet to read, run and build ordinary code, Opus to build
  invariant-sensitive code, analyse and coordinate, Fable to coordinate coordinators
  (`records/method/ORCHESTRATION.md`).
- Experiments in containers with the network off; nothing installed or downloaded without the owner's word, except
  teaching material of a scope at least the task's.
- Private repositories named by letter only; their code and commits never enter the repository.
- Rules enforced by hooks where possible; what each enforces and cannot see: `records/method/ENFORCEMENT-TABLE.md`.

DONE
