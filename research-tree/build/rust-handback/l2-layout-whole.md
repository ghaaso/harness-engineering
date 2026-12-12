# l2-layout-whole
Done: ran the oracle scripts for core, tree, hooks, lines, cards, group, helpers, files, tracks, whole (all wrote expected files). `cargo test -p picture --locked --test layout_whole` passes: all 88 layouts match draw.js. Clippy on picture (all targets) prints no warnings or errors.
No section differed, so no fix was needed and no source file changed. Nothing to commit; the copy stays at f941e6f0. The check that it fails on the skeleton was not rerun (the layout was already built).
Not done: no commit (no changes). Ready file written, empty.
Hook refusals: none.
Tokens: 0.14 M, 6 calls.
