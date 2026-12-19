# Design session D: state at its window line (Fable, session cd5fd52a; 1 December 2026)

**STOPPED: window line. A fresh session is needed.** The window ceiling refused a call at 614 K against this
session's line of 609 K. Only this file could still be written. The line was reached after the learning material
alone: this session's own estimate of its window (about 330 K) was wrong by nearly half, because the texts took far
more room than their character counts suggested (the CIA book alone about 100 K tokens; three NASA pages each carried
about 350 lines of site menu). Nothing is committed.

Briefs: `research-tree/build/briefs/KIT-ARCH-COMMON.md`, `KIT-ARCH-DESIGN.md` (its last three sections govern: the
owner's correction on method, and his bar for the learning material).

## Delivered

- `docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md`: the learning bank (13 sources, each with what it is,
  its level and how much was read), the plain statement that the bank is **not yet enough** for pipeline engineering,
  and what was learned as 38 rules, each with its place (P1 to P23 on engineering a pipeline, A1 to A15 on analysing
  and choosing from mixed-field information).
- The texts: `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\D\` (`raw\` as fetched, `text\` as
  read). **`MANIFEST.md` is not written** (refused at the line); its content is the table at the end of this file.

## Not delivered

The hypothesis, the diagram, the working method (notes file, section 3, is a stub), the ledger of the fields.
**No field file was opened. Nothing was chosen.** (The owner's order: learning before any field file; no going on
from a thin bank.)

## Also read by this session (a successor must read them itself; the hypothesis gate checks its own transcript)

The board; both briefs; the owner's words in `KIT-SPEED-STATE.md`; `RESEARCH-METHOD-RULES-2026-11-25.md`;
`WHY-RESEARCH-FAILED-2026-11-25.md`; `MECHANISMS-NEURAL.md` and `MECHANISMS-DATA.md` in full; `MEASUREMENTS.md`
whole; `start/ceiling.txt`.

## Waiting on the owner: a yes to download the rest of the learning bank

A fetch of these was stopped while it ran, and the next was refused by the app's automatic permission check; it was
not retried or worked around. His yes has to be his own, in the session that fetches (a relayed message is not his
word there). Public teaching texts, single files, nothing run or installed; sizes are estimates until fetched.

| text | from | about | why |
|---|---|---|---|
| Manufacturing Systems Analysis (graduate) lecture notes: transfer lines, long lines, quality and quantity, control, introduction | MIT OpenCourseWare, course 2.852 (the index page is already in `raw\ocw-2852-notes.html`) | 5 MB | line design: bottleneck, buffers, variability, where inspection goes; rule P21 rests on an introductory page only |
| Principles of Computer System Design, ch. 8 "Fault tolerance" | MIT OpenCourseWare (the textbook's open part, RES.6-004) | 1 MB | containing a fault in its stage, as a discipline |
| Introduction to Information Retrieval, ch. 7 | Stanford NLP group, the authors' copy (`IR-book/pdf/07system.pdf`; two attempts failed to connect) | 0.3 MB | a cheap broad stage in front of a precise costly one |
| Feedback Systems (Åström and Murray), ch. 1 and 2 | the authors' open copy (fbsbook.org) | 10 MB | feedback and feedforward; rule P22 rests on an essay only |
| The Elements of Statistical Learning, sections on combining models (8.7, 8.8, 10.1 to 10.3, 15.4, 16) | the authors' open copy | 13 MB | when stages that correct each other gain, and when their errors are too alike to gain |
| System dynamics, teaching paper (Sterman) | MIT DSpace | 0.5 MB | stocks, flows, delays |
| "Analogy and Analogical Reasoning" | Stanford Encyclopedia of Philosophy (the main address failed to connect; a mirror exists) | 0.3 MB | when an idea from the cell or the plant may be carried over; rule A6 and A15 rest on thin sources |
| Realist synthesis training materials | the RAMESES project | 1 MB | a synthesis method built on mechanisms, not results |
| Design: Creation of Artifacts in Society (Ulrich) | the author's open copy | 5 MB | building concepts function by function |

About 36 MB. Not reachable in the open (said, not worked around): Hopp and Spearman, Factory Physics; Menken and
Keestra, and Repko, on interdisciplinary research; Pahl and Beitz, Engineering Design.

## For the successor

1. **Window arithmetic, measured here.** Start-up reads (board, briefs, state file, method rules) about 100 K. The
   two learning files and the measurements about 60 K. The learning texts read here about 330 K. The five field
   files are 347 KB, about 100 K tokens; their kept teaching texts are 137 MB on disk and cannot all be read. So
   one window at a 609 K line does **not** hold: this bank re-read, plus the nine texts above, plus five fields and
   their texts. Read the notes file's rules in place of re-reading this bank; re-open a source only where a choice
   leans on it (the places are given per rule).
2. **Reading tips.** Use `text\heuer-pia.l.txt` (chapter line numbers: 783, 1041, 1413, 1997, 2791, 3296, 4056, 4357,
   4971, 5078, 5561, 6417, 6974, 7439) and `text\cia-tradecraft-primer.w.txt`; a Read returns at most about 25 K
   tokens, about 1,300 lines of the book; about 100 K tokens of reads fit in one message. In the three NASA text
   files the content starts at line 353. PDFs: `pdftotext -layout`; pages: `..\tools-E\h2t.mjs`.
3. **Write `D\MANIFEST.md` first** from the table below.
4. **The working method is yours to fix from the rules.** What this session had reached, as a proposal only, each
   part with its rule: (a) take in all five field files before forming a view, no architecture sketched while
   reading (A1, A5); (b) chart while reading into one matrix with columns fixed beforehand in terms of a job (the
   function served; the mechanism restated without the field's words; what it must know and when; how it fails;
   what covers that; which assumption fails for sessions; how it is known) (A3, A11, A12, A15, A6); (c) state the
   kit's functions before any architecture (A12); (d) at least three architectures of different kinds, from theory,
   from the counted facts and from the fields (A5, A13); (e) criteria fixed before scoring, mandatory ones first
   (A14); (f) the matrix of architectures against evidence, ranked by the evidence against, the few carrying items
   re-opened at their source (A7, A9); (g) the assumptions the choice needs and a "suppose it failed" pass, written
   into the "Refuted if" paragraphs (A8, A10); (h) the chosen pipeline checked against P1 to P23.
5. Then the brief: limits of the problem against limits of an architecture; the hypothesis in the gate's form
   (`node tools/check-hypothesis.mjs`); the diagram file with a rendered picture. The notes file is named without
   "-HYPOTHESIS-" so the gate's form check does not apply to it.

## Tokens

About 28 calls; the last ones each re-read a window of about 0.6 M. Roughly 10 M of the 48 M limit (to be counted
from the transcript, once per message id).

## Manifest content (to be written to `D\MANIFEST.md`; bytes from the folder listing)

| file in `raw\` | bytes | source | read |
|---|---|---|---|
| sre-workbook-ch13.html | 137,636 | https://sre.google/workbook/data-processing/ | whole |
| sre-book-ch25.html | 69,321 | https://sre.google/sre-book/data-processing-pipelines/ | whole |
| aosa-llvm.html | 48,699 | https://aosabook.org/en/v1/llvm.html | whole |
| rules-of-ml.html | 153,536 | https://developers.google.com/machine-learning/guides/rules-of-ml | whole |
| erlang-sup.html | 68,982 | https://www.erlang.org/doc/system/sup_princ.html | whole |
| erlang-design.html | 42,765 | https://www.erlang.org/doc/system/design_principles.html | whole |
| meadows-leverage.html | 130,689 | https://donellameadows.org/archives/leverage-points-places-to-intervene-in-a-system/ | whole |
| toc-leanproduction.html | 150,028 | https://www.leanproduction.com/theory-of-constraints/ | whole (introductory) |
| toyota-tps.html | 27,296 | https://global.toyota/en/company/vision-and-philosophy/production-system/ | whole (introductory) |
| heuer-pia.pdf | 1,904,188 | https://www.cia.gov/resources/csi/static/Pyschology-of-Intelligence-Analysis.pdf | chapters 1 to 10 and 14 of 14 |
| cia-tradecraft-primer.pdf | 808,654 | https://www.cia.gov/resources/csi/static/Tradecraft-Primer-apr09.pdf | whole |
| nasa-se-4-3.html | 279,287 | https://www.nasa.gov/reference/4-3-logical-decomposition/ | the section whole |
| nasa-se-4-4.html | 308,791 | https://www.nasa.gov/reference/4-4-design-solution-definition/ | the section whole |
| nasa-se-6-8.html | 293,369 | https://www.nasa.gov/reference/6-8-decision-analysis/ | the section whole |
| gale-framework.html | 356,161 | https://bmcmedresmethodol.biomedcentral.com/articles/10.1186/1471-2288-13-117 | the article body whole |
| biomimicry-abstract.html, -biologize.html, -evaluate.html | 77,080; 71,530; 75,316 | https://toolbox.biomimicry.org/methods/ (abstract, biologize, evaluate) | whole |
| biomimicry-define.html, -emulate.html, -process.html | 71,358; 63,861; 57,830 | the same site (define, emulate, process) | not read |
| azure-pipes-filters.html, azure-bulkhead.html | 67,875; 59,102 | https://learn.microsoft.com/en-us/azure/architecture/patterns/ (pipes-and-filters, bulkhead) | not read |
| gregg-use.html | 34,405 | https://www.brendangregg.com/usemethod.html | not read |
| google-recsys-overview.html | 95,533 | https://developers.google.com/machine-learning/recommendation/overview/types | not read |
| ocw-2852-notes.html, ocw-transfer-lines.html, ocw-long-lines.html | 67,808; 66,459; 66,477 | https://ocw.mit.edu/courses/2-852-manufacturing-systems-analysis-spring-2010/ (index and two resource pages; the notes themselves are not fetched) | not the notes |
| ritchey-gma.pdf | 12,044 | https://www.swemorph.com/pdf/gma.pdf | an error page, not the paper; not used |
