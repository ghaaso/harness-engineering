# fp-K11 hand-back: stopped at the token limit, repair written, not yet tested

The time is in the reader. Measured on the check fixture (20261124T1708Z, release, warm), the read takes about 1.4 s:
transcripts 776 ms on 8 threads; the first page reads today's files and their helpers a second time, +396 ms; the
asks take 189 ms on one thread, listing the folder again for every session; the rest is under 60 ms. Inside the
transcript read, each message's content is deep-copied: assistant lines twice, user lines with tool results once.

The repair is a working change in C:/rust-work/units/fp-K11. Nothing is committed and there is no ready file.
- Content is read in place, not copied.
- The first page's data is taken from the same read of each file.
- One work queue serves the reads and the asks.
- The asks list each folder once and read the files' ends in parallel.

`cargo check -p reader` is clean. Not run yet: the timing, cmp on 20261201T1802Z-fp, the tests, clippy, fmt.
tests/fp_first_read.rs is a timing tool, not yet a test.

Tokens: 9.30 M (81 calls).

## Finish
Build merged at 465645b7 (fp-K1 in); committed 6602bf75 in the copy; empty ready file written. fp-K5 landed after
without touching the reader. Tests: `cargo test -p reader --locked` 146 of 146 pass (fp_oracle, fp_status in them).
Clippy -D warnings clean; fmt applied. cmp: stdout and stderr byte-identical to build's on 20261201T1802Z-fp, and on
20261124T1708Z. First read, release, warm, median of 9: 1351 ms before, 818 ms after on 20261124T1708Z. On the
20261201T1802Z-fp fixture: 3219 before, 2738 after, timed while other cargo jobs ran. fp_first_read.rs left out.
C-043 itself not run. Tokens 2.7 M.
