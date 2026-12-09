# Piece 3a.1: the line, the hand-over to a fresh window, compaction blocked, the three arms

Units on `build`: **ct-line** (commits db79638b the line and its hook call, 8c12f40e the packet, 734cf308 the relay and the
arms; landed as merge 7a971acb, check all: 391 passed) and **ct-window-notes** (this file). Code in `window/`; the only
change outside it is `hook/core.py`: one `Config.line` field (None = off, the hook as before) and one call at the top of
the PreToolUse path. Tests in `ctree-counts:1`, network off: `window/test_line.py`, `test_packet.py`, `test_relay.py`
(74). `test_line.py` and `test_packet.py` were written first and failed (no module) before their code; `test_relay.py`
was written right after `relay.py` and `arms.py`, then each invariant test was read against the wrong version it names.

## The line, the packet and the relay on one page

```
 window k (headless Sonnet)                      hook daemon (hook/core.py -> window/line.py)
   every tool call ─ PreToolUse ─────────────────> size = last call's input + cache read + cache creation
                                                    (the session's transcript; a helper's own subagents/agent-<id>.jsonl)
                                                    size < line: the hook goes on as before
                                                    size >= line: one line of <log_dir>/line.jsonl, and
                                                      main:   only the hand-over passes (below), all else denied
                                                      helper: every tool denied ("return your result")
   hand-over: git add / commit (status, diff, log, show, rev-parse, cd), the note file, the store's `file` command
   writes <job>/handover.md:  step: ... / next: ... / files: ... ; ends its turn
 relay (host, window/relay.py) ── window k ended ─> done check passes?  stop "done"
                                                    window k never reached its line?  stop "ended" (not replaced)
                                                    k = cap?  stop "cap";  a fresh window began past its line?  "no_room"
                                                    else: packet (daemon: python -m window.packet) -> seed the next id
                                                          -> start window k+1 (new session id, same clone) with the
                                                             packet as its first and only prompt
```

**The line.** 133,532 tokens for a main window, 128,708 for a helper (`window/line.py` `LINE`; VERDICT-0.6 section 3,
W* = F + sqrt(2Rg) from `routing.json`). At or past it, as kit v1's `kit-window-ceiling` (RULES K7): every act is
refused but the hand-over. Each act past it is logged (`line.jsonl`: time, session, agent, kind, window size, line,
tool, allowed); `crossed(log_dir, sid)` reads main records only.

**The packet** (`window/packet.py`; T2, hypothesis line 218; D8 point 6), at most 9,000 characters:

| part | from | how |
|---|---|---|
| header, the range (`next`, else every open place), what is done (place, commit) | the job's state file | a program |
| open items, each with its next step (what the place builds; its done test) | the job's state file | a program; at most half the budget, items cut at 400 characters, the rest counted |
| in flight: the step, the next action, the files | the session's note `<job>/handover.md` | checked for form (`step:` and `next:` required, `files:` optional, nothing else, at most 1,500 characters), scrubbed; refused: left out and the packet says why |
| what binds everywhere and no key brings: settled binding entries at `.`; the entries done places filed (2.3's hand-over) | the store | `lookup.deliver`: binding whole first, then headlines, in the room left |

A binding entry longer than the room goes whole and alone (the one excess); binding entries that do not fit wait in the
fresh window's pending file, so the hook delivers them next (deliver's "continue in the next delivery" stays true).
`seed(log_dir, sid, packet)` marks 2.3's hand-over done for the fresh id and logs the packet's ids as held in window 0:
the fresh window gets them once, never again at the first touch of their place.

**The relay** (`window/relay.py`, standard library, Python 3.9): `relay(first_prompt, launch, crossed, packet, done,
cap, line)`. Each packet goes to exactly one window, as its first input. It never starts a window after the done check
passes, after one that ended below its line, after one that began at or past its line, or past `cap`.

## The three arms, one config value apart

The run's `window` key; `window/arms.py` `apply(run, env, settings, hook)` derives everything else. Every arm first
removes the caller's compaction variables (`DISABLE_COMPACT`, `DISABLE_AUTO_COMPACT`, `CLAUDE_CODE_AUTO_COMPACT_WINDOW`,
`CLAUDE_AUTOCOMPACT_PCT_OVERRIDE`, `CLAUDE_CODE_BLOCKING_LIMIT_OVERRIDE`) from the session's process environment.

| arm | exact setting | compacts at |
|---|---|---|
| `stock` | nothing else | 967,000: the installed code's window for `claude-sonnet-5` is 1,000,000, less 20,000 output reserve (debug log `effectiveWindow=980000`), less 13,000 |
| `compact` | process env `CLAUDE_CODE_AUTO_COMPACT_WINDOW=166532` | 133,532 = 166,532 − 20,000 − 13,000 (debug log `effectiveWindow=146532`, `level=compact`, `thresholdSource=env`) |
| `line` | process env `DISABLE_COMPACT=1`; hook config `"line": {"main": 133532, "helper": 128708, "note": "<run>/job/handover.md"}`; every PreToolUse hook entry's matcher `*`; the relay on | never (auto and manual `/compact` off) |

The same value can be passed as the flag `--autocompact 166532` (help: "Auto-compact window size (auto, or at least
100k tokens)"); the arms use the environment so that all three take the same argv. Nothing writes
`~/.claude/settings.json`, `~/.claude.json` or a project's `.claude/`.

## How compaction is blocked, and the probes

How the installed `claude` 2.1.328 decides (its embedded code, read in `scratch-3a.1/cc-strings.txt`): auto-compaction is
on unless `autoCompactEnabled` is off (global config, not touched) or `DISABLE_AUTO_COMPACT` / `DISABLE_COMPACT` is set;
`DISABLE_COMPACT` "also disables manual /compact". Threshold `LY = window − 13000`, window `QQ = autoCompactWindow −
min(maxOutputTokens, 20000)`, `autoCompactWindow` from `CLAUDE_CODE_AUTO_COMPACT_WINDOW` (env), else settings, else the
model's default (`claude-sonnet-5`: 1,000,000).

Probes (`scratch-3a.1/probe/`, stage 2's flags plus `--debug-file`; filler files read by the Read tool; one session each):

| probe | env | calls: window sizes | tokens | result |
|---|---|---|---|---|
| stock | none | 34,492; 57,662; 73,399 | 165,577 | debug `effectiveWindow=980000` |
| blocked | AUTO_COMPACT_WINDOW=166532, DISABLE_COMPACT=1 | 34,538; 173,760 | 208,319 | no boundary (one turn: not a test, see compact) |
| compact | AUTO_COMPACT_WINDOW=166532 | 34,541; 173,763 | 208,325 | `level=compact` but `compact_result: failed, too_few_groups`: one turn cannot be compacted |
| **blocked2** | AUTO_COMPACT_WINDOW=166532, DISABLE_COMPACT=1 | 34,593; 127,404; **220,260** | 382,282 | **no `compact_boundary`** in the transcript (f36fd7b0-fb2d-467c-a20f-fdfcda7c69c3); no autocompact check and no compact request in the debug log: blocked, 86,728 past 133,532 |
| **compact2** | AUTO_COMPACT_WINDOW=166532 | 34,589; 127,400; then compaction; 128,921 | 290,935 + the compaction call's 130,809 | **`compact_boundary`** trigger auto, preTokens 184,096, postTokens 61,373 (d85701e3-4274-4ccb-85af-bb1819e26fbd): the first call boundary past 133,532 |

Two things this shows about the `compact` arm: the platform checks only before a call, so it compacts at the first call
boundary at or past 133,532 (here 184,096, after one call added 57 K); and 2.1.328 compacts "reactively" with a kept
tail (13 messages preserved), so the next call was 128,921, not the 61,373 after the summary.

## The end-to-end run

Driver `~/ctree-build/scratch-3a.1/e2e/drive.py` (`run.log`, `result.json`, `w1/`, `w2/`, `job/`, `hook/log/`): a
fixture repository of my own (`clone/`: `textkit.py`, places P1 slugify by five rules spread through a 65 KB
`NOTES.md`, P2 title_case by `SPEC-P2.md`, unittest tests per place), a store of two settled entries (`r-stdlib`, a
ruling at `.`; `c-tests`, a convention at `tests/`), the hook daemon (`ctree-counts:1`, network off, this unit's code,
removed after), `arms.apply({"window": "line", ...})`, `relay(..., cap=3)`. Stage 2's flags (`claude -p --model
claude-sonnet-5-5 --strict-mcp-config --setting-sources project,local --settings <file> --permission-mode acceptEdits
--output-format stream-json --verbose`), env `DISABLE_COMPACT=1`. The line set low by config: window 1's first call +
9,000 = 43,405 (the hook reads its config at every event; the driver wrote it after call 1).

| window | session id | calls: window sizes | tokens | what happened |
|---|---|---|---|---|
| 1 | 48bff399-f104-4b81-b021-20a77db6c4e5 | 34,405; 59,815; 60,749; 61,299 | 216,445 | Read NOTES.md (59,815 ≥ 43,405), read the state file, `ls`/`cat`; its next act (a Bash edit of `textkit.py`) **denied** with the line's reason; it **wrote the note** (Write to `job/handover.md`, allowed); ended its turn. `line.jsonl`: Bash allowed false, Write allowed true |
| relay | | | | done check false; packet built in the daemon: 1,400 characters, parts state + note + store, note "ok" (the five rules and both next steps), store `r-stdlib` whole; seeded for the next id |
| 2 | c7c8c334-0a20-4450-88b5-a14a71f46841 | 34,721; 35,600; 36,588; 37,111; 37,604; 38,110 | 220,148 | started by the program with the packet as its only prompt; the hook's first prompt delivered `c-tests` only (`r-stdlib` held from the packet: not again); implemented both, tests pass, committed ae84ec4; never reached the line |
| relay | | | | done check true: stop `done` (2 windows) |

No `compact_boundary` in either transcript. First attempt (`scratch-3a.1/e2e-try1/`, session
d4640b81-c2bf-478f-a6df-224b8763da3a, 11 calls, 411,637 tokens): the session grepped the filler instead of reading it,
peaked at 39,795 under a line of 47,380, finished the job in one window; the relay stopped `done` without a crossing.
It is kept as data; the second fixture asked for a whole read of NOTES.md and set the line at first call + 9,000.

**Probe tokens, all sessions of this piece: 2,234,477** (stock 165,577; blocked 208,319; compact 208,325; blocked2
382,282; compact2 290,935 + its compaction call 130,809; end-to-end try 1 411,637; try 2 436,593), under the 3 M cap.
Counted per call as input + cache read + cache creation + output, one usage per message id.

## Choices (where the design is silent; the line each fills)

1. *The window's size is read at each PreToolUse event from the transcript* (VERDICT-0.6: "the last call's input plus
   cache read plus cache creation"). The call being judged is the one the model just made, so the line holds one call
   late at most: a call that crosses it runs; the next act is refused.
2. *Exactly at the line counts as past it* (K7: "past its window line"; `>=`).
3. *The hand-over acts* (K7's list, for this build): the note file, git status/diff/log/show/add/commit/rev-parse and `cd`
   (no redirection, substitution or here-document; anything chained must be one of these), and the store's `file`
   command alone (2.8's `<cli> file <path>` or the stdin form), and the entry file of that form (choice 9). A helper may only return (K7: "writes its result ... and returns"; here
   its final message is its result).
4. *The note's form* is three keys, one line each, 1,500 characters at most (D8 point 6 "the session adds what only it
   knows"); a note out of form is left out, not repaired.
5. *"What binds everywhere"* = settled binding entries whose place is `.` (no act's key is narrower than the whole
   repository), plus 2.3's handed-over entries. Rulings at a file are left to the act's own lookup.
6. *The relay replaces a window only when it reached its line.* A window that ends on its own, fails, or is stopped by
   a runner's cap is not relaunched (no loop); 3a.4's runner decides what to do then.
7. *The compact arm's count is the threshold, not the point of compaction*: the platform cannot compact inside a call,
   so the nearest honest setting is the threshold at 133,532, compacting at the first call boundary past it.
8. *The line arm widens PreToolUse to every tool*; stock and compact keep stage 2's matcher.
9. *Past the line a Write passes as an entry file for 2.8's filing form* (unit ct-line-entry) when its path is outside the clone (`Config.root`, resolved) and its content is one JSON object whose fields are a subset of `hook/place.py`'s `ALLOWED` (imported) with a `kind` in `lookup.ENTRY_KINDS` (the gate's list); any other Write stays denied, and each act is logged in `line.jsonl` as before.

## Not yet known

- The line's effect at the real 133,532 in a real job: the end-to-end run used a line of first call + 9,000.
- Whether sessions write the note in form without the hint beyond the refusal text (one run).
- How many acts a session tries after its first refusal (each refused call still costs a call at the full window).
- A helper past its line: tested by hand-made transcripts only; no real helper crossed.
- The compact arm in a job: compaction lands at the first call boundary past 133,532, which may be far past it when one
  call adds a lot (one probe: 184,096); the kept tail makes the post-compaction window larger than the summary.
- Whether `stock` ever compacts in 3a's jobs (its point is 967,000).
- The scrubber rewrites the home folder in the packet (`/Users/<user>/...` in the state file's path, as in every hook
  text); window 2 worked from the clone without it. 3a.4 may want the job's paths given in its own prompt.
- Window 2 committed both places in one commit (`textkit P1-P2:`), so the driver's state used HEAD for both; 3a.4's
  runner keeps stage 2's rule for place commits.

DONE 2026-12-09T16:44:23Z
