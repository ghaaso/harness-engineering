Session 0609455f
Cap 25 M tokens

# The packet of test jobs in unseen code: state (stage 2 of KIT-PLAN-TO-THE-END-2026-12-11.md)

Deliverable: `research-tree/build/units/kit-jobs/PACKET.md` (last line DONE). Job folders outside every repository:
`C:/Users/User/Documents/projects/research-runs/kit-jobs/packet/`. Kind orchestrate, Opus, effort high. Started
2026-12-12. Brief: `research-tree/build/briefs/KIT-JOBS-PACKET-2026-12-12.md`.

## Where it stands

- 2026-12-12 (morning): read the plan sections 1 to 5, the cut brief section 1, SOURCES.md, OWN-PACE.md,
  MEASURED-INPUTS.md, ORCHESTRATION.md, the first packet's form and the timing run's scripts. Letters: SOURCES A
  (field-service app) is OWN-PACE's B; SOURCES B (inventory and accounts, Django) is OWN-PACE's C: both are the target
  "builds of two products".
- What each needs [observed, read-only]: B's test image (Python 3.13, the venv of B's lock of 6 November) and a
  PostgreSQL 17 image are on this PC: B needs nothing fetched. A's server image on this PC has the runtime packages but
  no pytest; A's web packages exist only as a Windows copy (native parts): A needs pytest and pytest-asyncio (about 1
  MB, PyPI) and its web lock's packages (about 210 MB installed, npm registry).
- 10:26 UTC: the approve question for those two downloads was open when this session's program ended; nothing was
  answered or fetched. The coordinating session (message after the restart): the owner is away; fetch nothing; do not
  open a question while he is away; prove B's judges, prepare A's jobs as far as they go and mark their judges "not
  proved: waits for the two downloads". The coordinator puts the question to him.

## The jobs (chosen by structure; private ids in the packet folder's KEY)

| job | repo | what | why, by structure |
|---|---|---|---|
| B-W3 | B | stretch of 20 main-line entries: six slices and follow-ups (supplier invoices, design pass, counting, payroll restriction, prototype removal, doctor overview, money-screen follow-up) | many separate slices, each adding new modules in one package; 49 file pieces, 48 standing alone: should pay |
| B-W2 | B | stretch of 20 entries before it: three slices (purchase requests, expenses and cash, stock issue) and their gates | three new modules tied to one posting kernel; 25 pieces, 23 alone: should pay, a second shape |
| B-F1 | B | one merged change: opening pay balances and pay-page findings (2 commits, 5 code files) | small single change: a plain session does it fast: should not pay |
| A-W8 | A | stretch of 20 squashed changes across server and web (job authorization, payment fixes, money integrity 1, web manager defects, self-host stack) | two trees that do not import each other, 30 pieces, 29 alone: should pay |
| A-T1 | A | one change: bill revisions, one bill writer, one money chain (server only, one service file carries most) | one tied piece around one service: should not pay |

## Running (started 2026-12-12 after the restart; meter read just before: weekly 82 % all models, reset 17 Dec 06:00 UTC)

Brief for all helpers: `research-runs/kit-jobs/packet/HELPER-BRIEF.md` (outside the repository: private ids).
Session's own tokens at the start of the wave: 5.4 M (count by the hooks).

| helper | kind, model | limit (expected) | output (in the packet folder) |
|---|---|---|---|
| B judges | run, Sonnet | 6 M (3.5) | `B-RESULTS.md`, B job folders' scripts, `proof/` |
| place counts | run, Sonnet | 3 M (1.5) | `count/COUNT.md` |
| requests, A folders, design documents in the base | build, Sonnet | 3 M (1.8) | `A-AND-REQUESTS.md`, `*/REQUEST.md`, `*/DESIGN-IN-BASE.md`, A folders |

Spent plus limits: 5.4 + 12 = 17.4 M of 25 M.

- ~12:00 UTC: requests, A folders and design lists done (`A-AND-REQUESTS.md`). Count: B-F1 (n 91, n_s 27) and A-T1
  (n 346, n_s 146) counted; B-W3, B-W2, A-W8 ran out of the 12 GB heap. The count helper was sent back (limit 2 M more)
  to restrict the diff to place-bearing files, prove it changes nothing on the two counted jobs, and recount.
  Meter 83 %. This window at 242 K (the hand-over line): a successor cannot be started from here (a child session
  cannot start sessions), so it goes on lean; everything needed to continue is in this file and the packet folder.
  To do after the helpers: B requests' test command set to the recipe's (`tools/jobs-table.sh`, rerun
  `tools/make-request.sh`); pass lines; PACKET.md.
- The owner approved the two downloads, relayed by the coordinating session with his answer verbatim (12 December
  2026): "Yes, fetch both" (to: "Approve stage 2's two downloads: 1 MB of Python test tools, 210 MB of your web app's
  packages?"). Exactly these two: pytest and pytest-asyncio with their small dependencies (pypi.org, about 1 MB) and
  the web lock's packages (registry.npmjs.org, about 210 MB installed), each once into a local image. A judge helper
  (run, Sonnet, limit 5 M, expected 3 M) builds the two images and proves A-W8 and A-T1; output `A-RESULTS.md`.
  Started after the meter read 84 %. The creep gate counted 15.4 M for the session with its helpers at that start:
  the cap of 25 M is close; if the helpers run to their limits it would pass it, so each is stopped at its limit and
  PACKET.md is written from what is in the files then.
- B judges proved (`B-RESULTS.md`): judge tests B-F1 21, B-W2 445, B-W3 710; known-failing 0 each; whole check at the
  end 290 s, 144 s, 436 s; one flaky test (random code containing "40") at B-W2 and B-W3 ends. B requests' test
  command set to the judge's pytest command and rebuilt. Waiting: the recount of the three large jobs, the A judges.
- A judges proved (`A-RESULTS.md`): A-W8 688 judge tests, check 170 s; A-T1 332, 208 s; images built with 1.9 MB and
  46 MB fetched. A job folders' "not proved" lines replaced. Recount done with a repaired copy of the rules step
  (n_s: B-W3 2,032, B-W2 1,039, A-W8 758). Leftover count folders of B's sources removed from kit-sandbox's work folder.
  Pass lines in `count/passlines.json`. PACKET.md written, ends DONE.
- **Ended at the cap: 25.0 M by kit-tokens.** Nothing committed (the coordinator commits). Not done: the chains
  (ring-or-chain) count on these jobs; the A recipe.md bodies still describe the first, unrun install steps (their
  judge line points at tools/a-lib.sh, which is what ran).

DONE Next when they end: pass lines from `passLine` (3, 12, 31 % and the
measured share) with B's measured check seconds; A's check seconds not measured; then PACKET.md.
