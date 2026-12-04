# Library fix, session C (L05 and L06): hand-back

Session C (Sonnet). Files: `library/lookup.sh` (rewritten), `tools/doc-catalogue.mjs` (new). Nothing else touched; `library/README.md` is G's.

## What changed

**`library/lookup.sh` (L05)**
- Newest first: records are ordered by their `date` field (the day the record became true), then by their place in the journal. The records of the top session come first, the extractor records (`x`) after them, as before.
- Claim and handles are what a word is matched in. `-a` matches in every field of the line (evidence paths, quotes, notes).
- A default limit: 15 records of the top session, 5 extractor records, 8 documents. A group that is cut ends with a line `... N more <group> not shown (narrow the words, or give -n 0)`; the first line says what was shown (`shown 15+5+8`). `-n N` sets the limit (the extractor and document limits are the smaller of N and 5 or 8); `-n 0` shows everything.
- Why 15, 5 and 8 (measured, not asked): the mean claim is 420 bytes for the top session's records and 155 for the extractor's, so 15 + 5 + 8 lines are about 12 KB (about 3 K tokens) against 65 KB (about 16 K tokens) before; 15 covers the audit's "answer within the first ten lines" with a margin for ranking noise; the extractor and document limits are small because their records are short and many.
- The README's contract kept: an id (`r57-0103`, or only `0103`; the pattern is `<prefix>-<digits>` with any number of digits, so four or more digits are accepted), a quoted phrase as one word, all words else any one word (the records with most words first; the first line says so), `-f` for the whole line, `not recorded` and exit 1 when nothing holds the words. The "one write" ending is kept, so `| head` is quiet.
- A superseded record is still left out of word searches (as before); "only superseded records hold" is still said.

**`tools/doc-catalogue.mjs` (L06), new**
- `node tools/doc-catalogue.mjs` writes `.harness/library-catalogue.tsv`: path, date, role, heading, words for every markdown file git knows (tracked, or untracked and not ignored), 2,293 files in 0.9 to 2.2 s. Left out: `recovered/`, `.claude/skills/`, `.claude/agents/`, `case-studies/`, `.harness/`, `node_modules/`.
- date: the day of the last git commit of the file; the modified day for a file changed in the working tree or untracked. role: `state` for `*-STATE.md`, `entry` for START-HERE, README, `*-CURRENT.md`. heading: the first `# ` title, else the first line. words: the path with separators turned into spaces (so `context tree` finds `CONTEXT-TREE-STATE.md`) and the first lines of the body, cut at 240 characters.
- The file is a generated cache, kept under `.harness/` (untracked, the local run-state folder); it is not committed. `lookup.sh` builds it when it is missing and rebuilds it when it is older than 5 minutes (`--refresh` rebuilds at once); with no Node it says "documents not searched" and the records are still found.
- `lookup.sh` searches the catalogue with the same words after the records and prints each hit as `document, not a record | date | path | heading`. Order: words found in the path or heading (twice each), words in the file's own name (once), one more for a state or entry file, then newest. Documents follow the same all-words-else-any-word rule as records, on their own.

## Check output

L05, output size of the audit's query `bash library/lookup.sh session tool`:

| | records | lines | bytes |
|---|---|---|---|
| before | 111 | 111 | 65,062 (about 16 K tokens) |
| after (records and documents) | 15 + 5 shown of 78 + 23 (+ 8 documents of 70) | 32 | 12,404 (about 3 K tokens) |

The newest records come first (`r58-0089`, `r58-0088`, `r58-0087`, ...); checked over all 1,100 current top-session records with `-f -n 0`: 0 steps out of date order. The recall test (ten questions, first ten lines) is for G after L01.

L06, looking up each stream's name lists its state file (line of the output; the output has up to 8 documents):

| Lookup | State file listed | Output line |
|---|---|---|
| `kit speed` | `research-tree/build/KIT-SPEED-STATE.md` (and `KIT-SPEED-MEASURE-STATE.md` next) | 5 of 13 |
| `context tree` | `research-tree/build/CONTEXT-TREE-STATE.md` (and four more `CONTEXT-TREE-*-STATE.md`) | 18 of 26 |
| `model build` | `research-tree/build/MODEL-BUILD-STATE.md` | 24 of 32 |
| `GPU training` | `research-tree/build/GPU-TRAINING-STATE.md` | 6 of 11 |
| `first page` | `research-tree/build/FIRST-PAGE-STATE.md` (and `FIRST-PAGE-BUILD-STATE.md`) | 24 of 31 |
| `Rust move` | `research-tree/build/RUST-TOP-STATE.md` (and `RUST-L1-STATE.md`) | 18 of 26 |

Other runs: an id, `0103`, `-f`, a quoted phrase, no match (`not recorded`, exit 1), the any-word fallback, `-n 5`, `-n 0`, `-a`, a bad `-n`, the piping to `| head`, the stale rebuild (1.6 s), and the run with no Node all behave as described above.

## What is not tested or not seen

- Only the Windows Git Bash `gawk` was run. The awk code uses plain `match`, `substr`, `index`, `sub`, `gsub`, `tolower` and the `ENVIRON` array; a BSD awk (the Mac build) is untested.
- A document is found by its path, its heading and its first 240 characters; a stream whose state file has no such word in them is not found by that word. The state file's rank rests on the repository's `*-STATE.md` naming, not on content.
- The catalogue has no staleness check by content: a file written less than 5 minutes ago may be missing until the rebuild (`--refresh`).
- A superseded record is hidden from word searches whether or not the replacement says the same; unchanged.
- The `.harness/` folder is not in `.gitignore`; it is untracked today. A new clone builds its own catalogue on the first lookup.

## README notes (for G; `library/README.md` is not touched here)

1. "Where things are", row `lookup.sh`: now `bash library/lookup.sh <id or word>` prints `id | kind | status | claim`, newest first, and also searches the document catalogue (below); `-f <id>` prints the whole line. Add a row for `.harness/library-catalogue.tsv` (generated by `node tools/doc-catalogue.mjs`; not committed; rebuilt by lookup when older than 5 minutes).
2. "Looking something up": a word is matched in the claim and the handles; `-a` matches in every field (use it for an evidence path, a quote or a note). Order is newest first by `date`; the top session's records, then the extractor's, then documents. Default limit 15 records, 5 extractor records, 8 documents, with a line "N more ... not shown"; `-n N` changes it, `-n 0` shows all. Replace the sentence that suggests `| cut` and `| head` as the way to shorten: the output is already limited and newest first (plain `grep` is still unordered and shows the oldest first).
3. Documents: lookup prints work documents marked `document, not a record | date | path | heading` after the records. They are places to look, not knowledge; the record is. If the library has no record, say "not recorded" even when a document is listed, and name the document as where to read.
4. An id may be `<prefix>-<digits>` with four or more digits; `0103` alone still matches every prefix.
5. For the recall test (G): run each question as `bash library/lookup.sh <words>` and read only the first ten lines; `-a` is the form for a path; the old defect "a word like x06 matches every line containing it" is gone (ids are no longer searched).
6. For `tools/library-coverage.mjs` (D shares its rule; G measures): its measure 1 says "recorded = lookup finds it" and counts a record naming the file in any field, evidence included. The default lookup now matches claim and handles only, so a record that names a file only in `evidence` is found by `lookup.sh -a`, not by the plain form. If "recorded" is to mean "the plain lookup finds it", the coverage rule must test claim and handles; if it stays as it is, say "found with `-a`".

done
