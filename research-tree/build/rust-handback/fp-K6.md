# fp-K6 hand-back
Commit 45ee4c00 in C:/rust-work/units/fp-K6; ready file written (empty). Land after fp-K7: not landed when I finished, so not merged or re-run on it.
Causes: C-001 was not a hit test (cut was wrong): the picture at level 2 is 1005 px in an 815 px stage, so the wheel scrolled; the wheel now steps at the edge of a scrolling picture. C-095: focus opened views, nested actions and Hooks nodes had no tabindex, the wrap out of the page took the keys; arrows used the page's key not the layout id. FM-29: fresh instance lacked places and opened boxes. views.rs, aim.rs, settings.rs unchanged.
Changed: page.rs (held places, address `opened`, 3 tests), glue.js (Tab, focus, wheel, fresh state, ends read as data-from/data-to, assumed appended after data-ev by K7).
Tests: picture lib 143, server all pass, clippy clean. Page (own build, uncommitted proxy): C-001 36 of 36, C-095 and FM-29.grow pass. C-092 fails only on "no line ends" (K7).
Tokens: 21.90 M, 137 calls.
