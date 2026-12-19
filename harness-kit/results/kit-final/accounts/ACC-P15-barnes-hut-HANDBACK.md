# Hand-back P15 (reader of X-121 part 2 of 2, Opus, 2026-12-10)

Account: `research-tree/build/units/kit-final/accounts/ACC-P15-barnes-hut.md`

## Texts read

| id | key | plain copy | lines read | entries |
|---|---|---|---|---|
| X-121 | salmon1991-thesis | `research-runs/kit-redo-2026-12-07/tree/barnes-hut/salmon1991-thesis/text.txt`, 11,082 lines | 5542-11082, whole, in order (5,541 lines) | 34 |

First line read: **5542** (11,082 / 2 = 5,541; part 2 starts at 5,542). It falls inside section 7.1 (orthogonal recursive
bisection, at eq. 7.9); reader P14 holds lines 1-5541.

What the half holds: the end of 7.1 (split along the longest side, with 20 % inertia); 7.2-7.3 (the locally essential
tree: domain opening test, queueing, multipoles on demand, pruning, deferred freeing, communication, merging received
data); chapter 8 (overhead and memory overhead as sums of parts; the parallelism-invariant force phase; natural grain
size; complexity, waiting, communication and imbalance overheads with their fitted laws and sizes on the 512-node
NCube); appendix A (bounds on cell count and depth); appendices B-E (reprinted papers: the four-step parallel tree code
and its 180,000-body run; and astrophysics papers, written only for how their runs were organised and made accurate:
common random numbers, code hand-over, multi-resolution with contamination and cross-resolution checks, measurement and
significance, tagging, error kinds, particle-mesh step, a 32-node run); appendix F (CUBIX, the inverted host-node
programming model); the thesis reference list (lines 11032-11082).

Field account checked first (`kit-redo/FIELD-TREE-barnes-hut.md`, lines 1-85): it names this text only as unread; every
entry is new to it.

## What could not be done

- The plain copy is an OCR of a typescript: many equations are garbled or lost (7.9-7.10, 8.32, 8.33, 8.36, parts of
  appendix A); symbols such as theta, N_grain^(-1/2) and some comparison signs were read from context and are marked so
  in the entries. The PDF was not consulted to recover them.
- Figures are plots whose values survive only as axis labels; no values were read off them.
- The astrophysical results of appendices B-E were not written (not mechanisms of how work is organised).

DONE P15 texts=1 entries=34
