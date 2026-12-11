# Hand-back: job e1 (run jsm2-r1)

Printed by the program from `facts.jsonl` and `row.json`; every line below is a kept fact.

- Whole check: **did not pass; nothing was handed back**.
- Places accepted: 13. Generations: 3. Waves: 8.
- The model look caught 22 of 22 planted faults; it counted as a look in this job.

## Not done

- `checker/types.go#func isArray`: failed three tries; last: it failed the program's look (tests):
- `checker/types.go#func isMap`: failed three tries; last: it failed the program's look (tests):
- `checker/types.go#func isStruct`: failed three tries; last: it failed the program's look (tests):
- `docgen/docgen.go#func Context.use`: failed three tries; last: it failed the program's look (tests):

## Places written

- `builtin/builtin.go#func init` (func changed)
- `builtin/lib.go#func Concat` (func new)
- `checker/checker.go#func checker.BinaryNode` (method changed)
- `checker/checker.go#func checker.MemberNode` (method changed)
- `checker/checker.go#func checker.UnaryNode` (method changed)
- `checker/info.go#func FieldIndex` (func changed)
- `checker/types.go#func isFunc` (func changed)
- `conf/types_table.go#func FieldsFromStruct` (func changed)
- `docgen/docgen.go#func CreateDoc` (func changed)
- `internal/deref/deref.go#func Deref` (func new)
- `internal/deref/deref.go#func Type` (func new)
- `internal/deref/deref.go#func Value` (func new)
- `vm/runtime/runtime.go#func Fetch` (func changed)

## Cost against the floors (D122)

- Tokens: {"cache_read":1936792,"cache_write":415983,"input":736,"output":129021,"sum":2482532}
- Charge (weekly-meter points, design weights): 0.1878
- Floors: {"U_tokens":15907,"W_tokens":4690,"charge_floor_writing":0.0015008,"depth":1,"fresh_floor":29977,"looks_tokens":9380,"places":17,"time_floor_ms":20000,"time_floor_note":"depth x one request (20 s assumed until measured) + one whole check over 1 module(s), not counted here"}
