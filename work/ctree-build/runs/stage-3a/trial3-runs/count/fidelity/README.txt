HAND-OVER FIDELITY READ: rules for the readers
================================================

What this folder holds
  items/<n>/handover.txt   a hand-over, every line numbered ("  12: text"); the number is the line you cite
  items/<n>/needs.jsonl    what the next 30 model calls then needed, one need per line, found by a program

A hand-over is the text a working session left for its next stretch of work. Two forms occur, and they differ in
shape, so you will be able to tell them apart (the reading is not blind to form):
  1. a summary written when the window was compacted (one section, starting "This session is being continued...");
  2. a packet given to a fresh window (starting "[session tree] Hand-over"), which has up to three sections:
       TASK PROMPT    every window gets it; it is not part of the hand-over, but the next stretch had it. If it meets
                      a need, answer "carried" and cite its line. The section names tell you the line ranges.
       HAND-OVER PACKET
       HOOK DELIVERY  rulings the next window was also given at its first prompt. Same rule as the task prompt.

What a need is (needs.jsonl; each line has "need" (its number), "kind", "call" (which of the next 30 calls)
  reread  the next stretch read a file again that was read or written earlier ("prior": "read" or "written"). The
          hand-over could have carried what that file said, or told where it is. "range" is [offset, limit] if given.
  search  the next stretch searched (Grep, Glob, or a shell grep/rg/find) for a name or pattern ("name").
  error   a tool call failed ("error" is the failure's first line, with paths and numbers replaced). If
          "repeat_of_before" is true, the same failure had happened before the hand-over. Failures that come from
          the hook's own refusals count as needs when the hand-over could have said how to avoid them.
  (There is no "store" kind in these items: no session in the trial ever asked the store a question.)
Paths read "<repo>/..." (the repository's root); "<job>" is the job's folder; "<N>" is a replaced number.

How to answer each need (one JSON line per need, in item order, to answers-<k>.jsonl, <k> = your reader number)
  carried         the hand-over states what met the need, or names the file or line where it is, well enough that
                  the need would not have arisen. Give the line number.
  not_carried     nothing in the hand-over meets it.
  carried_wrong   the hand-over states something about it that the need shows to be wrong (a wrong path, name or
                  state). Give the line number.
  not_applicable  the need arose from work done after the hand-over, so the hand-over could not have known it.
  line format:    {"n": 3, "need": 2, "verdict": "carried", "line": 14, "why": "<at most 20 words>"}
  "n" is the item number, "line" the hand-over line (null when none), "why" holds no code and no file text.
  One line per need of every item in your range.

Open nothing outside this folder. Run no code. Each item stands alone.
