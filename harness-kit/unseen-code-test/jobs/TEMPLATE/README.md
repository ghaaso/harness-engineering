# Turn a stretch of merged changes in your repository into a job

A job is what one plain session is asked to do and what judges it. Tools: `../../tools/run/` (read its README first).
Choose a stretch that a plain session does not finish in minutes and that is code the models have not seen (your own
repository, not open source); the road in `../../ROAD.md` says how many and how long.

1. Copy this folder to `jobs/<job id>/` (the id is the only name that appears in the numbers).
2. Make a clone of your repository for the test and keep it where no session is started. Pick `base` and `end`: the
   commits before the first and at the last of the merged changes you want. Put both full hashes in `job.mjs`.
3. `REQUEST.md`: the request is the merged changes' own texts, in order, oldest first, word for word. Keep the lead
   and the closing lines of the template. Do not summarise, reorder or add what the authors did not write.
4. `given.txt`: the test files of the end state that fail on the base and pass at the end. Start from the end state's
   test files that changed in the stretch. Prove the list by two runs: `reference.mjs` on the end commit (they pass or are
   in the list of tests that fail anyway), and a base run: `prepare.mjs` then `judge.mjs` on the untouched run folder
   (they fail). A given test that passes on the base does not judge the change: take it out. List in `removed.txt`
   the files of the base tree that are absent at the end and would otherwise stay (old test files in a moved place).
5. `IMAGE.md` and `ENV-NOTE.md`: fill the templates, `node ../../tools/run/image.mjs <job> --build`. Set `build` when the
   tests load a built package. Set `test.command` and `test.results`.
6. `node ../../tools/run/reference.mjs <job> <work root>`: writes `known-failing.txt`, the tests that fail on the end
   state itself. Look at them: if a large part of the suite is there, the image or the command is wrong.
7. Count the places (`../../tools/count/`) and write `places`; measure `check` (the seconds of the reference run's build
   and tests) and write it.
8. Nothing of the end state or its history may be within the run folder's reach: `prepare.mjs` makes two commits and no
   remote, and takes only the given tests from the end commit. Check the run folder with `git log` and `git remote`.

Every data file here ends with a line `DONE`; the tools drop it when they read.

DONE
