# How real large jobs cut under a real plan: the method (sealed before any head runs, 11 December 2026)

From the brief `research-tree/build/briefs/KIT-CUT-MEASURE-2026-12-11.md` (reworked), whose section 1 holds the
owner's words. This file is sealed: its SHA-256, with those of the head's prompt template and the plan's checker, is
in `research-tree/build/KIT-CUT-STATE.md`. A fault found later is written beside it (in `CUT.md`), never into it.

This run measures one input of the formula (how a real plan cuts a real large job). It does not test the formula,
does not measure the plain session's pace, and builds nothing.

## 0. What is fixed before any plan

- **The pass line**: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/final/cut/PASSLINE.md` as it stands.
  Run once more on 11 December from a scratch folder (so the file was not touched): output byte for byte the same,
  `PASSLINE.md` and `passline.json` both.
- **The jobs**: `hono-w1-3`, `core-w2-4`, `black-w2-4` of the first packet, for the reason in the brief's section 3.
- **Three heads a job, nine in all.** Three is the least number of plans that gives a middle and a spread [mine].
- **The authors' change**: the count's own whole-range records, already made by the packet's count
  (`kit-sandbox/runs2/formula/c2/records-{hono,core,black}.jsonl`, one record each, subject "union of ..."; 1,347,
  865 and 795 places, of which 646, 637 and 573 outside tests). Nothing is recounted.

## 1. The head (stages 1 and 2 of the final pipeline, by hand)

The final pipeline's stage 1 (the head reads the request and names the places; a program cuts them, D261) and
stage 2 (the head writes what crosses pieces, D263), with what the carried pipeline puts under them: the cut by
D274 (only a ring is one hand's work; one-way reads are orders), the entry kinds of D276.

- **Prompt**: `C:/Users/User/Documents/projects/research-runs/kit-cut-2026-12-11/tools/head-prompt.template.md`
  (sealed), filled with the job's `request-final.md` word for word by `tools/make-prompt.mjs`. The rule for a lean is
  D157's, in its own words: a link from a body to another definition is a read of its outline; a read of the body only
  where the outline is thin, inheritance ties the bodies, or the outline is computed from the body (D157's fourth case,
  a test asserting a body's output, does not arise: tests are given and are not places). The entry kinds are D276's
  eight. The place is the unit test-by-hand heads used (one top-level definition, a method on its own, one config key),
  so that a plan's places and the count's nodes are like with like.
- **What the head does not do**: it does not cut. It states leans; the program computes the pieces. Chosen so that
  the cut is the program's (D261) and a head cannot shape its leans to a cut it was asked for. Alternative weighed: the
  test by hand's head, which cut into units itself (`UNITS.json`); ruled out because that measures a head's choice of
  units, not the structure of the job under the positions rule.
- **Input**: the base tree with the given tests laid in, made by the job's own `prepare.sh` from the local clone
  (`C2_REPO_URL`, no install), each head in its own folder `w/<job>-h<k>/work` (two commits of history: base, tests
  given). The local clone is removed after preparing, so no copy of the authors' history sits beside a head. Blind to
  the authors' change: the prompt says to read nothing outside the folder; checked afterwards by a program over the
  head's log (section 4).
- **Output**: `PLAN.json` in the fixed form of the template (places with id, file, name, kind, action, leans each
  `{on, what: outline|inside, doubt}`, rewrite; entries with id, kind, text, fixes, readers), passed by
  `tools/validate-plan.mjs` (sealed; it checks form and that every outline read has an entry fixing it), and
  `HEAD-NOTES.md`. Kept as written.
- **Runner and settings**: `tools/run-session.mjs`, `tools/session-settings.json`, `tools/tokens.mjs`, copied unchanged
  from the test by hand: Opus 5.5 at the shipped default effort, web tools denied, no user settings, no MCP, edits
  accepted, Bash, PowerShell, Edit, Write allowed. One head at a time, in the background, not polled, time limit 240
  minutes. Order: `hono-w1-3-h1`, `core-w2-4-h1`, `black-w2-4-h1`; then the counts on those three as the check that the
  programs work on real plans; then h2 and h3 of each job. A head whose plan does not pass the checker by its end gets
  no second session; its plan is counted as it stands if the counting program can read it, and the failure is said.

## 2. The counts on a plan (point 2), by program

Program `kit-sandbox/scripts/v2/formula/final/cut/count-plan.mjs`, output under `runs2/formula/final/cut/`.

- **Graph.** Nodes: the plan's places. An arc from a place to each place it leans on with `what: inside` (a tie, the
  counterpart of a link `judge()` returns as class `dep`). A lean with `what: outline` is not a tie when an entry fixes
  its target (always so in a plan that passes the checker); if none does, it is counted as a tie. Doubtful leans are
  taken as written for the lower figure and counted apart.
- **Weights.** The primary unit is the place: the formula's work is seconds a place times places, and the pass line's
  "share through one hand" is a share of that work. By lines as well, where lines can be had: a place matched to the
  authors' change (section 3) weighs its added lines there (at least 1, as the count's `lines()`), an unmatched place
  the median of the matched ones; marked as an estimate.
- **The figures**, computed by the functions of `chains.mjs` (its `view()`: union-find for connected pieces, Tarjan
  for rings, the heaviest chain over the graph of rings with a ring counted whole), copied into the program unchanged
  but for taking a node list, an arc list and a weight: places; ties; pieces; the largest connected piece's share;
  the largest ring's share (rings: two or more places that reach each other); the heaviest chain's share (a ring
  counted whole); the longest chain in steps; inside the largest piece its ring share and chain share; the largest set
  of places none of which waits for another (the width: the largest antichain of the graph of rings, by Dilworth,
  computed as the rings' number minus a maximum matching on the reachability relation); the share of places that are
  sites of a rewrite entry; entries by kind; leans by kind, with doubts; doubtful leans that are the only tie joining
  two pieces (the doubts that bridge).
- **The lower figure** of a plan is its heaviest chain's share by places (the carried pipeline's one-hand bound,
  D274, the input the pass line is computed on). The largest connected piece's share is given beside it (the final
  pipeline's `g`).
- **Groups** (D262, D274): the units are the rings and the single places. Grown by merging, heaviest crossing first:
  the weight between two groups is the ties between them plus, for each entry, one for each further group that reads
  it (each shared item once for every further piece that reads it); a merge is made only if the graph of groups keeps
  an order (no circle). Merging stops when every group holds at least the floor; a group still under the floor is
  merged into the neighbour of heaviest weight that keeps the order, else into the smallest group that keeps it.
  Floors: 45 places (the design's lowest group, used by the test by hand) and 149 places (three starts' worth at the
  measured pace, the test by hand's figure). Reported: the number of groups, their sizes, the crossing weight, whether
  the graph of groups has an order. A greedy rule, so its number of groups is a lower bound on what an exact
  partition could give; said so.

## 3. Against the authors' change (point 3)

Program `count-authors.mjs` on the three whole-range records, using `measures.mjs`'s `judge()` and `READINGS`
unchanged, both readings (`optimistic`, outlines trusted; `safe`, the cautious one), on the places outside tests (the
pass line's n; config places in) and on code places only (the count's own `code` view), with the same `view()`:
the count's two readings of the same job, beside the plans.

**Matching** a plan's place to the authors' places (node id `file::key`), in this order, each authors' place used at
most once: (1) same file and same key; (2) same key in another file (moved); (3) same file and the same last segment
of the key (`Class.method` against `method`, a config key's last part). The rest is unmatched. Reported: the share of
the authors' places outside tests that the plan names (recall), the share of the plan's places left unmatched, and how
many matched at each step. A place named differently is not a miss in the plan's terms: the authors' change is one
solution.

**The upper figure.** To the plan's own ties are added the authors' links between two matched places that the plan
holds in different pieces where (a) `judge()` under the cautious reading returns `dep` (a body read the plan did
not record), or (b) it returns `entry` (an outline read) and no entry of the plan fixes the target. The heaviest
chain's share on that graph is the upper figure. The same with the optimistic reading is given beside it. Reported:
how many links were added, of which kinds.

**Doubtful links (point 5).** Of the links added under (a), those `dep` under the cautious reading but not under the
optimistic one are the doubtful ones; their number and the part of the gap between the plan's lower and upper
figure they make. The evidence there is (named, not re-run): the traced call pairs for Black; 0 misfits in 1,005
accepted places on the old kit; the join of the test by hand. A sample of 20 such links is judged by reading the
authors' final code only if a job's middle lower and middle upper figures lie on both sides of the pass line.

## 4. Cost, memory and blindness (points 4 and 6)

- **Cost**: the head's seconds (the runner's wall time), tries (the checker's runs that failed before the last OK,
  read from the log; sessions are one each), tokens by `tokens.mjs` (input, cache writes, cache reads, output, once a
  message id), entries and places. Beside it the formula's head time `H350 (n / 350)^betah` at its centre (300 s,
  0.55) and its band (223 to 360 s; 0.3 to 0.8).
- **Recalled from memory** (program `recall.mjs`): the names a plan introduces are, for each place with action
  `create` or `move`, the last segment of its name and the base name of its file without extension when the file does
  not exist in the given folder. A name is recalled if it is among the authors' final names (the keys' segments and
  the file base names of the end commit's tree, from the local clone) and appears as a whole word nowhere in what the
  head was given: the request text and every text file of the prepared folder (the base tree and the given tests,
  `.git` and `node_modules` left out). Count, list, and share of the introduced names. A description, not a verdict.
- **Blindness**: a program reads every tool call in the head's log and lists any path that names a folder outside the
  head's own work folder, other than the checker. Any such read of the codebase clone, another head's folder or this
  repository is said, and that plan is marked.

## 5. Per job, and the verdict (point 7)

For each job, over its three plans: the middle (the median of three) and the range of the lower figure, of the upper
figure (cautious), of the largest piece's share, of the pieces, groups, width and rewrite share. Then against
`PASSLINE.md`, the job's own table of least paces, read at the first column at or above the figure (the columns are
3, 6, 12, 20, 31, 45, 58, 70 %; a figure above 70 % reads "none to 14 s"):

- The job is **out** if at its middle lower figure every kind's row needs more than 10 s a place (14 s or none).
- Otherwise it is **open**; given: the least pace it needs at the middle lower figure and at the middle upper
  figure, for each kind's row and for the assumed kind.

The run's sentence is one of two and nothing stronger: "the split rules the pipeline out on these jobs" if all three
are out; "the split does not rule the pipeline out on jobs of this kind" if at least two are open. With one open and
two out, it says which and adds no sentence.

## 6. Into the formula, unchanged (stage 3)

Program `cut-model.mjs` imports the carried `model.mjs` as it stands, with `passline.mjs`'s settings and its 600
draws a kind (the same seeds): for each plan, `n` = the plan's places, `C` = the codebase's whole check (Hono 275,
Black 424, Vue core 1,256 s), `dq` = the longest chain's steps over the places, `g` once as the heaviest chain's share
and once as the largest piece's share, each at the lower and at the upper figure; `ck` on; `parts` on (4 slots) only
for Black, whose runner (`unittest` through one test file) runs one test after another, off for Hono and Vue core
(Jest, files in parallel workers); `pat` 0, and once more at the plan's rewrite share. For each kind: the gate's route,
the median speed-up at the kind's own pace, and the least pace from the pass line's list that pays. No new formula and
no new curve. Where this exact computation and the reading of section 5 differ, both are given; the verdict is the
section 5 reading.

## 7. Alternatives weighed for the counting

- Lower figure as the largest connected piece (the final pipeline's `g`) instead of the heaviest chain: not taken,
  the carried pipeline's D274 replaced it; given beside it on every plan so the two can be told apart.
- Upper figure with every authors' link between pieces counted as a tie: not taken, an outline read the plan fixed is
  by the design no dependence; it would count the positions rule itself as a fault.
- Matching places by a model's judgment: not taken, a program gives the same answer twice; its unmatched share is
  given.
- Lines as the primary unit: not taken, the formula counts work in places; lines given where they can be had.

## 8. What the result says it cannot show

It does not test the formula; it does not measure the plain session's pace, without which no job is known to pay; the
set holds no single long task that needs thought; a plan's ties are what a head says and what the authors' code
shows, not what pieces written apart would do; three stretches of development of three well-known codebases in two
languages, early history, the models very likely having seen the finished code.
