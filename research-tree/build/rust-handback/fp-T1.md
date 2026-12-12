# fp-T1 hand-back (step 7.7)

Done, committed in my copy (u/fp-T1, 925f81aa, fp-P3 merged in): `truth::Statement` has a private `about` (`{session, fact: starter|status, value?}`). `Statement::new` sets none; the builder `.about(session, &Known<T>)` adds the fact's record under it, so the mark is never stronger than the fact. Not known gives no value. `DrawList::say_about` and `say_by_mark` are new. Statements now come from the card status word, tree lines, pill marks, rail dots and waiting lines. `statements_json` writes `about`.
Tests: truth 15+1+6, glue 14+5, fp_say 14, picture lib 109, clippy `-D warnings`: all pass. Break-it (not known given "you"): three tests failed, then reverted.
Not done: no ready file. fp-B7 has not landed; its hand-back says not ready. I stopped at my token limit. Left: once fp-B7 lands, merge build, rerun, commit, write `_ready/fp-T1`.
Refusals: none.
Tokens: 6.27 M of 2.0 M (over), 65 calls.

## Finish
Merged at 10de66c8 (u/fp-P6, then build with fp-B8 and fp-H1b). P6 conflicts in cards.rs and lines.rs: kept P6's drawing and the statements with `about`. Every starter line, card status word, pill mark and rail dot still makes one. Tests: truth 15+1+6, fp_say 14, glue planview 5 and 13 of 14 lib tests pass. Clippy -D warnings, fmt clean. Empty ready file written. Open, not mine: glue `every_layout_of_the_88_..._fits` fails (layout 6: 869 px wider than 816). It first failed when u/fp-P6 came in; build alone fails it the same way. Tokens: 2.30 M of 2.0 M (over), 43 calls.
