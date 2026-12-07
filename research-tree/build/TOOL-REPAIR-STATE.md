# Session tool repair, step 1 (under the screen): state

Session tool-under (orchestrate, Opus). Started 2026-12-07 21:58 UTC (8 December 02:58 on the PC's clock, which the
shell labels PST but runs 5 hours ahead of UTC). Top session: local_efa8f11d.

**His words outrank this file.** 8 December 2026, unedited: "start the repair no rigorous adversarial reviews, only code
tests i will see the tool myself". No refuter, blind reader, second opinion, panel or audit; a unit is done when its
code tests pass and the whole suite passes on the joined head. His other words and the order of repair:
`research-tree/build/briefs/TOOL-REVIEW-2026-12-07.md`.

Phase: A (sizing), **stopped at its token limit, not finished.** Building waits for the cap he agrees.

## Stop at the limit (2026-12-07 22:08 UTC, clock read)

Phase A's limit was 9 M. At 22:07 UTC the count (`count-tokens.mjs`, helpers included) stood at 15.16 M; at 22:08,
16.02 M. Three Sonnet read helpers were started at 22:0x UTC with limits 3, 3 and 2.5 M; each spent far more than its
expected 1.2-1.5 M (the record of helper estimates running low held again), and the coordinator did not count the
helpers in before starting them. The data-side reader was stopped at 22:08 before writing its file.

What exists:
- `research-tree/build/tool-repair/phaseA-process.md` (done): how units were built, tested and landed; per-unit cost
  (median 3.26 M over the last 12 units; 8.9-15.7 M for diffs of 480-640 lines; coordinator about 35 % of a round);
  the bounding checks (C-041 already fails at 9-16 ms; FM-10.rescan needs `RESCAN_MS` at most 500; no check covers
  idle CPU; `.cargo/config.toml` is a protected file under FM-02).
- `research-tree/build/tool-repair/phaseA-actions.md` (done): items O1, O2, O4, step 3's open fact, O10, O11 against the
  code, each with changes, a fail-first test and a size guess: O1 130-200 lines (needs a wait check on the server and a
  rebuilt Wasm pair); O2 90-120; O4 300-450 (the largest); step 3: delivery only through the relay mod, nothing opens a
  session in the app, unknown without a live trial on a throwaway session; O10 30-110; O11 110-170 (the target folder
  line is in a protected file: left as is, `CARGO_TARGET_DIR` already overrides it). `index.html` is touched by O1, O2,
  O4 and O10: one writer, order O10, O2, then O1 with O4 as one unit.
- Not done: the data side (polling to change reports, reading only added bytes, every project read, the reader's misses
  and double counts, one failure count, helper labels, the files a session wrote). Nothing of it was written.

To finish phase A: read the data side (one Sonnet reader, about 4-5 M by what these readers spent), then cut the units,
order and cap here. Needs a new limit from the top session.

## Downloads this step would need (nothing downloaded; needs his word)

Looked up on crates.io's public API on 2026-12-07 22:0x UTC (metadata only, no project data sent).

| Crate | Version | Size | Licence | In Cargo.lock now | Downloaded on this PC when |
|---|---|---|---|---|---|
| notify | 8.2.2 | 64 KB | CC0-1.0 | no | every build |
| notify-types | 2.3.1 | 25 KB | MIT or Apache-2.0 | no | every build |
| objc2-core-services | 0.3.2 | 122 KB | (Apple bindings) | no | Mac build only (default feature `macos_fsevent`) |
| inotify, inotify-sys, kqueue, kqueue-sys | 0.11.x, 0.1.5, 1.1.1, 1.0.4 | 26, 7, 22, 7 KB | | no | never here (Linux and BSD); entered in the lock only |

Its other needs are already locked: windows-sys 0.61.2 (notify asks ^0.61 with six Win32 features; features of a locked
crate need no download), walkdir 2.5.1, libc 0.2.191, log 0.4.35, bitflags 2.13.2, mio 1.2.5, objc2-core-foundation
0.3.2, crossbeam-channel 0.5.17. Source: https://crates.io/crates/notify. Not in the local cargo cache.

Why this crate: the server cannot call ReadDirectoryChangesW itself, because the workspace forbids unsafe code
(`Cargo.toml` `unsafe_code = "forbid"`, protected table, FM-02); `notify` wraps it (and FSEvents on a Mac), as
`docs/program/session-tool-language-2026-12-07/DECISION.md` names. Version 8.2.2 rather than 9.0.0 (2026-11-21,
185 KB): 9.0.0 adds xxhash-rust and asks windows-sys features of its own; 8.2.2 is the smaller set.
Without the download, the poll can only be slowed, which breaks the hook-line delay check C-041 (3 to 6 ms today).

## How "done" is measured (the method of DECISION.md, before and after)

Before: the figures of 2026-12-07 on the installed program (process 36360): 52.4 % of one core with no byte appended in
the 60 s before, 68.4 % while sessions wrote (process CPU time, two samples 30 s apart); one full read 15.2, 11.7,
9.4 s (reader.exe of 2 December, three runs, 2.46 GB, 1,541 transcripts) against 1.4 s to read the bytes.

After, on the repaired build started beside the installed one (never replacing it; the swap is the top session's):
1. Idle CPU: process CPU time sampled twice 30 s apart, with transcript and hook-log sizes summed before and after to
   show 0 bytes appended; and the same while sessions write. Pass: idle under a few % of one core (DECISION.md's line
   for "something else is the cause").
2. Read time: the full first read (cold, then twice warm), and the steady-state read after one appended line, timed
   the same way. Pass: the first read toward the 1.4 s byte floor; a steady read the size of what was added.
3. C-041 still passes (a hook line to the event stream no slower than the baseline's slowest of five).
4. The whole suite on the joined head.
