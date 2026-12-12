# Brief: the plan for building the session tool's first page (2026-12-01, late evening)

analyse: write the build's plan, plan only. Kind analyse, model Opus.
token limit 5 M (expected about 3 M, basis r57-0188: the migration's own plan writer, 22 calls, 2.06 M, window 197 K;
this round's helpers ran 1.4 to 1.9 times their expected figures). Call budget: about 40 tool calls; stop and write what
you have at 40.
Skills table: fp1-0003 (the build's skills are ux-audit, then design-review, once, after the build).
Design case: picture
(This line holds for the plan. The build itself, which you plan, will run as "Design case: build".)

## The owner's words outrank this brief and every file
Read both in full first, and keep to them unedited:
- `docs/program/monitor/round9/first-page-poc/OWNER-WORDS-2026-12-01-EVENING.md`
- `research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md` (his ten points; point 10, truth, outranks the rest)

## What is approved and what was found on it
- The approved picture, repaired on truth only: `docs/program/monitor/round9/first-page-poc/first-page.png`, its page
  `page.html`, the drawing script `draw.mjs`, its facts `facts.json`, and `README.md` there (what is recorded about who
  started a session, the status rules, what was not done). Look at the PNG with the Read tool.
- `docs/program/monitor/round9/first-page-poc/SKILLS-RUN.md`: four truth repairs (B1 to B4) and 23 findings for the build;
  its section "Not repaired" gives the build-first order (N15 narrow pane first, then N18, N10/N21, N5, N11 to N14, N2, N6/N9).
- Impeccable's critique runs in parallel and writes `IMPECCABLE-RUN.md` in the same folder. If it exists when you write
  section (a), fold its build items in; if not, leave one line "Impeccable's build items: added when its run ends".

## What the build changes, and its rules
The Rust tool: `docs/program/monitor/round9/rust/` (large: locate with Grep, read only the places you cite; never read
`app/src-tauri/front/index.html` whole, 395 KB). Its checks: `docs/program/monitor/round9/migration/checks/` (`run.mjs`).
Read these in full, they bind the plan:
- `docs/program/monitor/round9/migration/SRS.md` (section 10: only the owner's "approve:" changes it)
- `docs/program/monitor/round9/migration/FAILURE-MODES.md`
- `docs/program/monitor/round9/migration/PLAN.md` (the skills it gives each kind of step, the skill keys, and its token bases;
  `SKILLS.md` only where PLAN.md points)

## Write one file: `research-tree/build/FIRST-PAGE-ORCH.md`
Nothing else is written, built, installed or run beyond reading and `node ... --help`-style look-ups.
(a) Each of his ten points mapped to the places in `rust/` it changes, file and function: truth as a type (recorded,
    worked out, not known, so code treating not known as a value does not compile); the starter read from both records;
    second files of one session merged; the five status words by named rules; layers (one box per session he started,
    opened one level at a time); the one view control; the hooks block; dragged boxes with placement kept; his place kept
    when the view changes; History with the same boxes. Then the build-first findings of SKILLS-RUN.md, in its order.
(b) The SRS requirements the picture changes, each with its proposed new text as an "approve: ..." line; and the baselines
    that freeze today's layout, each named, and how it is remade.
(c) Units: files, kind, model (tier routes, `.claude/hooks/tier-routes.json`), the skills each reads (by PLAN.md's keys and
    the table fp1-0003), token limit, expected figure with a measured basis (record id), and the checks each must pass:
    `checks/run.mjs` at its level; planted cases that fail if anything not known is drawn as fact (parent not known, parent
    hidden, parent guessed, status not known; and every statement the page makes listed with the record under it); the
    failure-mode checks that apply. Then, once after the build: ux-audit, then design-review (Design case: build).
    Order the units by dependency; say which can run side by side and why (files they share).
(d) The build's cap, computed from the units' limits and measured bases (r57-0173: Opus builder units ran a median 32.3 M
    against 11.7 M planned; set limits from measured figures, not from hopes), with the arithmetic shown.
(e) What the plan does not cover, plainly.
Plain words, short. Every figure says whether it is measured, computed or a guess. No design questions to the owner: a
mechanism comes from the record, a parameter is computed, a missing fact is named as one to measure.

## At the end
Last line of the file: `Done: <one line>`. Reply with that line and your call count.
