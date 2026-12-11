#!/bin/sh
# 3a.3: store.arm_job for one job, detached, in ctree-counts:1 with the network off (as scratch-2.3c/arm.sh). Mounts
# use short targets (/job, /t2he, /repo, /out): same-path targets under ~/ctree-build came up empty on 9 Dec.
# usage: sh arm.sh A|B <container name>    (the job's arm/home must not exist yet)
L=/Users/eash/ctree-build/repo-units/_landing; T3=/Users/eash/ctree-build/trial3
ENV="-e PYTHONPATH=/w/research-tree/build/model2:/w/research-tree/build/ctree -e PYTHONDONTWRITEBYTECODE=1 \
 -e GIT_CONFIG_COUNT=1 -e GIT_CONFIG_KEY_0=safe.directory -e GIT_CONFIG_VALUE_0=* -e GIT_NO_LAZY_FETCH=1"
if [ "$1" = A ]; then
  J=$T3/A-memory-bench; mkdir -p $J/arm
  TR=/Users/eash/.claude/projects/-Users-eash-Repos-harness-engineering
  docker run -d --rm --name "$2" --network none -v "$L":/w:ro -w /w -v "$J:/job:ro" -v "$J/arm:/out" \
    -v /Users/eash/ctree-build/trial2/dry/he:/t2he:ro -v "$TR:/transcripts:ro" $ENV ctree-counts:1 sh -c "\
    python -m store.arm_job --journal /out/home --store /job/store.jsonl --checks /job/checks.jsonl --repo /t2he \
    --base 8e52a5217af6d74ded43226a354fac1eee1585a6 --transcripts /transcripts \
    --session bd94ecca:8e52a5217af6d74ded43226a354fac1eee1585a6 --session c29bdd30:922ed100bfb9ecd899c834427ae1e1e1508c6add \
    --session 8fa3e68a:d6dc165111ffdd4673b782a23ffc6c8cba5d266d --recorded-root /Users/eash/Repos/harness-engineering \
    --out-checks /out/checks-armed.jsonl --report /out/ARM-REPORT.md > /out/run.log 2>&1; echo exit \$? >> /out/run.log"
else
  J=$T3/B-mistune; mkdir -p $J/arm/empty
  docker run -d --rm --name "$2" --network none -v "$L":/w:ro -w /w -v "$J:/job:ro" -v "$J/arm:/out" \
    -v $T3/candidates/mistune:/repo/mistune:ro $ENV ctree-counts:1 sh -c "\
    python -m store.arm_job --journal /out/home --store /job/store.jsonl --checks /job/checks.jsonl --repo /repo/mistune \
    --base bf95c3291731d4c014461b60650e582f3bddd8c9 --transcripts /out/empty --recorded-root /none \
    --out-checks /out/checks-armed.jsonl --report /out/ARM-REPORT.md > /out/run.log 2>&1; echo exit \$? >> /out/run.log"
fi
