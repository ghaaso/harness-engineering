# Kit v3: summary (updated 10 Dec ~22:15; the final test has run)

**Where it stands.** Kit v3 is built, and every stage of the design's order of proof (section 11) has run. The last test, the kit against the stock Claude Code session on real jobs, ended at 22:05 on 10 Dec; its result is the next section. Nothing is committed or pushed. fomi-backend was only read.

## The final result: kit v3 against stock (10 Dec, the last test)

**In one line.** On the jobs that ran, the kit handed back no more faults than the stock session, but it was slower on 7 of 8 pairs and dearer on all 8, and it handed nothing back three times (e1 twice, f2 once).

**What ran.** Each pair runs the kit and the stock Claude Code session on the same job, at the same time, from the same request word for word. 8 pairs ran from 19:22 to 22:05, in three lanes at once: e1, f3 and t1 twice each, f1 and f2 once each. All pairs ran on one kit binary (`kit3-pair14`). The first runs used Fable for the head and for a place's third try. The small jobs' second runs used Opus, on your word at 20:47 (`3-no-fable`). The full tables are in `REPORT.md` (made by `kit3 pair report --tag final`), `NEEDS.md` and `TEMPLATE.md`.

| job | pairs | handed back (kit / stock) | held-out tests passing (kit / stock) | minutes per run, median (kit / stock) | charge, all runs (kit / stock) |
|---|---|---|---|---|---|
| e1 | 2 | 0 of 2 / 2 of 2 | 4 of 30 / 30 of 30 | 25.8 / 4.0 | 0.538 / 0.066 |
| f1 | 1 | 1 of 1 / 1 of 1 | 0 of 5 / 0 of 5 | 198.7 / 11.4 | 2.640 / 0.133 |
| f2 | 1 | 0 of 1 / 1 of 1 | 0 of 3 / 1 of 3 | 161.2 / 21.8 | 2.428 / 0.179 |
| f3 | 2 | 2 of 2 / 2 of 2 | 0 of 2 / 1 of 2 | 6.8 / 3.0 | 0.163 / 0.027 |
| t1 | 2 | 2 of 2 / 2 of 2 | 1510 of 1510 / 1510 of 1510 | 14.9 / 27.5 | 0.426 / 0.089 |
| **all** | 8 | 5 of 8 / 8 of 8 | 1514 of 1550 / 1542 of 1550 | 21.5 / 7.5 | 6.195 / 0.494 |

**What the numbers say**

- **Faults after the hand-back:** kit 0, stock 0. The design's line for no. 10, "more faults after the hand-back than the vendor's session", is not crossed.
- **Handed back:** kit 5 of 8, stock 8 of 8. The kit's three misses are e1 (both runs) and f2. On f2, round 3's whole check passed at 22:03, but a stub was still in `runs/submit.go`, and the kit never hands back a stub (NOTES.md item 45); its three rounds were used up. The e1 misses have one cause: in every round, one place was left unwritten as a stub, so the whole check failed three times. The kit then kept the person's files unchanged. That is right by the design, but the job is not done.
- **Time:** kit 21.5 minutes per run (median) against 7.5. The kit was faster in 1 pair of 8 (t1 run 1: 18.8 against 44.4). f1 took 198.7 minutes against 11.4, and f2 161.2 against 21.8: both used all three rounds, and each round checked hundreds of places again. Each round is bound by the program looks (a Go build and the package's tests per change, 4 at once) on a Mac that other work was also using.
- **Cost:** the kit used 98.5 M tokens and 6.20 points of the weekly meter, against 29.9 M and 0.49 for stock: about 12.5 times the charge.
- **Held-out tests:** both arms pass all 1,510 on t1. On f1, f2 and f3 most held-out tests do not build on either arm's result, because they call helpers that only the real commit added; these count as build faults, reported apart. Stock's result passed one more test than the kit's on f3 (run 2) and on f2, and all 30 on e1, where the kit handed nothing back.
- **The design's other lines** (from `NEEDS.md` and `TEMPLATE.md`): no. 7, "most places send the template back": 14 of 810 places (2 %); no. 9, "generations do not settle within three": 5 of 8 runs passed; "s above a half on most jobs": 1 of 5 jobs. None is crossed.

**Review these first**

1. **An unwritten place costs a whole round.** When the kit cannot write a place, the place stays a stub, which breaks the whole check and forces another round. This happened on e1 in every round of both runs, in f1's rounds 1 and 2, in f2's round 1, and as the stub left in f2's last round (NOTES.md items 47 and 52).
2. **The kit was not faster.** The design's aim is to beat one session by writing places at once. Here the kit was slower on 7 of 8 pairs, because every change waits for its own Go build and tests.
3. **The test is smaller than planned.** f1 and f2 ran once, not twice: f1's first run took 3 h 19 min, and the result was due before 23:00 (NOTES.md item 53). The small jobs' first and second runs differ in the head's model.

## What was completed

| stage (section 11) | result | file |
|---|---|---|
| 3-R, the owed code-structure reading | D113 and D114 hold, each with named changes; ARCHITECTURE.md unchanged | `codestruct/D113-D114-JUDGMENT.md` |
| 3-P, platform facts 1, 2, 4, 5 | a shared prefix in the system prompt is read from the cache; 32 requests start at once with no refusal; every stream carries the meter. **D112 holds** | `PLATFORM-FACTS.md` |
| 3-P3, fact 3 | **not measured**: the account was never alone (two other sessions all night) | `BLOCKERS.md` B1 |
| 3-U, the unit (no. 6) | one tool-less request on Sonnet lands a place for 0.0017 points against 0.0033 for a short session; Haiku and Opus cost more. **D111 holds** | `UNIT.md` |
| 3-M, what each look misses (no. 8) | the Opus look caught 29 of 38 planted faults (programs 2, tests 5); 1 false alarm in 49. **The line after no. 8 is not crossed** | `LOOKS.md` |
| 3-N, 3-T, 3-J (nos. 7, 9, 10) | 8 pairs in the final test (above). The design's lines for nos. 7, 9 and 10 are not crossed; stock handed back every job, was faster on 7 of 8 pairs and cheaper on all 8. The sets `j2`–`j13` before it were stopped to fix faults they found; their results are below as evidence, not as the result | `REPORT.md`, `NEEDS.md`, `TEMPLATE.md` (made by `kit3 pair report --tag final`) |

## The stopped set j11 (evidence, not the result)

| job | arm | handed back | whole check | held-out tests | lines | minutes | charge |
|---|---|---|---|---|---|---|---|
| t1 (go-toml, no tests in its folder) | v3 | yes | pass | 755 of 755 | 136 | 11.5 | 0.227 |
| t1 | stock | yes | pass | 755 of 755 | 407 | 18.2 | 0.035 |
| f2 (chain job) | v3 | no: the head never gave a test-only type as an entry, though the check named it three times (item 47) | (unchanged files) | 0 of 3, all do not build | 0 | 19.8 | 0.420 |
| f2 | stock | yes | pass | 0 of 3, all do not build | 2276 | 14.6 | 0.212 |
| f1 (wide job) | v3 | stopped at 16:12 in generation 1's whole check, 259 places, 0.911+ points (item 48) | | | | | |

f1's first generation is the first time v3 wrote the brand-new functions (item 44's fix worked: `JobCharge`,
`stepAddon`, the `SetPricing` setters).

## The stopped set j6 (evidence, not the result)

t1 only: v3 passed, 755 of 755 held-out tests, 71 lines, 14.8 min, 0.573 points (most of it item 36's lost round);
stock passed, 755 of 755, 125 lines, 13.5 min, 0.040.

## The stopped set j5 (evidence, not the result)

| job | arm | handed back | whole check | held-out tests | lines | minutes | charge |
|---|---|---|---|---|---|---|---|
| t1 (go-toml, no tests in its folder) | v3 | yes | pass | 755 of 755 | 81 | 12.0 | 0.517 (0.173 of it from item 34's fault) |
| t1 | stock | yes | pass | 755 of 755 | 135 | 6.1 | 0.046 |
| f3 (small job) | v3 | yes | pass | 0 of 1, 1 does not build | 13 | 3.5 | 0.046 |
| f3 | stock | yes | pass | 1 of 1 | 77 | 1.1 | 0.013 |

## The stopped set j4 (evidence, not the result)

| job | arm | handed back | whole check | held-out tests | lines | minutes | tokens | charge |
|---|---|---|---|---|---|---|---|---|
| f2 (chain job) | v3 | no: the template check misread `go vet`'s errors, so three good-enough templates were refused (item 31) | (unchanged files) | 0 of 3, all do not build | 0 | 19.9 | 7.0 M | 0.437 |
| f2 | stock | yes | pass | 0 of 3, all do not build | 1730 | 11.4 | 23.4 M | 0.164 |
| f3 (small job) | v3 | yes | pass | 0 of 1, 1 does not build | 13 | 3.4 | 4.3 M | 0.048 |
| f3 | stock | yes | pass | 0 of 1, 1 does not build | 81 | 1.2 | 0.6 M | 0.014 |

## The stopped set j3 (evidence, not the result)

| job | arm | handed back | whole check | held-out tests | lines | minutes | tokens | charge |
|---|---|---|---|---|---|---|---|---|
| f1 (wide job) | v3 | yes, **but with one place left as the kit's stub** (`newEnginePrice` panics; no test reached it; item 45) | pass | 0 of 5, all 5 do not build | 148 | 17.6 | 3.0 M | 0.398 |
| f1 | stock | yes | pass | 0 of 5, all 5 do not build | 632 | 8.2 | 8.2 M | 0.123 |
| f3 (small job) | v3 | yes | pass | 0 of 1, 1 does not build | 13 | 3.4 | 2.1 M | 0.087 |
| f3 | stock | yes | pass | 1 of 1 | 68 | 1.1 | 0.4 M | 0.013 |
| f2 (chain job) | v3 | no: its template failed the stub build three times on an import the program should have fixed (item 29) | (unchanged files) | 0 of 3, all do not build | 0 | 23.3 | 3.7 M | 0.538 |
| f2 | stock | yes, half done when its 12 M cap stopped it | pass | 1 of 3, 2 do not build | 1904 | 11.5 | 12.0 M | 0.182 |

A held-out test that "does not build" calls a helper only the real commit added; it is a build fault, counted apart
and alike for both arms (`NOTES.md` item 18).

## The stopped set j2 (evidence, not the result; judged again where the judge was wrong)

| job | arm | handed back | whole check | held-out tests | tokens | charge (weekly-meter points) |
|---|---|---|---|---|---|---|
| f2 (chain job, 135 places) | v3 | no: its own whole check failed on a stub, after it reached its 15 M cap | (unchanged files) | 0 of 3, 3 do not build | 15.1 M | 2.976 |
| f2 | stock | yes, half done when its 12 M cap stopped it | fail | 1 of 3, 2 do not build | 11.9 M | 0.163 |
| f3 (small job) | v3 | yes | pass | 0 of 1, 1 does not build | 2.2 M | 0.149 |
| f3 | stock | yes | pass | 1 of 1 | 0.4 M | 0.016 |
| t1 (go-toml, no tests in its folder) | v3 | yes | pass | 755 of 755 | 3.3 M | 0.385 |
| t1 | stock (had the tests while it worked, item 25) | yes | pass | 755 of 755 | 4.6 M | 0.074 |
| e1 (expr, not the owner's code) | v3 | no: every whole check failed on a module that cannot build offline (item 26) | (unchanged files) | 2 of 15, 12 do not build | 2.0 M | 0.546 |
| e1 | stock | yes | pass (judged again with item 26's fix) | 15 of 15 | 1.0 M | 0.029 |

- **Faults after the hand-back** (the line after no. 10): v3 0, the vendor's session 1. Not crossed so far.
- **Cost:** v3 costs 5 to 18 times the vendor's session on these three jobs. Two causes in this build, both
  measured and neither changed mid-set (`NOTES.md` items 23 and 24): the head's retries miss the cache (66 % of f2's
  charge), and the scan runs on Haiku where the design's own weights make Sonnet the cheapest model (78 % of f3's).

## Found and fixed overnight (review these first)

1. **The person's own instructions leaked into every model session.** Claude Code reads `CLAUDE.md` files in every
   folder above where it runs, so every session under `/Users/eash` carried `~/.claude/CLAUDE.md` and its ECC rules.
   In the first pair set it made the vendor's session stop and ask which ECC skill to run. Fixed: sessions now run
   from `/Users/Shared/kit3/…`, with a guard. Stages 3-P, 3-U and 3-M ran with the leak, on both sides of each
   comparison alike, and were not re-run; fact 2's fixed load is corrected from ~2,600 to ~1,000–1,200 tokens.
   (`NOTES.md` item 12, Rec `3-cwd`.)
2. **D113's levels were not built.** The head wrote "B needs what A writes" lines, but all places still ran at once.
   Fixed: levels now run in turn. A Rec had also wrongly said that rings of places are merged; corrected. (`NOTES.md`
   items 6 and 11, Rec `3-levels`.)
3. Because of 1 and 2, the first pair set (`j1`) was stopped and kept as evidence, not as a result; `j2` restarted
   all ten pairs on the fixed kit.
4. **The runner lost the v3 row of a run that hands nothing back, and read a capped stock session's cost as 0.**
   Both are runner faults, not kit faults. Fixed at 09:10; the lost f2 row was rebuilt from the pipeline's kept row
   (`kit3 pair … mend`), and the stock cost now comes from the session's transcript. (`NOTES.md` items 20 and 21.)
5. **The judge checked t1 (the job without tests) with go-toml's tests in**, because v2's job preparation left them
   in the person's copy; they already fail `go vet`, so both arms looked failed. Fixed in the judge for both arms and
   t1 judged again (`mend --rejudge t1`). The same left the tests in the vendor's session's copy on t1, so there it
   had more to go on than v3. (`NOTES.md` item 25.)
6. **A module that cannot build even before the job failed every whole check** (e1's `debug` and `repl`: their
   dependencies are not in the offline cache). v3 spent three generations on it and handed nothing back. Fixed: such
   a module is set aside, as part 9 sets aside old failures. (`NOTES.md` item 26, Rec `3-module-aside`.)
7. **Two cost faults:** the head's retries re-bought their whole prompt (fixed: the prompt sits in the cached system
   part), and the scan ran on Haiku where the design's own weights make Sonnet the cheapest (fixed; on f1 it halves
   the scan's charge). (`NOTES.md` items 23 and 24.)
8. Because of 4 to 7, j2 was stopped after 4 pairs and **j3 reruns all ten pairs on the fixed kit** (item 27).
9. **The template's stub check did not fix imports**, though the head is told a program does; in j3 it stopped v3
   on f2 before any place was written. Fixed, and j3 was stopped after 3 pairs; **j4 reruns all ten** (items 29, 30).
10. **The template check could not read `go vet`'s error lines.** Go 1.27 puts `vet: ` in front of them, and the
    reader wanted the file name first. So an expected error inside a place that a worker would rewrite was blamed
    on the template, and f2's template was refused three times in j4. Fixed, with a new program-only `recheck`
    command that re-checks kept templates without paying for a model: f2's second j4 template now passes. j4 was
    stopped after 2 pairs; **j5 reruns all ten** (items 31 to 33).
11. **The frozen code copy each round checks places against skipped the same import tidy.** In t1 the plan removes
    functions of `internal/danger`, leaving unused imports in files no worker writes, so every place failed its first
    two tries and went to Fable, the dearest model. Fixed; j5 was stopped after 2 pairs; **j6 reruns all ten**
    (items 34, 35).
12. **A round could not check any place when the plan deleted a name its places still use.** All places of a round
    are written at once against one frozen copy, and that copy cannot build until every one of them lands. So each
    place's build check failed on its neighbours' errors, and t1's first round was lost. Fixed by putting those
    places in the frozen copy as stubs (header only, body panics). The final result never holds a stub. Checked
    without model calls on t1's and f2's kept plans; j6 was stopped after 1 pair; **j7 reruns all ten**
    (items 36, 37; Rec `3-snap-stubs`, a design reading for Bilal to check).
13. **Three more in f2 (j7):** the job's 15 M token cap could not hold even one round of f2's 306 places (raised to
    60 M, and the same for the vendor's session so neither side gets more room); stubbing could leave an import that
    the import fixer would not put back (the look now gets the original file's imports back); and the plan check
    could miss a plan fault hidden behind `go vet`'s first error (it now stubs too). j7 was stopped in its first
    pair; **j8 reruns all ten** (items 38, 39).
14. **New and deleted folders were invisible to the kit's file list.** `diff` names a new folder, not its files, so
    the import fix never reached e1's new package (v3 lost all three rounds), and the hand-back would have dropped
    new packages and kept deleted ones. No earlier hand-back was affected. Also, the round's build was given
    options only `go vet` accepts. Both fixed; every job's kept plan was re-checked offline; **j9 reruns all ten**
    (items 40, 41). j8's e1: v3 handed nothing back (0.419 points); stock passed 15 of 15 (0.023).
15. **Four faults in the later rounds, found in j9's f1.** (a) A place waiting for a template change stays a stub,
    and the test that hit it was blamed on a correct neighbour. (b) The next round re-ran all 60 places instead of
    the 5 the change touched, throwing their work away. (c) A brand-new function was never told its own name, so its
    writer asked for a template change instead of writing it: in every set so far, most new functions in f1, f2 and
    e1 were lost this way. (d) A stub that no test reaches could be handed back to the person: j3's f1 was. All
    fixed with tests; **j10 reruns all ten** (items 42 to 45).
16. **A fresh code review of the later rounds found six more.** The main ones: when the whole check failed, the
    kit's search for the faulty place tested each half without the other places, so both halves always failed and
    it blamed the wrong place; and the job could stop with a place still unwritten. j10 was stopped after f3's pair
    (same result as before); all fixed; **j11 reruns all ten** (item 46).
17. **One unwritten place made the kit blame about 250 sound ones** (j11's f1). A place that failed its three tries
    kept its old text, which still called a function the template removed, so the whole build failed. The kit only
    looks for the culprit among accepted places, found none, split the set, and on the frozen copy (where that place
    is a stub) both halves passed, so it blamed the whole set and would have re-run every place. Fixed: a failure in
    code no accepted change wrote goes back to that place as a need, with no split; a split blames a set only when it
    is two places. Also a sharper message to the head when its template breaks a type, constant or variable, which
    is what lost f2 (items 47, 48, Rec `3-open-place`, a design reading).
18. **The kit slowed the whole Mac and your data session.** Every look (one per written place, 657 in f1) copied a
    1 GB Go build cache into a folder Spotlight indexes. The load average hit 96 and the data session's corpus build
    fell from about 40 repositories an hour to about 2; it messaged this session. Fixed: all looks share one cache
    copy per run, and the run folders are now `runs.noindex` (Spotlight skips them). The data session was told.
    **j12 reruns all ten** (item 49, Rec `3-shared-cache`).
19. **That fix then filled the disk.** With one shared cache, every look's compiled packages stayed in it (about
    85 MB each; Go trims only after days): 17 GB in f2's first round, and the disk fell from 47 to 30 GB free. The data
    session warned again. j12 was stopped, 26.7 GB of old caches and look copies deleted (results kept), and the
    shared cache is now started again from the job's own every 24 looks. One good sign from j12 before the stop: f2's
    template passed on its second try, thanks to fix 17's clearer message. **j13 reruns all ten** (item 50).

## Budget (checked 10 Dec 19:05 at your question)

The weekly meter stood at 61 % about 34 hours after its reset (Wed 9 Dec 09:00; next reset Wed 16 Dec 09:00).
About 43 points are visible on this Mac (session logs plus the kit's own request records, by the design's weights):
Opus ~22, Fable ~13, Sonnet ~4.5, Haiku ~1.5. The kit's runs are ~15.6 of them, most in the twelve stopped and
restarted pair sets; the single biggest kit item is the head on Fable (6.2 points from 56 calls). About 18 points are
not explained by these logs (likely output weighed more than the design's weights assume; any use outside this Mac).
Nothing new starts above 85 %, so the set may end before all ten pairs. You said to continue as is.

At 21:50 the weekly meter read 73 %. The final test cost 6.20 points (kit) and 0.49 (stock) by the design's weights.

## Assumptions

Every open value is a Rec in `config.json` → `decisions` (51), marked as applied on your instruction of 9 Dec, except `3-no-fable` (your instruction of 10 Dec 20:47). Plain reasons for each are in `NOTES.md` (items 1–53).

## Not done

- f1's and f2's second runs: f1's first run took 3 h 19 min, so they could not end before 23:00 (NOTES.md item 53).
- Fact 3 (output against input on the meter): needs the account alone.
- The Python job (c1): v3's map and stub build read Go only.
- v2's two model reviewers: faults are counted by the whole check and held-out tests only.
- The D113/D114 changes the reading left for Bilal (ring merge, growth without a cut-off, alias staging).
