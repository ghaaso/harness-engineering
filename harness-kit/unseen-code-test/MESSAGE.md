# The message the owner sends

Text to send, as it stands (the owner may change the greeting):

> I've put the design of the kit, everything we found since your kit v3 test, and a plan for testing it on your own
> projects into one folder on my branch. The point: your code is code the models have never seen, so it tells us how
> much slower a plain session is there than on open-source code, and whether the design pays at all on such code.
> Start with README.md in the folder; it has the order of the steps, what each costs in tokens and when to stop.
> Everything you need is in it, and what is open is yours to decide. Only numbers and run sheets come back, on a
> branch of yours: none of your code, names or logs. The predictions file is sealed by my commit; please read it only
> after your runs if you can.

Commands to fetch the folder (no checkout of the branch needed):

    git clone https://github.com/ghaaso/harness-engineering.git      # or, in a clone you have: git fetch origin
    cd harness-engineering
    git fetch origin bilal/build
    mkdir -p ../unseen-code-test
    git archive origin/bilal/build harness-kit/unseen-code-test | tar -x -C ../unseen-code-test --strip-components=2
    git log -1 --format=%H origin/bilal/build -- harness-kit/unseen-code-test/PREDICTIONS.md   # the sealing commit

Then open `../unseen-code-test/README.md`.

DONE
