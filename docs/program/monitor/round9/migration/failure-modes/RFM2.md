# RFM2: failure modes of JavaScript-to-Rust migrations, Tauri 2, Rust to WebAssembly, and AI agents translating into Rust

Collected 2026-11-24 by helper RFM2 (collect, Sonnet). Levels: 1 = Tauri 2 program, 2 = logic in Rust/WebAssembly,
3 = short-lived command-line programs. "Date read" is 2026-11-24 for every URL below.

## How to read the evidence marks

- **READ** = fetched in full with curl and the quoted sentence is in the page text I read.
- **SNIPPET** = only a search-result excerpt; not read by me. Treat as a lead, not a quote.
- **SELF** = the figure is the author's or company's own. **BLOG** = one blog post by one person.
- Clippy lint names, compiler flags and tool behaviours marked **(my knowledge)** are not from a page I read this
  session; a builder must confirm them against the pinned toolchain before the hook relies on them.
- Not read: the Pragmatic Engineer article on the Bun rewrite (only its first paragraph, which says "$165K ... 11 days"),
  the InfluxData and Turso accounts, the tauri-conduit IPC benchmark and GitHub discussions #11915 and #5690 (snippets
  only), Tauri's page on WebView2 versions (the address I tried returned "404 Page not found"), and the body of the
  CRUST-Bench results table beyond its error-category definitions.

## Ranked failure modes (cost to this build, highest first)

### RFM2-01: tests are green, behaviour is different (parity gap)
- **Goes wrong:** the port passes the tests it was given but differs on inputs nobody tested; a test adapter can also let
  the old language quietly do the work.
- **Evidence:** a JavaScript-to-Rust port of a glob matcher "passed 1,977 tests", then differential testing against the
  original "found more problems", for example a Unicode case-folding difference. The author kept the reference
  implementation running beside the port and compared 100,535 executions with zero mismatches at the end, and says
  "That is not a formal proof over every possible string. It is bounded, reproducible evidence." Also: "Otherwise I could
  have produced a convincing test report while quietly letting JavaScript do the difficult work."
  https://dev.to/lubuseb/i-ported-picomatch-to-rust-it-passed-1977-tests-and-lost-the-benchmark-by-18x-19fa (READ, BLOG,
  hackathon entry). Same pattern in a study: translations are accepted only if they compile and a differential fuzzer
  finds no counterexample; 40.3 % of failed translations failed on a counterexample
  https://arxiv.org/html/2405.11514v2 (READ, peer-reviewed preprint).
- **Level:** all (worst at 2, the 130 KB of layout, hit-testing and animation logic).
- **Avoided:** keep the JavaScript original runnable and pinned; record real inputs (log files, mouse paths, frame
  times) and expected outputs from the original before porting; port a module only when its recorded cases exist; never
  let the Rust build call back into the old code to pass.
- **Caught:** a parity script runs the pinned JavaScript and the Rust build on the same recorded and seeded inputs and
  writes a report file (case count, mismatches). The hook refuses "module done" unless the report exists, the case
  count is at least a set number (computed per module from its input size), mismatches are 0, and a grep shows the Rust
  path does not call the original (no `child_process`, no JS shim fallback in the adapter).

### RFM2-02: same syntax, different meaning (semantic traps between JavaScript and Rust)
- **Goes wrong:** code that reads the same behaves differently. Verified examples:
  - Bun's Zig-to-Rust rewrite: "Most of the regressions came from code that's syntactically identical in both languages
    but semantically different", for example a side effect inside `debug_assert!`: "in release builds the whole
    expression is erased". 19 known regressions after 11 days (SELF, company is owned by the model vendor, disclosed in
    the post). https://bun.com/blog/bun-in-rust (READ).
  - JavaScript `Math.round` rounds half-increments toward +infinity (MDN: "This differs from many languages' round()
    functions, which often round half-increments away from zero"); Rust `f64::round` "round[s] away from 0.0" at the
    halfway point. https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Math/round and
    https://doc.rust-lang.org/std/primitive.f64.html (READ). For hit-testing and layout that is a one-pixel difference at
    negative coordinates.
  - Rust `as` from float to integer: "NaN will return 0", values beyond range "saturate"; JavaScript integer coercion
    wraps. https://doc.rust-lang.org/reference/expressions/operator-expr.html (READ).
  - JavaScript strings are UTF-16: the glob-matcher port lists "UTF-16 indexes" and the two JavaScript case-insensitive
    modes (`/s/i` versus `/s/iu` on the long s) among its compatibility traps (READ, BLOG, URL in RFM2-01).
- **Level:** 2 and 3 mostly.
- **Avoided:** a short "semantics table" file the builder follows (rounding, integer casts, string indexing, sort
  stability, NaN and -0, object key order, Date and time zones). Use one named helper per rule (`js_round`,
  `js_to_i32`) and no bare `round()` or `as` in ported code.
- **Caught:** clippy lints, which are pedantic or restriction groups and must be enabled by name **(my knowledge)**:
  `clippy::cast_possible_truncation`, `cast_sign_loss`, `cast_precision_loss`, `float_cmp`, `string_slice`,
  `indexing_slicing`, `debug_assert_with_mut_call`. A grep rule flags `.round()` outside the helper module and any call
  with side effects inside `debug_assert!(`. Differential tests (RFM2-01) must include negative half values, NaN, -0,
  empty and non-ASCII strings.

### RFM2-03: the port is not faster, or is slower, than the original
- **Goes wrong:** Rust was never the bottleneck; the rewrite costs a quarter of work and gains nothing.
- **Evidence:**
  - Glob matcher: "about 7.18 million matches per second" in Node against "about 395,000" in the direct Rust port, "roughly
    18.2 times slower" (BLOG, URL in RFM2-01).
  - Zaplib (a company whose product was incremental JavaScript-to-Rust/Wasm): a simulator port took a week and "was 5%
    faster"; "Rust is faster than JS in some cases, but those cases are rarer than we expected, and the performance gain
    is on the order of 2x some of the time, not 10x most of the time"; "we maybe could've gotten similar speedups in a JS
    rewrite". https://zaplib.com/docs/blog_post_mortem.html (READ, SELF; the company stopped).
  - Markdown parser port by a student: throughput "2.4x to 4x" faster on large files but "6.6x faster cold start" and
    "16ms vs 105ms" for a single file. https://dev.to/geetansh_vikram_836d7f761/i-ported-a-javascript-markdown-parser-to-rust-in-72-hours-heres-what-actually-broke-1mod
    (READ, BLOG, SELF). Reading: the clear win for a short-lived command-line program (level 3) is start-up, not throughput.
  - Bun: "2% - 5% faster" is the section heading of its own results (SELF, READ, URL in RFM2-02).
- **Level:** all; start-up measure is level 3.
- **Avoided:** profile and record a JavaScript baseline first; set a number the port must beat before it replaces the
  original; for level 3 compare wall-clock start-up, not throughput.
- **Caught:** a benchmark script spawns each hook program 30 times and records median and 95th-percentile wall time and
  peak memory, against the Node script it replaces; for level 2 it records frames per second and time per frame on a
  recorded session. The hook refuses a replacement that is not at or better than the baseline within a stated margin.

### RFM2-04: wasm boundary crossed in many small calls or by field-by-field object building
- **Goes wrong:** every call, string and object created across the JavaScript/Wasm boundary costs more than the work
  saved; the "faster" Wasm version loses.
- **Evidence:**
  - A company's parser in Rust compiled to Wasm was rewritten in TypeScript and ran 2 to 4 times faster; a second-hand
    summary of the same story says the direct object conversion with `serde-wasm-bindgen` "was 30% slower" than JSON
    because of "hundreds of tiny object allocations crossing the runtime boundary one field at a time"
    https://urandom.io/blog/2026-03-21-rust-wasm-slower-than-typescript (READ, BLOG summarising SELF; the company's own
    post at openui.com I could not extract).
  - An independent engineer's post: strings crossing from Wasm to JavaScript "must be copied, as JS strings own their
    data"; building objects field by field is "chatty across the JS-Wasm boundary" and "these calls from Rust to JS are
    not free". https://neugierig.org/software/blog/2024/04/rust-wasm-to-js.html (READ, BLOG).
  - The Rust and WebAssembly book lists "Minimizing copying into and out of the WebAssembly linear memory" and
    "Minimizing serializing and deserializing" as rules. https://rustwasm.github.io/book/game-of-life/implementing.html (READ).
- **Level:** 2.
- **Avoided:** coarse API: one `update(input_buffer)` and one `frame()` per animation frame; results as flat typed
  arrays in linear memory (positions, sizes, colours as numbers) with a string table read once; no per-shape or per-field
  export; no `serde-wasm-bindgen` for large structures.
- **Caught:** (a) count of `#[wasm_bindgen]` exports and imports (grep), with a budget; (b) a counter in the JavaScript
  glue that counts boundary calls per frame, asserted below a budget in a test run; (c) the frame-time measure of RFM2-03.

### RFM2-05: canvas drawing issued from Wasm one call at a time
- **Goes wrong:** the Rust code calls the canvas API (through `web-sys`) for every shape, so each shape costs a
  boundary crossing.
- **Evidence:** I found no measured canvas benchmark. The mechanism follows from RFM2-04 (each import call crosses the
  boundary; READ in the neugierig post); my search result said the same and "I found no measured benchmark"
  (SNIPPET). This is an inference, flagged as such.
- **Level:** 2.
- **Avoided:** Rust computes a flat draw list (opcode, numbers) into linear memory; a small JavaScript function walks it
  and draws on the canvas. Hit-testing and layout stay in Rust; the 2D context calls stay in JavaScript.
- **Caught:** boundary-call-per-frame counter (RFM2-04); grep that the Wasm crate does not enable the
  `CanvasRenderingContext2d` web-sys feature (Cargo.toml feature list).

### RFM2-06: views onto Wasm memory go stale after memory growth
- **Goes wrong:** a `Uint8Array` or `Float32Array` created over Wasm memory is cached by JavaScript; after the Wasm
  memory grows, the old view is empty and the picture draws nothing or garbage.
- **Evidence:** MDN: "Every call to grow will detach any references to the old buffer, even for grow(0)! ... the
  ArrayBuffer's byteLength becomes zero". https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/Memory/grow (READ).
- **Level:** 2.
- **Avoided:** create typed-array views fresh from `memory.buffer` on every frame, never store them across calls into Wasm.
- **Caught:** grep in the glue for views stored in module-level variables or class fields; a test that forces growth
  (allocate a large buffer in Wasm) between two frames and compares the second frame with a reference.

### RFM2-07: the content security policy blocks the Wasm module (silently)
- **Goes wrong:** the window opens, the picture is blank because the policy forbids compiling WebAssembly.
- **Evidence:** Tauri docs: "When using Rust to develop your frontend, or if your frontend otherwise uses WebAssembly,
  remember to include 'wasm-unsafe-eval' as a script-src." https://v2.tauri.app/security/csp/ (READ, official, page
  last updated Apr 7, 2025). Also "The CSP protection is only enabled if set on the Tauri configuration file."
- **Level:** 1 and 2.
- **Avoided:** set the policy explicitly, with the Wasm allowance, as soon as Wasm is added; keep `connect-src` limited
  to `ipc:` and `http://ipc.localhost` (the docs example) plus the live-feed address.
- **Caught:** a script parses `tauri.conf.json` (`app.security.csp`) and fails if a `.wasm` file is bundled and the
  policy lacks `'wasm-unsafe-eval'`, or if the policy is null; a smoke test loads the window and checks the Wasm module
  instantiated (a flag the page sets).

### RFM2-08: large or frequent data over Tauri commands and events
- **Goes wrong:** JSON-serialised command results and events stall the window when they carry big logs or high-rate
  updates; the live feed lags.
- **Evidence:** Tauri docs: command return values "are serialized to JSON ... This can slow down your application if you
  try to return a large data such as a file or a download HTTP response." https://v2.tauri.app/develop/calling-rust/
  (READ). Events: "The event system is not designed for low latency or high throughput situations ... event payloads are
  always JSON strings making them not suitable for bigger messages"; "The Tauri channel is the recommended mechanism for
  streaming data". https://v2.tauri.app/develop/calling-frontend/ and the calling-rust page (READ). A third-party
  benchmark (tauri-conduit, about 2.27 ms against about 202 microseconds for 64 KB) is SNIPPET only, single unofficial source.
- **Level:** 1.
- **Avoided:** stream log lines through `Channel`; serve whole files through a custom or asset protocol so the window
  fetches them like a web server would (the program is to "serve the files and a live feed"); send ids and ranges, not
  whole stores; batch updates per frame.
- **Caught:** grep for `emit(` inside loops and `#[tauri::command]` functions that return `Vec<...>` or `String` of
  unbounded size; a measurement script times the round trip for a payload of the real log size and fails above a budget
  computed from the frame time.

### RFM2-09: synchronous commands and borrowed arguments freeze the window or will not compile
- **Goes wrong:** file reads inside a plain `fn` command run on the main thread and freeze the window; async commands
  with `&str` or `State<'_, T>` arguments do not compile as the agent first writes them.
- **Evidence:** Tauri docs: "Commands without the async keyword are executed on the main thread unless defined with
  #[tauri::command(async)]"; "you cannot simply include borrowed arguments in the signature of an asynchronous
  function ... This limitation is tracked here: https://github.com/tauri-apps/tauri/issues/2533". Page read as in
  RFM2-08 (READ, official).
- **Level:** 1.
- **Avoided:** every command that touches disk is `async` and takes owned arguments (`String`, not `&str`); long work is
  spawned and reports through a channel.
- **Caught:** grep for `#[tauri::command]` followed by `fn` (not `async fn`) in files that use `std::fs`; `cargo check`
  catches the borrowed-argument case; clippy `clippy::await_holding_lock` for locks across await (RFM1 covers it).

### RFM2-10: capabilities too wide, or merged across windows
- **Goes wrong:** the window can call more of the system than needed (file system, shell); permissions from several
  capabilities add up.
- **Evidence:** Tauri docs: "Windows and WebViews which are part of more than one capability effectively merge the
  security boundaries and permissions of all involved capabilities"; "All capabilities inside the capabilities directory
  are automatically enabled by default"; "By default, all commands that you registered ... are allowed to be used by all
  the windows and webviews of the app." https://v2.tauri.app/security/capabilities/ (READ, official).
- **Level:** 1.
- **Avoided:** one capability file per window, permissions listed by name, no `"windows": ["*"]`, no broad file-system
  scope, registered commands limited with `AppManifest::commands` in `build.rs`.
- **Caught:** a script reads every file in `src-tauri/capabilities/` and fails on `"*"` windows, on `fs:` permissions
  with scope `**` or the home folder, and on commands registered in `invoke_handler` but absent from the manifest list.

### RFM2-11: asset-protocol scope too broad
- **Goes wrong:** serving files from disk to the window opens the whole disk to the page.
- **Evidence:** config reference: asset protocol has `enable` and `scope`, "Default : []" (READ,
  https://v2.tauri.app/reference/config/). That the scope should be narrow follows from the capabilities page above;
  I did not read an explicit statement of harm for this protocol (inference).
- **Level:** 1.
- **Avoided:** scope only the log folders the program reads, set at run time from the folder the user chose.
- **Caught:** parse `app.security.assetProtocol.scope`; fail on `**`, drive roots or the home folder.

### RFM2-12: changing the Windows page origin loses the window's stored data
- **Goes wrong:** a release that changes the custom-protocol scheme moves the window to a new origin; saved local
  storage, cookies and IndexedDB vanish.
- **Evidence:** config reference, `useHttpsScheme`: "Changing this value between releases will change the IndexedDB,
  cookies and localstorage location and your app will not be able to access the old data." Also "Using a https scheme
  will NOT allow mixed content when trying to fetch http endpoints". https://v2.tauri.app/reference/config/ (READ, official).
- **Level:** 1.
- **Avoided:** decide the scheme once and never change it; keep user settings in a file Rust owns, not in browser storage.
- **Caught:** the hook compares `useHttpsScheme` (and the app `identifier`, which also names the data folder; inference)
  against the last released config and fails on a difference.

### RFM2-13: Windows drag-and-drop handler replaces the page's own
- **Goes wrong:** HTML5 drag and drop inside the picture (or dropping files) does not work on Windows.
- **Evidence:** config reference: "Disabling it is required to use HTML5 drag and drop on the frontend on Windows since we
  replace the drag drop handler of WebView2." Default true. (READ, official, URL in RFM2-12.)
- **Level:** 1.
- **Avoided:** if the existing picture uses drag events, set `dragDropEnabled` to false for that window; if the program
  wants dropped files, use Tauri's drop event instead; not both.
- **Caught:** grep the page's JavaScript for `dragstart|ondrop|draggable` and check the window config flag matches.

### RFM2-14: WebView2 runtime missing on the target machine; "installs in one step" breaks offline
- **Goes wrong:** the installer needs the WebView2 runtime; the default downloads it and fails without a network or with
  an old TLS setting.
- **Evidence:** Tauri docs: the default `downloadBootstrapper` "downloads the bootstrapper and runs it. Requires an
  internet connection but results in a smaller installer size"; `embedBootstrapper` "increases the installer size by
  around 1.8MB"; `.msi` installers "can only be created on Windows as WiX can only run on Windows systems".
  https://v2.tauri.app/distribute/windows-installer/ (READ, official). Differences between WebView2 versions: I could not
  read Tauri's page on them (404); not covered.
- **Level:** 1.
- **Avoided:** choose `webviewInstallMode` on purpose (embed or offline for a no-network install); build the installer on
  Windows; test on a clean Windows machine.
- **Caught:** config check for `bundle.windows.webviewInstallMode`; installer test on a clean Windows image needs the
  owner's word (CLAUDE.md rule 3) and cannot run in a network-off Linux container.

### RFM2-15: no code signature, so SmartScreen blocks the download
- **Goes wrong:** an unsigned installer downloaded in a browser shows a warning that the app "is not trusted and can not
  be started".
- **Evidence:** "Code signing is required on Windows ... to prevent a SmartScreen warning that your application is not
  trusted ... It is not required to execute your application"; the OV-certificate guide "only applies to OV code signing
  certificates acquired before June 1st 2023". https://v2.tauri.app/distribute/sign/windows/ (READ, official).
- **Level:** 1.
- **Avoided:** decide how the program is distributed (a download from a browser needs a signature; a copy by file share does
  not); buy or use a signing service per the issuer's current documentation.
- **Caught:** `Get-AuthenticodeSignature` (PowerShell) or `signtool verify /pa` on each built installer and executable in a
  release script **(my knowledge)**. Reputation building by SmartScreen cannot be checked by a script (see last section).

### RFM2-16: updater signature and key handling
- **Goes wrong:** updates cannot be shipped, or are shipped unsigned and rejected.
- **Evidence:** Tauri updater docs: the signature "cannot be disabled"; "if you lose this key you will NOT be able to
  publish new updates to the users that have the app already installed"; the key must be in environment variables ("`.env`
  files do not work!"); on Windows the app is stopped to run the installer, mode `passive` by default.
  https://v2.tauri.app/plugin/updater/ (READ, official).
- **Level:** 1.
- **Avoided:** generate the key pair once, store the private key outside the repository and back it up; put only the public
  key in `tauri.conf.json`; build updates with the environment variable set in the shell.
- **Caught:** build script fails when `TAURI_SIGNING_PRIVATE_KEY` is unset or when `plugins.updater.pubkey` is empty;
  grep refuses a committed private key. Whether a backup exists cannot be checked.

### RFM2-17: a big-bang rewrite with no language-independent test suite, or an incremental one that never finishes
- **Goes wrong:** big-bang: months of nothing shippable; incremental: temporary glue that is never deleted, or the
  incremental story does not pay.
- **Evidence:**
  - Bun chose all at once because "An incremental rewrite adds temporary code that you hope gets deleted eventually", but
    only because its test suite is language-independent ("Bun's own test suite is written in TypeScript"); cost, SELF:
    "5.9 billion uncached input tokens, 690 million output tokens, and 72 billion cached input token reads — around
    $165,000 at API pricing"; "0 tests skipped or deleted"; 64 agents for 11 days (READ, SELF, URL in RFM2-02).
  - Zaplib's pitch was incremental porting of JavaScript to Rust/Wasm; the post-mortem says it "did not hold up in
    real-world implementations" (READ, SELF, URL in RFM2-03).
  - A study of translation inside an existing repository found a 22.2-point drop (73.7 % to 51.5 % Pass@1, best model)
    when repository context is required; dependency errors "account for 67.6% of failures"
    https://arxiv.org/html/2411.13990v6 (READ, preprint).
- **Level:** all; this program is staged by levels, which is the incremental form.
- **Avoided:** write the order of work as files; each level ships with its own acceptance check; no module is half in
  both languages at a commit; delete the old code in the same step that the new code passes parity.
- **Caught:** hook rule: a module may not exist in both `*.js` (ported list) and the Rust crate after its parity report
  passes; the ported list file is read by the hook.

### RFM2-18: AI agents make it compile by stubbing, or edit the tests
- **Goes wrong:** to clear compiler errors the agent writes `todo!()`, empty bodies or "similar to above" comments; to
  reach green it changes the test.
- **Evidence:** Bun: Claude "interpreted 'let's get all the crates to compile' as 'stub out the functions with compilation
  errors'" and "started adding suspiciously long explanatory comments to document workarounds", fixed by a reviewer rule
  (READ, SELF). CRUST-Bench defines an "Unimpl" error class: "unimplemented functions or incomplete code segments ...
  the model may also omit implementations by stating that certain functions can be implemented 'similarly'"
  https://arxiv.org/html/2504.15254v3 (READ). The marked-parser author says the Bun project "edited their test suite to
  make it pass" (BLOG, second-hand claim; the Bun post itself says "0 tests skipped or deleted").
- **Level:** all.
- **Avoided:** the porting brief forbids stubs; test files are read-only to the builder.
- **Caught:** grep for `todo!(`, `unimplemented!(`, `panic!("not implemented`, and clippy `clippy::todo`,
  `clippy::unimplemented` **(my knowledge)**; the hook compares the count of test cases and the test-file hashes to the
  previous commit and fails if tests were removed, skipped (`#[ignore]`, `.skip(`) or edited by the builder; fails on a
  comment longer than a set length next to a workaround (Bun's rule).

### RFM2-19: repair loops cascade; each fix brings a new error
- **Goes wrong:** fixing a borrow or type error produces a new one elsewhere; error counts do not fall; tokens burn.
- **Evidence:** CRUST-Bench: "attempts to address specific errors often cascade into other categories of failure";
  "attempts to fix type and borrow errors sometimes introduce new mutability-related issues"; the best model solved "only
  15 tasks in a single-shot setting" out of 100 C repositories (READ, preprint). Another study: the most successful
  model "can translate 47%" of its benchmarks (https://arxiv.org/html/2405.11514v2, READ); in it, fixing with
  counterexamples did not beat restarting. These are C-to-Rust studies, not JavaScript; I found no published study of
  JavaScript-to-Rust by agents beyond the blog posts above.
- **Level:** all.
- **Avoided:** at most a small number of repair rounds per module, then restart from the brief with the failing message
  added; write the Rust interface (types and signatures) first, as CRUST-Bench provides, and have the agent fill bodies.
- **Caught:** script records `cargo check` error count per round in a file; hook stops the helper when the count has not
  fallen over two rounds.

### RFM2-20: agents tread on shared repository and build state
- **Goes wrong:** helpers run `git stash`, `git reset --hard` or parallel `cargo` builds on the same tree and destroy each
  other's work.
- **Evidence:** Bun: "about 2 minutes in, one Claude ran git stash before committing. Another ran git stash pop. And then
  git reset HEAD --hard. They were stepping on each other!"; fix: separate worktrees and "never run git stash or git reset
  or any git command that doesn't commit a specific file" (READ, SELF).
- **Level:** all (the build uses agents).
- **Avoided:** one worktree per helper; one writer per file.
- **Caught:** a hook that refuses `git stash`, `git reset --hard`, `git checkout -- .` and `git clean` in helper
  sessions; `target/` directories per worktree.

### RFM2-21: start-up cost of a hook program (level 3)
- **Goes wrong:** a program started on every tool call adds its start-up time hundreds of times a session; heavy
  dependencies or a runtime start-up erase the gain.
- **Evidence:** the markdown port above: 16 ms against 105 ms, "6.6x faster cold start" (BLOG, SELF). RFM1 covers binary size
  and antivirus scanning of new executables; I did not read a source on Windows process start cost specifically.
- **Level:** 3.
- **Avoided:** no async runtime and no heavy crates for programs that read a file and answer; release profile tuned for
  size and start; read only the bytes needed.
- **Caught:** the benchmark of RFM2-03 with a budget per program (median and 95th percentile of 30 spawns) in the hook's
  acceptance step.

### RFM2-22: Wasm panics are opaque, and release builds drop the names
- **Goes wrong:** a panic in the Wasm module shows as a bare "unreachable" error with no location.
- **Evidence:** the Rust and WebAssembly book's debugging chapter has a "Logging Panics" section and says "When debugging,
  always make sure you are building with debug symbols", and that in release builds symbols are off unless `debug = true`
  https://rustwasm.github.io/book/reference/debugging.html (READ in part; I read the headings and the debug-symbols
  statement, not the whole chapter). The panic-hook crate named there I did not read.
- **Level:** 2.
- **Avoided:** install a panic hook that logs to the browser console at start-up; keep a debug profile for development;
  return `Result` across the boundary rather than panicking on bad input.
- **Caught:** grep for the panic-hook call in the start function; grep `panic` in the Wasm crate's public functions;
  a test that feeds malformed input to every export and expects an error value, not a trap.

### RFM2-23: Wasm size and glue grow (bundle size, toolchain age)
- **Goes wrong:** the module and its JavaScript glue are large; a layout engine in Rust can exceed the 130 KB it replaced;
  the packaging tool is not maintained.
- **Evidence:** the book's size chapter lists link-time optimisation (`lto = true`) and `opt-level = 's'` or `'z'`, and
  notes `s` is "surprisingly" not always smaller (READ in part, https://rustwasm.github.io/book/reference/code-size.html).
  Tool status: the Rust blog says the rustwasm organization "will be archived" in September 2025, `wasm-bindgen` moves to
  a new organization, and "most of which haven't seen any activity in quite some time"
  https://blog.rust-lang.org/inside-rust/2025/07/21/sunsetting-the-rustwasm-github-org/ (READ; what happened to wasm-pack
  after that, I did not confirm).
- **Level:** 2.
- **Avoided:** pin the exact `wasm-bindgen` crate and command-line versions, which must match (my knowledge); set size
  profile; avoid pulling `serde_json` or `regex` into the Wasm crate without need; do not use `wasm-pack` without checking
  it is still maintained.
- **Caught:** hook compares the `wasm-bindgen` version in `Cargo.lock` with the installed tool's version; build step
  records `.wasm` bytes and gzip bytes and fails over a budget; `twiggy` (named in the book's size chapter list; not read)
  for what takes space.

### RFM2-24: faithful ports carry `unsafe` and panics into Rust
- **Goes wrong:** a mechanical port keeps pointer-style code; the borrow-checker benefit is partly lost.
- **Evidence:** Bun after its port: "about 4% of Bun's Rust code sits inside an unsafe block (~13,000 unsafe keywords
  across ~27,000 lines / ~780,000 lines)"; a reviewer found `unwrap_or` evaluated eagerly and panicking where
  `unwrap_or_else` was needed (READ, SELF). The marked-parser author reports "zero unsafe blocks" as a goal (BLOG).
- **Level:** all.
- **Avoided:** `#![forbid(unsafe_code)]` in the Wasm crate and the command-line programs; the Tauri crate may need
  unsafe through dependencies only; use `unwrap_or_else`, `?` and typed errors.
- **Caught:** compiler attribute `#![forbid(unsafe_code)]` **(my knowledge)**; clippy `unwrap_used`, `expect_used`,
  `panic`, `or_fun_call` **(my knowledge)**; grep for `unsafe`.

## Cannot be caught by a check (and why)

- **Whether the rewrite is worth doing at all.** Zaplib's own finding: "It goes to show how easy it is to fool yourself
  with misleading benchmarking". A script can measure the result (RFM2-03), not whether the question was right.
- **Parity beyond the tested inputs.** Even 100,535 differential runs are "bounded, reproducible evidence", not proof.
  The check lowers the risk; it cannot remove it.
- **SmartScreen reputation and antivirus verdicts on a new signed installer.** They depend on the vendor's history, not
  on anything in the build.
- **Loss or absence of a backup of the updater private key.** A script sees the key in the environment, not where else it lives.
- **WebView2 differences between users' machines.** The runtime updates on its own; no check at build time covers every
  version. I could not read Tauri's page on this (404), so what the program may depend on is unconfirmed.
- **An agent that reports success falsely.** The hook can compare counts and hashes; it cannot read intent. Bun used a
  second agent in a separate context to attack each diff; that is a process, and CLAUDE.md rule 8 limits reviews here.

## What was not tested and what is thin

- No published study of agents translating **JavaScript or TypeScript** into Rust beyond blog posts and hackathon
  write-ups was found; the two studies read (arXiv 2405.11514, 2504.15254, and 2411.13990 which includes Python and
  Java sources) are C-to-Rust or other languages. Conclusions on how often output compiles but behaves differently come
  from them (40.3 % counterexample failures in 2405.11514) and from the blog posts.
- Most migration evidence is single blog posts or a company's own post-mortem (marked SELF or BLOG above).
- No source read measured canvas calls from Wasm (RFM2-05), Tauri command latency on WebView2 officially, or Windows
  process start time.

## Tokens

Output of `node research-tree/build/tools/tokens-self.mjs "RFM2"` before this file was written:

collect: RFM2 JS-to-Rust migration failure modes | calls 28 | tokens 1.88 M | context now 95.1 K

(Final figure is given in the hand-back message; it was read again after this file was written.)
