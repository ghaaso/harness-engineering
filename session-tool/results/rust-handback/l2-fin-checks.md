# l2-fin-checks (commit c8973c85)

- C-048: held at level 2 (clean environment): installs by one command, window median 298 ms against 372, no node or python, no missing DLLs.
- C-049: held at level 2: two sessions, two hooks. The clean-environment route proves a fresh profile with only Windows folders on PATH and nothing to add; it does not prove another Windows, registry, network-off or WebView2 setup.
- FM-26.size: no longer writes budgets.json; sizes go to work/sizes.json.
- FM-14.load: now runs (it never loaded baseline.json). Level 1: "a line never reached the page during the read".
- C-041: not repaired. Cause (page.mjs, held by l2-fin-live-driver): feedDelays appends before the program finishes its first read, so it times the end of that read (3 to 5 s). Repair: wait for /live "tick" with reading false first. Baseline written with today's method; measure it again after that repair.
- No hook refused anything. About 75 calls.
