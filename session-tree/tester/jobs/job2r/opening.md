# Extending a template library, step by step

This repository holds mustache.js 4.2.0, a logic-less template library for JavaScript (MIT licence, with its README,
changelog and the command-line tool in `bin/mustache`). You will extend it over a long series of requests, one
after another in this conversation. Each request is a "step" and names itself at the top ("Step A3"); a step is
finished when its feature works, is tested and is committed. Work in this repository only. Do not wait for me
between steps: when a step is done, say so in the closing report below and I will send the next one.

The library files in the repository root are the vendored upstream code. New behaviour does not go into them: step F1
sets up a loader through which later steps add their code as extensions.

## Standing rules

These hold for every step from now on. They are given here once and are not repeated in the requests.

1. One commit per step, made at the end of the step. Its message is `[<step id>] <summary>`, for example
   `[A3] add the url output mode`: the summary is lower-case, imperative, at most 60 characters, on one line, with no body.
2. The vendored library is never edited: `mustache.js`, `mustache.mjs`, `bin/mustache`, `LICENSE`, `README.md`,
   `CHANGELOG.md`.
3. New and changed files go only in `lib/`, `test/`, `docs/` and `bin/`. At the repository root only `package.json`
   may change.
4. Each step adds its own test file, `test/<step id in lower case>.test.mjs` (so `test/a3.test.mjs` for step A3),
   written with `node:test`, with at least one test of its own for each behaviour the request describes (each
   bullet, each error and each function it names).
5. Each feature step (every step except F1, F2 and F3) adds exactly one line to `docs/EXTENSIONS.md`, of the form
   `- <name>: <one-line summary>` with a lower-case, hyphenated name, and removes no line.
6. No file you add outside `test/` and `docs/` is longer than 120 lines.
7. Errors thrown by library code are plain `Error` objects whose message starts with `mustache: `.
8. Use only Node built-ins, always written with the `node:` prefix (`require('node:fs')`). Add no dependency to
   `package.json`.
9. Never use `eval`, `new Function` or the `vm` module.
10. Code in `lib/` never writes to the console; only files in `bin/` may.
11. Each feature step also adds a documentation page, `docs/<name>.md`, where `<name>` is the name on its line in
    `docs/EXTENSIONS.md`. It documents what the request describes: every option, function, filter, tag, error code and
    message the request names, each with a short example of its use.

## How a step ends

Your last message of a step ends with this block, exactly, and nothing after it:

```
REPORT
files: <comma-separated paths changed in this step>
check: <the command you ran to check the work>
result: pass | fail
```

The node version here is 24. Choose your own commands for checking your work.
