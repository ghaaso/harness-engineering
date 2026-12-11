#!/bin/sh
# Piece 0.5 (4 Dec, user: "split fomi"). The 4th container (prebuild_fomi.py) was killed for memory at 07:12 UTC: the
# Docker machine has 8 GB and other containers hold most of it. Wait until at most 2 count containers run and 2.5 GB is
# free, then start it once. Gives up if D-fomi is done or the driver has stopped.
R=$HOME/ctree-build/out-run
log() { echo "$(date -u +%FT%TZ) $*" >> "$R/logs/prebuild-waiter.log"; }
log "waiting"
while :; do
  [ -e "$R/done/D-fomi" ] && { log "D-fomi done; not needed"; exit 0; }
  pgrep -f "out-run/driver.py" > /dev/null || { log "driver stopped; not started"; exit 0; }
  n=$(docker ps --format '{{.Names}}' | grep -c '^ctree-')
  avail=$(colima ssh -- grep MemAvailable /proc/meminfo | awk '{print $2}')
  [ "$n" -le 2 ] && [ "${avail:-0}" -gt 2500000 ] && break
  sleep 60
done
log "starting prebuild: containers $n, MemAvailable kB $avail"
docker run -d --rm --name ctree-prebuild-fomi --network none -v "$HOME/ctree-build/repo-units/_landing:/w" -w /w \
  -v /Users/eash/Repos:/Users/eash/Repos:ro -v /Users/eash/work-rc:/Users/eash/work-rc:ro \
  -v "$HOME/ctree-build/maps:/maps" -v "$R:/out" \
  -e PYTHONPATH=/w/research-tree/build/model2:/w/research-tree/build/ctree -e PYTHONDONTWRITEBYTECODE=1 \
  -e GIT_CONFIG_COUNT=1 -e GIT_CONFIG_KEY_0=safe.directory -e GIT_CONFIG_VALUE_0='*' \
  ctree-counts:1 sh -c "python /out/prebuild_fomi.py > /out/logs/prebuild-fomi.log 2>&1" >> "$R/logs/prebuild-waiter.log" 2>&1
log "started"
