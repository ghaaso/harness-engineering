# FIN-RESULT: full runs after the finishing round (l2-fin-runs, 2026-12-01)

Build from d38c7864, rebuilt offline into C:/rust-work/target-l2-fix-layout, installed into C:/rust-work/install-test-l2-fix-layout. Nothing repaired. Accepted by the owner (r58-0056) and not counted at every level: FM-06.loop, FM-09.grep, FM-27.count.

| Level | Exit | Held of counted | Time |
|---|---|---|---|
| 1 | 1 | 95 of 99 | 2764 s |
| 2 | 1 | 92 of 96 | 2535 s |
| 3 | 1 | 55 of 56 | 860 s |

## Level 1: failing ids, first error line

- FAIL C-008 floor a to e as stated; at least 4 panes found e: 0 panes fit; 0 panes fit; links.json 300000 bytes shown
- FAIL C-025 floor arrows in the air <= the cap found most arrows in the air 6 (view 0 at 8812.98), cap from the data 4, 90 minutes in two views
- FAIL C-041 floor to the event and to the page: median of five <= the slowest of five of today in the same run (r57-0083) found to the event: median 81 of (70, 43, 81, 101, 105), today slowest 6 of (4, 2, 6, 2, 3); to the page: median 94 of (86, 55, 94, 114, 11
- FAIL C-043 floor median of five starts <= the slowest of five of today in the same run (r57-0083) found median 1442 of (1419, 1378, 1756, 1536, 1442), today slowest 1425 of (1374, 1391, 1425, 1372, 1380) ms

## Level 2: failing ids, first error line

- FAIL C-006 floor at 1870: no slower frame, no more over 34 ms or missed refreshes than today in the same run (r57-0083); 800 x 600: 0 over 34 ms found Now at 10x: slowest 11.5 ms, over 34 ms 0, missed refreshes 0 (median of 3); today 16.8, 0, 0 (worst of 3); History at 60x: slowest 20.7 ms, over 34 ms 0, missed refreshes 0 (medi
- FAIL C-008 floor a to e as stated; at least 4 panes found a: []; b: []; c: []; c, a fourth: []; 4 panes fit; links.json 300000 bytes shown
- FAIL C-025 floor arrows in the air <= the cap found most arrows in the air 6 (view 0 at 8812.98), cap from the data 4, 90 minutes in two views
- FAIL C-041 floor to the event and to the page: median of five <= the slowest of five of today in the same run (r57-0083) found to the event: median 91 of (104, 46, 87, 91, 106), today slowest 3 of (2, 2, 2, 2, 3); to the page: median 107 of (115, 61, 107, 104, 121), today slowest 21 of (21, 21, 19, 19, 19)

## Level 3: failing ids, first error line

- FAIL C-041 floor to the event and to the page: median of five <= the slowest of five of today in the same run (r57-0083) found to the event: median 98 of (105, 86, 98, 106, 67), today slowest 7 of (2, 2, 2, 2, 7); to the page: median 119 of (120, 105, 122, 119, 87), today slowest 25 of (19, 17, 17, 

No run hung. Screenshots of the installed tool's page were not taken in this unit.
