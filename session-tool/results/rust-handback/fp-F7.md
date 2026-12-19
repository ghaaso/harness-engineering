# fp-F7: first-page audit (ux-audit, then design-review)

Commit 4182d8de (BUILD-AUDIT.md); ready file empty; server and Edge stopped.

Breaking:
1. Range box says "RMTA and FPCA: both started by you"; FPCA's starter is recorded as 42b26166, RMTA's not known.
2. First page flat: DCLT, CPFT, TTSF, TST3, TMBP, ISFT, FPB3 shown as top boxes, unlinked to recorded starters.
3. Status words flip every read (known, then "not known"); boxes jump up to 1,010 px.
4. "2 working" and "5 wait" counts disagree with the boxes; RMTA counted waiting while its box says not known.
5. Wait lines run through other boxes, reading as take-overs.
6. Unknown question drawn as empty quotes.
7. Box chevron throws TypeError (index.html 662), nothing opens.
8. Four look-alike ladder buttons back (point 7).
9. Sideways scroll and cut text at 600 px; step lines cut at every width.
10. History not layered; day "und"; times out of order; "nothing ran 19 h" for hours not read.
11. Moved box ends under another after reload.
12. Hooks block "stale ... limit 0".

Rest: 19.

Tokens: analyse: Rust fp-F7 | calls 90 | tokens 16.02 M | context now 308.2 K, over limit.
