# Brief: the plan for stages C to F written out, and the owner's page

Kind build, Sonnet (a write-up whose design is set below by the coordinating session, and one page).
Deliverable: `research-tree/build/FORMULA-PAPER-PLAN.md` (replace its first version whole) and the published page.
token limit 4 M (expected about 1.8 M, basis hc1-0110)
Stop at 45 tool calls. Write the plan file first, the page second.

The owner's words: `research-tree/build/units/formula-paper/OWNER-WORDS.md`. Read it first; it outranks this brief.

## Step 0: finish the large-job count if it is not finished

If `research-tree/build/units/formula-paper/COUNT-LARGE.md` does not end with `DONE`: its status section lists what is
left (in `C:/Users/User/Documents/projects/kit-sandbox`, run `node scripts/v2/formula/large/apply.mjs` once the three
`runs2/formula/large/count-<codebase>.log` end with a DONE line; write its tables, the distribution beside the 900's, how
many jobs reach an hour, and what could not be counted; then `DONE`). Programs only; no edit of the existing programs.

## Read (only these)

- `research-tree/build/units/formula-paper/POSITION.md` (whole).
- `research-tree/build/units/formula-paper/STRESS.md` (its answer section; then what you need).
- `research-tree/build/units/formula-paper/COUNT-LARGE.md` (whole).
- `docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`: sections 2, 3, 10, and the "Refuted if" lines
  of D175 to D183.
- `research-tree/build/FORMULA-PAPER-STATE.md`.

## The plan file: its design (set here; write it out, with numbers taken from the files and their basis named)

1. **The answer first**, five lines: where research stands (POSITION's answer); whether the formula held up under
   stress (STRESS's answer); what the large-job count shows about jobs of an hour or more; what C to F cost and who
   runs them; the first decision point (the gate after C).
2. **What changed from the outline, and why.**
   a. D is sized to the bar POSITION found (about 20 jobs that take a plain session an hour or more, three runs a side,
      tests as judge, plain Claude Code and Claude Code agent teams as baselines), not 4 jobs twice; so D is staged:
      D1 (6 jobs, two runs) tests the formula; D2 (to 20 jobs, three runs) starts only if D1 holds.
   b. A build stage before D: the pipeline repaired (his words: "we'll have to build the pipeline as well").
   c. C's plain-session runs are made on D's own jobs, so they are also D's baseline, and they measure b where it
      matters, including whether b stays constant along a long run as the session's window fills and compacts (the
      formula assumes it does).
   d. A gate after C, before the build: the formula with C's measured inputs is applied to the D job set; the pipeline
      claim goes on only if it gives a median speed-up of at least 1.5, with its 10th at or above 1, on at least half
      of the jobs at a width the build can reach (published pipelines report 2 to 2.6 times; a paper must stand beside
      them). Otherwise the pipeline claim stops and the law claim goes on alone.
   e. E's second pipeline is Claude Code's own sub-agents working side by side under a planning session: no install,
      runs here, its transcripts give every input the formula needs. E depends on nothing in C, the build or D, so it
      can run first: it is the route to the earliest venue.
   f. If STRESS.md found a value that gives nonsense, a limit that disagrees with its theorem, or a rival that predicts
      the left-out jobs better (the formula's own refutation clause in D174), a stage C0 comes first: the formula
      repaired and stressed again by programs, no model calls, about 3 to 10 M tokens here; name the finding. If it
      found none, say so and leave C0 out.
3. **The stages**, each with what is run, on what, by whom, tokens with their basis, machine time, what stops it:
   - C1: her per-request logs of the eight runs pushed (unless STRESS.md found them); no tokens; the refit by programs
     here.
   - C2: the plain session on 8 of D's jobs (two or three of each kind, drawn from COUNT-LARGE's jobs that reach an
     hour), one run each and a second run of four: 12 runs on her machine. Tokens 12 x 18 to 48 M = about 0.2 to
     0.6 B. Basis: an hour of plain session took 18 to 48 M tokens in the kit v3 test (stock used 29.9 M over 102.3
     minutes in all, and 9.2 M in 11.4 minutes on its longest job; `research-tree/build/KIT-RESULTS-2026-12-10.md`).
   - C3: the tests that reach each changed place of those jobs, timed alone and at 4 and 16 at once: programs only,
     machine hours, no tokens, on her machine with the programs and the job list sent.
   - C4: one request a place on about 200 places across the kinds, a second try and a look: 8 to 17 M (hypothesis
     section 10, row 4); her machine, her build's request code.
   - C5: the scan and the plan request alone on 8 jobs of 5 to 2,000 places: about 20 to 40 M (row 5, carried to
     larger jobs); her machine.
   - C6: 4, 16, 32 and 50 requests in flight, 50 requests each: 3 to 6 M (row 6); her machine and account.
   - Here, for C: choosing and counting the jobs by programs, computing each job's band, the gate: about 10 to 20 M
     (a Sonnet run helper about 1.4 M and an Opus analysis about 8.1 M, hc1-0110; a coordinating session).
   - Build: the pipeline repaired on her side, to the audit's list (`research-tree/build/units/kit-v3-audit/AUDIT.md`,
     B1 to B7: no crashing placeholders; one place left does not send the whole plan back; extra writers only where
     they land something; no barrier inside a wave; the small-job path; no hard stop at the third round; the design's
     widths) and to what the formula names as bottlenecks (one writer a place; a look only where it pays; check slots
     enough for the codebase's tests; the front sized to the job). If built by sessions: an Opus builder unit measured
     a median 32.3 M (r57-0173), so 4 to 8 units are about 130 to 260 M; the plan of it is hers.
   - D1: the repaired pipeline on 6 of C2's jobs, chosen so that a different demand binds in each and both sides of the
     break-even line are covered; two runs each; the session side is C2's runs. Tokens 12 x 20 to 75 M = about 0.25
     to 0.9 B (a repaired run is about 1 to 1.5 times the session's tokens on the same job, by D181: one writer and one
     look a place, 32 to 38 K a place, plus a fixed 2.1 M). Her machine.
   - D2: to 20 jobs, three runs a side, at least three repositories, agent teams as a second baseline: about 2 to 7 B
     tokens, about 32 to 110 points of a weekly meter at about 62 M tokens a point (r57-0173): more than one account's
     week, so split between her account and his, over two to three weeks.
   - E: the second pipeline, here: 10 jobs of 20 to 2,000 places (two of them an hour or more), two runs each, with
     plain-session runs here on the same jobs; about 0.2 to 0.6 B tokens. Inputs from the transcripts; the formula
     fitted with its structure unchanged; left-one-job-out error against a two-number curve.
   - F: two papers. The law (framing 2) first as a short paper: ICPE 2027's emerging research track (1 February 2027)
     if E is done by mid-January, else the next performance venue; the pipeline with its formula (framing 1): ASE 2027
     (10 March 2027) if D2 is done by late February, else NeurIPS 2027 (dates not looked up). Writing about 20 to 30 M
     here (an Opus writer and one review). Dates as POSITION has them; say which came only from an aggregator.
   Close with a table: stage, who, tokens, meter points at about 62 M a point, earliest start, needs his word (all do).
4. **What she is sent, so that she has nothing to ask** (prepared here when C starts): the job list (each job's public
   repository URL, base commit, request text word for word, the tests that judge it, the fetch command); the logging to
   add to her build (per request: start and end in UTC milliseconds, lane, model, input, output and cache tokens, place,
   try, outcome; per check: start, end, slot, tests run, result; per round: start, end, places written, places left;
   phase marks for the scan, the plan request, the first place, the whole check, the hand-back) and the plain session's
   transcript; the run protocol (one pair at a time on a quiet machine, the same priority and the same model on both
   sides, the same request file, finished means the repository's and the job's tests pass, times from the logs); the
   repair list, each item with the place in the audit that names it, the how being hers; the predictions, sealed (a
   file committed on the owner's line, its hash sent before any run; she need not read it); where to push (her own
   branch, logs included); what she settles herself (how the build is repaired within the list, the order and timing
   of runs, anything not on the list).
5. **The predictions written down before any run**, each a number with its band and what refutes it: from the
   hypothesis's "Refuted if" lines (D175 to D183) by stage, and these: before C2, b on hour-long jobs inside 1.5 to
   10 s a place by kind, two runs of one job within a factor 1.8 (D179), and b in the last third of a run within a
   factor 1.5 of the first third (new: the constant-b assumption at scale); before C3, four checks at once at no less
   than 0.9 of four alone (her measured 3.67 of 4), counted reach within a factor 2 of timed; before C4, tries a place
   1.05 for like places and 1.3 to 1.5 for places that need thought (D176), the share left under 0.76 %, the look about
   33 s within a factor 2; before C5, the plan request within a factor 2 of 17.1 n^0.55 s up to 2,000 places and the
   scan near 145 s whatever the size (D178); before C6, request time at 50 in flight within a factor 1.3 of at 4;
   before each D run, the job's time and speed-up inside the formula's 10th to 90th from C's inputs and the job's
   counts (refuted if more than a third fall outside after one refinement, D180), the writing between max(A, B, L) and
   A + B + L (D175), the first whole check of jobs of 150 places or more passing about 61 % (32 to 84 %) over ten runs
   or more (D177), tokens a place 32 to 38 K with a fixed part near 2.1 M (D181), and within a factor 1.5 given each
   run's own counts where no named fault hit (D182); before E, the formula predicts the second pipeline's left-out jobs
   within a factor 1.5 and better than a two-number curve (D174). Add any new prediction STRESS.md names.
6. **Stops**: the gate after C (2d); b varying more than a factor 1.8 between runs of one job (refine the kinds before
   D); more than a third of D1 outside its bands after one refinement (D2 does not start); a paper with the formula in
   substance appearing before F (reframe); C0 not passing; each stage's own cap, set when he gives his word.
7. **Limits of stages A and B**, from POSITION, STRESS and COUNT-LARGE (what was read in full and what only in
   passages; what the stress could not test; what the count could not count).

Plain words; numbers marked measured, computed, estimated or assumed; under about 300 lines; last line `DONE`.

## The page (after the plan file)

Load the Artifact tool if it is listed as deferred (ToolSearch "select:Artifact"); call its quickstart (intent
"other") and follow what it returns; write one HTML file at
`research-tree/build/units/formula-paper/page/formula-paper.html`; publish it privately with that `file_path`, title
"The formula paper: where it stands and what it would take", icon "chart". If you have no Artifact tool, leave the
file and say so in your return.

For the owner, read at about 1,870 px, light background, nothing dropped, plain professional words, numbers first:
1. First screen, sparse: the answer in four short lines with a handful of numbers: where the research stands; whether
   the formula held up under stress; what the remaining stages cost and who runs them; the first decision point.
2. Below: the stages C to F as a left-to-right pipeline of boxes, each with who runs it (here, or the teammate on her
   machine), its tokens, and its gate; then the two papers, their venues and dates.
3. Below that: what the stress found in a few lines; what the large-job count found; what is not known.
Every number says how it is known (measured, computed, estimated); an unknown is shown as unknown. No file paths, file
names, record ids, helper or unit names, branch names, session ids or money anywhere on the page (a hook refuses
them). Take the look from `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/page.template.html`, the
last page he saw on the formula.

## Rules

No model is called except the Artifact tool. No search, no download, no install, no commit. Write only the plan file,
COUNT-LARGE.md (step 0), the page file and the large-job directories of step 0. Each shell call under 240 s; no
polling.

Return in under 15 lines: the page's link; STRESS's answer in three lines; what the count found in two; the total
tokens of C to F and who carries them; anything not done.
