# l2-fin-page-panel: hand-back

Commit 34c65ff0 in the copy; empty ready file written. All three hold at level 2 (`--only`, this copy's build).

- C-021 and C-027, one cause: the glue gave the layout the rough text measure, 10 to 25 % wider than Segoe UI, so rows wrapped sooner (a helper and a part dropped) and the page grew 67 px. Now the page reads the font's real widths once at load and the module uses them (glue/src/widths.rs). C-021 holds; C-027 holds (1004 px). C-022, C-023, C-026, C-028 still hold.
- C-047 e: the words "inside" and "schedule" in glue.js. Reworded; the glue's own method is now "air". Holds.
- The closing unit must regenerate the Wasm pair: the committed pair does not know the new inputs.
- Screenshots: docs/program/monitor/round9/finish-shots/l2-fin-page-panel/ (today, before, after).
- No hook refusals. About 4 M tokens (estimate), about 75 calls.
