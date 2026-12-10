#!/bin/sh
# Her suite plus FR's tests, in d2-embed-gpu:4 with the network off; the copy mounted read-only.
# usage: sh run-tests.sh <code root on the host, C:/...> [pytest args]
SRC="$1"; shift
MSYS_NO_PATHCONV=1 docker run --rm --network none \
  --mount "type=bind,source=$SRC,target=/code,readonly" \
  -e PYTHONPATH=/code/research-tree/build/model2:/code/research-tree/build/ctree -e PYTHONDONTWRITEBYTECODE=1 \
  -w /code/research-tree/build/ctree --entrypoint sh d2-embed-gpu:4 \
  -c 'git config --global user.email t@t && git config --global user.name t && python -m pytest -q -p no:cacheprovider "$@"' sh "$@"
