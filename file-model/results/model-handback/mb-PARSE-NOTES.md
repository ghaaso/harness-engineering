# mb-PARSE notes (2026-12-02)

## Built
`research-tree/build/model2/filefind/parse/spans.py` (+ `__init__.py`, `filefind/__init__.py`): `parse_file(path, text, ParseConfig)` -> `ParsedFile`
(spans, imports, call refs by name, `has_errors`). Span = id, file, symbol (qualified), kind, start_line/end_line (1-based, inclusive), tokens,
content_hash (sha256), content. Kinds: function, method, class (header: up to the line before its first member), interface, enum, type, skeleton
(one per file: path, imports, signatures; its range is the whole file, its text synthetic), window (only for a file with no definition).
`uncovered_ranges(pf)` lists lines in no definition span. Tests: `tests/parse/test_spans_per_language.py` (16), `test_broken_syntax.py` (7).

## Test output (through run-in-image.mjs, lane, network off, as printed)
- test_spans_per_language: `16 passed in 0.53s`; test_broken_syntax: `7 passed in 0.50s`.
- Invariants shown failing once on a broken copy, then restored (`23 passed in 0.60s`): not descending into ERROR nodes -> 1 failed (broken-syntax test);
  window step ignoring the overlap -> 1 failed; skeleton span dropped -> 4 failed.

## Handed back (nothing decided; each is open in the designs and the specification)
1. **Languages.** `tree-sitter-language-pack` 1.28.0 downloads each parser on first use (verified: `DownloadError` offline, cache empty). The image has
   offline grammars only for Python, JavaScript, TypeScript, TSX (standalone packages). A file in another code language (go, rs, java, c, cpp, rb, php, cs,
   kt, swift ...) raises `GrammarUnavailable`; no silent fallback. For unseen repositories in other languages the pack's parsers must be fetched (needs
   the owner's word, source and size). "Which languages: not stated" (INVENTORY C02).
2. **Window size and overlap, and the token counter** are not specified: `ParseConfig` has no defaults and raises without them. Tests use 2/1, 3/0 and a
   whitespace counter only as fixtures.
3. **Lines outside definitions** (module-level code between definitions, class fields after a method) are in no span; P1 says windows only for files
   with no definition. Reported by `uncovered_ranges`, not spanned. Label lines there map to no span except the skeleton (whole-file range): the
   "map label lines to spans" rule (DC 189) is undefined.
4. **Link edges** are not built here (resolved by name over the whole repository, a later store unit); only `refs` (call names per span) are given.
5. **Broken syntax**: tree-sitter recovery decides what is found. Observed: a class broken inside its body becomes one ERROR node; the complete methods in it
   are found as bare methods without the class prefix, and the class header span is lost.
6. Nested functions inside a function stay inside their parent span (not separate spans); a function inside a class body is a method.

DONE
