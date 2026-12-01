# Hand-over: finishing the learning step of design session D (from session ae6b640c to a fresh session, 1 December 2026)

**Carried out on 1 December 2026 by the finishing session (62b14e44): all six steps of section 1 are done; what is
done and what remains is in `DESIGN-LEARN-STATE.md`. Sections 3 and 4 below are still the only place where the
items "read but not made a rule" are kept (two of them are rules now: long-line notes 71 to 73 are P69, the
three-state stage of the quality notes is in P28).**

Read with `DESIGN-LEARN-STATE.md` (same folder: what is delivered, and eleven pending writes with their full text)
and the notes file `docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md` (90 rules; section 3 is the
working method). This file carries everything else that was only in the old session's window.

## 0. The owner's words (verbatim, 1 December 2026, said to session ae6b640c; they outrank this file)

"You have my word to fetch the course's notes and read that one chapter of the design book, okay? And the lecture
notes are slide and read. Their graphs were not seen. Like work some way out that to like actually we get the
graphs. And yeah, although your window is almost used completely, what we want to do is that transfer all of the
essential information to the next session. Uh, like you must have used tokens in fetching things that aren't really
useful for this, etc., etc. We can't have us losing information while transferring to another session. So yeah,
that's my point. Work around the limits, fix them, bypass the limit, or I don't know, whatever. You get the point,
okay, and then continue."

His earlier words on method and on the bar for the learning material: last three sections of
`research-tree/build/briefs/KIT-ARCH-DESIGN.md`. Read them.

## 1. What to do, in this order (bookkeeping first: the old session lost its last writes by leaving it to the end)

1. **Apply the eleven pending writes** in `DESIGN-LEARN-STATE.md` (find and replace; no reading, no judgment).
2. **Fetch two lecture-note files of MIT 2.852** (his word above covers these two and nothing else): the notes on
   assembly/disassembly systems and on loops. Resource pages:
   `https://ocw.mit.edu/courses/2-852-manufacturing-systems-analysis-spring-2010/resources/mit2_852s10_a_d_systems/`
   and `.../resources/mit2_852s10_loops/`. Each page holds one `href` ending in `.pdf`; fetch that file from
   `https://ocw.mit.edu` plus the href. `curl -s -L --ssl-no-revoke --max-time 170 -o <file> <url>` worked at once
   for this host; check `head -c 5` prints `%PDF-`. Save as `D\raw\ocw-2852-ad-systems.pdf` and
   `ocw-2852-loops.pdf`; add a manifest line each. Not covered by his word: the line-optimisation notes, the guest
   lectures, the probability notes; if one proves needed, ask him with "approve:" and name source and size.
3. **Get the graphs.** Render slide pages as pictures and look at them yourself. The way that worked on this PC is
   in the memory note `reference-slow-downloads-and-pdf-pages.md` (in the memory index): Windows' own PDF renderer
   from PowerShell 5.1 (`Windows.Data.Pdf`, width about 1,100 px), or the container image `pdfview:1` with
   `pdftoppm`; join six pages to one sheet with `System.Drawing`; the Read tool shows a picture. Keep the sheets in
   `D\sheets\` with an index (sheet, file, slides, one line per curve on what it shows, the rule it bears on), so the
   designer can open exactly the sheet a choice leans on. Nothing is installed by this.
   Slides to render (the others are text or algebra):
   - introduction (`ocw-2852-intro.pdf`): 20, 22 to 29.
   - transfer lines: 7, 20, 22, 23, 38, 39, 60, 99 to 119, 159 to 165.
   - long lines: 8, 20 to 30 (one or two are enough), 53 to 65, 68 to 73, 85.
   - quality and quantity: 6, 12 to 18, 22 to 25 (inspection layouts: the text shows only numbers), 34, 39, 40, 43,
     46, 49.
   - control: 6, 16, 22, 28, 60, 71, 80 to 88, 90 to 94, 96, 98 to 100, 106.
   - the two new files: every slide that carries a figure.
   - one book figure worth seeing: `iir-ch07-system.pdf`, figure 7.5 (the complete search system).
4. **Read the two new files** (text and sheets) and **the rest of Ulrich's chapter 6**: `D\text\R-ulrich.3.txt` from
   line 1 to the heading "SEVEN Aesthetics in Design" (chapter 6 starts at `R-ulrich.2.txt` line 52, already read
   to "Types of modular architectures").
5. **Update the notes file.** Check P24, P25, P26, P28, P29, P31, P32 against the graphs: confirm, correct or leave
   marked; take "graphs not seen" out of section 1 only for what was seen. New rules from the two files (number on
   from P65) and from the rest of chapter 6 (extend P64 or add). Then table 1.1, section 1.4 (what is still
   missing) and the manifest. Change a part of section 3 only if a new rule changes it, and say which.
6. **Write the state** (`DESIGN-LEARN-STATE.md`: done, remaining) and stop. Open no field file. Choose no
   architecture: that is the design session's work, under section 3. Do not commit unless the owner says so.

## 2. Budget and traps, as measured (so the same tokens are not spent twice)

- Start-up is about 160 K (the fixed part alone about 100 K). The line is computed from growth per call: large reads
  pulled it from about 900 K down to 610 K. Plan for a line near 600 K.
- Every call re-reads the whole window. About a third of the old session's tokens went on some 25 small calls that
  probed addresses one at a time. Put probing into one script per round; batch reads; write notes in the same
  message as the next reads.
- One tool round takes in about 100 K tokens; one Read returns at most 25 K and says "PARTIAL view" when it cuts:
  plan the offsets. Slide text costs about one token per 1.8 characters, prose about one per 4.
- Text that cost tokens and taught nothing, to skip if a deck is opened again: the algebra slides (transfer lines 43
  to 95 and 120 to 158; long lines 13 to 50; control 6 to 19, 35 to 67, 72 to 79); the exercises, glossary and index
  at the end of the fault-tolerance chapter (`R-pcsd.3.txt` from line 27); exercises at chapter ends.
- Reading files: `D\text\R*.txt` (long lines, page marks `[pN]`). The small script that made them is my own, at
  `C:\Users\User\AppData\Local\Temp\claude\29140a92c6ee6732\ae6b640c-7b91-4fff-8a66-428765dfce01\scratchpad\prep.mjs`
  (may be cleaned away; it only joins `pdftotext` lines into lines of 1,700 characters and cuts parts of 60 to 75 K
  characters; slides from `pdftotext -layout`, prose from plain `pdftotext`).
- Hosts: `ocw.mit.edu`, `web.archive.org` (raw copy: `https://web.archive.org/web/<stamp>id_/<address>`; ask
  `https://archive.org/wayback/available?url=<address>` for the stamp) and `plato.sydney.edu.au` answer at once.
  Stanford and Caltech hosts time out from this PC. MIT DSpace shows a firewall page, the RAMESES site a bot check:
  not got round.

## 3. Read by the old session but not made into a rule (so it is not lost; open the place if a choice leans on it)

- Feedback Systems 2.6: a reinforcing loop with a limit gives a switch that remembers (hysteresis); 1.5: a system
  may be built unstable on purpose for quick response if a loop holds it (the first aircraft).
- Statistical Learning 16.2.2, "bet on sparsity": "Use a procedure that does well in sparse problems, since no
  procedure does well in dense problems." 16.2.3: a model built in small corrective steps over-fits late; stop by a
  held-out check. 16.1: redundant codes for the classes gained mostly by averaging, and random codes did as well as
  designed ones.
- Fault tolerance 8.4.4: dividing a load over N + 1 like units lets one fail at full service; the spare must exceed
  the largest unit. 8.5.3: four classes of how long a result must last. 8.2.1: a quoted lifetime is often a proxy
  measured another way; "any single measure should always be suspect".
- Control notes 101 to 105: the dispatch rules one by one and what each ignores. 95: three views of one decision
  (by surplus, by time, by tokens). 79: the hedge level sets the share of time spent behind to the ratio of the two
  costs, as in the newsvendor problem.
- Quality notes 28 to 32: the three-state stage (working well, working badly, down) and its yield; 35 to 36, 50:
  how the delay to detection is solved for by iteration.
- Long-line notes 71 to 73: the same total room as eight small buffers or two large ones: eight is usually faster,
  and it hardly matters when buffers are very small.
- Ulrich chapter 5: who designs (the user, an expert, an institution) is settled by the cost of defining the
  problem and of judging alternatives; where alternatives are cheap to make and test, trying beats expertise;
  templates and grammars bound a search and also bound what can be found.
- Realist synthesis, tables 1 to 5: quality standards for each step of a synthesis, usable as a check on the chart
  of M2. Analogy article 5.1: a result measured on a stand-in system is evidence about the target only with an
  exact shared model and further assumptions.
- Sterman, pages 14 to 15: a model must hold at extreme values and conserve what is conserved.

## 4. The same thing said by different sources (the old session's own reading, not from a source; pointers, not conclusions)

- Copies of one design fail alike (fault tolerance 8.4.3, 8.5.1) and averaging gains nothing from members whose
  errors are alike (Statistical Learning 15.2): P45 and P61 are one statement. For sessions of one model this is the
  first thing to pass through A23.
- Time between a stage going bad and a check noticing: quality notes (P28), fault tolerance "latency" (P41),
  Sterman's delay in a correcting loop (P52), the control text's unmodelled lag (P58).
- A plan made ahead plus a correction afterwards: feedforward with feedback (P56), work done before the run with a
  fallback in it (P36, P37), the hedge computed ahead and the token rule in the run (P31, P32).
- "Yield is a property of the system" (P28) and "judge the pipeline end to end" (P7).
- Tensions, and how they were settled: holding judgment (A1) against starting from a rough theory (A19): frame the
  problem, hold the solution (section 3, M1). One constraint (the introductory page) against the course notes:
  P21 rewritten. Build-and-try (Ulrich) against the owner's hypothesis before any run: Ulrich himself limits
  build-and-try to problems without theory; the owner's rule decides. The course's own verdict that control rules
  "are not derived from first principles ... they are tested and compared": so the hypothesis says which parts are
  reasoned (the regime, the direction of each effect) and which must be measured (every size).

## 5. State of things

Nothing committed. No journal record was added. Changed in the repository: the notes file; this file and
`DESIGN-LEARN-STATE.md`. Outside it: `research-runs\kit-arch-2026-12-01\D\` (`raw\`, `text\`, `MANIFEST.md` with
placeholders in its "read" column until pending write 11 is applied; `raw2tmp\` holds probe pages, not texts).
The old session ended at about 12 M tokens, its limit.
