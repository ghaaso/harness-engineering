A-skel-layout: mostly done; check passed, clippy cut short by a hook refusal.

Done: crates/picture/ with Cargo.toml and lib.rs, plus src/layout/ (20 modules, all signatures, empty bodies). js.rs (the FM-04 helpers) is fully built and has 11 unit tests. One node oracle a unit in oracle/; all ten ran (88 layouts). One Rust test a unit in tests/. Ten rows l2-layout-{core,tree,hooks,lines,cards,helpers,group,files,tracks,whole}, 24.7 M expected in total.

Tests: `cargo check -p picture --all-targets` passed, with no warnings from layout/. Not run: the failing-oracle run.

Not done: the root Cargo.toml was not edited, because `crates/*` already covers picture. Cargo.lock needed a run without --locked. The clippy fix (js.rs or_fun_call) and the rustfmt pass are applied but not re-checked. There is 1 clippy error in logic/jump.rs.

Refusal: "migration gate (FM-06): FM-06: the last cargo runs left 0, 0, 3 errors, two runs in a row without fewer; stop and report, a restart from the brief with the error added beats more repair."

Tokens: tokens-self found no transcript.
