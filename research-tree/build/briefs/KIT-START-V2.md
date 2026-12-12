# Brief V2: count 13, what a helper's time to its first write is made of (kit start round, 1 December 2026)

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

One helper, kind build, Sonnet, of the designer session 470516f5 (state file `research-tree/build/KIT-SPEED-STATE.md`).

token limit 2 M (expected about 1.4 M, basis hc1-0110)

Deliverable: `research-tree/build/units/kit-speed/measure/count13-start-anatomy.mjs`, run once, its output
`measure/out/count13-start-anatomy.json`, and a section "Count 13" appended to `research-tree/build/units/kit-speed/MEASUREMENTS.md`.

The owner asked, verbatim: "The helper startup is our real limit ... First of all, be sure that this statement is
actually accurate to what is actually going on". Count 5 calls a helper's "start" the time from its first event to its
first write: median 208 s over a median 17 calls. This count says what that time is made of and what the lead's own
counterpart is. Held transcripts only: no run, no model, nothing over the network.

Pattern: `measure/count2b-redo-size.mjs` and `measure/count5-*.mjs` (imports from `./lib.mjs`, `out(...)`). The cache's
fields are listed at the top of `measure/extract.mjs` (msgs [t,id,model,in,cc,cr,out], uses [t,id,name,kind,paths,x],
res [t,id,err,x]). Run from `research-tree/build/units/kit-speed/measure` with the environment
`KIT_CACHE=C:/Users/User/AppData/Local/Temp/claude/29140a92c6ee6732/470516f5-1823-4f2e-957e-5d572f7649cb/scratchpad/kit-speed-cache`.
Each command under two minutes.

Count, over count 5's population (writing helpers; give n for every figure; median, p25, p75, p90):

1. **Spawn latency**: the parent's helper call (kind `helper`, matched through `res` x.agentId or the job builder in
   lib.mjs) to the helper's first event. It is not inside count 5's 208 s.
2. **The pre-write phase by time**: split first event to first write into (a) tool time, from each call to its result,
   by kind (read, search, shell, test, build, web, helper, other); (b) model time, the rest: from the first event or a
   result to the next call. Shares of the phase and seconds.
3. **By steps**: calls before the first write by kind; model turns (distinct message ids) before it; calls per turn
   (how often several calls go out in one message); seconds of model time per turn; output tokens per turn (msgs `out`)
   and the turn's context size (in + cc + cr).
4. **The writing turn itself**: the model time and output tokens of the turn that makes the first write (the write's
   own body is generated inside it), against the earlier turns.
5. **The rest of the helper's life**: active time after the first write; files written; the pre-write share of the
   helper's whole active time.
6. **The lead's counterpart, in main threads**: (a) for main sessions that never started a helper: the first event
   (after each human message that begins a job, if lib.mjs's jobs give it; else the thread's first event) to the first
   write: seconds, calls, turns; (b) for every thread, main and helper apart: each first write to a file the thread had
   not written before, after its first: the seconds of active time and the calls and turns since its previous write
   call (how long a session already at work takes to get from one file to the next).
7. **Splits of the 208 s**: by model; by brief length (x.plen); by whether the brief names a file path (if the prompt
   text is not in the cache, say so and skip); by the number of calls before the first write (1 to 3, 4 to 8, 9 to 20,
   over 20): seconds and share of helpers.

In MEASUREMENTS.md: a table of the figures with n, and under it "Not counted" for anything the cache does not hold.
Edit no other file. Do not commit, stash, reset or switch branches (shared checkout). Hand back under ten lines: the
main figures with n (items 1, 2, 3, 4, 6), and what could not be counted.
