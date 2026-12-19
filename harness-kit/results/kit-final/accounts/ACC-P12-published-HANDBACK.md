# ACC-P12-published: hand-back (reader P12, step 2 of the kit's final-design round, 10 December 2026)

Account: `research-tree/build/units/kit-final/accounts/ACC-P12-published.md` (1474 lines, 97 entries, P12-1 to P12-97).
Field: published, engineered systems. Existing account `research-tree/build/units/kit-redo/FIELD-PUBLISHED-SYSTEMS.md`: head
(lines 1 to 60) read, searched for the packet's keys; only `ai-aviary` occurs (line 183, "on disk and not read"), so every entry
is new.

## Texts read
- X-068 ai-aviary (Aviary, arXiv 2412.21154v1): plain copy `text.txt`, 1383 lines, read 1 to 1383 whole. 13 entries (P12-1 to
  P12-13): the language decision process; the agent as a stochastic computation graph with the state kept outside; environments
  as typed tools with reward tables; the four-step retrieval pipeline; behaviour cloning then expert iteration; Algorithm 1
  (rejection-sampled expert iteration); difficulty-weighted task sampling (eq. 4, M = 20); asynchronous multi-worker collection;
  narrowing of paths by self-training; pass@k against majority vote; step caps; inference cost per task; held-out splits.
- X-087 aiida-2015 (AiiDA, arXiv 1504.01163v2): plain copy `text.txt`, 1482 lines, read 1 to 1482 whole. 17 entries (P12-14 to
  P12-30): automation coupled to storage; the daemon's state machine; grouped remote connections; transport and scheduler API
  with plugins; the provenance DAG; three-table storage with an EAV attribute table; immutability after store; the
  trigger-maintained transitive-closure table and its update algorithm; database against file repository; workflows (parallel
  within a step, barrier between steps, self-loops); sub-workflows; automatic restart on error; re-running everything that used
  a faulty input; queries over unknown numbers of links; UUID identity for export and import; hub-and-spoke formats;
  checksum de-duplication.
- X-110 P5 (`units/kit-speed/prior/`): five files, 628 lines (P1 154, P2 163, P3 92, S1 98, S2 121), all read whole. 67 entries
  (P12-31 to P12-97), one per mechanism each file describes; the one-line "Others" lists and the "Not found" lists are given as
  paragraphs, not entries.

## What could not be done, and limits
- X-110 is not a set of texts but a set of leads: each file says it was "collected from page summaries by a small model, not
  from readings; leads only", and its conclusions were withdrawn. The entries copy what the lead files state, with their
  places; none was checked against the sources, which were not opened (outside this step's packet).
- X-068 and X-087 plain copies are not UTF-8: Greek symbols (theta, epsilon, gamma, tau), arrows and the Angstrom and times
  signs were lost; they are written out by name where the reading is clear from the words. The reward tables of Aviary's
  Table A1 and AiiDA's Table 1 are interleaved in the plain copy; the Aviary reward values are read from labels and values in
  order and say so.
- No safety stop occurred. Nothing was run from any text.

DONE P12 texts=3 entries=97
