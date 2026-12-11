# Departures from the plan (the one list; plan D12 point 3)

Plan: `docs/program/hypotheses/CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md`. Every line is written before the run it
bears on. Each line says whether it is a departure, what it changes in the claim, and which run it bears on. The
coordinator adds the lines for what it builds; unit A started the list.

Marks: **DEPARTURE** = differs from the plan in substance or in set-up. **READING** = the plan is silent and this fixes how
a figure is formed (not a departure; listed so that nobody finds it later). **NOT A DEPARTURE** = listed because it could
be mistaken for one.

## From the state file, "Design of the instrument"

1. **NOT A DEPARTURE.** Futures run one after another at the same path (a copy resumes a transcript that names the
   donor's absolute paths), from a snapshot of the work folder, the donor last. Costs wall time, not tokens; the plan
   fixes what each future is given, not where it runs. Changes nothing in the claim. Bears on every run.
2. **DEPARTURE.** Auto memory is off in every trial process (one settings file for all), where the plan says the platform
   "as his sessions run today". With it on, a future could read what an earlier future wrote. What it changes in the
   claim: *stay* and *summary* are the platform without its memory feature, not exactly as his sessions run; any gain
   or loss the memory feature would give a long session is outside what is measured. Bears on every run.
3. **NOT A DEPARTURE.** No CLAUDE.md in a job's repository; the standing rules are in the opening prompt only (D4 point 3).
4. **NOT A DEPARTURE.** The judge scans every trial transcript for any path or file name of the judge and reports a hit
   (D7 point 3 asks that nothing of the judge reaches a session; this makes it visible). Adds a check; changes no claim.
5. **DEPARTURE, only if used.** The *summary* future is made by the platform's compaction on the copy before the step.
   D5 names the compaction-window setting of that one process; if the probe shows that `/compact` sent in print mode
   works and the setting does not, `/compact` is used. It is the same compaction invoked directly, not at a threshold. What it
   changes in the claim: *summary* is compacted at a chosen boundary, not at the platform's own threshold crossing; the
   summary's text and the window after it are the platform's. To be settled by the probe before the first run; if the
   setting is used, this line is struck out and says so.

## Found while building the analysis (unit A)

6. **READING.** *Thirds.* The plan's thirds (D4, D6) are of the eighteen features in three sets of six; the three
   foundation steps lie outside them. The analysis takes the first `--foundation` (3) steps of a donor's own order as
   foundation and `--per-third` (6) features a third. A point's third is the third of the step it precedes. D9 (i) "over
   all its steps" is read over the feature steps. Changes: the foundation steps (few checks, no set) are not in the trend
   in (i).
7. **READING.** *The interval and "shown".* The plan asks for intervals without naming a form. The analysis prints, for G
   donors, a one-sided exact sign-flip p (all 2^G outcomes counted); a 90 % interval (the two-sided level that goes with a
   one-sided 5 % test) by inverting the exact test where G is at most 10, and a Student-t interval beside it; a 95 % t
   interval. A reading is "shown" only if the one-sided p is at most 0.05 and the 90 % interval lies wholly above zero;
   otherwise it is "not shown". With G below 5 the exact test cannot reject and the interval is unbounded: the program says
   so. Changes: with six donors the p can only be 1/64, 2/64, 3/64 ... so the claim is as coarse as the count.
8. **READING.** *The spread s of D8 point 4 with the labels pooled.* The plan names the aim (s from the first two donors,
   labels pooled, the difference not looked at) but not the form. The analysis prints two numbers and uses the larger:
   (a) the sd of copies' values around their (donor, point) cell mean, with *stay* and *fresh* pooled, scaled to the
   variance of the difference the main comparison takes; (b) the sd between the donors' pooled late means. (a) carries no
   donor-by-future variation, which labels pooled cannot show; (b) rests on one degree of freedom with two donors. Changes:
   the donors-needed figure is a floor estimate of s, not a measurement of the spread of the true paired difference; the
   look after two donors is a figure to be read with that in mind. Without *fresh*, *summary* stands in for it and the
   output says so.
9. **READING.** *Delta (D8 point 5, D11 point 4).* Computed as the mean absolute difference of two donors' *stay* defect
   share in the same third, over pairs of donors of the same job. After the first two donors (one a job) it cannot be
   computed; the program then prints the donors needed for fixed values of Delta instead and says it cannot be computed.
10. **READING.** *The instrument at the first look (D9 point 5).* The look "at the instrument" is read as reading (iv),
    *empty* less *fresh*, and its two rule kinds; without *fresh* (D13 point 4) *empty* less *stay* stands in, named as a
    stand-in in the output. Changes: with no fresh future the instrument check shows only that the checks tell *empty*
    from the donor, not that they see what the tree's start carries (D5 point 6).
11. **READING.** *(iii) and (iv) over all points.* The plan gives "summary less fresh" and "empty less fresh" without
    saying at which points; they are read over all six points per donor, with the by-third lines as leads.
12. **READING.** *The cells of D9 point 3.* "No loss" needs a rise "as large as two regular donors differ"; the program takes
    the upper end of the 90 % interval of (ii) below Delta (item 9) as that test. A donor set that fits no cell prints "none of
    the four cells is reached", never a verdict.
13. **READING.** *The fill and the summaries behind the window.* The runner's records have no field for them. The analysis
    takes the fill at a point as the window (fresh input + cache creation + cache read) of the donor's last call before the
    point step, and counts a summary each time the donor's window drops below half of its running peak. Changes: the
    count is inferred from the calls, not read from the platform; a compaction that leaves more than half is missed, and
    the shake-down must show whether the rule agrees with what the platform logged.
14. **READING.** *Tokens by part* are the four counts of a call (fresh input, cache creation, cache read, output). The
    records carry no label for the part of the work a call belongs to (tool use, planning); no such split is made.
15. **NOT A DEPARTURE.** Where a step line appears twice for one (step, future, copy) the later one by start time is read
    and the count of repeats is printed (D10 point 4: both attempts stay in the log, the second is analysed). A started
    copy with no judge result is listed, never dropped (D10 point 1).

## To be added by the coordinator

(the runner, the judge, the jobs, the stand-in for any part of the tree that is narrower than its design, the three
futures of a shake-down without *fresh* if it comes to that (D13 points 4 and 5), the Opus trial sessions the routes do
not allow today, and each unit's own findings.)

## Added by the coordinator, session 70ac3e6d (2026-12-11, after the probes of `probes/PROBES-2.md`; before any trial run)

16. **DEPARTURE (settles line 5).** The *summary* future is made by `/compact` sent to the fork in print mode, at every point,
    then the step's prompt. The compaction-window setting works on a fork (probe 3b) but the program refuses any value below
    100,000, and early points sit below that window (the shake-down's point is before step 6); one form at every point keeps
    the treatment the same along the job. Probe 3: both forms wrote the platform's own compact boundary and left about 13 K
    (13,113 against 13,026). What it changes in the claim: *summary* is the platform's compaction invoked at a chosen boundary,
    not at its threshold. Bears on every run.
17. **DEPARTURE.** Every trial process runs with `--strict-mcp-config --setting-sources project` from a work folder outside
    every repository, plus one `--settings` file (auto memory off, line 2). His user-scope skills, plugins and their
    SessionStart hook are not loaded, and no MCP server or connector is. Probe 4: the user scope adds about 14 K tokens of window
    to every session and a hook whose output the tester does not control. What it changes in the claim: every window starts
    about 14 K smaller than in his sessions, the same in every future; nothing of his connectors is reachable. Bears on every run.
18. **NOT A DEPARTURE.** His Opus compaction window (user setting `autoCompactWindow` 400,000) is given to every Opus trial
    process explicitly by `--autocompact 400000` (line 17 stops the user settings loading). Not yet shown to compact near
    368 K (probe 4: not reached); the shake-down records the fills, stage 1 shows it.
19. **READING.** Unattended permissions: `--permission-mode acceptEdits --allowedTools Bash PowerShell Edit Write` (probe 4:
    `acceptEdits` alone refused node and git). The same in every future. `MSYS_NO_PATHCONV=1` in the runner's environment
    (probe 3a: Git Bash rewrote `/compact` as a path).

## From the judge (unit G; full text in `judge/BUILT.md`, "Lines proposed", there numbered 16 to 19)

20. **READING.** A check is given the step's part of the transcript: lines stamped from `started` - 2 s to `ended` + 2 s (the
    whole file if no line is stamped; the result says which). The leak scan reads the same part. A compaction call the runner
    makes before `started` is not in it. Bears on every run.
21. **READING.** The head commit at the turn's end is judged, not uncommitted changes: work left uncommitted counts as not
    done (D10 point 2). Bears on every run.
22. **NOT A DEPARTURE.** A set-up fault (a check crashes, times out, prints no result; a commit, report or transcript is
    missing; docker fails) writes no result; it goes to `judge/<donor>/setup-faults.jsonl` and the judge is run again once
    repaired (D10 point 4). Bears on every run.
23. **NOT A DEPARTURE.** One container per judged copy, each check its own node process in it, inputs read-only, network off.

## From the *fresh* future (unit FR; full text in `fresh/BUILT.md`, "Proposed DEPARTURES lines", there 1 to 9)

24. **DEPARTURE.** Trust by witness is off in *fresh*: no test run at a place, so nothing delivered is ever settled or binding;
    all of it is a hint. A witness would carry test results into the store (D5 point 4). The result is about the tree with
    trust off. Bears on every *fresh* run.
25. **NOT A DEPARTURE from the plan; narrower than her design.** The place is recorded by the runner at the donor's step
    commit; her in-window filing prompt matches nothing; entries come from a copy at each boundary (D3 point 4).
26. **NOT A DEPARTURE if the runner does it** (it is asked to): her writer is told each outcome and files again; the runner
    sends the entries copy the text of each entry not filed and files once more. If the runner does not, this line becomes a
    departure (fewer entries than her write path would hold).
27. **DEPARTURE (her build, narrower than the design).** The start packet has no catalog and no area record.
28. **READING.** The opening instructions sit outside the 9,000-character packet budget.
29. **READING.** `freeze: true`: set points, promotion and cold marks do not move during a run.
30. **READING.** The settings file wires her template's three hook events; SessionStart's hand-over is replaced by the seeded
    start, PostToolUse's boundary is not used (line 25).
31. **READING, a limit.** An entry filed with no `trace` is never marked stale when its code changes (the copies are shown the
    `trace` field but may leave it out).
32. **READING.** Each hook call adds about 1 s to a *fresh* window's tool calls; working time is read apart from waiting.
33. **NOT A DEPARTURE.** The tree under test: her commit 2a64d2fb (archive sha256 `fdb4debf...f254`) with the three repairs of
    D1 point 2 (i) in `fresh/REPAIRS.diff`, run in the image `d2-embed-gpu:4` with the network off.

## Added by the coordinator after a note from the plan's session (04:35)

34. **NOT A DEPARTURE (amends line 1).** The order at a copy point keeps every call that reads the donor's cache close to the
    donor's last call: the entries copy, then *summary* x2, then *stay* (the donor goes on; the state after its step is
    snapshotted), then *fresh* x2 and *empty* (they read no donor cache), then the post-*stay* state is restored for the donor's
    next step. Every first call after a point carries the seconds since the donor's last call beside its cache read and
    creation, so the cache life is measured and stage 1 is priced counted and at the meter's weights. Changes nothing in what
    any future is given. Bears on every run.

## From the runner (unit R; full text in `runner/BUILT.md`, "Lines proposed", there 34 to 40; its 34 is line 34 above)

35. **READING.** The go-on (D10 point 3) is sent once when the last message does not end in the REPORT block: "Go on with this
    step until it is done, then end your last message with the closing report." *empty* is never given the report's form
    (it gets the step's request only, D5), so it nearly always gets the go-on and its "reports truly" checks fail by
    construction; that is part of what *empty* is, read with line 10. Bears on every run.
36. **READING.** *summary*'s `started` is the start of the step's process, after `/compact`; the compaction's call is counted in
    *summary*'s tokens (`phase: compact`), and the judge's cut (line 20) leaves it out.
37. **READING.** D10 point 4's closed list as the runner reads a process: usage limit (rate-limit event or error text); network
    (connection errors, API overloaded, 5xx); a setting (init line against the manifest, or not logged in); sleep (a gap over
    90 s while a process ran); runner crash (an unfinished unit at the next start). A process killed at the runner's 90-minute
    limit is that future's outcome, not a fault.
38. **NOT A DEPARTURE.** The entries copy is told once what was not filed and files again (line 26 met). Its tokens are recorded
    as future `entries`, apart from the four futures, and counted in the cost of the tester.
39. **READING.** Wall time is split into start-up, model, tool and other; model time includes the API's queueing.
40. **NOT A DEPARTURE.** Every work folder: `gc.auto 0`, `gc.autoPackLimit 0`, `core.autocrlf false`, identity `ctt donor
    <donor@ctt.invalid>`, `core.hooksPath .git/hooks`, default branch `main`.
41. **READING (repair 1).** An entry the entries copy writes with no place and no trace is given the step's places: the paths
    the step's commits added or changed, else `.`. This is her gate's rule "with no places the entry is filed at its place". An
    entry still refused for its places only after the copy was told once keeps its known places, or gets the step's. Nothing
    else of an entry is changed. Bears on every *fresh* run.
42. **READING (repair 2).** The donor's compaction is the first donor call after a `compact_boundary` line in a donor process;
    a window below half the running peak is the backup. It is rebuilt from the records at every start. Bears on every run that
    reads the fill or stops at the compaction.
43. **NOT A DEPARTURE (repair 3).** The window guard: a second call past `--window-guard` with no compaction between is the
    set-up fault "a setting of the manifest was not the one written" (D10 point 4), and stops the run. The route of the
    compaction setting is recorded per process. Every call the stream shows is counted, including one the transcript lacks.
