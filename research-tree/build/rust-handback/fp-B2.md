# fp-B2 hand-back

Done: commit 8fa55cfe in the copy; ready file written. The 16 replay view-0 layouts are replaced by 16 first-page ones (Now and History, widths 1913 to 616, a box opened or not). Their sets come from the oracle facts by draw.mjs's rules: boxes `s:<root id>`, full names, words, lines of any colour, finished boxes may fold. Views 1 to 3 are unchanged; there are still 88 layouts.

Tests: 13 of 13 pass, including a check against draw.mjs itself. On today's Wasm build, layouts 0 to 71 miss nothing and all 16 new ones miss elements.

Not done: page.mjs c021 must take the union of the `union` states (fp-B4 or the coordinator).

Freezing command (run before landing):
`mv C:/rust-work/oracle/l2-sets.json C:/rust-work/oracle/l2-sets.before-fp1-0011.json && cp C:/rust-work/units/fp-B2/_frozen/l2-sets.json C:/rust-work/oracle/l2-sets.json`

Tokens: 5.50 M, 48 calls (over the 4.9 M limit and the 45-call budget).
