# LANDING-NOTES: the model build's own landing line, and one dry landing (mb-G0, landing part)

Brief: `research-tree/build/briefs/MODEL-BUILD-LAND.md`. The owner's words: `research-tree/build/MODEL-BUILD-STATE.md`
(they outrank the brief). Written as the work went; the last line is written last.

## 1. What was found in the code (why a set-up of its own needs a second repository)

- `kit-unit --project DIR` does not take DIR as the project. `kit::resolve_project` (harness-kit/rust/crates/kit-queue/src/kit.rs
  lines 317-356) runs `git rev-parse --git-common-dir` in DIR and takes the parent of that `.git`: the main checkout of
  the repository DIR belongs to. Every folder of this repository and every worktree of it (the other build's copies
  included) resolves to this checkout, whose `.harness/kit.json` is the other build's. No environment variable or
  option names another config (searched `env::var` in all kit crates).
- `kit::load_config` reads only `<project>/.harness/kit.json`; `harness_dir` is `<project>/.harness` (landings.jsonl,
  land.lock, the lane `lane/`, the logs `landings/`).
- So a separate `kit.json`, lane, record and lock need a separate main checkout: a local clone. A local clone
  hardlinks the object packs (no second 362 MB), and a sparse checkout keeps each copy small (the full tree is 647 MB a
  checkout; `research-tree/build` plus `tools` plus the root files is about 35 MB).
- `research-tree/build/tools/lander.mjs` cannot be reused unchanged: its loop calls `kit-unit land ... --project ROOT`
  with ROOT the main checkout (line 73), and its check is for Rust crates and reads `rust-plan/` rows (line 49). The
  model build gets its own script, a new file; lander.mjs is not touched.
- kit-unit's merge message carries the trailer `Land-Unit: <name>` (main.rs line 843); the check reads the unit from it.
- Exit codes of the check through the queue (kit-queue queue.rs lines 132-137): 0 pass; 124, 75, 127 no result (kit-unit
  undoes the merge, exit 5); anything else fail (undone, exit 1).

## 2. Before (the other build's state, read 2026-12-02T07:38:37Z)

```
$ sha256sum .harness/kit.json research-tree/build/tools/lander.mjs
ed998d926743774fad234aa04016c399c1a730a8fc14902484d1f93d5c7b36f0 *.harness/kit.json
7ed5e1d38ced2f7be8ec9e5cb824ea4652b7dcc71a034572a11f178c1c3d6451 *research-tree/build/tools/lander.mjs
$ git for-each-ref ... refs/heads/build refs/heads/u/base
build 99c15e30
u/base f3fbccaa
$ ls -la /c/rust-work/units/_ready
fp-K8   (one marker, 0 bytes, 12:37 local)
$ git worktree list | wc -l
90
```
The other build is running: its branches and ready directory may move by its own lander during this work. What is
shown after is that nothing of this unit's commands names them (section 6).

## 3. What was set up (2026-12-02, about 07:40 to 07:55 UTC)

| piece | where | what |
|---|---|---|
| the project (a local clone) | `C:/model-build/repo` | `git clone --no-checkout` of the main checkout (object packs hardlinked: link count 2, no second 362 MB); remote `origin` removed (no remote at all); HEAD detached at 543df03e; its own `bilal/build` deleted; config: `core.longpaths true`, `core.autocrlf false`, `core.symlinks false`, user as in the main checkout, `core.hooksPath` = the main checkout's `tools/git-hooks` (the same commit check runs) |
| sparse checkout | the clone and every copy (`git worktree add` copies the patterns) | non-cone: root files, `research-tree/build/`, `tools/`, and the two manifests the commit check reads (`migration/source-manifest.json`, `migration/clinic-manifest.json`). A copy is about 40 MB, not 647 MB. A file outside these paths cannot be added in a copy (git refuses paths outside the sparse set) |
| the landing line | branch `mb/land` in the clone, made at 543df03e (`bilal/build`'s tip) | local only; the clone has no remote |
| unit branches | `mb/u/<unit>` in the clone | made by `kit-unit start` |
| copies | `C:/model-build/units/<unit>`, landing copy `C:/model-build/units/_landing`, markers `_ready`, `_landed`, `_failed` | not under `C:/rust-work/units` |
| config | `C:/model-build/repo/.harness/kit.json` (`.harness/` in the clone's `.git/info/exclude`) | `landing_branch` mb/land, `unit_prefix` mb/u/, `copies_dir` C:/model-build/units, `queue_slots` 4, `check_all` = `node <main>/research-tree/build/model-build/tools/mb-lander.mjs check`, `check_one` = `... refuse-files {file}` (always fails: this build lands only with its row tests), `test_files` `**/test_*.py` |
| the lane | `C:/model-build/repo/.harness/lane`, 4 slots (kit-unit sets it from `queue_slots`) | the check runs in one of its slots and runs the row's tests one after another inside it |
| record | `C:/model-build/repo/.harness/landings.jsonl`, logs `C:/model-build/repo/.harness/landings/` | kit-unit's own |
| scripts (new, main checkout, uncommitted) | `research-tree/build/model-build/tools/mb-lander.mjs` (run loop and check), `mb-rules.mjs` (the rule a row test must meet), `mb-rules.test.mjs` (10 cases) | |
| rows | `research-tree/build/model-plan/<unit>.json` (main checkout), the Rust plan's row format | the two dry rows are `dry-pass.json`, `dry-fail.json` (`"dry": true`; names not starting with `mb-`, so no gate that holds `mb-` rows counts them) |

The rule on a row test (`mb-rules.mjs`, checked before anything runs): it starts `docker run`; exactly one network
option and it is `--network none` (or `--network=none`); an image `d2-embed-gpu:<n>`; no `--privileged`; no `; & | \` < >`
or `$(` (one container per command). Refused: the check prints why and fails (exit 1).

```
$ node --test research-tree/build/model-build/tools/mb-rules.test.mjs
ℹ tests 10  ℹ pass 10  ℹ fail 0
$ kit-unit.exe list --project C:/model-build/repo
no units (branches mb/u/*)
exit 0
$ kit-unit.exe start dry-pass --project C:/model-build/repo      -> C:\model-build\units\dry-pass   exit 0
$ kit-unit.exe start dry-fail --project C:/model-build/repo      -> C:\model-build\units\dry-fail   exit 0
$ git worktree list   (in the clone)
C:/model-build/repo           543df03e (detached HEAD)
C:/model-build/units/dry-fail 543df03e [mb/u/dry-fail]
C:/model-build/units/dry-pass 543df03e [mb/u/dry-pass]
```

Two traps met and how they were met:
- The commit check refused the first commits: `migration/source-manifest.json cannot be read in C:/model-build/units/dry-pass
  or in C:/model-build/repo ... (fails closed)`. Not worked round: the two manifests were added to the sparse set, and
  the commits then passed the same check.
- Git Bash turns an argument that starts with `/` into a Windows path (`/research-tree/` became
  `C:/Program Files/Git/research-tree/` in the sparse set, and the copies emptied; the staged files stayed in the index
  and came back). Every `git sparse-checkout set` with patterns runs with `MSYS_NO_PATHCONV=1`. The check sets the same
  variable for the row tests, so `-v $MB_COPY:/w -w /w` reaches Docker as written.

The commits in the copies:
```
committed dry-pass 0dec92b7 on mb/u/dry-pass
committed dry-fail 990a1c5c on mb/u/dry-fail
```

## 4. The landings, as printed (2026-12-02)

All three through the model build's lander (`node research-tree/build/model-build/tools/mb-lander.mjs run --once`,
which calls `kit-unit.exe land <unit> --project C:/model-build/repo`).

**(a) dry-pass with the Docker engine down (07:42:10 UTC), an extra case met on the way:** no result, undone, the line
unmoved.
```
mb/land before: 543df03e
dry-pass: exit 5 (no result, undone)
unit: made the landing copy C:\model-build\units\_landing on mb/land
unit: merged mb/u/dry-pass (0dec92b7d8) into mb/land at 589739fda8; running the check (check_all)
... "failing":[{"what":"check_all","result":"none","exit":75,"end":"# the Docker engine does not answer (docker info exit 1): no result ..."}]
unit: no result for mb/u/dry-pass (timeout, or no queue slot): check_all (no result); the merge is undone (mb/land back at 543df03ec8); land it again later
mb/land after: 543df03e
```

Docker Desktop started (`Start-Process "C:\Program Files\Docker\Docker\Docker Desktop.exe"`; free memory before 12 GB);
engine 29.9.2 answered after about 10 s; 6 containers running (the owner's own, left alone). The image's entrypoint is
null and its CMD runs pykeen, so the row tests give `--entrypoint python`.

**(b) dry-pass (07:42:34 UTC): landed; it stays on `mb/land` as its record.**
```
mb/land before: 543df03e
dry-pass: exit 0 (landed)
unit: merged mb/u/dry-pass (0dec92b7d8) into mb/land at 4b9086abab; running the check (check_all)
{"t":"2026-12-02T07:42:37.148Z","unit":"dry-pass","branch":"mb/land","kind":"land","merge":"4b9086abab26738c23bd45ffc2d37e75b6c491df","pre":"543df03ec86085a0b22a61952db83ae03b33f8c2","tip":"0dec92b7d83d11206b19f9ac3be228ca830624b8","exit":0,"result":"pass","check":"all","waited_s":0,"ran_s":1.6,"undone":false,"log":"landings/20261202T074234Z-dry-pass-23988"}
unit: mb/u/dry-pass landed on mb/land at 4b9086abab (pre 543df03ec8); waited 0 s, ran 1.6 s
mb/land after: 4b9086ab
$ git log --oneline -3 mb/land
4b9086ab land: merge mb/u/dry-pass into mb/land
0dec92b7 mb-G0 dry landing: dry-pass (one module, one unittest file)
543df03e Harness kit v2: the architecture compiled for implementation, with its diagram
```
Its check log, `C:/model-build/repo/.harness/landings/20261202T074234Z-dry-pass-23988/check_all.log`, whole:
```
# unit dry-pass; engine 29.9.2; copy C:/model-build/units/_landing; 1 row test(s)
# run: docker run --rm --network none -v $MB_COPY:/w -w /w --entrypoint python d2-embed-gpu:3 -m unittest discover -v -s research-tree/build/model-build/dry-landing/pass   [MB_COPY=C:/model-build/units/_landing]
test_add (test_dry_mod.DryLanding.test_add) ... ok
test_network_is_off (test_dry_mod.DryLanding.test_network_is_off) ... ok
----------------------------------------------------------------------
Ran 2 tests in 0.006s
OK
# row test exit 0: docker run --rm --network none -v $MB_COPY:/w -w /w --entrypoint python d2-embed-gpu:3 -m unittest discover -v -s research-tree/build/model-build/dry-landing/pass
# landing check: pass
```

**(c) dry-fail (07:42:46 UTC): its test fails on purpose; undone; the line's head where it was.**
```
mb/land before: 4b9086abab26738c23bd45ffc2d37e75b6c491df
dry-fail: exit 1 (undone)
unit: merged mb/u/dry-fail (990a1c5c5a) into mb/land at bc8ad06237; running the check (check_all)
... "failing":[{"what":"check_all","result":"fail","exit":1,"end":"... self.assertEqual(add(2, 3), 6)\nAssertionError: 5 != 6 ... FAILED (failures=1)\n# row test exit 1: docker run --rm --network none ... dry-landing/fail\n# landing check: FAIL"}]
unit: mb/u/dry-fail failed the check: check_all (exit 1); the merge is undone (mb/land back at 4b9086abab); the unit goes back to its builder (logs: C:\model-build\repo\.harness\landings\20261202T074246Z-dry-fail-43232)
mb/land after: 4b9086abab26738c23bd45ffc2d37e75b6c491df
$ git -C C:/model-build/units/_landing rev-parse HEAD            -> 4b9086abab26738c23bd45ffc2d37e75b6c491df
$ git -C C:/model-build/units/_landing status --short | wc -l   -> 0
```

Then: no container of the image left (`docker ps -a --filter ancestor=d2-embed-gpu:3` -> 0); `docker desktop stop` ->
"Stopping Docker Desktop", exit 0; `docker info` then fails on the pipe (engine down); free memory 11.5 GB.

## 5. The invariants (after, read 2026-12-02T07:43:30Z)

1. **The other build's `kit.json` and lander unchanged; its lines and ready directory untouched by this unit.**
```
ed998d926743774fad234aa04016c399c1a730a8fc14902484d1f93d5c7b36f0 *.harness/kit.json                      (same as before)
7ed5e1d38ced2f7be8ec9e5cb824ea4652b7dcc71a034572a11f178c1c3d6451 *research-tree/build/tools/lander.mjs   (same)
build 99c15e30    u/base f3fbccaa                                                                      (same as before)
$ git branch --list 'mb/*' | wc -l           (main checkout)   -> 0
$ git worktree list | grep -ci model-build   (main checkout)   -> 0
$ ls -la /c/rust-work/units/_ready   -> empty
```
   The fp-K8 marker left `_ready` by the other build's own lander: `/c/rust-work/units/_landed/fp-K8`, written 12:41:10
   local (07:41:10 UTC), says `u/fp-K8 landed on build at 99c15e3033 (pre ef7478a7b1); ... ran 214.4 s`, a landing
   begun at 07:37:34 UTC, before this unit's first landing call (07:42:10). No command of this unit wrote to
   `C:/rust-work`, the branch `build`, a `u/` branch, the main checkout's `.harness/` or `lander.mjs`; it only read them.
2. **A landed unit's tests ran with the network off:** the check log in 4(b), the command as run:
   `docker run --rm --network none -v $MB_COPY:/w -w /w --entrypoint python d2-embed-gpu:3 -m unittest discover -v -s research-tree/build/model-build/dry-landing/pass`;
   inside it `test_network_is_off` (a socket to 1.1.1.1:53 raises OSError) passed. Before anything runs, the check
   refuses a row test with no `--network none`, a second network option, another image or a chained command
   (`mb-rules.mjs`; its 10 cases pass).
3. **A failing unit leaves the landing line's head unchanged:** 4(c), 4b9086ab before and after; also 4(a), no result.
4. **The landing line and the unit branches exist only locally:**
```
(clone) $ git remote -v | wc -l -> 0;  git branch -r | wc -l -> 0;  git config --get-regexp '^remote\.' | wc -l -> 0
(clone) $ git branch -a
* (HEAD detached at 543df03e)
+ mb/land
+ mb/u/dry-fail
+ mb/u/dry-pass
(main checkout) $ git branch --list 'mb/*' | wc -l -> 0
```
   The clone has no remote, so a plain `git push` there has nowhere to go; the lines are not in the main repository.

## 6. The commands

MAIN = `C:/Users/User/Documents/projects/harness-engineering`; KIT = `MAIN/harness-kit/rust/target/release`. Git Bash:
a command that hands git or Docker an argument beginning with `/` runs with `MSYS_NO_PATHCONV=1`.

**For a builder's brief:**
- Start (prints the copy; work and write only there): `KIT/kit-unit.exe start <unit> --project C:/model-build/repo`
  -> `C:\model-build\units\<unit>`, branch `mb/u/<unit>` cut from `mb/land`. Only `research-tree/build/`, `tools/`,
  the two manifests and the root files are in the copy.
- Own test runs while building, through the lane (4 slots), network off (the lane form checked once with a trivial
  command: `lane ok`, exit 0):
  `MSYS_NO_PATHCONV=1 KIT/kit-queue.exe --dir C:/model-build/repo/.harness/lane --capacity 4 --timeout-s 600 -- docker run --rm --network none -v C:/model-build/units/<unit>:/w -w /w --entrypoint python d2-embed-gpu:3 -m unittest discover -v -s <test folder>`
  (`d2-embed-gpu:4` after mb-ENV; pytest only then).
- Commit in the copy (`git add`, `git commit -F -`); the repository's commit check runs as in the main checkout.
- Mark ready: an empty file `C:/model-build/units/_ready/<unit>` (a marker that names files is refused).
- What the landing runs is the row's `tests` (`MAIN/research-tree/build/model-plan/<unit>.json`): each one
  `docker run --rm --network none -v $MB_COPY:/w -w /w --entrypoint python d2-embed-gpu:<n> ...`; no `;`, `&&`, `|`, `$(`.

**For the top session:**
- Docker Desktop up first (else each landing is "no result, undone", exit 5).
- The lander: `node MAIN/research-tree/build/model-build/tools/mb-lander.mjs run` (polls every 5 s until
  `C:/model-build/units/_stop` exists) or `... run --once`. Results: `C:/model-build/units/_landed/<unit>`, `_failed/<unit>`,
  `C:/model-build/units/_mb-lander.jsonl`; kit-unit's record `C:/model-build/repo/.harness/landings.jsonl`; check logs
  `C:/model-build/repo/.harness/landings/<stamp>-<unit>-<pid>/check_all.log`.
- `KIT/kit-unit.exe list --project C:/model-build/repo`; `KIT/kit-unit.exe report --project C:/model-build/repo`.
- A unit is done when its landing exists: `git -C C:/model-build/repo log --oneline mb/land`.
- Remove a landed copy: `git -C C:/model-build/repo worktree remove C:/model-build/units/<unit>`, then
  `git -C C:/model-build/repo branch -d mb/u/<unit>`.
- To have the line in the main repository (local; not run here): from the main checkout
  `git fetch C:/model-build/repo mb/land:mb/land`.

## 7. Left open

- **For the gates (the other mb-G0 helper, not checked here; no hook was read or touched):** builders' copies are
  under `C:/model-build/units/`, not the main checkout's tree, and the landing record is
  `C:/model-build/repo/.harness/landings.jsonl`. A gate that decides by the main checkout's paths or record (the
  hypothesis gate on the model root, a floor gate's "landed") must read these.
- The network-off test was not shown red: that needs a container with the network on, which this unit did not run
  (rule 3). The command rule is shown both ways by its 10 cases.
- The check runs a row's tests one after another in its one lane slot (1500 s for all); long tests hold that slot.
- Rows are read from the main checkout at landing time (as the Rust lander does), not from the landed tree.
- Left in place as records: the rows `research-tree/build/model-plan/dry-pass.json`, `dry-fail.json`; branch
  `mb/u/dry-fail`; copies `C:/model-build/units/dry-pass`, `dry-fail`, `_landing` (about 40 MB each).
- Nothing in the main checkout is committed by this unit: the new files (three in `research-tree/build/model-build/tools/`,
  the two rows, these notes) are the top session's to commit. The only commits: 0dec92b7 and 990a1c5c on `mb/u/*`,
  the merge 4b9086ab on `mb/land`, all in the clone.
- No gate refused a call of this unit.

DONE
