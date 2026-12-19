# Tool screens: data map (read-only sizing, 2026-12-08)

R = `docs/program/monitor/round9/rust/crates/reader/src`. P = `docs/program/session-tool-picture-2026-12-08` (facts.json, measure.mjs,
scan.mjs, draw.mjs, README.md, HANDBACK.md, measured.json). Step-1 units are U1..U12 of `research-tree/build/TOOL-REPAIR-STATE.md`
"The units" (U1 read cache, U2 change events, U3 every project + app records watched + `scope` field, U4 helper labels + files
written, U5 one failure list, U6 build checks, U7 replay out of live start, U8 connection state, U9 actions that say what happened,
U10 page side of events/failures/scope, U11 rest/read CPU checks, U12 closing run). "Screen unit" = a unit the screen build must add.

Classes: CC = Claude Code's own files (`~/.claude/projects/<folder>/<id>.jsonl`, `<id>/subagents/*.jsonl` and `*.meta.json`).
APP = the desktop app (its records, or the app's own tools `mcp__ccd_turn__*` and `mcp__ccd_session_mgmt__*` whose calls are
written into the CC file). H = only the owner's harness (hook logs `<repo>/.claude/logs/*.jsonl`, `token limit N M` in a brief,
kind words in titles, journal). Basis: facts.json (237 statements: 129 recorded, 67 worked out, 18 not known, 23 session's words) and
measure.mjs/scan.mjs; I mapped statements to screens from facts.json's own `screen` field (the 2 with no screen are the stopped
coordinator's status line).

## Finding that changes the sizing (read first)

The "report" and the "plan" are not Claude Code's: they are calls of `mcp__ccd_turn__wrap_up` and `mcp__ccd_turn__update_plan`
(counted in a session file: 29 and 63 calls; `mcp__ccd_session_mgmt__get_usage` 8), tools the desktop app puts in the session. The
reader matches them by suffix (`wrap_up` R/transcript.rs:853, `update_plan` :850, `get_usage` :847). So reports, questions in reports,
plan bars and the meter are APP data that sit in a CC file; a terminal-only Claude Code has none of them (see Q2).

## Q1. Data per screen

Items that recur on most screens are listed once (C1-C8) and named in the screen tables.

| Id | Item | Class | File kind / pattern | Reader today | Unit |
|---|---|---|---|---|---|
| C1 | Session name (title) | CC (`custom-title`, `agent-name` records; app title also in APP `title`) | `<id>.jsonl`; `local_*.json` | yes: Session.name model.rs:249; read transcript.rs:743-748; app title app_records.rs:174 | none |
| C1b | Kind of job taken off the title front ("analyse, Fable") | H (word convention) + CC model (`message.model`) | title text; assistant record | model yes (transcript.rs:808-812); kind word for sessions no (kind_of :211 reads helper descriptions only) | screen unit |
| C2 | Status word | worked out from CC + APP | see Q3 | five words, model.rs:252, status.rs:244-289; the pictures use other words | screen unit (new rules) |
| C3 | Starter, children, "N under it, M layers" | CC `derived-from` launch record + APP `spawnedFrom.sessionId` | `<id>.jsonl`; `local_*.json` | starter yes, Known<Starter>, model.rs:251, starter.rs:1-23, transcript.rs:749; children/depth counts not a field (derivable) | none for starter; count is a screen unit |
| C4 | Plan bar "N of M steps", current step text | APP tool call in CC file (`update_plan`) | `<id>.jsonl` tool_use | yes: Session.plan model.rs:264, steps :263; transcript.rs:445-483 | none |
| C5 | Last report: text, time, question, answers offered | APP tool call (`wrap_up`: recap, ask, actions) | `<id>.jsonl` tool_use | partly: SnapSession.wraps with text model.rs:58 (transcript.rs:853-859); FileFacts.wrap holds time + question only model.rs:123; ToolData carries report text only for waits (Session.waits model.rs:261, Waiting model.rs:395); `actions` not read | screen unit (expose text and actions) |
| C6 | Times: last record, "3 h 34 min ago", "Mon 23:24" | CC record timestamps | `<id>.jsonl` | yes: Times model.rs:276-281 | none |
| C7 | Tokens per session / helpers / tree | CC `message.usage` per message id | `<id>.jsonl`, `subagents/*.jsonl` | session yes (cumulative series model.rs:266, total :267; sum of input+cache create+cache read+output per message id, transcript.rs:813-821, :883); helpers yes model.rs:336; tree sum not a field (derivable from C3) | none; tree sum a screen unit |
| C7b | Token cap per session | H (`token limit N M` in the first message, regex at P/measure.mjs:31) | first user record | no (grep of R finds no cap) | screen unit |
| C8 | Scope line "5 other projects not read" | CC (mtime of other project folders, measure.mjs:68-70) | `~/.claude/projects/*` | reader reads three folders chosen by name (snapshot.rs:37-42, phaseA-data.md:71) | U3 (`scope` field) and U10 (scope line); the "N not read" text then becomes "all read" |

### 01 Now (what needs him, working, stopped, reported, folded)

| Item | Class | Source | Reader | Unit |
|---|---|---|---|---|
| Needs-you block: question text, or "No session is asking you a question" | APP (wrap_up `ask`; app `needs_action`) + CC (`AskUserQuestion` call, no answer) | `<id>.jsonl`; `local_*.json` | yes: Waiting.question model.rs:401, asks.rs:14, convert.rs:753-784; app summary carries no words (convert.rs:751) | none |
| Stopped without a report row: status, "3 h 34 min ago", current plan step, "Why it stopped is not recorded" | worked out from CC + APP | last record, plan, report | time, plan yes; status rule and "no error/limit record after last call" no | screen unit |
| Working rows: status, plan bar "3 of 6", "just started" (no plan record) | CC + APP (C4) | as C2, C4 | plan yes; status rule differs (Q3) | screen unit |
| "3 reports, 1 new" / "new report" per row | worked out from C5 + his messages | `turnOrigin: human` user records | his messages yes (transcript.rs:772, Owner.messages model.rs:361); rule no | screen unit |
| "3 earlier, continued by these" | worked out (brief wording) | first message text | yes: TakeOver in FirstPageFacts model.rs:473, takeover.rs:34 | none |
| "2 finished sessions from Wed 2 Dec" | APP `isArchived` / worked out | `local_*.json` | archived yes app_records.rs:178; status Finished status.rs:316-332; older sessions come only as starters (convert.rs:302-303) | screen unit for the older count |
| "2 of 28 you started" | CC (first record `turnOrigin: human`) | all files of the project | typed-by-you yes FileFacts.typed_by_you model.rs:116, but only for files of the last 24 h plus named starters (snapshot.rs:1144) | screen unit (U1/U3 make reading all files cheap, not the count) |
| "who started the first is not known" | worked out | two launch records | yes: starter.rs:8-9 (RecordsDisagree) | none |
| Layer stepper (1/2/3) | UI state | none | n/a | screen unit |
| C8 scope chip | | | | U3, U10 |

### 02 One coordinator and its sessions (tree, reasons, plan, last report, tokens vs cap)

| Item | Class | Source | Reader | Unit |
|---|---|---|---|---|
| Coordinator row: status, report time "Mon 19:21", plan "0 of 3" | C2, C5, C6, C4 | | partly (C5, C2) | screen unit |
| Children rows: report/new report, time, plan, "continued by" | as above | | as above | screen unit |
| Reason line per child ("start when limit resets": his message) | CC (user record text) | first/human message text | text of his messages not in ToolData (only times, model.rs:269); FileFacts.first_text for last-24 h files, 14,000 units (snapshot.rs:853) | screen unit |
| Last report text quoted in full | C5 | | no for ToolData (see C5) | screen unit |
| "1 side chat, archived" | APP (`isArchived`; fork via `derived-from` fork) | `local_*.json` | archived yes; fork read as LaunchVia::Fork model.rs:414 | none |
| Tokens vs cap bar | C7 + C7b | | tokens yes, cap no | screen unit |
| "side chat's 9.5 M is left out" (copy of forked history) | worked out, not known | forked file repeats helpers | no | screen unit |
| C8 chip | | | | U3, U10 |

### 03 A waiting question

| Item | Class | Source | Reader | Unit |
|---|---|---|---|---|
| "is asking you a question", time 19:19 | APP (wrap_up `ask`) | `<id>.jsonl` | yes: Waiting.from/question model.rs:395-403 | none |
| The question's own words | APP (`ask`) or CC (AskUserQuestion `questions[].question`) | tool_use input | yes for wrap ask (FileFacts.wrap.1 model.rs:123) and for question calls (Question.text model.rs:198) | none |
| The report before it (full text) | C5 | | partial | screen unit |
| Answers it offers (labels, in order) | APP (`wrap_up.actions`) / CC (AskUserQuestion `options[].label`, P/measure.mjs:45,51) | tool_use input | no (R reads no actions/options) | screen unit |
| Answer box, "Open in the app" | action | | not read; whether the app accepts an answer is not known (HANDBACK.md:47) | U9 (action states), the delivery itself unproven |

### 04 While you were away

| Item | Class | Source | Reader | Unit |
|---|---|---|---|---|
| Away stretch "Mon 19:28 to 02:52" (two of his messages) | CC (`turnOrigin: human`) | user records | gaps of 45 min or more between messages: Owner.away model.rs:366, convert.rs:556-566; a still-open stretch (last message to now) is not produced | screen unit for the open stretch |
| Per session: stopped / reported / went on / working | worked out | C2 | no (Q3) | screen unit |
| Each report quoted | C5 | | no in ToolData | screen unit |
| "went on": plan step "Wait for the five-hour window reset" marked done | APP (update_plan) | plan history | steps yes (Session.steps, one per change of current step, transcript.rs:477-481) | none |
| "5 while you were away" refusals; "each passed on the next try" | H (hook logs) | `.claude/logs/*.jsonl` | refused/failed/passed word only: hooks.rs:31-37, 38-43; not words, not the next "allow" join | U5 (failure list) partly; screen unit |
| C8 chip | | | | U3, U10 |

### 05 One session: what it left

| Item | Class | Source | Reader | Unit |
|---|---|---|---|---|
| Header: status, "started Mon 18:47 by <title>", "analyse, Fable" | C2, C3, C1b | | starter yes; kind word no | screen unit |
| Its report (full), "Nothing committed." | C5 | | no in ToolData | screen unit |
| "8 files" written, names | CC (Write/Edit tool_use) | `<id>.jsonl` | filtered through the parts index (transcript.rs:227, touch_parts); a write to an unlisted file is lost | U4 |
| "Files made by commands or downloads are not tracked" | not known | | n/a | U4 keeps shell redirects (redirects transcript.rs:243) |
| Commits "None found", checks "No test or check run found" | CC (Bash tool_use + tool_result, P/measure.mjs:47-48,34-36) | `<id>.jsonl` | no (R has land/learn place regexes, no commit/test list) | screen unit |
| Helpers by label "collect: plant operation texts" + model + tokens | CC (Agent `description`; `subagents/*.meta.json`) | | kind (word before colon) only: snapshot.rs:183-184, model.rs:332; full label not kept | U4 |
| Refused calls: "4 helper starts refused at Mon 18:55", "All four passed 12 s later" | H (tier-hook log: `decision`, `desc`, `tu`) | `.claude/logs/tier-hook.jsonl` | refused word only; `desc`/`tu` not read (phaseA-data.md:10, :142) | U4 (desc, tu); the "passed 12 s later" join a screen unit |
| "1 report refused ... found file paths" | H (owner-report log: `found`) | `.claude/logs/owner-report.jsonl` | no | screen unit |
| "Itself 17.7 M, its helpers 6.3 M", "Cap from its brief" | C7, C7b | | tokens yes; cap no | screen unit |
| Plan steps with status; "report came after this plan; plan not closed" | APP (C4) | | plan yes; comparison no | screen unit |

### 06 Refused calls

| Item | Class | Source | Reader | Unit |
|---|---|---|---|---|
| "25 in the last 24 hours", per hook counts (10, 12, 2, 1) | H (hook logs) | `.claude/logs/<hook>.jsonl` | reader counts by result (hooks.rs:31-37; HOOKS list snapshot.rs:45-55) but only 9 named hooks, one repository (phaseA-data.md:75) | U5 |
| The hook's own words (`why`, `found`) | H | same | no | screen unit |
| Per session: what it did next ("started all 3 again as collect:, passed within 50 s") | worked out from log + CC call | next "allow" record, same session | no | U4 (desc/tu) + screen unit |
| "None is still stuck" | worked out | a later "allow" per refusal | no | U5 (a failure kept until seen) partly |
| Refusals on someone without the harness | CC: a hook's block is a tool_result error / `stop_hook_summary` with `hookErrors` | `<id>.jsonl` | hookErrors read as (time, hook) only: transcript.rs:686-694; a block's own text not read | screen unit (needed for anyone's Claude Code) |
| C8 chip | | | | U3, U10 |

### 07 Tokens

| Item | Class | Source | Reader | Unit |
|---|---|---|---|---|
| Headline "89 % of their cap", "141.4 M tokens in last 24 h" | CC usage + H cap | | tokens yes (series allows 24 h); cap no | screen unit |
| Tree row vs 110 M cap: coordinator + children bars | C7 + C7b (the 110 M is the session's words) | | tokens yes, cap no | screen unit |
| Per child "N of cap M" bars | C7 + C7b | | as above | screen unit |
| "No cap for this session is in its records" | not known | | n/a | screen unit |
| Plan's meter: five-hour 71 %, week 70 %, Fable week 27 %, reset times | APP (result of `mcp__ccd_session_mgmt__get_usage`, a tool_result in a CC file) | `<id>.jsonl` tool_result | no: R marks the call (transcript.rs:847-849) but reads only `start_session` results (:868-879) | screen unit; see Q5 |
| C8 chip | | | | U3, U10 |

### 08 Find a session

| Item | Class | Source | Reader | Unit |
|---|---|---|---|---|
| Query box and scope line "5 closest of 229 sessions" | UI + CC (count of files) | project folder | no count field | screen unit |
| Per hit: title, status, matched word and field ("genetics in its brief") | C1, C2, first message, last report | | see Q4 | screen unit |
| Name the app uses | APP `title` | `local_*.json` | yes app_records.rs:174 | none |
| "5 other projects ... not searched" | C8 | | | U3 |

### 09 Hand over (list from the records, no model)

| Item | Class | Source | Reader | Unit |
|---|---|---|---|---|
| "Put together from the records as read at 02:58" | the read's own time | | yes (made, model.rs:27) | none |
| Per stopped/reported session: status, stop time, reason not recorded, plan steps, his last message ("start when limit resets") | C2, C4, his message text | | his message text no | screen unit |
| Each report quoted | C5 | | no in ToolData | screen unit |
| "98.1 M of 110 M" | C7 + C7b | | cap no | screen unit |
| Meter line | APP (get_usage result) | | no | screen unit |
| C8 chip | | | | U3, U10 |

### 10 Now at 1000 px (indented list)

Same data as 01 without bars: stopped row (C2, C6, C4 step, "why not recorded"), "No session is asking you a question", "4 reports" count (his messages bracket, rule new), scope. Same sources, readers and units as 01; no extra item.

### 11 Stopping a session

| Item | Class | Source | Reader | Unit |
|---|---|---|---|---|
| What stops: session, current plan step | C1, C4 | | yes | none |
| "It has no helper running" / helpers that do | CC (`subagents/*.meta.json` `finished`; last record) | | yes: HelperSpan.finished status.rs:31-33, snapshot.rs:277 | none |
| What stays (sessions it started that work) | C3 + C2 | | children from starters; status rule differs | screen unit |
| The Stop itself | action | | not known whether the app lets another program stop a turn (HANDBACK.md:47) | U9 (states), delivery unproven |

### 12 Now, one layer; 13 Now, every layer

Same items as 01 plus layer counts. 12: "2 working", "1 new report", "2 earlier reports", "3 earlier, continued", "2 finished sessions": derived from C2, C3, C5. 13: every layer drawn, "finished" recorded at the app (archived, `isArchived`, app_records.rs:178) or its last report, every session's own status, plan bar, starter. Reader: starters recursively yes (convert.rs:302-331 keeps every session a record says started one on the page); per-layer counts derivable. Unit: screen unit for the layer counts and rolled-up statuses; C8 by U3/U10.

### 14 Now with older sessions (key O)

| Item | Class | Source | Reader | Unit |
|---|---|---|---|---|
| "26, newest record first" list of top sessions with "last record Sat 5 Dec" | CC (first/last records of all files) | all `.jsonl` of the project | no: only the last 24 h and named starters (Q4) | screen unit (a wider page_start) |
| "8 sessions under it, 3 layers" per top session | CC derived-from starters of all files | | starters only inside the 24 h window plus named | screen unit |
| "last record" over the tree | CC | | no | screen unit |
| "78 more sessions: who started them is not known to this reading" | not known | head/tail read cannot tell | reader reads whole files; would differ | screen unit |
| Rows reuse C1, C2 | | | | |

## Q2. The desktop app's records

- Where: `<LOCALAPPDATA>/Claude-Data/<profile>/claude-code-sessions/<uuid>/<uuid>/local_*.json` (R/app_records.rs:1-2; profiles walked, not named, :81-94; three levels deep, :12, :115). Found on this PC: 733 records, 75 distinct `cwd` values, so the folder holds every project, not one. Read-only (:3). Always called at R/lib.rs:80; with no folder the list is empty.
- Read fields (R/app_records.rs:161-184): `sessionId`, `cliSessionId`, `lastAssistantCliSessionId`, `title`, `createdAt`, `lastActivityAt`, `lastTurnEdgeAt`, `isArchived`, `archiveSetAtMs`, `spawnedFrom.sessionId`, and `postTurnSummary.{status_category, status_detail, needs_action}`. Used by: archived and said-done in status (convert.rs:785-791), starter's second record (starter.rs:12-13), asks by `needs_action` (convert.rs:772-778).
- Present in a record and not read (counted on this PC, 733 records): `cwd` 733, `lastFocusedAt` 704, `latestUserFrameAt` 726, `turnWrapUp.description` 312 (a one-sentence report), `completedTurns` 719, `model`, `effort`, `titleSource`, `interruptedAwaitingPerson` (0 set). `status_category` values seen: completed 489, blocked 118, review_ready 90, absent 36.
- Terminal-only Claude Code: no `Claude-Data` folder (`record_folders` returns none, :84-86), so no archived mark, no `spawnedFrom` second starter, no app title, no summary state. The `mcp__ccd_*` tools are not there either, so no `wrap_up` report, no `update_plan` bar, no `get_usage` meter (the reader's matches on those names find nothing). `TodoWrite` is read only as a map place (transcript.rs:254), not as a plan, so a terminal user's task list is not shown. Unverified: the app's folder on macOS or Linux (the reader looks under a `local_app_data/Claude-Data` only; I found no other path). Not tried on any other machine (HANDBACK.md:80).
- Another person without the harness: no `.claude/logs` hook logs (so screens 04, 05, 06 lose "refused" and its words; the transcript's `stop_hook_summary.hookErrors` and error results remain), no `token limit N M` in briefs (screens 02, 07, 09 show no cap, correctly as "not known"), no kind words in titles (C1b falls back to the whole title), no hook-written `desc`/`tu` (U4's join falls back to the meta file, phaseA-data.md:142-149), no brief wording "you are the successor of ..." beyond what their own tools write (takeover rule 2, takeover.rs:34).

## Q3. State rules (README.md "The rules the pictures use") against the reader

| Rule in README | Reader today | Agrees? |
|---|---|---|
| working: in a turn (last record under 3 min old, turn not ended; facts.json) | Working = `turn_open` and last record younger than the in-turn time, computed from the third longest silence, 16 min with no sample (status.rs:66-67, :82-111, :253); last record includes helpers' (:154-158); turn open = last `stop_reason` is not end_turn (model.rs:62, transcript.rs:803) | differs in the time (3 min against a computed time) |
| stopped, no report: last turn ended, no report after it, a plan step in progress, nothing it started works | no such word; closest is Quiet (JustStopped) or Abandoned (LeftUnfinished) by time since last record against the picked-up time (status.rs:396-404); no look at plan or report | new |
| reported: last turn ended with a report | none; Finished only by archived, handed over, or the app summary `completed` (status.rs:316-332) | new |
| new report: written while no message came from you in this project | none; the reader has his messages per file and across all (model.rs:121, :361; status.rs:44 per session) | new (needs the project-wide message list) |
| asks you: report or question card carries a question, no answer follows | WaitsForYou: ask later than his last message to that session (status.rs:301-307); ask from `wrap_up.ask`, a question call, or app `blocked` with `needs_action` (convert.rs:767-784, asks.rs) | agrees |
| continued by: a later session of the same starter says in its brief it is the successor | takeover.rs: rule 1 title/first message names the short id; rule 2 "you are the successor of ..." with exactly one earlier session of the same starter fitting by a run of 3 words (takeover.rs:1-4, :28-39); the taken session is then Finished(HandedOver) (status.rs:323-325) | detection agrees; the status word differs (picture keeps "reported" and adds "continued by") |
| a fold holds only sessions that reported and were seen or continued | none (no fold; "seen" has no record) | new |
| starter not known | starter.rs:1-23: two launch records naming different sessions, or none and not typed by him: not known | agrees (the picture's 78 "not known" came from a head/tail read, scan.mjs:15, not the reader's whole read) |
| Not known is never a value | Known<> everywhere (model.rs:409, Times::NotKnown :278-281) | agrees |

## Q4. Find and older sessions

- Algorithm run: P/draw.mjs:501-523 (`find()`); text P/scan.mjs. Query words (lower case, `[a-z0-9+]+`, :506) each take the best match over three fields, per word of the field: exact 1.0, prefix 0.8 (query word 4 letters or more), edit distance (Levenshtein) at most 1 (2 when 7 or more letters) among words of length within 2, 0.6 (query word 5 or more); weights title 3, first message 2 (his own) or 1.5 (a session's brief), last report 1 (:507-511). A session needs two matched words; sorted by total, then last activity; top 5 (:512). No ranking by recency or stem beyond prefix; no semantic search.
- Text searched: title (scanName), first user message cut to 400 characters with reminders removed (scan.mjs:9,18), last `wrap_up` recap (scan.mjs:25), taken from head 300 KB and tail 700 KB of each of 229 files (scan.mjs:7).
- Reader holds that text? Title yes for every session read (Session.name; SnapSession.title model.rs:44). Last report text yes in SnapSession.wraps (model.rs:58) but not in ToolData (C5). First-message text only in FileFacts.first_text (model.rs:115, up to 14,000 units, snapshot.rs:853) and only for files of the last 24 hours or named as starters (snapshot.rs:1144-1145). So not for every session today: a find over all sessions needs the first message and last report kept per session, in the cache of U1 (screen unit adds the field).
- Age cut: the reader lists and parses every `.jsonl` of the chosen folders with no age filter (snapshot.rs:704-709, :719-723), but the page data keeps only sessions last active in the 24 hours before the read (`page_start`, R/js.rs:293-295; convert.rs:297-301), plus every session a record says started a kept one (convert.rs:302-331). The first page's files use the same cut (snapshot.rs:1144). Sessions of unknown last activity are kept (convert.rs:300). Folders: three by name today (snapshot.rs:31-34; phaseA-data.md:71), every folder after U3. Picture 14 (older sessions) needs this cut widened or lifted: a screen unit.

## Q5. The plan's meter and token caps (screen 07)

- Meter: taken from one session's `mcp__ccd_session_mgmt__get_usage` result in its CC file, kept by measure.mjs:37 (`m.usage`, read at 02:55 local) and drawn from it (draw.mjs:481, :493). The result text holds `plan.windows[]` (label, percentUsed, resetsAt, resetsIn), `extraUsage`, and a `context` block (seen in one session file's tool_result).
- Can the reader get it? From Claude Code's own files: no source found; it appears only when some session called the app's tool, and then only as that old reading. From the app: the tool is the app's, but no record of the app that the reader reads holds it (the app record keys listed in Q2 do not); I did not look for a live path (not checked, not found). HANDBACK.md:52 and facts.json: "whether it can is not known". So today: only a stale per-session reading; a live meter needs a source nobody has located. The reader marks the call (transcript.rs:847-849) and drops its result (only `start_session` results are read, :868-879).
- Token caps: the 110 M is the coordinator's own words in its report ("under your 110 M cap", facts.json) and each child's cap is `token limit N M` in its first message (measure.mjs:30-31), the harness's brief convention. Claude Code and the app hold no cap per session; the reader reads none. A person without the harness gets "No cap ... in its records" (facts.json screen 07).

## Q6. "While you were away" and "new report"

- His last message: CC user records whose `turnOrigin` (else `origin`) is `human` (R/transcript.rs:637-640, :772) give per-file times (FileFacts.humans model.rs:121; SnapSession.humans :59; last_human_ms status.rs:44) and all of them in Owner.messages (model.rs:361); gaps of 45 min or more are Owner.away (convert.rs:556-566). The picture defines away as the stretch between two of his messages in this project and "new" as written while none came (README.md rules; facts.json 01, 04).
- His last look: no record in the CC files. The app record carries `lastFocusedAt` on 704 of 733 records, which may be when he last had a session open in the app; its meaning was not verified and the reader does not read it (app_records.rs:161-184). The picture's "Mark as seen" would be the tool's own record, which does not exist (HANDBACK.md:49-50).
- Reader has: his message times (project-wide), per-session last human time, away gaps. Missing: a "seen" record, the open stretch from his last message to now, the rule "report newer than his last message" (screen unit).

read: tool screens data map | calls 31 | tokens 2.54 M | context now 135.8 K
