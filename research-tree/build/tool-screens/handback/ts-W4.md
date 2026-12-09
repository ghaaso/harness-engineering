# ts-W4 hand-back: stopped over the token limit; built and tested, not committed or landed

I used 13.8 M tokens against the 6.5 M limit. I counted too late. I stopped at once and did not write the ready file.

**Built, uncommitted in C:/rust-work/units/ts-W4:**
- The reader now sends each session's last record time and its side chats with their archive flag.
- Picture 02 shows the last record time, the side-chat line and the left-out note.
- Picture 06 adds a line under each group title saying when the hook runs and where it is set up, read from the settings.

When a source is missing, the line reads "not known". The group's plain title sentence is not built, because no record holds it.

**Tests:** the new reader tests failed 4 of 5 on the old code. The picture tests did not compile on it. Both JS tests failed 2 and 7 on it. All of them pass now.

**Still to do:**
- Run `cargo fmt`.
- Fix one clippy finding: `screen_refused.rs:310`, an argument passed by value.
- `fp_convert` `every_fact_of_today_but_the_parent_is_unchanged_by_the_first_page` fails; I did not check whether it fails at 075c35a4 too.
- Then commit and write the ready file.

## Finisher (2026-12-10)

**Cause of the fp_convert failure** (`every_fact_of_today_but_the_parent_is_unchanged_by_the_first_page`): it passes at 075c35a4 (`C:/rust-work/units/ts-W3-before.log`, ts-W3's copy before its change, line 16: ok). It fails here because this unit adds two per-session keys, `lastRecord` and `sideChats` (`convert.rs` `to_tool_data`, from `first_page`'s new `added`), that exist only when the first page is read: not sent in the plain read (no app records), sent in the read with records. The test strips the per-session first-page facts by name (`starter`, `status`, `word`) and not these two, so `a != b`. The code is not wrong: picture 02's last-record time and side-chat line are first-page facts by their nature (side chats and their archive flag need the app records). The test's strip list is out of date against picture 02; by the brief I do not change it.

**Stopped, by the brief, not committed or landed; no ready file.** Done: `cargo fmt`; clippy now passes on reader and picture (the screen_refused.rs:310 helper takes a slice; four slicing errors in screen_tree.rs that showed up after it now use `get`). Result (`C:/rust-work/units/ts-W4-fin-suite.log`): picture tests pass, both node files 20/20, fmt passes. In reader, only fp_convert fails, with this cause. Reader test files after fp_convert did not run, because cargo stops at the first failing file.

**What would unblock it:** whoever owns that test either adds `lastRecord` and `sideChats` to its per-session strip list (they are first-page facts, like `starter`, `status` and `word`) or moves them under `firstPage`. Then commit, rerun the reader tests and write the ready file. Tokens: 1.03 M.
