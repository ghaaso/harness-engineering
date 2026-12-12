# l2-triage-setup hand-back (step 2.4, cluster "did not run for missing set-up")

Source: l2-gate's L2-GATE-RESULT.md (C:/rust-work/units/l2-gate, build fba7fa23 + 728e877a), check bodies there,
the hook log of the main checkout, l1/l3 triage. Read only; nothing run but reads of logs and files.

One row: `rust-plan/l2-fix-protected-hash.json` (build-invariant Opus, 1.2 M, limit 1.6 M). Everything else is a run
step for the top, a pending change of his already approved, or his word.

| Id | Cause | Smallest step | Who |
|---|---|---|---|
| FM-02.hash | `checks/protected.sha256` was never written; FAILURE-MODES FM-02 names it, no PLAN step made it | write it at build's tip (format, list and the no-weakening check in the row) | check builder by the plan (step 0.4 kind): row l2-fix-protected-hash |
| FM-05.refuse | the body reads `ROOT/.claude/logs/migration-gate.jsonl`; ROOT is the gate's copy; the hook writes its log in the main checkout (settings name it). No run option or targets line exists | make the log readable at the copy's ROOT before the run (below). Then it still fails: build's `migration-gate.test.mjs` lacks the literal form `reset --hard` (it has `reset HEAD --hard`); the main checkout's uncommitted test change adds `git reset --hard` | top: commit that pending hook change (r58-0044's change) and fold it into build |
| FM-06.loop | same log | same. Then it fails on 1 helper: pv-view-2 ran `cargo clippy` twice (30 Nov 21:52, 21:53 UTC) after its FM-06 refusal of `cargo test` (21:50). r58-0044 keeps test and clippy series apart, so the hook rightly let it run; the body counts any cargo kind | top: judge whether r58-0044 covers the body change (count the refused kind only); a check body, so not my row |
| FM-07.class | same log | same; predicted to hold: 1 environment error (24 Nov 15:26 UTC), preflight passed after it (16:59 UTC), the copy's `.rs` dates are checkout dates | top (run set-up) |
| FM-27.count | same log; and `budgets.json firstCleanBuildMs` is absent (PLAN F6, step 1.1, never measured), so it fails even with the log | log as above; one timed clean release build of build's tip in an empty target folder, the figure into `checks/budgets.json` (69 `cargo build` runs are in the log) | top: a run (Sonnet), not a builder |
| C-034 | no **after** fixture: CHECKS.md 2.5 wants real files frozen with "now" just after midnight of a day after 24 Nov; `config.json` has no `after` | from the **main checkout** (makeMain reads ROOT's session folders and logs), in the minutes after local midnight: `node docs/program/monitor/round9/migration/checks/make-fixture.mjs --out C:/rust-work/fixtures/<stamp>-after --no-config` (without `--no-config` it overwrites `config.json`'s main fixture); then run the gate with `--fixture-after <that dir>` | top: a run step; needs a session awake at midnight (the PC sleeps after 15 idle minutes) |
| C-048, C-049 | Windows Sandbox is not installed (`WindowsSandbox.exe` absent); installer exists (4.69 MB) | none from us. Switching it on is an install, his word first (CHECKS.md F-10). F-10's fallback, a second Windows user account, is also a change to his PC and the body does not implement it | the owner |

## The hook log: why no run option, and the two ways
- `fm-more.mjs` fixes `LOG = ROOT/.claude/logs/migration-gate.jsonl`; every gate runs in a copy, so these four ids can
  never find the log. l1-triage and l3-triage met the same and left no step.
- Way 1, a run step: copy the main checkout's log into `<copy>/.claude/logs/` just before the run (the folder is ignored
  by git; the check filters to lines after BASE). The migration hook refuses a write to any `.claude/logs/migration-gate*`
  path from a migration caller, the top included (KINDS holds orchestrate), so it needs an owner record naming it.
- Way 2, structural: the body reads the log where the hook writes it (the main checkout, found by
  `git rev-parse --git-common-dir`). Same log, same pass rules, no check weakened, but a check body: outside this brief.
  The top chooses; Way 2 ends the fault for every later gate.

## Not tested
FM-05's hook test was not run (no suite runs); the FM-06 and FM-07 predictions come from reading the log with the
bodies' own filters, not from a run.
