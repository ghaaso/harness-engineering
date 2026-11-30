# The reader crate: design given to its builder (U-01, FM-06)

Written by the level 1 development session before the port. The types are in `src/model.rs`; the builder fills the
bodies. The JavaScript is the truth: `docs/program/monitor/build/snapshot.mjs` (the read step),
`docs/program/monitor/round9/tool/live/convert.mjs` (`toToolData`, `hookLine`, `readHookLogs`),
`docs/program/monitor/round9/tool/live/asks.mjs` (`lastAsk`, `readAsks`), run together as
`docs/program/monitor/round9/migration/checks/today-reader.mjs` runs them. Only what reaches `toToolData`'s result is
ported (the server uses nothing else of the read step); the rest of snapshot.mjs (orphans, folders, harness, rules
text, the hook table) is left out.

## The program
`reader --now <epoch ms> --home <dir> --repo <dir> --logs <dir>` writes the `ToolData` JSON to stdout (through
`std::io::Write`; `print!` is denied) and exits 0; any error goes to stderr through `std::io::Write` and the exit code is 1
(`main` returns `ExitCode`; `process::exit` is denied). Sessions are read from every folder under `<home>/.claude/projects`
(as today-reader.mjs passes them); hook logs from `<logs>/*.jsonl`; `<repo>` is where the read step looks for
`library/INDEX.md` and `.claude/settings.json`. "Now" is fixed by `--now`: it is `made`, the conversion's `now`, and the
asks' `sinceMs` is `now - 48 h`. The program never starts node (FM-09).

## Modules and signatures (bodies by the builder)
```rust
// model.rs   the types (given)
// embedded.rs  the inputs the JavaScript reads from its own folders, embedded with include_str! from their
//              repository paths (no copies): round8/clickable/shared/data.js (strip the leading comment and
//              `window.TOOL_DATA = `, and the trailing `;`, then parse), build/round3/harness-parts.json,
//              build/round3/rules.json (only if a ported field depends on it)
pub struct Replay { pub parts: Vec<serde_json::Value>, pub tags: BTreeMap<String, String> }
pub fn replay() -> Result<Replay, ReadError>;
pub struct PartsIndex { /* places, place index, per-part matchers compiled from harness-parts.json */ }
pub fn parts_index() -> Result<PartsIndex, ReadError>;
// transcript.rs  readTranscript, placeCall, touchParts, visitsOf: one transcript file to what SnapSession needs
pub fn read_transcript(path: &Path, sid: &str, ctx: &TranscriptCtx, parts: &PartsIndex) -> Transcript;
// snapshot.rs  the read step: sessions, helpers (subagents/*.meta.json + .jsonl), parents, base, slim
pub fn read_snapshot(sources: &Sources, now_ms: f64, parts: &PartsIndex) -> Result<Snapshot, ReadError>;
// asks.rs
pub fn last_ask(file: &Path) -> Option<LastAsk>;
pub fn read_asks(sessions: &[SnapSession], store: &Path, since_ms: f64) -> BTreeMap<String, LastAsk>;
// hooks.rs
pub fn hook_line(name: &str, line: &serde_json::Value) -> Option<HookLine>;
pub fn read_hook_logs(dir: &Path) -> Vec<HookLine>;
// convert.rs
pub fn to_tool_data(snap: &Snapshot, replay: &Replay, hooks: &[HookLine], asks: &BTreeMap<String, LastAsk>, now_ms: f64) -> ToolData;
// js.rs  the JavaScript semantics below, each with its own tests
// error.rs  pub enum ReadError { Io { path: PathBuf, source: std::io::Error }, Json { what: String, source: serde_json::Error }, Regex { pattern: String, message: String } }
//           with Display and std::error::Error (no extra crate needed for this)
```
Ids and indices between structures, not references; no `Rc<RefCell>`, no `Box::leak`, no `Arc<Mutex>` (FM-06.mask).
Dependencies: `serde` (derive), `serde_json`, `fancy-regex` (one pattern of harness-parts.json uses a lookahead,
`(?!briefs/)`; plain `regex` cannot run it), `chrono` (local time, see below). Nothing else without a reason in the report.

## JavaScript semantics to match (each is a known parity trap; FM-01, FM-04, FM-11)
1. `Math.round(x)` is `floor(x + 0.5)` (half toward +infinity), not Rust's `round` (half away from zero). `r1(x)` =
   `Math.round(x * 10) / 10`.
2. `.slice(0, n)` and `.length` count UTF-16 code units; cut strings the same way (never in the middle of a pair is
   what JavaScript does not promise either: match it, then make the result valid UTF-8).
3. Local time: `BASE_MS` is 2026-11-18 00:00 in the PC's local zone; "today" is local midnight of `now`
   (`setHours(0,0,0,0)`); day labels are `en-GB` short weekday, day, short month ("Tue 24 Nov") in local time.
4. `undefined` keys are dropped by `JSON.stringify`, `null` is kept (see `PlanItem`, `Event.kind`, `Event.n`).
5. Falsy defaults: `x || d` takes `d` for 0, empty string, null, undefined and NaN.
6. `Math.max()` of nothing is -Infinity and `Math.min()` of nothing is Infinity (an empty fixture: `base`);
   `JSON.stringify` writes Infinity and NaN as `null`.
7. `Array.prototype.sort` is stable; port each comparator as written (`a - b` on numbers).
8. `Date.parse` of the transcripts' ISO times; a missing time is 0; a bad one is NaN and compares false.
9. Regexes from harness-parts.json are compiled with the flags they carry there (`im` for paths); `\s`, `\w` and
   case-folding as JavaScript has them for ASCII.
10. JSON lines: one bad line is skipped and counted, never the file (FM-11); strip a BOM and `\r`; decode lossily.
11. A session or helper id is the first 8 (helpers: 6) characters, as `short` and `slice(0, 6)` take them.

## Done when (step 1.1 of PLAN.md)
The data check passes on the release program against the oracle in `C:/rust-work/oracle/` (no fact of today's reader
missing or different; more allowed) and fails on a damaged copy; the row's checks pass (`run.mjs --level 1 --only
<ids>`); `targets.json` `build.readerCmd` names the release program with `{now} {home} {repo} {logs}`.
