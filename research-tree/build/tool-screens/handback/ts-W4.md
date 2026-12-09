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
