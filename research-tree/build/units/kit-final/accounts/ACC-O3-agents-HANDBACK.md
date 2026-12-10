# Hand-back of reader O3 (field: AI agent systems as built), step 2, 10 December 2026

Account: `research-tree/build/units/kit-final/accounts/ACC-O3-agents.md`, entries O3-1 to O3-44.

| id | key | lines in plain copy | lines read here | entries |
|---|---|---|---|---|
| X-279 | B11 AFlow | 1,327 | 310-1327 whole (references 518-604 included) | 16 (O3-1 to O3-16) |
| X-275 | B7 LLMCompiler | 1,102 | 84-87, 94-95, 165-539, 633-1102; 540-632 acknowledgements and references, head checked only | 10 (O3-17 to O3-26) |
| X-269 | B1 STORM | 975 | 640-975 whole (references 649-689 included) | 8 (O3-27 to O3-34) |
| X-270 | B2 CAID | 1,075 | 540-716 (appendix A prompts, appendix B table); 470-539 references not read | 4 (O3-35 to O3-38) |
| X-273 | B5 ParallACT | 2,913 | 380-1894 (appendices A to I); 354-379 references not read | 6 (O3-39 to O3-44) |

X-273 decision: the unread part (599-2914, class `?`) lies inside what the text was fetched for (pairs of agents with
separate principals, contradictory and complementary): its appendices are the instance construction, example pairs,
coordination topologies, full results, per-agent results, merge rules, communication analysis and prompts. So it was
read whole, in order, until the window line.

What could not be done:
- X-273 lines 1895-2913 not read: appendices J (performance by repository), K (absolute token numbers), L (paired
  significance tests on scenarios), M (details on communication analysis), N (implementation details), O (prompts).
  Reason: the window line (about 200 K) was reached. M, N and O are the parts most likely to hold mechanisms.
- Many tables are flattened in the plain copies (AFlow Tables A1, A2; LLMCompiler Tables 1, E.3, F.4; STORM Tables 3 to
  8; CAID Table 4; ParallACT Tables 3, 7 to 9). Cells were read by order; where the order could not be recovered the
  entry says so and the cells are not assigned. Per-paper PaperBench tables of STORM for Qwen and DeepSeek (l.854-898)
  and per-repository cost and time cells are pointed to, not copied.
- Greek symbols are lost in the AFlow and LLMCompiler plain copies; they are named in words with their place.

DONE O3 texts=5 entries=44
