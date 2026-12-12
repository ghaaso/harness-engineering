# Brief V1: which cost binds in the speed-first simulation (kit start round, 1 December 2026)

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

One helper, kind build, Sonnet, of the designer session 470516f5 (state file `research-tree/build/KIT-SPEED-STATE.md`).

token limit 2 M (expected about 1.4 M, basis hc1-0110)

Deliverable: a mode of `research-tree/build/units/kit-speed/check-speed.mjs` that prints sensitivity rows, and its
output `research-tree/build/units/kit-speed/check-output-sens.txt`.

The owner asked, verbatim: "The helper startup is our real limit ... First of all, be sure that this statement is
actually accurate to what is actually going on". The speed-first design (D71 to D76 in the script's header) reaches a
median 0.76 of each job's speed limit. This brief finds which simulated cost holds the rest.

1. Read `check-speed.mjs` once (36 KB). Do not change the judged run: the criterion lines, the "before" and "after"
   designs, the existing rows and `per-job-fast.json` stay as they are in what they compute.
2. Add a mode, environment `KIT_SPEED_SENS=1`: it runs only the rows below over all 558 jobs (the same replays and random
   streams as the existing "printed beside" rows, 400 a job), prints one line per row in the existing row format (slower,
   reach, score median and p10, W/T median by size) plus W/T mean by size and overall, writes nothing but its printed
   output, and exits before the criterion and the form checks. Each row is the speed-first design with one term changed:
   a. the design itself (same replays; the reference);
   b. every session's start 0;
   c. every start halved;
   d. every start a fixed 30 s;
   e. redo off (q = 0);
   f. naming cost 0;
   g. the check free (c_run 0 and no lane wait);
   h. no limit on sessions at once;
   i. the commit gate told the truth (commit whenever the true finish is earlier);
   j. b, e, f and g together (every simulated overhead off: the score should come near 1; if it does not, say what
      term is left in the code path);
   k. b alone but with the naming threshold of D71 recomputed for start 0 (if the threshold table depends on the start);
   l. the job's own speed limit as the criterion defines it, T_lim, as W/T_lim by size (no simulation; the ceiling).
3. Smoke it on the script's smoke set first (`KIT_SPEED_SMOKE=1 KIT_SPEED_SENS=1`), each command under two minutes.
   Then start the full mode in the background, output to `check-output-sens.txt` (expect several minutes), and hand
   back without waiting for it: say the command you started and the time.

Edit no other file. Do not commit, stash, reset or switch branches (shared checkout). Hand back under six lines: what
each row changes in the code, and anything in the list you could not build as written.
