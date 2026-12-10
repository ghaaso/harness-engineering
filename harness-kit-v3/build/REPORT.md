# Kit v3, stage 3-J: paired whole jobs (section 11, no. 10)

Made by `kit3 pair report --tag final` from `pair/final/rows.jsonl`. Each pair runs the v3 pipeline and the vendor's session as shipped (`3-stock`) side by side on one job, from the same request word for word and the same files. Both results are judged alike: the whole check on the person's files as handed back (failures the parent already had set aside), and the commit's own held-out tests, which neither arm saw (`3-J-runs`). A fault is a failing whole check, or a held-out test function that passes at the reference and fails on the result; one whose package does not build on the result (often because the test calls a helper only the real commit added) is a build fault, reported apart (v2's `4-heldout-count`, `3-verdict-rule`). v3 hands back only after its own whole check passes; when it hands back nothing, the person's files are judged unchanged. Charge is in points of the weekly meter from the design's weights (`BLOCKERS.md` B1).

## Every run

| job | arm | run | handed back | whole check | held-out pass | faults | build faults | lines changed | minutes | tokens | charge |
|---|---|---|---|---|---|---|---|---|---|---|---|
| e1 | stock | 1 | yes | pass | 15 of 15 | 0 | 0 | 289 | 3.6 | 973186 | 0.031 |
| e1 | stock | 2 | yes | pass | 15 of 15 | 0 | 0 | 317 | 4.4 | 1238057 | 0.035 |
| e1 | v3 | 1 | no | pass | 2 of 15 | 1 | 12 | 0 | 27.4 | 2336555 | 0.350 |
| e1 | v3 | 2 | no | pass | 2 of 15 | 1 | 12 | 0 | 24.2 | 2482532 | 0.188 |
| f1 | stock | 1 | yes | pass | 0 of 5 | 0 | 5 | 2472 | 11.4 | 9168210 | 0.133 |
| f1 | v3 | 1 | yes | pass | 0 of 5 | 0 | 5 | 837 | 198.7 | 45871457 | 2.640 |
| f2 | stock | 1 | yes | pass | 1 of 3 | 0 | 2 | 2261 | 21.8 | 14186099 | 0.179 |
| f2 | v3 | 1 | no | pass | 0 of 3 | 0 | 3 | 0 | 161.2 | 34771393 | 2.428 |
| f3 | stock | 1 | yes | pass | 0 of 1 | 0 | 1 | 77 | 3.5 | 267538 | 0.012 |
| f3 | stock | 2 | yes | pass | 1 of 1 | 0 | 0 | 87 | 2.6 | 411461 | 0.015 |
| f3 | v3 | 1 | yes | pass | 0 of 1 | 0 | 1 | 13 | 7.8 | 2132982 | 0.087 |
| f3 | v3 | 2 | yes | pass | 0 of 1 | 0 | 1 | 4 | 5.8 | 2110064 | 0.076 |
| t1 | stock | 1 | yes | pass | 755 of 755 | 0 | 0 | 568 | 44.4 | 2036570 | 0.047 |
| t1 | stock | 2 | yes | pass | 755 of 755 | 0 | 0 | 478 | 10.6 | 1593656 | 0.042 |
| t1 | v3 | 1 | yes | pass | 755 of 755 | 0 | 0 | 218 | 18.8 | 4691017 | 0.258 |
| t1 | v3 | 2 | yes | pass | 755 of 755 | 0 | 0 | 143 | 10.9 | 4065578 | 0.168 |

## Per arm

| arm | runs | handed back | faults after the hand-back | held-out pass | seconds (median, min, max) | thousand tokens (median) | charge (sum) |
|---|---|---|---|---|---|---|---|
| v3 | 8 | 5 | 0 | 1514 of 1550 | 1289.7, 350.4, 11924.0 | 3274.1 | 6.196 |
| stock | 8 | 8 | 0 | 1542 of 1550 | 452.2, 154.8, 2664.1 | 1415.9 | 0.494 |

## The design's line for no. 10

"After 10, more faults after the hand-back than the vendor's session." Counted by `3-verdict-rule`: faults in results that were handed back, over all runs. v3: **0**; the vendor's session: **0**. v3 has no more: the design's line is not crossed.

A run v3 did not hand back has no fault after the hand-back, but the job is not done; the table above shows it as "no" and its held-out figure on the unchanged files.

## v3's own figures per run

| job | run | scan yes | places accepted | left | generations | waves | template needs | planted caught | s (time) | phases ms |
|---|---|---|---|---|---|---|---|---|---|---|
| e1 | 1 | 27 | 10 | 5 | 3 | 10 | 0 | 18 of 18 | 0.41 | {"hand_back":0,"head":450440,"scan":127104,"whole_checks":91128,"writing":811864} |
| e1 | 2 | 27 | 13 | 4 | 3 | 8 | 1 | 22 of 22 | 0.40 | {"hand_back":0,"head":361309,"scan":118948,"whole_checks":103604,"writing":729954} |
| f1 | 1 | 27 | 339 | 1 | 3 | 22 | 10 | 409 of 410 | 0.14 | {"hand_back":6026,"head":1052765,"scan":111877,"whole_checks":492748,"writing":9710320} |
| f2 | 1 | 90 | 268 | 3 | 3 | 13 | 1 | 192 of 192 | 0.40 | {"hand_back":0,"head":2761971,"scan":248746,"whole_checks":854852,"writing":5114394} |
| f3 | 1 | 3 | 6 | 0 | 1 | 1 | 0 | 4 of 4 | 0.66 | {"hand_back":5244,"head":36441,"scan":213658,"whole_checks":51657,"writing":117714} |
| f3 | 2 | 2 | 5 | 0 | 1 | 1 | 0 | 3 of 3 | 0.62 | {"hand_back":3150,"head":41886,"scan":136753,"whole_checks":35193,"writing":89584} |
| t1 | 1 | 27 | 75 | 0 | 1 | 1 | 0 | 45 of 45 | 0.31 | {"hand_back":1185,"head":159980,"scan":113617,"whole_checks":74720,"writing":708365} |
| t1 | 2 | 27 | 63 | 0 | 1 | 1 | 0 | 38 of 38 | 0.37 | {"hand_back":508,"head":118413,"scan":91939,"whole_checks":30886,"writing":387681} |

Limits: a pilot (two runs per arm per job, five jobs, one model family; one Python job left out, `3-jobs`). The account was shared with two other sessions all night, so times carry their load; both arms of a pair ran at once, so they met the same load. Fact 3 is not measured, so the charge uses the design's weights.
