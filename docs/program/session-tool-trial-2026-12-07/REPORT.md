# Trial of the session tool as a new operator — 2026-12-07

Trial session: tool-trial (Opus 5.5), started 2026-12-07 18:57 local time.

## Persona (locked before the first look)

A person who runs many Claude Code sessions at once on one project: coordinators that start child
sessions, helpers under them, gates (hooks) that refuse calls, token limits on the plan. Comfortable with
Claude Code and its desktop app; has never seen the session tool. Busy: comes back to the desk between
other things and wants to know in a minute what needs them. Looks at it on a second screen at about
1870 px wide. Has no access to the tool's source or design notes.

## The jobs (written before the first look; unchanged after)

1. **Come back after hours away.** What happened while I was gone: which sessions finished, which are still
   running, which stopped or failed, what is new since I last looked.
2. **See what needs me now.** Which sessions are waiting on me (a question, a permission, a plan to approve),
   ranked by how long they have waited or how much is blocked behind them.
3. **Read exactly what is asked.** For one waiting session, the question or permission itself, with enough
   context (what it was doing, what the options are) to answer without scrolling its whole transcript.
4. **Answer or steer one session.** Send an answer, a correction or a new instruction to one session, and see
   that it arrived and the session moved.
5. **Follow a coordinator and its children.** Who started whom, which children are running, waiting, done or
   failed, and what each child handed back to its parent.
6. **Find the right session by what it is doing.** Search or filter by task, name, folder, branch or state
   when there are dozens of sessions, without knowing internal ids.
7. **See why something stalled.** A session that has not moved: is it waiting on me, on a child, on a usage
   limit, hung on a long command, or dead.
8. **See why a call was refused.** A gate (hook) or a permission rule refused a tool call: which rule, what
   the session did next, whether it is stuck on it.
9. **Judge what finished and whether it is right.** For a finished session: what it claimed, what it actually
   changed (files, commit, PR), whether its checks passed, and where its deliverable is.
10. **Tokens and limits.** How much each session and each tree of sessions has spent, against what cap, and
    how close the account is to its usage limit and when it resets.
11. **Stop or pause something going wrong.** Find a runaway or looping session quickly and stop it, knowing
    what stopping will lose.
12. **Open the full session when needed.** Jump from the overview to the real session (transcript, diff,
    terminal) in the desktop app.
13. **See the day's whole picture.** How far along the overall work is: which parts are done, which are
    running, which have not started.
14. **Hand over to the next person.** Give someone else (or my future self) the state: what is running, what
    waits on whom, what was decided, what is next, without them reading every transcript.

(Anything added after the first look is marked "added later".)

## How the trial was run

- Method: the `ux-audit` skill, then `design-review`, both loaded before the first look. Walked the live program at
  http://127.0.0.1:7419/ in the browser pane, 18:58 to 19:05 on 2026-12-07, at 1870, 1440, 1024 and 800 px wide.
  Screenshots are in `shots/` (30 kept). The pane is 800 px wide, so wide views come back scaled down.
- The work on screen was real: this repository's sessions, my own (shown as TOTS) among them.
- The Claude Code side: I cannot click the desktop app. I used the tools that read its sidebar and sessions
  (`list_sessions`, `get_session`, `list_events`, `get_usage`, `search_session_transcripts`) and the public guide
  (https://code.claude.com/docs/en/desktop, read by a helper). Each job says which side I **operated** and which I
  **worked out**.
- Hands off: I never pressed Stop or Undo. I pressed "Open in the app" once, on my own session. I sent nothing to any
  session.
- Verdict under the skill's rules: **Fail** (High findings, and layout collapse at 1024 px). **Incomplete** on its own
  checklist too: no axe-core run, no performance capture, no stress battery (section 4).

## 1. The jobs, both ways

"Moves" are clicks, keys or looks. P = the program, CC = Claude Code's desktop app without the program.

| # | Job | In the program (operated) | Claude Code alone | Easier |
|---|-----|---------------------------|-------------------|--------|
| 1 | Come back after hours away | **Not done.** History (1 click) shows a 12-day strip of "you away 43 h 06 min" and "no record read for 69 h 53 min" bars, and three session boxes (shot 08). Nothing lists what finished, failed or changed while I was away. The slider is labelled "History of Mon 7 Dec" but runs back to 26 Nov. At 26 Nov it showed an empty tree (shot 24). Play at 10× moved the clock 1 minute in 5 seconds, so a day takes 2.4 hours. 6+ moves. | **Partly** (worked out). The sidebar marks each row unread, failed, working or needs input. One `list_sessions` read gave the state of 40 sessions in both projects, and the OS notifies when a session finishes. No "since you left" summary. About 1 look, plus 1 click per unread session. | CC |
| 2 | See what needs me now | **Done for this repository, untested in practice.** "0 sessions wait for you" sits in the header, 0 moves (shot 01). It matched the app (no session in needs input). With nothing waiting, I could not see what it shows when something is. | **Done** (worked out). The needs-input mark on sidebar rows, 1 look. It covers every project. | Even (P blind to other folders) |
| 3 | Read exactly what is asked | **Not tried:** nothing was waiting. I found no place in the program that shows a question or a permission. | **Done** (worked out from the guide): open the session and the card is in it, 1 click. | CC |
| 4 | Answer or steer a session | **Not done.** No message box anywhere. "Open in the app" answered "Opening TOTS in the app is not connected yet: the page has no way into the app." (shot 20). | **Done** (worked out): click the session, type, send. 2 moves. | CC |
| 5 | Follow a coordinator and its children | **Mostly done.** Click the coordinator (1 move): its children appear to its right, each with its current task step and helper dots (shot 30, "Write the lost inventory from the record", "3 helpers"). Children are hidden until the parent is opened (see shortfall 1). Helpers show only kind and model ("collect · sonnet"), they cannot be clicked, and their labels are missing (shot 15). No child's hand-back is shown. 1–3 moves. | **Partly** (worked out). The sidebar nests children under their starter. What each child is doing or handed back needs opening it (1 click each, then reading). | P |
| 6 | Find a session by what it does | **Partly.** Jump (`/`) finds by title: "genetics" found GAST (shot 13). The app's short name "redo-fetch" found nothing (shot 12). "FYP", a working session in another folder, found nothing (shot 11). 2–3 moves. | **Partly** (worked out). The sidebar shows titles; the guide describes group and sort but no text search; Claude can search transcripts on request. | Even |
| 7 | See why something stalled | **Partly.** Words like "quiet 12 min", "working" and "finished", with helper dots (shot 30). Nothing says whether a session waits on me, on a child, on a limit, or is hung. GASW said "quiet 12 min" while the app called it working (background helpers). 1–2 moves. | **Partly** (worked out). The row mark, then open the session and read its last turns (`list_events`, 1 call, showed HAVD idle, planning to ask for a cap later). 2 moves. | CC (it has the words) |
| 8 | See why a call was refused | **Done, the program's best job.** Hooks row → the session's chip under "refused" → a side panel with the hook's own message ("tier hook: start the description with the kind of job…"), the times and the label of each refused start (shot 10). It caught my own refusals within seconds (shot 22). Clicking near the chip instead opens 333 lines of the hook's source (shot 23). It does not say what the session did next. 2–3 moves. | **Partly** (worked out). The refusal is only inside each session's transcript. One transcript search found five sessions with the same refusal; in the app that means opening each and scrolling. 2+ moves per session. | P |
| 9 | Judge what finished and whether it is right | **Not done.** "finished" plus a box (MBPS, shot 19). No deliverable, files changed, commit, PR or check result. The files view said "TOTS has used no file yet" after I had written this report (shot 21). | **Done** (worked out from the guide): the Changes card with diff and PR and CI status, and the transcript. 2–3 moves. | CC |
| 10 | Tokens and limits | **Not done.** No token, cost or limit figure anywhere. | **Partly** (operated `get_usage`): 5-hour 60 %, weekly 58 %, reset times; context per live session. No tokens per session or per tree. 1–2 moves. | CC |
| 11 | Stop something going wrong | **Not tried** (not allowed). Stop sits beside every opened box, next to an "Open in the app" button that is not connected, so I could not tell whether Stop works. Nothing points to a runaway: no time, tokens or loop sign. | **Done** (worked out): Esc or the stop button in the session. 2 moves. | CC |
| 12 | Open the full session | **Not done** (shot 20). | It *is* the app: 1 click. | CC |
| 13 | The day's whole picture | **Not done.** Three boxes; no progress, no count of running, done or failed sessions (shot 19). | **Not done** (worked out): the sidebar is a list with no progress either. | Neither |
| 14 | Hand over to the next person | **Not done.** The address keeps the view (`#page=now&level=2&open=TOTS`), but only on this PC, and there is no summary. | **Not done** (worked out): only the sessions' own reports. | Neither |

Count: the program did 2 jobs better (5 and 8), about even on 2 (2 and 6), and worse on 8. Neither side did 2 (13 and 14).

## 2. Where the program falls short or is harder than Claude Code alone

Worst first, by what it costs the person.

1. **The first screen hides the work that is running.** *Screen:* Now, "All sessions" (shots 01, 19). *Observed:*
   three boxes reading "finished", "quiet" and "quiet", while four sessions were working (GAST, GASW, GAS2 and my own).
   They appear only after opening their parent, or as four-letter chips inside hook boxes. *Expected:* a page called
   "All sessions" shows every session that is working, waiting or failed, without opening anything.
2. **It sees one repository only, and does not say so.** *Screen:* Jump, typing "FYP" (shot 11). *Observed:* a
   working session in another folder ("FYP Cure documentation consolidation") and an orchestrator in another folder
   with 30+ children, mostly unread, do not exist here. The header still says "0 sessions wait for you". *Expected:*
   every session the app has, or the scope written on the screen.
3. **Nothing on it can be acted on.** *Screen:* any opened box (shot 20). *Observed:* no answer box. "Open in the app"
   reports it is "not connected yet". Stop is offered beside it with no word on what it does or loses, and its
   accessible name is "op:stop". *Expected:* a way from the overview into the session; buttons that do not work
   hidden; Stop saying what it stops.
4. **Coming back gives a timeline of absences, not news.** *Screen:* History (shots 08, 24). *Observed:* bars of
   "you away" and "no record read for …", a 12-day slider labelled with one day, and replay at 10× or 60×.
   *Expected:* a short list of what finished, failed, was refused or started since I last looked, newest first.
5. **Sessions are named by four-letter codes.** *Screen:* hook chips, alerts and box headers (shots 09, 27).
   *Observed:* STRM, TOTS, GAST, GASW, GAS2, HAVD, MBPS, SC. The app calls the same sessions by title or by names
   such as "redo-fetch-fields", and Jump does not find those names. *Expected:* the session's title or the app's name,
   the same everywhere.
6. **Failure alerts are fleeting, late and disagree with each other.** *Screen:* the header alert and the Hooks box
   (shots 19, 25, 26, 27, 28). *Observed:* "Tier hook failed on SC" showed and was gone within seconds. History showed
   "Owner report failed on STRM, GAST" while the Now box said "0 failed". Six failures logged 18:51–18:53 first showed
   as "6 failed" at about 19:04, though the footer promises "a hook call shows within a second". The failure panel says
   "No record of it was found in the hook's log or the session's transcript". SC turns out to be a "Side chat".
   *Expected:* an alert that stays until seen, one count everywhere, shown when it happens.
7. **The status words do not answer "does it need me".** *Screen:* box headers (shots 14, 30). *Observed:* "quiet 12
   min" for a session the app calls working (its helpers run); "quiet" for a coordinator that finished its turn and
   whose reply is unread in the app. "work inside" is a link. "Agree the cap with the owner" is the coordinator's
   next step, and reads as if it waits on me while the header says 0 wait. *Expected:* a word for each state that
   matters to me: needs you, working, done and unread, failed, stalled.
8. **No tokens, cost or limits.** Nowhere in the program. The app's usage ring at least shows the plan limits.
9. **Helpers are anonymous.** *Screen:* Helpers of GAST (shot 15). *Observed:* four chips "collect · sonnet",
   nothing to click, though the hook's log holds their labels ("Collect cell biology texts"). *Expected:* each helper's
   label, and running or done.
10. **Refusal detail is good, but hard to hit and incomplete.** *Screen:* the hooks row (shots 10, 23). *Observed:*
    the chip opens the refusal; the box around it opens the hook's source code. "4 times so far" listed three
    entries. Nothing says whether the session got past the refusal. *Expected:* the refusal on any click, and the
    session's next move.
11. **The files view is wrong or opaque.** *Screen:* "Narrower → Its files" (shots 16, 17, 21). *Observed:* "TOTS has
    used no file yet" after I had written the report with the Write tool. GAST's files appear as groups ("Briefs
    build/briefs/*.md", "names 33 files · 6 name it"). Clicking inside an opened box drops into this view
    unasked. *Expected:* the files the session wrote, by name.
12. **The layout breaks below about 1400 px and while moving.** *Shots 04, 06, 26, 29.* At 1024 px the third session
    box is cut off on the right; at 800 px the tree runs off the screen. Under STRM the line "5 helpers finished" is
    printed on top of "work inside". For a second or two after each click, boxes overlap, an empty box appears, and
    tree lines end in nothing. The side panel covers the hooks at 1024 px.
13. **The way around is its own vocabulary.** *Header.* "Narrower to Hooks / One session / Its files / is the
    narrowest" changes with the level. "All sessions | Hooks" is a pair of views that flips as you go narrower.
    Escape goes wider. A green "✓ +8" badge counts something unnamed. The key "recorded / worked out / not known" is
    explained nowhere else.
14. **Keyboard.** After eight presses of Tab, focus was still on the page body: the boxes cannot be reached by
    keyboard. "?" did nothing. Escape and "/" work.
15. **Small things.** The header clock lagged the hook reading by a minute (19:03 against "read 19:04"). The hooks
    row shows hook names (Window ceiling, Creep gate, Owner report) that a new user cannot place.

## 3. What it gives that Claude Code alone does not

- **Hook decisions across all sessions in one place**, each with the hook's own reason and the refused start's label,
  live within seconds for refusals (shots 10, 22). In the app these are buried in each transcript.
- **A coordinator's children side by side with their current task step and running helpers** (shot 30). The app
  nests them, but shows no step and no helper count without opening each one.
- **A single "sessions wait for you" count** in the header (this repository only).
- **Helpers per session**, kind and model, running or finished; the app's tasks pane shows these only for the session
  that is open.

## 4. What I did not try, and why

- Answering, or reading a waiting question: no session was waiting, and I may not answer others' sessions.
- Stop and Undo: forbidden. Undo never appeared.
- "Open in the app" in the program's own window (`session-tool.exe`); I pressed it only in the browser page.
- The skill's axe-core accessibility run (needs a script fetched from a CDN, not allowed), the performance capture,
  and the eleven-scenario stress battery (the brief cuts it first; tokens). The skill's self-critique sub-agent was
  also skipped (CLAUDE.md rule 8 and tokens); I pruned duplicates myself.
- `design-review` was loaded; its visual points are folded into shortfalls 12–15 rather than a separate file, since
  the brief allows writing only here.
- Phase 7 (fixing): excluded by the brief.
- The Claude Code side was worked out from tool reads and the public guide, not clicked; the move counts there are
  estimates.

Console: 0 errors and 0 warnings in the reads taken. Network: every request answered 200.
