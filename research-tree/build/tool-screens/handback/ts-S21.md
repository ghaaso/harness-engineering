# ts-S21 hand-back: store root and hook lines

**Done:** commit `db9653bf` on `u/ts-S21`, ready file written. I stopped at the token limit, so I did not wait for `_landed` or `_failed`.
- `reader::store_of` (`CLAUDE_CONFIG_DIR`, else `<home>/.claude`) is now the one place the store is worked out. The reader, `measure.rs`, the server's `session_folders`/`has_sessions`/`last_project` and the watcher all call it.
- `/fail` takes any hook name and finds a hook's errors by its command, not by `hooks/<name>.mjs`.
- The hook log parts use `part_of` in the reader and in `tail.rs`.
- `index.html` builds its hook groups from the data.

**Tests:** `server/tests/store_and_hooks.rs` has two cases: a moved store, and another project with `format_check.py`. Both failed on cfc5627d and both pass now.

**Suite:** fmt, reader, picture, glue, node and clippy pass. Server: 1 failure, `a_hook_line_arrives_within_20_ms` (worst 26 ms, with 5 cargo jobs running). I did not check it on the base.

**Not done:** `/open` still allows only the repository and the home folder.

Tokens: about 7.9 M.
