# Hand-back of S2 (laboratory job software with scheduling), step 3 of the kit's final-design round

Session S2 (Fable), 10 December 2026. Brief: `research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. Nothing was run,
built, fetched or tried; nothing is designed and no design is judged.

## Files

- `research-tree/build/units/kit-final/transfer/CARRY-S2.md` (the five parts joined; 172 KB)
- `CARRY-S2.part1.md` to `CARRY-S2.part5.md` beside it (part 1: head and group 1; part 2: groups 2, 3, 4 and the
  first of 5; part 3: groups 5, 6, 7; part 4: groups 8, 9, 10 and the two new groups; part 5: the five lists)

## The three counts

| | entries | carried | not carried |
|---|---|---|---|
| `FIELD-KIT-labsched.md` (old; the map's ids A7-001 to A7-052 without its two "not read" rows) | 50 | 50 | 0 |
| `ACC-P37-labsched.md` (P37-1 to P37-20) | 20 | 20 | 0 |
| `ACC-P38-labsched.md` | 80 | 69 | 11 |
| `ACC-P39-labsched.md` | 87 | 76 | 11 |
| `ACC-P41-labsched.md` | 62 | 47 | 15 |
| `ACC-C37-labsched.md` (C37-1 to C37-55 and P37-21 to P37-34) | 69 | 53 | 16 |
| `ACC-O2-labsched.md` | 53 | 48 | 5 |
| `ACC-O2b-labsched.md` | 46 | 37 | 9 |
| all | 467 | 400 | 67 |

Checked by a program after writing: every one of the 467 ids stands in a "From" line or in list (a), none in both,
none unknown.

## The mechanisms: 42

| group | mechanisms |
|---|---|
| 1 | S2-1 to S2-9 (9) |
| 2 | S2-10 to S2-12 (3) |
| 3 | S2-13 to S2-16 (4) |
| 4 | S2-17, S2-18 (2) |
| 5 | S2-19 to S2-27 (9) |
| 6 | S2-28, S2-29 (2) |
| 7 | S2-30 to S2-32 (3) |
| 8 | S2-33 to S2-37 (5) |
| 9 | S2-38 (1) |
| 10 | S2-39 (1) |
| new A: the job's description kept apart from its running | S2-40 (1) |
| new B: when the plan is made | S2-41, S2-42 (2) |

Several mechanisms name a second group as well (it is in their "Group" line).

**Resting on an account only (22):** S2-1, S2-2, S2-4, S2-6, S2-7, S2-9, S2-12, S2-13, S2-14, S2-15, S2-16, S2-18,
S2-21, S2-31, S2-32, S2-35, S2-36, S2-38, S2-39, S2-40, S2-41, S2-42. **With at least one place opened (20):** S2-3,
S2-5, S2-8, S2-10, S2-11, S2-17, S2-19, S2-20, S2-22, S2-23, S2-24, S2-25, S2-26, S2-27, S2-28, S2-29, S2-30, S2-33,
S2-34, S2-37. Inside these, each quotation says whether it was opened.

## What was opened at the source

All under `C:\Users\User\Documents\projects\research-runs\`:
- `kit-redo-2026-12-07\kit\A-labsched\taskvine\index.txt` lines 1080-1092, 1151-1159, 1445, 1766-1769, 2536-2545
- `...\A-labsched\hyperqueue\faq.md` 47-50; `jobs_jobs.md` 431-436
- `...\A-labsched\parsl\configuration_providers_elasticity.rst` 37-50; `workflows_checkpoints.rst` 54-58
- `kit-arch-2026-12-01\A\flux\text.txt` 145, 154
- `...\A\parsl\text.txt` 147, 197, 206, 301-303, 322-325
- `...\A\radical-pilot\text.txt` 185, 430, 449, 475-478
- `...\A\ray\text.txt` 244, 391, 430, 511
- `...\A\aiida-engine\text.txt` 847, 868, 912-914
- `...\A\cromwell-cache\text.txt` 6, 22
- `...\A\dask-futures\text.txt` 72, 121-125, 250-254, 453
- `...\A\decima\text.txt` 636-650 (the garbled share formula of O2-46)
- `...\A\colmena\text.txt` 31-43 (the laws of P41-13, whose symbols are lost)
- `...\A\bux-leser-survey\text.txt` 641-652 (the totals of P39-43's worked example)

## What could not be done

1. **Rule 3 is met in part only.** The group's accounts alone are about 300 K tokens by the read tool's count, so the
   window stood near the brief's 400 K line before any source was opened and passed it during the writing. One batch
   of openings was made; everything else is written from the accounts. Of the 50 old mechanisms, 24 had a law or a
   size opened; these 26 are carried on the account only: A7-002, A7-006, A7-007, A7-008, A7-009, A7-010, A7-011,
   A7-012, A7-016, A7-017, A7-018, A7-021, A7-022, A7-023, A7-025, A7-031, A7-037, A7-038, A7-041, A7-042, A7-045,
   A7-046, A7-049, A7-050, A7-051, A7-052. A design choice that leans on one of them needs the place opened first.
2. **Searched and not found within the search's limit:** the Work Queue manual (all of A2: its capacity and load
   figures, its co-processes, Fast Abort); HyperQueue's wording of the time request (A7-047: the 10 and 35 minute
   case); Flux's 370 and 760 jobs a second and "23.5x and 48x" (A7-043); Ray's table of tasks against actors and its
   cost figures of 4.5 and 18 times (A7-024).
3. **Doubtful places of the new accounts left as the accounts give them:** the bar labels of O2-15 and the panel
   order of O2-50; P38-43's text and table, which differ as printed (both are in table (b)); the value missing from
   P38-16's table; the sign lost in Parsl's executor guide (opened, and it is lost in the copy too; read as "at
   least" from the example).
4. **Gaps in the texts themselves** are listed after table (b) of part 5 (a saved "Page not found"; a missing page;
   a table without its marks; sections of two texts that are in no account).

## Corrections to the earlier record that the join should see first

- `TRANSFER.md` lines 639-642: the "23.5 and 48 times" are from a test with jobs that exit at once, not over the 10
  jobs a second of the real ensemble (list (c) row 1).
- `TRANSFER.md` lines 658-660: "the larger of 10 and twice the workers" is the old account's reading; the source
  gives the two values and not how they combine (row 2).
- Parsl's cache key differs between its paper and its current guide; both were opened (row 7).
- The lap of group 2 has a full rule in one system (row 3); the key of group 6 point 6 has its contents for a model
  step and a three-part condition (row 5); rows 3 and 11 of section 5 each have a third form (rows 4 and 13).

## A fault of this session, corrected

Row 17 of list (c) was first written with a wrong list of ids and a paragraph that contradicted it. It was replaced
before the parts were joined: the row now holds the 19 ids that the brief's command prints.

DONE S2 carried=400 not_carried=67
