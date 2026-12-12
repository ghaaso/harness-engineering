# Brief: read graph partitioning and optimisation theory in full, then recheck the positions design (kind analyse, model Fable)

Deliverable: `docs/program/hypotheses/KIT-POSITIONS-RECHECK-2026-12-10.md`

token limit 13 M (expected about 10 M, basis hc1-0110)

The cap for the whole job is 15 M (state file). His words are in `research-tree/build/KIT-GRAPH-THEORY-STATE.md`
(section "His words") and outrank this brief. Read first: `CLAUDE.md`, that state file, this brief.

## The goal

He asked whether the positions graph is the most optimised form for our use and whether we can do better, and then:
"not just against alternatives, what if you missed things". The positions design read one course's partitioning notes
in part. Read the fields of graph partitioning and graph optimisation in full, from teaching material, yourself (rule
9: no helper reads for you, no summary is a basis). Then recheck every decision of the design **for what it missed**,
not only against the alternatives it listed: a mechanism from these fields that would give more independent pieces,
fewer orders, a smaller part to write first, or a cheaper or truer graph.

## Read before the material

- `docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md` (the design, decisions D155 to D164) and
  `docs/program/learning/MECHANISMS-CODE-POSITIONS.md` (what it read).
- `research-tree/build/units/kit-positions/COUNT.md` sections "The answer", R2c, R5, R6, R7 and the last two sections:
  900 real changes cut by program. Code places only, the typical change is one piece (median bound 1.02, 1.67 after the
  final design's removals); what holds the piece after the removals is calls into changed bodies and flows of data.
  The design's own rule (a link counts only if the linked-to place changed its signature; types split by field) was
  **not** counted. Running that variant is an experiment: name it, do not run it.
- `research-tree/build/KIT-POSITIONS-STATE.md`, section "The count beside section 8".

## The material

A starting list, not a closed one. Each source must pass rule 9's scope test (its scope equal to or wider than the
part of the task it is for); replace any with wider teaching material if you find it; add what the fields show is
missing. Write source, address, bytes, what was read and why the scope fits in the state file's table before you rely
on it. Teaching material needs no word from him (rule 3), its download included.

- Graph partitioning as a field, graphs and hypergraphs: the survey chapters "Recent Advances in Graph Partitioning"
  (Buluç, Meyerhenke, Safro, Sanders, Schulz; book Algorithm Engineering, 2016) and "More Recent Advances in
  (Hyper)Graph Partitioning" (Çatalyürek and others, 2022), open copies on arXiv; Berkeley CS267 part 2 on spectral
  partitioning (lines before 585 of the copy already on disk).
- Cuts, flows and separators; depth-first search, strong components and order: Jeff Erickson, "Algorithms", chapters on
  depth-first search, maximum flows and minimum cuts, and applications of flows and cuts (the book's own PDFs; an
  earlier try got a web page instead of the file).
- Breaking cycles (feedback vertex and arc sets), tree decompositions and nested dissection, task-graph scheduling
  (work, span, greedy schedules), community detection (Mining of Massive Datasets, chapter 10; it timed out twice
  before: fetch it by byte ranges).
- On disk and not yet read, both on the design's weak points: Møller and Schwartzbach, "Static Program Analysis"
  (chapters on call graphs, control flow for higher-order and object code, pointers) and Nielson and Nielson, "Type
  and Effect Systems", in `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/` (`spa`,
  `nielson-b`).

Fetch with the recipe of the memory notes on fetching and slow downloads: `curl -s -L --ssl-no-revoke`, byte ranges in
parallel where one connection crawls, check `%PDF-` and the size, `pdftotext -layout`, one source per folder under
`C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/`. Rule 4: no project name, path or code
in any search or request.

## What you write

1. `docs/program/learning/MECHANISMS-GRAPH-THEORY.md`: from every source, what each mechanism can and cannot do, with
   its counterexample and the place in the source (lines or pages). No leaderboard tables, no "X beat Y".
2. The deliverable: for each of D155 to D164, what the fields add or show missing, with the count's figures where they
   bear; every decision that changes, and every new decision, as a block in the hypothesis form (alternatives, ruled
   out, choice, why, rests on, refuted if); what stands, said in one line each. Before writing it, read
   `docs/program/learning/MECHANISMS-NEURAL.md` and `docs/program/learning/MECHANISMS-DATA.md` with the Read tool in full
   (the hypothesis gate asks for it). `node tools/check-hypothesis.mjs <the file>` must print ok; its last line `DONE`.
3. A page for him, picture first, plain words, a handful of numbers, no file paths, record ids or unit names: what was
   read, what the design missed, what changes, what stays, what only a test can settle. Publish it privately as an
   Artifact (the tool's quickstart first) and put its link in the state file.
4. The state file's table, kept as each item lands; your `Session` line when you start.

## Limits

No commit, no branch change: other sessions share this folder; write only the files named here and your downloads.
No build, no experiment, no model run. No review round. Read the meter before you start and at each hand-over point;
stop at the limit and report. At your window's warning line write the hand-over into the state file. Keep each shell
call under 240 s.

## Return

Under 2 K tokens, plain words, the answer first: what was read, what the design missed, what changes, the page's
link. No file paths or record ids in it.
