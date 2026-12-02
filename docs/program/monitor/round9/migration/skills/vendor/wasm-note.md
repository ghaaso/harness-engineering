# Wasm note N (level 2 of the Rust move): wasm-bindgen, the JavaScript boundary, canvas

Written 2026-11-30 by piece A-note (step 2.0, PLAN.md row 2.0). It is a local note, not a vendored skill: no licence
question. Every statement carries its place. Marks: **[tool]** = read from the installed tool's own output or files in
this session; **[FM]** = a rule of `FAILURE-MODES.md` (which cites its source there); **[MS]** = the vendored Microsoft
excerpt `skills/vendor/ms-rust-guidelines/all-excerpt.txt`; **[inferred]** = my reasoning, not a source.

**Not done, said first.** The brief's reading list names the wasm-bindgen guide, MDN's `Memory.grow` page and the Rust and
WebAssembly book. Ruling r58-0031 allows the two installs only, "nothing else", so those pages were not downloaded; the
web fetch tool returns a small model's summary, not the page. What they say is used here only as FAILURE-MODES.md quotes
it (rows FM-15, FM-29, FM-30 mark them READ by earlier readers). Where this note says "guide" it means the pointer the
tool prints: `https://wasm-bindgen.github.io/wasm-bindgen/reference/cli.html` [tool: `wasm-bindgen --help`, last line].
A builder who needs a detail beyond this note reads that page; it is not covered here.

## 1. What was installed (r58-0031)

| Item | Check made | Result |
|---|---|---|
| rust-std for `wasm32-unknown-unknown` | `curl -I` of `static.rust-lang.org/dist/2026-11-12/rust-std-1.100.0-wasm32-unknown-unknown.tar.xz`; then `rustup target add` run inside `docs/program/monitor/round9/rust/` (its `rust-toolchain.toml` says channel 1.100.0) | Content-Length 23,018,664 = the approved size. `rustup target list --installed` now lists `wasm32-unknown-unknown` and `x86_64-pc-windows-msvc`. |
| wasm-bindgen CLI 0.2.130 | `curl -I` of the release asset `wasm-bindgen-0.2.130-x86_64-pc-windows-msvc.tar.gz` (github.com/wasm-bindgen/wasm-bindgen); download to `C:/rust-work/downloads/wbg/`; `stat` | 7,979,162 bytes = the approved size. Extracted: `wasm-bindgen.exe`, `wasm-bindgen-test-runner.exe`, `wasm2es6js.exe`, README, two licence files. |
| Placement | the three `.exe` copied to `C:/Users/User/.cargo/bin` (already on PATH) | `wasm-bindgen --version` prints `wasm-bindgen 0.2.130`. |

Version rule (FM-17) [FM: FAILURE-MODES.md FM-17]: the `wasm-bindgen` crate and the command must be the same version.
`docs/program/monitor/round9/rust/Cargo.lock` line 3972-3973 holds `wasm-bindgen` **0.2.130**, and the macro,
macro-support and shared crates are 0.2.130 too (lines 3995-4019); `wasm-bindgen-futures` is 0.4.80, a separate version
line [tool: Cargo.lock]. So the CLI and the locked crate match today. The check `FM-17.wbg` compares those two numbers; if
a builder adds the crate with a different version, the check fails, and the CLI is not changed (no other download).
`wasm-pack` is not installed (SKILLS.md section 4); the builder calls `cargo build` and `wasm-bindgen` directly.
A third program, `wasm-bindgen-test-runner`, came in the archive; running tests in a browser with it needs a browser
driver, which is not installed, so it is unused [inferred].

## 2. The build in three commands [tool: `wasm-bindgen --help`; FM-24, FM-17]

1. Compile: `cargo build -p picture --target wasm32-unknown-unknown --release --locked` (through the lane, with
   `CARGO_TARGET_DIR` as the brief says). The crate type needs `cdylib` in `[lib] crate-type` (with `rlib` kept so the
   host tests link) [inferred, standard for wasm-bindgen; not shown by the tool's help].
2. Generate glue: `wasm-bindgen <target>/wasm32-unknown-unknown/release/picture.wasm --target web --out-dir <dir>`.
   The help lists the targets: `bundler` (default), `web`, `nodejs`, `no-modules`, `deno`, `experimental-nodejs-module`,
   `module` [tool]. The page is served as plain files with no bundler, so `web` (an ES module with an `init()` that fetches
   the `.wasm`) is the form to use [inferred from the page having no bundler; confirm against the guide's deploying
   section]. Output: `<name>.js`, `<name>_bg.wasm`, and `.d.ts` files unless `--no-typescript` [tool].
3. Check the target: `cargo clippy -p picture --target wasm32-unknown-unknown --locked -- -D warnings` (`FM-24.wasm`) [FM].

Options worth knowing, each from the help text [tool]: `--out-name <VAR>` (file stem, default is the crate name);
`--debug` (extra debug checks); `--keep-debug` and `--split-debug-info` (DWARF, for panics that show a bare
`unreachable`, FM-30); `--remove-name-section` and `--remove-producers-section` (smaller files); `--no-typescript`;
`--force-enable-abort-handler` (only for `panic=abort`); `--experimental-reset-state-function` (marked experimental, avoid).

## 3. Crossing the boundary (FM-15; the rule that decides the design)

Every call between JavaScript and Wasm costs; strings and objects are copied or allocated; a call from Rust into the
browser is "not free" [FM-15, citing the posts it READ]. The rule of FM-15 [FM]:

- **One `update` when the data changes, one `frame` per animation frame, one hit-test per pointer event.**
- The result is a **flat draw list of numbers in linear memory plus a string table**. JavaScript walks the list and draws.
  Buffers are reused between frames, not allocated each frame.
- The check `FM-15.calls`: the glue counts boundary calls in `window.__wasmCalls` per frame; over a `shoot.mjs` run at
  60x the most in one frame is at most 3 [FM-15].
- `FM-15.canvas`: `cargo tree -p picture -e features | grep -c CanvasRenderingContext2d` is 0, so the Rust side never
  touches the canvas and the `web-sys` canvas feature is not enabled [FM-15]. Drawing stays in JavaScript.

Consequence for types [inferred, and consistent with the above]: exported functions take and return numbers, a JSON string
or a byte slice, not a struct per element. A struct-returning export converts field by field; the FM-15 source names that
as the slow form. Exporting a `Vec<f32>` copies out of linear memory once; handing JavaScript a pointer and a length
and reading a typed array over `memory.buffer` copies nothing but is subject to section 4.

## 4. Memory growth detaches views (FM-29)

"Every call to grow will detach any references to the old buffer, even for grow(0)" [FM-29, MDN page READ by the earlier
reader]. A typed array (`new Float32Array(memory.buffer, ptr, len)`) kept between calls can turn empty after the Wasm
memory grows during any later call that allocates. Rules [FM-29]:

- Views are made fresh from `memory.buffer` inside **one function, `views()`**, called every frame, after the call that
  may have grown memory. No other place in the glue mentions `memory.buffer` (`FM-29.grep`: count outside `function views(`
  is 0).
- `FM-29.grow`: a test build grows the memory by 64 MB between two frames; pass if the second frame's draw list equals a
  fresh instance's.
- The generated glue of wasm-bindgen refreshes its own cached views; the rule above is for views the hand-written glue
  makes [inferred; the generated code for this version can be read in the `--out-dir` output once a build exists, and
  that is the way to confirm it].

## 5. Panics and errors (FM-30)

A panic in Wasm surfaces in the console as a bare `RuntimeError: unreachable` [FM-30]. Rules [FM-30]: the start function
installs a panic hook with `std::panic::set_hook` that writes to the console; exports return `Result` (an error value
JavaScript can read), not a panic, for malformed input; over the `shoot.mjs` runs the console shows zero
`unreachable` errors. This agrees with the Microsoft excerpt: detected programming bugs are panics, not errors
(M-PANIC-ON-BUG) [MS: all-excerpt.txt line 182], while input from outside the program, which here is the JSON the page
sends, is not a programming bug and so is an error [inferred from the two rules read together]. Release builds drop
symbols unless `debug = true` in the profile [FM-30].

## 6. Unsafe and lints in the glue (M, plus the project's own rules)

- `unsafe` only with a written reason, and only for FFI or platform calls, not to bypass `Send` and similar bounds
  [MS: M-UNSAFE, lines 239-280]. The `#[wasm_bindgen]` macro expands to unsafe code itself; the crate's own source needs
  none for the boundary described in sections 3 and 4 [inferred: flat numbers and slices need no raw pointers in our code
  unless JavaScript is handed a pointer; if that is chosen, the one `unsafe` block carries its reason].
- **A conflict to know.** The Microsoft excerpt says to override lints with `#[expect]` (M-LINT-OVERRIDE-EXPECT, line 362
  [MS]). The project forbids `#[allow`, `#[expect`, `todo!`, `unimplemented!`, `TODO`, `FIXME` in `.rs` unless
  `checks/allow-list.txt` holds them (FM-02, FM-03; BRIEF Common, and the migration hook's text). The project rule wins:
  fix the cause, do not override. Do not read the Microsoft line as permission.
- Lockfile and pin [FM-17]: `Cargo.lock` committed, `--locked` on every build, `rust-toolchain.toml` pinned (it is: 1.100.0).
  Lint `wildcard_dependencies`.
- Code behind the Wasm `cfg` is not compiled by a host `cargo check`; `FM-24.wasm` is the only check that builds it
  [FM-24]. A builder whose module touches the boundary runs it before calling a unit done.

## 7. Short list for a builder of `crates/picture`

1. Pure functions in Rust, flat numbers out, no web-sys canvas (FM-15.canvas).
2. At most 3 boundary calls in a frame: `update`, `frame`, hit-test only on a pointer event.
3. `views()` is the only place that reads `memory.buffer` (FM-29).
4. Start function installs the panic hook; exports return `Result` (FM-30).
5. Keep `wasm-bindgen` in `Cargo.lock` at 0.2.130, the same as the CLI (FM-17).
6. Build with `--locked` and `--target wasm32-unknown-unknown`; glue with `--target web`.
7. No lint overrides, no `unsafe` without a stated reason; the oracle is the JavaScript output on the frozen fixture
   (FM-01.picture), never the Rust output.

## 8. Open, not settled by anything read

- The guide's own text on `--target web` loading, closure lifetimes and the supported-types list was not read here
  (section "Not done"). The first A-skel or B builder should read the pages the tool points at if a signature is unclear.
- Whether JavaScript should get a pointer into linear memory or a copied `Vec` is a measurement for step 2.1 (frames
  floor: slowest 16.8 ms, none over 34 ms [FM-15]); this note does not choose.
- The size of the installed target and the CLI on disk is not measured (SKILLS.md says "not stated").
