# How a plain session works on the owner's own code: the result (12 December 2026)

Method `METHOD.md` beside this file, written before the program ran (changes made while running are in its last
section). Program `own-pace.mjs` beside it. Session e16c1e28, Opus. State `research-tree/build/KIT-OWN-PACE-STATE.md`.
Every figure is counted by the program from the transcripts already on this PC [c]; nothing was run again. Projects
are named by letter; the key and the detail by task stay outside every repository
(`C:/Users/User/Documents/projects/research-runs/kit-own-pace/run5/`).

**This measures how the work went, from records. It does not test the formula or the pipeline (nothing is built).**

## The answer: not shown, and narrower than the formula assumes

Two of the three conditions hold on his own code; the third does not:

- **Long enough: yes.** 181 stretches of work ran over 30 working minutes, 84 over 60, 36 over 120 (active time,
  background waits left out; with them 317, 183 and 104).
- **Slow enough: yes, by far.** On stretches over 30 minutes with at least 50 places a session needed 21 s a place
  at the middle (quarters 10 and 35 s); over 60 minutes 25 s, over 120 minutes 39 s. The pass line asks for 3 to 7 s.
  Of the 105 stretches that touched at least 300 places, 51 reach 3 s a place, 41 reach 5 s, 34 reach 7 s.
- **Time in writing places: no.** On the stretches over 30 minutes only 9 % of the active time is writing edits
  (8 % over 60, 6 % over 120). The model's own work on places, counting its thinking, reading and text as well, is
  38 % (32 %, 27 %). About half is shell commands; shell loops (`until`, `for`, `while`), which wait for something or repeat a
  command, are 19 % of all active time over 30 minutes and 29 % over 120; tests are 4 %.

So these sessions are slow per place because most of their time goes to running and waiting on commands, not
because places are slow to write. The formula counts every second of the plain session as place work, which is
split across lanes. If only the model's own work splits and the commands do not, even an unlimited split gives at
most about 1.6 times on the stretches over 30 minutes and 1.4 times over 120 minutes [estimate, mine: one over one
minus the share that splits], before any of the pipeline's fixed costs. The pass line needs a median of 1.5 after
them. Whether the command time is tied to places, and would split with them, a transcript cannot show. Hence: not
shown.

Where the pipeline could have something to win is narrower. **33 stretches (61 active hours)** pass the pace line
(at least 3 s a place on at least 300 places, over 30 minutes) and have more than a third of their time in the
model's own work (60 % taken together; writing 16 %). They are mostly builds of the clinic application (C) and the
repair-business system (B), with one long build stretch of this repository (A). On them the same ceiling is about
2.5 times.

## How many, how long, how slow (active time; background waits left out)

| | over 30 min | over 60 min | over 120 min |
|---|---|---|---|
| stretches | 181 | 84 | 36 |
| with 50 places or more | 126 | 66 | 30 |
| places at the middle | 207 | 316 | 411 |
| **seconds a place, middle** (quarters) | **21** (10 to 35) | **25** (13 to 56) | **39** (18 to 74) |
| the same, nothing subtracted for a start | 22 | 26 | 40 |
| writing edits | 9 % | 8 % | 6 % |
| reading and searching | 1 % | 0.5 % | 0.4 % |
| commands and tests | 49 % | 56 % | 64 % |
| of which shell loops (until, for, while) | 19 % | 23 % | 29 % |
| of which tests | 4 % | 5 % | 4 % |
| the rest (thinking, text, writing command lines, helpers, planning) | 41 % | 35 % | 29 % |
| of which thinking | 27 % | 22 % | 19 % |
| tested at the end, and passed | 29 and 26 of 126 | 17 and 15 of 66 | 6 and 5 of 30 |

With background waits counted as working time (the method's first reading, T): 317, 183 and 104 stretches; 32, 46 and
64 s a place at the middle; commands 83 %, 86 %, 87 % of the time, writing 3 %, 2.5 %, 2 %. Background waits are 713
of the 1,192 working hours; much of them are long runs the session started and waited on.

**Whole sessions**: 610 sessions; 112 ran over an hour of active time, 52 over two, 21 over four.

**Plain sessions only** (no helper, at least one message typed by him): 48 stretches over 30 minutes, 49 active
hours, 15.5 s a place at the middle, writing 12 %, the model's own work 49 % (ceiling about 2 times). 113 of the 181
long stretches used helpers, and 79 were started by another of his sessions with one long brief: much of his long
work is already run as trees of sessions, not as one plain session.

## By project (active time; stretches over 30 minutes)

| letter | kind of work | active hours | over 30 / 60 / 120 min | places | s a place, middle | writing | commands | thinking |
|---|---|---|---|---|---|---|---|---|
| B | a workshop-management system for a repair business (web backend, web manager, phone app); before the split it also held this research | 139.5 | 59 / 35 / 17 | 16,952 | 27 | 9 % | 47 % | 28 % |
| A | this repository: research writing and its tools | 132 | 53 / 11 / 1 | 61,792 | 12 | 14 % | 17 % | 45 % |
| C | an inventory and money application for a clinic (web, Python), built slice by slice by session trees | 99 | 38 / 28 / 12 | 10,208 | 23 | 8 % | 58 % | 22 % |
| D | phone apps with a home-hosted server, and runs of their test plan | 62 | 14 / 7 / 5 | 15,666 | 7 | 4 % | 82 % | 9 % |
| S | the app's scratch folders: one-off tasks (a video edit among them) | 12.5 | 3 / 1 / 1 | 1,566 | 17 | 7 % | 64 % | 20 % |
| E | a tool for drafting posts | 12 | 5 / 0 / 0 | 2,801 | 8 | 23 % | 17 % | 47 % |
| F | a university security assignment | 5 | 3 / 2 / 0 | 616 | 28 | 19 % | 47 % | 25 % |
| H | household expense records | 4 | 2 / 0 / 0 | 1,796 | 4 | 21 % | 13 % | 41 % |
| others (G, I to Q, T) | smaller projects: a routed-specialist assistant, an earlier copy of B, a factory safety system, course work, small probes | 15 | 7 / 0 / 0 | 2,849 | none | | | |
| R (not in the answer) | the runs on well-known open-source code of 11 December | 4 | | | | | | |

## By model (active time; stretches over 30 minutes)

| model of most answers | stretches | active hours | over 30 / 60 / 120 min | s a place, middle | writing | commands | thinking |
|---|---|---|---|---|---|---|---|
| Opus 5.5 | 956 | 214.5 | 67 / 39 / 17 | 23 | 10 % | 51 % | 28 % |
| Fable 5.2 | 840 | 142 | 66 / 22 / 9 | 23 | 12 % | 31 % | 38 % |
| Sonnet 5.5 | 162 | 91 | 28 / 19 / 10 | 16 | 3 % | 88 % | 10 % |
| Fable 5.1 | 166 | 30.5 | 19 / 4 / 0 | 14 | 21 % | 17 % | 41 % |
| Haiku 5.5 | 23 | 1 | 1 / 0 / 0 | none | | | |

Efforts are not recorded the same way in every transcript and were not read.

## The ten longest stretches (active time)

| | letter | what it was | active min | places | s a place | writing / commands | started by | helpers | tested at the end |
|---|---|---|---|---|---|---|---|---|---|
| 1 | B | a research run testing whether a knowledge graph over code saves agents tokens | 958 | 2,811 | 20 | 2 % / 78 % | another session | 14 | no |
| 2 | C | one slice of the clinic application | 834 | 201 | 248 | 1 % / 89 % (tests 14 %) | another session | 6 | yes, failed |
| 3 | C | one slice of the clinic application | 674 | 416 | 97 | 3 % / 82 % | him, one message | 4 | no |
| 4 | B | bringing the repair-business system back to life (backend, web, phone app) | 559 | 532 | 63 | 8 % / 56 % | another session | 4 | no |
| 5 | D | running the phone apps' test plan on the home server | 520 | 0 | none | 0 % / 95 % | another session | 1 | no |
| 6 | B | the same revival, a part run beside it | 463 | 405 | 68 | 8 % / 60 % | another session | 5 | no |
| 7 | S | changing a caption in a video | 364 | 368 | 59 | 6 % / 74 % | him, 3 messages | 0 | no |
| 8 | C | a slice of the clinic application, run by a session tree | 361 | 109 | 197 | 2 % / 88 % (tests 16 %) | another session | 1 | no |
| 9 | A | a build stretch of this repository after he approved a token cap | 309 | 471 | 39 | 24 % / 4 % | him, one message | 45 | no |
| 10 | D | the phone apps' test plan, a later run | 297 | 249 | 71 | 3 % / 83 % | another session | 0 | no |

Eight of the ten spent more than half their time on commands; one (A) spent 91 % on the model's own work, run
through 45 helpers.

## What this is, and what it cannot show

- **Stretches steered by him are not one request handed over.** A stretch runs from one of his messages to the next;
  in a steered session that is a piece of a longer job. 79 of the 181 long stretches were handed over whole by
  another session (closer to the formula's job), but most of those were parts of his session trees, with helpers.
- **A transcript's places stand in for the count's.** A place here is a part of a definition an edit tool changed
  (outline and body apart), found from the file text the edit's record carries. On the two timed runs of 11 December
  this count gave 628 and 408 places where the count's programs gave 646 and 637 (0.97 and 0.64), with the same
  times (17 and 26 minutes against 16.9 and 26.2). So it undercounts, and places changed by shell commands (a script,
  a heredoc, `sed`) are not seen at all; a shell write that may touch code shows in 171 of the 181 long stretches.
  Both make the seconds a place here an upper bound: divided by 1.5 the middle is still 14 s, above every line.
- **Working time is read from gaps.** Waits for him (72.6 hours inside turns), for other sessions or the app (1,235
  hours), silences over 15 minutes with nothing running (381 hours), call times beyond what a tool can run by itself
  (175 hours, mostly approvals in older transcripts that kept no record of them) and gaps with no cause in the record
  (43 hours) are left out. Approvals shorter than a tool's own limit cannot be told from work and stay in.
- **What a command was doing is known only by the program it ran.** Shell loops are counted as such, without knowing which wait and which repeat work;
  whether the rest of the command time is tied to places, and would split with them, is not knowable from here.
- Models and efforts vary across stretches; the effort was not read. Many long stretches are orchestrators of other
  sessions, which a plain session is not.
- Nothing was run again. The pace is measured; the ceilings are estimates from the shares.
- A job's length is never the cause of a speed-up: here the long stretches would gain little because most of their
  time is not place work, at any length.

## Tokens [counted]

This session 12.7 M at the end (its own window, mostly cache reads; counted once a message id); no helpers. Cap 12 M:
passed by 0.7 M while the page was being checked, noticed at the count after publishing; work stopped there.

DONE
