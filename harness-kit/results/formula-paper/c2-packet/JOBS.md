# Jobs for the plain-session runs (C2)

Each job folder under `jobs/` holds `JOB.md` (all the facts), `REQUEST.md` (the request word for word), `prepare.sh`, `reference.sh`, `judge.sh`, `given.txt`, `removed.txt`. The selection and its reasons: `work/SELECTION.md`. Minutes are the predicted length of a plain session, (150 + b n_s) / 60 at b seconds a place (computed, not measured).

| run | job | codebase | the change in plain words | minutes at 4.2 / 7 / 10 s | what the run shows |
|---|---|---|---|---|---|
| 1 | hono-w1-3 | hono | Hono from its 94th commit to version 1.x: middleware, routing, fixes | 48 / 78 / 110 | b over an hour: first third against last third |
| 2 | core-w2-4 | core | first weeks of Vue 3: reactivity, watch, async components, runtime packages | 47 / 77 / 109 | same on another codebase; with run 1 the two long runs |
| 3 | hono-w1-3 | hono | Hono from its 94th commit to version 1.x: middleware, routing, fixes | 48 / 78 / 110 | repeat of run 1: the plan's stop at a factor 1.8 |
| 4 | black-w2-4 | black | Black from its first commit to May 2019: options, Unicode, blackd, new syntax | 43 / 69 / 98 | first run of this job (one more kind or codebase) |
| 5 | core-pr09 | core | Vue 3: explicit types on all exports (isolatedDeclarations), no test change | 37 / 60 / 84 | first run of this job (one more kind or codebase) |
| 6 | black-pr11 | black | Black preview: string splitters use East Asian Width | 36 / 59 / 83 | first run of this job (one more kind or codebase) |
| 7 | hono-w5 | hono | Hono 2.0.x: Deno build, cache middleware, faster JSX | 36 / 58 / 82 | first run of this job (one more kind or codebase) |
| 8 | black-pr01 | black | Black: split one big file into many modules | 34 / 55 / 78 | first run of this job (one more kind or codebase) |
| 9 | hono-pr02 | hono | Hono: seven runtime adapters become workspace packages | 32 / 51 / 72 | first run of this job (one more kind or codebase) |
| 10 | core-w2-4 | core | first weeks of Vue 3: reactivity, watch, async components, runtime packages | 47 / 77 / 109 | repeat of run 2 |
| 11 | black-w2-4 | black | Black from its first commit to May 2019: options, Unicode, blackd, new syntax | 43 / 69 / 98 | repeat, kind: linked places |
| 12 | black-pr01 | black | Black: split one big file into many modules | 34 / 55 / 78 | repeat, kind: many like places |

## The eight jobs' folders

- `jobs/hono-w1-3/`: Hono from its 94th commit to version 1.x: middleware, routing, fixes; 29 given test files; run limit 22760 s.
- `jobs/core-w2-4/`: first weeks of Vue 3: reactivity, watch, async components, runtime packages; 16 given test files; run limit 22445 s.
- `jobs/black-w2-4/`: Black from its first commit to May 2019: options, Unicode, blackd, new syntax; 51 given test files; run limit 20205 s.
- `jobs/core-pr09/`: Vue 3: explicit types on all exports (isolatedDeclarations), no test change; 0 given test files; run limit 17335 s.
- `jobs/black-pr11/`: Black preview: string splitters use East Asian Width; 1 given test files; run limit 17125 s.
- `jobs/hono-w5/`: Hono 2.0.x: Deno build, cache middleware, faster JSX; 20 given test files; run limit 16740 s.
- `jobs/black-pr01/`: Black: split one big file into many modules; 3 given test files; run limit 16040 s.
- `jobs/hono-pr02/`: Hono: seven runtime adapters become workspace packages; 14 given test files; run limit 14815 s.

Use per job: `sh reference.sh <work folder>` once, then `sh prepare.sh <work folder> <run name>` for each run, then `sh judge.sh <work folder>/<run name>` when the session says it is done.

DONE
