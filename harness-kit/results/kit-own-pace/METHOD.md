# How a plain session works on the owner's own code: the method (12 December 2026)

Written before the program ran. Session e16c1e28, Opus. State: `research-tree/build/KIT-OWN-PACE-STATE.md`.
Nothing is run again: this reads the session transcripts already on this PC (`C:/Users/User/.claude/projects/`, every
folder), with each helper's transcript (`<session>/subagents/agent-*.jsonl`) counted with its parent. Projects are
named here by letter only; the key and every detail by task stay in
`C:/Users/User/Documents/projects/research-runs/kit-own-pace/`, outside every repository.

Sources of the definitions: the first packet's measures (`research-tree/build/units/formula-paper/c2-packet/PREDICTIONS.md`,
"The measures"; `LOGGING.md`), the pass line (`kit-sandbox/runs2/formula/final/cut/PASSLINE.md`), the split
measurement's method (`research-tree/build/units/kit-cut/METHOD.md`, section on the place), and the session tool's
first reader of transcripts (`docs/program/monitor/round9/first-page-poc/measure.mjs`: a turn opens on a message to
the model and closes on an answer that ends the turn; silences inside open turns are measured apart). Where the
record is silent the plainest way is taken and marked [plain].

## 1. What is left out

- The research runs on well-known code (the folders of the plain-pace runs, the split heads and the units test, and
  the probes of the runner): they are the paces of recall already measured; this measurement is about code the
  models cannot know. Reported as a separate row for comparison, never in the answer.
- Nothing else is left out by project. A folder that holds research writing more than code shows up as few code
  places, which the pass line already excludes.

## 2. The task

**Primary unit: one request's stretch** [plain]. It starts at a message the owner typed (a user record whose origin
is the person; in older transcripts without that field, a user record with typed text that is not a tool result, a
meta record, a compaction summary or a command echo) and ends at the last record before his next typed message, or at
the transcript's end. Why: the formula's job is one request handed over and worked to the end (the packet: T runs
"from the request to the session's last answer at the finish"); in a steered session the stretch between two of his
messages is the nearest thing to that. Turns inside the stretch that were started by a finished background command,
a helper's report, another session's message or the app belong to the same stretch.

**Second unit: the whole session**, with the number of his typed messages in it, because a long piece of work is
often steered across many short requests ("go on"). A session started by another session that he never typed into is
one request handed over, the cleanest case; it is marked.

Copies: a forked or continued session can repeat an earlier transcript's records. A stretch is keyed by the record id
of the message that starts it, and a key seen twice is kept once (the longer copy).

## 3. Working time

T is the stretch's working time: the sum, over the stretch's timeline, of the time the model or its tools worked.
Left out, each reported apart:

- **Waits for the owner**: from the end of a turn to his next message (this is also the stretch boundary); a tool call
  whose permission he granted himself (the permission record's source is the user), from the call to its result; a
  question put to him (AskUserQuestion) and a plan put to him (ExitPlanMode), from the call to the answer.
- **Waits for other sessions or the app**: from the end of a turn to a turn started by another session's message or
  by the app.
- **Stalls** [plain]: a silence of more than 15 minutes inside an open turn with no tool running (a usage limit, the PC
  asleep, the app stuck). 15 minutes is the PC's sleep timer; a model's single answer does not run that long.

**Background commands and helpers**: a command or helper put in the background returns at once; the session ends its
turn and is woken by the notice that it finished. The silence from the end of that turn to the turn the notice starts
is counted as working time, under waiting on commands, because a plain session working alone waits for it too.

## 4. Where the working time goes

A sweep over each stretch's records, in time order. Each interval between two records is given to one share:

- If one or more tools are running, to their kinds, split evenly among those running.
- Otherwise to what the model was producing: the interval that ends at an answer block goes to that block's kind.

Kinds:

- **Writing edits**: running Edit, Write, MultiEdit, NotebookEdit, and the model producing those calls (the text of
  an edit is written in the call).
- **Reading and searching**: running Read, Grep, Glob, LS, ToolSearch, a web fetch or search, and producing those calls.
- **Waiting on commands and tests**: running a shell command (Bash, PowerShell), and the background waits of section
  3. A command is a test when it runs a test tool (npm or yarn test, node --test, jest, vitest, mocha, pytest,
  unittest, cargo test, go test, dotnet test, flutter test, gradle test, playwright test, a `*.test.*` file); tests
  are shown apart inside this share.
- **The rest**: thinking blocks and text, producing command calls, helpers (see below), planning and app tools.

A helper run in the foreground: its call's interval is shared out in the proportions of the helper's own transcript,
swept the same way. The thinking before an edit is in the rest, not in writing; the share "writing with the thinking
just before it" is given beside.

## 5. The place

The formula's place is a part of a definition changed: the count's programs count outline and body apart (Hono's
stretch: 646 places outside tests from about 200 definitions a plan names). A transcript holds no such count. The
nearest countable thing, used here:

- For every edit call (the model's or a helper's): the file's text before (the call's result carries it) and after
  (the edit applied to it). Definitions are found in both by their first line (`function`, `def`, `class`, `fn`,
  `impl`, `struct`, `enum`, `interface`, `type`, a `const`/`let`/`var` bound to a function or object, a method head
  `name(...) {` or `name(...):`) and run until the next line at their indentation or less (a closing bracket at the
  same indentation belongs to them). A changed line belongs to the innermost definition that holds it; a changed line
  in none belongs to "the file's top level".
- **Definitions touched**: distinct (file, definition name) pairs a stretch changed, added or removed.
- **Parts touched** (the count's unit, used for the pace): a new or removed definition counts 2 (outline and body);
  a changed definition 1, plus 1 when its first line changed; the top level of a file 1.
- Only code files count (by extension); documents, data and settings files are reported apart. Files under a test
  folder or named `test`/`spec` are left out of the pace's count, as the packet's n_s is "outside test files".
- Over-counts: a definition changed and then changed back counts; a rename counts twice; a definition found by a loose
  first-line pattern in a language it was not made for. Under-counts: writes by shell commands (a heredoc, `sed -i`,
  a script, a copy) are not seen, only flagged (a stretch with shell writes into code files is marked); a large
  definition is one place however much of it changed; a file whose text before is missing from the record (older
  transcripts) counts its edits by the definitions named in the edit's own old and new text.

## 6. Finished

[plain] A stretch is **tested at the end** when a test command ran after its last edit; **passed** when the last such
command's result is not an error (the tool result's error flag, set on a non-zero exit). Otherwise: tests ran only
before the last edit, or no test ran.

## 7. The pace

As the packet: b = (T - a) / n with a = 150 s, n the stretch's parts touched outside tests; also b0 = T / n, with
nothing subtracted. A place's seconds are seconds of the whole stretch's working time, as in the packet, not of
writing alone.

## 8. Other figures a stretch carries

Model (the model of most answers), tokens (input, cache writes, cache reads and output, once a message id, helpers
included), answers, owner turns taken part in (his typed messages in the session; inside a stretch, the permissions
he granted and the questions he answered), helpers started.

## 9. The pass line, as read here

From `PASSLINE.md`: on jobs of about 570 to 650 places that split as the three measured stretches did, a job pays if a
plain session needs at least about 3 to 5 s a place (5 to 7 s with a slow suite). A stretch **meets the pass line's
pace** when b is at least 3 s on at least 300 parts touched outside tests ("a few hundred places"); counts at 5 s and
7 s are given beside. This tests only the pace; how such a stretch would split is not measured here.

## 10b. Changed while running (written beside the method, not into it)

- **A call longer than its tool can run**: the first run showed 254 hours of foreground commands, which a 600 s limit
  per command cannot give. Older transcripts keep no permission record, so a command waiting for his approval read as
  command time. A call now counts at most 630 s (a shell command), 120 s (an edit), 300 s (a read or fetch) or 600 s
  (other tools); the excess is left out as an unrecorded wait (175 hours). Helpers have no cap.
- **A call cut off, then his message**: an interrupted call leaves the turn open; a silence of more than 60 s with
  nothing running that ends at his next message is his time, not work.
- **Two readings of working time**: background waits came to 713 of 1,192 working hours. Every figure is given both
  with them (T, as section 3) and without them (active time); the answer rests on active time, because a long run
  the session waits on is not work on places.
- **Command time by program**: added, so that loops that wait or poll can be told from builds and tests.
- **Writing with the thinking just before it**: not computed; thinking is given as its own share.
- **Calibration**: the two timed runs of 11 December are in the transcripts; the program's times and places on them
  are set against the record's (result, last section).

## 10. The answer's three conditions

Yes if all three hold for a real share of his work; no if none of the long stretches meets them; not shown otherwise:
(1) stretches long enough to matter (over 30, 60 and 120 working minutes counted); (2) slow enough, by the pass line's
pace with a few hundred places; (3) with enough of their working time in writing places for a split to win (the
writing share of the long stretches).
