# Count 3: what it costs an agent to find a file by itself (the constant C of the cut, P7)

Script `count3.mjs`, numbers in `count3.json` (per-task rows hold numbers only). Processor only, streamed line by line, nothing printed from a transcript. Tokens are an estimate: (characters of a call's input + characters of its result) / 4. Model turns = distinct assistant message ids from the prompt up to and including the turn that first touches the last needed file.

## What was read

- Folders (product code work only): the FixFlow product folder `...projects-EMS-workshop1` and its worktree folders (17 worktrees), the OneDrive `...23-FixFlow` folder, and the clinic folders (`...24-Clinic-Workshop` under OneDrive and under `Bilal-Migration`, and 18 clinic worktree folders). Left out: every harness-engineering folder, and the EMS research worktrees (`harness-ideas-*`, `knowledge-store-research`).
- **88 sessions** held an `Edit` (the rule asks for up to 150; every session with an Edit in these folders was taken, so 88 is all there is). Sessions / tasks by folder group: FixFlow product main folder 24 / 84; its 17 worktree folders 17 / 1; FixFlow OneDrive folder 6 / 4; clinic folder under OneDrive 11 / 31; clinic folder under Bilal-Migration 4 / 23; its 18 clinic worktree folders 26 / 26.
- **169 tasks** edit at least one existing file (typed prompt to next typed prompt). Most worktree sessions are started by an orchestrator and hold no typed human prompt at all (the first user line is host-injected, the rest are task notifications and peer messages), so by the definition they hold no task; they count as sessions read but give few or 0 tasks. The product main folder gives half the tasks.
- 124 tasks do not name any needed file in the prompt, 45 name at least one (14 name all of them). Over 30, so the number is reliable.
- Needed files per task: median 2, mean 3.2 (25th/75th: 1/4).

## Table (median / mean / 25th / 75th percentile), search = Grep, Glob, search-type Bash, Read of a file the task never edits, from the prompt to the first touch of the last needed file; helpers not included

| | tasks | search tokens | search calls | model turns |
|---|---|---|---|---|
| all, per task | 169 | 8,681 / 32,395 / 466 / 45,904 | 7 / 32 / 1 / 32 | 15 / 46.7 / 5 / 36 |
| all, per needed file | 169 | 3,779 / 12,503 / 265 / 14,244 | 3.5 / 9.0 / 0.5 / 12.5 | 6 / 12.5 / 3 / 17.4 |
| prompt names no file, per task | 124 | 3,816 / 22,949 / 0 / 14,554 | 4 / 20.3 / 0 / 16.3 | 10 / 35 / 3.8 / 24.3 |
| prompt names no file, per needed file (**C**) | 124 | **1,908 / 10,205 / 0 / 6,337** | 2.5 / 6.4 / 0 / 6.6 | 4 / 10.3 / 2.3 / 11.3 |
| prompt names a file, per task | 45 | 47,336 / 58,425 / 19,218 / 82,179 | 33 / 64.3 / 15 / 90 | 51 / 78.8 / 19 / 99 |
| prompt names a file, per needed file | 45 | 14,244 / 18,833 / 5,040 / 20,545 | 11 / 15.9 / 7 / 23.3 | 14 / 18.6 / 8.7 / 26.7 |

Median size of a needed file's first Read: **1,060 tokens** (mean 1,666; 25th/75th 471/2,226; 138 tasks had a Read of at least one needed file; an Edit without an earlier Read in the task has no first read to measure).

## The number C

The cut rule's number: median search tokens per needed file on tasks whose prompt does not name the file = **about 1,900 tokens** (25th percentile 0, 75th percentile about 6,300, mean about 10,200; search calls per file median 2.5; model turns per file median 4). The spread is wide: the mean is five times the median, because a few tasks search for dozens of calls, while 37 tasks (33 of them not naming the file) edit with no search call at all before the last needed file is touched (the file was already in the window or known from earlier in the session).

## Prompt names the file or not

Tasks that name a needed file cost more, not less (median 47 k tokens against 3.8 k per task). This is not an effect of naming. These are the long, many-file tasks (a prompt that lists files is a larger piece of work), and a base-name match also catches file names in pasted plan text. So the split should not be read as "naming makes search cheaper"; it cannot show that with this data. Naming in the rule means the file's base name appears in the prompt text, lower-cased; a task counts as "names a file" if any needed file is named.

## What could not be applied as written, and what was done

- Sample: 88 sessions, not 150; all that exist in these folders.
- A "typed user prompt" has no flag of its own in the files. Counted as typed: a user line that is not a tool result, not `isMeta`, not from a task notification, peer message or host injection (`origin.kind` other than human, `turnOrigin` of task_notification, peer or host_synthetic, `promptSource` host_synthetic), and not starting with system, command or "Request interrupted" markers. Sessions started by an SDK call (`promptSource` sdk) count as typed.
- Needed file = an `Edit` whose result is not an error. `MultiEdit` and `NotebookEdit` were not seen/used and are not counted. Paths are compared lower-cased with forward slashes.
- A search Bash command = a command with grep, rg, find, ls, cat, head, tail, sed -n, git grep, git log or git show at the start of the command or after a pipe, `;`, `&&` or `(`. Pipelines that start with another program and then grep are caught only when grep is a later stage; a `cat` used to write a file via heredoc is counted as a search (an over-count).
- A model turn is not measured per call: parallel calls in one turn share a turn, so turns are reported per task only (and divided by needed files), not per call.
- Cost: no real token counts are in a tool result; characters / 4 is an estimate. Results that were images are counted as zero characters.
- First Read size is the result text of the first Read call (line-numbered text, so slightly above the file's own size) / 4; a partial read (offset, limit) is smaller than the file.
- Code searches by the same task done through helpers are only attached to a task when the helper transcript's first line falls in the task's time window; helper activity after the last-needed-file touch time is dropped.

## Helpers

Helper transcripts exist (folder `<session>/subagents`) for 40 of the 169 tasks. They are counted separately in `count3.json` under `with_helpers` (and per task as `helper_*`). The table above leaves them out. With helpers added: all tasks, per task median 10,947 tokens (mean 73,199; 25th/75th 520/73,607), 9 calls, 17 turns; tasks not naming the file, per needed file median **1,990** tokens (mean 24,654; 25th/75th 0/18,864), 2.5 calls, 4.5 turns. So helpers leave the median nearly unchanged but triple the mean: a few tasks hand wide searches to helpers.
