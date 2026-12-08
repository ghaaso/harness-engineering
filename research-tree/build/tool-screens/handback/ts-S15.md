# ts-S15 hand-back: older sessions (picture 14) and key O

Done: `picture::screens::older` (rows he started, newest first, date in page zone, sessions under each, starter-not-known count, all marked; absent list says not known). `screen-older.js` draws it (six rows, "N more", row opens its sessions). `glue.js`: O from Now opens it; on the screen O sends Esc. `screens.js`: 'older' added to BUILT (its test updated). `mod.rs`: one line passes the time zone.
Tests: 7 new Rust, 9 new JS (new code did not exist before; no stash allowed, so no run on old code); picture and glue suites, fmt, clippy -D warnings, screens and page-parses node tests pass.
Commit fdd03b5a on u/ts-S15; landed (`_landed/ts-S15`).
Not done: page.rs untouched (new Key needs glue/src/lib.rs, not in my row); "n" does not yet include "stopped, no report"; O missing from the sheet of keys (screens.js KEYS); rows open the tree screen (S9, not built); depends on S4 filling `older`. No refusals. Nothing rests on his set-up.
Tokens: 4.47 M of 7.4 M.
