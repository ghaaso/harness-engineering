Session a67e6484
Cap 20 M tokens

(Raised from 16 M by the owner on 11 December 2026: "Yes, 20 M".)

# The kit's failed rounds, from their measured cause: state

Brief: `research-tree/build/briefs/KIT-ROUNDS-REDO-2026-12-11.md`. Kind analyse, model Fable, no helper, no session
of its own. Nothing is built, run or committed by this session. Programs that read the logs and count only, under
`kit-sandbox/scripts/v2/formula/fields/ROUNDS/`, outputs under `kit-sandbox/runs2/formula/fields/ROUNDS/`.

## Where it stands (11 December 2026): DONE

- Started 12:33 UTC. Stopped at the 16 M cap with the cause, the notes and the design as a draft; the owner raised
  the cap to 20 M; the two learning files were then read in full, the design was placed and its form check run.
- Deliverables: the hypothesis `docs/program/hypotheses/KIT-ROUNDS-FROM-CAUSE-HYPOTHESIS-2026-12-11.md` (D250 to
  D259; `node tools/check-hypothesis.mjs` answers "ok"); the notes
  `docs/program/learning/MECHANISMS-FITTING-PARTS.md`; this file; a note for the sibling sessions in the shared
  notes folder (`ROUNDS-CAUSE-HANDOVER.md`). The draft file was removed after the check passed.
- Nothing is built, run or committed. He has not passed the hypothesis.

## Open, for others

Not this session's to change, to be done by the session that owns them: the line of
`research-tree/build/KIT-CURRENT-FACTS.md` on why rounds failed (sections 2 and 5), the note at the top of the
rounds design, `C1-LOGS.md`'s sentence on the same, and the emulator brief's validation line "rounds failing at the
whole check".

## The cause, from the logs (step 2 of the brief, done) [m: counted by the programs named]

Programs (read only on the logs): `left.mjs`, `count.mjs`, `briefs.mjs`, `place.mjs`, `answer.mjs`, `dump.mjs`,
`gen.mjs`, `kinds.mjs`; outputs `left.md`, `left.json`, `count.md`, `count.json`, `briefs.txt`, `dump-<run>.txt`.
Her code was read for what each check sees (`git show origin/work/kit-v3-build:harness-kit-v3/rust/crates/kit3/src/pipe3.rs`
lines 940 to 1086, 1196 to 1387, 1485 to 1773; `bench3.rs` 286 to 371) and her `NOTES.md` item 52.

1. **No failed whole check was a misfit between two accepted places.** Each of the three failed on one place that
   the round had left without an accepted change. The kit builds its result from the code before the job, the
   plan's declarations and the accepted changes; a left place keeps its old text (`pipe3.rs` 1553 to 1567). In all
   three the old text no longer built against a declaration the plan had changed:
   - f1 round 1: `gpt_image2_plan_test.go:42:41`, the test helper `gptImage2Caps` (her note 52 names the test
     beside it; the column and the line arithmetic from its own check's trace give the helper): old call with
     (int, map) against the plan's new signature (string, int). Left after 3 tries.
   - f1 round 2: `registry.go:194` and `213`, `BuildCapabilityRegistry`: the same signature, old call. Left after 3
     tries; the kit's own record names it "open place".
   - f2 round 1: `run.go:222`, `Service.PrepareLongVideoRun`: old text uses a field the plan removed from a type.
     Left after 3 tries; the kit's own record names it "open place".
2. **The failure was known before the whole check ran.** The kit's frozen copy of a round holds a stand-in for every
   place whose old text does not build against the plan (the `snapshot` record's list). The whole check fails
   exactly when a left place is on that list: 3 rounds with one such place, all failed; 5 rounds with none, all
   passed (8 of 8).
3. **Accepted changes fitted.** 1,005 accepted place-rounds of 1,044 over the 8 rounds; the 5 passing whole checks
   (build and every test of the changed modules) passed at their first try; no whole check named an accepted place.
   A failed whole check stops at its first failed step, so the 3 failing ones could hide more; the rounds after them
   kept most accepted changes (f2: 262 kept) and passed. Bound: 0 of 1,005 allows up to 0.3 % at 95 %.
4. **Why places were left: 39 place-rounds** (f1 7, 11, 1; f2 13, 4, 3; f3 none):
   - 19: the place's own check crashed in a stand-in and charged it to the place, top frame on the round's list of
     stand-ins (f2: 14 on a start-up test that was itself a stand-in, 4 on a stand-in helper; f1: 1).
   - 4: the same picture with the top frame cut from the record (f1: `NewGenerationService` twice,
     `gptImage2Caps`, `BuildCapabilityRegistry`): the same output over tries by three models; two of them accepted
     with the same size of text in another round.
   - 2: a crash inside one 14,600-token function (`ResolveIntentAssets`), cause not in the record.
   - 8: the round asked for a place the plan in force no longer had or had renamed (f1 round 1: 1; round 2: 7, all
     from the first plan after the head wrote a second design).
   - 4: the place needed the outline of code outside the job that the plan did not give, and the one widening did
     not bring it.
   - 2: the plan contradicted something it did not list (f2: an existing test demands the behaviour the plan
     removed, said so by the third writer; f1: a plan rule against what one place needs).
5. **What its own check ran for an accepted change**: build and types of its package only for 729 of 1,005; tests
   too for 276; 30 with a failing test set aside as failing before.
6. **What the lost rounds cost**: rounds took 63.8, 86.6, 16.7 minutes (f1), 69.3, 14.4, 15.6 (f2), 2.7 and 2.1
   (f3); the failed whole checks 9, 23 and 40 s. After f1's first failure the kit sent "the whole result" to the
   head, which wrote a new design, and 329 of 348 places ran again (the audit's B2; her note 52).

So the current-facts line "all at the whole check, on build and type errors between places that had each passed
their own check; none failed on a place left" is wrong on both halves; the rounds design's premise (a round fails on
a place left) was right about what ends a round and silent on why places are left.

## The sorting and the design, in one paragraph (the draft has it in full)

Classical problem: integration of parts built apart against an interface. The kit as built: types checked alone
against the plan (separate compilation: held), behaviour checked alone against crashing stubs, everything joined at
once, no check that what is bound was made against the declarations in force. Kinds: one structural flaw (behaviour
checked before the parts it runs through exist), two rules (stale part bound; whole check on a known-incomplete
result), faults of the build (place list; whole plan again), one late feedback (a wrong plan entry waits for the
round's end). Founding choice: the closed round. Repair: D254 types at once, behaviour on the accepted copy in the
order of use; D255 keys, no stale part bound; D256 the plan under change control, one entry at once, risky entries
first; D257 mend the last thing joined with a writer that can run (the rounds design's D207, D208, D211 kept); D258
the units design: seam tests listed at the cut and deferred to the landing, landing in two steps, the unfinished
unit (its D245 sentence reproduces the measured failure), mending by the unit just landed first.

## Steps

1. [x] Cause from the raw logs, counted
2. [x] The issue sorted by its nature (D252)
3. [x] Teaching material read in full
4. [x] Notes `docs/program/learning/MECHANISMS-FITTING-PARTS.md`
5. [x] Hypothesis at its path
6. [x] Form check passes; report

## Teaching material (source, bytes, why the scope fits)

Fetched here with `curl --ssl-no-revoke` into `C:/Users/User/Documents/projects/research-runs/kit-rounds-redo-2026-12-11/`,
each in its own folder; 3,262,618 bytes in all; about 110 K tokens of text read:
- `pezze-young-ch21/`: the authors' slides for chapter 21, integration testing; ix.cs.uoregon.edu/~michal/book/slides/pdf/PezzeYoung-Ch21-integration.pdf; 301,802 bytes.
- `swe-google-ch13/`, `swe-google-ch14/`: "Software Engineering at Google", test doubles and larger testing; abseil.io/resources/swe-book/html/ch13.html and ch14.html; 83,223 and 96,623 bytes.
- `mit-testing/`: MIT 6.031 reading 3; web.mit.edu/6.031/www/sp22/classes/03-testing/; 189,366 bytes.
- `nasa-integration/`, `nasa-interface/`: NASA Systems Engineering Handbook 5.2 and 6.3; nasa.gov/reference/5-2-product-integration/ and 6-3-interface-management/; 285,751 and 279,630 bytes.
- `meyer-contract/`: Meyer, "Applying Design by Contract"; se.inf.ethz.ch/~meyer/publications/computer/contract.pdf; 2,026,223 bytes.
Already on this PC and read: Wirth, "Compiler Construction", chapter 15 (`kit-bottlenecks-2026-12-11/F4/wirth-cc/`);
"Software Engineering at Google" chapter 23 and the slides for chapter 17 of Pezzè and Young (`.../F2/`).
Not reachable: Parnas 1979 (four mirrors); Cardelli on linking. Not fetched: the textbook's chapters themselves
(behind a form asking personal details).
Why the scope fits: the task's four parts (what is fixed first; what each check can see and against what; in what
order parts are joined; what is done when a misfit or a wrong interface is found) are each covered by at least two
texts from different fields (software testing, compiler construction, systems engineering, contracts); the notes'
head has the table.

## Token count

14.60 M at 12:47 UTC (52 messages, largest window 506 K). 17.47 M at 13:12 UTC (57 messages, largest window
601 K), counted before the last three messages; about 19.3 M at the end (estimated at 0.6 M a message), under the
20 M cap. Why it ran past the expected 10 M: the teaching texts and the logs' records were read into one window,
so every later message carried about half a million tokens; a later session of this kind should write its notes
straight after the reading and before the design, so that a compaction can drop the texts.
