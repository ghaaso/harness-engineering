#!/bin/sh
# Job B's way to run anything of the mistune clone (trial3/JOBS.md B.5): in ctree-counts:1, network off, the work tree
# mounted read-only at /repo/mistune, in the same folder relative to it. mistune is downloaded code, so its tests and
# scripts never run on the Mac.   usage, from inside the clone:  sh <path>/mt.sh [command ...]
# With no command it runs the whole suite: python -m pytest -q tests/
T=$(git rev-parse --show-toplevel 2>/dev/null) || { echo "mt.sh: run it inside the mistune clone" >&2; exit 2; }
R=$(pwd -P); T=$(cd "$T" && pwd -P); SUB=${R#"$T"}
[ $# -eq 0 ] && set -- python -m pytest -q tests/
exec docker run --rm --network none -v "$T:/repo/mistune:ro" -w "/repo/mistune$SUB" -e PYTHONDONTWRITEBYTECODE=1 \
  -e PYTEST_ADDOPTS="-p no:cacheprovider" -e PYTHONPATH=/repo/mistune/src ctree-counts:1 timeout 600 "$@"
