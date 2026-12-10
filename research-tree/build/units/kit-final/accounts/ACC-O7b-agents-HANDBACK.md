# Hand-back: reader O7b (agent systems), kit final design step 2

Account: `research-tree/build/units/kit-final/accounts/ACC-O7b-agents.md`

## Texts read (whole, first line to last, in order)

| id | key | file | lines | read | entries |
| :- | :- | :- | :- | :- | :- |
| X-296 | B15 (scheduled-tasks.md) | `research-runs\kit-arch-2026-12-01\B\cc-docs\scheduled-tasks.md` | 254 | 1-254 | 15 (O7b-1 to O7b-15) |
| X-289 | B15 (agent-view.md) | `research-runs\kit-arch-2026-12-01\B\cc-docs\agent-view.md` | 1145 | 1-1145 | 44 (O7b-16 to O7b-59) |

Both are Markdown; the file itself served as the plain copy (no pdftotext needed).

## Notes

- `FIELD-KIT-agents.md` (head read, 60 lines; searched for both keys and for agent view, scheduled task, /loop, cron,
  B15) holds nothing on either page, so all 59 entries are new.
- Sizes kept with their places: intervals, jitter table, caps (50 tasks a session, 25,000 bytes of loop.md, 8-character
  IDs, 800 characters or three lines of paste, four-character minimum prompt), timeouts (one-second scheduler poll, 15 s
  summary throttle, about ten seconds to background, about an hour idle stop, about a minute for a new supervisor, 48
  hours failed or stopped, about five minutes for shell-job output, two minutes and 45 s and ten s service waits), expiry
  (30 days, 7 days before v2.1.330) and every version floor the pages give.
- X-289's version history (l.1054-1145) is written as one entry (O7b-59), row by row with line places, because each row
  states a rule together with the failure it replaced.
- One inconsistency in the source, copied as found: scheduled-tasks.md links its expiry as `#seven-day-expiry` (l.245)
  under a "Recurring task expiry" heading that states 30 days (l.213).

## Not done

Nothing left undone. No judgment, comparison or design was written.

DONE O7b texts=2 entries=59
