# check-fast: result (2026-12-02)

The owner's word: "do it" (to shortening lane 1's time in a level run; cap 5 M, then raised by his "Yes, finish it").
Record: cf-0001.

## What changed (no floor or baseline changed)
1. C-044 (memory) is pinned to no lane: phase P's first unit, on whichever lane claims it, against today's tool in the same
   run as before. Any lane may be the side lane for the cargo checks beside it (run.mjs).
2. A wait for live data stops when the page has stopped (drive.mjs untilLive; page.mjs liveReady, C-034, C-043): the page's
   state() throws for 2 s, or its error line holds text and its state (live, sessions, nodes) has not moved for 5 s. The
   program is stopped and the check cannot run, with the page's first error as its found value. A wait that runs out also
   stops the program (C-044 used to leave its build holding port 7449, which made C-048 and C-049 wait 120 s in
   par-windows' run).
3. Phase Q prints and records (run record `laneWait`) how long the run waited for lane 1 and which run held it.

The first version of (2) watched only for state() throwing; on this build it never fired (after run 1: 1467 s, nothing
faster). A probe showed the page catches the Wasm error, writes it to its error line and stays at 0 nodes; the error-line
condition was added and the run repeated.

## Proof
`SESSION_TOOL_WINDOW=background node run.mjs --only C-041,C-043,C-044,C-048,C-049,C-027,C-029,C-042 --lanes 4`, same build
(C:/rust-work/target-par-windows, its page broken by the stale Wasm pair: `unknown kind "counts"`), lane 1 free both times.

| | before | after |
|---|---|---|
| wall | 1485 s | 692 s |
| phase P (C-044 sets it) | 705 s | 619 s |
| C-027 / C-029 / C-042 | 95 / 102 / 105 s | 11 / 13 / 14 s |
| C-041 | 129 s | 40 s |
| C-043 | 629 s | 10 s |
| C-048 / C-049 | hold, 14 / 5 s | hold, 14 / 6 s |
| result | 2 hold, 6 fail | 2 hold, 6 fail (the same ids) |

Changed result: none. Changed found values: the six failing checks now give the page's first error
(`Error: input: unknown kind "counts" | at __wbg_Error_... picture.js:270:25 | ...`) instead of "no data in 90 s" or
"a run did not finish". Logs: C:/rust-work/logs/check-fast-before.log, check-fast-after.log (first version),
check-fast-after2.log.

Phase P is now set by today's tool's 10-minute memory run inside C-044; the build's half fails at once.

## Not tested
- A healthy page: none was at hand (this build's page is broken). The stop conditions need an error (thrown, or in the
  error line), so a page without one waits as before, but no healthy run was made with this code.
- C-044 unpinned with a cargo side lane beside it, and the lane-1 wait report with another run holding lane 1: both need a
  level run (`--level 2 --lanes 4`); this run had no cargo checks and lane 1 was free ("waited 1 s").
- `node --test lanes.test.mjs run.test.mjs`: 18 of 18 pass (run before the error-line condition, which is in drive.mjs only).

FM-02.hash: the lines of run.mjs, drive.mjs and page.mjs renewed under cf-0001 (this covers par-windows' drive.mjs and
run.mjs too); every protected file matches its line.
