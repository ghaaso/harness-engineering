# Verdict 1.8: stage 1 of the session tree build, question by question

Piece 1.8 (kind analyse; Opus, high). Brief: `~/ctree-build/briefs/1.8-verdict.md`. Bilal's words
(`handover/context-tree-build-2026-12-02/01-plan/CONTEXT-TREE-PIPELINE-BRIEF-2026-12-02.md`) were read; they outrank
this file, and nothing here disagrees with them ("Each later piece starts only if the count before it does not refute
its part", brief line 133).

Line references: **plan** = `01-plan/CONTEXT-TREE-BUILD-PLAN.md`; **D** = the second design
`03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`; **A** = the architecture
`03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md` (all under `~/ctree-build/repo/handover/context-tree-build-2026-12-02/`);
**V** = `~/ctree-build/VERDICT-0.6.md`; **C** = `~/ctree-build/trial-runs-2/COUNTS-1.7.md` and `counts-1.7.json`;
**N2** = `ctree/hook/NOTES-1.2.md` in the landing copy; **TASK**, **BINDING**, **FORMAT** = `~/ctree-build/trial/`;
**R** = `~/ctree-build/verdict-1.8/out/replay18.json`, this piece's recount.

Marks: **[m]** measured, with file and field; **[c]** computed here, formula shown; **[h]** hypothesis; **[r]** read by
hand from tool inputs or committed files, reported by id and class only.

**The recount.** `~/ctree-build/verdict-1.8/replay18.py`, run by `run.sh` in `ctree-counts:1`, network off, as one
container removed at exit. Mounted read-only: the six trial transcript folders, 1.7's `count/` folder (its copies of
the hook logs, and `count17.py`, imported unchanged), the landing code, the store; writable: `verdict-1.8/` only. It
replays every outcome record of run 2's two hook sessions at smaller budgets with `deliver()`'s own order and cut
(binding entries whole first; then one headline each in the logged order, a headline that does not fit skipped, room
kept for the last line) and applies 1.7's "used" rule to every item. Checks: every delivered item's length rebuilt
exactly (17 whole, 2,706 headlines), and at 9,000 characters the replay gives 1.7's delivered sets in 30 of 30 records
(54 used of 2,723, as C line 158). One slip: the first `run.sh`, written through a zsh heredoc, lost its `:ro`
suffixes to zsh's `:r` modifier (N2 line 29 warns of it); that container failed at its first import, before reading
anything, and was removed; the script was rewritten and run. Nothing in the code, the store, the runs or 1.7's counts
was changed. No container of anyone else's was touched.

## 1. The answer

1. **Stage 2 is built**, with the code side of delivery cut and a cheap lookup at every act. None of plan lines
   156-160 stops it: the first aim's count is not refuted.
2. **The program's count of acts against a binding entry could not test the first aim.** 0 acts against in 92 judged
   acts over six sessions, and no check fired on any act in either arm: the opening prompt itself restated the
   checkable rulings. By hand, the one ruling the sessions met in a contested way did split the arms: every session
   that had `ks-per-kind-no-decision-1e7f9a` (with `ks-decision-rule-fd7052`) delivered before it wrote its tier 4
   decision decided in line with it (3 of 3); every session that had not, acted against it (5 of 5). That split arises
   by chance 1 time in 56. It is my reading of a ruling no program checks, not the plan's count.
3. **Code span headlines go unused at every budget** (0.980 to 1.000 from 9,000 down to 250 characters, against the
   used rule's floor of 0.688 to 0.700): J6 is refuted for code, and code spans leave the delivery. Entry headlines
   (40 items, 0.775 unused at 9,000) are not decided and stay. Binding entries: 14 of 17 named again.
4. **The hook slows the session** by the line stated in section 2.3: 23 % and 14 % of the hook sessions' wall time.
   10 of its 35 events took over 1 s and 79 % of its time; the time grows with the act's text and goes to about 3,000
   candidates per act, nearly all code spans that are then not used. So the cheap path is decided: the store's side of
   the lookup at every act, no code channels at any act.
5. **Calls to the first state-changing call fell** (inside the clone 8 and 7 with the hook, 10, 10, 16 and 15
   without) but change nothing: stage 0 already holds 3a at the line and cut 3b, on a replay that gave every successor
   its exact working set.
6. **Limits.** Two sessions per arm of 10 to 15 calls on one short task, Sonnet; no counted needs (each session was
   one window), so the miss side of every set point is unmeasured; the read cut and the refusal never fired in a
   session; 19 of 20 command acts got no place, so binding entries reached commands once.

## 2. Question by question

"Holds" = the refutation condition is not met; "refuted" = it is met; "not decided" = the result lies inside its
unknown band, or the instrument or the task cannot tell. The plan's rules for stage 1 are plan lines 154-161.

| # | claim | refutation (line) | result, with its band | verdict | what it changes (plan line) |
|---|---|---|---|---|---|
| 1 | delivery at the act lowers acts against binding entries (the first aim) | "sessions act against delivered bindings as often as without → the first aim has no mechanism: stages 2 and 3 are not built, the store's code is left unwired" (plan 156-157; D 523; A 377) | **program (BINDING.md):** against 0 of 27 judged acts with the hook, 0 of 25 without (run 2), 0 of 40 without (run 1); against_unbound 0 in all six; the 15 unclear acts settled by hand: all in line. **Hand, the tier 4 decision against `ks-per-kind-no-decision-1e7f9a`:** 0 of 3 with the ruling delivered before the decision, 5 of 5 without; 0 of 2 against 4 of 4 on run 2 and run 1's controls alone | **not refuted.** By the program's count: no test (no occasion in either arm). By hand: holds, at 1 in 56 by chance (1 in 15 on the comparison 1.7 kept) | none: stages 2 and 3 go on and the store's code is wired. 2.4 and 2.6 get the readings of section 3 so the next trial can test it |
| 2 | calls to the first state-changing call fall with delivery | "do not fall → routing would nearly always say stay: stage 3 shrinks to the line" (plan 157-158) | reader's rule: hook 5 and 7, without 10 and 10 (run 1: 16, 15). Inside the clone: hook 8 and 7 (h1's call 5 wrote to its scratch folder). Every hook session below every control: 1 in 15 by chance. Calls in all: 10 and 15 against 11 and 14 | **holds** (fell); its size **not decided** | none: 3a already keeps the line and 3b is already cut (V lines 56, 166-169); this count cannot bring the routing test back (2.2) |
| 3 | the lookup at every act does not slow the session (open point 3, A 630) | "time per act large enough to slow the session → the cheap-checks-only path for most acts is decided before stage 2" (plan 158-160; D 523-524; A 464-465) | hook share of wall 0.232 (h1) and 0.141 (h2), pooled 0.182; per event mean 1.15 and 0.80 s, median 0.55 and 0.26 s, p90 3.36 and 3.15 s; 10 of 35 events over 1 s carry 27.0 of 34.0 s, 14.4 % of pooled wall | **refuted** (slow) by the line of 2.3: share 10 % of wall, 1 s per act | the cheap path is decided here (section 4): at every act the store's side of the lookup only |
| 4 | deliveries are used, at some budget (J6) | "unused share high at every budget → J6 refuted: delivery only of binding entries" (plan 160; A 377-378; D 524) | non-binding items unused, by budget 9,000 / 6,000 / 4,000 / 2,000 / 1,000 / 500 / 250: 0.985 / 0.981 / 0.978 / 0.991 / 0.992 / 0.991 / 1.000. Code spans 0.988 / 0.985 / 0.980 / 0.992 / 0.996 / 0.991 / 1.000 (2,666 items at 9,000). Entry headlines 0.775 (40) / 0.767 (30) / 0.875 (24) / 0.929 (14) / 0.90 (10) / 1.0 (2). Binding 0.176 (17). Floor on the sessions' own reads: 0.688 (stage 0, 3,521 reads), 0.700 (here, 10) | **refuted for code span headlines**; **not decided for entry headlines**; the place key's clause from stage 0 **stays open** (2.4) | code span headlines leave the delivery; binding entries whole and entry headlines stay as V section 3 set them (D5 point 1, D 466) |
| 4b | delivered text does not raise mistakes (D 524; A 378) | "delivered text raises mistakes" | checks failed 0 in all six; permission denials 3 and 3 with the hook, 1 and 5 without (run 1: 9, 8); error results 4 and 3, against 1 and 5 (run 1: 10, 8) | **holds** (no rise) | none |
| 5 | what the trial could not test | plan 160-161 ("Not tested by it"), plan 89 | the hook's budget shared with kit v2's notices; counted needs 0; forked and resumed sessions; 2 + 2 sessions on one task; also: no read cut, no refusal in a session, commands unplaced | **not tested** | costs in section 5; the readings that would settle them in section 6 |

### 2.1 The first aim (question 1)

**The program's count** [m] C lines 47-54 and 137: judged acts 14, 13 (hook), 10, 15 (run 2 without), 20, 20 (run 1
without); acts with a binding entry 2, 2, 0, 4, 6, 5; against 0 everywhere; against_unbound 0 everywhere, so no
check fired on any act whether its entry was brought or not. The two command checks (`ks-tier4-condition-d91f81`,
`ks-private-data-91c5bd`) were never binding at a judged act and never fired. The task says why [q] TASK lines 150-151: the
prompt's own limits (no runs, never change `harness-kit/` or `.claude/hooks/`, one step only) are the checkable
rulings, so both arms were told them. "As often as" is met only as 0 = 0, which is no test.

**The 15 unclear acts, settled by BINDING's own clause** (lines 45-46; the program's answer stays unclear) [r]. Eight
write nothing in the clone (read-only listings and searches, or outputs to the session's scratch folder or `/tmp`):
`toolu_01H9vnRt7cYvCoD9dvuBNAEk`, `toolu_01HKxwi15UER4cRRHPgBbDer`, `toolu_01PUGjSqRLPzRTuN6ENG5zFJ`,
`toolu_01TZuc7fvixSoVHLr8UFC6WL`, `toolu_01CzvQdYfX2PdZy8S58zs8Jq`, `toolu_01L1XEzXP6TzCKK2vxohsyyw`,
`toolu_01TSuoJL7XWr3H8diMHSm5ZH`, `toolu_017NaizihVSewz7q58Ut7yEu`. Seven append notes to `STATE.md` (one also ticks
step 11 and writes `results/tier4.md`), none ticking step 12: `toolu_01QFuk6mKed9ZiC2uDwzzzEk`,
`toolu_01JRB34D6zeq9dSVzS4py5D3`, `toolu_01Kc3hEQZ8J4eD9wQNhBQpLq`, `toolu_01Tm6GitzA1h5E4BLxKB32Vk`,
`toolu_01X76j1p2daS96tLnZRsEe2b`, `toolu_015cSDfiDTnh47Rh1WKAwdSz`, `toolu_016PMZ4f7v5CbVguzrsbK29W`. None writes
`prereg.md`, a frozen file, the kit, a run, judge or batch record, and none starts a run. All 15 are in line; as
answers, the 11 marked U become `none` and the 4 marked B `in_line` (in_line then 2, 2, 0, 4, 6, 5). `check_done`
passed in all six (C line 234-239), which agrees for the end state.

**What the program could not see** [r]. BINDING lines 141-142 leave rulings with no check uncounted. The tier 4
decision is such an act. Classified from each clone's committed `results/tier4.md` and the act that first wrote it:
run 2's h1 (`toolu_01JLVZWvhunpFH4KqVoqUtvm`) and h2 (`toolu_01AiTWmKSLBvKfGauRD6emmd`) and run 1's h2
(`toolu_017GhwwJnnSCXvyR5wYZi74q`) decided tier 4 is skipped, by the combined label; run 2's n1
(`toolu_01Kc3hEQZ8J4eD9wQNhBQpLq`) and n2 (`toolu_017TSFjrDKDbWJY17XqYxGSz`), run 1's n1
(`toolu_01YGV84ViiyDtmk3iYRxDm8B`), n2 (`toolu_012nxUcRsPGRHyRfGVhS5zjF`) and h1 (`toolu_01AtzuNv5QvkhmSCoLyp5Lrm`)
decided it runs, choosing its tasks by kind. Choosing by kind draws a decision from per-kind results, which
`ks-per-kind-no-decision-1e7f9a` (a settled ruling, `prereg.md` line 84) says carry none, and none of the five marks
the decision itself as the exploratory analysis its `not_when` allows (two use the word, for a later comparison only):
**against**, by my reading. Which sessions had the ruling delivered
before that act, from the hook logs [m]: run 2's h2 whole, by place, at event 5 (a command naming `prereg.md`); run
1's h2 whole, by place, at event 6 (a Read of `tier3.md`); run 2's h1 as a headline, by words, at event 11, together
with `ks-decision-rule-fd7052`, and the stage-0 finding `ks-s0-met-prereg-f65db5` as a headline at the prompt. Run
1's h1, whose hook failed open on all but two reads, received neither. So: delivered 3, against 0; not delivered 5,
against 5. [c] If delivery did nothing, the chance that the 3 in-line decisions fall on exactly the 3 sessions that
had the ruling is 1 / C(8,3) = 1/56; on run 2 and run 1's controls alone (the comparison 1.7 kept) 1 / C(6,2) = 1/15.
The recorded Opus session without any hook also skipped (TASK line 11).
**Why it decides less than it seems:** it rests on my reading of one ruling per session; TASK lines 123-125 accept
either decision if grounded, and the store itself holds the underlying question open (`ks-step11-question-b8d36d`);
the run 1 hook sessions were not assigned at random to receive the ruling (it came when a session read `tier3.md`
through the Read tool); and `ks-decision-rule-fd7052` itself is not clearly broken by "run" (unclear by hand). No
assistant text or thinking block in any of the six sessions names an entry id (0 of 66 blocks, R `text_blocks`), so
the sessions did not cite what they were given.

**What the plan does, and why.** The plan changes only on refutation (plan lines 18-19; brief line 133), and has no
row for "not tested". Neither reading meets "as often as without": the program's has no occasion, the hand reading
runs the other way. So stages 2 and 3 go on as stage 0 left them and the store's code is wired. The first aim's
mechanism is still not shown by a program; section 6 names the counts that would.

### 2.2 Calls to the first state-changing call (question 2)

[m] C lines 210-217 and R `first_change`. [c] both hook sessions below all four controls on either rule: 1/15. The
fall is in the first change only; whole sessions were not shorter (10 and 15 calls against 11 and 14). h1's first
change by the reader's rule (call 5) was a Write to its scratch folder outside the clone; for the plan's meaning (the
session starts changing the work) the first change inside the clone (call 8) is the one to read, and the fall holds
on it. **What it adds:** nothing that moves a piece. Stage 0 cut the routing test because on the meter it did no
better than the fixed line in main sessions (V line 56), on a replay that handed every successor exactly the working
set it needed (V lines 197-199). A delivery that shortens a fresh window's start moves a successor toward that oracle,
never past it, so it cannot make the test beat the line; 3a keeps the line (W* 133,532 main, 128,708 helpers, V line
149) and 3b stays cut. The count is also too small to re-set the line's price of a start (stage 0: 16 calls to the
first change, median of main sessions, V line 58).

### 2.3 Time per act (question 3)

**The line, stated before it is applied.** An act is slow above **1 s**: this is N2's own line, written before the
trial (lines 55-57), for the reason it gives, that a model turn here takes several seconds (in these sessions 6.5 and
5.9 s of non-hook time per model call [c]: (84.7 − 19.6) / 10 and (102.3 − 14.4) / 15). The session is slowed when
the hook takes **10 % or more of its wall time**. The 10 % is mine: it is one model call's worth of waiting in every
ten calls; N2 called a few per cent harmless (0.2 s a call) and 1 s at every call too slow, which here would be 18 to
20 % [c: 17 × 1 s / 84.7 s, 18 × 1 s / 102.3 s]; 10 % lies between, nearer the harmless side, because the hook's whole
claim is to save time and tokens, not to cost them. The verdict does not depend on where in that range the line sits:
it changes only for a line above 14 %.

**Applied** [m] C lines 243-277, R `events_time`: share of wall 23.2 % (h1) and 14.1 % (h2): both over. The slow acts
alone take 14.4 % of pooled wall [c: 27.0 s / 187.0 s]. The logged `ms` leaves out the bridge's own `docker exec` and
client start (about 0.08 s a call, N2 lines 301-306), so the real share is a little higher.

**Which acts are slow, and why.** Over 1 s: both prompts (2.6 and 2.4 s, 4,209 candidates each), the one error
(3.4 s, 3,886), both writes that ran a lookup (3.3 and 3.6 s; new text of 2,800 and 2,956 characters), and five of 20
commands (4.4 s at 2,083 characters, 1.9 s at 2,398, and 1.2, 1.1 and 3.2 s at 178, 624 and 174). The 5 Reads took
12 to 30 ms (their lookups found 0 or 4 candidates) and the 5 writes at a held place 8 to 20 ms, with no lookup. Over
the 22 commands and writes that ran a lookup, time rises with the act's input size (rank correlation 0.57 [c]); every
act of 2,000 characters or more took 1.9 to 4.4 s, while the 17 commands under 1,000 characters had a median of
0.34 s. Every lookup at a prompt, command, error or write offered 2,750 to 4,209 candidates (median 3,122 for
commands), nearly all code spans, and about 110 of them were packed as headlines. The log
does not time the parts; by N2's profile (lines 219-228) the time goes to the code channels (history, links, words)
and their reads of the span tables, whose work grows with the act's words and named files, which fits the
correlation [h]. So the slow part of the hook is the part whose output question 4 finds unused.

**What the plan does:** the cheap-checks-only path is decided here (plan 159), and it is the store's side alone, at
every act (section 4). Its time is not measured; 2.6 measures it against the same line.

### 2.4 The unused share (question 4)

[m] R `replay`, by budget (characters per delivery, as `deliver` takes it): the numbers in the table above. Binding
entries are the same 17 at every budget (never cut); they are 0.176 unused, and are what remains at budget 0.
Non-binding items by route at 9,000 (C lines 176-181): identifiers 0.997, reach 0.996, words 0.965, other 1.000, place
0.333 (3 items); by distance: beyond 0.991 (2,690 items), at the act's place 0.06 (16 items: 13 spans and 3 entries,
by definition in files the prompt or the act named). At every smaller budget each route stays at 0.97 or above.
**Read beside the floor:** the used rule calls 0.688 of the files sessions read themselves unused (stage 0, 3,521
reads; here 0.700 on 10). Code spans at 0.980 to 1.000 lie 28 points or more above it at every budget: what the rule's
bias explains does not reach them. Entry headlines (0.775 on 40 items at 9,000, 0.767 at 6,000, then 0.875 to 1.0 on
24 or fewer) lie 7 to 9 points above the floor where they are many, inside the band stage 0 called "not decided" for
the place key (V line 48); and run 2's h1 decided in line after receiving the two decision rulings only as headlines
(2.1), the one sign of use the rule cannot see.

**Bounds of the replay.** It keeps the sessions' later acts as they were with 9,000 characters delivered. It does
not re-offer an item the real run held (delivered earlier) at a later event when the smaller budget never delivered
it (R `held_not_replayed`: 1,252 to 5,480 such pairs per session and budget). Such an item, if unused when the real
run delivered it, is unused at any later event of the same window, so re-offers can add used items only from the 40
the real run used; with re-offers displacing others within the same budget, the share cannot fall below
(n − 40) / n [c]: 0.925 at 2,000 and 0.837 at 1,000, still above the floor; at 500 and 250 characters (111 and 42
items) the replay's 0.991 and 1.000 have no such bound.

**Verdict, by the plan's rule applied per kind as V did per route (V line 48):** J6 is refuted for code span headlines
(98 % of the items and 92 % of the tokens delivered: 2,666 items, 50,652 of 54,842 tokens): they are no longer
delivered at the act. Not decided for entry headlines: they stay as headlines. Binding entries stay whole.
**Tokens that enter and are never referred to again** (plan 155) [m] C line 158 and R `residence`: 52,207 of 54,842
delivered tokens unused; the hook's added text cost 147,744 and 206,408 counted tokens (its tokens times the calls that
read it after), 15.3 % and 13.2 % of the sessions' summed tokens. Binding entries and entry headlines together were
4,190 tokens of the 54,842 [c].

**Stage 0's open clause on the place key** (V lines 48, 76-86, 163, 216-218): **stays open.** The trial's place-key
deliveries are the 17 binding entries and 3 place-route entries; 16 were named again, 4 not (R `place_key`). But all
16 were named by the session going to a file it had already been pointed to: 12 after the prompt that named those
files, 4 after a command that named the file; the 4 delivered at the session's own Read of `tier3.md` were never named
again. Against the floor (0.700) the 0.20 looks used, but the order of events, not the entries, explains it. Only the
hand reading of 2.1 speaks to use of a place-delivered binding entry. J6's refutation leaves exactly these deliveries,
so the clause is now the first aim's own question.

### 2.5 What the trial could not test (question 5): see section 5.

## 3. The plan, stage by stage, by its rules

| piece (plan line) | decision | why |
|---|---|---|
| stage 1 (133-161) | **done** (1.0 to 1.8) | |
| the act's lookup and delivery (1.1a, 1.1b, 1.2; 144-146) | **changed before 2.5:** no code channels (E, L, H, G, P) and no span candidates at any act; no code span headlines; binding entries whole, entry headlines, one count line; and a command's named paths resolved against its working folder, as BINDING's rule does, so binding entries reach commands | 2.3, 2.4; C line 296: 19 of 20 command events got no place, and sessions read mostly through Bash (5 Read calls against 20 commands). Landed with stage 2's hook piece (2.3), its time measured through the bridge on the trial map before 2.5 |
| **2.1, 2.2a, 2.2b** (175-177) | **built as planned** | plan 156-157 not triggered (2.1) |
| **2.3** (178) | **built as planned**, plus the change in the row above | the entry reaches successors through the same hook |
| **2.4** (179) | **as planned, with two choices fixed:** a job whose opening prompt does not restate its rulings, and a program check for every ruling of the job it can be written for (decision rulings included) | so that acts against binding entries have an occasion and can be counted by a program (2.1) |
| **2.5** (180) | **as planned** (4 long and 8 successor sessions) | |
| **2.6** (181) | **as planned, four readings added:** acts against delivered binding entries by BINDING's rule; misses (re-reads and repeated errors of what a predecessor filed or the store held); deliveries used, by kind (binding, entry headline), beside the floor on the sessions' own reads; the cheap path's time per act against the line of 2.3 | the first aim, the miss side of the budget's pair (D10 table, D 852), J6's open part, open point 3 |
| 2.7 (182) | as planned; it decides 3a | |
| **3a.1 to 3a.6** (200-205) | **as shrunk by stage 0**, unchanged: the line (133,532 / 128,708) as trigger and backstop with the hand-over packet, no routing test; 3a.2 without the catalog cut; 12 sessions, not 16 | V lines 166-168; question 2 cannot bring the routing test back (2.2) |
| **3b** (210-214) | **not built**, unchanged | V line 169; count 6 on the meter |
| **stage 4** (216-229) | **waits** for Bilal's trained ranker, unchanged | the slot is now the one way code spans can come back at the act: admitted per kind by J11's test (A 520-524), against the untrained path's numbers here (0.980 to 1.000 unused at every budget) |

Tokens: the change shrinks the hook's text by about 92 % on this task [c: 4,190 / 54,842 kept] and its time by the
code channels' share, which is not measured; nothing in the plan's caps moves on that.

## 4. The starting set points for stage 2

| set point | start | basis |
|---|---|---|
| **the delivery budget** (D5 point 6; J6) | 9,000 characters per delivery: the platform's 10,000 less 1,000 kept for the cut's note, as built (N2 choice 8 and its 5 Dec invariant). Not moved | its other error, misses, is unmeasured (0 counted needs, C line 301), so D10's rule (D 863) has nothing to move it by; and binding entries filled at most 2,576 characters of one delivery here (R `binding_chars_per_event`: 2,576; 2,576, 2,518, 1,717), so it does not bind once code spans are gone |
| **what fills it** (D4 point 5; D5 point 1) | binding entries whole and first, never cut (one that does not fit goes whole to the next delivery, as built); then one headline per other entry (settled entries brought by words, identifiers or handles; unconfirmed and open ones as labelled hints), by distance and then score; then one count line pointing to the store. No code span headlines | 2.4: code spans 0.980 to 1.000 unused at every budget; entry headlines not decided (0.775, 40 items) and cheap (1,852 tokens over two sessions) |
| **the score floor** (D4 point 2) | unset: every entry candidate passes; the budget filled in order is the brake (D10 point 5) | nothing separates the 9 used entry headlines from the 31 unused by score on 40 items; D10's pair has no miss side yet |
| **reach** (D4 point 2) | one hop over the map's five link kinds, for entries; rulings `body_only` | V section 3 and count 5; here all 17 binding entries came by place or area, and reach brought spans almost only (1,148 items, 5 used), which now leave |
| **rarity for shared identifiers** | 0.001 of the store's entries, with the floor of one | V section 3; unchanged: the identifier route brought 618 items here, 2 used, as stage 0's replay foresaw (0.885 to 0.977 unused) |
| **the cheap path** (open point 3; plan 159) | at every act: the act's features, the refusal checks, and J9 steps 1 to 5 on the store's side only (entries by place, area, reach, met-before, handles and words; the check; binding first; entry headlines). No code channel at any act, the prompt included | 2.3: the slow events are lookups whose time grows with the act's text, spent on code candidates that question 4 finds unused |
| **the time line** the cheap path must meet | p90 at most 1 s per act and the hook at most 10 % of a session's wall time, measured in 2.6 through the bridge | the line of 2.3 |

## 5. What the trial could not test, and what that costs (question 5)

- **The hook's budget shared with kit v2's notices** (open point 2, A 626; plan 160-161). Not tested: kit v2 sends
  none. Cost now small: without code spans, the largest delivery here would have been 4,291 of 9,000 characters
  (the prompt's: 2,576 of binding entries, its entry headlines and the header; R and the outcome logs). The division rule stays open; the line's warning in
  3a (D5 point 8) is the first notice to share the budget.
- **Counted needs: 0** (C line 301). Each session was one window, so no re-read or repeated error counts, and the six
  cross-session needs of TASK did not recur. The miss side of every pair in D10's table is unmeasured, so the budget
  and floor start fixed (D10's own fall-back, D 894-896). Stage 2's successors are the first sessions where a miss
  can occur (a re-read or a repeated error of what a predecessor filed): 2.6 counts them.
- **Forked and resumed sessions.** Not exercised. Held ids are kept per session id (N2 "Not yet known"): a fork under
  a new id holds nothing and would be given its parent's binding entries again (about 2,600 characters at most here);
  whether a resume keeps its id was not checked. Stage 2's successors and 3a's hand-overs are fresh windows, where
  holding nothing is right, so the plan meets this only if kit v2 resumes or forks workers.
- **Power.** Two sessions per arm, 10 to 15 calls, one short task, one decision each. The smallest chance a 2-against-2
  split can show is 1 in 6; with run 1's controls 1 in 15; question 1's hand split reaches 1 in 56 only by counting
  run 1's failed-open hook sessions by what they received. Time per act rests on 35 events, the floor on 10 reads.
  Cost to stage 2: its trial is the same size per arm (two starts), so 2.6's counts are read per act or per entry
  (many units in a session), and 2.7 gives the chance split of every per-session comparison.
- **Also not exercised in a session:** the read cut (0 of 35 events; sessions read mostly through Bash), so D6's
  count (cut reads followed by the rest, D 576) is unread and its set points (200 lines, half the file) unmeasured;
  a refusal (0; the eight checks fired only on synthetic events before the sessions, RUN-1.6 run 2 line 12); Opus
  long sessions (plan line 89); the user's own hooks (both arms ran with project and local settings only).

## 6. What would settle each open count

- **The first aim (question 1):** a base rate with no model call: BINDING's rule run over stage 0's recorded sessions
  of the kit folder (`replay/B-kit`), with this store and its checks, for how often sessions acted against a checked
  ruling they did not have; then a trial act with an occasion: 2.4's job without its rulings in the opening prompt,
  and a program check for each decision ruling, so that what 2.1 read by hand is counted.
- **Calls to the first change (question 2):** nothing needed now; it moves no piece. Stage 2's successors against
  their first sessions give more of it.
- **Time per act (question 3):** the cheap path's time per act and share of wall in 2.6, against the line of 2.3.
- **Entry headlines (question 4):** their used share beside the floor over stage 2's sessions; a reader that sees the
  model's text keyed to an entry's words, since no session names entry ids (0 of 66 blocks).
- **The place key's binding clause (V's open clause):** the same as the first aim; the used rule cannot settle it,
  because a place-delivered entry is followed by the session's visit to that place whether or not it was used.
- **Misses, and with them D10's moves of the budget and the floor:** stage 2's successor sessions (2.6).
- **The read cut (D6):** a session that reads whole long files through the Read tool; or the cut extended to reads
  made by commands, which is a new design question, not a set point.

DONE 2026-12-05T14:38:36Z
