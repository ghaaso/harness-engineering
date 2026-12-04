# lib2-r4: lookup (R4 of library round 2): M08, M10 (list and lookup's mark), M06 (lookup's part)

Done in the shared checkout on `bilal/build`, Sonnet, 2026-12-04 after the 13:50 UTC reset. Files owned and changed:
`library/lookup.sh`, `library/reader-prefixes.txt` (new), `library/tests/lookup.test.mjs` (new). Nothing else touched.

## What changed and why

**M08, a word shaped like an id that matches no id (`library/lookup.sh`).** A single word of digits, or letters, a
hyphen and digits, is still looked up as an id first. When no record has that id it falls through to the word search
instead of answering "not recorded: no record with id". `2698`, `C-006`, `FM-06`, `U-01`, `gpt-5` and `429` now find
their records (`lc4-0101` for C-006, `lc5-0404` for U-01); `869` is in no record and says so with the honest wording
("no record holds"), not "no record with id".

**M08, folding.** The query's words and the records' text are folded the same way before matching: lower case, a run of
hyphens, underscores, plus signs and blanks is one space. `first-page`, `"first page"`, `first+page` and `First_Page`
are one word and find the same 17 records; `B+ tree`, `b-tree` and `b tree` find the same 26 + 76. A word with a
separator in it is one phrase, so it must stand as written in the record (spelling aside). Unquoted words typed apart
(`first page`) are still separate words, both anywhere in the record (29 + 10): that is the old, documented meaning,
and it is a superset of the phrase. Underscore is folded too, beyond the audit's three, because file names use it.

**M08, order.** Within a group: words held (more first, as before); then words found as whole words, not inside another
word; then words found as whole words in the handles; then rulings before other kinds; then the newest date. Matching
inside a word still counts as a hit (the audit asks for an order, not for exclusion), it is only ranked below. The
documents get the same two tiers (whole word in the path, heading or file name above inside a word).

**M10, `library/reader-prefixes.txt`.** The four patterns of the state file, one extended regular expression a line:
`x[0-9]+`, `lc[0-9]+`, `lb[0-9]+`, `ld[0-9]+`, matched against the whole prefix of an id (the part before `-NNNN`);
`#` comments and blank lines ignored. Lookup reads it and keeps no list of its own. A record of these prefixes is
printed with `[read from a document]` at the start of its claim (so a cut line keeps it), in the second group, which is
now called "records read from documents (marked)" and holds `x`, `lc`, `lb` and `ld` records, never the first group.
If the file is missing, lookup says so on stderr and marks nothing. The id lookup (`lookup.sh lc2-0001`) marks the same.

**M06, closed tasks.** A record of kind `open` whose id stands in the `closes` list of a current record (one not named in
another's `supersedes`) is printed `[CLOSED by <id>]` at the start of its claim, in the word search and in the id
lookup. A closing record that is superseded closes nothing; a `closes` that names a record of another kind marks
nothing. Lookup reads the field as `"closes":[...]` in the compact JSON the tool writes; ids are matched as
`[A-Za-z0-9]+-[0-9]+`. Nothing in the journal carries the field yet (R3 adds it), so on the real journal the mark
does not show until then; the fixture test shows it.

**Speed.** The first version with folding took 0.92 s a query against 0.55 s before. A cheap test ahead of the folding
(the longest separator-free piece of a word must occur in the raw lower-cased line, which any match requires) brings it
back to 0.55 to 0.65 s for `session tool`, `mac`, `kit`, `gpt-5` and `first-page`. Lookup still runs without Node
(the catalogue builder stays optional).

## Commits

`e3f036c0` on `bilal/build` (the three files above and this hand-back); a second commit adds this section. Author
Muhammad Bilal; the trailer names Claude Sonnet 5.5, the model that wrote it, not the Opus line of the shared brief.
Not pushed.

## Checks and results

| Check | Result |
|---|---|
| `node --test library/tests/lookup.test.mjs` (12 tests: the audit's M08 words in a fixture and in the real journal, folding, ranking, reader marks, no-file case, closed task, recall) | 12 of 12 pass |
| The same file against the old `lookup.sh` (does it fail where it should?) | 9 of 12 fail (the three that pass do not test lookup's new behaviour: the prefix file's content, recall test 5, no Node) |
| `node library/tests/recall-test-5.mjs` | 9 of 10, as before: Q7 now passes (line 8), Q1 now fails (see Notes for R8) |
| `bash library/lookup.sh proof of concept` | `lc2-0001 \| ruling \| owner \| [read from a document] The owner ruled on 2026-11-24 ...`, after the top session's records |
| Spot checks: `-f`, `-a`, `-n`, `0103`, `r57-0533`, a word nowhere, `+` | as before, no error |

Not tested: the closed-task mark on the real journal (no record has `closes` yet); `-a` mode ranking beyond the one
spot check; a journal of 10 times the size.

## Counted tokens

4.90 M at the last count, after the commits (`node research-tree/build/library-fix/count-tokens.mjs lib2-r4`, my transcript `6d7526d2`) against the limit of 8 M
(expected about 6 M). No helper was started.

## README notes (R9 applies them; `library/README.md` is R9's)

- Line 24 and line 54 to 55 ("The order is newest first by the record's `date`, in three groups: ... the extractor
  records (`x`), then documents. The default limit is 15, 5 and 8"): the order inside a group is now words held, whole
  words, handles, rulings, date; the second group is "records read from documents", every record whose id prefix
  matches a pattern of `library/reader-prefixes.txt` (`x`, `lc`, `lb`, `ld`), each printed with `[read from a document]`;
  limits unchanged (15, 5, 8).
- Lines 48 to 52 (how to look a record up): a word of digits or letters, a hyphen and digits that is not an id is
  searched as a word; a word with a hyphen, underscore, plus sign or space is one phrase and the spelling does not matter
  (`first-page` = `"first page"` = `first+page`); words typed apart are separate words.
- Line 242 ("Lookup ranks by date alone, so for a broad query an older owner's ruling can fall below the limit of 15"):
  no longer true; rulings rank above other kinds within the same match quality, the newest date last of the keys.
- The r57-0130 caution ("read the place it cites before a decision rests on it") covers every id of the reader
  prefixes, not only `x`; lookup's mark says so on each line. Line 162, 228: the "extractor records" are one part of them.
- Open tasks: lookup prints `[CLOSED by <id>]` for an open task a current record names in `closes` (once R3's form is in).

## Notes for others

- **R3 (journal tool):** lookup reads the closing field as the compact JSON `"closes":["id","id"]`, so the tool must
  write it without a space after the colon (as every field is written now) and with ids of the form `prefix-number`.
  A task is closed only while the closing record is current: a superseded closing record reopens it by design.
- **R6 (board), R7 (coverage, footprint check):** `tools/board.mjs`, `tools/library-coverage.mjs`,
  `tools/footprint-check.mjs` each keep their own `x<digits>` test today. Read `library/reader-prefixes.txt` instead:
  keep the lines that are not blank and do not start with `#`, trim them, and test
  `new RegExp('^(' + patterns.join('|') + ')$')` against the id's prefix (the part before the last `-`). Missing file: no reader prefixes.
- **R8 (measure and blind test):**
  1. The second group ("records read from documents") is capped at 5, as it was when it held only `x` records; it now also
     holds the `lc`, `lb` and `ld` records, which are the library's main content on recent work (`mac`: 99 of them against
     63 of the top session's). Recall Q1 (`kit v2 architecture`) fails now because `lc2-0407` and `lc2-0700` tie with
     five `lc3` records on every key (all seven are dated 2026-12-02 and hold all three words as whole words in their
     handles; none is a ruling), so the last key, the position in the journal with later files first, puts them 6th and 7th
     of that group, behind the cap of 5. Raising that cap to 8 would show them (lines 11 and 12 of the output, so
     still outside the first ten). A finer key between kind and date (for example how many of a record's handles hold a
     word) would change this, but nothing in the audit asks for it and one question is no basis for it. The cap is a
     parameter to compute from a blind test, not from this one question; I left it.
  2. `library/tests/lookup.test.mjs` is the lookup's test file; `recall-test-5.mjs` is unchanged.

## What is left

- Nothing of the three tasks is unfinished. Open for the top session: the group-2 cap above; the README notes; the
  closed-task mark shows on real records only after R3's pass writes `closes`.

done
