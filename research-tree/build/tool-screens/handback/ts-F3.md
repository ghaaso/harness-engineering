# ts-F3 hand-back: stopped at the token limit, not landed

**Done:** commit `29872ecb` on `u/ts-F3`. The reader now reads each session's hooks from the user's settings (`CLAUDE_CONFIG_DIR` or `~/.claude`), the project's `settings.json` and `settings.local.json`, and plugin hook files that use the settings format. It names each hook from its own command and takes the hooks seen firing from the transcript's hook records. The wall builds its boxes from those lists, grouped by Claude Code's event names. A project with no hooks says "No hooks are set up for this project". `GROUPS` is gone. The repository's logs no longer add "not on" or "unchecked" marks to other projects' sessions.

**Tests:** 5+5 fail-first tests (`reader/tests/hooks_set.rs`, `picture/tests/hooks_set.rs`) failed before and pass after. reader and glue suites pass. server passes (one timing test failed once under load and passed on rerun).

**Not done:** picture `layout_group` draw.js check fails: the hooks' order and captions changed on purpose. That check has to be retired, like the others in `RETIRED.md`. Picture clippy needs rerunning after the last fix. No ready file. Server routes, `index.html` and `HOOKS`/`HOOK_STEP` (logs only) untouched.

**Tokens:** 15.7 M (limit 13 M).
