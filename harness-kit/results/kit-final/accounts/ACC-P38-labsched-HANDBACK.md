# Hand-back P38 (laboratory scheduling; packet X-261, X-253, X-243)

Account: `research-tree/build/units/kit-final/accounts/ACC-P38-labsched.md` (80 entries, P38-1 to P38-80).

Texts read:
- X-243 (A16) Pegasus WMS 5.1.3 ch. 12 "Optimizing Workflows": 1454 lines, read whole (1-1454). 21 entries (P38-1 to
  P38-21). The row names only some sections; the whole chapter was read.
- X-253 (A23) Deelman et al., Pegasus, FGCS 2015 preprint: 1485 lines, read whole (1-1485), references included.
  23 entries (P38-22 to P38-44). Table 1 is jumbled in the plain copy; its rows were re-read from `pdftotext -raw` of
  PDF page 17 to standard output (no file written).
- X-261 (A26) Spark 4.3.0 configuration page: 5866 lines, read 1-3699 only. 36 entries (P38-45 to P38-80), the
  speculation entry being P38-71.

Could not be done:
- X-261 lines 3700-5866 (about 2,166 lines, about 27 K tokens) not read: the window reached its limit (brief rule 9).
  They hold the rest of the SQL settings, Spark Streaming (backpressure at lines 5405-5418), cluster managers,
  environment variables, logging, the custom-resource and stage-level scheduling overviews, and push-based shuffle
  (lines 5752-5866). A next reader starts at line 3700 and numbers from P38-81.
- `job-scheduling.txt` beside the Spark configuration file is not part of X-261 and was not read.
- No existing field account entry covered these texts (FIELD-KIT-labsched.md has none for Pegasus or Spark), so every
  entry is new.

DONE P38 texts=3 entries=80
