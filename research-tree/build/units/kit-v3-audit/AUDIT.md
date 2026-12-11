# Kit v3 and its test against stock Claude Code: what is the design's, what is a fault

Session d7c53955 (kind refute; started on Opus, moved to Fable by the owner when its window reached the repository's
ceiling), 10 to 11 December 2026, read only. Her branch `origin/work/kit-v3-build`, commit aba7737c (66 files,
32,357 lines, all under `harness-kit-v3/build/` and `harness-kit-v3/rust/`), read with `git archive` into a scratch
folder; line numbers below are the branch's. Measured against the design, `harness-kit-v3/ARCHITECTURE.md`
(unchanged on her branch from d4da5c21). The hand-over `handover/kit-v3-build-2026-12-10/00-README.md` is on
`bilal/build` only, committed after her branch point and headed "Not yet ... Do not start from this page" since
03:23 on 10 December; her notes and commit cite the design's section 11, not the hand-over. It is cited below only
where it adds. Nothing was built or run.

The owner's words, which set the task: "go through eashahs branfches too thers a chance she fucked up somewhere maybe".

## The answer

1. **The three runs the kit never handed back are a fault of the build, not of the design.** All three (e1 twice,
   f2) come from the placeholder bodies the build puts into each round's frozen copy of the code (a reading of her
   own, not in the design), and from a per-place check that charges a neighbour's placeholder to the place under
   check. Repaired, two or three of the three would likely have been handed back [estimate].
2. **The loss on time and charge is mostly the design's own cost as built.** On f1 (the longest job), faults of the
   build and the test may account for about 100 to 140 of the kit's 199 minutes [estimate; mainly a whole-plan
   rewrite after one place failed, extra writers that her own table showed to buy nothing, and checks that sat idle
   while each wave was written]. What is left, about 60 to 100 minutes, is still 5 to 9 times stock's 11.4. On f2
   the kit's front alone (26 min before the first place was written) took longer than stock's whole run (21.8); on
   f3 the kit's scan alone (3.6 and 2.3 min) took about as long as stock's whole runs (3.5 and 2.6). With every
   fault granted, the kit's charge would be about 3 to 4 points against stock's 0.49 [estimate], 6 to 8 times.
3. **The test is sound in its main lines.** Both sides of a pair were started at the same moment, from the same
   request file, and judged by one function; every total, median and ratio in `REPORT.md` recomputes. Three faults
   lean against the kit and cannot carry the gap: on f1 the stock side ran at normal priority before the whole tree
   was moved to the lowest priority, while the kit ran 175 of its 199 minutes there beside two more lanes; the kit's
   clock includes its set-up and stock's does not (at most 29 of the kit's 455 minutes); and the report's lead
   figure, "149 of 199 minutes went into two rounds that were thrown away", counts a round whose work was kept and
   handed back (about 63 to 90 minutes were lost).
4. This is one build of one design, on five Go jobs, on one busy machine. It does not rule out the family of methods.

## Kind 1: faults of the build (strongest first)

### B1. Placeholders in each round's frozen copy, and a per-place check that charges a neighbour's placeholder to the place

- **Where.** Each round's frozen copy (`pipe3.rs:1572-1587`) gets, for every place of the round whose old text no
  longer builds against the template, a placeholder: its header over a body that panics (`pipe3.rs:1594-1644`,
  the body from `pipe3.rs:384-388`). New places and changed signatures are placeholders from the template's entries
  (`NOTES.md:330-332`). Decision `3-snap-stubs` in `config.json`, called by her "a design reading for Bilal to check"
  (`NOTES.md:236-250`, item 36).
- **The check.** A place's tests run on the frozen copy with its change (`bench3.rs:350-367`; plain `go test`
  output, `job4.rs:148-154`); a failure is set aside only when every failure it names is also failed by the frozen
  copy without the change (`bench3.rs:357-359`; names from `step3.rs:205-216`). There is no rule for a
  placeholder's own panic, though the whole check has one (`pipe3.rs:1501`, `hit_stub`, item 42). A change that
  brings a placeholder into its tests' path (a package whose start-up calls a neighbour still held as a
  placeholder) fails for the neighbour.
- **What followed** (her PDF, "Why the kit handed nothing back on e1 and f2"). e1 run 1: `vm/runtime/runtime.go#func
  Fetch` failed 12 of 12 tries over three rounds, every check crashing in `builtin.registerConcat`, a placeholder
  that panics at package start; run 2 the same with other places. f2: a place in `runs/submit.go` was never
  accepted, so its placeholder stayed, in code no test reaches; the kit refuses a result holding a placeholder
  (`pipe3.rs:1493-1505`, right in itself) and stopped at its third round (B6).
- **Measured against.** The design checks no place against placeholders: "All places of a generation are written at
  once against one fixed snapshot. Nobody reads anybody's change" (`ARCHITECTURE.md:152-153`); its stub build
  checks the template only (`ARCHITECTURE.md:353-354`); a failed change is made again, then goes to a stronger
  model or to variants (`ARCHITECTURE.md:154-156, 480-482`), and the loop, not the worker, finishes a place
  (`ARCHITECTURE.md:603-604`). The design is silent on how to check a place while its neighbours' old text does not
  build (the gap item 36 met on t1), so some answer had to be built. It did not ask for panicking placeholders, and
  they break its premise that places are checked apart. **Not asked for; not forbidden in words.**
- **Accounts for** [estimate]. All three unfinished runs; with placeholder panics set aside at the place as they are
  at the whole check, 2 or 3 of them handed back (e1 more surely than f2, whose last place's own fault is not
  known). In time it carries little of the loss: one round of e1 would take about 10 minutes (scan 2, head 2.5,
  writing 4.5, whole check 0.5, from `REPORT.md:43-44`), against stock's 3.6 and 4.4.

### B2. One unaccepted place sends the whole plan back to the head, which is asked for the whole template again

- **Where.** Every place left after its tries, and every place the whole check names, becomes a need for the head
  (`pipe3.rs:1009-1014`); a failure that names nothing goes to the head as "the whole result" (`pipe3.rs:1531-1533`);
  the head is told "Write the whole template again, amended" (`pipe3.rs:681`); every place the new template touches
  runs again and loses its accepted change (`pipe3.rs:1029-1059`). The fix that would name the failing test place
  (item 52) is in the branch's source but was not in the binary that ran (`NOTES.md:424-437`; commit message).
- **What followed on f1** (`NOTES.md:438-442`; PDF "Step by step"). Round 1's whole check failed on one test place,
  `TestCreditsAtDefaults`, never accepted; the split named nothing; the head got "the whole result" with the build
  message and answered with a new design (a new package, an old one deleted). Round 2 wrote 329 of 348 places again
  (86 min); round 3, 17 places, 17 min.
- **Measured against.** Only a need for the template goes to the head, at the round's end, and "the next
  generation, in which only the places it touches run again" (`ARCHITECTURE.md:163-165, 348-350`); "A place that a
  need names and that asks for no new shared decision is served by the program at once" (`ARCHITECTURE.md:350-351`);
  a fault at the whole check is traced, a spare swapped in, "and only then is anything written again"
  (`ARCHITECTURE.md:161-162, 567-568`). The design sends no failed place to the head and is silent on a place that
  fails on the strongest model too. **Allowed in part (the head amends); not asked for in the form built** (a
  failure rather than a template need sent to the head, the whole template written again, no bound on how much an
  amendment may touch). Her reading differs: the redesign "is read as the head's choice" (`NOTES.md:440-442`). A
  model may redesign under any prompt; what the head would have done if asked about one place is not known.
- **Accounts for** [estimate]. 60 to 100 of f1's 199 minutes (round 2 and its head call, less the small round one
  place would have needed), and about 0.7 to 1.1 of f1's 2.64 points (round 2 held 329 of about 694 place-runs).
  Zero if the head would have redesigned anyway.

### B3. Extra writers on other models were kept on after the build's own table showed they buy nothing

- **Where.** The number of writers a place gets at its first try is M = ceil(ln 0.1 / ln(1 - q)), up to 3, from the
  unit test's pass share q (`pipe3.rs:318-328`, decision `3-variants`): a law for attempts that fail independently.
  The second writer is Opus and the third Haiku (`pipe3.rs:1244-1254`, order at `pipe3.rs:1246`).
- **Her own table**, made in the unit stage before any pair (`LOOKS.md:33-45`): of 92 places tried by all three
  models, all three failed 33 (6.5 expected if independent). Read row by row: Sonnet passed 58; Opus passed no
  place that Sonnet failed (0 of 92); all three together passed 59. So the second writer added nothing and the
  third added one place in 92.
- **Measured against.** D117 is "Refuted if. The joint table of several attempts per place shows them failing on the
  same faults" (`ARCHITECTURE.md:550-551`); variants are optional spending, given up first
  (`ARCHITECTURE.md:231-232, 526`); no stronger model's token goes to a place a weaker one passes
  (`ARCHITECTURE.md:706`). The hand-over keeps variants off until the pipeline holds and "the measured shares show
  a gain" (`00-README.md:318-320`). **Allowed by the design while the meter is slack; its own line, met by her
  table, says the part falls.**
- **Accounts for** [estimate]. f2's first tries were 612 requests for 306 places (`NOTES.md:268-270`): the extra
  writers about doubled first-try writes, each with its own check and, when it passed, its own review. On f1
  perhaps 400 to 600 of the 1,440 writes and 25 to 35 minutes of check-slot time; in charge, most of "Opus writing
  places, 1.46 points" and perhaps a quarter of the reviews' 1.65 (PDF, "Why the kit cost 12.5 times as much").

### B4. Inside a wave, writing, program checks and model reviews run one after another

- **Where.** A wave's requests all answer first (`pipe3.rs:1270`; `req3.rs:452-455` returns when every ask is done);
  then every change's program check, each holding one of 4 slots (`pipe3.rs:1271-1318`, `bench3.rs:290`); then every
  model review (`pipe3.rs:1321`, `pipe3.rs:1410-1478`); a failed place's next try waits for the next wave
  (`pipe3.rs:1373-1384`); up to 4 waves a level (`pipe3.rs:1210`), levels in turn.
- **Measured against.** "Where work waits, by design. Changes in front of the look and check slots ... Nothing
  waits in front of a writer while the meter is slack" (`ARCHITECTURE.md:803-804`). The design's time law counts
  waves of "one request + its looks" (`ARCHITECTURE.md:845-846`) and does not ask for a barrier inside a wave; here
  the check slots idle while a wave writes and the writers idle while it is checked. **Allowed by the wave law; the
  idle slots are the build's.**
- **Accounts for** [estimate]. f1's writing phase was 162 minutes (`REPORT.md:45`), of which the slots' own work was
  about 82 (1,377 checks x 14.3 s / 4, PDF); with the stages overlapped, perhaps 30 to 80 minutes less on f1, a
  minute or two on the small jobs. Overlaps B2, B3 and T1. Not checkable without the per-stage times.

### B5. The design's small-job path is not built

- **Where.** `pipe3.rs:936-939` records `small_job`; nothing in `pipeline` (`pipe3.rs:929-1086`) branches on it.
  Decision `3-small`: a small job "runs through the same parts". f3's scan found 3 and 2 places (`REPORT.md:47-48`).
- **Measured against.** D124: "A small job: one request, or one short session" (`ARCHITECTURE.md:758`); D119, the
  whole job in one request when its reach fits one (`ARCHITECTURE.md:606-607`). **Asked for; left out.**
- **Accounts for** [estimate]. One to two minutes of each f3 run (the head's 36 to 42 s and a round of 90 to 118 s,
  `REPORT.md:47-48`, against one request). f3 would still be lost: its scan alone took about stock's whole run.

### B6. The third round is a hard stop

- **Where.** `config.json` `generations: 3`; `pipe3.rs:951`, `pipe3.rs:1005-1007`.
- **Measured against.** "Generations do not settle within three" is a line the design is judged by over most jobs
  (`ARCHITECTURE.md:386-387, 877-878`), not a stop for one run. **A reading; allowed.**
- **Accounts for** [estimate]. f2's miss, with B1: its third round's whole check passed with one placeholder left;
  a fourth round for that place might have handed back. 0 to 1 of the unfinished runs.

### B7. Widths below what the design asks

Writers and reviews run at most 16 at once (`config.json` `width`, which has no decision record among the 51;
`pipe3.rs:1168, 1413`); the scan 32 at once, in up to three passes, each waiting first for one request's answer to
begin (`pipe3.rs:599, 604, 633-635`); 4 check slots (decision `3-check-slots`, from a measurement on another
machine). The design scans and writes "all at once" (`ARCHITECTURE.md:144-145, 152`); the platform started 32 at
once with no refusal, the widest tried (`MORNING_SUMMARY.md:40`). **Not estimable from the report's figures**; small
where the 4 slots bind (the Fomi jobs).

### Not a fault: accepted places are kept between rounds

Her report's change no. 3, "keep accepted places between rounds", is what the code does: only a place that runs
again loses its accepted change (`pipe3.rs:1056-1059`; decision `3-touched`, "Places accepted before keep their
change"). f1's 329 re-runs came from the new design of B2.

## Kind 2: faults of the test

### T1. The two arms did not meet the same machine load

- `REPORT.md:52` and the PDF ("Limits of this test") say both arms of a pair met the same load. The whole j13 tree
  was moved to the lowest CPU priority at 17:52, with the load average up to 242 (`NOTES.md:415-423`, item 51).
  f1's pair started at 17:28 (PDF, "Step by step"); stock took 11.4 minutes (`REPORT.md:13`) and so ended about
  17:40, before the change. The kit's f1 ran to 20:47: about 175 of its 199 minutes at the lowest priority, and from
  19:22 beside two more lanes, each with up to 16 model processes and 4 Go checks (`NOTES.md:444`).
- In the other pairs both arms started together at the lowest priority, but each kit arm ran on for 2 to 140
  minutes after its stock partner had finished, under the other lanes' load (`REPORT.md:9-24`). The kit's time is
  mostly CPU-bound Go builds; stock's is mostly waiting on the model.
- **Accounts for** [estimate]. 0 to 65 of f1's 199 minutes (up to about 40 % of its check-bound time), less on the
  others. It leans against the kit and cannot carry the gap.

### T2. The report's lead figure counts a round whose work was kept

- The PDF (first page; "Four reasons") and `KIT-RESULTS-2026-12-10.md:57-59`: "On f1, 149 of the kit's 199 minutes
  went into two rounds that were thrown away." Round 2's accepted places were kept: round 3 ran 17 places (PDF,
  "Step by step", no. 6), the result held 339 accepted places (`REPORT.md:45`), and the code drops an accepted
  change only for a place that runs again (`pipe3.rs:1056-1059`). What was thrown away is round 1 (63 min; 329 of
  its 348 places re-ran); counted as the redo it caused, about 70 to 90 minutes.
- **Accounts for** no time. It overstates the loss by about 60 to 85 minutes and points the repair at keeping
  accepted places, which the build already does, rather than at B2.

### T3. The kit's clock includes its set-up; stock's does not

- The kit's time starts before its map and every licence are built and its Go cache is copied (`run3.rs:153-156`;
  `pipe3.rs:476, 499-503`). Stock's starts after its copy of the code and its Go cache are made
  (`run3.rs:191-194`, clock at `run3.rs:212-214`). The design holds the map and the licences before a job
  (`ARCHITECTURE.md:142-143`).
- **Accounts for** at most the kit's time that is in none of its phases (run time less the phases of
  `REPORT.md:43-50`): 9.2 min on f1, 11.5 on f2, 2.7 and 2.3 on e1, 1.2 and 0.4 on t1, 0.7 and 0.7 on f3; 28.7 of
  454.8 minutes in all. That time also holds the building of each round's frozen copy, which is the kit's own work,
  so the true share is smaller; the split is in the run records.

### T4. The figures cannot be traced from the branch; none was found wrong

- `REPORT.md:3` was made from `pair/final/rows.jsonl`, merged from four lanes (j13, jf2, jsm, jsm2) by
  `merge_final.py` in her scratchpad, run numbers relabelled (`NOTES.md:444`); rows, facts and streams stay on her
  Mac (`build/.gitignore`; commit message). The code that ran is not exactly the branch's: `pipe3-j13-as-run.rs`
  and `bench3-j13-as-run.rs` are in her scratchpad (`NOTES.md:436-437`); the commit message names only pipe3.rs.
- Recomputed from the per-run rows of `REPORT.md:9-24` and found to agree: minutes 454.8 and 102.3; medians 21.5
  and 7.5; minimum and maximum; tokens 98.5 M and 29.9 M with medians 3,274.1 K and 1,415.9 K; charge 6.196 and
  0.494; held-out 1,514 and 1,542 of 1,550; 12.5 times the charge; the per-job medians of
  `MORNING_SUMMARY.md:13-18`; the 810 places and 14 template needs of `NEEDS.md`; the s of f1 and f3.

### T5. The judge cannot see quality on three of the five jobs, which flatters the kit

On f1, f2 and f3 most held-out tests do not build on either result and are counted apart (`run3.rs:272-274`,
decision `3-verdict-rule`), so "faults 0 against 0" says nothing there. The kit's f3 results changed 13 and 4 lines
against stock's 77 and 87, and stock's run 2 passed the held-out test the kit's result did not build
(`REPORT.md:17-20`); on f1, 837 lines against 2,472 (`REPORT.md:13-14`). Whether the kit's results did the whole
job is not judged. This leans for the kit, so it carries none of its loss.

### T6. The runs inside "final" differ in set-up, and two jobs ran once

The small jobs' first runs had the head and third tries on Fable, their second runs on Opus; f2 kept Fable
(`NOTES.md:444`; decision `3-no-fable`); stock runs the command line's own default model, which moved between sets
(`NOTES.md:104-109`). f1 and f2 ran once against the twice the design asks (`ARCHITECTURE.md:874`). Named in her
report; small against the gap.

### Checked and found equal

- Both arms of a pair are started at the same moment, in one scope (`run3.rs:70-74`).
- Both get the same request file, word for word (`run3.rs:202, 210` for stock; `pipe3.rs:491` for the kit).
- One judge function for both: the whole check, then the commit's held-out tests (`run3.rs:175, 218, 239-285`); on
  t1 the test files are taken out for both arms and for the judge (`run3.rs:193, 247-254`).
- Stock's "handed back" is yes by construction (`run3.rs:219`), where the kit's needs its own whole check to pass.
  Counted the same way for both, as a changed result that passes the whole check, the figures stay 5 of 8 and 8 of
  8 (`REPORT.md:9-24`).
- Limits: the same 60 M token cap for both (`config.json` `cap_job`, `cap_stock`); stock alone has a one-hour limit
  (`run3.rs:209`), and no stock run reached it (longest 44.4 min).

## Kind 3: costs of the design as written

1. **A build-and-test check for every written change, in a few slots** (D116's program looks and the tests that
   reach the place, `ARCHITECTURE.md:474-477`; the check slots as the pace-setter, `ARCHITECTURE.md:233-234, 637`).
   f1: 1,377 checks, median 14.3 s, 4 at once, about 82 minutes before any redo (PDF). The largest time cost.
2. **The front before the first place**: scan, head on the strongest model, stub build of the template (sentences 2
   and 3, `ARCHITECTURE.md:144-148`). 18 minutes on f1 and 26 on f2 (PDF), longer than stock's whole runs (11.4,
   21.8); the scan alone on f3 about equals stock's whole runs. The head needed 3 tries on f1, 5 on f2 and 4 on each
   e1 run (`TEMPLATE.md:6-9`). The design had assumed a front of about 3 minutes
   (`KIT-RESULTS-2026-12-10.md:107-108`).
3. **A second-model review of every passing change, with planted faults** (D116, `ARCHITECTURE.md:476-481`). The
   build's measured miss shares (programs caught 2 of 38 planted faults, tests 5, the Opus review 29,
   `LOOKS.md:7-12`) make the review necessary by the design's own counting rule. 1.65 of 6.20 points, the largest
   charge (PDF); planting at 30 % of passing changes (decision `3-looks`, `pipe3.rs:1418`) is about a quarter of
   the reviews (f1: 410 of 1,756, `REPORT.md:45` and PDF).
4. **The head on the strongest model with every touched place's text** (sentence 3), about 146 K tokens a try on
   Fable: 1.25 points; third tries on the strongest model: 0.65 (PDF).
5. **Rounds after a failing whole check, and about four write requests a place** (D113's generations, D116's two
   remakes): f1 1,440 write requests for 352 places, where the positions work had assumed 1 to 1.5
   (`KIT-RESULTS-2026-12-10.md:107-110`).

## What could not be checked, and why

- **The run records are on her Mac** (`build/.gitignore`): per-round and per-check times, how many requests were
  extra writers and how many remakes, why each failed place failed (`TestCreditsAtDefaults`,
  `BuildCapabilityRegistry`, `Service.PrepareLongVideoRun`, the `runs/submit.go` place, `Fetch`), whether the meter
  guard held the kit during the final test (`waits.jsonl`; it holds the kit only), how long the map took
  (`licences_ms`), and the stock arm's model per run. Every per-run figure above is taken from her report, not
  re-derived; every estimate rests on them.
- **The code as run and the merge** (`pipe3-j13-as-run.rs`, `bench3-j13-as-run.rs`, `merge_final.py`) are in her
  scratchpad only.
- **Why e1's frozen copy did not show the same failure without the change.** The set-aside rule
  (`bench3.rs:357-359`) would have set aside a panic the frozen copy already showed; read from the code, the panic
  appeared only with the change, as when a change brings a package whose start-up calls a placeholder into its
  tests' path. Not confirmed without the check outputs.
- **A count that repeats.** The scan's "yes" count is 27 in five of the eight runs, on three different codebases
  (`TEMPLATE.md:6-13`), while f3's two runs gave 3 and 2. The count is read per run from that run's own facts
  (`run3.rs:550-553`) and no limit was found in the scan (`pipe3.rs:595-662`). A coincidence that large suggests a
  limit or a slip somewhere not read. It bears on no result.
- **The charge rests on the design's weights**; output against input on the meter (fact 3) was never measured. The
  token counts are measured: the kit used 3.3 times stock's tokens; the 12.5 times in charge is an estimate.
- **A quiet machine's check time** is not on the branch, so T1 and B4 are ranges, not figures.
- **Not read**: the template check (`pipe3.rs:710-784`), the split (`pipe3.rs:1712-1813`), the map and the unit
  stage's code, `UNIT.md`, `PLATFORM-FACTS.md`, `BLOCKERS.md`, the code-structure judgment. Their claims are taken
  from `MORNING_SUMMARY.md`.

## How this was done

The results page, her `REPORT.md`, `MORNING_SUMMARY.md`, `NOTES.md` (all 53 items), `LOOKS.md`, `NEEDS.md`,
`TEMPLATE.md`, the PDF's text, the decisions in `config.json`, the design's sections 4, 6, 7, 8, 10 and 11, and the
hand-over were read whole. In the code: `pipe3.rs` (the job's set-up, the scan, the head, the pipeline, the round,
the model review, assembly, the frozen copy, the placeholders), `bench3.rs` (the per-place check), `run3.rs` (the
pair runner, the stock arm, the judge), `step3.rs` (the failure parser), the request pool's signature in `req3.rs`.
No helper, no run, no second opinion.

DONE
