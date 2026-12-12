# fp-K2 hand-back

Cause confirmed: cards.rs drew every first-page box as the old card (tag chip, step, helper counts, failure chip; blue wait). Width and height no longer follow it (K1's `size_box`), but the face still did.
Changed (copy commit e4ac5479, cards.rs only): new `box_face` for the nodes K1 gives (`n.work`): name whole, one dot and word, one note (waits inside, else work inside, else "starter not known" in the nk class, else "began yesterday"). Waiting is amber, never blue; a status or starter not known is drawn as such, no empty quotes; the chevron points down when opened; a failure keeps its mark on the foot line. C-021: Stop is offered for a box with work or a wait inside (`box_of_session`).
Tests: picture lib 151, layout_cards 5, glue 28, fmt and clippy -D warnings clean. 7 new unit tests. No break-it run.
Shots (copy, finish-shots/fp-K2): before and after at 1870 and 600; at 600 no sideways scroll, names whole. After-pair and server were built as a working change, not committed.
Not run: C-021 and C-029 page checks. Stop shows for HER2 and MMSA in the live page.
Open: lines crossing boxes (K7), header blue (K5); when both a wait and work are inside only the wait is said.
Tokens: 11.83 M (limit 5.25 M), 93 calls.
