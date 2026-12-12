# Hand-over from field session C (session c5c86ffa, Fable, 2026-12-02): what is still owed, for a fresh session

**State in one paragraph.** The two fields (chromatin, immune repertoire) are read in full and their files are
written; the addendum is written. After that the limit was raised to 9 M with three parts to finish. **None of the
three could be done in this session:** the window hook read 652 K against this session's line of 588 K and refuses
every call except writes to state and unit files. So nothing new was read after the raise. This file says exactly
what a fresh session has to do. Nothing is committed. Nothing was built, run or measured.

## 1. What is owed, in order of what it would change

**A. Check the addendum against the design itself** (small: about 20 KB of the design).
`REFUTATION-ADD-C.md` speaks of the design ("H", `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md`)
from single lines found by a search, and from the refutation's account. Open H at: D1 (lines 226 to 338: the keys,
break 8, "Refuted if"); D3 points 1 to 3 (about lines 600 to 616) and its "Refuted if" (2); D4 point 5 (749 to
753) and D4 whole for the reverse case; D5 points 2, 4, 5, 9, 10, 12 (478 to 516); D6 points 2 and 4 (inside 803
to 912); D8 point 7 (1034 to 1045); D11 (1137 to 1285), the rows on the ghost list, the entry's form, filters,
hashing, the vector index. Then check these statements of the addendum, each of which I could not verify:

| addendum | statement about H | what I had | check |
|---|---|---|---|
| 3.2 | H's test finds a border that parts what belongs together and has none for what was wrongly joined | two lines of D4 point 5 | D4 and D3 whole |
| 3.4 | a pointer is opened one item at a time, with no opening of the neighbourhood first | the refutation's quotation; one line of D3 point 3, which says a new session gets the pointers "for its own range only (localisation)". **That line may contradict my statement**: loading by range is a neighbourhood-first of a kind | D3 point 3, D5 points 4 and 5 |
| 3.5 | H places a border from the reads of one job | the refutation (A9, B5) | D3 points 1 and 2; D8 point 7 (v): are reads kept across jobs? |
| 3.8 | the key order is fixed before use and only the cuts follow use | the refutation (A9); corrected once already | D1, D3 point 1 |
| 4.1 | carrying is chosen by the plan and by frequency; the chance of need comes from past hits | lines of D5 points 2 and 9 | D5 points 2, 9, 10 |
| 4.3 | "read at least twice" has no reset and no brake against many weak items | lines of D5 point 2 | D5 point 2 whole |
| 4.5 | an unneeded carry is priced in expectation; no rule acts on a particular carried item that went unused | one line of D5 point 9 and the refutation's formula | D5 points 9 and 10 |
| 4.6 | nothing puts what a note must never contradict at the place where an entry is written | not opened | D6 point 2, D5 point 12 |

**B. The method texts I did not read.** `METHOD.md` names eight; I read three whole (the survey of analogy, the six
practitioner pages, the synthesis training text). Not read, in
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\D\text\`: `heuer-pia.l.txt` (431 KB),
`cia-tradecraft-primer.sq.txt` (86 KB), `nasa-se-4-3.txt`, `nasa-se-4-4.txt`, `nasa-se-6-8.txt` (82 KB together),
`gale-framework.txt` (45 KB), `ulrich-design-2012.sq.txt` (273 KB): about 920 KB. What to check with them: the
rules `METHOD.md` marks "notes A-number", and section 6 of the addendum, which says the material is short on (a) a
rule for weighing several sources that disagree and (b) the review of a finished design. I said that without these
five texts; the first on the list is about weighing competing explanations and may supply (a).
*Size, measured in this session:* text read through the file tool cost one token per 2.3 to 2.9 characters (567 KB
took the window from 175 K to 417 K). So 920 KB is 320 K to 400 K tokens. A fresh Fable session starts near 125 K
and its line was 588 K here: these five texts fill one fresh session and leave room for little else. Part A and
part C belong in a different fresh session from part B.

**C. Sources still thin or missing; other routes not yet tried.** Stopped at a bot check on the NCBI Bookshelf and
listed for the owner: Alberts' cell-biology textbook (chapters 4 and 24), Janeway's Immunobiology, Frank's book on
immunology and the evolution of infectious disease. **Leads from my own prior knowledge, none checked, addresses to
be confirmed by a search on public titles:**
- for the contact map as a measurement: an open online book from the Bioconductor project on the analysis of such
  maps (its opening chapters on principles and data structures); course material on MIT OpenCourseWare;
- for open against closed: the OpenStax biology textbook, section 16.3, on epigenetic regulation in eukaryotes;
- for the adaptive response at textbook level: the OpenStax microbiology textbook, chapter 18, and its anatomy and
  physiology textbook, chapter 21; the short teaching pages of the British Society for Immunology;
- for immunodominance: nothing open found so far; one search returned research papers only.
Rules as before: teaching material first; each file in its own new folder under
`research-tree/build/teaching/context-tree/`; never get round a sign-in or a bot check; organising principles only.

**D. Two rows for the material table in `research-tree/build/CONTEXT-TREE-ROUND2-STATE.md`.** My edit failed twice
(the row it was anchored on had been changed by another session). To be placed as the last rows of that table:

| chromatin, added by field session C (`chromatin-kellis-19-*`, `chromatin-kellis-22-*`, `chromatin-bergtrom-ch12-*`, `chromatin-hardison-ch20`) | lecture notes of a university course in computational biology (Kellis and others, bio.libretexts.org): chapter 19 "Epigenomics / chromatin states", pages 19.1, 19.2, 19.5, 19.6, 19.8, and chapter 22 "Chromatin interactions", pages 22.1 to 22.8; Bergtrom's textbook, pages 12.1, 12.4, 12.5; the outline page of Hardison's course chapter 20. Also `chromatin-szabo-2019/text-full.txt`, a re-extraction of a text already listed (the helper's `text.txt` had lost about half of it) | text 41 KB + 32 KB + 33 KB + 4 KB (17 pages of about 140 KB each) | course and textbook level for the two thin items: the contact map as a measurement (chapter 22) and open against closed with the change between them (chapter 19, Bergtrom 12, Hardison). Still short: no full chapter of a standard textbook (bot check, for the owner); pages 19.3 and 19.4 not fetched (laboratory methods) |
| immune repertoire, added by field session C (`immune-oas-review-pmc8546681`) | Brown and Essigmann 2021, "Original antigenic sin: the downside of immunological memory" (pmc.ncbi.nlm.nih.gov/articles/PMC8546681). Also read from the tutorial's PDF already on disk: its sections III.C, VI.D, VI.E, VIII.D, IX, X; and `immune-gc-compartments/text-full.txt`, a re-extraction (the helper's `text.txt` had lost two thirds) | text 20 KB (page 151 KB); 41 KB more of the tutorial; 21.5 KB re-extracted | original antigenic sin is the field's own counterexample to his "rewrites only on the keys that keep getting hit". An opinion article, not teaching material by itself. Still short: immunodominance not covered; no standard textbook chapter on tolerance, the germinal centre or memory (bot check, for the owner) |

**E. The count.** The counter could not be run (the hook refuses it). Run
`node research-tree/build/units/context-tree-2/count.mjs` on
`C:\Users\User\.claude\projects\C--Users-User-Documents-projects-harness-engineering\c5c86ffa-fb70-4ceb-b58a-3ced1f170ef2.jsonl`
and put the figure in the state file's log.

## 2. What a successor needs, and does not need

Needs: the fields brief and his words; `FIELD-CHROMATIN.md`, `FIELD-IMMUNE.md`, `REFUTATION-ADD-C.md`; for part A
the design at the lines above and `REFUTATION.md` B5, B6, A9; for part B `METHOD.md` and the five texts. Does not
need: the field texts again, unless part C brings new ones.

## 3. Practical notes

- The file tool reads at most 25,000 tokens a call and cuts lines over 2,000 characters. Fold long lines to 900
  characters and cut a text into parts of 44,000 characters; several parts can be read in one message.
- The helper's extraction tool, XML mode (`teaching/context-tree/_tools-C/strip.mjs`), drops the start of every
  paragraph. Two texts were re-extracted by me (`text-full.txt` beside each). Texts of the other fields taken
  through that mode are unchecked.
- A call past the line costs the whole window and is refused: stop reading well before 588 K.

## 4. Spend

2,178,605 tokens counted at the thirteenth message. Since then eight more calls at windows between about 610 K and
660 K (the hook's reading of 652 K is the one measured point): about 7.3 M by estimate at the end of this turn,
against the limit of 9 M. My earlier figure in the state file ("about 5.0 M" at the first DONE) was an estimate of
the same kind. To be recounted (part E).
