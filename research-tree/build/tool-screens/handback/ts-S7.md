# ts-S7 hand-back: Now's tree on layers (pictures 01, 12, 13), the finish

**Done and landed.** Commit 7259b056 on u/ts-S7; landed on `build` at 11:44 UTC (`_landed/ts-S7`, no conflict).

**Built (first builder):** layers 1 to N of N on Now, changed by -, + and the wheel. The header names the layer. Boxes have no code text. A closed box says what is under it. Fold rows never hold a session that is working, asking, stopped or not known. The check bodies C-001, C-002, C-012, C-021 and C-060 to C-062 are rewritten.

**Tests:** `tests/fp_now_layers.rs` (9) failed to build on f7e61148 and passes now. Run once in the copy: fmt clean, picture and glue suites all pass, clippy -D warnings clean.

**Not done:** line texts still name codes (lines.rs, S16); `__tool.state()` must give `view.layer`; the buttons must be named "More layers"/"Fewer layers" (S8).

**Refusals (first builder):** the shell-edit refusal on the checks .mjs files and the `.skip(` refusal. Neither was worked round.

**Tokens:** finish 0.46 M; first builder 20.5 M.
