# Impeccable's critique, with its detector, on the approved first page (2026-12-01, about 22:20)

DEGRADED: single-context (delegated read-only run: this helper has no sub-agent tool, so Assessment A and Assessment B ran
in one context. A was written down in full before any detector output was read. The skill's warning sign is left out
because of the no-emoji rule.)

Target: `page.html` and `first-page.png` in this folder, as they stand after the skills run (`SKILLS-RUN.md`, the four truth
repairs B1 to B4), drawn by `draw.mjs` from `facts.json` (read 20:02). Run on the owner's own call of `/impeccable`. His
words outrank this file (`OWNER-WORDS-2026-12-01-EVENING.md`, `research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md`).
Breaking means the same as in `SKILLS-RUN.md`: it breaks one of his rulings, his ten points, or a hard rule of a skill.

## Answer first: no breaking finding; the picture is unchanged

- Detector: one finding in the source scan, a false positive (below); no finding on the rendered page at 1870 x 660 or 600 x 800.
- Design review: 22 of 40 by Nielsen's heuristics (Acceptable), cognitive load 3 of 8 failed (moderate; version 2 had 4).
  Nine findings, none breaking. Two truth checks run, both true (below).
- `draw.mjs`, `page.html` and `first-page.png` are untouched, so no `first-page-v4-skills-repaired.png` was made.

## Assessment B: the detector

Engine: `impeccable-windows-x64.exe`, engine 0.1.27, downloaded once from the GitHub release named in the brief into the new
folder `%USERPROFILE%\.impeccable\bin\0.1.27\` (HTTP 200).

- Size: 24,274,832 bytes, as expected.
- Checksum line in `scripts/engine-checksums.txt`: `0.1.27 impeccable-windows-x64.exe ba9627d4552bca5666020624d8e994aea8b8b44c46b995e18b5babad0f431fc8`
- SHA-256 of the file: `ba9627d4552bca5666020624d8e994aea8b8b44c46b995e18b5babad0f431fc8`. Match.

It asked to fetch nothing. It wrote nothing outside that folder: the only other new file is the download log, which sits
next to the version folder, not inside it. Nothing was written into the repository. Its catalogue has 62 rules: 31 slop,
31 quality.

| Scan | Command | Exit | Findings |
|---|---|---|---|
| Source | `detect --json page.html` | 2 | 1: `dark-glow`, "Colored box-shadow glow (#141e32) on dark page", line 0 |
| Rendered, 1870 x 660 | `detect --cdp <port> --target page.html --json`, headless Edge with its own profile | 0 | none |
| Rendered, 600 x 800 (his pane) | the same | 0 | none |

- **The `dark-glow` finding is a false positive.** The page is light (`#f4f5f7`). Every shadow has an offset and a soft blur:
  `0 1px 3px`, `0 2px 7px` and `0 8px 22px`, in near-neutral navy at 10 to 20 %. That is what craft-floor's depth check asks
  for. The source scan seems to take the page for dark. The scans of the rendered page read the real computed styles and do
  not raise it. No action.
- **It agrees with SKILLS-RUN:** no low-contrast, tiny-text or undersized-UI-text finding (the skills run measured 6.57:1 as
  the lowest contrast). None of craft-floor's bans shows up: no side bar on a box, no hard offset shadow, no gradient text,
  no kicker, no card nested in a card. That bears out version 3's README.
- **What the empty scans do not show:** the detector does not judge layout. At 600 x 800 the fixed 1870 px canvas is cut
  off (SKILLS-RUN N15), and it reported nothing. So an empty result is "nothing its rules catch", not "clean".

No overlay was injected. Live-server was not run, so there is no overlay for him to see.

## Assessment A: the design review, by the rubric

**Specificity.** The meaning is made for this product: solid, dashed and "?" for how a fact is known, the word mark, the
"took over" tag, and one amber colour for what needs him. The shell is generic: white rounded cards on a dotted canvas and
a navy two-part switch, as in any node editor. For a working tool that is the right trade: known patterns, with the
precision carried by the marks.

| # | Heuristic | Score | Key issue |
|---|---|---|---|
| 1 | Visibility of system status | 3 | Each box says its state in a word; how old a status is shows only in the pop-up |
| 2 | Match with the real world | 2 | "Narrower", "work inside", "refused / failed" and the view names "One session" and "Its files" mid-sentence (SKILLS-RUN N2, and its line on "refused") |
| 3 | User control and freedom | 2 | An opened box closes by its chevron; no path back once deeper (N11) |
| 4 | Consistency and standards | 2 | A box "opens" two ways (finding I1); the dash reads as a link (N3); three controls lead to Hooks (N1) |
| 5 | Error prevention | 3 | The provenance marks keep a guess from being read as a fact; no inputs to guard |
| 6 | Recognition, not recall | 3 | The count of 4 must be remembered while opening two levels (I2); the word mark is not in the key (N4) |
| 7 | Flexibility and efficiency | 1 | No quick path: the count does not lead anywhere, no keys, no filter by state |
| 8 | Aesthetic and minimalist | 3 | Calm, one accent; the key and the Hooks block sit in far corners with an empty band between (N17) |
| 9 | Error recovery | 1 | No stale or failed-read state is drawn; two read times (20:02, 19:38) with no warning (I3) |
| 10 | Help | 2 | The key and the hint line help; nothing explains "took over", "refused" or "failed" |
| | **Total** | **22 / 40** | **Acceptable**. Items 3, 7 and 9 are low partly because a still picture shows no interaction. |

**Cognitive load:** 3 of 8 checks fail (moderate).

- Chunking: six boxes in one row (N8).
- Minimal choices: the first decision offers six boxes, the Hooks block, the switch, the step button and the count.
- Working memory: the count says 4, two amber boxes are visible, and the other two are two levels down (I2).
- Pass: single focus, grouping, hierarchy, one thing at a time, progressive disclosure.

**Emotional journey.**

- Opening is calm, which meets his "not overburdened".
- High point: the amber count and the amber boxes say at once what needs him.
- Low point: 4 against 2 visible. To find the rest he has to decode "waits inside" and open two levels.
- Reassurance where it matters (trusting a status): the dash, and the pop-up's "Worked out: ...".
- It ends well: the pop-up gives the next step for him in his own session's words.

**What works.**

1. Truth is drawn, not footnoted: how a fact is known is carried by the line style and the word mark, with the record in
   words in the pop-up.
2. One colour means "needs you" everywhere (the count, the boxes, the pop-up). Finished boxes recede. The state is a word,
   never colour alone.
3. Layers: one box per line of work, and one box shown opened as a plain second level. The "took over" tag tells the story
   of a line of work without a table.

**Truth checks run (point 10), both true.**

- "279 refused · 81 failed today": the count starts at `replayStart` = 18,720 minutes. The last hook event is 19,898.7,
  which is 19:38 local, the moment the data was saved. So the count starts at local midnight of 1 Dec and runs to 19:38,
  and the block says "read 19:38".
- All four "waits for you" are "worked out" and marked today in `facts.json`, so the dashed mark on the count is right.

## The build list (every finding is non-breaking), ranked

| # | Sev. | Finding | For the build | Command |
|---|---|---|---|---|
| I1 | P1 | A box "opens" two ways with nothing to tell them apart. The chevron opens it in place, showing what it started; the hint says "One session and Its files open from a box". This is his point 7 moved from the toolbar into the box. | The chevron is its own control (open or close in place). The body of the box opens that session's record. The hint names both, or goes. | clarify |
| I2 | P1 | The count is not a path. 4 wait; two are on show; two sit inside "analyse: finish the Harness Kit system design", whose children are not drawn. B1 made the count add up, but the reader still has to hold it in memory. | Clicking the count lists the four by name and question, and each opens its place in the tree. | layout |
| I3 | P2 | No state for stale or failed data. Sessions were read at 20:02 and hooks at 19:38, with no warning about the gap. | Each source shows how old its reading is. Past a threshold taken from the reader's own interval, the source is drawn as stale. A failed read is drawn as not known, never as the last value (point 10). | harden |
| I4 | P2 | The first level has more than four choices: six boxes, the Hooks block, the switch, the step button and the count (agrees with N8 and N1). | Fold the three finished boxes into one "3 finished" at the end of the row, with their names a click away. Nothing is hidden, only folded. | distill |
| I5 | P2 | The layout has no rule beyond what is on screen today. The row is centred inside a fixed width with overflow hidden, so a seventh top box starts off the left edge. A third child of the opened box would sit under the pop-up. | Pan the canvas (his point 5); wrap the row or fold it (I4); a pop-up never covers a box. Goes with N15 and N10. | layout |
| I6 | P3 | "quiet" stands for two rules (turn over while work runs under it; stopped under 50 min ago). Where both "waits inside" and "work inside" hold, only "waits inside" is drawn (`draw.mjs` line 33), so the box does not show why it is quiet. | The pop-up names the rule; both notes are shown when both hold. | clarify |
| I7 | P3 | For a screen reader (Sam): the dash that marks "worked out" is visual only, and the tree has no text form (agrees with the web-design-guidelines list and N14). | Each marked word carries its provenance in text; the tree is also available as a tree list. | audit |
| I8 | P3 | For a power user (Alex): no keys and no filter by state. | Keys that step through what waits; the count works as a filter. | harden |
| I9 | P3 | The shell is generic; only the marks are this product's own. | Make the one dash the tool's single sign for "worked out", in the key too (N4). | polish |

Detector D1 (`dark-glow`, source scan): a false positive, nothing to do. If the build turns on Impeccable's hook, this rule
fires on the light page from the source scan alone.

The order to merge into `SKILLS-RUN.md`'s list:

N15, then I1, I2, N18, N10/N21 with I5, N5, I3, N11 to N14 with I7 and I8, I4, N2, N6/N9, I6, I9.

## Personas (Alex and Sam, the rubric's pair for a dashboard; Riley for point 10)

- **Alex (power user):** the count cannot be clicked through to the four. Finding a waiting session two levels down takes
  two openings. There are no keys.
- **Sam (keyboard and screen reader):** nothing but the "Narrower" button takes focus (N14). "Worked out" is a dash only.
  The lines of the tree carry no text.
- **Riley (stress tester):** a seventh top box would be off the canvas. A third child would go under the pop-up. A
  three-line name would run into the status line (N10). A stale reading would look current (I3).

## Questions to consider

- What if the count were the main control: one click, and the four waiting sessions in a row, each with its question?
- Does the first page need the finished boxes at all, or only one "3 finished" at the end of the row?
- What if each box's face said how old its state is ("waits 4 h")?

Questions skipped: delegated run.

## Not run

- Two separate sub-agents for A and B: this helper has none (the DEGRADED banner at the top says so).
- `impeccable context`, `critique-storage` (slug, write, trend), `live-server`, injecting the overlay, `hooks`, `pin`. The
  brief allows `detect` only, and nothing may be written into the repository except this file. So no snapshot was kept
  under `.impeccable/critique/`, and there is no trend line.
- PRODUCT.md and DESIGN.md: there are none in this repository and none were invented. For that reason no project-specific
  persona was made, and no ignore file exists.
- A URL scan (`detect <url> --viewport`): `--cdp` over our own headless Edge was used instead, so the engine started or
  fetched no browser of its own. The phone width, 390 x 844, was not scanned; 600 x 800 stands in for his pane.
- The engine stays in `%USERPROFILE%\.impeccable\bin\0.1.27\` for the build's runs.

Calls: 21. Done 2026-12-01: critique run once; detector run on the source and on the rendered page at two widths; nothing
breaking, nothing repaired; nine findings plus one detector false positive listed for the build.
