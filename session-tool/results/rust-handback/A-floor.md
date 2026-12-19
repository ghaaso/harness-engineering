A-floor: done. `.claude/hooks/floor-gate.mjs` implements U5 as a Stop hook. Running `node --test .claude/hooks/floor-gate.test.mjs` passes 22 of 22, with a case each way for scope, needs, started, holds, the 20 limit, lane width, 8 in a row and internal error.
How it works: running helpers and widths come from the count gate itself (`count-gate.mjs --status`). A need counts as met when its last line in `.harness/landings.jsonl` has exit 0 or 6 and is not undone, or when `rust-handback/<need>.md` exists. A unit counts as started when it has a non-deny line in `unit-gate.jsonl` (field `unit`) or a meta description of `<kind>: Rust ... <unit>`.
Not done: not wired. The entry for `.claude/settings.json` goes under hooks.Stop:
{"hooks":[{"type":"command","command":"node .claude/hooks/floor-gate.mjs","timeout":30}]}
Refusals: none. Tokens: 0.70 M, 15 calls.
