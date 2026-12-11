# Hand-back: job e1 (run jsm-r1)

Printed by the program from `facts.jsonl` and `row.json`; every line below is a kept fact.

- Whole check: **did not pass; nothing was handed back**.
- Places accepted: 10. Generations: 3. Waves: 10.
- The model look caught 18 of 18 planted faults; it counted as a look in this job.

## Not done

- `checker/checker.go#func checker.BinaryNode`: failed three tries; last: it failed the program's look (tests):
- `checker/types.go#func isArray`: failed three tries; last: it failed the program's look (tests):
- `checker/types.go#func isMap`: failed three tries; last: it failed the program's look (tests):
- `checker/types.go#func isStruct`: failed three tries; last: it failed the program's look (tests):
- `vm/runtime/runtime.go#func Fetch`: failed three tries; last: it failed the program's look (tests):

## Places written

- `builtin/lib.go#func registerConcat` (func new)
- `checker/checker.go#func checker.MemberNode` (method changed)
- `checker/checker.go#func checker.UnaryNode` (method changed)
- `checker/info.go#func FieldIndex` (func changed)
- `checker/types.go#func isFunc` (func changed)
- `conf/types_table.go#func FieldsFromStruct` (func changed)
- `docgen/docgen.go#func Context.use` (method changed)
- `docgen/docgen.go#func CreateDoc` (func changed)
- `internal/deref/deref.go#func Type` (func new)
- `internal/deref/deref.go#func Value` (func new)

## Cost against the floors (D122)

- Tokens: {"cache_read":1591025,"cache_write":607331,"input":712,"output":137487,"sum":2336555}
- Charge (weekly-meter points, design weights): 0.3502
- Floors: {"U_tokens":15687,"W_tokens":4390,"charge_floor_writing":0.0014048,"depth":1,"fresh_floor":28857,"looks_tokens":8780,"places":15,"time_floor_ms":20000,"time_floor_note":"depth x one request (20 s assumed until measured) + one whole check over 1 module(s), not counted here"}
