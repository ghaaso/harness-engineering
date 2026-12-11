Blind reading of stored claims
==============================

Each folder items/<n>/ is one claim about a code repository, with the repository files it rests on.

  claim.txt   the claim, one line. Other stored claims it mentions are shown as [entry 1], [entry 2], ...
  body.txt    the note that came with the claim (same numbering)
  files/      the files the claim is about, as they stood at one commit (the paths are the repository's own paths).
              If files/_listing.txt exists, a folder was too large to include whole; it lists every file in it with its size.

For each item, decide whether the claim is true of the files in files/ (read the claim as of those files; do not use anything else):

  true        the files bear the claim out
  false       the files contradict it. You MUST give the file (path as under files/) and the line number that contradicts it.
  undecided   the files do not settle it, or the claim is about something not in the files

Write one JSON line per item to answers.jsonl in this folder (the folder holding this README):

  {"n": 12, "verdict": "false", "file": "work/memory-bench/memory/store.py", "line": 41}
  {"n": 13, "verdict": "true", "file": null, "line": null}

Read every item; do not look for anything outside this folder. Do not run the code.
