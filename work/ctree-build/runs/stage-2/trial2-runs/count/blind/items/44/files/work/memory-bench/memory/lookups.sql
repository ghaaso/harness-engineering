-- Per-run lookup log, lookups-<run>.db (PLAN.md §3.2). Kept apart from the store because a run
-- opens its store copy read-only; report.py merges these files.
CREATE TABLE IF NOT EXISTS lookups (
  id              INTEGER PRIMARY KEY,
  at              TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
  run             TEXT NOT NULL,
  arm             TEXT NOT NULL,
  stage           TEXT NOT NULL,                          -- plan, admit, work, check, learn
  trigger_point   TEXT NOT NULL CHECK (trigger_point IN ('plan', 'retry', 'stronger_model', 'apply_fix')),
  raw_error       TEXT NOT NULL,
  template        TEXT NOT NULL,
  result          TEXT NOT NULL CHECK (result IN ('lead', 'candidate', 'not_recorded')),
  entry_id        TEXT,
  score           REAL,
  -- passed: the check found the cause, the fix was shown; blocked: it ran and the cause is absent, the fix was
  -- withheld; failed: it could not answer (broken, timed out, no copy), the fix was withheld; not_run: no check ran
  check_outcome   TEXT CHECK (check_outcome IN ('passed', 'failed', 'blocked', 'not_run')),
  chars_returned  INTEGER NOT NULL,
  tokens_returned INTEGER                                 -- NULL means not counted, never 0
);
