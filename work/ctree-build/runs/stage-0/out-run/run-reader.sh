cd ~/ctree-build/repo-units/_landing
S=$(date +%s)
docker run --rm --network none -v "$PWD":/w -w /w -v ~/.claude/projects:/transcripts:ro -v ~/ctree-build/out-run/reader:/out \
  -e PYTHONPATH=/w/research-tree/build/ctree -e PYTHONDONTWRITEBYTECODE=1 ctree-counts:1 python -m counts run /transcripts /out
echo "EXIT $? SECONDS $(( $(date +%s)-S ))"
