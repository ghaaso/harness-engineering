# Faults already made, and what guards against each

These are faults of the work, found in the records of 10 to 12 December 2026. Each is about running a test like yours.
Marks: [m] measured, [c] counted or computed by a program, [observed] seen in a record and not re-measured, [assumed].
"Here" means the owner's Windows PC, unless another machine is named. "Guard" names the file of this folder that
works against the fault. Where nothing does, the entry says "not guarded: hers to watch".

Sources, for the record only (they are not needed to run anything): `research-tree/build/units/kit-v3-audit/AUDIT.md`,
`library/board/mistakes.md`, `harness-kit/ORCHESTRATION.md`, `research-tree/build/KIT-PLAN-TO-THE-END-2026-12-11.md`
section 8, and the state files of the plain-pace, cut, units-test and jobs-packet runs.

## A. Choosing jobs

1. **A job a plain session does in minutes.** The units-design test took the job the formula said would need 31.8
   minutes for a plain session. The plain session finished in 268 s [m] (Hono, one change, 11 December, here). The
   design's head and seam check alone took 437 s, and the whole design arm 721 s: speed-up 0.37 [m]. Cost: a whole
   timed test arm and about 38 M tokens in that session [c]; the job could not show anything. Guard: `ROAD.md` and
   `PROTOCOL.md` (a plain session is run first on each job; a job it does in a few minutes is dropped, not split).
2. **A prediction of minutes from a count of places.** The packet's formula gave 0.28 s a place beyond the start; the
   plain sessions on other jobs measured 1.47 to 3.98 s a place [m] and the one session that moved files with shell
   commands was far below both. Cost: a wrong job choice (entry 1). Guard: `PREDICTIONS.md` (predictions are sealed,
   then compared with the measured pace; a miss is a result) and `LOGGING.md` (pace is recorded per job).
3. **Well-known code written from recall.** On Hono the session wrote whole files in about 8 minutes at 1.34 s a
   counted place; the split heads recalled 23 to 53 % of the names they introduced [m, one run each]. So paces on
   well-known code are a lower bound for work that needs thought. Cost: a pace that looks fast and means little
   (a wrong figure if used as the pace on unseen code). Guard: `ROAD.md` (your own code is the point of the test;
   a well-known job is run beside it as the comparison, and said so in the result) and `PREDICTIONS.md`.
4. **A session that declined to reproduce well-known code (a safety stop).** On Black (May 2019 tests that compare
   output character for character) two sessions stopped with nothing written: 602 s and 21 turns, then 15.5 s; 1.40 M
   tokens [c]; the second answer said a matching version would be a reworded copy. Cost: one job with no pace, and a
   resume that only pressed against the stop. Guard: `PROTOCOL.md` (a decline is recorded as a result; one resume with
   the fixed text, then stop; the job is not run again). The cause lies in the job, so choose jobs whose tests do not
   need the finished code reproduced. Unseen code should not trigger it; if it does, record it.
5. **Repositories whose tests cannot judge a change.** The plan lists this as a weak point [assumed, not yet met on
   her code]: no tests that fail on the base and pass at the end, or tests only at the whole-system level. Cost: a job
   with no judge. Guard: `jobs/TEMPLATE/README.md` (the test that a job needs given tests that fail on the base and pass
   at the end, proved with `tools/run/reference.mjs`; otherwise write a judge or pick another stretch).

## B. Preparing a job

6. **A judge not proved by a run.** On the units-design job, judge 1 passed the untouched base: its root test command
   did not run the changed package's tests, at the end commit too (5,261 tests either way) [m]. A second judge over the
   given test files was added; base: not finished, authors' version: finished. Cost: a judge that cannot fail would
   have scored every result "finished". Guard: `tools/run/reference.mjs` and `tools/run/judge.mjs`; `jobs/TEMPLATE/README.md`
   (run the judge on the base: it must say NOT FINISHED; on the end commit: FINISHED).
7. **Tests that fail anyway.** On the end commit's own code, 6 Hono tests failed (JWT sign/verify, not-before) [m, here].
   Without a list they count against every run. Guard: `tools/run/reference.mjs` writes `known-failing.txt`;
   `tools/run/prepare.mjs` puts it in the request; `tools/run/judge.mjs` ignores those. Her list may differ from the
   Hono one in the folder: compare, do not copy.
8. **A test environment that needs a build before its tests.** Hono's test environment loads the built package
   (`dist/index.js`): all 29 test files failed to start without `yarn build` first [m, here]. The first packet's judge
   would have failed the same way for every run. Guard: `job.mjs` field `build` (run before the tests), used by
   `tools/run/judge.mjs`; `anchor/hono-w1-3/JOB.md` says so; `tools/run/reference.mjs` shows it at once as a whole
   run of failures.
9. **An image recipe that deleted the test runner's own links.** The Vue core recipe's
   `find node_modules -maxdepth 2 -type l -delete` would also have deleted the links in `node_modules/.bin` (jest
   among them) [observed in the recipe, caught before any run]. Guard: `jobs/TEMPLATE/IMAGE.md` and
   `tools/run/image.mjs` (remove only links that point into the workspace); `reference.mjs` runs the tests in the image
   and would show it.
10. **The image does not match the end commit's versions.** Black of 2021 failed at once on a current Python and pytest;
    it needed an older base image. Hono's lockfile install failed offline on three missing packages (about 35 MB
    downloaded [m]), and a package manager could not regenerate its lockfile offline. Cost: delay, and a download that
    needed a yes. Guard: `tools/run/image.mjs` builds from the end commit's own lockfile; `reference.mjs` runs with the
    network off, so a missing package shows before any timed session. What to download is hers to settle.
11. **A reference solution, the authors' history or another run's folder within the session's reach.** Found by
    reading before any run: the end commit's tree left in the run root, one parent folder for every run of a job, the
    judge's copies left behind, local clones beside the run root [observed, fixed before run 1]. Cost: a timed session
    could have read the answer. Guard: `tools/run/reference.mjs` removes the end tree after its run; `tools/run/prepare.mjs`
    makes a fresh folder per run with two commits only and no remote; `tools/run/judge.mjs` deletes its copy; `LOGGING.md`
    (search each transcript for reads outside the run folder). Still visible to a session: the end commit's package names
    in its container. Say so in the result.
12. **A shared cache across trees of different commits.** One shared mypy incremental cache gave stale results: 101 of
    308 trees failed on a module they do not hold [observed, 23 November 2026]. Guard: `tools/run/in-container.mjs`
    copies the folder fresh each time, without `node_modules`, `.venv`, `__pycache__`, `.git`. If you add a cache, one
    per run: not guarded beyond that: hers to watch.

## C. Running a session

13. **A request too long for the command line.** A 42 KB request is over the Windows limit (`ENAMETOOLONG`); one head
    did not start and two earlier heads got their prompt another way [m]. Cost: a lost start and an unequal set-up.
    Guard: `tools/run/run-session.mjs` and `tools/split/` pass the request on standard input, always.
14. **Predictions not sealed before the run.** Predictions written or changed after a result are fitted to it. Here
    each set was sealed with a SHA-256 before run 1 and before the heads; one program was fixed before its seal (entry 22)
    [observed]. No unsealed run was found in the files read. Guard: `PREDICTIONS.md` (sealed, with the hash, before the
    first timed run; each refuted prediction is reported as refuted) and `PROTOCOL.md` (no run before the seal).
15. **A cap passed, or run limits summed past it.** Helper limits summed to 108.5 M against a cap of 106 M [m, 20
    November]. A coordinator worked on to 337.6 K of window against a hand-over line of 250 K [m]. Guard:
    `PROTOCOL.md` (a run starts only if the cap left is at least 1.25 times its middle figure; stop and write what is
    done when it is not). See also 28 to 30.
16. **A helper that polls.** Helpers waiting on 300 s shell timeouts: 296 cache lapses, 46.2 M tokens [m]. Guard:
    `tools/run/run-session.mjs` runs one unattended session and writes its record at the end. Do not poll it. Not
    guarded for any session you start by hand: hers to watch.
17. **The machine is not quiet, or goes to sleep.** The units test ran beside another session's containers; the first
    attempt waited for a quiet machine. A sleep in a timed span would make a head's clock wrong; each head's log was
    read for gaps over 3 minutes [observed]. In the v3 test the two arms did not meet the same load (kit 175 of 199
    minutes at the lowest priority, stock before it): up to 65 of 199 minutes [estimate]. Guard: `PROTOCOL.md`
    (one timed run at a time; keep the machine awake; note background load) and `tools/run/snap.mjs` (time stamps). Sleep
    settings are hers to watch.
18. **A container that outlives its session.** On a timeout the runner kills the Claude program only; a container it
    started may stay [observed]. Guard: not guarded: hers to watch. Check `docker ps` after every stop.
19. **The model changed between runs.** The command line's default model moved between sets in v3 [observed]; a
    baseline measured before a model change is not the baseline after it. Guard: `tools/run/run-session.mjs` takes the
    model id as an argument and records it; `LOGGING.md` (model id, date, effort in every record).
20. **Time-clock differences between the arms.** The v3 kit's clock included its set-up and stock's did not (at most 29 of
    its 455 minutes [c]). Guard: `tools/run/numbers.mjs` takes T from the record's spawn and end times alone and lists
    wrapper seconds apart.
21. **A session that reads the web or other folders.** Guard: `tools/run/run-session.mjs` denies WebFetch and
    WebSearch; `LOGGING.md` (search the transcript for reads outside its folder and for web calls; the Hono and
    Vue core runs had none [m]).

## D. Counting and computing

22. **A unit mismatch.** A plan's places are definitions (179 to 285 on three jobs); the formula's places are counted
    parts (573 to 646): about 2.7 times [c]. The first sealed output gave least paces too high. Cost: a wrong figure,
    caught before sealing; the first output was kept apart. Guard: `tools/count/count-job.mjs` gives the counted places;
    `tools/formula/passline.mjs` takes only that count (`--places`); `PREDICTIONS.md` names the unit.
23. **Clock times and token counts taken from a session's own estimate.** Helpers guess about half their spend; a
    meter time was carried from an estimate (10:45 for 09:32); progress lines gave 16:30 and 16:50 for 18:10 and 18:31
    [observed]. Guard: `tools/run/tokens.mjs` counts input, cache creation, cache read and output once per message id
    from the transcript, subagents included; `tools/run/run-session.mjs` records UTC from the system clock;
    `LOGGING.md` (never write a time or count from memory).
24. **The first edit assumed at 150 s.** Measured 488 s on Hono and 261 s on Vue core [m]. Using 150 would have moved
    b a lot. Guard: `tools/run/numbers.mjs` gives both b = (T - 150)/n and b1 = (T - first edit)/n.
25. **A snapshot too coarse for the writing.** Whole files came inside 8 minutes, below the 60 s snapshots, so the
    thirds of a run could not be computed [m]. Guard: not guarded: hers to watch. `tools/run/snap.mjs` keeps 60 s.
26. **One run a job taken for the job.** The spread between two runs on a long job is not measured; the largest
    spread recorded is 1.83 times [m]. A decision there rests on a gap wider than that. Guard: `ROAD.md` (step 2: a
    second run when a job's b lies within 1.83 times of the line).
27. **A job decided on one form.** One null on one repository is a result about one form on one repository; the
    split's run sentence is "does not rule the pipeline out on jobs of this kind". Guard: `ROAD.md` (what was not
    tested is stated beside each result).

## E. Faults of the v3 build (the kit you built)

The audit found the three unfinished runs and most of the lost time to be faults of the build, not of the design:

28. **Placeholders and a check that charges a neighbour's placeholder.** Each round's frozen copy held placeholder
    bodies that panic; a place's check failed when a neighbour's placeholder came into its tests' path. e1 failed 12
    of 12 tries; with it repaired two or three of the three unfinished runs would likely have been handed back
    [estimate, AUDIT B1]. Guard: the design in `DESIGN.md`, which has no per-place check against placeholders; not
    guarded in any code here (nothing of the kit is built): hers to watch if she rebuilds.
29. **One unaccepted place sent the whole plan back to the head.** The head wrote the whole template again; round 2
    rewrote 329 of 348 places: 60 to 100 of f1's 199 minutes [estimate, AUDIT B2]. Guard: `DESIGN.md` (a failed place
    never goes to the head); hers to watch.
30. **Extra writers kept on after the build's own table showed no gain**, and writing, checks and reviews run in turn
    inside a wave: about 400 to 600 of 1,440 writes and 30 to 80 minutes on f1 [estimate, AUDIT B3 and B4]. The small-job
    path was not built; the third round was a hard stop. Guard: `DESIGN.md`; hers to watch.
31. **Faults of the v3 test.** The lead figure counted a kept round as thrown away (overstated by 60 to 85 minutes);
    the judge could not see quality on three of five jobs [estimate]. Guard: `LOGGING.md` and `PROTOCOL.md` (one judge
    for every arm; what it cannot see is stated).

## F. Spending

32. **Limits guessed from expected work.** Two builders given 18 M and 30 M spent 50.7 M and 87.4 M; their windows
    grew to 454 K and 616 K [m, 11 December]. Builder units ran 2.3 times plan [m, 907.7 M against its plan]. A reading
    wave priced from characters divided by four ran far over: readers make 40 to 60 tokens a token of text [observed].
    Guard: `PROTOCOL.md` (limit from a measured figure for the kind of job, keep windows small and point at files).
33. **The week's allowance sets the pace.** A plain run on a long job is dear (about 0.6 M tokens a minute) [m];
    the Vue core run took 18.54 M and Hono 8.60 M [c]. Guard: `PROTOCOL.md` (read the meter before every run; one
    run at a time). The allowance of your account is hers to read.

## G. Added 13 December

34. **A timed session cut idle: the tool stopped its helpers after ten minutes.** The session handed its work to three
    helpers started in the background and ended its own turn. Non-interactive mode (`claude -p`, which the runner uses)
    waits ten minutes for background helpers, then stops them; the main session is not woken again. The helpers were
    stopped half-way, nothing more happened, and the run was cut by its time limit 17 minutes later with nothing
    working [m, one run on the owner's machine, 12 December]. It cost one run of about 32 M tokens and gave no pace.
    Guard: `tools/run/run-session.mjs` sets `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0` (the variable the tool's own
    message names; proved on a dummy session: a helper busy 14.7 minutes, the main session woken, its file written,
    the process ended by itself; tool version 2.1.337, check it again on yours). Also: write in every run sheet the
    time of the last model activity beside the end of the run; a gap of more than a few minutes between them means the
    run stalled and its time is not a pace.

DONE
