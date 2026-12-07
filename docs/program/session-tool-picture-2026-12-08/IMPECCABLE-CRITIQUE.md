# Impeccable on the pictures: critique, then distill (2026-12-07; the clock read 22:22 and 22:23 UTC during the pass)

⚠️ DEGRADED: single-context (the owner's words of 8 December allow no reviewer or second-opinion helper, so the
design review ran in the designer's own context; the detector was not run because the skill's launcher has no engine
beside it and would download one, which needs the owner's word).

The owner called `/impeccable` in this session. Read and applied by the designer: the skill's file, its critique
playbook and rubric, its distill playbook, its Operate-mode notes and its craft floor. No project context file exists
(no PRODUCT.md, no DESIGN.md). Mode: Operate. Assessed: the eleven pictures as they stood before this pass, kept in
`before-impeccable/`; the build script of that moment is `draw-before-impeccable.mjs`.

## Scores (Nielsen's ten, 0 to 4), before the repairs

| # | Heuristic | Score | Key issue |
|---|---|---|---|
| 1 | Visibility of system status | 3 | Read time and states are shown; what a stale or lost connection looks like is not drawn |
| 2 | Match with the real world | 3 | Plain words; "reported" does not say whether work is left |
| 3 | User control and freedom | 2 | No way to say "seen": the red item and the "new" marks could never be cleared |
| 4 | Consistency and standards | 3 | "Open in the app" was primary on three screens and secondary on one |
| 5 | Error prevention | 3 | One click on an offered answer would have sent it, with the session's own choice drawn as the main button |
| 6 | Recognition rather than recall | 3 | The key to the marks sat only in the footer |
| 7 | Flexibility and efficiency | 2 | Keys are hinted, not shown; no filter on the two lists |
| 8 | Aesthetic and minimalist design | 2 | Verdict said twice; dotted underline on nearly every state word; a tokens page of fourteen equal bars |
| 9 | Error recognition and recovery | 3 | The stopped session says what, when and on which step, and that the reason is not recorded |
| 10 | Help and documentation | 2 | The sheet of keys and the page of rules are named, not drawn |
| | **Total** | **26/40** | **Acceptable** |

Cognitive load, opening screen: 2 of 8 items failed (redundancy against single focus; eight things in the header).

## Design specificity

The shell (a top row of places, bars, lists) could belong to any admin tool. What is this tool's own: a sentence as
the verdict, the sessions' reports quoted in their own words, and the four ways a statement is known. Before the pass
that last part was carried by a dotted underline that reads as a spelling mark and sat on 44 statements.

## Priority issues, and what was done

1. **[P1] The verdict was said twice on the opening screen**, once as a heading and once as a tinted card under a
   small label. Done: one heading that names the session and what happened, its facts on one line, three buttons; the
   card and the label above the heading are gone (a label above a heading is on the skill's ban list).
2. **[P1] Dotted underlines everywhere.** Done: state words (working, stopped, new report) are one declared class,
   drawn plain, each opening its rule; the dotted mark stays for one-off worked-out statements; the key says so.
3. **[P1] Nothing could be marked as seen**, so the stopped session and every "new" mark would stay lit. Done:
   "Mark as seen" on the opening screen, "Mark all as seen" on the away list. It is the tool's own record of his look.
4. **[P1] Tokens was a sheet of equal bars with no verdict.** Done: the heading is the one fact that matters (a tree at
   89 % of its cap); that tree is open, the other is folded to one line.
5. **[P2] The question screen had four competing actions** and drew the session's own first choice as the main
   button. Done: the offered answers are chips that fill the field, one Send button, the way into the app is a link.

Also done: the refused-calls list groups by session (four rows in place of ten); the smallest text is larger; a
selected box has an outline, not a glow; section labels are sentence case; the "other projects not read" line lost
its question mark, since the count is known.

## Persona red flags

- **Alex (power user):** before the pass, could not clear an item he had already judged; on Tokens had to read
  fourteen bars to find the one near its cap. Both repaired. Still open: no key to answer from the map.
- **Sam (keyboard, screen reader, low vision):** "worked out" was carried by an underline alone. Now state words
  carry a mark and a word; the dotted statements still need their rule in text for a screen reader when built.
- **The owner coming back after seven hours:** sees the stopped coordinator at once. Three boxes say "new report"
  and do not say that each asks for a successor; he must open the away list to read that. Left as it is: the tool
  quotes a report and does not judge it without a model.

## Left open

- "Reported" does not tell finished from work left (see above).
- What the screen shows when the reading is stale or the connection is lost.
- The sheet of keys and the page of rules.

Questions skipped: delegated run (this session was started by another session, and the project's rule 7 puts no
design question to the owner; he is asked only for his yes on the pictures).

Not saved to the skill's own archive and no trend read: both need the launcher.
