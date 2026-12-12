# Brief V3: count 14, where a whole job's time goes (kit start round, 1 December 2026)

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

One helper, kind build, Sonnet, of the designer session 470516f5 (state file `research-tree/build/KIT-SPEED-STATE.md`).

token limit 2 M (expected about 1.4 M, basis hc1-0110)

Deliverable: `research-tree/build/units/kit-speed/measure/count14-job-profile.mjs`, run once, its output
`measure/out/count14-job-profile.json`, and a section "Count 14" appended to `research-tree/build/units/kit-speed/MEASUREMENTS.md`.

The owner, verbatim: "maximizing as much throughput and speed as possible"; and, shown three scheduling ideas from
published work: "these three arent a good enough breakthrough". Count 13 found that a helper's time before its first
write is model turns of looking (13 turns, one call a turn, 78 % model time), not a launch. This count profiles whole
jobs the same way, so each way of speeding the work has a ceiling: what share of a job's time it could remove at most.
Held transcripts only: no run, no model, nothing over the network.

Pattern and cache: as `measure/count13-start-anatomy.mjs` (read it first; reuse its way of splitting tool time and model
time per turn). Run from `research-tree/build/units/kit-speed/measure` with the environment
`KIT_CACHE=C:/Users/User/AppData/Local/Temp/claude/29140a92c6ee6732/470516f5-1823-4f2e-957e-5d572f7649cb/scratchpad/kit-speed-cache`.
Each command under two minutes.

Population: count 7's 558 writing jobs (`measure/count7-fourhour.mjs` shows how they are built), every thread of a job
(main and helpers) counted as count 7 counts W. Report overall and by size of W (under 7, 7-20, 20-40, 40-98, 98-240,
over 240 minutes), pooled shares of W and per-job medians, with n.

1. **A turn's class** (a turn = one message id with its calls): `look` (all its calls are read, search, web, or a shell
   command that only inspects: starts with or pipes only ls, cat, head, tail, sed -n, grep, rg, find, wc, git status,
   git log, git diff, git show, pwd, echo, type, dir, Get-Content, Get-ChildItem, Select-String and the like; print the
   pattern you used), `write` (has an edit or write call), `run` (test, build, or a shell command that runs code),
   `hand` (starts a helper or session), `talk` (no call: text only), `other`.
2. **Time by class**: model time and tool time of each class, as shares of W. Turns per job by class.
3. **Looking runs**: maximal runs of consecutive `look` turns in a thread. Their length in turns and seconds; the share
   of W inside runs of 2 or more; the model time that would go if each run were one turn (run's model time minus its
   longest turn): the ceiling of sending independent look-ups together.
4. **Output speed**: output tokens per second of model time, for `write` turns and for the rest; the share of W that is
   model time of `write` turns; output tokens per `write` turn; share of `write` turns that use Write (whole file)
   against Edit (a patch), by the tool name.
5. **Per-turn floor**: model seconds of turns with under 100 output tokens (the fixed cost of a turn), median and p90,
   against context size (in + cc + cr) in bands under 50 K, 50-100 K, 100-200 K, over 200 K.
6. **Waiting**: tool time of calls over 60 s (count 4's long commands) as a share of W; time between a helper's last
   event and the lead's next turn where it can be read.
7. **Before the first write and between writes**: share of W that is `look` time before the job's first write (the
   front) and `look` time between writes (finding the next place).
8. **Looked at but not used**: share of files read or searched in a job that the job never wrote and that no later
   call of the job named again (one-time look-ups): count and share of `look` time, if the paths allow it.

In MEASUREMENTS.md: one table (shares of W by class, overall and by size) and a short list of the ceilings (items 3, 4,
5, 7), then "Not counted". Edit no other file. Do not commit, stash, reset or switch branches (shared checkout). Hand
back under ten lines: the shares of W by class overall, the ceilings of items 3, 4 and 7, the per-turn floor, and what
could not be counted.
