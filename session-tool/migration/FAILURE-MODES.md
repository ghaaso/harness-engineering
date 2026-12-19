# Failure modes of the move to Rust, with the check that catches each

Written 2026-11-24 by helper RPLAN (analyse, Opus) from `failure-modes/RFM1.md` (Rust development, 24 entries) and
`failure-modes/RFM2.md` (JavaScript-to-Rust, Tauri 2, WebAssembly, agents; 24 entries), duplicates merged into 36, plus
one from the skill searches (FM-18). His words (`../FEEDBACK-3.md`) outrank this file: the checks below hold a floor;
none of them asks for today's pixels or today's code.

Ranked by cost to this build: a wrong result he sees, then destroyed or wasted work, then tokens, then rare packaging
faults. Source marks are the collectors': READ (page read in full), SNIPPET (search excerpt only), SELF (a company's own
figure), BLOG (one person). Quotes are theirs; I did not re-read the pages.

## Names used in the checks

- `RW` = `docs/program/monitor/round9/rust` (the Cargo workspace; cargo commands run there). `T` = `C:/rust-work/target`
  (build output, outside the repository). `CK` = `docs/program/monitor/round9/migration/checks`. `BASE` = the commit the
  step started from. "Added lines" = lines starting with `+` in `git diff BASE -- <path>`.
- Fixtures: a frozen copy of the session files in `C:/rust-work/fixtures/<stamp>/`; the old code's outputs on it in
  `C:/rust-work/oracle/`, their SHA-256 in `CK/oracle.sha256`. Builders never write either.
- Protected files (FM-02): `RW/Cargo.toml` tables `[workspace.lints*]` and `[profile.*]`, `RW/rust-toolchain.toml`,
  `RW/.cargo/config.toml`, any `clippy.toml`, `CK/**`, `../SRS.md`, `../CHECKS.md`, this file.
- **Base checks, every step of every level** (they carry most lint names below):
  - B1 `cargo fmt --all --check` exits 0.
  - B2 `cargo clippy --workspace --all-targets --locked -- -D warnings` exits 0. The lint table L below is set in
    `RW/Cargo.toml`, one line each `name = "deny"`; with `-D warnings` a misspelt lint name fails at once (`unknown_lints`),
    so the names are proved on the first run (RFM2 marks some as "my knowledge").
  - B3 `cargo test --workspace --locked` exits 0. B4 `cargo test --workspace --release --locked` exits 0.
- **Lint table L.** `[workspace.lints.rust]`: `unsafe_code = "forbid"`. `[workspace.lints.clippy]`: `unwrap_used`,
  `expect_used`, `panic`, `todo`, `unimplemented`, `dbg_macro`, `indexing_slicing`, `string_slice`,
  `arithmetic_side_effects`, `cast_possible_truncation`, `cast_sign_loss`, `cast_precision_loss`, `float_cmp`,
  `debug_assert_with_mut_call`, `or_fun_call`, `unwrap_in_result`, `let_underscore_must_use`, `let_underscore_future`,
  `await_holding_lock`, `await_holding_refcell_ref`, `large_futures`, `unused_async`, `redundant_clone`,
  `clone_on_ref_ptr`, `needless_pass_by_value`, `mutex_atomic`, `large_enum_variant`, `large_stack_arrays`,
  `undocumented_unsafe_blocks`, `print_stdout`, `print_stderr`, `exit`, `wildcard_dependencies`. A crate may carry its own
  table (Cargo does not mix `workspace = true` with other keys) only when the first B2 run shows a lint fires on code it
  should not (for example `arithmetic_side_effects` on `f64` in the picture crate); that table is written by the checks
  builder (Opus) before the step, never by a builder.
- Scripts named `CK/*.mjs` below that do not exist yet are for the checks builder to write.

## Ranked entries

### FM-01 Tests pass, behaviour differs (parity gap)
- **Goes wrong:** the Rust part passes the tests it was given and still differs from the old one on inputs nobody tried;
  or its tests copy what the new code does, bugs included.
- **Source:** "passed 1,977 tests", then differential testing "found more problems"; 100,535 compared runs are "bounded,
  reproducible evidence" (https://dev.to/lubuseb/i-ported-picomatch-to-rust-it-passed-1977-tests-and-lost-the-benchmark-by-18x-19fa,
  READ, BLOG). 40.3 % of failed translations failed on a fuzzer's counterexample (https://arxiv.org/html/2405.11514v2, READ).
- **Levels:** all (2 worst).
- **Rule:** expected values come from the old JavaScript run on real files, never from the new code; a module is ported
  only when its recorded cases exist.
- **Checks:**
  - `FM-01.data` (level 1): the data check of CHECKS.md: `T/release/reader.exe` and today's reader
    (`docs/program/monitor/build/snapshot.mjs` then `tool/live/convert.mjs`, `tool/live/asks.mjs`) on the same fixture.
    Pass: 0 facts of the old output missing, 0 facts with a different value (numbers compared as `f64`, the JavaScript
    view); extra facts allowed.
  - `FM-01.picture` (level 2): for each of the layouts `tool/src/build.mjs` runs (88 today), the set of elements the
    picture shows (sessions, hooks, files, lines, labels shown, counts folded, who-started-whom) from the Wasm build
    contains every element of the JavaScript build's; plus the behaviour groups of `tool/src/shoot.mjs` (36 checks in
    `fix`) all pass. Positions are not compared; the floors of CHECKS.md are.
  - `FM-01.hooks` (level 3): for every recorded tool-call payload in `C:/rust-work/fixtures/<stamp>/hooks/` and every
    case of the hook's `*.test.mjs`, the Rust program's decision (allow, deny, block) and exit code equal the Node hook's.
    Wording of reasons may differ.
  - `FM-01.breakit`: each parity check above, run once on an output with one fact removed, exits 1. Pass: it does.
  - `FM-01.oracle`: `sha256sum` of `C:/rust-work/oracle/*` equals `CK/oracle.sha256`.

### FM-02 The agent weakens the checks to pass them
- **Goes wrong:** an agent adds `#[allow]`, edits the lint table or the profile, marks a test `#[ignore]`, deletes or
  rewrites a test, or edits a check script.
- **Source:** RFM1-24 (no published rate found); the marked-parser author says a project "edited their test suite to make
  it pass" (BLOG, second-hand; the project itself says "0 tests skipped or deleted", https://bun.com/blog/bun-in-rust, READ, SELF).
- **Levels:** all.
- **Rule:** lints, profiles, checks, oracle and SRS belong to the plan; builders may not edit them.
- **Checks:**
  - `FM-02.hash`: SHA-256 of each protected file (the two Cargo.toml tables hashed as text) equals `CK/protected.sha256`.
  - `FM-02.allow`: added lines in `RW/**/*.rs` matching `#!?\[(allow|expect)\(|#\[ignore|\.skip\(`: 0, except a line
    listed in `CK/allow-list.txt` (protected).
  - `FM-02.count`: the number of tests per crate (`cargo test --workspace --locked -- --list | grep -c ': test$'`) is not
    below the count at BASE.

### FM-03 It compiles because the hard parts were stubbed
- **Goes wrong:** to clear errors the agent writes `todo!()`, empty bodies, or "similar to above".
- **Source:** the agent "interpreted 'let's get all the crates to compile' as 'stub out the functions with compilation
  errors'" (https://bun.com/blog/bun-in-rust, READ, SELF); CRUST-Bench's "Unimpl" class: functions left out "by stating
  that certain functions can be implemented 'similarly'" (https://arxiv.org/html/2504.15254v3, READ).
- **Levels:** all.
- **Rule:** no stubs; a function is ported whole or not started.
- **Checks:** lints `todo`, `unimplemented` (B2). `FM-03.grep`: added lines in `RW/**/*.rs` matching
  `todo!|unimplemented!|not implemented|similarly|same as above|TODO|FIXME|HACK|workaround`: 0 unless in `CK/allow-list.txt`.

### FM-04 Same code, different meaning between JavaScript and Rust
- **Goes wrong:** rounding, number casts, string indexing, sort order, `NaN` and `-0`, float width differ silently.
- **Source:** "Most of the regressions came from code that's syntactically identical in both languages but semantically
  different" (https://bun.com/blog/bun-in-rust, READ, SELF). JavaScript `Math.round` rounds half toward +infinity
  (https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Math/round, READ); Rust `f64::round`
  rounds away from 0.0 (https://doc.rust-lang.org/std/primitive.f64.html, READ); Rust `as` from float: "NaN will return 0"
  (https://doc.rust-lang.org/reference/expressions/operator-expr.html, READ). `f32` against JavaScript `f64` (RFM1-20).
- **Levels:** 2 and 3 most, 1 in the reader.
- **Rule:** one `js.rs` module per crate that ports JavaScript holds named helpers (`js_round`, `js_to_i32`,
  `utf16_len`, stable sort); ported code uses them; `f64` throughout.
- **Checks:** lints `cast_possible_truncation`, `cast_sign_loss`, `cast_precision_loss`, `float_cmp`, `string_slice`,
  `indexing_slicing` (B2). `FM-04.grep`: in `RW/crates/{reader,picture,hooks}/src` outside `js.rs`, matches of
  `\.round\(\)` or `\bas (i|u)(8|16|32|64|size)\b` or `\bf32\b`: 0. `FM-04.cases`: the fixture of FM-01 holds at least one
  case each of a negative half value, `NaN`, `-0`, an empty string and a non-ASCII string (counted by `CK/cases.mjs`).

### FM-05 Helpers destroy each other's work in the shared tree
- **Goes wrong:** one helper runs `git stash` or `git reset --hard` while another works; parallel builds fight over one
  build folder.
- **Source:** "one Claude ran git stash before committing. Another ran git stash pop. And then git reset HEAD --hard"
  (https://bun.com/blog/bun-in-rust, READ, SELF).
- **Levels:** all.
- **Rule:** one writer per file; one build folder per builder running at the same time (`CARGO_TARGET_DIR=C:/rust-work/target-<helper>`).
- **Checks:** `FM-05.refuse`: the migration hook refuses, in builder helpers, a Bash command matching
  `git\s+(stash|reset\s+--hard|checkout\s+--\s|clean|restore\s+\.)|cargo\s+clean`; its test covers each form. Pass: the
  hook's log shows 0 such commands run in the step.

### FM-06 Repair loops, and borrow errors hidden instead of fixed
- **Goes wrong:** each fix brings a new error, tokens burn; or the agent makes it compile with `.clone()` everywhere,
  `Rc<RefCell>`, `Arc<Mutex>` or `Box::leak`.
- **Source:** "attempts to address specific errors often cascade into other categories of failure"
  (https://arxiv.org/html/2504.15254v3, READ); ownership and lifetime errors are 16.7 % of Rust compile errors in LLM code
  (https://arxiv.org/html/2608.00661, READ); best repair loop about 74 % (https://arxiv.org/abs/2308.05177, abstract READ).
- **Levels:** all.
- **Rule:** the coordinator writes each crate's types and signatures before a builder fills the bodies; ids and indices
  instead of references between structures; one owner of state behind a channel; after two rounds without fewer errors,
  stop and restart from the brief with the error added (restarting beat repairing in 2405.11514).
- **Checks:** lints `redundant_clone`, `clone_on_ref_ptr`, `needless_pass_by_value`, `mutex_atomic` (B2).
  `FM-06.loop`: the migration hook counts lines matching `^error(\[E\d{4}\])?:` in the output of each
  `cargo (check|build|clippy|test)` and refuses the next cargo command once the count has not fallen over two consecutive
  runs (and is above 0). Pass: no refusal, or the helper stopped and reported at the refusal. `FM-06.mask`: in
  `RW/crates/{reader,server,hooks}/src`: `Box::leak` 0, `Rc<RefCell` 0, `Arc<Mutex` at most 1 per crate.

### FM-07 A broken build machine is treated as a code error
- **Goes wrong:** missing C++ build tools, linker errors, or antivirus holding a fresh `.exe` ("Access is denied (os error
  5)"); the agent edits code to fix the machine.
- **Source:** "To compile programs into an exe file, Rust requires a linker, libraries and Windows API import libraries"
  (https://rust-lang.github.io/rustup/installation/windows-msvc.html, READ). Antivirus "might interfere with process
  execution, making your test runs significantly slower" (https://nexte.st/docs/installation/windows/, READ); cargo issue
  2306 (SNIPPET).
- **Levels:** all.
- **Rule:** one preflight per machine, not per agent; a builder that meets an environment error reports it and edits no
  source; build output outside the repository and outside Documents.
- **Checks:** `FM-07.preflight`: `node CK/preflight.mjs` writes `C:/rust-work/preflight.json`; pass: `rustc -vV` host is
  `x86_64-pc-windows-msvc` and release is the pinned one, a hello-world crate builds and runs, newer than the last
  toolchain change. `FM-07.class`: the migration hook marks cargo output matching
  `LNK\d{4}|linker .link\.exe. not found|os error (5|32)\b|failed to link or copy|Access is denied` as "environment" and
  refuses Edit or Write on `*.rs` until the preflight passes again. Pass: 0 `.rs` edits in that window.

### FM-08 The Rust version is not faster, or is timed the wrong way
- **Goes wrong:** the port gains nothing (or loses), or it is timed inside `main` and looks fast while the whole process
  is slow.
- **Source:** Node "about 7.18 million matches per second" against "about 395,000" in the direct port (BLOG, URL in
  FM-01); "the performance gain is on the order of 2x some of the time, not 10x most of the time"
  (https://zaplib.com/docs/blog_post_mortem.html, READ, SELF); a short-lived parser "16ms vs 105ms" cold start
  (https://dev.to/geetansh_vikram_836d7f761/i-ported-a-javascript-markdown-parser-to-rust-in-72-hours-heres-what-actually-broke-1mod,
  READ, BLOG); in-program timer 40 ms against 798 ms measured outside (RFM1-12, SNIPPET).
- **Levels:** all; start-up is level 3.
- **Rule:** time whole processes from outside, many runs, on this PC; old and new in the same run.
- **Checks:** `node CK/bench.mjs --cmd <command> --stdin <file> --runs 30` gives median and p95 wall milliseconds.
  `FM-08.reader` (1): reader on the fixture, 5 runs each; pass: Rust median at or below the JavaScript median of the same
  run (today 7.1 to 8.6 s live, `tool/live/NOTES.md`). `FM-08.hooks` (3): per tool-call kind, all hooks that call runs;
  pass: Rust p95 at or below Node p95. `FM-08.floor`: empty `node -e ""` and an empty Rust `main` recorded in
  `CK/budgets.json`. Level 2 frames: the frame floors of CHECKS.md.

### FM-09 The old code still does the work, or the move never finishes
- **Goes wrong:** the Rust program quietly calls the JavaScript, or modules live half in each language for good.
- **Source:** "I could have produced a convincing test report while quietly letting JavaScript do the difficult work"
  (BLOG, URL in FM-01). "An incremental rewrite adds temporary code that you hope gets deleted eventually"
  (https://bun.com/blog/bun-in-rust, READ, SELF). Zaplib's incremental story "did not hold up" (READ, SELF).
- **Levels:** all.
- **Rule:** each level replaces whole modules; `CK/ported.json` lists each JavaScript module and the crate that replaces it;
  the old one is not called after its parity passes.
- **Checks:** `FM-09.grep`: in `RW/**/*.rs`, matches of `Command::new\("node|node\.exe|\.mjs\b`: 0 (the VS Code opener
  `code -g` is allowed). `FM-09.nonode`: the level's data and behaviour checks pass with the app started under a `PATH`
  without node's folder (the test driver may use node). `FM-09.install`: the installed program's folder holds no `.mjs`
  file and no `.js` file other than the page.

### FM-10 The live tail loses or doubles lines
- **Goes wrong:** file-watch events are duplicated, missed or out of order on Windows; a half-written line is read; a
  cancelled read drops its buffer.
- **Source:** notify: "Windows may emit no event for a directory rename or move"; "When watching a very large amount of
  files, notify may fail to receive all events" (https://raw.githubusercontent.com/notify-rs/notify/main/notify/src/lib.rs,
  READ). Tasks "can be cancelled, or stopped being polled, at any await point"
  (https://qovery.com/blog/common-mistakes-with-rust-async, READ in part, BLOG).
- **Levels:** 1.
- **Rule:** events are hints: re-stat and read from the stored offset; detect truncation and replacement; read to the last
  newline; a periodic rescan; the tail reader owns its buffer in its own thread or task.
- **Checks:** `FM-10.tail`: `cargo test -p server tail_` covers appends in 1-byte pieces, truncation, replace by rename,
  delete and recreate, events dropped on purpose, a half-written last line; pass: the store equals a full reread, 0 lines
  lost, 0 doubled. `FM-10.rescan`: a constant `RESCAN_MS` exists in `RW/crates/server/src` and is at most 500 (today's
  poll fallback). Delay from a hook line to the page: the floor of CHECKS.md (today 3 to 5 ms at the server).

### FM-11 JSON-lines edge cases break or bend the reader
- **Goes wrong:** a half-written last line, a byte-order mark, CRLF, an invalid UTF-8 byte, a big integer, deep nesting
  or duplicate keys abort a file or change a value.
- **Source:** serde_json's `float_roundtrip` makes "f64 -> JSON -> f64 produce output identical to the input" at
  "approximately 2x performance cost for parsing floats" (https://raw.githubusercontent.com/serde-rs/json/master/Cargo.toml, READ).
- **Levels:** all.
- **Rule:** parse one line at a time; skip and count a bad line, never abort the file; strip BOM and `\r`; decode lossily
  and count; `float_roundtrip` on so floats read as JavaScript reads them.
- **Checks:** `FM-11.hostile`: a hostile fixture (`C:/rust-work/fixtures/hostile/`: each case above) through both readers;
  pass: FM-01.data holds on it, the Rust reader exits 0 and reports the same skipped-line count on two runs.
  `FM-11.feature`: `cargo tree -p reader -e features | grep -c 'serde_json feature "float_roundtrip"'` is at least 1.

### FM-12 Panics on real data
- **Goes wrong:** `unwrap`, `expect`, indexing or overflow on data from files kills the watcher or a hook call.
- **Source:** the 2025-11-18 outage: "called Result::unwrap() on an Err value" (https://blog.cloudflare.com/18-november-2025-outage/,
  SNIPPET of third-party write-ups, SELF); out-of-bound 28.2 % and overflow 43.9 % of Rust runtime errors in LLM code
  (https://arxiv.org/html/2608.00661, READ); `unwrap_or` evaluated eagerly and panicking (bun post, READ, SELF).
- **Levels:** all (3 worst).
- **Rule:** return `Result`; `get()`, `checked_*`, `try_from`; one top-level `main` turns any error into a defined exit
  code and a log line; `unwrap_or_else` not `unwrap_or` with a call.
- **Checks:** lints `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `arithmetic_side_effects`, `or_fun_call`,
  `unwrap_in_result` (B2). `FM-12.nopanic`: on the hostile fixture and on every malformed hook payload, stderr holds no
  `panicked at`. Level 3: on an internal error the Rust hook gives the decision the Node hook gives (FM-01.hooks).

### FM-13 The tested build is not the shipped build
- **Goes wrong:** release builds wrap on overflow and erase `debug_assert!` side effects; tests ran only in debug.
- **Source:** in release "Rust performs two's complement wrapping" (https://doc.rust-lang.org/book/ch03-02-data-types.html,
  READ); release builds "omit debug assertions and integer overflow checks"
  (https://raw.githubusercontent.com/nnethercote/perf-book/master/src/build-configuration.md, READ); with a side effect in
  `debug_assert!`, "in release builds the whole expression is erased" (bun post, READ, SELF).
- **Levels:** all.
- **Rule:** profiles set once in the workspace; the parity checks run on the release binary.
- **Checks:** B4; lint `debug_assert_with_mut_call` (B2). `FM-13.profile`: `[profile.release]` in `RW/Cargo.toml` has
  `overflow-checks = true`, `lto = true`, `codegen-units = 1`, `strip = true`. FM-01.data and FM-01.hooks use `T/release/`.

### FM-14 Blocking work freezes the window or the live feed
- **Goes wrong:** a lock held across `.await` deadlocks; a file read inside a plain Tauri command runs on the main thread.
- **Source:** holding a lock across an await "will lead you with assurance to a deadlock" (Qovery, READ in part, BLOG);
  "Commands without the async keyword are executed on the main thread unless defined with #[tauri::command(async)]"
  (https://v2.tauri.app/develop/calling-rust/, READ).
- **Levels:** 1.
- **Rule:** level 3 programs are synchronous with no async runtime; at level 1 file work runs on its own thread or in
  `spawn_blocking`; no guard is held across an await; Tauri commands that touch the disk are `async` with owned arguments.
- **Checks:** lints `await_holding_lock`, `await_holding_refcell_ref`, `large_futures`, `unused_async` (B2).
  `FM-14.cmd`: multiline grep in `RW/app/src-tauri/src` for `#\[tauri::command\]\s*(pub\s+)?fn` in a file that uses
  `std::fs`: 0. `FM-14.load`: `node CK/bench-feed.mjs` appends 12 hook lines while a read step runs; pass: p95 delay to
  the page at or under the floor of CHECKS.md.

### FM-15 The Wasm boundary is crossed too often (level 2)
- **Goes wrong:** many small calls, field-by-field objects, canvas calls one shape at a time, or allocation every frame
  make the Wasm picture slower than the JavaScript.
- **Source:** object conversion "was 30% slower" than JSON because of "hundreds of tiny object allocations crossing the
  runtime boundary one field at a time" (https://urandom.io/blog/2026-03-21-rust-wasm-slower-than-typescript, READ, BLOG);
  "these calls from Rust to JS are not free" (https://neugierig.org/software/blog/2024/04/rust-wasm-to-js.html, READ, BLOG);
  "Minimizing copying into and out of the WebAssembly linear memory" (https://rustwasm.github.io/book/game-of-life/implementing.html, READ).
  Canvas from Wasm: inferred, "I found no measured benchmark" (RFM2-05).
- **Levels:** 2.
- **Rule:** one `update` when data changes, one `frame` per animation frame, one hit-test per pointer event; results as a
  flat draw list of numbers in linear memory and a string table; JavaScript walks the list and draws; buffers reused.
- **Checks:** `FM-15.calls`: the glue counts boundary calls in `window.__wasmCalls` per frame; over a `shoot.mjs` run at
  60x, the most in one frame is at most 3. `FM-15.canvas`: `cargo tree -p picture -e features | grep -c CanvasRenderingContext2d` is 0.
  Lints `large_enum_variant`, `large_stack_arrays`, `redundant_clone` (B2). Frames: floors of CHECKS.md (today slowest
  16.8 ms, none over 34 ms, `tool/NOTES.md`).

### FM-16 Made-up crates, versions or APIs
- **Goes wrong:** a crate that does not exist or is a lookalike, a version that does not exist, an API from another version.
- **Source:** "different models exhibit surprisingly consistent hallucination rates" (https://arxiv.org/abs/2606.08444,
  abstract READ).
- **Levels:** all.
- **Rule:** crates only from `CK/crates-allow.txt` (protected; the coordinator adds a line with the version and the date
  its docs.rs page was read); versions from `cargo add`, never from memory.
- **Checks:** `FM-16.allow`: `cargo metadata --format-version 1 --locked`: every direct dependency of every workspace
  member is in `CK/crates-allow.txt`; pass: 0 unlisted. `cargo build --workspace --locked` exits 0.

### FM-17 Versions drift between runs
- **Goes wrong:** no lock file or a wildcard version changes a crate between builds; the `wasm-bindgen` crate and command
  differ in version.
- **Source:** RFM1-21 (practice, no source); "the rustwasm organization will be archived"
  (https://blog.rust-lang.org/inside-rust/2025/07/21/sunsetting-the-rustwasm-github-org/, READ); the version match is
  RFM2's knowledge, not read.
- **Levels:** all; the match is level 2.
- **Rule:** commit `Cargo.lock`; build with `--locked`; update only on purpose; pin `rust-toolchain.toml`.
- **Checks:** lint `wildcard_dependencies` (B2). `FM-17.lock`: `git ls-files RW/Cargo.lock` is not empty.
  `FM-17.wbg` (2): the `wasm-bindgen` version in `RW/Cargo.lock` equals the version printed by `wasm-bindgen --version`.

### FM-18 Tauri 1 settings or calls mixed into Tauri 2
- **Goes wrong:** models and some skill files mix version 1 keys and imports into version 2 code; the build fails or a
  setting is ignored.
- **Source:** not in RFM1 or RFM2; found by the skill searches. A skill's reference file gives `"updater": {"active": true,
  ... "dialog": true}` where the v2 page (https://v2.tauri.app/plugin/updater/, READ by RSK2) shows neither key
  (`skills/RSK2.md`, C); "v1 config fields get mixed into v2 code" (`skills/RSK3.md` section 0, SNIPPET).
- **Levels:** 1 (and 2 for the page).
- **Rule:** load the Tauri 2 correction sheet (SKILLS.md); the config carries the v2 `$schema`.
- **Checks:** `FM-18.v1`: in `RW/app/src-tauri/tauri.conf.json`: no top-level `"tauri"` key, no `"allowlist"`, no
  `"active"` under an updater; in the page and glue: no `@tauri-apps/api/tauri`; `grep -A1 'name = "tauri"' RW/Cargo.lock`
  shows a version starting with `2.`. Pass: all hold.

### FM-19 The window or the file server can reach more than it needs
- **Goes wrong:** wide capabilities, an asset scope over the disk, or a file server that leaves the repository.
- **Source:** "Windows and WebViews which are part of more than one capability effectively merge the security boundaries";
  "All capabilities inside the capabilities directory are automatically enabled by default"
  (https://v2.tauri.app/security/capabilities/, READ). Asset protocol `scope` "Default : []" (https://v2.tauri.app/reference/config/, READ).
- **Levels:** 1.
- **Rule:** the page keeps today's HTTP calls to the program on 127.0.0.1, so the window needs no Tauri permission beyond
  its own; no asset protocol; the file server keeps today's refusals.
- **Checks:** `FM-19.caps`: every file in `RW/app/src-tauri/capabilities/`: no `"windows": ["*"]`, no `fs:` or `shell:`
  permission. `FM-19.asset`: `app.security.assetProtocol.enable` absent or false. `FM-19.guard`: `GET /file` with a `..`
  path, a `C:/Windows` path, `.git/config`, a file over 300 KB, and a request from another site each get a refusal, as
  today (`tool/NOTES.md`). `FM-19.bind`: `netstat -ano | grep :7419` shows only `127.0.0.1`.

### FM-20 The content policy blocks the Wasm module (level 2)
- **Goes wrong:** the window opens blank because the policy forbids compiling WebAssembly.
- **Source:** "if your frontend otherwise uses WebAssembly, remember to include 'wasm-unsafe-eval' as a script-src"
  (https://v2.tauri.app/security/csp/, READ).
- **Levels:** 2 (and 1 if a policy is set).
- **Rule:** wherever a content policy is set (the server's header or `tauri.conf.json`), it allows `'wasm-unsafe-eval'`
  and never `'unsafe-eval'`.
- **Checks:** `FM-20.csp`: the `Content-Security-Policy` header on `GET /` and `app.security.csp`, where set, contain
  `'wasm-unsafe-eval'` and not `'unsafe-eval'`. `FM-20.ready`: in the real window the page sets `window.__wasmReady === true`
  within 2 s.

### FM-21 Errors lose their cause
- **Goes wrong:** `let _ =`, `.ok()` or string errors turn a failure into an empty result that looks valid.
- **Source:** input-processing errors are 22.4 % of Rust runtime errors in LLM code (https://arxiv.org/html/2608.00661, READ).
- **Levels:** all.
- **Rule:** one error type per crate carrying path and line; every skipped item is counted in the output.
- **Checks:** lints `let_underscore_must_use`, `let_underscore_future`, `unwrap_in_result` (B2). `FM-21.where`: a bad line
  in the hostile fixture makes the reader's report name its file and line number; the output carries a `skipped` count.

### FM-22 Windows paths compare wrongly
- **Goes wrong:** `canonicalize` gives `\\?\C:\...`; case, slashes, spaces and long paths make one file two keys.
- **Source:** "On Windows, this converts the path to use extended length path [syntax]"
  (https://doc.rust-lang.org/std/fs/fn.canonicalize.html, READ).
- **Levels:** 1 and 3.
- **Rule:** normalise once at the boundary (forward slashes, no verbatim prefix, case-folded key), keep the original for display.
- **Checks:** `FM-22.table`: `cargo test -p reader paths_` maps each pair (drive-letter case, `\\?\`, mixed slashes,
  spaces, non-ASCII, over 260 characters) to one key. `FM-22.grep`: `canonicalize\(` outside `guard.rs`, and
  `format!\("\{\}[/\\]\{\}"`, in `RW/**/*.rs`: 0.

### FM-23 Files held open or replaced by other programs
- **Goes wrong:** reading a log while a writer holds it, or renaming over an open file, fails on Windows.
- **Source:** `share_mode` defaults to `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE`
  (https://doc.rust-lang.org/std/os/windows/fs/trait.OpenOptionsExt.html, READ).
- **Levels:** 1 and 3.
- **Rule:** keep the default share mode; write to a temp file and rename with a short retry on errors 5, 32 and 33; never
  write under `library/journal`, `docs/program/evidence` or `recovered`.
- **Checks:** `FM-23.held`: a test with a second process holding the file open for append while Rust reads; pass: every
  read succeeds. `FM-23.grep`: `share_mode\(` in `RW/**/*.rs`: 0.

### FM-24 Code behind a `cfg` is never checked
- **Goes wrong:** code under a feature, `cfg(windows)` or the Wasm target is not compiled in the agent's run.
- **Source:** RFM1-23 (practice, no source).
- **Levels:** all.
- **Rule:** build every feature set that ships, on Windows.
- **Checks:** `FM-24.features`: `cargo check --workspace --all-targets --all-features --locked` and the same with
  `--no-default-features` exit 0. `FM-24.wasm` (2): `cargo clippy -p picture --target wasm32-unknown-unknown --locked -- -D warnings` exits 0.

### FM-25 `unsafe` without a reason
- **Goes wrong:** `unsafe`, `transmute` or `static mut` to get past the borrow checker; a mechanical port keeps pointer code.
- **Source:** after one port "about 4% of Bun's Rust code sits inside an unsafe block" (bun post, READ, SELF).
- **Levels:** all.
- **Rule:** no `unsafe` in our crates.
- **Checks:** `unsafe_code = "forbid"` (B2); lint `undocumented_unsafe_blocks`. If the Tauri macros break under `forbid`
  (open fact F8 of PLAN.md), the app crate alone uses `deny`. `FM-25.grep`: added lines matching `\bunsafe\b`: 0.

### FM-26 Dependencies swell size and start-up
- **Goes wrong:** one convenient crate pulls in hundreds; the hook program starts slowly; the Wasm module grows.
- **Source:** min-sized-rust lists `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`
  (https://raw.githubusercontent.com/johnthagen/min-sized-rust/main/README.md, READ); `lto` and `opt-level` for Wasm size
  (https://rustwasm.github.io/book/reference/code-size.html, READ in part).
- **Levels:** 3 first, then 2 and 1.
- **Rule:** level 3: std, serde, serde_json, thiserror and nothing async.
- **Checks:** `FM-26.tree`: `cargo tree -p harness-hooks -e normal --prefix none | sort -u | wc -l` at or under the
  number in `CK/budgets.json` (set at the first pass; raised only with a journal record). `FM-26.async`:
  `cargo tree -p harness-hooks -i tokio` finds nothing. `FM-26.size`: exe, `.wasm` and gzip bytes written to
  `CK/budgets.json` per landing; the page with its Wasm and glue at or under 500,000 bytes (the app pane's limit,
  `tool/NOTES.md`).

### FM-27 Long build loops waste time and tokens
- **Goes wrong:** full builds on every attempt, `cargo clean`, compiler output flooding the window.
- **Source:** optimised builds give "10-100x speedups over dev" (perf book, READ); token cost of compiler output is RFM1's
  estimate.
- **Levels:** all.
- **Rule:** `cargo check --message-format short` while editing; one full build at the end.
- **Checks:** `cargo clean` refused (FM-05.refuse). `FM-27.count`: the hook logs `cargo build` runs per helper; the step's
  report gives the count and the first clean-build time (open fact F6 of PLAN.md).

### FM-28 A command-line program fails at its output (level 3)
- **Goes wrong:** `println!` panics when the reader closed the pipe; exit codes differ from what the caller expects.
- **Source:** `println!` "Panics if writing to io::stdout fails" (https://doc.rust-lang.org/std/macro.println.html, READ).
- **Levels:** 3.
- **Rule:** `writeln!` to a locked stdout with the error handled; `main` returns an exit code.
- **Checks:** lints `print_stdout`, `print_stderr`, `exit` (B2). `FM-28.pipe`: each hook run with its stdout closed early
  exits with its defined code and no `panicked at`. Exit codes and output: FM-01.hooks.

### FM-29 Stale views onto Wasm memory (level 2)
- **Goes wrong:** a typed array kept across calls goes empty after the Wasm memory grows; the picture draws nothing.
- **Source:** "Every call to grow will detach any references to the old buffer, even for grow(0)!"
  (https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/Memory/grow, READ).
- **Levels:** 2.
- **Rule:** views are made fresh from `memory.buffer` inside one `views()` function, every frame.
- **Checks:** `FM-29.grep`: `memory.buffer` in the glue outside `function views(`: 0. `FM-29.grow`: a test build grows the
  memory by 64 MB between two frames; pass: the second frame's draw list equals a fresh instance's.

### FM-30 Wasm panics show as a bare "unreachable" (level 2)
- **Source:** the debugging chapter's "Logging Panics" section; in release, symbols are off unless `debug = true`
  (https://rustwasm.github.io/book/reference/debugging.html, READ in part).
- **Levels:** 2.
- **Rule:** a panic hook writes to the console at start; exports return `Result`, not panics.
- **Checks:** `FM-30.hook`: the start function calls `std::panic::set_hook`. `FM-30.errors`: malformed input to every
  export returns an error value; over the `shoot.mjs` runs the console shows 0 `RuntimeError: unreachable`.

### FM-31 Large or frequent data over Tauri commands and events
- **Goes wrong:** JSON events and command results stall the window with big payloads.
- **Source:** "The event system is not designed for low latency or high throughput situations"
  (https://v2.tauri.app/develop/calling-frontend/, READ); large command results "can slow down your application"
  (https://v2.tauri.app/develop/calling-rust/, READ).
- **Levels:** 1 (only if data moves off HTTP).
- **Rule:** level 1 keeps today's HTTP feed; if data ever moves to Tauri, a `Channel`, ids and ranges, batched per frame.
- **Checks:** `FM-31.emit`: `emit\(` inside a `for`, `while` or `loop` body in `RW/app/src-tauri/src`: 0. If data moves to
  IPC: delivery time at or under today's `/data.json` delivery (open fact F4).

### FM-32 The installer needs WebView2 or the network
- **Source:** the default `downloadBootstrapper` "Requires an internet connection"; `embedBootstrapper` "increases the
  installer size by around 1.8MB" (https://v2.tauri.app/distribute/windows-installer/, READ).
- **Levels:** 1.
- **Rule:** NSIS installer, per user; WebView2 mode `embedBootstrapper` (Windows 11 already has the runtime).
- **Checks:** `FM-32.conf`: `bundle.targets` is `["nsis"]` and `bundle.windows.webviewInstallMode.type` is
  `embedBootstrapper`. A clean-machine install test needs his word (CLAUDE.md rule 3).

### FM-33 A changed page origin loses stored settings
- **Source:** "Changing this value between releases will change the IndexedDB, cookies and localstorage location and your
  app will not be able to access the old data" (https://v2.tauri.app/reference/config/, READ). The same holds for a page
  served from a changed port (my inference: the origin includes the port).
- **Levels:** 1.
- **Rule:** fixed port 7419 and fixed `identifier`; settings the page keeps also live in a file the program owns.
- **Checks:** `FM-33.conf`: `identifier` and `useHttpsScheme` equal `CK/release-config.json` after the first release.
  `FM-33.port`: started with 7419 taken, the program still shows the page with the settings kept.

### FM-34 Windows replaces the page's drag handling
- **Source:** "Disabling it is required to use HTML5 drag and drop on the frontend on Windows since we replace the drag
  drop handler of WebView2." (https://v2.tauri.app/reference/config/, READ).
- **Levels:** 1.
- **Rule:** if the page uses HTML5 drag and drop, `dragDropEnabled` is false for its window.
- **Checks:** `FM-34.dnd`: if `grep -cE 'dragstart|ondrop|draggable|dataTransfer' tool/index.html` is above 0, the window
  config has `"dragDropEnabled": false`. The `side` group of `shoot.mjs` (the dragged box) passes in the real window.

### FM-35 No signature: SmartScreen warns whoever he gives it to
- **Source:** "Code signing is required on Windows ... to prevent a SmartScreen warning ... It is not required to execute
  your application" (https://v2.tauri.app/distribute/sign/windows/, READ).
- **Levels:** 1, only for a copy given to others.
- **Rule:** unsigned on his own PC; a certificate is a purchase and needs his word.
- **Checks:** `FM-35.sig` (given-out builds only): `powershell -Command "(Get-AuthenticodeSignature '<installer>').Status"`
  prints `Valid`.

### FM-36 Updater keys lost or committed
- **Source:** "if you lose this key you will NOT be able to publish new updates" (https://v2.tauri.app/plugin/updater/, READ).
- **Levels:** none planned; no updater in levels 1 to 3.
- **Checks:** `FM-36.none`: no `plugins.updater` in `tauri.conf.json` and no `tauri-plugin-updater` in `RW/Cargo.lock`.
  If one is ever added: `grep -r 'rsign encrypted secret key' RW` finds nothing.

## Cannot be caught by a check (the reviewer reads these)

One blind review per level (CLAUDE.md rule 8) reads the diff against these.
- **U-01 A wrong data model at the start** (RFM1). Rule: the coordinator writes types and signatures first; the review
  reads them before the bodies.
- **U-02 A poor crate choice** (RFM1). Rule: the allowlist entry names the crate's last release date and why it is the
  smallest for the job.
- **U-03 Whether `unsafe` is right** (RFM1). Rule: none is planned; any need stops the step.
- **U-04 Cancel safety in general** (RFM1-05). Rule: no `select!` around the tail reader.
- **U-05 Effects of this PC** (antivirus, editors, other programs; RFM1). Rule: record them when seen; do not predict them.
- **U-06 Parity beyond the tested inputs**: "bounded, reproducible evidence", not proof (RFM2). Rule: widen the fixture
  when a difference is found live.
- **U-07 Whether a level is worth doing** (Zaplib: "how easy it is to fool yourself with misleading benchmarking").
  Rule: the gate of level 3 in PLAN.md is measured before it is built.
- **U-08 SmartScreen reputation; U-09 an updater key's backup; U-10 WebView2 versions on other machines** (RFM2).
- **U-11 A helper reporting success falsely** (RFM2). Rule: done means `checks/run.mjs` exit 0 as the hook ran it, never
  a helper's word.
- **U-12 Skill text followed unevenly**: "Sometimes they're completely ignored, sometimes taken too literally"
  (https://users.rust-lang.org/t/skills-md-for-rust-development/140098, READ by RSK3). Rule: short skills; the checks
  above, not rule books, carry the floor.
