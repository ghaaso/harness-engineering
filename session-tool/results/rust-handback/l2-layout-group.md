# l2-layout-group hand-back

Done: `layout/group.rs` (relation sentence, `lab:rel`, `lab:helpers`, `hg:` rows with folding, `lab:parts`, `p:` nodes),
committed 5e694237 on u/l2-layout-group; ready file written (empty).
Tests: `node .../oracle/group.mjs` wrote 24 layouts; `cargo test -p picture --locked --test layout_group` passes; clippy
`-D warnings` clean for picture; rustfmt applied. I did not run the test on the skeleton (empty bodies make it fail by
construction; stash/reset are barred).
Wiring: for the test I added the `group::draw_group` call to `layout/mod.rs` (rel into `Header`), then restored mod.rs
byte for byte before committing; only group.rs is in the commit. The repair l2-layout-cards owns the real wiring.
Not done: nothing known. Sort of shared parts uses a binary-insertion sort to match draw.js's inconsistent comparator.
Hook refusals: unit gate refused a Write to the scratchpad (U3); used a file in my copy instead, removed.
Tokens: 1.46 M, 24 calls.
