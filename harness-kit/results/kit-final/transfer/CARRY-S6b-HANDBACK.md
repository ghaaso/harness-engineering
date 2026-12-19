# Hand-back of session S6b (step 3 of the kit's final-design round): chemistry and chemical engineering

10 December 2026, Fable. Brief: `research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. Nothing was run, built,
fetched or tried. Nothing is designed, chosen or judged. The field was read only for how massive parallel work is
organised and made accurate; no laboratory procedure is written; the platform's safety check stopped nothing.

## What was written

- `research-tree/build/units/kit-final/transfer/CARRY-S6b.md`: the whole (about 176 KB, 1,848 lines), the five
  parts joined in order, byte for byte: `CARRY-S6b.part1.md` to `CARRY-S6b.part5.md` in the same folder. A reader
  takes the whole or the parts, not both.
- This file.

## The three counts (checked by a program over the whole file: every entry id found once, in a "From" line or in list (a); none in both, none unknown, none missing)

| account | entries | carried | not carried |
|---|---|---|---|
| `FIELD-CHEMISTRY.md` (old; the rows of `STEP1-MAP.jsonl`, A2-001 to A2-102 and A3-001 to A3-112) | 214 | 182 | 32 |
| `ACC-O1-chemistry.md` (O1-1 to O1-61) | 61 | 31 | 30 |
| `ACC-O6-chemistry.md` (O6-1 to O6-31) | 31 | 29 | 2 |
| all | 306 | 242 | 64 |

Of the 32 old rows not carried, 30 are the account's own notes of what was not read (they hold no mechanism; list
(a) says for each what has since been read) and 2 are laws with no counterpart (A3-045, A3-050). Of the 93 old rows
that the brief's command prints as dropped by the record, 91 are carried. The 30 entries of ACC-O1 not carried are
the chemistry of surfaces, deposits, heat and fracture: constants and structures of matter.

## The mechanisms: 47 (S6b-1 to S6b-47)

| group (the first named in each "Group" line) | mechanisms |
|---|---|
| 6 a target before design | S6b-1 to S6b-6 (6) |
| 1 width from independence | S6b-7, S6b-8 (2) |
| 7 conversion per pass | S6b-9 to S6b-12 (4) |
| 5 control | S6b-13, 14, 15, 17 to 27, 33 (15) |
| 3 independent looks | S6b-28 to S6b-32, 35, 40, 45, 46 (9) |
| 8 state outside the worker | S6b-37, 38, 39 (3) |
| new: measuring the result (S7's name) | S6b-16, 36, 47 (3) |
| new: enforcement outside the model (S4b's name) | S6b-34 (1) |
| new: the job's description kept apart from its running (S2's name) | S6b-41 (1) |
| new: the life of a working part (named here) | S6b-42, 43, 44 (3) |

As a second group, "new: how the kit's sizes are computed" (S3a's name) is touched by S6b-5, 18, 27 and 35, and
"new: running unattended" (S4a's name) by S6b-33. No block rests on an account only: every one has at least one
place opened; inside the blocks each statement not opened is marked [account].

## The one new group named here, and why

**The life of a working part: decline, renewal and replacement** (S6b-42 to S6b-44). The record has no group for a
part of the kit that loses its worth with use: a worker's window as it fills, a cached prefix, a memory of a
codebase, a check that goes dead. The 61 new entries on catalysts hold, under their chemistry, how such a part is
classed (by speed and by whether the loss can be undone), watched (worth relative to fresh, a compensating
setting, a threshold set ahead, a law of decline with a floor) and renewed (three grades, two schemes, a renewal
that itself harms). The record had placed the one old entry (K8) in group 7, point 6; the head of the join may
want this group beside group 7.

## What the lists hold

- (a) 64 entries not carried, in eight groups, each with its reason.
- (b) 27 plain facts with place; three of them are places where a text differs with itself.
- (c) 19 statements of `TRANSFER.md` sharpened, confirmed at the source or changed, with line numbers.
- (d) 14 new places where two mechanisms compete, each with what would settle it.
- (e) 11 measurements, cheapest first; the first needs no new run.

## What the join should see first

1. `TRANSFER.md` lines 715 to 729: the pinch needs a quantity that is used up. A cached prefix is not, so for text
   only a floor (a count) carries. For model strength the cascade holds only if each tier has its own supply; on
   one meter with weights there is no pinch and the floor is the least weighted tokens per landed place (S6b-1).
   Q3 decides which.
2. `TRANSFER.md` lines 463 to 470: the field's law of the layers is a sum over kinds of cause, a layer counted
   only where it is independent of that cause. One fault share and one miss share per look overstate (S6b-28).
3. Two persons not fully independent gave 6 in 100,000 where two independent gave 1 in 100,000 and one gave 1 in
   10,000 (S6b-30): the only figure in these texts for what partial dependence costs. It is for people.
4. Places where a text differs with itself, or the old account from the text: the pinch text swaps its two
   targets at line 611; the catalyst review calls poisoning usually reversible in its table and irreversible in
   its conclusions; the course's example leaves four of fifteen combinations unhandled (the old account says
   three); the "18 against 90" of the old account is a rejoining of damaged lines.

## What was opened at the source

About 370 K characters by line range, one pass. Under `research-runs\kit-redo-2026-12-07\chemistry\` (files
`text.squeezed.txt`): `c8-dtu-pinch-tech-1` 105-165, 205-320, 466-500, 594-630, 645-660, 670-680, 714-830;
`frontiers-numbering-up` 40-48, 60-70, 90-100, 125-132, 140-146, 190-207, 232-256, 274-291, 346-366;
`mdpi-parallel-flow-distribution` 36-44, 163-206, 255-340, 405-461; `c1-mit-10-37-reaction-engineering` 554-600,
620-680, 776-833, 839-858, 901-952, 985-1037, 1152-1246, 1293-1335, 1440-1501, 1540-1547, 1604-1650, 1700-1722,
1794-1920, 2093-2182, 2251-2282, 2364-2394, 2544-2560, 2663-2700, 2904-2917; `c5-wsc2016-dow-debottlenecking`
100-130, 141-144, 161-316; `lovei-multistep-flow-design` 60-71, 115-141; `c2-biegler-design-slides` 45-95, 130-145,
168-175; `c8-nptel-103107094-lecture2` 85-114, 204-258, 319-372; `c3-skogestad-cce2004-complete-plants` 18-36,
61-72, 193-235, 241-330, 377-461, 531-591, 596-684, 686-699, 706-713, 751-757; `c3-thailand19-course1` 94-97,
195-201, 213-240, 296-330, 357-416, 547-565, 596-657, 679-722; `c3-thailand19-course5` 55-86, 116-135, 144-164,
300-311, 347-368, 370-487, 497-508, 549-570, 658-667, 813-830, 867-926, 940-951; `c3-thailand19-course7-kaistha`
94-117, 153-163, 215-222, 299-366, 520-541; `copadata-batch-control` 62-120, 170-198, 329-346, 425-451;
`icheme-xviii-23-pfd` 80-125, 127-146, 150-214, 254-337, 355-372, 537-554, 606-625; `hse-comah-control-systems`
139-189, 222-232, 286-325, 431-466, 483-529, 570-575, 666-709, 742-787, 802-806; `pslg-fuel-storage-lopa` 427-429,
457-461, 728-735, 757-760, 778-801, 826-837, 848-860, 900-920, 945-960, 990-1034, 1125-1139, 1173-1177, 1206-1266,
1317-1319, 1343-1371, 1997-2064, 2084-2110, 2143-2186, 2665-2689, 3113-3125, 3252-3389, 3422-3430, 3461-3481,
3493-3556, 3792-3819, 4205-4235, and the lines of 3821-3991 that hold the worked margins; `csb-startup-shutdown`
1-40, 76-123, 144-148; `icheme-safety-lore-startups` 1-49, 66-98; `hse-common3-handover` 16-74;
`hse-shift-handover-page` 45-83; `catalyst-deactivation-review` 26-39, 192-236, 560-577, 902-939, 1610-1647,
1692-1741, 2256-2297, 2378-2396, 2551-2554, 2650-2657, 2803-2812, 2826-2827, 2845-2879, 2887-2902, 2992-3039,
3224-3247. Under `research-runs\kit-arch-2026-12-01\F\woolf-control\`: `11-01.txt` 59-62, 66-70, 85; `11-02.txt`
65-84, 107-132; `11-03.txt` 73-80, 90-101, 120-123, 139-141.

## What could not be done

1. **Rule 3 is met in part.** Old-account statements used and not opened, each marked [account] where it stands:
   the composite curves and the worked network of the pinch text (321-465, 501-593); in the reactor course the
   enzyme law's reasoning (253-332), the separator (691-715), the signatures of bypass and dead volume
   (1336-1439), the slow-step method (2425-2533), the transfer correlation and the effectiveness factor's formula
   (2561-2602, 2701-2767); the procedure's table and the example of 11 inputs in the control paper (73-161,
   331-353); in the task-group report the table of sixteen conditions (3557-3790), the site's description
   (3137-3251), the six stages of indicators (4107-4204, 4236-4487), the loss of memory (2111-2142); in the
   regulator's document the alarm rules (326-418), remote access (710-740) and the heat-release section (788-801);
   two of the digest's three cases (41-75); the batch paper's flow elements, events and manual steps (199-328,
   347-424, 538-544); the table of feed-forward's limits (11-02, 85-106). For the new entries of ACC-O1 that are
   not marked doubtful, the account was used as the brief allows; S6b-46 and parts of S6b-44 and S6b-47 rest on it.
2. **Symbols lost in the copies** and not recovered: the rule for the number of simulation runs (also lost when
   the file is read in its legacy encoding); the signs of the pinch text's inequality; the equations of the
   cascade; the marks of the catalyst review's table of which factor each mechanism lowers; the columns of the
   second worked protection case (its result is reproduced by arithmetic, as the old account found).
3. **No size for the kit** could be computed for most blocks. Each names what has to be measured. The sizes given
   are arithmetic on a field's law, marked [mine], or illustrations marked so.
4. **The correspondence behind S6b-9 to S6b-12** (a pass is a reactor, items held at once are the concentration)
   is the record's and no text states it; whether the kit's work follows any rate law is unmeasured. The four
   parts named as "working parts" in the new group are my naming; the catalyst texts' three-factor law of
   activity is kept as a likeness and is not carried.
5. **Texts not had** remain not had: the design textbook, a scanned chapter, the founder's lecture on a chain
   built on a support. The sizes owed for the earlier round's F1 to F16 (nine rows, A3-104 to A3-112) are in no
   text opened and stay owed.
6. One head, of the same model as the readers of the accounts. Nothing here has been checked by a run.

## Tokens

An estimate, not counted from the transcript: about 3 to 3.5 M of the 8 M limit (twelve messages, the window
growing from about 150 K to near the brief's 400 K line at the end). A helper's own estimate is known to run low.

DONE S6b carried=242 not_carried=64
