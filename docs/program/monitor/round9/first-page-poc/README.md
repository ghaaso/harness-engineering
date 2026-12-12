# First page of the session tool: one proof-of-concept picture (2026-12-01)

The owner reviewed the tool's first page on 2026-12-01 (`research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md`, his words
unedited) and said "Yes, draw it" to one static picture from his real sessions before any build. This folder holds that
picture and its source. Nothing is built behind it: the tool is unchanged, the picture is not interactive.

## What is here

| File | What it is |
|---|---|
| `first-page.png` | The picture, 1870 x 1494, light. Shown to the owner at 20:03 local. |
| `page.html` | The page the picture is a screenshot of (made by `build.mjs`). |
| `measure.mjs` | Reads the session files and the desktop app's own session records (read-only) and writes `measured.json`. |
| `build.mjs` | Works out starters, take-overs and statuses by named rules; writes `facts.json` and `page.html`. |
| `measured.json` | The measurement the picture was drawn from, as read at 20:02 local. |
| `facts.json` | Every session with each statement the page makes about it, how it is known, and the record under it. |
| `data.json` | The tool's own data, saved from its server at 19:38 local. Used for the hooks block and to count what today's page draws. |

Rebuild: `node measure.mjs && node build.mjs`, then a headless Edge screenshot of `page.html` at `--window-size=1870,1494`
with its own profile folder. A rebuild reads the files as they are then, so the counts move with the day.

## What is recorded about who started a session (measured, not assumed)

Two independent records exist, and today they agree for every session another session started.

1. In the session's own file: a `derived-from` record. An entry with `via: "launch"` and `started` equal to the file's own
   id names the session that started it. Entries with another `started` are copied from the starter's history and are not
   this session's own. `via: "fork"` and `via: "clear"` name an earlier file of the same or of another session;
   `via: "compact"` is the same file continuing.
2. In the app's record of the session (`claude-code-sessions/**/local_<id>.json`): `spawnedFrom.sessionId` names the
   starting session, `cliSessionId` the session file, `createdAt` the start, `isArchived` and `archiveSetAtMs` the
   archiving, `postTurnSummary` the app's summary of the last turn (completed, review ready, or blocked with a step named).
3. A session he started has no launch record, and its first message carries `turnOrigin: "human"`.

One session can have two files: the app keeps one record, created when the first file began and now pointing at the
second, and the second file carries a fork or clear record from the first. Today's tool draws these as two sessions.

## Counts at 20:02 (49 sessions of today, in 53 files)

- Who started it: recorded 49 (5 by him, 44 by another session; both records agree for all 44; one of the 44 was started
  by a session of yesterday), worked out 0, not known 0.
- Took over from another: worked out 22 (18 name the session they follow in the title or first message; 4 say they are
  the successor of a job that one earlier session of the same starter had).
- Status: recorded 2 (archived), worked out 47, not known 0. Working 4, waits for him 4, quiet 4, finished 37, abandoned 0.
- Today's tool draws 7 boxes under him: 5 are sessions he started, 1 is a second file of one of them, 1 was started by
  yesterday's session.

## The rules the picture uses (all hypotheses: one day of data, none tested on another day)

- Starter: recorded or not known. No rule guesses a starter.
- Took over: the title or first message names the session it follows ("after X", "successor of X", "previous top X"); or
  the first message says "you are the successor of ..." and exactly one earlier session of the same starter fits the words.
- Status, first rule that applies: working (in a turn, last record under 16 min old); waits for him (last turn ended with
  a question or a step for him, no message from him since, nobody took the job over); quiet (turn over, sessions or
  helpers under it still work); finished (archived; or handed over; or the app's summary says completed; or its starter
  finished after it); quiet (stopped under 50 min ago); abandoned (the rest).
- The two numbers are computed from today's files: 16 min is above all but two of the 141 silences over a minute seen
  inside turns; 50 min is above 95 % of the 408 pauses between turns that were picked up again.
- Layers: every session he started is one box holding everything that came of it, with one small square per session
  inside. Opening shows what it started itself; each of those is again one box.

## Limits

- The app's record fields are read as found; they are not documented, and may change with the app.
- "Waits for him" rests on the app's summary of a session's last turn; where he has since answered in another session it
  is stale. The record it rests on is shown beside it so he can tell.
- The 22 take-overs were not each checked by reading the sessions; the rule sees only what the wording says.
- A session that carries on another's work without naming it (one case seen: a brief that says "the previous session"
  with no id) is drawn as started, not as a take-over.
- No session was abandoned and nothing was unknown today, so those two are shown in the key only.
- The hooks block is from the tool's data of 19:38; the sessions are from 20:02.

## Not drawn (a still picture cannot show it)

Dragging boxes with the lines following; keeping his place on the page when the view changes; History.

## Version 2 (2026-12-01, 20:15 local), after the owner rejected version 1

His words on version 1: it overburdens the person with information, the boxes are too big, it need not show counts of
helpers or a square per session, it looks like a report sheet and not like an interactive page, and the design skills
decided earlier were not used. Version 1 is kept as `first-page-v1-rejected.png` and `page-v1-rejected.html`.

Version 2 is `first-page.png` (1870 x 790), drawn by `draw.mjs` from the same `facts.json` (read at 20:02): seven small
boxes with a name and one status word, lines for who started whom, a dashed arrow for a take-over, one box shown opened,
one pop-up as the place where detail and proof live, one hooks block, a two-line key. No tables, rule lists or notes.

Skills: the decision on which design skill serves which case is in `docs/program/monitor/NEXT-ROUND-8.md`. For version 2
`ux-designer` was loaded and its core rules followed; `ui-ux-pro-max` was loaded but its look-up needs Python, which the
shell here lacks, so it was not searched; `web-design-guidelines` was not run; Impeccable's critique was not run because
it is set to run only when the owner calls it. Version 1 used none of them.

Not done: the decision is not in the record book in full (one later ruling names two skills) and no hook checks that
design work loads the skills or keeps a first screen sparse.

## Version 3 (2026-12-01, 20:22 local), after Impeccable was applied to version 2

The owner called Impeccable by name (it is set to run only when he does). Its critique rubric, its distill steps and its
quality floor were read and applied to version 2 by the designer itself, in one context. Version 2 is kept as
`first-page-v2-before-impeccable.png`; version 3 is `first-page.png` (1870 x 660), drawn by `draw.mjs`.

What the rubric found on version 2 (cognitive load checklist, 4 of 8 failed): the pop-up, the opened frame, the key and
the hooks block competed with the tree; six boxes of equal weight in one row; no hierarchy (the box that waits for him
did not stand out); six view controls at one decision point.

What changed: the box that waits for him has a full amber border and tint; finished boxes are muted; count badges and
dots are gone ("work inside" or "waits inside" in words where it applies); the state key is gone (each box says its
state); opened children are a plain second level with no frame; the view control is one switch, one step button and one
line of hint. From the quality floor: no bar down one side of a box, no hard offset shadow, no card inside a card, drawn
chevrons instead of text glyphs.

Not done: Impeccable's second assessment (its detector) and its two separate reviewers were not run. Its launcher may
download a program on first run, which needs the owner's word, and the session was at its token limit. No PRODUCT.md or
DESIGN.md exists in this repository, so no project context was loaded. Still open by the rubric: six boxes in one row is
above its four-per-group line; the three finished ones are muted, not folded, so that no name is hidden.
