# What is left to build (1 December 2026, evening)

Compiled by one session on the owner's request of 2026-12-01 ("dont remember what else is left to build for this harness
engineering thing so investigate that too and get back to me"). Read from the files, git and the app's session list
on 2026-12-01 about 18:30-19:15 UTC, not from memory. The page shown to the owner is `what-is-left-2026-12-01.html`
beside this file, published as a private Artifact: https://claude.ai/artifact/XSn1A7md2Aq8g8CMoCTXmk (version 1). Marks: [observed] seen today in files, git, GitHub or the app; [record] as a record or state file
says, not re-checked; [reading] my conclusion from the files named.

## The answer

The B+ tree (the research tree) is next, and it is closer than it looks: its pilot was fully set up on 24 November and
never started, because the owner put the improvement round first (r57-0076). Before it runs: its research brief has to
follow the research rules of 25 November, then his go and cap, then the safety task on and the Fable coordinator
opened. Besides it, the large unbuilt pieces are kit v2 (the partner's to build), the owner's half of the file-finding
pipeline, and the kit v1 and session tool leftovers. Today's records and several hooks are not committed.

## 1. Running now

| What | State | How known |
|---|---|---|
| Session tool, first page (picture version 3, approved) | Being built in Rust; cap 284 M (fp1-0012), target 2 to 3 hours (fp1-0013); session "orchestrate: first-page build, the last waves" running | [observed] app session list; `research-tree/build/FIRST-PAGE-BUILD-STATE.md`; landing commits `fp-*` on `build` |
| Partner: data pipeline for the file-finding model | Branch `work/2026-12-01-data-model` pushed today, two commits: git-only store, loader, checks, counts, the old D4 extractor comparison; "Decision 1 regression check on the six local repositories: PASS" (her commit message). No pull request yet | [observed] GitHub compare against `main`; her `work/data-model/README.md` |
| Library fill from the Stack Overflow folder | Not found: not in this checkout, not on any branch here, not on GitHub, not in the journal. Only five old files mention Stack Overflow. State unknown | [observed] repository search, `git ls-remote`, open pull requests |
| "Knowledge store pipeline" | The only pipeline of the partner's that is visible is the data pipeline above (a git-only store). If that is the one meant, its first check passed. The older knowledge-store design (FixFlow, v1.3.1, 2026-11-03) has no build anywhere | [observed]; [reading] |
| Session "ML model setup and pipeline handoff" | Running since 18:32 UTC, Opus, max effort; not read | [observed] app |

## 2. Next: the B+ tree pilot

- What exists: the tree's control scripts (`research-tree/tcb/`), thirteen fixes built, suite 1,037 pass (r57-0172),
  model-checked; all of it is on `bilal/build` (commits 96bc34cc and 17be051d are ancestors) [observed]. Never run for
  real. Not on `main`.
- Prepared on 2026-11-24 in `C:/Users/User/Documents/projects/research-runs/pilot-2026-11` [observed]: field f9
  (self-correction against outside checks), 12 questions, 18 approaches, protocol frozen, analysis plan (r57-0068);
  user-level deny rules (r57-0069); the dead-man task imported, **state Disabled** (Task Scheduler today); first
  coordinator record written (`owner/init-out.json`, 13:35); scripts copied from build 2662bb99 (r57-0075). Queue,
  store, sealed, review-in and wt are empty: **the pilot never started**.
- Why it stopped: the owner rejected the card run's "plain counting is enough" and put the improvement round before the
  pilot (r57-0076, r57-0077). The work then moved to the file-finding model (25-30 Nov) and the kit (1 Dec).
- The scripts have not changed since the pilot's copy: `git diff 2662bb99 bilal/build -- research-tree/tcb` is empty
  [observed]. No re-copy is needed.
- Before it starts:
  1. **The research brief predates rule 9** (`docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`: mechanisms, teaching
     material before papers, no "X beat Y"). Neither protocol v2 nor the pilot's `plan/protocols/f9.json` mentions
     teaching material or mechanisms [observed by word search; the files were not read in full]. As prepared, the
     pilot would test a way of researching that the owner has since ruled against [reading]. Bring the brief in line
     first.
  2. His go and cap again: the go of r57-0075 and the caps of r57-0064/r57-0073 and the meter line of r57-0070 were for
     the week to 2026-11-30. Sized at 418 M expected, 593 M limit (r57-0419) [record]. Meter today: all models 46 %,
     Fable 44 %, reset 2026-12-07 12:00 UTC [observed].
  3. His acts: switch the dead-man task on; open the coordinator on Fable in the run folder with the start line.
- After it: one repair round on the end-of-build list (r57-0518, r57-0521, r57-0522: an idle child the coordinator
  cannot answer, no continue act, unchecked merges and `commit -n`, no hook timeouts, lane races; and 1,063 tracked
  evidence files in no manifest) sized from what the pilot finds (TRACK-PLAN section 3.8). Then the tree's code can be
  promoted to `main`.

## 3. Designed, not built

| What | Left | How known |
|---|---|---|
| Harness kit v2 | Handed to the partner to build and test; nothing built. Build order = test order (ARCHITECTURE section 10): 1. a worker started from a loaded prefix against a cold one and a long-lived one, at one site; 2. small workers along one site; 3. planning by levels on real jobs; 4. paired runs against stock Claude Code on his repositories and three others. Needs from nothing: the code map, the site record and loader, the ledger, the dispatcher, the sorter, registration, the gates (section 16) | [observed] `harness-kit-v2/` |
| File-finding model, his half | The index, six candidate channels, the learned ranker, the reader, the cut by cost, the hooks, the training and evaluation package; then the partner's first counts and the 30-repository pilot of the data; then one eight-hour block on the three rented RTX PRO 6000 cards, pipeline against graph models against plain baselines on unseen repositories. Nothing passed by him, nothing trained | [observed] `docs/program/hypotheses/one-model/WHERE-IT-STANDS-2026-12-01.md` |
| Kit v1 leftovers | This PC's `.claude/settings.json` still wires the JavaScript hooks, not the Rust programs; the effort check is not built; the kit has never run in a live session or on macOS (r58-0500 items 3, 4, 5). Item 1 is fixed (`tier-hook.mjs` line 69 uses `Object.hasOwn`), item 2 by r58-0044, item 6 by the Rust-only round (r58-0112) | [observed] settings, hook; [record] |
| Session tool after the Rust move | All three levels ran in full on 2026-12-01; none passes every check (95 of 99, 92 of 96, 55 of 56); five listed, not repaired: live-view delay (hook logs read every 100 ms against today's slowest 7 ms), arrow count, panes, start time, smoothness; nothing committed on `bilal/rust-move` | [record] `research-tree/build/RUST-TOP-STATE.md` end |

## 4. Older open items, none started, each waiting on his word

- The measurements that set the numbers of decision rule v2 (Q01 to Q37; seven are counts on disk) (r57-0516).
- The facts about the usage windows: whether a Fable unit moves the all-models meter, whether an unspent window is lost
  at its reset (r57-0514).
- Parallel work inside the tree, node by node (r57-0505).
- The stronger quality check on the 10 committed fix-created defects (track plan step 6, about 60 M, cap 122 M); not in
  the approval of r57-0064.
- Graph grounding against invented code names (track plan step 12), only if a scan shows the sessions invent them.
- The sixth kit auditor (the learning bank and the method), not started; overtaken by the v2 compile [reading].
- Parked by him: a graph transformer for a long-lived worker's context, to be tested after the kit runs; the 24 GB
  university card, not known (r57-0189).

## 5. Housekeeping

- Not committed [observed, git status at session start]: `library/journal/2026-11-30/` and `2026-12-01/` (today's
  records), `.claude/hooks/design-gate.mjs`, `floor-gate.mjs`, `unit-gate.mjs` with their tests, the kit's hypothesis
  files under `docs/program/hypotheses/`, many state files under `research-tree/build/`.
- Open pull requests [observed]: 9 (the working line), 6 (the kit's parallel work), 3 (the partner's board checker,
  open since 2026-11-20).
- The record book's front page (`library/INDEX.md`, version 1.4) still names r57-0533 (the plan of 24 November) as
  next and lists nothing after 25 November.

## Not read

The pilot's protocol and the tree protocol were searched by word, not read. The running sessions' conversations were not
read. The partner's code was not run. The Stack Overflow fill was looked for by name only.
