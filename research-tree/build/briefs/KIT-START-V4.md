# Brief V4: count 15, what the front and the largest piece are made of (kit start round, 1 December 2026)

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

One helper, kind build, Sonnet, of the designer session 470516f5 (state file `research-tree/build/KIT-SPEED-STATE.md`).

token limit 2 M (expected about 1.4 M, basis hc1-0110)

Deliverable: `research-tree/build/units/kit-speed/measure/count15-ceiling-parts.mjs`, run once, its output
`measure/out/count15-ceiling-parts.json`, and a section "Count 15" appended to `research-tree/build/units/kit-speed/MEASUREMENTS.md`.

The owner, verbatim: "not just that aim for breakthroughs". What the record now shows (`units/kit-speed/start/ceiling.txt`):
over all held jobs, weighted by time, the design reaches 2.4 times stock and the best any schedule could reach is 3.1
times, because a job's best time is its front F (the lead's active time before any thread's first write) plus its
largest piece plus the check. With the front gone, pieces twice as fine and no limit on sessions the ceiling is 10.
Count 14 found look-up turns are only 11 % of a job's time. This count says what the front and a piece are made of, so
the design can attack them. Held transcripts only: no run, no model, nothing over the network.

Pattern and cache: as `measure/count14-job-profile.mjs` (read it first; reuse its turn classes, its split of model and
tool time, and its job set; `measure/count7-fourhour.mjs` shows how F and the first write are found). Run from
`research-tree/build/units/kit-speed/measure` with the environment
`KIT_CACHE=C:/Users/User/AppData/Local/Temp/claude/29140a92c6ee6732/470516f5-1823-4f2e-957e-5d572f7649cb/scratchpad/kit-speed-cache`.
Each command under two minutes. Report overall and by size of W (under 7, 7-20, 20-40, 40-98, 98-240, over 240
minutes), pooled and per-job median, with n.

1. **The front by class**: the main thread's active time before the job's first write (count 7's F), split by count
   14's turn classes (look, run, hand, talk, other), model time and tool time apart; turns in the front; output tokens
   in the front; the share of the front after the lead's first helper start (helpers already running while the lead
   has not written). Also: of jobs with helpers, the share whose first write was a helper's.
2. **Split `other`** (28 % of W in count 14): by what its calls are, from the tool name and the command's first 240
   characters and flags the cache holds: a shell command that writes a file (redirect, heredoc, tee, sed -i, a script
   writing files: the SHWRITE flag in `extract.mjs`), git commands that change state, shell that runs code mixed with
   look-ups, session and task tools (names beginning mcp__ or the like), anything else. Shares of W.
3. **Long commands** (calls over 60 s, 21.6 % of W in count 14): by kind (test, build, a script or model run, docker,
   a wait or sleep loop, other; print the patterns), foreground against background, and for foreground ones whether the
   thread made any other call meanwhile. Share of W that is a thread waiting on one command with nothing else going on.
4. **The join**: after a helper's result arrives, the lead's time to its next turn and that turn's model time and
   output tokens (count 14's helperWait has the first); the lead's turns between its last helper result and the job's
   end, as a share of W (the tail after the pieces).
5. **Pieces inside a job**: for each thread, the active time between consecutive first-writes of new files (count 13's
   item 6b gives the pattern) as that file's time; per job the largest file time over the mean file time, and the share
   of the job's W after F that the largest file holds; files per job; edit calls per file; share of files written
   once against edited again later (and by another thread).
6. **One-file jobs** (188 of 558 in count 7's rows, 14 % of all hours): their W by class, and write turns per job.

In MEASUREMENTS.md: a table per item with n, then "Not counted". Edit no other file. Do not commit, stash, reset or
switch branches (shared checkout). Hand back under ten lines: items 1 to 5 in one line each with their main figures,
and what could not be counted.
