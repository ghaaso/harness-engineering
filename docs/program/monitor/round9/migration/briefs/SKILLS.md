# Brief: find and vet skills for Rust builders (collect, Sonnet)

token limit 4 M (expected about 2.8 M, basis r57-0188)

You are one of three helpers doing this search **independently**. Do not read `migration/skills/` files other than your
own, and do not look for the others' results. Agreement between independent searches is the point.

## The owner's words (they outrank this brief)
> the skills from GitHub, if they are worth looking for, I'd recommend spawning like multiple lots of Sonnet subagents,
> unbiased. By the way, to find the specific well-reviewed or like having good user feedback, Rust skills or Microsoft
> build skills that arm our builders with the right uh, power or whatever, like the skills to be able to go through
> this smoothly and nicely.

> we have to also consider whether Sonnet would be good for this application or not. Is this a good enough model? And
> especially if we need some sort of skill online or in GitHub that is has a very good has good user feedback, so that
> we know that our coding agents will be well informed enough and have the skill to be able to actually to perform this
> task and be able to achieve the end product implementation and goal.

## What the builders will build (for judging relevance only; never put any of this in a search)
A small Windows desktop program, in three levels: (1) a Rust program with its own window (Tauri 2, WebView2) around an
existing HTML/JavaScript canvas picture; it reads JSON-lines log files from disk, watches them live, keeps a store,
serves the files and a live feed to the window, and installs in one step; (2) the picture's logic moved to Rust compiled
to WebAssembly (wasm-bindgen), drawing the same shapes; (3) short-lived command-line programs started on every tool call
of an AI coding agent (start-up time matters), replacing Node scripts. Windows 11, MSVC toolchain. Builders are AI coding
agents (Claude Code, Sonnet and Opus models).

## What to find
Skills or rule sets written **for AI coding agents** (Claude Code / Agent Skills `SKILL.md` packages, plugins, `CLAUDE.md`
or `AGENTS.md` rule files, Cursor rules and similar) that would help them do this work well, in four areas:
1. Rust in general (idioms, error handling, ownership, clippy, testing, unsafe avoidance, performance).
2. Tauri 2 desktop apps (commands, IPC, events, capabilities and permissions, packaging and installers on Windows).
3. Rust to WebAssembly (wasm-bindgen, wasm-pack, canvas drawing, the JavaScript boundary).
4. The Microsoft build toolchain for Rust on Windows (MSVC Build Tools, linker, Windows SDK, signing installers).
Official guides written for people count only if no agent skill covers the area; mark them as such.

## Your starting point (all three helpers cover all four areas; only where you start differs)
- Helper RSK1: start from GitHub search (`gh search repos`, `gh search code`, topic pages) for SKILL.md and agent rules.
- Helper RSK2: start from skill directories and marketplaces (Anthropic's own skills repository and plugin marketplaces,
  community lists of Claude Code skills, "awesome" lists) and the publishers' own documentation sites.
- Helper RSK3: start from where users talk about them (issues, discussions, forum and blog reports of using such skills
  with coding agents), then go to the sources. RSK3 also writes a section "Toolchain to install": for rustup, the Rust
  stable toolchain (msvc target), the Microsoft C++ Build Tools with the workload Rust needs, the Windows SDK, WebView2
  (whether Windows 11 already has it), the Tauri CLI, wasm-pack or wasm-bindgen-cli, and the wasm32 target: the official
  download source (URL), the download size and the installed disk size, each quoted from the official page with its date.

## How to judge each candidate (read it in full first)
Read the skill's actual text in full (the SKILL.md and the files it loads). The web fetch tool returns a short summary,
not the page: to read a file in full use `gh api repos/<owner>/<repo>/contents/<path> --jq .content | base64 -d`, or
`curl -sL --ssl-no-revoke <raw URL>` to standard output. Never clone, never save a download to disk, never run or
install anything (CLAUDE.md rule 3).
For each: publisher (who, official or not), upkeep (last commit and release dates), users (stars, installs where shown,
open and closed issues, what users report going wrong), the versions it targets (Tauri 2 or 1, Rust edition, current
wasm-bindgen), whether its advice is correct (spot-check two claims against the official docs), its size in bytes
(whole package, for his install approval), its licence, and a verdict: recommend, recommend with changes, or reject,
with the reason. Prefer few strong candidates over many weak ones; a skill that is stale, wrong for Tauri 2, or a thin
wrapper is rejected with one line.

## Rules
- Privacy (CLAUDE.md rule 4): searches use generic words only (for example "Rust SKILL.md Claude Code", "Tauri 2 agent
  rules"). No project name, path, file name, person's name or code from this repository in any search or request.
- Quote sources exactly, with URL and the date you read them. Say plainly what you could not read or check.
- Call budget: about 70 tool calls. Stop earlier when the four areas are covered.
- Write only your own file: `docs/program/monitor/round9/migration/skills/<your helper id>.md`. Its shape:
  1. Candidates, one block each (the fields above). 2. Your top pick per area, with the reason. 3. What you found no
  good skill for. 4. (RSK3 only) Toolchain to install. 5. Your tokens: last, run
  `node research-tree/build/tools/tokens-self.mjs "<your helper id>"` and put its output in the file.
- Your final reply: under 150 words: the file path, your top pick per area, your token figure.
