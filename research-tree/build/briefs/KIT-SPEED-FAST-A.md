# Brief A: stragglers, backup copies and the start's tail (kit speed-first round, 1 December 2026)

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

One helper, kind analyse, Opus. Read `research-tree/build/briefs/KIT-SPEED-FAST-COMMON.md` first; it holds the owner's
words, which outrank this brief, and the fixed criterion.

token limit 5 M (expected about 4 M, basis hc1-0110)

Deliverable: `research-tree/build/units/kit-speed/fast/A-TAIL.md`, decision blocks and a simulation spec.

## Read in full yourself (the papers held here; no download)

In `docs/program/evidence/round3-2026-11-18/papers/budget/`: `mapreduce/paper.txt` (backup tasks), `late/paper.txt`
(speculating the task that finishes farthest in the future), `mantri/paper.txt` (restart or duplicate by cause),
`dolly/paper.txt` (cloning small jobs' tasks from the start). The library's lines on them: a1-0345 to a1-0348, a1-0407,
a1-0518 (`bash library/lookup.sh -f <id>`).

## Decide

1. **Backup copies.** With tokens free: which pieces get copies (all from the start as Dolly does for small jobs; the
   last running ones as MapReduce does; the one estimated to land last as LATE does; by cause as Mantri does), how many,
   started when, and which copy is kept (first to land through the check; the rest stopped). Weigh against the 20-session
   limit: a copy takes a seat another piece could use. Our start is heavy-tailed (p90 661 s against median 208 s); a
   piece's time is unknown until one finishes.
2. **The start's tail**: copies against D69's take-back (an idle session takes back a piece whose helper is still
   starting); keep, combine or replace.
3. **Redo and copies.** Whether a copy shortens the redo path (q = 0.096 at 0.52 of a piece); no two copies of one piece
   ever ran in the held jobs, so how far copies fail together is uncounted: least favourable is together. Say whether
   any count from held data narrows it; if one does, run it (count 11).
4. Where copies collide at landing (two sessions editing the same files): the rule that keeps the result safe.
