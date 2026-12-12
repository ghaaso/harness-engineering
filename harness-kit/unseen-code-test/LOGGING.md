# What you keep, what you push, and where

## The rule both ways

Your code, file names, paths, commit ids and transcripts stay on your machine. What you push is numbers and run
sheets only: the tools compute the numbers from your transcripts and run records on your machine. Name each job by a
letter of your choosing and its kind of work in general words (for example "B-W1, stretch of 20 merged changes in a
web service"). Before every push, read each file you add once: no name of your project, no path, no code, no commit
id, no e-mail address.

## Keep on your machine (do not push)

For every run, in a folder outside every repository: the transcript or transcripts (the `.jsonl` files under
`$CLAUDE_CONFIG_DIR/projects/<the entry for the run folder>/`, with any `subagents` folder), the stream and record
written by `run-session.mjs`, the snapshot log folder, the judge's output, the request file. These are the evidence
behind your numbers; keep them until the road is finished and its results are written up.

## Push

Your own branch of this repository, made from `main` (the name is yours; `work/unseen-code-results` is a fitting
one). One folder per run:

    unseen-code-results/<NN>-<job letter>-<step>-<first|second>/
        RUN-SHEET.md     (the template below)
        numbers.md       (written by tools/run/numbers.mjs, read once by you before the push)

`NN` counts your runs from 01; `step` is `anchor`, `pace`, `plan`, `route` or `plain4`. Once a job is chosen, also
`unseen-code-results/jobs/<job letter>.md`: its kind of work in general words, its counted places, the size of its
suite and its whole check's seconds, how its judge was proved (how many given tests fail on the base and pass at the
end, how many fail anyway), its pass line, and for each plan the lower and upper figures. The seal of step 4 is the
commit that adds a job's sealed figures, pushed before its first route run.

Before the commit: `git check-ignore -v` on every file to be added must print nothing. Then:

    git fetch origin main
    git checkout -b work/unseen-code-results origin/main     # first time only
    git add unseen-code-results/<folder>
    git commit -m "Unseen-code run <NN> <job letter> <step>: <outcome>"
    git push -u origin work/unseen-code-results              # later runs: git push

Push after every run, before the next one starts.

## Times

All UTC to the second (`date -u +%Y-%m-%dT%H:%M:%SZ`). Times and token counts come from the clock, the run record
and the transcript, counted by the tools, never from what a session says about itself.

## Run sheet template (RUN-SHEET.md)

    Job (letter and kind of work):
    Step and run: (anchor / pace / plan / route / plain4; first or second)
    Machine: (model, chip, memory, operating system version; Docker and node versions)
    claude --version:
    Model id:
    Start (UTC):
    Each stop (UTC), each resume and its text:
    End (UTC):
    Outcome: (finished / unfinished at the run limit / declined)
    Judge result: (FINISHED, or NOT FINISHED and how many tests fail beyond the known-failing ones)
    From numbers.md: T, first edit, turns, tokens (input / cache creation / cache read / output / total), b, b1
    Counted places n and the whole check's seconds:
    Isolation checks (PROTOCOL.md section 7): what was searched, what was found
    Other load on the machine during the run:
    Anything odd:

DONE
