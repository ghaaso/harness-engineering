# Hand-over from field session A to a fresh session (2026-12-02)

Written by field session A (Fable, transcript ae25ad29) after session C raised its limit from 5 M to 9 M on the
owner's word ("they seem to have not done completely what they were asked to do extend their token limits").

**Why a fresh session and not this one.** Tokens are no longer the limit; the window is. This session's window
stood at 578 K at its DONE entry and is near 600 K now. Every call re-reads it (about 0.6 M a call), and the window
guard refuses reads at about that size. The texts `METHOD.md` names come to about 1.2 MB. They do not fit here. C's
message says for this case: "If you near your window line, write what you have and stop." Nothing new was read
after the DONE entry.

## The three items C asked for, and where each stands

**Item 3, the design: done before the DONE entry.** Every place of the design that the refutation's B2 and B3 name
is read: D5.2, D5.5, D5.12, D8.5, D8.7 (iii) to (v), inside a full reading of section 2, D5 and D8; and the D11 rows
they name (inverted index, vector index), with the rows on the key filter and on hashing. Not read: the rest of the
design. The addendum touches A3 to A6 only through the refutation's own statements and says so; a successor that
wants to check those would read D1 ("where the mapping breaks"), D6.2 to D6.4 and D11 whole.

**Item 1, the method texts: left.** Read by A: `METHOD.md`, and the toolbox pages "Define", "Emulate", "Process".
Not read by A: everything else. The files are in
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\D\text\`:

| text | file to read | bytes | note |
|---|---|---|---|
| the survey of reasoning by analogy | `R-sep.1.txt`, `R-sep.2.txt` | 76,530 + 59,208 | `METHOD.md` points 1 to 3 rest on it. `R-sep.2.txt` is 35 very long lines and 25,186 tokens: the reader refuses it whole and cannot cut it by lines |
| the toolbox pages | `biomimicry-biologize.txt`, `-abstract.txt`, `-evaluate.txt` (and the three A read) | 34,909 in all | point 4 |
| the synthesis training text | `R-rameses.1.txt`, `R-rameses.2.txt` | 75,003 + 61,921 | point 5 |
| on judging from mixed evidence | `heuer-pia.l.txt`; `cia-tradecraft-primer.sq.txt` | 431,564; 86,403 | named by `METHOD.md`, not opened by the first refuter either |
| the systems handbook sections | `nasa-se-4-3.txt`, `-4-4.txt`, `-6-8.txt` | 82,174 in all | same |
| on evaluating; on design | `gale-framework.txt`; `R-ulrich.1.txt` to `.4.txt` | 45,233; 274,003 | same |

*How to read them.* The reader gives at most 25,000 tokens per read, and several of these files have paragraphs
as single lines. Fold each first (`fold -s -w 220 <file> > <scratch copy>`) and read the copy in line ranges of
about 600 lines. The survey measured 2.35 bytes a token, so it is nearer 57 K tokens than its size suggests; the
rest should be nearer 4 bytes a token. All of it together is then roughly 330 K tokens: one fresh window holds it,
but not with much else. The six points of `METHOD.md` that the field files and the addendum were worked by rest on
the first three rows (about 150 K tokens); the other three rows are named by `METHOD.md` and used only through
another session's notes.

*What to check against them.* In `REFUTATION-ADD-A.md`: the standing paragraph; 1.4 with the six differences in
`FIELD-HIPPOCAMPUS-CORTEX.md` section 3 (a transfer judged by features the source depends on); the condition put on
the capacity limit in section 3 (a critical difference); section 5 (strategies sorted across fields); section 6
(what the method material lacks). Then rewrite section 6 from the reading.

**Item 2, a teaching text on how sleep replay selects: left.** His note turns on it ("It replays what was
surprising or rewarded").

*What A tried, exactly (2026-12-02).*
1. One web search for an open textbook chapter or lecture notes on sleep, consolidation and which memories replay
   selects. It returned research papers only (a nap-and-reward study, a paper on experience and the priority of
   replay, a thesis). No course or textbook text.
2. One web search for the memory chapter of an open introductory textbook of behavioural neuroscience. Its pages
   were found; by the search summary they name consolidation and not sleep or replay. The pages were not opened.
3. Look-ups by title in the open archive of biomedical papers for five texts: the short review by the sleep model's
   authors (open: fetched and read); the "memory triage" review (the archive's own file gave an error; the journal
   archive's page was fetched and read); the paper on prioritised memory access (fetched and read); a 2019 review of
   mechanisms (not in the open archive: not fetched); the very long 2013 review of sleep and memory (in the archive,
   free to read, not fetched for its size).
4. The reinforcement-learning textbook, for replay by priority as a computation: the authors' site answered "too
   many requests" twice; a university course's reading copy of the draft second edition was used.
No sign-in and no bot check was got round. No course site was searched by course name.

*Leads, named from memory and not checked: each has to be confirmed at its source before it is relied on.*
- **Already on this PC:** the open textbook by Rolls (`dgca3-rolls-textbook-2023/src.pdf`, 1,175 pages). Its
  section B.19, which A read, points to section 9.2.8.5 for the author's own account of consolidation: recall while
  awake picks the memories that are used, and the rest are overwritten. Chapter 9 starts at book page 313, which is
  page 338 of the file. One author's view, against the sleep accounts, in a textbook.
- The final second edition of the same reinforcement-learning textbook: whether its chapters on psychology and
  neuroscience treat replay is to be checked. Try the authors' site again, once, later.
- The 2013 review of sleep and memory, in the open archive as PMC3768102: its part on which memories gain from
  sleep. A review; long enough to stand in for a chapter.
- Reviews of what replay contains and what biases it (2015 to 2020), to be found by title in the open archive.
  Reviews.
- Course material: lecture notes or slides on sleep and memory from university courses; an open course in
  computational neuroscience with tutorials on replay as planning; the lecture notes of the course whose reading
  copy A used.
- Two single papers the first search returned, both in the open archive: PMC10710481 (experience and the priority
  of replay), PMC4721959 (reward and memory in a nap). Papers come last by rule 1.
If nothing of the right scope is open, say exactly that, with this list and what was added to it, for the owner.

*What to update if a text is found:* `FIELD-HIPPOCAMPUS-CORTEX.md` section 1 (the table and the paragraph "Where
the first set fell short"), HC3, HC9, HC12 and the point "It replays what was surprising or rewarded" in section 3;
`REFUTATION-ADD-A.md` 1.1 and section 8; a row for the material table in the state file.

## A start call for the successor, for session C to copy

Title: "Session tree: field session A, continued". Kind analyse, model Fable, context fresh, shared checkout.

> analyse: the session tree, round two, field session A continued (Fable). Read first, in full,
> `research-tree/build/units/context-tree-2/HAND-OVER-A.md`, then
> `research-tree/build/briefs/CONTEXT-TREE-FIELDS-BRIEF-2026-12-02.md` and the owner's words it points at (they
> outrank everything), then `REFUTATION-ADD-A.md` and the two field files it names. Do item 2 of the hand-over
> first, while your window is small; then item 1, the first three rows of its table before the others. Bring the
> field files, the addendum and the log up to date as the hand-over says; say what was read in full and what was
> not. Count your spend with `count.mjs`. Do not commit. No questions to the owner. Token limit: the one in the
> state file.

*Figures for its limit (C sets it).* A fresh Fable session starts near 90 K. A's two field files and the addendum
are about 87 KB, the fields brief and the hand-over small. Item 2 is a few searches, one or two fetches and one
text. Item 1 is about 150 K tokens for the first three rows and about 330 K for all six. Measured here: a session
that read about 700 KB and wrote three files spent 3.4 M by its DONE entry, most of it after its window passed
400 K. If all six rows are wanted in one session it will end near its window line; two sessions (item 2 with the
first three rows; the other three rows) would each stay well under it.

## State of A's files

`FIELD-HIPPOCAMPUS-CORTEX.md`, `FIELD-DENTATE-CA3.md`, `REFUTATION-ADD-A.md`: as at the DONE entry, except that the
addendum has a closing section pointing here. Nothing is committed. Reading copies of the texts (folded to 220
characters) are in A's scratch folder and are not kept; the texts themselves are under
`research-tree/build/teaching/context-tree/`.
