# Hand-back P41: laboratory job-running software with scheduling (kit final, step 2)

Account: `research-tree/build/units/kit-final/accounts/ACC-P41-labsched.md` (62 entries, P41-1 to P41-62).

## Texts read (all whole, first line to last, in plain-copy line ranges)

| id | key | lines | entries |
|---|---|---|---|
| X-249 | A22 wms-characterization (Ferreira da Silva et al.) | 890 | 12 |
| X-238 | A11 Colmena (Ward et al., arXiv 2110.02827) | 533 | 10 |
| X-252 | A22 community-roadmap (Ferreira da Silva et al., arXiv 2110.02168) | 387 | 8 |
| X-239 | A12 DeepDriveMD (Brace et al., arXiv 2104.04797) | 418 | 7 |
| X-251 | A22 common-components (Billings and Jha, arXiv 1710.06774) | 448 | 6 |
| X-260 | A25 Galaxy 2022 update (PMC9252830) | 520 | 9 |
| X-258 | A25 Toil (Vivian et al., PMC5546205) | 696 | 5 |
| X-262 | A26 Spark "Job Scheduling" page (4.3.0) | 311 | 5 |

None of the eight had an entry in `FIELD-KIT-labsched.md`; X-251 overlaps A6 there (building blocks) and is written as
what it adds.

## What could not be done

- X-249 Table 1 (which of the 15 systems has which feature): the check marks are lost in the plain copy and in a
  `pdftotext -layout` of page 7 (`accounts/plain/X-249-table1-layout.txt`); reading them needs the page as a picture.
- X-238 and X-239 plain copies lost mathematical symbols and exponents; restored from context and marked in the account.
- X-258 cites Supplementary Notes for its design (leader/worker, job store, caching); the supplement PDF is not in the
  copy and was not read.
- X-262 was fetched for "backup copies of slow tasks"; the page does not describe speculative execution (stragglers
  appear only as a cause of lost shuffle files). That mechanism lives on the configuration page, not in this packet.
- Figure data (X-260 usage charts, X-238 and X-239 plots) are images; only captions and text numbers are written.

DONE P41 texts=8 entries=62
