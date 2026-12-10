# Kit v3 build: blockers (overnight, 9–10 Dec 2026)

Each entry: what could not be done, the exact reason, what was done instead. Kept by the user's instruction: "If it
still fails, log the exact error in `BLOCKERS.md`, revert that specific change so the codebase stays clean, and move
on to the next task."

## B1. Stage 3-P3 (platform fact 3, and how late the meter reads) not measured

- **What section 11 asks:** "What output weighs against input on the meter, and the five-hour meter: one known
  workload alone, the meter read before and after."
- **Why it could not be done:** the account was never alone. Two other sessions worked all night on the same
  account (the context-tree build and the data-contract corpus build; `~/work-bilal/NOW.md`, 22:16 and 22:17), and
  this session's own turns also count on the same meter. The meter reads in whole hundredths
  (`rate_limit_event`), so another session's work cannot be told apart from the known workload.
- **Instead:** the design's own weights (section 3) are used wherever a weight is needed (D122's cascade, the
  floors). The facts file says so.
- **To do it later:** run `kit3 probe` fact 3 on a night when nothing else uses the account.
