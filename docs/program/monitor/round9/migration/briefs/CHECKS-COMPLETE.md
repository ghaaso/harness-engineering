# Brief: write the floor checks that have no body yet (build-invariant, Opus, helper RCHK2)

token limit 21 M (expected about 14 M, basis r57-0173)

## Why
`docs/program/monitor/round9/migration/checks/` (built by RCHK, read its `README.md` first) runs every check of
`CHECKS.md` and `FAILURE-MODES.md`, but about 65 of them have no body yet: they fail with "check body not written: needs
..." (`todo(...)` in `fm.mjs`, `pageTodo(...)` in `run.mjs`). A failure is safe, but no builder can pass a level that
way, and the owner's order is that the floors are saved and enforced **before** development starts:
> taking all of those into consideration, saving that, creating a hook to so that these skills, information, and
> failure modes are enforced and avoided by the developer helpers, and then start the session for developments.
His (d) in `docs/program/monitor/round9/FEEDBACK-3.md`: a floor must never be passed by doing worse; doing better passes.

## Do
1. Write the body of every `todo` and `pageTodo` check, as CHECKS.md and FAILURE-MODES.md state its floor. Page checks
   drive the page the way `tool/src/shoot.mjs` does (headless Edge over the debugging port, 1870 x 1050, nothing
   installed); reuse `behaviour.mjs` and `lib.mjs`. Checks that need the Rust toolchain keep failing with "not installed"
   until it exists; that is correct. A check whose floor needs a baseline reads it from `checks/budgets.json` or the
   baseline file named in CHECKS.md and fails with "no baseline" when it is missing.
2. Write `make-fixture.mjs` (freeze a copy of the session files to `C:/rust-work/fixtures/<stamp>/` laid out as CHECKS.md
   2.5 says; nothing goes into the repository) and `--baseline` (run the page and data checks against today's tool with
   `--target today` on a fixture and write the baselines). Do not run `make-fixture.mjs` on the owner's real session
   files: the development does that, before level 1 (PLAN.md). Test both on a small made-up fixture in a temporary folder.
3. Prove each new body can fail: for each check, one made-up case that must fail (a page or file that breaks the floor)
   in `run.test.mjs` or a second test file; then run the tests once, and run every page check once with
   `--target today` and record which pass on today's tool (each should; a check that fails on today's tool has a wrong
   body or a wrong floor: fix the body; if the floor in CHECKS.md is wrong, do not change it, list it in the README).
4. Do not change `CHECKS.md`, `FAILURE-MODES.md`, `SRS.md`, `SKILLS.md` or `PLAN.md`, and never drop a check id.
   The migration gate hook (`.claude/hooks/migration-gate.mjs`, built just before you) may refuse writes it judges
   unsafe: follow it, and if it refuses a write you need, stop and say which and why in your reply.

## Rules
Write only under `docs/program/monitor/round9/migration/checks/`. Keep any one command under 150 s (the full page run
in parts with `--only`). Plain words. Call budget about 90 tool calls. Last, run
`node research-tree/build/tools/tokens-self.mjs "RCHK2"` and add it at the end of `checks/README.md`, with a short
section "Written by RCHK2": how many bodies, the test result, which pass on today's tool, which floors look wrong.
Final reply under 150 words: the same, and your token figure.
