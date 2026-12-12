# The Harness Kit as one system: the algorithm, the facts from the code, the adviser, its place in the kit, its test (1 December 2026)

Status: **hypothesis**, not passed. Nothing in it has been built or run on the kit. Designer session 8e44d724 (Opus
5.5, kind analyse), finished by its successor 13fe10f2, from the brief `research-tree/build/briefs/KIT-DESIGN.md` (the owner's words in its section 1
outrank this file) and the frame `research-tree/build/units/kit-design/FRAME.md`. Four parts were designed by helpers
that read their own sources in full; their decisions are carried here word for word from their files in
`research-tree/build/units/kit-design/` (P1-ACCOUNT-SPLIT.md, P2-PROTOCOL.md, P3-CODE-FACTS.md, P4-MODEL.md), each
with a notes file quoting page and passage. Sections 0, 1 and 6 and the closing tables are the designer's.

Not reached by a graph of thoughts: a frame fixed the interfaces first; four part designers (and three successors after
window lines: P1b, P2b, P2c) each weighed every decision of their part once against sources they read in full; the designer read the
four part files in full and settled the points where they meet (section "Consistency"); no thoughts were scored as
records.

## 0. The answer first

**The design.** A job always runs as one session, the holder, which never stops on a budget and takes back any work a
helper has not finished. Parallel work is speculation added beside it: paid from one account per job that the program
enforces, and taking effect only at one commit point, the head of a queue of per-item landings. Work whose parts are
known (a list, a plan that passes the program's admission tests, items the code facts show separate) is split at once
to the width the check, the windows and the workers allow; work of unknown shape is split only after a plan is
admitted. Facts read from the code (a symbol graph per published tree) decide which items can run side by side, check
every landing for a read-write overlap with what was published since its base (in both directions), select the tests a
change can reach, and hand each helper a map of its code. An open pre-trained model advises on the one question code
cannot answer, from plain words to files; it can move order, batches and briefs and nothing that lands or is spent.

**The promise per class of codebase** (frame section 1; the weakest cell is no tests, no parser, no model).

| class | does it split | what reaches the line | spend | time |
|---|---|---|---|---|
| C0 (no check), F0 (no parser) | no: one session (D49) | what one session writes; nothing reported verified | one session's | one session's |
| C0, F1 or F2 | items whose actual read and write sets do not meet land without a check; others land in sequence after a re-read (D49) | unverified, and reported so | at most (1 + alpha)·U + E (D6) | at most the holder's path plus named waits (D7) |
| C1 (one pass-or-fail command) | yes, by knowledge; with F0 the width is 1 (D49) | only trees the command passed on that exact tree | as above | as above |
| C2 (per-test results) | yes; selected tests per landing with F2, the full suite on the head when free and always at the close (D46) | every obligation passed on the exact published tree; observations three-valued | as above | as above |
| C3 (pinned specifications) | as C2; a change to a test is a declared landing of its own | as C2, on pinned specifications | as above | as above |
| any, with or without the model | the model moves width only under a ceiling computed without it (D4, M6) | unchanged | unchanged: E has an advice-free bound | only shorter |

**The predicted gain** (best-case arithmetic with no redo, from P1's time model, `P1.notes.md` section "Predicted gain";
not a measurement). Against one session doing the same work and the same check, and against stock Claude Code as he
uses it (2.2 threads busy by hand in his large jobs, measured on his transcripts).

| job | against one session | against stock |
|---|---|---|
| small, outside the regime (D13) | 1.0, no added run | 1.0 |
| no check and no parser | 1.0 | 1.0 |
| 40-minute list job, check 596 s | 2.7 | 0.98 |
| 40-minute list job, check 120 s | 4.0 | 1.7 |
| 40-minute list job with code facts (60 s selected check, 30 s start) | 6.3 | 2.8 |
| 40-minute free-text job, check 120 s | 2.9 | 1.25 |
| 4-hour job, check 596 s, 8 workers | 5.7 | 2.5 |
| 4-hour job with code facts, 16 workers | 14.6 | 6.6 |

Terms: the start (214 s) and the 596 s and 120 s checks are measured on this owner's helpers and this repository's
suite and enter only as priors replaced by the job's own measurements (D16); the 60 s selected check and the 30 s start
with a map are targets, `count first` (D46, D48); redo is `count first`. The two terms that do not shrink with workers
are the start and the check; layer 2 is what lowers both, so the gain over stock rests on those two counts.

**The largest risk.** That the start map and the advice do not cut a helper's reading before its first write, and the
selected check does not cut the check, on other repositories. Then the kit beats one session but only matches stock
on suites of ten minutes (0.98). The first counts of D51 settle this before any run of the kit.

**What needs his word next.** The counts of D51 step 1, which read his held transcripts and this repository only
(no run, no download); then about 0.8 GB of model weights for the adviser's as-is test (M8 step 2); then a cap for the
three-arm test on held-out repositories (D51 step 3), as a plan only.

## 1. The graph of decisions

Each part's decisions depend on the frame's interfaces and on the earlier parts as listed in their **Depends on.**
paragraphs. In dependency order: the account and the split (P1, D1 to D18) rest on the frame alone; the commit protocol
and the machine (P2, D20 onwards) encode P1's account and take P3's overlap answer as an input event; the code facts
(P3, D40 to D49) serve P1's split and P2's head; the adviser (P4, M1 to M9) fills only what P3 cannot answer and enters
through P1's ceiling and P2's `AdviceReady`; D50 (the kit) and D51 (the test) rest on all four.

P1's **Depends on.** lines form a loop (D4, D13, D7, D10, D8 and back to D4): each refers to another's definition. The
values are computed in one order at the job's start, which has no loop: priors (D16); the advice-free ceiling w_ceil
from the list's count, the check's capacity, the windows and the workers (D4); the regime test with the time model at
that ceiling (D13, D7, D14); the opening width w0 (D8); the allowance E from w0 (D4); batches (D9); one landing per
item (D10, P2). D7 needs only the form of a landing (one per item), not its value.
