# tr-L0 hand-back

Done. Workspace `cargo clippy --workspace --all-targets --locked -- -D warnings` is clean; fmt clean; `cargo test -p picture`, `-p reader --lib` and `-p server --lib` pass (all "test result: ok"). Commit 1d427609 on u/tr-L0; ready file made. Fail-first: clippy failed on the three places before and passes now.

- reader convert.rs: `Info.open_wait` was never read (`open` is computed from the local value); field removed.
- server app.rs: `sort_by` on a key became `sort_by_key(.. Reverse(f.0))`.
- picture page.rs: the drag test's `panic!` is now a `Result` return with `ok_or` for the two boxes.

Why it fails now: not a newer clippy. The pinned rust-toolchain.toml is 1.100.0 and `cargo clippy --version` is 0.1.100 (2026-11-09). The three came in with 3 December commits (2e4de116, 37e79d30, 0d832331) landed without a clippy run.

Not done: nothing. Refusals: none. Nothing here rests on the owner's set-up. Tokens: tokens-self found no transcript for "tool repair tr-L0", so no figure.
