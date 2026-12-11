#!/bin/sh
# 1.8's recount: one container, network off, every mount read-only except /v (this folder).
H=/Users/eash/ctree-build
B=$H/repo-units/_landing/research-tree/build
P=/Users/eash/.claude/projects
W=$H/trial-runs-2/count
V=$H/verdict-1.8
M=""
for f in -Users-eash-ctree-build-trial-runs-2-h1-kit -Users-eash-ctree-build-trial-runs-2-h2-kit \
         -Users-eash-ctree-build-trial-runs-2-n1-kit -Users-eash-ctree-build-trial-runs-2-n2-kit \
         -Users-eash-ctree-build-trial-runs-n1-kit -Users-eash-ctree-build-trial-runs-n2-kit; do
  M="$M -v ${P}/${f}:/t/${f}:ro"
done
exec docker run --rm --network none --name ctree-verdict18 --memory 3g \
  -v "${B}:${B}:ro" -v "${W}:/w:ro" -v "${V}:/v" $M -v "${H}/trial/store.jsonl:${H}/trial/store.jsonl:ro" \
  -e PYTHONPATH="/w:${B}/model2:${B}/ctree" -e PYTHONDONTWRITEBYTECODE=1 -e PYTHONHASHSEED=0 -w /v \
  ctree-counts:1 python /v/replay18.py
