# Hand-back of S5a (step 3, carrying): published, engineered systems (papers), first part

Session S5a (Fable), 10 December 2026. Brief: `research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. Nothing was
run, built, fetched or tried. Nothing is designed, chosen or judged.

## Files

- `research-tree/build/units/kit-final/transfer/CARRY-S5a.md`: the whole. It is `CARRY-S5a.part1.md` to
  `CARRY-S5a.part5.md` joined in order; the parts are kept beside it. A reader takes the whole or the parts, not
  both.
- This file.

## The three counts

Checked by a program over the file: the rows of `STEP1-MAP.jsonl` for the old account and the entry numbers of the
five new accounts on one side; the "From" lines and the two numbered groups of list (a) on the other. Every id is
found once; none is in both; none is missing; none is unknown.

| account | entries | carried | not carried |
|---|---|---|---|
| `FIELD-PUBLISHED-SYSTEMS.md` (map rows A4-001 to A4-091, A5-001 to A5-096, A6-001 to A6-101) | 288 | 248 | 40 |
| `ACC-P05-published.md` (P05-1 to P05-21) | 21 | 21 | 0 |
| `ACC-P06-published.md` (P06-1 to P06-20) | 20 | 20 | 0 |
| `ACC-P07-published.md` (P07-1 to P07-15; partial) | 15 | 15 | 0 |
| `ACC-P11-published.md` (P11-1 to P11-19; partial) | 19 | 19 | 0 |
| `ACC-O4-published.md` (O4-1 to O4-12; partial) | 12 | 12 | 0 |
| all | 375 | 335 | 40 |

The 40 not carried: 37 rows of the old account that are notes of what had not been read or was not on disk (list
(a) says where each has since been read, or that it has not), and 3 rows on the course of one project. All 140 rows
that the record of the round before had dropped (the rows the brief's command prints) are among the carried, except
those 3.

## The mechanisms: 54 (S5a-1 to S5a-54), by the first group each names

| group | mechanisms | count |
|---|---|---|
| 1 | S5a-1 to S5a-11, S5a-39, S5a-40, S5a-51 | 14 |
| 3 | S5a-30, S5a-41 | 2 |
| 4 | S5a-24, S5a-27, S5a-28, S5a-31, S5a-32, S5a-36 | 6 |
| 5 | S5a-16, S5a-25 | 2 |
| 6 | S5a-13, S5a-33 | 2 |
| 7 | S5a-19, S5a-21, S5a-42, S5a-50 | 4 |
| 8 | S5a-15, S5a-18, S5a-20, S5a-22, S5a-26, S5a-29, S5a-37, S5a-38, S5a-43 | 9 |
| 9 (a) | S5a-14, S5a-48 | 2 |
| 9 (f) | S5a-44 | 1 |
| `new: locating` (S1's group) | S5a-46, S5a-47, S5a-49 | 3 |
| `new: invalidation and reuse` (S1's group) | S5a-23, S5a-34 | 2 |
| new: when the plan is made (S2's group) | S5a-17 | 1 |
| new: measuring the result (S7's group) | S5a-52, S5a-53, S5a-54 | 3 |
| new: one narrow interface between the parts (S5b's group) | S5a-12 | 1 |
| new: selection turned into training (S5b's group) | S5a-35 | 1 |
| new: enforcement outside the model (S4b's group) | S5a-45 | 1 |

Most name a second group after "also". Groups 2, 9 (b) to (e) and 10 are named only as second groups.

## New groups named here

None. Every mechanism went into one of the record's ten groups or into a group an earlier session had named. "New:
the platform's forms of a worker" (S4b's) is used as a second group only (S5a-6, S5a-7, S5a-37).

## Which mechanisms rest on an account only

16 of the 54. From the new accounts, where the brief allows it: S5a-34, S5a-38, S5a-39, S5a-41, S5a-42, S5a-43,
S5a-45, S5a-46, S5a-47, S5a-50, S5a-51, S5a-53, S5a-54. **From the old account, against the brief's rule 3:**
S5a-12 and S5a-14 (the lines were not among those opened; each says so and carries no size for the kit) and S5a-30
(see "What could not be done", 1). The other 38 have at least one place opened here; their "Opened" lines say which
statements still rest on the account.

## Places opened by this session

Under `research-runs\kit-redo-2026-12-07\published-systems\`, at the lines each "Opened" line names:
`churchill-2015`, `halvade-2015`, `virtualflow-2020` (`text-from-xml.txt`); `adam-2013`, `nothaft-sigmod-2015`,
`toil-2017`, `foldingathome-genomeathome`, `foldingathome-beberg-2009`, `msm-chodera-noe-2014`,
`msm-schwantes-2014`, `ai-co-scientist`, `ai-kosmos`, `ai-biodiscoveryagent`, `plan-segler-mcts`, `plan-askcos`,
`plan-retro-star` (`squeezed.txt`); `nothaft-thesis-2017`, `gatk-2010`, `gatk-spark-2018`, `parabricks-bmc-2023`,
`adshcspark-2019`, `fireworks-2015`, `ai-el-agente`, `ai-paperqa2` (`text.txt`). By search for named constants in
four archives under `repos\`: `fireworks` (`fw_config.py`), `toil` (`job.py`), `VFVS` (`all.ctrl`,
`prepare-todolists.sh`), `fah-client-bastet` (`Unit.cpp`). In the repository: the hand-backs of S5b and S7, the
head of `CARRY-S7.md`, and the "Group: new:" lines of the carry files then present.

## What the opening found (each is written where it is used)

- The balanced-regions paper's two ratios give, by its own formula, a serial share of about 0.5 % against about 6 %
  for the designs that keep their merges. At four workers that is 3.9 against 3.4: the price of the serial share is
  small at the width a window sustains and large only in a burst (S5a-1; list c, row 1).
- Pieces per worker in the field's own runs: 21 to 26 at 92 % efficiency, 7 to 15 at 90 %, 3.5 to 7 at 70 %
  (S5a-5).
- The waiting law in tries: the gain of M attempts is (1 - (1 - q)^M)/q, near M only for a small pass share and
  never above 1/q (S5a-24; list c, row 6).
- One proposer's published accuracy (first choice 33 to 53 %, one of ten 56 to 85 %) means its ten candidates were
  worth about 2 to 2.5 independent tries: the only size for dependence in these accounts, and from another field
  (S5a-36; list c, row 7).
- An agent tree that writes and runs code spent 15.9 tokens per token it held at the end, and 62 % of its events
  were orders and reports (S5a-37).
- With the right to refuse, one system did 66 % right, handed 21.9 % back named and did 11.6 % wrong (S5a-50).
- The agent system with the shared world model proposes tasks only between cycles: it stands on the "held for the
  next round" side of the record's row 3 (S5a-29; list c, row 8).
- The words "caused by a sort order invariant", which S5b's hand-back did not find in `text.txt`, stand in
  `nothaft-sigmod-2015\squeezed.txt` at lines 392 to 393 (S5a-15).
- The link-following step's worked example, which `ACC-P11` copies as two statements that seem to disagree, is
  consistent: the two belong to two values of the fraction (S5a-49).
- In the planner's results table one figure is lost in the plain copy, as `ACC-O4` says (S5a-35).
- The screening platform's and the workflow system's default constants are as the old account gives them. The
  volunteer client also clears its count of retries after two minutes of running, which the account does not have
  (S5a-19).

## What could not be done

1. **One text was not opened on purpose:** the one on which the platform's safety check stopped reader O4. The old
   account's four entries from it (A4-013 to A4-016) are carried in S5a-30 on the account alone, marked so; its
   figure of 88 % needs lines 381 to 386 opened before a choice leans on it.
2. **Old-account entries carried without their place opened:** S5a-12 and S5a-14 whole; the workflow engine's
   default values and the body of the client's stall test (S5a-18, S5a-19); the counts and run times of S5a-10; the
   165 minutes of S5a-9; the accuracy ranges of S5a-36 (the one case where a size for the kit's Q9 is computed from
   figures on the account; the block says so). List "Limits of this file" in part 5 names them.
3. **The three partial accounts** were carried as written and nothing beyond them was opened: two agent systems
   have no entry (their readers were stopped), one research system's later part and the tree-search planner's
   unread parts stay unread.
4. **Tables of `ACC-P05` that came through out of line** were used only where the main text restates the figure;
   those restated lines were opened.
5. **The code entries of the old account** (39 map rows) overlap with what session S3b will carry from the new
   accounts of the same archives; `CARRY-S3b.md` did not exist when this was written, so no block of it is named.
6. Every size for the kit is my arithmetic on a field's law and is marked [mine]; none is a result. One head, of
   the same model as the accounts' readers.

## For the join

- Every block has the brief's nine lines with the brief's labels; a mark such as [account] stands after the
  label's colon.
- "Group:" gives the first group, then "also ...". New groups first named by S1 are in backticks as S1 wrote them.
- The five lists are headed `## (a)` to `## (e)`; a short section "Limits of this file" follows (e).
- In list (a) the entry ids stand in its two numbered groups; the paragraph after them names no id.
- Two programs' patches were applied to the parts after writing (labels put in the brief's form; one missed entry,
  A4-045, added to S5a-1; three "Group" lines and two sentences reworded). The whole was joined after them.

## Tokens

By my own reckoning, not counted from the transcript: about 3 M of the 8 M limit (eleven messages, the window
growing from about 170 K to about 370 K). Such reckonings run low. The platform's safety check stopped nothing.

DONE S5a carried=335 not_carried=40
