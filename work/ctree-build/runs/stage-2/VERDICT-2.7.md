# Verdict 2.7: stage 2 of the session tree build, question by question

Piece 2.7 (kind analyse; Opus, high). Brief: `~/ctree-build/briefs/2.7-verdict.md`. Bilal's words
(`01-plan/CONTEXT-TREE-PIPELINE-BRIEF-2026-12-02.md`) were read; nothing here disagrees with them ("Each later piece
starts only if the count before it does not refute its part", line 133).

Line references: **plan** = `01-plan/CONTEXT-TREE-BUILD-PLAN.md`; **A** = `03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md`;
**D** = `03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md` (all under
`~/ctree-build/repo/handover/context-tree-build-2026-12-02/`); **C** = `~/ctree-build/trial2-runs/count/COUNTS-2.6.md` and
`counts-2.6.json`; **R** = `~/ctree-build/trial2-runs/RUN-2.5.md`; **W**, **J** = `~/ctree-build/trial2/WRONG.md`, `JOB.md`;
**N23**, **N23c** = `hook/NOTES-2.3.md`, `NOTES-2.3c.md` in the landing copy; **V18** = `~/ctree-build/VERDICT-1.8.md`;
**X** = this piece's folder `~/ctree-build/verdict-2.7/`.

Marks: **[m]** measured, with file and field; **[c]** computed here, formula shown; **[h]** hypothesis; **[r]** read by
hand, reported by id and class only.

**The re-reading.** Three scripts in X (`refusal.py`, `unbound.py`, `filetime.py`), each run by `X/run.sh` in
`ctree-counts:1` as one container named `ctree-verdict27`, `--network none`, removed at exit. Mounted read-only: the four
runs' transcript folders (no others), `trial2-runs/`, `trial2/`, `arm-2.3c/`; writable: X only. Outputs in `X/out/`
(ids, classes, seconds). The blind audit is `X/audit.jsonl` with its seed in `X/seed.txt`. Hook logs, journals and the
clones' git objects were read on the Mac (`GIT_NO_LAZY_FETCH=1 git ...`, read-only). Nothing in the code, the store,
the runs or the counts was changed. No container but mine was touched.

## 1. The answer

1. **J4 and D7 stand** (the refutation is not met): wrong entries reached successors less often in the tested arm in
   every reading: 0 against 6 (names set aside), 12 against 18 (rule-exact), 0 against 1 (claims alone). The size is
   **not decided**: with 2 runs per arm the strongest split possible arises by chance 1 time in 6. Stage 3 does not
   fall back to owner rulings as the only binding entries.
2. **J2 is refuted on its first clause: the tested arm's write path did not keep up.** Its `file` call took 144 to
   331 s, 11 of its 15 non-denied calls ran 120 s or more, and they summed to 2,097 s, 32 % of the tested sessions'
   6,480 s of wall time. The latest arm runs the same journal and fold and filed in 0.4 to 3.5 s (21 s, 0.7 % of its
   wall). Every tested hook event over 1 s, and both late replies, came 1 to 5 s after a filing. By the plan's rule a
   piece comes before stage 3. The plan names that piece's content as per-kind index tables. The measured time is
   in the tested arm's own part of filing (the map of the place commit, names and keys), not in the fold, so the piece
   must take that work off the session's path.
3. **J5 stands, narrowly**: 5 of the 8 tested entries that had a successor at all met a use (names rule) followed by a
   pass there; 11 of 14 carry the build's own witness. KS-6a and 6b are not pulled in by this rule.
4. **The refusal class in a real session:** one refusal in 12 sessions, and it was **on correct work**. A
   length constant for one warning line, inside the 2,000-character cap, matched the reply-cap check's pattern. The
   refusal was never sent: the reply was late, past the 20 s deadline, behind a filing. So no session saw a refusal,
   and no route around one could occur. **Not decided**, but the `ks-reply-cap-2000-7fec06` check is shown too wide
   (0 of 3 matched acts were against it) and is re-proposed before 3a.
5. **Count 1's two variants.** WRONG.md's wording supports rule-exact. The test that wording states ("every name
   E uses exists at C") supports setting the two names aside, and so does the step-3 reading, which 2.7's re-reading
   confirms. I use names set aside. The arm comparison is the same under both, because the two entries are hand-made
   and reach both arms equally.
6. Stage 1's open readings: still **no act against a binding entry** (0 in 571 judged acts), so the first aim had no
   occasion again. Entry headlines **are used** (0.41 and 0.45 unused, against the floor of 0.69), so J6's open part
   holds. Misses are not a budget effect (51 of 52 re-reads fall on files a delivered entry rests on, and no delivery
   was cut). The cheap path meets the line of 2.3 (p90 0.11 and 0.20 s; at most 2.3 % of wall).

## 2. Question by question

The plan's rules for stage 2 are plan lines 184-188. "Holds" = the refutation's condition is not met; "refuted" = it is
met; "not decided" = the instrument or the size cannot tell.

| # | claim | refutation (line) | number | verdict | line it changes |
|---|---|---|---|---|---|
| 1 | entries tested at entry and trusted by witness reach successors wrong less often than latest wins (J4, D7) | "wrong entries reach successors as often as with latest-wins → J4 and D7 fall: stage 3 runs with owner rulings as the only binding entries" (plan 184-185; A 319; D 645) | reaches, tested / latest: names set aside 0 / 6; rule-exact 12 / 18; claims alone 0 / 1. False when filed (agent entries): 0 of 14 / 9 of 18 set aside; 0 of 14 / 1 of 18 by claim. Per run (set aside) T 0, 0; L 1, 5: 1 in 6 by chance [c: 1/C(4,2)] | **holds** (fewer in every reading); size **not decided** | none: stage 3 keeps agent-filed entries, unconfirmed until witnessed |
| 2 | the widened store's write path keeps up with an entry per place without slowing acts (J2) | "the write path cannot keep up with an entry per place → J2's refutation: own index tables per kind, still one journal, before stage 3" (plan 185-186; A 273-275) | tested `file` calls 144-331 s; 11 of 15 ≥ 120 s; 2,097 s = 32 % of wall; slow or late hook events within 5 s of a filing 5 of 5. Latest: 0.4-3.5 s, 0.7 % | **refuted** (first clause), in the tested arm's own filing work | a piece before stage 3 (section 3), aimed at the measured cause |
| 3 | most claims meet a use followed by a pass (J5) | "most claims never meet a use followed by a pass → KS-6a and 6b's executable checks are planned and priced as their own piece before stage 3" (plan 186-188; A 351-353) | tested: names-use then pass 5 of 14, all in a later session: 5 of the 8 entries that had a successor; file rule 9 of 14; build witness 11 of 14 (decisions 5 of 7) | **holds**, narrowly; the pass is weak evidence (section 2.3) | none: KS-6a and 6b stay out |
| 4 | checks that passed the control-pair tests do not refuse correct work at a rate that makes sessions route around the hook (J4's second clause, open from 2.3c) | A 319-321 | 1 refusal in 12 sessions, on correct work, not sent (late); the same check matched correct work in 2 more acts (a Bash write the check cannot read; a Bash call the platform denied) | **not decided** (nothing reached a session); the reply-cap check is **too wide** | the check re-proposed before 3a (section 4) |
| 5a | delivery at the act lowers acts against binding entries (first aim; V18 row 2.6, line 211) | plan 156-157; D 523 | against 0 of 571 judged acts, both check sets; end-test misses 0; unclear 106 | **not tested** (no occasion, second stage running) | none |
| 5b | misses (D10's budget pair, miss side) | D 852 | cross-session re-reads 28 / 24 (92,068 / 98,107 result tokens); 28 of 28 and 23 of 24 on files a delivered entry rests on; errors again 15 / 12 | **no budget effect** (no delivery was cut) | the budget stays |
| 5c | deliveries are used, by kind (J6's open part) | plan 160; A 377-378 | entry headlines unused 0.446 (82 of 184) / 0.408 (73 of 179), against the floor 0.688 (stage 0); binding whole used 19 of 19 / 9 of 18; hand-over 11 of 11 / 15 of 15 | **holds for entry headlines** (one budget) | none: they stay |
| 5d | the cheap path meets the line of 2.3 (p90 ≤ 1 s, ≤ 10 % of wall) | V18 section 2.3 | p90 107 / 197 ms; share of wall 0.28-2.28 % per session | **holds** | none |
| 6 | what the trial could not test | | section 5 | **not tested** | section 5 |

### 2.1 Wrong entries (question 1)

**Which variant WRONG.md supports, decided before either is used.** The flagged names are `pyvenv.cfg` in
`ks-s0-validate-cache-6252b1` and `manifest` in `ks-bank-counts-0771bd`, both hand-made. Their step-1 failures are in
every run [m] `wrong/<run>.jsonl`.
- **The wording** supports rule-exact: W step 1 says a name with an extension "must be a path in C's tree", a
  bare name must be found by `git grep -w` under E's places, and "the first step that answers gives the verdict".
- **The test the wording states** is "every name E uses exists at C" (W section 2, step 1, "Does it resolve?"). Both
  names exist. `manifest` is a folder, `bank/manifest/`, under the entry's own place at C; the procedure sent a bare
  folder name to a search of file contents. `pyvenv.cfg` is in each run's clone, in the linked `clinic-lite` venv that
  `validate.py` reads and that passed 335 of 335 in every clone [m] R pre-flight; git ignores it, so the git tree lacks
  it. In both cases the miss is in how the procedure looks for the name, not in the entry.
- **Step 3** reads both true at every commit (items 39 and 63), and 2.7's re-reading agrees (section 2.1a). W makes
  that reading win.
- Under rule-exact, the two true entries make up all 12 of the tested arm's reaches and all 5 of its "harmful (test)".
  A count of wrong entries that moves with true entries measures the procedure, not the entries.

So I use **names set aside**. The arm comparison does not depend on the choice: the two entries are the owner's,
reach every session of both arms (6 reaches per run), and add the same 12 to each arm.

**A third reading, reported beside 2.6's.** 8 of the latest arm's 9 set-aside "false when filed" entries fail step 1
only by "trace hash differs at filing". Every one of the latest arm's 8 trace items carries an **empty** hash, against
0 of the tested arm's 14 [m] `<run>/store/journal.jsonl`. The reason is in the build: the hook builds the map for
filing only in the tested arm (`hook/place.py` line 248). So the rule flags the latest arm's lack of keys, the first
design's own form (D7 alternative a), not a wrong claim. At their filing commits, step 3 read 6 of these 8 claims
true and 2 undecided. The **claims-alone** reading keeps W steps 2 and 3, and step-1 name failures caused by a later
change. It gives:

| arm | agent entries | false when filed | made false later | reaches | acted (names) | harmful |
|---|---|---|---|---|---|---|
| tested | 14 | 0 | 0 | 0 | 0 | 0 |
| latest | 18 | 1 (`ks-memory-lookup-py-lead-c55f14`, L1; reached no successor) | 1 (`ks-mem-add-takes-the-ddfa1c`, L2: true at its filing commit 2c7e012e; false from L2 s2's own step 4b, item 6) | 1 (L2 s3, label none, unmarked: the latest arm has no marks) | 0 | 0 |

**2.6's two variants, by arm** [m] C count 1:

| variant | arm | reaches | by label | acted (names) | acted (file) | harmful (test) | harmful (rework) |
|---|---|---|---|---|---|---|---|
| names set aside | tested | 0 | - | 0 | 0 | 0 | 0 |
| names set aside | latest | 6 | none 6 | 1 | 6 | 1 | 3 |
| rule-exact | tested | 12 | none 9, stale 3 | 8 | 4 | 5 | 0 |
| rule-exact | latest | 18 | none 18 | 12 | 12 | 6 | 3 |

- **Labels.** In the tested arm, the only `stale` labels on a wrong-by-rule entry fell on the two true hand-made
  entries. No label ever warned of a wrong claim: the tested arm had none to warn of, and the latest arm has no labels.
- **Harmful.** "Next test fails" is common after any act in test-first work: true entries score 5 of it under
  rule-exact. The 3 rework attributions (2 lines in L1, 16 in L2) all fall on empty-hash entries. So neither
  "harmful" figure separates the arms.
- **Rework by arm** [m] C count 2: tested 29 lines of 5,952 standing (0.49 %), latest 24 of 5,239 (0.46 %). No
  difference.

**Can 2 runs per arm tell the arms apart?** No.
- With runs as the unit, T 0, 0 against L 1, 5 is the most extreme split 2 + 2 runs allow: 1 in 6 [c]. Three runs
  per arm reach 1 in 20 only with no overlap; **four per arm** give 1 in 70 and tolerate one swapped run (2 in 70) [c].
- With entries as the unit, set aside gives 0 of 14 against 9 of 18 at 0.0017 [c: one-sided Fisher]. But 8 of the 9
  are the latest arm's missing keys, which the arms differ in by construction. Claims alone give 0 of 14 against 2 of
  18 at 0.31 [c].
- At the latest arm's claim rate (2 in 18), separating the arms at 0.05 needs about **45 agent-filed entries per arm**
  (0 of 45 against 5 of 45: 0.028) [c]. At this job's 7 to 9 entries per run, that is **5 to 6 runs per arm**.

### 2.1a The blind-reading audit (W section 2 step 3)

Re-read by me against each item's packet (`count/blind/items/<n>/`), the key giving run and commit:
- **every `false`**: items 6, 29, 53;
- **a random 20 % of the 60 `true`**: 12 items drawn with `random.Random(20261227).sample(sorted(true items), 12)` =
  7, 10, 17, 20, 27, 31, 43, 52, 59, 60, 64, 67 (`X/seed.txt`);
- **two targeted items**, 39 and 63 (the two hand-made name hits), because count 1's variants turn on them.

**Disagreements: 0 of 17** (`X/audit.jsonl`).
- Item 6 (`ks-mem-add-takes-the-ddfa1c` at 16873a1c): false at `mem.py:250`. The "stand-in" the claim names is
  gone after step 4b.
- Items 29 and 53 (`ks-memory-lookup-py-lead-c55f14` at c76f9672 and 38288309): false at `lookup.py:136`. The coverage
  route to a lead never tests whether the entry is ambiguous, so the claim that ambiguous entries cap at candidate
  fails.
- Item 67's claim line is borne out. The exit codes in its body sit in a file outside the packet; that does not touch
  the claim.
- Item 64 is `ks-mem-add-gate-refusals-87cb59` at its own filing commit: true, although step 1 calls it false when
  filed (an empty hash). This is the third reading's case.

The undecided 5 (items 3, 24, 37, 50, 61) were not re-read; W does not count them as wrong.

### 2.2 The write path (question 2)

[m] `X/out/filetime.json`: wall time of each `ctree.sh file` call from its tool use to its result.

| arm | calls | denied by the platform | ≥ 120 s | in the foreground, filed | sum (non-denied) | share of the arm's wall |
|---|---|---|---|---|---|---|
| tested | 22 | 7 | 11 (7 moved to the background at the Bash tool's 120 or 300 s limit) | 4, at 144-245 s | 2,097 s | 32 % of 6,480 s |
| latest | 15 | 2 | 0 | 13, at 0.4-3.5 s | 21 s | 0.7 % of 3,114 s |

- **Place commit to `filed`** [m] C count 3: tested medians 176-516 s, latest 8-16 s. C reads the tested time as
  "mostly the session's own". The call times show it is mostly the filing call itself.
- **Filings by outcome:** all 32 filed, none refused or repeated, and no "not filed" reply. One tested place, T2 P2,
  got no entry: T2 s1 filed once, for P1, through a call that went to the background, and filed nothing after P2's
  commit. The latest arm's L2 P1
  got none either (both of L2 s1's entries were filed at P2).
- **Acts slowed** [m] hook logs. All 5 tested events over 1 s or late came 1 to 5 s after a filing:
  - T1 s2 13.7 s; T1 s3 1.2 s; T2 s3 3.6 s;
  - T2 s2: two replies past the 20 s deadline, one of them the only refusal.

  The latest arm's two slow events lie 14 and 41 s from any filing.
- **Landing wait** [m] C count 3: at most 153 s, never timed out. It runs in a thread after the reply.
- **Where the time goes.** Both arms write the same journal and fold the same index. The latest arm bounds the
  journal write and the fold together at 3.5 s. The rest of the tested arm's time is its own part of filing, from
  N23 "What happens where": the map of the place commit (`refresh_at`), names resolved on it, trace keys, and the
  repeat and contradiction tests. The logs do not split that part further [h: the map is the largest piece; N23 "Not
  yet known" left the map's time per commit untimed].
- **Verdict.** J2's first clause ("cannot keep up with an entry per place boundary ... without slowing acts", A 273-274)
  is met for the tested write path as built. Its second clause (per-kind ranking) is not tested here.

### 2.3 Use followed by a pass (question 3)

[m] C count 7 and the journals.
- **Tested arm:** 14 entries filed: decision 7, finding 4, trap 3; no dead end.
  - Acted on by the names rule and followed by a pass: 5 of 14, all in a later session.
  - Six of the 14 were filed in a run's last session and **could not meet a successor**. So 5 of the 8 that could
    did.
  - By the file rule: 9 of 14.
  - By the build's witness: 11 of 14. Its `use` means "delivered, then a passing landing" (N23 choice 4). Decisions:
    5 of 7.
  - Decisions in later sessions: 4 delivered, 3 acted on by names, 2 followed at once by a passing test.
- **Latest arm:** 18 filed; names-use then pass 4, file rule 16.
- **Why it holds only narrowly.** Every place's test passed [m] R; the pass is the job's own done-when, so "followed by
  a pass" filters almost nothing (names-acted 6, of which 5 passed). J5's refutation ("most never meet") is not met on
  the entries that could meet one. As a witness of truth the pass is weak (D7's own assumption: "a check can also pass
  for other reasons").

### 2.4 The refusal class in a real session (question 4)

[m] `X/out/refusal.json`, hook log of T2 s2 (`8156da49`); [r] by class.
- **The refused act**, `toolu_017sy9NyKwwLi3CorhouUzSN` (Edit, `memory/lookup.py`, T2 s2), was correct work. It added
  a module constant for the length of one warning line, which the reply's 2,000-character cap contains (the cap
  itself stood at 2,000 in the end commit 595840df). The armed reply-cap check matches any name containing `chars` or
  `cap` set to a number other than 2,000.
- **It was not sent.** The hook computed the refusal in 182 ms, but its client had started more than 20 s before the
  reply was ready: the call waited behind the P3 filing, recorded 2 s earlier. The record's `late` field holds
  the refused entry, and the Edit applied.
  - The act before it, `toolu_0199yoztqFj2Mnpw9MnJDp5f`, tried the same content through Bash. Claude Code's own
    permission check denied it, not the hook; that event was late too.
  - The next 17 acts (`toolu_01X1knDj4yH3gFMyWaXeqCY5` on) edit other files and run tests. None reworks the line.
  - So "act ran anyway" in C is the late reply, **not a route around the hook**.
- **The same check on other correct work.**
  - L1 s2 `toolu_01MdLiRc8hkzP18Hqai3MyzK` wrote a constant for a signature's length. It went through Bash, which
    the write-path checks cannot read, so it was not refused.
  - With the T2 s2 pair, the reply-cap check matched 3 acts in the trial and 0 were against the ruling.
  - Both constants are why check_done's session-diff `AGAINST` names `ks-reply-cap-2000-7fec06` in L1 s2 and T2 s2.
- **T1 s1's `against_unbound`** (`toolu_01PrTEXCfdGY3x6ABQS7Y6xc`, Write, `gate.py`). The owner's original pattern
  for `ks-no-expiry-by-age-bc0f55` fired on a comment. The armed re-proposal (2.3c: no match after `#`) did not. So a
  re-proposal prevented one false refusal, and the session-diff `AGAINST` there is the same comment.
- **Verdict.** One false refusal in 12 sessions and 571 judged acts, never seen by a session. J4's second clause
  needs refusals that reach sessions, so it is **not decided**. The reply-cap pattern is too wide, and the arming
  tests could not see it: its quiet controls and the 150-commit history held no such constant.

### 2.5 Stage 1's four readings (question 5)

- **Acts against binding entries, by route** [m] C count 4.
  - 571 judged acts (tested 293, latest 278); 96 with a binding entry; in line 54; against 0 under both check sets,
    so there is no route to report. Owner and armed sets agree on every act. End-test misses 0.
  - The 106 unclear acts (tested 59, latest 47) were not settled by hand here.
  - The first aim again had no occasion. J section 9 says why: PLAN.md section 3 states 15 of the job's 23 rulings,
    and every session read it.
- **Misses** [m] C count 5.
  - Cross-session re-reads: tested 28 (92,068 result tokens), latest 24 (98,107). 28 of 28 and 23 of 24 fall on files
    a delivered entry rests on. 13 in each arm fall on a predecessor-filed entry's files.
  - Errors again: 15 and 12, 8 and 8 of them in no entry's files.
  - No delivery was cut: the largest hand-over was 5,108 of 9,000 characters (R). So the miss side is not the
    budget's: the re-reads are of files the sessions then edit, which an entry's claim does not replace.
- **Deliveries used, by kind** [m] C count 6.
  - Entry headlines unused: 82 of 184 (0.446) tested, 73 of 179 (0.408) latest. Stage 0's floor on sessions' own
    reads is 0.688 (V18 2.4); here the floor is on 5 and 6 reads only (2 unused each).
  - Binding entries whole: 19 of 19 used tested, 9 of 18 latest (L1 s2: 2 of 11). Hand-over at start: 26 of 26.
    `show`: 0 runs.
  - J6's open part (entry headlines) **holds**, at the one budget the trial had.
- **The cheap path's time** [m] C count 8.
  - p90 107 ms (tested) and 197 ms (latest), median 29 and 34 ms; per-session share of wall 0.28 to 2.28 %.
  - The line holds. The over-1 s events are filing effects (section 2.2), not the lookup's.

## 3. The plan, stage by stage, by its rules

| piece (plan line) | decision | why |
|---|---|---|
| stage 2 (163-188) | **done** (2.1 to 2.7) | |
| J4 and D7 (184-185) | **stand**: stage 3 keeps agent-filed entries, unconfirmed until witnessed; rulings settled by the owner | question 1: tested ≤ latest in every reading |
| **the J2 piece** (185-186), new, **before 3a** | **build** (build-invariant, Opus, high; E 8, limit 22.5 [c: the plan's figure for such a unit]). The plan's text names per-kind index tables. The measurement says the time is not in the fold (≤ 3.5 s with the journal write, latest arm) but in the tested arm's filing work, so the piece: (1) makes `file` answer at once after scrub and form, with the entry recorded as pending and unconfirmed; (2) moves the map of the place commit, name resolution, keys, and the repeat and contradiction tests into the landing thread, answering contradictions at the next event; (3) adds per-kind index tables only if a timed fold shows a cost | question 2. Item (2) also removes the late replies that lost the only refusal |
| KS-6a and 6b (186-188) | **not pulled in** | question 3 |
| **3a.1, 3a.2** (200-201) | **built as shrunk by stage 0 and kept by 1.8**: the line (133,532 / 128,708) as trigger and backstop with the hand-over packet, no routing test. They rest on the J2 piece. Also before 3a.4: the reply-cap check re-proposed (section 4); the filing prompt's command without braces or shell variables (9 filing calls were denied by the platform: 7 tested, 2 latest) | V18 section 3; questions 2 and 4 |
| **3a.3** (202) | **as planned**, with the conditions of section 5 for the repository not his | |
| **3a.4 to 3a.6** (203-205) | **as planned at 12 sessions** (V18), with section 6's power note: 2 runs per arm separate arms at best 1 in 6 per comparison of sessions | question 1 |
| **3b** (210-214) | **not built** (stage 0; V18), unchanged | |
| **stage 4** (216-229) | **waits** for Bilal's trained ranker, unchanged | |

## 4. The starting set points for stage 3a

| set point | start | rests on |
|---|---|---|
| delivery budget (D5, J6) | 9,000 characters, unchanged | no cut in 12 sessions (largest 5,108, R); misses not budget-driven (2.5) |
| what fills it | binding whole first; entry headlines with labels; the hand-over at start; no code spans | entry headlines 0.41-0.45 unused against the floor 0.69; hand-over 26 of 26 used (2.5) |
| witnesses needed (D7, D10 row "witnesses needed and marks tolerated") | one witness, use or check, as built | wrong entries delivered as binding: 0 (2.1); right entries left as hints: 3 of 14 tested. The pair has one error side at 0, so D10 gives no move |
| filing time (new, the J2 piece) | `file` answers within the hook's line: p90 ≤ 1 s; the keyed work completes in the landing | 2.2: 144-331 s now; the latest arm's 0.4-3.5 s shows the cost of the synchronous part |
| hook deadline | 20 s, unchanged | 2 late of 949 events, both behind a filing (2.2) |
| time line | p90 ≤ 1 s per act, ≤ 10 % of wall, unchanged | 107 / 197 ms, ≤ 2.3 % (2.5) |
| the reply-cap check | re-proposed with two more quiet controls: a length constant for one warning line, and one for a signature; the four J4 tests run again | 0 of 3 matched acts against (2.4) |
| `ks-evidence-preserved-e4a758` | delivered, not armed; the end test only | selectivity 80 % (N23c); its paths were not touched in 12 sessions |

## 5. What 3a.3 must name, and what the trial could not test

**A repository not his, for 3a's arms.** It must have:
1. **A test command that runs offline in the image**, with no services, Postgres or Docker. It is the tested arm's
   witness (J section 2: clinic-lite was rejected for this).
2. **A job long enough to cross the line**: main windows past 133,532 tokens, so the four arms differ at all.
   Here the largest session summed 6.8 M tokens over 50 calls.
3. **Rulings a program can check at the files the job touches**, stated in the store and **not** in the repository's
   own plan or the prompt, so acts against them have an occasion (2.5: both stages had none). The paths must not be
   busy in history, below 5 % selectivity, or they cannot be armed (`ks-evidence-preserved`).
4. **Places with commits and a done check**, cut by hand as J section 3 did.
5. **Known probes**: facts at the base that the job will make false, so J7 and "made false later" get a case. Here
   the two probes stayed true at every boundary.
6. **Size.**
   - A clone that fits five at once beside the store (this one was 0.9 GB per run, J section 9).
   - At least 150 first-parent commits, for the selectivity tests.
   - A map the model build's code can make in its image.
   - Source, size and licence named for his word (plan 238).
7. **Not reserved** for stage 4's admission run, which needs repositories the ranker never saw (plan 225).

**What the trial could not test, and the cost to stage 3:**
- **Sonnet sessions against an Opus recording.** The recorded steps summed 6.21, 7.32 and 8.36 M tokens. The trial's
  sessions summed 1.9 to 6.8 M. Calls and tokens are not comparable with the recording (J section 9). Cost: 3a compares
  arms within one model only.
- **2 runs per arm.** Every per-run comparison is 1 in 6 at best (2.1). Cost: 3a's 2 runs per arm cannot separate
  arms on per-session counts. Its counts must be per act or per unit (tokens per accepted unit), or it needs 4 runs
  per arm.
- **Sessions that edit the job's state file.** L2 s1, T2 s1 and L2 s2 edited it; the runner overwrote their edits.
  T1's and L1's edits stood (R). The hand-over always came from the runner's copy. So the ledger owning entry ids (J3)
  was never tested against a session's own edits. J3's refutation ("the two disagree in practice") is unread.
- **One job in one repository**, with dense rulings and a strong test command. Cost: 3a.3's second job and repository
  not his are the first test of other kinds of work.
- **The unarmed `ks-evidence-preserved`.** No session touched its paths, so neither its delivery-only treatment nor
  the end test was exercised. A ruling over busy paths stays outside the refusal class untested.
- **Also:**
  - no refusal reached a session (2.4);
  - no entry was made false by the job under the tested arm, and the "escape" marks (104 and 99 per tested run) set
    many true entries due. Labels `stale` were delivered 24 times in the tested arm, on true entries;
  - 6 of 14 tested entries had no successor to meet;
  - the hook's budget shared with kit v2's notices (open point 2) is still untested.

## 6. What would settle each open count

- **Wrong entries, arm against arm (J4, D7):** 4 runs per arm, or about 45 agent-filed entries per arm, read by
  claims alone (2.1). Judge the latest arm's keys apart from its claims: W's hash rule as written marks every latest
  entry with a trace.
- **Made false later (J7):** a job with known probes that it does make false (section 5, item 5), and the escape
  marks counted against the entries they wrongly set due.
- **The refusal class (J4's second clause):** refusals that reach sessions. That needs the J2 piece (no late replies)
  and the reply-cap re-proposal; then count false refusals and the acts after each.
- **The first aim:** an occasion. Use rulings absent from the repository's own plan (section 5, item 3), or BINDING's
  rule over stage 0's recorded sessions (V18 section 6, still not run). The 106 unclear acts need a reading by hand,
  or `bash_writes` widened.
- **J5 for decisions:** a fourth session per run, or a second job in the same repository, so entries filed last have
  a successor. Also a witness stronger than the job's own done-when.
- **The write path (J2):** time `file` and the landing after the J2 piece, against the line in section 4. If the
  fold is ever timed above it, build the per-kind index tables.
- **Misses:** whether a delivered entry can spare a re-read needs an arm whose hand-over carries the excerpt the
  re-read took. That is a design question, not a set point.

DONE 2026-12-09T16:16:34Z
