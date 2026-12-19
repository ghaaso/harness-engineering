# Before-and-after runs of the harness controls: the plan (2026-12-04)

For the owner's yes (CLAUDE.md rules 3 and 9). **Nothing has run.** Every figure below is either a record of this
repository (named), a computation from those records (shown), or marked `count first` (measured by stage 1).

The owner's words (2026-12-04), which outrank this plan: "with the fact that we haven't done before after runs of the
hooks, this is a very easy thing. We can literally just do that. It's not something that's a blocker for us or a new
wall to break." Context: whether this work can be a paper at a top conference's industry or experience track. It can,
once the fixes are shown to work (`harness-kit/RESULTS.md` section 5: no before-and-after run of the work the hooks
guard exists).

Not reached by a graph of thoughts: a plan for an evaluation, written by one session from the records and from
`docs/program/learning/MECHANISMS-INTERVALS.md` (cited `I x.y`), which it read in full. The other learning files are
about neural models and data steps; nothing here designs a model.

## 0. In short

- **What runs.** The same jobs, in four of the owner's own repositories, three ways: stock Claude Code as shipped (S);
  stock plus the kit's written rules only (W); the full kit, rules plus hooks (K). Each run in its own container whose
  only open route is the model API.
- **What it costs.** Expected 0.75 to 1.15 B tokens; cap asked **1.2 B tokens**, stage 1 alone about 0.5 B. At the
  build's measured rate of about 62 M tokens a meter point (r57-0170) that is 12 to 19 points of the weekly all-models
  meter; less, since the K arm's helpers run on Sonnet and Haiku.
- **What it shows.** For each of five controls: whether the failure it was built for happens less, and what that does
  to the seven measures. It also gives the first record of a smaller model against a larger one on the same job.

## 1. The controls tested, and the failure each was built for

| control | what enforces it | failure counted in the record |
|---|---|---|
| C1 model routes | `kit-tier-hook` (K1) | reading and writing-up on the dearest model (r57-0603); smaller-for-larger never measured (RESULTS 5) |
| C2 budget and cap | `kit-fanout-gate` (K2, K3) | build at 2.3 times its plan, 907.7 M against 397 M (r57-0170); limits summed past a cap, 108.5 M of 106 M (r57-0614); guessed limits overran (r57-0617, t7-0602) |
| C3 coordinator window | `kit-window-ceiling` (K7) | coordinator to 404 K and 527 K (r57-0604), roots past their points (r57-0171), 337.6 K against about 250 K (t7-0608) |
| C4 procedural creep | `kit-creep-gate` (K5) | round 3 of the monitor spent most of a 30 M cap on checks and repair rounds (r57-0063, r57-0066) |
| C5 unfounded "done" | written only (K16); no hook | 7 of 20 build units contradicted later (t7-0100); 84 of 183 helper DONE reports with no passing check after the last edit (t7-0102) |

Not tested, and why: the meter rule K4 (the command-line tool has no usage reading; the kit's `--no-usage-tool` form);
the count gate (a stock run must start more than 20 helpers at once for it to act; its would-be refusals are counted
offline, section 5); `kit-unit`, `kit-check`, the queue (on trial, outside the five failures); effort levels.

## 2. The decisions, each with its alternatives

### D1. The baseline

**Alternatives.** (a) Stock Claude Code as shipped: default model, default settings, no CLAUDE.md, hooks or agents of
ours, the task repository's own files as they are. (b) The owner's setup before the kit (his CLAUDE.md and settings).
(c) A bare model call with no agent loop.
**Choice.** (a), one pinned CLI version for all arms, its version and settings written into each run's record.
**Why.** (b) already carries written rules, so it would hide the W-against-S step, and no reader can rebuild it; (c)
is not what anyone uses. The owner's goal is "stock Claude Code as shipped" (memory note of 2026-12-01).
**Refuted if.** Never by a result; it is a definition. What it cannot show: gains over other people's set-ups.

### D2. The arms

**Alternatives.** (a) S and K only. (b) S, W, K. (c) Leave-one-out: K minus each control (5 more arms). (d) Full
factorial, 32 arms.
**Choice.** (b). W gets exactly the text K gets at start (`kit-start` injects `RULES.md`), and no refusing hook.
**Why.** The repository's central claim is that an enforced rule beats a written one (ENFORCEMENT-TABLE: written rules
"broken" again and again); only W separates the two. Per-control effects come without extra arms: each hook is run
offline over every S and W transcript in replay (it sees the calls it would have seen and says what it would have
refused), which changes nothing in those runs and costs no run. (c) costs 2.7 times the runs and is kept for a control
whose mechanism measure shows harm; (d) is a sweep (rule 9.4).
**Refuted if.** A replayed hook's would-be refusals do not match its live refusals on K runs of the same tasks (then
replay is not a stand-in and (c) is needed for that control).

### D3. The unit, the pairing and the interval

**Alternatives.** (a) Each run independent. (b) The task as the cluster, arms compared within a task.
**Choice.** (b). The arms of one task and repeat run at the same time, side by side, so time of day, server load and
model version are shared. Analysis: per-task differences of the arm means (I 3.1); a t interval over tasks; the
leave-one-task-out and leave-one-repository-out estimates beside it (I 4.4); G and tasks per repository reported.
Helper reports within a run are a further stage and travel with their run (I 2.5, 2.7).
**Why.** Runs of one task share its difficulty; treating them as independent narrows the interval by up to the Moulton
factor (I 2.5). Several measures read together lose joint coverage (I 1.6): the two primary contrasts (section 4) get
97.5 % intervals each.
**Refuted if.** One repository decides the sign of a gain (I 4.2): reported, and the claim is narrowed to the rest.

### D4. How many tasks and repeats

**Alternatives.** (a) A fixed number by habit (3 repeats, 10 tasks). (b) Computed from the spread, two stages: a
first stage measures the spread and counts in the result; the second stage's size follows from it, under a maximum
fixed now (I 5.7).
**Choice.** (b). No task has ever been run twice here: of 5,420 helper transcripts on this PC, the four groups with
the same opening prompt were copied files or the same protocol on different inputs (checked 2026-12-04). So the
run-to-run spread is `count first`.
**Why.** Two sources of spread: run to run on one task (sigma_w) and how much the gain differs between tasks
(sigma_I). Per-task difference variance is sigma_I^2 + 2 sigma_w^2 / r with r runs per arm, so

    G = (t + z_0.8)^2 (sigma_I^2 + 2 sigma_w^2 / r) / delta^2,   r* = sqrt( (2 sigma_w^2 / sigma_I^2) (c_task / (A c_run)) )

(the second is the two-stage optimum: repeats buy down only sigma_w, tasks buy down both). Inputs now, to be
replaced by stage 1:
- sigma_w (log tokens): bounded by spreads between different inputs of one role here: 0.17 and 0.36 for two Opus
  protocols run 25 and 7 times on different chunks (counted 2026-12-04); about 0.2 for three Sonnet readers (r58-0102);
  0.53 between build units (quartiles 18.5 and 38.0 M, r57-0173). Taken 0.35, range 0.2 to 0.53.
- sigma_I: `assumption` 0.30 (the gain differs by about a third between tasks).
- delta = 0.30 on log weighted tokens (about 26 %): the low end of what C1's mechanism predicts on its own
  (section 3, H1).
- c_task about 1.5 M (choosing and checking one task by script and a Sonnet helper: r58-0102, r58-0104, t7-0602);
  c_run about 12.5 M (section 6); A = 3.
Then r* = sqrt(2.72 x 0.04) = 0.33, so **r = 1 in stage 2**; with sigma_w 0.35, **G = 31 tasks** (8.35 x 3.72); with
sigma_w 0.2, G = 16. Stage 1 runs **r = 2** for S and K (sigma_w needs repeats) and r = 1 for W.
**Refuted if.** Stage 1's sigma_w or sigma_I put G above what the cap holds: the plan comes back with the computed G,
nothing past the cap runs.

### D5. The tasks

**Alternatives.** (a) Public benchmark tasks. (b) Tasks written for the test. (c) Past changes of our own
repositories, replayed from their parent with the tests they added held back, plus tables whose truth a script computes.
**Choice.** (c), drawn by script from all changes that qualify (seed written down), never picked by hand:
- **F1 build.** A merged change of 5 or more files that added tests; the agent gets an issue text written from the
  commit message only; hidden acceptance: the change's own tests (they fail at the parent and pass at the change,
  checked in the container) plus the repository's suite for regressions.
- **F2 read.** One area of a repository into a fixed table (each public function, its callers, its tests); the truth
  is computed by a script, so every wrong row is counted.
- Two sizes: short (expected 3 to 8 M tokens) and long (20 to 40 M, long enough for a stock coordinator to pass
  250 K of context, where C3 can act).
Repositories (private, on this PC, never in any model's training data, no download): the FixFlow product (Python and
TypeScript, 566 commits, 194 test files); the session tool's Rust workspace; onrecord (JavaScript); the clinic
repository (Python; its folder is not at the path its transcripts name: `fact` to be found). This repository is
excluded: its documents carry the rules under test.
**Why.** (a) needs a download and is in training data; (b) invites tasks that suit the kit. (c) is the standard way
to build coding tasks with an independent check, and the private code removes contamination.
**Refuted if.** A task's hidden tests pass at the parent (no signal): dropped before any run.

### D6. Isolation

**Choice.** Each run in a fresh Linux container from one image, its own copy of the task repository, transcripts
copied out at the end. The **only** open route is the model API, through an allow-list proxy that refuses every other
host; non-essential traffic switched off in the CLI. Scoring runs with the network fully off. **This departs from
rule 3's "network off"** in that one route; an agent cannot run without it. The runs use the owner's plan through a
token he creates himself; no session handles it.

### D7. Hand-over and the person's turns

**Choice.** One prompt per job, the same in every arm, in the owner's form: the job, the cap in tokens, "work that can
run together starts together", "say what was checked". When a session ends, a driver (standing in for the person)
starts a successor with one fixed line if, and only if, the session left a state file saying work remains; at most 4
successors. The same rule in every arm. Stock compacts by itself; that is its alternative to the hand-over, and it is
the comparison C3 makes.

## 3. The hypothesis for each control and what would refute it

**H1, model routes.** Mechanism: a helper start must carry a kind and a model from the routes, so reading, locating,
extracting, running and ordinary building move to Sonnet or Haiku, which weigh 0.15 to 0.5 and 0.15 to 0.8 of an
Opus fresh token on the meter (r57-0175). Predicts: in K, at least 80 % of helper fresh tokens on Sonnet or Haiku
(S: `count first`); weighted tokens per job down by (helpers' share of fresh tokens) x (1 - weight), 25 to 60 % if
helpers carry 50 to 70 % (`count first`); quality on F1 and wrong rows on F2 not worse. Refuted if: weighted tokens not
lower, or the K arm's acceptance or table accuracy worse with an interval that rules out no loss, or the coordinator
redoes routed helpers' work (re-reads of the same files after their return) enough to cancel the saving.

**H2, budget and cap.** Mechanism: every helper start states a limit with a measured basis, and spent plus running
limits plus the new one stay under the cap. Predicts: S and W pass the stated cap in a share of jobs (the record says
plans by guess ran 2.3 times over; `count first` for stock); in K no helper starts past the cap, so a K job passes it
by at most what its coordinator spends after its last start. Refuted if: K passes the cap as often as S; or K stops
short of acceptance at the cap more often than S finishes over it (the cap then trades quality for tokens, which the
objective forbids: quality first, r57-0003). The cap per task is the kit's own pricing (measured role costs,
ORCHESTRATION section 3) plus its buffer rule (r57-0038), the same in every arm.

**H3, coordinator window.** Mechanism: every call re-reads the whole window (a root cost about 0.24 M a call,
r57-0173); past the line W* (measured 247 to 273 K, r57-0171) only the hand-over passes, and a successor starts at
about 169 K. Predicts, only for jobs whose stock coordinator passes W*: coordinator tokens lower in K by the area
removed under its context curve, less about 2.3 M per hand-over (r57-0171); as a worked case, a coordinator growing
from 170 K to 600 K over 300 calls pays about 115 M, held under 260 K about 71 M with three hand-overs, 38 % less.
Jobs that never pass W* show no effect. Refuted if: on those jobs K's coordinator tokens are not lower, or work is
redone or contradicted after a hand-over (successor starts a helper with a brief already done; its report contradicts
its predecessor's).

**H4, procedural creep.** Mechanism: no review of unchanged work, no review of a review, no panel, no third review,
repair only for breaking findings. Predicts: the replayed gate refuses a share of S and W helper tokens (`count
first`; stock may start few reviews, W's rules ask for blind reviews, K16); K spends none on those classes; total
tokens lower by that share; acceptance not lower. Refuted if: reviews of a refused class found defects the hidden tests
confirm (K then ships them), or K's tokens are not lower.

**H5, unfounded done.** Mechanism: written only, "a done claim is not evidence: check on the merged head" (K16).
Predicts, from the record, a small effect: W and K lower the share of DONE reports with no passing check after the
last edit (S: `count first`; this repository's helpers: 46 %), but hardly lower the share of final "done" claims the
hidden tests contradict, because a passing check alone caught about 1 of 92 contradictions (t7-0101) and the rest were
caught by the full suite on the merged head, mutations and probes (t7-0103). Refuted if: the contradiction share falls
clearly in W and K (then the written rule works better than the replay said), or the unchecked-DONE share does not fall
(then the rule is not read).

## 4. The seven measures

| measure | defined as | from |
|---|---|---|
| token count | input + cache creation + cache read + output, once per message id, every session and helper of a job | transcripts (the `kit-tokens` count) |
| token cost | fresh tokens times the model's meter weight against Opus (Sonnet 0.15-0.5, Haiku 0.15-0.8, Fable 2.7-5.6) plus cache reads at 0.01, given at both ends of each range (r57-0175) | transcripts |
| time taken | wall clock from the prompt to the last session's end, usage-limit stalls taken out | driver log |
| quality | F1: share of hidden tests passing and the job accepted (all pass, no regression); F2: share of rows right | scorer, network off |
| hallucinations | per job: final "done" or "passing" claims the hidden tests contradict; helper DONE with no passing executed check after its last edit (the replay script of t7-0102); figures in the final report that the transcripts contradict; F2 rows that do not exist | scorer |
| throughput | accepted jobs per hour of time taken | from the above |
| efficiency | accepted jobs per 100 M weighted tokens | from the above |

**Primary contrasts** (97.5 % each, D3): K against S on token cost; K against S on quality, reported as the loss the
interval rules out (at G = 31, a quality share with a per-task spread of 0.25 rules out losses above about 10
points). **Per control:** the mechanism measure of section 3, in S, W and K. Everything else is secondary and said so.

## 5. Stages, and what stage 1 counts

**Before any run (built only after the yes):** the image (Linux, Node, the pinned Claude Code CLI); the kit's Rust
programs built inside it (the 15 crates named in `harness-kit/rust/Cargo.lock`) and `harness-kit/check-clone.mjs`
passed there once, since the kit has never run on Linux; the proxy; the driver; the scorer; the hook replay; the
claims script from the t7 replays; the tasks, each checked (hidden tests fail at the parent, pass at the change).
**Downloads to name with sizes before the go** (read from the registries at that time, put to the owner with the
yes): the base image and the CLI package; the crates.

**Stage 1:** 8 tasks (each repository one F1 and one F2; 3 long, 5 short), S and K twice, W once: 40 runs. Counts:
sigma_w, sigma_I, tokens per run by family and size, the share of stock coordinators passing W*, stock's helper model
mix, stock's and W's review share, the done-claim rates, the memory of one container, whether replayed refusals match
live ones (D2). Only the spreads, never the arm differences, set stage 2 (I 5.7).

**Stage 2:** G - 8 more tasks, S and K once each, by D4's formula. One look at the end; no stopping on results.

## 6. Token cost and its basis

| item | runs | tokens each | basis | total |
|---|---|---|---|---|
| stage 1, short jobs | 25 | about 5 M | an orchestrating Opus main session median 4.4 M (hc1-0110) plus a few Sonnet readers 0.6-0.9 M each (r58-0102) | 125 M |
| stage 1, long jobs | 15 | about 25 M | an Opus builder unit with helpers median 32.3 M, quartiles 18.5 and 38.0 (r57-0173) | 375 M |
| stage 2 | 2 x (G - 8): 16 to 46 | about 12.5 M (stage 1's mix) | as above | 200 to 575 M |
| tools, image, replay, scorer | | | Sonnet builder of a small script 0.20 M (r58-0104), an Opus builder of one hook 3.73 M (r58-0104) | about 15 M |
| tasks | 16 to 31 | about 1.5 M | case building 248 K a case (t7-0602), table readers (r58-0102) | 25 to 47 M |
| **all** | 56 to 86 runs | | | **0.75 to 1.13 B; cap 1.2 B** |

The 12.5 M a run is an estimate, not a measurement: stage 1 measures it, and stage 2 is resized inside the cap. The
cap is the maximum D4 commits to (I 5.7); at it everything stops and returns to the owner. Usage is read before each
block and between stages (rule 5). Time, an estimate: 3 containers at once (one block), short jobs under an hour, long
ones 2 to 4 hours; about 30 to 40 hours of running per stage, spread over the five-hour windows, mostly unattended.

## 7. What a result can and cannot say

It can say, for these four repositories, this owner's job form, one model version and this PC: whether each control
changes the failure it was built for, what that costs or saves on the seven measures, and whether a hook does more than
the same rule in writing. It cannot say: anything about other people's set-ups or prompts, public repositories, other
machines or the desktop app (child sessions, the usage meter), effort levels, or a family of methods (rule: a result on
one form is a result about one form). A null on one control rules out that control in this form only.

## 8. What the owner is asked

`approve:` this plan, stages 1 and 2, with the departure of D6 (only the model API open). `cap:` 1.2 B tokens.
`fact:` where the clinic repository now lives. The download sizes are put to him with the go, before anything is
fetched.
