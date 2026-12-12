# Brief: the kit's speed design, the work itself made faster (1 December 2026)

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

Deliverable: `docs/program/hypotheses/KIT-SPEED-HYPOTHESIS-2026-12-01.md`, and a page for the owner (CLAUDE.md rule 6).
For one designer session (Opus 5.5, kind analyse), started on the owner's word ("ok start", section 1). State file:
`research-tree/build/KIT-SPEED-STATE.md` (create it; first act: the line `Session <first 8 characters of your session
id>`, nothing else on that line). Written by the session that finished the last round, at its window line.

## 1. The owner's words (verbatim; they outrank this brief)

On 1 December 2026, after the kit system hypothesis (`docs/program/hypotheses/KIT-SYSTEM-HYPOTHESIS-2026-12-01.md`)
was handed back:

"First of all, I'm not going to be the one to be testing this design. We're just gonna implement it and have someone
else test it, like the testing department or whatever the fuck. Secondly, you're mentioning the same issues we were
having previously, and it seems that this whole goddamn pipeline that we spent so much time building, all that
research, all that discussion, it all boils down to the same bullshit we started from, and we're back to where we
started. That's what I'm getting out of here. It's just a more complex pipeline that isn't really achieving more than
what we started from, especially in terms of the ceilings and the problems and the risks. Okay, which is absolutely
horrifyingly disturbing and a waste of tokens. Like, I don't think you understand the gravity of the situation of how
many tokens you've used up only to give me this, which you are wasting my money, which is a very severe sabotage on
your part. You're saying if there isn't a extremely big amount of test suites, we're not getting speed up. You're
trying to say that the only speed up that's possible is in the test suites. The hard part is the code bases and the
other jobs and the other stuff, etc., etc., the actual work. You didn't focus on that at all. You just assumed that
shit is not okay, we can't do that. So let's just decide that if the tests are low, then okay, we're going to. Who the
fuck decided it's okay that if tests are low, then it's acceptable? We don't really have to get a good speed up. What
the fuck is wrong with you? And also, where is this fucking measurement coming from that faster than one session
versus stock Claude code? Stock Claude code doesn't automatically spawn trees of sub-sessions. What the fuck is wrong
with you?"

"This is some absolute retard shit that all that effort, all that planning, all that discussion led to us starting
back from scratch again. What the fuck? Where did you go wrong? What is this ridiculous shit that you take absolute such
a long amount of time only to give such a shitty plan that makes so many compromises, that does small fix instead of
actually building something good that actually works and is generalizable? You're gonna target speed now, and what do
we expect that at the end the throughput is shit or the quality is shit or the cost is so high? All of these variables
we're just jumping around one or the other. All that research, where the fuck did it go? How am I supposed to know that
you're actually going to carry forth and bring me something good?"

"Isn't this supposed to be a very bare, simple, obvious assumption that we should be focusing on speeding up the work?
That's the whole fucking point of parallelization. If you're not doing that, what the fuck are you doing? I need an
answer for this, by the way."

Asked "Start the next round with speed as a pass-or-fail line and all seven measures fixed first?", he answered:
"ok start". His order of the round before still stands: `research-tree/build/briefs/KIT-DESIGN.md` section 1.

## 2. What went wrong in the last round (do not repeat it)

- Speed was never pass-or-fail: 31 checked rows for "no old fault returns", one unchecked row for the gain.
- It designed how to hand out work safely and treated each item's work as a fixed block. The record already said where
  a helper's time goes: 210 s of a median 341 s item reading before its first write, and named the mechanism, a helper
  that begins from the lead session's context (`research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md` section 3);
  marked "measure first", never measured.
- It took limits of one formulation as limits of the problem: no tests and no parser, one session; one hard task, not
  split.
- Its "against stock" figures were arithmetic on his own past jobs (2.2 threads by hand, a one-second test), not stock.
- It was handed back as done, with the shortfall called a "risk".

## 3. Binding conditions (what he approved)

1. All seven measures fixed in one acceptance before any mechanism is chosen. The objective is throughput and time
   taken. Efficiency means parallel efficiency: the gain divided by the sessions paid for. Token count, token cost,
   quality and hallucinations are limits.
2. Speed is pass-or-fail. The pass line per class is computed first and written in the state file before any design
   choice. The classes: small, 40-minute and 4-hour jobs; a list and one hard task; codebases with and without tests or
   a parser. The line is stated against stock Claude Code as shipped and computed from the parallel-processing material
   (work, span, the serial terms) and the record's measurements, never from preference (r57-0002).
3. The predicted gain rests on measured or quoted terms. A `count first` term cannot carry a pass.
4. Quality and tokens are held by what the last round built and checked: the one account, the one commit point, and
   the machine (`research-tree/build/units/kit-design/machine/`, its checker ALL PASS). Reuse them, change them only
   where a speed mechanism needs it, and re-run the checker on each change. Resolve the five disagreements in the
   rejected hypothesis's list "Open between the parts".
5. The helper's start from the lead's context is measured before the design rests on it. That run needs his word:
   `approve:` with what runs, where, and its tokens.
6. If a class cannot reach its line, say so at once, with the reason and the field that works on that limit, before
   the cap is spent.

## 4. Where the speed is (directions from the record; derive, do not copy)

The time and tokens inside a session (reading, search, tool waits, re-checks), counted from held transcripts with no
run. The start (heartbeat's promoted branch inherits its environment, source 07 p6). One hard task split by the code's
structure (the last round's code facts, D40 to D49). The check off the waiting path. Parallel work on codebases with no
tests.

## 5. Reading, tokens, form, hand-back

- Read this brief whole; `KIT-DESIGN.md` sections 1 and 7; the rejected hypothesis's sections 0, 1 and "Consistency";
  `research-tree/build/units/kit-design/P2-PROTOCOL.md`. Then `docs/program/learning/MECHANISMS-NEURAL.md` and
  `MECHANISMS-DATA.md`, each in one full read (the hypothesis gate refuses the write otherwise). Read the
  parallel-processing and algorithm-analysis teaching material yourself, in full, before computing the line (sources
  under `C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\`; ask `fact:` only if it cannot be
  found). Rule 9: no choice rests on a helper's summary.
- First, read usage and ask `cap:` for the round, with an expected cost from measured role costs
  (`harness-kit/ORCHESTRATION.md`, hc1-0110). The last round spent about 61 M of its 75 M. Stop at the cap.
- The form: `node tools/check-hypothesis.mjs` passes. A small acceptance script checks that every measure has a line,
  that the pass line is written, that the prediction per class meets it on measured terms, and that the machine's
  checker passes.
- No design question to him. No review of your own: the checking session's one review. Show him the first working state
  early, as a page. Do not commit, stash, reset or switch branches (shared checkout).
- Hand back: in the state file, the check outputs, tokens once per message id, what is not done, and last `DONE` or
  `STOPPED: <why>`. To him, twelve lines at most, plain: the design, the gain per class against stock as shipped and
  whether it meets its line, the largest risk.

## 6. Amendment, the owner's words of the same night (they outrank sections 2 to 5)

"Before the token gap, I want you to actually properly analyze that the handoff you're gonna give it to it. It must not
have the session waste time, waste tokens, waste review rounds for things that don't really matter all that much and
cost us hours and hours of our time. Like it has to be fast. The speed up has to be good. Are you getting me? That's the
whole point of the parallelization. Like everything, like we need to like start implementing what works, what we know
that works, what's verified to work. Like this whole, it took me an entire night to just to get to this point. Okay,
after all of those sessions that I had, I don't want a repeat of that."

1. The round's own speed counts: only steps whose result can change the design or the build. No part designers, no
   review of your own, no repair round over small faults, no script beyond `tools/check-hypothesis.mjs` (the extra
   acceptance script of section 5 is dropped).
2. Read only what a choice needs: for the pass line, the work-span and serial-fraction passages, not whole textbooks.
   The two learning files are read once, because the hypothesis gate requires it.
3. Build on what is known to work: Claude Code features that exist today (subagents with forked context, background
   agents, worktrees, prompt caching) and the last round's checked machine. A new mechanism needs a measured or quoted
   reason.
4. Of the five disagreements, resolve only the two that set speed: the opening allowance against the start's first
   claim, and the check term against the queue. List the other three.
5. End with a short build order of verified pieces, each with its pass test, already checked or measured pieces first,
   so implementation starts on his word.
6. Show him the first page as soon as the pass line and the first mechanism exist.

## 7. Correction, his next words (they outrank section 6)

"Now I think you took my advice too literally and try to fit between the confines of my argument and watered down the
actual plan we had, which may lead to us getting a weaker piece of architecture design."

Section 6 cut substance along with procedure. In force now:
- Kept from section 6, procedure only: no review of your own, no repair round over small faults, no extra acceptance
  script, no re-check of unchanged work; the first page early; the end includes a build order of verified pieces, the
  checked or measured ones first.
- Withdrawn, 6.2: the parallel-processing and algorithm-analysis material is read in full by the designer, as his order
  of 1 December and rule 9 require; helpers may read other sources in parallel for facts.
- Withdrawn, 6.3: mechanisms are the strongest form the research supports, new or existing. Claude Code's present
  features are options weighed like any other, never a ceiling. "Verified to work" governs the build order, not what the
  design may consider.
- Withdrawn, 6.4: all five disagreements are resolved.
- Withdrawn, "no part designers" in 6.1: parallel part designers for independent parts are allowed, with the frame
  first, and part files kept small so that no window line breaks a part.
