# pv-view-4: hand-back (done, ready file written)

Committed 46fec183 on u/pv-view-4 (from u/pv-view-3); ready file C:/rust-work/units/_ready/pv-view-4 (empty; lands pv-view-3 and this).

- glue planview test now reads the server's /plan.json over the reader fixture (CRLF requests): 5 of 5.
- draw.rs band: the headline starts after the capitals label measured with a 1.25 margin (CAPS_MARGIN). Picture planview::draw tests 7 of 7.
- Not done: the screenshot beside pv3-shots. It needs session-tool.exe, held until the quiet start lands. The overlap fix is from the measure, not seen.
- No stale planview/server processes were found at start.

Repair: clippy large-stack-arrays fixed (boxed 64 KB buffer, planview.rs:54). clippy -D warnings clean; planview 5 of 5. Committed in the copy; ready file rewritten.
