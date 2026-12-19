# l1-fix-base-lint hand-back
Done in the copy C:/rust-work/units/l1-fix-base-lint, committed: rustfmt (edition 2024) on jump.rs, logic/mod.rs, settings.rs only. No logic touched.
- Clippy (workspace, all targets, locked, -D warnings): exit 0 at build's tip; no clippy fix was needed.
- FM-base.clippy holds. FM-base.fmt does NOT yet: one fault left outside my row, glue/tests/planview.rs (lines 89 and 97, a long `let fixture = rust_dir().join(...)` line). Not edited. Needs a unit that holds that file (rustfmt --edition 2024 on it).
- main.rs shows no fmt diff in my copy.
- Oracle run: 1 of 2 hold (clippy yes, fmt no, for planview.rs alone).
