# Kit v3, stage 3-U: the unit (section 11, no. 6)

Made by `kit3 unit report` from `unit/rows.jsonl`. Each place is a function or method a real commit changed or added; it was set back to the parent's text in a copy of the reference tree, and an answer is graded by the reference's own build and tests of its package (failures the reference itself has are set aside). "One request": no tools, the shared prefix in the system prompt, one remake after a failed look and one widening after a need (D116, sentence 10). "Short session": read-only tools in a copy with the commit's tests at the parent's text, three proposals at most, each failure sent back. Charge is in points of the weekly meter, from the design's weights per model (section 3; `BLOCKERS.md` B1: fact 3 not measured). All tries are counted.

Controls: 105 places looked at with no answer; 92 of them fail as set back, so the checks can tell a right answer there ("told" below). A place that passes as set back proves nothing about an answer.

| arm | model | kind | places | told | landed of told | landed | landed share | first-try share | needs at try 1 | needs after widening | template asks | tokens per landed place | charge per landed place (points) | request ms median / p90 / max | made-up names | same text as the reference |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| one request | claude-haiku-5-5 | all | 105 | 92 | 58 | 67 | 0.64 | 0.53 | 16 | 6 | 12 | 29958 | 0.0050 | 6953 / 13441 / 57644 | 0 | 39 |
| one request | claude-haiku-5-5 | func changed | 19 | 14 | 10 | 12 | 0.63 | 0.58 | 1 | 0 | 3 | 30546 | 0.0071 | 7269 / 13476 / 57644 | 0 | 11 |
| one request | claude-haiku-5-5 | func new | 19 | 19 | 14 | 14 | 0.74 | 0.32 | 7 | 0 | 2 | 30888 | 0.0033 | 6227 / 10481 / 19969 | 0 | 3 |
| one request | claude-haiku-5-5 | method changed | 55 | 47 | 29 | 36 | 0.65 | 0.65 | 1 | 2 | 6 | 25131 | 0.0048 | 6913 / 14099 / 21609 | 0 | 24 |
| one request | claude-haiku-5-5 | method new | 12 | 12 | 5 | 5 | 0.42 | 0.25 | 7 | 4 | 1 | 60691 | 0.0070 | 7092 / 11440 / 14350 | 0 | 1 |
| one request | claude-opus-5-5 | all | 105 | 92 | 68 | 81 | 0.77 | 0.64 | 17 | 5 | 0 | 23448 | 0.0047 | 7503 / 15368 / 92311 | 0 | 44 |
| one request | claude-opus-5-5 | func changed | 19 | 14 | 11 | 16 | 0.84 | 0.74 | 2 | 0 | 0 | 21439 | 0.0058 | 6589 / 17779 / 92311 | 0 | 13 |
| one request | claude-opus-5-5 | func new | 19 | 19 | 15 | 15 | 0.79 | 0.53 | 7 | 1 | 0 | 24425 | 0.0031 | 6477 / 8709 / 10667 | 0 | 7 |
| one request | claude-opus-5-5 | method changed | 55 | 47 | 34 | 42 | 0.76 | 0.73 | 2 | 1 | 0 | 21236 | 0.0048 | 8502 / 23129 / 35010 | 0 | 22 |
| one request | claude-opus-5-5 | method new | 12 | 12 | 8 | 8 | 0.67 | 0.25 | 6 | 3 | 0 | 37252 | 0.0051 | 8599 / 12092 / 19796 | 0 | 2 |
| one request | claude-sonnet-5-5 | all | 105 | 92 | 72 | 85 | 0.81 | 0.66 | 16 | 5 | 0 | 22032 | 0.0017 | 7172 / 13845 / 67715 | 0 | 50 |
| one request | claude-sonnet-5-5 | func changed | 19 | 14 | 11 | 16 | 0.84 | 0.74 | 2 | 0 | 0 | 21436 | 0.0022 | 6296 / 12751 / 67715 | 0 | 13 |
| one request | claude-sonnet-5-5 | func new | 19 | 19 | 16 | 16 | 0.84 | 0.58 | 6 | 1 | 0 | 21947 | 0.0011 | 7012 / 9176 / 9534 | 0 | 5 |
| one request | claude-sonnet-5-5 | method changed | 55 | 47 | 37 | 45 | 0.82 | 0.73 | 2 | 1 | 0 | 19890 | 0.0017 | 7371 / 16166 / 27203 | 0 | 29 |
| one request | claude-sonnet-5-5 | method new | 12 | 12 | 8 | 8 | 0.67 | 0.33 | 6 | 3 | 0 | 35448 | 0.0018 | 6256 / 9636 / 15149 | 0 | 3 |
| short session | claude-sonnet-5-5 | all | 105 | 92 | 80 | 93 | 0.89 | 0.63 | 7 | 5 | 9 | 49845 | 0.0033 | 7147 / 15302 / 67834 | 3 | 54 |
| short session | claude-sonnet-5-5 | func changed | 19 | 14 | 11 | 16 | 0.84 | 0.68 | 1 | 2 | 3 | 40608 | 0.0035 | 6211 / 12508 / 67834 | 0 | 13 |
| short session | claude-sonnet-5-5 | func new | 19 | 19 | 17 | 17 | 0.89 | 0.37 | 1 | 0 | 3 | 80662 | 0.0048 | 7178 / 13917 / 26033 | 2 | 5 |
| short session | claude-sonnet-5-5 | method changed | 55 | 47 | 42 | 50 | 0.91 | 0.67 | 5 | 3 | 2 | 34165 | 0.0026 | 7103 / 15305 / 26876 | 0 | 34 |
| short session | claude-sonnet-5-5 | method new | 12 | 12 | 10 | 10 | 0.83 | 0.75 | 0 | 0 | 1 | 90635 | 0.0042 | 8432 / 14755 / 18791 | 1 | 2 |

## Against D111's refutation line

- one request / claude-haiku-5-5: charge per landed place 0.0050 against the short session's 0.0033: not below (D111's first refutation line is met); places still needing text after one widening: 6 %.
- one request / claude-opus-5-5: charge per landed place 0.0047 against the short session's 0.0033: not below (D111's first refutation line is met); places still needing text after one widening: 5 %.
- one request / claude-sonnet-5-5: charge per landed place 0.0017 against the short session's 0.0033: below (the unit pays); places still needing text after one widening: 5 %.
