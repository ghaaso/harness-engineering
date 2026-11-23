# Memory benchmark: state

## Start prompt (paste this into every new session)

```
Read work/memory-bench/PLAN.md and work/memory-bench/STATE.md.
First run the done-when command of the last step marked [x] below. If it fails, fix that and stop.
Otherwise do only the first step still marked [ ]. Do not start the step after it.
Before you stop: mark that step [x], add 3 lines under "Notes" (what you built,
how you checked it, what the next session must know), and commit on branch memory-bench.
```

## Steps (PLAN.md §12 has the done-when command for each)

- [x] 0 Setup: Colima 4 GiB, one Postgres 17 container (clinic-lite), SQLite store schema with FTS5 and append-only triggers, clean CLAUDE_CONFIG_DIR, cleanupPeriodDays raised
- [ ] 1a clinic-lite, part 1
- [ ] 1b clinic-lite, part 2, tag v0
- [ ] 2 Family spec format, plant.py, validate.py
- [ ] 3a Families: test 1–10
- [ ] 3b Families: test 11–20
- [ ] 3c Families: 5 calibration, 10 absent
- [ ] 3d Families: 20 twins, 10 do-not-apply
- [ ] 4a Memory: schema, write gate, mem add, mem rebuild
- [ ] 4b Memory: mem lookup tiers, verify gate, do-not-apply, cap
- [ ] 4c Memory: mem refresh, mem diff
- [ ] 5 build_store.py, store files at 0/100/300/1,000, leakscan.py
- [ ] R1 mine.py: find solved hard problems in your saved sessions
- [ ] R2 ingest.py: turn finds into checked lessons
- [ ] R3 replay.py: real test problems after the cut-off date
- [ ] R4 Recurrence labels (blind judge plus your hand check)
- [ ] 6 Tier 0 (free) and frozen thresholds
- [ ] 7a bench.py
- [ ] 7b judge.py (blind Fable)
- [ ] 8 Pilot and difficulty labels
- [ ] 9 prereg.md and report.py
- [ ] 10 Tier 1: S, SM, SS
- [ ] 11 Tier 2: O, SR, SO
- [ ] 12 Tier 3: SN, tricks with SM and SM-g, L and LM, SM at 1,000 entries, M11, growing store with 3 orders
- [ ] 13 REPORT.md: go or stop for stage 2

## Frozen files (hashes)

- thresholds.json: (set in step 6)
- prereg.md: (set in step 9)

## Pilot numbers (set in step 8)

- minutes per run:
- RAM per lane:
- days per tier:

## Waiting on

- Bilal: PLAN.md §14, questions 2–9, needed before step 9. (Question 1 is answered: SQLite.)
- Eashah, before step 7a: `CLAUDE_CONFIG_DIR="$PWD/work/memory-bench/claude-config" claude auth login`, run once from the repo root.

## Notes

(Each session adds 3 lines here, newest at the bottom.)

- 2026-11-23, step 0 (left [ ], one check open). Built: `memory/schema.sql` (append-only `events`, `entries`, FTS5 trigram `entries_fts`), `memory/lookups.sql`, Postgres 17 `clinic-lite-pg` on 127.0.0.1:55432 (trust auth, volume `clinic-lite-pgdata`, empty `target_template`), and `claude-config/` from `config/claude-settings.json` (auto-memory, hooks, claude.ai connectors and auto-update off). `scripts/setup.sh` re-creates all of it.
- Checked with `scripts/check_setup.sh`: 10 of 11 pass, including "a read-only store copy refuses writes" and "an UPDATE on events is refused". With the triggers removed from a copy of the schema, the check fails. The one FAIL is Colima still at 2 GiB, because the auto-mode classifier blocked `colima stop`. The Supabase `twinai` containers are `restart=unless-stopped`, so a restart brings them back.
- 2026-11-23, plan change after step 0 ran (from the planning session). PLAN.md §5b adds a second source: lessons mined from Eashah's own saved Claude sessions (steps R1–R4). Step 0 now also raises Claude Code's `cleanupPeriodDays` in `~/.claude/settings.json`, because saved sessions are deleted after 30 days by default. Add that to `setup.sh` and `check_setup.sh` before marking 0 [x].
- Next session: if `check_setup.sh` now passes, mark 0 [x] and start 1a. Run checkouts (step 7a) must live outside this repo, or Claude Code reads its parent `AGENTS.md`. `claude-config` must be logged in before 7a (Waiting on).
- 2026-11-23, step 0 finished. Built: `setup.sh` now sets `cleanupPeriodDays: 3650` in `~/.claude/settings.json` (the value Claude Code's own error text suggests for ~10 years; 0 is refused), with an atomic write that keeps the file's format; `check_setup.sh` fails if it is under 3650. Colima was already at 4 GiB (Eashah restarted it).
- Checked: `check_setup.sh` failed on the new line before `setup.sh` ran ("cleanupPeriodDays is 30"), then printed "all passed", 12 of 12. A diff of `~/.claude/settings.json` showed only the one added key. No other settings file or org policy sets it. 238 of 489 session files were already over 28 days old, so they were close to being deleted.
- Next session: re-run `work/memory-bench/scripts/check_setup.sh`, then do step 1a (`clinic-lite` part 1, in `work/memory-bench/clinic-lite/` as its own git repo, Postgres on 127.0.0.1:55432 with `target_template`). `claude-config` is still not logged in; that's only needed from 7a.
