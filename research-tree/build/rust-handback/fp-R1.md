# fp-R1 hand-back
Done: `reader/src/app_records.rs` (record_folders per profile under Claude-Data, no profile name; read_records walks 3 levels as measure.mjs; a file that does not parse or is not an object is counted in Diag with its path; AppIndex filled in measure.mjs's order). Test `tests/fp_app_records.rs`: 5 pass (254 fixture records equal a node run of measure.mjs's reading, field for field; bad files counted; any profile name found). Clippy clean on lib and test. Committed in C:/rust-work/units/fp-R1 (6302ed7c); `_ready/fp-R1` written.
Needs a type change (fp-R6a): `TurnSummary.needs_action` is a bool, but the app writes text there (about 40 of 239 records carry a sentence, rest ""). Kept as truthiness; a `String` would keep the text.
Not tested: other users' app versions; BOM or nesting over 128 files count as skipped.
Tokens: not measured (tokens-self found no helper transcript; about 0.6 M by call count, 25 calls).
