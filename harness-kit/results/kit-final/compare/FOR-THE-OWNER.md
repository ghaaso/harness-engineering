# The four kits side by side: are we improving, and are we on pace?

**Are we improving?** On paper, yes. In results, nobody knows yet. Only the first kit has ever run. The other three
are designs. Each takes in more of the research and is more honest about its limits, but none has been tried, so
none has shown it beats the first kit or plain Claude Code.

**Are we on pace for extreme gains?** Not yet. Every measured number we have is from November, from the first kit.
Three designs in eight days changed what we expect, not what we know. And by the final design's own arithmetic,
extreme speed on this PC depends on two things nobody has tried.

## Why

**What each one is.**
- The first kit is rules and programs around ordinary sessions: the right model per job, token limits, hand-overs,
  tests side by side. It has run. Its biggest measured gain is on a part of the work: the test suite ran about five
  times faster. No whole job was measured.
- The second kit was the first design for running a whole job. You found it generic; the review agreed: the research
  was flattened, with no numbers.
- The third kit changed the core: each piece of code is written by one small model request with no tools, a program
  splits the job, one strong model writes down what the pieces must agree on, and everything is checked once at the
  end. It traced about one in eight of the research's mechanisms. Only 5 of 876 kept their rule, conditions and
  numbers.
- The final design keeps that core and writes out every part. It uses about seven in ten of the 558 research blocks.
  Up to four in ten come with rule, conditions and numbers. Not checked part by part.

**Better on paper.** Far more of the research, with its numbers. Every measure is set against the least each job could
cost. Safety checks that prove themselves at the start of every job. Memory from job to job is back.

**Worse, or still weak.**
- The speed ceiling has not moved. All three designs use the same formula and give about the same figure. On this PC
  four test slots limit what runs at once, so the final design's ceiling is about 3.4 to 3.9 times faster than one
  line of work. That is near the first kit's best measured part. Its 13 to 40 times needs about fifty requests at once
  and tests that keep up. Nobody has tried that.
- Accuracy: in the design's own example, most errors that slip through are misreadings of the request, which no test
  catches. One check by a second model still leaves errors 65 times over target. Accuracy rests on how well the shared
  plan is written.
- It has grown to thirty decisions and sixty measurements; the third kit's smaller build was priced at about 265
  million tokens.
- One model wrote all three designs. Nobody outside it has checked them.

## What would tell us, in order

1. **Programs only, no tokens.** Run the splitting program over past changes in a few real codebases: how much of each
   job can be proven independent? If most jobs are one piece, the approach falls back to ordinary sessions.
2. **A few dozen requests, under a million tokens.** Can small requests share what is already loaded? How many run at
   once? What does each kind of token cost?
3. **Real pieces of code.** How often does one small request get its piece right, and what does each check miss?
4. **One job at widths 1, 2, 4 and 8.** The real speed curve.
5. **Paired against plain Claude Code**, same jobs, twice each. The only step that answers your question for real.

The design names what would end it: most jobs cannot be split; small requests cost no less than a session; more than
half of a job must run step after step; or more errors after hand-back than plain Claude Code.

Each step needs your word. The first two cost almost nothing.
