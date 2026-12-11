-- The memory store (PLAN.md §3.2). One SQLite file; needs FTS5 with the trigram tokenizer.

-- The record. Rows are only ever added; `entries` is rebuilt from here by `mem rebuild`.
-- kind: recorded, reviewed, refuted, suspect, check_passed, retired (validated by `mem`, so
-- step 4a can add kinds without rebuilding an append-only table).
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

-- One row per stored problem, rebuilt from `events`.
CREATE TABLE IF NOT EXISTS entries (
  id                TEXT PRIMARY KEY,
  symptom           TEXT NOT NULL,                        -- as it first appeared
  template          TEXT NOT NULL,                        -- the masked error
  template_hash     TEXT NOT NULL,
  ambiguous         INTEGER NOT NULL DEFAULT 0 CHECK (ambiguous IN (0, 1)),
  cause             TEXT NOT NULL,
  fix               TEXT NOT NULL,
  failed_approaches TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(failed_approaches)), -- [{approach, why_failed}]: do-not-apply
  check_cmd         TEXT,
  control_bad       TEXT,                                 -- commit where the check must fire
  control_good      TEXT,                                 -- commit where it must stay quiet
  footprint         TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(footprint)),         -- [{path, sha256}]
  status            TEXT NOT NULL DEFAULT 'provisional'
                    CHECK (status IN ('provisional', 'verified', 'suspect', 'retired')),
  author_model      TEXT,
  reviewer          TEXT,
  verdict           TEXT
);
CREATE INDEX IF NOT EXISTS entries_template_hash ON entries(template_hash);

-- Trigram full-text index over entries; refill after a rebuild with
-- INSERT INTO entries_fts(entries_fts) VALUES ('rebuild');
CREATE VIRTUAL TABLE IF NOT EXISTS entries_fts USING fts5(
  template, symptom, cause,
  content = 'entries', content_rowid = 'rowid', tokenize = 'trigram'
);
