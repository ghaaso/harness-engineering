# The positions count (no model): state

Session 8e9778d7 (Sonnet, kind build; started by the session that planned the sandbox; transcript id `8e9778d7-f25d-4332-95a7-94a9d9f5d494`)

Cap 8 M tokens (expected about 5.5 M; basis r57-0173, r58-0104). If the work would pass it: stop and ask with "cap:".

Brief: `research-tree/build/briefs/KIT-POSITIONS-COUNT.md`. His words: `research-tree/build/KIT-SANDBOX-PLAN.md`, the blocks headed "His words". Deliverable: `research-tree/build/units/kit-positions/COUNT.md`.

Meter, as read by the session that started this one at 11:35 UTC on 10 December 2026: five-hour 62 % (reset 12:30 UTC), weekly 16 % all models. Later readings are added below under "Meter".

## Where things are

- Sandbox (own git, no remote, tier hook installed 2026-12-10 11:36 UTC by `tools/ensure-tier-hook.sh --force`): `C:\Users\User\Documents\projects\kit-sandbox` (scripts in `scripts/`, tools in `tools/`, runs and logs in `runs/`).
- Codebases (never inside this repository): `C:\Users\User\Documents\projects\kit-sandbox-codebases\`.
- Nothing is installed outside these two folders (the npm cache is inside the sandbox's `tools/`). The one thing used from outside is the Python 3.13 that `uv` already holds on this PC (not installed by this session), put on the path of the indexer's own process only if the Python indexer asks for it.

## Downloads (each named with source and size before it is fetched)

### Tools (npm registry, `--ignore-scripts`, into `kit-sandbox/tools/`)

| tool | source | what it is | size (registry's unpacked size; the dependencies come with it) | licence |
|---|---|---|---|---|
| `@sourcegraph/scip-typescript` 0.6.2 | https://registry.npmjs.org/@sourcegraph/scip-typescript | the standard SCIP indexer for TypeScript and JavaScript: definitions, references and write/read roles, offline | 0.54 MB itself; with the TypeScript compiler and protobuf library it brings, expected under 100 MB | Apache-2.0 |
| `@sourcegraph/scip-python` 0.6.8 | https://registry.npmjs.org/@sourcegraph/scip-python | the same for Python (built on Pyright) | 20.3 MB itself, Pyright included | MIT |

Together expected under 150 MB against the 1 GB bound. **Measured after the install (11:39 UTC): 71 MB of modules and 74 MB of npm cache, 145 MB in all, inside `kit-sandbox/tools/`.** Both ran on texts written for the test (a few lines of TypeScript and of Python) and gave definitions, references and the range each function or class takes up. Two facts from that: (1) `scip-python` 0.6.8 stops at once on Windows (`new RegExp(path.sep)` with a lone backslash); the sandbox's own copy of its bundle was patched in one place (the separator escaped; the original kept as `scip-python.js.orig`), and it runs with an empty environment file (`--environment`, `[]`) because no `pip` is on the path; (2) neither indexer marks writes (every use that is not a definition has role 0 or "read"), so a write is read off the source text next to the use (an assignment sign after it). Both are listed in the deliverable under what the indexer cannot see.

### Codebases (named before any clone; sizes are GitHub's whole-repository size with history, read 11:41 UTC from the public API without signing in)

| | codebase | web location | whole size | licence | team | language | why it meets the rules |
|---|---|---|---|---|---|---|---|
| small | Black | https://github.com/psf/black | 9.2 MB | MIT | Python Software Foundation | Python | open licence; the formatter's source is small (about 15 K lines, to be counted after the clone); history since 2018 with many changes across several functions of the line generator, the linegen and the parser; Python has a standard indexer (`scip-python`) |
| medium | Hono | https://github.com/honojs/hono | 10.7 MB | MIT | the Hono organisation | TypeScript | open licence; a web framework of tens of thousands of lines with its tests in the tree; history since 2021 with many changes across several functions and types; `scip-typescript` |
| large | Vue core | https://github.com/vuejs/core | 50.9 MB | MIT | the Vue organisation | TypeScript | open licence; a monorepo of over a hundred thousand lines with tests; history since 2018 (this repository since 2018); the root TypeScript configuration maps the packages to each other, so the indexer follows links between packages without installing anything |

Three teams, three sizes (to be counted after the clone and written below), two languages (Python, TypeScript). Whole clones with history: 70.8 MB in all against the 1 GB bound.

**Reserve, not cloned unless a chosen one fails the history rule or the indexer** (and then it takes that one's place, so the number stays three): Scrapy, https://github.com/scrapy/scrapy, 34.0 MB, BSD-3-Clause, Python.

## Meter

- 11:35 UTC (from the session that started this one): five-hour 62 %, weekly 16 % all models.
- 11:55 UTC (read by this session): five-hour 68 % (reset 12:30 UTC), weekly 17 % all models, 25 % Fable. This session's window then held 259 K tokens.

## Final state (about 12:50 UTC on 10 December 2026): DONE

- Deliverable written: `research-tree/build/units/kit-positions/COUNT.md` (ends with DONE). 900 changes (the newest 300 qualifying in each of Black, Hono, Vue core); the four views, the cross-check, the ten examples, the four removals, what the indexer cannot see, what was not measured.
- Sandbox work committed in the sandbox's own git (`76d917c`, local, no remote); the scripts, the one-line-per-change files (`runs/<name>/results.jsonl`, `detail.jsonl`), the run logs and `runs/report.md` are there. Nothing pushed; nothing in this repository changed except this file and the deliverable.
- One fault found by checking example 5 against the code and repaired before the final run: a function declared as a constant was read as data, so calls into it were missed. The whole count was rerun; every number in the deliverable is from the repaired program. Example 3 was checked after the repair (its calls are in the source).
- No gate refused a call. No process of this session is left running.
- Meter at 12:50 UTC: five-hour 0 % (a new window began at 12:30), weekly 18 % all models, 26 % Fable. This session's window ended at 388 K tokens. The token count against the 8 M cap could not be read from a gauge; counted with cached reads at their small weight, the session's spend is about 3 to 4 M (about 120 calls, window 20 K to 388 K), under the 5.5 M expected; counted with every cached read in full it would be far more, which no builder in this tree is held to. If that reading is not the one the cap uses, this is the line to correct.

## Where I stand at 12:00 UTC (kept from before)

- Cloned (11:44 UTC): black 18 MB, hono 18 MB, core (Vue) 45 MB on disk; whole size 81 MB; with the tools 226 MB against the 1 GB bounds.
- Scripts in `kit-sandbox/scripts/`: `lib/places.mjs` (places of a file and of a change, by a parser and token comparison), `lib/git.mjs`, `lib/scip.mjs` (reads an index), `lib/graph.mjs`, `history.mjs` (every commit's places), `select.mjs`, `index-states.mjs` (indexer on the state before each change), `analyse.mjs` (links, pieces, the four ways), `report.mjs`.
- History pass done for all three (2570, 2950, 3000 non-merge commits): changes with three or more places, not pure rename or reformat: black 839, hono 1644, vue core 1467.
- Indexing the state before the newest 150 qualifying changes of each is running (black 5 at a time, about 50 s each; hono and core about 11 to 16 s each); then the analysis runs by itself. Logs in `kit-sandbox/runs/logs/`.
- Not yet: the full result, the ten examples checked against the code, `COUNT.md`.
