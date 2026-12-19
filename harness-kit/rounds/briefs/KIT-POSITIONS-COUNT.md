# Brief: the positions count, with no model (kind build, model Sonnet)

Deliverable: `research-tree/build/units/kit-positions/COUNT.md`

The owner's words outrank this brief. They are verbatim in `research-tree/build/KIT-SANDBOX-PLAN.md` (the blocks
headed "His words"). He approved on 10 December 2026: the sandbox directory beside this repository, and downloads of
up to three open-source codebases and the tools to map them, each named with source and size before it is fetched.

## What it is for

The kit's final design is fast only where a job's pieces can be written side by side. Whether real changes come
apart that way has never been counted. You count it on real code, with programs only: no model reads or writes code
for the count. A second session is working out how to give code positions from learning material; your numbers tell
it which tangles are real. You measure the codebases; you do not test the design.

## Set-up

1. The sandbox: `C:\Users\User\Documents\projects\kit-sandbox`, its own git, no remote. Before anything else in it,
   install the tier hook there (`bash tools/ensure-tier-hook.sh <that directory> --force`, run from this repository;
   record r57-0026). Scripts in Node (v24 is on the path; Python is not). Codebases are cloned beside the sandbox,
   in `C:\Users\User\Documents\projects\kit-sandbox-codebases\`, never inside this repository.
2. Choose three open-source codebases by these rules, not by taste: an open licence; by three different teams; of
   clearly different sizes; in at least two programming languages; each with a long history of changes that touch
   several functions or types at once; each in a language for which a standard, widely used indexer exists that
   runs offline and gives definitions and references. Write each one's name, web location, size, licence and why it
   meets the rules into your state file **before** cloning. At most 1 GB in all; the tools at most 1 GB in all, each
   named the same way first. No project name, path or code of the owner's goes into any request.

## The count

Read the design's cut first: `harness-kit-final/ARCHITECTURE.md` section 5 (what a place is, when two places are
independent, the four removals before grouping, what an island is, the bound 1/h).

For each codebase, over its recent history, take the changes that touch three or more places (a place: the body of
a function or method, a type's shape, one entry of a list, one key of a non-code file) and are not merges, pure
renames or pure reformatting. At least 100 changes a codebase where the history has them; more if an hour of the
PC's time allows. For each change, at the state of the code just before it:

- the places it touched;
- the links among those places, from the indexer: a call, a use of a type, a read of something another place writes;
- the pieces that stay connected, and the largest one, as a share of the places and as a share of the changed lines;
- the kind of link that holds the largest piece together: a shared type, a function many places call, a list many
  places add to, configuration, a true flow of data from one touched place into another;
- the longest chain of true dependence.

Then the same three more ways, each reported apart: (a) with the design's removals applied wherever a program can
tell they apply, saying which of the four you could and could not apply by program; (b) with links of joint change
in the history added; (c) with the places grouped by file in place of by function, as the coarsest view.

Say plainly what the indexer cannot see (links made at run time, names built from strings, configuration read by
code) and how you know how much that is.

## What comes back

- In the sandbox: the scripts, one line per change in a `.jsonl` file, and the run log.
- The deliverable: per codebase and over all, the spread of the largest piece's share (not only an average), the
  kinds of link behind it, the gain from each of the three other ways, the bound 1/h that each gives, ten changes
  shown in full as examples (the best, the worst and some from the middle), and what was not measured. Every number
  with how it is known. No judgment of the design.

## Limits

token limit 8 M (expected about 5.5 M, basis r57-0173 r58-0104)

Your state file: `research-tree/build/KIT-POSITIONS-COUNT-STATE.md` (your `Session` line, a line `Cap 8 M tokens`,
the meter reading, every download with source and size, where you stand). You write that file, the deliverable and
the sandbox; nothing else in this repository. Nothing is installed outside the sandbox directories. Keep each shell
call under 240 s; longer runs go in the background with a log. End your processes before you report. If a gate
refuses a call, do not work round it: note it and go on. If the work would pass the limit, stop and ask him with
"cap:".

Done: the deliverable ends with `DONE`, written last, and your report to him says in plain words how far real changes
come apart, the answer first, short.
