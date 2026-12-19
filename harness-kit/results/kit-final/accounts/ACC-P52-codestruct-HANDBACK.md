# Hand-back of reader P52 (kit final design, step 2; field: the structure of code and of work)

Account: `research-tree/build/units/kit-final/accounts/ACC-P52-codestruct.md` (111 entries, P52-1 to P52-111).
The field's existing account `kit-redo/FIELD-KIT-codestruct.md` holds no entry, so every entry is new.

## Texts read, whole

| id | key | plain-copy lines | read | entries |
|---|---|---|---|---|
| X-332 | t4-impact (EMU CMSE520 lecture 4, impact analysis) | 446 | 1-446 | 27 (P52-1 to 27) |
| X-338 | AUDIT-C.md | 340 | 1-340 | 13 (P52-28 to 40) |
| X-326 | t1-mit6189 (MIT 6.189 lecture 11) | 1250 | 1-1250, and PDF pages 26-29, 57-58, 60-67 as pictures | 19 (P52-41 to 59) |
| X-330 | t3-rustanalyzer (Architecture) | 517 | 1-517 | 18 (P52-60 to 77) |
| X-320 | C10 (CMU 15-411 lecture 20) | 935 | 1-935, and 30 of 62 PDF pages as pictures | 19 (P52-78 to 96) |
| X-324 | t2-cmu210 (CMU 15-210 Parallel scheduling) | 293 | 1-293, and all 7 PDF pages as pictures | 8 (P52-97 to 104) |
| X-334 | t5-aider (docs 161 lines, blog 352 lines) | 513 | 1-161, 1-352 | 7 (P52-105 to 111) |

Pictures were made with Windows' own PDF renderer through the record's script
`research-runs/kit-arch-2026-12-01/D/tools/render-sheets.ps1`, written to the session scratchpad only (no file in the
texts directory or the repository). The figures the rows of X-324 and X-326 name as never seen (t2-cmu210 pages 2-3;
t1-mit6189 slides 59-66) were seen and are written in P52-99, P52-56 to P52-58.

## What could not be done, and limits

- X-332: the Word file holds its figures, matrices (Vm1, Zm1, Xm1, C), the LREP formula and the recall/precision result
  of the Rohan example as pictures; a pass over `document.xml` text and math runs found no text for them. They are named
  as missing in P52-19 and P52-21. Lines 151-335 and 338-433 are inserted CoPilot and worked-example material, marked so.
- X-338 is an audit of a design; its judgments are not written (brief). Entries P52-28 to P52-40 are its quotations of
  texts outside this packet (Skyframe, salsa, SWE at Google ch. 22, CodePlan, LLMCompiler, Crystal, Zimmermann, LLM-modulo,
  H10, CS243, stack graphs, Graham), second-hand and marked so; the sources themselves were not read here.
- X-324: plain-copy lines 64-125 carry an invisible second text layer, garbled; not written as content.
- X-320: 32 PDF pages whose text survived the plain copy were not rendered; slides 19-20, 22, 24-26, 48-52, 64-65 are
  not in the file.
- Tokens: not counted from the transcript; well under the 2.6 M limit.

DONE P52 texts=7 entries=111
