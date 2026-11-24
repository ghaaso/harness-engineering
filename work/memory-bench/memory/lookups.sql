-- Per-run lookup log, lookups-<run>.db (PLAN.md §3.2). Kept apart from the store because a run
-- opens its store copy read-only; report.py merges these files.
CREATE TABLE IF NOT EXISTS lookups (
  id              INTEGER PRIMARY KEY,
  at              TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
  run             TEXT NOT NULL,
  arm             TEXT NOT NULL,
  stage           TEXT NOT NULL,                          -- plan, admit, work, check, learn
  trigger_point   TEXT NOT NULL CHECK (trigger_point IN ('plan', 'retry', 'stronger_model', 'apply_fix')),
  raw_error       TEXT NOT NULL,                          -- as the caller gave it, secrets scrubbed
  template        TEXT NOT NULL,
  match           TEXT NOT NULL CHECK (match IN ('lead', 'candidate', 'not_recorded')),  -- before the verify gate (M7)
  result          TEXT NOT NULL CHECK (result IN ('lead', 'candidate', 'not_recorded')),  -- what was shown
  entry_id        TEXT,                                   -- the lead, or the one candidate
  second_entry_id TEXT,                                   -- the candidate shown after a lead
  score           REAL,                                   -- coverage of the best match
  check_outcome   TEXT CHECK (check_outcome IN ('passed', 'failed', 'blocked', 'not_run')),
  chars_returned  INTEGER NOT NULL,
  tokens_returned INTEGER                                 -- NULL means not counted, never 0
);
