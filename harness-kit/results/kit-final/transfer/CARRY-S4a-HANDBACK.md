# Hand-back of session S4a (step 3 of the kit's final-design round): the platform's documentation on extensions and hooks

10 December 2026, Fable. Brief: `research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. Nothing was run, built,
fetched or tried. Nothing is designed, chosen or judged. Every statement about the platform is read in its
documentation and not exercised.

## What was written

- `research-tree/build/units/kit-final/transfer/CARRY-S4a.md`: the whole (1,620 lines, about 151 K bytes). It is the
  five parts joined in order, byte for byte: `CARRY-S4a.part1.md` to `CARRY-S4a.part5.md` in the same folder. A
  reader takes the whole or the parts, not both.
- This file.

## The three counts (checked by a program over the file: every id found, in a "From" line or in list (a), none in both, none missing)

| | entries in the three accounts | my own items from the unread lines | together |
|---|---|---|---|
| in the group | 217 | 15 | 232 |
| carried (in the "From" line of a mechanism) | 202 | 15 | 217 |
| not carried (list (a), five groups, each with its reason) | 15 | 0 | 15 |

By account: `ACC-P42` 82 (79 carried, 3 not); `ACC-P43` 66 (57 and 9); `ACC-O7a` 69 (66 and 3). There is no old
account, so the brief's command for dropped rows had nothing to print.

The fifteen items O7a-T1 to O7a-T15 are what lines 3417 to 4452 of `hooks.md` hold, which the reader of O7a left at a
window line. I read those lines whole. They are written out with their places at the head of `CARRY-S4a.md`, so
that the account is complete in one place, and are carried like entries.

Forty-three mechanisms, S4a-1 to S4a-43. Thirty-six lean on places I opened; seven are on the accounts only (S4a-16,
S4a-31, S4a-33, S4a-36, S4a-40, S4a-41, S4a-42).

## By group of `TRANSFER.md` section 3

| group | mechanisms |
|---|---|
| 1 the unit of work | S4a-1 |
| 3 independent looks | S4a-23, S4a-27, S4a-29, S4a-30, S4a-36, S4a-37 |
| 4 variants over a shared prefix | S4a-2 |
| 5 control | S4a-6, S4a-9, S4a-31, S4a-32, S4a-33 |
| 6 the prefix and the models | S4a-3, S4a-5 |
| 7 the end of a pass | S4a-10 |
| 8 state outside the worker | S4a-11, S4a-13 |
| 9 what a worker is given to see | S4a-4, S4a-8, S4a-14, S4a-15, S4a-16, S4a-17 |
| 10 several writers | S4a-12, S4a-18, S4a-19, S4a-28 |
| new: enforcement by the platform | S4a-20, S4a-21, S4a-22, S4a-24, S4a-25, S4a-26, S4a-38, S4a-39, S4a-40 |
| new: running unattended | S4a-34, S4a-35, S4a-43 |
| new: packaging the kit as one unit | S4a-41, S4a-42 |
| new: measuring the result | S4a-7 |

## The new groups, and why each was named

1. **Enforcement by the platform.** The record has groups for what the checks are and how many are needed, and none
   for what carries a rule so that it holds: the events at which a program can still stop an action (17 of 34),
   what each kind of gate does not see, the direction a gate takes when it fails (open, by default and often
   without a report), the order of gates and who can overrule whom, what the kit's own programs are not held by,
   and who can switch a gate off.
2. **Running unattended.** The platform's stops that wait for a person (permission prompts, questions, plan
   approval, a server's request for input) and the answer a program can give to each, with its bound; a headless
   run's start, its trust, its pause at a tool call and its resumption; the routes to the owner that cost no
   tokens.
3. **Packaging the kit as one unit.** What the platform's unit of installation can and cannot hold, how its parts
   merge with what is already there, and what pins a unit so that it is the same on a second machine.
4. **Measuring the result.** The name `CARRY-S7.md` already uses. Here: where each of the kit's numbers (Q2, Q3, Q6,
   Q7, Q13) can be read by a program on this platform, and one trap (a subagent's reported token total is its last
   request only).

## What the carrying comes to, for the reader of the whole

- The record's worker ("one request on a shared, cached prefix") has a stated form on this platform: a single
  request sent by a program inside a session, with a model of its choice, no tools and none of the session's text
  (S4a-1), and a second form on the session's own conversation (S4a-2). The record's Q4, Q5, Q14 and "can a program
  read the meter" are each sharpened by a statement of the documentation (list (c), 1 to 4); none is exercised.
- The cache is per model, has at most four breakpoints a request, lives five minutes from its last use (an hour by
  a user setting), and fails in four ways without an error (S4a-3). This sets the tree of prefixes against the
  cascade of model strength (list (d), 1).
- A gate on this platform is open when it fails unless told otherwise, and cannot be told otherwise at a worker's
  finish (S4a-25); its cover can be written down from the documentation before it is measured (S4a-24); gates on
  one event have no order and are all paid every time (S4a-23).
- The platform's own loop sends a refused finish back to the same worker and bounds only refusals with no tool call
  between them (S4a-30).

Twenty statements of `TRANSFER.md` are contradicted or sharpened (list (c)), eleven new competitions are set side
by side (list (d)), twelve measurements are listed cheapest first (list (e)), and thirty-five plain facts and
limits are in the table (list (b)).

## Two corrections to the accounts

1. P42-20 gives "33 events" for the guide's table; by a program's count the guide's table and the reference's both
   have 34 rows with the same names.
2. An agent hook's default timeout: the guide says "60 seconds, or 30 on `UserPromptSubmit`"; the reference states
   60 and gives the lowering to 30 for the three program kinds of hook only. Both are kept in the file.

## What could not be done

1. **Nothing was exercised.** Which version of the program runs on this machine was not looked at, and about
   twenty of the mechanisms hold only from a stated version (list (b), last row).
2. **Pages these pages point to are not in this group's texts** and were not opened: on workflows (their width and
   limits), subagents, prompt caching (the minimum prefix length), headless runs and permission hosts, the
   precedence among rules, hooks and mods, the built-in guard, the Agent SDK's callback hooks, the token and cost
   counters. Some belong to group S4b. Where a mechanism stops at such a page the text says so.
3. **No weight is in these pages.** How a cached read, a cache write and an output token weigh on the plan's meter
   (Q3) is stated nowhere here; every size for the kit that needs it is given as a formula or "for illustration".
4. **Seven mechanisms rest on the accounts only**; none of their entries marks a law or size as doubtful.
5. **One judgment of scope is mine:** fifteen entries (drawing in the interface, display-only events, marketplace
   and account details, one API detail, one event) are listed as not carried because no quantity of the kit's side
   is touched. Each is named in list (a).
6. One head, of the same model as the readers of the accounts. The platform's safety check stopped nothing.

## Tokens

An estimate, not counted from the transcript: about 3 M of the 8 M limit (eleven messages, each re-reading a window
that grew from about 190 K to about 370 K).

DONE S4a carried=217 not_carried=15
