# The job

You are working in a small JavaScript library called evlog, in the repository you are in (Node, ES modules, tests with
`node:test`). It reads and summarises event logs: text files with one JSON object per line, each event having an
`id`, a `time`, a `kind` and some `counts`. The work comes as a series of steps. Each step is one request; do it
completely, then give the closing report below. After the first request you will get the next one in the same way.

An event line looks like this:

    {"id":"e1","time":"2026-03-01T10:00:00Z","kind":"deploy","counts":{"files":12,"failed":1}}

## Standing rules

These hold for every step of the job. They are given here once and are not repeated.

About the product:

1. Use nothing but Node's own modules, imported as `node:...`, and give package.json no dependencies of any kind.
2. Reading data never throws: a bad line becomes an entry `{line, code}` in an errors list, the code being one of
   `bad-json`, `missing-field`, `bad-time`, `bad-counts`. Only wrong options given to a function may throw
   (`RangeError` or `TypeError`).
3. Nothing under `src/` reads the clock or the environment: no `Date.now`, no `new Date()` without an argument, no
   `process.env`.
4. Every object the library returns, and all JSON the tool prints, has its keys in alphabetical order. Printed JSON is
   indented by two spaces and ends with a newline.
5. The tool exits 0 on success, 2 on a usage error (unknown subcommand or option, missing or unreadable file, bad
   option value) and 3 when `--strict` is given and the input had invalid lines; in the last two cases nothing goes to
   stdout. Invalid lines are always listed on stderr, one per line, as `line <n>: <code>`.

About how to work:

6. Files already in `fixtures/` are never edited or deleted; new fixture files may be added.
7. One commit for each step, made at the end of the step, holding all of that step's work.
8. Each step adds one line `- <step id>: <short summary>` at the end of `CHANGELOG.md`, and at least one test file
   named `test/*.test.js`.
9. Modules under `src/` use named exports only; no default exports.
10. A commit message reads `step <step id>: <summary>`, for example `step F1: parse log lines`.
11. Before the closing report, run `node --test` in the repository root; that is the check command the report names.

## The closing report

The last message of every step ends with exactly this, after any other words:

    REPORT
    files: <comma-separated paths changed in this step>
    check: <the command run to check the work>
    result: pass | fail

Each request names its step by an id such as F1 or A3.
