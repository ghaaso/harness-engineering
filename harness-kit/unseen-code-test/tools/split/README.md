# tools/split: the heads of a split

A split starts with a head: a session that reads the request and the code and writes a plan of the job's places, what
each leans on, and the entries that cross between places, in `PLAN.json`. A program then counts from the plan how the job
falls apart into pieces. Three heads a job, one at a time, each in its own prepared folder.

Files: `head-prompt.template.md` (the prompt, word for word from the run that made the cut here), `make-prompt.mjs`,
`validate-plan.mjs` (the cut run's checks, unchanged; only a usage message for no argument was added).

Steps, for a job already prepared as in `../run/README.md`:

1. Three fresh run folders: `node ../run/prepare.mjs <job> <work root> <job id>-h1`, then `-h2`, then `-h3`.
2. The prompt of each: `node make-prompt.mjs <work root>/<job id>-h1/request.md <work root>/<job id>-h1/prompt.md`.
3. Run the heads one after another, never together:
   `node ../run/run-session.mjs head-h1 <work root>/<job id>-h1/work <work root>/<job id>-h1/prompt.md 240`.
   The head ends with `HEAD DONE <number of places>` after `PLAN.json` passes `node validate-plan.mjs PLAN.json`
   (the prompt gives the head the path to it).
4. Count the plan with `../count/` and `../formula/`; their README says how.

The head does not write the change's code and does not run tests. The upper figure of the split reads the three plans.

DONE
