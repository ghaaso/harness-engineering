# Design skills run against the approved first page (2026-12-01, evening)

Target: `page.html` and `first-page.png` in this folder (version 3, approved: "Yes, this one"), drawn by `draw.mjs` from
`facts.json` (read 20:02). Run once because of his words: "also even though i approveds it that doesnt mean not to run the
skills against iot". Skills table: fp1-0003 and fp1-0004; design case: picture. His words outrank this file
(`OWNER-WORDS-2026-12-01-EVENING.md`, `research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md`).

How: each skill was read as files from `C:/Users/User/.claude/skills/`. No script from those folders was run, nothing was
downloaded, nothing logged into. The page was opened in headless Edge with its own profile in the helper's scratch folder,
driven over the DevTools port by a scratch script: screenshots at 1870 x 1050 and 800 x 600, every element that is or looks
clickable clicked, Tab pressed, the contrast of every text run and the layout of every box measured in the page.

A finding is **breaking** only if it breaks one of his rulings, his ten points, or a hard rule of a skill. B = breaking,
N = not breaking.

## Answer first: four breaking findings, all on truth (his point 10); repaired

| # | Finding | Rule it breaks | Repair (in `draw.mjs`) |
|---|---|---|---|
| B1 | Two of the four sessions counted in "4 sessions wait for you" could not be found on the page. Both sit inside "analyse: finish the Harness Kit system design", whose box said "work inside": the note dropped "waits inside" whenever the box waited itself. By the page's own convention (the box above it says "waits inside") it said nothing inside waits. | Point 10 and his words of 14:50 ("gives the user a wrong impression"); point 3 (status words true); Nielsen 1 and 4 | The note says "waits inside" whenever a session inside waits, whatever the box's own word. That box now reads "waits for you · waits inside"; the count can be followed: 1 + 1 + 2. |
| B2 | "began yesterday" stood on one of the four top boxes that began yesterday (30 Nov 19:06, 22:15, 22:29, 23:47). It was chosen by another rule than its words (the box's first session has no record of 1 Dec), so it implied the other three began today; the pop-up of one of them says 30 Nov 22:29. | Point 10 (a wrong impression by what is singled out) | The note is gone. When a session began is detail on demand; the pop-up already says it. |
| B3 | The hooks numbers were read at 19:38 (the tool's saved data); the page says "read 20:02" and the block said "today" with no time of its own. What the hooks did from 19:38 to 20:02 is not known and was drawn as part of today's count. | Point 10 and its enforcement text: every fact (times, counts) carries how it is known | The block says "Hooks  read 19:38". |
| B4 | Statements resting on worked-out statuses were drawn in the recorded style: the headline "4 sessions wait for you" (all four rest on the app's summary of a last turn, which README calls stale where he answered elsewhere), the notes "work inside" and "waits inside", and the pop-up's "waits for you". | Point 10's enforcement text: recorded, worked out and not known are drawn differently | One rule, not four patches: a drawn statement takes the mark of the weakest fact it rests on (dashed underline for worked out). These four now carry the dash the status words already had. |

Nothing else changed: same boxes, lines, layout, colours, sizes, controls and words. The approved drawing is kept as
`first-page-v3-approved.png`. The new `first-page.png` was made the README way: `node draw.mjs` (facts.json of 20:02
unchanged; `measure.mjs` and `build.mjs` not rerun), then headless Edge at 1870 x 660 with its own profile. The same command
on the unchanged page gave the approved PNG byte for byte, so nothing else moved. Checked once after: no status line runs
into a chevron (the longest ends at 189 px, the chevron starts at 215 px), smallest text contrast 6.57:1, no console message.

## 1. ux-designer (SKILL.md; references 01, Nielsen's heuristics, and 02, laws of UX)

- B1 to B4, above (Nielsen 1 visibility of status; 4 consistency: one mark must mean one thing everywhere).
- N1 Three controls lead to Hooks: the "Hooks" switch, "Narrower to Hooks" and the Hooks block (Nielsen 8, Hick's law).
  Not breaking: none does something other than it looks; his point 7 is met (page-changing and pick-a-session controls now differ).
- N2 "Narrower" is the tool's own word for a step on the ladder of depth; a first-time reader does not know it (Nielsen 2).
  "to Hooks" says what it does (his point 8). Not breaking. In the hint, "Its files" has a capital mid-sentence (Low).
- N3 A dashed underline reads as a link by web convention (Jakob's law), and the blue "work inside" text too. Not breaking:
  nothing on the page is a link and the dash is the keyed provenance mark (B4 adds four more). In the build each marked word
  should open its record on click and focus, so the expectation is met.
- N4 The key shows line styles only; the word mark (dashed underline, none = recorded) is not in it (Nielsen 6). Not breaking:
  the same dash, and the pop-up says it in words.
- N5 Detail lives in a pop-up shown on hover (the drawn cursor): a hover-only affordance, on the skill's list to avoid.
  Not breaking for a picture; in the build it opens on click and keyboard focus too.
- N6 Pop-up body 14 px and footnote 13 px; the skill's rule is 16 px for body text, 12 to 14 px for metadata and captions.
  Box labels (13 to 15 px) and the "took over" tag (12.5 px) are in the small-text band; every text run is 6.57:1 or more
  (rule 4.5:1). Not breaking: readable at 1870 px. Carry 16 px for the pop-up body into the build.
- N7 More than one dominant element: on a squint the navy "You" and "All sessions" compete with the amber boxes. Not breaking
  (amber still wins; he approved this hierarchy).
- N8 Six boxes in one row, above a group of about four (Cowan 4 plus or minus 1; Impeccable's line). Already open in README.
  Not breaking: he approved it and the finished boxes recede.

## 2. ui-ux-pro-max, look-up only (data/ux-guidelines.csv, data/charts.csv)

Rows read: ux-guidelines 1-6, 15-21, 28-45, 72-88, 99-105, 110-118, 138-141; charts 11, 16, 20, 21. `motion.csv` not read:
the picture implies no motion. Style catalogue not opened. Search script not run.

- Pass: row 37 colour only (every state has a word as well as a colour; lines differ by dash, not hue); rows 36 and 76
  contrast; row 114 compact labels (status words and "took over" are static labels); charts 16 and 21 (nodes named, edge
  styles carry meaning beyond colour, one level opened at a time as row 21 asks for deeper levels).
- N9 Row 74, font size scale (Medium): eight sizes on one screen (12.5, 13, 13.5, 14, 15, 15.5, 16, 19 px), no scale.
- N10 Rows 112 and 113 (Critical in the table): names sit in a fixed 240 x 78 box with no clamp and no growth. Today every
  name fits (a two-line name ends 2 px above the status line); a three-line name would run into it. Not breaking for this
  picture (no name is cut); the build must let a box grow or give the full name on demand.
- N11 Row 6 breadcrumbs (three or more levels) and chart 21 (expand and collapse controls, Back): going deeper than one level
  needs a visible path back. A still cannot show it; for the build.
- N12 Row 103 and chart 16: dragging (his point 5) needs a single-pointer and keyboard alternative. For the build.
- N13 Row 5, deep linking: the view, the opened box and the canvas place belong in the address so a reload keeps his place
  (his point 6). For the build.
- N14 Rows 41 and 117: the switch, the boxes and the Hooks block are not native controls and take no focus. For the build
  (the picture is not interactive by design).

## 3. web-design-guidelines (references/command.md as the checklist over page.html)

```text
page.html:1     - <html> has no lang; no <meta name="viewport">
page.html:27    - switch "All sessions | Hooks" is two <span>s: <button> with a pressed state (or tabs)
page.html:27    - "Narrower to Hooks" <button>: no hover state; browser default focus ring only
page.html:27    - no heading: "Session tool" is a <span>, no <h1>
page.html:29-36 - boxes are <div>s that look clickable (chevron): <button> or <a>, keyboard, visible focus
page.html:27-39 - decorative chevron SVGs lack aria-hidden="true"
page.html:41    - drawn cursor and connector SVG lack aria-hidden; the tree has no text equivalent (chart 16: a tree list)
page.html:38    - shell command in prose in backticks: <code translate="no">
page.html:39    - hooks counts: font-variant-numeric: tabular-nums (Low)
draw.mjs:58     - times built with a fixed +5 h and hand-made formats: Intl.DateTimeFormat with the machine's zone
```

Title Case for buttons is not applied: his plain-wording ruling outranks the checklist. All N: the page is a still with no
script, so every item is a build item.

## 4. ux-audit (SKILL.md; references walkthrough-checklist.md and workflow-comprehension.md)

Persona: the owner. He runs many agent sessions, leaves runs and catches up on a second screen, wants at a glance what waits
for him, and takes a wrong fact as a lie. Threads: (1) what needs me now; (2) who started or carried on what; (3) go into a session.

Interaction record (headless Edge, own profile): 13 elements clicked (the switch twice, Narrower, the count, eight boxes,
the Hooks block). None changed the page, the scroll or the address; only the Narrower button takes focus (default ring);
Tab reaches nothing else. 0 console messages. Screenshots before and after the clicks are identical.

- B1, thread 1 broke: the count says 4 and the page led to 2 (High by its rubric: the user takes the wrong path). Repaired.
- N15 At 800 x 600 the page is a fixed 1870 px canvas with scrolling off: "You", the waiting box and the count are off-screen
  and cannot be reached (its hard gate "layout collapse", High). Not breaking for the picture (made for about 1870 px, his
  reading width). For the build it comes first: he read the tool in a pane of about 600 px.
- N16 Nothing reacts to a click (a still, as README says). By the skill's own rules its verdict is Incomplete: no working
  control to walk, and its axe-core check loads from a CDN (a download), not run. It runs in full after the build, as the table says.
- N17 An empty band lies between the tree and the Hooks block; the block sits far from the Hooks switch (proximity). Low.
- N18 Thread 2: a box stands for a line of work; its name is the first session's and its word the latest session's
  ("Session tool Rust migration orchestration" shows "quiet", the word of its latest successor; the first session handed
  over at 13:11). True for the line. Not breaking here, since no pop-up of such a box is drawn; in the build the pop-up must
  name whose record it quotes, or it would put one session's record under another's name.
- "refused" and "failed" in the Hooks block are not explained (first-time lens; Low).

Verdict by its rules: Incomplete for a non-interactive target; one High found and repaired (B1).

## 5. design-review (SKILL.md; the visual pass, once, on the 1870 x 1050 shot)

Overall: clean and calm; it reads as a tool, not a report.

- N19 Typography: eight sizes; weights 400, 550, 600, 650 (Medium; the same cause as N9).
- N20 The second level is off the first row's columns (the finished child starts 72 px left of the box above it). Low.
- N21 Breathing room: two-line names end 2 px above the status line (Medium; the same cause as N10).
- N22 Three shadow depths (box, waiting box, pop-up) and radii of 8, 10, 11 and 16 px. Low.
- N23 Colour: navy, amber, green, grey and blue on neutrals; blue appears only as "work inside" text, where it reads as a link (N3). Low.
- Keep: one colour for what needs him; finished boxes recede; provenance carried by dash, not colour; generous space; the
  pop-up is the only dense element.

## Impeccable: what is there (read, not run; its critique waits for his own call)

- `SKILL.md` (version 4.10.0) has `disable-model-invocation: true` and `user-invocable: true`: it loads only when he calls it.
- `scripts/`: `impeccable` (sh launcher), `impeccable.cmd` (Windows launcher), `VERSION` (engine 0.1.27),
  `engine-checksums.txt`, `command-metadata.json`, `live-browser.js` (580 KB), `live-browser-dom.js`,
  `live-browser-ignores.js`, `live-browser-session.js`, `modern-screenshot.umd.js`, `data/` (`font-index.json` 1.1 MB,
  `font-index-failures.json`). There is no engine binary: no `scripts/bin`, no `%USERPROFILE%\.impeccable`.
- `reference/`: 45 playbooks (critique, critique-rubric, audit, distill, craft-floor, polish, layout, typeset, hooks, live
  and the rest) and `reference/degraded/` (5: asset-producer, documenter, finish-reviewer, manual-edit-applier, motion-reviewer).
- The detector is `impeccable detect`, a command of the engine binary. It is a rule scan of markup files
  (`detect --json page.html`) and of a rendered page by URL or over a DevTools port (`--cdp 9222`). It checks contrast and
  legibility, overflow, broken images, gradient text, glow shadows and design-system drift, and does not judge layout.
  Its critique runs it as Assessment B, kept apart from the design review (Assessment A); the overlay also starts
  `impeccable live-server` on localhost.
- To run it needs one download: the engine `impeccable-windows-x64.exe`, version 0.1.27, from
  `https://github.com/pbakaus/impeccable/releases/download/engine-v0.1.27/impeccable-windows-x64.exe`, into
  `%USERPROFILE%\.impeccable\bin\0.1.27\`, checked against SHA-256
  `ba9627d4552bca5666020624d8e994aea8b8b44c46b995e18b5babad0f431fc8`. Size: not written in any local file; finding it
  needs one request to GitHub, which was not made. It needs no Node; the headless Edge here can serve as its browser over
  the DevTools port. It needs his word first (CLAUDE.md rule 3).

## Not repaired

N1 to N23, above. For the build, in this order: N15 (the narrow pane), N18 (whose record a layered box's pop-up quotes),
N10 and N21 (a box grows with its name), N5 (detail on click and focus), N11 to N14 (a path back, a drag alternative, his
place in the address, native controls), N2 (a plain word for Narrower), N6 and N9 (one type scale, 16 px pop-up body).

Done 2026-12-01 21:15: five skills run once against the approved picture; four breaking findings (truth) repaired in
`draw.mjs`; `page.html` and `first-page.png` rebuilt and looked at; the approved drawing kept as
`first-page-v3-approved.png`; 23 other findings listed, not repaired.
