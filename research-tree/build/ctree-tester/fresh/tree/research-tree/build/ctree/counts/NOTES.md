# Piece 0.2: the transcript reader (stage 0 of the session tree build)

Brief: `~/ctree-build/briefs/0.2-reader.md`. Bilal's words (`CONTEXT-TREE-PIPELINE-BRIEF-2026-12-02.md`) were read; nothing
in this piece disagrees with them (they ask for the first counts that decide the lookup; this piece gives counts (1), (2),
(7), D11's share and each catalog item's p; (3) to (6) are 0.3a and 0.3b).

## What was built

Python 3.11, standard library only, in this folder (package `counts`):

| file | job |
|---|---|
| `reader.py` | reads one transcript into per-call records (the format below); window composition and working sets |
| `counts.py` | `Tally`: counts (1), (2), (7), D11's share, catalog p, from the per-call records |
| `__main__.py` | the two commands |
| `test_reader.py` | 5 tests on hand-made fixtures (no real text anywhere); all pass in `ctree-counts:1` |

## Commands

Tests, from the unit folder: `sh ~/ctree-build/bin/in-image.sh research-tree/build/ctree/counts/test_reader.py`

Run over transcripts (image, network off). `in-image.sh` only runs pytest, so call docker directly. The out folder must be
under the home folder (Docker on this Mac does not share /tmp):

    docker run --rm --network none -v "$PWD":/w -w /w -v ~/.claude/projects:/transcripts:ro -v ~/ctree-build/out-reader:/out \
      -e PYTHONPATH=/w/research-tree/build/ctree -e PYTHONDONTWRITEBYTECODE=1 ctree-counts:1 python -m counts run /transcripts /out
    ... python -m counts recount /out        # rebuild counts.json from the records, no transcripts needed

`run` writes `calls.jsonl` (one record per call), `sessions.jsonl` (one per transcript) and `counts.json`, and prints totals.
**The output folder holds text derived from other organisations' transcripts (paths, error templates). It stays outside the
repository.**

## Input facts (field names only)

One JSON object per line. Used: `assistant` (one line per content block; all lines of one `message.id` carry the same
`usage`, so a call is one message id; `timestamp`, `cwd`, `sessionId`, `agentId`, `attributionAgent`), `user` (a
`tool_result` block with `tool_use_id`, `is_error`, `content` as string or text blocks, or a human turn), `attachment`
(`instructions`, `skill_listing`, `agent_listing_delta`, `mcp_instructions_delta`, `deferred_tools_delta`: the catalog
items). Skipped without parsing: `api-request*`, `data-flow*`, `file-history*`. Helper transcripts are under
`<folder>/<session>/subagents/*.jsonl`. Messages with model `<synthetic>` are skipped (counted as `synthetic-skipped`).

## The per-call record (`calls.jsonl`; input to 0.3a and 0.3b)

| field | meaning |
|---|---|
| `file`, `job`, `sid`, `agent` | transcript path relative to the root; job = `folder/session` (a main session and its helpers); sessionId; agentId (null in a main file) |
| `n` | call number in the file, from 1 |
| `msg`, `ts`, `t`, `gap` | message id; ISO time; epoch seconds; seconds since the previous call in the file (null for the first) |
| `model` | model string |
| `in`, `cc`, `cr`, `out` | usage: input, cache creation, cache read, output tokens |
| `window` | `in + cc + cr`: the size of the window this call was made on (exact) |
| `tokens` | `window + out`: the guide's counting rule, once per message id |
| `errs`, `mut` | acts of this call whose result was an error; whether any act changes state |
| `ws` | working set of the call: tokens of earlier results that this call's acts refer to (union, each once) |
| `comp` | window composition in tokens: `catalog`, `packet`, `again`, `dead`, `own`, `other` (sum = `window`) |
| `acts` | one per `tool_use` block: |
| `acts[].tool` | tool name |
| `acts[].path` | file path (absolute, normalised against the call's cwd) for Read/Edit/Write/NotebookEdit/Grep/Glob; for Bash the first path-like word; else null |
| `acts[].range` | `[offset, limit]` of a Read, else null |
| `acts[].cmd_words` | Bash only: program of each segment (and the subcommand of git, docker, npm, ...), at most 6; never arguments |
| `acts[].keys` | the act's reference keys: normalised paths (Bash: every path-like word) or the URL of WebFetch |
| `acts[].skill`, `.agent_type`, `.server` | Skill name; Agent `subagent_type`; MCP server of an `mcp__server__tool` name |
| `acts[].mut` | state-changing: Edit/Write/NotebookEdit/MultiEdit, or Bash with rm, mv, cp, mkdir, touch, chmod, tee, or git commit/push/add/merge/rebase/checkout/reset/apply/stash/cherry-pick |
| `acts[].ok` | false if the result is an error (`is_error` true, or a Bash result starting `Exit code`), null if no result was found |
| `acts[].err` | error template: first informative line with paths, quoted strings, hashes, ids and numbers replaced by `<P> <S> <H> <ID> <N>`, 160 characters at most |
| `acts[].result_chars`, `.result_tok` | size of the result text; tokens = chars // 4 |
| `acts[].ws` | working set of this act alone: tokens of earlier results whose keys it shares |

`sessions.jsonl` (one per transcript): `file, folder, job, sid, helper, kind` (`main`, or the helper's `attributionAgent`,
else `helper`), `cwd, n_calls, packet_tok, catalog` (`[kind, name, tokens-or-null]`: instruction file, skill, agent type,
MCP server, deferred tool) and `uses` (`kind:name` to count of acts using it).

## Choices where the design is silent

All are constants or one function in `reader.py` / `counts.py`, so they can change in one place.

1. **Size in tokens** = characters // 4 (no tokenizer in the image). Window, `tokens` and `own` are exact (usage).
2. **Item** = one tool result. It enters the window at the call after the one that made it. **Referred to again** = a later
   act (or the one at the same call as the window it is counted in) shares a key with it: exact match of normalised path
   or URL (`keys`; for Bash, every path-like word, bare file names with a source/doc extension included). Items with no key
   (WebSearch, ToolSearch, a Bash without a path) are never "referred to again": they count as dead, so the dead share is
   an upper bound. Reference in the model's own text is not seen.
3. **Composition at call k**: `catalog` = window of call 1 minus the packet (constant; the fixed start, assumed identical
   across the session); `packet` = characters of the first non-meta user turn // 4 (gone after a compaction); `again` /
   `dead` = items in the window referred to at call k or later / never again; `own` = output tokens (`out`, thinking
   included) of earlier calls since the last epoch start; `other` = the remainder (human turns after the first, system
   reminders and attachments, images, a compaction summary, error in the estimates). `other` is large (see Not covered).
4. **Epoch (compaction)**: a call whose window is under 0.5 of the previous call's starts a new epoch. Items and `own`
   do not cross it. Gradual clearing of old results is not seen.
5. **Working set** of an act = earlier results sharing a key with it (the read-again set); of a call = their union.
6. **Short worker** (D11) = a helper transcript with at most 30 calls (also reported at 10 and 100). Main sessions are never
   short workers. The share is of calls, per job and overall.
7. **Kind of session** for (7) = `main` or the helper's agent type. **Start** = window of call 1; **calls to first state
   change** = `n` of the first call with a state-changing act; **price of a start** = `tokens` summed to and including it;
   **growth** = (last window - first window) / (calls - 1) for sessions with at least 5 calls.
8. **Lapse** = a gap between two calls above the cache lifetime: 3600 s for main, 300 s for helpers (D10.11, "as read there").
   A **waiting session** has a gap above 300 s. **Mistake** = an act with an error result; reported per 100 calls for calls
   1-5 against later, and by window band (0-50K, 50-100K, 100-200K, 200-400K, 400K+; the context limit is not known).
9. **Catalog item p**: items are what the transcript's attachments list at the start (see `sessions.jsonl`). `p_session` =
   sessions using the item / sessions holding it; `p_call` = acts using it / calls in holding sessions. "Used" = the tool
   (deferred tool), the Skill call, the Agent `subagent_type`, any tool of the MCP server, a Read of the instruction file.
   Per group `main` / `helper`.

## Not covered

- The built-in tools' definitions and the platform's system text are not catalog items here (not listed in the transcript);
  rules inside a loaded instruction file cannot be told apart, so that file's p is only "it was read again".
- `other` is about a third of window tokens overall (about 0.36 in main sessions; about 0.24 in sessions under 50 calls).
  Its parts are not separated; 0.3a must not read `catalog + again + dead + own` as the whole window.
- Count (7)'s "first design's counts" are as listed in the design; the cache-read share is of call 1 only.
- Counts (3) to (6) are 0.3a and 0.3b. The records carry what the replay needs (`keys`, `range`, `cmd_words`, `err`, `path`).
- Repositories and commits are not resolved here; `cwd` is in `sessions.jsonl` and each act's `path` is absolute.
- Transcripts growing while read (this session's own) give slightly different totals from run to run.

## Smoke run over all transcripts on this Mac (`~/.claude/projects`), totals only

Files read 716; files with at least one call 715; calls and records 78,945; parse failures: `json` 0, no-id-or-usage 0,
tool result without a call 0, timestamp 0; skipped as `<synthetic>` 159; 23 seconds in the image with the network off.
Records on disk: 81 MB (`calls.jsonl`), 14 MB (`sessions.jsonl`), outside the repository.
DONE 2026-12-03T16:34Z

## Repair of B1

Finding B1 of review-0.4 (the dead share of count (1) was too low).
- (a) `compose` now counts a reference only while the item is still in the window: a reference at call k is ignored if k is after the end of the item's epoch (a compaction came between). Such an item is dead from the call after it was made to the end of its epoch.
- (b) `command_paths` skips a whole `cd`/`pushd` segment, so the folder moved into is not a reference. Extensionless file paths (`/r/Makefile`) still count. A folder named by another command (`ls /r/pkg`) still counts: not changed.
- Tests (hand-made fixtures, failing on the old code, passing now): `test_b1a_item_before_compaction_is_dead`, `test_b1b_cd_folder_is_not_a_reference` in test_reader.py. Whole counts folder: 31 passed.
- `python -m counts recount` cannot show the new shares: it reads the stored `comp` from calls.jsonl, which the old reader wrote. Only `run` over the transcripts recomputes it, so the old and new dead share are not computed here (the review's estimate: long sessions 0.1065 to about 0.16).

DONE 2026-12-03T17:32Z
