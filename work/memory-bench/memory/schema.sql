-- The memory store (PLAN.md §3.2). One SQLite file; needs FTS5 with the trigram tokenizer.

-- The record. Rows are only ever added; `entries` is rebuilt from here by `mem rebuild`.
-- kind: recorded, check_passed, reviewed, refuted, suspect, retired, plus refused (the write gate
-- said no; no entry) and missed_existing (an entry already held this cause but wasn't found).
-- Validated by memory/mem.py (KINDS), so new kinds need no change to this append-only table.
CREATE TABLE IF NOT EXISTS events (
  id       INTEGER PRIMARY KEY,
  at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
  entry_id TEXT NOT NULL,
  kind     TEXT NOT NULL,
  actor    TEXT,                                          -- model or script that wrote it
  body     TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(body))
);
CREATE INDEX IF NOT EXISTS events_entry ON events(entry_id, id);

CREATE TRIGGER IF NOT EXISTS events_no_update BEFORE UPDATE ON events
BEGIN SELECT RAISE(ABORT, 'events is append-only'); END;
CREATE TRIGGER IF NOT EXISTS events_no_delete BEFORE DELETE ON events
BEGIN SELECT RAISE(ABORT, 'events is append-only'); END;

-- One row per stored problem, rebuilt from `events` (dropped and re-made, never migrated).
CREATE TABLE IF NOT EXISTS entries (
  id                TEXT PRIMARY KEY,
  symptom           TEXT NOT NULL,                        -- as it first appeared, scrubbed
  template          TEXT NOT NULL,                        -- the masked error line, derived at rebuild
  template_hash     TEXT NOT NULL,
  ambiguous         INTEGER NOT NULL DEFAULT 0 CHECK (ambiguous IN (0, 1)),
  cause             TEXT NOT NULL,
  cause_key         TEXT NOT NULL DEFAULT '',             -- same key = same cause: duplicates, missed lookups, ambiguity
  fix               TEXT NOT NULL,
  failed_approaches TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(failed_approaches)), -- [{approach, why_failed}]: do-not-apply
  check_spec        TEXT CHECK (check_spec IS NULL OR json_valid(check_spec)),       -- {repo, cmd, files, timeout}; NULL for a seed
  control_bad       TEXT,                                 -- commit where the check must fire
  control_good      TEXT,                                 -- commit where it must stay quiet
  footprint         TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(footprint)),         -- [{path, good, bad}]: blob ids the control pair was shown on
  status            TEXT NOT NULL DEFAULT 'provisional'
                    CHECK (status IN ('provisional', 'verified', 'unverified_seed', 'suspect', 'retired')),
  source            TEXT CHECK (source IN ('planted', 'session', 'stackoverflow')),
  provenance        TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(provenance)),      -- Stack Overflow: link, authors, licence
  author_model      TEXT,
  reviewer          TEXT,
  verdict           TEXT
);
CREATE INDEX IF NOT EXISTS entries_template_hash ON entries(template_hash);

-- Trigram full-text index over entries, kept in step by the three triggers below.
CREATE VIRTUAL TABLE IF NOT EXISTS entries_fts USING fts5(
  template, symptom, cause,
  content = 'entries', content_rowid = 'rowid', tokenize = 'trigram'
);
CREATE TRIGGER IF NOT EXISTS entries_fts_insert AFTER INSERT ON entries BEGIN
  INSERT INTO entries_fts (rowid, template, symptom, cause) VALUES (new.rowid, new.template, new.symptom, new.cause);
END;
CREATE TRIGGER IF NOT EXISTS entries_fts_delete AFTER DELETE ON entries BEGIN
  INSERT INTO entries_fts (entries_fts, rowid, template, symptom, cause) VALUES ('delete', old.rowid, old.template, old.symptom, old.cause);
END;
CREATE TRIGGER IF NOT EXISTS entries_fts_update AFTER UPDATE ON entries BEGIN
  INSERT INTO entries_fts (entries_fts, rowid, template, symptom, cause) VALUES ('delete', old.rowid, old.template, old.symptom, old.cause);
  INSERT INTO entries_fts (rowid, template, symptom, cause) VALUES (new.rowid, new.template, new.symptom, new.cause);
END;
