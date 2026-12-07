# The session tool's repaired screens: pictures from the owner's real sessions (2026-12-08)

Step 2 of the order of repair in `research-tree/build/briefs/TOOL-REVIEW-2026-12-07.md`: static pictures of the screens,
for the owner's yes before any screen is built. Nothing here is the tool. No source code was changed and nothing is
interactive. Drawn by session tool-picture (kind design, Fable), alone, on 7 December 2026 from 21:58 to 22:15 UTC.

## What is here

| File | What it is |
|---|---|
| `shots/01-now.png` to `14-older.png` | The fourteen pictures. 1870 px wide and light, except `10-now-narrow.png` at 1000 px. 12 to 14 (one layer, every layer, older sessions) and the changes to 01, 02 and 08 follow his words of 8 December. |
| `OWNER-WORDS-2026-12-08.md` | His words on the pictures, unedited, and where the redraw stands. They outrank every file here. |
| `scan.mjs`, `scan.json` | A read of the head and tail of all 229 session files of this project, cut at the reading: who started each, its last record, its last report, its plan. Behind the older-sessions list and the loose find. |
| `screens/*.html` | The page each picture is a screenshot of (made by `draw.mjs`). |
| `data.json` | One reading of the installed tool's own data (`/data.json`), taken 2026-12-07 21:58:38 UTC (8 December 02:58:38 local). Every picture is drawn from this one reading. |
| `measure.mjs`, `measured.json` | Reads, read-only, what that data does not carry but the records hold: each session's reports and questions, its brief's token limit, its helper labels, the files it wrote, the hooks' logs of the 24 hours before the reading, the count of other project folders written in that time. Nothing after the reading is used. |
| `draw.mjs` | Draws the screens. Every statement goes through one of four helpers (recorded, worked out, not known, the session says) and is listed in `facts.json`. The build stops if a title, an app name or the away stretch does not match the records. |
| `facts.json` | The 237 statements the fourteen pictures make, each with how it is known and the record or rule under it: 129 recorded, 67 worked out, 18 not known, 23 a session's own words. |
| `IMPECCABLE-CRITIQUE.md` | The critique by Impeccable's rubric (26 of 40 before the repairs), the five priority issues and what was done about each. |
| `before-impeccable/`, `draw-before-impeccable.mjs` | The eleven pictures and the build script as they stood before that pass. |
| `OWNER-PAGE.html` | The one page shown to the owner: the eleven pictures, a line on each, and what is not known. Published at https://claude.ai/artifact/MuFq8qi5iFWcJGAR96eLap (private to him). |
| `shoot.mjs` | Real screenshots with headless Edge and its own profile folder: one pass reads the page's height, one takes the picture. |
| `HANDBACK.md` | What is drawn, from which reading, and what is not known. |

Rebuild: `node measure.mjs && node scan.mjs && node draw.mjs && node shoot.mjs`. `measure.mjs` reads the live session files but drops
every record later than the reading, so a rebuild gives the same pictures while those files keep their earlier lines.

## The screens and the jobs they are for

The jobs are the fourteen of the trial (`docs/program/session-tool-trial-2026-12-07/REPORT.md`); T and O are its
shortfalls and the outside review's findings.

| Picture | Screen | Jobs |
|---|---|---|
| 01 | Now, the opening screen: what needs him, then every session that works, stopped or reported, finished ones folded | 2, 7, 13; T1, T5, T7 |
| 02 | One coordinator and the sessions it started, with the reasons, the plan, its last report, tokens against the cap | 5, 7, 10; T8 |
| 03 | A waiting question with its own words, the report before it, the answers the session offered (as it stood Mon 7 Dec 19:22) | 2, 3, 4 |
| 04 | While you were away: what stopped, reported or went on, newest first, each report quoted | 1; T4 |
| 05 | One session: what it says it did, what it left, helpers by label, refused calls and what followed | 9, 12; T9, T11 |
| 06 | Refused calls grouped by reason, the hook's own words, what each session did next | 8; T6, T10 |
| 07 | Tokens per session and per tree against caps; the plan's meter | 10; T8 |
| 08 | Find: by title or by the name the app uses, with the scope written | 6; T2, T5 |
| 09 | Hand over: a list made from the records, no model | 14 |
| 10 | Now at 1000 px: the tree as an indented list | T12 |
| 11 | Stopping a session: what it stops and what stays | 11; T3 |

## The rules the pictures use (hypotheses: one reading, none tested on another day)

- Name: the session's own title, the kind of job taken off the front. No code. Find also matches the name the app uses.
- working: in a turn. stopped, no report: the last turn ended with no report after it, a plan step was in progress,
  nothing it started works. reported: its last turn ended with a report; the report's words are quoted, the tool does
  not judge whether the work is finished. new report: written while no message came from him in this project.
  asks you: a report or a question card carries a question and no answer follows.
- continued by: a later session of the same starter says in its brief it is the successor for the same material.
- A fold holds only sessions that reported and were seen or continued; nothing that works, asks or stopped is folded.
- Not known is drawn with a dashed question mark and never as a value or a line.

## What the method material changed (read before drawing)

`ux-designer` (its file and references 04, 05, 09, 14, 17, 18), the checklist of `web-design-guidelines`, and the two
tables of `ui-ux-pro-max` read directly. From them: an inbox with the real question in place of a count, and a
failure that stays until seen (notifications; table row 138); a badge only where something needs him; overview first,
detail on demand (dashboards); a tree whose narrow form is an indented list (chart rows 11 and 16); a bar against a
target for tokens (chart row 18); colour never the only sign (row 37); buttons that name what they do and a stop
dialog that names what is lost (writing; row 35); a trail of places for three levels (row 6).

The owner then called Impeccable in this session. Its critique and distill material was applied by the designer in
one context; what it found and changed is in `IMPECCABLE-CRITIQUE.md`. Its detector and its launcher were not run: the
launcher has no engine beside it and would download one.
