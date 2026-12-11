# Places and templates (packet 2)

Seed 20261211 (mulberry32, one fresh generator a job over places sorted by file, line, name). Stratified by kind (func, method) x state (changed, new).
Changed = the same qualified name is a function or method in the same file at the base commit.

## hono-w1-3 (hono, places that need thought)

- Eligible places: 111 (func/changed 2, func/new 62, method/changed 13, method/new 34). Function nodes the count has without test or config: 147; dropped 36: not a code file 0, deleted at the end commit 17, parser did not find it 7, name found in more than one file it moved to 0, second node of the same function 12, found as something else (nested function) 0.
- Drawn c4: 34 (func/changed 1, func/new 19, method/changed 4, method/new 10); m1 within it: 17 (func/new 10, method/changed 2, method/new 5); pool: 77.
- Template: 199 entries, 10143 tokens (chars / 4); 79 entries placed to break a cycle; entry nodes the parser could not find: 15. c4 places whose own entry and read set lie in the first quarter (entries 0..49): 1; in the first half (0..99): 6; c4 places without a template entry: 0.
- Record kind disagreeing with changed/new (record says new but parser finds the name at the base, or the reverse): 3.

## hono-w5 (hono, linked places)

- Eligible places: 78 (func/changed 34, func/new 20, method/changed 8, method/new 16). Function nodes the count has without test or config: 160; dropped 82: not a code file 0, deleted at the end commit 28, parser did not find it 42, name found in more than one file it moved to 0, second node of the same function 12, found as something else (nested function) 0.
- Drawn c4: 33 (func/changed 14, func/new 9, method/changed 3, method/new 7); m1 within it: 17 (func/changed 7, func/new 5, method/changed 1, method/new 4); pool: 45.
- Template: 138 entries, 6259 tokens (chars / 4); 63 entries placed to break a cycle; entry nodes the parser could not find: 46. c4 places whose own entry and read set lie in the first quarter (entries 0..34): 4; in the first half (0..68): 7; c4 places without a template entry: 0.
- Record kind disagreeing with changed/new (record says new but parser finds the name at the base, or the reverse): 2.

## hono-pr02 (hono, many like places)

- Eligible places: 63 (func/new 34, method/new 29). Function nodes the count has without test or config: 69; dropped 6: not a code file 0, deleted at the end commit 0, parser did not find it 6, name found in more than one file it moved to 0, second node of the same function 0, found as something else (nested function) 0.
- Drawn c4: 33 (func/new 18, method/new 15); m1 within it: 16 (func/new 9, method/new 7); pool: 30.
- Template: 123 entries, 7108 tokens (chars / 4); 51 entries placed to break a cycle; entry nodes the parser could not find: 6. c4 places whose own entry and read set lie in the first quarter (entries 0..30): 4; in the first half (0..61): 4; c4 places without a template entry: 0.
- Record kind disagreeing with changed/new (record says new but parser finds the name at the base, or the reverse): 0.

## black-w2-4 (black, linked places)

- Eligible places: 172 (func/changed 26, func/new 72, method/changed 45, method/new 29). Function nodes the count has without test or config: 201; dropped 29: not a code file 0, deleted at the end commit 8, parser did not find it 0, name found in more than one file it moved to 0, second node of the same function 21, found as something else (nested function) 0.
- Drawn c4: 34 (func/changed 5, func/new 14, method/changed 9, method/new 6); m1 within it: 17 (func/changed 3, func/new 7, method/changed 4, method/new 3); pool: 138.
- Template: 261 entries, 13660 tokens (chars / 4); 145 entries placed to break a cycle; entry nodes the parser could not find: 1. c4 places whose own entry and read set lie in the first quarter (entries 0..65): 3; in the first half (0..130): 6; c4 places without a template entry: 0.
- Record kind disagreeing with changed/new (record says new but parser finds the name at the base, or the reverse): 0.

## black-pr11 (black, places that need thought)

- Eligible places: 10 (func/changed 1, func/new 5, method/changed 4). Function nodes the count has without test or config: 10; dropped 0: not a code file 0, deleted at the end commit 0, parser did not find it 0, name found in more than one file it moved to 0, second node of the same function 0, found as something else (nested function) 0.
- Drawn c4: 10 (func/changed 1, func/new 5, method/changed 4); m1 within it: 10 (func/changed 1, func/new 5, method/changed 4); pool: 0.
- Template: 11 entries, 186 tokens (chars / 4); 7 entries placed to break a cycle; entry nodes the parser could not find: 0. c4 places whose own entry and read set lie in the first quarter (entries 0..2): 2; in the first half (0..5): 2; c4 places without a template entry: 0.
- Record kind disagreeing with changed/new (record says new but parser finds the name at the base, or the reverse): 0.

## black-pr01 (black, many like places)

- Eligible places: 205 (func/changed 98, func/new 14, method/changed 84, method/new 9). Function nodes the count has without test or config: 230; dropped 25: not a code file 0, deleted at the end commit 19, parser did not find it 6, name found in more than one file it moved to 0, second node of the same function 0, found as something else (nested function) 0.
- Drawn c4: 33 (func/changed 16, func/new 2, method/changed 14, method/new 1); m1 within it: 16 (func/changed 8, func/new 1, method/changed 7); pool: 172.
- Template: 287 entries, 31470 tokens (chars / 4); 201 entries placed to break a cycle; entry nodes the parser could not find: 11. c4 places whose own entry and read set lie in the first quarter (entries 0..71): 2; in the first half (0..143): 2; c4 places without a template entry: 0.
- Record kind disagreeing with changed/new (record says new but parser finds the name at the base, or the reverse): 0.

## core-w2-4 (core, places that need thought)

- Eligible places: 154 (func/changed 21, func/new 115, method/new 18). Function nodes the count has without test or config: 204; dropped 50: not a code file 0, deleted at the end commit 36, parser did not find it 2, name found in more than one file it moved to 0, second node of the same function 12, found as something else (nested function) 0.
- Drawn (m1): 25 (func/changed 3, func/new 19, method/new 3).
- Record kind disagreeing with changed/new (record says new but parser finds the name at the base, or the reverse): 12.

## core-pr09 (core, linked places)

- Eligible places: 283 (func/changed 258, method/changed 25). Function nodes the count has without test or config: 290; dropped 7: not a code file 0, deleted at the end commit 0, parser did not find it 4, name found in more than one file it moved to 0, second node of the same function 3, found as something else (nested function) 0.
- Drawn (m1): 25 (func/changed 23, method/changed 2).
- Record kind disagreeing with changed/new (record says new but parser finds the name at the base, or the reverse): 0.

