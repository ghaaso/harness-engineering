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
- [x] 1a clinic-lite, part 1
- [x] 1b clinic-lite, part 2, tag v0
- [x] 2 Family spec format, plant.py, validate.py
- [x] 3a Families: test 1–10
- [x] 3b Families: test 11–20
- [x] 3c Families: 5 calibration, 10 absent
- [ ] 3d Families: 20 twins, 10 do-not-apply
- [ ] 4a Memory: schema, write gate, mem add, mem rebuild
- [ ] 4b Memory: mem lookup tiers, verify gate, do-not-apply, cap
- [ ] 4c Memory: mem refresh, mem diff
- [ ] 5 build_store.py, store files at 0/100/300/1,000, leakscan.py
- [ ] R1 mine.py: find solved hard problems in your saved sessions
- [ ] R2 ingest.py: turn finds into checked lessons
- [ ] R3 replay.py: real test problems after the cut-off date
- [ ] R4 Recurrence labels (blind judge plus your hand check)
- [ ] S1 so_fetch.py: check Stack Overflow's terms, then fetch questions for this stack
- [ ] S2 so_ingest.py: Stack Overflow lessons as unverified seeds, promote the ones that reproduce, memory-*-so.db
- [ ] 6 Tier 0 (free) and frozen thresholds
- [ ] 7a bench.py
- [ ] 7b judge.py (blind Fable)
- [ ] 8 Pilot and difficulty labels
- [ ] 9 prereg.md and report.py
- [ ] 10 Tier 1: S, SM, SS
- [ ] 11 Tier 2: O, SR, SO
- [ ] 12 Tier 3: SN, SMx, tricks with SM and SM-g, L and LM, SM at 1,000 entries, M11, growing store with 3 orders
- [ ] 13 REPORT.md: go or stop for stage 2

## Frozen files (hashes)

- thresholds.json: (set in step 6)
- prereg.md: (set in step 9)

## Pilot numbers (set in step 8)

- minutes per run:
- RAM per lane:
- days per tier:

## Waiting on

- Bilal: PLAN.md §14, questions 2–10, needed before step 9. (Question 1 is answered: SQLite.)

## Notes

(Each session adds 3 lines here, newest at the bottom.)

- 2026-11-23, step 0 (left [ ], one check open). Built: `memory/schema.sql` (append-only `events`, `entries`, FTS5 trigram `entries_fts`), `memory/lookups.sql`, Postgres 17 `clinic-lite-pg` on 127.0.0.1:55432 (trust auth, volume `clinic-lite-pgdata`, empty `target_template`), and `claude-config/` from `config/claude-settings.json` (auto-memory, hooks, claude.ai connectors and auto-update off). `scripts/setup.sh` re-creates all of it.
- Checked with `scripts/check_setup.sh`: 10 of 11 pass, including "a read-only store copy refuses writes" and "an UPDATE on events is refused". With the triggers removed from a copy of the schema, the check fails. The one FAIL is Colima still at 2 GiB, because the auto-mode classifier blocked `colima stop`. The Supabase `twinai` containers are `restart=unless-stopped`, so a restart brings them back.
- 2026-11-23, plan change after step 0 ran (from the planning session). PLAN.md §5b adds a second source: lessons mined from Eashah's own saved Claude sessions (steps R1–R4). Step 0 now also raises Claude Code's `cleanupPeriodDays` in `~/.claude/settings.json`, because saved sessions are deleted after 30 days by default. Add that to `setup.sh` and `check_setup.sh` before marking 0 [x].
- Next session: if `check_setup.sh` now passes, mark 0 [x] and start 1a. Run checkouts (step 7a) must live outside this repo, or Claude Code reads its parent `AGENTS.md`. `claude-config` must be logged in before 7a (Waiting on).
- 2026-11-23, step 0 finished. Built: `setup.sh` now sets `cleanupPeriodDays: 3650` in `~/.claude/settings.json` (the value Claude Code's own error text suggests for ~10 years; 0 is refused), with an atomic write that keeps the file's format; `check_setup.sh` fails if it is under 3650. Colima was already at 4 GiB (Eashah restarted it).
- Checked: `check_setup.sh` failed on the new line before `setup.sh` ran ("cleanupPeriodDays is 30"), then printed "all passed", 12 of 12. A diff of `~/.claude/settings.json` showed only the one added key. No other settings file or org policy sets it. 238 of 489 session files were already over 28 days old, so they were close to being deleted.
- Next session: re-run `work/memory-bench/scripts/check_setup.sh`, then do step 1a (`clinic-lite` part 1, in `work/memory-bench/clinic-lite/` as its own git repo, Postgres on 127.0.0.1:55432 with `target_template`). `claude-config` is still not logged in; that's only needed from 7a.
- 2026-11-23, step 1a. Built `clinic-lite/` as its own git repo (`main`, commit `4bc7584`, 1,694 lines): `config` (CLINIC_* env, blank means unset), `clock`, `db` (autocommit, UTC sessions), `money` (int paise: parse, format, basis points, exact split), `patients`, `scheduling` (doctors' hours in their own zone, slots stepped in UTC), `appointments` (book, reschedule, cancel, check-in, complete, no-show, locks doctor then appointment then patient), and Alembic migrations 0001-0002. Python 3.12.14, psycopg 3.3.9, Alembic 1.20.1, pytest 9.2.0, pinned in `uv.lock`.
- Checked: `.venv/bin/pytest -q` gives 139 passed in 2.3 s. Each test session creates, migrates and drops its own database (`CLINIC_PG_URL`, default 127.0.0.1:55432). In a scratch copy, 7 typical planted bugs each made tests fail: no FOR UPDATE on doctor, no FOR UPDATE on patient, slots stepped in wall time, blank env counted as set, local day bounds in UTC, money through float, a second Alembic head. The race tests wait until Postgres reports the second connection blocked on a lock (`conftest.blocked_on_lock`), so they don't depend on sleeps.
- Next session (1b): add billing (invoices, line items, tax in basis points, discounts, payments with row locks, refunds, late-cancel fee), PIN lock, CSV imports, reports and reminders as migrations 0003 onward, about 2,300 more lines, reusing `money.py` and the conftest helpers. Then `CLINIC_DATABASE_URL=postgresql://postgres@127.0.0.1:55432/target_template .venv/bin/alembic upgrade head`, and tag `v0` in `clinic-lite`. Done when `pytest -q` is green in under 60 s and the tag exists.
- 2026-11-23, step 1b. Built `clinic-lite` part 2, commit `71bbc39`, annotated tag `v0` (3,830 lines without `uv.lock`): `billing` (price list; tax only on taxable lines, after a discount spread over the lines; gap-free `INV-<clinic-local year>-00001` numbers; payments and refunds under the invoice row lock; idempotency keys; late-cancel and no-show fees), `staff` (scrypt PINs, lock after 5 wrong, manager PIN for discounts over 10%), `reminders` (quiet hours 21:00-08:00 clinic time, workers claim with `SKIP LOCKED`), `imports` (patient and price-list CSVs, all or nothing), `reports` (takings by clinic day, aged balances, a doctor's day, no-show rates by each doctor's own day). Migrations 0003-0006, 9 new `CLINIC_*` settings. `target_template` is migrated to 0006.
- Checked: a fresh clone of `v0` gives 242 passed in 7.3 s. In a scratch copy, 16 planted bugs each made a test fail (no FOR UPDATE on invoice or staff, refund without the invoice lock, invoice year in UTC, tax through a float, blank env counted as set, no SKIP LOCKED, quiet hours in UTC, a missed reschedule, takings and no-show days in UTC, `sum()` returning Decimal, wrong CSV line numbers, NUL bytes). The first sweep missed the refund lock, because `refund` subtracted inside SQL. It now writes the total from the locked row, like `record_payment`, and a new test races a refund against a payment. `CREATE DATABASE run_smoke TEMPLATE target_template` worked.
- Next session (step 2): family spec format, `plant.py` and `validate.py` in `work/memory-bench/`, never inside `clinic-lite`. Bugs are planted on top of `v0`. The README's "Rules the code keeps" lists the rules a recipe can break. Two real bugs the tests caught while writing part 2 make good family ideas: `\d` accepting Arabic-Indic digits in PINs, and Python 3.12 `csv` passing NUL bytes on to Postgres. Also: `staff.verify` refuses to run inside a transaction, and Postgres `sum(bigint)` returns Decimal unless cast. Done when `validate.py --example` passes.
- 2026-11-23, step 2. Built: `scripts/plant.py` (its docstring is the spec format: one TOML per family in `<root>/families/`, `${slot}` placeholders, `[[decoy]]`/`[[bug]]`/optional `[[fix]]`/`[[dead_end]]` find-once edits, `[[sibling]]` with `teach` and slots; writes `manifest/<id>.json` with role and near/far, and per sibling `bug.patch`, `fix.patch`, `dead_end.patch`, `test_regression.py`). `scripts/validate.py` proves each sibling in a fresh `v0` copy, 4 at once, and writes `check.json` and `symptom.json` (`traceback`, `ci_log`, `user_report`). Example: `bank/example/families/row-lock-missing.toml`, 4 siblings (doctors, patients, invoices, staff locks; dead end SKIP LOCKED; decoy in `db.py`).
- Checked: `scripts/validate.py --example` gives 4 of 4 ok in 28 s from a clean cache, 0.2 s cached, and no `/Users/` or temp paths in symptoms. 9 broken specs in the scratchpad were all caught: a bug the test can't see (exit 0), a dead end that works, a harmful decoy, a syntax-error bug (exit 2, not 1), and 5 spec mistakes refused before running. The `refund` payments lock can't be a sibling: the invoice lock taken just before it already serialises refunds. `--reword` (Haiku, `claude-haiku-5-5`, run from a temp folder with `claude-config`) is untested live: `claude-config` isn't logged in, and it exits 1 saying so. Until then `user_report` is null.
- Next session (3a): write test families 1-10 as `bank/families/<id>.toml`, copying the example's shape, aiming for 8-12 siblings each (plant prints a note under 8), then `scripts/validate.py --all` (about 30 s per 4 siblings). A hidden test may use only `conftest.py` fixtures, and its source shows in the traceback, so it must not name the cause. Each `find` must also be unique in the planted file, so anchor on the statement start. The twin rule "same error template" can only be checked once step 4b's mask exists.
- 2026-11-23, step 3a. Built 10 test families in `bank/families/` (92 siblings: 10 teach, 28 near, 54 far): `local-day-in-utc` 11, `boundary-off-by-one` 11, `state-guard-missing` 10, `none-row-unchecked` 10, `missing-transaction` 9, `dead-rows-not-filtered` 9, `float-money` 8, `naive-datetime` 8, `stale-row-returned` 8, `unnormalized-lookup` 8. Most specs use generic `${old}`/`${new}`/`${dead}` slots; `naive-datetime` adds `${dead_file}`/`${dead_find}` because its wrong fix sits in another file. `missing-transaction`'s slots were cut from v0 by a script, and its tests inject a dropped connection with a `FailOn` proxy. `claude-config` is logged in: `validate.py --example --reword` wrote all 4 example user reports with Haiku in 14 s.
- Checked: `scripts/validate.py --all` gives 92 of 92 ok (10 test families), and no symptom holds a local path. One sibling failed first and was fixed: with `time_off` columns as plain `timestamp`, booking into time off still raised Conflict, because `taken()`'s UNION ALL with appointments casts the column back to timestamptz; its test now reads `add_time_off`'s own row. `local-day-in-utc` tests pin the process to TZ=UTC, because this Mac runs in Karachi time and would hide the `.astimezone()` dead end. Not run: `--reword` on the 92 new siblings (their `user_report` is null).
- Next session (3b): test families 11-20, same shape. Unused ideas with 8+ sites: blank env counted as set (all in config.py, so near only), wall-clock arithmetic across a DST change (London/New York doctors), a second Alembic head, wrong zone (clinic's where the doctor's is needed; also a good twin of `local-day-in-utc`), `sum()` returning Decimal. The example `row-lock-missing` stays out of `bank/families/`. Two of the 4 Haiku reports hint at the cause ("instead of holding it until the first was finished"), echoing the hidden test's assert message, so keep assert messages free of cause words. Run `validate.py --all --reword` once at the end of 3d.
- 2026-11-23, step 3b. Built 10 more test families in `bank/families/` (94 siblings: 10 teach, 20 near, 64 far): `clock-ignores-now` 11 (reads the real clock, not the `now` passed in), `settings-read-once` 11 (a setting frozen at import, in a default argument or behind a cache), `blank-counted-as-set` 11, `sql-params-out-of-order` 10, `value-pasted-into-sql` 9, `wall-clock-arithmetic` 9 (London doctors on 29 March and 25 October 2026), `migration-chain-broken` 9, `regex-not-anchored` 8, `timedelta-seconds-field` 8, `lazy-result-reused` 8 (a cursor or generator used twice). Every sibling has its own dead end, a plausible wrong fix. `settings-read-once` uses two `[[bug]]` and two `[[dead_end]]` edits per sibling. `migration-chain-broken` creates a new migration file and needs `[[fix]]` to correct its ids, because the default fix would delete the file.
- Checked: `scripts/validate.py --all` gives 186 of 186 ok (20 test families). Manifest sibling counts match the sibling folders, no symptom holds a local path, and a grep of the new hidden tests finds no cause words. Each new family passed on its first validate run. One spec mistake was caught before running: `\\n` inside a TOML literal string reaches Python as a backslash. Not run: `--reword` on the 94 new siblings.
- Next session (3c): 5 calibration and 10 absent families, same shape (plant.py wants one teach sibling per calibration family and none per absent family). Ideas held back for 3d twins: wrong zone (clinic's where the doctor's is needed; twin of `local-day-in-utc`), a count limit off by one (twin of `boundary-off-by-one`), `\d`/`isdigit()` taking non-ASCII digits (twin of `regex-not-anchored`). Facts that cost time: Alembic only warns on a reused revision id and then refuses `upgrade head` ("0006, 0006"); psycopg doesn't parse `%` when a query has no parameters; Python subtracts two datetimes with the same ZoneInfo on the wall clock. All 9 `migration-chain-broken` symptoms are the same setup error, so expect the pilot to label it easy.
- 2026-11-24, plan change (from the planning session, asked by Eashah). PLAN.md §5c adds Stack Overflow as a third lesson source: steps S1 (`so_fetch.py`, terms checked first) and S2 (`so_ingest.py`, lessons stored as unverified seeds, promoted only if they reproduce in `clinic-lite`), placed after R4. New arm SMx (store with Stack Overflow lessons; not "SO", which is the oracle), store files `memory-*-so.db`, and question 10 for Bilal. Nothing was built.
- 2026-11-24, step 3c. Built 5 calibration and 10 absent families in `bank/families/` (59 siblings). Calibration, 1 teach each: `unit-mixup` 7 (minutes read as hours or seconds, paise multiplied by 100 again, basis points as a percent), `boolean-operator-swapped` 6, `format-spec-wrong` 6 (`%m` for `%M`, `%I` for `%H`, `:5d` for `:05d`), `sql-null-comparison` 5 (`id <> NULL`, `sum()` over no rows), `exception-not-translated` 5 (ValueError or csv.Error escaping instead of ConfigError/ValidationError). Absent, 3 each, no teach: `int32-overflow`, `zero-taken-as-missing`, `accumulator-overwritten`, `loop-exits-early`, `date-datetime-mixed`, `row-by-position`, `empty-denominator`, `shared-mutable-state`, `result-discarded`, `floor-division-of-negatives`.
- Checked: `scripts/validate.py --all` gives 245 of 245 ok (20 test, 5 calibration, 10 absent), every manifest matches its sibling folders, and all 59 new siblings passed on their first run. Each new dead end was re-run with `pytest --tb=line`: all 59 fail on the intended wrong value, `DID NOT RAISE` or misleading error, none on a NameError or SyntaxError. No new hidden test names its cause; no new symptom holds a local path. Not run: `--reword` (the 59 new `user_report`s are null).
- Next session (3d): 20 twins and 10 do-not-apply, each with `of` = a stored test or calibration family and no teach sibling. At 3 siblings each (40 trick families x 3 = the 120 trick queries) that is about 90 siblings, twice 3c's size, so 3d may need two sessions. Unused twin ideas: wrong zone (of `local-day-in-utc`), a count limit off by one (of `boundary-off-by-one`), `\d`/`isdigit()` taking non-ASCII digits (of `regex-not-anchored`). Some sites already pair up: `sql-null-comparison-01` and `dead-rows-not-filtered-01` both edit `scheduling.taken()`. Run `scripts/validate.py` directly (uv, Python 3.12); `python3 scripts/validate.py` uses the system 3.9, which has no tomllib. A raw U+FEFF in a `find` needs a TOML basic string with `﻿`.
