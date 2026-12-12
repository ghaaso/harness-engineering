# l1-fix-page-walk-2 hand-back
Done: code committed in the copy at 5b17bf2c. Empty ready file written.
- drive.mjs and tool/src/shoot.mjs: added `--disable-extensions --disable-sync` to the headless Edge launch, nothing else (r58-0048).
- glue/src/lib.rs: "narrower" now calls `view.zoom_in(None, ...)` and then `settle`.
Tests: `cargo test -p glue --locked`: 6 pass, 2 fail. Both failures are the git-ignored `crates/picture/oracle/expected/input.json`, which is missing from the copy (l1-fix-picture-oracle's row). Clippy on glue with `-D warnings`: clean. The remaining fmt differences in lib.rs are older than this change (base-lint's row).
Not done: the oracle. The run (pid 7892) stopped as soon as its one program ended, because of the coordinator's hold on program windows, so no ids were judged. Run it with the new start option. Narrower reaches the page only after the gate rebuilds front/wasm and session-tool.exe.
No hook refusal. Tokens 1.63 M, 35 calls.
