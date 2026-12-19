# Design gate: done (2026-12-01)

Step 1 of the first-page round: the owner's skills table (fp1-0003) recorded as data and enforced by a hook that
refuses (exit 2). His order: fp1-0002 ("Record and enforce the skills table ...").

Files: `.claude/hooks/design-gate.mjs`, `.claude/hooks/design-gate.test.mjs`, `.claude/hooks/design-skills.json` (the
table, with its source), one PreToolUse entry in `.claude/settings.json`, one row in `research-tree/build/ENFORCEMENT-TABLE.md`.

## What it refuses
1. A show of a picture or page to the owner by a design task before its case's skills are loaded. Shows: Artifact
   publish; SendUserFile of an image, .html, .svg or .pdf; Claude_Browser preview_start; navigate or browser_batch to a
   local page; visualize show_widget; ccd_view show_pane of the preview (the last two of these four added: seen in use).
   - picture: ux-designer, ui-ux-pro-max (a Read of ux-guidelines.csv or charts.csv only), web-design-guidelines, and
     Impeccable only from the owner's own typed /impeccable (a human command line followed by the app's skill line,
     never the session's first prompt). When it is missing, the refusal asks for his call.
   - build: ux-audit, then design-review, in that order.
   - Design task: a first prompt of kind design, or naming a skill of the table, fp1-0003, or UI or UX work words (chosen
     for fewest false passes; the trade-off is in the header); or a "Design case" line in the session's state file; a
     helper of such a session too. Case: the state file's line, else the prompt's, else picture.
2. An Agent, Task or start_session for design work whose prompt or named brief does not name fp1-0003 and a
   "Design case: picture|build" line.
3. Any start whose prompt begins with /impeccable or holds its command tag.
It fails open on its own error, an unreadable input or an unreadable table, and logs to `.claude/logs/design-gate.jsonl`.

## Tests
- `node .claude/hooks/design-gate.test.mjs`: 58 of 58 pass (57 planted cases and the table check), including every case
  the brief asked for.
- `node .claude/hooks/selftest.mjs`: 245 passed, 0 failed (its A13 check finds the new script in the settings).
- Replay on the real design session 81fb06d2 (`--replay 81fb06d2`): it finds the ux-designer Skill call and the owner's
  typed /impeccable, and it would have refused all three pictures shown to him (version 1 with no skill loaded).

## What it cannot see
Whether a loaded skill was followed (a partial Read counts as a load); skills read through Bash, PowerShell or Grep
(refused, never passed); a page opened by a shell command, a path in plain text, wrap_up text, other show tools; a
design task with none of the signals and no state-file line; a picture session that writes "Design case: build" (it
is then held only to ux-audit and design-review); a transcript line forged by a script; loads in a child session.

## Unfinished
- No state file names a "Design case" line yet. The first-page build session should add "Design case: build" to its
  state file, and the remaining picture skills run against the approved picture should use "Design case: picture".
- It is not wired into `library/.claude/settings.json` (the brief named only the root settings).
- Nothing is committed (brief).

Done: the design gate is built, wired and tested; 58 of 58 cases and selftest 245 of 245 pass.
