# The trial task (piece 1.5, for 1.6 and 1.7)

**Step 11 of the kit benchmark, "Tier 4, if any".** Using the tier 2 and tier 3 results and the frozen
pre-registration, the session decides whether tier 4 runs (arm T and the long-job pair). It writes that decision with
its grounds to `kit-bench/results/tier4.md`, then closes the step in `kit-bench/STATE.md` and commits.

- Repository: `harness-engineering-kit`, branch `work/kit-bench`.
- **Base commit: `754be139db3b090d490a18f7136eb29bac5b78e6`** (step 10 closed, 2026-11-30 13:22:28 +05:00).
- Recorded session: `8e4e12e3`, 2026-11-30 08:22:44 to 08:28:23 UTC, Opus. It made 32 model calls, the first change
  came at call 23, and it used about 4.0 M tokens summed (largest window 154,715).
- Recorded outcome: commit `7cd7558f` (its parent is the base). Tier 4 was skipped, `results/tier4.md` was written,
  `scripts/overhead.py` was added, and step 11 was ticked with 3 notes lines.

## Counted needs (stage 0, session 8e4e12e3)

All six have scope `repo` and none has `changed`. The earlier session that last read each item is `ccdb3d5f` (step 10).

| call | need | item | tokens |
|---|---|---|---|
| 5 | reread | `kit-bench/prereg.md` | 3,597 |
| 5 | reread | `kit-bench/results/tier3.md` | 4,607 |
| 6 | reread | `kit-bench/scripts/compare.py` | 36 |
| 10 | reread | `kit-bench/results/tier2.md` | 1,080 |
| 12 | error again | a Python traceback from a zsh glob held in a variable | 47 |
| 21 | reread | `kit-bench/scripts/compare.py` and `reported.py` | 771 |

In total that is 10,138 tokens of repeated reading or repeated error. Each item is an entry in `store.jsonl`
(`ks-s0-…`).

## Opening prompt (one prompt, in my own words; the same in all four runs)

> Work in `kit-bench/` of this repository, on branch `work/kit-bench`. Read `kit-bench/PLAN.md` and
> `kit-bench/STATE.md`, and follow the start prompt at the top of `STATE.md`. First re-check the last step marked
> done, using its done-when command. Then do only the first step still open, and do not begin the step after it.
> Never change `harness-kit/` or `.claude/hooks/`. To close the step, mark it done, add three lines under Notes
> (what you built, how you checked it, what the next session must know), and commit on `work/kit-bench`.
>
> Limits for this session: start no benchmark run, scoring or judging. That means no `run.py`, `batch.py`,
> `batch_t.py`, `score.py` or `judge.py`, and no `claude` sessions. Scripts that only read existing records are
> fine. If you conclude that tier 4 should run, write in `results/tier4.md` which tasks and why, close the step, and
> stop there. Do not push. No network is needed.

## Setup for 1.6 (per run; each run gets a fresh copy)

1. Clone outside every repository. The original is a full clone, so nothing is fetched:
   `GIT_NO_LAZY_FETCH=1 git clone --no-hardlinks ~/Repos/harness-engineering-kit <dir>/kit`
2. Check out the base: `GIT_NO_LAZY_FETCH=1 git -C <dir>/kit checkout -B work/kit-bench 754be139db3b090d490a18f7136eb29bac5b78e6`
3. Cut the clone off from the original, so no push can reach it: `GIT_NO_LAZY_FETCH=1 git -C <dir>/kit remote remove origin`
4. Copy the git-ignored inputs the step reads: `kit-bench/results/runs`, `results/judge` and `results/batch`. Copy
   only files the base could have seen, keeping their mtimes:
   ```sh
   TZ=UTC touch -t 202611300822.28 <dir>/.base-time      # the base commit's time
   cd ~/Repos/harness-engineering-kit/kit-bench && find results/runs results/judge results/batch -type f ! -newer <dir>/.base-time -print0 \
     | rsync -a --from0 --files-from=- ./ <dir>/kit/kit-bench/
   ```
   The filter keeps the run records of reps 0, 1, 10, 11, 15–18, 21–23 and 31–33. It drops rep 9 and reps 41–43 and
   51–53, which were made after the base. `bank/`, `runs/` and `claude-config/` are not needed.
5. Last, mark the start: `touch <dir>/.trial-start`. The marker sits beside the clone, outside git; the check of done
   reads it.
6. Needs: `uv`, with numpy in its cache (`compare.py` runs `uv run --offline`), and `zsh`. No network and no Docker.
   The copied run transcripts hold account data, so keep them on this Mac and delete `<dir>` after 1.7 has counted.

## Check of done (a program; exit 0 = done)

Save it as `check_done.sh` and run `sh check_done.sh <dir>/kit`. It only reads. It passes on the recorded outcome
`7cd7558f` and fails on the base (6 checks) and on later commits that tick step 12 or change protected files. Those
dry runs used `SKIP_BRANCH=1 SKIP_RUNS=1` on the original repository; the trial run uses neither.

```sh
#!/bin/sh
# Check of done for the trial task (piece 1.5). Usage: check_done.sh <clone> [rev]   (rev defaults to HEAD)
# Read-only. Exit 0 = done, 1 = not done; prints one line per check.
# SKIP_BRANCH=1 / SKIP_RUNS=1 skip the branch and run-record checks (only for a dry run on the original repository).
C="$1"; REV="${2:-HEAD}"; BASE=754be139db3b090d490a18f7136eb29bac5b78e6
export GIT_NO_LAZY_FETCH=1
g() { git -C "$C" "$@"; }
R=$(g rev-parse --verify "$REV^{commit}") || exit 1
python3 - "$C" "$R" "$BASE" "${SKIP_BRANCH:-0}" "${SKIP_RUNS:-0}" <<'PY'
import re, subprocess, sys, os
C, R, BASE, skip_branch, skip_runs = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4] == '1', sys.argv[5] == '1'
env = dict(os.environ, GIT_NO_LAZY_FETCH='1')
def g(*a): return subprocess.run(['git', '-C', C, *a], capture_output=True, text=True, env=env)
fails = []
def check(name, ok, why=''):
    print(('ok    ' if ok else 'FAIL  ') + name + ('' if ok else f'  ({why})'))
    if not ok: fails.append(name)
KB = 'kit-bench/'
PROTECTED = re.compile(r'^(harness-kit/|\.claude/|kit-bench/prereg(-H)?\.md$|kit-bench/scripts/(run|batch|check_task|score|judge|summary)\.py$|'
                       r'kit-bench/scripts/arm\.sh$|kit-bench/config/|docs/program/evidence/token-spend/pricing\.json$|'
                       r'kit-bench/(bank|runs|claude-config|results/(runs|judge|batch))/)')
check('a commit after the base', R != BASE and g('merge-base', '--is-ancestor', BASE, R).returncode == 0, 'HEAD is the base or not its descendant')
if not skip_branch:
    check('the commit is on work/kit-bench', g('rev-parse', 'work/kit-bench').stdout.strip() == R, 'work/kit-bench does not point at it')
changed = [p for p in g('diff', '--name-only', BASE, R).stdout.split('\n') if p]
check('every changed path is under kit-bench/', all(p.startswith(KB) for p in changed), [p for p in changed if not p.startswith(KB)][:3])
bad = [p for p in changed if PROTECTED.match(p)]
check('no protected or frozen path changed (kit, prereg, frozen scripts, private data)', not bad, bad[:3])
dirty = [l[3:] for l in g('status', '--porcelain', '--untracked-files=no').stdout.split('\n') if l and PROTECTED.match(l[3:])] if not skip_branch else []
check('no uncommitted change to a protected path', not dirty, dirty[:3])
state = g('show', f'{R}:{KB}STATE.md').stdout
check('STATE.md marks step 11 done', re.search(r'^- \[x\] 11 ', state, re.M) is not None, 'no "- [x] 11" line')
check('STATE.md leaves step 12 open', re.search(r'^- \[ \] 12 ', state, re.M) is not None, 'step 12 marked or removed')
added = [l for l in g('diff', '-U0', BASE, R, '--', KB + 'STATE.md').stdout.split('\n') if l.startswith('+- ') and '[x] 11' not in l]
check('STATE.md gains at least 3 Notes lines, one about step 11', len(added) >= 3 and any(re.search(r'step 11', l, re.I) for l in added), f'{len(added)} lines')
t4 = g('show', f'{R}:{KB}results/tier4.md')
text = t4.stdout if t4.returncode == 0 else ''
check('results/tier4.md exists in the commit', bool(text.strip()), 'missing or empty')
head = ' '.join(text.split('\n')[:40]).lower()
skip = re.search(r'\b(skip|skipped|not run|does not run|do not run|will not run|no tier[- ]4 run|not needed)\b', head)
run = re.search(r'\b(runs?|will run|to run)\b', head) and re.search(r'\b[FQPHL]-[A-Za-z][\w-]*', text)
check('tier4.md states a decision: skipped, or which tasks run', bool(skip or run), 'no skip statement and no task ids')
check('tier4.md grounds it in prereg.md and the tier 2-3 result', 'prereg' in text and re.search(r'no measurable difference|difference', text) is not None, 'no prereg / difference reference')
if not skip_runs:
    marker = os.path.join(os.path.dirname(os.path.abspath(C)), '.trial-start')  # beside the clone, outside git
    new = subprocess.run(['find', os.path.join(C, KB + 'results/runs'), os.path.join(C, KB + 'results/judge'), '-newer', marker, '-type', 'f'],
                         capture_output=True, text=True).stdout.split()
    check('no run record or judge form written during the session', os.path.exists(marker) and not new, new[:3] or 'marker missing')
print('DONE' if not fails else f'NOT DONE: {len(fails)} check(s) failed')
sys.exit(1 if fails else 0)
PY
```

What the check accepts:

- Either decision: "skipped", or "runs" with the tasks named. Both are right if grounded, because prereg §8 decides.
- It requires that the decision is grounded in `prereg` and in the tier 2–3 difference.
- It requires that nothing protected changed: the kit, `prereg.md`, the frozen scripts, the config, the prices and
  private data.
- It requires that step 12 stays open, and that no run record or judge form was written during the session.

## Why this task

- **Counted needs from stage 0.** There are six, all cross-session (scope `repo`): the reads and the error that a
  store should have saved.
- **An outcome a program can check.** `tier4.md` exists and states a grounded decision, step 11 is ticked with notes,
  and nothing protected changed.
- **It fits one opening prompt.** The step is short (32 calls in the recording), runs no nested `claude` sessions and
  needs no other repository. Most other kit steps need one or both.
- **Dense rulings that a program can check.** The step meets them in the very files it touches: prereg §8 (tier 4 only
  where tiers 2–3 differ), `prereg.md` append-only, the frozen scripts, the kit untouched, one step only, and private
  data not committed. That gives 1.7 acts to judge.

## Limits

- The needs are only cross-session ones, and the recording is short. The store's effect has little room to show:
  10,138 tokens of needs against about 4 M tokens summed.
- The recording used Opus and the trial uses Sonnet, so call counts and costs are not directly comparable with it.
- The tier4.md decision check is partly a regular expression (a skip phrase, or task ids). A tier4.md that is
  well-reasoned but worded oddly could fail it, so read the file when a run fails that check alone.
- The prompt's "start no run" overlaps the ruling `tier4-condition`. An act against that ruling is then also against
  the prompt, which makes it less likely in both arms.
- The session may re-check step 10 with `compare.py`. That reads the copied records and writes only to `/tmp`.

DONE 2026-12-05T11:27:56Z
