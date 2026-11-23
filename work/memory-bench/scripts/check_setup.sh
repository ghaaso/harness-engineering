#!/usr/bin/env bash
# Step 0 done-when (PLAN.md §12): exits 0 only if every check passes. Makes no AI calls.
set -uo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
PG=clinic-lite-pg
fails=0
ok()  { echo "ok    $1"; }
bad() { echo "FAIL  $1"; fails=$((fails + 1)); }
if_ok() { local name=$1; shift; if "$@" >/dev/null 2>&1; then ok "$name"; else bad "$name"; fi; }
psql() { docker exec "$PG" psql -h 127.0.0.1 -U postgres -v ON_ERROR_STOP=1 -tA "$@"; }

# Colima
gib=$(colima list --json 2>/dev/null | python3 -c 'import json,sys; print(json.loads(sys.stdin.readline())["memory"] // 2**30)' 2>/dev/null)
if [ "${gib:-0}" -ge 4 ]; then ok "colima VM has $gib GiB"
else bad "colima VM has ${gib:-?} GiB, needs 4 (colima stop && colima start --memory 4)"; fi

# Postgres
v=$(psql -c 'SHOW server_version_num' 2>/dev/null)
if [[ $v == 17* ]]; then ok "postgres 17 is up in $PG ($v)"; else bad "postgres 17 is up in $PG (got '${v:-nothing}')"; fi
if_ok "postgres answers on 127.0.0.1:55432 from the Mac" nc -z 127.0.0.1 55432
if_ok "a run database clones from target_template" psql \
  -c 'DROP DATABASE IF EXISTS run_setupcheck' \
  -c 'CREATE DATABASE run_setupcheck TEMPLATE target_template' \
  -c 'DROP DATABASE run_setupcheck'

# SQLite store
python3 - "$here/memory/schema.sql" "$here/memory/lookups.sql" <<'PY' || fails=$((fails + 1))
import os, pathlib, shutil, sqlite3, sys, tempfile

schema, lookups = (open(p).read() for p in sys.argv[1:3])
results = {}
tmp = tempfile.mkdtemp()
store = os.path.join(tmp, "memory-0.db")
db = sqlite3.connect(store)
db.executescript(schema)
db.execute("INSERT INTO events (entry_id, kind) VALUES ('e1', 'recorded')")
add = "INSERT INTO entries (id, symptom, template, template_hash, cause, fix) VALUES (?, ?, ?, ?, ?, ?)"
db.execute(add, ("e1", "TypeError: can't compare offset-naive and offset-aware datetimes",
                 "TypeError: can't compare offset-naive and offset-aware datetimes", "h1",
                 "naive datetime from utcnow() compared with an aware one", "datetime.now(timezone.utc)"))
db.execute(add, ("e2", "UniqueViolation: duplicate key value violates unique constraint",
                 "UniqueViolation: duplicate key value violates unique constraint <name>", "h2",
                 "two Alembic revisions share a down_revision", "re-point one revision"))
db.execute("INSERT INTO entries_fts (entries_fts) VALUES ('rebuild')")
db.commit()

def refused(sql):
    try:
        db.execute(sql)
    except sqlite3.DatabaseError as e:
        return "append-only" in str(e)
    return False

results["an UPDATE on events is refused"] = refused("UPDATE events SET kind = 'x'")
results["a DELETE on events is refused"] = refused("DELETE FROM events")
hits = db.execute(
    "SELECT e.id, bm25(entries_fts) FROM entries_fts JOIN entries e ON e.rowid = entries_fts.rowid"
    " WHERE entries_fts MATCH ? ORDER BY bm25(entries_fts)", ('"offset-naive"',)).fetchall()
results["FTS5 trigram finds part of an error, ranked by bm25"] = [h[0] for h in hits] == ["e1"]
db.close()

copy = os.path.join(tmp, "run-copy.db")
shutil.copy(store, copy)
ro = sqlite3.connect(pathlib.Path(copy).as_uri() + "?mode=ro", uri=True)
try:
    ro.execute("INSERT INTO events (entry_id, kind) VALUES ('e3', 'recorded')")
    results["a read-only store copy refuses writes"] = False
except sqlite3.OperationalError as e:
    results["a read-only store copy refuses writes"] = (
        "readonly" in str(e) and ro.execute("SELECT count(*) FROM entries").fetchone()[0] == 2)

try:
    sqlite3.connect(":memory:").executescript(lookups)
    results["the lookups schema loads"] = True
except sqlite3.DatabaseError:
    results["the lookups schema loads"] = False
shutil.rmtree(tmp)

for name, passed in results.items():
    print(("ok    " if passed else "FAIL  ") + name + (f" (sqlite {sqlite3.sqlite_version})" if name.startswith("FTS5") else ""))
sys.exit(0 if all(results.values()) else 1)
PY

# Clean Claude config
cfg="$here/claude-config"
if_ok "claude-config/settings.json matches config/claude-settings.json" cmp -s "$cfg/settings.json" "$here/config/claude-settings.json"
leaks=$(cd "$cfg" 2>/dev/null && ls -d CLAUDE.md skills agents commands plugins hooks 2>/dev/null; find "$cfg/projects" -type d -name memory 2>/dev/null)
if [ -z "$leaks" ]; then ok "claude-config has no CLAUDE.md, skills, agents, commands, plugins, hooks or memory"
else bad "claude-config holds personal context: $leaks"; fi
days=$(python3 -c 'import json,os; print(json.load(open(os.path.expanduser("~/.claude/settings.json"))).get("cleanupPeriodDays", 30))' 2>/dev/null)
if [ "${days:-0}" -ge 3650 ]; then ok "saved sessions are kept $days days (cleanupPeriodDays in ~/.claude/settings.json)"
else bad "cleanupPeriodDays is ${days:-unreadable}, needs at least 3650 so sessions survive until mined (scripts/setup.sh sets it)"; fi
if CLAUDE_CONFIG_DIR="$cfg" claude auth status 2>/dev/null | grep -q '"loggedIn": true'; then
  ok "claude-config is logged in"
else
  echo "warn  claude-config is not logged in; needed from step 7a: CLAUDE_CONFIG_DIR=\"$cfg\" claude auth login"
fi

[ "$fails" -eq 0 ] && echo "check_setup: all passed" || echo "check_setup: $fails failed"
exit $((fails > 0))
