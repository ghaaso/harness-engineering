# Brief: the eight C2 jobs, chosen by the rule below, and what the teammate needs to run each

Kind run, Sonnet. token limit 3.5 M (expected about 2.2 M, basis r57-0173). Stop at 70 tool calls. Keep each shell call
under 240 s; longer work runs in the background with a log, and you wait for its notice (never poll, never sleep). If
your window nears its line, write what is left at the end of SELECTION.md and return.

The owner's words: the quotes at the top of `briefs/C2-PACKET.md` and `OWNER-WORDS.md` (both in
`research-tree/build/units/formula-paper/`); they outrank this brief. His standing word on a hand-over to his teammate:
she is left nothing to ask; sources public, each with a fetch command; open points are hers to settle.

P = `research-tree/build/units/formula-paper/c2-packet/`; K = `C:/Users/User/Documents/projects/kit-sandbox/`.
Read: `COUNT-LARGE.md` (formula-paper folder); in K, `scripts/v2/formula/large/` (select, count, apply, apply-stream)
and `runs2/formula/large/` (selection-*.json, apply.json, records-*.jsonl: Hono's is 786 MB, read it in pieces as
apply-stream.mjs does); the header of `scripts/v2/formula/formula-v2.mjs`. The count's logs name the whole local clones.

Not to do: change any existing program or output (new programs go in `K/scripts/v2/formula/c2/`, new outputs in
`K/runs2/formula/c2/`); install, download, run a model, run a job's tests, commit, push.

## Settled (copy this section first into P/work/SELECTION.md, before computing anything)

1. Tests are given. A job's working copy is its base commit's tree with the end commit's test files and test fixtures
   laid over it (test files absent at the end removed); the session writes everything else. Tests and fixtures are what
   the count's own classifier calls so. The session's places n_s = the job's places outside test files (the record's
   nodes without the test flag; config places stay in).
2. Candidates: the 57 counted jobs, and the union of two or three consecutive counted early-history windows of one
   codebase (base of the first, end of the last; no uncounted window inside). A union's n_s is the sum of its windows'
   n_s, flagged as an upper bound.
3. Predicted minutes of a plain session = (150 + b n_s)/60. Eligible: 60 minutes or more at b = 7 s (the plan's rule;
   n_s of 493 or more). Give every candidate's minutes at 4.2, 7 and 10 s.
4. Kind (an assumption: the record defines kinds only by example, D179), by a script on the diff base..end over the
   non-test files the count counts: A = added lines whose trimmed text has 8 characters or more; C = those of A whose
   trimmed text occurs in the base tree's files of the job's languages or among the diff's removed lines (moved or
   copied); N = A - C in files absent at base; E = A - C in files present at base. "Many like places" if C >= A/2; else
   "places that need thought" if N >= E; else "linked places". Record A, C, N, E.
5. The eight, from the eligible, no two sharing a commit, "longest" meaning minutes at 7 s: first the longest of each
   codebase; then, for each kind with fewer than two, its longest; then the longest left; at most three of a kind and
   four of a codebase while other eligible ones remain. Fewer than eight eligible: fill with the longest remaining
   candidates, flagged with their minutes. Say which kinds and codebases end with fewer than two, and why. A chosen union
   whose exact count (item 7) puts it under 60 minutes at 7 s is replaced once by the next by this rule.
6. The twelve runs: run 1 the longest chosen job, run 2 the second longest (together they show whether b keeps over an
   hour, last third against first third); run 3 the second run of run 1's job (the plan's stop at a factor 1.8 between
   two runs of one job is then tested third); runs 4 to 9 the other six, longest first; runs 10 to 12 second runs of run
   2's job and of the longest job of each kind, then of each codebase, not yet run twice.
7. The repaired formula on the eight: speed-up at b = 4.2, 7 and 10 s, at 50 lanes 16 slots and at 16 lanes 4 slots,
   with n_s as the places, by a copy of `large/apply.mjs` in `K/scripts/v2/formula/c2/` whose only changes are the
   import of formula-v2.mjs, test nodes dropped before measure, and the folders. A chosen union is counted first by a
   copy of count.mjs changed only in its folders (background, with its log); if not done in 40 minutes, its figures come
   from the sum, flagged. If formula-v2 needs inputs apply.mjs does not give, stop this step, give v1's figures flagged,
   and write what is missing.

## Then, for each of the eight, `P/jobs/<id>/` (an id such as hono-w1-3 for a union)

- `JOB.md`: codebase; public URL (from the clone's remote); base and end commits (full sha); the change in two plain
  sentences; n_s, kind, minutes at 4.2, 7 and 10 s; the runtime (language and version, from the end commit's own files:
  engines, .nvmrc, CI config, setup.py or pyproject; name the file); the install and test commands as the end commit's
  own files give them, with the flag that writes a machine-readable result (jest `--json --outputFile`, vitest
  `--reporter=json --outputFile`, pytest `--junitxml`, or what the runner has); the given files (a list); the fetch
  command; the run limit 150 + 35 n_s seconds (just above the largest seconds a place seen here, 33.5).
- `REQUEST.md`: the request, word for word: the template below, filled; nothing else in the file.
- `prepare.sh` (POSIX sh; `sh prepare.sh <work folder> <run name>`): clones the public repository whole into
  `<work folder>/src-<codebase>` if absent; makes `<work folder>/<run name>` from `git archive <base>` with a fresh
  `git init` and one commit "base"; lays the given files over it (removing test files absent at the end) and commits
  "tests given"; installs the base's dependencies; writes `<work folder>/<run name>.request-final.md` = REQUEST.md plus,
  under the heading "Tests that fail on the authors' own version too (they need not pass):", the lines of the job's
  `known-failing.txt`. The run folder holds no history beyond these two commits and no object of the end commit.
- `reference.sh <work folder>`: checks out the end commit in `<work folder>/<id>-reference`, installs, runs the test
  command with the reporter, and writes the job's `known-failing.txt` (the tests that fail on the end commit itself;
  empty if none).
- `judge.sh <run folder>`: copies the run folder without its dependency folders to `<run folder>-judge-<UTC time>`,
  restores the given files there to the end commit's versions, installs, runs the test command with the reporter, and
  prints FINISHED if every test outside known-failing.txt passes, else NOT FINISHED with the failing tests.

Check once, on one job, that prepare.sh's git part (the local clone in place of the URL, install skipped) gives the two
commits, the given files and no end-commit object; write the result in SELECTION.md.

The request template (fixed; the same words for every job; indent as shown):

    Make the change described below in this repository.

    The tests that judge it are already in the working tree (listed at the end); do not change them. The change is
    finished when this command passes:

        <test command>

    Work on your own until it passes: do not ask questions, and decide for yourself wherever the description is silent.
    Work from this repository alone: do not fetch this project's own code or history from the network.

    What the change is, in its authors' own words (the commit messages, oldest first):

    <the output of: git log --reverse --format='%s%n%n%b' <base>..<end>>

    The test files that judge it:

    <the given files, one a line>

## Output and return

P/work/SELECTION.md (the settled section first; a table of all candidates: id, codebase, kind, A/C/N/E, n, n_s, minutes
at 4.2/7/10; the eight and why each; the twelve runs; the formula's table; the prepare check; what could not be done;
last line DONE, written last). Write it early and add to it as you go. P/work/selection.json (the same as data).
P/JOBS.md for her: one table of the twelve runs (run, job, codebase, the change in plain words, minutes at 4.2/7/10,
what the run shows) and the eight jobs' folders; last line DONE. Return under 2 K tokens: the eight, the order, the
formula's figures, what failed.
