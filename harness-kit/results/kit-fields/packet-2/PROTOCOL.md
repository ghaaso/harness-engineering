# How to run the second packet's measurements

Thirteen measurements in four stages, on public codebases, on your machine, with your build's request code. Stage A
uses no tokens. Stage B (the scan and the plan request) and stage C (one request a place) are independent of each
other; stage D uses what stage C leaves. Run order of A, B and C is yours; D comes after C. Everything below is
settled except what section 9 names as yours.

The places, templates and job lists are in `places/`; the tools in `tools/`; the first packet's job folders
(`c2-packet/jobs/<job>/`: request text, base and end commits, fetch, install and test commands, runtime) are used as
they are for the six jobs this packet shares with it. The first packet's `PROTOCOL.md` sections 1 to 4 (one quiet
machine, a Claude Code configuration of its own with the web tools denied, one CLI version, isolation) hold here too.

## 0. Set up once

1. Fetch the three codebases (public): `git clone https://github.com/honojs/hono.git`,
   `git clone https://github.com/vuejs/core.git`, `git clone https://github.com/psf/black.git`.
2. For each job used (`places/places.json` names them; `places/c5-jobs.json` for stage B): a reference tree = the
   job's end commit checked out in a folder of its own, with its dependencies installed by the first packet's
   install command for that job. Run `node tools/places.mjs --verify <clone> <job>` once per job: it checks that each
   place's end text still has the sha256 in `places.json` (a mismatch means a wrong commit; stop that job).
3. Models, by full id, the same for the whole packet: writes `claude-sonnet-5-5`, looks `claude-opus-5-5` (your
   build's choices as built), the plan request your build's model as built, the session of stage D and the plain
   checks `claude-opus-5-5` (the first packet's session model). If a newer id exists on the day you start, keep the
   ids above for this packet and note it.
4. Effort: the shipped default everywhere, except the arm of 5.3 that is one step lower.
5. What your build needs added (the how is yours): (a) take places from `places/places.json` and the shared part
   from `places/templates/<job>.json` in place of its own Go reader (the 3-U arm otherwise as built: no tools, the
   shared part first, one remake told the verdict, one widening after a need); (b) the write's answer carries a
   trace (section 5.1); (c) the witness look (section 5.2); (d) the log fields of `LOGGING.md`, with the request's
   output read as a stream so that the first token and each plan entry are timed.

## 1. The checks of a place (used by stages A, C and D)

- **Reference copy**: a copy of the job's reference tree with the place's end span replaced by its base text
  (changed place) or removed (new place). The answer is spliced into the same span.
- **Fast check** (M1): `tools/fastcheck-ts.mjs <path to the codebase's own typescript>` for Hono and Vue core,
  `tools/fastcheck-py.py` for Black: one worker kept up for a stage, a JSON line a file in, a verdict out. Its verdict
  counts only errors the authors' text of the same file does not have.
- **The place's tests**: the test cases of its reaching test files (counted reach in `places.json`; on Black and
  Vue core, after stage A, the timed reach of M3). List the cases with the runner (`pytest --collect-only -q`;
  `npx vitest list` or `npx jest --listTests` and the file's test names). Each case goes to the held-out half when the
  first byte of sha256("20261211|" + place id + "|" + case id) is odd, else to the check half. A place with fewer than
  two cases has all of them in the check half and is not counted for M8.
- **A try's checks**: the fast check, then both halves in one run of the runner (each half's result logged apart).
  The check half and the fast check decide acceptance; the held-out half decides nothing and is only logged.
- Up to four checks at once; never more.

## 2. Stage A: no tokens (M1, M3, M9)

**M1, the warm fast check.** On the places marked `m1` (50 a codebase: Hono, Vue core, Black): start the worker, one
warm-up file, then for each place its file with the authors' text and with the set-back text; time each. Then the
same 50 checked cold (a new worker each). Finished when 150 places have warm and cold verdicts.

**M3, the tests that reach a place.** On the end trees of the eight jobs of the first packet (`JOBS.md` there):
1. Every test file run alone, once, timed; the longest single test from the runner's own durations
   (`pytest --durations=0`, the JSON reporter of jest or vitest).
2. Every test file alone again with coverage (jest `--coverage --coverageReporters=json`, vitest
   `--coverage.enabled --coverage.reporter=json`, `coverage run -m pytest <file>` then `coverage json`), each file's
   result kept as `<test file id>.json`; then `node tools/reach.mjs <folder> places/places.json` gives the timed reach.
3. For the `m1` places of each codebase: the place's reaching test files (timed reach) run as one check, alone; then
   in sets run at the same moment, 4 at once and 16 at once (places drawn in the file's order, each set started
   together); each check timed.
Finished when the three steps are done for all eight trees, or at 24 hours of machine time (the plan's stop): stop and
push what is done.

**M9, planted faults through the whole check.** On the reference trees of the six Hono and Black jobs: for 19 places of
each job (the first 19 of its `c4` places on which `plant.mjs` finds an operator; it refuses about four in ten small
places; a job with fewer than 19 takes the rest from its `pool`, then from the other jobs of its codebase), make a plant with `node tools/plant.mjs` (seed = the
place's index), put it in, run the job's judge (`c2-packet/jobs/<job>/judge.sh`, which runs the full suite with the
job's own new tests), record caught or not, restore the place. Up to four at once. Finished at 114 plants.

## 3. Stage B: the scan and the plan request alone (M19, M20)

On the eight Black jobs of `places/c5-jobs.json`, smallest first, one job at a time, each on a tree at its base
commit, with its request text:
1. Your build's scan as built (one question a request, its width and passes as built).
2. The scan again with ten questions a request (the same questions, in the order of the first scan, ten to a request,
   each answer parsed back into single verdicts).
3. Your build's plan request on the first scan's answer, at standard output; then the same request at fast output
   (the provider's fast output setting for that model); then at standard output a second time. Read each as a stream
   and log when each entry is complete.
Nothing is written to the tree. Finished when all eight jobs have the five parts.

## 4. Stage C: one request a place (M4 to M8)

200 places: the 177 marked `c4` (100 Hono, a third from each job; 77 Black, because black-pr11 changes only 10
functions), and the first 12 `pool` places of black-w2-4 and the first 11 of black-pr01, which count as `c4` from here
on (100 Black). Where these pages say "`c4` places" they mean these 200.

**4.1 The view.** Shared part (first, exact, the same for every place of a job): the job's request text, then the
template's entries in their order, cut at the place's fraction f (section 4.4). The place's part: its file in the
reference copy with the place set back and a line marking where it goes, its own template entry, and the template
entries it reads (read set in `places.json`) in full even where f cut them.

**4.2 One place.**
1. Write request. The answer: the place's full text, then the trace (section 5.1).
2. A try's checks (section 1). Pass: accepted. A need (the answer asks for text it was not given): one widening, the
   named items' full text at the reference added to the place's part, asked again (counted as a try).
3. Fail: one remake, a fresh request with the same view, told the verdict (the fast check's errors or the failing
   check-half cases' output, up to 4 KB). Its checks as in step 2.
4. Still failing after the remake: the place is **left**; it goes to stage D.
5. Every accepted place gets two looks (section 5.2), each told nothing of the other.

**4.3 Plants (M5).** For each job kind (many like places, linked, needs thought), 57 accepted places (across the
two codebases, in `c4` order; where a kind has fewer accepted places, plant a second time on the same places with
the next seed): a plant made by `tools/plant.mjs` on the accepted text, checked to pass the fast check (else the next
seed), put through both halves of the place's tests, then given to both looks with the writer's trace unchanged.
171 plants.

**4.4 The fraction of the plan out (M7).** For each place: the fractions f among 1/4, 1/2 and all at which its own
entry and every entry of its read set lie inside the first f of the template. Draw f with seed 20261211 among those,
so that each fraction has as near a third of the eligible places as can be. A place eligible only at "all" is written
at all.

**4.5 Arms.**
- Effort (M6): the first 50 `c4` places (order of `places.json`) written, remade and looked at again, the same way,
  at one effort step lower than the shipped default, for writes and for looks.
- Shared part (M6): the next 50 `c4` places written once more (first try only) behind the short shared part: the
  template with half its entries left out (drawn with seed 20261211 among those that are neither the place's own nor
  in its read set), each answer checked as a first try.

Finished when every `c4` place is accepted or left, both looks and every plant are done, and both arms are done.

## 5. The two additions to your build's requests

**5.1 The trace (D201).** The write request asks, after the place's text, for a list: for every sentence of the
place's own template entry and of the request text that the place serves, the line numbers of the place that meet
it; and for every changed line, the sentence it serves. A program checks the trace's form (every line covered, every
cited sentence word for word in the given text); a trace that fails the form is logged as such and the write is
still checked.

**5.2 The looks.** Open question (as built): the entry, the request text, the place before and after; "name a
requirement this change does not meet, or answer none". Witness check (D201): the same, plus the trace, and the
question asked link by link: "do these lines do what this sentence says; answer yes or no for each link". A look
flags when the open question names a requirement, or any link is answered no.

## 6. Stage D: the places left (M29, M30)

**6.1 The places.** All places stage C left. If fewer than 40: take places from the `pool` of `places.json`, in its
order, alternating the six jobs, run section 4.2 steps 1 to 4 on each (no looks, no arms), until 40 are left or 120
more places have been tried; they are logged as stage C places with `topup: true`.

**6.2 The full session (the last alternate).** One place at a time. A reference copy with the place set back, the
remake's text not in it. Claude Code as in the first packet's `PROTOCOL.md` sections 2 to 4 (its own configuration,
web tools denied, `--dangerously-skip-permissions`, isolated), model `claude-opus-5-5`, started in the copy with the
request of `places/session-request.md` filled in (the place, its entry, the job's request text, both verdicts, the
command of its check half). It may read and run anything; it may change only the place. Run limit 30 minutes; at the
limit stop it. Then: the diff outside the place is thrown away (logged), the place's text is checked by a try's
checks (section 1), the job's judge is run once on the copy.

**6.3 The stronger model beside it.** The same place, one request on `claude-opus-5-5` with the remake's view and both
verdicts (your build's remake request with the model changed), checked by a try's checks.

**6.4 Neighbours set back (M30).** For each place of 6.1: the reference copy with the place at the authors' text
and every other place of its job (all of them, from `places.json`, any sample) set back; a try's checks; logged: pass
or fail, and whether the failure output names a file or name of another place of the job.

Finished when every place of 6.1 has 6.2, 6.3 and 6.4.

## 7. Tokens and when to stop

Read the token tool (`c2-packet/tools/c2-tokens.mjs` for sessions; your build's meter for requests) after each job of
stage B, after every 50 places of stage C and after every 10 places of stage D. Stop the stage and push what is done
when its tokens reach the stop in `README.md`'s table, or the whole packet reaches 80 M tokens.

## 8. After each stage

Push as `LOGGING.md` says, before the next stage starts.

## 9. What you settle yourself

How your build is called for each request and how the additions of section 0.5 are made; the prompt wording of the
write, remake, widening and looks as long as it is the same for every place and arm; the order of stages A, B and C
and the hours at which they run; the runtime versions and install problems of old commits (as in the first packet);
isolation; anything these pages do not list.

DONE
