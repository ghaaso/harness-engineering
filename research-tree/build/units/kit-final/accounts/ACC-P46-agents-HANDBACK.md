# Hand-back: reader P46 (AI agent systems as built), kit final design step 2

Account: `research-tree/build/units/kit-final/accounts/ACC-P46-agents.md` (33 entries, P46-1 to P46-33).

Texts read, whole, first line to last:
- X-276 (B8, ADAS, arXiv 2408.08435v2): paper plain copy 2170 lines, read 1-2170; project page 279 lines, read 1-279.
  Entries P46-1 to P46-15 (Meta Agent Search loop and its iteration counts, search-space framing, code search space,
  reflection and error-repair loops, evaluation sets and repeats, stepping stones, designer/runner model split and cost
  per run, transfer, archive seeding, knowledge bound, three discovered patterns, baselines).
- X-308 (B18, Speculative Actions, arXiv 2510.04371v2): plain copy 1493 lines, read 1-1493. Entries P46-16 to P46-26
  (speculate-verify loop, losslessness conditions, latency law with 50 % ceiling, breadth cost law, confidence-aware
  branch selection, depth speculation, four environments, last-write-wins lossy loop, two-context compression).
- X-309 (B18, PASTE, arXiv 2603.18897v3): plain copy 1084 lines, read 1-1084. Entries P46-27 to P46-33 (exposed tool
  time, phase imbalance, pattern analyzer with late binding, speculation lifecycle and admission, LLM-tool
  co-scheduler, measured effects and ablation, side-effect audit and overhead).

What could not be done or is uncertain:
- The plain copies of X-308 and X-309 lost Greek letters and summation signs. I made UTF-8 copies with pdftotext into
  `kit-final/accounts/plain/` (X-308-specactions-utf8.txt, 1460 lines; X-309-paste-utf8.txt, 1183 lines) and read only
  their formula regions to restore symbols. The exact cost expression of X-308 Theorem 7 (depth speculation) is
  garbled in both copies; the account gives the main text's approximate form and says so.
- Some figures and tables are flattened in the plain copies: the per-k chess figures (X-308 fig. 2), the OS token and
  cost table (X-308), and the ARC transfer table (X-276 table 3). Where a pairing of values was read from that layout,
  the entry says so.
- X-276: the paper's appendix G and the project page say different things about which domain two of the discovered
  agents came from. Both are recorded as written.
- No new existing-account overlap: FIELD-KIT-agents.md holds none of these three texts.

DONE P46 texts=3 entries=33
