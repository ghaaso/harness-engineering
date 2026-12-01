# Design session D, learning step: finished (finishing session 62b14e44, Fable; 1 December 2026)

**DONE. The learning step is complete; the next session designs, under section 3 of the notes file.** Nothing is
committed. No journal record was added. No field file was opened, no architecture chosen.

Three sessions did this step: the first (cd5fd52a) and the successor (ae6b640c) each stopped at its window; this
one finished it from their two state files. The successor's hand-over, `DESIGN-LEARN-NEXT-STATE.md`, is carried
out; its sections 3 and 4 (things read but not made a rule; the same thing said by different sources) are still
the only place where those items are kept.

## Is the bank complete for the design?

**Yes for designing the architecture as a reasoned hypothesis and saying what would refute it. No for computing
its numbers: every size is to be measured.** The two gaps the successor named are closed. One gap is newly named
and stays open: **work sent back after a check (a rework loop) is drawn in the course and analysed in none of the
files read**, so what rework does to a line's rate is not a rule in the bank; a claim about it in the design is
reasoning to be tested. The full statement is section 1.4 of the notes file.

## Done, in the order of the hand-over

1. **The eleven pending writes are applied**: ten in the notes file, one in the manifest (no placeholder left).
2. **The two course files the owner's word covers are fetched**, from MIT OpenCourseWare directly and nothing
   else: `raw\ocw-2852-ad-systems.pdf` (2,157,672 bytes, 42 pages) and `raw\ocw-2852-loops.pdf` (505,053 bytes, 47
   pages). Manifest part 3 has a line for each.
3. **The graphs were got and looked at.** Windows' own PDF renderer, run from PowerShell 5.1; nothing installed.
   210 pages as pictures, on 38 sheets of six, under
   `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\D\sheets\`. `sheets\INDEX.md` says for each
   slide what the curve or drawing shows and which rule it bears on. Rendered: the slides the hand-over listed
   (introduction 9, transfer lines 35, long lines 24, quality and quantity 18, control 25), every page of the two
   new files (42 and 47), figure 7.5 of the search-system chapter, and 8 text slides of the introduction to settle
   its page numbering. Every sheet was looked at by this session; the slides whose numbers carry a rule were also
   looked at one by one at full size (the four layouts of joined sub-lines, the hedge graphs, the token graph).
4. **Read by this session itself**: both new files, as text and every slide as a picture; the rest of Ulrich's
   chapter 6 (`text\R-ulrich.3.txt`, lines 1 to 37, to the heading of chapter 7).
5. **The notes file** (`docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md`, now 98 rules):
   - **Checked against the graphs.** Confirmed as written, each with an addition: P24, P27, P28, P29, P31, P33.
     **Corrected: P25** (a buffer sits at empty or full nearly all the time only while it is small against a
     stoppage; a larger one wanders over its range), **P26** (a better neighbour is worth something where room is
     small and nothing where room is ample: it does the work of room and does not raise the ceiling), **P32**
     (output against the number of tokens rises, stays flat and then falls; the old wording was "rises and
     flattens"). Each rule carries a sentence "Seen in the graphs" with the slides.
   - **New rules.** P65 a join waits for its slowest input and every other input stands full behind it; P66 a join
     is a line seen from the other side, so side-by-side branches that must join yield what the equivalent line
     yields; P67 a closed loop keeps the number it was started with and that number has a flat best range; P68 in a
     loop who can stop whom depends on the number in it, prediction gets hard, and rework is not covered; P69 room
     between every pair of stages decouples, the same room in a few places does not; P70 output and stock are
     random quantities and a short look misleads; P71 what a modular and an integral architecture each buy and
     cost; P72 the architecture is chosen function by function. P64's closing note is brought up to date.
   - **Section 1**: the tables say how each source was read; 1.4 is rewritten (what the bank holds, the limits of
     how it was read, what was closed, what is still missing). No "graphs not seen" is left.
   - **Section 3** is changed in three parts only, each because of a new rule, and says so in a paragraph of its
     own: M1 (forks, joins and loops in the model of the job), M4 (four more lines on the candidate sheet), M7 (what
     a slow branch does to the branches it joins; judge on a long enough run).
6. **The manifest** (`D\MANIFEST.md`): parts 2 and 3 say how each file was read; part 4 lists the pictures, the
   index and the two small tools.

## Not complete, said plainly

- **Rework and re-entrant flow**: drawn in the introduction, analysed nowhere in the bank (above; P68; 1.4).
- **Named in the assembly notes and given in neither file**: "instability of A/D systems with infinite buffers".
- **Not fetched, because the owner's word did not cover them**: the course's notes on line optimisation, its guest
  lectures, its probability notes. By its title the first bears on sizes. Fetching any needs his "approve:".
- **On disk and unread**: Heuer chapters 11 to 13; Ulrich chapters 7 to 9.
- **Ulrich chapter 6's exhibits** were read as extracted text (the summary table 6-14 came through whole); its
  drawings of trailers and desks were not looked at as pictures. No rule rests on them.
- **One disagreement inside the slides**: the three graphs of the hedge size do not agree at their shared base
  values (two give zero, one about 14). They are used for shape only, and P31 says so.
- **Numbers read off curves** are read by eye and written as "about". The models are the course's own worked
  cases: direction and mechanism, not figures to carry over.
- **Not in this task, not done**: no commit, no journal record; the first session's `DESIGN-STATE.md` not touched.

## For the session that designs

1. Follow section 3 of the notes file. Read the rules there. Open a source only where a choice leans on it; the
   place is given with each rule. For a curve, open the sheet that `sheets\INDEX.md` names: a sheet of six slides
   costs about 1,700 tokens, one slide alone (`sheets\pages\`) about 1,200.
2. A number on a sheet can be misread at 520 px: before a choice leans on one, open that slide alone.
3. Reading files: `D\text\R*.txt` (long lines, page marks `[pN]`; `R4-ad-systems.txt` and `R5-loops.txt` are the
   two new files, one block per slide). Page numbers in the notes and in the index are the PDF's pages.
4. Window arithmetic measured by this session: start-up about 165 K; the 210 pictures, the two new files as text
   and twenty pages of Ulrich brought the window to about 365 K; about 0.25 to 0.37 M tokens a call. The
   successor's figures (the nine texts cost about 400 K of window) are in `DESIGN-LEARN-NEXT-STATE.md` section 2.
5. Traps met here: a here-document in Git Bash collapses double backslashes (write such text with the Write tool
   and let the script read it); the Read tool cuts lines over about 2,000 characters; to run the render script
   without touching the execution policy, see the head of `D\tools\render-sheets.ps1`.

## Tokens

Counted from this session's transcript, once per message id: 2.77 M after 14 calls, at a window of 362 K. With
the last calls, about 4 M of the 8 M limit (the last part is an estimate).

## Changed files

In the repository (uncommitted): the notes file; this file; a three-line note at the head of
`DESIGN-LEARN-NEXT-STATE.md`. Outside it, under `research-runs\kit-arch-2026-12-01\D\`: `MANIFEST.md`; two PDFs in
`raw\`; `sheets\` (new); `tools\` (new); `text\R4-ad-systems.txt`, `R5-loops.txt`; two resource pages in `raw2tmp\`.
