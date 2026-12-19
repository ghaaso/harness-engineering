# Briefs for the four helpers of the teammate's test packet (12 December 2026)

Written by session 4f364d56 (orchestrate, Opus), state file `research-tree/build/KIT-HER-TEST-PACKET-STATE.md`.
The owner's words in section 1 of `research-tree/build/briefs/KIT-HER-TEST-PACKET-2026-12-12.md` outrank this file:
read that section and section 5 of it first (privacy, no run, no install, no download). Read nothing else of that
brief unless your part below names it.

## 0. Common to every helper

- **The folder**: `harness-kit/unseen-code-test/` in this repository (the deliverable). It is for the owner's
  teammate: she built the earlier kit (kit v3) and ran its one real test (eight pairs on Go jobs, on a Mac). She will
  run the steps on her own machine, her own account and her own repositories, which the models have not seen. She
  must need nothing outside the folder and must never have to ask anyone anything.
- **Layout** (each helper writes only its own files):

  | path in the folder | who |
  |---|---|
  | `README.md`, `ROAD.md`, `PROTOCOL.md`, `LOGGING.md`, `PREDICTIONS.md`, `MESSAGE.md` | the coordinating session |
  | `DESIGN.md`, `FINDINGS.md`, `design/` | helper D |
  | `FAULTS.md` | helper F |
  | `tools/run/`, `tools/split/`, `anchor/hono-w1-3/`, `jobs/TEMPLATE/` | helper R |
  | `tools/count/`, `tools/formula/` | helper C |

- **Every file ends with the line `DONE`, written last.** Text files: a last line `DONE`. A data file read by a
  tool (lists, templates, known-failing lists) also ends with `DONE`, and every tool that reads one drops a final
  `DONE` line. A JavaScript module ends with the two lines `var DONE` and `DONE` (valid in an ES module: a hoisted
  variable, then a no-op statement). No `.sh`, `.py`, `.json` or `Dockerfile` files in the folder: tools are node
  `.mjs`; a container recipe is a fenced block inside a `.md` file that a tool writes out into a build context; a
  configuration is an `.mjs` module (`export default {...}`). A picture is an `.html` file holding the SVG inline,
  with `DONE` after `</html>`.
- **Privacy**: nothing of the owner's own products: no name, path, identifier, commit hash or code of a project other
  than the public ones named here (Hono, Vue core, Black). No absolute path of this PC (`C:/Users/...`, `/c/Users/...`),
  no e-mail address, no user name. Paths inside the folder are relative. No sentence sends her to a person for an
  answer ("ask Bilal", "ask the owner", "contact"): what is open is hers to settle, and the text says so.
- **Plain words**, short sentences, each thing named by what it is. Marks on facts: [m] measured, [c] counted or
  computed by a program, [assumed], [quoted]. A figure without its mark does not go in.
- **Do not**: run a model on a job, time anything, download, install, commit, push, stash, reset or switch branches;
  touch files outside your own paths; start helpers of your own; poll. Shell calls under 240 s.
- **Return**: under 2 K tokens: what you wrote, what you could not do, and anything she would need that is missing.
  The work goes in the files.

## Helper D (kind read, Sonnet): the design in plain words, what was found, the documents beside them

token limit 2.5 M (expected about 1.1 M, basis r57-0173)

Read in full: `research-tree/build/KIT-CURRENT-FACTS.md` (the one source of facts; where another file differs, this
one wins), `docs/program/hypotheses/KIT-FINAL-PIPELINE-AND-FORMULA-HYPOTHESIS-2026-12-11.md`, sections 1, 2, 4 (D275
only), 5 and 6 of `docs/program/hypotheses/KIT-FINAL-PIPELINE-CARRIED-HYPOTHESIS-2026-12-11.md`,
`research-tree/build/KIT-RESULTS-2026-12-10.md`, `research-tree/build/units/kit-v3-audit/AUDIT.md` (what v3 was and why
it lost), `research-tree/build/units/kit-plain/PACE.md`, `research-tree/build/units/kit-cut/CUT.md` (its answer and
limits), `research-tree/build/units/kit-formula-measured/MEASURED-INPUTS.md` (sections "The answer", 1, 3, 5, 6, 7),
`research-tree/build/units/kit-own-pace/OWN-PACE.md` (its answer only; projects there go by letter: keep them out of
your text entirely, say "the owner's own long tasks").

Write:
1. `DESIGN.md`: the design in plain words for the person who built kit v3. What kit v3 was and the faults the audit
   found in it (by cause, without blame of a person). Then the final pipeline: its seven stages (0 between jobs, 1
   first reading, cut and gate, 2 plan, 3 writing at two grains, 4 checks, 5 failures, 6 whole check and hand-back)
   and what stands under every stage; the gate (the job starts as one plain session and is split only when a grain
   is faster on its own measured pace); the formula (its inputs, no input of time, what moves it most, the pass line
   as a function); what changed since v3 and on what ground, one row per change (table: v3 had / the design has /
   why, with the measured fact behind it). Standing on top, in one sentence: on paper, not built, not run, not passed
   by the owner. About 250 to 400 lines at most. Name the full documents in `design/` beside each part.
2. `FINDINGS.md`: every finding with how it is known ([m] measured, [c] counted or computed, [assumed]), on what code
   (her kit v3 jobs; well-known open code: Hono, Vue core, Black; the owner's own code, by kind only), on which machine
   (her Mac; the owner's Windows PC) and the date. Sections: what was measured; what was counted or computed; what has
   not run at all (the pipeline, the formula against a built run, any pace on code the models have not seen, a plan
   above 646 counted places, sessions with tools side by side, check slots above 4, ...); the figures no longer to be
   used (from section 5 of the facts file, each with what is true now). The main caveat in plain words: on well-known
   code the sessions wrote from recall, so those paces are a lower bound.
3. `design/`: copies, byte for byte, of the two hypothesis documents named above and of
   `research-tree/build/units/kit-final/CARRY-OVER.md` (if a copy does not end with a line `DONE`, append one and say
   so in `DESIGN.md`); and `design/final-pipeline-full.html`: an HTML page holding
   `research-tree/build/units/kit-final/final-pipeline-full.svg` inline, then `DONE` after `</html>`. Those documents
   name paths of this PC and other files of this repository: in `DESIGN.md` say once that such paths are the record
   of where things lay here and are not needed to run anything. Scan the copies for the names of the owner's own
   products; if any is there, report it in your return and do not copy that file.

## Helper F (kind read, Sonnet): the faults already made

token limit 2 M (expected about 1.0 M, basis r57-0173)

Read: `research-tree/build/units/kit-v3-audit/AUDIT.md`; `library/board/mistakes.md`; the section "Mistakes that
cost tokens here" of `harness-kit/ORCHESTRATION.md`; section 8 of `research-tree/build/KIT-PLAN-TO-THE-END-2026-12-11.md`;
the state files of 11 and 12 December's runs: `research-tree/build/KIT-PLAIN-PACE-STATE.md`,
`research-tree/build/KIT-CUT-STATE.md`, `research-tree/build/KIT-UNITS-TEST-STATE.md`,
`research-tree/build/KIT-JOBS-PACKET-STATE.md`; and "Changes from the brief" in `research-tree/build/units/kit-plain/PACE.md`.

Write `FAULTS.md`: one numbered entry per fault, each as: what happened; what it cost (time, tokens, a wrong figure, a
lost run; with its mark); what guards against it in this packet (name the file of the folder: `PROTOCOL.md`,
`ROAD.md`, `LOGGING.md`, `PREDICTIONS.md`, `tools/run/...`; if nothing in the packet guards against it, say "not
guarded: hers to watch"). Said as faults of the work, never of a person. At least these, from the record: a job a
plain session did in minutes; well-known code written from recall; a session that declined to reproduce well-known
code (a safety stop); a request too long for the command line (pass it on standard input); a judge not proved by a
run (tests that fail on the base and pass at the end, and those that fail anyway); predictions not sealed before the
run; a reference solution, the authors' history or another run's folder within the session's reach; a cap passed;
a helper that polls; clock times and token counts taken from a session's own estimate (count from the transcript,
once per message id); stand-in bodies that crash and a check that charges a neighbour's stand-in to the place (v3);
one place left failing a whole round (v3); a test environment that needs a build before its tests (Hono's tests load
the built package); a unit mismatch (a plan's places are definitions, the formula's are counted parts: about 2.7
times); an image recipe that deleted the test runner's own links. Add the others the files hold that would cost her a
run. Keep only what is about running such a test; leave out matters of this repository's own housekeeping. About 30
entries at most, grouped (choosing jobs; preparing a job; running a session; counting and computing; the design's
own build faults from v3; spending).

## Helper R (kind build, Sonnet): the run tools, the split tools, the anchor job, the job template

token limit 2.5 M (expected about 1.5 M, basis r57-0173)

Read: `research-tree/build/units/kit-plain/tools/` (all; the scripts that ran the plain sessions on this PC),
`research-tree/build/units/kit-plain/jobs/hono-w1-3/`, `research-tree/build/units/formula-paper/c2-packet/`
(`PROTOCOL.md`, `LOGGING.md`, `jobs/hono-w1-3/` all, `tools/` both), and the folders
`../research-runs/kit-plain-pace/tools/` and `../research-runs/kit-cut-2026-12-11/tools/` beside this repository
(the tools as they ran; read only). The Hono image recipe: `research-tree/build/units/kit-plain/images/hono-w1-3/`.

Build, in node only (`.mjs`, node 18 or later, no package to install; Docker called through `child_process`), with
relative paths and nothing of this PC in them (the Claude program is `claude` on the PATH, or the variable
`CLAUDE_BIN`; the config folder is the variable `CLAUDE_CONFIG_DIR` when set). Each tool, started with no arguments
or `--help`, prints its usage and exits 0 without touching anything. A job is described by one module
`jobs/<job>/job.mjs` (`export default { id, kind, repoUrlOrPath, base, end, given: 'given.txt', removed:
'removed.txt', image: { recipe: 'IMAGE.md', tag }, test: { command, results: 'jest-json' | 'junit-xml' |
'lines' }, build: optional command run before the tests, places: counted places or null, check: seconds or null }`).

- `tools/run/`:
  - `image.mjs <job>`: writes the build context from the job's `IMAGE.md` fenced block (and the files the install
    needs, taken from the job's end commit with git) to a temporary folder outside the job and prints the
    `docker build` command; with `--build` runs it.
  - `reference.mjs <job> <work root>`: once a job: the end commit's tree, the test command in the image, network off;
    writes `known-failing.txt` (ending `DONE`); removes the end commit's tree afterwards so no timed session finds it.
  - `prepare.mjs <job> <work root> <run name>`: a fresh run folder (base commit, given tests laid in, two commits:
    base and tests given; no remote, no other history), then the request file: the job's `REQUEST.md` word for word,
    the known-failing tests, and the note on how to run commands (from the job's `ENV-NOTE.md`, with the absolute
    path of `in-container.mjs` on her machine filled in at this moment). One parent folder a run.
  - `in-container.mjs <job> <folder> '<command>'`: what the timed session uses for every install, build or test
    command: copies the folder (without node_modules, .venv, __pycache__, .git) into the job's image, network off,
    the installed packages linked in, runs the command, copies nothing back; logs start, end (UTC ms) and exit to a
    log beside the run folder.
  - `judge.mjs <job> <run folder>`: copies the run folder outside it, lays the given tests over it at the end commit's
    versions, runs the build (if any) and the tests in the image with the network off, prints FINISHED or NOT
    FINISHED with the failing tests that are not known-failing; deletes its copy. Result parsers for jest json, junit
    xml (parsed by node on the host after the container writes the file to a mounted output folder) and plain lines.
  - `run-session.mjs <label> <run folder> <request file> [timeout minutes] [session id to resume]`: one unattended
    plain session, as the plain-pace runs here: `claude -p --model <id> --output-format stream-json --verbose
    --strict-mcp-config --setting-sources project --settings <generated settings denying WebFetch and WebSearch>
    --permission-mode acceptEdits --allowedTools Bash Edit Write`, the request on standard input (a 42 KB request
    is over the Windows command-line limit), environment variables starting CLAUDE, ANTHROPIC_ or AI_AGENT removed
    except `CLAUDE_CONFIG_DIR`; writes the stream, the error output and one line of record (label, session id,
    spawned and ended UTC, wall ms, exit, transcript path, result, turns). The model id is an argument `--model` with
    default `claude-opus-5-5`.
  - `snap.mjs <run folder> <log folder>`: a snapshot of the run folder every 60 s (a git commit in a separate git
    directory inside the log folder, so the run folder is untouched); stops when `<log folder>/STOP` exists.
  - `tokens.mjs <transcript file or folder>`: input, cache creation, cache read, output and total, counted once per
    message id, the subagents folder included.
  - `numbers.mjs <job> <run name> <record line or stream file> <transcript>`: the numbers she pushes, as one
    `numbers.md` (ending `DONE`): wall time T, time to the first edit (first Edit or Write tool call), turns, stops,
    tokens by kind, wrapper seconds (from the in-container log), counted places n (from `job.mjs`), b = (T - 150) / n
    and b1 = (T - first edit) / n, the judge's verdict. No file name, path or code of her project in it: only the job
    id she chose.
  - `README.md` in `tools/run/`: each tool, its usage line, and the order of use.
- `tools/split/`: the head's prompt template (`head-prompt.template.md`, word for word from the cut run's tools, then
  `DONE`), `make-prompt.mjs` (fills it with a run folder's request; drops the template's `DONE` line),
  `validate-plan.mjs` (copied with paths made relative; its checks unchanged), and a `README.md`: three heads a job,
  one at a time, each in its own prepared folder, run by `tools/run/run-session.mjs` with the filled prompt.
- `anchor/hono-w1-3/`: `job.mjs` (public Hono, `https://github.com/honojs/hono.git`, the base and end commits as the
  c2 packet's `prepare.sh` and the kit-plain `common.sh` give them; places 646; check 275 s), `REQUEST.md` (word for
  word from the c2 packet), `given.txt`, `removed.txt`, `known-failing.txt` (as measured here; she makes her own with
  `reference.mjs` and compares), `ENV-NOTE.md` (from `kit-plain/jobs/hono-w1-3/env-note.md`, with the path replaced by
  a placeholder that `prepare.mjs` fills), `IMAGE.md` (the recipe of `kit-plain/images/hono-w1-3/` and which files of
  the end commit the install needs), `JOB.md` (the facts: what the job is, places, the measured run here: 1,012 s,
  1.34 s a counted place, 8.60 M tokens, 85 turns, 488 s to the first edit, judge FINISHED, Opus 5.5 at the default
  effort, Windows PC, 11 December 2026; and that the test command needs `yarn build` first).
- `jobs/TEMPLATE/`: `job.mjs`, `REQUEST.md`, `ENV-NOTE.md`, `IMAGE.md` as templates with every field explained, and a
  `README.md`: how to turn a stretch of merged changes in her own repository into a job (base and end commits; the
  request as the merged changes' own texts in order, word for word; the given tests: the end state's tests that fail
  on the base and pass at the end, proved by running both with `reference.mjs` and a base run; the list of tests
  that fail anyway; nothing of the end state or its history within the run folder's reach).

Check before you finish: every `.mjs` you wrote starts with `node <tool>` alone and prints its usage (run each once
with no arguments; no Docker call, no model); `node --check` passes on each; a grep finds no absolute path of this PC.

## Helper C (kind build, Sonnet): the counting programs and the formula's program

token limit 2 M (expected about 1.2 M, basis r57-0173)

Read: `research-tree/build/units/kit-formula-measured/MEASURED-INPUTS.md` (sections 2, 3 and the code block),
`research-tree/build/units/kit-cut/METHOD.md` (sections 2, 3, 6), and the programs in the folder `kit-sandbox`
beside this repository (`../kit-sandbox/` relative to the repository's parent folder): `scripts/v2/` (the count:
`run.mjs`, `measures.mjs`, `rules.mjs`, `facts-ts.mjs`, `facts-py.mjs` and whatever they import, `../lib/`),
`scripts/v2/formula/final/measured/` (`model.mjs`, `passline.mjs`, `stopgo.mjs`), `scripts/v2/formula/final/cut/`
(`count-plan.mjs`, `count-authors.mjs`, `cut-model.mjs`, `graph.mjs`, `report.mjs`) and the carried `model.mjs`/
`chains.mjs` they import. Find how the counted places of a job (the parts of a definition outside tests, as the c2
records `records-<codebase>.jsonl` "union of ..." were made) are produced from a base and an end commit, by which
program and command.

Build, copying with as few changes as possible (each change listed in the README with its reason):
- `tools/count/`: the programs that count a job's places between two commits of a local git repository, with one
  entry `count-job.mjs <repo folder> <base> <end> [--out <file>]` that prints the counted places outside tests (and
  code places, files, lines) and writes the record; plus the readings needed by the split's upper figure.
- `tools/formula/`: the measured `model.mjs` and `passline.mjs` and what they import, imports made relative; an entry
  `passline.mjs` usable from the command line: `node passline.mjs --places N --share S --check C [--kind thought]
  [--lanes 16 --slots 4] [--target 1.5]` prints the least pace that pays; `node passline.mjs --places N --share S
  --check C --pace B` prints the speed-up, route, 10th and 90th; the split's `count-plan.mjs`, `count-authors.mjs` and
  `cut-model.mjs` with paths made arguments.
- `README.md` in each: what each program reads, **which languages the counting reads** (state it as a fact from the
  code: the file kinds and parsers), what it needs (node only? a package such as `typescript`? Python?). If a
  program needs a package that is not built into node, do not install it: say which package and version it imports,
  and how she would provide it (in a container or a local install of hers), as a step of hers.

Check before you finish: every entry starts with node alone and prints its usage with no arguments; one call of
`passline.mjs --places 600 --share 0.12 --check 300` gives the figure of MEASURED-INPUTS.md's table (2.8 s for
places that need thought, 16 lanes, 4 slots) and you write the line it printed into the README; `node --check` on
every file; no absolute path of this PC.

DONE
