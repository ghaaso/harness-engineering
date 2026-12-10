# Group new: running unattended

3 blocks, from: S4a

### S4a-34. Questions and permissions answered by a program in a person's place
- From: `ACC-P42`: P42-19 (`E\hooks-guide.md`:424-466). `ACC-O7a`: O7a-43 (H:2064-2083), O7a-47 (H:2146-2180), O7a-49
  (H:2238-2280), O7a-50 (H:2282-2348), O7a-56 (H:2588-2642), O7a-T7 (H:3802-3996), O7a-T8 (H:3998-4074). `ACC-P43`:
  P43-20 (`E\plugins_mods_events.md`:157-196).
- In the field: a permission hook that returns `allow` "answers the request on your behalf"; "Keep the matcher as
  narrow as possible. Matching on `.*` or leaving the matcher empty would auto-approve every tool permission
  prompt" (P42-19). It "can't approve what a deny rule refuses"; it can add rules or set a mode for the session
  (O7a-50). In a `-p` run with no permission host, "A call that would prompt you is denied there unless something
  approves it" (O7a-49) [account]. The two tools that need a person (a question of one to four choices; leaving
  plan mode) are satisfied by a pre-tool hook that returns leave together with the answer in the rewritten input:
  "Returning `"allow"` alone is not sufficient"; a tool an outside server marks as needing interaction cannot be
  passed this way, "because Claude Code can't confirm the hook collected the interaction" (H:2148-2180) [opened]. A
  server's request for input can be answered, declined or cancelled by a hook, and a hook on the person's own
  answer can replace it, a decline included (O7a-T7, O7a-T8) [opened]. In a mod a question to the user holds a tool
  call, refuses by default, and is rejected at once in a `-p` run (P43-20). After a denial by the classifier a
  retry can be suggested, not granted (O7a-56).
- In the kit: every stop of the platform that waits for a person is a stop of the pipeline when none is there (the
  record's K4: the first class of slack is "waits written into the control logic itself").
- Law carried: each stop shaped for a person has an answer a program can give, with a stated bound: a deny rule and
  a tool marked as needing interaction cannot be answered by a program; the rest can, and how much is answered is
  the matcher's width (an empty one answers everything).
- Condition carried: a question the model asks, answered by a program, is answered by a rule; what the rule is
  belongs to the kit.
- Size carried: one to four questions; about six seconds before the platform's own notice of a waiting prompt.
- Group: new: running unattended.
- Competes with, depends on: S4a-26 (the order in which these answers are asked for); S4a-35.
- Opened: H:2146-2180, 3802-4074.

### S4a-35. A run with no terminal: how it starts, what it trusts, how it is paused at a tool call and taken up again
- From: `ACC-O7a`: O7a-48 (H:2182-2236), O7a-29 (H:1350-1393), O7a-31 (H:1447-1484), O7a-28 (H:1287-1348), O7a-T13
  (H:4371-4396). `ACC-P43`: P43-43 (`E\plugins_mods_overview.md`:183-198). `ACC-P42`: P42-31 (`E\hooks-guide.md`:948-963).
- In the field: in a `-p` run and an Agent SDK session hooks run and nothing is drawn; in a Desktop session under
  WSL no plugin runs at all (P43-43) [account]. "`-p` or SDK session: Claude Code never shows the dialog and treats
  the folder as trusted, so hooks committed in a repository's `.claude/settings.json` run in a folder you've never
  trusted" (H:4384) [opened]. A session-start hook can give "the first user message of the session", which "becomes
  the first turn even if you pass no prompt" (O7a-29). A one-time preparation event fires only on explicit flags
  and cannot block, so "a plugin that needs a dependency installed can't rely on Setup alone" (O7a-31). At a
  session's start only command and MCP-tool hooks run; "keep these hooks fast"; "Claude's first response still
  waits for the hooks to finish" (H:1291-1303) [opened]. **The pause:** `defer` is honoured "only in non-interactive
  mode with the `-p` flag, and only when Claude makes a single tool call in the turn". "The tool doesn't execute.
  The turn ends with a result carrying `stop_reason: "tool_deferred"`, and the pending tool call stays in the
  transcript"; the caller resumes with `claude -p --resume <session-id>` and the same hook fires again. "There is
  no timeout or retry limit. The session stays on disk until the `cleanupPeriodDays` retention sweep deletes it,
  after 30 days by default." A resumed run does not get its stored permission mode back (H:2186-2223) [opened].
- In the kit: the session-kind worker that a program starts (a helper, a child session). Group 8 (a worker's state
  kept outside it, so that another process can take the work up) and group 2 (preparation done before the start).
- Law carried: a headless worker can be stopped at one tool call with its whole state on disk, for any time up to
  the retention period, and continued by any process that knows its id. This is the platform's own form of the
  record's "any worker may be lost at any time and the work goes on", for a pause that is planned. The price is at
  the resume: the conversation is sent again, and after T_L it is written again (S4a-3) [mine].
- Condition carried: a single tool call in the turn; headless only. A `-p` run inside a repository runs that
  repository's committed hooks with no question asked.
- Size carried: 30 days; no limit on the number of resumes.
- Group: new: running unattended.
- Competes with, depends on: S4a-1 (a request with nothing to pause); S4a-11 (what else outlasts the pause).
- Opened: H:2182-2236, 1287-1309, 4379-4386.

### S4a-43. Telling the owner without spending the model's tokens
- From: `ACC-P42`: P42-80 (`E\plugins_mods_api.md`:215-261). `ACC-P43`: P43-31 (`E\plugins_mods_interface.md`:355-397),
  P43-36 (:1188-1247). `ACC-O7a`: O7a-24 (H:1088-1124).
- In the field: four calls of a mod, each to a different place: a status line "kept until changed"; a toast; a dim
  line in the transcript that "Claude doesn't read"; a notification, which answers whether it was sent and, if not,
  why (`no-surface`: no terminal, as in a `-p` run, the SDK, the desktop app, a cloud session). "`isSent: true`
  means it was sent, not that the user saw it" (P42-80). A placed row "stays at that spot as the conversation goes
  on, and Claude doesn't see it"; it is gone after a rewind, a resume, and outside full-screen rendering a
  compaction (P43-31). A drawing is a snapshot made again when asked; "Calls that come faster than the limit are
  coalesced into one redraw ... the latest value shows and the values in between don't" (P43-36) [account]. From a
  settings hook, `systemMessage` is a "Warning message shown to the user" (H:1115) [opened].
- In the kit: this repository's rules that a session never waits silently on a limit and that the owner is shown
  results [record: CLAUDE.md rules 5 and 6], and group 5, point 9 (use, queue and errors of every resource, on
  view).
- Law carried: text shown by these routes is in no window: it costs nothing at any later request, where a status
  written into the conversation is re-read at every request after it (R1) [mine].
- Condition carried: a headless worker has none of these places; its way to the owner is a file or its parent.
- Size carried: a toast 4 seconds; 500 placed rows a mod; redraws 10 a second, 30 in the terminal.
- Group: new: running unattended.
- Competes with, depends on: S4a-14 (the same words put before the model).
- Opened: H:1110-1116.

---

