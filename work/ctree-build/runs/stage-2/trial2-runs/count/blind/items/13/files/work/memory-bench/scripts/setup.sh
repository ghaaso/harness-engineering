#!/usr/bin/env bash
# Step 0 setup (PLAN.md §3.1, §6). Safe to re-run; scripts/check_setup.sh checks the result.
# It never restarts Colima: that stops every container on this Mac, so it prints the command.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
PG=clinic-lite-pg

gib=$(colima list --json | python3 -c 'import json,sys; print(json.loads(sys.stdin.readline())["memory"] // 2**30)')
if [ "$gib" -lt 4 ]; then
  echo "Colima has $gib GiB; PLAN.md wants 4. Run yourself (stops all containers for a minute):"
  echo "  colima stop && colima start --memory 4"
fi

# One Postgres 17 for clinic-lite, on 127.0.0.1 only, so trust auth is local-only.
if ! docker inspect "$PG" >/dev/null 2>&1; then
  docker run -d --name "$PG" --restart unless-stopped \
    -p 127.0.0.1:55432:5432 -v clinic-lite-pgdata:/var/lib/postgresql/data \
    -e POSTGRES_HOST_AUTH_METHOD=trust postgres:17-alpine >/dev/null
fi
docker start "$PG" >/dev/null
# TCP, because the image's first-boot init server listens on the socket only.
for _ in $(seq 60); do docker exec "$PG" pg_isready -q -h 127.0.0.1 -U postgres && break; sleep 1; done
psql() { docker exec "$PG" psql -h 127.0.0.1 -U postgres -v ON_ERROR_STOP=1 -tA "$@"; }
# Step 1 fills it with clinic-lite's schema; each run clones it (CREATE DATABASE run_<id> TEMPLATE ...).
[ "$(psql -c "SELECT 1 FROM pg_database WHERE datname = 'target_template'")" = 1 ] \
  || psql -c 'CREATE DATABASE target_template' >/dev/null

# Clean Claude config for runs: no personal memory, skills, plugins, hooks or claude.ai connectors.
cfg="$here/claude-config"
mkdir -p "$cfg"
cp "$here/config/claude-settings.json" "$cfg/settings.json"
if ! CLAUDE_CONFIG_DIR="$cfg" claude auth status 2>/dev/null | grep -q '"loggedIn": true'; then
  echo "Runs are not logged in yet. Run once yourself:"
  echo "  CLAUDE_CONFIG_DIR=\"$cfg\" claude auth login"
fi

# Keep saved sessions for mining (PLAN.md §5b): Claude Code deletes them after 30 days by default.
# 3650 is the value Claude Code's own error text suggests for ~10 years; 0 is refused.
python3 - "$HOME/.claude/settings.json" <<'PY'
import json, os, sys
path = sys.argv[1]
settings = json.load(open(path))
if settings.get("cleanupPeriodDays", 30) < 3650:
    settings["cleanupPeriodDays"] = 3650
    # Same format the file already has, written to a temp file first so a crash can't truncate it.
    with open(path + ".tmp", "w") as f:
        f.write(json.dumps(settings, indent=2, ensure_ascii=False) + "\n")
    os.replace(path + ".tmp", path)
PY
echo "setup done"
