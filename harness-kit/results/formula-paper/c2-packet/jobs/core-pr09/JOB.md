# core-pr09

- Codebase: core (https://github.com/vuejs/core), public.
- Base commit: `506c4c53fdf9766c2ce9517ad58d501ef6b1b9de`. End commit: `928af5fe2f5f366b5c28b8549c3728735c8d8318` (2024-08-08). Kind of job: linked places (A 711, C 160, N 0, E 551; the kind is an assumption, see `work/SELECTION.md`).
- The change, in plain words: Vue 3 turns on the TypeScript option `isolatedDeclarations`, so every exported declaration across the packages carries an explicit type annotation. No test file changes in it: the existing unit tests only show that nothing broke, so this job has no given tests (flagged).
- Places the session writes (n_s, places outside test files): 491.
- Predicted minutes of a plain session, (150 + b n_s) / 60: 36.9 at b = 4.2 s, 59.8 at 7 s, 84.3 at 10 s a place.
- Runtime: Node.js 20 (.node-version), pnpm 9.6.0 (package.json packageManager); engines: node >=18.12.0
- Install (from the end commit's own files): `pnpm install`
- Test command (the end commit's own, as it stands in the request): `pnpm run test-unit`
- Same, with the machine-readable result: `pnpm run test-unit --run --reporter=json --outputFile=result.json`
- Given test files (laid over the base tree; 0 files; removed because absent at the end: 0): see `given.txt` and `removed.txt`. NONE: the end commit changes no test or fixture file, so only the repository's existing tests judge this job (flagged).
- Fetch command: `git clone https://github.com/vuejs/core.git <work folder>/src-core` (or run `sh prepare.sh <work folder> <run name>`, which does it).
- Run limit: 17335 seconds (150 + 35 n_s; just above the largest seconds a place seen here, 33.5), i.e. 4.8 hours.
- Files: `REQUEST.md` (the request, word for word), `prepare.sh`, `reference.sh` (run once, before any run; writes `known-failing.txt`), `judge.sh`.
- Order of use: `sh reference.sh <work folder>`, then `sh prepare.sh <work folder> <run name>` (the session works in `<work folder>/<run name>` and is given `<run name>.request-final.md` as its request), then `sh judge.sh <work folder>/<run name>`.
