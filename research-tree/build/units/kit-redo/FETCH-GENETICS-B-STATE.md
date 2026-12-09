# Genetics reader B (8 December 2026): state

Kind analyse, Fable, effort high; limit 6.5 M. Its part: the genetics list of the second reading successor
(`FETCH-STATE.md`, "Not done: what the next successor does, in order", item 1), in that list's order, and nothing
else. It read the owner's words in `KIT-REDO-STATE.md`, the brief `KIT-REDO-FETCH.md`, the two sections of
`FETCH-STATE.md` it was pointed at and `FIELD-GENETICS.md` as it stood, then read each text itself. No helper,
no download, nothing installed or run, nothing committed, no branch switched. **No safety stop occurred.** The
plan's usage limit did not pause it.

## Done

Six texts read end to end (each to the first line of its reference list), six entries, each written as soon as
its text was read, appended to `FIELD-GENETICS.md` under the new heading "Entries of the genetics reader B":

- **B6** checkpoints of the cell cycle: all-of conditions per gate, the constant engine with a varying licence,
  armed in advance and released at once, positive feedback for a sharp release and the built-in shut-down
  (`libretexts-dalton-young-8-01-checkpoints`).
- **B7** response curves at the steady state and the circuits that respond and then return: feedback,
  incoherent feed-forward, three-state inactivation, with their equations and constants; the search of over
  16,000 three-part circuits (`libretexts-14-5-steady-state`).
- **B8** help with folding: holders and folders, the bind-and-release cycle, the cage and its four unsettled
  accounts, the law of binding strength with its sizes (`mdpi-2025-catalyzing-protein-folding`).
- **B9** the response to overload: halt production, raise helpers through a sensor the helpers hold down,
  tag and clear, organised recovery (`mdpi-2024-heat-shock-response`).
- **B10** what makes selection select: five mechanisms compared in one simulation; few tries per lifetime and
  a scarce judge that serves one at a time are strong and robust, competition for the resource is not
  (`arxiv-qbio-0611046-gc-selection`).
- **B11** proofreading as a driven cycle: the error against the drive is a basin between exp(-D) and
  exp(-2D); over-driving buys nothing and costs more (`arxiv-2111.01189-proofreading-energy-error`).
- A note at the end of `FIELD-GENETICS.md` saying which rows of its table "On disk and not read" are now
  served. The table itself and everything above the new heading are unchanged.
- `SOURCES-INDEX-GENETICS-B.md`: nine rows, the six read and the three not read.

## Not done: what the next reader does, in order

1. `courtot2018-dormant-origins`, lines 300 to 601 of `text.squeezed.txt` (the reference list starts at line
   602; about 28 KB). B1 covers lines 1 to 300 and names what the remainder holds: the active and passive
   mechanisms in full, the checkpoint's part, the link to disease. Write it as "B1, added".
2. The T4-lymphocyte page of the earlier round:
   `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\E\immune-kaiser-t4\text.txt` (99 lines,
   18 KB). It belongs with B3.
3. `arxiv-2305.05656-dna-storage-coverage` (1,860 lines, 102 KB). A search for a line starting "References"
   or "[1]" found none: locate the start of the reference list first. It belongs with B4; arithmetic only, by
   the round's safety line.

About 150 KB together: about 70 K of window by the measure below.

## Measured in this window

- These texts cost about 0.45 to 0.5 tokens a byte through the Read tool. The six texts (about 400 KB read,
  after leaving out navigation and reference lists) with the four start-up readings and six entries took the
  window to this reader's estimate of 225 to 235 K, where it stopped for the window-ceiling hook (263 to
  277 K). The estimate is a count from file sizes, not a reading of a meter.
- The two course pages begin with about 110 lines of site navigation and macro definitions (one line of 6 KB):
  start the read at the line "Learning Goals". A Read of more than 25 K tokens needs `allow_large`, and then
  returns only what fits the turn: the selection paper came in two parts.
- The Read tool reports the four papers' text files as not valid UTF-8 (Greek letters and special signs show as
  a replacement mark). In B11 the symbols were therefore named in words (D for the binding-energy difference).
- Entries were written to a scratch file and appended with `cat >>`, one per message, so the field file was
  never more than one entry behind.

## Limits of what was written

- B9: many lines of the review are double-printed in the text layer; nothing is taken from a line that could
  not be read in full, except the yeast figure (10 to 15-fold), which is marked. Its two tables came through
  with columns mixed and are not used beyond what the running text confirms. The review does not state the
  titration loop in one place; the entry gives the two halves at their lines and says so.
- B10: every result is of a model; its table of parameters came through mixed, so sizes are from the running
  text. The formula 1 - (1 - p)^n in item 5 is this reader's statement of the paper's argument, marked so.
- B11: two columns interleaved; equations rejoined by reading and given in words; the two decimals in item 8
  are this reader's arithmetic, marked so.
- B6 and B7 are undergraduate pages with few sizes. B7's page says its learning goals and summary were written
  by a language model; the entry rests on the body.
- Figures are each source's own under its own conditions; none was checked against another source.
- Nothing is carried over to software in any entry. No laboratory procedure is recorded: B6 leaves out the
  page's section on two experimental techniques and says so.
- Files written by this reader: the new sections of `FIELD-GENETICS.md` (from the heading "Entries of the
  genetics reader B" to the end), `SOURCES-INDEX-GENETICS-B.md`, this file. `SOURCES-INDEX.md`,
  `FETCH-STATE.md` and `KIT-REDO-STATE.md` were not written.

Done by the genetics reader B: six texts of nine read whole, six entries (B6 to B11) and nine index rows; not
done: the remainder of the dormant-origins review, the T4 page and the storage-coverage paper, as listed under
"Not done" above; a further reader is needed for those three.
